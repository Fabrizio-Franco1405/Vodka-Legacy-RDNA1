param(
    [string]$VodkaDir = $PSScriptRoot
)

$ErrorActionPreference = "Stop"
$resolved = (Resolve-Path -LiteralPath $VodkaDir).Path
$launcher = Join-Path $resolved "vodka-launcher.exe"

if (-not (Test-Path -LiteralPath $launcher -PathType Leaf)) {
    throw "No se encontro vodka-launcher.exe en: $resolved"
}

$env:LARP_CACHE_DIR = Join-Path $resolved "cache"
$env:LARP_SHADER_REPLACE = Join-Path $resolved "shader-replace"

Push-Location $resolved
try {
    & $launcher
} finally {
    Pop-Location
}
