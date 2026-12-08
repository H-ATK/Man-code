@echo off
rem 质量门的入口：Windows 上直接双击或从终端调用都行。
rem
rem 为什么需要这一层：Windows 默认执行策略禁止运行 .ps1，
rem 这里用 -ExecutionPolicy Bypass 只对这一次调用放行，不改系统设置。

powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0check.ps1" %*
exit /b %ERRORLEVEL%
