//! Native-only consumer API. Bytes are provisional until final freshness and
//! cancellation checks succeed. There is deliberately no wire operation for it.
use crate::{Error, Result, Session, jobs, nt::{self, Access}, query, store, walk};
use rusqlite::{OptionalExtension, params};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

#[derive(Default, Clone)]
pub struct ReadCancel(Arc<AtomicBool>);

impl ReadCancel {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }

    fn check(&self) -> Result<()> {
        if self.0.load(Ordering::Acquire) { Err(Error::Cancelled) } else { Ok(()) }
    }
}

impl Session {
    /// Consume verified file bytes on a bounded worker. The native caller must
    /// discard partial results on any error and must not block the sink forever.
    pub async fn read_chunks(
        self: &Arc<Self>, generation: String, item_id: String, stop: ReadCancel,
        mut consume: impl FnMut(&[u8]) -> Result<()> + Send + 'static,
    ) -> Result<u64> {
        stop.check()?;
        let stable = jobs::ACCESS.try_read().map_err(|_| Error::Busy)?;
        let source = jobs::SOURCE.try_acquire().map_err(|_| Error::Busy)?;
        let query_slot = jobs::QUERIES.try_acquire().map_err(|_| Error::Busy)?;
        let session = self.clone();
        tokio::task::spawn_blocking(move || {
            let _permits = (stable, source);
            stop.check()?;
            let c = session.engine.store.reader()?;
            let (g, _) = query::current(&c, session.owner, &generation)?;
            let id = query::item_number(g, &item_id)?;
            let scope = &session.scope;
            let (path, expected) = c.query_row("SELECT path,object,bytes,allocated,born,accessed,
                written,changed,flags,links FROM entry WHERE gen=? AND id=?", [g,id],
                |r| Ok((r.get::<_,Vec<u8>>(0)?,store::metadata(r,1,scope.volume)?)))
                .optional()?.ok_or(Error::Missing)?;
            if expected.directory() || expected.flags & nt::SYSTEM != 0 {
                return Err(Error::Forbidden);
            }
            let path = walk::decode(&path)?;
            let chain = scope.reopen()?;
            let mut parents = vec![];
            let mut end = 0;
            let mut parts = path.split(|&c| c == nt::SLASH).peekable();
            let (guard, file) = loop {
                stop.check()?;
                let name = parts.next().ok_or(Error::Unsupported)?;
                end += name.len();
                scope.allowed(&path[..end], name)?;
                let dir = parents.last().unwrap_or_else(|| chain.leaf());
                if parts.peek().is_none() {
                    // Preflight using attributes only, then keep the file pinned
                    // while opening data access and validating that handle too.
                    let guard = dir.child(name, Access::Metadata)?;
                    scope.attributes(guard.meta.flags, 0)?;
                    if !guard.meta.fresh(&expected) { return Err(Error::Changed); }
                    stop.check()?;
                    let file = dir.child(name, Access::Content)?;
                    if !file.meta.fresh(&expected) { return Err(Error::Changed); }
                    break (guard,file);
                }
                let (object,born) = c.query_row("SELECT object,born FROM entry
                    WHERE gen=? AND path=? AND directory=1", params![g,walk::encode(&path[..end])],
                    |r| Ok((r.get::<_,[u8;16]>(0)?, r.get::<_,i64>(1)?)))
                    .optional()?.ok_or(Error::Changed)?;
                let child = dir.child(name, Access::Ancestor)?;
                scope.attributes(child.meta.flags, 0)?;
                if child.meta.id != object || born <= 0 || child.meta.born != born {
                    return Err(Error::Changed);
                }
                parents.push(child);
                end += 1;
            };
            drop(c);
            drop(query_slot);
            let mut remaining = expected.bytes as u64;
            let mut buffer = vec![0u8; 1024 * 1024];
            while remaining != 0 {
                stop.check()?;
                let length = buffer.len().min(remaining as usize);
                let n = file.read(&mut buffer[..length])?;
                stop.check()?;
                if n == 0 || n > length { return Err(Error::Changed); }
                consume(&buffer[..n])?;
                remaining -= n as u64;
            }
            stop.check()?;
            if !file.current()?.fresh(&expected) || !guard.current()?.fresh(&expected) {
                return Err(Error::Changed);
            }
            stop.check()?;
            Ok(expected.bytes as u64)
        }).await?
    }
}
