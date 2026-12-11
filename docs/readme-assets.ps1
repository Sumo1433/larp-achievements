param(
 [string]$Work = 'C:/GameProjects/achievements-renders/readme-work'
)
# README artwork: existing background, system text and authentic no-icon previews.
# First run preview for en and ru into $Work/preview-<language>, with --animate.
Add-Type -AssemblyName System.Drawing
$ErrorActionPreference = 'Stop'
$docs = $PSScriptRoot
function Brush([string]$Color) { [System.Drawing.SolidBrush]::new([System.Drawing.ColorTranslator]::FromHtml($Color)) }
function Text($G, [string]$Value, [single]$X, [single]$Y, [single]$Size, [string]$Color, [bool]$Bold = $false) {
 $style = if ($Bold) { [System.Drawing.FontStyle]::Bold } else { [System.Drawing.FontStyle]::Regular }
 $font = [System.Drawing.Font]::new('Segoe UI', $Size, $style, [System.Drawing.GraphicsUnit]::Pixel)
 $b = Brush $Color
 $G.DrawString($Value, $font, $b, $X, $Y)
 $font.Dispose(); $b.Dispose()
}
function Surface([int]$W, [int]$H) {
 $bmp = [System.Drawing.Bitmap]::new($W, $H)
 $g = [System.Drawing.Graphics]::FromImage($bmp)
 $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
 $g.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit
 $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
 return @($bmp, $g)
}
function Draw($G, [string]$File, [single]$X, [single]$Y, [single]$Width) {
 $im = [System.Drawing.Image]::FromFile($File)
 $G.DrawImage($im, $X, $Y, $Width, [single]($Width * $im.Height / $im.Width))
 $im.Dispose()
}
function Save($Bmp, $G, [string]$Name) {
 $G.Dispose()
 $codec = [System.Drawing.Imaging.ImageCodecInfo]::GetImageEncoders() | Where-Object MimeType -eq 'image/jpeg'
 $parameters = [System.Drawing.Imaging.EncoderParameters]::new(1)
 $parameters.Param[0] = [System.Drawing.Imaging.EncoderParameter]::new([System.Drawing.Imaging.Encoder]::Quality, [long]91)
 $Bmp.Save((Join-Path $docs $Name), $codec, $parameters)
 $parameters.Dispose(); $Bmp.Dispose()
}
foreach ($lang in @('en', 'ru')) {
 $ru = $lang -eq 'ru'
 $s = Surface 1400 520; $bmp = $s[0]; $g = $s[1]
 $bg = [System.Drawing.Image]::FromFile((Join-Path $docs 'background.png'))
 $g.DrawImage($bg, 0, -160, 1400, 930); $bg.Dispose()
 $overlay = [System.Drawing.SolidBrush]::new([System.Drawing.Color]::FromArgb(155, 12, 12, 27))
 $g.FillRectangle($overlay, 0, 0, 1400, 520); $overlay.Dispose()
 $gold = Brush '#F4C25B'; $g.FillRectangle($gold, 66, 66, 56, 4); $gold.Dispose()
 Text $g $(if ($ru) { 'ВЕРСИЯ 3.0  /  SUMONOIR' } else { 'VERSION 3.0  /  SUMONOIR' }) 140 52 23 '#F4C25B' $true
 Text $g 'SumoNoir' 59 110 90 '#FFFFFF' $true
 Text $g 'Achievements' 59 207 90 '#F4C25B' $true
 Draw $g (Join-Path $docs 'logo.png') 1190 134 130
 Text $g $(if ($ru) { 'Ваш прогресс. Прямо в игре.' } else { 'Your progress. Right in the game.' }) 66 335 35 '#F4EFF9'
 Text $g $(if ($ru) { '03  ТЕМЫ' } else { '03  THEMES' }) 68 440 25 '#FFFFFF' $true
 Text $g $(if ($ru) { 'F11  СПИСОК' } else { 'F11  PROGRESS LIST' }) 430 440 25 '#FFFFFF' $true
 Text $g $(if ($ru) { '100%  ЧЕК-ЛИСТ' } else { '100%  CHECKLIST' }) 940 440 25 '#FFFFFF' $true
 Save $bmp $g "readme-hero.$lang.jpg"

 $s = Surface 1000 918; $bmp = $s[0]; $g = $s[1]
 $g.Clear([System.Drawing.ColorTranslator]::FromHtml('#11101D'))
 $themes = @(
  @('own', $(if ($ru) {'Своя тема'} else {'Own'}), '#F4C25B', '#231D33'),
  @('xbox', $(if ($ru) {'В духе Xbox'} else {'Xbox style'}), '#88D17B', '#1D2624'),
  @('playstation', $(if ($ru) {'В духе PlayStation'} else {'PlayStation style'}), '#B8D9FA', '#1C2537')
 )
 for ($i = 0; $i -lt $themes.Count; $i++) {
  $t = $themes[$i]; $y = 12 + $i * 302
  $b = Brush $t[3]; $g.FillRectangle($b, 12, $y, 976, 290); $b.Dispose()
  $b = Brush $t[2]; $g.FillRectangle($b, 12, $y, 4, 290); $b.Dispose()
  Text $g ('0' + ($i + 1)) 34 ($y + 18) 32 $t[2] $true
  Text $g $t[1] 104 ($y + 18) 32 '#FFFFFF' $true
  Draw $g (Join-Path $Work "preview-$lang/raw/$($t[0])-toast-no-icon.png") 80 ($y + 78) 840
 }
 Save $bmp $g "readme-themes.$lang.jpg"
}
