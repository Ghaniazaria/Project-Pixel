# Phase 04 - Analysis Engine

Status: OPEN · [04A synthetic analysis](PHASE_04A.md) [accepted by the owner on 2026-12-20](../phase-reports/PHASE_04A_REPORT.md#owner-acceptance) with all documented limitations. [04B integration](PHASE_04B.md) remains blocked under [PE-02/r3 R7](../phase-reports/PHASE_02_REPORT_R3.md). [03B](PHASE_03B.md) remains mandatory and open. The requirements and exit checklist below cover the whole phase.

## Source
[Owner-ratified workspace snapshot (A1)](../phase-reports/PHASE_02_REPORT.md#1-owner-decisions-and-source-authority) in place of the unavailable `MASTER_PHASES.pdf`.

## Objective

Turn indexed metadata into storage summaries, explainable local findings and verified duplicate groups. Supply a complete Local Analysis Mode without an AI service.

## Inputs

[Phase 03 snapshots and read interface](PHASE_03.md), [operation policies](PHASE_02.md) and [duplicate interaction rules](../design/INTERACTIONS.md).

## Requirements

- Compute folder and type totals, largest files and drive usage locally. Distinguish logical size, actual volume usage and potential savings. Do not count hard links as independent savings or incomplete coverage as zero usage.
- Apply deterministic Rust rules for file type, context, age, protection and uncertainty. Return classification, explanation, confidence, Low/Medium/High risk and suggested action. Keep risk separate from permission to act. Protect Windows-managed files and keep uncertain or inaccessible items out of executable plans.
- Filter findings locally before any optional AI request. Bind findings to the item, generation and rule version. New findings are Pending; suggestions never approve an item.

## Implementation Notes

1. Query SQLite in pages and aggregate by scope. Invalidate results when the snapshot, rules or relevant metadata change. Supply summary counts and lazy detail queries to the UI.
2. Group distinct file identities by size. For plausible matches, use bounded, cancellable sample reads to reject differences, then a full content hash and byte comparison before declaring equality. Check freshness before and after reading. Skip locked, changed or unavailable content; never force a cloud download.
3. Cache fingerprints by volume, identity, size, freshness and algorithm version. Discard uncertain matches. Schedule hashing within the scanner's CPU, I/O and memory limits.
4. Preserve **Keep**: only the other verified copy can be queued for review. If one copy is in Recovery, the other cannot be queued. Invalidate the recommendation if the kept copy disappears or changes. [Phase 06](PHASE_06.md) must check this again at execution.

## Out of Scope

Provider requests, automatic decisions, mutation, deletion and presenting a hash match alone as proof of identical content.

## Tests

Use `cargo test` with fixed clocks and fixtures for risk boundaries, protected items, partial scans, aggregate accuracy, hard links, matching sizes with different contents, forced hash collisions, changing files and cancellation. Exercise both Keep choices and a copy already in Recovery. Repeat offline with an empty and a warm cache.

## Deliverables

Versioned local rules, paged findings and storage summaries, duplicate evidence, regression fixtures and the filtered candidate contract for [Phase 05](PHASE_05.md).

## Exit Criteria

The same snapshot, rules and evaluation time produce the same local findings without network traffic. No unverified match or protected item is eligible for removal. Duplicate review preserves the kept copy.

## Completion Checklist

- [x] Record owner acceptance of the isolated 04A implementation and 16/16 synthetic results.
- [ ] Evaluate the [production integration requirements](PHASE_04B.md#production-integration-requirements) after separate 04B authorization.
- [ ] Validate summaries and explanations against known fixtures.
- [ ] Verify staged hashing, cache invalidation and Keep invariants.
- [ ] Confirm that local findings work without a provider.
