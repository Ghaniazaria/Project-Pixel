//! Native-only Phase 03 library. The host owns selections and per-caller sessions.
#![deny(unsafe_op_in_unsafe_fn)]

#[cfg(not(all(windows, target_arch = "x86_64", target_env = "msvc")))]
compile_error!("The verified filesystem boundary requires Windows x64 MSVC");

mod jobs;
mod model;
mod nt;
mod private;
mod query;
mod reader;
mod store;
mod walk;
#[cfg(test)]
mod tests;
pub use jobs::Events;
pub use model::*;
pub use reader::ReadCancel;

use std::{
    path::PathBuf,
    sync::{Arc, Mutex, atomic::{AtomicU64, Ordering}},
};
use tokio::sync::{Semaphore, SemaphorePermit};

static INSTANCE: Semaphore = Semaphore::const_new(1);
static NEXT: AtomicU64 = AtomicU64::new(1);

fn generation(id: i64) -> String {
    format!("g{id:x}")
}

/// Host-only bootstrap. One database and one writer for this application.
/// Call from a Tokio runtime; keep the runtime alive through job drain.
pub struct Engine {
    store: store::Store,
    _instance: SemaphorePermit<'static>,
}

impl Engine {
    pub async fn open(directory: PathBuf) -> Result<Arc<Self>> {
        let permit = INSTANCE.try_acquire().map_err(|_| Error::Busy)?;
        tokio::task::spawn_blocking(move || {
            Ok(Arc::new(Self { store: store::Store::open(directory)?, _instance: permit }))
        }).await?
    }

    /// Call only after the trusted host has authenticated the caller and
    /// obtained its explicit folder selection. Keep the session per caller.
    pub async fn select(self: &Arc<Self>, root: PathBuf, prefs: Preferences) -> Result<Arc<Session>> {
        let engine = self.clone();
        let source = jobs::SOURCE.try_acquire().map_err(|_| Error::Busy)?;
        tokio::task::spawn_blocking(move || {
            let _source = source;
            let scope = walk::Scope::select(&root, &engine.store.dir.path, prefs)?;
            let (owner, current, id) = engine.store.register(&scope)?;
            Ok(Arc::new(Session {
                engine, owner, id, scope: Arc::new(scope), initial: current.map(generation),
                last: Mutex::new(None), cursors: Default::default(),
            }))
        }).await?
    }
}

/// The native session, not a client-supplied user/window ID, conveys authority.
/// The host drops this object on caller close. No lookup by scope token exists.
pub struct Session {
    engine: Arc<Engine>,
    scope: Arc<walk::Scope>,
    owner: i64,
    id: String,
    initial: Option<String>,
    last: Mutex<Option<Arc<jobs::Job>>>,
    cursors: Mutex<query::Cursors>,
}

impl Session {
    pub fn scope_id(&self) -> &str { &self.id }

    pub fn initial_generation(&self) -> Option<&str> { self.initial.as_deref() }

    fn token(&self, prefix: char) -> String {
        format!("{prefix}{}-{:x}", self.id, NEXT.fetch_add(1, Ordering::Relaxed))
    }

    fn job(&self, id: &str) -> Result<Arc<jobs::Job>> {
        self.last.lock().unwrap().as_ref()
            .filter(|j| j.id == id).cloned().ok_or(Error::Forbidden)
    }

    pub fn events(&self, job_id: &str) -> Result<Events> {
        Ok(self.job(job_id)?.subscribe())
    }

    pub fn status(&self, job_id: &str) -> Result<Progress> {
        Ok(self.job(job_id)?.status())
    }

    pub fn cancel(&self, job_id: &str) -> Result<Progress> {
        Ok(self.job(job_id)?.cancel())
    }

    pub fn start(&self, revision: &str, hint: Hint) -> Result<String> {
        if revision != self.scope.revision.to_string() {
            return Err(Error::Forbidden);
        }
        tokio::runtime::Handle::try_current().map_err(|_| Error::Io)?;
        let scan = jobs::ACCESS.try_write().map_err(|_| Error::Busy)?;
        let source = jobs::SOURCE.try_acquire().map_err(|_| Error::Busy)?;
        let id = self.token('j');
        let job = Arc::new(jobs::Job::new(id.clone()));
        *self.last.lock().unwrap() = Some(job.clone());
        job.launch(self.engine.clone(), self.scope.clone(), self.owner, hint, scan, source);
        Ok(id)
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if let Some(job) = self.last.lock().unwrap().as_ref() {
            job.cancel();
        }
    }
}
