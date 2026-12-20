use super::fixtures::*;
use pixel_era_analysis::*;

#[test]
fn a04_02_rollups_rankings_and_hierarchy() {
    let empty = run([]);
    assert_eq!(empty.summary().entries.total_logical(), Some(0));
    assert_eq!(empty.summary().reported_allocated, Some(0));
    assert!(empty.summary().largest.is_empty());

    let a = Entry { parent: Some(1), ..file(30, "a.jpg", 5) };
    let b = Entry { parent: Some(2), ..file(20, "b.jpg", 9) };
    let c = Entry { parent: Some(2), ..file(10, "c.pdf", 9) };
    let d = Entry {
        identity: Identity::Reliable(Object { volume: 8, file: 10 }),
        ..file(40, "d.txt", 0)
    };
    let r = run([c, a, folder(2, "nested", Some(1)), d, b, folder(1, "top", None)]);
    assert_eq!(r.summary().entries, Totals {
        files: 4, sized_files: 4, observed_logical: 23, coverage: Coverage::Complete,
    });
    assert_eq!(r.folder(1).unwrap().total_logical(), Some(23));
    assert_eq!(r.folder(2).unwrap().total_logical(), Some(18));
    assert_eq!(r.folder(10), None);
    assert_eq!(r.by_type(Category::Media).unwrap().observed_logical, 14);
    assert_eq!(r.by_type(Category::Document).unwrap().files, 2);
    assert_eq!(r.volume(7).unwrap().observed_logical, 23);
    assert_eq!(r.volume(8).unwrap().observed_logical, 0);
    assert_eq!(r.summary().largest, [(10, 9), (20, 9), (30, 5), (40, 0)]);
    assert_eq!(r.summary().unique_logical, Some(23));

    let deep = (1..=512).map(|n| folder(n, "dir", (n > 1).then_some(n - 1)));
    let leaf = Entry { parent: Some(512), ..file(513, "leaf.txt", 7) };
    let r = run(deep.chain([leaf]));
    assert_eq!(r.folder(1).unwrap().total_logical(), Some(7));
    assert_eq!(r.folder(512).unwrap().files, 1);
    refuses((1..=514).map(|n| folder(n, "dir", (n > 1).then_some(n - 1))), Error::InvalidTree);
    refuses([folder(1, "a", Some(2)), folder(2, "b", Some(1))], Error::InvalidTree);
    refuses([folder(1, "a", Some(42))], Error::InvalidTree);
    refuses([file(1, "a", 9), folder(2, "b", Some(1))], Error::InvalidTree);
    refuses([folder(1, "a", None), file(1, "b", 3)], Error::InvalidEntry);
    refuses([file(1, "a.txt", 2), file(2, "a.txt", 2)], Error::InvalidTree);
    refuses([folder(1, "same", None), file(2, "same", 1)], Error::InvalidTree);
    refuses([folder(1, "a", None), Entry {
        identity: Identity::Reliable(object(1)), ..file(2, "a", 4)
    }], Error::InvalidTree);
    refuses([folder(1, "a", None), Entry {
        parent: Some(1), identity: Identity::Reliable(Object { volume: 9, file: 2 }),
        ..file(2, "a", 1)
    }], Error::InvalidTree);
}

#[test]
fn a04_03_checked_arithmetic_and_invalid_inputs() {
    let big = (1_u64 << 53) + 1;
    let r = run([file(1, "big.txt", big), file(2, "small.txt", 2)]);
    assert_eq!(r.summary().unique_logical, Some(9_007_199_254_740_995));
    assert_eq!(finding(&r, 1).rule, Rule::LargeFile);
    assert_eq!(run([file(1, "a", u64::MAX)]).summary().reported_allocated, Some(u64::MAX));
    refuses([file(1, "a", u64::MAX), file(2, "b", 1)], Error::Overflow);
    let mut a = file(1, "a", 0);
    metadata(&mut a).allocated = Some(u64::MAX);
    refuses([a, file(2, "b", 1)], Error::Overflow);
    let mut invalid = file(1, "a", 0);
    metadata(&mut invalid).links = Some(0);
    refuses([invalid], Error::InvalidEntry);
    refuses([file(0, "a", 1)], Error::InvalidEntry);
    for name in ["", ".", "..", "a:b", "a/b", "a\\b", "x\0y", "*.txt", "a?.txt"] {
        refuses([file(1, name, 1)], Error::InvalidEntry);
    }
    for input in [
        AnalysisInputV1 { schema: 2, ..snapshot() },
        AnalysisInputV1 { rule_version: 2, ..snapshot() },
    ] {
        assert_eq!(analyze(input, [], &Cancellation::default()).err(), Some(Error::UnsupportedVersion));
    }
}

#[test]
fn a04_04_aliases_unknown_links_and_conditional_allocation() {
    let mut a = Entry { parent: Some(10), ..file(1, "one.txt", 100) };
    metadata(&mut a).links = Some(2);
    metadata(&mut a).allocated = Some(128);
    let alias = Entry { id: 3, name: units("alias.txt"), parent: Some(11), ..a.clone() };
    let b = file(2, "two.txt", 100);
    let tree = [folder(10, "one", None), folder(11, "two", None)];
    let r = run(tree.clone().into_iter().chain([alias.clone(), a.clone(), b.clone()]));
    assert_eq!(r.summary().entries.observed_logical, 300);
    assert_eq!(r.summary().unique_logical, Some(200));
    assert_eq!(r.summary().reported_allocated, Some(228));
    assert_eq!(r.group(100).unwrap().distinct_objects, 2);
    assert!(finding(&r, 3).issues.has(Issue::MultipleLinks));
    assert_eq!(r.group(100).unwrap().conditional_bytes, None);
    assert_eq!(r.summary().conditional_bytes, None);
    let r = run(tree.clone().into_iter().chain([a.clone(), alias.clone()]));
    assert_eq!(r.group(100), None);
    assert_eq!(r.summary().reported_allocated, Some(128));
    let mut hidden = run([folder(10, "one", None), a.clone(), b.clone()]);
    assert!(finding(&hidden, 1).issues.has(Issue::LinkCount));
    assert_eq!(hidden.group(100), None);
    assert_eq!(hidden.summary().conditional_bytes, None);
    assert_eq!(hidden.select_keep(&hidden.item(1).unwrap(), &hidden.item(2).unwrap()).err(),
               Some(Error::InvalidPair));
    let mut conflict = alias.clone();
    metadata(&mut conflict).logical = Some(101);
    let r = run(tree.clone().into_iter().chain([a.clone(), conflict]));
    assert_eq!(r.summary().unique_logical, None);
    assert!(finding(&r, 1).issues.has(Issue::Conflict));
    let protected = Entry { protected: true, ..alias };
    let r = run(tree.into_iter().chain([a, protected, b.clone()]));
    assert!(finding(&r, 1).issues.has(Issue::Protected));
    assert_eq!(r.group(100), None);

    // Same file number on a different volume is a distinct object.
    let mut c = Entry {
        identity: Identity::Reliable(Object { volume: 8, file: 2 }), ..file(4, "c.txt", 100)
    };
    metadata(&mut c).allocated = Some(140);
    let mut d = file(5, "d.txt", 100);
    metadata(&mut d).allocated = Some(120);
    let r = run([b.clone(), c.clone(), d]);
    assert_eq!(r.summary().reported_allocated, Some(360));
    assert_eq!(r.group(100).unwrap().conditional_bytes, Some(220));
    assert_eq!(r.summary().conditional_bytes, Some(220));
    for flag in [attributes::SPARSE, attributes::COMPRESSED] {
        let special = Entry { attributes: flag, ..c.clone() };
        let r = run([special, b.clone()]);
        assert!(finding(&r, 4).issues.has(Issue::SpecialAllocation));
        assert_eq!(r.group(100).unwrap().conditional_bytes, None);
    }
    metadata(&mut c).shared_allocation = true;
    assert_eq!(run([c, b]).summary().conditional_bytes, None);
}

#[test]
fn a04_05_partial_missing_and_disconnected_evidence() {
    let partial = AnalysisInputV1 { coverage: Coverage::Partial, ..snapshot() };
    let empty = analyze(partial, [], &Cancellation::default()).unwrap();
    assert_eq!(empty.summary().entries.total_logical(), None);
    assert_eq!(empty.summary().unique_logical, None);
    let a = Entry { parent: Some(4), ..file(1, "a.txt", 5) };
    let b = Entry { availability: Availability::Disconnected, ..file(2, "b.txt", 5) };
    let mut c = file(3, "c.txt", 0);
    metadata(&mut c).logical = None;
    let r = run([folder(4, "root", None), a, b, c]);
    assert_eq!(r.summary().entries.observed_logical, 10);
    assert_eq!(r.summary().entries.sized_files, 2);
    assert_eq!(r.summary().entries.total_logical(), None);
    assert_eq!(r.folder(4).unwrap().total_logical(), None);
    assert_eq!(r.by_type(Category::Document).unwrap().coverage, Coverage::Partial);
    assert_eq!(r.volume(7).unwrap().coverage, Coverage::Partial);
    assert_eq!(r.summary().reported_allocated, None);
    assert_eq!(r.group(5), None);
    assert!(finding(&r, 1).issues.has(Issue::PartialCoverage));
    assert!(finding(&r, 2).issues.has(Issue::Unavailable));
    assert!(finding(&r, 3).issues.has(Issue::UnknownSize));

    let mut missing = file(1, "a.txt", 10);
    metadata(&mut missing).allocated = None;
    let r = run([missing.clone(), file(2, "b.txt", 10)]);
    assert_eq!(r.summary().unique_logical, Some(20));
    assert_eq!(r.summary().reported_allocated, None);
    assert_eq!(r.group(10).unwrap().conditional_bytes, None);
    assert!(finding(&r, 1).issues.has(Issue::UnknownAllocation));
    metadata(&mut missing).links = None;
    assert!(finding(&run([missing]), 1).issues.has(Issue::LinkCount));
    for identity in [Identity::Missing, Identity::Unreliable(object(2))] {
        let a = Entry { identity, ..file(1, "a.txt", 7) };
        let r = run([a, file(2, "b.txt", 7)]);
        assert!(finding(&r, 1).issues.has(Issue::Identity));
        assert_eq!(r.summary().unique_logical, None);
        assert_eq!(r.summary().conditional_bytes, None);
        assert_eq!(r.group(7), None);
    }
}

#[test]
fn a04_06_collision_labels_cannot_verify_candidates() {
    // Synthetic oracle: same label with unequal fictional contents and
    // different labels for other records. No hash or content enters the API.
    let labels = [(1, 7, 'a'), (2, 7, 'b'), (3, 8, 'c')];
    assert_eq!(labels[0].1, labels[1].1);
    assert_ne!(labels[0].2, labels[1].2);
    let r = run(labels.iter().map(|&(id, _, _)| generated(id, 9))
        .chain([generated(4, 8), file(5, "a.txt", 0), file(6, "b.txt", 0)]));
    for id in 1..=3 {
        let f = finding(&r, id);
        assert_eq!(f.candidate, Candidate::Unverified { size: 9, distinct_objects: 3 });
        assert_eq!(f.suggestion, Suggestion::VerifyCandidate);
        assert_eq!(f.execution, Execution::Disabled);
    }
    for id in 4..=6 {
        assert_eq!(finding(&r, id).candidate, Candidate::None);
    }
    assert_eq!(r.summary().conditional_bytes, Some(18));
}
