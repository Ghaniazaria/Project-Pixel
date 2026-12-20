use alloc::collections::{BTreeMap, BTreeSet};

use crate::accounting::{ObjectState, finish_objects};
use crate::policy::{self, Facts};
use crate::results::{Index, Record};
use crate::*;

/// Limits for one immutable synthetic result. No spill files or partial fallback.
pub const MAX_ENTRIES: usize = 4096;
pub const MAX_DEPTH: usize = 512;
pub const MAX_NAME_UNITS: usize = 32_767;
pub const MAX_NAMES_BYTES: usize = 2 * 1024 * 1024;
const _: () = assert!(size_of::<Entry>() + MAX_NAME_UNITS * 2 <= 8 * 1024 * 1024);

struct Observation {
    entry: Entry,
    context: Issues,
}

fn validate(entry: &Entry) -> Result<(), Error> {
    if entry.name.len() > MAX_NAME_UNITS {
        return Err(Error::Capacity);
    }
    // Reject separators, streams, NUL, wildcards and reserved punctuation.
    if entry.id == 0 || entry.name.is_empty() || matches!(&*entry.name, [46] | [46, 46])
        || entry.name.iter().any(|u| matches!(u, 0 | 34 | 42 | 47 | 58 | 60 | 62 | 63 | 92 | 124))
        || matches!(entry.identity, Identity::Reliable(Object { volume: 0, .. } | Object { file: 0, .. }))
    {
        return Err(Error::InvalidEntry);
    }
    if let Node::File { metadata, .. } = entry.node {
        if metadata.links == Some(0) || entry.attributes & attributes::DIRECTORY != 0 {
            return Err(Error::InvalidEntry);
        }
    }
    Ok(())
}

/// Pull one item at a time. The bounded maps hold committed observations for
/// exact joins; there is no producer queue or task per item.
fn ingest(
    entries: impl IntoIterator<Item = Entry>,
    summary: &mut Summary,
    cancel: &Cancellation,
) -> Result<BTreeMap<EntryId, Observation>, Error> {
    let mut observations = BTreeMap::new();
    let mut folders = BTreeSet::new();
    let mut source = entries.into_iter();
    loop {
        cancel.check()?;
        let Some(entry) = source.next() else { break };
        cancel.check()?;
        if observations.len() == MAX_ENTRIES {
            return Err(Error::Capacity);
        }
        validate(&entry)?;
        let bytes = size_of_val(&*entry.name);
        summary.retained_name_bytes = summary.retained_name_bytes.checked_add(bytes).ok_or(Error::Overflow)?;
        if summary.retained_name_bytes > MAX_NAMES_BYTES {
            return Err(Error::Capacity);
        }
        summary.peak_pending_bytes = summary.peak_pending_bytes.max(size_of::<Entry>() + bytes);
        let context = policy::context(&entry);
        if context.has(Issue::Unavailable) || context.has(Issue::PartialCoverage)
            || matches!(entry.node, Node::File { metadata: Metadata { logical: None, .. }, .. })
        {
            summary.entries.coverage = Coverage::Partial;
        }
        if let (Node::Folder, Identity::Reliable(key)) = (entry.node, entry.identity) {
            if !folders.insert(key) {
                return Err(Error::InvalidTree);
            }
        }
        if observations.insert(entry.id, Observation { entry, context }).is_some() {
            return Err(Error::InvalidEntry);
        }
    }
    summary.input_entries = observations.len();
    let mut names = BTreeSet::new();
    for obs in observations.values() {
        cancel.check()?;
        // Reject repeated observations of the very same directory entry.
        // This compares raw units only; no Windows collation is assumed.
        if !names.insert((obs.entry.parent, &*obs.entry.name)) {
            return Err(Error::InvalidTree);
        }
        if let (Node::File { .. }, Identity::Reliable(key)) = (obs.entry.node, obs.entry.identity) {
            if folders.contains(&key) {
                return Err(Error::InvalidTree);
            }
        }
    }
    Ok(observations)
}

fn ancestors(
    obs: &Observation,
    observations: &BTreeMap<EntryId, Observation>,
    folders: &mut BTreeMap<EntryId, Totals>,
    cancel: &Cancellation,
) -> Result<Issues, Error> {
    let mut issues = obs.context;
    let mut parent = obs.entry.parent;
    let mut depth = 0;
    // An iterative bounded walk handles out-of-order parents and rejects cycles.
    while let Some(id) = parent {
        cancel.check()?;
        if depth == MAX_DEPTH || id == obs.entry.id {
            return Err(Error::InvalidTree);
        }
        let folder = observations.get(&id).ok_or(Error::InvalidTree)?;
        let totals = folders.get_mut(&id).ok_or(Error::InvalidTree)?;
        if let (Identity::Reliable(child), Identity::Reliable(ancestor)) =
            (obs.entry.identity, folder.entry.identity)
        {
            if child.volume != ancestor.volume {
                return Err(Error::InvalidTree);
            }
        }
        issues.merge(folder.context);
        if let Node::File { metadata, .. } = obs.entry.node {
            totals.add(metadata.logical)?;
        }
        parent = folder.entry.parent;
        depth += 1;
    }
    Ok(issues)
}

/// Build privately, then return one complete result. Failure or cancellation
/// cannot change a result the caller already holds. The supplied iterator must
/// also yield bounded work; a blocked caller cannot be interrupted from here.
pub fn analyze(
    input: AnalysisInputV1,
    entries: impl IntoIterator<Item = Entry>,
    cancel: &Cancellation,
) -> Result<AnalysisResultV1, Error> {
    cancel.check()?;
    if input.schema != SCHEMA || input.rule_version != RULES {
        return Err(Error::UnsupportedVersion);
    }
    if input.scope == 0 || input.generation == 0 {
        return Err(Error::InvalidEntry);
    }
    let mut summary = Summary::new(input.coverage);
    let observations = ingest(entries, &mut summary, cancel)?;
    // A gap may hide another name anywhere in scope. Conservatively propagate
    // it to all rollups and suppress candidate comparisons for this snapshot.
    let coverage = summary.entries.coverage;
    let mut index = Index::default();
    let mut unreliable = BTreeSet::new();
    let mut volume_coverage = coverage;
    for (&id, obs) in &observations {
        cancel.check()?;
        if obs.entry.node == Node::Folder {
            index.folders.insert(id, Totals::new(coverage));
        }
        if let Identity::Unreliable(key) = obs.entry.identity {
            unreliable.insert(key);
        }
        if !matches!(obs.entry.identity, Identity::Reliable(_)) {
            volume_coverage = Coverage::Partial;
        }
    }

    let mut objects = BTreeMap::new();
    let mut facts = BTreeMap::<EntryId, Facts>::new();
    for (&id, obs) in &observations {
        cancel.check()?;
        let mut issues = ancestors(obs, &observations, &mut index.folders, cancel)?;
        let Node::File { metadata, hint } = obs.entry.node else { continue };
        if coverage == Coverage::Partial {
            issues.insert(Issue::PartialCoverage);
        }
        let data = policy::inspect(&obs.entry, metadata, hint, issues, input.evaluated_at);
        summary.observe(id, metadata.logical)?;
        index.types.entry(data.category).or_insert(Totals::new(coverage)).add(metadata.logical)?;
        if let Identity::Reliable(key) = obs.entry.identity {
            index.volumes.entry(key.volume).or_insert(Totals::new(volume_coverage)).add(metadata.logical)?;
            let state = objects.entry(key).or_insert_with(|| ObjectState::new(metadata, obs.entry.attributes));
            if unreliable.contains(&key) {
                state.issues.insert(Issue::Identity);
            }
            state.observe(metadata, obs.entry.attributes, data.issues)?;
        } else {
            summary.unknown_identity();
        }
        facts.insert(id, data);
    }

    index.groups = finish_objects(&mut objects, &mut summary, cancel)?;
    for (id, obs) in observations {
        cancel.check()?;
        let entry = obs.entry;
        let Node::File { metadata, .. } = entry.node else { continue };
        let mut data = facts.remove(&id).ok_or(Error::InvalidEntry)?;
        let mut candidate = Candidate::None;
        if let Identity::Reliable(key) = entry.identity {
            let state = objects.get(&key).ok_or(Error::InvalidEntry)?;
            data.issues.merge(state.issues);
            if let Some(group) = state.plausible_size().and_then(|s| index.groups.get(&s))
                && group.distinct_objects >= 2
            {
                candidate = Candidate::Unverified {
                    size: group.size, distinct_objects: group.distinct_objects,
                };
            }
        }
        let finding = policy::recommend(input, id, metadata, data, candidate);
        index.files.insert(id, Record { entry, finding });
    }
    let result = AnalysisResultV1::new(input, summary, index);
    cancel.check()?;
    Ok(result)
}
