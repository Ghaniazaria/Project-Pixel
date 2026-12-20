use super::fixtures::*;
use pixel_era_analysis::*;

#[test]
fn a04_01_deterministic_categories_and_lossless_names() {
    let unusual: Box<[u16]> = [0xd800, 46, 84, 88, 116].into();
    let mut conflict = file(8, "type.pdf", 10);
    if let Node::File { hint, .. } = &mut conflict.node {
        *hint = Some(Category::Media);
    }
    let rows = [
        file(1, "ภาพ.日本語.PnG", 1), file(2, "data.tar.GZ", 2),
        file(3, "empty.", 3), file(4, ".tmp", 4), file(5, "old.TMP", 5),
        file(6, "file.txt.EXE", 6),
        Entry { name: unusual.clone(), ..file(7, "x", 7) }, conflict,
        wide(9, MAX_NAME_UNITS),
    ];
    let left = run(rows.clone());
    let right = run(rows.into_iter().rev());
    assert_eq!(left.summary(), right.summary());
    let expected = [
        Category::Media, Category::Archive, Category::Other, Category::Other,
        Category::Temporary, Category::Program, Category::Document, Category::Document,
        Category::Document,
    ];
    for (i, category) in expected.into_iter().enumerate() {
        let id = i as u64 + 1;
        assert_eq!(finding(&left, id), finding(&right, id));
        assert_eq!(finding(&left, id).category, category);
    }
    let page = left.page(PageRequest::default()).unwrap();
    assert_eq!(page.rows[0].name, &*units("ภาพ.日本語.PnG"));
    assert_eq!(page.rows[6].name, &*unusual);
    assert_eq!(page.rows[8].name.len(), 32_767);
    assert!(finding(&left, 7).issues.has(Issue::AmbiguousName));
    assert!(finding(&left, 8).issues.has(Issue::AmbiguousType));
}

#[test]
fn a04_07_managed_protected_and_unavailable() {
    let child = Entry { parent: Some(2), ..file(3, "x.tmp", 20) };
    let r = run([folder(1, "wInDoWs", None), folder(2, "nested", Some(1)), child]);
    let f = finding(&r, 3);
    assert_eq!((f.rule, f.risk, f.suggestion), (Rule::Managed, Risk::High, Suggestion::WindowsTools));
    for name in ["PixelEraIndex", "Recovery", "PixelEraRecovery", ".PixelEraRecovery", "quarantine"] {
        let child = Entry { parent: Some(1), ..file(2, "x.txt", 42) };
        let r = run([folder(1, name, None), child, file(3, "other.txt", 42)]);
        assert_eq!(finding(&r, 2).rule, Rule::Protected);
        assert_eq!(r.group(42), None);
    }
    for e in [
        Entry { protected: true, ..file(1, "a.txt", 10) },
        Entry { managed: true, ..file(1, "a.txt", 10) },
        file(1, "readme.dll", 10),
        Entry { identity: Identity::Missing, ..file(1, "x.txt", 10) },
    ] {
        let r = run([e, file(2, "b.txt", 10)]);
        let f = finding(&r, 1);
        assert_eq!(f.risk, Risk::High);
        assert_eq!(f.execution, Execution::Disabled);
        assert_eq!(r.group(10), None);
    }
    for flag in [
        attributes::READ_ONLY, attributes::SYSTEM, attributes::HIDDEN, attributes::ENCRYPTED,
        attributes::REPARSE, attributes::OFFLINE, attributes::RECALL_ON_OPEN,
        attributes::RECALL_ON_DATA_ACCESS, 0x8000_0000,
    ] {
        let r = run([Entry { attributes: flag, ..file(1, "a.txt", 10) }]);
        assert_eq!(finding(&r, 1).risk, Risk::High);
        assert_eq!(finding(&r, 1).execution, Execution::Disabled);
    }
    for availability in [
        Availability::Denied, Availability::Locked, Availability::Missing,
        Availability::Changed, Availability::Placeholder, Availability::Disconnected,
    ] {
        let r = run([Entry { availability, ..file(1, "a.tmp", 1) }]);
        let f = finding(&r, 1);
        assert!(f.issues.has(Issue::Unavailable));
        assert_eq!((f.coverage, f.risk, f.execution), (Coverage::Partial, Risk::High, Execution::Disabled));
    }
}

#[test]
fn a04_08_fixed_age_and_risk_boundaries() {
    assert_eq!(OLD_SECONDS, 2_592_000);
    for (age, risk, rule, confidence) in [
        (2_591_999, Risk::Medium, Rule::Ordinary, Confidence::Moderate),
        (2_592_000, Risk::Low, Rule::OldTemporary, Confidence::Strong),
        (2_592_001, Risk::Low, Rule::OldTemporary, Confidence::Strong),
    ] {
        let mut a = file(1, "a.tmp", 10);
        a.attributes = attributes::TEMPORARY;
        metadata(&mut a).modified = Some(NOW - age);
        let r = run([a]);
        let f = finding(&r, 1);
        assert_eq!(f.age_seconds, Some(age));
        assert_eq!((f.risk, f.rule, f.confidence), (risk, rule, confidence));
    }
    for (name, category, risk) in [
        ("a.bak", Category::Backup, Risk::High),
        ("a.log", Category::Log, Risk::Medium),
        ("a.tmp", Category::Temporary, Risk::Medium),
    ] {
        let mut a = file(1, name, 10);
        metadata(&mut a).modified = Some(1);
        let r = run([a]);
        assert_eq!((finding(&r, 1).category, finding(&r, 1).risk), (category, risk));
    }
    for modified in [None, Some(NOW + 1)] {
        let mut a = file(1, "a.tmp", 10);
        metadata(&mut a).modified = modified;
        let r = run([a]);
        let f = finding(&r, 1);
        assert!(f.issues.has(Issue::Freshness));
        assert_eq!(f.age_seconds, None);
        assert_eq!((f.risk, f.rule, f.confidence), (Risk::High, Rule::Uncertain, Confidence::Limited));
    }
    let r = run([file(1, "a.zip", 1_073_741_823), file(2, "b.zip", 1_073_741_824)]);
    assert_eq!(finding(&r, 1).rule, Rule::Ordinary);
    assert_eq!(finding(&r, 2).suggestion, Suggestion::ReviewLarge);
}

#[test]
fn a04_09_recommendations_bind_evidence_and_stay_pending() {
    let mut old = file(1, "cache.tmp", 10);
    old.attributes = attributes::TEMPORARY;
    metadata(&mut old).modified = Some(1);
    let r = run([old, file(2, "readme.txt", 20), file(3, "setup.msi", 30)]);
    let page = r.page(PageRequest::default()).unwrap();
    let expected = [(Risk::Low, Suggestion::ReviewAge), (Risk::Medium, Suggestion::Review),
                    (Risk::High, Suggestion::Keep)];
    assert_eq!(page.rows.len(), expected.len());
    for (row, expected) in page.rows.iter().zip(expected) {
        let f = row.finding;
        assert_eq!(f.input, snapshot());
        assert_eq!((f.risk, f.suggestion), expected);
        assert_eq!((f.decision, f.execution), (Decision::Pending, Execution::Disabled));
    }
}

#[test]
fn a04_10_keep_in_both_directions_and_recovery_on_either_side() {
    let mut pair = [
        Entry { parent: Some(3), ..file(1, "same.txt", 100) },
        Entry { parent: Some(4), ..file(2, "same.txt", 100) },
    ];
    metadata(&mut pair[1]).allocated = Some(128);
    let folders = || [folder(3, "left", None), folder(4, "right", None)];
    let mut r = run(folders().into_iter().chain(pair.clone()));
    let cursor = r.page(PageRequest { limit: Some(1), cursor: None }).unwrap().next.unwrap();
    let a = r.item(1).unwrap();
    let b = r.item(2).unwrap();
    assert_eq!(r.select_keep(&a, &a).err(), Some(Error::InvalidPair));
    let first = r.select_keep(&a, &b).unwrap();
    assert_eq!((first.kept().id(), first.alternative().id()), (1, 2));
    assert_eq!(r.alternative_bytes(&first), Ok(128));
    assert_eq!(r.page(PageRequest { limit: Some(1), cursor: Some(&cursor) }).err(), Some(Error::Stale));
    assert_eq!(r.resolve(&a, snapshot()), Err(Error::Stale));
    let second = r.select_keep(first.alternative(), first.kept()).unwrap();
    assert_eq!((second.kept().id(), second.alternative().id()), (2, 1));
    assert_eq!(r.alternative_bytes(&second), Ok(100));
    assert_eq!(r.alternative_bytes(&first), Err(Error::Stale));
    assert_eq!(r.resolve(first.alternative(), snapshot()), Err(Error::Stale));
    let other = r.resolve(second.alternative(), snapshot()).unwrap();
    assert_eq!((other.decision, other.execution), (Decision::Pending, Execution::Disabled));

    for side in 0..=1 {
        let mut rows = pair.clone();
        rows[side].in_recovery = true;
        let mut next = run(folders().into_iter().chain(rows));
        assert_eq!(next.summary().recovery_allocated, Some([100, 128][side]));
        assert_eq!(next.summary().reported_allocated, Some(228));
        assert_eq!(next.group(100), None);
        let a = next.item(1).unwrap();
        let b = next.item(2).unwrap();
        assert_eq!(next.select_keep(&a, &b).err(), Some(Error::InRecovery));
        assert_eq!(next.select_keep(&b, &a).err(), Some(Error::InRecovery));
        assert_eq!(next.resolve(second.kept(), snapshot()), Err(Error::Stale));
    }
    let mut unequal = run([file(1, "one.txt", 100), file(2, "two.txt", 101)]);
    assert_eq!(unequal.select_keep(&unequal.item(1).unwrap(), &unequal.item(2).unwrap()).err(),
               Some(Error::InvalidPair));
}

#[test]
fn a04_11_stale_references_even_if_generation_reused() {
    let a = file(1, "a.txt", 10);
    let b = file(2, "b.txt", 10);
    let mut r = run([a.clone(), b.clone()]);
    let review = r.select_keep(&r.item(1).unwrap(), &r.item(2).unwrap()).unwrap();
    for expected in [
        AnalysisInputV1 { scope: 13, ..snapshot() },
        AnalysisInputV1 { generation: 10, ..snapshot() },
        AnalysisInputV1 { rule_version: 2, ..snapshot() },
        AnalysisInputV1 { evaluated_at: NOW + 1, ..snapshot() },
        AnalysisInputV1 { coverage: Coverage::Partial, ..snapshot() },
    ] {
        assert_eq!(r.resolve(review.kept(), expected), Err(Error::Stale));
    }
    let mut changed = a.clone();
    metadata(&mut changed).changed = Some(NOW - 1);
    for replacement in [
        Entry { identity: Identity::Reliable(object(3)), ..a.clone() },
        Entry { protected: true, ..a.clone() },
        Entry { availability: Availability::Locked, ..a.clone() },
        Entry { coverage: Coverage::Partial, ..a.clone() },
        file(1, "a.txt", 11), changed,
    ] {
        let mut next = run([replacement, b.clone()]);
        assert_eq!(next.resolve(review.kept(), snapshot()), Err(Error::Stale));
        assert_eq!(next.select_keep(review.kept(), review.alternative()).err(), Some(Error::Stale));
    }
    let missing = run([b]);
    assert!(missing.item(1).is_none());
    assert_eq!(missing.resolve(review.alternative(), snapshot()), Err(Error::Stale));
}
