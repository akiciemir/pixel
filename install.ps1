#Requires -Version 5.1
[CmdletBinding()]
param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA 'pixel'),
    [string]$Token = $env:GH_TOKEN,
    [switch]$FromSource
)

$ErrorActionPreference = 'Stop'
$repo = 'akiciemir/pixel'
$exe = Join-Path $InstallDir 'pixel.exe'

New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
Get-Process pixel -ErrorAction SilentlyContinue | Stop-Process -Force -PassThru | Wait-Process -Timeout 5 -ErrorAction SilentlyContinue

$dataDir = Join-Path $env:USERPROFILE '.config\aea\.pixel'
if (-not (Test-Path $dataDir)) {
    New-Item -ItemType Directory -Force -Path $dataDir | Out-Null
    $old = @((Join-Path $env:USERPROFILE '.pixel\*'), (Join-Path $env:LOCALAPPDATA 'pixel\state.json'), (Join-Path $env:LOCALAPPDATA 'pixel\pixel.log'))
    Move-Item -Path $old -Destination $dataDir -ErrorAction SilentlyContinue
    Remove-Item -Recurse -Force (Join-Path $env:USERPROFILE '.pixel') -ErrorAction SilentlyContinue
}

if ($FromSource) {
    $root = $PSScriptRoot
    if (-not (Test-Path (Join-Path $root 'Cargo.toml'))) {
        throw 'Cargo.toml not found next to install.ps1.'
    }
    Push-Location $root
    try {
        cargo build --release
        if ($LASTEXITCODE -ne 0) { throw 'cargo build failed.' }
    } finally {
        Pop-Location
    }
    Copy-Item (Join-Path $root 'target\release\pixel.exe') $exe -Force
} else {
    $headers = @{}
    if ($Token) {
        $headers.Authorization = "Bearer $Token"
    }
    $url = "https://github.com/$repo/releases/latest/download/pixel.exe"
    Invoke-WebRequest -Uri $url -OutFile $exe -UseBasicParsing -Headers $headers
}

$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
if (-not (Test-Path $runKey)) { New-Item -Path $runKey | Out-Null }
Set-ItemProperty -Path $runKey -Name 'pixel' -Value ('"' + $exe + '" --background')

$programs = [Environment]::GetFolderPath('Programs')
$shell = New-Object -ComObject WScript.Shell
$link = $shell.CreateShortcut((Join-Path $programs 'Pixel.lnk'))
$link.TargetPath = $exe
$link.WorkingDirectory = $InstallDir
$link.Description = 'Screen color picker'
$link.Save()

Start-Process $exe -ArgumentList '--background'

Write-Host "Pixel installed at $exe"
Write-Host 'Press Win+Shift+C to pick a color, or open Pixel from the Start Menu.'
