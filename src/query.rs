//! Logical IPC v1, scoped to a native Session. No path-taking command, SQL
//! bridge, content transport, renderer registration or privileged command.
use crate::{Error, Hint, Result, Session, generation, jobs, store, walk};
use rusqlite::{Connection, OptionalExtension, params, types::Value as SqlValue};
use serde::{Deserialize, de::{DeserializeOwned, IgnoredAny}};
use serde_json::{Value, json};
use std::{collections::VecDeque, sync::Arc};

const REQUEST: usize = 64 * 1024;
const REPLY: usize = 512 * 1024;
const INVALID: Error = Error::InvalidRequest;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Envelope<T> {
    v: u8,
    request_id: String,
    op: String,
    args: T,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Start {
    scope_id: String,
    preferences_rev: String,
    #[serde(default)]
    hint: Hint,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct JobId {
    job_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Snapshot {
    scope_id: String,
    generation: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Detail {
    scope_id: String,
    generation: String,
    item_id: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Sort {
    #[default]
    Name,
    Size,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Filter {
    #[default]
    All,
    Files,
    Directories,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Page {
    scope_id: String,
    generation: String,
    #[serde(default)]
    filter: Filter,
    #[serde(default)]
    sort: Sort,
    parent_id: Option<String>,
    cursor: Option<String>,
    limit: Option<usize>,
}

#[derive(Clone, PartialEq, Eq)]
struct Binding {
    generation: i64,
    filter: Filter,
    sort: Sort,
    parent: Option<i64>,
    limit: usize,
}

pub(crate) struct Cursor {
    binding: Binding,
    key: SqlValue,
    last: i64,
}
pub(crate) type Cursors = VecDeque<(String, Cursor)>;

fn args<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    serde_json::from_slice::<Envelope<T>>(bytes).map(|r| r.args).map_err(|_| INVALID)
}

fn item(g: i64, id: i64) -> String {
    format!("i{g:x}-{id:x}")
}

pub fn item_number(g: i64, token: &str) -> Result<i64> {
    let id = token.strip_prefix(&format!("i{g:x}-")).and_then(|s| i64::from_str_radix(s, 16).ok())
        .filter(|&id| id >= 0).ok_or(Error::StaleCursor)?;
    if item(g, id) != token { return Err(INVALID); }
    Ok(id)
}

pub fn current(c: &Connection, owner: i64, requested: &str) -> Result<(i64, String)> {
    let (id, coverage) = c.query_row("SELECT g.id,g.coverage FROM scope s JOIN generation g
        ON g.id=s.current AND g.owner=s.id WHERE s.id=?", [owner],
        |r| Ok((r.get::<_, i64>(0)?,r.get::<_, String>(1)?)))
        .optional()?.ok_or(Error::StaleCursor)?;
    if generation(id) != requested {
        return Err(Error::StaleCursor);
    }
    Ok((id, coverage))
}

impl Session {
    /// A bounded JSON request/reply contract for the authenticated native host.
    pub async fn request(self: &Arc<Self>, bytes: &[u8]) -> Vec<u8> {
        let mut id = String::new();
        let result = if bytes.len() > REQUEST {
            Err(Error::TooLarge)
        } else {
            match serde_json::from_slice::<Envelope<IgnoredAny>>(bytes) {
                Ok(h) if h.v == 1 && !h.request_id.is_empty() && h.request_id.len() <= 64
                    && h.request_id.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_')) => {
                    id = h.request_id;
                    self.dispatch(&h.op, bytes).await
                }
                _ => Err(INVALID),
            }
        };
        let error = match result {
            Ok(data) => {
                let reply = json!({"v":1,"requestId":id,"ok":true,"data":data});
                let encoded = serde_json::to_vec(&reply).unwrap();
                if encoded.len() <= REPLY { return encoded; }
                Error::TooLarge
            }
            Err(error) => error,
        };
        serde_json::to_vec(&json!({
            "v":1,"requestId":id,"ok":false,
            "error":{"code":error,"retryable":matches!(error,Error::Busy|Error::Locked),
                "correlationId":self.token('e')}
        })).unwrap()
    }

    async fn dispatch(self: &Arc<Self>, op: &str, bytes: &[u8]) -> Result<Value> {
        match op {
            "scan.start" => {
                let a: Start = args(bytes)?;
                self.authorize(&a.scope_id)?;
                Ok(json!({"jobId":self.start(&a.preferences_rev,a.hint)?}))
            }
            "scan.cancel" => Ok(json!(self.cancel(&args::<JobId>(bytes)?.job_id)?)),
            "scan.status" => Ok(json!(self.status(&args::<JobId>(bytes)?.job_id)?)),
            "index.page" => {
                let a: Page = args(bytes)?;
                self.authorize(&a.scope_id)?;
                if !(1..=250).contains(&a.limit.unwrap_or(100)) { return Err(INVALID); }
                self.read_query(move |s,c| s.page(c,a)).await
            }
            "index.detail" => {
                let a: Detail = args(bytes)?;
                self.authorize(&a.scope_id)?;
                self.read_query(move |s,c| s.detail(c,a)).await
            }
            "storage.summary" => {
                let a: Snapshot = args(bytes)?;
                self.authorize(&a.scope_id)?;
                self.read_query(move |s,c| s.summary(c,&a.generation)).await
            }
            _ => Err(Error::Forbidden),
        }
    }

    fn authorize(&self, scope: &str) -> Result<()> {
        (scope == self.id).then_some(()).ok_or(Error::Forbidden)
    }

    async fn read_query(
        self: &Arc<Self>, f: impl FnOnce(&Session, &Connection) -> Result<Value> + Send + 'static,
    ) -> Result<Value> {
        let slot = jobs::QUERIES.try_acquire().map_err(|_| Error::Busy)?;
        let session = self.clone();
        tokio::task::spawn_blocking(move || {
            let _slot = slot;
            let mut c = session.engine.store.reader()?;
            let tx = c.transaction()?;
            let value = f(&session, &tx)?;
            tx.commit()?;
            Ok(value)
        }).await?
    }

    fn page(&self, c: &Connection, a: Page) -> Result<Value> {
        let (g, coverage) = current(c, self.owner, &a.generation)?;
        let limit = a.limit.unwrap_or(100);
        let parent = a.parent_id.as_deref().map(|s| item_number(g,s)).transpose()?;
        let binding = Binding { generation:g, filter:a.filter, sort:a.sort, parent, limit };
        let (key, last) = if let Some(token) = a.cursor {
            let cursors = self.cursors.lock().unwrap();
            let (_, cursor) = cursors.iter().find(|(id,p)| *id == token && p.binding == binding)
                .ok_or(Error::StaleCursor)?;
            (cursor.key.clone(), cursor.last)
        } else {
            (match a.sort {
                Sort::Name => SqlValue::Blob(Vec::new()),
                Sort::Size => SqlValue::Integer(-1),
            }, 0)
        };
        let sort = match a.sort { Sort::Name => "name", Sort::Size => "bytes" };
        let filter = match a.filter { Filter::All => None, Filter::Files => Some(false),
            Filter::Directories => Some(true) };
        // The only interpolation is an allowlisted column, never caller text.
        let sql = format!("SELECT id,parent,name,directory,bytes,delta,{sort},
            EXISTS(SELECT 1 FROM gap WHERE gen=e.gen AND parent=e.id)
            FROM entry e WHERE gen=?1 AND ({sort},id)>(?2,?3)
            AND (?4 IS NULL OR directory=?4) AND (?5 IS NULL OR parent=?5)
            ORDER BY {sort},id LIMIT ?6");
        let mut stmt = c.prepare(&sql)?;
        let mut rows = stmt.query(params![g,key,last,filter,parent,(limit+1) as i64])?;
        let mut data = Vec::new();
        let mut used = 2048; // envelope, job-independent IDs, cursor, metadata
        let mut position = None;
        let mut more = false;
        while let Some(row) = rows.next()? {
            if data.len() == limit { more = true; break; }
            let name = walk::decode(&row.get::<_,Vec<u8>>(2)?)?;
            let id = row.get(0)?;
            let directory: bool = row.get(3)?;
            let value = json!({
                "itemId":item(g,id), "parentId":item(g,row.get(1)?),
                "name":String::from_utf16_lossy(&name), "nameUtf16":name,
                "kind":if directory {"directory"} else {"file"},
                "bytes":row.get::<_,i64>(4)?.to_string(), "change":row.get::<_,String>(5)?,
                "availability":if row.get::<_,bool>(7)? {"partial"} else {"available"}
            });
            used += serde_json::to_vec(&value).map_err(|_| INVALID)?.len() + 1;
            if used > REPLY { more = true; break; }
            data.push(value);
            position = Some((row.get::<_,SqlValue>(6)?,id));
        }
        let next = if more {
            let (key,last) = position.ok_or(Error::TooLarge)?;
            let token = self.token('c');
            let mut cursors = self.cursors.lock().unwrap();
            if cursors.len() == 32 { cursors.pop_front(); }
            cursors.push_back((token.clone(), Cursor { binding,key,last }));
            Some(token)
        } else { None };
        Ok(json!({"generation":a.generation,"coverage":coverage,"rows":data,
            "rootId":item(g,0),"nextCursor":next}))
    }

    fn detail(&self, c: &Connection, a: Detail) -> Result<Value> {
        let (g, coverage) = current(c, self.owner, &a.generation)?;
        let id = item_number(g, &a.item_id)?;
        let (parent, path, delta, m) = c.query_row("SELECT parent,path,delta,object,bytes,allocated,
            born,accessed,written,changed,flags,links FROM entry WHERE gen=? AND id=?", [g,id],
            |r| Ok((r.get(0)?,r.get::<_,Vec<u8>>(1)?,r.get::<_,String>(2)?,
                store::metadata(r,3,self.scope.volume)?))).optional()?.ok_or(Error::Missing)?;
        let mut full = self.scope.root.clone();
        full.push(crate::nt::SLASH);
        full.extend(walk::decode(&path)?);
        let object: String = m.id.iter().map(|b| format!("{b:02x}")).collect();
        let gaps = gaps(c,g,Some(id))?;
        Ok(json!({
            "itemId":a.item_id,"generation":a.generation,"parentId":item(g,parent),
            "path":String::from_utf16_lossy(&full),"pathUtf16":full,
            "volume":m.volume.to_string(),"objectId":object,"links":m.links.to_string(),
            "kind":if m.directory() {"directory"} else {"file"},"attributes":m.flags,
            "bytes":m.bytes.to_string(),"allocatedBytes":m.allocated.to_string(),
            "created":m.born.to_string(),"lastAccess":m.accessed.to_string(),
            "lastWrite":m.written.to_string(),"changed":m.changed.to_string(),
            "change":delta,"coverage":coverage,"gaps":gaps,
            "availability":if gaps.is_empty() {"available"} else {"partial"}
        }))
    }

    fn summary(&self, c: &Connection, requested: &str) -> Result<Value> {
        let (g, coverage) = current(c, self.owner, requested)?;
        let mut value = c.query_row("SELECT seen,bytes,skipped,errors,removed,reused
            FROM generation WHERE id=?", [g], |r| Ok(json!({
                "generation":requested,"coverage":coverage,"rootId":item(g,0),
                "seen":r.get::<_,i64>(0)?.to_string(),"bytes":r.get::<_,String>(1)?,
                "skipped":r.get::<_,i64>(2)?.to_string(),"errors":r.get::<_,i64>(3)?.to_string(),
                "removed":r.get::<_,Option<i64>>(4)?.map(|v| v.to_string()),
                "reused":r.get::<_,i64>(5)?.to_string()
            })))?;
        let mut by_change = json!({});
        let mut stmt = c.prepare("SELECT delta,count(*) FROM entry WHERE gen=? GROUP BY delta")?;
        let mut rows = stmt.query([g])?;
        while let Some(r) = rows.next()? {
            by_change[r.get::<_,String>(0)?] = json!(r.get::<_,i64>(1)?.to_string());
        }
        value["changes"] = by_change;
        value["gaps"] = json!(gaps(c,g,None)?);
        Ok(value)
    }
}

fn gaps(c: &Connection, g: i64, parent: Option<i64>) -> Result<Vec<Value>> {
    let mut stmt = c.prepare("SELECT reason,sum(count) FROM gap WHERE gen=?1
        AND (?2 IS NULL OR parent=?2) GROUP BY reason")?;
    let mut rows = stmt.query(params![g,parent])?;
    let mut data = Vec::new();
    while let Some(r) = rows.next()? {
        data.push(json!({"code":r.get::<_,String>(0)?,"count":r.get::<_,i64>(1)?.to_string()}));
    }
    Ok(data)
}
