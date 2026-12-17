# Phase 02 — Technical architecture decision record · PE-02/r2

**Gate rules approved · Read-only core approval pending · Phase 02 in review · Phase 03 NO-GO**

**Decision recorded 2026-12-16.** The PIXEL ERA product owner approved the incremental gates in [PE-02/FV1 §5](PHASE_02_FEASIBILITY_VALIDATION_PLAN.md#5-phase-dependency-analysis-and-proposed-gate-revision). A named reviewer still has to accept the core evidence and sign the exact scope. Starting Phase 03 requires a separate owner instruction.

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

| Gate | Decision and timing | State at r2 |
|---|---|---|
| Architecture | Define the exact capability set, constraints and acceptance criteria. Sign the core only after the applicable feasibility evidence is accepted. | Rules approved; technical sign-off pending |
| Isolated feasibility | Prove primitives with an independent synthetic fixture or review equivalent reproducible evidence. No production implementation is needed. | Core proofs pending |
| Implementation acceptance | Once separately authorized, each phase tests its actual product code against its own exit criteria. | 03–09 pending |
| Sensitive feature activation | Require independent evidence and owner authorization for each privileged capability. Lab permission cannot enable production access. | All disabled |
| Release acceptance | Require integrated and packaged evidence on A2 and a recorded disposition of P-SPACE-01 before release. | Pending |

### Proposed scope for the first signature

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

**Unverified assumptions:** the exact native graph builds and remains maintainable; selected Win32 projections meet the read boundary; bounded work and cancellation work together; the linked SQLite configuration protects private state and rolls back safely. The shell, trusted activation, vault, transport, recovery and installer have no runtime clearance. No performance target has been measured.

## 3. Core approval ledger

These are the **remaining Phase 02 blockers for the narrow scope**. The IDs trace to [Phase 01 D1–D4](PHASE_01_REPORT.md#security-evidence-and-dependency-gates) and [r1 §9](PHASE_02_REPORT.md#9-approval-ledger-and-phase-03-readiness). All rows are open. The decision owner may use supplied evidence meeting the same criteria instead of authorizing work on this machine.

| ID / reviewer | Required evidence for acceptance | Status |
|---|---|---|
| C1 · Architecture / owner | Sign the scope, threat and refusal rules, target and servicing policy, exact native inputs, IPC/data contracts, schema, resource limits and measurement method. Name maintainers and record any deviation and impact. | Pending decision |
| C2 · Build + security · D1/D2 | Before any build steps, review the minimal fixture manifest, lock, target and feature tree, including normal/build/dev dependencies, duplicate parsers, native sources, build scripts, tools, checksums, licenses, provenance and current advisories. Block unexplained versions, unsupported APIs or unresolved security findings. | No resolved graph |
| C3 · Windows build · D1/D2 | Reproduce a clean, locked, offline `x86_64-pc-windows-msvc` compile/link from reviewed inputs. Record compiler, linker, SDK, OS and binaries. Exercise the required read-only Win32 calls on ordinary synthetic data as a standard user. Verify excluded capabilities are absent. | No build proof |
| C4 · Rust + security · D2 | In an independent harness, reject unauthorized scope/owner, malformed or oversized input, stale cursors and forbidden operations before access. Demonstrate bounded backpressure, cancellation and a single terminal result against fake work. No renderer required for this native boundary. | No boundary proof |
| C5 · Storage · D3 | Identify linked SQLite and flags, verify security fixes including WAL fixes, private storage and sidecar access, foreign keys and integrity. On a disposable local DB, prove commit, normal reopen/checkpoint, failed migration rollback and preservation of the previous generation on simulated write failure. Verify cache rebuild cannot discard durable records using synthetic sentinel rows. Refuse unsafe storage. | No on-disk proof |
| C6 · Named architecture reviewer | Accept C1–C5 with dated artifact references, exact revision, tested configurations, exclusions and remaining holds. Record approval limited to the **read-only core** or reasons for refusal. | No signature or approval date |

For C1, accept or revise the [r1 numeric proposals](PHASE_02_REPORT.md#numeric-review-budgets) explicitly. The core proposals include one scan, four blocking readers globally/two per volume, 1 MiB chunks, queue caps of 1,024 entries **and** 8 MiB, one writer/two readers, 64 KiB requests, 512 KiB replies, 100 default/250 maximum rows and five progress events/s. Include the batch, wait and cancellation limits in the decision. A6 alone is an approved retention limit. Record later feature budgets before their scope is approved; measurements belong to 08/09.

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

1. **Next:** name the core reviewer, accept or revise C1 contracts and limits, and choose supplied evidence or a named local synthetic validation scope. No need to approve the gate split again.
2. **If local work is chosen:** authorize the exact tool components missing after inventory, machine, disk impact and privileges. Authorize any system change or reboot explicitly. Separately authorize the fixture location and lifecycle, dependency acquisition/cache and lock generation. Review C2 before allowing build scripts, compilation and C3–C4 runs. Authorize C5 database writes, rollback cases and teardown specifically.
3. **After evidence review:** record C6 with date, reviewer, scope, revision and residual holds. Issue a separate Phase 03 start instruction if desired. No automatic transition.
4. **Only when needed:** approve each lab case, guest and reset scope before V testing; approve later scope expansions, trusted interactions and each sensitive activation independently. Resolve P-SPACE-01 and authorize release separately.

## 9. Revision and file record

Documentation-only revision against `master` at `38565bf22da094e14dd360d923ce6a3dc788072f` plus the existing working copy. Git blob IDs below identify entry bytes without filters.

| File changed by r2 | Change |
|---|---|
| `docs/phase-reports/PHASE_02_REPORT_R2.md` | New decision record and approval ledger. |
| [docs/phases/PHASE_02.md](../phases/PHASE_02.md) | Align current status, scope and exit checklist with the approved gates. Entry `ff6efc107af6c371e2440bb13cf3216d0127f9a2`. |
| [README.md](../../README.md) | Point planning status to r2. Entry `528fe56e7747a21297bab9a8b7c4818ac8b03784`. |

Historical evidence: [PE-02/r1](PHASE_02_REPORT.md) `a80a011dffd43484c68bf474cd19a878068e8079` and [PE-02/FV1](PHASE_02_FEASIBILITY_VALIDATION_PLAN.md) `336e9dc82afacee622244f4bcff353c4664455c2`. No installation, experiment, implementation, activation or phase start is authorized by this record.
