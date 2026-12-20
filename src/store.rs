use crate::{
    Error, Hint, Result, nt::Metadata, private::{self, Directory},
    walk::{self, Entry, Observation, Scope},
};
use rusqlite::{config::DbConfig, params, Connection, OpenFlags, OptionalExtension, Row, Transaction};
use std::{path::PathBuf, sync::{Mutex, MutexGuard}, time::Duration};

const SCHEMA: &str = include_str!("schema.sql");
const DB: Error = Error::StorageUnavailable;
const APPLICATION: i64 = 0x50455831;

pub struct Store {
    writer: Mutex<Connection>,
    _index: crate::nt::Node,
    pub dir: Directory,
}

fn configure(c: &Connection) -> Result<()> {
    c.busy_timeout(Duration::from_millis(1500))?;
    if !c.set_db_config(DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true)?
        || c.set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_TRIGGER, false)?
        || c.set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_VIEW, false)?
    {
        return Err(DB);
    }
    c.execute_batch("PRAGMA foreign_keys=ON; PRAGMA trusted_schema=OFF;
        PRAGMA temp_store=MEMORY; PRAGMA cache_size=-2048; PRAGMA mmap_size=0;")?;
    let safe: bool = c.query_row("SELECT sqlite_version()='3.55.0'
        AND sqlite_compileoption_used('OMIT_LOAD_EXTENSION')
        AND sqlite_compileoption_used('DQS=0')
        AND (SELECT foreign_keys FROM pragma_foreign_keys)=1
        AND (SELECT trusted_schema FROM pragma_trusted_schema)=0", [], |r| r.get(0))?;
    safe.then_some(()).ok_or(DB)
}

fn verify(c: &Connection) -> Result<()> {
    let version: i64 = c.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    let app: i64 = c.query_row("PRAGMA application_id", [], |r| r.get(0))?;
    if version != 1 || app != APPLICATION {
        return Err(DB);
    }
    // v1 is the sole accepted schema. In particular, do not adopt an existing
    // empty, future, or foreign file, or run an unreviewed schema migration.
    let mut expected: Vec<_> = SCHEMA.split_terminator(';').map(str::trim)
        .filter(|s| !s.is_empty()).collect();
    let mut stmt = c.prepare("SELECT sql FROM sqlite_schema WHERE sql IS NOT NULL
        AND name <> 'sqlite_sequence'")?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let text = row.get_ref(0)?.as_str().map_err(|_| DB)?;
        let pos = expected.iter().position(|&sql| sql == text).ok_or(DB)?;
        expected.swap_remove(pos);
    }
    if !expected.is_empty()
        || c.query_row("PRAGMA integrity_check(1)", [], |r| r.get::<_, String>(0))? != "ok"
        || c.prepare("PRAGMA foreign_key_check")?.exists([])?
        || c.prepare("SELECT 1 FROM scope s JOIN generation g ON s.current=g.id
            WHERE g.owner<>s.id OR g.finished IS NULL OR g.coverage IS NULL")?.exists([])?
    {
        return Err(DB);
    }
    Ok(())
}

fn initialize(c: &mut Connection, schema: &str) -> Result<()> {
    let tx = c.transaction()?;
    tx.execute_batch(schema)?;
    tx.pragma_update(None, "application_id", APPLICATION)?;
    tx.pragma_update(None, "user_version", 1)?;
    verify(&tx)?;
    tx.commit()?;
    Ok(())
}

impl Store {
    pub fn open(path: PathBuf) -> Result<Self> {
        private::standard_user()?;
        let dir = Directory::open(path)?;
        let existing = dir.check()?;
        let pin = if existing { Some(dir.pin()?) } else { None };
        let mut flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NOFOLLOW;
        if !existing {
            flags |= OpenFlags::SQLITE_OPEN_CREATE;
        }
        let mut c = Connection::open_with_flags(&dir.database, flags)?;
        let index = match pin { Some(node) => node, None => dir.pin()? };
        if !dir.check()? {
            return Err(DB);
        }
        configure(&c)?;
        if existing {
            verify(&c)?;
        }
        let mode = if existing { "PRAGMA journal_mode" } else { "PRAGMA journal_mode=WAL" };
        if c.query_row(mode, [], |r| r.get::<_, String>(0))? != "wal" {
            return Err(DB);
        }
        c.execute_batch("PRAGMA synchronous=FULL; PRAGMA wal_autocheckpoint=1000;")?;
        if c.query_row("PRAGMA synchronous", [], |r| r.get::<_, i64>(0))? != 2 {
            return Err(DB);
        }
        if !existing {
            initialize(&mut c, SCHEMA)?;
        }
        if !dir.check()? {
            return Err(DB);
        }
        discard_unpublished(&mut c)?;
        Ok(Self { writer: Mutex::new(c), _index: index, dir })
    }

    pub fn writer(&self) -> Result<MutexGuard<'_, Connection>> {
        let writer = self.writer.try_lock().map_err(|_| Error::Busy)?;
        if !self.dir.check()? {
            return Err(DB);
        }
        Ok(writer)
    }

    pub fn reader(&self) -> Result<Connection> {
        private::standard_user()?;
        if !self.dir.check()? { return Err(DB); }
        let c = Connection::open_with_flags(&self.dir.database,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NOFOLLOW)?;
        configure(&c)?;
        c.execute_batch("PRAGMA query_only=ON")?;
        Ok(c)
    }

    pub fn register(&self, s: &Scope) -> Result<(i64, Option<i64>, String)> {
        let c = self.writer()?;
        let root = walk::encode(&s.root);
        let volume = s.volume.to_le_bytes();
        let chain = s.identities.concat();
        let policy = s.policy();
        let keys = params![root, volume, chain, policy];
        c.execute("INSERT INTO scope(root,volume,chain,policy) VALUES(?,?,?,?)
            ON CONFLICT(root,volume,chain,policy) DO NOTHING", keys)?;
        Ok(c.query_row("SELECT id,current,lower(hex(randomblob(16))) FROM scope
            WHERE root=? AND volume=? AND chain=? AND policy=?", keys,
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_initialization_and_future_schema_are_not_adopted() {
        let mut c = Connection::open_in_memory().unwrap();
        configure(&c).unwrap();
        // A transaction with the right version but an unexpected object must
        // roll back completely, including the version and application marker.
        let incompatible = format!("{SCHEMA}\nCREATE TABLE extra(value TEXT) STRICT;");
        assert_eq!(initialize(&mut c,&incompatible),Err(DB));
        for sql in ["PRAGMA user_version","PRAGMA application_id","SELECT count(*) FROM sqlite_schema"] {
            assert_eq!(c.query_row(sql,[],|r| r.get::<_,i64>(0)).unwrap(),0);
        }
        initialize(&mut c,SCHEMA).unwrap();
        c.pragma_update(None,"user_version",99).unwrap();
        assert_eq!(verify(&c),Err(DB));
        assert_eq!(c.query_row("PRAGMA user_version",[],|r| r.get::<_,i64>(0)).unwrap(),99);
    }
}

// Only unreferenced cache generations are eligible. Bounded reclaim avoids a
// second full-generation transaction on the critical publication path.
pub fn discard_unpublished(c: &mut Connection) -> Result<()> {
    while let Some(gen_id) = c.query_row("SELECT id FROM generation g
        WHERE NOT EXISTS(SELECT 1 FROM scope WHERE current=g.id) LIMIT 1", [],
        |r| r.get::<_, i64>(0)).optional()?
    {
        while c.execute("DELETE FROM entry WHERE gen=?1 AND id IN
            (SELECT id FROM entry WHERE gen=?1 LIMIT 256)", [gen_id])? != 0 {}
        c.execute("DELETE FROM generation WHERE id=?", [gen_id])?;
    }
    Ok(())
}

/// Columns shared by detail, incremental validation and the native read gate.
pub fn metadata(row: &Row<'_>, start: usize, volume: u64) -> rusqlite::Result<Metadata> {
    Ok(Metadata {
        volume, id: row.get(start)?, bytes: row.get(start+1)?, allocated: row.get(start+2)?,
        born: row.get(start+3)?, accessed: row.get(start+4)?, written: row.get(start+5)?,
        changed: row.get(start+6)?, flags: row.get(start+7)?, links: row.get(start+8)?,
    })
}

#[derive(Default, Clone, Copy)]
pub struct Counts {
    pub seen: i64,
    pub bytes: u128,
    pub skipped: i64,
    pub errors: i64,
}

impl Counts {
    pub fn coverage(&self) -> &'static str {
        if self.errors == 0 && self.skipped == 0 { "complete" } else { "partial" }
    }
}

pub struct Staging {
    pub id: i64,
    owner: i64,
    prior: Option<i64>,
    complete_before: bool,
    reuse: bool,
    reused: i64,
    pub counts: Counts,
}

impl Staging {
    pub fn begin(c: &mut Connection, owner: i64, hint: Hint) -> Result<Self> {
        discard_unpublished(c)?;
        let (prior, coverage): (Option<i64>, Option<String>) = c.query_row(
            "SELECT current,coverage FROM scope s LEFT JOIN generation g ON g.id=current WHERE s.id=?",
            [owner], |r| Ok((r.get(0)?, r.get(1)?)))?;
        c.execute("INSERT INTO generation(owner) VALUES(?)", [owner])?;
        Ok(Self {
            id: c.last_insert_rowid(), owner, prior, complete_before: coverage.as_deref() == Some("complete"),
            reuse: hint != Hint::Gap, reused: 0, counts: Counts::default(),
        })
    }

    pub fn write(&mut self, tx: &Transaction<'_>, item: &Observation) -> Result<()> {
        self.counts.seen += 1;
        match item {
            Observation::Gap { parent, reason } => {
                self.counts.skipped += 1;
                if !matches!(reason, Error::Excluded | Error::Reparse | Error::Offline) {
                    self.counts.errors += 1;
                }
                let code = serde_json::to_value(reason).map_err(|_| DB)?;
                tx.prepare("INSERT INTO gap VALUES(?,?,?,1) ON CONFLICT(gen,parent,reason)
                    DO UPDATE SET count=count+1")?.execute(params![self.id,parent,code.as_str().ok_or(DB)?])?;
                Ok(())
            }
            Observation::Entry(entry) => self.insert(tx, entry),
        }
    }

    fn insert(&mut self, c: &Connection, e: &Entry) -> Result<()> {
        let m = &e.meta;
        if !m.directory() {
            self.counts.bytes += m.bytes as u128;
        }
        let path = walk::encode(&e.path);
        let same = if let Some(prior) = self.prior {
            c.prepare("SELECT id,object,bytes,allocated,born,accessed,written,changed,flags,links
                FROM entry WHERE gen=? AND path=?")?
                .query_row(params![prior, path], |r| Ok((r.get::<_, i64>(0)?, metadata(r, 1, m.volume)?)))
                .optional()?
        } else { None };
        let mut previous = None;
        let mut delta = if self.prior.is_some() && !self.complete_before { "observed" } else { "added" };
        if let Some((id, old)) = same {
            previous = Some(id);
            delta = "changed";
            if m.fresh(&old) {
                delta = "unchanged";
                if self.reuse {
                    // The current handle supplied the full freshness tuple. Access
                    // time is observational, never used to authorize reuse.
                    let n = c.prepare("INSERT INTO entry SELECT ?,?,?,path,name,object,
                        bytes,allocated,born,?,written,changed,flags,links,directory,'unchanged',id
                        FROM entry WHERE gen=? AND id=?")?
                        .execute(params![self.id,e.id,e.parent,m.accessed,self.prior,id])?;
                    if n != 1 { return Err(DB); }
                    self.reused += 1;
                    return Ok(());
                }
            }
        } else if self.complete_before && m.born > 0 && (m.links == 1 || m.directory()) {
            // Never promote a multiply linked or ambiguous identity to a move.
            previous = c.prepare("SELECT min(id) FROM entry
                WHERE gen=? AND object=? AND born=? AND directory=? AND (links=1 OR directory=1)
                HAVING count(*)=1")?.query_row(params![self.prior,m.id,m.born,m.directory()],
                    |r| r.get(0)).optional()?;
            if previous.is_some() {
                delta = "moved";
            }
        }
        let name = walk::encode(e.path.rsplit(|&u| u == crate::nt::SLASH).next().ok_or(DB)?);
        c.prepare("INSERT INTO entry VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)")?
            .execute(params![self.id,e.id,e.parent,path,name,m.id,m.bytes,m.allocated,m.born,
                m.accessed,m.written,m.changed,m.flags,m.links,m.directory(),delta,previous])?;
        Ok(())
    }

    /// Prepare a switch inside the caller's uncommitted transaction. Its final
    /// COMMIT shares the cancellation linearization point with the job state.
    pub fn finish(&self, tx: &Transaction<'_>) -> Result<()> {
        let n = self.counts;
        let removed: Option<i64> = if n.skipped == 0 && self.complete_before {
            Some(tx.query_row("SELECT count(*) FROM entry old WHERE gen=? AND NOT EXISTS
                (SELECT 1 FROM entry new WHERE new.gen=? AND new.previous=old.id)",
                params![self.prior,self.id], |r| r.get(0))?)
        } else { None };
        tx.execute("UPDATE generation SET finished=unixepoch(),coverage=?,seen=?,bytes=?,
            skipped=?,errors=?,removed=?,reused=? WHERE id=? AND finished IS NULL",
            params![n.coverage(),n.seen,n.bytes.to_string(),n.skipped,n.errors,removed,self.reused,self.id])?;
        if tx.execute("UPDATE scope SET current=? WHERE id=? AND current IS ?",
            params![self.id,self.owner,self.prior])? != 1
        {
            return Err(DB);
        }
        Ok(())
    }
}
