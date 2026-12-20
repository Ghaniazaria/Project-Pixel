use crate::attributes::*;
use crate::*;

pub const OLD_SECONDS: u64 = 30 * 86_400;
pub const LARGE_BYTES: u64 = 1 << 30;

// ASCII comparisons on a borrowed component never replace its original UTF-16.
fn matches_any(units: &[u16], choices: &[&str]) -> bool {
    choices.iter().any(|s| {
        units.len() == s.len()
            && units.iter().zip(s.bytes()).all(|(&u, b)| {
                u <= 127 && (u as u8).eq_ignore_ascii_case(&b)
            })
    })
}

fn classify(name: &[u16]) -> Category {
    let Some(dot) = name.iter().rposition(|&u| u == b'.' as u16) else {
        return Category::Other;
    };
    if dot == 0 {
        return Category::Other;
    }
    let ext = &name[dot + 1..];
    if matches_any(ext, &["tmp", "temp"]) {
        Category::Temporary
    } else if matches_any(ext, &["bak", "backup"]) {
        Category::Backup
    } else if matches_any(ext, &["log"]) {
        Category::Log
    } else if matches_any(ext, &["txt", "pdf", "doc", "docx", "xlsx", "md", "csv"]) {
        Category::Document
    } else if matches_any(ext, &["mp4", "mp3", "wav", "mkv", "jpg", "jpeg", "png", "gif"]) {
        Category::Media
    } else if matches_any(ext, &["zip", "rar", "7z", "gz", "tar"]) {
        Category::Archive
    } else if matches_any(ext, &["exe", "dll", "sys", "msi", "bat", "cmd", "ps1", "lnk", "scr"]) {
        Category::Program
    } else {
        Category::Other
    }
}

pub(crate) fn context(entry: &Entry) -> Issues {
    let mut issues = Issues::default();
    let flags = entry.attributes;
    if entry.coverage == Coverage::Partial {
        issues.insert(Issue::PartialCoverage);
    }
    if entry.availability != Availability::Available
        || flags & (OFFLINE | REPARSE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS) != 0
    {
        issues.insert(Issue::Unavailable);
    }
    if entry.managed || flags & SYSTEM != 0
        || matches_any(&entry.name, &[
            "windows", "system32", "syswow64", "winsxs", "program files",
            "program files (x86)", "programdata", "$recycle.bin", "system volume information",
        ])
    {
        issues.insert(Issue::Managed);
    }
    if entry.protected || flags & (READ_ONLY | HIDDEN | ENCRYPTED) != 0
        || matches_any(&entry.name, &[
            "pixeleraindex", "recovery", "pixelerarecovery", ".pixelerarecovery", "quarantine",
        ])
    {
        issues.insert(Issue::Protected);
    }
    if entry.in_recovery {
        issues.insert(Issue::Recovery);
    }
    if !matches!(entry.identity, Identity::Reliable(_)) {
        issues.insert(Issue::Identity);
    }
    const KNOWN: u32 = READ_ONLY | HIDDEN | SYSTEM | DIRECTORY | ARCHIVE | NORMAL | TEMPORARY
        | SPARSE | REPARSE | COMPRESSED | OFFLINE | ENCRYPTED | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS;
    if flags & !KNOWN != 0 {
        issues.insert(Issue::UnknownAttributes);
    }
    if matches!(entry.name.last(), Some(32 | 46))
        || char::decode_utf16(entry.name.iter().copied()).any(|c| match c {
            Ok(c) => c.is_control() || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'),
            Err(_) => true,
        })
    {
        issues.insert(Issue::AmbiguousName);
    }
    issues
}

#[derive(Clone, Copy)]
pub(crate) struct Facts {
    pub category: Category,
    pub issues: Issues,
    pub age: Option<u64>,
    confirmed_temp_hint: bool,
}

pub(crate) fn inspect(
    entry: &Entry,
    meta: Metadata,
    hint: Option<Category>,
    mut issues: Issues,
    now: u64,
) -> Facts {
    let category = classify(&entry.name);
    if category == Category::Other || hint.is_some_and(|h| h != category) {
        issues.insert(Issue::AmbiguousType);
    }
    if matches!(category, Category::Program | Category::Backup)
        || matches!(hint, Some(Category::Program | Category::Backup))
    {
        issues.insert(Issue::Protected);
    }
    let age = meta.modified.and_then(|t| now.checked_sub(t));
    if age.is_none() || meta.created.is_none_or(|t| t > now)
        || meta.changed.is_none_or(|t| t > now)
    {
        issues.insert(Issue::Freshness);
    }
    if meta.logical.is_none() {
        issues.insert(Issue::UnknownSize);
    }
    if meta.allocated.is_none() {
        issues.insert(Issue::UnknownAllocation);
    }
    if meta.shared_allocation || entry.attributes & (SPARSE | COMPRESSED) != 0 {
        issues.insert(Issue::SpecialAllocation);
    }
    if meta.links.is_none() {
        issues.insert(Issue::LinkCount);
    }
    let confirmed_temp_hint = category == Category::Temporary
        && (hint == Some(Category::Temporary) || entry.attributes & TEMPORARY != 0);
    Facts { category, issues, age, confirmed_temp_hint }
}

pub(crate) fn recommend(
    input: AnalysisInputV1,
    entry_id: EntryId,
    meta: Metadata,
    facts: Facts,
    candidate: Candidate,
) -> Finding {
    let issues = facts.issues;
    let (rule, risk, confidence, mut suggestion) = if issues.has(Issue::Managed) {
        (Rule::Managed, Risk::High, Confidence::Limited, Suggestion::WindowsTools)
    } else if issues.has(Issue::Recovery) {
        (Rule::InRecovery, Risk::High, Confidence::Limited, Suggestion::Keep)
    } else if issues.has(Issue::Protected) {
        (Rule::Protected, Risk::High, Confidence::Limited, Suggestion::Keep)
    } else if !issues.is_empty() {
        (Rule::Uncertain, Risk::High, Confidence::Limited, Suggestion::Investigate)
    } else if facts.confirmed_temp_hint && facts.age.is_some_and(|age| age >= OLD_SECONDS) {
        (Rule::OldTemporary, Risk::Low, Confidence::Strong, Suggestion::ReviewAge)
    } else if meta.logical.is_some_and(|bytes| bytes >= LARGE_BYTES) {
        (Rule::LargeFile, Risk::Medium, Confidence::Moderate, Suggestion::ReviewLarge)
    } else {
        (Rule::Ordinary, Risk::Medium, Confidence::Moderate, Suggestion::Review)
    };
    if issues.is_empty() && candidate != Candidate::None {
        suggestion = Suggestion::VerifyCandidate;
    }
    Finding {
        input, entry_id, category: facts.category, age_seconds: facts.age,
        coverage: if issues.has(Issue::PartialCoverage) { Coverage::Partial } else { Coverage::Complete },
        issues, candidate, rule, risk, confidence, suggestion,
        decision: Decision::Pending, execution: Execution::Disabled,
    }
}
