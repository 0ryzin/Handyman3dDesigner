# With -OldInstaller: first installs that older version and opens a real database with it, then
# installs this version over it (an upgrade) and checks the data survives.
# Installs the NSIS installer silently, launches the installed app three times against
# different data folders (fresh, a real development-build-1 database, the same database again),
# checks what the app reports, then uninstalls. Used by CI; can also be run locally.
param(
  [Parameter(Mandatory = $true)][string]$Installer,
  [Parameter(Mandatory = $true)][string]$Fixture,
  [int]$ExpectedProducts = 0,
  [string]$OldInstaller = ""
)
$ErrorActionPreference = "Stop"
$tmp = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { $env:TEMP }


$exe = $null
function Invoke-App([string]$label, [string]$data) {
  $out = Join-Path $tmp "smoke-$label.json"
  Remove-Item $out -ErrorAction SilentlyContinue
  $env:H3D_SMOKE_OUT = $out
  $env:H3D_DATA_DIR = $data
  $app = Start-Process $script:exe.FullName -PassThru
  $deadline = (Get-Date).AddSeconds(90)
  while (-not (Test-Path $out) -and (Get-Date) -lt $deadline -and -not $app.HasExited) { Start-Sleep -Milliseconds 400 }
  Remove-Item Env:H3D_SMOKE_OUT, Env:H3D_DATA_DIR
  if (-not (Test-Path $out)) {
    if (-not $app.HasExited) { Stop-Process -Id $app.Id -Force }
    throw "[$label] the app did not report ready within 90 s (exited: $($app.HasExited))"
  }
  $r = Get-Content $out -Raw | ConvertFrom-Json
  Write-Host "--- $label"; $r | Format-List | Out-String | Write-Host
  if (-not $r.frontendLoaded) { throw "[$label] the app failed to start: $($r.error)" }
  if (-not $r.engineOk) { throw "[$label] engine self-check failed" }
  $app.WaitForExit(15000) | Out-Null
  return $r
}
function Assert-Equal($label, $what, $actual, $expected) {
  if ($actual -ne $expected) { throw "[$label] $what : expected $expected, got $actual" }
  Write-Host "  ok  [$label] $what = $actual"
}


$upg = Join-Path $tmp "h3d-upgrade"
if ($OldInstaller) {
  # 0. The previous version, installed and used: its database must carry over.
  Write-Host "Old installer: $(Split-Path $OldInstaller -Leaf)"
  $p0 = Start-Process $OldInstaller -ArgumentList "/S" -Wait -PassThru
  if ($p0.ExitCode -ne 0) { throw "Old installer exited with $($p0.ExitCode)" }
  $dir0 = Join-Path $env:LOCALAPPDATA "Handyman 3D Designer"
  $script:exe = Get-ChildItem $dir0 -Filter *.exe | Where-Object { $_.Name -notlike "uninstall*" } | Select-Object -First 1
  Write-Host "Old exe FileVersion: $((Get-Item $script:exe.FullName).VersionInfo.FileVersion)"
  Remove-Item $upg -Recurse -ErrorAction SilentlyContinue
  New-Item -ItemType Directory $upg | Out-Null
  Copy-Item $Fixture (Join-Path $upg "handyman3d.sqlite")
  # Business details (a setting kept beside the database) must survive the update too.
  [IO.File]::WriteAllText((Join-Path $upg "business.json"), '{"tradingName":"Upgrade Test Trading Name","phone":"0141 000 0000"}')
  $r0 = Invoke-App "old-version" $upg
  Assert-Equal "old-version" "schemaVersion" $r0.schemaVersion 12
  Assert-Equal "old-version" "customerCount" $r0.customerCount 2
}
$appData = Join-Path $env:APPDATA "uk.handyman3d.designer"
if ($OldInstaller) {
  # The installed app's own data folder, as a user's would be: the update must back it up first.
  New-Item -ItemType Directory $appData -Force | Out-Null
  if (-not (Test-Path (Join-Path $appData "handyman3d.sqlite"))) { Copy-Item $Fixture (Join-Path $appData "handyman3d.sqlite") }
  # An interrupted update: the new installer is stopped part-way, then run again.
  $pi = Start-Process $Installer -ArgumentList "/S" -PassThru
  Start-Sleep -Milliseconds 700
  if (-not $pi.HasExited) { Stop-Process -Id $pi.Id -Force; Write-Host "Interrupted the update part-way (as a failed update)" } else { Write-Host "The update finished before it could be interrupted" }
  Start-Sleep -Seconds 2
}
Write-Host "Installer: $(Split-Path $Installer -Leaf) ($([math]::Round((Get-Item $Installer).Length/1MB,1)) MB)"
$p = Start-Process $Installer -ArgumentList "/S" -Wait -PassThru
if ($p.ExitCode -ne 0) { throw "Installer exited with $($p.ExitCode)" }
$dir = Join-Path $env:LOCALAPPDATA "Handyman 3D Designer"
if (-not (Test-Path $dir)) { throw "Install folder not found: $dir" }
$script:exe = Get-ChildItem $dir -Filter *.exe | Where-Object { $_.Name -notlike "uninstall*" } | Select-Object -First 1
$exe = $script:exe
if (-not $exe) { throw "Installed app exe not found" }
$ver = (Get-Item $exe.FullName).VersionInfo
Write-Host "Exe: $($exe.Name)  ProductName: $($ver.ProductName)  FileVersion: $($ver.FileVersion)"
$lnk = Get-ChildItem "$env:APPDATA\Microsoft\Windows\Start Menu\Programs" -Recurse -Filter "*Handyman*" -ErrorAction SilentlyContinue
if (-not $lnk) { throw "No Start menu shortcut" }
Write-Host "Start menu: $($lnk.FullName -join ', ')"

# 1. Brand-new install: no data yet.
$fresh = Join-Path $tmp "h3d-fresh"
Remove-Item $fresh -Recurse -ErrorAction SilentlyContinue
$r = Invoke-App "fresh" $fresh
Assert-Equal "fresh" "schemaVersion" $r.schemaVersion 13
Assert-Equal "fresh" "customerCount" $r.customerCount 0
Assert-Equal "fresh" "backupFiles" $r.backupFiles 0
Assert-Equal "fresh" "productCount" $r.productCount $ExpectedProducts

# 2. A real database left by development build 1: must migrate, keep everything, and be backed up first.
$old = Join-Path $tmp "h3d-dev1"
Remove-Item $old -Recurse -ErrorAction SilentlyContinue
New-Item -ItemType Directory $old | Out-Null
Copy-Item $Fixture (Join-Path $old "handyman3d.sqlite")
$r = Invoke-App "migrate-dev1" $old
Assert-Equal "migrate-dev1" "schemaVersion" $r.schemaVersion 13
Assert-Equal "migrate-dev1" "customerCount" $r.customerCount 2
Assert-Equal "migrate-dev1" "projectCount" $r.projectCount 3
Assert-Equal "migrate-dev1" "productCount" $r.productCount $ExpectedProducts
Assert-Equal "migrate-dev1" "backupFiles" $r.backupFiles 1
$backup = Get-ChildItem (Join-Path $old "backups") -Filter *.sqlite | Select-Object -First 1
if ($backup.Length -ne (Get-Item $Fixture).Length) { throw "Backup size $($backup.Length) differs from the original $((Get-Item $Fixture).Length)" }
Write-Host "  ok  backup has the same size as the original database: $($backup.Name)"

# 3. Opening the migrated database again must not migrate or back up again.
$r = Invoke-App "reopen" $old
Assert-Equal "reopen" "schemaVersion" $r.schemaVersion 13
Assert-Equal "reopen" "projectCount" $r.projectCount 3
Assert-Equal "reopen" "backupFiles" $r.backupFiles 1

if ($OldInstaller) {
  # The database the old version used: migrated by this version, nothing lost, backed up first.
  $r = Invoke-App "upgraded" $upg
  Assert-Equal "upgraded" "schemaVersion" $r.schemaVersion 13
  Assert-Equal "upgraded" "customerCount" $r.customerCount 2
  Assert-Equal "upgraded" "projectCount" $r.projectCount 3
  if ($r.backupFiles -lt 2) { throw "[upgraded] expected a backup before each migration, found $($r.backupFiles)" }
  Write-Host "  ok  [upgraded] backups = $($r.backupFiles)"
  $nv = (Get-Item $exe.FullName).VersionInfo.FileVersion
  Assert-Equal "upgraded" "businessName" $r.businessName "Upgrade Test Trading Name"
  if (-not $nv.StartsWith("0.3.3")) { throw "[upgraded] installed version is $nv, expected 0.3.3" }
  Write-Host "  ok  [upgraded] installed version = $nv"
  # The installer backed up the installed app's database before updating.
  $bk = Join-Path $appData "backups\before-update-to-$nv.sqlite"
  if (-not (Test-Path $bk)) { $bk = Get-ChildItem (Join-Path $appData "backups") -Filter "before-update-to-*.sqlite" -ErrorAction SilentlyContinue | Select-Object -First 1 }
  if (-not $bk) { throw "[upgraded] no database backup was made by the installer" }
  Write-Host "  ok  [upgraded] installer backup: $bk"
  Assert-Equal "upgraded" "database kept" (Test-Path (Join-Path $appData "handyman3d.sqlite")) $true
  # One installed program in Windows (one uninstall entry), one Start menu shortcut, no leftovers.
  $entries = @(Get-ChildItem "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall" | ForEach-Object { Get-ItemProperty $_.PSPath } | Where-Object { $_.DisplayName -like "Handyman 3D Designer*" })
  Assert-Equal "upgraded" "uninstall entries" $entries.Count 1
  Assert-Equal "upgraded" "registered version" $entries[0].DisplayVersion $nv.Substring(0, 5)
  $lnks = @(Get-ChildItem "$env:APPDATA\Microsoft\Windows\Start Menu\Programs" -Recurse -Filter "Handyman 3D Designer*.lnk" -ErrorAction SilentlyContinue)
  Assert-Equal "upgraded" "Start menu shortcuts" $lnks.Count 1
  $exes = @(Get-ChildItem $dir -Filter *.exe | Where-Object { $_.Name -notlike "uninstall*" })
  Assert-Equal "upgraded" "program files" $exes.Count 1
  Assert-Equal "upgraded" "previous copy removed" (Test-Path (Join-Path $dir "previous-version.exe.bak")) $false
  Write-Host "UPGRADE FROM 0.3.2 PASSED"
}

# 4. Uninstall removes the program but leaves user data alone.
$un = Join-Path $dir "uninstall.exe"
if (-not (Test-Path $un)) { throw "uninstall.exe not found" }
Start-Process $un -ArgumentList "/S" -Wait
$gone = $false
for ($i = 0; $i -lt 20 -and -not $gone; $i++) { Start-Sleep -Seconds 1; $gone = -not (Test-Path $exe.FullName) }
Assert-Equal "uninstall" "program removed" $gone $true
Assert-Equal "uninstall" "user data kept" (Test-Path (Join-Path $old "handyman3d.sqlite")) $true
if ($OldInstaller) { Assert-Equal "uninstall" "app data folder kept" (Test-Path (Join-Path $appData "handyman3d.sqlite")) $true }
$left = @(Get-ChildItem "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall" | ForEach-Object { Get-ItemProperty $_.PSPath } | Where-Object { $_.DisplayName -like "Handyman 3D Designer*" })
Assert-Equal "uninstall" "uninstall entries left" $left.Count 0
Write-Host "SMOKE TEST PASSED"
