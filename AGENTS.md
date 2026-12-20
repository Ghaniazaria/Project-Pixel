# PIXEL ERA — PROJECT RULES

## Project Identity
PIXEL ERA is an AI-powered Windows desktop file management application.

## Core Philosophy
The AI analyzes and recommends.
The local application validates.
The user decides.

## Design Direction
- Windows 7 Aero Light.
- Retro Pixel Art accents.
- Classic Windows Explorer interaction patterns.
- Segoe UI typography.
- Authentic Windows 7-inspired color palette.
- No Windows 8 Metro or Windows 11 Fluent redesign.

## Development Rules
- Read existing documentation before making changes.
- Never make assumptions about existing architecture.
- Never overwrite existing functionality without reviewing it.
- Keep modules independent and maintainable.
- Avoid unnecessary dependencies.
- Prefer small, verifiable implementation steps.
- Explain important architectural decisions.

## Security Rules
- Never allow AI to directly execute filesystem operations.
- All file operations must pass local validation.
- Never permanently delete files automatically.
- Require explicit user approval for destructive operations.
- Protect Windows system directories.
- Never expose API keys.
- Do not upload file contents without explicit permission.

## AI Workflow
- Analyze before implementing.
- Plan before making major changes.
- Implement one feature at a time.
- Run relevant tests after changes.
- Report completed and incomplete work honestly.
- Never fabricate test results.

## Documentation
Keep DESIGN.md, architecture documentation, and implementation notes updated.

## Git
- Never overwrite uncommitted user changes.
- Make logical commits after completed milestones.
- Keep secrets and local credentials out of version control.

## Preferred Technology Stack

- Desktop Framework: Tauri 2.
- Frontend: Svelte + TypeScript.
- Styling: Custom CSS.
- Build Tool: Vite.
- Backend: Rust.
- Async Runtime: Tokio.
- Windows Integration: windows-rs.
- AI Integration: Reqwest + Serde.
- Local Database: SQLite.
- Configuration: JSON.
- Credential Storage: Windows Credential Manager.
- Distribution: Tauri Bundler / NSIS.

The preferred stack must be validated during Phase 01 and formally approved during Phase 02.

## Architecture Principles

- Windows-first, local-first, and privacy-first.
- No mandatory accounts, authentication servers, or cloud databases.
- Core functionality must work without external AI.
- AI Bit must support provider-independent BYOK integration.
- Never expose credentials to the frontend unnecessarily.
- Preserve the approved UI/UX and reference prototype.
- Do not introduce unnecessary frameworks or dependencies.

## Phase Execution Rules

- Read the relevant phase document before implementation.
- Execute only the explicitly authorized phase.
- Satisfy all exit criteria before marking a phase complete.
- Document verified results, limitations, and unresolved risks.
- Never fabricate benchmarks or test results.
- Stop at the end of each phase and wait for explicit user approval.
- Never automatically proceed to the next phase.

### Approved sequencing exception · PE-02/r3

On 2026-12-20 the owner approved [R1–R7](docs/phase-reports/PHASE_02_REPORT_R3.md).
Only isolated, synthetic [04A](docs/phases/PHASE_04A.md) work may overlap open
[03B](docs/phases/PHASE_03B.md). No filesystem integration, real data,
executable recommendations or sensitive capabilities. Observe the dated
tooling gate and stop at the 04A report. All V01–V12 evidence, owner closure
of 03, acceptance of 04A, contract and security review and separate owner
authorization are required before [04B](docs/phases/PHASE_04B.md).
This exception creates no other parallel or automatic phase transitions.
