# Fictional demo images

These generated images contain no personal content. The clipboard script **replaces the current Windows clipboard contents**; save anything needed first.

From the repository root on Windows, generate the images:

```powershell
node scripts/demo/seed-demo-data.mjs
```

Start Clipora in a separate PowerShell window with an isolated, fresh data directory:

```powershell
$env:CLIPORA_DATA_DIR = Join-Path $env:TEMP ("clipora-demo-" + [guid]::NewGuid())
npm run tauri dev
```

Enable clipboard monitoring and grant consent in Clipora. In another PowerShell window run:

```powershell
powershell -STA -File scripts/demo/push-to-clipboard.ps1
```

The script copies one image every two seconds; adjust with `-DelaySeconds`. Check Clipora history manually. This uses the actual clipboard ingestion path; it does not write the database. The temporary data directory contains demo history and should be removed by the operator when finished. Ingestion has not been verified automatically.
