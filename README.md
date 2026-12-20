# PIXEL ERA — AI File Manager

PIXEL ERA is a Windows-first desktop application for scanning files, understanding storage use, finding duplicates and safely reviewing cleanup opportunities. AI Bit's rule is simple: **“I only suggest. You decide what happens to each file.”**

**Project status · 2026-12-20:** [Phase 01 audit complete](docs/phase-reports/PHASE_01_REPORT.md). [Phase 02 closed · C6 owner approval](docs/phase-reports/PHASE_02_REPORT_R2.md#10-phase-02-closure). The owner approved [PE-02/r3 · R1–R7](docs/phase-reports/PHASE_02_REPORT_R3.md) for one change to sequencing. A1–A6 remain in force. Synthetic measurements describe the lab only.

**03A accepted · Phase 03 open.** The [native scanner and private SQLite index](docs/phase-reports/PHASE_03_REPORT.md) passed 12 ordinary synthetic test groups. All [03B Class V cases](docs/phases/PHASE_03B.md) remain mandatory and unexecuted.

**04A accepted · Phase 04 open.** The owner accepted the [isolated analysis library](analysis-core/src/lib.rs) and [16/16 synthetic results](docs/phase-reports/PHASE_04A_REPORT.md#owner-acceptance) subject to all documented limitations. P04A-EX-01 expired on completion. [04B integration](docs/phases/PHASE_04B.md) remains blocked. The 4,096-entry limit applies only to the isolated 04A analysis run. [Production-scale evaluation](docs/phases/PHASE_04B.md#production-integration-requirements) remains outstanding. Sensitive operations remain disabled and P-SPACE-01 remains open before release.

## Local-first operation

Scanning, browsing, classification, duplicate comparison, cleanup review and recovery must work offline in **Local Analysis Mode**, without a model, API key or internet connection. PIXEL ERA requires no account, login, registration, authentication server, proprietary backend or cloud database.

1. Scan the selected scope → extract metadata → analyze locally in Rust → apply classification and risk rules → filter candidates.
2. Optionally ask AI Bit to explain a consented, minimized selection through the user's provider. Local rules still apply to every suggestion.
3. Validate eligibility in Rust → record Approve or Reject → preview every approved path → require explicit confirmation → revalidate and move eligible items to Recovery → record outcomes and recovery information.

Reading a file grants no authority to change it. Approval alone moves nothing. Permanent deletion is outside the current flow. Recovery depends on the actual storage mechanism and the continued availability of the item.

## Proposed stack

| Boundary | Preferred technology | Responsibility |
|---|---|---|
| Desktop shell | Tauri 2, Windows WebView2 | Host the bundled UI and expose narrowly scoped Rust commands. |
| Frontend | Svelte + TypeScript, custom CSS, Vite | Render the approved screens and interactions; load results on demand. |
| Local backend | Rust, Tokio, windows-rs | Coordinate bounded workers, Windows filesystem access, policy checks and recovery. |
| Data exchange | Serde, Reqwest | Typed IPC and provider payloads; only Rust makes provider requests. |
| Per-user storage | JSON, Windows Credential Manager, embedded SQLite | Separate preferences, secrets and queryable local state. |
| Verification | Cargo Test (`cargo test`), Vitest, compatible Tauri UI tests | Exercise domain logic, UI state and the Windows integration boundary. |
| Distribution | Tauri Bundler / NSIS | Produce a Windows installer with an explicit WebView2 prerequisite strategy. |

## Phase plan

| Phase | Handoff |
|---|---|
| [01 · Project Audit](docs/phases/PHASE_01.md) | Compatibility evidence, risks and unresolved decisions |
| [02 · Technical Architecture](docs/phases/PHASE_02.md) | Approved boundaries, contracts, data lifecycle and policies |
| [03 · Core Filesystem Engine](docs/phases/PHASE_03.md) | 03A native core and ordinary tests; 03B adversarial Windows validation |
| [04 · Analysis Engine](docs/phases/PHASE_04.md) | 04A metadata rules and candidate estimates; 04B native integration and verified duplicates |
| [05 · AI Integration](docs/phases/PHASE_05.md) | Optional provider adapters, Bring Your Own Key (BYOK) and privacy controls |
| [06 · Security and Operations](docs/phases/PHASE_06.md) | Validated moves, activity records and restore handling |
| [07 · GUI Integration](docs/phases/PHASE_07.md) | Approved shell and screens connected to Rust |
| [08 · Testing](docs/phases/PHASE_08.md) | Windows regression evidence and measured resource use |
| [09 · Packaging](docs/phases/PHASE_09.md) | Verified installer and release evidence |

The owner ratified the [versioned workspace snapshot](docs/phase-reports/PHASE_02_REPORT.md#1-owner-decisions-and-source-authority) in place of the missing `MASTER_PHASES.pdf`. Original conformity remains unknown; a later copy requires impact review.

## Design references

**Windows 7 Aero Light × Retro Pixel Art** describes the approved appearance, not the minimum supported Windows version. Use the [design](docs/design/DESIGN.md), [components](docs/design/COMPONENTS.md), [interactions](docs/design/INTERACTIONS.md), [screen map](docs/design/UI_ARCHITECTURE.md) and [HTML prototype](references/prototype/prototype.html) as the visual and interaction baseline. The prototype's records, timing and provider connection are simulated.
