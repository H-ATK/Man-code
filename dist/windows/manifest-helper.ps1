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
# 286b: resolve short (8.3) paths like C:\Users\RUNNER~1\... to their long form.
# 286d: do NOT depend on Windows PowerShell module autoloading. A setup launched from
# pwsh 7 inherits a PSModulePath that can hide 5.1 cmdlets (Get-FileHash, ConvertTo-Json
# were "not recognized" on the GitHub runner), so hashing uses .NET SHA256 directly and
# the JSON is built with StringBuilder. Only management cmdlets that are known to work
# in that environment (Get-Item/Get-ChildItem/Join-Path/Test-Path) are used.
param(
    [Parameter(Mandatory = $true)][string]$Root,
    [string]$Version = 'unknown',
    [string]$PathEntry = '',
    [string]$CreatedRoot = 'false'
)

$ErrorActionPreference = 'Stop'

function Get-Sha256Hex([string]$Path) {
    $sha = [System.Security.Cryptography.SHA256]::Create()
    try {
        $fs = [System.IO.File]::Open($Path, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)
        try {
            return ([BitConverter]::ToString($sha.ComputeHash($fs)) -replace '-', '').ToLower()
        } finally { $fs.Dispose() }
    } finally { $sha.Dispose() }
}

function Esc([string]$s) {
    return $s.Replace('\', '\\').Replace('"', '\"')
}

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
        $files += [pscustomobject]@{ path = $rel; sha256 = (Get-Sha256Hex $f.FullName); kind = 'file' }
    }

    $dirs = @()
    foreach ($d in @(Get-ChildItem -LiteralPath $rootFull -Recurse -Directory -Force -ErrorAction SilentlyContinue)) {
        $rel = $d.FullName.Substring($prefixLen).TrimStart('\') -replace '\\', '/'
        if ($rel -ne '') { $dirs += $rel }
    }

    $sb = New-Object System.Text.StringBuilder
    [void]$sb.Append("{`n")
    [void]$sb.Append("  `"schema`": 1,`n")
    [void]$sb.Append("  `"product`": `"man-lang`",`n")
    [void]$sb.Append("  `"version`": `"" + (Esc $Version) + "`",`n")
    [void]$sb.Append("  `"install_root`": `"" + (Esc $rootFull) + "`",`n")
    if ($CreatedRoot -eq 'true') { [void]$sb.Append("  `"created_root`": true,`n") } else { [void]$sb.Append("  `"created_root`": false,`n") }
    [void]$sb.Append("  `"files`": [`n")
    for ($i = 0; $i -lt $files.Count; $i++) {
        $f = $files[$i]
        $comma = if ($i -lt ($files.Count - 1)) { ',' } else { '' }
        [void]$sb.Append("    {`"path`": `"" + (Esc $f.path) + "`", `"sha256`": `"" + $f.sha256 + "`", `"kind`": `"file`"}" + $comma + "`n")
    }
    [void]$sb.Append("  ],`n")
    [void]$sb.Append("  `"dirs`": [`n")
    for ($i = 0; $i -lt $dirs.Count; $i++) {
        $comma = if ($i -lt ($dirs.Count - 1)) { ',' } else { '' }
        [void]$sb.Append("    `"" + (Esc $dirs[$i]) + "`"" + $comma + "`n")
    }
    [void]$sb.Append("  ],`n")
    if ($PathEntry -ne '') {
        [void]$sb.Append("  `"path_entries`": [{`"scope`": `"user`", `"value`": `"" + (Esc $PathEntry) + "`"}],`n")
    } else {
        [void]$sb.Append("  `"path_entries`": [],`n")
    }
    [void]$sb.Append("  `"env`": [],`n")
    [void]$sb.Append("  `"registry`": [],`n")
    [void]$sb.Append("  `"shortcuts`": [],`n")
    [void]$sb.Append("  `"associations`": [],`n")
    [void]$sb.Append("  `"cache_roots`": [],`n")
    [void]$sb.Append("  `"uninstaller`": `"unins000.exe`"`n")
    [void]$sb.Append("}`n")

    $out = Join-Path $rootFull 'install-manifest.json'
    [IO.File]::WriteAllText($out, $sb.ToString(), (New-Object System.Text.UTF8Encoding($false)))
    Write-Host "manifest written: $out ($($files.Count) files, $($dirs.Count) dirs)"
    exit 0
} catch {
    $msg = "manifest-helper failed: " + $_.Exception.Message + " @ " + $_.ScriptStackTrace
    Write-Host $msg
    [Console]::Error.WriteLine($msg)
    exit 1
}
