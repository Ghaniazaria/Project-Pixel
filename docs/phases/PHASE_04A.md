# Phase 04A — Isolated analysis

**COMPLETE · [Owner accepted 2026-12-20](../phase-reports/PHASE_04A_REPORT.md#owner-acceptance).** Acceptance covers the implementation and all 16/16 synthetic groups on cold and warm runs, subject to all documented limitations. P04A-EX-01 expired on completion without renewal or extension. Under [PE-02/r3 R7](../phase-reports/PHASE_02_REPORT_R3.md), [03B](PHASE_03B.md) remains mandatory and open; [04B](PHASE_04B.md) is blocked.

The 4,096-entry bound applies to one isolated 04A invocation. The [outstanding production requirements](PHASE_04B.md#production-integration-requirements) govern scalability, cross-batch correctness, threshold evaluation and performance evidence.

## Boundary

Develop an independent Rust workspace with its own lock. Accept only synthetic, caller-supplied in-memory metadata and a fixed evaluation clock. Keep native names lossless. Work includes type, context and age rules; folder, type and storage summaries; largest files; uncertain hard-link accounting; size-based candidate filtering; hypothetical space; explainable risk, confidence and Pending advice; simulated Keep/Recovery; version invalidation, cancellation and bounded pages.

No native handles, scans, drive queries, notifications, live storage/index, file contents, actual hashes, byte comparisons, persistent fingerprints, placeholder access, credential or provider APIs, network, shell, privileged work, mutation, Tauri, IPC, frontend, packaging or operation plans. No fixture from user data. The actual scanner, application manifest, dependency graph, caches and evidence must stay separate.

## Acceptance matrix

| ID | Required evidence |
|---|---|
| A04-01 | Deterministic classification under fixed inputs, rules and clock. Preserve raw names including long Unicode and unpaired UTF-16. |
| A04-02 | Independently computed logical, folder, type and ranking expectations, empty inputs and hierarchies. |
| A04-03 | Reject invalid numeric evidence or overflow; preserve large exact counts. |
| A04-04 | Count each reliable volume/object once; prevent false savings for aliases, unseen links and uncertain allocation. |
| A04-05 | Missing evidence, incomplete scans and disconnected outcomes stay explicit. Distinguish unknown from zero. |
| A04-06 | Candidate status only, including tied size, conflicting evidence and synthetic hash collisions. |
| A04-07 | Managed, inaccessible, unavailable, protected and uncertain items cannot execute. |
| A04-08 | Deterministic, explainable Low/Medium/High boundaries, confidence and fixed-clock age tests. |
| A04-09 | All recommendations start Pending; risk and confidence convey no permission. |
| A04-10 | Either Keep choice; identity changes invalidate; Recovery on either side blocks the pair. |
| A04-11 | Invalidate on changed scope, generation, rules, parameters or relevant evidence. |
| A04-12 | Ordered pages, default and maximum limits, request/reply budgets and stale cursor refusal. |
| A04-13 | Cooperative cancellation, no incomplete publication, measure acknowledgement and drain. |
| A04-14 | Bounded incremental fixtures, aggregation and candidate state under pressure. |
| A04-15 | Verify capability isolation by source, graph and entry point review. |
| A04-16 | Reproduce with isolated locked offline debug inputs, cold and warm. |

Record source, tool and dependency identities, fixture definitions, expectations and actual results including failures/blocks/unexecuted groups, resource measurements, limits, changed assumptions and 04B readiness. The owner retains acceptance authority.
