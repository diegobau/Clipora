# Render docs/media/logo.svg's geometry with Windows System.Drawing.
Add-Type -AssemblyName System.Drawing
$root = Join-Path $PSScriptRoot '..\..\src-tauri\icons'
function Rounded-Rect([single]$x, [single]$y, [single]$w, [single]$h, [single]$r) {
    $p = New-Object System.Drawing.Drawing2D.GraphicsPath
    $d = 2 * $r
    $p.AddArc($x, $y, $d, $d, 180, 90); $p.AddArc($x + $w - $d, $y, $d, $d, 270, 90)
    $p.AddArc($x + $w - $d, $y + $h - $d, $d, $d, 0, 90); $p.AddArc($x, $y + $h - $d, $d, $d, 90, 90)
    $p.CloseFigure(); return $p
}
function Color([string]$hex) { return [System.Drawing.ColorTranslator]::FromHtml($hex) }
$sizes = @(16, 32, 48, 64, 128, 256)
$images = @()
foreach ($size in $sizes) {
    $bitmap = New-Object System.Drawing.Bitmap $size, $size
    $g = [System.Drawing.Graphics]::FromImage($bitmap)
    $resources = New-Object System.Collections.ArrayList
    try {
        $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
        $g.Clear([System.Drawing.Color]::Transparent)
        $g.ScaleTransform($size / 256.0, $size / 256.0)
        $bg = New-Object System.Drawing.Drawing2D.LinearGradientBrush ([System.Drawing.Point]::new(0, 0)), ([System.Drawing.Point]::new(256, 256)), (Color '#4338ca'), (Color '#8b5cf6')
        $white = New-Object System.Drawing.SolidBrush (Color '#ffffff')
        $pale = New-Object System.Drawing.SolidBrush (Color '#c7d2fe')
        $yellow = New-Object System.Drawing.SolidBrush (Color '#fbbf24')
        $rope = New-Object System.Drawing.Pen (Color '#e0e7ff'), 7
        $rope.StartCap = $rope.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
        $mountain = New-Object System.Drawing.Pen (Color '#6366f1'), 6
        $mountain.LineJoin = [System.Drawing.Drawing2D.LineJoin]::Round
        $pinLine = New-Object System.Drawing.Pen (Color '#b45309'), 2
        foreach ($resource in @($bg, $white, $pale, $yellow, $rope, $mountain, $pinLine)) { [void]$resources.Add($resource) }
        $badge = Rounded-Rect 0 0 256 256 55; [void]$resources.Add($badge); $g.FillPath($bg, $badge)
        # Quadratic SVG curve converted to a cubic Bezier.
        $g.DrawBezier($rope, 30, 70, 95.3333, 90, 160.6667, 90, 226, 70)
        $g.TranslateTransform(128, 145); $g.RotateTransform(-5); $g.TranslateTransform(-128, -145)
        $card = Rounded-Rect 78 93 100 112 9; [void]$resources.Add($card); $g.FillPath($white, $card)
        $photo = Rounded-Rect 88 104 80 76 4; [void]$resources.Add($photo); $g.FillPath($pale, $photo)
        $points = @([System.Drawing.Point]::new(92,169), [System.Drawing.Point]::new(114,145), [System.Drawing.Point]::new(129,158), [System.Drawing.Point]::new(141,141), [System.Drawing.Point]::new(164,169))
        $g.DrawLines($mountain, $points)
        $pin = Rounded-Rect 119 75 18 34 4; [void]$resources.Add($pin); $g.FillPath($yellow, $pin)
        $g.DrawLine($pinLine, 128, 79, 128, 104)
        $memory = New-Object System.IO.MemoryStream
        try { $bitmap.Save($memory, [System.Drawing.Imaging.ImageFormat]::Png); $images += ,$memory.ToArray() } finally { $memory.Dispose() }
        if ($size -eq 256) { $bitmap.Save((Join-Path $root 'icon.png'), [System.Drawing.Imaging.ImageFormat]::Png) }
    } finally { foreach ($resource in $resources) { $resource.Dispose() }; $g.Dispose(); $bitmap.Dispose() }
}
$stream = [System.IO.File]::Create((Join-Path $root 'icon.ico'))
try {
    $writer = New-Object System.IO.BinaryWriter($stream)
    $writer.Write([uint16]0); $writer.Write([uint16]1); $writer.Write([uint16]$sizes.Count)
    $offset = 6 + 16 * $sizes.Count
    for ($i = 0; $i -lt $sizes.Count; $i++) {
        $dimension = if ($sizes[$i] -eq 256) { 0 } else { $sizes[$i] }
        $writer.Write([byte]$dimension); $writer.Write([byte]$dimension); $writer.Write([byte]0); $writer.Write([byte]0)
        $writer.Write([uint16]1); $writer.Write([uint16]32); $writer.Write([uint32]$images[$i].Length); $writer.Write([uint32]$offset)
        $offset += $images[$i].Length
    }
    foreach ($bytes in $images) { $writer.Write([byte[]]$bytes) }
    $writer.Flush()
} finally { $stream.Dispose() }
