use crate::{
    Engine, Error, Hint, Progress, Result, Stage,
    store::{self, Counts, Staging},
    walk::{self, Observation, Scope},
};
use rusqlite::Connection;
use std::{
    sync::{Arc, Condvar, Mutex, atomic::{AtomicBool, Ordering}, mpsc},
    time::{Duration, Instant},
};
use tokio::sync::{RwLock, RwLockWriteGuard, Semaphore, watch};

// The conservative two-reader global limit also enforces the per-volume cap.
pub static SOURCE: Semaphore = Semaphore::const_new(2);
pub static QUERIES: Semaphore = Semaphore::const_new(2);
pub static ACCESS: RwLock<()> = RwLock::const_new(());
const ROW_LIMIT: usize = 1024;
const BYTE_LIMIT: usize = 8 * 1024 * 1024;
const BATCH_BYTES: usize = 1024 * 1024;
const BATCH_ROWS: usize = 256;
const FLUSH: Duration = Duration::from_millis(100);
const INTERVAL: Duration = Duration::from_millis(200);

/// One coalescing slot per job; a listener cannot retain a watch lock or hold
/// up a cancellation. The terminal state remains available through status.
pub struct Events {
    receiver: watch::Receiver<Progress>,
    finished: bool,
}

impl Events {
    pub async fn next(&mut self) -> Option<Progress> {
        if self.finished { return None; }
        self.receiver.changed().await.ok()?;
        let event = self.receiver.borrow_and_update().clone();
        self.finished = event.stage.terminal();
        Some(event)
    }
}

struct State {
    event: Progress,
    sequence: u64,
    last: Instant,
}

#[derive(Default)]
struct Occupancy {
    rows: usize,
    bytes: usize,
    #[cfg(test)]
    peak: (usize, usize),
}

#[derive(Default)]
struct Budget {
    used: Mutex<Occupancy>,
    room: Condvar,
}

struct Packet {
    item: Observation,
    budget: Arc<Budget>,
}

impl Drop for Packet {
    fn drop(&mut self) {
        let mut used = self.budget.used.lock().unwrap();
        used.rows -= 1;
        used.bytes -= self.item.weight();
        self.budget.room.notify_one();
    }
}

pub(crate) struct Job {
    pub id: String,
    stop: AtomicBool,
    state: Mutex<State>,
    events: watch::Sender<Progress>,
    budget: Arc<Budget>,
    #[cfg(test)]
    pub probe: crate::tests::Probe,
}

impl Job {
    pub fn new(id: String) -> Self {
        let event = Progress {
            v: 1, job_id: id.clone(), seq: "1".into(), stage: Stage::Queued,
            seen: "0".into(), bytes: "0".into(), skipped: "0".into(), errors: "0".into(),
            outcome: None, coverage: None, generation: None, error: None,
        };
        let (events, _) = watch::channel(event.clone());
        Self {
            id, stop: AtomicBool::new(false), events, budget: Arc::default(),
            state: Mutex::new(State { event, sequence: 1, last: Instant::now() }),
            #[cfg(test)]
            probe: Default::default(),
        }
    }

    pub fn subscribe(&self) -> Events {
        let mut receiver = self.events.subscribe();
        receiver.mark_changed();
        Events { receiver, finished: false }
    }

    pub fn status(&self) -> Progress {
        self.state.lock().unwrap().event.clone()
    }

    fn notify(&self, s: &mut State) {
        if s.event.stage.terminal() || s.last.elapsed() >= INTERVAL {
            s.last = Instant::now();
            s.sequence += 1;
            s.event.seq = s.sequence.to_string();
            self.events.send_replace(s.event.clone());
        }
    }

    pub fn cancel(&self) -> Progress {
        let mut s = self.state.lock().unwrap();
        if !s.event.stage.terminal() && s.event.stage != Stage::Cancelling {
            self.stop.store(true, Ordering::Release);
            self.budget.room.notify_all();
            s.event.stage = Stage::Cancelling;
            self.notify(&mut s);
        }
        s.event.clone()
    }

    fn check(&self) -> Result<()> {
        if self.stop.load(Ordering::Acquire) { Err(Error::Cancelled) } else { Ok(()) }
    }

    fn progress(&self, stage: Stage, n: Counts) -> Result<()> {
        let mut s = self.state.lock().unwrap();
        self.check()?;
        s.event.stage = stage;
        s.event.seen = n.seen.to_string();
        s.event.bytes = n.bytes.to_string();
        s.event.skipped = n.skipped.to_string();
        s.event.errors = n.errors.to_string();
        self.notify(&mut s);
        Ok(())
    }

    fn packet(&self, item: Observation) -> Result<Packet> {
        let weight = item.weight();
        if weight > BATCH_BYTES {
            return Err(Error::TooLarge);
        }
        let mut used = self.budget.used.lock().unwrap();
        while used.rows == ROW_LIMIT || used.bytes + weight > BYTE_LIMIT {
            #[cfg(test)]
            self.probe.at("backpressure")?;
            self.check()?;
            used = self.budget.room.wait_timeout(used, Duration::from_millis(20)).unwrap().0;
        }
        self.check()?;
        used.rows += 1;
        used.bytes += weight;
        #[cfg(test)]
        {
            used.peak = (used.peak.0.max(used.rows), used.peak.1.max(used.bytes));
        }
        #[cfg(test)]
        let full = used.rows == ROW_LIMIT;
        drop(used);
        #[cfg(test)]
        if full { self.probe.at("full")?; }
        Ok(Packet { item, budget: self.budget.clone() })
    }

    #[cfg(test)]
    pub fn peak(&self) -> (usize, usize) {
        self.budget.used.lock().unwrap().peak
    }

    fn consume(&self, c: &mut Connection, stage: &mut Staging, rx: mpsc::Receiver<Packet>) -> Result<()> {
        let mut pending = None;
        let mut drained = false;
        while !drained || pending.is_some() {
            self.check()?;
            let first = match pending.take() {
                Some(p) => p,
                None => match rx.recv_timeout(FLUSH) {
                    Ok(p) => p,
                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                },
            };
            let started = Instant::now();
            let tx = c.transaction()?;
            let mut bytes = 0;
            let mut rows = 0;
            let mut packet = first;
            loop {
                self.check()?;
                bytes += packet.item.weight();
                stage.write(&tx, &packet.item)?;
                drop(packet);
                rows += 1;
                #[cfg(test)]
                self.probe.at("write")?;
                if rows == BATCH_ROWS || bytes >= BATCH_BYTES || started.elapsed() >= FLUSH {
                    break;
                }
                match rx.recv_timeout(FLUSH.saturating_sub(started.elapsed())) {
                    Ok(next) if bytes + next.item.weight() > BATCH_BYTES => {
                        pending = Some(next);
                        break;
                    }
                    Ok(next) => packet = next,
                    Err(mpsc::RecvTimeoutError::Timeout) => break,
                    Err(mpsc::RecvTimeoutError::Disconnected) => {
                        drained = true;
                        break;
                    }
                }
            }
            self.check()?;
            tx.commit()?;
            #[cfg(test)]
            self.probe.batch(rows, bytes);
            #[cfg(test)]
            self.probe.at("flush")?;
            self.progress(Stage::Running, stage.counts)?;
        }
        self.check()
    }

    fn pipeline(&self, c: &mut Connection, scope: &Scope, stage: &mut Staging) -> Result<()> {
        let (tx, rx) = mpsc::sync_channel(ROW_LIMIT);
        // A scoped reader cannot outlive the writer job, even on an error.
        // Dropping the receiver wakes a producer blocked behind the writer.
        std::thread::scope(|threads| {
            let reader = threads.spawn(move || {
                walk::traverse(scope, || self.check(), |item| {
                    #[cfg(test)]
                    self.probe.at("traverse")?;
                    tx.send(self.packet(item)?).map_err(|_| Error::Io)
                })
            });
            let write = self.consume(c, stage, rx);
            let read = reader.join().map_err(|_| Error::Io)?;
            write.and(read)
        })
    }

    fn run(&self, engine: &Engine, scope: &Scope, owner: i64, hint: Hint) -> Result<()> {
        self.progress(Stage::Running, Counts::default())?;
        let mut c = engine.store.writer()?;
        let result = (|| {
            let mut stage = Staging::begin(&mut c, owner, hint)?;
            self.pipeline(&mut c, scope, &mut stage)?;
            self.progress(Stage::Publishing, stage.counts)?;
            let _root = scope.reopen()?;
            if !engine.store.dir.check()? {
                return Err(Error::StorageUnavailable);
            }
            let tx = c.transaction()?;
            stage.finish(&tx)?;
            #[cfg(test)]
            self.probe.at("publish")?;
            // The only publication point. Candidate writes and comparisons
            // happen before taking the same lock used by cancel().
            let mut s = self.state.lock().unwrap();
            self.check()?;
            tx.commit()?;
            s.event.stage = Stage::Completed;
            s.event.coverage = Some(stage.counts.coverage());
            s.event.generation = Some(crate::generation(stage.id));
            s.event.outcome = Some(Stage::Completed);
            Ok(())
        })();
        if result.is_err() && engine.store.dir.check()? {
            store::discard_unpublished(&mut c)?;
        }
        result
    }

    pub fn launch(
        self: Arc<Self>, engine: Arc<Engine>, scope: Arc<Scope>, owner: i64, hint: Hint,
        scan: RwLockWriteGuard<'static, ()>, source: tokio::sync::SemaphorePermit<'static>,
    ) {
        tokio::spawn(async move {
            let worker = self.clone();
            let result = tokio::task::spawn_blocking(move || {
                let _permits = (scan, source);
                worker.run(&engine, &scope, owner, hint)
            }).await.map_err(Error::from).and_then(|r| r);
            let mut s = self.state.lock().unwrap();
            if !s.event.stage.terminal() {
                let error = result.err().unwrap_or(Error::Io);
                let cancelled = self.stop.load(Ordering::Acquire) && error == Error::Cancelled;
                s.event.stage = if cancelled { Stage::Cancelled } else { Stage::Failed };
                s.event.outcome = Some(s.event.stage);
                s.event.error = Some(error);
            }
            self.notify(&mut s);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{fixture, observed};

    #[test]
    fn byte_pressure_unblocks_on_cancel() {
        let (full,notice) = mpsc::channel();
        let mut job = Job::new("test".into());
        job.probe.hook = Some(Box::new(move |site| {
            if site == "backpressure" { let _ = full.send(()); }
            Ok(())
        }));
        let job = Arc::new(job);
        let producer = job.clone();
        let task = std::thread::spawn(move || {
            let path = "verylongcomponent\\".repeat(1500);
            let mut held = Vec::new();
            for i in 1..=1024 {
                held.push(producer.packet(observed(i,&path,1,2,1))?);
            }
            Ok(())
        });
        notice.recv_timeout(Duration::from_secs(10)).unwrap();
        let (rows,bytes) = job.peak();
        assert!(rows < 1024 && bytes <= 8*1024*1024 && bytes > 7*1024*1024);
        job.cancel();
        assert_eq!(task.join().unwrap(),Err(Error::Cancelled));
        assert_eq!(job.budget.used.lock().unwrap().bytes,0);
        println!("injected byte backpressure: {bytes} bytes at {rows} entries");
    }

    #[test]
    fn byte_and_idle_flush() {
        let (root,dir) = fixture("batch");
        let store = store::Store::open(dir).unwrap();
        let scope = Scope::select(&root,&store.dir.path,Default::default()).unwrap();
        let (owner,_,_) = store.register(&scope).unwrap();
        let mut c = store.writer().unwrap();
        let mut stage = Staging::begin(&mut c,owner,Hint::Gap).unwrap();
        let mut job = Job::new("batch".into());
        let (flush,notice) = mpsc::channel();
        job.probe.hook = Some(Box::new(move |site| {
            if site=="flush" { let _ = flush.send(Instant::now()); }
            Ok(())
        }));
        let (tx,rx) = mpsc::sync_channel(1024);
        let begin = Instant::now();
        tx.send(job.packet(observed(1,"first",1,1,1)).unwrap()).unwrap();
        let worker = &job;
        let connection: &mut Connection = &mut c;
        std::thread::scope(|threads| {
            let write = threads.spawn(move || worker.consume(connection,&mut stage,rx));
            let elapsed = notice.recv_timeout(Duration::from_secs(5)).unwrap()-begin;
            assert!(elapsed >= FLUSH);
            for i in 2..=100 {
                let path = format!("{}{i}", "longname\\".repeat(2000));
                tx.send(job.packet(observed(i,&path,2,2,1)).unwrap()).unwrap();
            }
            drop(tx);
            write.join().unwrap().unwrap();
            let observed = job.probe.batches.lock().unwrap();
            assert_eq!(observed[0].0,1);
            assert!(observed.iter().all(|b| b.1 <= BATCH_BYTES));
            assert!(observed.iter().any(|b| b.1 > 970_000));
            println!("idle flush observed {elapsed:?} including commit; wide batches {observed:?}");
        });
    }
}
