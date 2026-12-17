# Phase 01 - Project Audit

Status: COMPLETED

[Audit report and Phase 02 handoff](../phase-reports/PHASE_01_REPORT.md) — findings recorded; architecture approval remains pending.

## Source
MASTER_PHASES.pdf

## Objective

Audit the project and validate the proposed Windows-first architecture. Give Phase 02 evidence for each decision, including what is still unknown.

## Inputs

- [Proposed stack, phase plan and design references](../../README.md), repository inventory, Git state and any existing dependency or build records.
- `MASTER_PHASES.pdf` is referenced but unavailable here. Start with the nine phase files; reconcile the PDF if supplied or record the agreed replacement baseline and any unresolved scope questions.

## Requirements

- Inventory documentation, implementation, assets, dependencies and missing inputs. Distinguish active requirements from sample data, comparisons and historical references. Preserve the design and prototype as the review baseline.
- For each preferred technology, check compatible versions, supported Windows releases and architectures, maintenance, security advisories, licensing, build prerequisites, resource cost and integration complexity. Cite dated evidence and distinguish documentation review from observed results.
- Trace an offline scan through Recovery and a separate opt-in AI request. Identify privilege, privacy, performance and recovery risks at each boundary.

## Implementation Notes

| Validation area | Questions to resolve |
|---|---|
| Desktop and build | Can the Rust MSVC toolchain, Windows SDK, Tauri 2, WebView2, Svelte, TypeScript and Vite work together? Check CSS glass, DPI scaling, keyboard focus and shell behaviour against the prototype. |
| Native operations | Check windows-rs coverage for file identity, long paths, reparse points, cloud placeholders, Credential Manager and recoverable moves. Can a standard user reliably prevent a permanent fallback and identify an item for restore? |
| Work and storage | Evaluate Tokio blocking-work limits, Serde IPC payloads, embedded SQLite bindings, transaction cost, cancellation and change detection on multiple volumes. |
| Providers | Check Reqwest TLS, streaming, timeout and redirect controls against the [adapter requirements](PHASE_05.md). Identify differences in provider authentication and structured output. |
| Test and distribution | Check Cargo Test and Vitest. Evaluate `tauri-driver` with Microsoft Edge WebDriver against the target WebView2 versions. Check Tauri Bundler / NSIS, signing and offline runtime provisioning. |

For any necessary alternative, record the affected technology, reason, compatibility, performance and security effects, migration impact and verification needed. Submit it for Phase 02 review.

## Out of Scope

Application scaffolding, dependency installation, production code, real cleanup, live credentials, design changes and final stack approval.

## Tests

- Walk through the [interaction rules](../design/INTERACTIONS.md) with no network or key, denied access, cancellation, a changed target and an unavailable recovery item. Record where the proposed platform might break a rule and a compatible technical mitigation.
- Review the [benchmark plan](PHASE_08.md) for measurable targets and available Windows environments. Identify any feasibility checks that need an isolated Windows fixture; mark unperformed checks as unverified.

## Deliverables

Audit report with source and design inventory, compatibility matrix, supporting evidence, proposed mitigations, alternatives and blocking questions for [Phase 02](PHASE_02.md).

## Exit Criteria

Each dependency and critical flow has a supported, unsupported or unverified finding. Each gap has an owner and a verification step. Unresolved blockers are visible to Phase 02 and prevent approval of the affected design.

## Completion Checklist

- [x] Record the source baseline and discrepancies.
- [x] Review the compatibility matrix and safety assumptions.
- [x] Hand off the findings and outstanding decisions to Phase 02.
