# Phase 02 — Technical architecture decision record · PE-02/r2

**Phase 02 closed · C6 approved 2026-12-17 for the native read-only core only · [Subsequent Phase 03 authorization](../phases/PHASE_03.md#authorization)**

**Decision history.** On 2026-12-16 the PIXEL ERA product owner approved the incremental gates in [PE-02/FV1 §5](PHASE_02_FEASIBILITY_VALIDATION_PLAN.md#5-phase-dependency-analysis-and-proposed-gate-revision). The [dated C6 decision and evidence](#10-phase-02-closure) close the core architecture review. The status and proposal below describe the decision point at closure, before the separate Phase 03 approvals.

This record governs evidence placement and approval scope in [Phase 02](../phases/PHASE_02.md). It supersedes the all-at-once reading of [PE-02/r1 §9](PHASE_02_REPORT.md#9-approval-ledger-and-phase-03-readiness). The [Phase 01 findings](PHASE_01_REPORT.md#findings-and-decisions), r1 contracts and FV1 evidence retain their original dates and evidence status. The [project rules](../../AGENTS.md) and Phase 01–09 sequence apply. This revision authorizes documentation only.

## 1. Decisions and scope

### Approved decisions

| ID | Owner decision in force |
|---|---|
| A1 | Use the [ratified workspace snapshot](PHASE_02_REPORT.md#1-owner-decisions-and-source-authority) in place of the unavailable `MASTER_PHASES.pdf`. A later copy requires impact review. |
| A2 | Serviced Windows 11 25H2 and 26H2 x64, patched Evergreen WebView2 for the desktop. Defer other releases and ARM64. |
| A3 | Written design governs the two conflicts: 26 CSS px status bar; stack below 760 CSS px, retain the side pane at 760. Preserve the Windows 7 Aero Light × Retro Pixel Art references. |
| A4 | On `#2`, show the exact payload and require affirmative, single-use Send. The actual interaction still needs separate approval and verification. |
| A5 | Validate access-restricted, same-volume NTFS quarantine first. Recycle Bin deferred. No destructive fallback or claim of immediate reclamation. |
| A6 | Retain resolved activity and decision history for 30 days or 10,000 entries, whichever comes first. Never prune active decisions, unresolved recovery records or quarantined data under this policy. |

**Stack retained:** Tauri 2, WebView2, Svelte + TypeScript, custom CSS, Vite, Rust/MSVC, Tokio, windows-rs, Serde, JSON preferences, embedded SQLite, optional Reqwest provider adapters, Windows Credential Manager and Tauri Bundler / NSIS. Local Analysis Mode remains offline and account-free. Retaining the stack does not select package pins or certify any binary.

**Why narrow the first decision?** Requiring the finished scanner, provider, recovery engine and GUI before their phases could start made approval depend on its own outcome. Paper review alone would miss native build, authorization and storage failures. The owner chose independent, bounded proofs for the first build and full product tests in their original phases. There is no exemption for a failed or missing proof.

### Five gates

| Gate | Decision and timing | State at closure |
|---|---|---|
| Architecture | Define the exact capability set, constraints and acceptance criteria. Sign the core only after the applicable feasibility evidence is accepted. | C6 approved for the scope below |
| Isolated feasibility | Prove primitives with an independent synthetic fixture or review equivalent reproducible evidence. No production implementation is needed. | C2–C5 accepted under C2-EX-01 |
| Implementation acceptance | Once separately authorized, each phase tests its actual product code against its own exit criteria. | 03–09 pending |
| Sensitive feature activation | Require independent evidence and owner authorization for each privileged capability. Lab permission cannot enable production access. | All disabled |
| Release acceptance | Require integrated and packaged evidence on A2 and a recorded disposition of P-SPACE-01 before release. | Pending |

### Approved scope of C6

The only eligible scope is the **native read-only scanner and index contract** in [r1 §§3–5](PHASE_02_REPORT.md#3-proposed-architecture-and-trust-boundaries). The reviewer must be able to identify both the permitted operations and the missing capabilities:

- **Sources:** Rust may read metadata in a user-selected, validated scope under existing rights. Validate the root, ancestors, volume and exclusions. Never follow junctions, symbolic links or unknown reparse points. Skip cloud placeholders and unsupported paths. No hydration, elevation or permission changes. Mark incomplete coverage; never infer deletion from a failed listing. Bounded duplicate comparisons belong to Phase 04.
- **Jobs and results:** typed scope selection, start/cancel/status, bounded progress, pages, details and aggregates only. Rust validates the caller, scope, job, generation, cursor and limits. Preserve lossless identifiers and byte counts. Stop dispatch on cancel, drain outstanding work and serialize cancellation against publication. Keep the preceding snapshot on cancellation or failure.
- **Writes:** read-only refers to **scanned data**. The design needs writes to a separate restricted, per-user index, its staging data and SQLite sidecars. Exclude app storage and Recovery from scans. Deny writes if separation, access or schema safety is uncertain. No credentials, recovery journal execution or modification of source objects. Even temporary database and build writes need specific permission during feasibility work.
- **Excluded from this build:** renderer and privileged IPC, arbitrary path/shell/SQL bridges, cleanup, Move, Restore, vault access, connection tests, provider transport and outbound analysis. A hidden button or a runtime preference is insufficient. Review the actual feature set and entry points before use. Any expansion requires impact review and evidence for the added boundary.

## 2. Evidence carried forward

| Verified observation | Limit of the evidence |
|---|---|
| [r1 §8](PHASE_02_REPORT.md#8-validation-record): in-memory SQLite 3.53.0 rolled back a failed migration; JavaScript decimal strings preserved large counters. Contract examples were reviewed. | No linked Rust SQLite, on-disk durability, typed cross-language integration or product runtime test. |
| [FV1 §§1–2](PHASE_02_FEASIBILITY_VALIDATION_PLAN.md#2-dependency-evidence): the corroborated 2026-12-15 snapshot verified the non-yanked `serde_json` 1.0.157 archive and the three cited advisory fixes. The 22 sampled candidates returned no OSV IDs. | The historical date conflict is resolved for that sample. No project lock, complete transitive review or current security clearance. Reject 1.0.154–156; require 1.0.157 or a newer reviewed compatible patch in every resolved copy, including tools. |
| [FV1 §3](PHASE_02_FEASIBILITY_VALIDATION_PLAN.md#3-windows-workstation-and-smallest-setup): Windows 11 Home x64; Rust, MSVC and SDK not detected in the checked locations. | Inventory is dated, not proof of absence, capacity today or readiness. No fresh host or registry investigation in r2. |

**Evidence boundary:** the table describes the original inputs. [Section 10](#10-phase-02-closure) records subsequent synthetic validation. Product maintainability, enforcement and performance remain unverified. The shell, trusted activation, vault, transport, recovery and product installer have no runtime clearance.

## 3. Core approval ledger

These criteria trace to [Phase 01 D1–D4](PHASE_01_REPORT.md#security-evidence-and-dependency-gates) and [r1 §9](PHASE_02_REPORT.md#9-approval-ledger-and-phase-03-readiness). The owner accepted C1–C5 for the scope above. See [§10](#10-phase-02-closure) for the decision, conditions and evidence.

| ID / reviewer | Required evidence for acceptance | Status |
|---|---|---|
| C1 · Architecture / owner | Sign the scope, threat and refusal rules, target and servicing policy, exact native inputs, IPC/data contracts, schema, resource limits and measurement method. Name maintainers and record any deviation and impact. | Approved; provisional budgets |
| C2 · Build + security · D1/D2 | Before any build steps, review the minimal fixture manifest, lock, target and feature tree, including normal/build/dev dependencies, duplicate parsers, native sources, build scripts, tools, checksums, licenses, provenance and current advisories. Block unexplained versions, unsupported APIs or unresolved security findings. | Passed under C2-EX-01 |
| C3 · Windows build · D1/D2 | Reproduce a clean, locked, offline `x86_64-pc-windows-msvc` compile/link from reviewed inputs. Record compiler, linker, SDK, OS and binaries. Exercise the required read-only Win32 calls on ordinary synthetic data as a standard user. Verify excluded capabilities are absent. | Passed on 26H2 |
| C4 · Rust + security · D2 | In an independent harness, reject unauthorized scope/owner, malformed or oversized input, stale cursors and forbidden operations before access. Demonstrate bounded backpressure, cancellation and a single terminal result against fake work. No renderer required for this native boundary. | Passed in harness |
| C5 · Storage · D3 | Identify linked SQLite and flags, verify security fixes including WAL fixes, private storage and sidecar access, foreign keys and integrity. On a disposable local DB, prove commit, normal reopen/checkpoint, failed migration rollback and preservation of the previous generation on simulated write failure. Verify cache rebuild cannot discard durable records using synthetic sentinel rows. Refuse unsafe storage. | Passed on synthetic DB |
| C6 · Named architecture reviewer | Accept C1–C5 with dated artifact references, exact revision, tested configurations, exclusions and remaining holds. Record approval limited to the **read-only core** or reasons for refusal. | Product owner approved 2026-12-17 |

For C1 the owner accepted the [r1 core budgets](PHASE_02_REPORT.md#numeric-review-budgets) as provisional engineering baselines: one scan, four blocking readers globally/two per volume, at most two hash slots within those readers, 1 MiB chunks, queue caps of 1,024 entries **and** 8 MiB. One writer/two readers; flush at the first of 256 rows, 1 MiB or 100 ms; busy wait ≤2 s. Requests ≤64 KiB, replies ≤512 KiB, 100 default/250 maximum rows, five progress events/s, terminal exempt. Target Cancel acknowledgement ≤250 ms p95; measure drain separately. A6 governs retention. Product measurements belong to 08/09.

Each proof needs a dated source, fixture and lock identity, target/build, reproduction steps, expected and observed results, sanitized logs, reviewer and disposition. Verify the provenance of supplied results. Record gaps by A2 configuration; one build cannot certify the other. Reopen affected checks on version, feature, authority or storage changes. Review actual product locks **before use**; fixture locks cannot approve them.

**Exit rule:** C1–C5 accepted → C6 dated scoped signature → separate explicit Phase 03 authorization. No Phase 03–09 product is required to produce C1–C5. A missing core proof stops sign-off. A missing out-of-scope proof keeps the capability excluded; it does not pass by deferral.

## 4. Smallest practical validation environment

### Which checks need a VM?

| Class | Least environment and permitted scope after authorization | Evidence boundary |
|---|---|---|
| R · Read-only, no installation | Existing tools: inspect contracts, numeric budgets, supplied manifests, locks, provenance, signatures, advisories, logs and tool inventories. No downloads of dependencies, generated files or execution of supplied code. | Can support C1/C2 and review independent results. A document review alone cannot prove runtime behaviour. |
| T · Low-risk synthetic workspace | Trusted existing tooling in a named temporary directory outside the repository: fake IDs, page and cancellation cases, numeric fixtures, mock denials and in-memory database logic. Explicitly scope creation, writes and teardown. | A directory is not a security boundary. No real vault, network recipients, cleanup, hostile links or unreviewed code. Mocks cannot prove native enforcement. |
| N · Native compilation, no VM by default | Serviced A2 x64 workstation, standard user, isolated caches and disposable synthetic inputs. Resolve and review C2, then run approved C3–C4 probes and separately approved C5 private DB tests. Normal reopen and simulated errors only. | Sufficient route to core evidence. Stop if safe containment, trusted build inputs or private storage cannot be established. No host fault injection or modification of scanned files. |
| V · Disposable Windows VM required | Actual adversarial NTFS/ACL and reparse cases, volume loss, cross-user isolation, bounded disk exhaustion, forced interruption and restart durability; journaled Move/Restore; Windows vault and privileged activation tests; clean installation, upgrade, rollback and uninstall. | Required before accepting those security or lifecycle claims, including applicable Phase 03 edge cases **before its exit**, not before starting unrelated read-only work. |

For V, use an existing approved disposable guest or review reproducible results from one. Follow [FV1 containment rules](PHASE_02_FEASIBILITY_VALIDATION_PLAN.md#4-isolation-strategy-and-evidence-sufficiency): verify the rollback checkpoint, isolate the guest from host storage and clipboard, use synthetic accounts and markers, and disconnect networking for safety tests. Run as a standard user and confine faults to dedicated test volumes. Never target user data, system directories or installed applications for cleanup or recovery. Obtain explicit case and rollback permission. If no suitable guest is available, keep the affected tests open. No Windows edition upgrade, hypervisor setup, purchase or subscription is needed for R/T/N.

### Prioritized Phase 03 setup

The following estimates and candidate versions are historical planning inputs. See [§10](#10-phase-02-closure) for the actual tools and limits on reuse.

**Install nothing now.** First reuse verified tools or an existing build environment. If missing, only the following native tool groups are needed for the proposed local build. The [FV1 acquisition plan](PHASE_02_FEASIBILITY_VALIDATION_PLAN.md#minimum-acquisition-and-resource-plan) supplies sources and estimates. These are candidates, not current patch attestations or installation authority.

| Priority / exact candidate | Why needed | Estimated disk, privilege and effects |
|---|---|---|
| 1 · VS 2026 Build Tools 18.12.2: `Microsoft.VisualStudio.Workload.VCTools`, `Microsoft.VisualStudio.Component.VC.Tools.x86.x64`, `Microsoft.VisualStudio.Component.Windows11SDK.26100` | MSVC C compiler for bundled SQLite, x64 linker, Windows headers and import libraries. Select one serviced 10.0.26100 SDK and required dependencies. | 2–5 GiB transfer, 6–12 GiB installed estimate. Administrator/UAC; shared installer, registry, SDK, servicing and cache, possible reboot. Verify exact component patches and size in the installer preview first. |
| 2 · rustup 1.29.3, minimal Rust 1.100.1 `x86_64-pc-windows-msvc` including Cargo and standard library | Compile Rust, resolve the locked graph and run native tests. No separate Cargo install. | About 118 MiB compressed, 0.6–1.5 GiB installed. Standard user; `.rustup` and `.cargo` under the user profile. Use a process-local tool path. |
| 3 · Fixture-local Cargo inputs and build space, no global package install | FV1 candidates: `tokio` 1.54.2, `windows` 0.62.2, `serde`/`serde_core` 1.0.230, `serde_json` 1.0.157, `rusqlite` 0.44.0 with bundled `libsqlite3-sys` 0.41.0. Select only needed features; verify the actual linked engine. | Allow 5–10 GiB for caches, debug outputs and fixtures. Standard user; downloads and local writes. Build scripts execute code and need review before running. |

Plan **25–30 GiB free** including extraction and headroom, excluding VM images. Recheck free space, component versions, signatures, licenses and servicing before approval. Stop on changed scope, elevation or reboot needs. A full IDE, separate SQLite install, Node update, frontend and Tauri CLI, WebView2 changes, drivers, provider dependencies, NSIS and signing tools are unnecessary for the native scanner. Validate each later toolchain before its first use.

## 5. Deferred implementation acceptance

The existing phase exit criteria still apply. Each phase requires explicit authorization. Before adding a new capability, review its own graph and independent feasibility evidence, including the A5 primitive before approving a recovery method and caller denial before admitting a Tauri surface. The product tests below then verify the actual implementation. These assignments carry forward the [r1 walkthroughs](PHASE_02_REPORT.md#contract-walkthroughs); none is a reported pass.

| Owner | Required product evidence |
|---|---|
| [03 · Filesystem](../phases/PHASE_03.md) | Real graph and feature review; scoped offline traversal, Unicode and long paths, no hydration, partial coverage, notifications and change detection. Verify cancellation versus publication, paged consistency, migration and bounded load. Use V for hazardous Windows and storage failure cases. |
| [04 · Analysis](../phases/PHASE_04.md) | Deterministic local results, physical versus logical totals, freshness, byte equality despite hash collisions, hard links and both Keep choices including a copy in Recovery. |
| [05 · AI](../phases/PHASE_05.md) | Provider and TLS graph, fake vault and mock endpoints, redaction, denial/replay, invalid output and offline fallback. End at a mocked cleanup handoff; no dependency on implemented Phase 06. |
| [06 · Operations](../phases/PHASE_06.md) | Fake-operation denials, then separately approved V fixtures for actual A5 moves, independent restore, journal failures, partial results, restart reconciliation and offline execution. No GUI or provider prerequisite for backend tests. |
| [07 · GUI](../phases/PHASE_07.md) | Before admitting the shell, verify frontend locks, type checks, static build, patched runtime, driver pairing, CSP and isolated Tauri caller denial. Then prove real Rust IPC, trusted activation, all eight routes, A3 at 759/760/761 px and DPI, keyboard, Cancel focus and Keep identity. |
| [08 · Integration](../phases/PHASE_08.md) | Repeat functional, security, storage and offline regressions on both A2 targets. Measure optimized builds against agreed budgets, including large-tree and cancellation cases. No final installer required. |
| [09 · Packaging](../phases/PHASE_09.md) | D4: clean-VM installer and lifecycle, runtime prerequisites, signed artifacts, measured sizes and installed performance. See release conditions below. |

## 6. Sensitive feature activation ledger

**All four capabilities are independently blocked.** Require separate scope review, approved synthetic lab tests, product evidence from the owning phases, trusted interaction checks in 07, relevant 08 regressions and an explicit owner activation decision. Test-only access remains confined to the approved fixture. No renderer or AI may grant itself authority. A grant for one row grants none of the others.

| Capability | Evidence required before activation |
|---|---|
| Source mutation / Move · 06/07/08 | Prove the [A5 primitive](PHASE_02_REPORT.md#6-recovery-architecture--proposed-execution-blocked) in V before relying on it: private same-volume destination, verified identities and Keep copy, refusal on substitution or collision, durable intent, no overwrite or fallback. Require exact complete preview and single-use trusted Move. Do not enable Move without a proven, available restore path. |
| Recovery execution / Restore · 06/07/08 | Independently prove explicit trusted Restore, original parent and identity validation, no overwrite, interrupted intent reconciliation, collision and missing-volume refusal. Only verified success returns to Pending. Preserve uncertain records; never replay automatically. Restore never authorizes new moves. |
| Credential access · 05/07/08 | Prove Windows Credential Manager isolation with synthetic markers in V, endpoint-bound read/replace/remove, changed user or profile, unavailable vault, redaction and status-only responses. No plaintext fallback. Vault access never authorizes transmission. |
| Provider traffic / AI Send · 05/07/08 | Separately approve the A4 interaction. Enforce minimized exact payload, intended recipient/route, model and snapshot binding. Prove zero dispatch for denial, changes, expiry, revocation or replay and one request to a mock for a valid grant. No automatic resend, redirect or failover. Require the credential gate when credentials are used. A deliberate `#6` connection test carries no scan data and grants no analysis permission. |

## 7. Release conditions

Release requires the 08 report and 09 evidence for the exact shipped configuration on both A2 targets: reviewed final locks and native binaries, current advisories, notices, signing and checksums, validated Tauri Bundler/NSIS inputs, verified Evergreen present/missing and offline paths, clean install and lifecycle tests. Demonstrate that upgrades, failed migrations, rollback, uninstall and reinstall preserve credentials, quarantined data and outstanding recovery records. Report actual package variants and installed resource measurements. Resolve unsafe behaviour and record deviations before release sign-off.

**[P-SPACE-01](PHASE_02_FEASIBILITY_VALIDATION_PLAN.md#6-outstanding-product-requirement-reclaiming-space) remains open.** Before final release the owner must record whether to accept recoverable moves with no immediate space gain and truthful reporting, or require a separately reviewed reclamation feature. Distinguish candidate bytes, bytes in Recovery and observed free space. This is a release decision, not a Phase 03 prerequisite. There is no authorization for permanent deletion, emptying quarantine or automatic purge.

## 8. Owner approvals still needed

1. Decide [Phase 03 toolchain use](#phase-03-readiness) and separately authorize the phase start.
2. Authorize any system changes, fixture teardown, or VM cases and reset scopes separately.
3. Approve later scope expansions, trusted interactions and each sensitive activation independently. Resolve P-SPACE-01 and authorize release separately.

## 9. Revision and file record

Documentation-only revision against `master` at `38565bf22da094e14dd360d923ce6a3dc788072f` plus the existing working copy. Git blob IDs below identify entry bytes without filters.

| File changed by r2 | Change |
|---|---|
| `docs/phase-reports/PHASE_02_REPORT_R2.md` | New decision record and approval ledger. |
| [docs/phases/PHASE_02.md](../phases/PHASE_02.md) | Align current status, scope and exit checklist with the approved gates. Entry `ff6efc107af6c371e2440bb13cf3216d0127f9a2`. |
| [README.md](../../README.md) | Point planning status to r2. Entry `528fe56e7747a21297bab9a8b7c4818ac8b03784`. |

Historical evidence: [PE-02/r1](PHASE_02_REPORT.md) `a80a011dffd43484c68bf474cd19a878068e8079` and [PE-02/FV1](PHASE_02_FEASIBILITY_VALIDATION_PLAN.md) `336e9dc82afacee622244f4bcff353c4664455c2`. No installation, experiment, implementation, activation or phase start is authorized by this record.

## 10. Phase 02 closure

**2026-12-17 · C6 approved.** The PIXEL ERA product owner, acting as the designated architecture reviewer, explicitly approved the following in conversation after reviewing C1–C5:

> I explicitly approve C6 and the narrowly scoped read-only core architecture under PE-02/r2, subject to all recorded limitations.

**Approved baseline:** `main` at `49e57d43d8692d5d08e0a37d857010875520e0cf`; PE-02/r2 Git blob `7e0c7af832042bf548b586f96bf1841d3209dcb9` before this closure entry. The decision covers [§1](#1-decisions-and-scope) and the [r1 core contracts](PHASE_02_REPORT.md#3-proposed-architecture-and-trust-boundaries): scoped metadata reads, bounded jobs and results, and separated private index writes. A1–A6 remain binding. No source changes, arbitrary bridges, renderer, Move, Restore, vault, provider access or AI Send are approved by C6. P-SPACE-01 remains open under [§7](#7-release-conditions).

### Accepted feasibility evidence

OpenCode conducted the technical review on 2026-12-17 as a standard user on Windows 11 26H2 x64 `26300.10253`, `x86_64-pc-windows-msvc`. Actual inputs: official Rust/Cargo 1.100.1, Build Tools 18.13.2, MSVC 19.52.37032, linker 14.52.37032.0, Windows SDK 10.0.26100.9457. The isolated fixture used Tokio 1.54.2, windows 0.62.2, Serde/core/derive 1.0.230, serde_json 1.0.157, rusqlite 0.44.0 and bundled libsqlite3-sys 0.41.0.

| Gate | Result accepted by the owner |
|---|---|
| C2 | After the initial toolchain stop and explicit C2-EX-01 approval, all 36 archive checksums matched the registry and lock; 3,227 extracted files matched. Reviewed features, licenses, provenance, native sources, seven build scripts and host macros. Two `syn` major versions serve different macros. No additional host parser. OSV and RustSec returned no applicable findings for the locked graph at review time. |
| C3 | Clean frozen offline debug build and Windows link in 66 s. Two synthetic NTFS entries had exact UTF-16 paths, distinct stable 128-bit IDs and correct sizes. Metadata-only probe; source hashes unchanged. Reviewed imports and entry point for excluded capabilities. |
| C4 | Six test groups passed: denial before simulated access, request and page limits, backpressure, bounded workers and drain, terminal serialization, batch thresholds. Across 40 synthetic cancellations, p95 acknowledgement was 400 ns and p95 drain 70.4 µs. Cancellation won all 64 races; a separate deterministic case covered publication first. |
| C5 | Linked SQLite 3.55.0 matched upstream source ID and C SHA3-256, including the WAL-reset fix. WAL, FULL sync, strict tables, foreign keys, trusted schema off and extension loading omitted. Private DB, backup and live WAL/SHM ACLs verified; eight unsafe metadata cases refused in simulation. Busy checkpoint returned in 211 ms; subsequent checkpoint 11/11. Failed v2 migration rolled back to v1; failed publication preserved generation 2 on reopen. Cache rebuild to 4 retained four durable sentinels. Integrity OK; no FK violations. |

**Limits:** These are fixture observations, not scanner throughput, user-visible cancellation latency, production durability or release benchmarks. No 25H2 run, product implementation or packaged verification. [Class V tests](#which-checks-need-a-vm) remain required for applicable adversarial NTFS, cross-user, volume loss, exhaustion and interruption claims. Test applicable edge cases before Phase 03 exit. Both A2 targets still require integrated evidence.

**Evidence location:** `%TEMP%\opencode\pe02-core\` on the validation workstation, outside Git. `fixture\Cargo.toml` SHA-256 `779d9cda17345400a578c0bda04ce655220ecb77ceedc84b521886a647a51991`; `fixture\Cargo.lock` SHA-256 `d2c48afdca0e9e558c47167e3930ff273caf7896ebda93406602894624be2b0c`. The local `evidence\` records below identify reproduction steps, source and binary hashes and logs. Their earlier pending-C6 statements describe the pre-approval run. The summary here survives temporary storage cleanup.

| Local result record | SHA-256 | Supporting evidence |
|---|---|---|
| `C2-result.txt` | `ce6f38af46b52ffaffc6ee304e8e09acfe18a7db28f4b9dbdbd1ad64815006e7` | `audit.json`, `osv.json`, `rustsec.json`, `tree.txt` |
| `C3-result.txt` | `d84277f93f06efdbef83bc4e74fa2f13b87de60abe97798626909cef23ad254c` | `C3-build-sanitized.txt`, `C3-imports.txt`, `C3-run.txt` |
| `C4-result.txt` | `d1ea8e2607215c2be55500c2247de714b2812010aaa64b2d5a208b345216ed62` | `C4-tests.txt` |
| `C5-result.txt` | `5395b6d6ab2c41b916ab53d9697fbced67b0725db1dbadfd06d1d138f5b63b6f` | `C5-tests.txt`, `sqlite-upstream.txt` |

### Security holds

**C2-EX-01 — Phase 02 feasibility only.** The owner's exception covered only `serde_json` embedded in the verified official Windows MSVC x64 Cargo 1.100.1 (1.0.150) and rustc driver 1.100.1 (1.0.145). Both fall within the [three advisory ranges](PHASE_02_FEASIBILITY_VALIDATION_PLAN.md#parser-decision). Cargo enables `raw_value`; tooling denial of service and unidentified paths remain residual risks. Standard user, trusted synthetic inputs, private caches, frozen offline builds, built-in target, no wrappers, custom target JSON or unnecessary JSON diagnostics. No production implementation, release build or permanent advisory suppression. Application and project build dependencies still require reviewed `serde_json` ≥1.0.157 in every copy.

Expiry is the **next official stable Rust release or 2027-01-16, whichever comes first**. A new applicable finding or toolchain change invalidates the exception immediately. Reassess the next stable and adopt compatible patched official tooling when available, with installation approval. Closure grants no further use, regardless of the calendar deadline.

**Microsoft catalog discrepancy — unresolved.** For Build Tools 18.13.2 the independent comparison of `VisualStudio.vsman` found:

| Representation | Bytes | SHA-256 |
|---|---:|---|
| Channel declaration | 32,010,258 | `f20d9f1ee37641a79e4ae049ae4fbb8727d65aee2837e5609caf84623d8bb70f` |
| CDN response | 18,824,106 | `3f82f14d31c63915cdf1e3caee5c562bb937727423e0d557abe52594addfc29f` |

The owner authorized the signed, checksum-verified bootstrapper and official installer with built-in verification. Setup exited 0 with no reported integrity failure. This does not cryptographically reconcile the catalog.

### Phase 03 readiness

**Architecture approved; implementation on hold.** The 2026-12-17 assessment found no supported patched stable upgrade. The installed toolchain built the fixture but fails the parser floor for Phase 03. C2-EX-01 cannot carry forward. Prefer a compatible verified official release meeting the floor for both tools.

**Alternative for explicit owner decision only — P03-EX-01 (proposed, not granted):** allow only those same two embedded copies on this workstation for local, non-distributable Phase 03 scanner/index development and debug tests. Retain the controls, residual risks, invalidation triggers, upgrade obligation and original expiry ceiling above. Exclude other phases, CI, packaging, release, real user data and sensitive capabilities. No project dependency waiver. Stop on expiry, new applicable findings or changed inputs pending review.

Separately require an explicit Phase 03 start instruction. Review the actual project's manifest, lock, target, features, native inputs, scripts, licenses, checksums and advisories before building. The fixture lock does not approve the product graph. [Phase 03](../phases/PHASE_03.md) owns traversal, incremental indexing, cancellation, bounded delivery and Windows acceptance tests.
