use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Totals {
    pub files: u32,
    pub sized_files: u32,
    /// Sum of known entry lengths, including aliases. A subtotal under a gap.
    pub observed_logical: u64,
    pub coverage: Coverage,
}

impl Totals {
    pub fn total_logical(&self) -> Option<u64> {
        (self.coverage == Coverage::Complete).then_some(self.observed_logical)
    }

    pub(crate) fn new(coverage: Coverage) -> Self {
        Self { files: 0, sized_files: 0, observed_logical: 0, coverage }
    }

    pub(crate) fn add(&mut self, size: Option<u64>) -> Result<(), Error> {
        self.files = self.files.checked_add(1).ok_or(Error::Overflow)?;
        if let Some(bytes) = size {
            self.sized_files = self.sized_files.checked_add(1).ok_or(Error::Overflow)?;
            self.observed_logical = self.observed_logical.checked_add(bytes).ok_or(Error::Overflow)?;
        } else {
            self.coverage = Coverage::Partial;
        }
        Ok(())
    }
}

#[derive(Debug, Eq, PartialEq)]
pub struct Summary {
    pub entries: Totals,
    pub unique_logical: Option<u64>,
    /// Reported allocation once per object. Shared storage may overlap.
    pub reported_allocated: Option<u64>,
    /// Subset of reported allocation, never added to it.
    pub recovery_allocated: Option<u64>,
    /// Strictly hypothetical, assuming equality within each size bucket.
    pub conditional_bytes: Option<u64>,
    /// At most ten observed directory entries (id, length), including aliases.
    pub largest: Vec<(EntryId, u64)>,
    pub input_entries: usize,
    pub retained_name_bytes: usize,
    pub peak_pending_bytes: usize,
}

impl Summary {
    pub(crate) fn new(coverage: Coverage) -> Self {
        Self {
            entries: Totals::new(coverage),
            unique_logical: Some(0),
            reported_allocated: Some(0),
            recovery_allocated: Some(0),
            conditional_bytes: Some(0),
            largest: Vec::with_capacity(10),
            input_entries: 0,
            retained_name_bytes: 0,
            peak_pending_bytes: 0,
        }
    }

    pub(crate) fn unknown_identity(&mut self) {
        self.unique_logical = None;
        self.reported_allocated = None;
        self.recovery_allocated = None;
        self.conditional_bytes = None;
    }

    pub(crate) fn observe(&mut self, id: EntryId, size: Option<u64>) -> Result<(), Error> {
        self.entries.add(size)?;
        if let Some(size) = size {
            let rank = self.largest.partition_point(|&(other, bytes)| {
                bytes > size || (bytes == size && other < id)
            });
            if rank < 10 {
                if self.largest.len() == 10 {
                    self.largest.pop();
                }
                self.largest.insert(rank, (id, size));
            }
        }
        Ok(())
    }
}

fn add_optional(sum: &mut Option<u64>, value: Option<u64>) -> Result<(), Error> {
    *sum = match (*sum, value) {
        (Some(a), Some(b)) => Some(a.checked_add(b).ok_or(Error::Overflow)?),
        _ => None,
    };
    Ok(())
}

/// A bucket contains distinct objects, never pairs of names or proof of equality.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CandidateGroup {
    pub size: u64,
    pub distinct_objects: u32,
    pub conditional_bytes: Option<u64>,
    largest_allocation: u64,
}

impl CandidateGroup {
    fn new(size: u64) -> Self {
        Self { size, distinct_objects: 0, conditional_bytes: Some(0), largest_allocation: 0 }
    }

    fn add(&mut self, object: &ObjectState) -> Result<(), Error> {
        self.distinct_objects = self.distinct_objects.checked_add(1).ok_or(Error::Overflow)?;
        // Keep the largest allocation in the hypothetical group. Withhold the
        // entire estimate if any member is ambiguous or has multiple names.
        if !object.issues.is_empty() || object.names != 1 {
            self.conditional_bytes = None;
        } else if let Some(bytes) = object.meta.allocated {
            add_optional(&mut self.conditional_bytes, Some(self.largest_allocation.min(bytes)))?;
            self.largest_allocation = self.largest_allocation.max(bytes);
        } else {
            self.conditional_bytes = None;
        }
        Ok(())
    }
}

pub(crate) struct ObjectState {
    meta: Metadata,
    attributes: u32,
    names: u32,
    pub issues: Issues,
}

impl ObjectState {
    pub fn new(meta: Metadata, attributes: u32) -> Self {
        Self { meta, attributes, names: 0, issues: Issues::default() }
    }

    pub fn observe(&mut self, meta: Metadata, attributes: u32, issues: Issues) -> Result<(), Error> {
        if self.meta != meta || self.attributes != attributes {
            self.issues.insert(Issue::Conflict);
        }
        self.names = self.names.checked_add(1).ok_or(Error::Overflow)?;
        // A protected alias protects the entire object.
        self.issues.merge(issues);
        Ok(())
    }

    pub fn plausible_size(&self) -> Option<u64> {
        if [Issue::Identity, Issue::Conflict, Issue::Protected, Issue::Managed, Issue::Recovery,
            Issue::PartialCoverage, Issue::Unavailable, Issue::Freshness, Issue::LinkCount]
            .iter().any(|&i| self.issues.has(i))
        {
            return None;
        }
        self.meta.logical.filter(|&size| size > 0)
    }
}

pub(crate) fn finish_objects(
    objects: &mut BTreeMap<Object, ObjectState>,
    summary: &mut Summary,
    cancel: &Cancellation,
) -> Result<BTreeMap<u64, CandidateGroup>, Error> {
    let mut groups = BTreeMap::new();
    if summary.entries.coverage == Coverage::Partial {
        summary.unknown_identity();
    }
    for object in objects.values_mut() {
        cancel.check()?;
        if object.names > 1 {
            object.issues.insert(Issue::MultipleLinks);
        }
        if object.meta.links != Some(object.names) {
            object.issues.insert(Issue::LinkCount);
            summary.conditional_bytes = None;
        }
        if object.meta.links.is_some_and(|n| n < object.names) {
            object.issues.insert(Issue::Conflict);
        }
        if object.issues.has(Issue::Conflict) || object.issues.has(Issue::Identity) {
            summary.unknown_identity();
            continue;
        }
        add_optional(&mut summary.unique_logical, object.meta.logical)?;
        add_optional(&mut summary.reported_allocated, object.meta.allocated)?;
        if object.issues.has(Issue::Recovery) {
            add_optional(&mut summary.recovery_allocated, object.meta.allocated)?;
        }
        if let Some(size) = object.plausible_size() {
            groups.entry(size).or_insert_with(|| CandidateGroup::new(size)).add(object)?;
        }
    }
    for group in groups.values() {
        cancel.check()?;
        if group.distinct_objects >= 2 {
            add_optional(&mut summary.conditional_bytes, group.conditional_bytes)?;
        }
    }
    Ok(groups)
}
