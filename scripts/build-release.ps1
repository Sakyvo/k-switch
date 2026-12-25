[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateSet('candidate', 'public-release')][string]$Mode,
    [string]$PublicBaseVersion,
    [switch]$SkipBundle
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$version = & python (Join-Path $PSScriptRoot 'release_version.py') --mode $Mode --format json --verify-candidate-sources
if ($LASTEXITCODE -ne 0) { throw 'Cannot resolve K Switch release version.' }
$config = $version | ConvertFrom-Json
if ($Mode -eq 'public-release' -and $PublicBaseVersion -ne $config.baseVersion) {
    throw 'Public release requires the user-selected base version in -PublicBaseVersion.'
}
$overlay = & python (Join-Path $PSScriptRoot 'release_version.py') --mode $Mode --format tauri-config
if ($LASTEXITCODE -ne 0) { throw 'Cannot produce the Tauri version overlay.' }
Push-Location $root
try {
    $tauri = Join-Path $root 'node_modules/.bin/tauri.cmd'
    if (-not (Test-Path $tauri)) { throw 'Install the declared project dependencies before building.' }
    $buildArgs = @('build', '--config', $overlay, '--ignore-version-mismatches')
    if (-not $SkipBundle) { $buildArgs += @('--bundles', 'nsis') }
    & $tauri @buildArgs
    if ($LASTEXITCODE -ne 0) { throw "Tauri release build failed ($LASTEXITCODE)." }
} finally {
    Pop-Location
}
