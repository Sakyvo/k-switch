# 交付刷新契约：.docs/spec/build-output.md。目录与清单在同卷暂存后替换，失败回滚。
param(
    [Parameter(Mandatory = $true)][ValidateSet('app', 'installer')][string] $Kind,
    [Parameter(Mandatory = $true)][string] $StagedDelivery,
    [string] $PrimaryEntry = '',
    [string] $AcceptanceCommand = ''
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$projectRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
Push-Location $projectRoot
$targetRel = ".target/.distribution/$Kind"
$targetAbs = Join-Path $projectRoot $targetRel
$deliveryPath = Join-Path $projectRoot '.target/delivery.json'
$transaction = Join-Path $projectRoot ('.target/.delivery-' + [guid]::NewGuid().ToString('N'))
$nextDir = Join-Path $transaction 'next'
$oldDir = Join-Path $transaction 'previous'
$manifestBackup = Join-Path $transaction 'delivery.previous.json'
$manifestNext = Join-Path $transaction 'delivery.next.json'
$rotated = $false
$installed = $false
$manifestReplaced = $false
$committed = $false
try {
    $stagedAbs = (Resolve-Path $StagedDelivery).Path
    $stagedFiles = @(Get-ChildItem $stagedAbs -File)
    if ($stagedFiles.Count -eq 0 -or @(Get-ChildItem $stagedAbs -Directory).Count -gt 0) { throw 'Staged delivery must be nonempty and flat' }
    if ($Kind -eq 'app' -and ($stagedFiles.Count -ne 1 -or $stagedFiles[0].Name -ne $PrimaryEntry)) { throw 'App staging must contain only the primary entry' }
    $delivery = Get-Content $deliveryPath -Raw | ConvertFrom-Json
    $preserveAccepted = $Kind -eq 'app' -and $delivery.app.status -eq 'accepted'
    $prevDir = Join-Path $projectRoot '.target/.distribution/app-prev'
    if ($preserveAccepted -and (Test-Path $prevDir)) { throw 'Existing app-prev must be resolved before rotating another accepted app' }
    $fpLine = & python (Join-Path $PSScriptRoot 'fingerprint.py')
    if ($LASTEXITCODE -ne 0) { throw 'Fingerprint failed' }
    $fpHash = ($fpLine -split ' ')[0]
    if ($fpHash -notmatch '^[a-f0-9]{64}$') { throw 'Invalid source fingerprint' }
    New-Item -ItemType Directory -Path $nextDir -Force | Out-Null
    foreach ($file in $stagedFiles) { Copy-Item $file.FullName (Join-Path $nextDir $file.Name) }
    $files = @(Get-ChildItem $nextDir -File | Sort-Object Name | ForEach-Object {
        @{ path = "$targetRel/$($_.Name)"; bytes = $_.Length; sha256 = (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant() }
    })
    $record = $delivery.$Kind
    $record.status = 'pending-manual-acceptance'
    $record.source.value = $fpHash
    $record.acceptedAtUtc = $null
    $record | Add-Member -NotePropertyName builtAtUtc -NotePropertyValue ([DateTime]::UtcNow.ToString('o')) -Force
    $record.files = $files
    $record.primaryEntry = if ($Kind -eq 'app') { $PrimaryEntry } else { $null }
    if ($AcceptanceCommand) { $record.acceptanceCommand = $AcceptanceCommand }
    $delivery | ConvertTo-Json -Depth 30 | Set-Content $manifestNext -Encoding utf8
    if (Test-Path $targetAbs) {
        # 拒绝替换正在使用的文件；不关闭用户进程。
        foreach ($file in Get-ChildItem $targetAbs -File -Recurse) {
            $handle = [IO.File]::Open($file.FullName, 'Open', 'ReadWrite', 'None')
            $handle.Dispose()
        }
        Move-Item $targetAbs $oldDir
        $rotated = $true
    }
    Move-Item $nextDir $targetAbs
    $installed = $true
    [IO.File]::Replace($manifestNext, $deliveryPath, $manifestBackup)
    $manifestReplaced = $true
    if ($preserveAccepted -and $rotated) { Move-Item $oldDir $prevDir }
    $committed = $true
    Write-Host "delivered $Kind -> $targetRel ($($files.Count) file(s)), fingerprint $fpHash"
} catch {
    if ($manifestReplaced) { [IO.File]::Replace($manifestBackup, $deliveryPath, $manifestNext) }
    if ($installed -and (Test-Path $targetAbs)) { Move-Item $targetAbs (Join-Path $transaction 'failed') }
    if ($rotated -and (Test-Path $oldDir)) { Move-Item $oldDir $targetAbs }
    throw
} finally {
    # 仅删除本次事务产生的副本；未完成回滚时保留证据。
    if (Test-Path $transaction) {
        if ($committed -or -not (Test-Path $oldDir)) { Remove-Item $transaction -Recurse -Force }
    }
    Pop-Location
}
