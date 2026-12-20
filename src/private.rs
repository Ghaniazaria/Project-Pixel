//! Storage is an existing, dedicated, non-roaming directory supplied by the
//! native host. Refuse unsuitable ACLs instead of attempting to repair them.
use crate::{Error, Result, nt::{self, Access, Chain, Listing, Node}};
use std::{os::windows::ffi::OsStrExt, path::PathBuf, ptr, sync::Mutex};
use windows::Win32::{
    Foundation::{CloseHandle, ERROR_NO_TOKEN, HANDLE, HLOCAL, LocalFree},
    Security::{*, Authorization::{GetSecurityInfo, SE_FILE_OBJECT}},
    System::Threading::{GetCurrentProcess, GetCurrentThread, OpenProcessToken, OpenThreadToken},
};

struct Token(HANDLE);
impl Drop for Token {
    fn drop(&mut self) {
        // SAFETY: owned token, closed once.
        unsafe { let _ = CloseHandle(self.0); }
    }
}

struct Descriptor(PSECURITY_DESCRIPTOR);
impl Drop for Descriptor {
    fn drop(&mut self) {
        // SAFETY: GetSecurityInfo returns a single LocalAlloc allocation.
        unsafe { LocalFree(Some(HLOCAL(self.0.0))); }
    }
}

fn standard_token() -> Result<Token> {
    let mut raw = HANDLE::default();
    // SAFETY: out-pointers refer to live, correctly sized objects. Only query
    // access is requested; refuse impersonation as well as elevation.
    unsafe {
        match OpenThreadToken(GetCurrentThread(), TOKEN_QUERY, true, &mut raw) {
            Ok(()) => {
                drop(Token(raw));
                return Err(Error::Forbidden);
            }
            Err(e) if e.code() == ERROR_NO_TOKEN.to_hresult() => {}
            Err(_) => return Err(Error::Forbidden),
        }
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut raw).map_err(|_| Error::Forbidden)?;
        let token = Token(raw);
        let mut elevation = TOKEN_ELEVATION::default();
        let mut n = 0;
        GetTokenInformation(raw, TokenElevation, Some((&raw mut elevation).cast()),
            size_of::<TOKEN_ELEVATION>() as u32, &mut n).map_err(|_| Error::Forbidden)?;
        if elevation.TokenIsElevated != 0 {
            return Err(Error::Forbidden);
        }
        Ok(token)
    }
}

pub fn standard_user() -> Result<()> {
    standard_token().map(drop)
}

fn acl(node: &Node) -> Result<()> {
    let token = standard_token()?;
    let mut user = [0u64; 128];
    let mut length = 0;
    let mut owner = PSID::default();
    let mut dacl = ptr::null_mut();
    let mut descriptor = PSECURITY_DESCRIPTOR::default();
    // SAFETY: TOKEN_USER and its SID live in the aligned token buffer. The
    // security descriptor owns all ACL pointers until the RAII guard drops.
    unsafe {
        GetTokenInformation(token.0, TokenUser, Some(user.as_mut_ptr().cast()),
            size_of_val(&user) as u32, &mut length).map_err(|_| Error::Forbidden)?;
        let sid = (*user.as_ptr().cast::<TOKEN_USER>()).User.Sid;
        GetSecurityInfo(node.raw(), SE_FILE_OBJECT, OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            Some(&mut owner), None, Some(&mut dacl), None, Some(&mut descriptor))
            .ok().map_err(|_| Error::Forbidden)?;
        let _descriptor = Descriptor(descriptor);
        if owner.is_invalid() || EqualSid(owner, sid).is_err() || dacl.is_null()
            || !IsValidAcl(dacl).as_bool()
        {
            return Err(Error::Forbidden);
        }
        let mut user_access = false;
        for i in 0..(*dacl).AceCount {
            let mut ace = ptr::null_mut();
            GetAce(dacl, i as u32, &mut ace).map_err(|_| Error::Forbidden)?;
            let header = *ace.cast::<ACE_HEADER>();
            // Only standard ACCESS_ALLOWED_ACE entries. SID begins at byte 8.
            if header.AceType != 0 || header.AceSize < 16 {
                return Err(Error::Forbidden);
            }
            let principal = PSID(ace.byte_add(8));
            let count = *ace.byte_add(9).cast::<u8>() as u16;
            if 16 + 4 * count > header.AceSize || !IsValidSid(principal).as_bool() {
                return Err(Error::Forbidden);
            }
            if EqualSid(principal, sid).is_ok() {
                user_access |= header.AceFlags & 8 == 0
                    && (!node.meta.directory() || header.AceFlags & 7 == 3);
            } else if !IsWellKnownSid(principal, WinLocalSystemSid).as_bool()
                && !IsWellKnownSid(principal, WinBuiltinAdministratorsSid).as_bool()
            {
                return Err(Error::Forbidden);
            }
        }
        user_access.then_some(()).ok_or(Error::Forbidden)
    }
}

pub struct Directory {
    pub database: PathBuf,
    pub path: Vec<u16>,
    chain: Chain,
    enumeration: Mutex<()>,
}

impl Directory {
    pub fn open(path: PathBuf) -> Result<Self> {
        let local = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or(Error::Forbidden)?);
        if !path.starts_with(&local) || path.file_name().is_none_or(|s| s != "PixelEraIndex")
            || path.to_str().is_none()
        {
            return Err(Error::Forbidden);
        }
        let wide: Vec<_> = path.as_os_str().encode_wide().collect();
        let chain = Chain::open(&wide, true)?;
        Ok(Self {
            database: path.join("index.db"), path: wide, chain, enumeration: Mutex::new(()),
        })
    }

    pub fn pin(&self) -> Result<Node> {
        let file = self.chain.leaf().child(&"index.db".encode_utf16().collect::<Vec<_>>(), Access::Index)?;
        if file.meta.links != 1 { return Err(Error::Forbidden); }
        acl(&file)?;
        Ok(file)
    }

    /// Return true only if an existing database is present. Never create a
    /// replacement for a missing database with stranded sidecars.
    pub fn check(&self) -> Result<bool> {
        // Directory enumeration position belongs to the handle, not the buffer.
        let _guard = self.enumeration.lock().map_err(|_| Error::StorageUnavailable)?;
        let node = self.chain.leaf();
        let current = node.current()?;
        if current.id != node.meta.id || current.volume != node.meta.volume {
            return Err(Error::Forbidden);
        }
        acl(node)?;
        let mut files = Listing::new();
        let mut main = false;
        let mut sidecar = false;
        while let Some(file) = files.next(node)? {
            nt::safe_attributes(file.flags, file.tag)?;
            match String::from_utf16(&file.name).map_err(|_| Error::Forbidden)?.as_str() {
                "index.db" => main = true,
                "index.db-wal" | "index.db-shm" => sidecar = true,
                _ => return Err(Error::Forbidden),
            }
            let child = node.child(&file.name, Access::PrivateFile)?;
            if child.meta.links != 1 || child.meta.id != file.id {
                return Err(Error::Forbidden);
            }
            acl(&child)?;
        }
        if sidecar && !main {
            return Err(Error::StorageUnavailable);
        }
        Ok(main)
    }
}
