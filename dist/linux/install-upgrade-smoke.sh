#!/bin/sh
# D180 (spec ch.14 s3.9.10) + F-02/F-03: Linux tar installer update = uninstall old first,
# verify cleared, then install new; plus downgrade/rollback + fault-injection smoke.
#
# Usage:
#   sh dist/linux/install-upgrade-smoke.sh
#   sh dist/linux/install-upgrade-smoke.sh --installer /path/to/other-install.sh   # old-code contrast
#
# Covers (WSL/local POSIX sh; TEMP prefix; never touches real installs):
#   1. install A (v0.1.0): files + bundled lib/ payload + extra root files, user file
#   1b. corrupt incoming payload rejected; existing A untouched (default update + --force)
#   2. UPDATE A->B (default invocation, NO --force): old A is uninstalled first and verified
#      cleared, then B is installed; A-only cleaned, B-only added, user file kept; log proves
#      the uninstall-old-first order (old-cleared message before new install report)
#   3. DOWNGRADE/ROLLBACK B->A via explicit --update: same uninstall-old-first flow
#   3b. update A->B via --force (compatibility alias; same D180 flow), then B->A default
#   4. corrupt installed install-manifest.json: --uninstall and update refuse (exit != 0,
#      clear message, nothing deleted, manifest left in place) -> restore manifest
#   4b. OLD-UNINSTALL FAILURE (read-only product dir): update exit != 0, reports
#      "old install was not fully removed", restores A from backup, does NOT install B;
#      user file kept; A remains usable
#   5. mid-copy failure (conflict at new-only newdir/): new install fails after old was
#      uninstalled -> exit != 0, reports "previous install restored", A intact
#   5c. corrupt old payload + failed update -> explicit restore failure, backup kept
#   6. uninstall after rollback: product files gone, user file kept, second uninstall no-op
#   7. FI-FIND-02: half-install (no manifest) refused; --uninstall --force / --clean-partial clean
#
# D180 scope here is tar only. deb/rpm rely on the package manager's upgrade transaction
# (documented separately); portable-zip install.ps1 is out of scope.
# NOT covered: real full tar, clean VM/offline/arm64, hard power loss. No claim of release readiness.
set -u

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
installer="$here/install.sh"
if [ "${1:-}" = "--installer" ] && [ -n "${2:-}" ]; then installer="$2"; fi
[ -f "$installer" ] || { echo "error: installer not found: $installer" >&2; exit 2; }

T=$(mktemp -d 2>/dev/null || mktemp -d -t man-upg-smoke)
prefix="$T/prefix"
home="$T/home"
fail=0
ok()  { echo "PASS: $*"; }
bad() { echo "FAIL: $*"; fail=1; }
cleanup() { rm -rf "$T"; }
trap cleanup EXIT INT TERM
# FI-FIND-01/02 (2026-12-23) helpers: hash + package manifest with verifiable files list
# (path/bytes/sha256), like the real tar packages; install.sh validates the payload against it.
hash_file() {
    if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | awk '{print $1}'
    elif command -v shasum >/dev/null 2>&1; then shasum -a 256 "$1" | awk '{print $1}'
    elif command -v openssl >/dev/null 2>&1; then openssl dgst -sha256 "$1" 2>/dev/null | sed 's/.*= //'
    else printf '\n'
    fi
}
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

make_pkg() { # dir version readme llvm onlyfile extra
    d=$1; ver=$2; readme=$3; llvmv=$4; only=$5; extra=$6
    mkdir -p "$d/bin" "$d/lib/man/llvm/bin" "$d/targets/x86_64"
    printf '#!/bin/sh\necho "lanc %s"\n' "$ver" > "$d/bin/lanc"
    chmod 755 "$d/bin/lanc"
    printf '%s\n' "$readme" > "$d/README.md"
    printf 'name = "x"\n' > "$d/mans.toml"
    printf 'MIT + NO CLAUDE License (MITNC-1.0)\nSPDX-License-Identifier: LicenseRef-MITNC-1.0\n' > "$d/LICENSE"
    # 481 (F-01/IR-22): per-version SBOM so upgrade/rollback also proves sbom.spdx.json tracks the payload.
    cat > "$d/sbom.spdx.json" <<EOF
{"spdxVersion":"SPDX-2.3","dataLicense":"CC0-1.0","SPDXID":"SPDXRef-DOCUMENT",
 "name":"man-lang-$ver-fixture-portable",
 "packages":[{"name":"man-lang","SPDXID":"SPDXRef-Package-man-lang","versionInfo":"$ver",
   "licenseConcluded":"LicenseRef-MITNC-1.0","licenseDeclared":"LicenseRef-MITNC-1.0"}],
 "files":[],"relationships":[]}
EOF
    printf 'lock\n' > "$d/mans.lock"
    printf 'env\n' > "$d/man-env.sh"
    printf '%s\n' "$llvmv" > "$d/lib/man/llvm/bin/fake-llvm"
    printf 'target\n' > "$d/targets/x86_64/y.txt"
    printf 'only-%s\n' "$only" > "$d/$only.txt"
    if [ -n "$extra" ]; then printf 'z\n' > "$d/$extra.txt"; mkdir -p "$d/newdir"; printf 'n\n' > "$d/newdir/file.txt"; fi
    cp "$installer" "$d/install.sh"
    write_pkg_manifest "$d" "$ver"
}

run_inst() { # pkg args... -> $T/out.log, returns exit
    pkg=$1; shift
    HOME="$home" sh "$pkg/install.sh" --prefix "$prefix" "$@" > "$T/out.log" 2>&1
    rc=$?
    return $rc
}

val() { cat "$prefix/lib/man/$1" 2>/dev/null || true; }

make_pkg "$T/pkgA" "0.1.0" "A readme" "llvm-A" "A-only" ""
make_pkg "$T/pkgB" "0.1.1" "B readme" "llvm-B" "B-only" "z-conflict"
mkdir -p "$prefix" "$home"

echo "== 1. install A (v0.1.0) with --modify-path =="
run_inst "$T/pkgA" --modify-path; rc=$?
[ "$rc" = "0" ] && ok "install A exit 0" || { bad "install A exit $rc"; cat "$T/out.log"; }
[ "$(val README.md)" = "A readme" ] && ok "README=A" || bad "README != A"
[ "$(val lib/man/llvm/bin/fake-llvm)" = "llvm-A" ] && ok "bundled lib payload installed" || bad "lib payload missing"
[ "$(val man-env.sh)" = "env" ] && ok "extra root file man-env.sh installed" || bad "man-env.sh missing"
grep -q '"versionInfo":"0.1.0"' "$prefix/lib/man/sbom.spdx.json" 2>/dev/null && ok "A SBOM installed (versionInfo=0.1.0)" || bad "A SBOM missing/wrong"
grep -q 'MITNC-1.0' "$prefix/lib/man/LICENSE" 2>/dev/null && ok "A LICENSE is MITNC-1.0" || bad "A LICENSE wrong"
[ -f "$prefix/lib/man/A-only.txt" ] && ok "A-only installed" || bad "A-only missing"
[ -x "$prefix/bin/lanc" ] && ok "bin/lanc present" || bad "bin/lanc missing"
grep -q 'payload validation:' "$T/out.log" && ok "FI-FIND-01: incoming payload validated (sha256+bytes)" || bad "no payload validation output"
grep -q 'post-install verification:' "$T/out.log" && ok "FI-FIND-01: post-install verification + lanc --version self-check ran" || bad "no post-install verification output"
grep -qF '# >>> man-lang >>>' "$home/.profile" 2>/dev/null && [ "$(grep -cF '# >>> man-lang >>>' "$home/.profile")" = "1" ] && ok "profile marker added once (A --modify-path)" || bad "profile marker missing/duplicated"
printf 'user profile content\n' >> "$home/.profile"
printf 'user notes\n' > "$prefix/lib/man/my-notes.txt"

echo "== 1b. FI-FIND-01: corrupt incoming payload rejected; existing install untouched =="
cp -R "$T/pkgB" "$T/pkgB-bad1"
: > "$T/pkgB-bad1/bin/lanc"     # truncated to 0 bytes; manifest still expects the original size/sha256
run_inst "$T/pkgB-bad1"; rc=$?
[ "$rc" != "0" ] && grep -q 'payload validation failed' "$T/out.log" && ok "corrupt incoming bin/lanc (0 bytes): default update rejected before touching old" || bad "corrupt incoming bin/lanc not rejected (rc=$rc)"
[ "$(val README.md)" = "A readme" ] && ok "corrupt incoming: A README intact" || bad "corrupt incoming: A README damaged"
[ -f "$prefix/lib/man/A-only.txt" ] && [ ! -e "$prefix/lib/man/B-only.txt" ] && ok "corrupt incoming: A files intact, no B leak" || bad "corrupt incoming: tree changed"
[ -x "$prefix/bin/lanc" ] && [ "$("$prefix/bin/lanc" 2>/dev/null)" = "lanc 0.1.0" ] && ok "corrupt incoming: installed lanc still A (runs)" || bad "corrupt incoming: installed lanc broken"
cp -R "$T/pkgB" "$T/pkgB-bad2"
printf 'tampered\n' >> "$T/pkgB-bad2/README.md"
run_inst "$T/pkgB-bad2" --force; rc=$?
[ "$rc" != "0" ] && grep -q 'payload validation failed' "$T/out.log" && ok "corrupt incoming README: --force upgrade rejected" || bad "corrupt incoming README not rejected (rc=$rc)"
[ "$(val README.md)" = "A readme" ] && ok "corrupt incoming README: A intact" || bad "corrupt incoming README: A damaged"

echo "== 2. D180 update A -> B (default invocation: uninstall old first, then install B) =="
run_inst "$T/pkgB"; rc=$?
[ "$rc" = "0" ] && ok "update A->B exit 0 (no --force needed)" || { bad "update exit $rc"; cat "$T/out.log"; }
grep -q 'update: backed up previous install' "$T/out.log" && ok "D180: previous install backed up for rollback" || bad "D180: backup message missing"
grep -q 'update: old install uninstalled and verified cleared' "$T/out.log" && ok "D180: old install uninstalled and verified cleared before new install" || bad "D180: old-cleared message missing"
grep -q 'update: previous version uninstalled and verified cleared before installing this version' "$T/out.log" && ok "D180: success report states old version was uninstalled first" || bad "D180: success report missing"
ln_old=$(grep -n 'update: old install uninstalled and verified cleared' "$T/out.log" | head -n 1 | cut -d: -f1)
ln_new=$(grep -n 'installed:' "$T/out.log" | head -n 1 | cut -d: -f1)
if [ -n "$ln_old" ] && [ -n "$ln_new" ] && [ "$ln_old" -lt "$ln_new" ]; then ok "D180: order proven (old-uninstalled-cleared message precedes new install report)"; else bad "D180: order not proven (old=$ln_old new=$ln_new)"; fi
[ "$(val README.md)" = "B readme" ] && ok "README=B" || bad "README not replaced"
[ "$(val lib/man/llvm/bin/fake-llvm)" = "llvm-B" ] && ok "lib payload=B" || bad "lib payload not replaced"
grep -q '"versionInfo":"0.1.1"' "$prefix/lib/man/sbom.spdx.json" 2>/dev/null && ok "B SBOM installed (versionInfo=0.1.1)" || bad "B SBOM not upgraded"
[ ! -e "$prefix/lib/man/A-only.txt" ] && ok "A-only cleaned on upgrade" || bad "A-only left"
[ -f "$prefix/lib/man/B-only.txt" ] && ok "B-only installed" || bad "B-only missing"
[ -f "$prefix/lib/man/z-conflict.txt" ] && ok "z-conflict installed (B)" || bad "z-conflict missing (B)"
[ "$(val my-notes.txt)" = "user notes" ] && ok "user file kept across upgrade" || bad "user file lost"
grep -q 'update: preserved previous --modify-path block' "$T/out.log" && ok "D180 update: previous --modify-path choice preserved" || bad "D180 update: profile marker preservation message missing"
[ "$(grep -cF '# >>> man-lang >>>' "$home/.profile" 2>/dev/null)" = "1" ] && grep -qF 'user profile content' "$home/.profile" && ok "D180 update: profile marker once (old removed, new added), user profile content kept" || bad "D180 update: profile marker/user content wrong"

echo "== 3. D180 rollback B -> A (--update explicit entry) =="
run_inst "$T/pkgA" --update; rc=$?
[ "$rc" = "0" ] && ok "rollback B->A (--update) exit 0" || { bad "rollback exit $rc"; cat "$T/out.log"; }
grep -q 'update: old install uninstalled and verified cleared' "$T/out.log" && ok "--update: old B uninstalled and verified cleared first" || bad "--update: old-cleared message missing"
[ "$(val README.md)" = "A readme" ] && ok "README=A again" || bad "README not rolled back"
[ "$(val lib/man/llvm/bin/fake-llvm)" = "llvm-A" ] && ok "lib payload back to A" || bad "lib payload not rolled back"
grep -q '"versionInfo":"0.1.0"' "$prefix/lib/man/sbom.spdx.json" 2>/dev/null && ok "SBOM rolled back to A (versionInfo=0.1.0)" || bad "SBOM not rolled back"
[ ! -e "$prefix/lib/man/B-only.txt" ] && ok "B-only cleaned on rollback" || bad "B-only left"
[ ! -e "$prefix/lib/man/z-conflict.txt" ] && ok "z-conflict cleaned on rollback" || bad "z-conflict left"
[ -f "$prefix/lib/man/A-only.txt" ] && ok "A-only back" || bad "A-only missing"
[ "$(val my-notes.txt)" = "user notes" ] && ok "user file kept across rollback" || bad "user file lost"
[ "$(grep -cF '# >>> man-lang >>>' "$home/.profile" 2>/dev/null)" = "1" ] && ok "profile marker once after downgrade" || bad "profile marker wrong after downgrade"

echo "== 3b. D180 update via --force compatibility alias, then default downgrade =="
run_inst "$T/pkgB" --force; rc=$?
[ "$rc" = "0" ] && grep -q 'update: old install uninstalled and verified cleared' "$T/out.log" && ok "--force: A->B uses D180 uninstall-old-first flow" || bad "--force update failed (rc=$rc)"
[ "$(val README.md)" = "B readme" ] && [ -f "$prefix/lib/man/B-only.txt" ] && [ ! -e "$prefix/lib/man/A-only.txt" ] && ok "--force: B installed, A-only cleaned" || bad "--force: B/A state wrong"
run_inst "$T/pkgA"; rc=$?
[ "$rc" = "0" ] && grep -q 'update: old install uninstalled and verified cleared' "$T/out.log" && ok "default B->A uses D180 uninstall-old-first flow" || bad "default downgrade failed (rc=$rc)"
[ "$(val README.md)" = "A readme" ] && [ -f "$prefix/lib/man/A-only.txt" ] && [ ! -e "$prefix/lib/man/B-only.txt" ] && [ "$(val my-notes.txt)" = "user notes" ] && ok "default downgrade: A restored, B-only cleaned, user file kept" || bad "default downgrade: state wrong"

echo "== 4. corrupt installed manifest: refuse, nothing deleted =="
cp "$prefix/lib/man/install-manifest.json" "$T/manifest.bak"
printf '{broken json\n' > "$prefix/lib/man/install-manifest.json"
run_inst "$T/pkgA" --uninstall; rc=$?
if [ "$rc" != "0" ] && grep -q 'corrupt\|not a Man install manifest\|refusing' "$T/out.log"; then ok "corrupt manifest: uninstall refused with clear message"; else bad "corrupt uninstall: rc=$rc $(head -1 "$T/out.log")"; fi
[ -f "$prefix/lib/man/README.md" ] && ok "corrupt manifest: files untouched" || bad "corrupt manifest: files deleted"
[ -f "$prefix/lib/man/install-manifest.json" ] && ok "corrupt manifest left in place" || bad "corrupt manifest removed"
run_inst "$T/pkgB"; rc=$?
if [ "$rc" != "0" ] && grep -q 'corrupt\|not a Man install manifest\|refusing' "$T/out.log"; then ok "corrupt manifest: update (default) refused with clear message"; else bad "corrupt update: rc=$rc $(head -1 "$T/out.log")"; fi
[ "$(val README.md)" = "A readme" ] && [ -f "$prefix/lib/man/A-only.txt" ] && ok "corrupt manifest: A intact" || bad "corrupt manifest: A damaged"
cp "$T/manifest.bak" "$prefix/lib/man/install-manifest.json"

echo "== 4b. D180 old-uninstall failure (read-only product dir) -> abort, restore A, install no B =="
chmod 500 "$prefix/lib/man"
run_inst "$T/pkgB" --update; rc=$?
if [ "$rc" != "0" ] && grep -q 'old install was not fully removed' "$T/out.log" && grep -q 'old uninstall failed/incomplete' "$T/out.log"; then ok "old-uninstall failure: update exit!=0 and reported old not cleared"; else bad "old-uninstall failure: rc=$rc $(tail -3 "$T/out.log" | tr '\n' ' ')"; fi
if grep -q 'previous install restored' "$T/out.log"; then ok "old-uninstall failure: previous install A restored from backup"; else bad "old-uninstall failure: restore message missing"; fi
[ "$(val README.md)" = "A readme" ] && [ -f "$prefix/lib/man/A-only.txt" ] && [ ! -e "$prefix/lib/man/B-only.txt" ] && ok "old-uninstall failure: A intact, B not installed" || bad "old-uninstall failure: A/B state wrong"
[ "$(val my-notes.txt)" = "user notes" ] && ok "old-uninstall failure: user file kept" || bad "old-uninstall failure: user file lost"
[ -x "$prefix/bin/lanc" ] && [ "$("$prefix/bin/lanc" 2>/dev/null)" = "lanc 0.1.0" ] && ok "old-uninstall failure: A lanc runs (restored)" || bad "old-uninstall failure: A lanc broken"
grep -q '"versionInfo":"0.1.0"' "$prefix/lib/man/sbom.spdx.json" 2>/dev/null && ok "old-uninstall failure: A manifest/SBOM restored" || bad "old-uninstall failure: A manifest wrong"
[ "$(grep -cF '# >>> man-lang >>>' "$home/.profile" 2>/dev/null)" = "1" ] && grep -qF 'user profile content' "$home/.profile" && ok "old-uninstall failure: profile marker/user content restored" || bad "old-uninstall failure: profile marker/user content wrong"
chmod 700 "$prefix/lib/man"

echo "== 5. mid-copy failure -> rollback restores A =="
# A regular file where B needs a new directory: copying newdir/ fails mid-upgrade.
printf 'block\n' > "$prefix/lib/man/newdir"
run_inst "$T/pkgB" --force; rc=$?
if [ "$rc" != "0" ] && grep -q 'previous install restored' "$T/out.log"; then ok "mid-copy failure: upgrade exit!=0 and reported rollback"; else bad "mid-copy failure: rc=$rc $(tail -3 "$T/out.log" | tr '\n' ' ')"; fi
[ "$(val README.md)" = "A readme" ] && ok "rollback: README=A" || bad "rollback: README=$(val README.md)"
[ "$(val lib/man/llvm/bin/fake-llvm)" = "llvm-A" ] && ok "rollback: bundled payload=A" || bad "rollback: payload wrong"
[ -f "$prefix/bin/lanc" ] && ok "rollback: bin/lanc present" || bad "rollback: bin/lanc missing"
[ -f "$prefix/lib/man/A-only.txt" ] && ok "rollback: A-only restored" || bad "rollback: A-only missing"
grep -q '"versionInfo":"0.1.0"' "$prefix/lib/man/sbom.spdx.json" 2>/dev/null && ok "rollback: SBOM=A" || bad "rollback: SBOM not restored to A"
[ ! -e "$prefix/lib/man/B-only.txt" ] && ok "rollback: no B-only leaked" || bad "rollback: B-only leaked"
[ "$(val my-notes.txt)" = "user notes" ] && ok "rollback: user file kept" || bad "rollback: user file lost"
grep -q 'B readme' "$prefix/lib/man/README.md" 2>/dev/null && bad "rollback: README still B" || ok "rollback: no B README residue"
[ ! -e "$prefix/lib/man/z-conflict.txt" ] && ok "rollback: no z-conflict (B-only) leaked" || bad "rollback: z-conflict leaked"
[ ! -e "$prefix/lib/man/newdir/file.txt" ] && ok "rollback: no newdir/file.txt leaked" || bad "rollback: newdir/file.txt leaked"
rm -f "$prefix/lib/man/newdir"

echo "== 5c. FI-D01: corrupt old payload + failed upgrade -> explicit restore failure, backup kept =="
cp "$prefix/lib/man/README.md" "$T/readmeA.bak"           # known-good copy for after the recovery test
printf 'CORRUPT-OLD\n' > "$prefix/lib/man/README.md"     # no longer matches A's manifest sha256
printf 'block\n' > "$prefix/lib/man/newdir"              # force B copy failure -> rollback path
run_inst "$T/pkgB" --force; rc=$?
if [ "$rc" != "0" ] && grep -q 'AUTOMATIC RESTORE FAILED' "$T/out.log"; then ok "corrupt old payload + failed upgrade: rollback reports AUTOMATIC RESTORE FAILED (no false success)"; else bad "rollback-fail not reported (rc=$rc) $(tail -2 "$T/out.log" | tr '\n' ' ')"; fi
bkp=$(sed -n 's/.*previous files kept at \(.*\)$/\1/p' "$T/out.log" | head -n 1)
if [ -n "$bkp" ] && [ -d "$bkp" ] && [ -f "$bkp/install-manifest.json" ]; then ok "rollback-fail: backup kept at $bkp"; else bad "rollback-fail: backup not kept ($bkp)"; fi
# manual recovery from the kept backup (restore manifest + files; remove the injected conflict)
if [ -n "$bkp" ] && [ -d "$bkp" ]; then
    cp "$bkp/install-manifest.json" "$prefix/lib/man/install-manifest.json"
    ( cd "$bkp/files" && find . \( -type f -o -type l \) -print ) | sed 's#^\./##' | while IFS= read -r f; do
        mkdir -p "$(dirname "$prefix/$f")" 2>/dev/null || true
        cp -P "$bkp/files/$f" "$prefix/$f" 2>/dev/null || true
    done
fi
rm -f "$prefix/lib/man/newdir"
[ "$(val README.md)" = "CORRUPT-OLD" ] && ok "manual recovery restores the backed-up old state (corrupt old README preserved & still flagged)" || bad "manual recovery: README=$(val README.md)"
[ "$(val lib/man/llvm/bin/fake-llvm)" = "llvm-A" ] && ok "manual recovery: payload=A" || bad "manual recovery: payload wrong"
[ -f "$prefix/bin/lanc" ] && ok "manual recovery: bin/lanc present" || bad "manual recovery: bin/lanc missing"
cp "$T/readmeA.bak" "$prefix/lib/man/README.md"            # user restores the known-good file separately
[ "$(val README.md)" = "A readme" ] && ok "after restoring known-good README: A fully recovered" || bad "known-good README restore failed"
if [ -n "$bkp" ]; then rm -rf "$bkp"; rm -rf "$(dirname "$bkp")" 2>/dev/null || true; fi

echo "== 6. uninstall after rollback (user file kept; repeatable) =="
run_inst "$T/pkgA" --uninstall; rc=$?
[ "$rc" = "0" ] && ok "uninstall exit 0" || { bad "uninstall exit $rc"; cat "$T/out.log"; }
[ ! -e "$prefix/bin/lanc" ] && ok "bin/lanc removed" || bad "bin/lanc left"
[ ! -e "$prefix/lib/man/bin/lanc" ] && ok "lib lanc removed" || bad "lib lanc left"
[ ! -e "$prefix/lib/man/README.md" ] && ok "README removed" || bad "README left"
[ ! -e "$prefix/lib/man/sbom.spdx.json" ] && ok "sbom.spdx.json removed" || bad "sbom.spdx.json left"
[ ! -e "$prefix/lib/man/LICENSE" ] && ok "LICENSE removed" || bad "LICENSE left"
[ ! -e "$prefix/lib/man/install-manifest.json" ] && ok "install-manifest removed" || bad "manifest left"
[ "$(val my-notes.txt)" = "user notes" ] && ok "user file kept by uninstall" || bad "user file deleted"
if [ -f "$home/.profile" ] && ! grep -qF '# >>> man-lang >>>' "$home/.profile" && grep -qF 'user profile content' "$home/.profile"; then ok "uninstall: profile marker removed, user profile content kept"; else bad "uninstall: profile marker/user content wrong"; fi
left=$(find "$prefix/lib/man" -mindepth 1 2>/dev/null | wc -l | tr -d ' ')
[ "$left" = "1" ] && ok "residue = only user file" || bad "residue: $left entries"
run_inst "$T/pkgA" --uninstall; rc=$?
[ "$rc" = "0" ] && grep -q 'nothing to uninstall' "$T/out.log" && ok "second uninstall is a no-op" || bad "second uninstall rc=$rc"

echo "== 7. FI-FIND-02: half-install (no manifest) refused; --uninstall --force / --clean-partial clean =="
printf 'keep me\n' > "$prefix/user-keep.txt"
mkdir -p "$prefix/lib/man/bin" "$prefix/lib/man/lib/man/llvm/bin" "$prefix/bin"
cp "$T/pkgA/bin/lanc" "$prefix/lib/man/bin/lanc"
cp "$T/pkgA/manifest.json" "$prefix/lib/man/manifest.json"
cp "$T/pkgA/README.md" "$prefix/lib/man/README.md"
printf 'llvm-A\n' > "$prefix/lib/man/lib/man/llvm/bin/fake-llvm"
ln -sf "$prefix/lib/man/bin/lanc" "$prefix/bin/lanc" 2>/dev/null || cp "$T/pkgA/bin/lanc" "$prefix/bin/lanc"
run_inst "$T/pkgA" --uninstall; rc=$?
[ "$rc" != "0" ] && grep -q 'Refusing to guess\|--uninstall --force' "$T/out.log" && ok "half-install: plain --uninstall refuses with guidance" || bad "half-install: plain uninstall rc=$rc"
[ -f "$prefix/lib/man/bin/lanc" ] && ok "half-install: refused uninstall left files intact" || bad "half-install: files removed on refusal"
run_inst "$T/pkgA" --uninstall --force; rc=$?
[ "$rc" = "0" ] && grep -q 'forced cleanup done' "$T/out.log" && ok "half-install: --uninstall --force cleans (exit 0)" || bad "half-install: force clean rc=$rc ($(tail -2 "$T/out.log" | tr '\n' ' '))"
[ ! -e "$prefix/lib/man" ] && [ ! -e "$prefix/bin/lanc" ] && ok "half-install: product paths removed" || bad "half-install: residue left"
[ -f "$prefix/user-keep.txt" ] && ok "half-install: user file outside product paths kept" || bad "half-install: user file lost"
mkdir -p "$prefix/lib/man/bin"
cp "$T/pkgA/manifest.json" "$prefix/lib/man/manifest.json"
cp "$T/pkgA/bin/lanc" "$prefix/lib/man/bin/lanc"
run_inst "$T/pkgA" --clean-partial; rc=$?
[ "$rc" = "0" ] && [ ! -e "$prefix/lib/man" ] && ok "--clean-partial alias cleans half-install" || bad "--clean-partial failed (rc=$rc)"
rm -f "$prefix/user-keep.txt"

echo ""
if [ "$fail" = "0" ]; then echo "ALL PASS"; exit 0; else echo "SOME FAILED"; exit 1; fi
