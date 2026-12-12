# github-sync.ps1 — 开发期把源码同步到 GitHub
# 规则：
#   1) 只提交项目源码；打包产物不入库（用 scripts/publish-artifacts.ps1 发到 dev-latest 预发布）；
#   2) 不提交 target/、node_modules/、build/、dist/out/、日志/临时文件、密钥；
#   3) 本脚本不创建版本 tag、不 bump 版本；产物发布由 publish-artifacts.ps1 负责；
#   4) 只提交源码变更，不把本脚本以外的工具配置带上去。
#
# 用法：
#   pwsh scripts/github-sync.ps1 -Message "feat: xxx"
#   pwsh scripts/github-sync.ps1 -DryRun
param(
    [string]$Message = "",
    [switch]$DryRun
)

$ErrorActionPreference = "Stop"
$repo = Split-Path -Parent $PSScriptRoot
Set-Location $repo

if (-not (Test-Path (Join-Path $repo ".git"))) { throw "不是 git 仓库：$repo" }

$remote = (git remote get-url origin 2>$null)
if (-not $remote) { throw "未配置 origin；先执行：git remote add origin <github-url>" }
if ($remote -notmatch 'github\.com|ssh\.github\.com|@gh-man-') { throw "origin 不是 GitHub：$remote" }

$branch = (git branch --show-current)
if ($branch -ne "main") { throw "当前分支是 $branch；同步只从 main 推送" }

git add -A
if ($LASTEXITCODE -ne 0) { throw "git add 失败" }

$staged = @(git diff --cached --name-only)
if ($staged.Count -eq 0) { "没有需要同步的变更"; exit 0 }

# 禁止提交的文件（目录/扩展名/密钥）
$forbidden = @(
    '(^|/)(target|node_modules|build|\.cache|dist/out|dist/stage|dist/tmp)(/|$)',
    '\.(pdb|ilk|obj|o|a|lib|log|tmp|bak|env|key|pem|zip|exe|msi|deb|rpm|iso)$',
    '(^|/)\.env($|\.)',
    '(^|/)id_(rsa|ed25519)($|\.)'
)
$bad = @()
foreach ($f in $staged) {
    foreach ($p in $forbidden) {
        if ($f -match $p) { $bad += $f; break }
    }
}
if ($bad.Count -gt 0) {
    "拒绝提交以下文件（属于构建中间产物/敏感文件）："
    $bad | ForEach-Object { "  $_" }
    "已取消暂存；请调整 .gitignore 或移出仓库后重试。"
    git reset | Out-Null
    exit 1
}

"待同步文件（$($staged.Count)）："
$staged | Select-Object -First 20 | ForEach-Object { "  $_" }
if ($staged.Count -gt 20) { "  ... 其余 $($staged.Count - 20) 个" }

if ($DryRun) { "DryRun：未提交、未推送"; exit 0 }

if (-not $Message) {
    $Message = "sync: auto $(Get-Date -Format 'yyyy-MM-dd HH:mm') $($env:COMPUTERNAME)"
}
git commit -m $Message
if ($LASTEXITCODE -ne 0) { throw "git commit 失败" }

# 只推 main；不推 tag、不建 Release、不改版本号
git push origin "HEAD:main"
if ($LASTEXITCODE -ne 0) {
    "推送失败：请确认已登录 GitHub（Git Credential Manager）或配置 PAT/SSH。"
    exit 1
}
"已同步到 GitHub：$remote ($branch)"
