# ShareX technical audit

**Verdict:** Use ShareX as a behavioral reference, not as the foundation of the MVP. The inspected revision already uses Avalonia; the reason not to fork is scope, release coupling, and copyleft obligations, not an outdated general-purpose UI toolkit.

**Decision after review:** Clipora will use Rust, Tauri 2 and React for a Windows-first, cross-platform product. ShareX remains a functional reference only. [Architecture rationale](ARCHITECTURE.md) supersedes the initial stack proposal; it does not change the findings below or imply lower resource use than WPF.

## Scope and reproducibility

The public upstream was shallow-cloned into temporary storage. The checkout was verified with `git rev-parse HEAD`: [9a806cad31da045b8d474f406a2ddc20280a86df][source] (commit subject: “Update FFmpeg to 9.1”). Findings apply to that snapshot, not necessarily the installed stable release. To reproduce against a clone containing the revision, use `git show 9a806cad31da045b8d474f406a2ddc20280a86df:<relative-path>`. Paths and line numbers below refer to that commit.

This is static evidence. Upstream CI declares .NET 11 and Windows build/publish steps in `.github/workflows/pr.yml:43–60` and `.github/workflows/build.yml:56–113`. No build, installer, runtime test, network trace or native benchmark was executed. No claims of runtime correctness or resource use follow from source inspection.

## Findings

| Area | Evidence in the snapshot | Implication |
| --- | --- | --- |
| Architecture | `ShareX/ShareX.csproj`: Windows WinExe targeting `net11.0-windows10.0.22621.0`; own projects for capture, recording, editor, helpers, history, uploaders, native messaging and tools. Avalonia UI, ReadyToRun publishing. `ShareX.ImageEditor.sln` also exists. | Module separation is useful; the application still composes substantially more than the proposed product. Project boundaries alone do not make modules portable. |
| Dependencies | `Directory.Packages.props` and project references: Avalonia 12.2.0, SkiaSharp 3.119.4, Vortice 3.8.3, Microsoft.Data.Sqlite 11.0.0, Newtonsoft.Json 13.0.4, ZXing.Net 0.16.11, ONNX Runtime DirectML 1.24.4. | Different feature slices pay for different packages. Versions are snapshot data, not upstream latest or dependencies proposed for this project. The publish graph and assets must be checked separately. |
| Still capture | `ShareX.ScreenCaptureLib/Screenshot.cs:43–158`: rectangle and full virtual-screen bounds, foreground window, optional client-area bounds, GDI screen capture, separate transparent-window implementation in `Screenshot_Transparent.cs`. The ordinary window path captures a screen rectangle; it is not equivalent to compositor-isolated window capture. | Test covered/minimized windows, shadows and protected content separately. Do not reproduce the optional taskbar visibility mutation just to capture a window. |
| HDR | `ShareX.ScreenCaptureLib/HDRScreenCapture.cs:142,342–345,583–611`: DXGI `DuplicateOutput1`, HDR format handling and tone mapping. | Matching SDR and HDR correctly needs its own fixture and display matrix. Do not assume an SDR bitmap path preserves HDR color. |
| Multi-monitor and DPI | `ShareX.ScreenCaptureLib/Presentation/RegionCapture/RegionCaptureFixedScale.cs:37–88` documents anchoring an overlay and suppressing `WM_DPICHANGED` for that overlay; `RegionCaptureWindow.axaml.cs` and `RegionSelectionOverlay.cs` live next to it. | This is explicit handling of mixed scaling, not evidence that all configurations work. Use signed physical pixels in the capture model; convert to DIPs only at a UI boundary. Test negative origins and cross-monitor selection. |
| Scrolling capture | `ShareX.ScreenCaptureLib/ScrollingCaptureService.cs`, `ScrollingCaptureManager.cs` and the scrolling-capture UI. | Independent feature, not a guaranteed universal capture mode. Fixed headers, motion and virtualization need separate acceptance criteria. |
| Clipboard | `ShareX.HelpersLib/Helpers/WindowsClipboard.cs:76`, `ClipboardHelpers.cs`, `ClipboardHelpersEx.cs`, `AvaloniaClipboard.cs`; `ShareX/ApplicationConfig.cs` exposes alternative PNG and 32-bit DIB behavior to preserve alpha. | Format negotiation is worth keeping as a requirement. No persistent, passive, general clipboard manager equivalent to the proposed feature was established from these paths. |
| History | `ShareX/SettingManager.cs:275,297` chooses `HistoryManagerSQLite`; `ShareX.HistoryLib/Managers/` contains SQLite, JSON, XML and mock managers. `ShareX/TaskManager.cs` also distinguishes recent tasks from persisted history. | Capture/task history is not an audit finding of general clipboard history. Do not inherit migration formats for a new data store. |
| Editor | `ShareX.ImageEditor/` has an Avalonia editor, effect implementations and an `Integration/IClipboardService.cs` boundary; `ShareX.PhotoEditor/` and `ShareX.PixelEditor/` are distinct projects. `ShareX/TaskHelpers.cs:1521–1527,1616–1626` wires editor actions to upload and capture callbacks. | Learn from edit/copy boundaries. Do not import the editor stack or conflate annotation, photo editing and pixel editing. UI availability does not prove secure redaction or non-destructive persistence. |
| Recording | `ShareX.ScreenRecordingLib/ScreenRecorder.cs:36`, `Video/GraphicsCapture.cs:78–134`, `Audio/WasapiCapture.cs` and project references show a native WGC/D3D11/Media Foundation/WASAPI route. Separately, `ShareX.ScreenCaptureLib/ScreenRecording/` owns FFmpeg options and recorder code; `ShareX.HelpersLib/Media/FFmpegGitHubDownloader.cs:34–54` can download/extract an executable. | Two implementation surfaces exist. A notice or downloader is not proof of what every installer ships, nor is the native recorder proof FFmpeg is absent. Inspect actual artifacts before reuse. |
| Tray, hotkeys and Windows | `ShareX/Program.cs`, `ShareX/Forms/MainForm.cs`, `ShareX/HotkeyManager.cs:100–177`; `ShareX.NativeMessagingHost/`, `ShareX.Setup/InnoSetup/ShareX-setup.iss`. | Follow register/unregister and report collisions. Native browser messaging, installer integrations and broad context actions are not MVP requirements. |
| Defaults and privacy | `ShareX/TaskSettings.cs:56` defaults to copy and save, not upload; `ShareX/ApplicationConfig.cs:75` enables automatic update checks by default. `ShareX/TaskManager.cs` logs file details and upload results; `ShareX/TaskHelpers.cs` exposes explicit upload entry points. | Source defaults are not a runtime network audit, and user profiles may override them. Exclude uploaders and automatic network work from the MVP. Do not log captured content, URLs or clipboard payloads. |

**Maintainability:** Positive evidence: named library boundaries, centralized dependency versions, CI build matrix and a separate editor solution. Costs: native resource ownership, multiple capture/recording paths, migration formats, a large task/settings dispatcher and tightly integrated release variants. The source inventory did not surface a test-project file; that is not proof that upstream has no tests. Example of a legacy path to exclude: `FFmpegDownloader.cs:36–44` still contains Zeranoe URLs; reachability was not established.

## Reuse or replace

- **Reuse as specifications:** hotkey lifecycle and collision reporting, capture-mode terminology, region/magnifier behavior, virtual-desktop geometry cases, HDR test inputs designed independently, alpha-preserving format interoperability, separate recent-view versus storage lifecycles.
- **Reimplement independently:** Windows capture, overlay, floating tray, clipboard listener and privacy policy, storage model and settings, editor workflow. Use Windows documentation and independently reviewed dependencies; do not transplant names, source, assets or themes.
- **Leave out of the MVP:** uploader libraries, browser native messaging, OCR models, legacy history import, editor suite, FFmpeg/native recorders and self-update stack. Reconsider only for phase-specific requirements with license evidence. See [licensing](LICENSING.md).

## Benchmark plan (not run)

Use the same Windows 11 machine, build type, display layout, power mode and local-only settings. Record machine, OS/driver/runtime, ShareX revision or stable build, baseline and product commit, file sizes, SDR/HDR, copy/save settings and foreground app. Report stable baseline and pinned snapshot separately if both are available. Test cold process start and warm activation separately, and do not compare a debug prototype against a release installer.

| Workload | What to measure | Initial MVP budget (target, not result) |
| --- | --- | --- |
| Cold start: process launch → tray and hotkeys ready | 20 runs; median and p95 | p95 ≤ 1.5 s |
| Idle with only tray active | 10 min after warm-up; CPU, private working set, private bytes, handles and GPU allocations; all helper processes included (including attributable WebView2 processes) | CPU average < 0.2% of total machine; private working set ≤ 100 MiB |
| Region / final capture | 50 captures per layout using synthetic content; hotkey → first visible overlay, and selection → clipboard ready plus capture-to-persist separately | Warm overlay p95 ≤ 100 ms; clipboard-ready p95 ≤ 350 ms at 1080p SDR |
| History and endurance | Seed 10,000 synthetic rows; first viewport and page-scroll timings; inspect memory/GDI/USER handles after 200 captures and a topology change | First usable page p95 ≤ 300 ms; no sustained handle growth after settling |

Collect ETW/WPR or equivalent timestamped process metrics and label excluded samples. Report CPU normalization, median/p95 and raw run logs, including failures. Correctness gates come first: no blank frames published as success, clipped edges, leaked handles, or accidental network requests.

[source]: https://github.com/ShareX/ShareX/tree/9a806cad31da045b8d474f406a2ddc20280a86df
