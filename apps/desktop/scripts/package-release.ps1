#Requires -Version 7.0
[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [string] $Exe,

    [Parameter(Mandatory)]
    [string] $Version,

    [Parameter(Mandatory)]
    [string] $OutputDirectory
)

$ErrorActionPreference = 'Stop'

# Numeric identifiers cannot have leading zeros; other prerelease identifiers can.
$number = '(?:0|[1-9][0-9]*)'
$identifier = "(?:$number|[0-9A-Za-z-]*[A-Za-z-][0-9A-Za-z-]*)"
if ($Version -cnotmatch "\A$number\.$number\.$number(?:-$identifier(?:\.$identifier)*)?\z") {
    throw 'Version must be SemVer (for example, 0.1.0 or 0.1.0-rc.1), without build metadata.'
}

$exePath = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Exe)
$fonts = Join-Path $PSScriptRoot '../assets/fonts'
$packageFiles = [ordered]@{
    'flagg-desktop.exe' = $exePath
    'Inter-OFL.txt'     = Join-Path $fonts 'Inter-OFL.txt'
}
foreach ($path in $packageFiles.Values) {
    if (-not [IO.File]::Exists($path)) {
        throw "Required file not found: $path"
    }
}

$outputPath = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)
[void] [IO.Directory]::CreateDirectory($outputPath)
if ([IO.Directory]::GetFileSystemEntries($outputPath).Length -ne 0) {
    throw "Output directory must be empty: $outputPath"
}

$zipName = 'flagg-desktop-windows-x64.zip'
$sumsName = 'SHA256SUMS.txt'
$utf8 = [Text.UTF8Encoding]::new($false)
$stage = [IO.Path]::Combine([IO.Path]::GetTempPath(), [IO.Path]::GetRandomFileName())
[void] [IO.Directory]::CreateDirectory($stage)
try {
    $quickStart = @"
Flagg Desktop $Version - Quick Start (Windows 11 x64)

Extract the ZIP and run flagg-desktop.exe. The app is portable and unsigned;
Windows may warn about it. Verify the release source and compare the ZIP's
SHA-256 hash with SHA256SUMS.txt before running the app.

Select Sign in on Flagg website. In your browser, sign in with Google and
choose Connect Windows app. Return to Flagg when the browser confirms.
Pass purchases and receipts are managed on the website.

This is an internal Windows desktop preview. Relay forwarding requires a
separately installed Windows routing service and signed driver. This ZIP
contains the desktop app, which can use your direct connection on its own.

Use the default Flagg service endpoints unless your operator provides trusted
HTTPS overrides. Remove FLAGG_FRAME for normal use: a frame selected through
that variable is a design state, not evidence of an active route.
"@
    $quickStartPath = Join-Path $stage 'Quick Start.txt'
    [IO.File]::WriteAllText($quickStartPath, ($quickStart -replace '\r\n', "`n") + "`n", $utf8)
    $packageFiles['Quick Start.txt'] = $quickStartPath

    $zipPath = Join-Path $stage $zipName
    $zip = [IO.Compression.ZipFile]::Open($zipPath, [IO.Compression.ZipArchiveMode]::Create)
    try {
        foreach ($file in $packageFiles.GetEnumerator()) {
            [void] [IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
                $zip, $file.Value, $file.Key, [IO.Compression.CompressionLevel]::Optimal)
        }
    }
    finally {
        $zip.Dispose()
    }

    $hash = (Get-FileHash -LiteralPath $zipPath -Algorithm SHA256).Hash.ToLowerInvariant()
    $sumsPath = Join-Path $stage $sumsName
    [IO.File]::WriteAllText($sumsPath, "$hash  $zipName`n", $utf8)

    # Publish only completed files. File.Move refuses to replace an existing file.
    $publishedZip = Join-Path $outputPath $zipName
    [IO.File]::Move($zipPath, $publishedZip)
    try {
        [IO.File]::Move($sumsPath, (Join-Path $outputPath $sumsName))
    }
    catch {
        [IO.File]::Delete($publishedZip)
        throw
    }
}
finally {
    [IO.Directory]::Delete($stage, $true)
}
