#!/bin/sh
# D61 zero-residue snapshot acceptance for the Linux tar installer.
#
# Usage:  sh dist/linux/install-snapshot.sh
#
# Copies HOME aside BEFORE install, then after --uninstall requires the tree to be
# byte-identical (diff -r): only the marked profile block was ever added and it is
# removed again. Also checks MAN_* environment, install-root removal, repeatability,
# and that a pre-existing prefix + user file are kept.
#
# Needs a POSIX sh + cp/find/diff (Git Bash on Windows is enough).

set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
installer="$here/install.sh"
[ -f "$installer" ] || { echo "error: install.sh not found next to this script" >&2; exit 2; }

T=$(mktemp -d 2>/dev/null || mktemp -d -t d61-snapshot)
fail=0
ok()  { echo "PASS: $*"; }
bad() { echo "FAIL: $*"; fail=1; }

pkg=$T/pkg
prefix=$T/prefix
home=$T/home
mkdir -p "$pkg/bin" "$pkg/targets/x86_64" "$home"
cp "$installer" "$pkg/install.sh"

cat > "$pkg/bin/lanc" <<'EOF'
#!/bin/sh
echo "lanc 9.9.9"
EOF
printf '{"version": "9.9.9"}\n' > "$pkg/manifest.json"
echo readme > "$pkg/README.md"
echo 'name = "x"' > "$pkg/mans.toml"
printf 'MIT + NO CLAUDE License (MITNC-1.0)\nSPDX-License-Identifier: LicenseRef-MITNC-1.0\n' > "$pkg/LICENSE"
# 481 (F-01/IR-22): realistic SBOM shape (SPDX-2.3 + LicenseRef-MITNC-1.0) so the
# zero-residue snapshot covers sbom.spdx.json too.
cat > "$pkg/sbom.spdx.json" <<'EOF'
{"spdxVersion":"SPDX-2.3","dataLicense":"CC0-1.0","SPDXID":"SPDXRef-DOCUMENT",
 "name":"man-lang-9.9.9-fixture-portable",
 "packages":[{"name":"man-lang","SPDXID":"SPDXRef-Package-man-lang","versionInfo":"9.9.9",
   "licenseConcluded":"LicenseRef-MITNC-1.0","licenseDeclared":"LicenseRef-MITNC-1.0"}],
 "files":[],"relationships":[]}
EOF
echo target > "$pkg/targets/x86_64/y.txt"

snapshot_env() { env | grep '^MAN_' | sort; }

printf 'export FOO=1\n' > "$home/.bashrc"
cp -R "$home" "$T/home-before"
before_env=$(snapshot_env)

echo "== 1. install --modify-path changes only the profile block =="
if HOME="$home" SHELL=/bin/bash sh "$pkg/install.sh" --prefix "$prefix" --modify-path >"$T/inst.log" 2>&1; then
    ok "install exit 0"
else
    bad "install failed: $(cat "$T/inst.log")"
fi
if diff -r "$T/home-before" "$home" >"$T/diff1.txt" 2>&1; then
    bad "HOME unchanged after install (marker block missing?)"
else
    ok "HOME changed after install (marker block added)"
fi
grep -qxF '# >>> man-lang >>>' "$home/.bashrc" && ok "marker block present" || bad "marker block missing"
[ -f "$prefix/lib/man/sbom.spdx.json" ] && ok "sbom.spdx.json installed (snapshot will prove removal)" || bad "sbom.spdx.json missing after install"

echo "== 2. uninstall restores the exact pre-install tree =="
if HOME="$home" sh "$pkg/install.sh" --prefix "$prefix" --uninstall >"$T/un1.log" 2>&1; then
    ok "uninstall exit 0"
else
    bad "uninstall failed: $(cat "$T/un1.log")"
fi
if diff -r "$T/home-before" "$home" >"$T/diff2.txt" 2>&1; then
    ok "HOME restored byte-identically (diff -r clean)"
else
    bad "HOME differs from snapshot"
    cat "$T/diff2.txt"
fi
after_env=$(snapshot_env)
[ "$after_env" = "$before_env" ] && ok "MAN_* environment unchanged" || bad "MAN_* environment changed"
if [ ! -e "$prefix" ]; then ok "install root removed (created by installer)"; else bad "install root left: $prefix"; fi
r=$(HOME="$home" sh "$pkg/install.sh" --prefix "$prefix" --uninstall 2>&1)
[ "$?" = "0" ] && ok "second uninstall exit 0" || bad "second uninstall failed"
printf '%s\n' "$r" | grep -q 'nothing to uninstall' && ok "second uninstall is a no-op" || bad "second uninstall not a no-op"

echo "== 3. a pre-existing prefix is kept =="
mkdir -p "$prefix"
echo keep > "$prefix/user.txt"
if HOME="$home" sh "$pkg/install.sh" --prefix "$prefix" >"$T/inst2.log" 2>&1; then ok "install into existing prefix"; else bad "install failed: $(cat "$T/inst2.log")"; fi
HOME="$home" sh "$pkg/install.sh" --prefix "$prefix" --uninstall >"$T/un2.log" 2>&1 || bad "uninstall failed"
[ -d "$prefix" ] && ok "pre-existing prefix kept" || bad "pre-existing prefix deleted"
[ -f "$prefix/user.txt" ] && ok "user file in prefix kept" || bad "user file in prefix deleted"
[ -f "$prefix/lib/man/bin/lanc" ] && bad "install files left" || ok "install files gone"

rm -rf "$T"
echo ""
if [ "$fail" = "0" ]; then echo "ALL PASS"; exit 0; else echo "SOME FAILED"; exit 1; fi
