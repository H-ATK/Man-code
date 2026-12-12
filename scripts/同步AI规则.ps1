# 同步AI规则.ps1 — 把 AGENTS.md 的规则改动立即同步到 GitHub
# 只提交 AGENTS.md，不碰源码/产物；用于"规则动态同步"。
# 用法：
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\同步AI规则.ps1
param(
    [string]$Message = "docs: 同步 AI 规则"
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
Set-Location $repo

if (-not (Test-Path (Join-Path $repo 'AGENTS.md'))) { throw "当前仓库没有 AGENTS.md：$repo" }
if (-not (Test-Path (Join-Path $repo '.git'))) { throw "不是 git 仓库：$repo" }

git add AGENTS.md
$staged = @(git diff --cached --name-only)
if ($staged.Count -eq 0) {
    "AGENTS.md 没有变化，不需要同步。"
    exit 0
}

git -c user.name='H-ATK' -c user.email='55687468+H-ATK@users.noreply.github.com' commit -m $Message
if ($LASTEXITCODE -ne 0) { throw "提交失败" }

$env:GIT_TERMINAL_PROMPT = '0'
git push origin main
if ($LASTEXITCODE -ne 0) { throw "推送失败；检查 SSH remote" }

"AGENTS.md 已同步：$((git rev-parse --short HEAD))"
