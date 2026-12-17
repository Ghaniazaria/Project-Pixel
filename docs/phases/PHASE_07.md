# Phase 07 - GUI Integration

Status: PENDING

## Source
MASTER_PHASES.pdf

## Objective

Connect the approved Windows 7 Aero Light × Retro Pixel Art interface to the local backend using Tauri 2, Svelte, TypeScript, Vite and custom CSS.

## Inputs

- [Design](../design/DESIGN.md), [components](../design/COMPONENTS.md), [interactions](../design/INTERACTIONS.md), [routes and shell](../design/UI_ARCHITECTURE.md) and [HTML prototype](../../references/prototype/prototype.html).
- [Phase 02 IPC contracts](PHASE_02.md) and the tested scanning, analysis, provider and [Recovery operations](PHASE_06.md) from Phases 03–06.

## Requirements

- Preserve the shell, routes `#0`–`#7`, navigation, control states, keyboard actions, focus, window behaviour, responsive layout, pixel assets and Bit's voice. Use the existing specifications for dimensions, tokens, animation and interactions.
- Map the sample data to typed view models. Keep navigation, selection and transient presentation state in Svelte. Rust owns persisted decisions, jobs, credentials and operations.

| Existing screens | Data and actions |
|---|---|
| `#0` Dashboard, `#1` File explorer, `#4` Storage analyzer | Summaries, stable paged search/filter/sort, selected properties, progress and Cancel |
| `#2` AI analysis, `#5` Duplicate finder | Local risk and explanations, optional validated suggestions, verified pairs and Keep selection |
| `#3` Cleanup center, `#7` Activity and recovery | Approve/Reject, dry run, confirmation with every path and Cancel focused, per-item results, History, Decisions, Recovery and Restore |
| `#6` AI provider settings | Provider capabilities, model, endpoint, write-only key entry, connection status and privacy choices |

## Implementation Notes

- Render the approved desktop, glass, taskbar and Start menu within the bundled WebView2 content. Test compositing, system scaling and crisp pixel rendering. If native chrome or blur differs, validate a CSS rendering of the same layers in the WebView against the reference.
- Load pages and details on demand behind the existing list. Keep selection by item ID. Discard outdated query replies and progress from other jobs; release event subscriptions on teardown. Use measured scan progress rather than the sample timer.
- Render filenames, paths, errors and suggestions as escaped text, never as HTML or executable attributes. Use typed commands only. Clear key input after submission and show only sanitized provider state. Preserve offline, empty, error and Retry behaviour.

## Out of Scope

Editing the reference prototype, introducing a component library, changing navigation or styling, and moving privileged logic into the WebView.

## Tests

Use Vitest with mocked IPC for stale pages, selection, sort, Cancel, provider failure and decision states. Use the approved Tauri test solution on Windows for keyboard and pointer flows, hide/restore, Back/Forward, dialogs, duplicate Keep, unsuccessful moves and Restore to Pending. Compare all eight screens at the documented breakpoint and representative DPI settings with the design references.

On `#5`, exercise both Keep choices with identical filenames in different folders. Assert by identity that only the unselected copy enters review, and neither is queued if one is in Recovery. Follow the interaction rule rather than the prototype's fixed sample path. Verify that opening `#2` and changing `#6` settings send no analysis data.

## Deliverables

Integrated screens and typed IPC bindings, interaction tests, visual comparison evidence and any unresolved rendering discrepancies for [Phase 08](PHASE_08.md).

## Exit Criteria

The approved flow works offline and with an optional provider. The full index and stored credentials never enter frontend state. Visual and interaction checks pass, including Cancel focus and explicit Move confirmation.

## Completion Checklist

- [ ] Compare the shell, Bit, controls and eight routes with the references.
- [ ] Verify paged data, scan responsiveness and safe handling of untrusted text.
- [ ] Exercise offline review, confirmation and recovery end to end.
