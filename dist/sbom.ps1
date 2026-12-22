# Man toolchain - minimal SPDX 2.3 SBOM generator (L7p, spec ch.14 s18.8 #14)
#
# Input:  portable package manifest.json (has version/commit/files[].sha256)
# Output: sbom.spdx.json (UTF-8, no BOM)
#
# Honest boundaries:
#   - LICENSE is MITNC-1.0 (D92, 2026-12-21; MIT + NO CLAUDE); SPDX uses LicenseRef-MITNC-1.0.
#   - This is an SBOM, NOT a signature. 1.0 is unsigned by decision (D48).
#
# ASCII-only on purpose (Windows PowerShell 5.1 reads BOM-less .ps1 as ANSI).

param(
    [Parameter(Mandatory = $true)][string]$Manifest,
    [Parameter(Mandatory = $true)][string]$Out
)

$ErrorActionPreference = 'Stop'

if (-not (Test-Path $Manifest)) {
    throw "manifest not found: $Manifest"
}
$m = Get-Content $Manifest -Raw -Encoding UTF8 | ConvertFrom-Json

function Get-SpdxId([string]$path) {
    $safe = $path -replace '[^A-Za-z0-9.-]', '-'
    return "SPDXRef-File-$safe"
}

$fileEntries = @()
$relationships = @()
foreach ($f in $m.files) {
    $id = Get-SpdxId $f.path
    $fileEntries += [ordered]@{
        fileName           = $f.path
        SPDXID             = $id
        checksums          = @(@{ algorithm = 'SHA256'; checksumValue = $f.sha256 })
        licenseConcluded   = 'LicenseRef-MITNC-1.0'
        copyrightText      = 'Copyright (c) 2026 Man Language contributors'
        comment            = 'sha256 from package manifest'
    }
    $relationships += [ordered]@{
        spdxElementId      = 'SPDXRef-Package-man-lang'
        relationshipType   = 'CONTAINS'
        relatedSpdxElement = $id
    }
}

$created = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
$doc = [ordered]@{
    spdxVersion       = 'SPDX-2.3'
    dataLicense       = 'CC0-1.0'
    SPDXID            = 'SPDXRef-DOCUMENT'
    name              = "man-lang-$($m.version)-$($m.host)-portable"
    documentNamespace = "https://man-lang.invalid/spdx/$($m.version)/$($m.commit)/$([guid]::NewGuid())"
    creationInfo      = [ordered]@{
        created  = $created
        creators = @('Tool: dist/sbom.ps1')
    }
    packages          = @(
        [ordered]@{
            name             = 'man-lang'
            SPDXID           = 'SPDXRef-Package-man-lang'
            versionInfo      = [string]$m.version
            downloadLocation = 'NOASSERTION'
            filesAnalyzed    = $true
            licenseConcluded = 'LicenseRef-MITNC-1.0'
            licenseDeclared  = 'LicenseRef-MITNC-1.0'
            copyrightText    = 'Copyright (c) 2026 Man Language contributors'
            comment          = "host=$($m.host) commit=$($m.commit) llvm=$($m.llvm)"
        }
    )
    files             = $fileEntries
    relationships     = @(
        [ordered]@{
            spdxElementId      = 'SPDXRef-DOCUMENT'
            relationshipType   = 'DESCRIBES'
            relatedSpdxElement = 'SPDXRef-Package-man-lang'
        }
    ) + $relationships
}

$json = $doc | ConvertTo-Json -Depth 8
$dir = Split-Path -Parent $Out
if ($dir -and -not (Test-Path $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
[System.IO.File]::WriteAllText($Out, $json, (New-Object System.Text.UTF8Encoding($false)))
Write-Host "SBOM: $Out ($($fileEntries.Count) files)"
