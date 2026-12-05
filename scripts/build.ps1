param(
    [ValidateSet('build','test','fmt','console','all')][string]$Action = 'build',
    [string]$ToolchainBin = '',
    [string]$RustToolchain = 'stable-x86_64-pc-windows-gnu',
    [string]$ConsoleToolchain = 'stable-x86_64-pc-windows-msvc'
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent

function Build-Console {
    Push-Location (Join-Path $root 'gpui-console')
    try {
        cargo "+$ConsoleToolchain" build --release --target x86_64-pc-windows-msvc
        if ($LASTEXITCODE -ne 0) { throw "Cargo console build failed" }
    } finally { Pop-Location }
}

if ($Action -eq 'console') {
    Build-Console
    exit 0
}

if ($ToolchainBin) {
    $ToolchainBin = (Resolve-Path -LiteralPath $ToolchainBin).Path
    $env:PATH = $ToolchainBin + ';' + $env:PATH
}
if ($Action -ne 'fmt') {
    $null = Get-Command windres -ErrorAction Stop
    $linker = Get-Command x86_64-w64-mingw32-gcc -ErrorAction Stop
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = $linker.Source
    $env:RUSTFLAGS = '-C link-self-contained=yes'
}
Push-Location (Join-Path $root 'native')
try {
    if ($Action -eq 'fmt') {
        cargo "+$RustToolchain" fmt -- --check
    } elseif ($Action -eq 'test') {
        cargo "+$RustToolchain" test
    } else {
        cargo "+$RustToolchain" build --release
    }
    if ($LASTEXITCODE -ne 0) { throw "Cargo $Action failed" }
} finally { Pop-Location }

if ($Action -eq 'all') {
    Remove-Item Env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER -ErrorAction SilentlyContinue
    Remove-Item Env:RUSTFLAGS -ErrorAction SilentlyContinue
    Build-Console
}
