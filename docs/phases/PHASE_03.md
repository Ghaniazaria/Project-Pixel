# Phase 03 - Core Filesystem Engine

Status: OPEN · 03A ACCEPTED · [03B MANDATORY](PHASE_03B.md). Under [PE-02/r3 R2–R3](../phase-reports/PHASE_02_REPORT_R3.md) on 2026-12-20 the owner accepted the [native implementation and 12 ordinary synthetic test groups](../phase-reports/PHASE_03_REPORT.md) with their limitations. All V01–V12 still require separately authorized native evidence. Only [04A](PHASE_04A.md) may overlap. Formal handoff and [04B](PHASE_04B.md) remain blocked.

## Authorization

On 2026-12-17 the PIXEL ERA product owner explicitly authorized Phase 03 and separately approved [P03-EX-01 as proposed](../phase-reports/PHASE_02_REPORT_R2.md#phase-03-readiness). [C6](../phase-reports/PHASE_02_REPORT_R2.md#10-phase-02-closure) sets the scope. A1–A6, P-SPACE-01 and all activation and release gates remain in force.

P03-EX-01 covers only the embedded `serde_json` 1.0.150 in Cargo and 1.0.145 in the rustc driver of the verified official Rust 1.100.1 Windows MSVC x64 toolchain on this workstation. Residual denial-of-service and unidentified path risks remain. Local, non-distributable Phase 03 development and debug tests only: standard user, trusted sources and synthetic inputs, private caches, built-in target, locked offline builds, no wrappers, custom targets or optional JSON diagnostics. Review the actual graph before compilation. Every project and build copy of `serde_json` still requires reviewed 1.0.157 or newer.

Stop on new applicable findings, toolchain change or changed inputs pending review. Expire at the next official stable Rust release or **2027-01-16**, whichever comes first. Reassess the next stable; adopt compatible patched official tools when available with installation approval. No automatic renewal, real user data, CI, release, packaging, sensitive operations or other phases. C2-EX-01 is unchanged. Class V cases still require separately approved containment and rollback.

## Source
The [owner-ratified workspace snapshot (A1)](../phase-reports/PHASE_02_REPORT.md#1-owner-decisions-and-source-authority) governs in place of the unavailable `MASTER_PHASES.pdf`.

## Objective

Build the native Rust filesystem engine for read-only, cancellable scans and incremental local indexing. Keep browsing responsive while scanning large scopes.

## Inputs

[Phase 02 approval](PHASE_02.md), scoped scan preferences, Windows support matrix, IPC limits and SQLite schema.

## Requirements

- Validate selected roots, volume boundaries, exclusions and hidden/system-file policy. Traverse directories recursively without following junctions, symbolic links or unknown reparse points. Check roots and ancestors too. Do not hydrate cloud placeholders or elevate privileges.
- Collect file and directory metadata: parent, Windows name and path, volume and file identity where supported, size, timestamps, attributes, availability and type hints. Preserve long and Unicode paths losslessly. Distinguish directory entries from hard-linked file identities.
- Report access-denied, locked, missing, unsupported and disconnected items as scoped outcomes. Keep readable results and mark incomplete coverage. Protected locations remain read-only even when enumeration succeeds.

## Implementation Notes

1. Let Tokio coordinate the job. Use bounded blocking workers for windows-rs traversal, metadata, chunk reads and SQLite work. Limit parallelism per volume, queue depth and batch size; slow producers when the writer falls behind. Avoid one task per file.
2. Write batches into a staging generation. Check cancellation before scheduling, between entries and between read chunks. Stop dispatch, drain outstanding blocking work and discard the cancelled generation. Publish a finished snapshot atomically; cancellation must leave the previous view and decisions intact.
3. Compare scoped snapshots for additions, changes, moves and removals. Reuse unchanged entries only with reliable identity and freshness evidence. Treat filesystem notifications as hints; on gaps, volume changes or ambiguous identities rescan the affected scope. A failed listing is not evidence of deletion.
4. Emit bounded progress events with job ID, sequence, stage, counts, bytes and skipped/error totals, followed by one terminal outcome. Return only requested pages, aggregates and selected details. Keep paths out of progress logs and the full index out of memory and IPC.

## Out of Scope

Changing scanned files or permissions, following links outside scope, a resident scanning service, duplicate classification, external AI and cleanup.

## Tests

- Use `cargo test` with disposable trees and injected I/O failures. Cover NTFS permissions, locks, hidden/system attributes, long names, link cycles, hard links, cloud placeholders and volume loss. Verify skipped content is never opened.
- Change, rename and remove entries between scans; simulate a notification gap and an unreadable subtree. Compare covered results with a fresh traversal. Test page boundaries and cursor invalidation.
- Cancel during traversal, a blocked read and a write batch. Check the previous snapshot, job termination and bounded queue, memory and event counts under a slow consumer.

## Deliverables

Scanner, scoped index and change detection, paged query and progress contracts, cancellable read interface for [Phase 04](PHASE_04.md), and Windows fixture results.

## Exit Criteria

An offline scan exposes consistent pages and explicit coverage gaps. Cancelled work cannot replace the current snapshot. Large-tree tests exercise the approved resource bounds without changing source files.

## Completion Checklist

- [ ] Verify scope and Windows edge cases under a standard user. Ordinary NTFS cases passed; adversarial Windows and storage cases remain open.
- [x] Verify cancellation, incremental invalidation and bounded delivery in the authorized synthetic lab.
- [ ] Hand off versioned metadata and coverage information to Phase 04. The [native contract](../phase-reports/PHASE_03_REPORT.md#native-consumer) is documented; formal handoff awaits exit acceptance.
