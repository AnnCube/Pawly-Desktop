param([string]$MakeNSIS = "makensis.exe")
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$oldFlags = $env:CARGO_ENCODED_RUSTFLAGS
Push-Location $root
try {
    $compiler = (Get-Command $MakeNSIS -CommandType Application).Source
    $manifest = "rust/desktop/Cargo.toml"
    $meta = cargo metadata --no-deps --format-version 1 --locked --manifest-path $manifest | ConvertFrom-Json
    if ($LASTEXITCODE) { throw "Cannot read Pawly package metadata" }
    $version = ($meta.packages | Where-Object name -eq "pawly").version
    if ((rustc -vV) -notcontains "host: x86_64-pc-windows-msvc") { throw "Use x64 Windows MSVC Rust" }
    # The last matching rustc mapping wins. Encode arguments separately so
    # a space in the user profile or checkout cannot split an argument.
    $cargoHome = if ($env:CARGO_HOME) { (Resolve-Path $env:CARGO_HOME).Path } else { Join-Path $HOME ".cargo" }
    $sysroot = rustc --print sysroot
    $paths = @($HOME, $root, $cargoHome, $sysroot, $meta.target_directory)
    $names = @("home", "pawly", "cargo", "rust", "target")
    $flags = @()
    if ($oldFlags) { $flags += $oldFlags }
    elseif ($env:RUSTFLAGS) { $flags += ($env:RUSTFLAGS.Trim() -split '\s+') }
    for ($i = 0; $i -lt $paths.Count; $i++) {
        foreach ($path in @($paths[$i], $paths[$i].Replace('\','/'))) {
            $flags += "--remap-path-prefix=$path=$($names[$i])"
        }
    }
    $env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]31
    cargo build --release --locked --manifest-path $manifest
    if ($LASTEXITCODE) { throw "Pawly build failed" }
    $app = Join-Path $meta.target_directory "release/pawly.exe"
    $bytes = [IO.File]::ReadAllBytes($app)
    foreach ($encoding in @([Text.Encoding]::UTF8, [Text.Encoding]::Unicode)) {
        $text = $encoding.GetString($bytes).Replace('/','\')
        foreach ($path in $paths) {
            if ($text.IndexOf($path.Replace('/','\'), [StringComparison]::OrdinalIgnoreCase) -ge 0) {
                throw "Local build path detected in Pawly.exe. Packaging stopped."
            }
        }
    }
    $out = New-Item -ItemType Directory -Force -Path "$root/out"
    $setup = Join-Path $out.FullName "Pawly-$version-Windows-x64-Setup.exe"
    & $compiler /V2 /INPUTCHARSET UTF8 "/DAPP=$app" "/DVERSION=$version" "/DOUTPUT=$setup" "$PSScriptRoot/Pawly.nsi"
    if ($LASTEXITCODE) { throw "NSIS build failed" }
    Get-FileHash -LiteralPath $setup -Algorithm SHA256 | Format-List Path, Hash
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $oldFlags
    Pop-Location
}
