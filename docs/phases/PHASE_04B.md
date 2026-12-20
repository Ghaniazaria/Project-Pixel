# Phase 04B — Native analysis integration and verification

**BLOCKED · no implementation authorized.** [PE-02/r3 R7](../phase-reports/PHASE_02_REPORT_R3.md) requires all of the following:

- [x] 03A accepted with its ordinary evidence.
- [ ] [03B](PHASE_03B.md) V01–V12 genuinely accepted.
- [ ] Owner formally closes [03](PHASE_03.md).
- [x] Owner accepted [04A and its 16/16 synthetic results](../phase-reports/PHASE_04A_REPORT.md#owner-acceptance) on 2026-12-20, subject to all documented limitations.
- [ ] Review final contract compatibility, remediate affected assumptions and retest.
- [ ] Pass applicable toolchain, dependency and security gates.
- [ ] Independently review proposed new capabilities, including hashing.
- [ ] Obtain separate explicit owner authorization for 04B.

Reserve native snapshot adapters and scoped SQLite queries, live metadata and storage validation, bounded sample reads, full-content hashes, byte equality, before/after freshness, fingerprint caching and invalidation, integrated pagination and cancellation, Keep identity enforcement and Windows regression tests. Require the [whole Phase 04 exit](PHASE_04.md) including offline cold/warm cache behaviour. No authority for real user data, external AI, credentials, movement, recovery, deletion, GUI or packaging follows from 04A or this checklist.

## Production integration requirements

**Owner direction · 2026-12-20 · outstanding for 04B and subsequent integration.** These requirements grant no execution authority. P04A-EX-01 expired on completion and cannot carry into 04B.

- [ ] **Scale.** Keep the 4,096-entry bound local to a single 04A invocation. PIXEL ERA must support analysis beyond that boundary. Evaluate bounded, incremental processing for hundreds of thousands and millions of metadata entries. Bound working memory, queues and page sizes independently of total entries. Preserve cancellation and report incomplete work explicitly. Never silently truncate a scope.
- [ ] **Cross-batch correctness.** For the same scope, generation, rules and evaluation time, compare results against independently known totals while varying batch sizes, boundaries and input order. Split folders, equal-size candidates and hard-link aliases across batches. Preserve logical entry totals, folder/type/volume aggregation and candidate grouping across the full scope. Count each reliable volume/file identity once for allocation. Reconcile link counts, conflicting evidence, protection and Recovery across batches before estimating potential savings.
- [ ] **Thresholds.** Evaluate configurable large-file and file-age thresholds. The 04A values (1 GiB and 30 days) are synthetic rule choices. Assess units, valid ranges, boundary behaviour and invalidation of affected findings when settings change. Keep age rules independent of A6 retention.
- [ ] **Conservative analysis.** Propagate gaps and uncertain identity, freshness or allocation across batches. Preserve explainable Low/Medium/High risk and confidence independently of permission. Recommendations remain Pending and non-executable. Candidate grouping cannot prove equality. Keep conditional estimates separate from measured storage changes; P-SPACE-01 remains open.
- [ ] **Performance evidence.** Report synthetic debug measurements separately from integrated production performance. Under the [Phase 08 benchmark protocol](PHASE_08.md#benchmark-protocol), document workload size and distribution, environment, cold/warm results, throughput, peak memory, storage growth and cancellation latency. Record observed limits and coverage gaps before making production capacity claims.
