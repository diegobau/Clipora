# Clipora roadmap

**Current focus: Tenderero-style resident productivity experience (Windows).** The Windows proof of concept (Phase 1) is complete and preserved on `feat/clipora-windows-poc`; this branch (`feat/clipora-tenderero`) adds clipboard monitoring, unified ingest, floating shelf, native drag and consent-gated settings. No functional macOS/Linux adapters yet. Preserve the original audit as evidence; implementation choices remain evidence-driven.

| Phase | Deliverable | Exit evidence |
| --- | --- | --- |
| 1 — Windows capture engine (complete) | Resident tray, shortcut, region, clipboard copy, local save, floating preview and native drag, basic React history. | Runnable build, offline use, screenshot fidelity, history persists and hotkeys work with main UI closed. Commits `79d8b5c`. |
| 2 — Tenderero resident experience (in progress) | Global clipboard monitor with event-driven AddClipboardFormatListener, unified 11-step ingest pipeline with hash deduplication, floating capture shelf (borderless, transparent, no taskbar/Alt+Tab, no focus steal, per-monitor DPI), native OLE drag with temp-file lifecycle, multi-capture shelf stack, informed-consent settings, Spanish tray menu and optional autostart. | Runnable build; monitor starts only with consent; live smoke: one clipboard image = exactly one history row, re-copy = no new row; drag creates a temp PNG and removes it after drop; shelf window does not activate and stays on the cursor's monitor. |
| 3 — Editor | Crop, arrows, text, shapes, highlight, numbering, pixelation and blur. | Original bytes unchanged, reversible edits, accurate export; blur is not secure redaction. |
| 4 — Productivity | Local OCR, text extraction, quick actions, decorative backgrounds, shadows, Markdown. | Offline without keys; portable references, explicit actions. |
| 5 — Windows launch | Installer/portable, docs, CI, tests, dependency and license audit, optimization. | Verified release artifacts, checksums, real screenshots, and separate publication authorization. |
| 6 — macOS | Native capture/clipboard/shortcut/drag with real permission handling, distribution and signing. | Supported OS matrix, permission denial UX, notarized/signing rehearsal. |
| 7 — Linux | Experimental X11-only shelf window from Settings and the diagnostic test-thumbnail action; no real capture, clipboard, global shortcuts, native drag or Wayland support. | Mint 22.3 X11 package and manual shelf smoke checks; compositor-dependent focus/stacking behavior remains to verify. Wayland and native capture capabilities remain unsupported. |

## Cross-platform compile diagnostics

A manually dispatched [portability diagnostics workflow](../.github/workflows/portability.yml) compiles on Ubuntu 22.04 and macOS 14 after building the frontend, using each runner's Tauri 2 native prerequisites and locked Rust checks. Workflow availability is not evidence that a build has passed; a successful compile is not a boot test or evidence of supported native features. macOS/Linux boot, permissions, capture, clipboard and other feature support remain unverified until tested on real machines with real backends. Windows CI remains unchanged in behavior.

## Windows proof of concept

1. Establish release build, one tray host, shortcut collision behavior and UI dispose/reopen.
2. Snapshot the desktop and select in physical-pixel coordinates. Exercise negative origins, mixed scaling, monitor boundaries and Clipora window exclusion.
3. Save a local PNG, copy and show a preview. Exercise copy/save independently where supported, test alpha and target apps, validate no capture on Esc.
4. Drag an image file to an external Windows target, then reopen React history and verify the item survives a restart.
5. Measure CPU/working set of the full process tree with UI visible and closed and after repeated capture cycles. Use [the baseline protocol](AUDIT.md#benchmark-plan-not-run); report gaps rather than extrapolating.

Recording, scrolling, plugins and AI are later capability-specific work, not PoC dependencies.
