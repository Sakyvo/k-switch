$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$fixture = Join-Path $repo ('.target/vitest/delivery-' + [guid]::NewGuid().ToString('N'))
try {
    New-Item -ItemType Directory -Force "$fixture/scripts", "$fixture/src-tauri", "$fixture/!delivery/app", "$fixture/!delivery/installer", "$fixture/.target/stage", "$fixture/.target/stage-installer" | Out-Null
    Copy-Item "$repo/scripts/delivery.ps1", "$repo/scripts/release_version.py" "$fixture/scripts/"
    Set-Content "$fixture/scripts/fingerprint.py" "print('aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa files=1')"
    Set-Content "$fixture/release-version.json" '{"baseVersion":"1.0.1","deliveryRevision":4}'
    Set-Content "$fixture/package.json" '{"version":"1.0.1+4"}'
    Set-Content "$fixture/src-tauri/tauri.conf.json" '{"version":"1.0.1+4"}'
    Set-Content "$fixture/src-tauri/Cargo.toml" "[package]`nversion = '1.0.1+4'"
    Set-Content "$fixture/!delivery/app/app.exe" 'accepted-app'
    Set-Content "$fixture/.target/stage/app.exe" 'new-app'
    Set-Content "$fixture/!delivery/installer/app-1.0.1+1-setup.exe" 'old-installer'
    Set-Content "$fixture/.target/stage-installer/app-1.0.1+4-setup.exe" 'candidate-installer'
    $oldInstaller = Get-Item "$fixture/!delivery/installer/app-1.0.1+1-setup.exe"
    $manifest = @{ schemaVersion = 1; app = @{ status = 'accepted'; source = @{ value = 'old'; inputs = @('src') }; acceptedAtUtc = 'old'; primaryEntry = 'app.exe'; files = @(); acceptanceCommand = '' }; installer = @{ status = 'accepted'; source = @{ kind = 'input-fingerprint'; value = 'old'; inputs = @('src') }; acceptedAtUtc = 'old'; primaryEntry = $null; files = @(@{path='!delivery/installer/app-1.0.1+1-setup.exe';bytes=$oldInstaller.Length;sha256=(Get-FileHash $oldInstaller.FullName -Algorithm SHA256).Hash.ToLowerInvariant();sourceFingerprint='old';deliveredAtUtc='old'}); acceptanceCommand = '' } }
    $manifest | ConvertTo-Json -Depth 10 | Set-Content "$fixture/.target/delivery.json"
    $rejected = $false
    try { & "$fixture/scripts/delivery.ps1" -Kind app -StagedDelivery "$fixture/.target/stage" -Mode candidate -ProductVersion '1.0.1' -PrimaryEntry app.exe } catch { $rejected = $true }
    if (-not $rejected) { throw 'Candidate staging with the public base-only identity should fail' }
    if ((Get-Content "$fixture/.target/delivery.json" -Raw | ConvertFrom-Json).app.status -ne 'accepted') { throw 'Rejected mode mismatch changed the prior manifest' }
    & "$fixture/scripts/delivery.ps1" -Kind app -StagedDelivery "$fixture/.target/stage" -Mode candidate -ProductVersion '1.0.1+4' -PrimaryEntry app.exe -AcceptanceCommand 'fixture'
    if ((Get-Content "$fixture/!delivery/app/app.exe").Trim() -ne 'new-app') { throw 'New app was not promoted' }
    if ((Get-Content "$fixture/.target/.rollback/app/app.exe").Trim() -ne 'accepted-app') { throw 'Accepted rollback app was not preserved' }
    $first = Get-Content "$fixture/.target/delivery.json" -Raw
    $record = $first | ConvertFrom-Json
    if ($record.app.source.value -ne ('a' * 64)) { throw 'Fingerprint mismatch' }
    if ($record.app.buildMode -ne 'candidate' -or $record.app.productVersion -ne '1.0.1+4' -or $record.app.baseVersion -ne '1.0.1' -or $record.app.deliveryRevision -ne 4) { throw 'App mode provenance mismatch' }
    if ($record.app.files[0].sha256 -ne (Get-FileHash "$fixture/!delivery/app/app.exe").Hash.ToLowerInvariant()) { throw 'File hash mismatch' }
    $lock = [IO.File]::Open("$fixture/!delivery/app/app.exe", 'Open', 'Read', 'None')
    $rejected = $false
    try { & "$fixture/scripts/delivery.ps1" -Kind app -StagedDelivery "$fixture/.target/stage" -Mode candidate -ProductVersion '1.0.1+4' -PrimaryEntry app.exe } catch { $rejected = $true } finally { $lock.Dispose() }
    if (-not $rejected) { throw 'Locked app replacement should fail' }
    if ((Get-Content "$fixture/.target/delivery.json" -Raw) -ne $first) { throw 'Failure changed provenance' }
    Set-Content "$fixture/.target/stage/app.exe" 'next-app'
    & "$fixture/scripts/delivery.ps1" -Kind app -StagedDelivery "$fixture/.target/stage" -Mode candidate -ProductVersion '1.0.1+4' -PrimaryEntry app.exe
    if ((Get-Content "$fixture/.target/.rollback/app/app.exe").Trim() -ne 'accepted-app') { throw 'Pending refresh replaced accepted rollback app' }
    if ((Get-Content "$fixture/!delivery/app/app.exe").Trim() -ne 'next-app') { throw 'Pending refresh failed' }
    $beforeFailure = Get-Content "$fixture/.target/delivery.json" -Raw
    Set-Content "$fixture/.target/stage/app.exe" 'must-rollback'
    $lock = [IO.File]::Open("$fixture/.target/delivery.json", 'Open', 'Read', 'Read')
    $rejected = $false
    try { & "$fixture/scripts/delivery.ps1" -Kind app -StagedDelivery "$fixture/.target/stage" -Mode candidate -ProductVersion '1.0.1+4' -PrimaryEntry app.exe } catch { $rejected = $true } finally { $lock.Dispose() }
    if (-not $rejected) { throw 'Locked manifest replacement should fail' }
    if ((Get-Content "$fixture/!delivery/app/app.exe").Trim() -ne 'next-app') { throw 'Manifest failure did not roll back the app directory' }
    if ((Get-Content "$fixture/.target/delivery.json" -Raw) -ne $beforeFailure) { throw 'Manifest failure changed provenance' }

    & "$fixture/scripts/delivery.ps1" -Kind installer -StagedDelivery "$fixture/.target/stage-installer" -Mode candidate -ProductVersion '1.0.1+4' -AcceptanceCommand 'revision fixture'
    $installerRecord = (Get-Content "$fixture/.target/delivery.json" -Raw | ConvertFrom-Json).installer
    if ((Get-Content "$fixture/!delivery/installer/app-1.0.1+1-setup.exe").Trim() -ne 'old-installer') { throw 'Previous installer revision was removed or changed' }
    if ((Get-Content "$fixture/!delivery/installer/app-1.0.1+4-setup.exe").Trim() -ne 'candidate-installer') { throw 'New candidate installer revision was not promoted' }
    if (@($installerRecord.files).Count -ne 2) { throw 'Installer provenance did not retain both revisions' }
    if (($installerRecord.files | Where-Object path -eq '!delivery/installer/app-1.0.1+1-setup.exe').sourceFingerprint -ne 'old') { throw 'Previous revision provenance was overwritten' }
    $newInstaller = $installerRecord.files | Where-Object path -eq '!delivery/installer/app-1.0.1+4-setup.exe'
    if ($newInstaller.buildMode -ne 'candidate' -or $newInstaller.productVersion -ne '1.0.1+4' -or $newInstaller.baseVersion -ne '1.0.1' -or $newInstaller.deliveryRevision -ne 4) { throw 'Installer mode provenance mismatch' }
    New-Item -ItemType Directory -Force "$fixture/.target/stage-public" | Out-Null
    Set-Content "$fixture/.target/stage-public/app-1.0.1-setup.exe" 'public-installer'
    & "$fixture/scripts/delivery.ps1" -Kind installer -StagedDelivery "$fixture/.target/stage-public" -Mode public-release -ProductVersion '1.0.1' -AcceptanceCommand 'public projection fixture'
    $installerRecord = (Get-Content "$fixture/.target/delivery.json" -Raw | ConvertFrom-Json).installer
    if ((Get-Content "$fixture/!delivery/installer/app-1.0.1-setup.exe").Trim() -ne 'public-installer') { throw 'Public installer was not promoted' }
    if ((Get-Content "$fixture/!delivery/installer/app-1.0.1+4-setup.exe").Trim() -ne 'candidate-installer') { throw 'Candidate installer was not retained beside public' }
    $publicInstaller = $installerRecord.files | Where-Object path -eq '!delivery/installer/app-1.0.1-setup.exe'
    if ($publicInstaller.buildMode -ne 'public-release' -or $publicInstaller.productVersion -ne '1.0.1' -or $publicInstaller.deliveryRevision -ne 4) { throw 'Public installer mode provenance mismatch' }
    $installerManifest = Get-Content "$fixture/.target/delivery.json" -Raw
    Set-Content "$fixture/.target/stage-installer/app-1.0.1+1-setup.exe" 'changed-old-installer'
    $rejected = $false
    try { & "$fixture/scripts/delivery.ps1" -Kind installer -StagedDelivery "$fixture/.target/stage-installer" -Mode candidate -ProductVersion '1.0.1+4' -AcceptanceCommand 'must use the next revision' } catch { $rejected = $true }
    if (-not $rejected) { throw 'Changed content under an existing installer revision should be rejected' }
    if ((Get-Content "$fixture/.target/delivery.json" -Raw) -ne $installerManifest) { throw 'Rejected installer replacement changed provenance' }
    if ((Get-Content "$fixture/!delivery/installer/app-1.0.1+1-setup.exe").Trim() -ne 'old-installer') { throw 'Rejected installer replacement altered previous bytes' }

    $savedInstaller = Get-Content "$fixture/.target/delivery.json" -Raw | ConvertFrom-Json
    $savedInstaller.installer.files = @($savedInstaller.installer.files | Where-Object path -ne '!delivery/installer/app-1.0.1+1-setup.exe')
    $savedInstaller | ConvertTo-Json -Depth 10 | Set-Content "$fixture/.target/delivery.json"
    $rejected = $false
    try { & "$fixture/scripts/delivery.ps1" -Kind installer -StagedDelivery "$fixture/.target/stage-installer" -Mode candidate -ProductVersion '1.0.1+4' -AcceptanceCommand 'legacy must be accounted for' } catch { $rejected = $true }
    if (-not $rejected) { throw 'Unproven pre-existing installer should block delivery' }
    if ((Get-Content "$fixture/!delivery/installer/app-1.0.1+1-setup.exe").Trim() -ne 'old-installer') { throw 'Unproven installer was removed' }
    Write-Output 'PASS: app rollback and installer revision retention, provenance validation, and overwrite rejection'
} finally {
    if (Test-Path $fixture) { Remove-Item $fixture -Recurse -Force }
    if (Test-Path $fixture) { throw "Test fixture cleanup failed: $fixture" }
}
