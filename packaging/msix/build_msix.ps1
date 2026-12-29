param(
    [switch]$SkipBuild,
    [string]$Version = "1.0.0.0",
    [string]$Publisher = "CN=DFBB08CE-EBCC-4045-96A4-05CEDB00F2BD"
)

$ErrorActionPreference = "Stop"

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$MsixDir = $PSScriptRoot
$StagingDir = Join-Path $MsixDir "staging"
$DistDir = Join-Path $RepoRoot "dist"
$ManifestSrc = Join-Path $MsixDir "AppxManifest.xml"
$AssetsSrc = Join-Path $MsixDir "Assets"
$ManualsSrc = Join-Path $RepoRoot "manuals"

# Resolve Cargo's actual target_directory (respects CARGO_TARGET_DIR / .cargo/config.toml)
Push-Location $RepoRoot
try {
    $metaJson = & cargo metadata --no-deps --format-version 1
    if ($LASTEXITCODE -ne 0) { throw "cargo metadata failed" }
    $CargoTargetDir = ($metaJson | ConvertFrom-Json).target_directory
} finally {
    Pop-Location
}
$ExePath = Join-Path $CargoTargetDir "release\micosim5186.exe"

# 1. Locate Windows 10/11 SDK tools (makeappx.exe, signtool.exe, makepri.exe)
$KitBinRoot = "C:\Program Files (x86)\Windows Kits\10\bin"
$SdkX64 = $null
if (Test-Path $KitBinRoot) {
    $candidates = Get-ChildItem $KitBinRoot -Directory |
        Where-Object { $_.Name -match '^\d+\.\d+\.\d+\.\d+$' } |
        Sort-Object { [version]$_.Name } -Descending
    foreach ($dir in $candidates) {
        $x64 = Join-Path $dir.FullName "x64"
        if ((Test-Path (Join-Path $x64 "makeappx.exe")) -and (Test-Path (Join-Path $x64 "signtool.exe"))) {
            $SdkX64 = $x64
            break
        }
    }
}
if (-not $SdkX64) {
    throw "Windows 10/11 SDK (makeappx.exe & signtool.exe) not found under $KitBinRoot"
}

$MakeAppx = Join-Path $SdkX64 "makeappx.exe"
$SignTool = Join-Path $SdkX64 "signtool.exe"
$MakePri = Join-Path $SdkX64 "makepri.exe"
Write-Host "Using Windows SDK tools: $SdkX64"

# 2. Build release binary
if (-not $SkipBuild) {
    Write-Host "Building micosim5186 (release)..."
    Push-Location $RepoRoot
    try {
        & cargo build --release
        if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed with exit code $LASTEXITCODE" }
    } finally {
        Pop-Location
    }
}

if (-not (Test-Path $ExePath)) {
    throw "Release binary not found at $ExePath"
}
if (-not (Test-Path $AssetsSrc)) {
    throw "MSIX Assets folder not found at $AssetsSrc"
}

# 3. Prepare clean staging directory
if (Test-Path $StagingDir) {
    Remove-Item $StagingDir -Recurse -Force
}
New-Item -ItemType Directory -Path $StagingDir | Out-Null
New-Item -ItemType Directory -Path (Join-Path $StagingDir "Assets") | Out-Null
New-Item -ItemType Directory -Path (Join-Path $StagingDir "manuals") | Out-Null
New-Item -ItemType Directory -Path $DistDir -Force | Out-Null

# Copy executable, manifest, and visual assets
Copy-Item $ExePath (Join-Path $StagingDir "micosim5186.exe") -Force
Copy-Item (Join-Path $AssetsSrc "*.png") (Join-Path $StagingDir "Assets") -Force

# Write staged manifest (applying Version & Publisher overrides with word boundaries, UTF-8 without BOM)
$manifestXml = Get-Content $ManifestSrc -Raw
$manifestXml = $manifestXml -creplace '\bVersion="[^"]+"', "Version=`"$Version`""
$manifestXml = $manifestXml -creplace '\bPublisher="[^"]+"', "Publisher=`"$Publisher`""
[System.IO.File]::WriteAllText((Join-Path $StagingDir "AppxManifest.xml"), $manifestXml, [System.Text.UTF8Encoding]::new($false))

# Copy any external PDFs in manuals/ (5 official manuals are also bundled inside the binary)
if (Test-Path $ManualsSrc) {
    Get-ChildItem $ManualsSrc -File -ErrorAction SilentlyContinue | ForEach-Object {
        Copy-Item $_.FullName (Join-Path $StagingDir "manuals\$($_.Name)") -Force
    }
}
# Ensure manuals/ folder is preserved in MSIX even if no extra external PDFs exist
$manualsNote = Join-Path $StagingDir "manuals\README.txt"
if (-not (Test-Path $manualsNote)) {
    Set-Content -Path $manualsNote -Encoding UTF8 -Value @"
MicoSIM5186 Official Manuals Directory
======================================
All 5 official AAUB / MIDAS MDA-8051 & MDA-8086 lab manuals are bundled inside MicoSIM5186.
Any additional .pdf lab manuals placed in this folder (or opened via the in-app PDF viewer)
are automatically discovered by MicoSIM5186.
"@
}

# Generate resources.pri so Windows resolves scale-200 and unplated taskbar icons cleanly
if (Test-Path $MakePri) {
    $priCfg = Join-Path $MsixDir "priconfig.xml"
    & $MakePri createconfig /cf $priCfg /dq en-US /o | Out-Null
    if ($LASTEXITCODE -eq 0) {
        & $MakePri new /pr $StagingDir /cf $priCfg /mn (Join-Path $StagingDir "AppxManifest.xml") /of (Join-Path $StagingDir "resources.pri") /o | Out-Null
        if ($LASTEXITCODE -ne 0) {
            Write-Warning "makepri.exe returned exit code $LASTEXITCODE; continuing without resources.pri"
            Remove-Item (Join-Path $StagingDir "resources.pri") -ErrorAction SilentlyContinue
        }
    }
    Remove-Item $priCfg -ErrorAction SilentlyContinue
}

# 4. Pack unsigned Microsoft Store MSIX
$StoreMsix = Join-Path $DistDir "MicoSIM5186_${Version}_x64_Store.msix"
$SideloadMsix = Join-Path $DistDir "MicoSIM5186_${Version}_x64_Sideload.msix"
$CertCer = Join-Path $DistDir "MicoSIM5186_TestCert.cer"
$CertPfx = Join-Path $MsixDir "MicoSIM5186_TestCert.pfx"

Write-Host "Packing Store MSIX: $StoreMsix"
& $MakeAppx pack /d $StagingDir /p $StoreMsix /o
if ($LASTEXITCODE -ne 0) { throw "makeappx pack failed with exit code $LASTEXITCODE" }

# 5. Create / reuse self-signed test certificate & sign Sideload MSIX
Copy-Item $StoreMsix $SideloadMsix -Force

$cert = Get-ChildItem Cert:\CurrentUser\My |
    Where-Object { $_.Subject -eq $Publisher -and $_.EnhancedKeyUsageList.ObjectId -contains "1.3.6.1.5.5.7.3.3" } |
    Sort-Object NotAfter -Descending |
    Select-Object -First 1

if (-not $cert) {
    Write-Host "Creating self-signed code-signing certificate for $Publisher..."
    $cert = New-SelfSignedCertificate `
        -Type Custom `
        -Subject $Publisher `
        -KeyUsage DigitalSignature `
        -FriendlyName "MicoSIM5186 Local Sideloading Cert" `
        -CertStoreLocation "Cert:\CurrentUser\My" `
        -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}") `
        -NotAfter (Get-Date).AddYears(3)
}

Export-Certificate -Cert $cert -FilePath $CertCer -Force | Out-Null
$pfxPwd = ConvertTo-SecureString -String "MicoSIM5186Dev!" -Force -AsPlainText
Export-PfxCertificate -Cert $cert -FilePath $CertPfx -Password $pfxPwd -Force | Out-Null

Write-Host "Signing Sideload MSIX: $SideloadMsix"
& $SignTool sign /fd SHA256 /f $CertPfx /p "MicoSIM5186Dev!" $SideloadMsix
if ($LASTEXITCODE -ne 0) { throw "signtool sign failed with exit code $LASTEXITCODE" }

# 6. Write helper install script and README into dist/
Set-Content -Path (Join-Path $DistDir "Install_MicoSIM5186.ps1") -Encoding UTF8 -Value @"
# MicoSIM5186 Direct Sideload Installer (Windows 10/11)
# Run in an elevated PowerShell (Run as Administrator) once to trust the test certificate and install.
`$ErrorActionPreference = "Stop"
`$Dir = `$PSScriptRoot
`$Cert = Join-Path `$Dir "MicoSIM5186_TestCert.cer"
`$Msix = Join-Path `$Dir "MicoSIM5186_${Version}_x64_Sideload.msix"

Write-Host "Importing MicoSIM5186 test certificate into LocalMachine\TrustedPeople..."
Import-Certificate -FilePath `$Cert -CertStoreLocation Cert:\LocalMachine\TrustedPeople | Out-Null

Write-Host "Installing MicoSIM5186 MSIX..."
Add-AppxPackage -Path `$Msix
Write-Host "Done! Launch MicoSIM5186 from the Windows Start Menu."
"@

Set-Content -Path (Join-Path $DistDir "README_INSTALL.txt") -Encoding UTF8 -Value @"
MicoSIM5186 MSIX Distribution Packages
======================================

1. Microsoft Store Submission (Partner Center):
   - File: MicoSIM5186_${Version}_x64_Store.msix
   - Configured for Partner Center Identity:
       Name: NeoSparkX.MicroSim5186
       Publisher: $Publisher
       PublisherDisplayName: NeoSparkX
   - This package is intentionally unsigned; Microsoft Store signs it automatically upon submission.

2. Direct Student / Local Windows 10 & 11 Installation (Sideloading):
   - Files: MicoSIM5186_${Version}_x64_Sideload.msix + MicoSIM5186_TestCert.cer + Install_MicoSIM5186.ps1
   - Option A (One-step): Right-click Install_MicoSIM5186.ps1 -> Run with PowerShell (as Administrator).
   - Option B (Manual):
       1) Double-click MicoSIM5186_TestCert.cer -> Install Certificate -> Local Machine ->
          Place all certificates in the following store -> Trusted People -> Finish.
       2) Double-click MicoSIM5186_${Version}_x64_Sideload.msix -> Install.
"@

Write-Host ""
Write-Host "SUCCESS! MSIX packages built:"
Write-Host "  Store (unsigned): $StoreMsix"
Write-Host "  Sideload (signed): $SideloadMsix"
Write-Host "  Test Cert (.cer): $CertCer"
