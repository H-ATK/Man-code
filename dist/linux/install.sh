#!/bin/sh
# Man Language toolchain -- Linux/macOS installer (portable tarball layout).
#
# L7p / spec ch.14 s3.9: per-prefix install, no admin unless prefix needs it,
# PATH via a symlink only (no shell-profile edits), never touches system LLVM.
#
# Usage:
#   ./install.sh                      # install to ~/.local (no sudo)
#   ./install.sh --prefix /usr/local  # may need sudo
#   ./install.sh --uninstall          # remove the symlink + files we installed
#   ./install.sh --force              # overwrite an existing installation
#
# What it does:
#   1. copies bin/lanc, README.md, mans.toml, manifest.json under <prefix>/lib/man
#   2. symlinks <prefix>/bin/lanc -> <prefix>/lib/man/bin/lanc
#   3. prints the PATH line to add (it does NOT edit your shell profile)
#
# What it does NOT do (spec s3.9.10): edit .bashrc/.zshrc, overwrite system
# clang/LLVM, download anything, install an OS service.

set -eu

prefix="${PREFIX:-$HOME/.local}"
force=0
uninstall=0

while [ $# -gt 0 ]; do
    case "$1" in
        --prefix) prefix="${2:?--prefix needs a directory}"; shift 2 ;;
        --prefix=*) prefix="${1#--prefix=}"; shift ;;
        --force) force=1; shift ;;
        --uninstall) uninstall=1; shift ;;
        -h|--help) sed -n '2,20p' "$0"; exit 0 ;;
        *) echo "unknown option: $1" >&2; exit 2 ;;
    esac
done

# Absolute prefix (relative prefixes break the symlink).
case "$prefix" in
    /*) ;;
    *) prefix="$(cd "$prefix" 2>/dev/null && pwd || (mkdir -p "$prefix" && cd "$prefix" && pwd))" ;;
esac

libdir="$prefix/lib/man"
bindir="$prefix/bin"
manifest="$libdir/manifest.json"

if [ "$uninstall" = "1" ]; then
    # 软链或（ln 不可用时的）副本，两种都要删
    if [ -e "$bindir/lanc" ] || [ -L "$bindir/lanc" ]; then rm -f "$bindir/lanc"; fi
    if [ -d "$libdir" ]; then rm -rf "$libdir"; fi
    echo "removed: $bindir/lanc, $libdir"
    echo "PATH: nothing to undo (we never edited your shell profile)."
    exit 0
fi

# ---- sanity: are we inside an unpacked portable package? ---------------------
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
# install.sh 就在包**根**，所以 root 就是它自己所在目录（不是 ../）。
root=$here

if [ ! -f "$root/bin/lanc" ]; then
    echo "error: $root/bin/lanc not found -- run this from an unpacked package" >&2
    exit 2
fi
if [ ! -f "$root/manifest.json" ]; then
    echo "error: $root/manifest.json missing -- the package is incomplete" >&2
    exit 2
fi

if [ -e "$libdir" ] && [ "$force" != "1" ]; then
    echo "error: $libdir already exists (use --force to overwrite, --uninstall to remove)" >&2
    exit 1
fi

# ---- copy -------------------------------------------------------------------
rm -rf "$libdir"
mkdir -p "$libdir/bin" "$bindir"
cp "$root/bin/lanc" "$libdir/bin/lanc"
# 压缩包里的 `lanc` 已经带执行位；`chmod` 在极简环境（例如 git 自带的 57 个
# 工具的 usr/bin）可能没有，所以缺它不算失败。
chmod 755 "$libdir/bin/lanc" 2>/dev/null || true
for f in README.md mans.toml manifest.json; do
    [ -f "$root/$f" ] && cp "$root/$f" "$libdir/$f"
done
[ -d "$root/targets" ] && cp -R "$root/targets" "$libdir/targets" 2>/dev/null || true

# 优先软链；有些环境（极简 sh、不支持软链的文件系统）没有 `ln` 或是 FAT，
# 这时退化成**副本**——功能一样，只是升级时要重装。
if ln -sf "$libdir/bin/lanc" "$bindir/lanc" 2>/dev/null; then
    link_kind="symlink -> $libdir/bin/lanc"
else
    cp "$libdir/bin/lanc" "$bindir/lanc"
    chmod 755 "$bindir/lanc" 2>/dev/null || true
    link_kind="copy（该环境没有 ln）"
fi
echo "  $bindir/lanc  [$link_kind]"
# ---- report -----------------------------------------------------------------
echo "installed:"
echo "  $libdir/bin/lanc"
echo "  $bindir/lanc -> $libdir/bin/lanc"
echo ""
if command -v lanc >/dev/null 2>&1; then
    echo "self-check:"
    lanc doctor || true
else
    echo "add this to your shell profile (we did NOT edit it for you):"
    echo "  export PATH=\"$bindir:\$PATH\""
    echo ""
    echo "then:  lanc doctor"
fi
