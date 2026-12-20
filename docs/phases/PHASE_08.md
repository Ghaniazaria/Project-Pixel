# Phase 08 - Testing

Status: PENDING

## Source
MASTER_PHASES.pdf

## Objective

Verify correctness, safety, design fidelity and responsiveness on the approved Windows matrix. Establish reproducible performance evidence before packaging.

## Inputs

[Phase 02 limits and test strategy](PHASE_02.md), fixtures and test results from Phases 03–06, [integrated UI and reference comparisons](PHASE_07.md), release builds and representative Windows test environments.

## Requirements

| Layer | Coverage |
|---|---|
| Rust · `cargo test` | Traversal, cancellation, index migration and invalidation, classification, duplicate evidence, provider contracts, validation, partial moves and recovery |
| Frontend · Vitest | Typed IPC fixtures, pagination, stale events, selection, sorting, focus, offline states, redaction and decision transitions |
| Desktop · validated Tauri automation and Windows checks | Real WebView2, all routes and interactions, restricted capabilities, standard-user permissions, Credential Manager, supported recovery methods, restart and restore |

Use synthetic data, disposable volumes or isolated Windows VMs, mock providers and test-only credentials. Never exercise cleanup against personal files. Record OS, runtime, driver, build and fixture versions, coverage gaps and reproduction steps.

## Implementation Notes

### Benchmark protocol

Use a release build on identified hardware. Record CPU, RAM, storage medium, Windows and WebView2 versions, power mode, scan scope, concurrency limits and fixture counts, sizes and distribution. Separate cold and warm runs. Repeat each scenario, report raw measurements, median and range, and compare with the same baseline. Use Windows performance counters or traces and application timestamps.

| Metric | Measurement |
|---|---|
| Startup | Time process launch to first usable Dashboard, separately for a fresh profile and a populated index. |
| Idle memory | After startup settles, sample the app and attributable WebView2 process IDs for a fixed idle interval. Sum private working sets once per process; report steady and peak values and the attribution method. |
| Scan throughput and indexing | On fixed trees including a million-entry case, time traversal to published snapshot. Record entries/s, skips, peak memory, SQLite growth and page latency. Repeat after a known set of changes. |
| Incremental analysis | Apply the [04B production integration requirements](PHASE_04B.md#production-integration-requirements) to workloads of hundreds of thousands and millions of entries. Verify cross-batch results against known totals and identities. Report integrated release measurements separately from 04A synthetic debug results. |
| CPU and disk | Sample process CPU, read/write bytes per second, disk busy time and queue depth during idle, scan, hashing and cancellation. Compare concurrency settings on the same volume. |
| Duplicate detection | Vary duplicate ratio and file size. Measure time, bytes sampled and fully read, cache hits and verified matches against ground truth. |
| UI responsiveness | During scanning and hashing, measure input-to-render latency for search, scrolling and navigation, plus Cancel-to-stop latency. Report tail latency and stalls. |
| Installer size | [Phase 09](PHASE_09.md) measures the final NSIS artifact in bytes and MB, reporting any offline WebView2 payload separately. |

Initial engineering targets: **approximately 100–200 MB idle** including attributable WebView2 processes and **approximately 5–20 MB for the installer** excluding an offline WebView2 runtime bundle. These are provisional targets, not results or guarantees. Investigate regressions before changing resource limits.

## Out of Scope

Testing with real personal data, requiring a live AI subscription, optimizing without measurements or treating unmeasured targets as passing results.

## Tests

- Block network access and remove provider configuration. Scan, analyze, compare duplicates, reject, approve, cancel, confirm and restore. Verify no required outbound request or account and no mutation before confirmed execution.
- Inject access denial, link substitution, a changed Keep copy, a stale plan, disk-full, migration failure and a crash during a batch. Check per-item accounting, restart reconciliation and collision-safe restore.
- Exercise mock provider changes, consent withdrawal, hostile metadata, invalid output and throttling. Check outbound fields and verify no stored key leaks to WebView state, logs or local data files.
- Compare visual states and keyboard flows with the [approved interactions](../design/INTERACTIONS.md). Run the benchmark protocol under load and verify bounded queues, page sizes and event rates.

## Deliverables

Test and benchmark report with environments, raw measurements, failures, fixes, repeat runs and outstanding risks. Hand off installer-specific checks to Phase 09.

## Exit Criteria

Required functional and security tests pass on the supported matrix. Resolve unsafe mutations, privacy leaks and UX regressions before packaging. Document deviations from performance targets and their disposition; identify measurements still pending the packaged build.

## Completion Checklist

- [ ] Run Rust, frontend and Windows integration suites.
- [ ] Verify offline behaviour, failure handling and design parity.
- [ ] Record benchmark evidence and packaging handoff.
