[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [ValidateSet("x64", "arm64")]
    [string] $Architecture,
    [Parameter(Mandatory)]
    [string] $Binary,
    [string] $Destination = "",
    [switch] $KeepFolder
)

$ErrorActionPreference = "Stop"
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$source = (Resolve-Path -LiteralPath $Binary).Path
$binaryBytes = [IO.File]::ReadAllBytes($source)
$peOffset = [BitConverter]::ToInt32($binaryBytes, 0x3c)
$machine = [BitConverter]::ToUInt16($binaryBytes, $peOffset + 4)
$expected = if ($Architecture -eq "arm64") { 0xAA64 } else { 0x8664 }
if ([BitConverter]::ToUInt32($binaryBytes, $peOffset) -ne 0x4550 -or $machine -ne $expected) {
    throw "The binary is not a PE executable for $Architecture."
}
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
$folder = Join-Path $destDir "Vellium Text Actions $Architecture"
if (Test-Path $folder) { Remove-Item -Recurse -Force $folder }
New-Item -ItemType Directory -Path $folder -Force | Out-Null
$exe = Join-Path $folder "Vellium Text Actions.exe"
Copy-Item -LiteralPath $source -Destination $exe -Force
foreach ($name in @("README.md", "LICENSE", "NOTICE", "PRIVACY.md", "SECURITY.md", "THIRD_PARTY_NOTICES.txt")) {
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot "../$name") -Destination $folder -Force
}
$localesSrc = Join-Path $PSScriptRoot "../locales"
$pakScript = Join-Path $PSScriptRoot "build-locales-pak.ps1"
if (-not (Test-Path -LiteralPath $localesSrc)) { throw "Missing locales directory: $localesSrc" }
if (-not (Test-Path -LiteralPath $pakScript)) { throw "Missing locale packer script: $pakScript" }
$pakDst = Join-Path $folder "locales.pak"
& $pakScript -LocalesDir $localesSrc -OutputPath $pakDst | Out-Null
if (-not (Test-Path -LiteralPath $pakDst) -or (Get-Item -LiteralPath $pakDst).Length -lt 1024) {
    throw "Failed to build indexed locales.pak bundle."
}

Push-Location (Join-Path $PSScriptRoot "..")
try {
    $metadata = cargo metadata --locked --format-version 1 | ConvertFrom-Json
    if ($LASTEXITCODE) { throw "Cargo metadata failed." }
} finally {
    Pop-Location
}
$references = @{}
$components = foreach ($item in $metadata.packages) {
    $ref = "pkg:cargo/{0}@{1}" -f $item.name, $item.version
    $references[$item.id] = $ref
    $component = [ordered]@{ type = "library"; "bom-ref" = $ref; name = $item.name; version = $item.version; purl = $ref }
    if ($item.license) {
        $component.licenses = @(@{ expression = $item.license })
    }
    if ($item.id -eq $metadata.resolve.root) {
        $component.type = "application"
    }
    [pscustomobject] $component
}
$dependencies = foreach ($node in $metadata.resolve.nodes) {
    [ordered]@{ ref = $references[$node.id]; dependsOn = @($node.dependencies | ForEach-Object { $references[$_] }) }
}
$sbom = [ordered]@{
    bomFormat = "CycloneDX"
    specVersion = "1.5"
    version = 1
    metadata = @{ component = $components | Where-Object { $_.type -eq "application" } }
    components = @($components | Where-Object { $_.type -ne "application" })
    dependencies = @($dependencies)
}
$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
[IO.File]::WriteAllText((Join-Path $folder "portable.mode"), "Vellium Text Actions portable mode marker`n", $utf8NoBom)
$sbomJson = $sbom | ConvertTo-Json -Depth 8
[IO.File]::WriteAllText((Join-Path $folder "sbom.cdx.json"), $sbomJson, $utf8NoBom)
$binaryHash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
$pakHash = (Get-FileHash -LiteralPath $pakDst -Algorithm SHA256).Hash.ToLowerInvariant()
@(
    "$binaryHash  Vellium Text Actions.exe"
    "$pakHash  locales.pak"
) | Set-Content -LiteralPath (Join-Path $folder "SHA256SUMS.txt") -Encoding ascii
$zip = Join-Path $destDir "Vellium Text Actions $Architecture.zip"
Compress-Archive -LiteralPath $folder -DestinationPath $zip -Force
$zipHash = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant()
"$zipHash  Vellium Text Actions $Architecture.zip" | Set-Content -LiteralPath "$zip.sha256" -Encoding ascii
if (-not $KeepFolder -and (Test-Path -LiteralPath $folder)) {
    Remove-Item -LiteralPath $folder -Recurse -Force
}
Write-Output "PORTABLE_ZIP=$zip"
Write-Output "PORTABLE_SHA256=$zipHash"
