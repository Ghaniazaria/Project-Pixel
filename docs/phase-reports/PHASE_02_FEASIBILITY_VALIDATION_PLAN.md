# PIXEL ERA — Phase 02 feasibility validation plan

**PE-02/FV1 · Planning supplement · Phase 02 in review · Phase 03 NO-GO**

**Recommendation:** obtain an already provisioned, disposable Windows 11 x64 VM or equivalent reproducible evidence before buying or installing anything on the workstation. Start with a locked, native-only dependency review. Reserve file-operation tests for synthetic data in an isolated guest. The parser date concern can be narrowed to a verified release candidate; the full build and recovery guarantees are still unproven.

[PE-02/r1](PHASE_02_REPORT.md) remains the decision record (input Git blob `a80a011dffd43484c68bf474cd19a878068e8079`). This supplement updates evidence and **proposes** a gate interpretation. It neither amends [Phase 02](../phases/PHASE_02.md) nor grants implementation, installation, system-change or experiment permission. [Project rules](../../AGENTS.md) and the existing phase order apply.

**Fixed constraints:** A1 ratified workspace; A2 serviced Windows 11 25H2/26H2 x64 and patched Evergreen; A3 written design for the 26 px status bar and stacking below 760 px; A4 one informed, single-use Send on `#2`, subject to separate interaction approval; A5 private same-volume NTFS quarantine first, no destructive fallback; A6 resolved history limited to 30 days or 10,000 entries, whichever comes first. A6 never expires quarantined objects or unresolved records. Keep the Windows 7 Aero Light × Retro Pixel Art references, optional BYOK architecture and account-free local operation.

## 1. Clock and evidence window

**Supplemental evidence cutoff: 2026-12-15 07:18:43 UTC, as observed on the Windows validation host and corroborated externally.** Use this window for the package observations below. Retain 2026-12-06 as the historical cutoff in r1. The later records no longer require exclusion solely because they postdate r1. This is a dated host/feed snapshot, not a permanent assertion about the latest release.

| Read-only check | Observed result | Interpretation |
|---|---|---|
| Windows `DateTimeOffset` | `2026-12-15 14:12:35 +07:00`, `07:12:35 UTC`, SE Asia Standard Time | Local time and UTC conversions agree. |
| `w32tm /query /status` | Local CMOS Clock, leap indicator 3, stratum 0, no successful synchronization reported | **Unsynchronized service.** Do not rely on this clock alone. No resync or configuration change made. |
| [Windows time comparison](https://learn.microsoft.com/en-us/windows-server/networking/windows-time-service/windows-time-service-tools-and-settings) via `w32tm /stripchart /computer:<server> /samples:2 /dataonly` | `time.windows.com`: −0.402, −0.400 s; [time.google.com](https://developers.google.com/time): −0.465, −0.564 s. One [time.nist.gov](https://www.nist.gov/pml/time-and-frequency-division/time-distribution/internet-time-service-its) sample: −0.406 s. | Independent NTP comparisons agree to within 0.6 s of the host in this sample. These are offsets, not authenticated timestamps. |
| Independent HTTPS `Date` responses | Google `generate_204`, Cloudflare, Microsoft Learn and crates.io: Dec 15, 07:12:37–38 GMT. OSV: Dec 15, 07:14:45 GMT. | Supports the calendar day independently of the Windows Time status. An unsuccessful time.gov CGI lookup was excluded. |

Repeat the UTC, offset and independent HTTPS checks at acquisition and sign-off. If sources disagree on the day or certificate validity, stop selection and investigate. Log source, retrieval time, registry publication and advisory issue date separately. No clock change is needed for this plan.

## 2. Dependency evidence

### Parser decision

**Verified within the observed feed window:** the [crates.io release record](https://crates.io/api/v1/crates/serde_json/1.0.157) and [Cargo sparse index](https://index.crates.io/se/rd/serde_json) list `serde_json` 1.0.157, published 2026-12-07 03:08:15 UTC, not yanked, minimum Rust 1.71. SHA-256 of the [published archive](https://static.crates.io/crates/serde_json/serde_json-1.0.157.crate), 160,492 bytes hashed in memory without extraction or execution, matched both records:

`debc07d7854b58dfc9e9b75c1ed833dbc8fa7e5a1458fc0c7e33d217567eb9cc`

| RustSec record | Reported / issued (2026) | Affected range → first patch |
|---|---|---|
| [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649.html) — raw-value validation | Dec 6 / Dec 7 | `>=1.0.131, <1.0.157` → 1.0.157 |
| [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650.html) — untrusted parsing stack exhaustion | Dec 6 / Dec 7 | `>=1.0.29, <1.0.157` → 1.0.157 |
| [RUSTSEC-2026-0659](https://rustsec.org/advisories/RUSTSEC-2026-0659.html) — invalid error text | Dec 6 / Dec 8 | `>=1.0.105, <1.0.156` → 1.0.156 |

**Proposed D2 revision:** require 1.0.157 or a newer reviewed, compatible patch in **every resolved copy**, including build tools. Reject 1.0.154 and 1.0.155 (all three matches) and 1.0.156 (0649/0650). The three issues are addressed by the observed 1.0.157 release. Keep strict byte, nesting, collection and schema limits. Hash agreement establishes artifact consistency, not publisher independence or dependency-graph safety.

### Candidate matrix — no package selection approved

Rechecked [Cargo registry](https://crates.io/) release, yank, Rust floor and dependency records and [npm registry](https://registry.npmjs.org/) versions, deprecation, engines and peers. Publication and compatible declared ranges are screening evidence. They do not prove native builds, long-term maintenance or binary integrity. Retain the preferred stack; no new framework is needed.

| Scope | Candidates from the supplemental snapshot | Compatibility and maintenance assessment |
|---|---|---|
| Native toolchain | [Rust/Cargo 1.100.1 stable](https://static.rust-lang.org/dist/channel-rust-stable.toml) MSVC x64; [rustup 1.29.3](https://static.rust-lang.org/rustup/release-stable.toml); [VS 2026 Build Tools 18.12.2](https://learn.microsoft.com/en-us/visualstudio/releases/2026/release-history); serviced Windows 11 SDK 10.0.26100 family | Rust exceeds the sampled declared floors. Verify actual linker, SDK component patch, signatures and target at provisioning. SDK family is not an OS build pin. |
| Scanner and contracts | `tokio` 1.54.2, `windows` 0.62.2, `serde` and `serde_core` 1.0.230, `serde_json` 1.0.157 | [Tauri](https://crates.io/api/v1/crates/tauri/2.13.1/dependencies) uses Tokio/Serde/JSON 1 and `windows ^0.62`. The newer 0.101.0 does not satisfy that range. Older bindings date from Oct 2025; verify needed Win32 projections and servicing. Serde pins its matching core; JSON accepts `serde_core ^1.0.220`. |
| Embedded index | `rusqlite` 0.44.0 with bundled `libsqlite3-sys` 0.41.0 | [Dependency range](https://crates.io/api/v1/crates/rusqlite/0.44.0/dependencies) is `^0.41.0`. The [bundled header](https://docs.rs/crate/libsqlite3-sys/0.41.0/source/sqlite3/sqlite3.h) says [SQLite 3.55.0](https://www.sqlite.org/releaselog/3_55_0.html). Rust floor 1.89 for the binding. Verify linked engine, build flags and [core CVEs](https://www.sqlite.org/cves.html); the crate advisory query does not cover all C code. |
| Desktop, later UI and distribution | `tauri` 2.13.1, `tauri-build` 2.8.1, `tauri-cli` 2.13.1, `tauri-bundler` 2.11.1, `tauri-driver` 2.2.0 | Rust floor 1.92. [CLI pins bundler](https://crates.io/api/v1/crates/tauri-cli/2.13.1/dependencies); [bundler source](https://docs.rs/crate/tauri-bundler/2.11.1/source/src/bundle/windows/nsis/mod.rs) names NSIS 3.13. Prefer one project-local CLI path. Check prebuilt tools' internal dependencies separately. |
| Optional provider transport | `reqwest` 0.13.5 | [Compatible declarations](https://crates.io/api/v1/crates/reqwest/0.13.5/dependencies) include Tokio 1 and optional JSON 1. Audit chosen TLS, crypto, proxy and native build dependencies. No external calls until A4 and the credential gate pass. |
| Web build/test toolchain | [Node 24.24.0 x64](https://nodejs.org/dist/index.json) with npm 11.21.3; `@tauri-apps/api` 2.13.0, `@tauri-apps/cli` and `@tauri-apps/cli-win32-x64-msvc` 2.13.1 | [Node 24 maintenance line](https://raw.githubusercontent.com/nodejs/Release/main/schedule.json) through Apr 2028; 24.24.0 is listed in the [December security release](https://nodejs.org/en/blog/vulnerability/december-2026-security-releases). Prefer a freshly verified portable LTS over the older host copy. |
| Frontend | `svelte` 5.61.0, `@sveltejs/vite-plugin-svelte` 7.3.3, `vite` 8.4.3, `typescript` 7.0.2, `vitest` 5.1.2 | [Plugin peers](https://registry.npmjs.org/@sveltejs%2fvite-plugin-svelte/7.3.3) accept Svelte `^5.46.4`, Vite 8 and Node 24. [Vitest](https://registry.npmjs.org/vitest/5.1.2) accepts Vite 8 and Node 24. Verify Svelte type checking, DOM test support and packaged CSP together. |

**Advisory coverage:** [OSV querybatch](https://google.github.io/osv.dev/post-v1-querybatch/) returned 25/25 complete responses at 07:14:45 UTC. The 13 Rust and 9 npm exact versions named above returned no IDs; the remaining three queries were the older JSON controls. This samples intended direct dependencies, selected indirect packages and tool packages individually. Only public package names, ecosystems and versions were submitted. No project manifest or lockfile exists. The sampled set is **not** a resolved tree. No clearance is claimed for rustup, compilers, WebView2, Windows, NSIS, native binaries or unsampled packages.

**Still required:** in a separately approved clean fixture, resolve exact target/features and lockfiles before running untrusted build steps. Review Cargo normal/build/dev and target-specific dependencies, npm optional/platform and lifecycle scripts, duplicate parsers, native code, licenses, provenance and transitive advisories. Compare actual package checksums with the locked records, review binary suppliers and tool locks, then build frozen/offline from verified inputs. No ignored advisories or automatic fix/upgrade. Repeat on each graph or toolchain change and before release. Stub or remove a blocked optional dependency from the fixture; never skip a core security check.

## 3. Windows workstation and smallest setup

**Observed, read only:** Windows 11 Home Single Language x64 26H2, build `26300.10248` (build plus registry UBR; [release mapping](https://learn.microsoft.com/en-us/windows/release-health/windows11-release-information)), PowerShell 5.1, non-elevated. 10 cores / 16 logical processors; about 15.7 GiB visible RAM, 2.3 GiB free at sampling. One fixed NTFS volume, `C:`, 455.5 GiB total and 58.2 GiB free. No second physical test volume demonstrated. `LongPathsEnabled=0`; preserve policy and require safe unsupported-path outcomes.

- Git `2.55.0.windows.3`, Node `24.16.0`, npm command, Corepack and WinGet detected. npm command presence is not an installed-version check. Existing Node predates subsequent security releases. Do not use it to run newly fetched project packages.
- No `rustup`, `rustc`, `cargo`, `cl`, `link`, `rc`, `msbuild`, `vswhere`, CMake, NASM, SQLite CLI, Edge driver, Tauri driver or NSIS compiler on PATH. Default per-user Rust command paths and default VS Installer `vswhere` were not detected. Neither checked machine registry view exposed `KitsRoot10`. These are discovery results, not proof of machine-wide absence. Reuse any verified existing toolset before proposing installation.
- WebView2 machine registration `158.0.4370.61`; no user override found. [Edge servicing](https://learn.microsoft.com/en-us/deployedge/microsoft-edge-relnotes-security) lists Stable 159.0.4402.55 in the snapshot. Browser versions do not establish the runtime's actual patch status. Verify the active x64 Evergreen runtime and [matching WebDriver](https://learn.microsoft.com/en-us/microsoft-edge/webview2/how-to/webdriver) separately before UI tests.
- `HypervisorPresent=True`; firmware virtualization, VM monitor and SLAT flags returned false. A running hypervisor can obscure [capability reporting](https://learn.microsoft.com/en-us/windows-server/virtualization/hyper-v/host-hardware-requirements). Do not infer that firmware needs modification. Sandbox and full Hyper-V features were not listed; VirtualMachinePlatform and HypervisorPlatform reported [disabled](https://learn.microsoft.com/en-us/windows/win32/cimwin32prov/win32-optionalfeature). No guest readiness or alternate hypervisor was established.

### Minimum acquisition and resource plan

**Now: zero installations.** Under r1 the required validation evidence may come from a separate pre-provisioned machine. For a future authorized native-only Phase 03 build, the development machine needs the first two rows and reviewed Rust inputs. The rest can be deferred on this host. Deferral of any *r1 approval evidence* requires the owner decision in section 5.

| When / prerequisite | Download and disk planning allowance | Privilege and effects if later approved |
|---|---|---|
| Native: C++ Build Tools, x64/x86 MSVC toolset, linker, libs and one Windows SDK | Bootstrapper ~5.8 MiB; budget **2–5 GiB transfer, 6–12 GiB installed** for a selective set. [Microsoft's entire Build Tools range](https://learn.microsoft.com/en-us/visualstudio/releases/2026/vs-system-requirements) is 2.3–60 GB. Confirm the component preview including cache before proceeding. | Administrator/UAC. Shared installer, registry, compiler, SDK and servicing components; possible pending reboot. Full Visual Studio IDE unnecessary. |
| Native: minimal Rust MSVC, Cargo, standard library; reviewed scanner/index crates | Rustup and three compressed component responses total ~118 MiB by HTTP lengths. Allow **0.6–1.5 GiB** installed plus **5–10 GiB** for dependency caches, debug artifacts and fixture builds. | Standard user after MSVC. Per-user `.rustup`/`.cargo`, downloads, compiler and build scripts. Avoid persistent PATH changes. No database server or standalone SQLite needed. |
| Tauri compatibility fixture or 07: Node x64, npm, Vite/Svelte/TS and project-local Tauri CLI | Node ZIP ~36 MiB; allow **0.1–0.25 GiB** extracted, **2–5 GiB** for frontend caches and modules, **5–15 GiB** additional Rust build space for the shell. | Portable user-local install; isolate caches and environment to the fixture. Avoid global npm tools. No Node runtime shipped. |
| 05 optional provider adapters; 07–08 WebView2, driver and tests | Usually reuse patched Evergreen. Offline runtime installer response ~282 MiB; allow **1–2 GiB** runtime and driver space plus test/build caches. | Runtime can change shared update state; separate approval. Matched driver is test-only. Defer extra TLS build tools until feature resolution demonstrates a need. |
| 09 packaging and signing | Allow **1–3 GiB** for bundling tools, cache and variants, excluding build tree and VM images. | Later release environment only. Validate NSIS and plug-ins supplied by the bundler. Keep signing material outside development and test guests. |

Except for observed HTTP lengths and vendor ranges, these are conservative estimates, not measured installs. Plan **25–30 GiB free** for native tools, temporary extraction, build and headroom; recheck before every approved step. Do not sum mutually exclusive variants. A full guest and snapshots require separate capacity. No Windows edition upgrade, compiler, VM platform, optional feature or registry change is recommended on this host now.

### Official acquisition examples — future approval only

These are **unexecuted** PowerShell examples for a designated clean guest, not a script to run as a block. Prefer a pre-provisioned image. For any missing item, obtain owner approval for the exact version, target, download, disk, privilege, persistence and possible restart. Resolve rolling URLs before approval, verify publisher, signature and checksums against official release metadata, and stop on drift. Use a staging location in the guest, never the product workspace.

1. **Native prerequisites.** Use Microsoft's [release history](https://learn.microsoft.com/en-us/visualstudio/releases/2026/release-history) or [Build Tools bootstrapper](https://aka.ms/vs/stable/vs_buildtools.exe). Review [component IDs](https://learn.microsoft.com/en-us/visualstudio/install/workload-component-id-vs-build-tools?view=visualstudio) and the installer preview; retain required dependencies, one [MSVC SDK/toolset](https://rust-lang.github.io/rustup/installation/windows-msvc.html), no full IDE or blanket recommended extras. The [bootstrapper switches](https://learn.microsoft.com/en-us/visualstudio/install/use-command-line-parameters-to-install-visual-studio?view=visualstudio) below are for a fresh install. Modifying an existing instance requires a separate plan.

   ```powershell
   .\vs_BuildTools.exe --wait --passive --norestart --add Microsoft.VisualStudio.Workload.VCTools --add Microsoft.VisualStudio.Component.VC.Tools.x86.x64 --add Microsoft.VisualStudio.Component.Windows11SDK.26100
   ```

   Review exit/reboot status before continuing. Confirm the selected MSVC and SDK versions in an x64 developer shell. If a reboot is requested, stop for approval.

2. **Rust only, standard user.** Use the [official x64 rustup-init](https://win.rustup.rs/x86_64), [checksum listing](https://rust-lang.github.io/rustup/installation/other.html) and [minimal profile](https://rust-lang.github.io/rustup/concepts/profiles.html). Use a fresh guest profile with no existing toolchain defaults. Do not accept a prompt to provision additional tools.

   ```powershell
   .\rustup-init.exe --profile minimal --default-host x86_64-pc-windows-msvc --default-toolchain 1.100.1 --no-modify-path
   & "$env:USERPROFILE\.cargo\bin\rustc.exe" -Vv
   & "$env:USERPROFILE\.cargo\bin\cargo.exe" -V
   ```

   Cargo is included. Future crate resolution belongs in the approved fixture manifest, not `cargo install` for libraries. For a supplied reviewed lock and populated cache, `cargo tree --locked --offline --target x86_64-pc-windows-msvc -e normal,build,dev` checks the selected graph. No such fixture or lock was created here.

3. **Only for a separately approved UI/build check.** Use [Node x64 ZIP](https://nodejs.org/dist/v24.24.0/node-v24.24.0-win-x64.zip) and verify the [release checksums](https://nodejs.org/dist/v24.24.0/SHASUMS256.txt) against their signed manifest. A portable ZIP avoids changing the system installation. Use the guest's isolated, process-local tool path. The last command assumes an approved clean fixture, reviewed lockfile, isolated cache and verified offline inputs. `npm ci` replaces that fixture's module directory; never run it in the project or a user directory. Review required native scripts separately before authorizing execution.

   ```powershell
   Expand-Archive -LiteralPath .\node-v24.24.0-win-x64.zip -DestinationPath .\tools
   & '.\tools\node-v24.24.0-win-x64\node.exe' --version
   & '.\tools\node-v24.24.0-win-x64\npm.cmd' ci --offline --ignore-scripts --no-audit --no-fund
   ```

4. **Only for later authorized integration.** Prefer a serviced guest with [Evergreen already present](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution). If missing, separately approve Microsoft's [standalone x64 installer](https://go.microsoft.com/fwlink/?linkid=2124701) and interactive `.\MicrosoftEdgeWebView2RuntimeInstallerX64.exe /install`. For [Tauri Windows automation](https://v2.tauri.app/develop/tests/webdriver/manual-setup/), evaluate `cargo install tauri-driver --version 2.2.0 --locked --root .\test-tools` only after checking that tool's **own** lock and sources. Use the [Edge driver](https://developer.microsoft.com/en-us/microsoft-edge/tools/webdriver/) matching the [actual WebView2 runtime](https://learn.microsoft.com/en-us/microsoft-edge/webview2/how-to/webdriver), isolated from production. No standalone NSIS installation planned; revalidate [bundler downloads](https://v2.tauri.app/distribute/windows-installer/) in Phase 09.

## 4. Isolation strategy and evidence sufficiency

| Environment | Feasibility and trade-off | Lightest adequate use after approval |
|---|---|---|
| Temporary synthetic workspace | Lowest overhead; a directory is **not** a security boundary. Build scripts and tests inherit the user's access. | Pure contract checks, locked metadata analysis, numeric/cursor cases and mock provider denials. Trusted synthetic read-only traversal or a disposable test DB only with explicit fixture/write permission. No cleanup, recovery, real vault or adversarial link tests on the host. |
| [Windows Sandbox](https://learn.microsoft.com/en-us/windows/security/application-security/application-isolation/windows-sandbox/) | **Unsupported on this Home edition.** Elsewhere needs eligible licensing, virtualization, feature enablement and possibly reboot. [Minimum](https://learn.microsoft.com/en-us/windows/security/application-security/application-isolation/windows-sandbox/windows-sandbox-install): 4 GB RAM, 1 GB free disk and two cores, excluding tools. State is discarded on close; the environment normally has networking. | On a different supported host: one-session package smoke tests, synthetic credential isolation and WebView checks. Disable networking and clipboard, no writable host shares. Not sufficient for persistent lifecycle or deterministic rollback evidence. |
| Dedicated disposable Windows VM | Recommended for anything mutating or requiring restart. The [Hyper-V host role](https://learn.microsoft.com/en-us/windows-server/virtualization/hyper-v/get-started/Install-Hyper-V) is unavailable on Home. Use an existing approved machine or supplied evidence rather than modifying this device. | Native NTFS/ACL and reparse cases, trusted activation, journal fault injection, on-disk durability, cross-user credentials, restart, upgrade and installer tests. Use separate clean A2 images. Suggested 4 vCPU, 8 GiB guest RAM, 96 GiB virtual system disk plus an independent disposable NTFS data disk and checkpoint headroom. [Windows 11 guest requirements](https://learn.microsoft.com/en-us/windows/whats-new/windows-11-requirements) apply. |

The host's observed free space is below even the 64 GB Windows 11 guest disk requirement if fully allocated; thin provisioning would not reserve safe growth or rollback capacity. Do not assume 2.3 GiB free RAM can sustain a guest. **Use an existing off-host lab VM** for the native safety matrix. The lighter Sandbox option is unnecessary if that VM is available.

**Future lab containment:** verify an expendable VM identity and checkpoint before each mutation case. No pass-through disks, shared host folders, clipboard, personal accounts, synchronized drives or real credentials. Stage only reviewed artifacts; disconnect networking before testing. Provision two disposable data volumes for negative cross-volume cases when needed. Run unelevated. Generate synthetic, uniquely identified fixtures and an independent expected manifest inside a dedicated data volume. Both source and quarantine roots must resolve to that approved volume and the exact fixture set. Keep negative link targets synthetic too. Refuse to start on an ambiguous root, unexpected entry, production path or missing containment control.

Never target real user files, system directories, installed apps or personal information, even inside a guest. Simulate unavailable resources and disk pressure on a bounded test volume, never the OS disk. Preserve only sanitized evidence outside the guest. No permanent deletion experiment. Fixture teardown or VM rollback must be part of the explicit lab approval.

## 5. Phase dependency analysis and proposed gate revision

**Current rule:** [Phase 02](../phases/PHASE_02.md) requires resolution of blocking architecture questions before implementation and assigns runtime tests to their owning phases. [PE-02/r1 §9](PHASE_02_REPORT.md#9-approval-ledger-and-phase-03-readiness) describes several proofs in terms of completed application behaviour. Reading all those as preconditions for *starting* implementation creates a cycle. The proposal below changes evidence placement only if explicitly approved. The existing hold remains in force.

| Potential loop | Evidence required before architecture approval | Full proof and non-negotiable gate |
|---|---|---|
| 02 → 03 → 02: product lockfiles, bounded scan and SQLite behaviour | Review exact minimal fixture locks, compatibility, build provenance, native link, worker cancellation design, schema and rollback feasibility. Exercise isolated primitives or obtain equivalent reproducible evidence. | [03](../phases/PHASE_03.md): actual scanner limits, cancellation, publication, change detection and cache safety. [04](../phases/PHASE_04.md): classification, hashes and both Keep choices. Audit real product locks before use and on every change. |
| 02 → 05/07 → 02: working BYOK, consent and trusted IPC | Approve restricted commands, credential constraints, redaction, explicit A4 protocol and refusal behaviour; verify an isolated caller-denial boundary. | [05](../phases/PHASE_05.md) proves mocks, vault lifecycle and no unintended sends. [07](../phases/PHASE_07.md) verifies trusted activation and exact consent mapping. No external analysis before separate interaction approval and end-to-end security evidence. |
| 02 → 06/07 → 02: implemented recovery and genuine confirmation | Decide permitted targets, A5 method and limits, durable intent, collision refusal and crash matrix. Require independent feasibility evidence for the primitive before approving it. A design review alone cannot certify recovery. | [06](../phases/PHASE_06.md) proves real synthetic moves, restart reconciliation, no fallback and restore. 07 verifies trusted Move/Restore activation. Keep all user-file mutations disabled until those proofs and [08](../phases/PHASE_08.md) safety regression pass. |
| 02 → 07/08/09 → 02: final rendering, budgets and installer | Approve target versions, numerical budgets, prerequisites, measurement method and acceptance owners. A disposable shell can validate framework compatibility without building the product. | 07 owns visual parity, 08 owns integration and real workload results, [09](../phases/PHASE_09.md) owns signed installer size and lifecycle. No release based on a smoke test. |

**Not a cycle:** 05 already depends only on the 04 candidate contract and a mocked cleanup handoff. 06 verifies offline execution independently of AI. 08 can use an optimized application build without a final NSIS package; 09 supplies the package-specific results. Keep 01–09 in their original order.

### Proposed gates — not adopted

1. **Architecture prerequisites:** retain A1–A6 and the stack. Record the threat model, target matrix, compatibility evidence, numeric limits, privilege boundaries, storage lifecycle, refusal cases and reviewer/date/scope. Require a reviewed dependency graph for the precise scope under approval. No unresolved parser advisory, unknown target authority or unbounded mutation capability may pass.
2. **Independent feasibility, not product code:** use separately authorized disposable harnesses or supplied reproducible evidence. First test a minimal x64 compile/link and synthetic SQLite migration/rollback on disk. Separately check a static Tauri surface with denied commands. For A5, start with refusal-only mocks, then separately authorize a VM-only synthetic no-overwrite rename/restore and interruption probe. No actual scanner, application UI or cleanup implementation in 02.
3. **Owner decision before changing r1:** retain the full r1 hold (highest up-front evidence, possible sequencing deadlock) or explicitly approve a narrower, read-only core architecture revision (recommended after core proofs). The latter must resolve recovery scope by **excluding** mutation and provider capabilities from the approved build, with separate evidence and later approval required for each. It must not relabel unresolved issues as passed. Without that recorded revision, unresolved r1 blockers still block sign-off.
4. **Implementation acceptance:** only after dated sign-off and separate authorization may 03 start. Require product-specific tests at each existing phase. An earlier harness is not an acceptance test for product code.
5. **Activation and release:** keep the privileged IPC surface absent or independently denied until its feature gate passes. Hidden controls alone are insufficient. No external sends, moves or restores based on provisional evidence. Run 08 regressions, then 09 packaged tests, signing, dependency and servicing checks. A failure holds the affected feature or release; never fall back to a less safe operation.

## 6. Outstanding product requirement: reclaiming space

**P-SPACE-01 — unresolved, outside current implementation scope.** A5 changes the location of an object on its original volume; it does not normally release its allocation. Report candidate size, bytes in Recovery and observed free space separately. Never present quarantine as reclaimed space. A6 is a history policy, not a file lifetime. Recycle Bin remains deferred. The current product has no permanent-delete operation.

**Options:** retain recoverable moves only (recommended now; preserves restoration but does not meet immediate reclamation), or consider a separately specified, owner-approved user action to empty selected quarantine entries in the future (can release storage, irrevocably loses that recovery path). Scheduled expiry, low-disk automation, AI initiation, uninstall purge and silent fallback are excluded.

Before any future proposal could be activated, require a separate threat review, design approval, feature authorization and disposable safety evidence. The policy would require:

- A deliberate user-started action separate from Move and Restore. Show the complete immutable selection, original locations, allocation estimate, exclusions and loss of restore. Require a new, explicit, single-use irreversible confirmation with Cancel as the safe default. Never reuse cleanup approvals, an AI grant or a history-expiry event.
- Only intact, uniquely journaled, verified application-quarantined files. Never accept arbitrary paths, wildcards, recursive targets, shared identities, unresolved intents or unknown objects. Revalidate identity, ownership, private root, volume, protected status and conflicts immediately before a decision. Block restore races, stale selections and any uncertainty.
- Durable per-item intent and outcome, no unattended replay, no false success on partial loss, and no deleting the recovery record before reconciliation. Retain unresolved evidence. Completed actions would have no app-level restore guarantee and would not constitute secure erasure.
- Measure [per-volume free space](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getdiskfreespaceexw) before/after, with caveats for other writers, [shared links](https://learn.microsoft.com/en-us/windows/win32/fileio/hard-links-and-junctions), open handles, compression and sparse allocation. Avoid promising an exact gain. **This is a requirement for future review, not an authorized operation or test.**

## 7. Prioritized blocker and approval checklist

All actions below are pending. Each request must identify the environment, operator, permitted scope, expected changes and stop/rollback conditions. Approval of a plan does not authorize its execution.

| Priority | Owner approval needed | Evidence to return or stop condition |
|---|---|---|
| P0 — evidence path | [ ] Product owner: accept or revise the proposed evidence split for a future decision record, or keep r1 unchanged. Name an existing licensed disposable VM or supply reproducible results. | Record the precise gate interpretation. Preserve r1; no inferred waiver of source, security, compatibility or recovery obligations. |
| P0 — setup | [ ] Environment owner: separately approve any VM creation, resources, isolation, checkpoint/rollback, acquisition, exact tool installations, elevation, system changes and reboots. | Verify the component preview, signatures, free space and A2 guest build. Stop if a different dependency or privilege is required. No host changes by default. |
| P0 — build/security | [ ] Build + security: authorize a synthetic, isolated fixture, lock generation, dependency fetch/cache, reviewed build scripts, compile and non-destructive smoke checks. | Supply both relevant graphs by scope, checksums, complete advisories, license review, tool versions and reproducible build logs. Block on stale, missing or unexplained evidence. |
| P1 — storage | [ ] Storage owner: explicitly authorize synthetic fixture creation, database writes, migrations, fault injection and teardown only on named disposable storage. | Verify linked SQLite, rollback, WAL restart, journal isolation and refusal on failure. No real data. |
| P1 — recovery | [ ] Windows/security owner: separate VM-only permission for synthetic fixture moves, restore, collisions, interruption, ACL/link cases and checkpoint reset. | Require preserved originals on refusal, verifiable recovery mapping and safe restart. Stop on containment failure. No destruction, purge or real user targets. |
| P1 — privileged features | [ ] Product/security owners: separately approve trusted interaction designs, mock endpoints, synthetic test credentials and isolated IPC/vault tests. | Reject forged, stale and revoked grants. Real provider traffic, real secrets and user-file operations are outside the proposed checks. |
| P2 — phase and product decisions | [ ] Named reviewer: record evidence, residual holds, revision, date and exact architecture approval scope. Product owner must separately authorize Phase 03. Review P-SPACE-01 independently if wanted. | No automatic phase transition. No authorization to design UI changes, ship, enable irreversible features or change A1–A6. |

**Current disposition:** investigation documented; PE-02/r1 remains in review. No fixture, installer, lockfile, system change, privileged experiment or product implementation was created by this review. No approval checkbox has been satisfied by the planning work.
