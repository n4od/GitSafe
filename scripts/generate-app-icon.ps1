# Generates the square source icon that `npm run tauri icon` derives every
# platform size from. Run from the repository root:  pwsh -File scripts/generate-app-icon.ps1
param(
    [string]$Out = (Join-Path $PSScriptRoot "..\src-tauri\app-icon.png")
)

Add-Type -AssemblyName System.Drawing

$size = 1024
$bmp = [System.Drawing.Bitmap]::new($size, $size)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
$g.Clear([System.Drawing.Color]::Transparent)

function New-RoundedRect([float]$x, [float]$y, [float]$w, [float]$h, [float]$r) {
    $p = [System.Drawing.Drawing2D.GraphicsPath]::new()
    $d = $r * 2
    $p.AddArc($x, $y, $d, $d, 180, 90)
    $p.AddArc($x + $w - $d, $y, $d, $d, 270, 90)
    $p.AddArc($x + $w - $d, $y + $h - $d, $d, $d, 0, 90)
    $p.AddArc($x, $y + $h - $d, $d, $d, 90, 90)
    $p.CloseFigure()
    return $p
}

# Rounded app tile.
$bgPath = New-RoundedRect 24 24 976 976 190
$bgBrush = [System.Drawing.SolidBrush]::new([System.Drawing.Color]::FromArgb(255, 11, 12, 14))
$g.FillPath($bgBrush, $bgPath)

$ringPen = [System.Drawing.Pen]::new([System.Drawing.Color]::FromArgb(255, 38, 42, 51), 10)
$g.DrawPath($ringPen, $bgPath)

# Shield.
$shieldPts = [System.Drawing.PointF[]]@(
    [System.Drawing.PointF]::new(512, 190),
    [System.Drawing.PointF]::new(790, 300),
    [System.Drawing.PointF]::new(790, 520),
    [System.Drawing.PointF]::new(512, 840),
    [System.Drawing.PointF]::new(234, 520),
    [System.Drawing.PointF]::new(234, 300)
)
$shield = [System.Drawing.Drawing2D.GraphicsPath]::new()
$shield.AddPolygon($shieldPts)
$accent = [System.Drawing.SolidBrush]::new([System.Drawing.Color]::FromArgb(255, 76, 141, 255))
$g.FillPath($accent, $shield)

# Inset dark shield.
$innerPts = [System.Drawing.PointF[]]@(
    [System.Drawing.PointF]::new(512, 300),
    [System.Drawing.PointF]::new(704, 380),
    [System.Drawing.PointF]::new(704, 540),
    [System.Drawing.PointF]::new(512, 760),
    [System.Drawing.PointF]::new(320, 540),
    [System.Drawing.PointF]::new(320, 380)
)
$inner = [System.Drawing.Drawing2D.GraphicsPath]::new()
$inner.AddPolygon($innerPts)
$innerBrush = [System.Drawing.SolidBrush]::new([System.Drawing.Color]::FromArgb(255, 11, 12, 14))
$g.FillPath($innerBrush, $inner)

# Two-commit branch glyph.
$ink = [System.Drawing.Color]::FromArgb(255, 232, 234, 237)
$pen = [System.Drawing.Pen]::new($ink, 34)
$pen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
$pen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
$g.DrawLine($pen, 440, 400, 440, 630)
$g.DrawLine($pen, 440, 460, 590, 405)
$g.DrawLine($pen, 440, 535, 590, 590)

$dot = [System.Drawing.SolidBrush]::new($ink)
$g.FillEllipse($dot, 400, 360, 80, 80)
$g.FillEllipse($dot, 400, 590, 80, 80)
$g.FillEllipse($dot, 550, 365, 80, 80)
$g.FillEllipse($dot, 550, 550, 80, 80)

$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)

$g.Dispose()
$bmp.Dispose()
Write-Output "wrote $Out"