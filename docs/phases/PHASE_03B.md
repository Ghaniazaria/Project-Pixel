# Phase 03B — Adversarial Windows validation

**OPEN · mandatory · no execution authorized.** [R2–R3](../phase-reports/PHASE_02_REPORT_R3.md) accept [03A ordinary evidence](../phase-reports/PHASE_03_REPORT.md) only. 04A cannot satisfy these requirements. Retain the [Class V gate](../phase-reports/PHASE_02_REPORT_R2.md#which-checks-need-a-vm) and [FV1 containment](../phase-reports/PHASE_02_FEASIBILITY_VALIDATION_PLAN.md).

| ID | Required independently observed native result | Status |
|---|---|---|
| V01 | Adversarial NTFS permissions: scoped denial, incomplete coverage, no unauthorized content access or inferred removals. | NOT RUN |
| V02 | Another synthetic user cannot access private index, WAL, SHM or restricted sources. | NOT RUN |
| V03 | Junctions, symbolic links and cycles: safe termination, no crossing scope or reading external markers. | NOT RUN |
| V04 | Root/ancestor substitutions invalidate scope or read authority; no boundary escape. | NOT RUN |
| V05 | Unknown reparse tags refused without following or reading targets. | NOT RUN |
| V06 | Genuine cloud placeholders remain unhydrated with zero provider retrieval or transfer. Require approved synthetic provider evidence. | NOT RUN |
| V07 | SQLite directory, database, link, ACL and sidecar substitutions/races prevent unsafe writes. | NOT RUN |
| V08 | Actual synthetic volume loss produces safe failure or explicit gaps, no false deletion inference. | NOT RUN |
| V09 | Bounded storage exhaustion preserves integrity and prior publication, respecting the private `LOCALAPPDATA` boundary. Never exhaust an OS disk. | NOT RUN |
| V10 | Forced worker interruption during staging preserves the old publication across restart. | NOT RUN |
| V11 | Interruption during commit exposes one consistent committed generation across restart. | NOT RUN |
| V12 | Restart/cancel durability, correct publication outcome, safe abandoned stages, stale eligibility rejected. | NOT RUN |

PASS requires native evidence. FAIL indicates a violated invariant. BLOCKED identifies a missing prerequisite or insufficient evidence. NOT RUN records absent execution. Never credit mocks or injected errors as native passes. Observe restart durability **before** rollback. Reconcile failures, reassess affected 04A assumptions and require owner acceptance before closure.

## Containment and separate decisions

The ThinkPad expected 2026-12-26 remains a possible host. Its availability alone authorizes nothing. Obtain permission before assessment; verify hardware, memory, storage, virtualization, Windows servicing/licensing, hypervisor security, VBS coexistence, isolation, controlled transfer and rollback. A dedicated laptop still requires an expendable VM. No MSI cleanup or VM preparation.

Require explicit authorization for preparations, eligible media, installations, harness/exception, transfer, VM creation, fixtures, each case and rollback/teardown. Verify clean guest and powered-off checkpoint on each applicable serviced A2 baseline. Use two synthetic standard users, bounded dedicated NTFS test volumes, an independent expected manifest and only approved synthetic paths. Disconnect networking and transfer media before testing. No shared folders, clipboard, drag/drop, pass-through, real accounts, credentials or synchronized storage. Refuse ambiguous identity, containment failures, unexpected access, depleted headroom or unsafe fixtures. Preserve sanitized evidence only. No destructive experiments.
