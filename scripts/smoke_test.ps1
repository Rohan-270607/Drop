# Installs Drop, uses every main part once, checks nothing crashed, then uninstalls it.
# Made for a throwaway PC such as a CI runner: it changes the wallpaper, taskbar and Drop's settings.
param(
    [Parameter(Mandatory)][string]$Installer,
    [string]$Shots = 'shots'
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$app = Join-Path $env:LOCALAPPDATA 'Programs\Drop'
$data = Join-Path $env:LOCALAPPDATA 'Drop'
New-Item -ItemType Directory -Path $Shots -Force | Out-Null
$Shots = (Resolve-Path $Shots).Path
Add-Type -AssemblyName System.Drawing, System.Windows.Forms

function Send-Drop([string]$Command, $Payload = @{}) {
    $pipe = [System.IO.Pipes.NamedPipeClientStream]::new('.', 'drop_core_ipc', 'InOut')
    try {
        $pipe.Connect(10000)
        $utf8 = [System.Text.UTF8Encoding]::new($false)
        $writer = [System.IO.StreamWriter]::new($pipe, $utf8, 4096, $true)
        $reader = [System.IO.StreamReader]::new($pipe, $utf8, $false, 4096, $true)
        $writer.WriteLine((@{ id = 'smoke'; cmd = $Command; payload = $Payload } | ConvertTo-Json -Depth 10 -Compress))
        $writer.Flush()
        $reply = $reader.ReadLine() | ConvertFrom-Json
        if (-not $reply.ok) { throw "'$Command' failed: $($reply.error)" }
        $reply.data
    }
    finally { $pipe.Dispose() }
}

function Save-Shot([string]$Name) {
    $area = [System.Windows.Forms.SystemInformation]::VirtualScreen
    $image = [System.Drawing.Bitmap]::new($area.Width, $area.Height)
    $canvas = [System.Drawing.Graphics]::FromImage($image)
    $canvas.CopyFromScreen($area.Location, [System.Drawing.Point]::Empty, $area.Size)
    $image.Save((Join-Path $Shots "$Name.png"))
    $canvas.Dispose(); $image.Dispose()
}

function Assert-Running([string]$Name) {
    if (-not (Get-Process $Name -ErrorAction SilentlyContinue)) { throw "$Name is not running" }
}

Write-Output '==> Install'
Start-Process $Installer -ArgumentList '/S' -Wait
foreach ($file in 'drop_core.exe', 'drop_studio.exe', 'drop_tb_tap.dll', 'Uninstall.exe') {
    if (-not (Test-Path (Join-Path $app $file))) { throw "$file was not installed" }
}

Write-Output '==> Engine'
Start-Process (Join-Path $app 'drop_core.exe') -ArgumentList '--silent'
Start-Sleep 5
Assert-Running 'drop_core'
Send-Drop 'get_stats' | Out-Null

Write-Output '==> Wallpaper and widgets'
Send-Drop 'set_wallpaper' @{ path = (Join-Path $root 'studio\src\assets\wallpapers\solitude.jpg') } | Out-Null
Send-Drop 'widgets_apply_preset' @{ preset_id = 'paper_desk' } | Out-Null
Start-Sleep 6
Save-Shot '1-paper-desk'
Send-Drop 'widgets_apply_preset' @{ preset_id = 'quiet_words' } | Out-Null
Send-Drop 'widgets_set_global' @{ global_material = 'ocean'; card_edge = 'accent'; global_accent = '#E0A34A' } | Out-Null
Start-Sleep 4
Save-Shot '2-quiet-words'

Write-Output '==> Island'
Send-Drop 'set_island_config' @{ enabled = $true; style = 'notch'; theme = 'obsidian'; tuck_mode = 'off' } | Out-Null
foreach ($tab in 'media', 'controls', 'bento', 'shelf') {
    Send-Drop 'island_toggle_expand' @{ expanded = $true; tab = $tab } | Out-Null
    Start-Sleep 3
    Save-Shot "3-island-$tab"
}
Send-Drop 'island_toggle_expand' @{ expanded = $false } | Out-Null

Write-Output '==> Taskbar'
$rule = @{ enabled = $true; mode = 'opaque'; color_hex = '#1B1B3A'; alpha = 255; show_line = $false }
Send-Drop 'set_taskbar_config' @{
    enabled = $true; rounded_enabled = $true; rounded_mode = 'full'
    gradient_mode = 'across'; gradient_hex = '#8E3B5E'
    pill_border_hex = '#7CC4FF'; pill_border2_hex = '#F0A27E'; pill_border_px = 2; pill_border_alpha = 255
    desktop = $rule; visible_window = $rule; maximized_window = $rule
} | Out-Null
Start-Sleep 8
Save-Shot '4-taskbar'
Assert-Running 'explorer'

Write-Output '==> Studio'
Start-Process (Join-Path $app 'drop_studio.exe')
Start-Sleep 15
Save-Shot '5-studio'
Assert-Running 'drop_studio'
Assert-Running 'drop_core'

$stats = Get-Process drop_core
Write-Output ('    Engine memory: {0:N0} MB' -f ($stats.PrivateMemorySize64 / 1MB))

Write-Output '==> Uninstall'
Get-Process drop_studio -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Process (Join-Path $app 'Uninstall.exe') -ArgumentList '/S', "_?=$app" -Wait
if (Get-Process drop_core -ErrorAction SilentlyContinue) { throw 'The engine is still running after uninstalling' }
if (Test-Path (Join-Path $app 'drop_core.exe')) { throw 'drop_core.exe was left behind' }

$dumps = Get-ChildItem $data -Recurse -Filter '*.dmp' -ErrorAction SilentlyContinue
if ($dumps) { throw "Crash reports were written: $($dumps.Name -join ', ')" }
Write-Output 'Everything ran without a crash.'
