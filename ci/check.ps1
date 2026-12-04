<#
.SYNOPSIS
    Runs every local check of the Luzarix Browser repository.

.DESCRIPTION
    Rust workspace (service/): rustfmt, clippy (Windows and the macOS target), build, unit tests.
    Repository: code rules (ci/check_code_rules.py), document links and registers (ci/check_docs.py) and the
    checkers' own tests.
    Steps for the engine component, the manager and the clients are added when those trees appear.

.EXAMPLE
    powershell -NoProfile -File ci/check.ps1
#>

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$service = Join-Path $repo 'service'
$script:failed = @()

function Invoke-Step {
    param([string]$Name, [string]$Directory, [scriptblock]$Command)
    Write-Host "==> $Name" -ForegroundColor Cyan
    Push-Location $Directory
    try {
        $global:LASTEXITCODE = 0
        & $Command
        if ($LASTEXITCODE -ne 0) {
            $script:failed += $Name
            Write-Host "FAILED: $Name (exit code $LASTEXITCODE)" -ForegroundColor Red
        }
    }
    finally {
        Pop-Location
    }
}

$python = if (Get-Command 'python' -ErrorAction SilentlyContinue) { 'python' } else { 'python3' }
$hasCrates = (Select-String -Path (Join-Path $service 'Cargo.toml') -Pattern '^members = \[\]' -Quiet) -eq $false

if ($hasCrates) {
    Invoke-Step 'rustfmt' $service { cargo fmt --all --check }
    Invoke-Step 'clippy (host)' $service { cargo clippy --workspace --all-targets --locked -- -D warnings }
    Invoke-Step 'clippy (aarch64-apple-darwin)' $service {
        cargo clippy --workspace --all-targets --locked --target aarch64-apple-darwin -- -D warnings
    }
    Invoke-Step 'build' $service { cargo build --workspace --locked }
    Invoke-Step 'unit tests' $service { cargo test --workspace --locked --quiet }
}
else {
    Write-Host '==> Rust steps skipped: the workspace has no crates yet' -ForegroundColor Yellow
}

Invoke-Step 'code rules' $repo { & $python ci/check_code_rules.py }
Invoke-Step 'documents' $repo { & $python ci/check_docs.py }
Invoke-Step 'checker tests' $repo { & $python -m pytest ci/tests -q }

if ($script:failed.Count -gt 0) {
    Write-Host "Failed: $($script:failed -join ', ')" -ForegroundColor Red
    exit 1
}
Write-Host 'All checks passed' -ForegroundColor Green
