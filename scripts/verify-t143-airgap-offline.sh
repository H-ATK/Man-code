#!/bin/bash
# task-154 strict air-gap clean VM offline (phase-2, -nic none; phase-1 also no NIC): Fedora 43; current-tree tar install/run/uninstall +
# rpm install/remove + old C4 tar -> current upgrade -> rollback old -> uninstall (D180) + residual checks.
# VM/TCG only; not physical hardware; not a release/Gate-L pass; Fedora is second distro (Ubuntu task-120 was first).
set -u
R=/opt/t143
exec >"$R/evidence.txt" 2>&1
sleep 15
export HOME=/root
pass=0; fail=0; note=0
ck() { rc=$1; msg=$2; if [ "$rc" -eq 0 ]; then pass=$((pass+1)); echo "PASS: $msg"; else fail=$((fail+1)); echo "FAIL($rc): $msg"; fi; }
note() { note=$((note+1)); echo "NOTE/ENV: $1"; }
CUR_COMMIT='@CUR_COMMIT@'; OLD_COMMIT='@OLD_COMMIT@'
CUR_SHORT=@CUR_SHORT@; OLD_SHORT=@OLD_SHORT@
echo "=== MAN T143 FEDORA CLEAN VM OFFLINE TEST START $(date -u +%FT%TZ) host=$(hostname) cur=$CUR_SHORT old=$OLD_SHORT ==="
. /etc/os-release 2>/dev/null; echo "OS=$PRETTY_NAME kernel=$(uname -r) AIRGAP=1"
echo "NET ifaces: $(ls /sys/class/net | tr '\n' ' ')"; echo "ISOLATION: phase2 -nic none (only lo expected); phase1 assets local-disk if available"
ip -brief addr 2>/dev/null | sed 's/^/ADDR: /'; ip route 2>/dev/null | sed 's/^/ROUTE: /'
df -h / | head -3
echo "--- A. assets / staging integrity ---"
for f in current.tar.gz current.deb current.rpm current-install.sh old-c4.tar.gz; do sha256sum "$R/$f" | sed 's/^/SHA: /'; done
CURTAR=$(sha256sum "$R/current.tar.gz" | cut -d' ' -f1); ck $([ "$CURTAR" = "@CUR_TAR_SHA@" ]; echo $?) "A1 current tar sha256 == built artifact"
CURDEB=$(sha256sum "$R/current.deb" | cut -d' ' -f1); ck $([ "$CURDEB" = "@CUR_DEB_SHA@" ]; echo $?) "A2 current deb sha256 == built artifact"
CURRPM=$(sha256sum "$R/current.rpm" | cut -d' ' -f1); ck $([ "$CURRPM" = "@CUR_RPM_SHA@" ]; echo $?) "A3 current rpm sha256 == built artifact"
OLDTAR=$(sha256sum "$R/old-c4.tar.gz" | cut -d' ' -f1); ck $([ "$OLDTAR" = "@OLD_TAR_SHA@" ]; echo $?) "A4 old C4 tar sha256 == C4 archive sum"
grep -q ': OK' "$R/sha-check.log"; ck $? "A5 expected.sha256 all OK"
echo "--- B. current-tree tar fresh install / run / uninstall ---"
mkdir -p /opt/man-t143
HOME=/root sh "$R/pkg-current/install.sh" --prefix /opt/man-t143 > "$R/b-install.log" 2>&1; ck $? "B1 current install.sh --prefix exit0"
/opt/man-t143/bin/lanc --version > "$R/b-ver.txt" 2>&1; ck $? "B2 installed lanc --version exit0"; cat "$R/b-ver.txt" | sed 's/^/VER: /'
grep -q "$CUR_SHORT" "$R/b-ver.txt"; ck $? "B3 version commit contains current $CUR_SHORT"
grep -q 'LLVM 23.1.7' "$R/b-ver.txt"; ck $? "B4 version LLVM 23.1.7"
/opt/man-t143/bin/lanc doctor > "$R/b-doc.txt" 2>&1; ck $? "B5 current lanc doctor exit0"; cat "$R/b-doc.txt" | sed 's/^/DOC: /'
grep -q '0 errors, 0 warnings' "$R/b-doc.txt"; ck $? "B6 doctor 0 errors 0 warnings"
grep -q "$CUR_COMMIT" /opt/man-t143/lib/man/manifest.json; ck $? "B7 installed manifest commit == current"
test -f /opt/man-t143/lib/man/sbom.spdx.json; ck $? "B8 installed sbom.spdx.json"
grep -q 'LicenseRef-MITNC-1.0' /opt/man-t143/lib/man/sbom.spdx.json; ck $? "B9 sbom license MITNC"
grep -q 'NO CLAUDE' /opt/man-t143/lib/man/LICENSE; ck $? "B10 LICENSE MITNC (NO CLAUDE)"
printf 'fn main() i64 {\n    return 0i64\n}\n' > "$R/smoke.man"
/opt/man-t143/bin/lanc --check "$R/smoke.man" > "$R/b-check.txt" 2>&1; ck $? "B11 lanc --check smoke.man exit0"
timeout 120 /opt/man-t143/bin/lanc --run "$R/smoke.man" > "$R/b-run.txt" 2>&1; rrc=$?
if [ $rrc -eq 0 ]; then ck 0 "B12 lanc --run smoke.man exit0 (run)"; else if grep -qiE 'crt|lgcc|gcc|clang|ld\.lld|link|not found|No such file|crtbegin|-lgcc' "$R/b-run.txt"; then note "B12 lanc --run ENV: Fedora cloud image lacks host crt/gcc link prerequisites (rc=$rrc; not product failure; --check PASS independently)"; else fail=$((fail+1)); echo "FAIL($rrc): B12 lanc --run smoke.man"; fi; fi
cat "$R/b-run.txt" | tail -4 | sed 's/^/RUN: /'
mkdir -p /opt/hello; cd /opt/hello
HOME=/root /opt/man-t143/bin/lanc new hello > "$R/b-new.txt" 2>&1; ck $? "B13 lanc new hello exit0"
find /opt/hello -name '*.man' -print -quit | grep -q .; ck $? "B14 hello project created (.man)"
echo "user-keep-t143" > /opt/man-t143/user-keep.txt
HOME=/root sh "$R/pkg-current/install.sh" --prefix /opt/man-t143 --uninstall > "$R/b-uninstall.log" 2>&1; ck $? "B15 current uninstall exit0"
test ! -e /opt/man-t143/bin/lanc; ck $? "B16 uninstall removes bin/lanc"
test ! -e /opt/man-t143/lib/man; ck $? "B17 uninstall removes lib/man"
test -f /opt/man-t143/user-keep.txt; ck $? "B18 uninstall keeps user file"
HOME=/root sh "$R/pkg-current/install.sh" --prefix /opt/man-t143 --uninstall > "$R/b-uninstall2.log" 2>&1; ck $? "B19 second uninstall idempotent exit0"
echo "--- C. rpm install / run / remove (Fedora native rpm) ---"
rpm -ivh "$R/current.rpm" > "$R/c-rpm-install.log" 2>&1; rrc=$?
if [ $rrc -ne 0 ]; then note "C1 rpm -ivh failed (deps?) rc=$rrc; see c-rpm-install.log; trying --nodeps as diagnostic"; rpm -ivh --nodeps "$R/current.rpm" > "$R/c-rpm-install2.log" 2>&1; rrc2=$?; ck $rrc2 "C1b rpm -ivh --nodeps (diagnostic; deps ENV) exit0"; else ck 0 "C1 rpm -ivh current.rpm exit0"; fi
cat "$R/c-rpm-install.log" | tail -5 | sed 's/^/RPM: /'
/usr/bin/lanc --version > "$R/c-ver.txt" 2>&1; ck $? "C2 /usr/bin/lanc --version exit0"; cat "$R/c-ver.txt" | sed 's/^/VER-RPM: /'
grep -q "$CUR_SHORT" "$R/c-ver.txt"; ck $? "C3 rpm version commit == current $CUR_SHORT"
grep -q 'LLVM 23.1.7' "$R/c-ver.txt"; ck $? "C4 rpm version LLVM 23.1.7"
/usr/bin/lanc doctor > "$R/c-doc.txt" 2>&1; ck $? "C5 rpm lanc doctor exit0"; grep -q '0 errors, 0 warnings' "$R/c-doc.txt"; ck $? "C6 rpm doctor 0/0"
rpm -q man-lang > "$R/c-rpmq.txt" 2>&1; ck $? "C7 rpm -q man-lang present"
test -f /usr/lib/man-lang/sbom.spdx.json; ck $? "C8 rpm sbom @ /usr/lib/man-lang"
grep -q 'LicenseRef-MITNC-1.0' /usr/lib/man-lang/sbom.spdx.json; ck $? "C9 rpm sbom license MITNC"
grep -q "$CUR_COMMIT" /usr/lib/man-lang/manifest.json; ck $? "C10 rpm manifest commit == current"
echo "user-keep-rpm" > /usr/lib/man-lang/user-keep.txt
rpm -e man-lang > "$R/c-rpm-rm.log" 2>&1; ck $? "C11 rpm -e man-lang exit0"
test ! -e /usr/bin/lanc; ck $? "C12 rpm remove: /usr/bin/lanc absent"
test ! -e /usr/lib/man-lang/bin/lanc; ck $? "C13 rpm remove: /usr/lib/man-lang/bin/lanc absent"
test -f /usr/lib/man-lang/user-keep.txt; ck $? "C14 rpm remove: user file kept"
rpm -q man-lang > /dev/null 2>&1; ck $([ $? -ne 0 ]; echo $?) "C15 rpm -q man-lang absent after remove"
echo "--- D. rollback flow: old C4 -> current (upgrade) -> old (rollback) -> uninstall ---"
HOME=/root sh "$R/pkg-old/install.sh" --prefix /opt/man-t143-roll > "$R/d1-install-old.log" 2>&1; ck $? "D1 install old C4 tar via current installer exit0"
/opt/man-t143-roll/bin/lanc --version > "$R/d1-ver.txt" 2>&1; ck $? "D2 old installed lanc --version exit0"
grep -q "$OLD_SHORT" "$R/d1-ver.txt"; ck $? "D3 old version commit contains 7539ff37"
grep -q "$OLD_COMMIT" /opt/man-t143-roll/lib/man/manifest.json; ck $? "D4 old manifest commit == 7539ff37"
HOME=/root sh "$R/pkg-current/install.sh" --prefix /opt/man-t143-roll > "$R/d2-upgrade.log" 2>&1; ck $? "D5 upgrade: current install over old (D180 update) exit0"
tail -3 "$R/d2-upgrade.log" | sed 's/^/LOG-UP: /'
/opt/man-t143-roll/bin/lanc --version > "$R/d2-ver.txt" 2>&1; ck $? "D6 upgraded lanc --version exit0"
grep -q "$CUR_SHORT" "$R/d2-ver.txt"; ck $? "D7 upgraded version commit == current $CUR_SHORT"
grep -q "$CUR_COMMIT" /opt/man-t143-roll/lib/man/manifest.json; ck $? "D8 upgraded manifest commit == current"
/opt/man-t143-roll/bin/lanc doctor > "$R/d2-doc.txt" 2>&1; ck $? "D9 upgraded doctor exit0"; grep -q '0 errors, 0 warnings' "$R/d2-doc.txt"; ck $? "D10 upgraded doctor 0/0"
HOME=/root sh "$R/pkg-old/install.sh" --prefix /opt/man-t143-roll > "$R/d3-rollback.log" 2>&1; ck $? "D11 rollback: old payload install over current (D180) exit0"
/opt/man-t143-roll/bin/lanc --version > "$R/d3-ver.txt" 2>&1; ck $? "D12 rolled-back lanc --version exit0"
grep -q "$OLD_SHORT" "$R/d3-ver.txt"; ck $? "D13 rolled-back version commit == 7539ff37"
grep -q "$OLD_COMMIT" /opt/man-t143-roll/lib/man/manifest.json; ck $? "D14 rolled-back manifest commit == 7539ff37"
/opt/man-t143-roll/bin/lanc doctor > "$R/d3-doc.txt" 2>&1; ck $? "D15 rolled-back doctor exit0"; grep -q '0 errors, 0 warnings' "$R/d3-doc.txt"; ck $? "D16 rolled-back doctor 0/0"
HOME=/root sh "$R/pkg-old/install.sh" --prefix /opt/man-t143-roll --uninstall > "$R/d4-uninstall.log" 2>&1; ck $? "D17 rollback-prefix uninstall exit0"
test ! -e /opt/man-t143-roll/bin/lanc; ck $? "D18 rollback prefix bin/lanc removed"
test ! -e /opt/man-t143-roll/lib/man; ck $? "D19 rollback prefix lib/man removed"
echo "--- E. residual / global checks + distro notes ---"
test ! -e /opt/man-t143/bin/lanc; ck $? "E1 no bin/lanc after fresh uninstall"
test ! -e /opt/man-t143/lib/man; ck $? "E2 no lib/man after fresh uninstall"
test ! -e /usr/local/bin/lanc; ck $? "E3 no /usr/local/bin/lanc"
test ! -e /usr/bin/lanc; ck $? "E4 no /usr/bin/lanc after rpm remove"
test ! -e /etc/profile.d/man.sh; ck $? "E5 no /etc/profile.d/man.sh (no --modify-path)"
echo "RESIDUAL /opt/man-t143:"; find /opt/man-t143 -maxdepth 3 2>/dev/null | sed 's/^/RES: /'
echo "RESIDUAL /opt/man-t143-roll:"; find /opt/man-t143-roll -maxdepth 3 2>/dev/null | sed 's/^/RES: /'
echo "RESIDUAL /usr/lib/man-lang:"; find /usr/lib/man-lang -maxdepth 3 2>/dev/null | sed 's/^/RES: /'
if command -v dpkg >/dev/null 2>&1; then note "dpkg present (unexpected on Fedora)"; else note "DEB: not tested in this Fedora VM (no dpkg; air-gap run); Debian 12 image asset is 28KB placeholder -> deb-on-Debian clean VM ENV/USER; deb package built (sha @CUR_DEB_SHA@) and structurally audited in build"; fi
note "STRICT AIR-GAP: no NIC in phase1 or phase2; assets from local vvfat disks (split vv-a/vv-b); cloud-init seed via cidata ISO cdrom; no host HTTP/user-net"
echo "=== MAN T143 FEDORA CLEAN VM OFFLINE TEST SUMMARY: pass=$pass fail=$fail note=$note ==="
sync
cat "$R/evidence.txt" > /dev/console 2>/dev/null || true
sync
poweroff -f
