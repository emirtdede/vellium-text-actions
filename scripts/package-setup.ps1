[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [ValidateSet("x64", "arm64")]
    [string] $Architecture,
    [Parameter(Mandatory)]
    [string] $Binary,
    [string] $SetupStub = "",
    [string] $Destination = ""
)

$ErrorActionPreference = "Stop"
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$sourceExe = (Resolve-Path -LiteralPath $Binary).Path

# Read version from Cargo.toml
$cargoToml = Get-Content -LiteralPath (Join-Path $repoRoot "Cargo.toml") -Raw
if ($cargoToml -notmatch '(?m)^version\s*=\s*"([^"]+)"') {
    throw "Could not read version from Cargo.toml."
}
$version = $Matches[1]

# Locate or build the pure-Rust setup bootstrapper stub for the requested architecture
if ([string]::IsNullOrWhiteSpace($SetupStub)) {
    $rustTarget = if ($Architecture -eq "arm64") { "aarch64-pc-windows-msvc" } else { "x86_64-pc-windows-msvc" }
    Push-Location $repoRoot
    try {
        cargo build --release --locked --bin setup --target $rustTarget
        if ($LASTEXITCODE -ne 0) { throw "Failed to build setup stub binary for $rustTarget." }
    } finally {
        Pop-Location
    }
    $SetupStub = Join-Path $repoRoot "target\$rustTarget\release\setup.exe"
}
$stubPath = (Resolve-Path -LiteralPath $SetupStub).Path

# Verify PE architecture of both main binary and setup stub
$expectedMachine = if ($Architecture -eq "arm64") { 0xAA64 } else { 0x8664 }
foreach ($pePath in @($sourceExe, $stubPath)) {
    $bytes = [IO.File]::ReadAllBytes($pePath)
    $peOffset = [BitConverter]::ToInt32($bytes, 0x3c)
    $machine = [BitConverter]::ToUInt16($bytes, $peOffset + 4)
    if ([BitConverter]::ToUInt32($bytes, $peOffset) -ne 0x4550 -or $machine -ne $expectedMachine) {
        throw "PE architecture mismatch for $pePath (expected $Architecture)."
    }
}

# Resolve canonical V-24 build/<slug>/ destination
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

# Build locales.pak into a temporary file
$tempWork = Join-Path ([IO.Path]::GetTempPath()) ("vta-setup-pack-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $tempWork -Force | Out-Null

try {
    $pakPath = Join-Path $tempWork "locales.pak"
    & (Join-Path $PSScriptRoot "build-locales-pak.ps1") -LocalesDir (Join-Path $repoRoot "locales") -OutputPath $pakPath | Out-Null
    if (-not (Test-Path -LiteralPath $pakPath) -or (Get-Item -LiteralPath $pakPath).Length -lt 1024) {
        throw "Failed to build locales.pak."
    }

    $entries = [System.Collections.Generic.List[object]]::new()
    $entries.Add(@{ Name = "Vellium Text Actions.exe"; Path = $sourceExe })
    $entries.Add(@{ Name = "locales.pak"; Path = $pakPath })
    foreach ($doc in @("README.md", "LICENSE", "NOTICE", "PRIVACY.md", "SECURITY.md", "THIRD_PARTY_NOTICES.txt")) {
        $docPath = Join-Path $repoRoot $doc
        if (Test-Path -LiteralPath $docPath) {
            $entries.Add(@{ Name = $doc; Path = $docPath })
        }
    }

    $outName = "VelliumTextActions_Setup_${version}_${Architecture}.exe"
    $outPath = Join-Path $destDir $outName

    $stubBytes = [IO.File]::ReadAllBytes($stubPath)
    $magic = [Text.Encoding]::ASCII.GetBytes("VTASETUP")

    $ms = New-Object IO.MemoryStream
    $bw = New-Object IO.BinaryWriter($ms)
    try {
        # Write stub binary
        $bw.Write($stubBytes)
        [uint64]$payloadOffset = [uint64]$ms.Position

        # Write payload header: MAGIC + u32 file count
        $bw.Write($magic)
        $bw.Write([uint32]$entries.Count)

        foreach ($entry in $entries) {
            $nameBytes = [Text.Encoding]::UTF8.GetBytes([string]$entry.Name)
            $rawBytes = [IO.File]::ReadAllBytes([string]$entry.Path)

            $compStream = New-Object IO.MemoryStream
            $deflate = New-Object IO.Compression.DeflateStream($compStream, [IO.Compression.CompressionLevel]::Optimal, $true)
            $deflate.Write($rawBytes, 0, $rawBytes.Length)
            $deflate.Close()
            $compBytes = $compStream.ToArray()
            $compStream.Dispose()

            $bw.Write([uint16]$nameBytes.Length)
            $bw.Write($nameBytes)
            $bw.Write([uint32]$compBytes.Length)
            $bw.Write([uint32]$rawBytes.Length)
            $bw.Write($compBytes)
        }

        # Pad inside payload tail so (total file size) is 8-byte aligned for Authenticode signing
        $padLen = [int]((8 - (([int64]$ms.Position + 16) % 8)) % 8)
        if ($padLen -gt 0) {
            $bw.Write((New-Object byte[] $padLen))
        }

        # Write 16-byte footer: u64 payloadOffset + MAGIC
        $bw.Write($payloadOffset)
        $bw.Write($magic)
        $bw.Flush()

        [IO.File]::WriteAllBytes($outPath, $ms.ToArray())
    } finally {
        $bw.Dispose()
        $ms.Dispose()
    }

    $sha = (Get-FileHash -LiteralPath $outPath -Algorithm SHA256).Hash.ToLowerInvariant()
    "$sha  $outName" | Set-Content -LiteralPath "$outPath.sha256" -Encoding ascii
    Write-Output "SETUP_EXE=$outPath"
    Write-Output ("SETUP_SIZE_MB=" + [math]::Round((Get-Item -LiteralPath $outPath).Length / 1MB, 2))
    Write-Output "SETUP_SHA256=$sha"
} finally {
    if (Test-Path -LiteralPath $tempWork) {
        Remove-Item -LiteralPath $tempWork -Recurse -Force -ErrorAction SilentlyContinue
    }
}
