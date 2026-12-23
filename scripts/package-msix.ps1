[CmdletBinding()]
param(
    [ValidateSet("x64", "arm64")]
    [string] $Architecture = "x64",
    [string] $Binary = "target\release\vellium-text-actions.exe",
    [string] $Version = "",
    [string] $Destination = "",
    [string] $PfxPath = "",
    [string] $PfxPassword = "",
    [string] $TimestampUrl = "",
    [switch] $KeepStage
)

$ErrorActionPreference = "Stop"
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$cargoToml = Get-Content -LiteralPath (Join-Path $repoRoot "Cargo.toml") -Raw
$cargoVersion = ""
if ($cargoToml -match '(?m)^version\s*=\s*"(\d+\.\d+\.\d+)"') {
    $cargoVersion = $Matches[1]
}
if ([string]::IsNullOrWhiteSpace($Version)) {
    if (-not $cargoVersion) {
        throw "Could not determine package version from Cargo.toml; pass -Version explicitly."
    }
    $Version = "$cargoVersion.0"
}
if ($Version -notmatch '^\d+\.\d+\.\d+\.\d+$') {
    throw "Invalid MSIX version '$Version'. Expected four-part numeric version (e.g. 1.0.0.0)."
}
if ($cargoVersion) {
    $expectedPrefix = "$cargoVersion."
    if (-not $Version.StartsWith($expectedPrefix)) {
        throw "MSIX version '$Version' does not match Cargo.toml package version '$cargoVersion'."
    }
}
$binInput = if ($PSBoundParameters.ContainsKey("Binary")) {
    $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Binary)
} else {
    Join-Path $repoRoot $Binary
}
$binPath = (Resolve-Path -LiteralPath $binInput).Path
$binaryBytes = [IO.File]::ReadAllBytes($binPath)
$peOffset = [BitConverter]::ToInt32($binaryBytes, 0x3c)
$machine = [BitConverter]::ToUInt16($binaryBytes, $peOffset + 4)
$expected = if ($Architecture -eq "arm64") { 0xAA64 } else { 0x8664 }
if ([BitConverter]::ToUInt32($binaryBytes, $peOffset) -ne 0x4550 -or $machine -ne $expected) {
    throw "The binary is not a PE executable for $Architecture."
}
$msixSrc = Join-Path $repoRoot "packaging\msix"
$assetsSrc = Join-Path $msixSrc "Assets"
$manifestSrc = Join-Path $msixSrc "AppxManifest.xml"

if (-not (Test-Path $manifestSrc)) { throw "Missing $manifestSrc" }
if (-not (Test-Path $assetsSrc)) { throw "Missing $assetsSrc" }

function Find-WindowsSdkTool {
    param([Parameter(Mandatory)][string] $ToolName)
    $kitsBin = "C:\Program Files (x86)\Windows Kits\10\bin"
    if (-not (Test-Path $kitsBin)) { return $null }
    $hostArch = if ($env:PROCESSOR_ARCHITECTURE -eq "ARM64") { "arm64" } else { "x64" }
    $candidates = Get-ChildItem $kitsBin -Recurse -Filter $ToolName -ErrorAction SilentlyContinue |
        Where-Object { $_.FullName -match "\\(x64|arm64)\\" }
    if (-not $candidates) { return $null }
    $ranked = $candidates | ForEach-Object {
        $ver = [version]"0.0.0.0"
        if ($_.FullName -match "\\(\d+\.\d+\.\d+\.\d+)\\") {
            [void][version]::TryParse($Matches[1], [ref]$ver)
        }
        $archRank = if ($_.FullName -match "\\$hostArch\\") { 1 } else { 0 }
        [pscustomobject]@{ File = $_; ArchRank = $archRank; Version = $ver }
    } | Sort-Object -Property @{ Expression = "ArchRank"; Descending = $true }, @{ Expression = "Version"; Descending = $true }
    return ($ranked | Select-Object -First 1).File
}

$makeAppx = Find-WindowsSdkTool "makeappx.exe"
if (-not $makeAppx) { throw "Windows SDK makeappx.exe not found." }
$makePri = Find-WindowsSdkTool "makepri.exe"
if (-not $makePri) { throw "Windows SDK makepri.exe not found." }

$destDir = if ($PSBoundParameters.ContainsKey("Destination") -and -not [string]::IsNullOrWhiteSpace($Destination)) {
    $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Destination)
} else {
    $openSourceBuild = Join-Path (Split-Path (Split-Path $repoRoot -Parent) -Parent) "build\$(Split-Path $repoRoot -Leaf)"
    if (Test-Path -LiteralPath (Split-Path $openSourceBuild -Parent)) {
        $openSourceBuild
    } else {
        Join-Path $repoRoot "dist"
    }
}
New-Item -ItemType Directory -Path $destDir -Force | Out-Null
$stageDir = Join-Path $destDir "msix-stage-$Architecture"
if (Test-Path $stageDir) { Remove-Item -Recurse -Force $stageDir }
New-Item -ItemType Directory -Path (Join-Path $stageDir "Assets") -Force | Out-Null

# Stage binary, docs, manifest, and PNG tile assets
Copy-Item -LiteralPath $binPath -Destination (Join-Path $stageDir "Vellium Text Actions.exe") -Force
foreach ($doc in @("README.md", "LICENSE", "NOTICE", "PRIVACY.md", "SECURITY.md", "THIRD_PARTY_NOTICES.txt")) {
    $p = Join-Path $repoRoot $doc
    if (Test-Path $p) { Copy-Item -LiteralPath $p -Destination $stageDir -Force }
}
Copy-Item -Path (Join-Path $assetsSrc "*.png") -Destination (Join-Path $stageDir "Assets") -Force
$localesSrc = Join-Path $repoRoot "locales"
$pakScript = Join-Path $PSScriptRoot "build-locales-pak.ps1"
if (-not (Test-Path -LiteralPath $localesSrc)) { throw "Missing locales directory: $localesSrc" }
if (-not (Test-Path -LiteralPath $pakScript)) { throw "Missing locale packer script: $pakScript" }
$pakDst = Join-Path $stageDir "locales.pak"
& $pakScript -LocalesDir $localesSrc -OutputPath $pakDst | Out-Null
if (-not (Test-Path -LiteralPath $pakDst) -or (Get-Item -LiteralPath $pakDst).Length -lt 1024) {
    throw "Failed to build indexed locales.pak bundle."
}

# Patch ONLY Package/Identity attributes via XML DOM so MinVersion/MaxVersionTested can never be corrupted.
$xml = New-Object System.Xml.XmlDocument
$xml.PreserveWhitespace = $true
$xml.Load($manifestSrc)
$identity = $xml.DocumentElement["Identity"]
if (-not $identity) { throw "AppxManifest.xml is missing <Identity>." }
$identity.SetAttribute("ProcessorArchitecture", $Architecture)
$identity.SetAttribute("Version", $Version)
$tdf = $xml.DocumentElement["Dependencies"]["TargetDeviceFamily"]
if (-not $tdf -or -not ($tdf.GetAttribute("MinVersion") -match '^10\.0\.\d+\.\d+$')) {
    throw "Invalid TargetDeviceFamily MinVersion in AppxManifest.xml."
}
$stageManifest = Join-Path $stageDir "AppxManifest.xml"
$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
$writer = New-Object System.IO.StreamWriter($stageManifest, $false, $utf8NoBom)
try {
    $xml.Save($writer)
} finally {
    $writer.Dispose()
}

# Build a SINGLE unified resources.pri for standalone MSIX by removing <packaging> (autoResourcePackage).
$priCfg = Join-Path $destDir "priconfig-$Architecture.xml"
& $makePri.FullName createconfig /cf $priCfg /dq en-US /o | Out-Null
if ($LASTEXITCODE -ne 0) { throw "makepri createconfig failed." }
$priXml = New-Object System.Xml.XmlDocument
$priXml.PreserveWhitespace = $true
$priXml.Load($priCfg)
$pkgNode = $priXml.DocumentElement["packaging"]
if ($pkgNode) {
    [void]$priXml.DocumentElement.RemoveChild($pkgNode)
}
$priWriter = New-Object System.IO.StreamWriter($priCfg, $false, $utf8NoBom)
try {
    $priXml.Save($priWriter)
} finally {
    $priWriter.Dispose()
}
& $makePri.FullName new /pr $stageDir /cf $priCfg /mn $stageManifest /of (Join-Path $stageDir "resources.pri") /o | Out-Null
if ($LASTEXITCODE -ne 0) { throw "makepri new failed." }
Remove-Item -LiteralPath $priCfg -Force -ErrorAction SilentlyContinue

# Verify zero split scale/language PRI files exist in the flat MSIX staging folder.
$strayPris = @(Get-ChildItem -LiteralPath $stageDir -Filter "resources.*.pri" -ErrorAction SilentlyContinue)
if ($strayPris.Count -gt 0) {
    throw ("Unexpected split PRI files generated: " + (($strayPris | ForEach-Object { $_.Name }) -join ", "))
}

$msixPath = Join-Path $destDir "VelliumTextActions_${Version}_${Architecture}.msix"
if (Test-Path $msixPath) { Remove-Item -LiteralPath $msixPath -Force }
& $makeAppx.FullName pack /d $stageDir /p $msixPath /o
if ($LASTEXITCODE -ne 0) { throw "makeappx pack failed." }

if (-not [string]::IsNullOrWhiteSpace($PfxPath)) {
    $resolvedPfx = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($PfxPath)
    if (-not (Test-Path -LiteralPath $resolvedPfx)) {
        throw "Signing certificate not found: $resolvedPfx"
    }
    $signTool = Find-WindowsSdkTool "signtool.exe"
    if (-not $signTool) { throw "signtool.exe not found for local signing." }
    # Do not pass /a alongside /f so local self-signed WACK test certificates sign cleanly.
    $effectivePassword = if ($PfxPassword) { $PfxPassword } elseif ($env:MSIX_PFX_PASSWORD) { $env:MSIX_PFX_PASSWORD } else { "" }
    $signArgs = @("sign", "/fd", "SHA256", "/f", $resolvedPfx)
    if ($effectivePassword) { $signArgs += @("/p", $effectivePassword) }
    if ($TimestampUrl) { $signArgs += @("/tr", $TimestampUrl, "/td", "SHA256") }
    $signArgs += $msixPath
    & $signTool.FullName @signArgs
    if ($LASTEXITCODE -ne 0) { throw "signtool failed." }
}

$hash = (Get-FileHash -LiteralPath $msixPath -Algorithm SHA256).Hash.ToLowerInvariant()
$leaf = Split-Path -Leaf $msixPath
"$hash  $leaf" | Set-Content -LiteralPath "$msixPath.sha256" -Encoding ascii
if (-not $KeepStage -and (Test-Path -LiteralPath $stageDir)) {
    Remove-Item -LiteralPath $stageDir -Recurse -Force
}
Write-Output "MSIX_PACKED=$msixPath"
Write-Output "MSIX_SHA256=$hash"
