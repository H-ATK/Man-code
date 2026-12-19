# sync-workspace.ps1 — 兼容脚本（2026-12-19 起设计文档/规划清单已入项目仓；当前 mirrors=[]）
# 若将来需要 Desktop→workspace 镜像，在 workspace-manifest.json 的 mirrors 增加映射；当前无镜像。
# 用法：
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\sync-workspace.ps1
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\sync-workspace.ps1 -Check
#
# 规则：
#   - 方向：Desktop 工作副本 → 仓库 workspace/ 镜像（单向覆盖；当前为空）；
#   - -Check：只比较，不写入；有差异退出码 1（用于 CI/提交前校验）；
#   - 工具链/产物/密钥不在镜像范围（见 workspace/README.md）。
param(
    [switch]$Check
)

$ErrorActionPreference = "Stop"
$repo = Split-Path -Parent $PSScriptRoot
$ws = Join-Path $repo "workspace"
$manifestPath = Join-Path $ws "restore\workspace-manifest.json"
if (-not (Test-Path $manifestPath)) { throw "找不到清单：$manifestPath" }
$m = Get-Content -LiteralPath $manifestPath -Raw -Encoding UTF8 | ConvertFrom-Json
$basePath = $m.basePathDefault
if (-not (Test-Path $basePath)) { throw "Desktop 工作区不存在：$basePath" }

function Get-DirFiles([string]$dir) {
    if (-not (Test-Path $dir)) { return @() }
    return @(Get-ChildItem -LiteralPath $dir -Recurse -File | ForEach-Object {
        $_.FullName.Substring($dir.Length).TrimStart('\')
    })
}

$changes = New-Object System.Collections.Generic.List[string]
$errors = New-Object System.Collections.Generic.List[string]

foreach ($mir in $m.mirrors) {
    $dst = Join-Path $ws ($mir.source -replace '/', '\')       # workspace 镜像
    $src = Join-Path $basePath ($mir.target -replace '/', '\')  # Desktop 工作副本

    if ($mir.type -eq "dir") {
        if (-not (Test-Path $src)) { $errors.Add("缺少工作副本目录：$src"); continue }
        $srcFiles = Get-DirFiles $src
        $dstFiles = Get-DirFiles $dst
        $all = @($srcFiles + $dstFiles | Sort-Object -Unique)
        foreach ($rel in $all) {
            $s = Join-Path $src $rel
            $d = Join-Path $dst $rel
            $sOk = Test-Path $s; $dOk = Test-Path $d
            if (-not $sOk) { $changes.Add("删除：$($mir.target)\$rel"); continue }
            if (-not $dOk) { $changes.Add("新增：$($mir.target)\$rel"); continue }
            $hs = (Get-FileHash -LiteralPath $s -Algorithm SHA256).Hash
            $hd = (Get-FileHash -LiteralPath $d -Algorithm SHA256).Hash
            if ($hs -ne $hd) { $changes.Add("更新：$($mir.target)\$rel") }
        }
        if (-not $Check -and $changes.Count -gt 0) {
            if (Test-Path $dst) { Remove-Item -LiteralPath $dst -Recurse -Force }
            New-Item -ItemType Directory -Force -Path $dst | Out-Null
            Copy-Item -Path (Join-Path $src "*") -Destination $dst -Recurse -Force
        }
    } else {
        if (-not (Test-Path $src)) { $errors.Add("缺少工作副本文件：$src"); continue }
        $sOk = Test-Path $src; $dOk = Test-Path $dst
        if (-not $dOk) { $changes.Add("新增：$($mir.target)") }
        elseif ((Get-FileHash -LiteralPath $src).Hash -ne (Get-FileHash -LiteralPath $dst).Hash) {
            $changes.Add("更新：$($mir.target)")
        }
        if (-not $Check -and $changes.Count -gt 0) {
            $parent = Split-Path -Parent $dst
            if ($parent) { New-Item -ItemType Directory -Force -Path $parent | Out-Null }
            Copy-Item -LiteralPath $src -Destination $dst -Force
        }
    }
}

if ($errors.Count -gt 0) {
    "工作副本缺失："
    $errors | ForEach-Object { "  $_" }
    exit 1
}

$unique = @($changes | Sort-Object -Unique)
if ($Check) {
    if ($unique.Count -eq 0) { "镜像已最新（workspace/ 与 Desktop 工作副本一致）"; exit 0 }
    "镜像有 $($unique.Count) 处差异："
    $unique | Select-Object -First 50 | ForEach-Object { "  $_" }
    if ($unique.Count -gt 50) { "  ... 其余 $($unique.Count - 50) 处" }
    exit 1
}

if ($unique.Count -eq 0) { "镜像已最新，无需同步"; exit 0 }
"已同步 $($unique.Count) 处："
$unique | Select-Object -First 50 | ForEach-Object { "  $_" }
if ($unique.Count -gt 50) { "  ... 其余 $($unique.Count - 50) 处" }
"下一步：运行 scripts\github-sync.ps1 -Message `"docs: 同步工作环境备份`""
