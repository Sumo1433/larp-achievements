param([string]$Preview = 'docs/preview-ru', [string]$EnglishPreview = 'docs/preview-en')
# Rebuild the repository images from a generated background and real, transparent previews.
Add-Type -AssemblyName System.Drawing
$ErrorActionPreference='Stop'
$docs=$PSScriptRoot
function Image([string]$Path) { [System.Drawing.Image]::FromFile((Resolve-Path -LiteralPath $Path)) }
function Surface([int]$W,[int]$H) {
 $bmp=[System.Drawing.Bitmap]::new($W,$H)
 $g=[System.Drawing.Graphics]::FromImage($bmp)
 $g.InterpolationMode=[System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
 $g.TextRenderingHint=[System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit
 $bg=Image (Join-Path $docs 'background.png')
 $ratio=[Math]::Max($W/$bg.Width,$H/$bg.Height)
 $g.DrawImage($bg,[single](($W-$bg.Width*$ratio)/2),[single](($H-$bg.Height*$ratio)/2),[single]($bg.Width*$ratio),[single]($bg.Height*$ratio))
 $bg.Dispose()
 $brush=[System.Drawing.SolidBrush]::new([System.Drawing.Color]::FromArgb(95,4,7,19))
 $g.FillRectangle($brush,0,0,$W,$H);$brush.Dispose()
 return @($bmp,$g)
}
function Text($G,[string]$Value,[single]$X,[single]$Y,[single]$Size,[string]$Color='White',[bool]$Bold=$false) {
 $style=if($Bold){[System.Drawing.FontStyle]::Bold}else{[System.Drawing.FontStyle]::Regular}
 $font=[System.Drawing.Font]::new('Segoe UI',$Size,$style,[System.Drawing.GraphicsUnit]::Pixel)
 $b=[System.Drawing.SolidBrush]::new([System.Drawing.ColorTranslator]::FromHtml($Color))
 $G.DrawString($Value,$font,$b,$X,$Y);$font.Dispose();$b.Dispose()
}
function Draw($G,[string]$Path,[single]$X,[single]$Y,[single]$Width) {
 $im=Image $Path;$G.DrawImage($im,$X,$Y,$Width,[single]($Width*$im.Height/$im.Width));$im.Dispose()
}
function Save($Bmp,$G,[string]$Name) {
 $G.Dispose();$Bmp.Save((Join-Path $docs $Name),[System.Drawing.Imaging.ImageFormat]::Png);$Bmp.Dispose()
}
foreach($social in @($false,$true)) {
 $height=if($social){640}else{720}
 $surface=Surface 1280 $height;$bmp=$surface[0];$g=$surface[1]
 Text $g 'SUMONOIR  /  V3' 70 92 18 '#F4C25B' $true
 Draw $g (Join-Path $Preview 'logo.png') 72 155 86
 Text $g 'Achievements' 64 258 68 'White' $true
 Text $g 'for larp' 67 335 68 '#F4C25B' $true
 Text $g 'Three themes. Your progress in the game.' 72 444 23 '#DDD9EA'
 Text $g 'WINDOWS    /    F11    /    100% CHECKLIST' 74 ($height-85) 16 '#C3BECE'
 $toastPreview=if(Test-Path -LiteralPath $EnglishPreview){$EnglishPreview}else{$Preview}
 $ty=if($social){210}else{250}
 foreach($theme in @('own','xbox','playstation')) {
  Draw $g (Join-Path $toastPreview "raw/$theme-toast-no-icon.png") 760 $ty 450
  $ty+=110
 }
 Save $bmp $g $(if($social){'social.png'}else{'banner.png'})
}
$themes=@(
 @('own','01  /  ORIGINAL','Night violet.','Warm gold.','#F4C25B'),
 @('xbox','02  /  XBOX STYLE','Graphite.','A touch of green.','#74CB6D'),
 @('playstation','03  /  PLAYSTATION STYLE','Midnight blue.','Metal trophies.','#C2DEFF')
)
foreach($variant in @(@($Preview,''),@($EnglishPreview,'.en'))) {
 if(!(Test-Path -LiteralPath $variant[0])) {continue}
 foreach($theme in $themes) {
  $surface=Surface 1600 1040;$bmp=$surface[0];$g=$surface[1]
  $titles=if($variant[1] -eq '') {
   switch($theme[0]) {
    'own' {@('01 / СВОЯ ТЕМА','Ночной фиолетовый','Тёплое золото')}
    'xbox' {@('02 / В ДУХЕ XBOX','Графит','Зелёный акцент')}
    'playstation' {@('03 / В ДУХЕ PLAYSTATION','Полночный синий','Металлические кубки')}
   }
  } else {@($theme[1],$theme[2],$theme[3])}
  Text $g $titles[0] 62 108 19 $theme[4] $true
  Text $g $titles[1] 60 158 34 'White' $true
  Text $g $titles[2] 60 213 32 'White'
  Text $g 'Achievements for larp' 63 284 21 '#CDC7DC'
  Text $g $(if($variant[1] -eq ''){'СПИСОК / ПЛАШКА ПРИ ПОЛУЧЕНИИ'}else{'LIST / UNLOCK NOTIFICATION'}) 64 329 13 $theme[4]
  Draw $g (Join-Path $variant[0] "raw/$($theme[0])-list.png") 530 86 1000
  Draw $g (Join-Path $variant[0] "raw/$($theme[0])-toast.png") 48 806 470
  Text $g 'SumoNoir  /  v3' 66 972 16 '#CDC7DC'
  Save $bmp $g "$($theme[0])-showcase$($variant[1]).png"
  $animation=Join-Path $variant[0] "$($theme[0])-motion.png"
  if(Test-Path -LiteralPath $animation) {
   Copy-Item -LiteralPath $animation -Destination (Join-Path $docs "$($theme[0])-motion$($variant[1]).png") -Force
  }
 }
}
foreach($variant in @(@($Preview,''),@($EnglishPreview,'.en'))) {
if(!(Test-Path -LiteralPath $variant[0])) {continue}
foreach($item in @(@('own-100.png','hundred'),@('own-settings.png','settings'))) {
 $source=Image (Join-Path $variant[0] "raw/$($item[0])")
 $surface=Surface ($source.Width+64) ($source.Height+64);$bmp=$surface[0];$g=$surface[1]
 $g.DrawImage($source,32,32,$source.Width,$source.Height);$source.Dispose()
 Save $bmp $g "$($item[1])$($variant[1]).png"
}
}
