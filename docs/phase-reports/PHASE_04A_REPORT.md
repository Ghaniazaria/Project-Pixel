# Phase 04A — Isolated analysis implementation report

**2026-12-20 · Phase 04A complete and accepted.** Both final frozen offline debug runs passed **16/16** [acceptance groups](../phases/PHASE_04A.md#acceptance-matrix). [03B](../phases/PHASE_03B.md) remains open, V01–V12 **NOT RUN**. [04B](../phases/PHASE_04B.md) remains blocked.

## Owner acceptance

On 2026-12-20 the PIXEL ERA product owner formally accepted the Phase 04A implementation and its 16/16 successful synthetic acceptance results, subject to **all documented limitations**. This satisfies only the 04A acceptance prerequisite in [PE-02/r3 R7](PHASE_02_REPORT_R3.md). The [production integration requirements](../phases/PHASE_04B.md#production-integration-requirements) remain outstanding. This decision grants no new implementation or execution authority.

**P04A-EX-01 expired upon completion of the approved work.** It has not been renewed or extended. No automatic renewal applies.

## 1. Implementation and decisions

`pixel-era-analysis` 0.1.0 is an independent, unpublished Rust 2024 workspace. Its [manifest](../../analysis-core/Cargo.toml) and [lock](../../analysis-core/Cargo.lock) have no link to the application graph. The [library](../../analysis-core/src/lib.rs) declares `no_std` and `forbid(unsafe_code)` and uses `core` and `alloc`. It receives synthetic records from a caller. There are no state files, readers, content samples, fingerprints, providers, commands or operation plans.

| Source | Behaviour |
|---|---|
| [Model](../../analysis-core/src/model.rs) | Schema and rules v1. `AnalysisInputV1` binds scope, generation, evaluation time and coverage to a stream of `Entry` values. Native names stay raw UTF-16. File IDs are 128-bit and paired with volume IDs. Separate reliability, attributes, times, availability, links, allocation, protection and simulated Recovery. |
| [Analysis](../../analysis-core/src/analysis.rs) | Pull one entry at a time. Check sizes, IDs, components, exact duplicate sibling names, parent graph, volume boundaries and ancestor policy. Iterative walks accept out-of-order parents. Finish privately and check cancellation before returning the complete result. |
| [Accounting](../../analysis-core/src/accounting.rs) | Checked folder, type, volume and scope logical sums; top ten directory entries by size with ID tie-break; distinct logical and reported allocated bytes by reliable object. Recovery allocation is a subset. Preserve observable subtotals and withhold complete totals on gaps. |
| [Policy](../../analysis-core/src/policy.rs) | ASCII extension comparisons on native units, context and type hints, ancestor protection, fixed-clock ages, simultaneous issue codes, deterministic risk, confidence and advisory rules. |
| [Results](../../analysis-core/src/results.rs) | `AnalysisResultV1` provides lookups, bounded pages, advisory Keep selection and conditional bytes for its alternative. Opaque reference identity changes on every new result and successful Keep selection. Stale items, reviews and cursors fail on the replacement result. |

### Rule and estimation choices

- **Risk v1:** Use whole synthetic seconds. Review large files at **1 GiB**. Low risk requires a `.tmp` or `.temp` name, corroborating temporary attribute or hint, age ≥**30 days** and no blocking issue. Ordinary and large files are Medium. Managed, protected, Recovery and uncertain items are High. Treat programs and backups as protected; a log extension alone gives no low-risk classification. These are initial advisory thresholds, independent of A6. Rules return an explanation code, confidence and a suggestion. `Pending` and `Disabled` are the only decision and execution variants.
- **Coverage:** One unavailable entry, unknown length or explicit gap makes the scope and rollups partial. Observed bytes can still be useful. Missing identities or conflicting object observations withhold unique/allocated totals. A partial scope cannot produce candidate groups. This conservative policy can suppress otherwise useful results.
- **Candidates:** Group distinct plausible objects by nonzero length. A group is always unverified. Count aliases once for allocation; protect all aliases of a protected object. Withhold estimates for ambiguous, multiple-link, incomplete or special-allocation cases. For an unambiguous group, assume all members were equal and retain the largest allocation: conditional bytes = sum of allocations minus their maximum. The two-member Keep simulation instead reports the selected alternative's allocation. These views must never be added together. There is no claim that any bytes would be reclaimed. P-SPACE-01 remains open.
- **Freshness:** A new result invalidates references against that result even if a generation number was reused. Changing Keep invalidates earlier directions and cursors. Either member in Recovery blocks a simulated pair. The caller must publish only a successful result and use the current instance for resolution. There is no global session or persistent authority.
- **Bounds:** Per invocation, 4,096 file and directory observations, 512 ancestors, 32,767 UTF-16 units per component, 2 MiB combined names. One pending item; separate capped maps for exact joins, aggregation and size groups. Capacity errors return no result. The generator must yield promptly and bound its own inputs. Pages use entry ID order, default 100/max 250, query-bound cursors and a conservative local charge of 512 header bytes plus 512 per row and six per UTF-16 unit. The fixed request charge includes its cursor. No IPC serializer or progress stream is enabled.

## 2. Security and reproducibility

**Workstation:** MSI Thin 15 B12UC, Windows 11 26H2 x64 `26300.10253`, standard user. No new tooling. Build Tools 18.13.2, signed linker 14.52.37032.0 and the existing Windows SDK environment. The [Microsoft catalog discrepancy](PHASE_02_REPORT_R2.md#security-holds) is still unresolved.

**Preflight:** At 02:01 UTC and again at 02:17 UTC the [official stable manifest](https://static.rust-lang.org/dist/channel-rust-stable.toml) and published SHA-256 matched the reviewed 2026-11-27 baseline. No newer compliant stable release identified. Delta checks of the Rust and Cargo repository security advisories and RustSec advisory-db from the earlier 01:40 UTC checkpoint found no new entries in the checked interval. No new project-dependency audit was needed. Verified installed executables and driver against the reviewed hashes, and all **45/45** standard-library files against the cached official archive matched to the manifest. `-Vv` confirmed both exact commits in [P04A-EX-01](PHASE_02_REPORT_R3.md#p04a-ex-01).

**Temporary risk acceptance:** Cargo's embedded `serde_json` 1.0.150 and rustc driver's 1.0.145 only, subject to the approved denial-of-service and unidentified parser-path risk. No project parser or dependency waiver. Earlier expiry triggers and the 2027-01-16 ceiling remained binding. Use ended with 04A development. Any future work needs a new applicable security and authorization decision; prefer reviewed compliant official tools and obtain installation permission first.

**Isolation:** Separate private `%LOCALAPPDATA%\Temp\opencode\pe04a-core` with inherited user/SYSTEM/Administrators access. Checked configuration ancestry, reparse status, standard token, overrides, tool hashes and inputs. Selected explicit Rust and MSVC paths, isolated home, Cargo home, target and temporary directories, offline mode, two build jobs and one test thread. No wrapper, custom target, bootstrap or special diagnostic flags. No acquisition during builds. Cold run used newly empty `cargo-final` and `target-final`; warm run reused both.

**Graph:** `cargo generate-lockfile --offline` on the independent manifest, then frozen target metadata and normal/dev/build trees for both MSVC x64 and all targets. One root package, two targets (library and explicit `acceptance` integration test), zero dependency edges, enabled features, build scripts, proc macros and project JSON parsers. The locked graph was reviewed before compilation. The workspace uses the built-in `x86_64-pc-windows-msvc` target.

**Recorded invocations:** From the private lab with the controlled environment, `cargo test --frozen --target x86_64-pc-windows-msvc --manifest-path <crate>/Cargo.toml` on cold and warm directories, then `cargo build` with the same arguments for the debug library. The command record documents past runs. The local gate refuses further use after the completion receipt. No release build, signing, transfer or deployment.

**Capability review:** Checked entry points, imports, modules and test inputs. The library has no `std`, FFI, unsafe code, OS handles, SQL, provider, network or process invocation. Tests use synthetic data, the standard Rust test harness, controlled threads, channels and a monotonic clock. A selected-symbol check of 261 undefined library symbol lines found no direct Windows imports or selected file/process/network/credential/SQLite APIs. The test executable's runtime imports include general file and process APIs such as `CreateFileW` and `CreateProcessW`; no WinHTTP, WinINet, Winsock, WebView, credential read/write or SQLite DLL import was identified. Import checks supplement source and graph review. This is a trusted in-process library; callers and the underlying runtime are outside its capability boundary.

## 3. Acceptance results

Fixture definitions: [common generator](../../analysis-core/tests/fixtures.rs), [classification and policy](../../analysis-core/tests/policy.rs), [accounting and candidates](../../analysis-core/tests/accounting.rs), [limits and reproducibility](../../analysis-core/tests/bounded.rs), [test entry point](../../analysis-core/tests/acceptance.rs). The fixed input uses scope 17, generation 9, rules v1 and time 8,640,000 synthetic seconds. The tests supply all expected identities, lengths, dates, labels and flags independently of the native engine.

| ID | Final result, both runs | Expected and observed |
|---|---|---|
| A04-01 | PASS | Reversed input gave identical categories and findings. Mixed Unicode, an isolated surrogate and a 32,767-unit name round-tripped exactly. Conflicting hint flagged. |
| A04-02 | PASS | Empty total 0; four-file total 23, nested 18, media 14, tied ranking by ID. A 512-ancestor tree succeeded. Additional depth, cycles, missing/file parents, identity conflicts, exact sibling repeats and volume crossings refused. |
| A04-03 | PASS | Exact 9,007,199,254,740,995 and `u64::MAX` preserved. Logical and allocation overflow, invalid IDs, zero links, invalid components and unsupported versions refused. |
| A04-04 | PASS | Three names, two objects: 300 entry bytes, 200 unique logical, 228 allocated, no multi-link estimate. Three independent allocations 100/140/120 gave 220 conditional bytes. Outside links, protected aliases, conflicts, sparse/compressed/shared allocation handled conservatively. |
| A04-05 | PASS | Partial empty input had unknown total. Disconnected and missing-size fixture retained 10 observed bytes and two sized entries, with incomplete rollups and no candidate group. Missing identity, link count or allocation remained explicit. |
| A04-06 | PASS | Three distinct 9-byte objects remained unverified; 8-byte and zero-length items excluded. Collision and differing synthetic labels stayed in the test oracle. No hash or content field enters the library. |
| A04-07 | PASS | Windows ancestry, five reserved storage names, attributes, blocked availability, protected and uncertain objects remained non-executable. |
| A04-08 | PASS | With corroboration, 2,591,999 seconds Medium and 2,592,000/2,592,001 Low. Missing/future evidence High. Backups protected. Large-file boundary tested at 1 GiB − 1 and 1 GiB. |
| A04-09 | PASS | Low, Medium and High recommendations bound to the input. All Pending, execution disabled. |
| A04-10 | PASS | Same name under different folders: Keep 1 → alternative 2 (128 conditional bytes); Keep 2 → alternative 1 (100). Old selection/cursor stale. Recovery on either side blocked both choices. |
| A04-11 | PASS | Scope, generation, rule, evaluation time and coverage mismatches rejected. Replaced identity, changed size/time, protection, availability or missing Keep invalidated old references even under the same generation. |
| A04-12 | PASS | 501 reversed entries returned 250/250/1 in ID order; default 100. Requests charged 112 bytes, invalid limits and wrong-context cursors rejected. Exact 524,288-byte page fit; one more name unit deferred the third row without loss. |
| A04-13 | PASS | Pre-cancel, controlled mid-ingestion stop and final iterator cancellation produced no result. Prior result remained usable. Both p95 acknowledgements below 250 ms. |
| A04-14 | PASS | 4,096 distinct objects of equal size formed one bucket. A million-entry generator stopped on pull 4,097. Names reached exactly 2,097,152 bytes; excess rejected. One pending item, peak charged 65,742 bytes. |
| A04-15 | PASS | Exhaustive output-domain assertions plus capability, entry point, dependency and symbol review above. |
| A04-16 | PASS | 1,024 generated entries, 16 sizes, 8,704 logical bytes, 8,568 hypothetical bytes. Identical expectations and per-item results in both orders and both cache conditions. |

| Final run | Cargo preparation | Test duration | Passed / failed / ignored | Cancel p95 acknowledgement | Cancel p95 through drain |
|---|---:|---:|---|---:|---:|
| Cold | 4.77 s | 0.49 s | 16 / 0 / 0 | 200 ns | 141,500 ns |
| Warm | 0.05 s | 0.49 s | 16 / 0 / 0 | 300 ns | 171,400 ns |

No 04A group was blocked, filtered out or left unexecuted. The final debug build reused compiled outputs and completed in 0.03 s. Before the final runs, an initial suite also passed; review then tightened sibling uniqueness, reserved contexts, backup and temporary rules, multi-link explanations and direction-specific Keep estimates. Initial records are preserved separately.

**Measurement boundary:** Each final run used 40 controlled cancellations, nearest-rank p95 = 38th sorted sample. Acknowledgement measures returning from setting the atomic stop flag; drain includes release of a controlled pause at item 129 and joining the worker. No renderer, native I/O or real blocked driver was involved. Capacity measurements describe exact input and page charges, excluding allocator overhead, caller storage and process working set. They establish no product latency, RSS, IPC or large-index guarantee.

## 4. Evidence identities

Base `main` at `49e57d43d8692d5d08e0a37d857010875520e0cf` plus unstaged work. The source identity covers the 13 actual files under `analysis-core/`: SHA-256 of the UTF-8 list sorted by slash-relative path, one `sha256`, two spaces, path and LF per file. The private `evidence/completed.json` contains per-file, run, tool and artifact references. Local binaries stay private. Hashes identify this workstation's outputs; binary reproducibility across machines was outside scope.

| Artifact | SHA-256 |
|---|---|
| `analysis-core/Cargo.toml` | `ed8b5a23f82378e693ce4ac98fcb9c7b69d0dce330a54da32be2217b2709f840` |
| `analysis-core/Cargo.lock` | `a87bf6547ad1be320c14e05fbe6343d07631d17e03e79c81bbf95732e658716c` |
| 13 analysis inputs | `bc481789f1ad150d14a0ec042f56c4aabc523fb0b94c3c2df4f08ca686774a6a` |
| Stable manifest | `5b7037aed7436905b9c8ebc5af92554df9e045408a294a8f08f216ff7687d273` |
| `evidence/tools.json` | `689d9da8b2ce7d1b46e48efc2f709d9e68b07fc217f8d28cd323324f4e93388f` |
| `evidence/review.json` | `e4f624c91241bda6bba8dcc7bee5a3dbf1588580d6a819b402e44ab7d14ad171` |
| `evidence/test-cold.log` | `480a6f91b428038ddf241667f0f901f52159d057a8f128317d31338412edd3a8` |
| `evidence/test-warm.log` | `f3630ba1367b0f40b2279c684f22ee75cb7c780fee97435becf9841281eec7d9` |
| `evidence/build-final.log` | `736e2582f563605dd272e5fb977840b0c0767377d27b6940c440caf75eec7157` |
| `libpixel_era_analysis.rlib` | `11f547358896dc3d1111763d2f8fe5610664e30fb029594d99682f42b2edbd00` |
| `acceptance-6bb5ca78c5bd4ff6.exe` | `70233d54a06cc2b8260ec00844e4f620bb2d46c745b00a33c2e5e82cf380cd47` |
| `evidence/completed.json` | `b92f9006fe8673e53f87fcffbdf2593fd7d6d3a1a5d64ac99c2006b9c9018d86` |

## 5. Readiness and remaining risks

**04A accepted. 04B blocked.** The 13 application source inputs, original receipt, graph comparison and final build/test logs still match the [03A evidence](PHASE_03_REPORT.md). No previous native test was rerun. A1–A6, P-SPACE-01, technology stack and protected UI/UX references remain in force. No VM or ThinkPad work, host cleanup, software installation, tool upgrade, staging, commit or push.

1. [03B V01–V12](../phases/PHASE_03B.md) still require separately authorized adversarial Windows evidence and formal owner closure of 03. No credit transfers from 04A. The prospective ThinkPad remains unassessed.
2. Reconcile [03A native evidence](PHASE_03_REPORT.md#native-consumer) with the final tested contract. Preserve full native identity, timestamp precision and coverage in any later adapter. Synthetic whole seconds, raw component equality and in-memory reference lifetimes do not establish native freshness, Windows collation or session authority. Reassess rules and rerun affected tests if 03B changes these assumptions.
3. Reserve production scale, actual serialized limits, native integration, sampling, full hashing and byte equality, real allocation evidence, persistent fingerprints and integrated cancellation for separately reviewed work. Require applicable tooling and dependency clearance and **explicit 04B authorization**. No sensitive feature or release is cleared.
