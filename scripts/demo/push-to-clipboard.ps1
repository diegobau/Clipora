param([ValidateRange(1, 60)][int]$DelaySeconds = 2)
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
$files = @(Get-ChildItem -Path (Join-Path $PSScriptRoot 'out') -Filter 'demo-*.png' | Sort-Object Name)
if ($files.Count -eq 0) { throw 'No demo images found. Run node scripts/demo/seed-demo-data.mjs first.' }
foreach ($file in $files) {
    $image = [System.Drawing.Image]::FromFile($file.FullName)
    try { [System.Windows.Forms.Clipboard]::SetImage($image) }
    finally { $image.Dispose() }
    Write-Host "Copied $($file.Name)"
    Start-Sleep -Seconds $DelaySeconds
}
