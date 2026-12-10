# Clipora Tenderero — pending limitations (honest status)

This document records what is NOT yet verified or implemented in the Tenderero experience branch (`feat/clipora-tenderero`). It is intentionally honest so the team can plan the next stage.

## Not GUI-verified

- The floating capture shelf window (T2b) compiles and its React view passes `typecheck` + `vitest`, but the borderless/transparent/no-focus shelf has **not** been observed on a real desktop. Verify: window does not appear in taskbar or Alt+Tab, does not steal focus, appears bottom-right on the cursor's monitor at the monitor's DPI, and creates one thumbnail per valid clipboard image.
- The informed-consent card (MonitorPanel) passes unit tests but has **not** been seen in the running GUI.

## Drag (S5)

- The Tauri `drag` crate exposes `CF_HDROP` (file payload) only. Clipora drags a temporary PNG file to the OS temp directory and deletes it after drop. A pure native image format (`CF_DIB` / `CF_DIBV5`) for image-native targets is **not** exposed by the crate and is a known gap. The `build_dib` / `build_hdrop` payload builders exist in `crates/clipora-platform/src/drag.rs` with unit tests, but `start_native_drag` with COM `IDataObject` is not wired.
- Drag has **not** been verified against ChatGPT, Codex, Claude, Chrome, Edge, WhatsApp Desktop, Telegram, Outlook, Discord, File Explorer or VS Code. That real-app verification is the S5 exit criterion.
- Temp-file cleanup runs on drop/cancel/start-error, but deletion errors are ignored (best effort).

## Clipboard monitor (S1)

- The monitor is event-driven (`AddClipboardFormatListener` + `WM_CLIPBOARDUPDATE`, no polling) and verified with a real Windows clipboard smoke test: one copied image = exactly one history row, re-copying the same image = no new row, a different image = new row. Source-app attribution and "is this a screenshot" are best-effort and documented as unreliable.
- Privacy opt-out markers (`ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory`, `CanUploadToCloudClipboard`) are read and honored before persistence.

## Consent and settings (S8)

- Consent is persisted in `settings.json` (`monitor_consent`, `monitor_paused`) and the monitor starts only with informed consent. The full settings section (position, retention, storage limit, excluded apps, animations, target monitor) is **not** implemented yet — only the consent/pause subset.
- PowerShell 5.1 `Set-Content -Encoding UTF8` writes a BOM that `serde_json` rejects; the smoke test wrote settings without BOM. This is a test-harness artifact, not an app bug.

## Measurements (S10)

- Measured on a **debug (unoptimized) build**: resident process WorkingSet ≈ 32 MB, PrivateMemory ≈ 5 MB, ≈0.11 s CPU after 5 s idle. A release build is expected to use less; measure release before making performance claims.
- WebView2 is created on demand for the shelf and destroyed when empty, so no multiple idle WebViews. This has not been measured on a real multi-monitor DPI setup.

## Platform

- Windows only. macOS (`NSPasteboard`, screenshot folder) and Linux (X11 vs Wayland, portals) are documented in the roadmap but have **no implementation**. No fabricated compatibility.

## Delivery

- No remote publishing has been done or authorized. Commit, push, PR and release remain separate human decisions.
