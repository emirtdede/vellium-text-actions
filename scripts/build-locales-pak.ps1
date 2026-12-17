[CmdletBinding()]
param(
    [string] $LocalesDir = (Join-Path $PSScriptRoot "../locales"),
    [Parameter(Mandatory)]
    [string] $OutputPath
)

$ErrorActionPreference = "Stop"
$srcDir = (Resolve-Path -LiteralPath $LocalesDir).Path
$ftlFiles = @(Get-ChildItem -LiteralPath $srcDir -Filter "*.ftl" -File | Sort-Object Name)
if ($ftlFiles.Count -ne 73) {
    throw "Expected exactly 73 FTL locale files in $srcDir, found $($ftlFiles.Count)."
}

# Standard IEEE 802.3 CRC-32 lookup table (polynomial 0xEDB88320 = 3988292384).
# Uses [uint64] literals so Windows PowerShell 5.1 never sign-extends 32-bit hex values.
[uint64]$crcPoly = 3988292384
[uint64]$crcMask = 4294967295
$crcTable = New-Object uint64[] 256
for ($i = 0; $i -lt 256; $i++) {
    [uint64]$c = [uint64]$i
    for ($k = 0; $k -lt 8; $k++) {
        if (($c -band 1) -ne 0) {
            $c = $crcPoly -bxor ($c -shr 1)
        } else {
            $c = $c -shr 1
        }
    }
    $crcTable[$i] = $c -band $crcMask
}

function Get-Crc32([byte[]]$bytes) {
    [uint64]$crc = $crcMask
    for ($idx = 0; $idx -lt $bytes.Length; $idx++) {
        [uint64]$b = [uint64]$bytes[$idx]
        $crc = ($crcTable[($crc -bxor $b) -band 255] -bxor ($crc -shr 8)) -band $crcMask
    }
    return [uint32](($crc -bxor $crcMask) -band $crcMask)
}

$entries = New-Object System.Collections.Generic.List[object]
$totalRaw = [int64]0
$totalComp = [int64]0

foreach ($file in $ftlFiles) {
    $tag = $file.BaseName
    $tagBytes = [System.Text.Encoding]::ASCII.GetBytes($tag)
    if ($tagBytes.Length -eq 0 -or $tagBytes.Length -gt 15) {
        throw "Locale tag '$tag' exceeds VLPK 15-byte ASCII limit."
    }
    $raw = [IO.File]::ReadAllBytes($file.FullName)
    if ($raw.Length -eq 0 -or $raw.Length -gt 262144) {
        throw "Locale file '$($file.Name)' size $($raw.Length) out of allowed bounds."
    }
    $crc = Get-Crc32 $raw
    $ms = New-Object System.IO.MemoryStream
    try {
        $ds = New-Object System.IO.Compression.DeflateStream(
            $ms,
            [System.IO.Compression.CompressionLevel]::Optimal,
            $true
        )
        try {
            $ds.Write($raw, 0, $raw.Length)
        } finally {
            $ds.Dispose()
        }
        $comp = $ms.ToArray()
    } finally {
        $ms.Dispose()
    }
    $totalRaw += $raw.Length
    $totalComp += $comp.Length
    $entries.Add([pscustomobject]@{
        Tag = $tag
        TagBytes = $tagBytes
        RawLen = [uint32]$raw.Length
        CompBytes = $comp
        Crc32 = $crc
    })
}

$outFull = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputPath)
$outParent = Split-Path -Parent $outFull
if ($outParent -and -not (Test-Path -LiteralPath $outParent)) {
    New-Item -ItemType Directory -Path $outParent -Force | Out-Null
}

$headerSize = 12
$indexEntrySize = 32
$dataOffset = [uint32]($headerSize + ($entries.Count * $indexEntrySize))

$fs = [IO.File]::Open($outFull, [IO.FileMode]::Create, [IO.FileAccess]::Write, [IO.FileShare]::None)
try {
    $bw = New-Object System.IO.BinaryWriter($fs)
    try {
        # Header: magic "VLPK", version 1u16, count u16, reserved 0u32
        $bw.Write([byte[]]@(0x56, 0x4C, 0x50, 0x4B))
        $bw.Write([uint16]1)
        $bw.Write([uint16]$entries.Count)
        $bw.Write([uint32]0)

        # Index table (32 bytes per entry)
        $cursor = $dataOffset
        foreach ($e in $entries) {
            $bw.Write([byte]$e.TagBytes.Length)
            $padded = New-Object byte[] 15
            [Array]::Copy($e.TagBytes, 0, $padded, 0, $e.TagBytes.Length)
            $bw.Write($padded)
            $bw.Write([uint32]$cursor)
            $bw.Write([uint32]$e.CompBytes.Length)
            $bw.Write([uint32]$e.RawLen)
            $bw.Write([uint32]$e.Crc32)
            $cursor = [uint32]($cursor + $e.CompBytes.Length)
        }

        # Independently DEFLATE-compressed locale payloads (O(1) lazy single-locale seek)
        foreach ($e in $entries) {
            $bw.Write($e.CompBytes)
        }
    } finally {
        $bw.Dispose()
    }
} finally {
    $fs.Dispose()
}

$pakInfo = Get-Item -LiteralPath $outFull
$pakHash = (Get-FileHash -LiteralPath $outFull -Algorithm SHA256).Hash.ToLowerInvariant()
$savings = [Math]::Round((1.0 - ($pakInfo.Length / [double]$totalRaw)) * 100.0, 1)
Write-Output ("LOCALES_PAK={0}" -f $outFull)
Write-Output ("LOCALES_COUNT={0}" -f $entries.Count)
Write-Output ("LOCALES_RAW_BYTES={0}" -f $totalRaw)
Write-Output ("LOCALES_PAK_BYTES={0}" -f $pakInfo.Length)
Write-Output ("LOCALES_SAVINGS_PCT={0}" -f $savings)
Write-Output ("LOCALES_PAK_SHA256={0}" -f $pakHash)
