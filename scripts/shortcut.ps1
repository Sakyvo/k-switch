# 聚合快捷方式维护（契约见 .docs/spec/build-output.md）
# 用法: scripts/shortcut.ps1 -Mode create|verify|remove
param(
    [Parameter(Mandatory = $true)][ValidateSet('create', 'verify', 'remove')][string] $Mode,
    [string] $PrimaryEntry = ''
)

$ErrorActionPreference = 'Stop'
$projectRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$targetsDir = 'K:\Projects\distribution'
$lnkName = 'k-switch.lnk'
$lnkPath = Join-Path $targetsDir $lnkName

# 快捷目标 = 项目分发区文件夹（.target/.distribution/）
$targetDir = Join-Path $projectRoot '.target\.distribution'
if (-not (Test-Path $targetDir)) { throw "distribution dir missing: $targetDir" }
$entryAbs = if ($PrimaryEntry) { Join-Path $projectRoot $PrimaryEntry } else { $null }
if ($entryAbs -and -not (Test-Path $entryAbs)) { throw "primary entry missing: $entryAbs" }

function New-ShortcutFile {
    if (-not (Test-Path $targetsDir)) { New-Item -ItemType Directory -Force -Path $targetsDir | Out-Null }
    $ws = New-Object -ComObject WScript.Shell
    $lnk = $ws.CreateShortcut($lnkPath)
    $lnk.TargetPath = $targetDir
    $lnk.WorkingDirectory = $projectRoot
    $lnk.Description = 'K Switch distribution (.target/.distribution)'
    $lnk.Save()
}

switch ($Mode) {
    'create' {
        New-ShortcutFile
        Write-Host "shortcut created: $lnkPath -> $targetDir"
    }
    'verify' {
        if (-not (Test-Path $lnkPath)) { throw "shortcut missing: $lnkPath" }
        $ws = New-Object -ComObject WScript.Shell
        $lnk = $ws.CreateShortcut($lnkPath)
        if ($lnk.TargetPath -ne $targetDir) { throw "shortcut target mismatch: $($lnk.TargetPath) != $targetDir" }
        Write-Host "shortcut verified: $lnkPath -> $targetDir"
    }
    'remove' {
        if (Test-Path $lnkPath) { Remove-Item $lnkPath -Force; Write-Host "shortcut removed: $lnkPath" } else { Write-Host "shortcut absent: $lnkPath" }
    }
}
