# Clipora

**Capture. Hang. Drag. Create.**

Your clipboard, brought to life.

Clipora is a free, open-source, local-first project developed by Digital Tres with Rust, Tauri 2, React and TypeScript. Windows is the current target; macOS and Linux are planned, not supported. The first planned release is an alpha, not a stable 1.0 release.

`logo.svg` is original artwork created for Clipora. The app icon is generated separately by `scripts/demo/generate-icon.ps1`. Name and mark clearance remains a release task.

## Media provenance

Run `node scripts/demo/make-media.mjs` on Windows with Chrome or Edge and ffmpeg installed. The generator renders fictional HTML artwork, runs the demo server as needed, and screenshots the real React frontend in a browser using an in-memory mocked runtime. These are not native Windows screenshots; desktop actions and data are simulated. The generator leaves intermediate frames and a browser profile in the system temporary directory it prints.

- `banner.png`: 1280×640 HTML/CSS composition using the inline Clipora mark and fictional artwork; not an application screenshot. It also serves as the social preview; no duplicate image is generated.
- `classic-mode.png`, `list-mode.png`, `clothesline-mode.png`: mocked shelf scenarios on a violet backdrop, captured at 2× device scale.
- `clothesline-full.png`: mocked full-width shelf history on the same backdrop.
- `dark-theme.png`, `light-theme.png`: mocked main library in the two themes.
- `settings.png`, `viewer.png`: mocked settings and viewer windows.
- `clipboard-workflow.gif`: real-time recording of the browser demo window with five timed mock arrivals and the real React clothesline animation. ffmpeg captures only the titled Chrome app window, crops its frame and creates a 15 fps GIF with palette generation and use. Four sampled frames showed only the violet demo backdrop and UI; mpdecimate retained 76 distinct frames in this run. This is not a native clipboard or drag recording. `--gif-virtual` selects the less-smooth virtual-time fallback.

Native drag to another application and actual application-window captures require separate real Windows recordings; they are not represented here.
