# UI architecture
## Shell
Desktop wallpaper > application window (title bar, address row, toolbar, navigation pane + content, status bar) + taskbar with Start menu. Dialogs, context menu and balloon float above.
## Screens
| Route | Screen | Purpose |
|---|---|---|
| #0 | Dashboard | drives, opportunities, activity, AI status, quick actions |
| #1 | File explorer | browse, search, sort, filter, properties |
| #2 | AI analysis | classification, explanation, confidence, suggestion |
| #3 | Cleanup center | approve or reject, then confirm |
| #4 | Storage analyzer | blocks, file types, folders, largest files |
| #5 | Duplicate finder | compare copies, choose which to keep |
| #6 | AI provider settings | provider, model, endpoint, key, privacy |
| #7 | Activity and recovery | History, Decisions, Recovery tabs |
## Navigation
Navigation pane (screens and folders), breadcrumb, Back and Forward, Start menu, dashboard links.
## Main flow
Scan > Analysis or Duplicate finder > Cleanup > Approve > Confirm > Recovery > Restore.
## Data (sample, in memory)
File: name, folder, size, modified, type, risk, confidence, explanation, decision (Pending, Approved, Rejected, Moved). Reloading resets it.
## Engineering proposal
Tauri 2 (WebView2) with Svelte, TypeScript, custom CSS and Vite, keeping these tokens and routes. In the desktop build, [typed Rust commands](../phases/PHASE_02.md) supply paged results and progress in place of the in-memory sample. See [GUI integration](../phases/PHASE_07.md).
