#!/bin/bash
# verify-linux-rpm-wsl.sh - read-only Linux rpm payload audit inside WSL (verify-release; non-clean OS).
#
# Purpose: local rpm payload verification when the Windows host has no rpm/rpm2cpio:
#   rpm -qpl / %{LICENSE} / rpm --root install / payload lanc --version+doctor / LICENSE / manifest /
#   sbom.spdx.json presence+shape+file hashes / rpm --root -e residue.
# Run inside WSL as root (Lead-authorized rpm install; WSL is NOT a clean OS; not a clean VM; not physical):
#   wsl -u root -e bash scripts/verify-linux-rpm-wsl.sh /mnt/c/<path>/man-lang-0.1.0-1.x86_64.rpm <expect_commit8> --out /mnt/c/<temp>/rpm-audit.log
# Options:
#   --allow-no-sbom   C (pre-repair-481) rpm has no sbom.spdx.json; expect/record that limitation instead of failing.
#   --expect-llvm <v> default 23.1.7
# Exit 0 iff no FAIL; read-only except /tmp rpm root and --out log.
set -u
RPM="${1:-}"; EXPECT="${2:-}"
if [ -z "$RPM" ] || [ -z "$EXPECT" ]; then echo "usage: $0 <rpm> <expect_commit> [--allow-no-sbom] [--expect-llvm 23.1.7] [--out log]" >&2; exit 2; fi
shift 2
ALLOW_NO_SBOM=0; EXPECT_LLVM='23.1.7'; OUT=''
while [ $# -gt 0 ]; do
  case "$1" in
    --allow-no-sbom) ALLOW_NO_SBOM=1; shift ;;
    --expect-llvm) EXPECT_LLVM="${2:-}"; shift 2 ;;
    --out) OUT="${2:-}"; shift 2 ;;
    *) echo "unknown arg: $1" >&2; exit 2 ;;
  esac
done
if [ -n "$OUT" ]; then exec > "$OUT" 2>&1; fi
pass=0; fail=0; skip=0
ck() { rc=$1; msg=$2; if [ "$rc" -eq 0 ]; then pass=$((pass+1)); echo "PASS: $msg"; else fail=$((fail+1)); echo "FAIL($rc): $msg"; fi; }
sk() { skip=$((skip+1)); echo "SKIP: $1"; }
echo "=== verify-linux-rpm-wsl START $(date -u +%FT%TZ) host=$(uname -m) kernel=$(uname -r) rpm=$(rpm --version 2>/dev/null) ==="
echo "rpm=$RPM expect_commit=$EXPECT expect_llvm=$EXPECT_LLVM allow_no_sbom=$ALLOW_NO_SBOM"
TMP=$(mktemp -d /tmp/man-rpm-audit.XXXXXX); RR=$(mktemp -d /tmp/man-rpm-root.XXXXXX)
cleanup() { rm -rf "$TMP" "$RR" 2>/dev/null || true; }
trap cleanup EXIT
echo "rpm_bytes=$(stat -c %s "$RPM" 2>/dev/null) rpm_sha256=$(sha256sum "$RPM" 2>/dev/null | awk '{print $1}')"
echo "--- A. rpm -qpl / %{LICENSE} / info ---"
rpm -qpl "$RPM" > "$TMP/qpl.txt" 2> "$TMP/qpl.err"; ck $? "rpm -qpl exit0 ($(wc -l < "$TMP/qpl.txt") paths)"
for p in /usr/bin/lanc /usr/lib/man-lang/LICENSE /usr/lib/man-lang/manifest.json /usr/lib/man-lang/bin/lanc; do grep -qxF "$p" "$TMP/qpl.txt"; ck $? "qpl contains $p"; done
grep -q 'lib/man/llvm/bin/clang' "$TMP/qpl.txt"; ck $? "qpl contains bundled LLVM clang"
RPM_LIC=$(rpm -qp --qf '%{LICENSE}' "$RPM" 2>/dev/null); echo "rpm_license_field=[$RPM_LIC]"
[ "$RPM_LIC" = "LicenseRef-MITNC-1.0" ]; ck $? "rpm %{LICENSE}=LicenseRef-MITNC-1.0"
echo "--- B. rpm --root install ---"
rpm --root "$RR" --initdb; ck $? "rpm --root --initdb"
rpm --root "$RR" -i --nodeps --nosignature --noscripts "$RPM" > "$TMP/install.log" 2>&1; ck $? "rpm --root -i exit0"; tail -2 "$TMP/install.log"
P="$RR/usr/lib/man-lang"
test -x "$P/bin/lanc"; ck $? "payload bin/lanc executable"
test -f "$P/LICENSE"; ck $? "payload LICENSE present"
echo "--- C. payload lanc --version / doctor ---"
"$P/bin/lanc" --version > "$TMP/ver.txt" 2>&1; ck $? "payload lanc --version exit0"; cat "$TMP/ver.txt"
grep -q "$EXPECT" "$TMP/ver.txt"; ck $? "payload --version contains expect commit $EXPECT"
grep -q "LLVM $EXPECT_LLVM" "$TMP/ver.txt"; ck $? "payload --version LLVM $EXPECT_LLVM"
"$P/bin/lanc" doctor > "$TMP/doc.txt" 2>&1; ck $? "payload lanc doctor exit0"; tail -2 "$TMP/doc.txt"
grep -q '0 errors, 0 warnings' "$TMP/doc.txt"; ck $? "payload doctor 0 errors, 0 warnings"
echo "--- D. payload LICENSE / manifest / SBOM ---"
head -2 "$P/LICENSE"
grep -q 'LicenseRef-MITNC-1.0' "$P/LICENSE"; ck $? "payload LICENSE LicenseRef-MITNC-1.0"
grep -q 'NO CLAUDE' "$P/LICENSE"; ck $? "payload LICENSE NO CLAUDE"
python3 - "$P" "$TMP" "$EXPECT" "$ALLOW_NO_SBOM" "$EXPECT_LLVM" <<'PY'
import sys, os, json, hashlib, re
P, TMP, EXPECT, ALLOW, LLVM = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4] == '1', sys.argv[5]
p = os.path.join(P, 'manifest.json')
try:
    m = json.load(open(p, encoding='utf-8'))
    print('manifest: commit=%s llvm=%s version=%s kind=%s files=%d' % (m.get('commit'), m.get('llvm'), m.get('version'), m.get('kind'), len(m.get('files', []))))
except Exception as e:
    print('FAIL python: manifest unreadable: %r' % (e,)); sys.exit(1)
def ck(cond, msg):
    print(('PASS: ' if cond else 'FAIL: ') + msg)
    if not cond: open(os.path.join(TMP, 'pyfail'), 'w').write('1')
ck(str(m.get('commit', '')).startswith(EXPECT), 'manifest.commit starts with ' + EXPECT)
ck(m.get('llvm') == LLVM, 'manifest.llvm == ' + LLVM)
files = m.get('files', [])
names = [f.get('path') if isinstance(f, dict) else f for f in files]
sbom_paths = [os.path.join(P, 'sbom.spdx.json'), os.path.join(P, '..', '..', 'share', 'man-lang', 'sbom.spdx.json')]
present = [os.path.isfile(x) for x in sbom_paths]
print('sbom present: %s' % [(x, pr) for x, pr in zip(sbom_paths, present)])
if not any(present):
    if ALLOW:
        print('SKIP: no sbom.spdx.json (C frozen rpm; --allow-no-sbom)')
    else:
        ck(any('sbom.spdx.json' in str(n) for n in names), 'manifest.files lists sbom.spdx.json')
        ck(False, 'sbom.spdx.json present in payload')
else:
    ck(any('sbom.spdx.json' in str(n) for n in names), 'manifest.files lists sbom.spdx.json')
    ck(all(present), 'sbom.spdx.json present in both payload paths')
    if all(present):
        h = [hashlib.sha256(open(x, 'rb').read()).hexdigest() for x in sbom_paths]
        ck(h[0] == h[1], 'two sbom copies identical')
    sp = sbom_paths[0]
    sb = json.load(open(sp, encoding='utf-8'))
    print('sbom: spdxVersion=%s license=%s files=%d' % (sb.get('spdxVersion'), [x.get('licenseDeclared') for x in sb.get('packages', [])], len(sb.get('files', []))))
    ck(sb.get('spdxVersion') == 'SPDX-2.3', 'sbom SPDX-2.3')
    lics = [x.get('licenseDeclared') for x in sb.get('packages', [])]
    ck(any('LicenseRef-MITNC-1.0' in str(x) for x in lics), 'sbom package LicenseRef-MITNC-1.0')
    # map sbom files by name (strip ./) and compare sha256/bytes for files present on disk
    sb_files = {}
    for f in sb.get('files', []):
        n = str(f.get('fileName', '')).lstrip('./')
        sb_files[n] = f
    checked = 0; bad = []
    for n, f in sb_files.items():
        fp = os.path.join(P, n)
        if not os.path.isfile(fp):
            continue
        h = hashlib.sha256(open(fp, 'rb').read()).hexdigest()
        sz = os.path.getsize(fp)
        sums = f.get('checksums', [])
        sha = next((s.get('checksumValue') for s in sums if str(s.get('algorithm', '')).upper() == 'SHA256'), None)
        if sha and sha.lower() != h:
            bad.append(n + ':sha'); continue
        if f.get('fileSize') is not None and int(f.get('fileSize')) != sz:
            bad.append(n + ':size'); continue
        checked += 1
    print('sbom file hash/size checked=%d bad=%s' % (checked, bad))
    ck(len(bad) == 0 and checked > 0, 'sbom file sha256/bytes match payload files')
sys.exit(1 if os.path.exists(os.path.join(TMP, 'pyfail')) else 0)
PY
ck $? "python payload manifest/SBOM checks"
echo "--- E. rpm --root -q / -e / residue ---"
rpm --root "$RR" -q man-lang; ck $? "rpm --root -q man-lang"
rpm --root "$RR" -e man-lang; ck $? "rpm --root -e exit0"
test ! -e "$RR/usr/lib/man-lang"; ck $? "erase: /usr/lib/man-lang absent"
test ! -e "$RR/usr/bin/lanc"; ck $? "erase: /usr/bin/lanc absent"
echo "=== verify-linux-rpm-wsl SUMMARY: pass=$pass fail=$fail skip=$skip ==="
sync
[ "$fail" -eq 0 ]
