# Format, lint, test and release build. Finds the scoop toolchain by itself.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)
$scoop = if ($env:SCOOP) { $env:SCOOP } else { "$env:USERPROFILE\scoop" }
$rust = "$scoop\persist\rustup-gnu"
if (Test-Path "$rust\.cargo\bin\cargo.exe") {
    $env:CARGO_HOME = "$rust\.cargo"
    $env:RUSTUP_HOME = "$rust\.rustup"
    # The windows crates need dlltool from msys2 when there is no MSVC.
    $env:PATH = "$scoop\apps\msys2\current\ucrt64\bin;$rust\.cargo\bin;$env:PATH"
}
function Step([string[]]$arguments) {
    Write-Host "cargo $arguments"
    # Cargo reports progress on stderr, which PowerShell 5 would treat as an error.
    $ErrorActionPreference = 'Continue'
    & cargo @arguments
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
Step 'fmt', '--all', '--check'
Step 'clippy', '--workspace', '--all-targets', '--', '-D', 'warnings'
Step 'test', '--workspace'
Step 'build', '--release'
New-Item -ItemType Directory -Force dist | Out-Null
try {
    Copy-Item target\release\MochiCursor.exe dist\MochiCursor.exe -Force
} catch {
    Write-Host 'dist\MochiCursor.exe is in use: quit Mochi, then run this again.'
    exit 1
}
Write-Host 'All checks passed: dist\MochiCursor.exe'
