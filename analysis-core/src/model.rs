use alloc::boxed::Box;
use core::sync::atomic::{AtomicBool, Ordering};

pub const SCHEMA: u16 = 1;
pub const RULES: u32 = 1;
pub type EntryId = u64;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    UnsupportedVersion,
    InvalidEntry,
    InvalidTree,
    Capacity,
    Overflow,
    Cancelled,
    InvalidPage,
    Stale,
    InvalidPair,
    InRecovery,
}

/// One token per invocation. A final check commits a result to the caller.
#[derive(Default)]
pub struct Cancellation(AtomicBool);

impl Cancellation {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }

    pub(crate) fn check(&self) -> Result<(), Error> {
        if self.0.load(Ordering::Acquire) {
            Err(Error::Cancelled)
        } else {
            Ok(())
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Coverage {
    Complete,
    Partial,
}

/// Times in this contract are synthetic whole seconds on the same fixed clock.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AnalysisInputV1 {
    pub schema: u16,
    pub scope: u64,
    pub generation: u64,
    pub rule_version: u32,
    pub evaluated_at: u64,
    pub coverage: Coverage,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Object {
    pub volume: u64,
    pub file: u128,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Identity {
    Reliable(Object),
    Unreliable(Object),
    Missing,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Availability {
    Available,
    Denied,
    Locked,
    Disconnected,
    Placeholder,
    Changed,
    Missing,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Category {
    Temporary,
    Backup,
    Log,
    Document,
    Media,
    Archive,
    Program,
    Other,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Metadata {
    pub logical: Option<u64>,
    pub allocated: Option<u64>,
    pub links: Option<u32>,
    pub created: Option<u64>,
    pub modified: Option<u64>,
    pub changed: Option<u64>,
    pub shared_allocation: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Node {
    Folder,
    File { metadata: Metadata, hint: Option<Category> },
}

pub mod attributes {
    pub const READ_ONLY: u32 = 0x1;
    pub const HIDDEN: u32 = 0x2;
    pub const SYSTEM: u32 = 0x4;
    pub const DIRECTORY: u32 = 0x10;
    pub const ARCHIVE: u32 = 0x20;
    pub const NORMAL: u32 = 0x80;
    pub const TEMPORARY: u32 = 0x100;
    pub const SPARSE: u32 = 0x200;
    pub const REPARSE: u32 = 0x400;
    pub const COMPRESSED: u32 = 0x800;
    pub const OFFLINE: u32 = 0x1000;
    pub const ENCRYPTED: u32 = 0x4000;
    pub const RECALL_ON_OPEN: u32 = 0x40000;
    pub const RECALL_ON_DATA_ACCESS: u32 = 0x400000;
}

/// A single native component. `None` parent denotes a child of the scoped root.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Entry {
    pub id: EntryId,
    pub parent: Option<EntryId>,
    pub name: Box<[u16]>,
    pub node: Node,
    pub identity: Identity,
    pub attributes: u32,
    pub availability: Availability,
    pub coverage: Coverage,
    pub managed: bool,
    pub protected: bool,
    pub in_recovery: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Issue {
    PartialCoverage,
    Unavailable,
    Managed,
    Protected,
    Recovery,
    Identity,
    Freshness,
    UnknownSize,
    UnknownAllocation,
    SpecialAllocation,
    LinkCount,
    MultipleLinks,
    Conflict,
    AmbiguousType,
    UnknownAttributes,
    AmbiguousName,
}

/// Preserve simultaneous reasons even when a higher-priority rule wins.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Issues(u32);

impl Issues {
    pub fn has(self, issue: Issue) -> bool {
        self.0 & (1 << issue as u32) != 0
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub(crate) fn insert(&mut self, issue: Issue) {
        self.0 |= 1 << issue as u32;
    }

    pub(crate) fn merge(&mut self, other: Self) {
        self.0 |= other.0;
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Risk {
    Low,
    Medium,
    High,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Confidence {
    Limited,
    Moderate,
    Strong,
}

/// Stable explanation codes within a rule version.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Rule {
    Managed,
    InRecovery,
    Protected,
    Uncertain,
    OldTemporary,
    LargeFile,
    Ordinary,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Suggestion {
    Keep,
    WindowsTools,
    Investigate,
    Review,
    ReviewLarge,
    ReviewAge,
    VerifyCandidate,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision {
    Pending,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Execution {
    Disabled,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Candidate {
    None,
    Unverified { size: u64, distinct_objects: u32 },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Finding {
    pub input: AnalysisInputV1,
    pub entry_id: EntryId,
    pub category: Category,
    pub age_seconds: Option<u64>,
    pub coverage: Coverage,
    pub issues: Issues,
    pub candidate: Candidate,
    pub rule: Rule,
    pub risk: Risk,
    pub confidence: Confidence,
    pub suggestion: Suggestion,
    pub decision: Decision,
    pub execution: Execution,
}
