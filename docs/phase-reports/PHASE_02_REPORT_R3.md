# PE-02/r3 — Controlled parallel development

**Owner approved 2026-12-20 · R1–R7 including P04A-EX-01.** The owner reviewed the complete revision and explicitly accepted the restrictions, residual risks, mitigations, expiry and invalidation terms. Authority extends to documentation, isolated 04A development, synthetic debug tests and reporting. Stop at the report for owner review. No staging, commit or push.

## Scope and decision record

This amends sequencing in [project rules](../../AGENTS.md) and [PE-02/r2](PHASE_02_REPORT_R2.md) only. [01](PHASE_01_REPORT.md), [r1 contracts](PHASE_02_REPORT.md), [FV1](PHASE_02_FEASIBILITY_VALIDATION_PLAN.md), C1–C6, the original Phase 03 authorization and dated evidence retain their original scope. There is no retrospective execution authority or general permission to overlap phases.

| Decision | Binding effect |
|---|---|
| R1 | Permit independent synthetic 04A development while 03B remains open, with no dependence on unvalidated filesystem security. |
| R2 | Accept 03A as complete on the [recorded evidence](PHASE_03_REPORT.md), subject to its limitations. Preserve implementation, manifest, lock, feature graph, dependency reviews, caches, logs including corrections, receipts and artifacts. Assess impact and retest affected behaviour after changes. |
| R3 | Keep [03B](../phases/PHASE_03B.md) mandatory and Phase 03 open. Every V01–V12 requires genuine native acceptance. No waiver, downgrade, simulated substitute or credit for an unexecuted case. |
| R4 | Split Phase 04. Only [04A](../phases/PHASE_04A.md) gets trusted synthetic inputs. Reserve native adapters, verification of equality, live storage and persistent fingerprints for 04B. |
| R5 | Accept **P04A-EX-01** below under every listed condition. Require current preflight before use and prefer verified compliant tooling. |
| R6 | Document this decision, implement and review 04A autonomously, run its authorized tests, record evidence and assess readiness. Stop on security failure, exception invalidation, unauthorized capability or need for further permission. |
| R7 | Enforce the [04B entry gate](../phases/PHASE_04B.md). Require genuine 03B acceptance, formal owner closure of 03, 04A acceptance, compatibility and security review and new owner authorization. No automatic progression. |

Sequence: 01 complete → 02 closed for C6 → 03A accepted → **03B and 04A independent** → review and owner gate → 04B → whole-04 acceptance. Phases 05 (AI), 06 (operations), 07 (GUI), 08 (testing) and 09 (release) retain separate gates. Both 03 and 04 remain open pending their full exits.

### Evidence boundary and environments

03A includes read-only Windows traversal, scope, ancestors, exclusions and attributes, lossless names and identities, bounded scheduling, cancellation, reconciliation, staged private SQLite publication, progress, versioned pages and cancellable reads. The original review covered 36 dependency packages, 3,227 extracted files, seven build scripts and project `serde_json` 1.0.157. The frozen debug run passed 12/12 groups: 4,096 files, 17 pages, peak 1,024 pending entries, 40 cancellations (p95 acknowledgement 0.016 ms, drain 13.5135 ms), checkpoint 415/415. This supports ordinary implementation behaviour only.

The MSI is for independent development. No further cleanup, virtualization upgrade, feature/configuration change, Windows image acquisition, VM provisioning or hazardous work. Preserve personal and networking lab VMs. The ThinkPad expected **2026-12-26** is a candidate only. Its availability grants no inspection, transfer, installation, provisioning, execution or rollback authority. See [03B containment](../phases/PHASE_03B.md).

### Unchanged decisions

- **A1:** The ratified workspace snapshot governs in place of the missing master PDF. Assess any later copy.
- **A2:** Serviced Windows 11 25H2 and 26H2 x64; patched Evergreen WebView2 for the desktop.
- **A3:** Written 26 CSS px status bar and stacking below 760 CSS px. Preserve all design documents, layout and navigation, interactions, components, prototypes, Windows 7 Aero Light and pixel-art assets. No presentation work here.
- **A4:** External Send requires exact-payload preview and affirmative single-use confirmation.
- **A5:** Access-restricted same-volume NTFS quarantine, no destructive fallback.
- **A6:** Resolved history limited to 30 days or 10,000 entries, whichever comes first. Protect active decisions, unresolved records and Recovery data.
- **P-SPACE-01:** Still open before release. Same-volume movement normally retains allocation. No promise of reclaimed bytes, deletion, expiry or purge.

Keep Rust/MSVC, Tokio, windows-rs, SQLite, Serde, Tauri 2, Svelte/TypeScript, Vite, WebView2, custom CSS and the approved optional provider/BYOK and credential boundaries. Local mode remains account-free. Isolated algorithms use only the required Rust subset.

## 04A contract and evidence

The [04A specification and sixteen acceptance groups](../phases/PHASE_04A.md) and [04B prerequisites](../phases/PHASE_04B.md) form part of this revision. Use a separate Rust workspace, manifest and lock. Aim for standard-library-only code without dependencies, custom builds, proc macros, unsafe Rust, Windows APIs, SQLite or network libraries. Forbid unsafe code and review actual capabilities. Standard-library availability alone cannot enforce isolation. Review any necessary graph or feature change before compilation.

Trusted generator → immutable `AnalysisInputV1` → deterministic rules → `AnalysisResultV1` → independent assertions. Keep data acquisition outside. Carry schema, scope, generation, entry and parent, native UTF-16 name, type, volume and file identity and reliability, logical and optional allocated size, link evidence, attributes, creation/modification and freshness, availability, coverage, protection, evaluation time, rule version and simulated Recovery. Reject or conservatively classify inconsistent evidence. Never interpret a name as an OS request.

Return versioned pages and summaries, entry binding, classification, rule and explanation, confidence, risk, advice, coverage and reasons, unverified candidate status and conditional estimates. Every new recommendation is Pending and cannot execute. Preserve lossless integers. A supplied hash, name, age or size cannot prove content. Keep selection uses identities; either member in Recovery blocks the pair. Unknown coverage, conflicting links, shared allocation or protection preclude unsupported savings. Reassess on changes to scope, generation, rules, parameters, item evidence, Keep or Recovery.

Preserve [resource ceilings](PHASE_02_REPORT_R2.md): one scan, four blocking readers/two per volume, two hash jobs, 1 MiB chunks, one SQLite writer/two readers, all unused here. Pending ≤1,024 entries **and** 8 MiB; requests ≤64 KiB, replies ≤512 KiB, pages default 100/max 250; progress ≤5/s if emitted, cancel acknowledgement ≤250 ms p95, drain measured separately. Bound ingestion, grouping, aggregation, retained state and cancellation units. Reject over-capacity work explicitly. No per-item task fan-out. Index-backed scaling and performance verification remain later work.

**Rework:** identity and hard-link assumptions are high risk. Coverage, allocation, duplicate semantics and policy boundaries may change. Keep models versioned and independent of SQLite. If 03B exposes a defect, stop affected assumptions, identify invalid evidence, correct the underlying problem under separate authority, update contracts/fixtures, rerun affected tests and require fresh acceptance. Retain unaffected evidence with impact assessment. Synthetic timings cannot establish product performance. Unavailable containment leaves 03B open.

## P04A-EX-01

**Disposition · 2026-12-20:** Expired upon completion of the [approved development and test scope](PHASE_04A_REPORT.md). No authority remains for further builds or execution under this exception. The following records the original terms.

**Temporary tooling exception · explicitly approved 2026-12-20 by the product owner.** Applies on the verified MSI development laptop only, official `x86_64-pc-windows-msvc` Rust/Cargo 1.100.1. Limited to embedded `serde_json` **1.0.150 in Cargo** (`3acc79c0c841844675bc53a605922dbfc441e750`) and **1.0.145 in the rustc driver** (rustc `20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`). Existing verified standard library, Build Tools 18.13.2, MSVC 19.52.37032, linker 14.52.37032.0, SDK 10.0.26100.9457. No other parser copy excepted. The [Microsoft catalog discrepancy](PHASE_02_REPORT_R2.md#security-holds) remains unresolved. No installation authority.

**Rationale and risk acceptance.** No compliant verified stable replacement was identified at approval. Trusted inputs, a minimal independent graph and offline local work reduce exposure. The [advisories and ranges](PHASE_02_FEASIBILITY_VALIDATION_PLAN.md#parser-decision) are RUSTSEC-2026-0649, -0650 and -0659. The owner accepts residual risk of:

1. T1: parser denial of service, stack/resource exhaustion or abnormal termination.
2. T2: unidentified reachable parser paths, including Cargo's `raw_value` exposure.
3. T3: unexpected configuration, flags, targets, dependency metadata or build logic increasing exposure.
4. T4: interruption and incomplete outputs needing verification.
5. T5: embedded supply-chain vulnerabilities despite official provenance.
6. T6: limits of directory isolation on the host; it provides no VM boundary.
7. T7: new or revised advisories or reachability evidence invalidating assessment.

**Permitted use:** isolated 04A preparation and source review, actual dependency inspection, independent offline lock generation, frozen local non-distributable debug compilation, synthetic unit/integration tests, controlled resource measurements, local debugging, sanitized evidence and reporting. Limit writes to approved source, documentation, independent lock and private lab outputs. No real metadata, user files, live filesystem or database integration, sensitive features, external providers, networked builds, CI, release, signing, packaging, distribution, transfer, deployment, VM or ThinkPad use, other phases, automatic installs/upgrades or permanent exceptions. C2-EX-01 and P03-EX-01 retain their own scope; P03-EX-01A and Route A transfer remain unapproved.

### Mandatory mitigations

| ID | Condition |
|---|---|
| M01 | Standard user only. No elevation, token manipulation or privilege escalation. |
| M02 | Locally authored and reviewed trusted inputs only. No outside projects, unreviewed execution or real data. |
| M03 | Dedicated private 04A lab for home, Cargo cache, target, temporary files, fixtures if needed and evidence. Preserve Phase 03. |
| M04 | Resolve initial lock offline, frozen offline builds/tests, no automatic downloads. Stop on absent or changed inputs. |
| M05 | Before compilation review actual manifest, lock, targets, features, normal/dev/build edges and executable inputs. Reuse verified matching evidence. |
| M06 | Every project/application/build `serde_json` must be reviewed and ≥1.0.157. No waiver. |
| M07 | Built-in MSVC x64 target only. No custom target specifications. |
| M08 | No unreviewed configuration, flags, overrides, scripts or macros, compiler/workspace wrappers, bootstrap or unnecessary JSON diagnostics. Controlled metadata inspection allowed. |
| M09 | Local debug only. No distributable output, production deployment or release performance claims. |
| M10 | Bounded, reviewed, artificial, non-sensitive, reproducible fixtures only. |
| M11 | No scanner, file handles, processes, network, credentials, SQLite, providers, Recovery, mutations or destructive operations in the analysis component. |
| M12 | Apply resource ceilings, bounded workloads, two build jobs maximum. Stop on unexplained exhaustion. |
| M13 | Record tools and checksums; retain successes, failures and prior evidence. Sanitize diagnostics. Verify interrupted outputs before resuming. |
| M14 | Before first build and changed circumstances check expiry, installed identities, official stable release, new security findings, configuration, inputs and changed dependencies. Separate read-only advisory checks from offline builds. |
| M15 | No permanent suppression, weakened policy, security-control change, permanent PATH/environment edits or automatic extension. |

### Expiration, suspension and migration

Expires at the earliest of **next official stable Rust after 1.100.1**, **2027-01-16**, **completion of the approved 04A development scope**, owner revocation or immediate invalidation. No renewal by default. Stop affected use immediately on any trigger:

| ID | Trigger |
|---|---|
| I01–I03 | New applicable Rust/Cargo/embedded finding; material advisory revision; newly reachable affected path outside reviewed assumptions. |
| I04–I06 | Compiler, Cargo, driver or standard-library identity change; replacement/update/unverified modification; unauthorized machine, architecture, platform or target. |
| I07–I09 | Unreviewed build input, dependency or feature change; project parser below floor; untrusted or real inputs. |
| I10–I12 | Lost isolation or unexpected Cargo configuration; forbidden wrapper, override or target; unauthorized network dependency acquisition. |
| I13–I15 | Elevation; operational or sensitive capability expansion; attempted CI, release, packaging, transfer or distribution. |
| I16–I18 | Unexplained integrity mismatch or failed security check; evidence of bypass or unauthorized host modification; expiry or owner revocation. |

Ordinary reviewed source and fixture edits are in scope. Reassess changes to security assumptions or build inputs before further use. Preserve valid work and evidence, record the trigger, risk and affected scope, identify supported correction and obtain any necessary approval. Resume only after satisfaction of the applicable gate. Never suppress, bypass or downgrade findings. Reassess supported stable tooling when available, verify provenance and compatibility, prefer migration with explicit installation approval, revalidate affected evidence and retire the exception.
