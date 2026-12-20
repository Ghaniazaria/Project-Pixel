use pixel_era_analysis::*;

pub const NOW: u64 = 100 * 86_400;

pub fn snapshot() -> AnalysisInputV1 {
    AnalysisInputV1 {
        schema: 1, scope: 17, generation: 9, rule_version: 1,
        evaluated_at: NOW, coverage: Coverage::Complete,
    }
}

pub fn object(file: u64) -> Object {
    Object { volume: 7, file: u128::from(file) }
}

pub fn units(s: &str) -> Box<[u16]> {
    s.encode_utf16().collect()
}

pub fn file(id: u64, name: &str, size: u64) -> Entry {
    Entry {
        id, name: units(name), parent: None,
        node: Node::File {
            hint: None,
            metadata: Metadata {
                logical: Some(size), allocated: Some(size), links: Some(1),
                created: Some(1), modified: Some(NOW - 1), changed: Some(NOW),
                shared_allocation: false,
            },
        },
        identity: Identity::Reliable(object(id)), attributes: 0,
        availability: Availability::Available, coverage: Coverage::Complete,
        managed: false, protected: false, in_recovery: false,
    }
}

pub fn folder(id: u64, name: &str, parent: Option<u64>) -> Entry {
    Entry { node: Node::Folder, parent, ..file(id, name, 0) }
}

pub fn metadata(e: &mut Entry) -> &mut Metadata {
    let Node::File { metadata, .. } = &mut e.node else { panic!("fixture must be a file") };
    metadata
}

pub fn wide(id: u64, len: usize) -> Entry {
    let mut name = vec![65; len - 4];
    for (slot, u) in name.iter_mut().zip(id.to_string().encode_utf16()) {
        *slot = u;
    }
    name.extend(".txt".encode_utf16());
    Entry { name: name.into_boxed_slice(), ..file(id, "x", 1) }
}

pub fn generated(id: u64, size: u64) -> Entry {
    file(id, &format!("{id:04}.txt"), size)
}

pub fn run(rows: impl IntoIterator<Item = Entry>) -> AnalysisResultV1 {
    analyze(snapshot(), rows, &Cancellation::default()).unwrap()
}

pub fn finding(result: &AnalysisResultV1, id: u64) -> &Finding {
    result.resolve(&result.item(id).unwrap(), result.input()).unwrap()
}

pub fn refuses(rows: impl IntoIterator<Item = Entry>, expected: Error) {
    assert_eq!(analyze(snapshot(), rows, &Cancellation::default()).err(), Some(expected));
}
