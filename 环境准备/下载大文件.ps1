# 环境准备\下载大文件.ps1
# 把 Man 开发需要的大文件下载到源码仓库之外，并在仓库内建立构建目录链接。
# 大文件默认目录：%USERPROFILE%\Desktop\Man大文件
# 不会把 LLVM/构建产物写进 Git 跟踪的源码目录。
#
# 用法（Windows PowerShell 5.1）：
#   powershell -NoProfile -ExecutionPolicy Bypass -File 环境准备\下载大文件.ps1
#   powershell -NoProfile -ExecutionPolicy Bypass -File 环境准备\下载大文件.ps1 -使用现有LLVM "C:\Users\20823\llvm"
#   powershell -NoProfile -ExecutionPolicy Bypass -File 环境准备\下载大文件.ps1 -强制下载
param(
    [string]$大文件目录 = (Join-Path $env:USERPROFILE 'Desktop\Man大文件'),
    [string]$使用现有LLVM = (Join-Path $env:USERPROFILE 'llvm'),
    [switch]$强制下载,
    [switch]$跳过Rust检查
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$清单路径 = Join-Path $PSScriptRoot '大文件清单.json'
if (-not (Test-Path $清单路径)) { throw "缺少大文件清单：$清单路径" }
$清单 = Get-Content $清单路径 -Raw -Encoding UTF8 | ConvertFrom-Json
$llvm版本 = $清单.llvm.version
$llvm根 = Join-Path $大文件目录 ("llvm-" + $llvm版本)
$isWindows = ([IO.Path]::DirectorySeparatorChar -eq '\')

function 确保目录([string]$路径) {
    if (-not (Test-Path $路径)) { New-Item -ItemType Directory -Path $路径 -Force | Out-Null }
}
function 检查哈希([string]$文件, [string]$期望) {
    if (-not $期望) { return $true }
    $实际 = (Get-FileHash -Path $文件 -Algorithm SHA256).Hash.ToLower()
    if ($实际 -ne $期望.ToLower()) { throw "SHA256 不匹配：$文件`n期望 $期望`n实际 $实际" }
    return $true
}

确保目录 $大文件目录
"大文件目录：$大文件目录"
"LLVM 版本：$llvm版本"

$llvm可用 = (Test-Path (Join-Path $llvm根 'bin\clang.exe')) -or (Test-Path (Join-Path $llvm根 'bin/clang'))
if ($llvm可用 -and -not $强制下载) {
    "已找到缓存 LLVM：$llvm根"
} elseif ((Test-Path (Join-Path $使用现有LLVM 'bin\clang.exe')) -and -not $强制下载) {
    "使用现有 LLVM：$使用现有LLVM"
    if (Test-Path $llvm根) { Remove-Item $llvm根 -Force -Recurse }
    确保目录 (Split-Path -Parent $llvm根)
    try {
        New-Item -ItemType Junction -Path $llvm根 -Target $使用现有LLVM -Force | Out-Null
        "已建立目录联接：$llvm根 -> $使用现有LLVM"
    } catch {
        "无法建立目录联接，改为直接使用现有目录：$使用现有LLVM"
        $llvm根 = $使用现有LLVM
    }
} else {
    $资产 = if ($isWindows) { $清单.llvm.windows } else { $清单.llvm.linux }
    if (-not $资产 -or -not $资产.url) { throw "清单中没有当前平台的大文件下载地址" }
    $下载目录 = Join-Path $大文件目录 '下载缓存'
    确保目录 $下载目录
    $压缩包 = Join-Path $下载目录 $资产.file
    if (-not (Test-Path $压缩包) -or $强制下载) {
        "下载 $($资产.url)"
        "大小约 $([math]::Round($资产.size/1MB,1)) MB；第一次会较慢，可断点续传请手动下载后放到：$压缩包"
        Invoke-WebRequest -Uri $资产.url -OutFile $压缩包 -UseBasicParsing
    } else {
        "使用已下载缓存：$压缩包"
    }
    检查哈希 $压缩包 $资产.sha256 | Out-Null

    $临时 = Join-Path $大文件目录 '临时解压'
    if (Test-Path $临时) { Remove-Item $临时 -Force -Recurse }
    确保目录 $临时
    "解压 $压缩包"
    & tar -xf $压缩包 -C $临时
    if ($LASTEXITCODE -ne 0) { throw "解压失败；请确认 Windows 自带 tar 支持 .tar.zst，或改用 .tar.xz" }

    $clang = Get-ChildItem $临时 -Recurse -File -Filter clang.exe -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $clang) { $clang = Get-ChildItem $临时 -Recurse -File -Filter clang -ErrorAction SilentlyContinue | Select-Object -First 1 }
    if (-not $clang) { throw "解压后找不到 clang；压缩包布局可能变化" }
    $解压根 = Split-Path -Parent (Split-Path -Parent $clang.FullName)
    if (Test-Path $llvm根) { Remove-Item $llvm根 -Force -Recurse }
    Move-Item $解压根 $llvm根
    Remove-Item $临时 -Force -Recurse -ErrorAction SilentlyContinue
    "已安装 LLVM 到：$llvm根"
}

# 把构建目录放到源码仓库之外，仓库内只留目录联接
$链接表 = @(
    @{ 路径 = (Join-Path $repo 'target'); 目标 = (Join-Path $大文件目录 '构建缓存\Man语言开发\target') },
    @{ 路径 = (Join-Path $repo 'dist\out'); 目标 = (Join-Path $大文件目录 '构建产物\Man语言开发\dist-out') }
)
foreach ($项 in $链接表) {
    确保目录 $项.目标
    if (Test-Path $项.路径) {
        $item = Get-Item $项.路径 -Force
        if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) {
            "目录联接已存在：$($项.路径)"
            continue
        }
        "跳过（已存在且不是联接，请手动确认）：$($项.路径)"
        continue
    }
    确保目录 (Split-Path -Parent $项.路径)
    if ($isWindows) {
        New-Item -ItemType Junction -Path $项.路径 -Target $项.目标 -Force | Out-Null
    } else {
        New-Item -ItemType SymbolicLink -Path $项.路径 -Target $项.目标 -Force | Out-Null
    }
    "已建立目录联接：$($项.路径) -> $($项.目标)"
}

$env:MAN_LLVM = $llvm根
$bin = Join-Path $llvm根 'bin'
if (Test-Path $bin) { $env:PATH = "$bin;$env:PATH" }

""
"环境已就绪："
"  MAN_LLVM = $env:MAN_LLVM"
"  target   -> $((Get-Item (Join-Path $repo 'target') -Force).Target)"
"  dist/out -> $((Get-Item (Join-Path $repo 'dist\out') -Force).Target)"
if (-not $跳过Rust检查) {
    $rust版本 = [string]$清单.rust
    $rustc = Get-Command rustc -ErrorAction SilentlyContinue
    $需要Rust = $true
    if ($rustc) {
        $当前Rust = ((& rustc --version) -join ' ')
        if ($当前Rust -match ([regex]::Escape($rust版本) + '\b')) { $需要Rust = $false }
    }
    if ($需要Rust) {
        "安装 Rust $rust版本 ..."
        $rustup = Get-Command rustup -ErrorAction SilentlyContinue
        if ($rustup) {
            & rustup toolchain install $rust版本 --profile minimal --component rustfmt --component clippy
            if ($LASTEXITCODE -ne 0) { throw "rustup toolchain install 失败" }
            & rustup default $rust版本
            if ($LASTEXITCODE -ne 0) { throw "rustup default 失败" }
        } else {
            $rustup资产 = if ($isWindows) { $清单.rustup.windows } else { $清单.rustup.linux }
            if (-not $rustup资产) { throw "未找到 rustup 下载信息" }
            $下载目录 = Join-Path $大文件目录 '下载缓存'
            确保目录 $下载目录
            $rustupExe = Join-Path $下载目录 $rustup资产.file
            if (-not (Test-Path $rustupExe)) {
                "下载 $($rustup资产.url)"
                Invoke-WebRequest -Uri $rustup资产.url -OutFile $rustupExe -UseBasicParsing
            }
            try {
                $shaContent = (Invoke-WebRequest -Uri $rustup资产.sha256_url -UseBasicParsing).Content
                if ($shaContent -is [byte[]]) { $shaText = [Text.Encoding]::UTF8.GetString($shaContent) } else { $shaText = [string]$shaContent }
                $sha = ([regex]::Match($shaText, '[0-9a-fA-F]{64}')).Value
                if ($sha) { 检查哈希 $rustupExe $sha | Out-Null }
            } catch {
                "[警告] 未能校验 rustup-init SHA256：$($_.Exception.Message)"
            }
            & $rustupExe -y --default-toolchain $rust版本 --profile minimal --component rustfmt --component clippy --no-modify-path
            if ($LASTEXITCODE -ne 0) { throw "rustup-init 失败" }
        }
        $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
    }
    $rustc = Get-Command rustc -ErrorAction SilentlyContinue
    if ($rustc) { "  rustc    = $((& rustc --version) -join ' ')" } else { "[警告] Rust 安装后仍找不到 rustc。" }
}
""
"下一步："
"  powershell -NoProfile -ExecutionPolicy Bypass -File scripts\check.cmd"
"注意：本脚本只修改当前 PowerShell 会话的 MAN_LLVM/PATH；新开终端需重新执行。"
if ($MyInvocation.InvocationName -ne '.') { "提示：如果希望在当前终端保留 MAN_LLVM/PATH，请用点源运行： . .\环境准备\下载大文件.ps1" }
