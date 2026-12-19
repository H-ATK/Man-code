# restore-workspace.ps1 — 从 GitHub 备份恢复 Man 工作环境
# 用法：
#   powershell -NoProfile -ExecutionPolicy Bypass -File workspace\restore\restore-workspace.ps1 -BasePath C:\Users\20823\Desktop
#   -SkipRepos       只恢复设计文档/Gate/清单，不克隆四仓库
#   -SkipToolchain   不提示/安装工具链（默认只打印命令）
#   -InstallToolchain 实际执行 环境准备\下载大文件.ps1
#
# 说明：本脚本以 workspace 备份镜像为准恢复文档；Desktop 上已有的未备份改动请先手动备份。
param(
    [string]$BasePath = "C:\Users\20823\Desktop",
    [switch]$SkipRepos,
    [switch]$SkipToolchain,
    [switch]$InstallToolchain
)

$ErrorActionPreference = "Stop"
$scriptDir = $PSScriptRoot
$workspaceRoot = Split-Path -Parent $scriptDir
$manifestPath = Join-Path $scriptDir "workspace-manifest.json"

if (-not (Test-Path $manifestPath)) { throw "找不到清单：$manifestPath" }
$m = Get-Content -LiteralPath $manifestPath -Raw -Encoding UTF8 | ConvertFrom-Json
if (-not $BasePath) { $BasePath = $m.basePathDefault }
New-Item -ItemType Directory -Force -Path $BasePath | Out-Null

"=== 1. 四产品仓库 ==="
if ($SkipRepos) {
    "跳过（-SkipRepos）"
} else {
    foreach ($r in $m.repos) {
        $p = Join-Path $BasePath $r.path
        if (Test-Path (Join-Path $p ".git")) {
            "更新：$($r.path)"
            git -C $p fetch --prune
            if ($LASTEXITCODE -ne 0) { throw "git fetch 失败：$($r.path)" }
            git -C $p checkout $r.branch
            git -C $p pull --ff-only
            if ($LASTEXITCODE -ne 0) { throw "git pull 失败：$($r.path)" }
        } else {
            "克隆：$($r.remote) -> $p"
            git clone --branch $r.branch $r.remote $p
            if ($LASTEXITCODE -ne 0) {
                throw "git clone 失败：$($r.remote)。检查 SSH 别名 gh-man-code / deploy key，或把 remote 改成 HTTPS 后登录。"
            }
        }
    }
}

"`n=== 2. 兼容镜像（当前为空；设计文档/规划清单已随项目仓恢复） ==="
foreach ($mir in $m.mirrors) {
    $src = Join-Path $workspaceRoot ($mir.source -replace '/', '\')
    $dst = Join-Path $BasePath ($mir.target -replace '/', '\')
    if (-not (Test-Path $src)) { throw "镜像源不存在：$src" }
    if ($mir.type -eq "dir") {
        if (Test-Path $dst) { "覆盖文档目录：$($mir.target)" } else { "创建文档目录：$($mir.target)" }
        New-Item -ItemType Directory -Force -Path $dst | Out-Null
        Copy-Item -Path (Join-Path $src "*") -Destination $dst -Recurse -Force
    } else {
        "覆盖文件：$($mir.target)"
        $parent = Split-Path -Parent $dst
        if ($parent) { New-Item -ItemType Directory -Force -Path $parent | Out-Null }
        Copy-Item -LiteralPath $src -Destination $dst -Force
    }
}

"`n=== 3. 完整性检查 ==="
$missing = @()
foreach ($c in $m.checks) {
    $p = Join-Path $BasePath ($c -replace '/', '\')
    if (-not (Test-Path $p)) { $missing += $p } else { "OK  $p" }
}
if ($missing.Count -gt 0) {
    "缺少以下文件（请检查克隆/恢复）："
    $missing | ForEach-Object { "  MISSING $_" }
    exit 1
}

"`n=== 4. 工具链 ==="
if ($SkipToolchain) {
    "跳过（-SkipToolchain）"
} else {
    $boot = Join-Path $BasePath ($m.toolchain.bootstrap -replace '/', '\')
    if (Test-Path $boot) {
        if ($InstallToolchain) {
            "执行工具链安装：$boot"
            powershell -NoProfile -ExecutionPolicy Bypass -File $boot
            if ($LASTEXITCODE -ne 0) { "工具链脚本返回非 0（$LASTEXITCODE），请按脚本提示检查。" }
        } else {
            "工具链未安装/未验证。需要时运行："
            "  powershell -NoProfile -ExecutionPolicy Bypass -File `"$boot`""
            "（LLVM/Rust/QEMU 等大文件不入库，由脚本重新下载；签名/密钥需重新配置）"
        }
    } else {
        "未找到工具链脚本：$boot"
    }
}

"`n=== 恢复完成 ==="
"下一步："
"  1) 读 $BasePath\Man语言开发\HANDOFF.md 与 status\manifest.json；"
"  2) 跑 $BasePath\Man语言开发\scripts\check.cmd；"
"  3) 按 $BasePath\Man语言开发\规划清单\Man三环Gate清单.md 的 Gate 顺序继续（不跳环、不写工期）。"
