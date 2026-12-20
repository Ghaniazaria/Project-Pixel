use super::*;
use serde_json::{json, Value};
use std::{
    fs,
    os::windows::{ffi::{OsStrExt, OsStringExt}, fs::{MetadataExt, OpenOptionsExt}},
    path::PathBuf,
    sync::{mpsc, atomic::AtomicBool},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

type Hook = dyn Fn(&str) -> Result<()> + Send + Sync;

#[derive(Default)]
pub(crate) struct Probe {
    pub(crate) hook: Option<Box<Hook>>,
    pub(crate) batches: Mutex<Vec<(usize,usize)>>,
}

impl Probe {
    pub fn at(&self, site: &str) -> Result<()> {
        self.hook.as_ref().map_or(Ok(()), |hook| hook(site))
    }

    pub fn batch(&self, rows: usize, bytes: usize) {
        self.batches.lock().unwrap().push((rows,bytes));
    }
}

// Serialize tests that own application-global capacities, even when the test
// runner uses more than one test thread.
static EXCLUSIVE: Mutex<()> = Mutex::new(());
fn runtime(test: impl Future<Output = ()>) {
    let _exclusive = EXCLUSIVE.lock().unwrap_or_else(|p| p.into_inner());
    tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap().block_on(test);
}

async fn call(s: &Arc<Session>, op: &str, args: Value) -> Value {
    let input = json!({"v":1,"op":op,"requestId":"t1","args":args});
    let reply = s.request(&serde_json::to_vec(&input).unwrap()).await;
    assert!(reply.len() <= 512 * 1024);
    let v: Value = serde_json::from_slice(&reply).unwrap();
    assert_eq!(v["requestId"],"t1");
    if v["ok"] == true { v["data"].clone() } else { v["error"].clone() }
}

async fn terminal(s: &Session, id: &str) -> Progress {
    let mut events = s.events(id).unwrap();
    tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            let event = events.next().await.unwrap();
            if event.stage.terminal() { return event; }
        }
    }).await.expect("job drain")
}

async fn scan(s: &Session, hint: Hint) -> String {
    let job = s.start("0",hint).unwrap();
    let p = terminal(s,&job).await;
    assert_eq!(p.stage,Stage::Completed,"{p:?}");
    assert_eq!(s.cancel(&job).unwrap().stage, Stage::Completed);
    p.generation.unwrap()
}

fn snapshot(s: &Session, g: &str) -> Value {
    json!({"scopeId":s.scope_id(),"generation":g})
}

fn controlled(s: &Session, hook: Box<Hook>) -> Arc<jobs::Job> {
    let mut job = jobs::Job::new(s.token('j'));
    job.probe.hook = Some(hook);
    let job = Arc::new(job);
    *s.last.lock().unwrap() = Some(job.clone());
    job.clone().launch(s.engine.clone(),s.scope.clone(),s.owner,Hint::Refresh,
        jobs::ACCESS.try_write().unwrap(), jobs::SOURCE.try_acquire().unwrap());
    job
}

// The harness only creates new inputs inside the approved lab. Never overwrite
// an earlier case, clean up, change ACLs, or fall back to a real profile.
pub(crate) fn fixture(label: &str) -> (PathBuf, PathBuf) {
    private::standard_user().unwrap();
    let cases = PathBuf::from(std::env::var_os("PE03_CASES").expect("isolated lab required"));
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap());
    assert_eq!(cases, local.join(r"Temp\opencode\pe03-core\cases"));
    for dir in cases.ancestors() {
        let info = fs::symlink_metadata(dir).unwrap();
        assert!(info.is_dir());
        nt::safe_attributes(info.file_attributes(), 0).unwrap();
    }
    let serial = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let case = cases.join(format!("{label}-{serial}"));
    fs::create_dir(&case).unwrap();
    let root = case.join("source");
    let store = case.join("PixelEraIndex");
    fs::create_dir(&root).unwrap();
    fs::create_dir(&store).unwrap();
    (root, store)
}

// Test process only. ABI of PROCESS_MEMORY_COUNTERS in SDK 10.0.26100 Psapi.h.
fn memory() -> (usize,usize) {
    use windows::Win32::{Foundation::HANDLE, System::Threading::GetCurrentProcess};
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        size: u32, faults: u32, peak: usize, current: usize, remaining: [usize; 6],
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn K32GetProcessMemoryInfo(process: HANDLE, data: *mut Counters, size: u32) -> i32;
    }
    let size = size_of::<Counters>() as u32;
    let mut counters = Counters { size, ..Default::default() };
    // SAFETY: local live output and this process's pseudo-handle only.
    assert_ne!(unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(),&mut counters,size) },0);
    (counters.current,counters.peak)
}

#[test]
fn native_smoke() {
    let (root, dir) = fixture("smoke");
    fs::write(root.join("雪.bin"), b"synthetic").unwrap();
    let store = store::Store::open(dir).expect("private v1");
    let scope = walk::Scope::select(&root, &store.dir.path, Preferences::default()).expect("select");
    let (owner, prior, _) = store.register(&scope).unwrap();
    assert_eq!(prior, None);
    let mut c = store.writer().unwrap();
    let mut staging = store::Staging::begin(&mut c, owner, Hint::Refresh).unwrap();
    let tx = c.transaction().unwrap();
    walk::traverse(&scope, || Ok(()), |item| staging.write(&tx, &item)).unwrap();
    assert_eq!(staging.counts.errors, 0);
    assert_eq!(staging.counts.seen, 1);
    assert_eq!(staging.counts.bytes, 9);
    staging.finish(&tx).unwrap();
    tx.commit().unwrap();
    assert!(store.dir.check().unwrap());
    let read = store.reader().unwrap();
    assert_eq!(read.query_row("SELECT count(*) FROM entry", [], |r| r.get::<_, i64>(0)).unwrap(), 1);
}

#[test]
fn native_names_gaps_and_owner_boundary() {
    runtime(async {
        let (root,dir) = fixture("names");
        let mut folder = root.clone();
        for i in 0..8 {
            folder.push(format!("{i}-{}", "雪".repeat(40)));
            fs::create_dir(&folder).unwrap();
        }
        let raw = std::ffi::OsString::from_wide(&[0xd800, 65, 0xdc00, 46, 120]);
        let file = folder.join(raw);
        fs::write(&file, b"two").unwrap();
        fs::hard_link(&file,root.join("ordinary-name.txt")).unwrap();
        for (name, attr) in [("hidden",nt::HIDDEN), ("system",nt::SYSTEM)] {
            fs::OpenOptions::new().create_new(true).write(true).attributes(attr)
                .open(root.join(name)).unwrap();
        }
        for name in ["Recovery","omit"] {
            fs::create_dir(root.join(name)).unwrap();
            fs::write(root.join(name).join("marker"), b"unavailable").unwrap();
        }
        let e = Engine::open(dir.clone()).await.unwrap();
        assert!(e.select(dir,Preferences::default()).await.is_err());
        assert!(e.select(root.parent().unwrap().to_owned(),Preferences::default()).await.is_err());
        for bad in [r"\\server\share",r"\\?\C:\test",r"C:relative",r"C:\a\..\b",r"C:\a:b"] {
            assert!(e.select(bad.into(),Preferences::default()).await.is_err());
        }
        let prefs = Preferences { exclude:vec!["omit".into()], ..Preferences::default() };
        let s = e.select(root.clone(),prefs.clone()).await.unwrap();
        let other = e.select(root.clone(),prefs).await.unwrap();
        assert!(s.start("01",Hint::Refresh).is_err());
        let j = s.start("0", Hint::Refresh).unwrap();
        assert_eq!(other.cancel(&j).unwrap_err(),Error::Forbidden);
        let p = terminal(&s,&j).await;
        assert_eq!(p.coverage,Some("partial"));
        assert_eq!((p.skipped.as_str(),p.errors.as_str()),("4","0"));
        let g = p.generation.unwrap();
        let mut a = snapshot(&s,&g);
        assert_eq!(call(&other,"index.page",a.clone()).await["code"],"FORBIDDEN");
        a["filter"] = json!("files");
        let page = call(&s,"index.page",a.clone()).await;
        let rows = page["rows"].as_array().unwrap();
        assert_eq!(rows.len(),2);
        assert_ne!(rows[0]["itemId"],rows[1]["itemId"]);
        let mut details = Vec::new();
        for r in rows {
            let mut d = snapshot(&s,&g);
            d["itemId"] = r["itemId"].clone();
            details.push(call(&s,"index.detail",d).await);
        }
        let path = json!(file.as_os_str().encode_wide().collect::<Vec<_>>());
        assert!(details.iter().any(|v| v["pathUtf16"]==path));
        assert_eq!(details[0]["links"],"2");
        assert_eq!(details[0]["objectId"],details[1]["objectId"]);
        assert_eq!(call(&s,"storage.summary",snapshot(&s,&g)).await["removed"],Value::Null);
        let prefs = Preferences { include_hidden:true, include_system:true, ..Default::default() };
        let all = e.select(root,prefs).await.unwrap();
        let all_g = scan(&all,Hint::Gap).await;
        let result = call(&all,"storage.summary",snapshot(&all,&all_g)).await;
        assert_eq!(result["skipped"],"1");
        assert_eq!(result["errors"],"0");
        assert_eq!(fs::read(file).unwrap(), b"two");
        println!("NTFS paths: long={} UTF16 units, unpaired surrogates, 2 links, 4 policy gaps",
            path.as_array().unwrap().len());
    });
}

#[test]
fn read_freshness_lock_and_chunk_cancellation() {
    runtime(async {
        let (root,dir) = fixture("chunks");
        let file = root.join("a.bin");
        let input = vec![37u8; 2*1024*1024+7];
        fs::write(&file,&input).unwrap();
        let e = Engine::open(dir).await.unwrap();
        let s = e.select(root,Preferences::default()).await.unwrap();
        let g = scan(&s,Hint::Refresh).await;
        let page = call(&s,"index.page",snapshot(&s,&g)).await;
        let id = page["rows"][0]["itemId"].as_str().unwrap().to_owned();
        let exclusive = fs::OpenOptions::new().read(true).share_mode(0).open(&file).unwrap();
        let denied = s.read_chunks(g.clone(),id.clone(),ReadCancel::default(), |_| panic!("locked")).await;
        assert_eq!(denied, Err(Error::Locked));
        drop(exclusive);
        let stop = ReadCancel::default();
        let token = stop.clone();
        let first = s.read_chunks(g.clone(),id.clone(),stop, move |bytes| {
            assert_eq!(bytes.len(),1024*1024);
            token.cancel();
            Ok(())
        }).await;
        assert_eq!(first, Err(Error::Cancelled));
        let stop = ReadCancel::default();
        let (notify,ready) = tokio::sync::oneshot::channel();
        let (release,blocked) = mpsc::channel();
        let mut notify = Some(notify);
        let reader = {
            let (s,g,id,stop) = (s.clone(),g.clone(),id.clone(),stop.clone());
            tokio::spawn(async move {
                s.read_chunks(g,id,stop,move |_| {
                    notify.take().unwrap().send(()).unwrap();
                    blocked.recv_timeout(Duration::from_secs(10)).unwrap();
                    Ok(())
                }).await
            })
        };
        ready.await.unwrap();
        assert_eq!(s.start("0",Hint::Refresh),Err(Error::Busy));
        stop.cancel();
        assert!(!reader.is_finished());
        release.send(()).unwrap();
        assert_eq!(reader.await.unwrap(),Err(Error::Cancelled));
        let n = s.read_chunks(g.clone(),id.clone(),ReadCancel::default(),|chunk| {
            assert!(chunk.len() <= 1024*1024 && chunk.iter().all(|&v| v==37));
            Ok(())
        }).await.unwrap();
        assert_eq!(n,input.len() as u64);
        let newer = scan(&s,Hint::Changed).await;
        assert_ne!(newer,g);
        assert_eq!(s.read_chunks(g,id,ReadCancel::default(), |_| panic!("stale")).await,
            Err(Error::StaleCursor));
        assert_eq!(fs::read(file).unwrap(),input);
        println!("NTFS reads: {n} bytes; real sharing denial, cancelled at chunk and blocked sink");
    });
}

#[test]
fn cancel_drain_rollback_and_reopen() {
    runtime(async {
        let (root,dir) = fixture("cancel");
        fs::write(root.join("stable"), b"source").unwrap();
        let engine = Engine::open(dir.clone()).await.unwrap();
        let s = engine.select(root.clone(),Preferences::default()).await.unwrap();
        let saved = scan(&s, Hint::Refresh).await;
        let mut ack = vec![];
        let mut drain = vec![];
        for i in 0..40 {
            let target = ["traverse","write","publish"][i%3];
            let (ready, wait) = tokio::sync::oneshot::channel();
            let (release, blocked) = mpsc::channel();
            let ready = Mutex::new(Some(ready));
            let blocked = Mutex::new(blocked);
            let job = controlled(&s,Box::new(move |site| {
                if site == target && let Some(ready) = ready.lock().unwrap().take() {
                    ready.send(()).unwrap();
                    blocked.lock().unwrap().recv_timeout(Duration::from_secs(10)).unwrap();
                }
                Ok(())
            }));
            tokio::time::timeout(Duration::from_secs(10),wait).await.unwrap().unwrap();
            assert_eq!(s.start("0",Hint::Refresh),Err(Error::Busy));
            let begin = Instant::now();
            let result = s.cancel(&job.id).unwrap();
            ack.push(begin.elapsed());
            assert_eq!(result.stage,Stage::Cancelling);
            assert_eq!(s.status(&job.id).unwrap().outcome,None);
            release.send(()).unwrap();
            let done = terminal(&s,&job.id).await;
            drain.push(begin.elapsed());
            assert_eq!(done.stage,Stage::Cancelled);
            assert!(done.generation.is_none());
            assert_eq!(s.cancel(&job.id).unwrap().seq,done.seq);
        }
        for target in ["traverse","write","publish"] {
            let job = controlled(&s,Box::new(move |site| {
                if site == target { Err(Error::Io) } else { Ok(()) }
            }));
            assert_eq!(terminal(&s,&job.id).await.stage,Stage::Failed);
            let status = call(&s,"storage.summary",snapshot(&s,&saved)).await;
            assert_eq!(status["generation"],saved);
            assert_eq!(status["bytes"],"6");
        }
        let c = engine.store.reader().unwrap();
        assert_eq!(c.query_row("SELECT count(*) FROM generation", [], |r| r.get::<_,i64>(0)).unwrap(),1);
        drop(c);
        // Leave one *unpublished* generation by normal close to exercise startup
        // handling without killing a process or simulating a machine fault.
        {
            let mut c = engine.store.writer().unwrap();
            store::Staging::begin(&mut c,s.owner,Hint::Gap).unwrap();
            let (busy,wal,copied) = c.query_row("PRAGMA wal_checkpoint(FULL)", [],
                |r| Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?,r.get::<_,i64>(2)?))).unwrap();
            assert!(busy == 0 && wal == copied);
            println!("checkpoint frames {copied}/{wal}");
        }
        drop(s);
        drop(engine);
        let engine = Engine::open(dir).await.unwrap();
        let s = engine.select(root,Preferences::default()).await.unwrap();
        assert_eq!(s.initial_generation(),Some(saved.as_str()));
        let c = engine.store.reader().unwrap();
        assert_eq!(c.query_row("SELECT count(*) FROM generation", [], |r| r.get::<_,i64>(0)).unwrap(),1);
        ack.sort();
        drain.sort();
        println!("40 controlled cancel trials: p95 ack {} ns; p95 cancel-through-drain {} ns",
            ack[37].as_nanos(),drain[37].as_nanos());
        assert!(ack[37] <= Duration::from_millis(250));
    });
}

#[test]
fn requests_paging_pressure_and_refresh() {
    runtime(async {
        const N: usize = 4096;
        let (root,dir) = fixture("load");
        for i in 0..N {
            fs::write(root.join(format!("item{i:05}")), [i as u8; 3]).unwrap();
        }
        let engine = Engine::open(dir).await.unwrap();
        let s = engine.select(root.clone(),Preferences::default()).await.unwrap();
        let other = engine.select(root.clone(),Preferences::default()).await.unwrap();
        for bad in [
            r#"{"v":2,"requestId":"t","op":"scan.start","args":{}}"#,
            r#"{"v":1,"requestId":"t","op":"scan.start","args":{"path":"dummy"}}"#,
            r#"{"v":1,"requestId":"t","op":"scan.start","args":{},"x":0}"#,
            r#"{"v":1,"v":1,"requestId":"t","op":"scan.start","args":{}}"#,
            r#"{"v":1,"requestId":"t","op":"file.delete","args":{}}"#,
            r#"{"v":1,"requestId":"t","op":"index.sql","args":{}}"#,
            r#"{"v":1,"requestId":"t","op":"read_chunks","args":{}}"#,
        ] {
            let reply: Value = serde_json::from_slice(&s.request(bad.as_bytes()).await).unwrap();
            assert_eq!(reply["ok"],false);
        }
        let too_big: Value = serde_json::from_slice(&s.request(&vec![32;65537]).await).unwrap();
        assert_eq!(too_big["error"]["code"],"TOO_LARGE");
        let (full,signal) = tokio::sync::oneshot::channel();
        let full = Mutex::new(Some(full));
        let (allow,blocked) = mpsc::channel();
        let blocked = Mutex::new(blocked);
        let paused = AtomicBool::new(false);
        let baseline = memory();
        let begin = Instant::now();
        let job = controlled(&s, Box::new(move |site| {
            if site == "full" && let Some(full) = full.lock().unwrap().take() {
                full.send(()).unwrap();
            }
            if site == "write" && !paused.swap(true,Ordering::SeqCst) {
                blocked.lock().unwrap().recv_timeout(Duration::from_secs(30)).unwrap();
            }
            Ok(())
        }));
        let mut events = job.subscribe();
        tokio::time::timeout(Duration::from_secs(30),signal).await.unwrap().unwrap();
        assert_eq!(job.peak().0,1024);
        assert!(job.peak().1 <= 8*1024*1024);
        let pressure = memory();
        allow.send(()).unwrap();
        let mut count = 0u128;
        let mut seq = 0u64;
        let done = loop {
            let event = events.next().await.unwrap();
            let next = event.seq.parse::<u64>().unwrap();
            assert!(next > seq);
            seq = next;
            assert!(!serde_json::to_string(&event).unwrap().contains("item"));
            if event.stage.terminal() { break event; }
            count += 1;
        };
        let elapsed = begin.elapsed();
        assert!(events.next().await.is_none());
        println!("process working set (current,peak) bytes before={baseline:?} full={pressure:?} after={:?}",
            memory());
        assert!(count <= 1 + elapsed.as_millis()/200);
        assert_eq!(done.stage,Stage::Completed);
        assert_eq!(done.seen,N.to_string());
        assert_eq!(done.coverage,Some("complete"));
        let g = done.generation.unwrap();
        {
            let batches = job.probe.batches.lock().unwrap();
            assert!(batches.iter().all(|&(r,b)| r <= 256 && b <= 1024*1024));
            assert_eq!(batches.iter().map(|b| b.0).sum::<usize>(),N);
            println!("load={N} elapsed={elapsed:?} peak pending rows/bytes={:?} batches={} max={:?} events={count}+terminal seq={seq}",
                job.peak(),batches.len(),batches.iter().max().unwrap());
        }
        let mut a = snapshot(&s,&g);
        let first = call(&s,"index.page",a.clone()).await;
        assert_eq!(first["rows"].as_array().unwrap().len(),100);
        for bad in [0,251] {
            a["limit"] = json!(bad);
            assert_eq!(call(&s,"index.page",a.clone()).await["code"],"INVALID_REQUEST");
        }
        a["limit"] = json!(250);
        a["sort"] = json!("size");
        let mut seen = std::collections::BTreeSet::new();
        let mut pages = 0;
        let mut cursor = Value::Null;
        loop {
            let page = call(&s,"index.page",a.clone()).await;
            let rows = page["rows"].as_array().unwrap();
            assert!(rows.len() <= 250);
            for row in rows {
                assert_eq!(row["bytes"],"3");
                assert!(seen.insert(row["name"].as_str().unwrap().to_string()));
            }
            pages += 1;
            if page["nextCursor"].is_null() { break; }
            cursor = page["nextCursor"].clone();
            a["cursor"] = cursor.clone();
        }
        assert_eq!(pages,17);
        for file in fs::read_dir(&root).unwrap() {
            let f = file.unwrap();
            let name = f.file_name().into_string().unwrap();
            assert!(seen.remove(&name));
            let i: usize = name[4..].parse().unwrap();
            assert_eq!(fs::read(f.path()).unwrap(),[i as u8;3]);
        }
        assert!(seen.is_empty());
        for (field,value) in [("filter",json!("files")),("limit",json!(150)),("sort",json!("name"))] {
            let mut wrong = a.clone();
            wrong[field] = value;
            assert_eq!(call(&s,"index.page",wrong).await["code"],"STALE_CURSOR");
        }
        let mut wrong = a.clone();
        wrong["scopeId"] = json!(other.scope_id());
        assert_eq!(call(&other,"index.page",wrong).await["code"],"STALE_CURSOR");
        let j = call(&s,"scan.start",json!({"scopeId":s.scope_id(),"preferencesRev":"0"})).await;
        let j = j["jobId"].as_str().unwrap();
        let concurrent = call(&s,"index.page",a.clone()).await;
        assert_eq!(concurrent["generation"],g);
        let newer = terminal(&s,j).await.generation.unwrap();
        assert_eq!(call(&s,"index.page",a.clone()).await["code"],"STALE_CURSOR");
        a["generation"] = json!(newer);
        a["cursor"] = cursor;
        assert_eq!(call(&s,"index.page",a).await["code"],"STALE_CURSOR");
        let stats = call(&s,"storage.summary",snapshot(&s,&newer)).await;
        assert_eq!(stats["reused"],N.to_string());
        assert_eq!(stats["removed"],"0");
        let gap = scan(&s,Hint::Gap).await;
        let stats = call(&s,"storage.summary",snapshot(&s,&gap)).await;
        assert_eq!(stats["reused"],"0");
        assert_eq!(stats["changes"]["unchanged"],N.to_string());
        println!("{pages} pages verified against {N} fresh names/contents; reuse={N}, overflow reuse=0");
    });
}

#[test]
fn denied_listings_do_not_dispatch_or_authorize_content() {
    let (root,dir) = fixture("flags");
    let store = store::Store::open(dir).unwrap();
    let prefs = Preferences { exclude: vec!["excluded".into()], ..Default::default() };
    let scope = walk::Scope::select(&root,&store.dir.path,prefs).unwrap();
    let cases = [
        ("cycle",0x410,0xa000000c,Error::Reparse),
        ("junction",0x410,0xa0000003,Error::Reparse),
        ("unknown",0,0x80001337,Error::Reparse),
        ("cloud",0x1000,0,Error::Offline),
        ("onOpen",0x40000,0,Error::Offline),
        ("onData",0x400000,0,Error::Offline),
        ("unpinned",0x100000,0,Error::Offline),
        ("excluded",0x10,0,Error::Excluded),
        ("Recovery",0x10,0,Error::Excluded),
        ("PixelEraIndex",0x10,0,Error::Excluded),
        ("hidden",2,0,Error::Excluded),
        ("system",4,0,Error::Excluded),
        ("..",0x10,0,Error::Unsupported),
        ("file:stream",0,0,Error::Unsupported),
    ];
    for (name,flags,tag,error) in cases {
        let entry = nt::Listed { name:name.encode_utf16().collect(),flags,tag,id:[1;16] };
        let result: Result<()> = scope.open_listed(&entry.name,&entry,1,
            |_| panic!("ineligible listing reached opener"));
        assert_eq!(result,Err(error));
    }
    println!("{} injected ineligible listings: zero opener calls",cases.len());
}

#[test]
fn refuse_unrelated_private_files() {
    let (_,dir) = fixture("refuse");
    fs::write(dir.join("unrelated"),b"marker").unwrap();
    assert!(matches!(store::Store::open(dir.clone()),Err(Error::Forbidden)));
    assert!(!dir.join("index.db").exists());
    assert_eq!(fs::read(dir.join("unrelated")).unwrap(),b"marker");
    let (_,orphan) = fixture("orphan");
    fs::write(orphan.join("index.db-wal"),b"synthetic").unwrap();
    assert!(matches!(store::Store::open(orphan.clone()),Err(Error::StorageUnavailable)));
    assert!(!orphan.join("index.db").exists());
}

// Inject immutable metadata observations instead of changing, renaming or
// removing files on the workstation.
pub(crate) fn observed(id: i64, name: &str, object: u8, stamp: i64, links: u32) -> walk::Observation {
    walk::Observation::Entry(walk::Entry {
        id, parent:0, path:name.encode_utf16().collect(),
        meta: nt::Metadata {
            volume:1,id:[object;16],bytes:17,allocated:4096,born:1,accessed:3,
            written:stamp,changed:stamp,flags:128,links,
        },
    })
}

fn inject(s: &Session, entries: impl IntoIterator<Item=walk::Observation>) -> String {
    let mut c = s.engine.store.writer().unwrap();
    let mut stage = store::Staging::begin(&mut c,s.owner,Hint::Refresh).unwrap();
    for item in entries {
        let tx = c.transaction().unwrap();
        stage.write(&tx,&item).unwrap();
        tx.commit().unwrap();
    }
    let tx = c.transaction().unwrap();
    stage.finish(&tx).unwrap();
    tx.commit().unwrap();
    generation(stage.id)
}

#[test]
fn incremental_evidence_and_failed_listing() {
    runtime(async {
        let (root,dir) = fixture("delta");
        let e = Engine::open(dir).await.unwrap();
        let s = e.select(root,Preferences::default()).await.unwrap();
        inject(&s,[
            observed(1,"same",1,2,1), observed(2,"edit",2,2,1), observed(3,"old",3,2,1),
            observed(4,"removed",4,2,1), observed(5,"alias1",5,2,2), observed(6,"alias2",5,2,2),
        ]);
        let g = inject(&s,[
            observed(1,"same",1,2,1), observed(2,"edit",2,3,1), observed(3,"renamed",3,4,1),
            observed(4,"new",6,2,1), observed(5,"alias1",5,2,2), observed(6,"alias3",5,2,2),
        ]);
        let summary = call(&s,"storage.summary",snapshot(&s,&g)).await;
        assert_eq!(summary["changes"],json!({"unchanged":"2","changed":"1","moved":"1","added":"2"}));
        assert_eq!(summary["removed"],"2");
        assert_eq!(summary["reused"],"2");
        let mut directory = observed(2,"unreadable",7,1,1);
        if let walk::Observation::Entry(ref mut e) = directory { e.meta.flags = nt::DIRECTORY; }
        let mut partial = vec![observed(1,"same",1,2,1),directory];
        for reason in [Error::AccessDenied,Error::Missing,Error::Disconnected,Error::Locked,Error::Unsupported] {
            partial.push(walk::Observation::Gap { parent:2,reason });
        }
        let g = inject(&s,partial);
        let summary = call(&s,"storage.summary",snapshot(&s,&g)).await;
        assert_eq!(summary["coverage"],"partial");
        assert_eq!(summary["errors"],"5");
        assert_eq!(summary["removed"],Value::Null);
        let page = call(&s,"index.page",snapshot(&s,&g)).await;
        let rows = page["rows"].as_array().unwrap();
        assert_eq!(rows.len(),2);
        let gap = rows.iter().find(|r| r["name"]=="unreadable").unwrap();
        assert_eq!(gap["availability"],"partial");
        let mut d = snapshot(&s,&g);
        d["itemId"] = gap["itemId"].clone();
        assert_eq!(call(&s,"index.detail",d).await["gaps"].as_array().unwrap().len(),5);
        let fresh = inject(&s,[observed(1,"same",1,2,1),observed(2,"old",3,4,1)]);
        let stats = call(&s,"storage.summary",snapshot(&s,&fresh)).await;
        assert_eq!(stats["removed"],Value::Null);
        assert_eq!(stats["changes"]["observed"],"1");
        println!("injected deltas: edit, rename, removal, hard-link ambiguity, 5 scoped failures");
    });
}

#[test]
fn byte_limited_reply_and_exact_request_boundary() {
    runtime(async {
        let (root,dir) = fixture("envelope");
        let e = Engine::open(dir).await.unwrap();
        let s = e.select(root,Preferences::default()).await.unwrap();
        let g = inject(&s,(1..=250).map(|i| observed(i,&format!("{}-{i}", "雪".repeat(246)),i as u8,2,1)));
        let mut a = snapshot(&s,&g);
        a["limit"] = json!(250);
        let mut input = serde_json::to_vec(&json!({"v":1,"requestId":"max","op":"index.page","args":a})).unwrap();
        input.resize(65536,32);
        let bytes = s.request(&input).await;
        assert!(bytes.len() <= 512*1024);
        let first: Value = serde_json::from_slice(&bytes).unwrap();
        let count = first["data"]["rows"].as_array().unwrap().len();
        assert!(count > 0 && count < 250);
        a["cursor"] = first["data"]["nextCursor"].clone();
        let rest = call(&s,"index.page",a).await;
        assert_eq!(rest["rows"].as_array().unwrap().len()+count,250);
        assert!(rest["nextCursor"].is_null());
        println!("64 KiB request; first page {} bytes, {count}/250 long rows",bytes.len());
    });
}
