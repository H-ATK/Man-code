# Man Language installer helper: write <root>\install-manifest.json (D61).
#
# Called by dist/windows/inno.iss at the end of installation:
#   powershell -NoProfile -ExecutionPolicy Bypass -File manifest-helper.ps1 `
#       -Root "<app>" -Version "<ver>" -PathEntry "<app>\bin" -CreatedRoot true|false
#
# The JSON schema mirrors dist/windows/install.ps1 (spec ch.14 s3.9.4.1). Inno's own
# uninstaller stays the one that deletes files (it has its precise log); this manifest
# is the record spec D61 requires, and lets future tooling audit the install.
# Registry values and shortcuts are managed by Inno itself, so those arrays stay empty
# here and are documented as Inno-managed.
#
# 286b: resolve short (8.3) paths like C:\Users\RUNNER~1\... to their long form before
# computing relative paths, and report any failure to manifest-helper.log (the installer
# redirects this script's output there) so CI can show the real error.
param(
    [Parameter(Mandatory = $true)][string]$Root,
    [string]$Version = 'unknown',
    [string]$PathEntry = '',
    [string]$CreatedRoot = 'false'
)

$ErrorActionPreference = 'Stop'

try {
    $rootFull = (Get-Item -LiteralPath $Root).FullName
    if (-not (Test-Path -LiteralPath $rootFull)) { throw "root not found: $Root" }
    $prefixLen = $rootFull.TrimEnd('\').Length
    $excludeRel = @('install-manifest.json', 'manifest-helper.log', 'manifest-helper.error.txt')
    if ($PathEntry -ne '') { $PathEntry = (Get-Item -LiteralPath $PathEntry).FullName }

    $files = @()
    foreach ($f in @(Get-ChildItem -LiteralPath $rootFull -Recurse -File -Force -ErrorAction SilentlyContinue)) {
        $rel = $f.FullName.Substring($prefixLen).TrimStart('\') -replace '\\', '/'
        if ($excludeRel -contains $rel) { continue }
        # Inno's own uninstaller bookkeeping is Inno-managed, not a product file.
        if ($f.Name -like 'unins*.exe' -or $f.Name -like 'unins*.dat') { continue }
        $files += [ordered]@{
            path   = $rel
            sha256 = (Get-FileHash -LiteralPath $f.FullName -Algorithm SHA256).Hash.ToLower()
            kind   = 'file'
        }
    }

    $dirs = @()
    foreach ($d in @(Get-ChildItem -LiteralPath $rootFull -Recurse -Directory -Force -ErrorAction SilentlyContinue)) {
        $rel = $d.FullName.Substring($prefixLen).TrimStart('\') -replace '\\', '/'
        if ($rel -ne '') { $dirs += $rel }
    }

    $pathEntries = @()
    if ($PathEntry -ne '') {
        $pathEntries = @([ordered]@{ scope = 'user'; value = $PathEntry })
    }

    $manifest = [ordered]@{
        schema       = 1
        product      = 'man-lang'
        version      = $Version
        install_root = $rootFull
        created_root = ($CreatedRoot -eq 'true')
        files        = $files
        dirs         = $dirs
        path_entries = $pathEntries
        env          = @()
        registry     = @()
        shortcuts    = @()
        associations = @()
        cache_roots  = @()
        uninstaller  = 'unins000.exe'
    }

    $out = Join-Path $rootFull 'install-manifest.json'
    $json = $manifest | ConvertTo-Json -Depth 8
    [IO.File]::WriteAllText($out, $json, (New-Object System.Text.UTF8Encoding($false)))
    Write-Host "manifest written: $out ($($files.Count) files, $($dirs.Count) dirs)"
    exit 0
} catch {
    $msg = "manifest-helper failed: " + $_.Exception.Message + " @ " + $_.ScriptStackTrace
    Write-Host $msg
    [Console]::Error.WriteLine($msg)
    exit 1
}
