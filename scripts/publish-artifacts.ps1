# publish-artifacts.ps1 — 把 dist 下的打包产物传到 GitHub Releases
# 开发期使用单个滚动预发布标签 dev-latest：
#   * 不按每次提交创建新版本、不 bump 版本号；
#   * 每次构建替换同名附件；
#   * 源码仓库只放源码，二进制不入库。
#
# 用法：
#   pwsh scripts/publish-artifacts.ps1
#   pwsh scripts/publish-artifacts.ps1 -Files "dist/out/*" -Tag dev-latest
param(
    [string]$Repo = "",
    [string]$Tag = "dev-latest",
    [string]$Files = "dist/out/*",
    [switch]$DryRun,
    # 285: only rebuild+upload SHA256SUMS from the release's asset digests (no artifact uploads).
    [switch]$UpdateSums
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

if (-not $Repo) {
    $remote = (git remote get-url origin 2>$null)
    if (-not $remote) { throw "未配置 origin" }
    if ($remote -match '[:/]([^/:]+)/([^/]+?)(?:\.git)?$') {
        $Repo = "$($Matches[1])/$($Matches[2])"
    } else {
        throw "无法从 origin 解析 owner/repo：$remote"
    }
}
"repo=$Repo tag=$Tag"

$items = @(Get-ChildItem $Files -File -ErrorAction SilentlyContinue)
if ($items.Count -eq 0) { "没有可发布的产物（$Files）"; exit 0 }

if ($DryRun) {
    $items | ForEach-Object { "would upload: $($_.FullName)" }
    exit 0
}

# 从 Git Credential Manager 取 token（不打印）
$input = "protocol=https`nhost=github.com`n`n"
$cred = $input | git credential fill 2>$null
$token = ($cred | Where-Object { $_ -like 'password=*' } | Select-Object -First 1) -replace '^password=',''
if (-not $token) { throw "未取到 GitHub token；先运行 git credential-manager github login" }
$headers = @{ Authorization = "Bearer $token"; 'User-Agent' = 'man-release'; 'Accept' = 'application/vnd.github+json' }

$rel = $null
try { $rel = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/tags/$Tag" -Headers $headers -TimeoutSec 20 } catch {}
if (-not $rel) {
    $body = @{
        tag_name         = $Tag
        target_commitish = 'main'
        name             = 'Development build (rolling)'
        body             = '开发期滚动构建产物；每次构建覆盖附件，不按版本发布。'
        prerelease       = $true
        draft            = $false
    } | ConvertTo-Json
    $rel = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases" -Method Post -Headers $headers -Body $body -ContentType 'application/json' -TimeoutSec 25
    "created release $Tag (id=$($rel.id))"
}

$existing = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/$($rel.id)/assets" -Headers $headers -TimeoutSec 20
if (-not $UpdateSums) {
    foreach ($f in $items) {
        $old = $existing | Where-Object { $_.name -eq $f.Name }
        if ($old) {
            Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/assets/$($old.id)" -Method Delete -Headers $headers -TimeoutSec 20 | Out-Null
            "replaced old asset: $($f.Name)"
        }
        $url = "https://uploads.github.com/repos/$Repo/releases/$($rel.id)/assets?name=$([uri]::EscapeDataString($f.Name))"
        $up = Invoke-RestMethod -Uri $url -Method Post -Headers $headers -InFile $f.FullName -ContentType 'application/octet-stream' -TimeoutSec 180
        "uploaded: $($f.Name) ($($up.size) bytes)"
        "  $($up.browser_download_url)"
    }
}

# 285: rebuild SHA256SUMS from the release's Windows asset digests (full/portable/deb/Inno)
# and upload it, so local uploads keep SHA256SUMS complete (matches the release.yml
# windows-full job behaviour). Linux artifacts stay in SHA256SUMS-linux.
$relFull = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/$($rel.id)" -Headers $headers -TimeoutSec 25
$sumMap = @{}
foreach ($a in $relFull.assets) {
    if ($a.name -match 'SHA256SUMS|linux') { continue }
    if ($a.digest -match '^sha256:([0-9a-f]{64})$') { $sumMap[$a.name] = $Matches[1] }
}
if ($sumMap.Count -eq 0) {
    "没有可汇总的 Windows 资产；跳过 SHA256SUMS"
} else {
    $outDir = Join-Path $root 'dist\out'
    New-Item -ItemType Directory -Path $outDir -Force | Out-Null
    $sumsPath = Join-Path $outDir 'SHA256SUMS'
    $lines = @($sumMap.Keys | Sort-Object | ForEach-Object { "$($sumMap[$_])  $_" })
    [System.IO.File]::WriteAllLines($sumsPath, [string[]]$lines, (New-Object System.Text.ASCIIEncoding))
    "SHA256SUMS refreshed ($($lines.Count) lines):"
    Get-Content $sumsPath
    if (-not $DryRun) {
        $relAssets = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/$($rel.id)/assets" -Headers $headers -TimeoutSec 20
        $oldSums = $relAssets | Where-Object { $_.name -eq 'SHA256SUMS' }
        if ($oldSums) {
            Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/assets/$($oldSums.id)" -Method Delete -Headers $headers -TimeoutSec 20 | Out-Null
        }
        $sumsUrl = "https://uploads.github.com/repos/$Repo/releases/$($rel.id)/assets?name=SHA256SUMS"
        $upSums = Invoke-RestMethod -Uri $sumsUrl -Method Post -Headers $headers -InFile $sumsPath -ContentType 'application/octet-stream' -TimeoutSec 60
        "uploaded: SHA256SUMS ($($upSums.size) bytes)"
    }
}
