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
if [ "${1:-}" = "--installer" ] && [ -n "${2:-}" ]; then installer="$2"; fi
[ -f "$installer" ] || { echo "error: installer not found: $installer" >&2; exit 2; }

T=$(mktemp -d 2>/dev/null || mktemp -d -t d61-smoke)
fail=0
ok()  { echo "PASS: $*"; }
bad() { echo "FAIL: $*"; fail=1; }

hash_file() {
    if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | awk '{print $1}'
    elif command -v shasum >/dev/null 2>&1; then shasum -a 256 "$1" | awk '{print $1}'
    elif command -v openssl >/dev/null 2>&1; then openssl dgst -sha256 "$1" 2>/dev/null | sed 's/.*= //'
    elif command -v python3 >/dev/null 2>&1; then python3 -c 'import hashlib,sys;print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
    elif command -v python >/dev/null 2>&1; then python -c 'import hashlib,sys;print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
    else printf '\n'
    fi
}

# FI-FIND-01 (2026-12-23): write a package manifest with a verifiable `files` list
# (path/bytes/sha256), like the real tar packages. install.sh validates the payload against it.
write_pkg_manifest() { # dir version
    d=$1; ver=$2
    {
        printf '{"schema":1,"product":"man-lang","version":"%s","files":[' "$ver"
        first=1
        for f in $(cd "$d" && find . -type f | sed 's#^\./##' | sort); do
            case "$f" in manifest.json|install.sh) continue ;; esac
            sha=$(hash_file "$d/$f")
            bytes=$(wc -c < "$d/$f" | tr -d ' \t\r\n')
            if [ "$first" = "1" ]; then first=0; else printf ','; fi
            printf '{"path":"%s","bytes":%s,"sha256":"%s"}' "$f" "$bytes" "$sha"
        done
        printf ']}\n'
    } > "$d/manifest.json"
}

pkg=$T/pkg
prefix=$T/prefix
home=$T/home
mkdir -p "$pkg/bin" "$pkg/targets/x86_64" "$pkg/lib/man/llvm/bin" "$home"
cp "$installer" "$pkg/install.sh"

cat > "$pkg/bin/lanc" <<'EOF'
#!/bin/sh
echo "lanc 9.9.9"
EOF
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
chmod 755 "$pkg/bin/lanc" 2>/dev/null || true
write_pkg_manifest "$pkg" "9.9.9"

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
grep -q 'payload validation:' "$T/install.log" && ok "FI-FIND-01: incoming payload validated against manifest (sha256+bytes)" || bad "no payload validation output"
grep -q 'post-install verification:' "$T/install.log" && ok "FI-FIND-01: post-install verification + lanc --version self-check ran" || bad "no post-install verification output"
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
echo "== 6. FI-FIND-01: corrupt incoming payload rejected fail-closed (nothing installed) =="
mkdir -p "$prefix"
echo keep > "$prefix/user-keep.txt"
cp -R "$pkg" "$T/badpkg1"
: > "$T/badpkg1/bin/lanc"     # truncated to 0 bytes; manifest still expects the original size/sha256
HOME="$home" sh "$T/badpkg1/install.sh" --prefix "$prefix" >"$T/bad1.log" 2>&1; rc=$?
[ "$rc" != "0" ] && grep -q 'payload validation failed' "$T/bad1.log" && ok "corrupt bin/lanc (0 bytes): rejected with payload-validation error" || bad "corrupt bin/lanc not rejected (rc=$rc)"
[ ! -e "$prefix/lib/man" ] && [ ! -e "$prefix/bin/lanc" ] && ok "corrupt bin/lanc: nothing installed" || bad "corrupt bin/lanc: partial install left"
[ -f "$prefix/user-keep.txt" ] && ok "corrupt bin/lanc: existing user file untouched" || bad "corrupt bin/lanc: user file lost"
cp -R "$pkg" "$T/badpkg2"
printf 'tampered\n' >> "$T/badpkg2/README.md"
HOME="$home" sh "$T/badpkg2/install.sh" --prefix "$prefix" >"$T/bad2.log" 2>&1; rc=$?
[ "$rc" != "0" ] && grep -q 'payload validation failed' "$T/bad2.log" && ok "corrupt README: rejected" || bad "corrupt README not rejected (rc=$rc)"
[ ! -e "$prefix/lib/man" ] && ok "corrupt README: nothing installed" || bad "corrupt README: partial install left"
cp -R "$pkg" "$T/badpkg3"
printf '{"version": "9.9.9", "product": "man-lang", "files": []}\n' > "$T/badpkg3/manifest.json"
HOME="$home" sh "$T/badpkg3/install.sh" --prefix "$prefix" >"$T/bad3.log" 2>&1; rc=$?
[ "$rc" != "0" ] && grep -q 'no verifiable files\|unvalidated' "$T/bad3.log" && ok "manifest without a files list: rejected (unvalidated payload)" || bad "unvalidated manifest not rejected (rc=$rc)"
[ ! -e "$prefix/lib/man" ] && ok "unvalidated manifest: nothing installed" || bad "unvalidated manifest: partial install left"

echo "== 7. FI-FIND-02: fresh copy failure (file-size limit ~ ENOSPC) cleans up partial install =="
bigpkg=$T/bigpkg
cp -R "$pkg" "$bigpkg"
# FI-FIND-01: payload validation runs BEFORE any copy. So the big file must be covered by the
# manifest; the file-size limit is applied only to the installer process (cp fails with EFBIG
# mid-copy, the same failure path as ENOSPC on a full disk).
dd if=/dev/zero of="$bigpkg/lib/man/llvm/bin/big.bin" bs=1024 count=256 2>/dev/null
write_pkg_manifest "$bigpkg" "9.9.9"
( ulimit -f 64 2>/dev/null; HOME="$home" sh "$bigpkg/install.sh" --prefix "$prefix" >"$T/big.log" 2>&1 ); rc=$?
[ "$rc" != "0" ] && ok "fresh copy failure: install exit != 0 (rc=$rc)" || bad "fresh copy failure: install exit 0 (unexpected)"
grep -q 'cleaning up partial fresh install' "$T/big.log" && ok "fresh failure: cleanup ran" || bad "fresh failure: no cleanup message ($(tail -2 "$T/big.log" | tr '\n' ' '))"
[ ! -e "$prefix/lib/man" ] && [ ! -e "$prefix/bin/lanc" ] && ok "fresh failure: no half-install left" || bad "fresh failure: half-install left: $(find "$prefix" -mindepth 1 2>/dev/null | tr '\n' ' ')"
[ ! -d "$prefix/lib" ] && [ ! -d "$prefix/bin" ] && ok "fresh failure: created dirs removed (lib/, bin/)" || bad "fresh failure: empty dirs left"
[ -f "$prefix/user-keep.txt" ] && ok "fresh failure: existing user file kept" || bad "fresh failure: user file lost"

echo "== 8. FI-FIND-02: half-install (no manifest) refused normally; --uninstall --force / --clean-partial clean =="
mkdir -p "$prefix/lib/man/bin" "$prefix/lib/man/lib/man/llvm/bin" "$prefix/bin"
cp "$pkg/bin/lanc" "$prefix/lib/man/bin/lanc"
cp "$pkg/manifest.json" "$prefix/lib/man/manifest.json"
cp "$pkg/README.md" "$prefix/lib/man/README.md"
echo fake > "$prefix/lib/man/lib/man/llvm/bin/fake-llvm"
ln -sf "$prefix/lib/man/bin/lanc" "$prefix/bin/lanc" 2>/dev/null || cp "$pkg/bin/lanc" "$prefix/bin/lanc"
HOME="$home" sh "$pkg/install.sh" --prefix "$prefix" --uninstall >"$T/half1.log" 2>&1; rc=$?
[ "$rc" != "0" ] && grep -q 'Refusing to guess\|--uninstall --force' "$T/half1.log" && ok "half-install: plain --uninstall refuses with guidance" || bad "half-install: plain uninstall rc=$rc"
[ -f "$prefix/lib/man/bin/lanc" ] && ok "half-install: refused uninstall left files intact" || bad "half-install: files removed on refusal"
HOME="$home" sh "$pkg/install.sh" --prefix "$prefix" --uninstall --force >"$T/half2.log" 2>&1; rc=$?
[ "$rc" = "0" ] && grep -q 'forced cleanup done' "$T/half2.log" && ok "half-install: --uninstall --force cleans (exit 0)" || bad "half-install: --uninstall --force rc=$rc ($(tail -2 "$T/half2.log" | tr '\n' ' '))"
[ ! -e "$prefix/lib/man" ] && [ ! -e "$prefix/bin/lanc" ] && ok "half-install: product paths removed" || bad "half-install: residue left"
[ -f "$prefix/user-keep.txt" ] && ok "half-install: user file outside product paths kept" || bad "half-install: user file lost"
mkdir -p "$prefix/lib/man/bin"
cp "$pkg/manifest.json" "$prefix/lib/man/manifest.json"
cp "$pkg/bin/lanc" "$prefix/lib/man/bin/lanc"
HOME="$home" sh "$pkg/install.sh" --prefix "$prefix" --clean-partial >"$T/half3.log" 2>&1; rc=$?
[ "$rc" = "0" ] && [ ! -e "$prefix/lib/man" ] && ok "--clean-partial alias cleans half-install" || bad "--clean-partial failed (rc=$rc)"
rm -f "$prefix/user-keep.txt"
rmdir "$prefix/bin" "$prefix/lib" "$prefix" 2>/dev/null || true
rm -rf "$T" 2>/dev/null || true

echo ""
if [ "$fail" = "0" ]; then echo "ALL PASS"; exit 0; else echo "SOME FAILED"; exit 1; fi
