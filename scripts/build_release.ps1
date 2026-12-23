# Builds the native engine, the taskbar helper and Studio, then packs them into dist\Drop-Setup.exe.
# Needs: Rust, Node.js, CMake with the Visual Studio C++ tools, and NSIS.
param(
    [ValidateSet('all', 'tap', 'core', 'studio', 'package')]
    [string]$Only = 'all'
)

$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$distDir = Join-Path $root 'dist'

function Test-Step([string]$Name) { $Only -eq 'all' -or $Only -eq $Name }

if (Test-Step 'tap') {
    Write-Output '==> Building drop_tb_tap.dll'
    $tapDir = Join-Path $root 'tb-tap'
    cmake -S $tapDir -B (Join-Path $tapDir 'build_tap') -A x64
    if ($LASTEXITCODE -ne 0) { throw 'drop_tb_tap.dll could not be configured' }
    cmake --build (Join-Path $tapDir 'build_tap') --config Release
    if ($LASTEXITCODE -ne 0) { throw 'drop_tb_tap.dll build failed' }
}

# The engine embeds fonts from Studio's packages, so these are needed for both.
if (((Test-Step 'core') -or (Test-Step 'studio')) -and -not (Test-Path (Join-Path $root 'studio\node_modules'))) {
    Push-Location (Join-Path $root 'studio')
    try {
        npm ci
        if ($LASTEXITCODE -ne 0) { throw 'npm ci failed' }
    }
    finally { Pop-Location }
}

if (Test-Step 'core') {
    Write-Output '==> Building drop_core.exe'
    Push-Location (Join-Path $root 'core-rs')
    try {
        cargo build --release
        if ($LASTEXITCODE -ne 0) { throw 'drop_core.exe build failed' }
    }
    finally { Pop-Location }
}

if (Test-Step 'studio') {
    Write-Output '==> Building drop_studio.exe'
    Push-Location (Join-Path $root 'studio')
    try {
        npx tauri build --no-bundle
        if ($LASTEXITCODE -ne 0) { throw 'drop_studio.exe build failed' }
    }
    finally { Pop-Location }
}

if (Test-Step 'package') {
    Write-Output '==> Packing the installer'
    New-Item -ItemType Directory -Path $distDir -Force | Out-Null

    $tapBin = Join-Path $root 'tb-tap\build_tap\Release\drop_tb_tap.dll'
    Copy-Item $tapBin (Join-Path $root 'core-rs\target\release\drop_tb_tap.dll') -Force
    Copy-Item $tapBin $distDir -Force
    Copy-Item (Join-Path $root 'core-rs\target\release\drop_core.exe') $distDir -Force
    Copy-Item (Join-Path $root 'studio\src-tauri\target\release\drop_studio.exe') $distDir -Force

    $makensis = (Get-Command makensis -ErrorAction SilentlyContinue).Source
    if (-not $makensis) { $makensis = "${env:ProgramFiles(x86)}\NSIS\makensis.exe" }
    if (-not (Test-Path $makensis)) {
        throw 'NSIS is missing. Install it with: winget install NSIS.NSIS'
    }
    & $makensis /INPUTCHARSET UTF8 (Join-Path $root 'scripts\installer.nsi')
    if ($LASTEXITCODE -ne 0) { throw 'Installer build failed' }

    Get-ChildItem $distDir -Filter '*drop*' | ForEach-Object {
        Write-Output ('    {0}: {1:N2} MB' -f $_.Name, ($_.Length / 1MB))
    }
}
