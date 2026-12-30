param([string]$MakeNSIS = "makensis.exe")
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    $compiler = (Get-Command $MakeNSIS -CommandType Application).Source
    $manifest = "rust/desktop/Cargo.toml"
    $meta = cargo metadata --no-deps --format-version 1 --locked --manifest-path $manifest | ConvertFrom-Json
    if ($LASTEXITCODE) { throw "Cannot read Pawly package metadata" }
    $version = ($meta.packages | Where-Object name -eq "pawly").version
    if ((rustc -vV) -notcontains "host: x86_64-pc-windows-msvc") { throw "Use x64 Windows MSVC Rust" }
    cargo build --release --locked --manifest-path $manifest
    if ($LASTEXITCODE) { throw "Pawly build failed" }
    $app = Join-Path $meta.target_directory "release/pawly.exe"
    $out = New-Item -ItemType Directory -Force -Path "$root/out"
    $setup = Join-Path $out.FullName "Pawly-$version-Windows-x64-Setup.exe"
    & $compiler /V2 /INPUTCHARSET UTF8 "/DAPP=$app" "/DVERSION=$version" "/DOUTPUT=$setup" "$PSScriptRoot/Pawly.nsi"
    if ($LASTEXITCODE) { throw "NSIS build failed" }
    Get-FileHash -LiteralPath $setup -Algorithm SHA256 | Format-List Path, Hash
} finally {
    Pop-Location
}
