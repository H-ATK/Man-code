#!/bin/sh
# Man 语言工具链 —— 便携包打包脚本（Linux/macOS，L7p / 14 章 §3.10.1）
#
# 产出：
#   dist/out/man-lang-<ver>-<host>-portable.tar.zst
#   dist/out/SHA256SUMS
#   dist/out/manifest.json
#
# 用法：
#   sh dist/package.sh                # 先 cargo build --release，再打包
#   SKIP_BUILD=1 sh dist/package.sh   # 用已有 target/release/lanc
#
# ⚠️ **这个脚本在本仓库的 Windows 开发机上没跑过**（没有 Linux 宿主）。
# 它存在的意义是：① 把打包逻辑与 `package.ps1` 对齐；② Linux CI 直接可跑。
# 在 Linux 上验证之前，21 章的验收表里它记为"未验证"，不写成"已支持"。

set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
dist=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
out="${OUT_DIR:-$dist/out}"
config="${CONFIG:-release}"

version=$(sed -n 's/^version[[:space:]]*=[[:space:]]*"\(.*\)"/\1/p' "$root/Cargo.toml" | head -n1)
[ -n "$version" ] || { echo "读不到 Cargo.toml 的 version" >&2; exit 1; }

commit=$(git -C "$root" rev-parse --short HEAD 2>/dev/null || echo unknown)
llvm=$(llvm-as --version 2>/dev/null | sed -n 's/.*version[[:space:]]*\([0-9][0-9.]*\).*/\1/p' | head -n1)
[ -n "$llvm" ] || llvm=unknown

case "$(uname -s)" in
    Linux)  host=x86_64-unknown-linux-gnu ;;
    Darwin) host=x86_64-apple-darwin ;;
    *)      host=$(uname -s | tr '[:upper:]' '[:lower:]') ;;
esac

echo "== Man 便携包：$version ($commit) / $host =="

if [ "${SKIP_BUILD:-0}" != "1" ]; then
    echo "cargo build --$config -p lanc ..."
    ( cd "$root" && cargo build "--$config" -p lanc )
fi

exe="$root/target/$config/lanc"
[ -f "$exe" ] || { echo "找不到 $exe（先跑不带 SKIP_BUILD 的一次）" >&2; exit 1; }

stage="$dist/stage"
rm -rf "$stage"
mkdir -p "$stage/bin"
cp "$exe" "$stage/bin/lanc"
# 二进制必须可执行：cargo 产物是 755，但 -SKIP_BUILD / 复制/解包/挂载过来的文件可能丢权限位；
# 打包脚本自己保证（2026-12-15 第 162 轮 Linux 实测发现：fixture 里 0644 的 lanc 进包后不可执行）。
chmod 755 "$stage/bin/lanc"
cp "$root/README.md" "$stage/README.md"
cp "$root/mans.toml" "$stage/mans.toml"

# 把安装脚本一起打进包：Linux 用户解压后直接 `./install.sh`
cp "$dist/linux/install.sh" "$stage/install.sh"
chmod 755 "$stage/install.sh"

# manifest.json：字段与 package.ps1 一致（schema/product/version/commit/llvm/host/kind/files）
files_json=""
for f in $(cd "$stage" && find . -type f | sed 's|^\./||' | sort); do
    size=$(wc -c < "$stage/$f" | tr -d ' ')
    hash=$(sha256sum "$stage/$f" | cut -d' ' -f1)
    [ -z "$files_json" ] || files_json="$files_json,"
    files_json="$files_json{\"path\":\"$f\",\"bytes\":$size,\"sha256\":\"$hash\"}"
done
cat > "$stage/manifest.json" <<EOF
{
  "schema": 1,
  "product": "man-lang",
  "version": "$version",
  "commit": "$commit",
  "llvm": "$llvm",
  "host": "$host",
  "kind": "portable-tar.zst",
  "files": [$files_json]
}
EOF

mkdir -p "$out"
tarball="$out/man-lang-$version-$host-portable.tar.zst"
rm -f "$tarball"
tar --zstd -cf "$tarball" -C "$stage" .
sha256sum "$tarball" > "$out/SHA256SUMS"

echo ""
echo "产物："
echo "  $tarball"
echo "  $out/SHA256SUMS"
echo ""
echo "解压后自检："
echo "  mkdir -p /tmp/man && tar --zstd -xf $(basename "$tarball") -C /tmp/man"
echo "  /tmp/man/bin/lanc doctor"
