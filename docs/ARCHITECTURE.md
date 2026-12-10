# Clipora architecture

**Decision:** independent Rust engine, Tauri 2 desktop host, and React/strict TypeScript. Windows first, with native adapters for macOS and Linux later. ShareX is a functional reference only; no source or assets are reused.

## Why Rust instead of C#

The engine must outlive the UI and be portable across OS-specific backends. Rust gives the shared engine ownership and memory-safety checks, deterministic resource cleanup, and a narrow audited boundary for unavoidable unsafe platform code. It also lets us use React without making the UI responsible for native operations. Native overlays and drag surfaces can be evaluated without changing the engine or framework. This is a maintainability and platform decision, **not** proof that Rust or Tauri uses fewer resources than WPF. C# / WPF remains a useful Windows benchmark; a ShareX fork would inherit GPL obligations and unrelated features.

## Layout and boundaries

- `crates/clipora-core`: physical-pixel geometry and use-case contracts, no Tauri or OS API.
- `crates/clipora-platform`: native implementation, initially Windows; add macOS/Linux modules only when they have real backends.
- `src-tauri`: Tauri lifecycle and validated IPC; tray, hotkeys, capture session coordination; app-owned SQLite and images until a separate storage crate has a caller.
- `src/`: React feature views, typed IPC, Tailwind CSS, shadcn/ui components as source, Lucide icons and Zustand where UI state crosses components.
- Split capture, clipboard, storage and editor into separate crates only when their deployment, portability or test ownership requires it. No empty crates to mirror the target diagram.

| Common interface | Windows first | macOS / Linux plan |
| --- | --- | --- |
| Screen/window capture, monitor enumeration, region selection | Physical pixels, signed desktop coordinates, exclusive right/bottom; snapshot before creating the selector or showing preview; compositor/window-specific capture remains a separate primitive. | ScreenCaptureKit/CoreGraphics plus permissions; separate X11 and Wayland portal/PipeWire capability checks. |
| Clipboard, global hotkeys | Native clipboard and native registration; no foreground assumptions; collisions reported. Persistent general clipboard ingestion is Phase 2; opt-outs honored before persistence. | AppKit / X11 and compositor-specific Wayland clipboard and shortcut support. |
| Drag, tray, permissions and OS integration | Native file drag and system tray; no arbitrary shell access; normal user permissions only. | Native per platform or Tauri facility where its contract fits; report unavailable rather than returning fabricated success. |

## Resident flow and trust boundary

Rust owns capture, clipboard writes, thumbnails, SQLite and file lifetimes. Close/minimize the primary window without ending the resident loop; the tray can reopen it. Use short-lived selection/preview surfaces. Do not keep multiple idle WebViews, send full image buffers as Base64/JSON, or put long operations on the UI thread. Fetch approved images via an app-specific protocol by identifier, with no arbitrary path passed from JavaScript. The selector displays only the captured snapshot then maps the drag to physical pixels. Prefer a native window if measured latency, DPI or drag behavior justifies it.

Trusted local assets only; scope webview capabilities by label; exclusive app commands validate caller, IDs, bounds, state and dimensions. No frontend shell or filesystem plugin. Restrict CSP and distinguish live development origin from packaged output. No automatic network actions; use local files plus indexed SQLite metadata; retain the original. No forensic erase promises.

## Verification priorities

Avoid assuming mixed-DPI support from API selection alone: test a left-of-primary monitor, mixed scales, cross-monitor region, topology changes, protected/minimized windows, exclusion of Clipora windows, transparent pixels, hotkey collisions and file drop into real apps. Measure the entire process tree after cold start, UI open, resident-only and repeated temporary windows; report working-set double counting and WebView2 cache lifetime. Native path comparisons should use the same fixtures and conditions.

Official references: [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/), [capabilities](https://v2.tauri.app/security/capabilities/), [tray](https://v2.tauri.app/learn/system-tray/), [global shortcuts](https://v2.tauri.app/plugin/global-shortcut/), [Vite](https://vite.dev/guide/), [shadcn/ui for Vite](https://ui.shadcn.com/docs/installation/vite). Pin resolved versions via lockfiles; compatibility and licensing are checked on the actual publish graph.

### Resident tray, autostart and consent (Tenderero experience)

Clipora stays resident after the main window is closed; only "Salir completamente" ends the process. The tray menu (Spanish): "Abrir Clipora", "Realizar captura", "Mostrar capturas recientes", "Abrir portapapeles", "Pausar monitorización"/"Reanudar monitorización", "Configuración", "Iniciar con el sistema", "Salir completamente". Closing the window only hides it.

Autostart is optional and opt-in: it writes the current exe path under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Clipora` (quoted when the path has spaces) via `reg.exe`, and removes the value when disabled. It is never enabled without informed consent.

Clipboard monitoring requires informed consent at first run (`monitor_consent` persisted in `settings.json`, default `None`). Monitoring starts only when `monitor_consent == Some(true)` and `monitor_paused == false`, and stops immediately when consent is revoked or monitoring is paused. The monitor never writes to the clipboard. Source application attribution and "is this a screenshot" are best-effort and documented as unreliable; Windows opt-out markers (`ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory`, `CanUploadToCloudClipboard`) are honored before persistence. All content stays on the device.
