# 交付物与契约守门校验（契约见 .docs/build-output.md）
# 校验：delivery.json 清单与主入口一致性（含 SHA-256）、交付目录、聚合快捷方式、
#       ignore 规则、无遗留输出根、活跃文档无陈旧输出指引。
# 用法: scripts/verify.ps1 [-PrimaryEntry .target/.distribution/app/k-switch.exe]
param([string] $PrimaryEntry = '.target/.distribution/app/k-switch.exe')

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$projectRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
Push-Location $projectRoot
$failures = @()
function Fail($msg) { $script:failures += $msg; Write-Host "FAIL  $msg" -ForegroundColor Red }
function OK($msg) { Write-Host "ok    $msg" -ForegroundColor DarkGreen }

try {
    # 1. 交付清单存在且 schemaVersion=1
    $deliveryPath = '.target/delivery.json'
    if (-not (Test-Path $deliveryPath)) { throw "delivery.json missing" }
    $delivery = Get-Content $deliveryPath -Raw | ConvertFrom-Json
    if ($delivery.schemaVersion -ne 1) { Fail "delivery.json schemaVersion != 1" } else { OK "delivery.json schemaVersion=1" }

    # 2. app 记录：主入口存在且哈希匹配
    $appEntry = Join-Path $projectRoot $PrimaryEntry
    if (-not (Test-Path $appEntry)) { Fail "primary entry missing: $PrimaryEntry" }
    else {
        $recorded = @($delivery.app.files)[0]
        $actualHash = (Get-FileHash $appEntry -Algorithm SHA256).Hash.ToLowerInvariant()
        $actualBytes = (Get-Item $appEntry).Length
        if ($actualHash -ne $recorded.sha256) { Fail "app hash mismatch: $actualHash != $($recorded.sha256)" }
        elseif ($actualBytes -ne $recorded.bytes) { Fail "app size mismatch" }
        else { OK "app entry hash+size match ($PrimaryEntry)" }
    }

    # 3. installer 记录（如记录非空）
    if ($null -ne $delivery.installer -and $null -ne $delivery.installer.files) {
        foreach ($f in $delivery.installer.files) {
            $p = Join-Path $projectRoot $f.path
            if (-not (Test-Path $p)) { Fail "installer file missing: $($f.path)" }
            elseif ((Get-FileHash $p -Algorithm SHA256).Hash.ToLowerInvariant() -ne $f.sha256) { Fail "installer hash mismatch: $($f.path)" }
            else { OK "installer hash match: $($f.path)" }
        }
    }

    # 4. 来源指纹与当前输入一致
    $fpScript = Join-Path $projectRoot 'scripts/fingerprint.py'
    $fp = & python $fpScript
    if ($LASTEXITCODE -eq 0) {
        $fpHash = ($fp -split ' ')[0]
        if ($fpHash -ne $delivery.app.source.value) { Fail "source fingerprint stale: current=$fpHash recorded=$($delivery.app.source.value)" }
        else { OK "source fingerprint current ($fpHash)" }
    }

    # 5. 聚合快捷方式
    & (Join-Path $PSScriptRoot 'shortcut.ps1') -Mode verify -PrimaryEntry $PrimaryEntry
    if ($LASTEXITCODE -ne 0) { Fail "aggregate shortcut verify failed" } else { OK "aggregate shortcut" }

    # 6. 无遗留输出根（项目可控输出只许在 .target/）
    foreach ($legacy in @('target', 'dist', 'build', 'src-tauri/target')) {
        if (Test-Path (Join-Path $projectRoot $legacy)) { Fail "legacy output root present: $legacy" }
    }
    if (Test-Path (Join-Path $projectRoot '.target')) { OK 'no legacy output roots; .target present' }

    # 7. ignore 规则覆盖 .target
    $gitignore = Get-Content .gitignore -Raw
    if ($gitignore -notmatch '(?m)^[.]target/??$') { Fail '.gitignore does not ignore .target/' } else { OK '.target ignored' }

    # 8. 活跃文档无陈旧命名/路径（历史归档/早批 PRD 除外）
    $stale = git grep -n -I -E 'cc-switch-lite\.exe|ccswitch\.lite|ccswitch-lite' -- .docs/build-output.md package.json src-tauri/tauri.conf.json src-tauri/Cargo.toml flatpak .github/workflows 2>$null
    if ($stale) { Fail "stale identity strings in active docs:`n$stale" } else { OK 'no stale identity strings in active docs/config' }

} catch {
    Write-Error $_
    exit 1
} finally {
    Pop-Location
}

if ($failures.Count -gt 0) {
    Write-Host "`n$($failures.Count) check(s) failed" -ForegroundColor Red
    exit 1
}
Write-Host "`nAll checks passed" -ForegroundColor Green
exit 0
