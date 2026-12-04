<#
.SYNOPSIS
    Installs, once, what Chromium needs beyond Visual Studio Build Tools with the C++ workload.

.DESCRIPTION
    - C++ ATL/MFC for the default toolset (Visual Studio component Microsoft.VisualStudio.Component.VC.ATLMFC);
    - Windows 11 SDK 10.0.28000 (Microsoft.VisualStudio.Component.Windows11SDK.28000);
    - Debugging Tools for Windows (feature of the Windows SDK installer already on the computer, 10.0.26100.3323 or
      newer is enough).
    These are system changes: the script asks for administrator rights (UAC) and changes nothing else.
    Run it from the repository: powershell -NoProfile -ExecutionPolicy Bypass -File engine/build/windows/prerequisites.ps1

.PARAMETER WhatIf
    Only print what would be installed.
#>
param([switch]$WhatIf)

$ErrorActionPreference = 'Stop'
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
$installer = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\setup.exe'
$vs = & $vswhere -latest -products * -prerelease -property installationPath | Select-Object -First 1
if (-not $vs) { throw 'No Visual Studio or Build Tools found.' }
$sdkSetup = Get-ChildItem 'C:\ProgramData\Package Cache' -Recurse -Filter 'winsdksetup.exe' -ErrorAction SilentlyContinue |
    Sort-Object { $_.VersionInfo.FileVersionRaw } -Descending | Select-Object -First 1

$vsArgs = @('modify', '--installPath', "`"$vs`"",
    '--add', 'Microsoft.VisualStudio.Component.VC.ATLMFC',
    '--add', 'Microsoft.VisualStudio.Component.Windows11SDK.28000',
    '--passive', '--norestart')
$sdkArgs = @('/features', 'OptionId.WindowsDesktopDebuggers', '/quiet', '/norestart')

Write-Host "Visual Studio: $vs"
Write-Host "1. $installer $($vsArgs -join ' ')"
Write-Host "2. $($sdkSetup.FullName) $($sdkArgs -join ' ')"
if ($WhatIf) { return }

$identity = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
if (-not $identity.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    Start-Process powershell -Verb RunAs -Wait -ArgumentList @(
        '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$PSCommandPath`"")
    return
}

$vsRun = Start-Process -FilePath $installer -ArgumentList $vsArgs -Wait -PassThru
Write-Host "Visual Studio Installer exit code: $($vsRun.ExitCode) (0 or 3010 = done)"
if ($sdkSetup) {
    $sdkRun = Start-Process -FilePath $sdkSetup.FullName -ArgumentList $sdkArgs -Wait -PassThru
    Write-Host "Windows SDK installer exit code: $($sdkRun.ExitCode) (0 or 3010 = done)"
}
else {
    Write-Host 'No cached Windows SDK installer: add "Debugging Tools for Windows" in Settings > Apps > Windows Software Development Kit > Modify.'
}

$kits = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10'
$checks = [ordered]@{
    'ATL/MFC'          = (Get-ChildItem (Join-Path $vs 'VC\Tools\MSVC') -Recurse -Filter 'atlbase.h' -ErrorAction SilentlyContinue | Select-Object -First 1)
    'SDK 10.0.28000'   = (Test-Path (Join-Path $kits 'Include\10.0.28000.0\um\windows.h'))
    'Debugging Tools'  = (Test-Path (Join-Path $kits 'Debuggers\x64\dbghelp.dll'))
}
foreach ($name in $checks.Keys) {
    $ok = [bool]$checks[$name]
    Write-Host ("{0,-16} {1}" -f $name, $(if ($ok) { 'installed' } else { 'MISSING' })) -ForegroundColor $(if ($ok) { 'Green' } else { 'Red' })
}
