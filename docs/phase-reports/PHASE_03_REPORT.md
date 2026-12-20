# Phase 03 — Native filesystem core

**2026-12-19 · Implementation in review · Phase 03 exit held.** The owner authorized this [phase and P03-EX-01](../phases/PHASE_03.md#authorization) on 2026-12-17. This report covers `pixel-era-core` 0.1.0, the [PE-02/r2 read-only scope](PHASE_02_REPORT_R2.md#approved-scope-of-c6) and the [v1 contracts](PHASE_02_REPORT.md#4-proposed-ipc-v1-and-resource-limits). The baseline is `main` at `49e57d43d8692d5d08e0a37d857010875520e0cf` plus the recorded Phase 02 closure. The owner remains the acceptance authority.

## 1. Resume and supply-chain review

The first interruption left a locked application graph and an incomplete comparison. The Windows and all-target tree renderings differ: the cached Serde manifests declare `serde_core → serde_derive` and `serde_json → serde` under `cfg(any())`, a condition that is always false. Cargo's target-all display includes both. The corrected comparison checked the full edge sets, not indentation or traversal order: **57 Windows edges, 59 all-target edges**, identical packages, versions and features across those trees. Compared with the approved fixture, Windows normal/build inputs matched after identifying the different workspace roots. No application dev graph, root build script or additional target.

On 2026-12-18 the technical review matched all 36 application lock checksums against the registry cache and archives and 3,227 extracted files against archive contents. Prior accepted input `audit.json` SHA-256 `1cb90e2816d867bd40fe74d3de17b3252bc6c9dbb72c2d0c58bcf7c96271491b`. Identical provenance, license/notice records, native inputs, MSRV checks, three host macros and seven build-script hashes; no yanks in the reviewed index. Retain notices including Unicode-3.0. The legacy `fallible-streaming-iterator` lacks VCS attestation. Two `syn` majors support different macros. The only project JSON parser is `serde_json` 1.0.157. OSV had 36 complete, empty results on December 17. The 21 previously reviewed RustSec records were outside the locked versions; subsequent advisory-db changes through the December 19 check concerned `numkeys*` and `wasmtime*`.

The only resolved feature changes versus the fixture are removal of `rusqlite/backup` and addition of Windows projections for ACL checks, token queries, relative NT opens and I/O (`Win32_Security_Authorization`, `Win32_System_IO`, `Win32_System_Threading`, `Wdk_Foundation`, `Wdk_Storage_FileSystem` and namespace parents `Win32_System`, `Wdk`, `Wdk_Storage`). SQLite 3.55.0 C SHA3-256 `0ec0baba5c3f7d2a1b50193495f90d4336bf218d7d10ee29af0c7dedf16d3156` matched the prior upstream review.

The second interruption left the review record, manifest, lock and initial library types. No active compiler, earlier native test output, populated synthetic cases or compiled target was found. The December 19 recheck matched the official stable manifest SHA-256 with its published checksum: still the 2026-11-27 release. Installed Cargo, rustc and driver hashes matched the December 18 checkpoint. No new Rust/Cargo repository security advisories since December 17 were identified. The isolated cache, environment, permissions and project inputs were checked before compilation.

**P03-EX-01 remains temporary.** Only Cargo's embedded 1.0.150 and the rustc driver's 1.0.145 are excepted. Relies on trusted inputs, standard-user isolation, frozen offline debug, the built-in MSVC target and local non-distributable Phase 03 work. Tooling denial of service and unidentified affected paths remain possible. Stop for a toolchain change, new applicable finding or changed inputs pending review. Expiry is the next official stable Rust release or **2027-01-16**, whichever occurs first. Reassess before reuse; installation needs approval. No carryover to Phase 04, CI, real data, packaging or release. The [independent Microsoft catalog discrepancy](PHASE_02_REPORT_R2.md#security-holds) remains unresolved.

## 2. Implementation and handoff contract

| File | Responsibility |
|---|---|
| [`Cargo.toml`](../../Cargo.toml), [`Cargo.lock`](../../Cargo.lock) | Native library only, edition 2024, pinned inputs. |
| [`src/lib.rs`](../../src/lib.rs), [`src/model.rs`](../../src/model.rs) | Host-bound engine and sessions, scope selection, progress and sanitized errors. |
| [`src/nt.rs`](../../src/nt.rs), [`src/walk.rs`](../../src/walk.rs) | Windows handles, checked directory records, scope and policy, iterative traversal. |
| [`src/private.rs`](../../src/private.rs) | Standard token, pinned private NTFS location, owner/ACL and sidecar validation. |
| [`src/store.rs`](../../src/store.rs), [`src/schema.sql`](../../src/schema.sql) | Strict v1 schema, staging, change evidence, integrity checks and cache lifecycle. |
| [`src/jobs.rs`](../../src/jobs.rs) | Tokio job supervision, backpressure, batch limits, cancellation and publication. |
| [`src/query.rs`](../../src/query.rs) | Bounded logical JSON v1 requests, cursor-bound pages, detail and summaries. |
| [`src/reader.rs`](../../src/reader.rs) | Cancellable, locally consumed, freshness-checked file chunks. |
| [`src/tests.rs`](../../src/tests.rs) and module tests | Synthetic Windows integration, fault injection, migration, concurrency and budget checks. |

### Authority and source reads

The native host supplies an existing private directory named `PixelEraIndex` below local app data. It must authenticate the caller, obtain a trusted selection, hold a separate `Session` per caller and drop it on close. Paths enter only through trusted bootstrap/selection. There is no exposed renderer, SQL string, path command, file-content IPC or privileged bridge. Opaque references locate data within a session; an ID alone grants no access.

The accepted root is a canonical drive-letter **directory** on directly mapped fixed NTFS. Device syntax, shares, substituted drives, alternate streams, malformed components, overlap with the index, reserved Recovery/storage names, unsupported identities and volume changes fail closed. The walker pins the entire ancestor chain without delete sharing, opens one checked component relative to its parent, requests no recall or reparse traversal, and verifies handle type, attributes, volume and 128-bit identity. It revalidates the selected chain on reuse. Directory enumeration uses handle-bound extended IDs. The approved root and children honor hidden/system settings; exclusions use exact relative native components. Descendants of excluded directories are never scheduled. No elevation, ACL changes, source writes, link following or content reads during scanning.

Depth-first traversal retains a 4 KiB listing block per active directory, with a conservative 512-frame limit. Unsupported depth or path length becomes a gap. Child failures and incomplete listings retain readable results and record counts by parent and safe code. An invalidated root or failed job preserves the prior publication. This is an observed traversal, not an OS point-in-time filesystem snapshot.

### Incremental index and cancellation

The private store allows only the database and its WAL/SHM companions. It checks the owner, inherited access restricted to the current user, SYSTEM and Administrators, and single-link files. One writer uses WAL, FULL sync, defensive configuration, trusted schema off, extension loading omitted, DQS off, strict tables, foreign keys, memory temp storage, 2 MiB target cache per connection and a 1.5 s busy timeout. The first schema is created transactionally. Existing files must pass version, application ID, schema, integrity and FK checks. No in-place upgrade of an existing schema is implemented. A future version needs the separately reviewed backup/migration path.

Scope identity includes exact UTF-16LE root, volume, ancestor identities and policy revision/options. All starts reconcile the selected tree; `changed` and `gap` are native hints, not a persistent watcher. After an overflow/gap no prior row is copied. Otherwise reuse requires fresh handle metadata, matching identity, creation/change/write times, size, allocation, attributes and link count. Access time is refreshed separately. Entry IDs remain distinct for hard links. Unambiguous single-link identity and creation evidence can indicate a move; names alone cannot. Missing entries count as removed only between complete generations. `removed:null` means insufficient evidence, including an initial or partial scan. An entry newly visible after incomplete coverage can be `observed` rather than asserted new.

Tokio supervises one blocking writer job with a scoped traversal thread. Two global source slots conservatively satisfy the four-global/two-per-volume ceiling. No hash workers are scheduled. At most two SQLite readers; readers use independent transactions. Pending observations are bounded by 1,024 entries and 8 MiB; the first of 256 rows, 1 MiB or 100 ms triggers a flush. This is a dispatch threshold, not a hard upper bound on a blocking OS call or commit time. Publication switches the scope pointer in one transaction. Cancel and the final commit use the same lock; cancellation stops dispatch and waits for outstanding work before the terminal result. Failed/cancelled staging is discarded when storage remains safe. Superseded cache generations are reclaimed at the next staging start or normal reopen. No durable decision or recovery tables are owned by this phase.

### Native consumer

`Engine::select` returns a session with `scope_id()` and optional `initial_generation()`. `Session::request` accepts `{v:1,requestId,op,args}` for `scan.start`, `scan.status`, `scan.cancel`, `index.page`, `index.detail` and `storage.summary`. Start uses `scopeId`, decimal `preferencesRev` and optional `hint`; job requests use `jobId`. `Session::events` coalesces progress at five per second with a terminal bypass. Counts and bytes use decimal strings. A client can refresh status for its most recent job.

Queries require `scopeId` and `generation`. Page supports `filter` (`all`, `files`, `directories`), `sort` (`name` in raw UTF-16LE byte order or `size`, ascending), optional `parentId`, `cursor` and `limit` (default 100, maximum 250). The bounded 32-position cursor cache belongs to the session and binds generation, filter, sort, parent, limit and the last key plus item ID. Refresh stale or evicted cursors from page one. Requests cap at 64 KiB, replies at 512 KiB. Details by `itemId` provide exact UTF-16 units in addition to display text, NT timestamps in 100 ns ticks, flags, volume/object identity, link count, logical and allocated bytes and local gap evidence. Summaries count observed directory entries; logical bytes are not physical savings.

`Session::read_chunks` is a native-only interface. It checks the current generation and indexed ancestors, preflights metadata, verifies the data handle, denies concurrent writers, checks between 1 MiB chunks and rechecks freshness at the end. Treat all data as provisional until success. `ReadCancel` cannot interrupt a kernel call or blocked consumer. Reads and scans exclude each other. No duplicate grouping, fingerprinting, recommendation, mutation, credential access or network transport is implemented.

## 3. Implementation evidence

**Final run: 12 passed, 0 failed, 0 ignored in 23.24 s.** OpenCode technical review, 2026-12-19 UTC. Standard user, Windows 11 Home 26H2 x64 build `26300.10253`, official Rust/Cargo 1.100.1, Build Tools 18.13.2, compiler 19.52.37032, linker 14.52.37032.0, SDK 10.0.26100.9457. The final incremental debug library build succeeded in 7.23 s. The test target took 12.36 s to compile. These are local observations with warm dependency artifacts.

| Case | Expected and observed |
|---|---|
| `native_smoke` | Created the private strict v1 DB, scanned a 9-byte Unicode entry, published one row, rechecked live storage and read it on a second connection. |
| `native_names_gaps_and_owner_boundary` | Exact 441-unit path with Unicode and unpaired surrogates; two real same-tree NTFS hard-link names had distinct entries and one identity. Hidden, system, reserved and excluded entries produced four policy gaps; opting in and removing the user exclusion left one reserved gap. Overlap, malformed roots, wrong revision, other-session jobs and unauthorized pages were refused. |
| `read_freshness_lock_and_chunk_cancellation` | Real exclusive sharing denial before any sink call. Read and checked 2,097,159 synthetic bytes. Cancelled after one 1 MiB chunk and during a deliberately blocked sink; no premature completion. Old generation rejected. Source bytes matched after the test. |
| `cancel_drain_rollback_and_reopen` | 40 controlled cancels during traversal, a write transaction and before commit. Prior snapshot survived cancellation and three injected job failures. Publication-first cancellation returned completed. Full checkpoint **415/415** frames; normal reopen kept the current generation and discarded an abandoned stage. |
| `requests_paging_pressure_and_refresh` | 4,096 regular files, 17 size-sorted pages with tied sizes. Names and contents matched independent fresh reads. Default 100, maximum 250, invalid limit/envelope/operation, cross-session, wrong-query and stale cursors tested. Previous publication remained readable during refresh. All 4,096 rows qualified for ordinary reuse; zero copied on a gap, same covered results. |
| `denied_listings_do_not_dispatch_or_authorize_content` | 14 injected listings, including cycle, junction, unknown tag, offline and recall flags, hidden/system and excluded locations: **zero child-opener calls**. |
| `incremental_evidence_and_failed_listing` | Injected immutable observations for additions, same-path change, rename, removal and ambiguous hard links. Two unchanged, one changed, one moved, two added, two prior names removed. Five injected reasons under one unreadable directory retained readable rows, marked partial and returned unknown removals. |
| `refuse_unrelated_private_files` | Unrelated private file and orphan WAL denied before database creation. Synthetic marker preserved. |
| `failed_initialization_and_future_schema_are_not_adopted` | In-memory unexpected schema caused rollback of objects, application marker and version; v99 refused without reverting its version. |
| `byte_limited_reply_and_exact_request_boundary` | Exactly 65,536 input bytes accepted. First reply was **521,841 bytes** for 221 long names. Continuation supplied the other 29. The request suite rejected 65,537 bytes. |
| `byte_pressure_unblocks_on_cancel` | Injected wide observations reached **8,381,696 charged bytes at 116 entries**; the next reservation blocked before 8 MiB. Cancellation released all reservations. |
| `byte_and_idle_flush` | Wide synthetic batches capped at **1,013,544 charged bytes**; idle flush observed at **106.873 ms including the SQLite commit and scheduling**. Trigger uses a 100 ms deadline; this observation does not establish a 100 ms end-to-end bound. |

### Measured limits

- **Cancellation:** nearest-rank p95 (38th of 40) was **16,000 ns / 0.016 ms** from the native cancel call to acknowledgement, below the 250 ms target. P95 from the same start through release of the controlled block and terminal drain was **13.5135 ms**. No UI transport was involved. A real hung kernel call, storage stall or competing commit can take longer.
- **Slow consumer:** paused the first write until the producer reached capacity. The 4,096-file scan took **1.2103157 s**, peaked at **1,024 pending entries / 272,384 charged bytes**, committed 17 batches (maximum 256 rows / 68,096 charged bytes) and delivered six nonterminal events plus one terminal event, final sequence 7. Progress contained no item names. Byte accounting includes retained path capacity and a per-packet allowance, not total process memory.
- **Process memory:** Windows working-set samples for the debug test process were 10,645,504 bytes before the scan, 10,764,288 at queue saturation and 12,062,720 after completion. Reported process-lifetime peak at those points was 16,707,584 bytes. The process had already run other tests; this is neither a private-set estimate nor a product memory budget pass.
- **Evidence boundary:** real host tests used newly created synthetic trees only. Rename, removal, edit, listing denial, volume disconnect, hostile link/placeholder metadata and write failure used injected observations or controlled errors. No source deletion, deliberate permission changes, forced termination or teardown. A blocked sink is not a blocked disk driver. No real cloud provider or real user content was exercised.

### Reproduction and evidence identities

The lab is `%LOCALAPPDATA%\Temp\opencode\pe03-core`, outside Git. `scope.cmd` sets private Cargo, target, home and temporary directories, `PE03_CASES`, two build jobs, `CARGO_NET_OFFLINE=true`, and `LIBSQLITE3_FLAGS=-DSQLITE_OMIT_LOAD_EXTENSION -DSQLITE_TRUSTED_SCHEMA=0 -DSQLITE_DQS=0`. After confirming current exception validity and matching inputs, the recorded commands were `scope.cmd build` and `scope.cmd test` with `RUST_TEST_THREADS=1` and `RUST_TEST_NOCAPTURE=1` for the final tests. Both append `--frozen --target x86_64-pc-windows-msvc`. Each test case uses a fresh lab directory. No additional installation or configuration change is needed for this recorded environment. The local gate file is a dated review record, not a permanent authorization.

| Artifact | SHA-256 |
|---|---|
| `Cargo.toml` | `e14ec78285a14b064853eb40524f7adeecd3eb1c5377eb97632bd868e184c697` |
| `Cargo.lock` | `fb7ed4cece03ed02c645a3d0da7bda942966cb26f2513c980e767579b8eca541` |
| Application graph `evidence/comparison.json` | `619c525da3145c47c7d485b83afb589a7a9bbd7fb9ba93a0e3e449d221cb6f22` |
| 13 source inputs: manifest, lock and `src/*` | `9fa3a9e12c01f00298a4019da7ff5b08b4abdf1a511387fc6e6977ecb7c2013f` |
| `evidence/native-result.json` | `61db505239b254353654bd66869a0039db1ac4d2fdde8f88251a04a9cd07df55` |
| `evidence/build-03.log` | `bf12160f3c1611a6fc99cb6ddb45acbe920326126af4a02c5b4cb69b4c13958c` |
| `evidence/test-08.log` | `e4d0616eca8b8c71c2464cea15668333a54b5fd0bd493349b2ae5cf4220b9f89` |
| Debug `libpixel_era_core.rlib` | `7768ed6c4723aee252ba218aca4eb034ad220542c5ff0d84ff5b7961c95f0de0` |
| Debug native test executable | `950e8c74c0c152fdbe18ec52a587c25fa8370aad9d2a9d6882b9163adefb4f6f` |

Source identity hashes the sorted UTF-8 list `sha256`, two spaces, relative slash path, LF, using actual workspace bytes. The local receipt includes per-file hashes, imports, wrapper and exception recheck references. The x64 test executable imports NT/Win32 handle and security APIs and has no WinHTTP, WinINet, Winsock, WebView2, credential-read/write or external SQLite DLL import. General-purpose runtime/test and SQLite imports include process and file functions, including `DeleteFileW` in the SQLite VFS. Import presence alone does not establish reachable operations. Source review found only read-only source opens and the restricted database interface in the library; the synthetic fixture creator is test-only.

**Development corrections:** retained intermediate logs. The initial tree comparison assumed byte equality. Early builds used a disabled statement-cache API and unsupported integer bindings; these were corrected against the reviewed feature set. The first private-folder smoke run refused an incompatible NT directory-option combination (`STATUS_INVALID_PARAMETER`). Kept `NO_RECALL` and reparse protections and enforced directory type on the returned handle. The byte-limit test initially attempted to transfer a SQLite mutex guard between threads; the final test borrows the connection instead. No dependency or toolchain change was needed.

## 4. Exit and Phase 04 readiness

**Implementation available for review; Phase 03 remains open. Phase 04 is on hold.** The native interface, stable paging, bounded delivery, synthetic change evidence and controlled cancellation meet the ordinary-lab portion of the handoff. The [PE-02/r2 Class V gate](PHASE_02_REPORT_R2.md#which-checks-need-a-vm) requires additional evidence before exit.

1. Obtain explicit disposable-VM case and rollback authorization or equivalent reproducible evidence. Verify isolation, synthetic accounts, disconnected networking, dedicated volumes and a rollback checkpoint before any hazardous test.
2. Exercise adversarial NTFS ACLs and cross-user isolation; root/ancestor substitutions, junctions, symbolic links, unknown reparse tags, actual placeholder non-hydration and storage/sidecar races. Confirm no content access for blocked cases.
3. Verify real volume loss, disk exhaustion, interruption during staging/commit and restart durability, previous-generation preservation and unsafe-store refusal. Reconcile failures before acceptance. The current evidence covers ordinary reopen and injected errors only.
4. Review results against the [Phase 03 exit criteria](../phases/PHASE_03.md#exit-criteria). No 25H2 run, integrated UI, million-entry release benchmark, or packaged evidence is claimed. A2 requires both serviced targets for integrated acceptance. Full change notification integration, real driver latency and migration from an existing schema remain unverified.

Phase 04 requires its own authorization and toolchain/dependency decision after Phase 03 acceptance. A1–A6 remain in effect, including the original UI references and A6 retention boundary. No later-phase records are pruned or managed here. [P-SPACE-01](PHASE_02_REPORT_R2.md#7-release-conditions) remains open before release. The existing closure/approval changes in `README.md`, `docs/phases/PHASE_02.md` and `docs/phase-reports/PHASE_02_REPORT_R2.md` were preserved; current status is also recorded in `docs/phases/PHASE_03.md` and this report.
