# Fictional browser demo

The harness runs the real React frontend with an in-memory Tauri mock. Its images are generated artwork, not desktop captures; it does not access the clipboard or the Clipora database. Capture, drag, clipboard, file and window actions are simulated: their success feedback and save paths are fictional, and they do not affect the desktop.

From the repository root:

```sh
node scripts/demo/make-media.mjs
npm run demo
```

The generator requires Chrome or Edge in a standard Windows installation path and `ffmpeg` on PATH. It generates fictional images in the ignored `scripts/demo/out/` directory and media in `docs/media/`, starting and stopping its own demo server if necessary. It leaves browser profiles and intermediate frames in a system temporary directory and prints its location. `node scripts/demo/seed-demo-data.mjs` is a compatibility alias for the full generator.

Media shows the real React UI with fictitious data through a mocked runtime, not a native window. The workflow GIF defaults to real-time Windows window recording (`--gif-realtime`); it opens a Chrome/Edge app window and ffmpeg records that titled window. `--gif-virtual` selects the less-smooth headless fallback. Neither demonstrates native drag or clipboard operations.

Open these URLs in a browser (port 5181 is fixed):

- Classic: http://localhost:5181/demo.html?view=shelf&style=Classic&count=3&persist=1&backdrop=1
- List: http://localhost:5181/demo.html?view=shelf&style=List&count=3&persist=1&backdrop=1
- Clothesline: http://localhost:5181/demo.html?view=shelf&style=Clothesline&count=3&persist=1&backdrop=1
- Full-width clothesline: http://localhost:5181/demo.html?view=shelf&style=ClotheslineFull&count=24&persist=1&backdrop=1
- Library: http://localhost:5181/demo.html?view=main&count=12&theme=dark
- Settings: http://localhost:5181/demo.html?view=settings&theme=light
- Viewer: http://localhost:5181/demo.html?view=viewer&count=12&id=1&theme=dark

Use a 1440×260 viewport for the full-width shelf, and 260 pixels wide for the other shelf styles. `theme=dark|light`, `animation=Full|Reduced|None`, `count=0..24`, `persist=1` and `viewer=1` configure scenarios. The backdrop is only applied to shelf demos with `backdrop=1`. Changes exist only in memory. Run the image generator again when its output is missing. The development-only image route and demo entry are excluded from production builds.

## Optional Windows clipboard flow

For actual clipboard ingestion rather than the browser mock, start Clipora with a fresh isolated `CLIPORA_DATA_DIR`, enable clipboard monitoring and grant consent, then run `powershell -STA -File scripts/demo/push-to-clipboard.ps1`. This **replaces the Windows clipboard contents**; save anything needed first. The script copies generated images every two seconds (`-DelaySeconds` changes this). The operator is responsible for the temporary data directory. Ingestion has not been verified automatically.
