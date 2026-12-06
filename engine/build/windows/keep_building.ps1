<#
.SYNOPSIS
    Sees a long engine build through: waits for a running build, then resumes it (ninja continues where it stopped)
    until it succeeds, at most -Attempts times, and keeps the computer awake meanwhile.

.DESCRIPTION
    A long build can stop for reasons that have nothing to do with the code: a restart, a file held by the antivirus
    for a moment, memory pressure. Each attempt runs `dev.ps1 -KeepGoing -NoRun`; when two attempts in a row fail on
    the same build steps, the failure is real and the script stops so it can be looked at.
    Nothing in the system is changed: the computer is kept awake by this process's own request
    (SetThreadExecutionState), which ends with the process.
    Each attempt runs at -Priority (BelowNormal by default), set on the attempt's process before it starts the build:
    Start-Process gives a child Normal priority even under a BelowNormal parent, while ninja and the compilers inherit
    the priority of the process that starts them.

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File engine/build/windows/keep_building.ps1 -WaitFor 23264
#>
param(
    [int]$WaitFor = 0,
    [int]$Attempts = 3,
    [string]$Config = 'dev',
    [System.Diagnostics.ProcessPriorityClass]$Priority = 'BelowNormal'
)

$ErrorActionPreference = 'Stop'
$repo = Resolve-Path (Join-Path $PSScriptRoot '..\..\..')
$dev = Join-Path $repo 'engine\build\dev.ps1'

Add-Type -Namespace Luzarix -Name Power -MemberDefinition @'
[DllImport("kernel32.dll")] public static extern uint SetThreadExecutionState(uint flags);
'@
$continuous = [uint32]'0x80000000'
$systemRequired = [uint32]'0x00000001'
[void][Luzarix.Power]::SetThreadExecutionState($continuous -bor $systemRequired)

function Write-Step([string]$Text) {
    Write-Host ("[{0:yyyy-MM-dd HH:mm}] {1}" -f (Get-Date), $Text)
}

function Get-NinjaLog {
    $root = & python -c "import sys; sys.path.insert(0, r'$repo\engine\build'); import common; print(common.work_root(None))"
    $state = Get-ChildItem -Path $root -Directory | ForEach-Object { Join-Path $_.FullName 'state' } |
        Where-Object { Test-Path $_ } | Select-Object -First 1
    Get-ChildItem -Path $state -Filter "build-$Config-*.log" | Sort-Object Name | Select-Object -Last 1
}

function Get-FailedSteps {
    $log = Get-NinjaLog
    if (-not $log) { return @() }
    Select-String -Path $log.FullName -Pattern '^FAILED: (.*)$' | ForEach-Object { $_.Matches[0].Groups[1].Value } |
        Sort-Object -Unique
}

if ($WaitFor -gt 0) {
    $running = Get-Process -Id $WaitFor -ErrorAction SilentlyContinue
    if ($running) {
        Write-Step "waiting for the running build (process $WaitFor)"
        $running.WaitForExit()
    }
}

$previous = $null
for ($attempt = 1; $attempt -le $Attempts; $attempt++) {
    Write-Step "attempt $attempt of $Attempts"
    $process = Start-Process -FilePath powershell -PassThru -NoNewWindow -ArgumentList @(
        '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$dev`"", '-Config', $Config, '-KeepGoing', '-NoRun')
    # Windows PowerShell 5.1 loses the exit code of a Start-Process child unless its handle is opened while it runs.
    $null = $process.Handle
    $process.PriorityClass = $Priority
    $process.WaitForExit()
    if ($process.ExitCode -eq 0) {
        Write-Step 'build complete'
        exit 0
    }
    $failed = (Get-FailedSteps) -join "`n"
    Write-Step "attempt $attempt failed (exit code $($process.ExitCode)); failed steps:`n$failed"
    if ($failed -and $failed -eq $previous) {
        Write-Step 'the same steps failed twice: a real error, stopping'
        exit 1
    }
    $previous = $failed
}
Write-Step 'attempts used up'
exit 1
