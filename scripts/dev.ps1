$ErrorActionPreference = "Stop"

$env:CARGO_HOME = "E:\tools\rust\cargo"
$env:RUSTUP_HOME = "E:\tools\rust\rustup"
$env:CARGO_TARGET_DIR = "E:\Project\MeMoraCore\src-tauri\target"
$env:Path = "E:\tools\rust\cargo\bin;" + $env:Path
$env:npm_config_cache = "E:\tools\npm-cache"

$vcvars = "E:\tools\vsbuildtools\VC\Auxiliary\Build\vcvars64.bat"
if (-not (Test-Path $vcvars)) {
  throw "MSVC not found at $vcvars"
}

Set-Location "E:\Project\MeMoraCore"
cmd /c "`"$vcvars`" && set CARGO_HOME=$env:CARGO_HOME&& set RUSTUP_HOME=$env:RUSTUP_HOME&& set CARGO_TARGET_DIR=$env:CARGO_TARGET_DIR&& set PATH=$env:Path&& set npm_config_cache=$env:npm_config_cache&& npm run tauri dev"
