# Phase 06 - Security and Operations

Status: PENDING

## Source
MASTER_PHASES.pdf

## Objective

Enforce user-controlled cleanup in Rust. Move only validated, explicitly confirmed items to Recovery and account for every outcome.

## Inputs

[Phase 02 operation policies](PHASE_02.md), [local and duplicate evidence](PHASE_04.md), [Phase 05 advisory results](PHASE_05.md) when enabled, and the [approved safety rules](../design/INTERACTIONS.md).

## Requirements

- Apply the same deterministic checks to local, AI-assisted and manually selected items. Scan access, risk labels, AI confidence and UI state never grant permission to remove a file.
- Protect system locations, Windows-managed files, application state and Recovery storage. Prefer supported OS cleanup or uninstall mechanisms for managed items; exclude them from direct removal. Do not elevate, change ACLs or take ownership.
- Support recoverable moves only. No automatic purge or permanent-delete fallback. Any future permanent deletion would require a separate user-initiated action and confirmation outside this plan.

## Implementation Notes

### Decision and dry run

1. Record **Approve** or **Reject** against the current finding. Neither touches the source. Validate eligibility again when building a dry-run plan from approved IDs; never accept an arbitrary path from the WebView or provider.
2. Resolve the exact targets and return their paths, risks, sizes, intended recovery method and exclusions. Reject unverifiable directories. A folder selection never authorizes implicit recursion: every affected entry must be validated, approved and explicitly listed, or the folder move is blocked.
3. Use the existing confirmation dialog listing every planned path, with **Cancel** focused. Cancel invalidates the plan and leaves files and recorded decisions untouched. Only explicit **Move** can redeem the single-use plan. Changes to the selection or plan require a fresh preview and confirmation.

### Execution and recovery

- Immediately before each move, recheck scope, protection, risk, effective removal and destination permissions, volume, identity, type and freshness. Validate root, ancestors and final target using Windows handles and resolved paths. Reject ambiguous aliases, junctions, symbolic links, unexpected reparse points and changed targets. If the operation cannot be bound safely to the checked object, skip it.
- Serialize conflicting actions. For duplicates, recheck that the distinct **Keep** copy is present, unchanged and equal and that neither copy is already in Recovery. Never queue or move the survivor. Block stale, locked or denied items rather than forcing access.
- Use Windows Recycle Bin integration only where the validated API and volume guarantee a recoverable move without silent permanent fallback and provide a reliable restore reference. Where appropriate, use a validated, access-restricted same-volume quarantine with a non-overwriting move. If neither is safe, refuse the move. Do not count a move as space already reclaimed.
- Persist intent in the protected SQLite recovery journal before mutation. Record operation and item IDs, original location, identity, method, recovery reference, timestamps and per-item result. Mark **Moved** only after a verified move. Keep routine activity logs minimal and redacted.
- Report successes, skips, failures and uncertain outcomes separately. If journaling fails, stop further moves. After interruption, compare outstanding intents with the original and recovery locations. Block retries for unresolved items rather than replaying a batch.
- On explicit **Restore**, verify the recovery item, original destination, parent chain, permissions and absence of conflicts. Never overwrite or follow redirected paths. Return to **Pending** only after successful restore. Retain unresolved records for reconciliation; an emptied bin, offline volume or missing item can prevent recovery.

## Out of Scope

Permanent deletion, recursive directory deletion, automatic system cleanup, command execution from AI output and guarantees that all items can be recovered.

## Tests

Use `cargo test` with a fake operation layer and disposable Windows fixtures. Prove zero mutation on approval alone, Cancel, rejected plans, replay, link substitution, target replacement, missing Keep copy and failed journal writes before execution. Test unsupported bins, partial batches, interruption between move and journal update, restore collision, successful restore and unavailable recovery items.

With networking blocked and no provider configured, take a local finding through approval, preview, confirmed move and restore on a supported fixture. Verify the journal and return to Pending without a provider call.

## Deliverables

Policy checks, dry-run and execution contracts, validated Recovery mechanisms, activity and recovery journal, restore handling and failure fixtures for [GUI integration](PHASE_07.md).

## Exit Criteria

Every mutation maps to a current user-confirmed plan or explicit validated restore. Unsupported targets fail safely. Actual outcomes survive restart without automatic retry, lost recovery references or false success messages.

## Completion Checklist

- [ ] Demonstrate the decision, preview and confirmation boundaries.
- [ ] Verify Windows identity, permission, duplicate and recovery checks.
- [ ] Reconcile partial failures and test restore to Pending.
