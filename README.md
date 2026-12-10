# Clipora — Windows proof of concept

Clipora is an independent, offline screenshot utility built in Rust, Tauri 2 and React. ShareX was audited as a functional reference only; no code or resources were reused. Clipora is a provisional name. macOS and Linux are planned, not supported by this PoC.

## Build and run

On Windows 11 x64 install [Visual Studio Build Tools](https://v2.tauri.app/start/prerequisites/) with **Desktop development with C++** and a Windows SDK, [Rust stable](https://rustup.rs/) for `x86_64-pc-windows-msvc`, WebView2 Runtime, and Node.js 22.12+ or a newer supported release. Dependency downloads are needed for a new build; runtime does not require a network service or API key.

~~~powershell
npm ci
npm run tauri dev
~~~

Build an unbundled production executable with:

~~~powershell
npm run tauri build -- --no-bundle
.\src-tauri\target\release\clipora.exe
~~~

Use **Capture**, **Ctrl+Shift+4**, or the Clipora tray menu to start a region. Drag to select or use the selector's keyboard controls. A completed capture is saved locally and copy is attempted; the floating preview shows copy status and supports dragging a PNG file to a compatible Windows application. Close the main window to leave Clipora resident; reopen through **Open history** in the tray. Use **Quit Clipora** in the tray to exit. A hotkey already used by another program does not replace its binding; the tray and Capture button still work.

On Windows, Clipora uses Tauri's app-local data directory (normally `%LOCALAPPDATA%\app.clipora.desktop\captures`) for image files, thumbnails, and SQLite metadata. The current history view loads up to the 200 newest rows; this is not a retention limit or a clipboard-monitoring feature. The PoC does not ship an installer, updates, uploaders, or clipboard history ingestion.

## Test

~~~powershell
npm run typecheck
npm test
npm run build
cargo test --locked --manifest-path crates/clipora-core/Cargo.toml
cargo test --locked --manifest-path crates/clipora-platform/Cargo.toml
cargo test --locked --manifest-path src-tauri/Cargo.toml
~~~

See [architecture](docs/ARCHITECTURE.md), [benchmark procedure](docs/AUDIT.md#benchmark-plan-not-run), and [roadmap](docs/ROADMAP.md). The PoC uses a Windows desktop snapshot, a transient WebView selector and a transient preview. It does not claim correct HDR tone mapping or support for protected content, window capture, or every combination of displays and DPI. The native drop target must accept file drag-and-drop. Validation results and gaps belong in [the Windows verification record](docs/WINDOWS_POC.md).
