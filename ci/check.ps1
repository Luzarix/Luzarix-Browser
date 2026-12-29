<#
.SYNOPSIS
    Runs every local check of the Luzarix Browser repository.

.DESCRIPTION
    Rust workspace (service/): rustfmt, clippy (Windows and the macOS target), build, unit tests.
    Repository: code rules (ci/check_code_rules.py), document links and registers (ci/check_docs.py) and the
    checkers' own tests.
    Engine component: the pure C++ core built with CMake of Visual Studio Build Tools and its GoogleTest tests;
    the footprint of the patch series; the engine build scripts' tests on a fake tree. The three client libraries.
    The examples of the developer guides run with the Python client's tests.
    The manager (apps/manager): TypeScript typecheck, lint and unit tests; its Tauri crate's rustfmt, clippy and tests.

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
    Invoke-Step 'clippy (host)' $service { cargo clippy --workspace --all-targets --locked --keep-going -- -D warnings }
    Invoke-Step 'clippy (aarch64-apple-darwin)' $service {
        # The SQLite of Arti is compiled for a Mac on a Mac only: there is no C compiler for it here.
        $env:LIBSQLITE3_SYS_USE_PKG_CONFIG = '1'
        cargo clippy --workspace --all-targets --locked --keep-going --target aarch64-apple-darwin -- -D warnings
        Remove-Item Env:LIBSQLITE3_SYS_USE_PKG_CONFIG
    }
    Invoke-Step 'build' $service { cargo build --workspace --locked }
    Invoke-Step 'unit tests' $service { cargo test --workspace --locked --quiet --no-fail-fast }
}
else {
    Write-Host '==> Rust steps skipped: the workspace has no crates yet' -ForegroundColor Yellow
}

function Find-CMake {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (Test-Path $vswhere) {
        $relative = 'Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin\cmake.exe'
        $found = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.CMake.Project `
            -find $relative | Select-Object -First 1
        if ($found) { return $found }
    }
    $onPath = Get-Command 'cmake' -ErrorAction SilentlyContinue
    if ($onPath) { return $onPath.Source }
    return $null
}

# The CMake generator of the installed Visual Studio (a runner may have 2022, a developer computer 2026).
function Find-Generator([string]$cmake) {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    $version = & $vswhere -latest -products * -property installationVersion | Select-Object -First 1
    $major = ($version -split '\.')[0]
    $name = & $cmake --help | ForEach-Object { if ($_ -match "Visual Studio $major \d{4}") { $Matches[0] } } |
        Select-Object -First 1
    if (-not $name) { throw "this CMake has no generator for Visual Studio $major" }
    return $name
}

# The pure C++ core of the engine component: built and tested without Chromium.
$cmake = Find-CMake
if ($cmake) {
    $ctest = Join-Path (Split-Path $cmake) 'ctest.exe'
    $core = Join-Path $repo 'engine\src\luzarix\core'
    $coreBuild = if ($env:LB_CORE_BUILD_DIR) { $env:LB_CORE_BUILD_DIR }
                 else { Join-Path $env:LOCALAPPDATA 'luzarix-browser-dev\core-build' }
    Invoke-Step 'engine core (configure)' $repo {
        & $cmake -S $core -B $coreBuild -G (Find-Generator $cmake) -A x64 | Out-Null
    }
    Invoke-Step 'engine core (build)' $repo { & $cmake --build $coreBuild --config Release -- /m /v:minimal /nologo }
    Invoke-Step 'engine core (tests)' $repo { & $ctest --test-dir $coreBuild -C Release --output-on-failure -Q }
}
else {
    $script:failed += 'engine core'
    Write-Host 'FAILED: engine core: no CMake (Visual Studio Build Tools component VC.CMake.Project)' -ForegroundColor Red
}

Invoke-Step 'code rules' $repo { & $python ci/check_code_rules.py }
Invoke-Step 'program version' $repo { & $python ci/program_version.py }
Invoke-Step 'documents' $repo { & $python ci/check_docs.py }
Invoke-Step 'licences' $repo { & $python ci/check_licences.py }
Invoke-Step 'public scan' $repo { & $python ci/scan_public.py }
Invoke-Step 'patch footprint' $repo { & $python ci/patch_footprint.py }
Invoke-Step 'engine build scripts' $repo { & $python -m pytest engine/tests/build -q -p no:cacheprovider }
Invoke-Step 'checker tests' $repo { & $python -m pytest ci/tests -q }
Invoke-Step 'detection tool tests' $repo { & $python -m pytest tools/detection -q -p no:cacheprovider }
Invoke-Step 'bench tests' $repo { & $python -m pytest tools/bench -q -p no:cacheprovider }
Invoke-Step 'typescript client' (Join-Path $repo 'clients\typescript') {
    node tools/generate-methods.mjs --check
    if ($LASTEXITCODE -eq 0) { node --test "tests/**/*.test.ts" }
}
Invoke-Step 'go client' (Join-Path $repo 'clients\go') {
    $env:GOTOOLCHAIN = 'local'
    go vet ./...
    if ($LASTEXITCODE -eq 0) { go run ./tools/generate -check }
    if ($LASTEXITCODE -eq 0) { go test ./... }
}
Invoke-Step 'python client' $repo {
    & $python clients/python/tools/generate_methods.py --check
    if ($LASTEXITCODE -eq 0) { & $python -m pytest clients/python -q -p no:cacheprovider }
}


# The manager: its own npm tree and its own Cargo workspace (the Tauri crate is not part of service/).
$manager = Join-Path $repo 'apps\manager'
Invoke-Step 'manager (typecheck, lint, tests)' $manager {
    if (-not (Test-Path 'node_modules')) { npm ci --no-audit --no-fund }
    if ($LASTEXITCODE -eq 0) { npm run typecheck }
    if ($LASTEXITCODE -eq 0) { npm run lint }
    if ($LASTEXITCODE -eq 0) { npm test }
}
$managerCrate = Join-Path $manager 'src-tauri'
Invoke-Step 'manager (rustfmt)' $managerCrate { cargo fmt --check }
Invoke-Step 'manager (clippy)' $managerCrate { cargo clippy --all-targets --locked --keep-going -- -D warnings }
Invoke-Step 'manager (tests)' $managerCrate { cargo test --locked --quiet --no-fail-fast }

if ($script:failed.Count -gt 0) {
    Write-Host "Failed: $($script:failed -join ', ')" -ForegroundColor Red
    exit 1
}
Write-Host 'All checks passed' -ForegroundColor Green
