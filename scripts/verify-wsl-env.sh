#!/usr/bin/env sh
# verify-wsl-env.sh - WSL Ubuntu 只读环境复扫（task-14；不跑 cargo/构建/安装/网络下载；不改仓库）
# 用法（由 scripts/verify-wsl-env.ps1 调用；也可手动）：
#   wsl.exe -d Ubuntu -u root -e sh /mnt/c/Users/20823/Desktop/Man语言开发/scripts/verify-wsl-env.sh
# 输出 KEY=VALUE 行，供 PowerShell 解析成 JSON。只读：cat/uname/command -v/--version/git rev-parse/ls。
REPO=/mnt/c/Users/20823/Desktop/Man语言开发
if [ ! -d "$REPO/.git" ]; then
  for d in /mnt/c/Users/20823/Desktop/Man*/; do
    if [ -d "$d/.git" ] && [ -f "$d/Cargo.toml" ]; then REPO=${d%/}; break; fi
  done
fi
gitr() { git -c safe.directory="$REPO" -C "$REPO" "$@"; }
echo "PROBE=wsl-ubuntu-readonly"
echo "PROBE_TIME_UTC=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
echo "USER=$(id -un 2>/dev/null) UID=$(id -u 2>/dev/null)"
if [ -r /etc/os-release ]; then . /etc/os-release; echo "OS_NAME=$NAME"; echo "OS_VERSION_ID=$VERSION_ID"; echo "OS_PRETTY=$PRETTY_NAME"; fi
echo "KERNEL=$(uname -a)"
echo "PATH=$PATH"
if [ -d "$HOME/.cargo/bin" ]; then echo "HOME_CARGO_BIN=yes"; PATH="$HOME/.cargo/bin:$PATH"; else echo "HOME_CARGO_BIN=no"; fi
echo "PROXY_ENV=http_proxy=${http_proxy:-<unset>} https_proxy=${https_proxy:-<unset>} HTTP_PROXY=${HTTP_PROXY:-<unset>} HTTPS_PROXY=${HTTPS_PROXY:-<unset>}"
for t in rustc cargo clang ld.lld llvm-as llvm-dwarfdump llvm-readobj llvm-readelf llvm-nm llvm-objcopy llvm-objdump lld-link qemu-system-x86_64 qemu-system-aarch64 qemu-system-riscv64 qemu-system-riscv32 gcc g++ make git python3 curl; do
  if command -v "$t" >/dev/null 2>&1; then echo "TOOL_PRESENT:$t=$(command -v "$t")"; else echo "TOOL_MISSING:$t"; fi
done
for t in rustc cargo clang ld.lld llvm-as qemu-system-x86_64 gcc git python3; do
  if command -v "$t" >/dev/null 2>&1; then v=$("$t" --version 2>&1 | head -n1); echo "TOOL_VERSION:$t=$v"; fi
done
if [ -d "$REPO" ]; then echo "REPO_MOUNT=yes"; echo "REPO_GIT_HEAD=$(gitr rev-parse --short HEAD 2>&1 | head -n1)"; echo "REPO_TOP=$(gitr rev-parse --show-toplevel 2>&1 | head -n1)"; else echo "REPO_MOUNT=no"; fi
for u in /root/.cargo/bin /home/gumeng/.cargo/bin; do if [ -d "$u" ]; then echo "CARGO_BIN_DIR:$u=yes"; else echo "CARGO_BIN_DIR:$u=no"; fi; done
echo "WSL_ENV_PROBE_DONE=1"
