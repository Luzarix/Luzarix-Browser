<#
.SYNOPSIS
    The engine development loop in one command: fetch (once), apply changed patches, configure, build, run.

.DESCRIPTION
    The work root comes from -Root, LB_ENGINE_ROOT or engine/build/local.json. Python with the pinned packages of
    requirements.txt lives in <root>/venv (created on first use). Files whose content does not change keep their
    modification times, so ninja rebuilds only what a change touched.
    When the service exists, the result is installed as the engine version `dev` (lbctl engines install --dev).

.EXAMPLE
    powershell -NoProfile -File engine/build/dev.ps1
    powershell -NoProfile -File engine/build/dev.ps1 -KeepGoing -NoRun     # the first, long build
#>
param(
    [string]$Root,
    [ValidateSet('dev', 'official')][string]$Config = 'dev',
    [switch]$KeepGoing,
    [switch]$NoRun,
    [double]$TimeBudget = 0,
    [string[]]$Targets = @('chrome')
)

$ErrorActionPreference = 'Stop'
$build = $PSScriptRoot
if ($Root) { $env:LB_ENGINE_ROOT = $Root }
$systemPython = if (Get-Command 'python' -ErrorAction SilentlyContinue) { 'python' } else { 'python3' }
$rootPath = & $systemPython -c "import sys; sys.path.insert(0, r'$build'); import common; print(common.work_root(None))"
if ($LASTEXITCODE -ne 0) { exit 1 }

$venv = Join-Path $rootPath 'venv'
$python = Join-Path $venv 'Scripts\python.exe'
if (-not (Test-Path $python)) {
    & $systemPython -m venv $venv
    & $python -m pip install --quiet --disable-pip-version-check -r (Join-Path $build 'requirements.txt')
    if ($LASTEXITCODE -ne 0) { exit 1 }
}

function Invoke-Stage([string]$Name, [string]$Script, [string[]]$Arguments) {
    Write-Host "==> $Name" -ForegroundColor Cyan
    $started = Get-Date
    & $python (Join-Path $build $Script) @Arguments
    if ($LASTEXITCODE -ne 0) {
        Write-Host "FAILED: $Name (exit code $LASTEXITCODE)" -ForegroundColor Red
        exit $LASTEXITCODE
    }
    Write-Host ("    {0} done in {1:N1} min" -f $Name, ((Get-Date) - $started).TotalMinutes)
}

$buildArgs = @('--config', $Config)
if ($KeepGoing) { $buildArgs += '--keep-going' }
if ($TimeBudget -gt 0) { $buildArgs += @('--time-budget', "$TimeBudget") }
$buildArgs += $Targets

Invoke-Stage 'fetch' 'fetch.py' @()
Invoke-Stage 'apply' 'apply.py' @()
Invoke-Stage 'configure' 'configure.py' @('--config', $Config)
Invoke-Stage 'build' 'build.py' $buildArgs

if (-not $NoRun) {
    $version = (Get-Content (Join-Path $build '..\CHROMIUM_VERSION') -Raw).Trim()
    $chrome = Join-Path $rootPath "$version\src\out\$Config\chrome.exe"
    $profile = Join-Path $rootPath 'dev-profile'
    Start-Process -FilePath $chrome -ArgumentList @("--user-data-dir=`"$profile`"", 'about:version')
}
