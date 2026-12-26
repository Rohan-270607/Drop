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

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class DropWindows {
    delegate bool Visit(IntPtr window, IntPtr data);
    [StructLayout(LayoutKind.Sequential)] struct Rect { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] static extern bool EnumWindows(Visit visit, IntPtr data);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr window, out Rect rect);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr window, StringBuilder name, int size);
    public static string[] List() {
        var found = new List<string>();
        EnumWindows((window, _) => {
            var name = new StringBuilder(128);
            GetClassNameW(window, name, name.Capacity);
            if (name.ToString().StartsWith("Drop")) {
                Rect r; GetWindowRect(window, out r);
                found.Add(string.Format("{0} visible={1} at {2},{3} size {4}x{5}", name, IsWindowVisible(window), r.Left, r.Top, r.Right - r.Left, r.Bottom - r.Top));
            }
            return true;
        }, IntPtr.Zero);
        return found.ToArray();
    }
}
'@

# Drop tucks itself away behind other apps, so start from an empty desktop.
(New-Object -ComObject Shell.Application).MinimizeAll()

function Assert-NoFpsBar([string]$App) {
    if ((Send-Drop 'get_stats').game_strip.active) { throw "The FPS bar covers $App, which isn't full screen" }
}

function Wait-Window {
    for ($i = 0; $i -lt 40; $i++) { [System.Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 100 }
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
    $island = Send-Drop 'island_toggle_expand' @{ expanded = $true; tab = $tab }
    if ($island.state -ne 'expanded') { throw "The island is $($island.state), not open" }
    Start-Sleep 3
    Save-Shot "3-island-$tab"
}
Write-Output ([DropWindows]::List())
Send-Drop 'island_toggle_expand' @{ expanded = $false } | Out-Null
Start-Sleep 2
Save-Shot '3-island-resting'

Write-Output '==> With an ordinary window open'
$window = [System.Windows.Forms.Form]@{ Text = 'Test window'; Width = 700; Height = 450; StartPosition = 'CenterScreen' }
$window.Show(); $window.Activate()
Wait-Window
Assert-NoFpsBar 'an ordinary window'

# With the taskbar hidden, a maximized window is as large as a full-screen one.
Send-Drop 'taskbar_set_autohide' @{ enabled = $true } | Out-Null
$window.WindowState = 'Maximized'
Wait-Window
Write-Output "    Maximized: $($window.Bounds) on $([System.Windows.Forms.Screen]::PrimaryScreen.Bounds)"
Assert-NoFpsBar 'a maximized window'

$window.WindowState = 'Normal'
$window.FormBorderStyle = 'None'
$window.Bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
Wait-Window
if (-not (Send-Drop 'get_stats').game_strip.active) { throw 'The FPS bar is missing over a full-screen app' }
$window.Dispose()
Send-Drop 'taskbar_set_autohide' @{ enabled = $false } | Out-Null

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
Assert-NoFpsBar 'Studio'

$stats = Get-Process drop_core
Write-Output ('    Engine memory: {0:N0} MB' -f ($stats.PrivateMemorySize64 / 1MB))

Write-Output '==> Uninstall'
Get-Process drop_studio -ErrorAction SilentlyContinue | Stop-Process -Force
Copy-Item (Join-Path $data 'logs\*.log') $Shots
Start-Process (Join-Path $app 'Uninstall.exe') -ArgumentList '/S', "_?=$app" -Wait
if (Get-Process drop_core -ErrorAction SilentlyContinue) { throw 'The engine is still running after uninstalling' }
if (Test-Path (Join-Path $app 'drop_core.exe')) { throw 'drop_core.exe was left behind' }

$dumps = Get-ChildItem $data -Recurse -Filter '*.dmp' -ErrorAction SilentlyContinue
if ($dumps) { throw "Crash reports were written: $($dumps.Name -join ', ')" }
Write-Output 'Everything ran without a crash.'
