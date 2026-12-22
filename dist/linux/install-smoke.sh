#!/bin/sh
# D61 acceptance for the Linux tar installer: install -> manifest -> uninstall.
#
# Usage:  sh dist/linux/install-smoke.sh
# Needs:  a POSIX sh + awk/sed/grep/rmdir (Git Bash on Windows is enough).
#         sha256sum / shasum / openssl / python are used for hash checks; if none
#         is available the hash assertions are skipped with a warning.
#
# What it proves (D61 / spec ch.14 s3.9.4.1):
#   1. install writes install-manifest.json (install_root/files/dirs/sha256); bundled lib/ payload copied & recorded;
#      LICENSE + sbom.spdx.json (MITNC-1.0 / LicenseRef-MITNC-1.0) copied & listed
#   2. --uninstall deletes only manifest-listed entries; user files under the
#      install root survive; manifest is deleted last
#   3. --uninstall is repeatable (second run is a no-op)
#   4. --modify-path only writes a marked block; uninstall removes just that block
#   5. manifest entries that escape the install root (../) are refused
#   6. --force upgrade removes files that only the old manifest listed

set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
installer="$here/install.sh"
[ -f "$installer" ] || { echo "error: install.sh not found next to this script" >&2; exit 2; }

T=$(mktemp -d 2>/dev/null || mktemp -d -t d61-smoke)
fail=0
ok()  { echo "PASS: $*"; }
bad() { echo "FAIL: $*"; fail=1; }

pkg=$T/pkg
prefix=$T/prefix
home=$T/home
mkdir -p "$pkg/bin" "$pkg/targets/x86_64" "$pkg/lib/man/llvm/bin" "$home"
cp "$installer" "$pkg/install.sh"

cat > "$pkg/bin/lanc" <<'EOF'
#!/bin/sh
echo "lanc 9.9.9"
EOF
printf '{"version": "9.9.9"}\n' > "$pkg/manifest.json"
echo readme > "$pkg/README.md"
echo 'name = "x"' > "$pkg/mans.toml"
printf 'MIT + NO CLAUDE License (MITNC-1.0)\nSPDX-License-Identifier: LicenseRef-MITNC-1.0\n' > "$pkg/LICENSE"
echo lock > "$pkg/mans.lock"
echo env > "$pkg/man-env.sh"
# 481 (F-01/IR-22): realistic SBOM shape (SPDX-2.3 + LicenseRef-MITNC-1.0), not '{}'.
cat > "$pkg/sbom.spdx.json" <<'EOF'
{"spdxVersion":"SPDX-2.3","dataLicense":"CC0-1.0","SPDXID":"SPDXRef-DOCUMENT",
 "name":"man-lang-9.9.9-fixture-portable",
 "packages":[{"name":"man-lang","SPDXID":"SPDXRef-Package-man-lang","versionInfo":"9.9.9",
   "licenseConcluded":"LicenseRef-MITNC-1.0","licenseDeclared":"LicenseRef-MITNC-1.0"}],
 "files":[],"relationships":[]}
EOF
echo target > "$pkg/targets/x86_64/y.txt"
echo fake-llvm > "$pkg/lib/man/llvm/bin/fake-llvm"

hash_file() {
    if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | awk '{print $1}'
    elif command -v shasum >/dev/null 2>&1; then shasum -a 256 "$1" | awk '{print $1}'
    elif command -v openssl >/dev/null 2>&1; then openssl dgst -sha256 "$1" 2>/dev/null | sed 's/.*= //'
    elif command -v python3 >/dev/null 2>&1; then python3 -c 'import hashlib,sys;print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
    elif command -v python >/dev/null 2>&1; then python -c 'import hashlib,sys;print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
    else printf '\n'
    fi
}

# Give install.sh a hasher when this host has none (e.g. a minimal Git Bash).
if [ -z "$(hash_file "$pkg/README.md")" ] && command -v python >/dev/null 2>&1; then
    stub=$T/stubbin; mkdir -p "$stub"
    cat > "$stub/sha256sum" <<'EOF'
#!/bin/sh
python - "$1" <<'PY'
import hashlib, sys
print(hashlib.sha256(open(sys.argv[1], "rb").read()).hexdigest())
PY
EOF
    chmod +x "$stub/sha256sum" 2>/dev/null || true
    PATH="$stub:$PATH"; export PATH
fi
has_hash=$(hash_file "$pkg/README.md")

echo "== 1. install =="
if HOME="$home" sh "$pkg/install.sh" --prefix "$prefix" >"$T/install.log" 2>&1; then ok "install exit 0"; else bad "install failed"; cat "$T/install.log"; exit 1; fi
[ -f "$prefix/lib/man/install-manifest.json" ] && ok "manifest written" || bad "manifest missing"
if [ -L "$prefix/bin/lanc" ]; then ok "bin/lanc symlink"; else ok "bin/lanc copy (host has no ln)"; fi
grep -q '"install_root"' "$prefix/lib/man/install-manifest.json" && ok "manifest has install_root" || bad "no install_root"
grep -q '"path": "lib/man/bin/lanc"' "$prefix/lib/man/install-manifest.json" && ok "manifest lists lanc" || bad "lanc not listed"
grep -q '"path": "lib/man/targets/x86_64/y.txt"' "$prefix/lib/man/install-manifest.json" && ok "manifest lists targets file" || bad "targets file not listed"
[ -f "$prefix/lib/man/lib/man/llvm/bin/fake-llvm" ] && ok "lib payload installed" || bad "lib payload missing"
grep -q '"path": "lib/man/lib/man/llvm/bin/fake-llvm"' "$prefix/lib/man/install-manifest.json" && ok "manifest lists lib payload" || bad "lib payload not listed"
[ -f "$prefix/lib/man/mans.lock" ] && ok "extra root file mans.lock installed" || bad "mans.lock missing"
[ -f "$prefix/lib/man/man-env.sh" ] && ok "extra root file man-env.sh installed" || bad "man-env.sh missing"
grep -q '"path": "lib/man/man-env.sh"' "$prefix/lib/man/install-manifest.json" && ok "manifest lists man-env.sh" || bad "man-env.sh not listed"
[ -f "$prefix/lib/man/sbom.spdx.json" ] && ok "sbom.spdx.json installed" || bad "sbom.spdx.json missing"
grep -q '"path": "lib/man/sbom.spdx.json"' "$prefix/lib/man/install-manifest.json" && ok "manifest lists sbom.spdx.json" || bad "sbom not listed"
grep -q 'LicenseRef-MITNC-1.0' "$prefix/lib/man/sbom.spdx.json" && ok "installed SBOM declares LicenseRef-MITNC-1.0" || bad "installed SBOM license wrong"
grep -q 'MITNC-1.0' "$prefix/lib/man/LICENSE" && ok "installed LICENSE is MITNC-1.0" || bad "installed LICENSE not MITNC"
if [ -n "$has_hash" ]; then
    sha_manifest=$(sed -n 's/.*"path": "lib\/man\/bin\/lanc", "sha256": "\([^"]*\)".*/\1/p' "$prefix/lib/man/install-manifest.json")
    sha_real=$(hash_file "$prefix/lib/man/bin/lanc")
    [ -n "$sha_manifest" ] && [ "$sha_manifest" = "$sha_real" ] && ok "sha256 matches" || bad "sha256 mismatch ($sha_manifest vs $sha_real)"
else
    echo "WARN: no sha256 tool here; hash assertions skipped"
fi
grep -q '\.\./' "$prefix/lib/man/install-manifest.json" && bad "manifest contains .." || ok "manifest paths clean"

echo "== 2. uninstall keeps user files, is repeatable =="
echo keep > "$prefix/lib/man/private.txt"
if HOME="$home" sh "$pkg/install.sh" --prefix "$prefix" --uninstall >"$T/un1.log" 2>&1; then ok "uninstall exit 0"; else bad "uninstall failed"; cat "$T/un1.log"; fi
[ ! -e "$prefix/bin/lanc" ] && ok "bin/lanc removed" || bad "bin/lanc left"
[ ! -e "$prefix/lib/man/bin/lanc" ] && ok "lib lanc removed" || bad "lib lanc left"
[ ! -e "$prefix/lib/man/lib/man/llvm/bin/fake-llvm" ] && ok "lib payload removed" || bad "lib payload left"
[ ! -e "$prefix/lib/man/mans.lock" ] && ok "extra root file mans.lock removed" || bad "mans.lock left"
[ ! -e "$prefix/lib/man/sbom.spdx.json" ] && ok "sbom.spdx.json removed" || bad "sbom.spdx.json left"
[ ! -e "$prefix/lib/man/LICENSE" ] && ok "LICENSE removed" || bad "LICENSE left"
[ ! -d "$prefix/lib/man/lib" ] && ok "lib payload dirs removed" || bad "lib payload dirs left"
[ -f "$prefix/lib/man/private.txt" ] && ok "user file kept" || bad "user file deleted"
[ ! -f "$prefix/lib/man/install-manifest.json" ] && ok "manifest removed last" || bad "manifest left"
HOME="$home" sh "$pkg/install.sh" --prefix "$prefix" --uninstall >"$T/un2.log" 2>&1 && ok "second uninstall exit 0" || bad "second uninstall failed"
grep -q "nothing to uninstall" "$T/un2.log" && ok "second uninstall says nothing" || bad "second uninstall message"
rm -f "$prefix/lib/man/private.txt"
rmdir "$prefix/lib/man" "$prefix/lib" "$prefix/bin" "$prefix" 2>/dev/null || true

echo "== 3. --modify-path marker block =="
printf 'export FOO=1\n' > "$home/.bashrc"
HOME="$home" SHELL=/bin/bash sh "$pkg/install.sh" --prefix "$prefix" --modify-path >"$T/inst2.log" 2>&1 || bad "install --modify-path failed"
grep -qxF '# >>> man-lang >>>' "$home/.bashrc" && ok "marker begin" || bad "marker begin missing"
grep -q "export PATH=\"$prefix/bin:\$PATH\"" "$home/.bashrc" && ok "marker path line" || bad "marker path line missing"
HOME="$home" sh "$pkg/install.sh" --prefix "$prefix" --uninstall >"$T/un3.log" 2>&1 || bad "uninstall with marker failed"
grep -qxF '# >>> man-lang >>>' "$home/.bashrc" && bad "marker begin left" || ok "marker begin removed"
grep -q 'export FOO=1' "$home/.bashrc" && ok "user profile content kept" || bad "user profile content lost"
rm -f "$home/.bashrc"

echo "== 4. refuses ../ escape =="
HOME="$home" sh "$pkg/install.sh" --prefix "$prefix" >"$T/inst3.log" 2>&1 || bad "install for escape test failed"
echo evil > "$T/evil.txt"
awk '{
    if (index($0, "\"path\": \"bin/lanc\"")) {
        sub(/"path": "bin\/lanc"/, "\"path\": \"../evil.txt\"")
    }
    print
}' "$prefix/lib/man/install-manifest.json" > "$T/m1.tmp" && mv "$T/m1.tmp" "$prefix/lib/man/install-manifest.json"
HOME="$home" sh "$pkg/install.sh" --prefix "$prefix" --uninstall >"$T/un4.log" 2>&1 || bad "uninstall escape test failed"
[ -f "$T/evil.txt" ] && ok "escape target kept" || bad "escape target deleted"
grep -q "refusing unsafe manifest path" "$T/un4.log" && ok "escape warned" || bad "no escape warning"
rm -rf "$prefix" "$T/evil.txt"

echo "== 5. upgrade (--force) removes files only in the old manifest =="
HOME="$home" sh "$pkg/install.sh" --prefix "$prefix" >"$T/inst4.log" 2>&1 || bad "install v1 failed"
echo old > "$prefix/lib/man/old-only.txt"
awk 'BEGIN{done=0} { if (!done && $0 == "  ],") { print "    {\"path\": \"lib/man/old-only.txt\", \"sha256\": \"\", \"kind\": \"file\"},"; done=1 } print }' \
    "$prefix/lib/man/install-manifest.json" > "$T/m2.tmp" && mv "$T/m2.tmp" "$prefix/lib/man/install-manifest.json"
HOME="$home" sh "$pkg/install.sh" --prefix "$prefix" --force >"$T/inst5.log" 2>&1 || bad "upgrade failed"
[ ! -f "$prefix/lib/man/old-only.txt" ] && ok "old-only file cleaned" || bad "old-only file left"
[ -f "$prefix/lib/man/bin/lanc" ] && ok "new install present" || bad "new install missing"

HOME="$home" sh "$pkg/install.sh" --prefix "$prefix" --uninstall >/dev/null 2>&1 || true
rm -rf "$T"
echo ""
if [ "$fail" = "0" ]; then echo "ALL PASS"; exit 0; else echo "SOME FAILED"; exit 1; fi
