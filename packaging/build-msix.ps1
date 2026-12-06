<#
  Builds the MSIX package. Run on Windows with Rust (msvc) and a Windows SDK installed.

    # For the Store, with the three values from Partner Center > Product identity:
    ./packaging/build-msix.ps1 -IdentityName "..." -Publisher "CN=..." -PublisherDisplayName "..."

    # For trying on this PC: signed with a self-made certificate.
    ./packaging/build-msix.ps1 -TestSign

  Nothing is uploaded. The Store signs the package itself.
#>
param(
  [string]$IdentityName = "MuslimSalat.Test",
  [string]$Publisher = "CN=MuslimSalat Test",
  [string]$PublisherDisplayName = "MuslimSalat Test",
  [ValidateSet("x64", "arm64")][string[]]$Arch = @("x64"),
  [switch]$TestSign
)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

function Find-Tool($name) {
  $found = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\$name" -ErrorAction SilentlyContinue |
    Sort-Object FullName | Select-Object -Last 1
  if (-not $found) { throw "$name not found: install the Windows SDK" }
  $found.FullName
}
$makeappx = Find-Tool "makeappx.exe"
$makepri = Find-Tool "makepri.exe"
$version = (Select-String -Path "$root\Cargo.toml" -Pattern '^version = "([^"]+)"').Matches[0].Groups[1].Value
$targets = @{ x64 = "x86_64-pc-windows-msvc"; arm64 = "aarch64-pc-windows-msvc" }
$dist = "$root\dist"
New-Item -ItemType Directory -Force $dist | Out-Null

foreach ($a in $Arch) {
  $target = $targets[$a]
  cargo build --release --target $target -p muslimsalat
  if ($LASTEXITCODE -ne 0) { throw "the build failed" }

  $layout = "$dist\layout-$a"
  if (Test-Path $layout) { Remove-Item -Recurse -Force $layout }
  New-Item -ItemType Directory -Force "$layout\Assets" | Out-Null
  Copy-Item "$root\target\$target\release\MuslimSalat.exe" $layout
  Copy-Item "$root\packaging\Assets\*.png" "$layout\Assets"
  Copy-Item "$root\assets\audio\takbir.mp3" "$layout\Assets"

  $manifest = (Get-Content -Raw "$root\packaging\AppxManifest.xml").
    Replace("{IDENTITY_NAME}", $IdentityName).Replace("{PUBLISHER}", $Publisher).
    Replace("{PUBLISHER_DISPLAY_NAME}", $PublisherDisplayName).Replace("{VERSION}", $version).Replace("{ARCH}", $a)
  Set-Content -Encoding utf8 "$layout\AppxManifest.xml" $manifest

  Push-Location $layout
  & $makepri createconfig /cf "$dist\priconfig.xml" /dq en-US /o | Out-Null
  & $makepri new /pr . /cf "$dist\priconfig.xml" /mn AppxManifest.xml /of resources.pri /o | Out-Null
  if ($LASTEXITCODE -ne 0) { throw "makepri failed" }
  Pop-Location

  $package = "$dist\MuslimSalat_${version}_$a.msix"
  & $makeappx pack /d $layout /p $package /o
  if ($LASTEXITCODE -ne 0) { throw "makeappx failed" }

  if ($TestSign) {
    $signtool = Find-Tool "signtool.exe"
    $cert = Get-ChildItem Cert:\CurrentUser\My | Where-Object Subject -eq $Publisher | Select-Object -First 1
    if (-not $cert) {
      $cert = New-SelfSignedCertificate -Type Custom -Subject $Publisher -KeyUsage DigitalSignature `
        -CertStoreLocation Cert:\CurrentUser\My -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}")
    }
    & $signtool sign /fd SHA256 /sha1 $cert.Thumbprint $package
    Export-Certificate -Cert $cert -FilePath "$dist\test-certificate.cer" | Out-Null
    Write-Host "To install: trust dist\test-certificate.cer (Local Machine > Trusted People, as administrator), then open the .msix."
  }
  Write-Host "Built $package"
}
