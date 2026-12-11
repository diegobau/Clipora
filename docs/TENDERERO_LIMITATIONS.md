# Clipora Tenderero — pending limitations (honest status)

This document records what is NOT yet verified or implemented in the Tenderero experience branch (`feat/clipora-tenderero`). It is intentionally honest so the team can plan the next stage.

## Implemented and smoke-verified

- **Clipboard monitor (S1):** event-driven (`AddClipboardFormatListener` + `WM_CLIPBOARDUPDATE`, no polling). Smoke test on Windows: one copied image = exactly one history row; re-copying the same image = no new row (dedupe); a different image = new row. Logs confirm ingestion decisions, shelf creation and non-activation. Consent-gated: monitor starts only after informed consent.
- **Unified ingest pipeline (S2):** hash-based dedupe, self-write suppression for own captures, SQLite migration backward-compatible, atomic file+thumbnail writes.
- **Floating capture shelf (S3/S4):** borderless, transparent, `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` (out of taskbar and Alt+Tab, no focus steal), per-monitor DPI placement, 240×160 max logical size, radius 12, soft shadow, 8 s auto-dismiss (paused on interaction/drag), hover quick actions, context menu, group/counter/expand/close-all/pin. Created on demand, destroyed when empty.
- **Native drag (S5):** `CF_HDROP` temporary PNG in `clipora-drag-pending/`, scheduled cleanup after 60 s, abandoned-file cleanup at startup (1 h max age).
- **Diagnostics (S3 tooling):** `get_diagnostics` command (version, commit, monitor running, consent, paused, last event, last error, logs, shelf counts) and `show_test_thumbnail` command; React diagnostics panel with "Show test thumbnail" button.
- **Settings/tray (S5/S7):** Spanish tray menu, consent/pause commands, optional autostart via `HKCU\...\Run\Clipora` (reg.exe).
- **Measurements (S10):** release build resident WorkingSet ≈ 26 MB, PrivateMemory ≈ 4.5 MB, ≈0.14 s CPU after 5 s idle.

## Not yet GUI-verified

- The floating shelf window has **not** been observed on a real desktop (no GUI automation available in this session). Verify: window does not appear in taskbar or Alt+Tab, does not steal focus, appears bottom-right on the cursor's monitor at the monitor's DPI, creates one thumbnail per valid clipboard image, and the 8 s timer dismisses items correctly.
- The informed-consent card and diagnostics panel pass unit tests but have **not** been seen in the running GUI.

## Manual shelf drag verification (T1, S0–S1)

Not verified: the shelf now requests a native drag after pointer movement, but it has not been tested on a Windows desktop or against an external target. A successful command call alone is not evidence of an external drop.

1. Run Clipora with an isolated `CLIPORA_DATA_DIR`, and use the diagnostics test-thumbnail action or capture a non-sensitive image. Keep the source application focused and confirm the shelf appears without stealing focus.
2. Open an empty File Explorer folder. Drag the shelf thumbnail into it, release, and confirm a PNG appears and opens with the expected pixels. Record Windows version, DPI, and result.
3. Repeat with a compatible external application that accepts dropped files. Confirm that application receives the image, and record its name and version.
4. Start another drag and cancel with Escape or drop outside an accepting target. Confirm cancellation feedback, that the thumbnail remains usable, and that its dismissal timer resumes. Also check dragging a pinned item and an unpinned item.
5. Wait over 60 seconds after a completed or cancelled drag and inspect the operating-system temporary drag directory for cleanup. Record any lingering files or errors; do not interpret a native callback as proof of the target receiving the image.

## Drag (S5) remaining

- The Tauri `drag` crate exposes `CF_HDROP` (file payload) only. A pure native image format (`CF_DIB` / `CF_DIBV5`) for image-native targets is **not** exposed by the crate and is a known gap. The `build_dib` / `build_hdrop` payload builders exist with unit tests but are not wired.
- Drag has **not** been verified against ChatGPT, Codex, Claude, Chrome, Edge, WhatsApp Desktop, Telegram, Outlook, Discord, File Explorer or VS Code. That real-app verification is the S5 exit criterion and requires manual user testing.

## Consent and settings (S8) remaining

- The full settings section (thumbnail position, retention, storage limit, excluded apps, animations, target monitor) is **not** implemented yet — only the consent/pause subset.

## Measurements (S10) remaining

- CPU over 60 s idle, memory with the main window closed vs. open, memory with one and multiple thumbnails visible, detection-to-appearance latency, and memory release after closing thumbnails were **not** measured. The single release measurement above is a baseline only.

## Platform

- Windows only. macOS (`NSPasteboard`, screenshot folder) and Linux (X11 vs Wayland, portals) are documented in the roadmap but have **no implementation**. No fabricated compatibility.

## Delivery

- No remote publishing has been done or authorized. Commit, push, PR and release remain separate human decisions.
