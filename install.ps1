# Do not change this file. It builds the plugin file with `cargo wasm` and copies
# it into the plugin folder of sss-zine.
#
#   .\install.ps1               copies into ~\.sss-zine\drawing-functions
#   .\install.ps1 shapes        copies into ~\.sss-zine\drawing-functions\shapes
#   .\install.ps1 shapes/stars  copies into ~\.sss-zine\drawing-functions\shapes\stars
param([string]$Subfolder = "")

$ErrorActionPreference = "Stop"

if ($Subfolder -match '^/|\.\.|\\|:|^-') {
    Write-Error "The subfolder must be a place under the plugin folder, with / between the names."
    exit 1
}

Set-Location $PSScriptRoot
cargo wasm
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

$line = Get-Content Cargo.toml | Where-Object { $_ -match '^name *= *"(.*)" *$' } | Select-Object -First 1
$null = $line -match '^name *= *"(.*)" *$'
$name = $Matches[1]
$folder = Join-Path $env:USERPROFILE ".sss-zine/drawing-functions"
if ($Subfolder -ne "") {
    $folder = Join-Path $folder $Subfolder
}
New-Item -ItemType Directory -Force -Path $folder | Out-Null
Copy-Item -Force "dist/$name.wasm" $folder
Write-Output "Copied to $(Join-Path $folder "$name.wasm")"
