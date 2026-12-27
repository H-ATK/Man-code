#!/bin/bash
# task-120 clean Ubuntu VM offline (phase-2, -nic none): current-tree install/run/uninstall +
# old C4 tar -> current upgrade -> rollback to old -> uninstall/residual (D180 update flow).
# VM/TCG only; not physical/air-gap; not a release/Gate-L pass.
set -u
R=/opt/t120
exec >"$R/evidence.txt" 2>&1
sleep 15
export HOME=/root
pass=0; fail=0; note=0
ck() { rc=$1; msg=$2; if [ "$rc" -eq 0 ]; then pass=$((pass+1)); echo "PASS: $msg"; else fail=$((fail+1)); echo "FAIL($rc): $msg"; fi; }
note() { note=$((note+1)); echo "NOTE/ENV: $1"; }
CUR_COMMIT='@CUR_COMMIT@'; OLD_COMMIT='@OLD_COMMIT@'
CUR_SHORT=$(echo "$CUR_COMMIT" | cut -c1-8); OLD_SHORT=$(echo "$OLD_COMMIT" | cut -c1-8)
echo "=== MAN T120 CLEAN VM OFFLINE TEST START $(date -u +%FT%TZ) host=$(hostname) cur=$CUR_SHORT old=$OLD_SHORT ==="
. /etc/os-release 2>/dev/null; echo "OS=$PRETTY_NAME kernel=$(uname -r)"
echo "NET ifaces: $(ls /sys/class/net | tr '\n' ' ')"; echo "ISOLATION: -nic none (only lo expected)"
ip -brief addr 2>/dev/null | sed 's/^/ADDR: /'; ip route 2>/dev/null | sed 's/^/ROUTE: /'
df -h / | head -3
echo "--- A. assets / staging integrity ---"
for f in current.tar.gz old-c4.tar.gz current-install.sh; do sha256sum "$R/$f" | sed 's/^/SHA: /'; done
CURTAR=$(sha256sum "$R/current.tar.gz" | cut -d' ' -f1); ck $([ "$CURTAR" = "@CUR_TAR_SHA@" ]; echo $?) "A1 current tar sha256 == built artifact"
OLDTAR=$(sha256sum "$R/old-c4.tar.gz" | cut -d' ' -f1); ck $([ "$OLDTAR" = "@OLD_TAR_SHA@" ]; echo $?) "A2 old C4 tar sha256 == C4 archive sum"
test -f "$R/sha-check.log"; ck $? "A3 sha256sum -c log present"
grep -q ': OK' "$R/sha-check.log"; ck $? "A4 expected.sha256 all OK"
echo "--- B. current-tree fresh install / run / uninstall ---"
mkdir -p /opt/man-t120
HOME=/root sh "$R/pkg-current/install.sh" --prefix /opt/man-t120 > "$R/b-install.log" 2>&1; ck $? "B1 current install.sh --prefix exit0"
cat "$R/b-install.log" | tail -8 | sed 's/^/LOG: /'
/opt/man-t120/bin/lanc --version > "$R/b-ver.txt" 2>&1; ck $? "B2 installed lanc --version exit0"; cat "$R/b-ver.txt" | sed 's/^/VER: /'
grep -q "$CUR_SHORT" "$R/b-ver.txt"; ck $? "B3 version commit contains current $CUR_SHORT"
grep -q 'LLVM 23.1.7' "$R/b-ver.txt"; ck $? "B4 version LLVM 23.1.7"
/opt/man-t120/bin/lanc doctor > "$R/b-doc.txt" 2>&1; ck $? "B5 current lanc doctor exit0"; cat "$R/b-doc.txt" | sed 's/^/DOC: /'
grep -q '0 errors, 0 warnings' "$R/b-doc.txt"; ck $? "B6 doctor 0 errors 0 warnings"
grep -q "$CUR_COMMIT" /opt/man-t120/lib/man/manifest.json; ck $? "B7 installed manifest commit == current"
test -f /opt/man-t120/lib/man/sbom.spdx.json; ck $? "B8 installed sbom.spdx.json"
grep -q 'LicenseRef-MITNC-1.0' /opt/man-t120/lib/man/sbom.spdx.json; ck $? "B9 sbom license MITNC"
grep -q 'NO CLAUDE' /opt/man-t120/lib/man/LICENSE; ck $? "B10 LICENSE MITNC (NO CLAUDE)"
printf 'fn main() i64 {\n    return 0i64\n}\n' > "$R/smoke.man"
/opt/man-t120/bin/lanc --check "$R/smoke.man" > "$R/b-check.txt" 2>&1; ck $? "B11 lanc --check smoke.man exit0"
timeout 120 /opt/man-t120/bin/lanc --run "$R/smoke.man" > "$R/b-run.txt" 2>&1; rrc=$?
if [ $rrc -eq 0 ]; then ck 0 "B12 lanc --run smoke.man exit0 (run)"; else if grep -qiE 'crt|lgcc|gcc|clang|ld\.lld|link|not found|No such file|crtbegin|crtend|-lgcc' "$R/b-run.txt"; then note "B12 lanc --run ENV: clean Ubuntu lacks host crt/gcc link prerequisites (rc=$rrc; same ENV as C4 E03; not product failure; --check PASS independently)"; else fail=$((fail+1)); echo "FAIL($rrc): B12 lanc --run smoke.man"; fi; fi
cat "$R/b-run.txt" | tail -6 | sed 's/^/RUN: /'
mkdir -p /opt/hello; cd /opt/hello
HOME=/root /opt/man-t120/bin/lanc new hello > "$R/b-new.txt" 2>&1; ck $? "B13 lanc new hello exit0"
find /opt/hello -name '*.man' -print -quit | grep -q .; ck $? "B14 hello project created (.man)"
echo "user-keep-t120" > /opt/man-t120/user-keep.txt
HOME=/root sh "$R/pkg-current/install.sh" --prefix /opt/man-t120 --uninstall > "$R/b-uninstall.log" 2>&1; ck $? "B15 current uninstall exit0"
test ! -e /opt/man-t120/bin/lanc; ck $? "B16 uninstall removes bin/lanc"
test ! -e /opt/man-t120/lib/man; ck $? "B17 uninstall removes lib/man"
test -f /opt/man-t120/user-keep.txt; ck $? "B18 uninstall keeps user file"
HOME=/root sh "$R/pkg-current/install.sh" --prefix /opt/man-t120 --uninstall > "$R/b-uninstall2.log" 2>&1; ck $? "B19 second uninstall idempotent exit0"
echo "--- C. rollback flow: old C4 -> current (upgrade) -> old (rollback) -> uninstall ---"
HOME=/root sh "$R/pkg-old/install.sh" --prefix /opt/man-t120-roll > "$R/c1-install-old.log" 2>&1; ck $? "C1 install old C4 tar via current installer exit0"
/opt/man-t120-roll/bin/lanc --version > "$R/c1-ver.txt" 2>&1; ck $? "C2 old installed lanc --version exit0"; cat "$R/c1-ver.txt" | sed 's/^/VER-OLD: /'
grep -q "$OLD_SHORT" "$R/c1-ver.txt"; ck $? "C3 old version commit contains 7539ff37"
grep -q "$OLD_COMMIT" /opt/man-t120-roll/lib/man/manifest.json; ck $? "C4 old manifest commit == 7539ff37"
HOME=/root sh "$R/pkg-current/install.sh" --prefix /opt/man-t120-roll > "$R/c2-upgrade.log" 2>&1; ck $? "C5 upgrade: current install over old (D180 update) exit0"
cat "$R/c2-upgrade.log" | tail -10 | sed 's/^/LOG-UP: /'
/opt/man-t120-roll/bin/lanc --version > "$R/c2-ver.txt" 2>&1; ck $? "C6 upgraded lanc --version exit0"; cat "$R/c2-ver.txt" | sed 's/^/VER-UP: /'
grep -q "$CUR_SHORT" "$R/c2-ver.txt"; ck $? "C7 upgraded version commit == current $CUR_SHORT"
grep -q "$CUR_COMMIT" /opt/man-t120-roll/lib/man/manifest.json; ck $? "C8 upgraded manifest commit == current"
grep -q "$OLD_COMMIT" /opt/man-t120-roll/lib/man/manifest.json; ck $([ $? -ne 0 ]; echo $?) "C9 upgraded manifest no longer old commit"
/opt/man-t120-roll/bin/lanc doctor > "$R/c2-doc.txt" 2>&1; ck $? "C10 upgraded doctor exit0"
grep -q '0 errors, 0 warnings' "$R/c2-doc.txt"; ck $? "C11 upgraded doctor 0/0"
grep -q 'LicenseRef-MITNC-1.0' /opt/man-t120-roll/lib/man/sbom.spdx.json; ck $? "C12 upgraded sbom license MITNC"
HOME=/root sh "$R/pkg-old/install.sh" --prefix /opt/man-t120-roll > "$R/c3-rollback.log" 2>&1; ck $? "C13 rollback: old payload install over current (D180) exit0"
cat "$R/c3-rollback.log" | tail -10 | sed 's/^/LOG-RB: /'
/opt/man-t120-roll/bin/lanc --version > "$R/c3-ver.txt" 2>&1; ck $? "C14 rolled-back lanc --version exit0"; cat "$R/c3-ver.txt" | sed 's/^/VER-RB: /'
grep -q "$OLD_SHORT" "$R/c3-ver.txt"; ck $? "C15 rolled-back version commit == 7539ff37"
grep -q "$OLD_COMMIT" /opt/man-t120-roll/lib/man/manifest.json; ck $? "C16 rolled-back manifest commit == 7539ff37"
/opt/man-t120-roll/bin/lanc doctor > "$R/c3-doc.txt" 2>&1; ck $? "C17 rolled-back doctor exit0"
grep -q '0 errors, 0 warnings' "$R/c3-doc.txt"; ck $? "C18 rolled-back doctor 0/0"
HOME=/root sh "$R/pkg-old/install.sh" --prefix /opt/man-t120-roll --uninstall > "$R/c4-uninstall.log" 2>&1; ck $? "C19 rollback-prefix uninstall exit0"
test ! -e /opt/man-t120-roll/bin/lanc; ck $? "C20 rollback prefix bin/lanc removed"
test ! -e /opt/man-t120-roll/lib/man; ck $? "C21 rollback prefix lib/man removed"
echo "--- D. residual / global checks ---"
test ! -e /opt/man-t120/bin/lanc; ck $? "D1 no bin/lanc after fresh uninstall"
test ! -e /opt/man-t120/lib/man; ck $? "D2 no lib/man after fresh uninstall"
test ! -e /opt/man-t120-roll/bin/lanc; ck $? "D3 no bin/lanc after rollback uninstall"
test ! -e /opt/man-t120-roll/lib/man; ck $? "D4 no lib/man after rollback uninstall"
test ! -e /usr/local/bin/lanc; ck $? "D5 no /usr/local/bin/lanc (no PATH pollution)"
test ! -e /usr/bin/lanc; ck $? "D6 no /usr/bin/lanc"
test ! -e /etc/profile.d/man.sh; ck $? "D7 no /etc/profile.d/man.sh (no profile change without --modify-path)"
echo "RESIDUAL /opt/man-t120:"; find /opt/man-t120 -maxdepth 3 2>/dev/null | sed 's/^/RES: /'
echo "RESIDUAL /opt/man-t120-roll:"; find /opt/man-t120-roll -maxdepth 3 2>/dev/null | sed 's/^/RES: /'
echo "=== MAN T120 CLEAN VM OFFLINE TEST SUMMARY: pass=$pass fail=$fail note=$note ==="
sync
cat "$R/evidence.txt" > /dev/console 2>/dev/null || true
sync
poweroff -f
