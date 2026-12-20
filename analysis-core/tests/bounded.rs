use super::fixtures::*;
use pixel_era_analysis::*;
use std::sync::mpsc::sync_channel;
use std::time::Instant;

#[test]
fn a04_12_ordered_pages_byte_budgets_and_cursor_binding() {
    assert!(std::hint::black_box(REQUEST_CHARGE) <= 65_536);
    let r = run((1..=501).rev().map(|id| generated(id, 10)));
    assert_eq!(r.page(PageRequest::default()).unwrap().rows.len(), 100);
    for limit in [0, 251, usize::MAX] {
        assert_eq!(r.page(PageRequest { limit: Some(limit), cursor: None }).err(), Some(Error::InvalidPage));
    }
    let mut ids = Vec::new();
    let mut cursor = None;
    for count in [250, 250, 1] {
        let page = r.page(PageRequest { limit: Some(250), cursor: cursor.as_ref() }).unwrap();
        assert_eq!(page.rows.len(), count);
        assert!(page.charged_bytes <= 524_288);
        ids.extend(page.rows.iter().map(|row| row.finding.entry_id));
        cursor = page.next;
    }
    assert!(cursor.is_none());
    assert_eq!(ids, (1..=501).collect::<Vec<_>>());
    let cursor = r.page(PageRequest::default()).unwrap().next.unwrap();
    assert_eq!(r.page(PageRequest { limit: Some(99), cursor: Some(&cursor) }).err(), Some(Error::Stale));
    let next = run([generated(100, 10)]);
    assert_eq!(next.page(PageRequest { limit: None, cursor: Some(&cursor) }).err(), Some(Error::Stale));

    // 512 + 3*512 + 6*(32767+32767+21506) = 524288.
    for (units, first_count) in [(21_506, 3), (21_507, 2)] {
        let r = run([wide(1, 32_767), wide(2, 32_767), wide(3, units), wide(4, 10)]);
        let first = r.page(PageRequest::default()).unwrap();
        assert_eq!(first.rows.len(), first_count);
        if first_count == 3 {
            assert_eq!(first.charged_bytes, 524_288);
        }
        let second = r.page(PageRequest { limit: None, cursor: first.next.as_ref() }).unwrap();
        assert_eq!(second.rows[0].finding.entry_id, first_count as u64 + 1);
        assert_eq!(first_count + second.rows.len(), 4);
        assert!(second.next.is_none());
        assert!(second.charged_bytes <= 524_288);
    }
}

#[test]
fn a04_13_cancel_acknowledgement_and_drain() {
    let prior = run([file(1, "prior.txt", 99)]);
    let kept = prior.item(1).unwrap();
    let token = Cancellation::default();
    token.cancel();
    let never = std::iter::from_fn(|| -> Option<Entry> { panic!("read after cancel") });
    assert_eq!(analyze(snapshot(), never, &token).err(), Some(Error::Cancelled));

    let mut ack = Vec::new();
    let mut drain = Vec::new();
    for _ in 0..40 {
        let token = Cancellation::default();
        let stop = &token;
        std::thread::scope(|scope| {
            let (ready, wait) = sync_channel(0);
            let (resume, gate) = sync_channel(0);
            let worker = scope.spawn(move || {
                let mut pulls = 0;
                let rows = (1..=4096).map(|id| {
                    pulls += 1;
                    if id == 129 {
                        ready.send(()).unwrap();
                        gate.recv().unwrap();
                    }
                    generated(id, 1)
                });
                let outcome = analyze(snapshot(), rows, stop);
                (outcome.err(), pulls)
            });
            wait.recv().unwrap();
            let start = Instant::now();
            token.cancel();
            ack.push(start.elapsed().as_nanos());
            resume.send(()).unwrap();
            let outcome = worker.join().unwrap();
            drain.push(start.elapsed().as_nanos());
            assert_eq!(outcome, (Some(Error::Cancelled), 129));
        });
    }
    ack.sort_unstable();
    drain.sort_unstable();
    println!("trials=40 ack_p95_ns={} drain_p95_ns={}", ack[37], drain[37]);
    assert!(ack[37] <= 250_000_000);
    assert_eq!(prior.resolve(&kept, snapshot()).unwrap().entry_id, 1);
    assert_eq!(prior.summary().entries.observed_logical, 99);

    // Cancellation on the iterator's final None also prevents publication.
    let end = Cancellation::default();
    let rows = std::iter::once(file(1, "x.txt", 5)).chain(std::iter::from_fn(|| {
        end.cancel();
        None
    }));
    assert_eq!(analyze(snapshot(), rows, &end).err(), Some(Error::Cancelled));
}

#[test]
fn a04_14_bounded_incremental_ingestion_and_pressure() {
    let r = run((1..=4096).map(|id| generated(id, 10)));
    assert_eq!(r.summary().input_entries, 4096);
    assert_eq!(r.summary().retained_name_bytes, 65_536);
    assert_eq!(r.summary().largest, (1..=10).map(|n| (n, 10)).collect::<Vec<_>>());
    assert_eq!(r.group(10).unwrap().distinct_objects, 4096);
    assert_eq!(r.summary().conditional_bytes, Some(40_950));
    let mut pulls = 0;
    refuses((1..=1_000_000).map(|id| {
        pulls += 1;
        generated(id, id)
    }), Error::Capacity);
    assert_eq!(pulls, 4097);
    let full = || (1..=32).map(|id| wide(id, 32_767)).chain([wide(33, 32)]);
    let wide_result = run(full());
    let s = wide_result.summary();
    assert_eq!(s.retained_name_bytes, 2_097_152);
    assert_eq!(s.peak_pending_bytes, size_of::<Entry>() + 65_534);
    assert!(s.peak_pending_bytes <= 8 * 1024 * 1024);
    refuses(full().chain([file(34, "x", 1)]), Error::Capacity);
    refuses([wide(1, 32_768)], Error::Capacity);
    println!("entries={} over_limit_pull={} name_bytes={} pending=1 peak_pending_bytes={} request_charge={}",
             r.summary().input_entries, pulls, s.retained_name_bytes, s.peak_pending_bytes, REQUEST_CHARGE);
}

#[test]
fn a04_15_output_domain_has_no_action_or_verified_state() {
    // Exhaustive matches make adding an operational state a review event.
    // Source and actual graph review independently check the library boundary.
    let r = run([file(1, "cache.tmp", 10), file(2, "file.txt", 10), file(3, "one.zip", 8)]);
    for row in r.page(PageRequest::default()).unwrap().rows {
        let Decision::Pending = row.finding.decision;
        let Execution::Disabled = row.finding.execution;
        match row.finding.candidate {
            Candidate::None | Candidate::Unverified { .. } => {}
        }
        match row.finding.suggestion {
            Suggestion::Keep | Suggestion::WindowsTools | Suggestion::Investigate |
            Suggestion::Review | Suggestion::ReviewLarge | Suggestion::ReviewAge |
            Suggestion::VerifyCandidate => {}
        }
    }
}

#[test]
fn a04_16_repeatable_offline_oracle() {
    let fixture = |id| generated(id, (id - 1) % 16 + 1);
    let a = run((1..=1024).map(fixture));
    let b = run((1..=1024).rev().map(fixture));
    assert_eq!(a.summary(), b.summary());
    // 64 complete cycles of 1..16; retain one allocation per size.
    assert_eq!(a.summary().unique_logical, Some(64 * 136));
    assert_eq!(a.summary().conditional_bytes, Some(63 * 136));
    for id in 1..=1024 {
        let f = finding(&a, id);
        assert_eq!(f, finding(&b, id));
        assert_eq!(f.candidate, Candidate::Unverified { size: (id - 1) % 16 + 1, distinct_objects: 64 });
    }
    println!("oracle rows=1024 distinct_sizes=16 logical=8704 hypothetical=8568");
}
