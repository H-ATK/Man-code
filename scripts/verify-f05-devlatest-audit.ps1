param(
    [string]$Commit = 'a2443e97',
    [string]$RunId = '51067275135',
    [string]$Dir = 'C:\Users\20823\Desktop\Man大文件\f05-devlatest-a2443e97',
    [string]$AuditDir = 'C:\Users\20823\Desktop\Man大文件\f05-devlatest-audit-a2443e97',
    [string]$Proxy = 'http://127.0.0.1:60721',
    [string]$OutJson = '',
    [switch]$Download,
    [switch]$SkipBigDownload,
    [int]$BigTimeoutMin = 25
)
# verify-f05-devlatest-audit.ps1 - F-05/dev-latest 9-asset consistency audit (read-only w.r.t. repo; downloads to Man大文件)
# Usage (after release run for Commit is completed/success and dev-latest has 9 assets):
#   powershell -File scripts\verify-f05-devlatest-audit.ps1 -Commit a2443e97 -RunId 51067275135 -Download -OutJson docs\l9.5\verify-f05-devlatest-audit-2026-12-22.json
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$evDir = Join-Path $root 'docs\l9.5'
$repo = 'H-ATK/Man-code'
$out = [ordered]@{ schema = 'man-f05-devlatest-audit/v1'; generated_at = (Get-Date).ToString('yyyy-MM-ddTHH:mm:ssK'); commit = $Commit; run_id = $RunId; dir = $Dir; audit_dir = $AuditDir; proxy = $Proxy; steps = [ordered]@{}; findings = @(); verdict = '' }
function Add-F([string]$msg) { $out.findings += $msg }
New-Item -ItemType Directory -Force -Path $Dir | Out-Null
New-Item -ItemType Directory -Force -Path $AuditDir | Out-Null
function Get-Api([string]$url) {
    $t = & curl.exe -sS --max-time 40 -H 'Accept: application/vnd.github+json' $url 2>$null
    if ($LASTEXITCODE -ne 0 -or -not $t) { return $null }
    try { return ($t | ConvertFrom-Json) } catch { return $null }
}
function Get-Sha([string]$p) { if (Test-Path -LiteralPath $p) { return (Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.ToLower() } else { return '' } }
function Save-Snap([string]$url, [string]$name) { $p = Join-Path $evDir $name; & curl.exe -sS --max-time 40 -H 'Accept: application/vnd.github+json' -o $p $url 2>$null; return $p }

# 1) release run + dev-latest API
$run = Get-Api "https://api.github.com/repos/$repo/actions/runs/$RunId"
$rel = Get-Api "https://api.github.com/repos/$repo/releases/tags/dev-latest"
if (-not $run -or -not $rel) { Add-F 'api unreachable (run or release)'; $out.verdict = 'BLOCKED'; if ($OutJson) { [IO.File]::WriteAllText($OutJson, ($out | ConvertTo-Json -Depth 10), (New-Object System.Text.UTF8Encoding($false))) }; Write-Output ($out | ConvertTo-Json -Depth 6); exit 2 }
$runHead = [string]$run.head_sha
$out.steps.run = [ordered]@{ id = $run.id; head = $runHead; status = $run.status; conclusion = $run.conclusion; created_at = $run.created_at; updated_at = $run.updated_at }
if ($runHead.Substring(0,[Math]::Min(8,$runHead.Length)) -ne $Commit) { Add-F "run head $runHead != expected $Commit" }
if ($run.status -ne 'completed' -or $run.conclusion -ne 'success') { Add-F "release run $RunId not completed/success (status=$($run.status) conclusion=$($run.conclusion))" }
$assets = @($rel.assets)
$out.steps.release = [ordered]@{ id = $rel.id; updated_at = $rel.updated_at; assets_count = $assets.Count; assets = @($assets | ForEach-Object { [ordered]@{ name = $_.name; size = $_.size; updated_at = $_.updated_at; digest = $_.digest } }) }
$names = @($assets | ForEach-Object { $_.name })
$expect = @('ManLang-Setup-0.1.0-x64.exe','man-lang-0.1.0-1.x86_64.rpm','man-lang-0.1.0-linux-x86_64-full.tar.gz','man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip','man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip','man-lang_0.1.0_amd64.deb','SHA256SUMS','SHA256SUMS-linux','release-provenance.json')
foreach ($e in $expect) { if ($names -notcontains $e) { Add-F "missing asset: $e" } }
foreach ($n in $names) { if ($expect -notcontains $n) { Add-F "unexpected asset: $n" } }
if ($assets.Count -ne 9) { Add-F "assets_count=$($assets.Count) != 9" }
$port = $assets | Where-Object { $_.name -match 'portable' } | Select-Object -First 1
if ($port) {
    $out.steps.portable = [ordered]@{ size = $port.size; updated_at = $port.updated_at; digest = $port.digest }
    if ($port.updated_at -match '^2026-12-12') { Add-F 'portable still old 12-12 asset (not rebuilt by F-05 run)' }
}
$provA = $assets | Where-Object { $_.name -eq 'release-provenance.json' } | Select-Object -First 1
if ($provA) { $out.steps.provenance_asset = [ordered]@{ size = $provA.size; updated_at = $provA.updated_at; digest = $provA.digest } }
$crs = Get-Api "https://api.github.com/repos/$repo/commits/$Commit/check-runs?per_page=20"
if ($crs) { $out.steps.check_runs = @($crs.check_runs | ForEach-Object { [ordered]@{ name = $_.name; status = $_.status; conclusion = $_.conclusion; annotations = $_.output.annotations_count } }) }
$runJobs = Get-Api "https://api.github.com/repos/$repo/actions/runs/$RunId/jobs"
if ($runJobs) { $out.steps.jobs = @($runJobs.jobs | ForEach-Object { [ordered]@{ name = $_.name; status = $_.status; conclusion = $_.conclusion; completed_at = $_.completed_at } }) }

# 2) download small files (portable, sums, provenance) via proxy if missing
$byName = @{}; foreach ($a in $assets) { $byName[$a.name] = $a }
$small = @('SHA256SUMS','SHA256SUMS-linux','release-provenance.json','man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip')
$dl = [ordered]@{ small = @(); big = @(); failed = @() }
function Get-Asset([string]$name, [int]$maxTimeSec = 300) {
    $a = $byName[$name]; if (-not $a) { return $false }
    $p = Join-Path $Dir $name
    $want = ([string]$a.digest) -replace '^sha256:', ''
    if ((Test-Path -LiteralPath $p) -and ((Get-Sha $p) -eq $want)) { return $true }
    $url = [string]$a.browser_download_url
    $args = @('-sS','-L','--ssl-no-revoke','--retry','6','--retry-delay','4','-C','-','--max-time',[string]$maxTimeSec,'-o',$p)
    if ($Proxy) { $args = @('-x',$Proxy) + $args }
    & curl.exe @args $url 2>$null
    return ((Test-Path -LiteralPath $p) -and ((Get-Sha $p) -eq $want))
}
foreach ($n in $small) {
    if ((Test-Path -LiteralPath (Join-Path $Dir $n)) -and -not $Download) { $dl.small += "$n (present)"; continue }
    $ok = Get-Asset $n 300
    $dl.small += "$n ok=$ok"
    if (-not $ok) { $dl.failed += $n; Add-F "download failed: $n" }
}
$out.steps.download = $dl

# 3) verify portable zip manifest/LICENSE/SBOM
$pz = Join-Path $Dir 'man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip'
if (Test-Path -LiteralPath $pz) {
    $out.steps.portable_verify = [ordered]@{ sha256 = (Get-Sha $pz) }
    try {
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $zip = [System.IO.Compression.ZipFile]::OpenRead($pz)
        try {
            $manE = $zip.Entries | Where-Object { $_.FullName -eq 'manifest.json' } | Select-Object -First 1
            $licE = $zip.Entries | Where-Object { $_.FullName -eq 'LICENSE' } | Select-Object -First 1
            $sbomE = $zip.Entries | Where-Object { $_.FullName -eq 'sbom.spdx.json' } | Select-Object -First 1
            $out.steps.portable_verify.entries = @($zip.Entries | ForEach-Object { $_.FullName })
            if ($manE) { $sr = New-Object IO.StreamReader($manE.Open()); $mt = $sr.ReadToEnd(); $sr.Close(); $out.steps.portable_verify.manifest_commit = [string](($mt | ConvertFrom-Json).commit); $out.steps.portable_verify.manifest = $mt.Substring(0,[Math]::Min(300,$mt.Length)) } else { Add-F 'portable zip: no manifest.json' }
            if ($licE) { $sr = New-Object IO.StreamReader($licE.Open()); $lt = $sr.ReadToEnd(); $sr.Close(); if ($lt -match 'MITNC-1\.0') { $out.steps.portable_verify.license_mitnc = $true } else { $out.steps.portable_verify.license_mitnc = $false; Add-F 'portable LICENSE not MITNC-1.0' } } else { Add-F 'portable zip: no LICENSE' }
            if ($sbomE) { $sr = New-Object IO.StreamReader($sbomE.Open()); $st = $sr.ReadToEnd(); $sr.Close(); $out.steps.portable_verify.sbom_license = ([regex]::Matches($st, 'LicenseRef-MITNC-1\.0').Count -gt 0); if ($st -match 'MITNC') { $out.steps.portable_verify.sbom_mitnc = $true } else { $out.steps.portable_verify.sbom_mitnc = $false; Add-F 'portable SBOM missing MITNC' } } else { Add-F 'portable zip: no sbom.spdx.json' }
            if ($out.steps.portable_verify.manifest_commit -and ($out.steps.portable_verify.manifest_commit.Substring(0,[Math]::Min(8,$out.steps.portable_verify.manifest_commit.Length)) -ne $Commit)) { Add-F "portable manifest.commit=$($out.steps.portable_verify.manifest_commit) != $Commit" }
        } finally { $zip.Dispose() }
    } catch { Add-F "portable zip inspect error: $($_.Exception.Message)" }
}

# 4) verify provenance JSON
$pp = Join-Path $Dir 'release-provenance.json'
if (Test-Path -LiteralPath $pp) {
    try {
        $pv = Get-Content -LiteralPath $pp -Raw -Encoding UTF8 | ConvertFrom-Json
        $out.steps.provenance = [ordered]@{ sha256 = (Get-Sha $pp); schema = $pv.schema; commit = [string]$pv.commit; ci_run_id = [string]$pv.ci_run_id; is_signed = $pv.is_signed; is_release = $pv.is_release; sums_ok = $pv.sums_ok; assets_count = @($pv.assets).Count; audit_findings = @($pv.audit.findings).Count; audit_verdict = [string]$pv.audit.verdict; keys = @($pv.PSObject.Properties | ForEach-Object { $_.Name }) }
        if ([string]$pv.commit -ne $Commit) { Add-F "provenance.commit=$($pv.commit) != $Commit" }
        if ($pv.is_signed -ne $false) { Add-F 'provenance.is_signed != false' }
        if ($pv.is_release -ne $false) { Add-F 'provenance.is_release != false' }
        if ($pv.sums_ok -ne $true) { Add-F 'provenance.sums_ok != true' }
        if (@($pv.audit.findings).Count -ne 0) { Add-F "provenance.audit.findings=$(@($pv.audit.findings).Count) != 0" }
        $runStr = [string]$pv.ci_run_id
        if (-not $runStr) { $runStr = [string]$pv.run_id }
        if ($runStr -and ($runStr -notmatch [regex]::Escape($RunId))) { Add-F "provenance run=$runStr != $RunId" }
    } catch { Add-F "provenance parse error: $($_.Exception.Message)" }
}

# 5) download big assets if requested (parallel), verify digests vs API
$big = @('man-lang_0.1.0_amd64.deb','man-lang-0.1.0-1.x86_64.rpm','man-lang-0.1.0-linux-x86_64-full.tar.gz','man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip','ManLang-Setup-0.1.0-x64.exe')
if ($Download -and -not $SkipBigDownload) {
    $jobs = @()
    foreach ($n in $big) {
        $a = $byName[$n]; if (-not $a) { continue }
        $p = Join-Path $Dir $n; $want = ([string]$a.digest) -replace '^sha256:', ''
        if ((Test-Path -LiteralPath $p) -and ((Get-Sha $p) -eq $want)) { $dl.big += "$n (already ok)"; continue }
        $url = [string]$a.browser_download_url
        $jobs += Start-Job -ScriptBlock { param($proxy,$u,$o) $a = @('-sS','-L','--ssl-no-revoke','--retry','8','--retry-delay','5','-C','-','-o',$o); if ($proxy) { $a = @('-x',$proxy) + $a }; & curl.exe @a $u 2>$null } -ArgumentList $Proxy, $url, $p
    }
    $deadline = (Get-Date).AddMinutes($BigTimeoutMin)
    while ((Get-Date) -lt $deadline) {
        $running = @($jobs | Where-Object { $_.State -eq 'Running' })
        if ($running.Count -eq 0) { break }
        Start-Sleep -Seconds 10
    }
    foreach ($j in $jobs) { if ($j.State -eq 'Running') { Stop-Job $j }; Remove-Job $j -Force -ErrorAction SilentlyContinue }
}
foreach ($n in $big) {
    $a = $byName[$n]; if (-not $a) { continue }
    $p = Join-Path $Dir $n; $want = ([string]$a.digest) -replace '^sha256:', ''
    if (Test-Path -LiteralPath $p) {
        $got = Get-Sha $p
        $ok = ($got -eq $want)
        $dl.big += "$n bytes=$((Get-Item -LiteralPath $p).Length) sha_ok=$ok"
        if (-not $ok) { Add-F "big asset digest mismatch: $n" }
    } else { $dl.big += "$n missing"; Add-F "big asset missing: $n" }
}
$out.steps.download = $dl

# 6) build clean audit dir (8 assets + 2 sums; exclude provenance) via hardlinks; run strict audit
$auditNames = @($expect | Where-Object { $_ -ne 'release-provenance.json' })
$missingAudit = @()
foreach ($n in $auditNames) {
    $src = Join-Path $Dir $n
    if (-not (Test-Path -LiteralPath $src)) { $missingAudit += $n; continue }
    $dst = Join-Path $AuditDir $n
    if (Test-Path -LiteralPath $dst) { Remove-Item -LiteralPath $dst -Force -ErrorAction SilentlyContinue }
    try { New-Item -ItemType HardLink -Path $dst -Target $src -ErrorAction Stop | Out-Null } catch { Copy-Item -LiteralPath $src -Destination $dst -Force }
}
if ($missingAudit.Count -gt 0) { Add-F ("audit dir missing: " + ($missingAudit -join ',')); $out.verdict = 'BLOCKED'; if ($OutJson) { [IO.File]::WriteAllText($OutJson, ($out | ConvertTo-Json -Depth 12), (New-Object System.Text.UTF8Encoding($false))) }; Write-Output ($out | ConvertTo-Json -Depth 6); exit 3 }
$auditJson = if ($OutJson) { $OutJson -replace '\.json$','-strict-audit.json' } else { Join-Path $evDir ("verify-f05-devlatest-strict-$Commit.json") }
$auditOut = & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $root 'scripts\install-verify-artifacts.ps1') -ArtifactsDir $AuditDir -ExpectCommit $Commit -Strict -Json $auditJson 2>&1 | Out-String
$auditExit = $LASTEXITCODE
$out.steps.strict_audit = [ordered]@{ exit = $auditExit; json = $auditJson; output_tail = (($auditOut -split "`r?`n" | Where-Object { $_ -match 'verdict|FINDINGS|finding|json:' } | Select-Object -First 8) -join ' | ') }
if ($auditExit -ne 0) { Add-F "strict audit failed exit=$auditExit" }
if (Test-Path -LiteralPath $auditJson) { try { $aj = Get-Content -LiteralPath $auditJson -Raw -Encoding UTF8 | ConvertFrom-Json; $out.steps.strict_audit.verdict = $aj.verdict; $out.steps.strict_audit.findings_count = @($aj.findings).Count; $out.steps.strict_audit.findings = @($aj.findings); if (@($aj.findings).Count -ne 0) { Add-F "strict audit findings=$(@($aj.findings).Count)" } } catch {} }

# 7) loose file audit (9 files vs API digests + sums lines)
$loose = @()
foreach ($a in $assets) {
    $p = Join-Path $Dir $a.name; $want = ([string]$a.digest) -replace '^sha256:', ''
    $present = Test-Path -LiteralPath $p
    $got = if ($present) { Get-Sha $p } else { '' }
    $loose += [ordered]@{ name = $a.name; bytes = if ($present) { (Get-Item -LiteralPath $p).Length } else { 0 }; expected = $want; actual = $got; ok = ($present -and $got -eq $want) }
    if (-not ($present -and $got -eq $want)) { Add-F "loose asset mismatch/missing: $($a.name)" }
}
$out.steps.loose = $loose

$out.verdict = if ($out.findings.Count -eq 0) { 'OK (F-05 9-asset set consistent; strict audit findings=0; not a release/clean-VM pass)' } else { 'FINDINGS/BLOCKED' }
if ($OutJson) { [IO.File]::WriteAllText($OutJson, ($out | ConvertTo-Json -Depth 12), (New-Object System.Text.UTF8Encoding($false))) }
Write-Output ("F05 AUDIT: verdict={0} findings={1} run={2} assets={3}" -f $out.verdict, $out.findings.Count, $RunId, $assets.Count)
if ($out.findings.Count -gt 0) { $out.findings | ForEach-Object { Write-Output ("  finding: " + $_) } }
if ($out.findings.Count -eq 0) { exit 0 } else { exit 4 }
