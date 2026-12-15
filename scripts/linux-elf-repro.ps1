# linux-elf-repro.ps1 — GAP-25 Linux/ELF 目标产物重建可复现（第 172 轮）
#
# 在 Windows 上用 Rust 的 x86_64-unknown-linux-musl 目标交叉构建静态 `lanc`：
#   1) cargo build --release ...
#   2) cargo clean --target x86_64-unknown-linux-musl
#   3) 再 build 一次，比较两次 SHA-256 / 字节数
# 可选 -RunSmoke：随后跑 scripts/linux-smoke.ps1 -Quick（QEMU + Alpine 里执行 /tmp/lanc --version 等）。
#
# 诚实说明：这是 Windows 宿主的 Linux-target 交叉构建；不是“Linux 宿主原生构建/全量测试”。
#
# 用法：
#   powershell -File scripts\linux-elf-repro.ps1
#   powershell -File scripts\linux-elf-repro.ps1 -RunSmoke
param(
    [string]$Target = 'x86_64-unknown-linux-musl',
    [string]$Package = 'lanc',
    [string]$Output = 'docs/l9.5/linux-elf-repro.json',
    [string]$RustFlags = '-C linker=rust-lld',
    [switch]$RunSmoke
)

# 注意：cargo 把进度写到 stderr；PS 5.1 在 Stop 模式下会把 2>&1 的 stderr 当终止错误。
$ErrorActionPreference = 'Continue'
$repo = Split-Path -Parent $PSScriptRoot
$outFull = if ([IO.Path]::IsPathRooted($Output)) { $Output } else { Join-Path $repo $Output }
$bin = Join-Path $repo ("target\$Target\release\$Package")
$oldFlags = $env:RUSTFLAGS
$env:RUSTFLAGS = $RustFlags

function Invoke-CargoBuild {
    $t0 = Get-Date
    $out = & cargo build --release -p $Package --target $Target 2>&1
    $code = $LASTEXITCODE
    $dur = [math]::Round(((Get-Date) - $t0).TotalSeconds, 2)
    if ($code -ne 0) {
        Write-Output ($out | Out-String)
        throw "cargo build 失败（exit=$code）"
    }
    if (-not (Test-Path $bin)) { throw "构建成功但找不到产物：$bin" }
    $hash = (Get-FileHash $bin -Algorithm SHA256).Hash.ToLower()
    $size = (Get-Item $bin).Length
    return [pscustomobject]@{ ExitCode = $code; Hash = $hash; Size = $size; Duration = $dur }
}

function Get-ShortCommit {
    try {
        $c = (& git -C $repo rev-parse --short HEAD 2>$null | Out-String).Trim()
        if ($c) { return $c }
    } catch { }
    return 'unknown'
}

try {
    Push-Location $repo
    # 两次都从 clean 开始，避免把增量构建与 clean 构建混比。
    $cleanBefore = & cargo clean --target $Target 2>&1
    $build1 = Invoke-CargoBuild
    $cleanOut = & cargo clean --target $Target 2>&1
    $build2 = Invoke-CargoBuild
    $equal = ($build1.Hash -eq $build2.Hash) -and ($build1.Size -eq $build2.Size)

    $smokeResult = $null
    if ($RunSmoke) {
        $smokeLog = Join-Path ([IO.Path]::GetTempPath()) 'linux-smoke.log'
        $s0 = Get-Date
        $sOut = & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'linux-smoke.ps1') -Quick 2>&1
        $sCode = $LASTEXITCODE
        $smokeResult = [ordered]@{
            script = 'scripts/linux-smoke.ps1'
            mode = 'Quick'
            exit_code = $sCode
            ok = ($sCode -eq 0)
            log = $smokeLog
            duration_seconds = [math]::Round(((Get-Date) - $s0).TotalSeconds, 2)
        }
        if ($sCode -ne 0) { Write-Output ($sOut | Out-String) }
    }

    $report = [ordered]@{
        schema = 1
        tool = 'scripts/linux-elf-repro.ps1'
        generated_at = (Get-Date).ToString('yyyy-MM-ddTHH:mm:sszzz')
        commit = Get-ShortCommit
        target = $Target
        package = $Package
        rustflags = $RustFlags
        host_os = [System.Environment]::OSVersion.VersionString
        artifact = $bin -replace [regex]::Escape($repo + '\'), ''
        build1 = [ordered]@{ hash_sha256 = $build1.Hash; size_bytes = $build1.Size; duration_seconds = $build1.Duration; exit_code = $build1.ExitCode }
        build2 = [ordered]@{ hash_sha256 = $build2.Hash; size_bytes = $build2.Size; duration_seconds = $build2.Duration; exit_code = $build2.ExitCode }
        clean_before = $true
        clean_between = $true
        equal = $equal
        smoke = $smokeResult
        note = 'Windows host cross-build for x86_64-unknown-linux-musl; both builds start from cargo clean --target; not a native Linux-host build or full Linux test suite.'
    }
    $outDir = Split-Path -Parent $outFull
    if ($outDir -and -not (Test-Path $outDir)) { New-Item -ItemType Directory -Force -Path $outDir | Out-Null }
    $json = ($report | ConvertTo-Json -Depth 6) -replace "`r`n", "`n"
    [IO.File]::WriteAllText($outFull, $json + "`n", (New-Object Text.UTF8Encoding($false)))
    Write-Output ("linux-elf-repro: target={0} hash={1} size={2} builds=2 equal={3} smoke={4}" -f $Target, $build1.Hash, $build1.Size, $equal, $(if ($RunSmoke) { $smokeResult.ok } else { 'skipped' }))
    Write-Output ("report -> {0}" -f $outFull)
    if (-not $equal) { exit 1 }
    if ($RunSmoke -and -not $smokeResult.ok) { exit 1 }
} finally {
    $env:RUSTFLAGS = $oldFlags
    Pop-Location
}
