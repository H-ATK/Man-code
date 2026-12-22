#!/bin/sh
# package-full.sh - build the "full" (self-contained) Man toolchain tarball on Linux.
#
# D53: the language ships its own private LLVM/LLD backend so the user needs no
# system LLVM. This script mirrors dist/package.ps1 -Full for Linux:
#
#   <pkg>/bin/lanc                     (musl-static or glibc, as given)
#   <pkg>/lib/man/llvm/bin/{clang,ld.lld,llvm-as,llvm-objcopy,llvm-dwarfdump}
#   <pkg>/lib/man/llvm/lib/*.so*       (non-system shared libs those tools need)
#   <pkg>/README.md, mans.toml, LICENSE, manifest.json
#   <pkg>/sbom.spdx.json               (SPDX-2.3; F-01/IR-22: same shape as dist/sbom.ps1)
#   <pkg>/man-env.sh                   (exports LD_LIBRARY_PATH for the bundled libs)
#
# 481 (2026-12-22, F-01/IR-22): the full tar now carries sbom.spdx.json in the
# package root, listed in manifest.files (same order as dist/package.ps1 step 3b:
# manifest -> SBOM -> add SBOM entry to manifest -> archive).  Generating the
# SBOM needs python3 (same dependency make-deb.py/make-rpm.py already have); if
# it is missing the script fails instead of silently shipping an SBOM-less tar.
# `MAN_COMMIT` (40-char sha in CI) is recorded in manifest/SBOM; when unset the
# value is `unknown` (local fixture builds) and audit `--expect-commit` catches it.
#
# lanc resolves tools via: MAN_LLVM -> MAN_HOME/lib/man/llvm/bin ->
# <exe>/../lib/man/llvm/bin -> PATH, so an unzipped tree works as-is.
#
# Usage:
#   sh dist/linux/package-full.sh            # uses `lanc` from PATH or ./target/release/lanc
#   sh dist/linux/package-full.sh --dry-run  # print what would be bundled, build nothing
#   LANC=./target/x86_64-unknown-linux-musl/release/lanc LLVM_BIN=/usr/lib/llvm20/bin \
#       sh dist/linux/package-full.sh
#   OUT=/tmp/man-out LANC=... LLVM_BIN=... sh dist/linux/package-full.sh   # TEMP output (never dist/out)
#
# NOTE: dry-run is the safe way to validate this script on a host without LLVM.
# NOTE: OUT defaults to <repo>/dist/out (release path).  Local verification must
#       set OUT to a TEMP directory so it never touches dist/out or dist/stage.
set -eu

DRY=0
[ "${1:-}" = "--dry-run" ] && DRY=1

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
OUT=${OUT:-$ROOT/dist/out}
LANC=${LANC:-}
if [ -z "$LANC" ]; then
    if command -v lanc >/dev/null 2>&1; then LANC=$(command -v lanc); else LANC=$ROOT/target/release/lanc; fi
fi
LLVM_BIN=${LLVM_BIN:-}
if [ -z "$LLVM_BIN" ] && command -v llvm-as >/dev/null 2>&1; then
    LLVM_BIN=$(dirname "$(command -v llvm-as)")
fi
VERSION=$(sed -n 's/^version *= *"\([^"]*\)".*/\1/p' "$ROOT/Cargo.toml" | head -n1)
[ -n "$VERSION" ] || VERSION=0.1.0
HOST=$(uname -s | tr 'A-Z' 'a-z')-$(uname -m)
TOOLS="clang ld.lld llvm-as llvm-objcopy llvm-dwarfdump"

die() { echo "error: $*" >&2; exit 1; }

[ -f "$LANC" ] || die "lanc not found: $LANC (set LANC=...)"
# 第 196 轮修复：LANC 可能是相对路径（如 release 里 LANC=target/release/lanc）。
# 下面生成 mans.lock 时会 `cd "$lock_tmp"`，相对路径就找不到了 → 之前 `|| true` 吞掉，
# 包里没有 mans.lock，doctor D12 会报 E-PKG-LOCK。这里先转成绝对路径。
case "$LANC" in
    /*) ;;
    *) LANC="$(CDPATH= cd -- "$(dirname -- "$LANC")" && pwd)/$(basename -- "$LANC")" ;;
esac
[ -n "$LLVM_BIN" ] && [ -d "$LLVM_BIN" ] || die "LLVM bin dir not found (set LLVM_BIN=...)"

echo "== Man full package (linux): $VERSION / $HOST =="
echo "lanc:     $LANC"
echo "llvm bin: $LLVM_BIN"

STAGE=${OUT%/}/stage-full
if [ "$DRY" -eq 1 ]; then
    echo "-- dry run: would copy --"
    for t in $TOOLS; do printf '  %s\n' "$LLVM_BIN/$t"; done
    echo "  (plus non-system shared libs reported by ldd)"
    echo "  sbom.spdx.json (SPDX-2.3; requires python3 + dist/linux/make-sbom.py)"
    exit 0
fi

# 481 (F-01/IR-22): SBOM generation is mandatory for the release tar.  Resolve
# the interpreter early (fail fast, before copying ~550MB of LLVM payload).
PYTHON=${PYTHON:-}
if [ -z "$PYTHON" ]; then
    if command -v python3 >/dev/null 2>&1; then
        PYTHON=python3
    elif command -v python >/dev/null 2>&1; then
        PYTHON=python
    else
        die "python3 is required to generate sbom.spdx.json (same dependency as make-deb.py/make-rpm.py)"
    fi
fi

rm -rf "$STAGE"
mkdir -p "$STAGE/bin" "$STAGE/lib/man/llvm/bin" "$STAGE/lib/man/llvm/lib"
cp "$LANC" "$STAGE/bin/lanc"
chmod 755 "$STAGE/bin/lanc"
cp "$ROOT/README.md" "$STAGE/README.md" 2>/dev/null || true
cp "$ROOT/mans.toml" "$STAGE/mans.toml" 2>/dev/null || true
# doctor D12 runs `pkg verify` in the package root: ship a matching (0-dep) lock.
lock_tmp=$(mktemp -d)
if [ -f "$STAGE/mans.toml" ]; then
    cp "$STAGE/mans.toml" "$lock_tmp/mans.toml"
    ( cd "$lock_tmp" && "$LANC" pkg lock >/dev/null 2>&1 ) && cp "$lock_tmp/mans.lock" "$STAGE/mans.lock" 2>/dev/null || true
fi
rm -rf "$lock_tmp"
cp "$ROOT/LICENSE" "$STAGE/LICENSE" 2>/dev/null || true

for t in $TOOLS; do
    src=""
    if [ -x "$LLVM_BIN/$t" ]; then
        src="$LLVM_BIN/$t"
    elif command -v "$t" >/dev/null 2>&1; then
        # Distro layouts differ: e.g. Alpine puts ld.lld in /usr/bin as a symlink.
        src=$(command -v "$t")
    fi
    [ -n "$src" ] || die "missing tool: $t (LLVM_BIN=$LLVM_BIN)"
    # -L: distro tools are often symlinks (/usr/bin/clang -> ../lib/llvm20/bin/clang);
    # without dereferencing the bundle would contain dangling links.
    cp -L "$src" "$STAGE/lib/man/llvm/bin/$t"
    [ -L "$STAGE/lib/man/llvm/bin/$t" ] && die "bundled $t is still a symlink"
    chmod 755 "$STAGE/lib/man/llvm/bin/$t"
    echo "$src" >> "$STAGE/lib/man/llvm/tool-sources.txt"
done

# Bundle shared-library dependencies that are NOT part of the base system.
# We keep libc / libm / loader / libpthread / libdl / librt out: those are
# provided by any Linux (glibc or musl) install.
if command -v ldd >/dev/null 2>&1; then
    while read -r toolpath; do
        ldd "$toolpath" 2>/dev/null | awk '/=> \//{print $3} /^\t\//{print $1}' || true
    done < "$STAGE/lib/man/llvm/tool-sources.txt" | sort -u | while read -r lib; do
        [ -n "$lib" ] || continue
        case "$(basename "$lib")" in
            libc.so*|libm.so*|libpthread.so*|libdl.so*|librt.so*|ld-linux*|ld-musl*) continue ;;
        esac
        cp -n "$lib" "$STAGE/lib/man/llvm/lib/" 2>/dev/null || true
    done
fi
rm -f "$STAGE/lib/man/llvm/tool-sources.txt"

cat > "$STAGE/man-env.sh" <<'EOF'
# Source this before running bin/lanc if the bundled LLVM tools need private libs.
# 第 196 轮修复：被 `source` 时 `$0` 是 shell 而不是本文件（原来会算错根目录）；
# 优先用 bash 的 BASH_SOURCE，其次按 $0，再从上身目录向上找包根；直接 `sh man-env.sh`
# 执行时无法影响父 shell（这是 POSIX 限制），请用 `. ./man-env.sh` 或 `source`。
_man_self=${BASH_SOURCE:-$0}
_man_root=$(CDPATH= cd -- "$(dirname -- "$_man_self")" 2>/dev/null && pwd || pwd)
if [ ! -d "$_man_root/lib/man/llvm/lib" ]; then
    _man_root=$PWD
    while [ "$_man_root" != "/" ] && [ ! -d "$_man_root/lib/man/llvm/lib" ]; do
        _man_root=$(dirname -- "$_man_root")
    done
fi
if [ -d "$_man_root/lib/man/llvm/lib" ]; then
    LD_LIBRARY_PATH="$_man_root/lib/man/llvm/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
    export LD_LIBRARY_PATH
fi
unset _man_root _man_self
EOF
chmod 755 "$STAGE/man-env.sh"

# manifest.json (same schema as the Windows package, plus llvm_bundled)
files_json=$(cd "$STAGE" && find . -type f | sed 's|^\./||' | sort | while read -r f; do
    sum=$(sha256sum "$f" | cut -d' ' -f1)
    size=$(wc -c < "$f" | tr -d ' ')
    printf '{"path":"%s","bytes":%s,"sha256":"%s"},' "$f" "$size" "$sum"
done | sed 's/,$//')
# 第 196 轮修复：原来把 `--version` 传给了 sed（GNU sed 会打印自己的版本后退出），
# manifest.llvm 记录的不是 LLVM 版本；现在从 llvm-as --version 的输出提取。
llvm_ver=$("$LLVM_BIN/llvm-as" --version 2>/dev/null | sed -n 's/.*version \([0-9][0-9.]*\).*/\1/p' | head -n1 || true)
[ -n "$llvm_ver" ] || llvm_ver=unknown
# Keep the single-line `"llvm":"..."` shape: release.yml greps for '"llvm":"23.1.7"'.
write_manifest() {
    cat > "$STAGE/manifest.json" <<EOF
{"schema":1,"product":"man-lang","version":"$VERSION","commit":"${MAN_COMMIT:-unknown}",
 "llvm":"$llvm_ver","host":"$HOST","kind":"portable-tar-full",
 "llvm_bundled":true,"llvm_dir":"lib/man/llvm/bin",
 "crt":"bundled-non-system-so (sysroot gap: libc/CRT provided by the host)",
 "files":[$files_json]}
EOF
}
write_manifest

# 481 (F-01/IR-22): generate sbom.spdx.json from the initial manifest, then add
# its own bytes/sha256 to manifest.files (mirrors dist/package.ps1 step 3b).
"$PYTHON" "$ROOT/dist/linux/make-sbom.py" --manifest "$STAGE/manifest.json" --out "$STAGE/sbom.spdx.json"
sbom_bytes=$(wc -c < "$STAGE/sbom.spdx.json" | tr -d ' ')
sbom_hash=$(sha256sum "$STAGE/sbom.spdx.json" | cut -d' ' -f1)
files_json="$files_json,{\"path\":\"sbom.spdx.json\",\"bytes\":$sbom_bytes,\"sha256\":\"$sbom_hash\"}"
write_manifest
[ -f "$STAGE/sbom.spdx.json" ] || die "sbom.spdx.json missing after generation"
grep -q '"path":"sbom.spdx.json"' "$STAGE/manifest.json" || die "manifest.json does not list sbom.spdx.json"
grep -q 'LicenseRef-MITNC-1.0' "$STAGE/sbom.spdx.json" || die "sbom.spdx.json does not declare LicenseRef-MITNC-1.0"
echo "sbom:     $STAGE/sbom.spdx.json ($sbom_bytes bytes, sha256 $sbom_hash)"

TARBALL="$OUT/man-lang-$VERSION-$HOST-full.tar.gz"
mkdir -p "$OUT"
rm -f "$TARBALL"
tar -C "$STAGE" -czf "$TARBALL" .
( cd "$OUT" && sha256sum "$(basename "$TARBALL")" > SHA256SUMS.tmp && mv SHA256SUMS.tmp SHA256SUMS )
rm -rf "$STAGE"

echo
echo "artifacts:"
echo "  $TARBALL ($(wc -c < "$TARBALL") bytes)"
sha256sum "$TARBALL"
echo "verify: (cd /tmp && tar xzf <tarball> -C man && sh man/man-env.sh; man/bin/lanc doctor)"
