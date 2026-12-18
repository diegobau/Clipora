<p align="center"><img src="docs/media/banner.png" alt="Clipora" width="900"></p>
<p align="center">
  <a href="https://github.com/diegobau/Clipora/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/diegobau/Clipora/ci.yml?label=Windows%20CI" alt="Windows CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT license"></a>
  <a href="https://github.com/diegobau/Clipora/releases"><img src="https://img.shields.io/github/v/release/diegobau/Clipora?include_prereleases&label=release" alt="Latest release or prerelease"></a>
  <a href="https://github.com/diegobau/Clipora/stargazers"><img src="https://img.shields.io/github/stars/diegobau/Clipora" alt="GitHub stars"></a>
  <img src="https://img.shields.io/badge/platform-Windows-blue" alt="Windows">
  <img src="https://img.shields.io/badge/Rust-orange?logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/Tauri-2-blue?logo=tauri" alt="Tauri 2">
  <img src="https://img.shields.io/badge/React-blue?logo=react" alt="React">
  <img src="https://img.shields.io/badge/TypeScript-blue?logo=typescript" alt="TypeScript">
</p>
<p align="center"><strong>Capture. Hang. Drag. Create.</strong><br>Your clipboard, brought to life.</p>
<p align="center">Clipora turns screenshots and clipboard images into a floating, local image shelf.<br>Capture, revisit and drag images into your workflow—without an account or cloud service.</p>
<p align="center"><a href="https://github.com/diegobau/Clipora/releases">Download</a> · <a href="#features">Features</a> · <a href="#installation">Install</a> · <a href="docs/ARCHITECTURE.md">Docs</a></p>
<p align="center"><strong>English</strong> · <a href="README.es.md">Español</a></p>

> **Windows alpha `0.1.0-alpha.1`** · Free and open source (MIT) · Built by Digital Tres. macOS and Linux are planned, not available. This is not a stable 1.0 release.

## Why Clipora

- **Clothesline:** keep images visible on a floating rope and browse history across the screen.
- **Native drag-out:** drag an image as a file into applications that accept it—not a simulated HTML drop.
- **Local-first:** images and history stay on your device; clipboard monitoring requires consent.

## Clothesline

<p align="center"><img src="docs/media/clothesline-full.png" alt="Full-width clothesline history" width="900"></p>
<p align="center"><img src="docs/media/clothesline-mode.png" alt="Compact clothesline shelf" width="520"></p>
<p align="center"><img src="docs/media/clipboard-workflow.gif" alt="Clothesline arrivals in the demo" width="800"></p>

Drag the rope or use the wheel to browse the full-width history; full animation adds inertia, gravity-like arrivals and sag based on image dimensions. Double-click an image to open the viewer. Choose full, reduced or no animation in Settings. Native drag-and-drop media (`drag-and-drop.gif`) is pending.

## Three visual modes

| Classic | List | Clothesline |
| --- | --- | --- |
| <img src="docs/media/classic-mode.png" alt="Classic mode" width="280"> | <img src="docs/media/list-mode.png" alt="List mode" width="280"> | <img src="docs/media/clothesline-mode.png" alt="Clothesline mode" width="280"> |
| Compact cards | Dense vertical list | Photos on a rope, with a full-width history view |

## Themes, settings and viewer

| Dark | Light |
| --- | --- |
| <img src="docs/media/dark-theme.png" alt="Dark theme" width="420"> | <img src="docs/media/light-theme.png" alt="Light theme" width="420"> |

| Settings | Viewer |
| --- | --- |
| <img src="docs/media/settings.png" alt="Settings" width="420"> | <img src="docs/media/viewer.png" alt="Image viewer" width="420"> |

These images show the real React UI with fictional data and a mocked runtime; they are not native-window recordings. The banner is artwork. See [media provenance](docs/media/README.md).

## Features

- Capture a screen region; optionally copy Clipora captures automatically.
- Monitor clipboard **images** with consent and keep local image history.
- Choose Classic, List or Clothesline; browse full-width history by dragging the rope or scrolling.
- Copy, save, pin, close, delete with confirmation, and drag images to compatible applications.
- View images with zoom and navigation; open them in the main window.
- Use a system tray, optional autostart, and system, dark or light themes.

## Installation

### Windows: portable alpha

When published, download the portable ZIP and `SHA256SUMS.txt` from [Releases](https://github.com/diegobau/Clipora/releases). The alpha executable is unsigned; Windows SmartScreen may warn you. After verifying the download and deciding to trust it, choose **More info → Run anyway**. Compare the ZIP hash with the published checksum in PowerShell:

```powershell
Get-FileHash .\clipora-windows.zip -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

The hash must match. A checksum alone does not authenticate its publisher if both files are replaced. Extract the ZIP and run `clipora.exe`. The release workflow creates build artifacts; a published release is not guaranteed. No installer is currently configured.

### Build from source

On Windows, install Node.js 22.12 or compatible later, stable Rust for `x86_64-pc-windows-msvc`, Visual Studio Build Tools with C++ desktop development and Windows SDK, and WebView2 Runtime. See [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```powershell
npm ci
npm run tauri dev
```

For a production executable without an installer:

```powershell
npx tauri build --no-bundle
.\src-tauri\target\release\clipora.exe
```

Enable autostart only from a production executable, not a debug build: Windows registers the current executable path. Building downloads dependencies.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+Shift+4 | Start region capture (subject to hotkey availability). |
| Ctrl+Shift+5 | Toggle full-width clothesline; configurable or disableable in Settings → System. |
| Esc | Close the image viewer. |
| Left / Right arrow | Navigate images in the viewer. |
| Win+Shift+S | Windows Snipping Tool continues to work; Clipora does not intercept it. |

## Configuration

Settings expose shelf style and position, full-width position and vertical offset, history days, visible count, duration or indefinite persistence, opacity and animation level. You can choose a theme, grant or pause clipboard monitoring, toggle copy on capture and autostart, and change or disable the clothesline shortcut. The shelf is excluded from screen captures by default; enable “Permitir que Clipora aparezca en capturas y grabaciones de pantalla” to let the Clipora shelf appear in captures and recordings. History filtering does not delete files. The shelf history view orders and filters captures by creation time (`created_at`) and is capped at 500. A re-copied old image is deduplicated and keeps its original creation time.

## Privacy

Clipora has no network features: no telemetry, accounts or uploads. The app's content security policy only allows local IPC; this is based on the source and direct dependencies—see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Monitoring starts only with consent and can be paused or revoked. Windows clipboard exclusion markers are honored on a best-effort basis; they are not a guarantee against exposure. The optional shelf visibility setting only changes capture exclusion for Clipora’s shelf window; Windows and capture tools may impose limitations, and this is not a privacy guarantee. Images, thumbnails, settings and SQLite metadata are stored locally, normally under `%LOCALAPPDATA%\app.clipora.desktop`, and may contain sensitive information. File deletion failures are not currently surfaced; deletion is not forensic erasure. Tool and dependency downloads require network access.

## Architecture

```mermaid
flowchart TB
  UI[React + TypeScript frontend] -->|validated IPC| Host[src-tauri: lifecycle, storage, tray]
  Host --> Core[crates/clipora-core: geometry and contracts]
  Host --> Platform[crates/clipora-platform: Windows native integration]
  Platform --> Core
```

See [architecture](docs/ARCHITECTURE.md), [Windows verification](docs/WINDOWS_POC.md), [licensing](docs/LICENSING.md), and the [changelog](CHANGELOG.md).

## Tech stack

Rust · Tauri 2 · React · TypeScript · SQLite · Windows native APIs

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for setup, tests and contribution guidelines. Good first issue ideas: improve documentation, add deterministic UI tests, or help with accessibility. Use fictional data in contributions.

## Roadmap

- Windows installer and further native validation.
- Linux X11 first, then investigate Wayland portals and compositor limits.
- macOS backend and platform permissions.
- Internationalization (i18n).
- Possible editor ideas: resize, crop and background removal.

These are plans or ideas, not available features or dated commitments.

## Known limitations

- The application UI is currently **Spanish only**; i18n is planned.
- Binaries are unsigned; Windows may show SmartScreen warnings.
- Classic card text may be clipped. Capture exclusion is best-effort, not guaranteed; the shelf can be made visible in captures in Settings.
- With Win+Shift+S, in our testing the Windows Snipping Tool notification can appear before the shelf; timing depends on your system.
- Clipboard ingestion supports images, not text. The drag destination must accept files.
- Mixed-DPI, multi-monitor and real-app interactions need further verification; protected content and HDR conversion are not guaranteed.
- README UI media uses fictional data and a mocked runtime, not native-window recordings; native drag footage is pending.

## Credits

Built by Digital Tres. [ShareX](https://getsharex.com/) served only as a behavioral reference; the project policy is that no ShareX code or assets are copied (see [docs/LICENSING.md](docs/LICENSING.md)).

## License

[MIT](LICENSE).

If Clipora helps your workflow, consider starring the repository.
