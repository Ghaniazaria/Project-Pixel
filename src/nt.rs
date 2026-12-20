//! The only source-file opens. Resolve one component at a time relative to
//! pinned directory handles. Never pass a concatenated source path to Win32.
use crate::{Error, Result};
use std::{
    mem::{offset_of, size_of, size_of_val},
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
};
use windows::{
    core::{PCWSTR, PWSTR},
    Wdk::{Foundation::OBJECT_ATTRIBUTES, Storage::FileSystem as nt},
    Win32::{Foundation::*, Storage::FileSystem::*, System::IO::IO_STATUS_BLOCK},
};

pub const SLASH: u16 = b'\\' as u16;
pub const DIRECTORY: u32 = FILE_ATTRIBUTE_DIRECTORY.0;
pub const HIDDEN: u32 = FILE_ATTRIBUTE_HIDDEN.0;
pub const SYSTEM: u32 = FILE_ATTRIBUTE_SYSTEM.0;
pub const MAX_PATH_UNITS: usize = 32760;

pub fn component(name: &[u16]) -> Result<()> {
    if name.is_empty() || name.len() > 255 || matches!(name.last(), Some(32 | 46))
        || name.iter().any(|c| matches!(*c, 0..=31 | 34 | 42 | 47 | 58 | 60 | 62 | 63 | 92 | 124))
    {
        return Err(Error::Unsupported);
    }
    Ok(())
}

pub fn safe_attributes(flags: u32, tag: u32) -> Result<()> {
    const CLOUD: u32 = FILE_ATTRIBUTE_OFFLINE.0 | FILE_ATTRIBUTE_RECALL_ON_OPEN.0
        | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS.0 | FILE_ATTRIBUTE_UNPINNED.0;
    if flags & CLOUD != 0 {
        return Err(Error::Offline);
    }
    if flags & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 || tag != 0 {
        return Err(Error::Reparse);
    }
    if flags & FILE_ATTRIBUTE_DEVICE.0 != 0 {
        return Err(Error::Unsupported);
    }
    Ok(())
}

fn win_error(e: windows::core::Error) -> Error {
    match e.code().0 as u32 & 0xffff {
        2 | 3 => Error::Missing,
        5 => Error::AccessDenied,
        21 | 55 | 1167 => Error::Disconnected,
        32 | 33 => Error::Locked,
        1 | 50 | 87 => Error::Unsupported,
        _ => Error::Io,
    }
}

fn nt_error(status: NTSTATUS) -> Error {
    match status {
        STATUS_ACCESS_DENIED => Error::AccessDenied,
        STATUS_SHARING_VIOLATION | STATUS_FILE_LOCK_CONFLICT | STATUS_LOCK_NOT_GRANTED => Error::Locked,
        STATUS_OBJECT_NAME_NOT_FOUND | STATUS_OBJECT_PATH_NOT_FOUND | STATUS_NO_SUCH_FILE
            | STATUS_DELETE_PENDING => Error::Missing,
        STATUS_DEVICE_NOT_CONNECTED | STATUS_DEVICE_NOT_READY | STATUS_NO_SUCH_DEVICE
            | STATUS_VOLUME_DISMOUNTED | STATUS_WRONG_VOLUME => Error::Disconnected,
        _ => Error::Unsupported,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Metadata {
    pub volume: u64,
    pub id: [u8; 16],
    pub bytes: i64,
    pub allocated: i64,
    pub born: i64,
    pub accessed: i64,
    pub written: i64,
    pub changed: i64,
    pub flags: u32,
    pub links: u32,
}

impl Metadata {
    pub fn directory(&self) -> bool {
        self.flags & DIRECTORY != 0
    }

    pub fn fresh(&self, prior: &Self) -> bool {
        self.born > 0 && self.changed > 0 && self.written > 0
            && self.volume == prior.volume && self.id == prior.id
            && self.born == prior.born && self.written == prior.written
            && self.changed == prior.changed && self.flags == prior.flags
            && self.bytes == prior.bytes && self.allocated == prior.allocated
            && self.links == prior.links
    }
}

pub enum Access {
    Ancestor,
    Directory,
    Metadata,
    Content,
    PrivateDir,
    Index,
    PrivateFile,
}

pub struct Node {
    handle: OwnedHandle,
    pub meta: Metadata,
}

impl Node {
    pub fn raw(&self) -> HANDLE {
        HANDLE(self.handle.as_raw_handle())
    }

    fn inspect(handle: OwnedHandle, directory: bool) -> Result<Self> {
        let meta = metadata(HANDLE(handle.as_raw_handle()))?;
        if meta.directory() != directory {
            return Err(Error::Changed);
        }
        Ok(Self { handle, meta })
    }

    pub fn current(&self) -> Result<Metadata> {
        metadata(self.raw())
    }

    pub fn child(&self, name: &[u16], access: Access) -> Result<Self> {
        component(name)?;
        let directory = matches!(access, Access::Directory | Access::Ancestor | Access::PrivateDir);
        let rights = match access {
            Access::Directory => FILE_LIST_DIRECTORY.0,
            Access::PrivateDir => FILE_LIST_DIRECTORY.0 | READ_CONTROL.0,
            Access::Index | Access::PrivateFile => READ_CONTROL.0,
            Access::Content => FILE_READ_DATA.0,
            Access::Ancestor | Access::Metadata => 0,
        };
        // No delete sharing on pinned directories. A content read additionally
        // denies writers. Metadata-only opens do not request file data.
        let share = match access {
            Access::Content => FILE_SHARE_READ.0,
            Access::PrivateDir => FILE_SHARE_WRITE.0,
            Access::PrivateFile => FILE_SHARE_READ.0 | FILE_SHARE_WRITE.0 | FILE_SHARE_DELETE.0,
            _ => FILE_SHARE_READ.0 | FILE_SHARE_WRITE.0,
        };
        let len = size_of_val(name) as u16;
        let text = UNICODE_STRING {
            Length: len, MaximumLength: len, Buffer: PWSTR(name.as_ptr().cast_mut()),
        };
        let object = OBJECT_ATTRIBUTES {
            Length: size_of::<OBJECT_ATTRIBUTES>() as u32,
            RootDirectory: self.raw(),
            ObjectName: &text,
            Attributes: OBJ_DONT_REPARSE | OBJ_FORCE_ACCESS_CHECK,
            ..Default::default()
        };
        // FILE_DIRECTORY_FILE only permits a restricted set of companion
        // options. Keep NO_RECALL and enforce directory type on the handle.
        let options = nt::FILE_OPEN_NO_RECALL.0 | nt::FILE_OPEN_REPARSE_POINT.0
            | nt::FILE_SYNCHRONOUS_IO_NONALERT.0
            | if directory { 0 } else { nt::FILE_NON_DIRECTORY_FILE.0 };
        let mut raw = HANDLE::default();
        let mut iosb = IO_STATUS_BLOCK::default();
        // SAFETY: the counted name is a single validated component; all input
        // buffers and the parent outlive this synchronous NT call.
        let status = unsafe {
            nt::NtOpenFile(&mut raw, FILE_READ_ATTRIBUTES.0 | SYNCHRONIZE.0 | rights,
                &object, &mut iosb, share, options)
        };
        if status != STATUS_SUCCESS {
            return Err(nt_error(status));
        }
        // SAFETY: successful NtOpenFile transferred ownership of this handle.
        let node = Self::inspect(unsafe { OwnedHandle::from_raw_handle(raw.0) }, directory)?;
        if node.meta.volume != self.meta.volume {
            return Err(Error::Disconnected);
        }
        Ok(node)
    }

    pub fn read(&self, buffer: &mut [u8]) -> Result<usize> {
        let mut n = 0;
        // SAFETY: the synchronous handle and destination remain live until return.
        unsafe { ReadFile(self.raw(), Some(buffer), Some(&mut n), None) }.map_err(win_error)?;
        Ok(n as usize)
    }
}

fn metadata(handle: HANDLE) -> Result<Metadata> {
    let mut tag = FILE_ATTRIBUTE_TAG_INFO::default();
    let mut id = FILE_ID_INFO::default();
    let mut basic = FILE_BASIC_INFO::default();
    let mut stat = FILE_STANDARD_INFO::default();
    // SAFETY: each FILE_INFO_BY_HANDLE_CLASS is paired with its exact Windows
    // struct. No data, stream or security access is requested by these queries.
    unsafe {
        if GetFileType(handle) != FILE_TYPE_DISK {
            return Err(Error::Unsupported);
        }
        GetFileInformationByHandleEx(handle, FileAttributeTagInfo, (&raw mut tag).cast(),
            size_of_val(&tag) as u32).map_err(win_error)?;
        safe_attributes(tag.FileAttributes, tag.ReparseTag)?;
        GetFileInformationByHandleEx(handle, FileIdInfo, (&raw mut id).cast(),
            size_of_val(&id) as u32).map_err(win_error)?;
        GetFileInformationByHandleEx(handle, FileBasicInfo, (&raw mut basic).cast(),
            size_of_val(&basic) as u32).map_err(win_error)?;
        GetFileInformationByHandleEx(handle, FileStandardInfo, (&raw mut stat).cast(),
            size_of_val(&stat) as u32).map_err(win_error)?;
    }
    safe_attributes(basic.FileAttributes, 0)?;
    if id.FileId.Identifier == [0; 16] || id.VolumeSerialNumber == 0
        || stat.DeletePending || stat.NumberOfLinks == 0 || stat.EndOfFile < 0
        || stat.AllocationSize < 0 || stat.Directory != (basic.FileAttributes & DIRECTORY != 0)
    {
        return Err(Error::Unsupported);
    }
    Ok(Metadata {
        volume: id.VolumeSerialNumber, id: id.FileId.Identifier,
        bytes: stat.EndOfFile, allocated: stat.AllocationSize, flags: basic.FileAttributes,
        born: basic.CreationTime, written: basic.LastWriteTime, changed: basic.ChangeTime,
        accessed: basic.LastAccessTime, links: stat.NumberOfLinks,
    })
}

/// Only fixed, directly mapped local NTFS drives. Reject substituted drives,
/// shares and device syntax before walking any user-supplied components.
fn drive(letter: u16) -> Result<Node> {
    let root = [letter, 58, SLASH, 0];
    let dos = [letter, 58, 0];
    let mut mapping = [0u16; 512];
    let mut fs = [0u16; 32];
    // SAFETY: all strings are NUL terminated and output buffers are sized slices.
    unsafe {
        if QueryDosDeviceW(PCWSTR(dos.as_ptr()), Some(&mut mapping)) == 0 {
            return Err(Error::Disconnected);
        }
        let target = String::from_utf16_lossy(mapping.split(|&x| x == 0).next().unwrap());
        if !target.strip_prefix(r"\Device\HarddiskVolume")
            .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
            || GetDriveTypeW(PCWSTR(root.as_ptr())) != 3
        {
            return Err(Error::Unsupported);
        }
        let raw = CreateFileW(PCWSTR(root.as_ptr()), FILE_READ_ATTRIBUTES.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_OPEN_NO_RECALL,
            None).map_err(win_error)?;
        let h = OwnedHandle::from_raw_handle(raw.0);
        GetVolumeInformationByHandleW(raw, None, None, None, None, Some(&mut fs)).map_err(win_error)?;
        if fs[..5] != [78, 84, 70, 83, 0] {
            return Err(Error::Unsupported);
        }
        Node::inspect(h, true)
    }
}

/// Keep the entire chain open without delete sharing while using its leaf.
pub struct Chain(Vec<Node>);

impl Chain {
    pub fn leaf(&self) -> &Node {
        self.0.last().unwrap()
    }

    pub fn identities(&self) -> Vec<[u8; 16]> {
        self.0.iter().map(|node| node.meta.id).collect()
    }

    pub fn open(path: &[u16], private: bool) -> Result<Self> {
        if path.len() < 4 || path.len() > MAX_PATH_UNITS || !(65..=90).contains(&path[0])
            || path[1..3] != [58, SLASH]
        {
            return Err(Error::Unsupported);
        }
        for part in path[3..].split(|&x| x == SLASH) {
            component(part)?;
        }
        let mut nodes = vec![drive(path[0])?];
        let mut parts = path[3..].split(|&x| x == SLASH).peekable();
        while let Some(part) = parts.next() {
            let access = if parts.peek().is_some() {
                Access::Ancestor
            } else if private {
                Access::PrivateDir
            } else {
                Access::Directory
            };
            nodes.push(nodes.last().unwrap().child(part, access)?);
        }
        let chain = Self(nodes);
        let mut actual = vec![0u16; path.len() + 5];
        // SAFETY: the leaf is pinned, and the output slice includes the terminator.
        let n = unsafe {
            GetFinalPathNameByHandleW(chain.leaf().raw(), &mut actual, FILE_NAME_NORMALIZED)
        } as usize;
        if n != path.len() + 4 || actual[..4] != [92, 92, 63, 92] || actual[4..n] != *path {
            return Err(Error::Changed);
        }
        Ok(chain)
    }
}

pub struct Listed {
    pub name: Vec<u16>,
    pub flags: u32,
    pub tag: u32,
    pub id: [u8; 16],
}

/// One small aligned Windows result block per live DFS frame.
pub struct Listing {
    data: Box<[u64; 512]>,
    offset: Option<usize>,
    restart: bool,
}

impl Listing {
    pub fn new() -> Self {
        Self { data: Box::new([0; 512]), offset: None, restart: true }
    }

    pub fn next(&mut self, dir: &Node) -> Result<Option<Listed>> {
        let capacity = size_of_val(&*self.data);
        loop {
            if self.offset.is_none() {
                let class = if self.restart { FileIdExtdDirectoryRestartInfo } else { FileIdExtdDirectoryInfo };
                self.restart = false;
                // SAFETY: Windows receives an aligned, initialized writable block.
                let result = unsafe {
                    GetFileInformationByHandleEx(dir.raw(), class,
                        self.data.as_mut_ptr().cast(), capacity as u32)
                };
                if let Err(e) = result {
                    if e.code() == ERROR_NO_MORE_FILES.to_hresult() {
                        return Ok(None);
                    }
                    return Err(win_error(e));
                }
                self.offset = Some(0);
            }
            let offset = self.offset.unwrap();
            if offset + size_of::<FILE_ID_EXTD_DIR_INFO>() > capacity || offset % 8 != 0 {
                return Err(Error::Io);
            }
            // SAFETY: checked header alignment and extent above. Read the variable
            // tail from the original allocation, not the one-element FFI field.
            let start = unsafe { self.data.as_ptr().cast::<u8>().add(offset) };
            let row = unsafe { &*start.cast::<FILE_ID_EXTD_DIR_INFO>() };
            let next = row.NextEntryOffset as usize;
            let len = row.FileNameLength as usize;
            let head = offset_of!(FILE_ID_EXTD_DIR_INFO, FileName);
            if len == 0 || len % 2 != 0 || offset + head + len > capacity
                || (next != 0 && (next < head + len || offset + next >= capacity))
            {
                return Err(Error::Io);
            }
            self.offset = (next != 0).then_some(offset + next);
            let name = unsafe { std::slice::from_raw_parts(start.add(head).cast::<u16>(), len / 2) };
            if name != [46] && name != [46, 46] {
                return Ok(Some(Listed {
                    name: name.to_vec(), flags: row.FileAttributes,
                    tag: row.ReparsePointTag, id: row.FileId.Identifier,
                }));
            }
        }
    }
}
