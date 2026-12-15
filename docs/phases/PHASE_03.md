# Phase 03 - Core Filesystem Engine

Status: PENDING

## Source
MASTER_PHASES.pdf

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

- [ ] Verify scope and Windows edge cases under a standard user.
- [ ] Verify cancellation, incremental invalidation and bounded delivery.
- [ ] Hand off versioned metadata and coverage information to Phase 04.
