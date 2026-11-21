$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$fixture = Join-Path $repo ('.target/vitest/delivery-' + [guid]::NewGuid().ToString('N'))
try {
    New-Item -ItemType Directory -Force "$fixture/scripts", "$fixture/.target/.distribution/app", "$fixture/.target/stage" | Out-Null
    Copy-Item "$repo/scripts/delivery.ps1" "$fixture/scripts/delivery.ps1"
    Set-Content "$fixture/scripts/fingerprint.py" "print('aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa files=1')"
    Set-Content "$fixture/.target/.distribution/app/app.exe" 'accepted-app'
    Set-Content "$fixture/.target/stage/app.exe" 'new-app'
    $manifest = @{ schemaVersion = 1; app = @{ status = 'accepted'; source = @{ value = 'old' }; acceptedAtUtc = 'old'; primaryEntry = 'app.exe'; files = @(); acceptanceCommand = '' } }
    $manifest | ConvertTo-Json -Depth 10 | Set-Content "$fixture/.target/delivery.json"
    & "$fixture/scripts/delivery.ps1" -Kind app -StagedDelivery "$fixture/.target/stage" -PrimaryEntry app.exe -AcceptanceCommand 'fixture'
    if ((Get-Content "$fixture/.target/.distribution/app/app.exe").Trim() -ne 'new-app') { throw 'New app was not promoted' }
    if ((Get-Content "$fixture/.target/.distribution/app-prev/app.exe").Trim() -ne 'accepted-app') { throw 'Accepted rollback app was not preserved' }
    $first = Get-Content "$fixture/.target/delivery.json" -Raw
    $record = $first | ConvertFrom-Json
    if ($record.app.source.value -ne ('a' * 64)) { throw 'Fingerprint mismatch' }
    if ($record.app.files[0].sha256 -ne (Get-FileHash "$fixture/.target/.distribution/app/app.exe").Hash.ToLowerInvariant()) { throw 'File hash mismatch' }
    $lock = [IO.File]::Open("$fixture/.target/.distribution/app/app.exe", 'Open', 'Read', 'None')
    $rejected = $false
    try { & "$fixture/scripts/delivery.ps1" -Kind app -StagedDelivery "$fixture/.target/stage" -PrimaryEntry app.exe } catch { $rejected = $true } finally { $lock.Dispose() }
    if (-not $rejected) { throw 'Locked app replacement should fail' }
    if ((Get-Content "$fixture/.target/delivery.json" -Raw) -ne $first) { throw 'Failure changed provenance' }
    Set-Content "$fixture/.target/stage/app.exe" 'next-app'
    & "$fixture/scripts/delivery.ps1" -Kind app -StagedDelivery "$fixture/.target/stage" -PrimaryEntry app.exe
    if ((Get-Content "$fixture/.target/.distribution/app-prev/app.exe").Trim() -ne 'accepted-app') { throw 'Pending refresh replaced accepted rollback app' }
    if ((Get-Content "$fixture/.target/.distribution/app/app.exe").Trim() -ne 'next-app') { throw 'Pending refresh failed' }
    $beforeFailure = Get-Content "$fixture/.target/delivery.json" -Raw
    Set-Content "$fixture/.target/stage/app.exe" 'must-rollback'
    $lock = [IO.File]::Open("$fixture/.target/delivery.json", 'Open', 'Read', 'Read')
    $rejected = $false
    try { & "$fixture/scripts/delivery.ps1" -Kind app -StagedDelivery "$fixture/.target/stage" -PrimaryEntry app.exe } catch { $rejected = $true } finally { $lock.Dispose() }
    if (-not $rejected) { throw 'Locked manifest replacement should fail' }
    if ((Get-Content "$fixture/.target/.distribution/app/app.exe").Trim() -ne 'next-app') { throw 'Manifest failure did not roll back the app directory' }
    if ((Get-Content "$fixture/.target/delivery.json" -Raw) -ne $beforeFailure) { throw 'Manifest failure changed provenance' }
    Write-Output 'PASS: promotion, provenance, locked-file and manifest rollback, accepted predecessor retention'
} finally { if (Test-Path $fixture) { Remove-Item $fixture -Recurse -Force } }
