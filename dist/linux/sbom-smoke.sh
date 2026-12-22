#!/bin/sh
# sbom-smoke.sh - F-01/IR-22 fixture smoke for the Linux full package SBOM/license path.
#
# 481 (2026-12-22): proves on a Linux host, in a TEMP layout only, that:
#   1. package-full.sh generates sbom.spdx.json (SPDX-2.3, LicenseRef-MITNC-1.0,
#      host/commit/llvm, files = manifest.files - sbom) and lists it in manifest.files;
#   2. make-deb.py builds a full deb carrying sbom.spdx.json + LICENSE under
#      /usr/lib/man-lang and /usr/share/man-lang;
#   3. make-rpm.py --dry-run validates the stage and emits a spec with the
#      LicenseRef-MITNC-1.0 tag + /usr/share/man-lang/sbom.spdx.json copy;
#   4. audit-packages.py passes on the new tar+deb+stage and rejects negatives
#      (tampered SBOM license, old MIT LICENSE, missing sbom.spdx.json).
#
# It uses stub lanc/LLVM tools and a synthetic commit: the built tar/deb are
# tiny fixtures, NOT real toolchain builds, NOT candidates, NOT releases.  The
# real full/rpm build runs in release.yml (C+1); rpmbuild is not needed here.
# Never writes dist/out or dist/stage (OUT is under mktemp); guards that.
#
# Usage:  sh dist/linux/sbom-smoke.sh
# Needs:  POSIX sh, python3, tar, sha256sum (WSL/Linux/Git Bash + python3).
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
REPO=$(CDPATH= cd -- "$here/../.." && pwd)
export PYTHONDONTWRITEBYTECODE=1
COMMIT=4814814814814814814814814814814814814814
fail=0
ok()  { echo "PASS: $*"; }
bad() { echo "FAIL: $*"; fail=1; }

T=$(mktemp -d 2>/dev/null || mktemp -d -t man-sbom-smoke)
cleanup() { rm -rf "$T"; }
trap cleanup EXIT INT TERM

command -v python3 >/dev/null 2>&1 || { echo "error: python3 required" >&2; exit 2; }
command -v sha256sum >/dev/null 2>&1 || { echo "error: sha256sum required" >&2; exit 2; }
command -v tar >/dev/null 2>&1 || { echo "error: tar required" >&2; exit 2; }

# Snapshot repo dist/out + dist/stage (if present) to prove we never touch them.
snapshot_dirs() {
    for d in "$REPO/dist/out" "$REPO/dist/stage"; do
        [ -d "$d" ] && find "$d" -type f -printf '%P\t%s\t%T@\n' 2>/dev/null
    done | sort
}
snapshot_dirs > "$T/dist-before.txt"

mkdir -p "$T/llvmbin" "$T/out" "$T/stage" "$T/tamper"
cd "$REPO" || exit 2

# --- stubs (fixture only; clearly not a real lanc/LLVM) ---
cat > "$T/lanc" <<'EOF'
#!/bin/sh
case "$1 $2" in
  "pkg lock") printf 'version = 1\n' > mans.lock; exit 0 ;;
esac
echo "lanc 0.1.0 (fixture stub; commit 48148148)"
EOF
chmod 755 "$T/lanc"
for t in clang ld.lld llvm-as llvm-objcopy llvm-dwarfdump; do
    printf '#!/bin/sh\necho "LLVM (http://llvm.org/):"\necho "  LLVM version 23.1.7"\n' > "$T/llvmbin/$t"
    chmod 755 "$T/llvmbin/$t"
done

echo "== 1. package-full.sh (TEMP OUT; synthetic commit) =="
OUT="$T/out" LANC="$T/lanc" LLVM_BIN="$T/llvmbin" MAN_COMMIT="$COMMIT" \
    sh dist/linux/package-full.sh > "$T/package-full.log" 2>&1
rc=$?
[ "$rc" = 0 ] && ok "package-full.sh exit 0" || { bad "package-full.sh exit $rc"; cat "$T/package-full.log"; }
tarfile=$(ls "$T/out/"*-full.tar.gz 2>/dev/null | head -n1)
[ -n "$tarfile" ] && ok "tar built: $(basename "$tarfile") ($(wc -c < "$tarfile") bytes)" || bad "no tar built"

echo "== 2. tar contents: manifest/SBOM/LICENSE =="
tar -xzf "$tarfile" -C "$T/stage"
[ -f "$T/stage/sbom.spdx.json" ] && ok "tar contains sbom.spdx.json" || bad "tar lacks sbom.spdx.json"
[ -f "$T/stage/LICENSE" ] && ok "tar contains LICENSE" || bad "tar lacks LICENSE"
grep -q '"path":"sbom.spdx.json"' "$T/stage/manifest.json" && ok "manifest.files lists sbom.spdx.json" || bad "manifest lacks sbom entry"
grep -q '"commit":"'"$COMMIT"'"' "$T/stage/manifest.json" && ok "manifest.commit = expected" || bad "manifest.commit wrong"
grep -q '"llvm":"23.1.7"' "$T/stage/manifest.json" && ok "manifest keeps compact llvm shape (release.yml grep)" || bad "manifest.llvm shape wrong"
grep -q 'LicenseRef-MITNC-1.0' "$T/stage/sbom.spdx.json" && ok "SBOM declares LicenseRef-MITNC-1.0" || bad "SBOM license wrong"
grep -q 'MITNC' "$T/stage/LICENSE" && ok "LICENSE is MITNC" || bad "LICENSE not MITNC"

echo "== 3. make-deb.py --full-tree =="
python3 -B dist/linux/make-deb.py --full-tree "$T/stage" --version 0.1.0 --arch amd64 --out "$T/out" > "$T/make-deb.log" 2>&1
rc=$?
[ "$rc" = 0 ] && ok "make-deb.py exit 0 / STRUCT_OK" || { bad "make-deb.py exit $rc"; cat "$T/make-deb.log"; }
debfile="$T/out/man-lang_0.1.0_amd64.deb"
if command -v dpkg-deb >/dev/null 2>&1; then
    dpkg-deb -c "$debfile" > "$T/deb-list.txt" 2>&1 || bad "dpkg-deb -c failed"
    grep -q 'usr/lib/man-lang/sbom.spdx.json' "$T/deb-list.txt" && ok "deb has /usr/lib/man-lang/sbom.spdx.json" || bad "deb missing lib sbom"
    grep -q 'usr/share/man-lang/sbom.spdx.json' "$T/deb-list.txt" && ok "deb has /usr/share/man-lang/sbom.spdx.json" || bad "deb missing compat sbom"
    grep -q 'usr/lib/man-lang/LICENSE' "$T/deb-list.txt" && ok "deb has /usr/lib/man-lang/LICENSE" || bad "deb missing lib LICENSE"
else
    echo "WARN: dpkg-deb not available; deb entry listing skipped (audit-packages still checks the payload)"
fi

echo "== 4. make-rpm.py --dry-run (no rpmbuild here) =="
python3 -B dist/linux/make-rpm.py --full-tree "$T/stage" --version 0.1.0 --arch x86_64 --out "$T/out" --dry-run > "$T/make-rpm.log" 2>&1
rc=$?
[ "$rc" = 0 ] && ok "make-rpm.py --dry-run exit 0" || { bad "make-rpm.py --dry-run exit $rc"; cat "$T/make-rpm.log"; }
grep -q 'License: LicenseRef-MITNC-1.0' "$T/out/man-lang.spec" && ok "rpm spec License: LicenseRef-MITNC-1.0" || bad "rpm spec license wrong"
grep -q 'usr/share/man-lang/sbom.spdx.json' "$T/out/man-lang.spec" && ok "rpm spec installs compat sbom" || bad "rpm spec lacks compat sbom"
grep -q 'cp -a .*usr/lib/man-lang' "$T/out/man-lang.spec" && ok "rpm spec copies full stage (sbom under /usr/lib/man-lang)" || bad "rpm spec payload copy unclear"

echo "== 5. audit-packages.py: new tar + deb + sums + stage =="
( cd "$T/out" && sha256sum *-full.tar.gz man-lang_0.1.0_amd64.deb | sort -k2 > SHA256SUMS-linux )
python3 -B dist/linux/audit-packages.py --tar "$tarfile" --deb "$debfile" --sums "$T/out/SHA256SUMS-linux" \
    --expect-commit "$COMMIT" --json "$T/audit-new.json" > "$T/audit-new.log" 2>&1
rc=$?
[ "$rc" = 0 ] && ok "audit new tar+deb exit 0 (0 findings)" || { bad "audit new exit $rc"; cat "$T/audit-new.log"; }
python3 -B dist/linux/audit-packages.py --tree "$T/stage" --expect-commit "$COMMIT" \
    --json "$T/audit-stage.json" > "$T/audit-stage.log" 2>&1
rc=$?
[ "$rc" = 0 ] && ok "audit stage tree exit 0 (0 findings)" || { bad "audit stage exit $rc"; cat "$T/audit-stage.log"; }

echo "== 6. negatives (fail-closed) =="
cp -a "$T/stage" "$T/tamper/bad-sbom"
python3 - "$T/tamper/bad-sbom/sbom.spdx.json" <<'PY'
import sys
p = sys.argv[1]
s = open(p, encoding="utf-8").read().replace("LicenseRef-MITNC-1.0", "MIT")
open(p, "w", encoding="utf-8").write(s)
PY
if python3 -B dist/linux/make-deb.py --full-tree "$T/tamper/bad-sbom" --version 0.1.0 --arch amd64 --out "$T/tamper/out1" > "$T/bad-sbom.log" 2>&1; then
    bad "make-deb accepted tampered SBOM license"
else
    ok "make-deb rejected tampered SBOM license"
fi
grep -q 'license\|sbom' "$T/bad-sbom.log" && ok "rejection names license/sbom" || bad "unclear SBOM rejection"
python3 -B dist/linux/audit-packages.py --tree "$T/tamper/bad-sbom" --expect-commit "$COMMIT" > "$T/audit-bad-sbom.log" 2>&1
[ "$?" = 2 ] && ok "audit tampered SBOM exit 2" || bad "audit tampered SBOM did not exit 2"
cp -a "$T/stage" "$T/tamper/bad-license"
printf 'MIT License\n\nPermission is hereby granted...\n' > "$T/tamper/bad-license/LICENSE"
if python3 -B dist/linux/make-rpm.py --full-tree "$T/tamper/bad-license" --version 0.1.0 --arch x86_64 --out "$T/tamper/out2" --dry-run > "$T/bad-license.log" 2>&1; then
    bad "make-rpm accepted old MIT LICENSE"
else
    ok "make-rpm rejected old MIT LICENSE"
fi
cp -a "$T/stage" "$T/tamper/no-sbom"
rm -f "$T/tamper/no-sbom/sbom.spdx.json"
if python3 -B dist/linux/make-deb.py --full-tree "$T/tamper/no-sbom" --version 0.1.0 --arch amd64 --out "$T/tamper/out3" > "$T/no-sbom.log" 2>&1; then
    bad "make-deb accepted stage without sbom.spdx.json"
else
    ok "make-deb rejected stage without sbom.spdx.json"
fi

echo "== 7. repo dist/out & dist/stage untouched =="
snapshot_dirs > "$T/dist-after.txt"
if cmp -s "$T/dist-before.txt" "$T/dist-after.txt"; then
    ok "dist/out & dist/stage unchanged ($(wc -l < "$T/dist-before.txt") files)"
else
    bad "dist/out or dist/stage changed during smoke"
    diff "$T/dist-before.txt" "$T/dist-after.txt" | head -n 10
fi
[ ! -e "$REPO/dist/out/stage-full" ] && ok "no stage-full written into repo" || bad "stage-full leaked into repo"

echo ""
if [ "$fail" = "0" ]; then echo "ALL PASS"; exit 0; else echo "SOME FAILED"; exit 1; fi
