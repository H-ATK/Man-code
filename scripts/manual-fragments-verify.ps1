# manual-fragments-verify.ps1 -- GL-05: per-fragment `lanc --check` for tutorial top-level fragments using explicit templates.
#
# Policy (Lead 2026-12-22): self-contained fragments SHOULD be `--check`-able; missing-context fragments are marked
# "needs context/template" and NOT passed off as per-example verification. This script:
#   - reads docs/manual/fragments-templates.json (per-fragment mode: wrap-main | top-level | panic-only | context |
#     negative | non-code); templates only ADD a panic_handler/main wrapper (or a documented context), never edit the
#     fragment body; wrapped source goes to %TEMP%; tutorial source is unchanged;
#   - runs the existing lanc `--check` per template-checkable fragment; negatives must fail with the expected code;
#   - reports verified (self-contained) / verified-template (context) / verified-negative / not-applicable / failed.
# Read-only for repo (except -OutJson); no cargo/check.cmd/QEMU/network. ASCII-only.
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-fragments-verify.ps1 -OutJson docs\l9.5\gl-05-fragments-check-2026-12-22.json
# Exit: 0 all expected checks OK; 1 a fragment failed unexpectedly / manifest mismatch; 2 setup error.
param(
    [string]$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path,
    [string]$Lanc = "",
    [string]$Doc = "",
    [string]$Templates = "docs\manual\fragments-templates.json",
    [string]$OutJson = "docs\l9.5\gl-05-fragments-check-2026-12-22.json",
    [switch]$KeepTemp
)

$ErrorActionPreference = "Continue"
function Read-Utf8([string]$p) { $t = [IO.File]::ReadAllText($p, [Text.Encoding]::UTF8); return $t.TrimStart([char]0xFEFF) }

if (-not $Doc) {
    $cand = Get-ChildItem (Join-Path $Root "docs\manual") -Filter "00-*.md" -File -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($cand) { $Doc = $cand.FullName }
}
$docPath = if ([IO.Path]::IsPathRooted($Doc)) { $Doc } else { Join-Path $Root $Doc }
$tplPath = if ([IO.Path]::IsPathRooted($Templates)) { $Templates } else { Join-Path $Root $Templates }
if (-not (Test-Path $docPath)) { Write-Host "[FAIL] doc not found: $docPath"; exit 2 }
if (-not (Test-Path $tplPath)) { Write-Host "[FAIL] templates not found: $tplPath"; exit 2 }
if (-not $Lanc) {
    foreach ($c in @((Join-Path $Root "target\debug\lanc.exe"), (Join-Path $Root "target\debug\lanc"))) { if (Test-Path $c) { $Lanc = (Resolve-Path $c).Path; break } }
}
if (-not $Lanc -or -not (Test-Path $Lanc)) { Write-Host "[FAIL] lanc not found (pass -Lanc)"; exit 2 }

$lines = Get-Content $docPath -Encoding UTF8
$tpl = Read-Utf8 $tplPath | ConvertFrom-Json
$gitHead = ""
try { $gitHead = (& git -C $Root rev-parse --short HEAD 2>$null | Out-String).Trim() } catch { $gitHead = "" }

# parse fenced blocks (same ordering as manual-fragments-check.ps1)
$blocks = @()
$inFence = $false; $start = 0; $lang = ""; $body = @()
for ($i = 0; $i -lt $lines.Count; $i++) {
    $ln = $lines[$i]
    if ($ln -match '^```(.*)$') {
        if (-not $inFence) { $inFence = $true; $start = $i + 1; $lang = $Matches[1].Trim(); $body = @() }
        else {
            $inFence = $false
            $text = ($body -join "`n")
            $first = ""
            if ($body.Count -gt 0) { $first = ([string]$body[0]).Trim() }
            $blocks += [pscustomobject]@{ index = $blocks.Count + 1; start_line = $start; end_line = $i + 1; first_line = $first; text = $text }
        }
        continue
    }
    if ($inFence) { $body += $ln }
}

$work = Join-Path $env:TEMP ("man-frag-verify-" + $PID)
New-Item -ItemType Directory -Force -Path $work | Out-Null

$results = @()
$verifiedSelf = 0; $verifiedTemplate = 0; $verifiedNeg = 0; $notApplicable = 0; $failed = 0; $missing = 0

try {
    foreach ($fe in $tpl.fragments) {
        # match among fragment-like blocks only (exclude complete fn main / #[entry] blocks that may share a first line such as #[panic_handler])
        $blk = @($blocks | Where-Object { $_.first_line -eq [string]$fe.first_line -and $_.text -notmatch '(?m)^\s*fn\s+main\s*\(' -and $_.text -notmatch '#\[entry\]' })
        $r = [ordered]@{
            index = [int]$fe.index; first_line = [string]$fe.first_line; category = [string]$fe.category; mode = [string]$fe.mode
            start_line = 0; verdict = "PENDING"; exit = 0; expect_error = ""; note = ""; error = ""
        }
        if ($null -ne $fe.note) { $r.note = [string]$fe.note }
        if ($null -ne $fe.expect_error) { $r.expect_error = [string]$fe.expect_error }
        if ($blk.Count -ne 1) {
            $r.verdict = "FAILED"; $r.error = "manifest first_line matched $($blk.Count) blocks (need 1)"; $missing += 1
            $results += [pscustomobject]$r
            Write-Host ("[FAIL] #{0}: manifest match count={1} first=`"{2}`"" -f $fe.index, $blk.Count, $fe.first_line)
            continue
        }
        $b = $blk[0]
        $r.start_line = [int]$b.start_line
        if ($fe.mode -eq "non-code") {
            $r.verdict = "not-applicable"; $notApplicable += 1
            if ($null -ne $fe.reason) { $r.note = [string]$fe.reason }
            $results += [pscustomobject]$r
            continue
        }
        $src = ""
        if ($fe.mode -eq "wrap-main") {
            $src = $tpl.templates.wrap_main.prefix + $b.text + $tpl.templates.wrap_main.suffix
        } elseif ($fe.mode -eq "top-level") {
            $src = $tpl.templates.top_level.prefix + $b.text + $tpl.templates.top_level.suffix
        } elseif ($fe.mode -eq "panic-only") {
            $src = $b.text + $tpl.templates.panic_only.suffix
        } elseif ($fe.mode -eq "context") {
            $src = $tpl.templates.wrap_main.prefix + [string]$fe.context + $b.text + $tpl.templates.wrap_main.suffix
        } elseif ($fe.mode -eq "negative") {
            $src = $tpl.templates.wrap_main.prefix + $b.text + $tpl.templates.wrap_main.suffix
        } else {
            $r.verdict = "FAILED"; $r.error = "unknown mode $($fe.mode)"; $failed += 1
            $results += [pscustomobject]$r
            Write-Host ("[FAIL] #{0}: unknown mode {1}" -f $fe.index, $fe.mode)
            continue
        }
        $f = Join-Path $work ("frag-{0}.man" -f $fe.index)
        [IO.File]::WriteAllText($f, $src, (New-Object Text.UTF8Encoding($false)))
        $out = (& $Lanc --check $f 2>&1 | Out-String).Trim()
        $ex = $LASTEXITCODE
        $r.exit = $ex
        if ($fe.mode -eq "negative") {
            if ($ex -ne 0 -and $out -match [regex]::Escape([string]$fe.expect_error)) {
                $r.verdict = "verified-negative"; $verifiedNeg += 1
            } else {
                $r.verdict = "FAILED"; $r.error = "expected error $($fe.expect_error) (exit $ex); output: " + ($out -replace "\r?\n", " | ")
                $failed += 1
            }
        } elseif ($ex -eq 0) {
            if ($fe.mode -eq "context") { $r.verdict = "verified-template"; $verifiedTemplate += 1 }
            else { $r.verdict = "verified"; $verifiedSelf += 1 }
        } else {
            $r.verdict = "FAILED"; $r.error = "exit " + $ex + ": " + ($out -replace "\r?\n", " | ")
            $failed += 1
        }
        $results += [pscustomobject]$r
        $tag = $(if ($r.verdict -eq "FAILED") { "FAIL" } else { "PASS" })
        Write-Host ("[{0}] #{1,-2} {2,-16} {3,-9} L{4}" -f $tag, $fe.index, $fe.mode, $r.verdict, $r.start_line)
    }
} finally {
    if (-not $KeepTemp) { Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue }
}

$total = $results.Count
$expectedTotal = @($tpl.fragments).Count
$summary = [ordered]@{ total = $total; expected = $expectedTotal; verified_self_contained = $verifiedSelf; verified_template_context = $verifiedTemplate; verified_negative = $verifiedNeg; not_applicable = $notApplicable; failed = $failed; missing = $missing }
Write-Host ""
Write-Host ("== manual-fragments-verify: total={0}/{1} verified(self)={2} verified(template/context)={3} verified(negative)={4} non-code={5} failed={6} ==" -f $total, $expectedTotal, $verifiedSelf, $verifiedTemplate, $verifiedNeg, $notApplicable, $failed)
$ok = ($failed -eq 0 -and $missing -eq 0 -and $total -eq $expectedTotal)
Write-Host ("RESULT: {0}" -f $(if ($ok) { "PASS" } else { "FAIL" }))

if ($OutJson) {
    $outPath = if ([IO.Path]::IsPathRooted($OutJson)) { $OutJson } else { Join-Path $Root $OutJson }
    $dir = Split-Path -Parent $outPath
    if (-not (Test-Path $dir)) { [void](New-Item -ItemType Directory -Force -Path $dir) }
    $obj = [ordered]@{
        kind = 'man-manual-fragments-check/1'
        generated_at = (Get-Date).ToString('o')
        git_head = $gitHead
        doc = (Split-Path -Leaf $docPath)
        templates = "docs/manual/fragments-templates.json"
        scope = 'per-fragment lanc --check for tutorial top-level fragments via explicit templates; self-contained verified; context-template separately labelled; non-code/output not applicable; negatives expect error code; does NOT check complete fn main blocks (manual-tutorial-check.ps1) or QEMU blocks (manual-qemu-verify.ps1)'
        templates_used = [ordered]@{ wrap_main = "panic_handler + fn main wrapper"; top_level = "panic_handler + main after top-level decls"; panic_only = "append main"; context = "wrap-main + documented context (a=3,b=2 from prior fragment)" }
        summary = $summary
        ok = $ok
        results = $results
        open_items = @('needs-context fragments (if any) remain unverified; currently only #64 uses a documented context template', 'clean Windows VM / Linux / real hardware for examples (ENV_BLOCKED)', 'QEMU examples verified separately (QEMU target only)')
    }
    [IO.File]::WriteAllText($outPath, ($obj | ConvertTo-Json -Depth 8), (New-Object Text.UTF8Encoding($false)))
    Write-Host ("WROTE " + $outPath)
}

if (-not $ok) { exit 1 }
exit 0
