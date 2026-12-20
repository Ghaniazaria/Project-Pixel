# Phase 02 - Technical Architecture

Status: COMPLETE — 2026-12-17 · C6 approved for the native read-only scanner and private index architecture only

The [PE-02/r2 closure record](../phase-reports/PHASE_02_REPORT_R2.md#10-phase-02-closure) records the owner's decision, tested revision, synthetic C2–C5 evidence and limitations. [PE-02/r1](../phase-reports/PHASE_02_REPORT.md) and [PE-02/FV1](../phase-reports/PHASE_02_FEASIBILITY_VALIDATION_PLAN.md) remain historical evidence.

## Source
The owner ratified the [versioned workspace snapshot](../phase-reports/PHASE_02_REPORT.md#1-owner-decisions-and-source-authority) in place of the unavailable `MASTER_PHASES.pdf`.

## Objective

Formally establish the architecture for each approved scope before implementation. C6 covers metadata reads within a validated scope and bounded writes to a separate private index, staging data and SQLite sidecars. The broader contracts below retain their independent implementation, activation and release gates.

## Inputs

[Phase 01 audit](PHASE_01.md), [preferred stack and local-first pipeline](../../README.md), [screen map](../design/UI_ARCHITECTURE.md) and [interaction rules](../design/INTERACTIONS.md).

## Requirements

- Decide supported Windows and WebView2 versions, target architectures, toolchains, dependency versions, installer prerequisites, testing tools and resource budgets for each scope before approving it. Record evidence and the impact assessment from Phase 01 for every deviation.
- Keep one local application: a bundled Svelte/TypeScript UI hosted by Tauri 2, with Rust owning jobs, storage, provider traffic and all filesystem authority. No required service, sign-in, network or always-running indexer.
- Define separate permissions for each operation. Treat WebView inputs, indexed metadata, file data and provider responses as untrusted. Enforce policy in Rust even if a UI control is disabled.

| Operation | Backend policy |
|---|---|
| Scan | Enumerate only validated, user-selected scopes under current permissions. Authorized visibility of protected locations is read-only. |
| Analyze | Read metadata locally; allow bounded content reads for eligible duplicate checks. Reading never grants sharing or write access. |
| Recommend | Apply deterministic risk and eligibility rules to local and AI suggestions. Protected or uncertain targets cannot become executable. |
| Modify | Deny arbitrary edits, moves, renames, permission changes and overwrites. Only a validated Recovery operation may change a target. |
| Remove | Require a current, approved and separately confirmed plan. Allow recoverable moves only; use supported Windows cleanup or uninstall mechanisms for managed files. |
| Recover | Require an explicit restore request, verified recovery identity and safe destination. Never overwrite another file. |

## Implementation Notes

### Process and IPC boundaries

- Use a restrictive content security policy, bundled assets and Tauri capabilities limited to the intended local window. Restrict command access explicitly. Expose no generic shell, SQL, filesystem, network or credential-read bridge. Validate input types, bounds, scope and state at every command.
- Define versioned Serde request, response, event and error shapes with matching TypeScript types. Use opaque IDs and lossless representations for Windows identities and large byte counts. Display strings are not operation targets.
- A scan returns a job ID. Send throttled progress and a terminal outcome to its owner. Page queries by snapshot generation, filter, stable sort and bounded cursor; fetch details lazily. Reject stale cursors. Keep blocking I/O and hashing off the UI and Tokio orchestration threads.
- Separate decision, dry-run preview, confirmation, execution and restore contracts. Bind a short-lived, single-use plan ID to the exact items, identities, versions, operation and policy. Report per-item outcomes and safe error codes. [Phase 06](PHASE_06.md) specifies the execution checks.

### Per-user local data

| Store | Contents and lifecycle |
|---|---|
| Versioned JSON | Non-sensitive application, feature and scan preferences, provider selection, model, validated base URL and non-secret options. Validate on load, migrate by version and replace atomically. Reject embedded secrets. |
| Windows Credential Manager | API keys and tokens scoped to the Windows user, provider profile and approved endpoint. Rust writes, replaces, reads for requests and removes credentials. Return configured status only. No plaintext fallback. |
| Embedded SQLite | File index, scan generations, change fingerprints, duplicate cache, decisions, bounded activity history and durable recovery records. Keep local to the user; no database server. |

Restrict local files, journals and backups to the user. Use parameterized queries, a schema version and transactional migrations. Test upgrades on copies; refuse incompatible writes on failure. Rebuild disposable index data independently of decisions and recovery records.

Retain the current completed snapshot per scope; discard abandoned staging data. Invalidate derived entries on identity, metadata, scope, algorithm or rule changes. Expire stale approvals. Apply A6 to resolved activity and decision history only: 30 days or 10,000 entries, whichever comes first. Preserve unresolved recovery records and quarantined data across retention runs and cache resets. Keep required original paths in protected local records, out of diagnostic logs.

## Out of Scope

Application implementation, package installation, UI redesign and approval based on unverified assumptions.

## Tests

Review contract examples for offline operation, a cancelled scan, a stale page, consent withdrawal, malformed provider output, a replaced file, partial moves and migration failure. Trace each denial to a Rust check and an observable, non-sensitive result. Assign runtime tests to the owning phase and [Phase 08](PHASE_08.md).

## Deliverables

Architecture decision record with versions, alternatives and rationale, trust boundaries, IPC and storage contracts, policy matrix, numeric limits, test strategy and approval status. Reference the approved revision from subsequent phase reports.

## Exit Criteria

For the read-only core, satisfy [PE-02/r2 C1–C5](../phase-reports/PHASE_02_REPORT_R2.md#3-core-approval-ledger) with reviewed contracts and independent feasibility evidence. Record the reviewer, date, revision, scope, evidence and outstanding exclusions in C6. Product tests remain mandatory in their [owning phases](../phase-reports/PHASE_02_REPORT_R2.md#5-deferred-implementation-acceptance).

Keep source mutation, recovery execution, credential access and external AI transmission excluded and [independently gated](../phase-reports/PHASE_02_REPORT_R2.md#6-sensitive-feature-activation-ledger). Any expansion requires impact review and separate approval. [Phase 03](PHASE_03.md) requires both scoped sign-off and explicit owner authorization to start.

## Completion Checklist

- [x] Record A1–A6, the retained stack and the owner-approved incremental gates.
- [x] Review contract examples, lifecycle rules and the offline path against the approved UX.
- [x] Resolve the in-scope architecture blockers and accept the core feasibility evidence (C1–C5).
- [x] Record dated read-only core approval and residual holds (C6).

**Handoff:** C2-EX-01 does not authorize Phase 03 use of the installed toolchain. The subsequent [Phase 03 start and P03-EX-01 decisions](PHASE_03.md#authorization) are separate from C6.
