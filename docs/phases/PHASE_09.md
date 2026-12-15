# Phase 09 - Packaging

Status: PENDING

## Source
MASTER_PHASES.pdf

## Objective

Package and verify the approved desktop application as a lightweight Windows installer using Tauri Bundler / NSIS.

## Inputs

[Phase 02 distribution decisions](PHASE_02.md), approved release build, [Phase 08 test report and measurement protocol](PHASE_08.md), target Windows matrix and WebView2 provisioning plan.

## Requirements

- Bundle the Rust application and Vite-built local frontend assets. Preserve approved branding. Include only validated runtime dependencies, licenses and production capabilities. Exclude development servers, credentials, user databases, logs, sample data and test tools.
- Support the approved install scope and standard-user operation. Detect WebView2 availability. Document prerequisite handling for connected installs and offline machines, including an offline runtime option when needed. No silent network dependency at application startup.
- Preserve per-user state across upgrades. Keep credentials in Windows Credential Manager and apply versioned configuration and SQLite migrations. Never purge quarantined files or unresolved recovery records as an upgrade, rollback or uninstall side effect.

## Implementation Notes

Use the approved toolchain and locked dependencies. Record target architecture, version, runtime mode and build settings. Apply the approved signing policy outside the repository, verify artifact identity and record checksums. Distinguish installer download size from installed size and runtime payload.

Measure the final standard NSIS installer against the provisional **5–20 MB** target excluding an offline WebView2 bundle. Record the actual total size of each distributed variant and its runtime contribution. Recheck startup and idle memory on the installed build using the Phase 08 method.

## Out of Scope

An account service, mandatory cloud installer, background indexing service, new update infrastructure or redesign of the application.

## Tests

- Use clean Windows VMs for install, first launch, upgrade, interrupted migration, uninstall and reinstall. Exercise the approved WebView2 present, missing and offline paths. Verify clear prerequisite errors and safe failure without data loss.
- Run a standard-user offline scan through confirmed move and restore on disposable fixtures. Check packaged UI fidelity, restricted IPC, credential isolation and recovery after upgrade. Verify unresolved items remain accessible after reinstall.
- Check the package contents, signature policy, checksums and measured sizes. Compare installed resource use with Phase 08 results.

## Deliverables

Verified Windows installer variants, build and verification records, measured sizes, prerequisite instructions and upgrade, uninstall and recovery notes.

## Exit Criteria

The packaged build passes the supported Windows and offline scenarios. Prerequisites and measured deviations are documented. No credentials or user data ship in the installer and no lifecycle operation silently destroys recovery data.

## Completion Checklist

- [ ] Verify artifacts and runtime provisioning on clean systems.
- [ ] Verify offline operation and data preservation across the installer lifecycle.
- [ ] Publish the measured package and installed-build results in the release report.
