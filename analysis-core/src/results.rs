use alloc::collections::BTreeMap;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::ops::Bound::{Excluded, Unbounded};

use crate::*;

pub const DEFAULT_PAGE: usize = 100;
pub const MAX_PAGE: usize = 250;
pub const REQUEST_BYTES: usize = 64 * 1024;
pub const REPLY_BYTES: usize = 512 * 1024;

// A conservative local charge for the typed page and each borrowed finding.
// Count up to six bytes per unit, including isolated UTF-16 surrogates.
const HEADER: usize = 512;
const ROW: usize = 512;
const _: () = assert!(size_of::<Finding>() + size_of::<PageRow>() <= ROW);
const _: () = assert!(size_of::<Page>() + size_of::<Cursor>() <= HEADER);

/// Unforgeable within the safe API. An outstanding reference keeps its epoch
/// alive, so the allocator cannot reuse that address for a later publication.
#[derive(Clone, Debug)]
pub struct ItemRef {
    epoch: Arc<()>,
    id: EntryId,
}

impl ItemRef {
    pub fn id(&self) -> EntryId {
        self.id
    }
}

#[derive(Debug)]
pub struct Cursor {
    after: ItemRef,
    limit: usize,
}

/// Fixed-size typed inputs only; there is no variable-length envelope or IPC.
#[derive(Default)]
pub struct PageRequest<'a> {
    pub limit: Option<usize>,
    pub cursor: Option<&'a Cursor>,
}

pub const REQUEST_CHARGE: usize = size_of::<PageRequest>() + size_of::<Cursor>() + 64;
const _: () = assert!(REQUEST_CHARGE <= REQUEST_BYTES);

#[derive(Debug)]
pub struct PageRow<'a> {
    pub name: &'a [u16],
    pub finding: &'a Finding,
}

#[derive(Debug)]
pub struct Page<'a> {
    pub input: AnalysisInputV1,
    pub coverage: Coverage,
    pub rows: Vec<PageRow<'a>>,
    pub next: Option<Cursor>,
    pub charged_bytes: usize,
}

/// Advisory direction only. There is no transition to Approved or Queued.
#[derive(Debug)]
pub struct KeepReview {
    kept: ItemRef,
    alternative: ItemRef,
}

impl KeepReview {
    pub fn kept(&self) -> &ItemRef {
        &self.kept
    }

    pub fn alternative(&self) -> &ItemRef {
        &self.alternative
    }

}

pub(crate) struct Record {
    pub entry: Entry,
    pub finding: Finding,
}

#[derive(Default)]
pub(crate) struct Index {
    pub folders: BTreeMap<EntryId, Totals>,
    pub types: BTreeMap<Category, Totals>,
    pub volumes: BTreeMap<u64, Totals>,
    pub groups: BTreeMap<u64, CandidateGroup>,
    pub files: BTreeMap<EntryId, Record>,
}

/// All evidence is immutable. A new run, even with a reused generation number,
/// invalidates references on the replacement result without hashing metadata.
pub struct AnalysisResultV1 {
    input: AnalysisInputV1,
    summary: Summary,
    index: Index,
    epoch: Arc<()>,
}

impl AnalysisResultV1 {
    pub(crate) fn new(input: AnalysisInputV1, summary: Summary, index: Index) -> Self {
        Self { input, summary, index, epoch: Arc::new(()) }
    }

    pub fn input(&self) -> AnalysisInputV1 {
        self.input
    }

    pub fn summary(&self) -> &Summary {
        &self.summary
    }

    pub fn folder(&self, id: EntryId) -> Option<Totals> {
        self.index.folders.get(&id).copied()
    }

    pub fn by_type(&self, category: Category) -> Option<Totals> {
        self.index.types.get(&category).copied()
    }

    pub fn volume(&self, volume: u64) -> Option<Totals> {
        self.index.volumes.get(&volume).copied()
    }

    pub fn group(&self, size: u64) -> Option<CandidateGroup> {
        self.index.groups.get(&size).copied().filter(|g| g.distinct_objects >= 2)
    }

    pub fn item(&self, id: EntryId) -> Option<ItemRef> {
        self.index.files.contains_key(&id).then(|| ItemRef { epoch: self.epoch.clone(), id })
    }

    fn record(&self, item: &ItemRef) -> Result<&Record, Error> {
        if !Arc::ptr_eq(&self.epoch, &item.epoch) {
            return Err(Error::Stale);
        }
        self.index.files.get(&item.id).ok_or(Error::Stale)
    }

    pub fn resolve(&self, item: &ItemRef, expected: AnalysisInputV1) -> Result<&Finding, Error> {
        if expected != self.input {
            return Err(Error::Stale);
        }
        Ok(&self.record(item)?.finding)
    }

    /// Exercise the two-copy policy only. Exclude ambiguous multi-link choices.
    /// Changing the selection retires every prior reference, including cursors.
    pub fn select_keep(&mut self, kept: &ItemRef, other: &ItemRef) -> Result<KeepReview, Error> {
        let a = self.record(kept)?;
        let b = self.record(other)?;
        for record in [a, b] {
            if record.finding.issues.has(Issue::Recovery) {
                return Err(Error::InRecovery);
            }
        }
        for record in [a, b] {
            if !record.finding.issues.is_empty()
                || !matches!(record.entry.node, Node::File { metadata: Metadata { links: Some(1), .. }, .. })
            {
                return Err(Error::InvalidPair);
            }
        }
        if a.entry.identity == b.entry.identity || a.finding.candidate == Candidate::None
            || a.finding.candidate != b.finding.candidate
        {
            return Err(Error::InvalidPair);
        }
        self.epoch = Arc::new(());
        Ok(KeepReview {
            kept: ItemRef { epoch: self.epoch.clone(), id: kept.id },
            alternative: ItemRef { epoch: self.epoch.clone(), id: other.id },
        })
    }

    /// Allocation of the current alternative, conditional on a later proof of
    /// equality. Choosing Keep in the simulation never releases these bytes.
    pub fn alternative_bytes(&self, review: &KeepReview) -> Result<u64, Error> {
        self.record(&review.kept)?;
        let alternative = self.record(&review.alternative)?;
        let Node::File { metadata, .. } = alternative.entry.node else {
            return Err(Error::InvalidPair);
        };
        metadata.allocated.ok_or(Error::InvalidPair)
    }

    /// Entries are ordered by entry ID. Neither names nor aliases are cursors.
    pub fn page(&self, request: PageRequest<'_>) -> Result<Page<'_>, Error> {
        let limit = request.limit.unwrap_or(DEFAULT_PAGE);
        if !(1..=MAX_PAGE).contains(&limit) {
            return Err(Error::InvalidPage);
        }
        let start = if let Some(cursor) = request.cursor {
            self.record(&cursor.after)?;
            if cursor.limit != limit {
                return Err(Error::Stale);
            }
            Excluded(cursor.after.id)
        } else {
            Unbounded
        };
        let mut rows: Vec<PageRow<'_>> = Vec::with_capacity(limit);
        let mut charged_bytes = HEADER;
        let mut next = None;
        for record in self.index.files.range((start, Unbounded)).map(|(_, r)| r) {
            let charge = ROW + 6 * record.entry.name.len(); // bounded at ingestion
            if rows.len() == limit || charged_bytes + charge > REPLY_BYTES {
                let last = rows.last().ok_or(Error::Capacity)?;
                next = Some(Cursor {
                    after: ItemRef { epoch: self.epoch.clone(), id: last.finding.entry_id },
                    limit,
                });
                break;
            }
            charged_bytes += charge;
            rows.push(PageRow { name: &record.entry.name, finding: &record.finding });
        }
        Ok(Page {
            input: self.input, coverage: self.summary.entries.coverage, rows, next, charged_bytes,
        })
    }
}
