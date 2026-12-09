# Clipora roadmap

**Current focus: functional Windows proof of concept.** No functional macOS/Linux adapters yet. Preserve the original audit as evidence; the stack decision is settled, implementation choices remain evidence-driven.

| Phase | Deliverable | Exit evidence |
| --- | --- | --- |
| 1 — Windows capture engine | Resident tray, shortcut, region, clipboard copy, local save, floating preview and native drag, basic React history. Expand to window and full-screen modes after PoC. | Runnable build, offline use, screenshot fidelity on representative layouts, real external drag/copy, history persists and hotkeys work with main UI closed. |
| 2 — Intelligent clipboard | Opt-in persistent text, images and code; search, favorites, exclusion, pause, retention and safe deletion. | No automatic external transmission; honors Windows opt-out markers and documents imperfect source/sensitive-data detection. |
| 3 — Editor | Crop, arrows, text, shapes, highlight, numbering, pixelation and blur. | Original bytes unchanged, reversible edits, accurate export; blur is not secure redaction. |
| 4 — Productivity | Local OCR, text extraction, quick actions, decorative backgrounds, shadows, Markdown. | Offline without keys; portable references, explicit actions. |
| 5 — Windows launch | Installer/portable, docs, CI, tests, dependency and license audit, optimization. | Verified release artifacts, checksums, real screenshots, and separate publication authorization. |
| 6 — macOS | Native capture/clipboard/shortcut/drag with real permission handling, distribution and signing. | Supported OS matrix, permission denial UX, notarized/signing rehearsal. |
| 7 — Linux | Separate X11 and Wayland adapters and capability discovery; compositor-dependent restrictions documented. | Verified portal, clipboard and hotkey coverage by environment; unsupported states visible. |

## Windows proof of concept

1. Establish release build, one tray host, shortcut collision behavior and UI dispose/reopen.
2. Snapshot the desktop and select in physical-pixel coordinates. Exercise negative origins, mixed scaling, monitor boundaries and Clipora window exclusion.
3. Save a local PNG, copy and show a preview. Exercise copy/save independently where supported, test alpha and target apps, validate no capture on Esc.
4. Drag an image file to an external Windows target, then reopen React history and verify the item survives a restart.
5. Measure CPU/working set of the full process tree with UI visible and closed and after repeated capture cycles. Use [the baseline protocol](AUDIT.md#benchmark-plan-not-run); report gaps rather than extrapolating.

Recording, scrolling, plugins and AI are later capability-specific work, not PoC dependencies.
