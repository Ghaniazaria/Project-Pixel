# Phase 02 — Technical architecture decision record

**PE-02/r1 · IN REVIEW · Phase 03: NO-GO**

The product owner ratified six decisions below. The preferred architecture remains viable for validation. **Full approval is withheld**: dependency security, the resolved Windows build, durable storage and safe recovery still need evidence. Provider access and file moves remain disabled until their own checks pass. No implementation is authorized by this record.

| Review field | Record |
|---|---|
| Review date and evidence cutoff | 2026-12-06; registry clock discrepancy documented below |
| Scope reviewer | PIXEL ERA product owner, via explicit Phase 02 choices in this session |
| Technical review | OpenCode assistant: documentation, registry and advisory review, contract walkthroughs and two in-memory checks |
| Final architecture sign-off | Pending. No final approver, approval date or approved implementation revision yet. |
| Authority | [Project rules](../../AGENTS.md), [Phase 02 instructions](../phases/PHASE_02.md), [Phase 01 findings and evidence](PHASE_01_REPORT.md) |

**Evidence key:** *Approved* means a scoped owner decision. *Verified* means an observed artifact, published contract or named check, only to the stated extent. *Proposed* describes the technical design for review. *Unverified* requires evidence before the affected choice can pass. A package declaration does not demonstrate a working build.

## 1. Owner decisions and source authority

| ID | Approved scope | Rationale and boundary |
|---|---|---|
| A1 | Ratify the workspace snapshot below in place of `MASTER_PHASES.pdf`. | No PDF in the workspace or matching path in available history. Original conformity remains unknown. Review a later PDF as a change request, not an automatic override. |
| A2 | Target serviced Windows 11 **25H2 and 26H2 x64**, patched Evergreen WebView2. | Limits the first validation matrix. Defer ARM64 and other releases. Aero is a visual reference, not a Windows 7 support claim. |
| A3 | For the two recorded conflicts, [DESIGN.md](../design/DESIGN.md) controls: 26 CSS px status bar; stack **below** 760 CSS px. | At 760 px retain the side pane. The sample's 28 px minimum and inclusive breakpoint are not acceptance criteria. No reference changes. |
| A4 | External analysis requires an exact-payload review and affirmative, single-use Send on `#2`. | This authorizes the consent requirement only. The interaction needs separate approval and verification before dispatch. Navigation and settings cannot imply consent. |
| A5 | Validate private, same-volume NTFS quarantine first. | Deterministic recovery mapping at the cost of limited volume coverage and no immediate space reclamation. Defer Recycle Bin. No method may fall back to destruction. |
| A6 | Retain resolved activity and decision history for **30 days or 10,000 entries**, whichever limit is reached first. | Bound local metadata. Never prune active decisions by history count, unresolved recovery records or quarantined data. |

**Ratified input snapshot.** Start from `38565bf22da094e14dd360d923ce6a3dc788072f` on `master`. Apply the following working-copy overrides/addition as observed **before** this review's edits. IDs are Git blob hashes from `git hash-object --no-filters`. The remaining tracked inputs, including the Phase 02 instructions and protected references, matched the commit. The hashes identify local bytes; uncommitted content is not a separate Git revision.

| Relative path | Input blob |
|---|---|
| `AGENTS.md` | `5603d149c91f37b7a818922ee3fed4f9e63fd00a` |
| `.gitignore` | `ff598f5f3841dca71c9594242e19ef92817f5962` |
| `README.md` | `163a2dcab752926037559286f4f9454c1db4df1e` |
| `docs/phases/PHASE_01.md` | `9ff463c2ad3b20cb56e25cb1f065cadd5b7486d2` |
| `docs/phases/PHASE_05.md` | `54dfae95945959f641a3ef154c72a194da341da6` |
| `docs/phases/PHASE_06.md` | `1948dd8f374af2d3ee00120be0d86e6bebde8c35` |
| `docs/phases/PHASE_07.md` | `5ce20127571a3088df3ac4fac390f1ff26967851` |
| `docs/phase-reports/PHASE_01_REPORT.md` | `3562d69876d0a835a6d10fb013b133c26f0340ff` |

## 2. Compatibility, maintenance and security recheck

**Verified locally:** the machine-level WebView2 registration reports `158.0.4370.61`; `LongPathsEnabled=0`. These are observations, not deployment requirements. The shell found Node `24.16.0` but not `rustup`, `rustc`, `cargo`, `cl`, `tauri-driver`, `msedgedriver` or `makensis` on PATH. No package manifests or locks are present. No installation, toolchain build, desktop launch, live key handling or filesystem mutation test took place.

**Proposed validation set, not a lockfile.** Rechecked exact releases, declared requirements, yanked/deprecated flags and publication dates via [crates.io](https://crates.io/) `/api/v1/crates/{crate}/{version}` and dependency metadata, and [npm](https://registry.npmjs.org/) package `versions` and `time`. All twelve Phase 01 Rust samples were listed without a yank flag and all seven npm samples without a deprecation flag. Publication dates and compatible ranges are maintenance signals, not support guarantees.

| Component | Candidate and verified basis | Remaining constraint |
|---|---|---|
| Windows and native build | A2, `x86_64-pc-windows-msvc`, [Rust/Cargo 1.100.1](https://static.rust-lang.org/dist/channel-rust-stable.toml), [VS 2026 Build Tools 18.12](https://learn.microsoft.com/en-us/visualstudio/releases/2026/release-history) with desktop C++ and [SDK 10.0.26100.9457](https://learn.microsoft.com/en-us/visualstudio/releases/2026/release-notes). Both target releases appear in [Microsoft's lifecycle table](https://learn.microsoft.com/en-us/lifecycle/products/windows-11-home-and-pro). | Require a serviced edition and patch level, x64 linker and C compiler for bundled SQLite. Validate on both releases; do not infer a supported build from a registry entry. |
| Tauri 2 | `tauri`, `tauri-cli`, `@tauri-apps/api` and `@tauri-apps/cli` 2.13.0; `tauri-build` 2.8.0, `tauri-bundler` 2.11.0 and `tauri-driver` 2.2.0, published Nov 28. Rust floor 1.92. [CLI](https://crates.io/api/v1/crates/tauri-cli/2.13.0/dependencies) requires bundler `=2.11.0`. | Use one CLI path (project-local npm candidate). Check embedded build-tool dependencies and binary provenance separately. |
| Svelte, TypeScript, Vite | `svelte` 5.60.2, `@sveltejs/vite-plugin-svelte` 7.3.3, `vite` 8.4.1 (Dec 2–4), `typescript` 7.0.2, `vitest` 5.1.2. Plugin accepts Svelte `^5.46.4` and Vite 8; Vitest accepts Vite 8 and Node 24. | Patched [Node 24 maintenance line](https://raw.githubusercontent.com/nodejs/Release/main/schedule.json) for build/tests only. Host predates [24.22.3 security servicing](https://nodejs.org/en/blog/vulnerability/november-2026-security-releases). [24.23.0](https://nodejs.org/dist/index.json) is a comparison point, not patch clearance. Verify type checks, static output and DOM tests together. |
| Windows and scheduling | [Tauri](https://crates.io/api/v1/crates/tauri/2.13.0/dependencies) declares `windows ^0.62` and `tokio ^1`. Test `windows` 0.62.2 and `tokio` 1.54.1. | `windows` 0.62.2 dates from Oct 2025. The newer 0.101.0 line is outside that range. Verify older-line support, selected Win32 features and type boundaries; avoid duplicate bindings by default. |
| HTTP and serialization | `reqwest` 0.13.5 accepts Tokio 1 and optional Serde/JSON 1. `serde` 1.0.228 fits the major range. | Select one verified TLS backend; check build requirements, trust roots and effective retry policy. **No JSON parser version cleared**, including indirect dependencies. |
| Embedded SQLite | [rusqlite 0.43.0](https://crates.io/api/v1/crates/rusqlite/0.43.0/dependencies) accepts `libsqlite3-sys ^0.40.0`. Its [0.40.0 bundled header](https://docs.rs/crate/libsqlite3-sys/0.40.0/source/sqlite3/sqlite3.h) names 3.54.1. [Release history](https://www.sqlite.org/changes.html) and [CVE notes](https://www.sqlite.org/cves.html) show fixes through that line. | Prefer bundled for reproducibility over a machine DLL. Adds native build and package cost; the project owns patch rebuilds. Verify linked version, compile options, migrations and durability on disk. |
| Hosting, tests and distribution | Patched x64 [Evergreen](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution); 158 family is a test reference, not a permanent minimum. Use [tauri-driver](https://v2.tauri.app/develop/tests/webdriver/manual-setup/) and [Edge WebDriver matched to the active runtime](https://learn.microsoft.com/en-us/microsoft-edge/webview2/how-to/webdriver). [Bundler source](https://docs.rs/crate/tauri-bundler/2.11.0/source/src/bundle/windows/nsis/mod.rs) names [NSIS 3.13](https://nsis.sourceforge.io/Download). | Record tested runtime/driver quartet, verify the release-time [security baseline](https://learn.microsoft.com/en-us/deployedge/microsoft-edge-relnotes-security), signature, plug-ins and offline installer. No debug port or test driver in production. |

**Advisory result.** A fresh [OSV batch query](https://google.github.io/osv.dev/post-v1-querybatch/) returned 21/21 results without pagination: the 19 exact Phase 01 package/version pairs plus the two additional parser versions below. Only public package names, ecosystems and versions were queried. The other 18 pairs had no returned IDs. This says nothing about unqueried dependencies, vendored C, OS components or installed build binaries.

| `serde_json` | Observed result | Decision |
|---|---|---|
| 1.0.154 | [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649.html), [0650](https://rustsec.org/advisories/RUSTSEC-2026-0650.html), [0659](https://rustsec.org/advisories/RUSTSEC-2026-0659.html) | Reject. Raw-value validation, untrusted parsing and map-key error concerns. |
| 1.0.156 | 0649 and 0650 | Reject. Partial remediation is insufficient. |
| 1.0.157 | No returned ID; advisory ranges indicate this as the first candidate addressing all three. | Hold. Require a corroborated, non-yanked patched release at least this new and a clean review of the resolved graph. |

**Evidence conflict:** the service response was dated Dec 15, the [registry](https://crates.io/api/v1/crates/serde_json) dates 1.0.157 to Dec 7 and RustSec shows Dec 7–8 issue dates. These postdate the review cutoff. Treat them as risk signals, not proof of a presently usable fix. Recheck against a trusted clock, registry index, checksums and current advisories. Do not work around this by downgrading, ignoring transitives or relying solely on typed DTOs. Reconfirm patches across the entire set before selection.

**Distribution proposal:** current-user NSIS, standard-user runtime. Detect actual Evergreen availability and loader architecture. A small package can use a preinstalled runtime or an explicitly online prerequisite step. Provide a separate [offline installer mode](https://v2.tauri.app/distribute/windows-installer/) for disconnected clean machines; an embedded bootstrapper alone needs connectivity. Missing prerequisites must stop setup with an actionable error. No network bootstrap on app launch. Preserve per-user data, credentials and Recovery mappings across upgrade, rollback and uninstall. Verify Microsoft redistribution terms and the [Phase 01 license inventory](PHASE_01_REPORT.md) against final binaries, native libraries and compression components.

## 3. Proposed architecture and trust boundaries

One desktop application. Vite produces local Svelte + TypeScript assets using custom CSS. WebView2 renders the [eight routes](../design/UI_ARCHITECTURE.md); Rust owns authorization, durable state, jobs, Windows handles and provider traffic. No Node runtime, account, login, authentication server, cloud database, permanent indexer or PIXEL ERA service is required. Local Analysis Mode uses deterministic rules with no provider discovery or connectivity probe.

| Boundary | Responsibilities and restrictions |
|---|---|
| WebView → Tauri | UI controls navigation, sorting, presentation and transient selection. Render untrusted names and explanations as text. Bundle all assets. Restrict top-level and frame navigation, new windows and remote origins. Set [CSP](https://v2.tauri.app/security/csp/) explicitly: local assets and required IPC only, no remote scripts, arbitrary connections, inline handlers or dynamic evaluation. |
| Tauri → Rust | Restrict [registered commands and capabilities](https://v2.tauri.app/security/capabilities/) to named local callers, default deny. No general path, network, SQL, credential-read or shell bridge. Verify origin, real caller, window lifetime, schema, limits, ownership and state on each call. IDs locate records; they grant no rights. |
| Rust coordinator → workers | Use Tauri's Tokio orchestration, bounded blocking workers for native reads/hash work and a serialized SQLite writer. Backpressure before enqueueing. Keep blocking I/O off render and async orchestration threads. No per-file task fan-out. |
| Local analysis → optional AI Bit | Aggregate by scope; apply local classification, protection, duplicate and risk rules before filtering. Only the provider broker can contact an approved endpoint. Providers cannot read the index or submit operations. |
| Review → operations | The main view can record decisions or request a preview. Only a Rust-controlled confirmation boundary can authorize execution. Bind the exact rendered data and a one-time challenge to the actual caller. An arbitrary WebView boolean, simulated click or possession of a plan ID is insufficient. |

**Unverified intent boundary:** validate a separately permissioned, local-only confirmation surface driven by immutable Rust preview data with trusted user activation. It must preserve the existing Move dialog, Restore action and keyboard behaviour. Only that surface may return a confirmation result; only Rust may execute it. Prove that the ordinary renderer cannot impersonate, overlay, script or replay it. Apply the same requirement to the future Send action and credential replacement. If proof or visual equivalence fails, keep the privileged operation unavailable and return the design to review.

### Policy matrix

| Operation | Required Rust check | Denial or limitation |
|---|---|---|
| Scan | Authorized scope selected via a host-mediated picker or validated volume identity, exclusions, current read rights, root and ancestor checks. | Read-only under existing permissions. Protected metadata may be visible. Skip unsafe links, junctions, unknown reparse points, cloud hydration and unavailable subtrees; mark incomplete coverage. |
| Analyze | Current snapshot; bounded content reads only for eligible duplicate comparisons. Group distinct identities by size, reject differing samples, require full hash and byte equality with freshness checks. | No sharing authority. Do not count hard links as savings or infer deletion from an incomplete scan. |
| Recommend | Deterministic local eligibility independent of Low/Medium/High risk, provider confidence or decision state. | Protected, high-risk, uncertain, locked, stale and managed targets cannot enter an executable plan. Refer managed items to supported Windows cleanup/uninstall mechanisms. |
| Modify | Deny arbitrary edits, renames, overwrite, permission changes and elevation. | Only verified Recovery transitions may change user files. No direct execution from AI output. |
| Remove from original location | Current Approved finding, exact preview, separate Move confirmation and final object/permission verification. | A5 quarantine only after validation. No recursive expansion, permanent deletion, automatic purge, copy-then-delete or fallback method. |
| Restore | Explicit Restore, valid recovery identity, original parent and destination, current permission and no collision. | Never follow replacements or overwrite. Retain unresolved data; return to Pending only on verified success. |

## 4. Proposed IPC v1 and resource limits

These are logical contracts for review, not registered commands. Serde and TypeScript share tagged request `{v:1, requestId, op, args}` and reply `{v:1, requestId, ok:true, data}` or `{v:1, requestId, ok:false, error:{code,retryable,correlationId}}`. Reject unsupported versions, extra fields, unbounded inputs and invalid enums. Opaque IDs are strings. Encode potentially large counters and byte lengths as validated unsigned decimal strings, not JavaScript numbers. Transport display paths only to the authorized local view; never resolve a mutation from display text. Errors contain no raw OS/provider body, path or key.

| Operation | Input → result | Invariant |
|---|---|---|
| `scope.select`, `scan.start`, `scan.cancel` | Host selection → `scopeId`; `{scopeId,preferencesRev}` → `jobId`; `{jobId}` → `cancelling` or final state | Reject unknown roots and non-owners. No client-provided traversal path. |
| `scan.progress`, `scan.finished`, `scan.status` | Owner-only channel `{v,jobId,seq,stage,seen,bytes,skipped}`; terminal adds `outcome,coverage,generation?`. Status by job ID repairs a missed event. | Monotone sequence, one terminal state, ignore superseded jobs. Coalesce progress only. Never broadcast paths. |
| `index.page`, `index.detail`, `storage.summary` | `{scopeId,generation,filter,sort,cursor?,limit}` → `{rows,nextCursor?,coverage}`; detail by item ID; summary by generation. | Validate sort/filter allowlist. Bind opaque cursor to caller, generation, query and last sort key + entry ID. Reject stale pages and refresh from the first page. |
| `duplicate.review`, `decision.record` | `{pairId,keepId,generation}` → other eligible ID; `{findingId,revision,choice}` → new decision revision | Never identify by filename. Either member in Recovery blocks the pair. Changing Keep invalidates conflicting approvals. Approve/Reject cannot move files. |
| `profile.save`, `credential.replace/remove`, `connection.test` | Validated settings or dedicated write-only input → profile revision, configured flag or sanitized test status | Never return stored credentials. Test is user-started and contains no inventory. |
| `analysis.preview`, `analysis.cancel` | `{profileId,generation,findingIds}` → bounded, redacted preview; `{requestId}` → cancellation state | Send requires independent A4 approval. Return validated suggestions by request alias only; never surface unvalidated stream fragments. |
| `cleanup.preview`, `plan.cancel` | `{generation,approvedIds,revisions}` → `{planId,expiresAt,entries,exclusions}` with every intended path, risk, size and method. Cancel by ID invalidates the plan. | No silent truncation, expansion or auto-selection. If the whole list cannot be shown, reject and require a smaller selection. |
| Confirmation → internal execution; `operation.status`, `recovery.restore` | Trusted confirmation bound to plan → `operationId`. Status by ID → per-item outcome and safe reason. Restore uses a recovery ID and explicit user intent. | Never expose a generic execute command. Repeat delivery returns recorded state or `PLAN_USED`, never another move. A retry after rejection needs a fresh plan. |

**Scan state:** `queued → running → publishing → completed` with `coverage=complete` or `partial`; cancellation can win before publication and leads through `cancelling → cancelled`. A failed job publishes nothing. Serialize cancel and publish against the same generation state. If publication won, return completed rather than reporting cancellation. Stop scheduling, check between chunks and drain active calls: [running blocking tasks cannot simply be aborted](https://docs.rs/tokio/1.54.1/tokio/task/fn.spawn_blocking.html). A timeout cannot certify that an OS operation stopped. Treat change notifications as hints; [overflow](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-readdirectorychangesw) invalidates the affected scope.

### Numeric review budgets

Except for A6, these are proposed starting limits and acceptance targets, not benchmark results. Prefer rejection, backpressure or paging to unbounded work. Reassess against the [Phase 01 measurement protocol](PHASE_01_REPORT.md#measurement-feasibility).

| Area | Initial limit and behaviour |
|---|---|
| Work | 1 active scan, 4 blocking readers globally, 2 per volume; at most 2 hash jobs within those slots. 1 MiB read chunks. Bound pending metadata by both 1,024 entries and 8 MiB. Stage directory frontier on disk if necessary. |
| Index | 1 writer, up to 2 read connections; flush at 256 rows, 1 MiB or 100 ms, whichever comes first. Prioritize journal transactions. Bound busy waiting to 2 s, then fail the affected write safely. |
| IPC | 64 KiB request, 512 KiB reply, 100 rows by default, 250 maximum; stop earlier at the byte limit. Details lazy. Progress at most 5/s per job; terminal bypasses throttling. |
| Authority | One pending plan per caller; 100 entries and 512 KiB total preview maximum; 120 s monotonic lifetime. One operation batch at a time, serialized per item. Analysis grant: 60 s maximum, single use. Invalidate grants on close or restart. |
| AI | 1 in-flight request; at most 20 filtered candidates and 32 KiB serialized request. Bound decoded response to 256 KiB, nesting to 16 and explanations to 1,024 characters each. Connect 5 s, read idle 15 s, total 45 s. No transparent retries. |
| Performance | Standard signed installer approximately 5–20 MB excluding offline runtime; idle private working set approximately 100–200 MB including attributable WebView2 processes. Propose warm usable Dashboard ≤3 s median, p95 input-to-render ≤100 ms under load, Cancel acknowledgement ≤250 ms p95. Record actual drain time separately. |

## 5. Proposed storage and lifecycle contract

Use a non-roaming, per-user app directory with restrictive ACLs, including journals and backups. Keep it and Recovery out of scan and recommendation scopes. Distinguish permissions on the app's own storage from permissions on source data. No cloud account, database service, telemetry requirement or secret-bearing diagnostics.

- **JSON preferences v1:** `schemaVersion`, revision, display and feature preferences, non-sensitive scan options and opaque scope references, selected profile/model, validated base URL, sharing ceilings and provider options. Reject unexpected fields, userinfo, embedded secrets and unapproved URL components. No grants. Validate before atomic replacement; unknown future versions remain untouched. On failure disable sharing and retain the last good preferences.
- **Windows Credential Manager:** generic credentials, same-user local-machine persistence, opaque per-profile target bound to a canonical recipient and credential revision. Case-insensitive target names must not alias profiles. No plaintext fallback, exported keys, profile-key reuse on endpoint changes or key-derived status strings. See section 7.
- **SQLite schema v1:** one embedded local database, strict types, parameterized statements, foreign keys enabled per connection, `user_version=1`. Proposed local WAL with `synchronous=FULL` on the writer for durable intents; coordinate checkpoints and measure sidecars. [WAL](https://www.sqlite.org/wal.html) has one writer and [FULL](https://www.sqlite.org/pragma.html) adds sync cost. Do not put the database on a network share. Keep logical caches separate from durable state.

| Logical records | Keys and consistency rules |
|---|---|
| `scope`, `generation` | Scope ID, validated root identity, volume, lossless native locator and policy revision. Generation ID, scope FK, state, coverage, timestamps. One published generation per scope plus at most one staging generation. |
| `entry` | `(generationId, entryId)` primary key; parent, UTF-16LE name bytes, type, size, times, attributes, volume/file ID when reliable, freshness and availability. Index parent + sort key + entry ID, identity and size. Keep distinct hard-link names. Never authorize from a lossy or case-folded display string. |
| `fingerprint`, `finding` | Fingerprints keyed by volume, file identity, freshness, size and algorithm revision. Findings bind immutable ID to generation, entry, rule version, evidence, risk and eligibility. Duplicate evidence records both identities. Missing confidence in identity or freshness forces re-read or exclusion. |
| `decision`, `operation`, `recovery`, `activity` | Versioned decision by finding, actor action and time. Unique operation ID and plan redemption; unique `(operationId,itemId)` intent and outcome. Recovery stores the original parent/location, volume and object IDs, reserved quarantine reference, method, timestamps and status. Retain enough independent evidence to reconcile without index rows. Activity uses bounded safe codes and opaque references. |

Publish a finished snapshot by one transaction switching the scope pointer and expiring stale eligibility. Never infer deletion in uncovered subtrees. Roll back failed publication; discard abandoned staging rows and reclaim superseded cache pages without cascading into decisions or recovery. Invalidate derived records on identity, content, scope, algorithm or rule changes. Reconcile overlaps across scopes by identity before new approvals.

Migrate sequentially under exclusive application maintenance, with a verified protected backup made through a consistent SQLite snapshot, including committed WAL state. Check integrity and foreign keys before committing schema and version changes. On incompatible versions, failed checks, disk full or failed rollback, block mutation; never replace the journal with an empty database. Restore a known-good copy only after reconciliation. Test rollback on copies. Apply A6 at startup and after resolution, oldest first, across the combined resolved history; a cache reset, retention run or uninstall must never destroy unresolved records or Recovery files.

## 6. Recovery architecture — proposed, execution blocked

**Why quarantine first:** [Windows handle-based rename](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_rename_info) supports refusal on collision with `ReplaceIfExists=FALSE`. [Shell deletion results](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifileoperationprogresssink-postdeleteitem) can report a null recycled item after deletion; [overall success](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifileoperation-getanyoperationsaborted) can coexist with aborts. Neither a post-check nor an undo flag prevents permanent fallback. Keep the Shell method disabled; never switch methods after confirmation.

1. **Review.** Record Pending → Approved or Rejected for the exact finding revision. Only currently approved, individually validated entries can reach preview. Propose initial eligibility limited to ordinary, single-link, local NTFS files with stable identity. Exclude directories from this first validation slice, including non-empty folders; folder visibility is not permission to expand them. No cloud placeholders, managed/system paths, application data, shares, device paths, alternate streams or indeterminate cases.
2. **Preview.** Rust resolves the scope, original parent and destination. Bind caller, policy version, generation, ordered item IDs, exact paths, identities, revisions, sizes, recovery method and any Keep evidence to the plan. Show every planned path in the existing dialog. Cancel has focus. Escape, dismissal, expiry or a changed decision invalidates the preview. No decision is itself a Move.
3. **Confirm.** On trusted Move, atomically redeem once and assign an operation ID. Serialize conflicting operations across windows/processes. Before each rename, open and verify the scope, ancestor chain, target and private destination by handle. Validate volume, [file ID](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_id_info), entry name, freshness, current access and protection. Recheck that the selected Keep identity remains distinct, unchanged, equal and outside Recovery. Reject reparse points and path substitutions. A last-component flag alone cannot secure the parent chain. If safe binding through the action cannot be proved, skip the item.
4. **Durable intent.** Reserve an unpredictable, non-overwriting destination under a verified private same-volume root. Check source and destination ACL exposure: do not assume a rename makes the file private. No elevation, ownership or source ACL changes. Commit `MOVE_INTENT` with both locators and identity before mutation. If this fails, do not rename. Use the validated handle and [FileRenameInfo](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-setfileinformationbyhandle) without replacement, not an unchecked path or cross-volume copy. Verify the new binding and absence at the original entry before recording `MOVED` and showing Moved.
5. **Partial outcomes.** Return `moved`, `skipped`, `failed`, `uncertain` or `notAttempted` per item. A recorded refusal may allow the next independent item. If journal durability or the actual location is uncertain, stop dispatch, block conflicting operations and reconcile. Keep prior successes; never compensate by deleting, overwriting or blindly replaying the batch. Moving a file on its volume does not free its storage.
6. **Restore.** An explicit, trusted Restore binds the recovery record and original destination. Verify identity, parents, access and an empty destination. Commit `RESTORE_INTENT`, rename without replacement, verify and record `RESTORED`. Expire old approvals and return the finding to Pending only after success. A conflict or missing item remains unresolved; never restore elsewhere silently.

SQLite and NTFS share no atomic transaction. On restart, compare the two recorded locations by identity under the same safety checks. For an outstanding intent, matching source only and confirmed absent destination means no completed transfer; invalidate the authorization. Matching destination only and confirmed absent source permits reconciliation to the intended result. For Restore the direction is reversed. Both present, neither present, inaccessible, reused identities or conflicting evidence remain `UNCERTAIN`. Never infer absence from access denial. No automatic retry, purge or permanent-delete endpoint.

**Evidence required:** disposable standard-user NTFS fixtures, second volume and denied roots; changed ancestors and Keep copy, open handles, hard links, collision, loss of journal space, termination immediately before and after each rename and commit, lost volume, reinstall and successful restore. A method passes only with unchanged-target refusal or a verified recoverable mapping; otherwise keep it disabled. This is the [Phase 06](../phases/PHASE_06.md) test obligation, not an executed operation.

## 7. Optional AI Bit and credential boundary

**Independent of providers.** Local Analysis Mode provides full deterministic findings without a key or model. `#6` selects provider, model, permitted base URL and options. AI Bit owns instructions, personality and policy. Rust adapters implement [Phase 05's contract](../phases/PHASE_05.md): capabilities, explicit connection test and cancellable analysis with normalized authentication, streaming, structured output, rate limits and safe errors. No SDK, mandatory external backend or provider account for core features.

| Target | Required adapter distinction before enabling |
|---|---|
| Gemini, Anthropic Claude | Provider-specific key and version headers, role envelopes and schema support; test independently. |
| OpenAI, DeepSeek, custom OpenAI-compatible | Validate each model, endpoint, authentication and stream termination. Compatibility is not trust. |
| OpenRouter | Bind the exact downstream recipient and disable [route fallback](https://openrouter.ai/docs/guides/routing/provider-selection). Refuse if routing or policy cannot be enforced. |
| Ollama | Explicit keyless loopback may use HTTP. [Cloud-backed models](https://docs.ollama.com/api/authentication) mean loopback is not proof of offline processing. Provider analysis still requires consent. |

**Single-use analysis.** The only proposed Send path is A4 on `#2`, after local filtering, with explicit purpose, exact recipient, model, selected candidates and redacted fields shown for review. Use request-local aliases, type, size band and rule codes. Exclude paths, names, contents, secrets, personal data, browser data and inventories. Sharing settings can narrow but never broaden this policy. `#6` Test connection is deliberate, uses the reviewed endpoint only and carries no scan data. Scans, navigation, settings and cleanup decisions never authorize analysis.

Rust binds the payload digest, caller, profile and credential revision, endpoint/route, model, snapshot, selection and policy to the one-use grant. Recompute before dispatch. Reject drift, expire on close, restart or revocation, and consume exactly once. Cancel outstanding work and ignore late output; withdrawal cannot recall transmitted data. A retry requires another grant. No automatic failover or per-file requests.

**Credentials.** Accept a new secret once on the dedicated trusted settings boundary; clear the input, suppress persistence, disable autofill and return only configured status. Use [generic Windows credentials](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw) with local-machine persistence for this user, an opaque namespaced target and a 2,560-byte encoded maximum. Reject oversize, never truncate. Rust alone [reads and frees](https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credreadw) the matching secret just in time for authentication. Replace/remove explicitly, never forward to a changed origin. Minimize memory copies. No key in IPC responses, database, JSON, browser storage, logs, URLs or error bodies. An unavailable vault disables the provider. Credential Manager is not an app-only boundary against compromised same-user processes.

**Transport and output.** Validate canonical scheme, host, port and base path, reject URL credentials and ambiguous destinations. Require verified HTTPS remotely, prevent unapproved private destinations, validate resolved addresses through connection time and isolate loopback from proxies. Refuse where the actual route cannot be constrained. [Reqwest follows redirects](https://docs.rs/reqwest/0.13.5/reqwest/) by default and needs [explicit timeouts](https://docs.rs/reqwest/0.13.5/reqwest/struct.ClientBuilder.html); disable redirects and transparent resends. Treat all data as untrusted, separate instructions from metadata and accept only complete bounded output matching known aliases, `Keep`/`Review` and confidence 0–100. Invalid output leaves the original finding intact. No tool call, shell, path, approval, risk override or executable action from AI.

## 8. Validation record

**Executed in memory:** existing Node 24.16.0, synthetic inputs only, no installed packages, application files or persistent database. These checks establish two narrow properties, not compatibility of the target binaries.

- Built-in SQLite 3.53.0, `:memory:`: created a two-column strict table, one row and schema version 1. Began an immediate transaction, added a column and advanced to version 2, induced a uniqueness failure, then explicitly rolled back. Assertions for version 1, original two columns, one row and `integrity_check=ok` passed. This did not exercise `rusqlite`, 3.54.1, WAL, file ACLs, power failure or NTFS.
- JavaScript JSON parsing changed numeric `9007199254740993` to `9007199254740992`. Decimal strings for `9007199254740993` and `18446744073709551615` round-tripped exactly, including conversion to BigInt. This supports the wire choice; Serde/TypeScript integration remains untested.

### Contract walkthroughs

Reviewed against the [interaction rules](../design/INTERACTIONS.md), [components](../design/COMPONENTS.md) and [sample](../../references/prototype/prototype.html). These are expected results and test assignments, not passing runtime tests. [Phase 08](../phases/PHASE_08.md) repeats every case across the approved Windows target matrix.

| Synthetic request or event | Rust check → observable result | First runtime owner |
|---|---|---|
| Offline, no profile: select local scope S and scan | Local mode bypasses the provider broker → pages and deterministic review without outbound traffic. Restore requires an enabled, verified Recovery method. | 03/04, then 06/07 |
| `scan.cancel(J7)` while staging G8 over G7 | Verify job owner and cancel before publication → `CANCELLED`, G7 and decisions unchanged, one terminal outcome. | 03 |
| Request the next page with a G7 cursor after G8 publishes | Generation/query mismatch → `STALE_CURSOR`, discard the page and reload, no mixed rows. | 03/07 |
| Keep B in same-name pair A/B; later B changes | Resolve distinct IDs, not sample paths → only A can queue, then `KEEP_CHANGED` blocks it. One copy already in Recovery blocks both. | 04/06/07 |
| Revoke grant R before send, then replay it | Scope, revocation and consumed-state checks → `CONSENT_REQUIRED`, zero dispatch. After send, drop late output. | 05/07 |
| Provider returns unknown alias or truncated stream | Bounded schema and alias validation → `INVALID_SUGGESTION`, local explanation preserved. No decision or path changes. | 05 |
| Approve then dismiss preview or forge confirmation from main window | Invalidate plan or reject caller → `PLAN_INVALID` or `FORBIDDEN`; no mutation. Cancel starts focused. | 06/07 |
| Replace target between preview and Move | Current handle, parent and identity differ → `TARGET_CHANGED`, skip, require a fresh review. | 06 |
| A verified moved, B journal finalization fails, C queued | Stop and reconcile B → `moved`, `uncertain`, `notAttempted`; no false batch success. | 06 |
| Restore into a newly occupied original path | Collision and identity checks → `DESTINATION_EXISTS`; preserve both objects and recovery metadata. | 06 |
| Migration fails while advancing schema 1 → 2 | Explicit rollback and validation → `STORAGE_UNAVAILABLE`, safe diagnostics and blocked writes until verified. | Storage integration, 08/09 |

Use Cargo tests for Rust contracts and decision rules, Vitest for typed state, cancellation and errors, then the matched driver and manual Windows checks for real IPC, credentials and native operations. Compare 759, 760 and 761 CSS px at 100/125/150/200% DPI, keyboard and pointer, both Keep choices, initial Cancel focus, hide/restore, glass and pixel edges. Verify all eight routes against Windows 7 Aero Light × Retro Pixel Art. The prototype's fixed duplicate location and scan timer are sample behaviour, not acceptance or timing evidence.

For performance use release builds on identified hardware, cold and warm profiles, at least five runs, median/range and raw data. Sum unique Rust and attributable [WebView2 process group](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/process-model) private working sets every second for 120 s after a 60 s settle. Include helper processes without double counting unrelated Edge sessions. Exercise the million-entry and known-change fixtures, collect queue, CPU, disk, index and hash metrics and at least 100 responsiveness samples per condition. Measure signed installer variants separately in bytes and decimal MB. No benchmark results are available.

## 9. Approval ledger and Phase 03 readiness

| Phase 01 item | Status at r1 | Owner and required next evidence |
|---|---|---|
| 01 sequencing, 04 duplicate sample, 10 baseline | Documented resolution retained | QA: 05 uses a mock handoff; 06/08 run actual offline operations. Test the second Keep selection in 07. Repository owner retains the snapshot IDs. |
| 03 source and 08 design conflicts | Authority resolved by A1/A3; runtime parity unverified | UI QA: run the explicit boundary/DPI matrix before visual acceptance. A later PDF requires impact review. |
| 05 D1 build and D2 security | **Blocking** | Build and security reviewers: reconcile clocks and parser versions, review exact locks, feature trees, build scripts, notices, binary provenance and current advisories. Prove clean isolated x64 build, type checks, tests, IPC denial and worker bounds. |
| 05 D3 storage | **Blocking** | Storage reviewer: verify exact linked SQLite, migration rollback, checkpoint durability, disk-full behaviour, per-user ACLs and recovery/cache separation with a disposable on-disk fixture. |
| 05 D4 distribution | **Open** | Release QA: confirm supported runtime/driver builds and minimum patch policy, tool signatures, licensing and [offline packaging](../phases/PHASE_09.md). Release measurements remain later-phase obligations. |
| 06 recovery | **Blocking** | Windows and security reviewers: prove the A5 primitive, private destination, crash reconciliation and restore matrix. If proof fails, retain refusal and return alternatives for owner review. |
| 02 consent and 07 credentials | **Blocking for external analysis** | Product owner and security QA: approve the actual interaction separately, demonstrate trusted activation, zero sends on denial, one authorized send to a mock, vault isolation, rotation and redaction with synthetic markers. |
| 09 resource limits | A6 approved; other budgets proposed | Architecture reviewer: accept or revise numeric limits with rationale; QA measures compliance in 08/09. |

**Next decision:** use a separately authorized, already provisioned disposable Windows fixture with synthetic data (recommended: greater confidence without altering the workstation), or supply equivalent signed build, dependency and recovery evidence for review (less setup here, requires reproducible provenance). Until that evidence exists, retain the holds. Any dependency installation or system configuration change requires explicit permission. No preferred technology has been replaced.

**Phase 02 remains open. Phase 03 is not ready.** Record dated evidence and dispositions, the final reviewer, approved revision and exact scope before closing the phase. Subsequent reports must cite that approved revision. A separate user authorization is required even after sign-off. No Phase 03 work is included here.
