use crate::{
    Error, Preferences, Result, private,
    nt::{self, Access, Chain, Listing, Metadata, Node, SLASH},
};
use std::{os::windows::ffi::OsStrExt, path::Path};

pub fn encode(text: &[u16]) -> Vec<u8> {
    text.iter().flat_map(|n| n.to_le_bytes()).collect()
}

pub fn decode(bytes: &[u8]) -> Result<Vec<u16>> {
    if bytes.len() % 2 != 0 || bytes.len() > 2 * nt::MAX_PATH_UNITS {
        return Err(Error::StorageUnavailable);
    }
    Ok(bytes.chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]])).collect())
}

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().collect()
}

fn reserved(name: &[u16]) -> bool {
    ["PixelEraIndex", "Recovery", "PixelEraRecovery", ".PixelEraRecovery", "quarantine"]
        .iter().any(|s| name.len() == s.len() && name.iter().zip(s.bytes())
            .all(|(&a, b)| a <= 127 && (a as u8).eq_ignore_ascii_case(&b)))
}

fn within(path: &[u16], parent: &[u16]) -> bool {
    path == parent || (path.starts_with(parent) && path.get(parent.len()) == Some(&SLASH))
}

pub struct Scope {
    pub root: Vec<u16>,
    pub volume: u64,
    pub identities: Vec<[u8; 16]>,
    pub revision: u64,
    hidden: bool,
    system: bool,
    excluded: Vec<Vec<u16>>,
}

impl Scope {
    pub fn select(root: &Path, store: &[u16], prefs: Preferences) -> Result<Self> {
        private::standard_user()?;
        let root = wide(root);
        if root.split(|&c| c == SLASH).any(reserved)
            || within(&root, store) || within(store, &root)
        {
            return Err(Error::Forbidden);
        }
        let mut excluded = Vec::new();
        let mut units = 0;
        for path in &prefs.exclude {
            let path = wide(path);
            units += path.len() + 1;
            if units > 32768 || excluded.len() >= 256 {
                return Err(Error::TooLarge);
            }
            for name in path.split(|&x| x == SLASH) {
                nt::component(name)?;
            }
            excluded.push(path);
        }
        excluded.sort();
        excluded.dedup();
        let chain = Chain::open(&root, false)?;
        let scope = Self {
            volume: chain.leaf().meta.volume, identities: chain.identities(), root,
            revision: prefs.revision, hidden: prefs.include_hidden, system: prefs.include_system,
            excluded,
        };
        scope.attributes(chain.leaf().meta.flags, 0)?;
        Ok(scope)
    }

    pub fn policy(&self) -> Vec<u8> {
        let mut bytes = self.revision.to_le_bytes().to_vec();
        bytes.extend([self.hidden as u8, self.system as u8]);
        for path in &self.excluded {
            bytes.extend(encode(path));
            bytes.extend([0, 0]);
        }
        bytes
    }

    pub fn reopen(&self) -> Result<Chain> {
        private::standard_user()?;
        let chain = Chain::open(&self.root, false)?;
        if chain.leaf().meta.volume != self.volume {
            return Err(Error::Disconnected);
        }
        if chain.identities() != self.identities {
            return Err(Error::Changed);
        }
        self.attributes(chain.leaf().meta.flags, 0)?;
        Ok(chain)
    }

    pub fn attributes(&self, flags: u32, tag: u32) -> Result<()> {
        nt::safe_attributes(flags, tag)?;
        if (!self.hidden && flags & nt::HIDDEN != 0) || (!self.system && flags & nt::SYSTEM != 0) {
            return Err(Error::Excluded);
        }
        Ok(())
    }

    pub fn allowed(&self, path: &[u16], name: &[u16]) -> Result<()> {
        nt::component(name)?;
        if path.len() + 1 + self.root.len() > nt::MAX_PATH_UNITS {
            return Err(Error::Unsupported);
        }
        if reserved(name) || self.excluded.iter().any(|p| within(path, p)) {
            return Err(Error::Excluded);
        }
        Ok(())
    }

    /// Listings are untrusted. Ineligible names, placeholders and link cycles
    /// must be rejected before the child opener is ever invoked.
    pub fn open_listed<T>(
        &self, path: &[u16], child: &nt::Listed, depth: usize,
        open: impl FnOnce(Access) -> Result<T>,
    ) -> Result<T> {
        self.allowed(path, &child.name)?;
        self.attributes(child.flags, child.tag)?;
        let directory = child.flags & nt::DIRECTORY != 0;
        if child.id == [0; 16] || (directory && depth >= 512) {
            return Err(Error::Unsupported);
        }
        open(if directory { Access::Directory } else { Access::Metadata })
    }
}

#[derive(Debug)]
pub struct Entry {
    pub id: i64,
    pub parent: i64,
    pub path: Vec<u16>,
    pub meta: Metadata,
}

#[derive(Debug)]
pub enum Observation {
    Entry(Entry),
    Gap { parent: i64, reason: Error },
}

impl Observation {
    pub fn weight(&self) -> usize {
        // Include channel bookkeeping and the actual retained path allocation.
        size_of::<Self>() + 128 + match self {
            Self::Entry(e) => e.path.capacity() * 2,
            Self::Gap { .. } => 0,
        }
    }
}

struct Frame {
    node: Option<Node>,
    listing: Listing,
    id: i64,
    prefix: usize,
}

/// Iterative DFS, not a queue of pending subtrees. Ancestors stay pinned until
/// the corresponding listing has drained. Depth exhaustion is a coverage gap.
pub fn traverse(
    scope: &Scope,
    check: impl Fn() -> Result<()>,
    mut emit: impl FnMut(Observation) -> Result<()>,
) -> Result<()> {
    check()?;
    let root = scope.reopen()?;
    let mut stack = vec![Frame { node: None, listing: Listing::new(), id: 0, prefix: 0 }];
    let mut path = Vec::new();
    let mut id = 0i64;
    while !stack.is_empty() {
        check()?;
        let depth = stack.len();
        let frame = stack.last_mut().unwrap();
        let parent = frame.id;
        let dir = frame.node.as_ref().unwrap_or_else(|| root.leaf());
        let child = match frame.listing.next(dir) {
            Ok(Some(item)) => item,
            end => {
                let status = end.and_then(|_| {
                    let now = dir.current()?;
                    if now.id != dir.meta.id || now.changed != dir.meta.changed {
                        Err(Error::Changed)
                    } else {
                        Ok(())
                    }
                });
                if let Err(reason) = status {
                    emit(Observation::Gap { parent, reason })?;
                }
                stack.pop();
                continue;
            }
        };
        path.truncate(frame.prefix);
        if parent != 0 {
            path.push(SLASH);
        }
        path.extend(&child.name);
        let directory = child.flags & nt::DIRECTORY != 0;
        let opened = scope.open_listed(&path, &child, depth, |access| {
            check()?;
            let node = dir.child(&child.name, access)?;
            scope.attributes(node.meta.flags, 0)?;
            if node.meta.id != child.id {
                return Err(Error::Changed);
            }
            Ok(node)
        });
        let node = match opened {
            Ok(node) => node,
            Err(Error::Cancelled) => return Err(Error::Cancelled),
            Err(reason) => {
                emit(Observation::Gap { parent, reason })?;
                continue;
            }
        };
        check()?;
        id = id.checked_add(1).ok_or(Error::TooLarge)?;
        emit(Observation::Entry(Entry { id, parent, path: path.clone(), meta: node.meta.clone() }))?;
        if directory {
            stack.push(Frame { node: Some(node), listing: Listing::new(), id, prefix: path.len() });
        }
    }
    check()
}
