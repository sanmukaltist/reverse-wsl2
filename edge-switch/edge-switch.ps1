# edge-switch.ps1 — 鼠标到屏幕边缘 -> 写标记让 Linux 切桌面 (配置: edge-switch.ini)
param([string]$cfgFile = '\\tsclient\Shared\edge-switch.ini')
$edge = 'left'; $threshold = 15; $cooldown = 2
$flag = '\\tsclient\Shared\escape.flag'
if (Test-Path $cfgFile) {
  foreach ($ln in Get-Content $cfgFile) {
    if ($ln -like 'edge=*')      { $edge = $ln.Substring(5) }
    if ($ln -like 'threshold=*') { $threshold = [int]$ln.Substring(10) }
    if ($ln -like 'cooldown=*')  { $cooldown = [int]$ln.Substring(9) }
  }
}
Add-Type -AssemblyName System.Windows.Forms
$sw = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds.Width
$sh = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds.Height
$last = (Get-Date).AddSeconds(-$cooldown)
while ($true) {
  $p = [System.Windows.Forms.Cursor]::Position
  $hit = $false
  if ($edge -eq 'left'   -and $p.X -lt $threshold)          { $hit = $true }
  if ($edge -eq 'right'  -and $p.X -gt ($sw - $threshold))  { $hit = $true }
  if ($edge -eq 'top'    -and $p.Y -lt $threshold)          { $hit = $true }
  if ($edge -eq 'bottom' -and $p.Y -gt ($sh - $threshold))  { $hit = $true }
  if ($hit -and ((Get-Date) - $last).TotalSeconds -gt $cooldown) {
    Set-Content -Path $flag -Value $edge
    $last = Get-Date
  }
  Start-Sleep -Milliseconds 100
}
