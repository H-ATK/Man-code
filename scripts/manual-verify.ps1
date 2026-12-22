# manual-verify.ps1 -- GL-05: run the verified example corpus in docs/manual/examples/.
#
# Manifest : docs/manual/examples/examples.json  (id / file / mode / expected output or error code)
# Modes    : run   -> lanc --run <file>   (host; compare stdout lines + exit code; optional audit)
#            test  -> lanc test <file>    (expect exit 0 + expected substrings)
#            check -> lanc --check <file> (expect non-zero exit + expected diagnostic code)
#            audit -> lanc audit unsafe <file> (expect non-zero exit + expected code)
# Read-only on the repo: --run without -o builds in lanc's own temp dir and cleans up.
# Needs a built lanc binary (target/debug/lanc or -Lanc <path>).
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-verify.ps1
#   ... -Only 09-string-format
#   ... -JsonOut docs\l9.5\gl-05-manual-verify-2026-12-22.json
#   ... -CheckOnly        # same exit semantics (1 if any example fails)
# Exit: 0 all passed; 1 any failed; 2 setup error (no lanc / bad manifest).
param(
    [string]$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path,
    [string]$Lanc = "",
    [string]$Manifest = "docs\manual\examples\examples.json",
    [string]$Only = "",
    [string]$JsonOut = "",
    [switch]$CheckOnly
)

$ErrorActionPreference = 'Continue'

function Read-Utf8([string]$p) {
    $t = [IO.File]::ReadAllText($p, [Text.Encoding]::UTF8)
    return $t.TrimStart([char]0xFEFF)
}

function Run-Native([string]$exe, [string[]]$argv, [string]$cwd) {
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $exe
    $psi.UseShellExecute = $false
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $true
    $psi.CreateNoWindow = $true
    $psi.StandardOutputEncoding = [Text.Encoding]::UTF8
    $psi.StandardErrorEncoding = [Text.Encoding]::UTF8
    if ($cwd) { $psi.WorkingDirectory = $cwd }
    $quoted = @()
    foreach ($a in $argv) {
        if ($a -match '[\s"]') { $quoted += '"' + ($a -replace '"', '\"') + '"' } else { $quoted += $a }
    }
    $psi.Arguments = ($quoted -join ' ')
    $p = New-Object System.Diagnostics.Process
    $p.StartInfo = $psi
    [void]$p.Start()
    $soTask = $p.StandardOutput.ReadToEndAsync()
    $seTask = $p.StandardError.ReadToEndAsync()
    $p.WaitForExit()
    return [pscustomobject]@{ exit = $p.ExitCode; stdout = $soTask.Result; stderr = $seTask.Result }
}

function Get-Lines([string]$s) {
    $t = ($s -replace "`r`n", "`n").TrimEnd("`n")
    if ($t.Length -eq 0) { return @() }
    return @($t -split "`n" | ForEach-Object { $_.TrimEnd() })
}

function Truncate([string]$s, [int]$n) {
    if ($null -eq $s) { return '' }
    $x = ($s -replace "`r`n", "`n").Trim()
    if ($x.Length -gt $n) { return $x.Substring(0, $n) + '...' }
    return $x
}

# --- locate lanc ------------------------------------------------------------
$cands = @()
if ($Lanc) { $cands += $(if ([IO.Path]::IsPathRooted($Lanc)) { $Lanc } else { Join-Path $Root $Lanc }) }
$cands += @(
    (Join-Path $Root 'target\debug\lanc.exe'), (Join-Path $Root 'target\debug\lanc'),
    (Join-Path $Root 'target\release\lanc.exe'), (Join-Path $Root 'target\release\lanc')
)
$bin = $null
foreach ($c in $cands) { if (Test-Path $c) { $bin = (Resolve-Path $c).Path; break } }
if (-not $bin) { Write-Error 'no lanc binary found (build it first, or pass -Lanc <path>)'; exit 2 }

$manPath = if ([IO.Path]::IsPathRooted($Manifest)) { $Manifest } else { Join-Path $Root $Manifest }
if (-not (Test-Path $manPath)) { Write-Error "missing manifest $manPath"; exit 2 }
$man = (Read-Utf8 $manPath) | ConvertFrom-Json
$manDir = Split-Path -Parent $manPath

$results = @()
foreach ($ex in $man.examples) {
    if ($Only -and (($ex.id -notmatch [regex]::Escape($Only)) -and ($ex.file -notmatch [regex]::Escape($Only)))) { continue }
    $file = Join-Path $manDir $ex.file
    $r = [ordered]@{
        id = $ex.id; file = $ex.file; chapter = $ex.chapter; mode = $ex.mode; status = $ex.status
        features = @($ex.features); ok = $false; exit = $null; expected_error_code = $null
        expected_stdout = @(); actual_stdout = ''; detail = ''
    }
    if (-not (Test-Path $file)) {
        $r.detail = 'file not found'
        $results += [pscustomobject]$r
        continue
    }
    $abs = (Resolve-Path $file).Path
    try {
        switch ($ex.mode) {
            'run' {
                $res = Run-Native $bin @('--run', $abs) $Root
                $r.exit = $res.exit
                $exp = @($ex.expect_stdout)
                $act = @(Get-Lines $res.stdout)
                $r.expected_stdout = $exp
                $r.actual_stdout = Truncate $res.stdout 400
                $wantExit = 0
                if ($null -ne $ex.expect_exit) { $wantExit = [int]$ex.expect_exit }
                $ok = ($res.exit -eq $wantExit) -and ($act.Count -eq $exp.Count)
                if ($ok) {
                    for ($i = 0; $i -lt $exp.Count; $i++) {
                        if ($act[$i] -ne [string]$exp[$i]) { $ok = $false; $r.detail = "stdout line $($i+1): expected [$($exp[$i])] got [$($act[$i])]"; break }
                    }
                } elseif ($res.exit -ne $wantExit) {
                    $r.detail = "exit $($res.exit), expected $wantExit; stderr=" + (Truncate $res.stderr 300)
                } else {
                    $r.detail = "stdout line count $($act.Count), expected $($exp.Count); actual=" + (Truncate $res.stdout 300)
                }
                if ($ok -and $ex.audit) {
                    $au = Run-Native $bin @('audit', 'unsafe', $abs) $Root
                    $r.audit_exit = $au.exit
                    if ($au.exit -ne 0) { $ok = $false; $r.detail = "audit exit $($au.exit) (expected 0): " + (Truncate ($au.stdout + ' ' + $au.stderr) 300) }
                }
                $r.ok = $ok
            }
            'test' {
                $res = Run-Native $bin @('test', $abs) $Root
                $r.exit = $res.exit
                $both = $res.stdout + "`n" + $res.stderr
                $ok = ($res.exit -eq 0)
                $miss = @()
                foreach ($needle in @($ex.expect_stdout_contains)) {
                    if ($both -notmatch [regex]::Escape([string]$needle)) { $miss += [string]$needle }
                }
                if ($miss.Count -gt 0) { $ok = $false }
                $r.expected_stdout = @($ex.expect_stdout_contains)
                $r.actual_stdout = Truncate $res.stdout 400
                if (-not $ok) { $r.detail = "exit $($res.exit); missing substrings: $($miss -join ', '); output=" + (Truncate $both 300) }
                $r.ok = $ok
            }
            'check' {
                $res = Run-Native $bin @('--check', $abs) $Root
                $r.exit = $res.exit
                $both = $res.stdout + "`n" + $res.stderr
                $code = [string]$ex.expect_error_code
                $r.expected_error_code = $code
                $hit = ($both -match [regex]::Escape($code))
                $ok = ($res.exit -ne 0) -and $hit
                if (-not $ok) { $r.detail = "exit $($res.exit) (want non-zero), code [$code] present=$hit; output=" + (Truncate $both 300) }
                $r.ok = $ok
            }
            'audit' {
                $res = Run-Native $bin @('audit', 'unsafe', $abs) $Root
                $r.exit = $res.exit
                $both = $res.stdout + "`n" + $res.stderr
                $code = [string]$ex.expect_error_code
                $r.expected_error_code = $code
                $hit = ($both -match [regex]::Escape($code))
                $ok = ($res.exit -ne 0) -and $hit
                if (-not $ok) { $r.detail = "exit $($res.exit) (want non-zero), code [$code] present=$hit; output=" + (Truncate $both 300) }
                $r.ok = $ok
            }
            default {
                $r.detail = "unknown mode: $($ex.mode)"
            }
        }
    } catch {
        $r.detail = "exception: $($_.Exception.Message)"
    }
    $results += [pscustomobject]$r
}

$passed = @($results | Where-Object { $_.ok }).Count
$failed = @($results | Where-Object { -not $_.ok }).Count

Write-Host '== manual-verify (GL-05) =='
Write-Host ("lanc={0}" -f $bin)
foreach ($r in $results) {
    $tag = if ($r.ok) { 'PASS' } else { 'FAIL' }
    $extra = ''
    if ($r.mode -eq 'run' -and $r.expected_stdout.Count -gt 0) { $extra = ' | ' + (($r.expected_stdout -join ' / ')) }
    if ($r.expected_error_code) { $extra = ' | expect ' + $r.expected_error_code }
    Write-Host ("  [{0}] {1,-24} {2,-5}{3}" -f $tag, $r.id, $r.mode, $extra)
    if (-not $r.ok) { Write-Host ("         -> {0}" -f $r.detail) }
}
Write-Host ("TOTAL: {0} passed, {1} failed  ->  {2}" -f $passed, $failed, $(if ($failed -eq 0) { 'PASS' } else { 'FAIL' }))

if ($JsonOut) {
    $outPath = if ([IO.Path]::IsPathRooted($JsonOut)) { $JsonOut } else { Join-Path $Root $JsonOut }
    $dir = Split-Path -Parent $outPath
    if ($dir -and -not (Test-Path $dir)) { [void](New-Item -ItemType Directory -Force -Path $dir) }
    $gitHead = ''
    try { $gitHead = (& git -C $Root rev-parse --short HEAD 2>$null | Out-String).Trim() } catch { $gitHead = '' }
    $obj = [ordered]@{
        kind = 'man-manual-verify/1'
        generated_at = (Get-Date).ToString('o')
        git_head = $gitHead
        root = $Root
        lanc = [ordered]@{ path = $bin; mtime = (Get-Item $bin).LastWriteTime.ToString('o') }
        manifest = $manPath
        totals = [ordered]@{ total = $results.Count; passed = $passed; failed = $failed }
        results = $results
    }
    [IO.File]::WriteAllText($outPath, ($obj | ConvertTo-Json -Depth 10), (New-Object Text.UTF8Encoding($false)))
    Write-Host "WROTE $outPath"
}

if ($failed -gt 0) { exit 1 }
exit 0
