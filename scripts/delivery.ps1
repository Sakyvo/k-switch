# 交付刷新契约：.docs/spec/build-output.md。目录与清单在同卷暂存后替换，失败回滚。
param(
    [Parameter(Mandatory = $true)][ValidateSet('app', 'installer')][string] $Kind,
    [Parameter(Mandatory = $true)][string] $StagedDelivery,
    [Parameter(Mandatory = $true)][ValidateSet('candidate', 'public-release')][string] $Mode,
    [Parameter(Mandatory = $true)][string] $ProductVersion,
    [string] $PrimaryEntry = '',
    [string] $AcceptanceCommand = ''
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$projectRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
Push-Location $projectRoot
$targetRel = "!delivery/$Kind"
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
    $record = $delivery.$Kind
    $previousFiles = @($record.files)
    $previousByName = @{}
    foreach ($previous in $previousFiles) {
        $previousName = [IO.Path]::GetFileName([string]$previous.path)
        $previousPath = Join-Path $targetAbs $previousName
        if (-not (Test-Path -LiteralPath $previousPath)) { continue }
        $currentHash = (Get-FileHash -LiteralPath $previousPath -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($currentHash -ne $previous.sha256.ToLowerInvariant()) { throw "Existing delivered file differs from its provenance: $previousName" }
        $previousByName[$previousName] = $previous
    }
    $prevDir = Join-Path $projectRoot '.target/.rollback/app'
    if ($preserveAccepted -and (Test-Path $prevDir)) { throw 'Existing .target/.rollback/app must be resolved before rotating another accepted app' }
    $fpLine = & python (Join-Path $PSScriptRoot 'fingerprint.py')
    if ($LASTEXITCODE -ne 0) { throw 'Fingerprint failed' }
    $fpHash = ($fpLine -split ' ')[0]
    if ($fpHash -notmatch '^[a-f0-9]{64}$') { throw 'Invalid source fingerprint' }
    $versionInfo = & python (Join-Path $PSScriptRoot 'release_version.py') --mode $Mode --format json --verify-candidate-sources
    if ($LASTEXITCODE -ne 0) { throw 'Cannot validate version provenance.' }
    $versionInfo = $versionInfo | ConvertFrom-Json
    if ($versionInfo.productVersion -ne $ProductVersion) { throw 'Staged product version does not match the selected mode/source.' }
    New-Item -ItemType Directory -Path $nextDir -Force | Out-Null
    if ($Kind -eq 'installer' -and (Test-Path $targetAbs)) {
        $existingFiles = @(Get-ChildItem -LiteralPath $targetAbs -File)
        if (@(Get-ChildItem -LiteralPath $targetAbs -Directory).Count -gt 0) { throw 'Installer delivery must remain flat' }
        foreach ($file in $existingFiles) { Copy-Item -LiteralPath $file.FullName -Destination (Join-Path $nextDir $file.Name) }
    }
    foreach ($file in $stagedFiles) {
        $destination = Join-Path $nextDir $file.Name
        if (Test-Path -LiteralPath $destination) {
            $existingHash = (Get-FileHash -LiteralPath $destination -Algorithm SHA256).Hash.ToLowerInvariant()
            $stagedHash = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
            if ($existingHash -ne $stagedHash) { throw "Installer filename already represents different delivered content: $($file.Name). Increment the project revision before delivery." }
        } else {
            Copy-Item -LiteralPath $file.FullName -Destination $destination
        }
    }
    $stagedNames = @{}
    foreach ($file in $stagedFiles) { $stagedNames[$file.Name] = $true }
    $files = @(Get-ChildItem $nextDir -File | Sort-Object Name | ForEach-Object {
        $entry = $previousByName[$_.Name]
        if (-not $entry) {
            if (-not $stagedNames.ContainsKey($_.Name)) { throw "Existing installer has no matching delivery provenance: $($_.Name)" }
            $entry = @{
                sourceFingerprint = $fpHash
                deliveredAtUtc = [DateTime]::UtcNow.ToString('o')
                baseVersion = $versionInfo.baseVersion
                deliveryRevision = $versionInfo.deliveryRevision
                productVersion = $versionInfo.productVersion
                buildMode = $versionInfo.mode
            }
        }
        $entry.path = "$targetRel/$($_.Name)"
        $entry.bytes = $_.Length
        $entry.sha256 = (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
        $entry
    })
    $record.status = 'pending-manual-acceptance'
    $record.source.value = $fpHash
    $record.acceptedAtUtc = $null
    $record | Add-Member -NotePropertyName builtAtUtc -NotePropertyValue ([DateTime]::UtcNow.ToString('o')) -Force
    if ($Kind -eq 'app') { $record.primaryEntry = $PrimaryEntry }
    $record | Add-Member -NotePropertyName baseVersion -NotePropertyValue $versionInfo.baseVersion -Force
    $record | Add-Member -NotePropertyName deliveryRevision -NotePropertyValue $versionInfo.deliveryRevision -Force
    $record | Add-Member -NotePropertyName productVersion -NotePropertyValue $versionInfo.productVersion -Force
    $record | Add-Member -NotePropertyName buildMode -NotePropertyValue $versionInfo.mode -Force
    if ($AcceptanceCommand) { $record.acceptanceCommand = $AcceptanceCommand }
    if ($Kind -eq 'installer') {
        $inputs = @($delivery.app.source.inputs)
        if ($inputs.Count -gt 0) {
            $record.source = @{ kind = 'latest-input-fingerprint'; value = $fpHash; inputs = $inputs }
        } else {
            $record.source.value = $fpHash
        }
    }
    $record.files = $files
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
    if ($preserveAccepted -and $rotated) {
        $prevParent = Split-Path -Parent $prevDir
        if (-not (Test-Path $prevParent)) { New-Item -ItemType Directory -Path $prevParent -Force | Out-Null }
        Move-Item $oldDir $prevDir
    }
    $committed = $true
    Write-Host "delivered $Kind -> $targetRel ($($files.Count) file(s)), fingerprint $fpHash"
} catch {
    if ($manifestReplaced) { [IO.File]::Replace($manifestBackup, $deliveryPath, $manifestNext) }
    if ($installed -and (Test-Path $targetAbs)) { Move-Item $targetAbs (Join-Path $transaction 'failed') }
    if ($rotated -and (Test-Path $oldDir)) { Move-Item $oldDir $targetAbs }
    throw
} finally {
    # 仅清理本次成功事务的临时文件；回滚未完成时保留证据。
    if (Test-Path $transaction) {
        $transactionFiles = @(Get-ChildItem $transaction -Force)
        if ($committed -or $transactionFiles.Count -eq 0) {
            Remove-Item -LiteralPath $transaction -Recurse -Force
        }
    }
    Pop-Location
}
