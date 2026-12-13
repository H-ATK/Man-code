# D66 H3：规模压测（夜间/发布前跑，不进 check.cmd）
#
# 用法：powershell -NoProfile -ExecutionPolicy Bypass -File scripts\stress-h3.ps1 [-Scale 1.0]
# 记录：每例耗时 + 峰值工作集；报告写到 %TEMP%\man-h3-report.txt。
param([double]$Scale = 1.0)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$env:PATH = "$env:USERPROFILE\llvm\bin;$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\git\cmd;$env:PATH"
$env:MAN_H3_SCALE = "$Scale"
Push-Location $root
try {
    cargo test -p lanc --test stress_h3 -- --ignored --nocapture --test-threads=1
    if ($LASTEXITCODE -ne 0) { throw 'H3 stress failed' }
}
finally {
    Pop-Location
    Remove-Item Env:\MAN_H3_SCALE -ErrorAction SilentlyContinue
}
Write-Host 'H3 STRESS PASSED'