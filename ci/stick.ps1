<#
.SYNOPSIS
    Attaches a small disk formatted as USB sticks are (exFAT) and tells the tests about it.

.DESCRIPTION
    For a hosted runner: attaching a disk needs an administrator. The tests that keep files on a disk read its path from
    LB_STICK and pass without it.
#>
param([string]$Letter = 'S', [string]$FileSystem = 'exfat')

$ErrorActionPreference = 'Stop'
$file = Join-Path $env:RUNNER_TEMP 'stick.vhdx'
$steps = Join-Path $env:RUNNER_TEMP 'stick.txt'
@"
create vdisk file="$file" maximum=600 type=expandable
attach vdisk
create partition primary
format fs=$FileSystem quick label=STICK
assign letter=$Letter
"@ | Set-Content $steps -Encoding ascii
diskpart /s $steps
if ($LASTEXITCODE -ne 0) { throw "diskpart ended with $LASTEXITCODE" }
$found = [IO.DriveInfo]::new($Letter).DriveFormat
if ($found -ne $FileSystem) { throw "the disk ${Letter}: has $found, not $FileSystem" }
"LB_STICK=${Letter}:\" | Add-Content $env:GITHUB_ENV
"${Letter}: has $found"
