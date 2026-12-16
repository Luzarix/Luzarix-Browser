<#
.SYNOPSIS
    Runs a command with the variables of a dotenv file in its environment. The values are never printed.

.DESCRIPTION
    For credentials that live in a file outside the repository (a token of the GitHub CLI): the file is read here, in
    this process, and handed to the command; nothing is echoed, logged or kept after the command ends.
    The dotenv format: one NAME=value per line, `#` starts a comment line, quotes around a value are removed.
    The command is one string in PowerShell syntax (so that its own options, `-c` and the like, are not taken for
    options of this script).

.EXAMPLE
    powershell -NoProfile -File ci/with-env.ps1 -EnvFile C:/keys/github.env -Run 'gh run list --limit 5'
#>
param(
    [Parameter(Mandatory)][string]$EnvFile,
    [Parameter(Mandatory)][string]$Run
)

$ErrorActionPreference = 'Stop'
if (-not (Test-Path -LiteralPath $EnvFile)) { throw "no such file: $EnvFile" }

$count = 0
foreach ($line in [IO.File]::ReadAllLines($EnvFile)) {
    if ($line -match '^\s*(?:#|$)') { continue }
    if ($line -notmatch '^\s*(?:export\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*=\s*(.*?)\s*$') { continue }
    $name = $Matches[1]
    $value = $Matches[2]
    if ($value -match '^(["''])(.*)\1$') { $value = $Matches[2] }
    if ($value -eq '') { continue }
    [Environment]::SetEnvironmentVariable($name, $value, 'Process')
    $count++
}
if ($count -eq 0) { throw "$EnvFile holds no values yet" }

$global:LASTEXITCODE = 0
Invoke-Expression $Run
exit $LASTEXITCODE
