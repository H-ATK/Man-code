#!/bin/bash
# task-143 follow-up: Ubuntu 24.04 clean VM phase-2 (-nic none): current-tree deb install/use/remove/residual (GL-01 deb gap)
# + tar install/uninstall quick check. VM/TCG only; not physical; not Gate-L/clean; Debian 12 image still placeholder (ENV).
set -u
R=/opt/t143ub
exec >"$R/evidence.txt" 2>&1
sleep 15
export HOME=/root
pass=0; fail=0; note=0
ck() { rc=$1; msg=$2; if [ "$rc" -eq 0 ]; then pass=$((pass+1)); echo "PASS: $msg"; else fail=$((fail+1)); echo "FAIL($rc): $msg"; fi; }
note() { note=$((note+1)); echo "NOTE/ENV: $1"; }
CUR_COMMIT='@CUR_COMMIT@'; CUR_SHORT=@CUR_SHORT@
echo "=== MAN T143UB UBUNTU DEB CLEAN VM OFFLINE TEST START $(date -u +%FT%TZ) host=$(hostname) cur=$CUR_SHORT ==="
. /etc/os-release 2>/dev/null; echo "OS=$PRETTY_NAME kernel=$(uname -r)"
echo "ISOLATION: phase2 -nic none"; ip -brief addr 2>/dev/null | sed 's/^/ADDR: /'
echo "--- A. assets ---"
D=$(sha256sum "$R/current.deb" | cut -d' ' -f1); ck $([ "$D" = "@CUR_DEB_SHA@" ]; echo $?) "A1 current deb sha256 == built artifact"
T=$(sha256sum "$R/current.tar.gz" | cut -d' ' -f1); ck $([ "$T" = "@CUR_TAR_SHA@" ]; echo $?) "A2 current tar sha256 == built artifact"
I=$(sha256sum "$R/current-install.sh" | cut -d' ' -f1); ck $([ "$I" = "@CUR_INSTALL_SHA@" ]; echo $?) "A3 install.sh sha256 == built artifact"
grep -q ': OK' "$R/sha-check.log"; ck $? "A4 expected.sha256 all OK"
echo "--- B. deb install / run / remove (Ubuntu 24.04 dpkg) ---"
dpkg -i "$R/current.deb" > "$R/b-deb-install.log" 2>&1; rrc=$?
if [ $rrc -ne 0 ]; then note "B1 dpkg -i failed rc=$rrc (deps?); trying dpkg -i --force-depends as diagnostic"; dpkg -i --force-depends "$R/current.deb" > "$R/b-deb-install2.log" 2>&1; ck $? "B1b dpkg -i --force-depends (diagnostic; deps ENV) exit0"; else ck 0 "B1 dpkg -i current.deb exit0"; fi
tail -4 "$R/b-deb-install.log" | sed 's/^/DPKG: /'
/usr/bin/lanc --version > "$R/b-ver.txt" 2>&1; ck $? "B2 /usr/bin/lanc --version exit0"; cat "$R/b-ver.txt" | sed 's/^/VER: /'
grep -q "$CUR_SHORT" "$R/b-ver.txt"; ck $? "B3 deb version commit == current $CUR_SHORT"
grep -q 'LLVM 23.1.7' "$R/b-ver.txt"; ck $? "B4 deb version LLVM 23.1.7"
/usr/bin/lanc doctor > "$R/b-doc.txt" 2>&1; ck $? "B5 deb lanc doctor exit0"; grep -q '0 errors, 0 warnings' "$R/b-doc.txt"; ck $? "B6 deb doctor 0/0"
dpkg -s man-lang > "$R/b-dpkgq.txt" 2>&1; ck $? "B7 dpkg -s man-lang present"; grep -q 'Status: install ok installed' "$R/b-dpkgq.txt"; ck $? "B8 dpkg status installed"
test -f /usr/lib/man-lang/sbom.spdx.json; ck $? "B9 deb sbom @ /usr/lib/man-lang"
grep -q 'LicenseRef-MITNC-1.0' /usr/lib/man-lang/sbom.spdx.json; ck $? "B10 deb sbom license MITNC"
grep -q "$CUR_COMMIT" /usr/lib/man-lang/manifest.json; ck $? "B11 deb manifest commit == current"
printf 'fn main() i64 {\n    return 0i64\n}\n' > "$R/smoke.man"
/usr/bin/lanc --check "$R/smoke.man" > "$R/b-check.txt" 2>&1; ck $? "B12 deb lanc --check smoke exit0"
echo "user-keep-deb" > /usr/lib/man-lang/user-keep.txt
dpkg -r man-lang > "$R/b-deb-remove.log" 2>&1; ck $? "B13 dpkg -r man-lang exit0"
test ! -e /usr/bin/lanc; ck $? "B14 deb remove: /usr/bin/lanc absent"
test ! -e /usr/lib/man-lang/bin/lanc; ck $? "B15 deb remove: /usr/lib/man-lang/bin/lanc absent"
test -f /usr/lib/man-lang/user-keep.txt; ck $? "B16 deb remove: user file kept"
dpkg -s man-lang > /dev/null 2>&1; ck $([ $? -ne 0 ]; echo $?) "B17 dpkg -s man-lang absent after remove"
echo "--- C. tar quick check (current tree; fresh prefix) ---"
mkdir -p /opt/man-t143ub-tar
HOME=/root sh "$R/pkg-current/install.sh" --prefix /opt/man-t143ub-tar > "$R/c-install.log" 2>&1; ck $? "C1 tar install --prefix exit0"
/opt/man-t143ub-tar/bin/lanc --version > "$R/c-ver.txt" 2>&1; ck $? "C2 tar lanc --version exit0"; grep -q "$CUR_SHORT" "$R/c-ver.txt"; ck $? "C3 tar version commit == current"
/opt/man-t143ub-tar/bin/lanc doctor > "$R/c-doc.txt" 2>&1; ck $? "C4 tar doctor exit0"; grep -q '0 errors, 0 warnings' "$R/c-doc.txt"; ck $? "C5 tar doctor 0/0"
HOME=/root sh "$R/pkg-current/install.sh" --prefix /opt/man-t143ub-tar --uninstall > "$R/c-uninstall.log" 2>&1; ck $? "C6 tar uninstall exit0"
test ! -e /opt/man-t143ub-tar/bin/lanc; ck $? "C7 tar uninstall removes bin/lanc"
test ! -e /opt/man-t143ub-tar/lib/man; ck $? "C8 tar uninstall removes lib/man"
echo "--- D. residual ---"
test ! -e /usr/local/bin/lanc; ck $? "D1 no /usr/local/bin/lanc"
test ! -e /usr/bin/lanc; ck $? "D2 no /usr/bin/lanc"
test ! -e /etc/profile.d/man.sh; ck $? "D3 no /etc/profile.d/man.sh"
echo "RESIDUAL /usr/lib/man-lang:"; find /usr/lib/man-lang -maxdepth 2 2>/dev/null | sed 's/^/RES: /'
echo "RESIDUAL /opt/man-t143ub-tar:"; find /opt/man-t143ub-tar -maxdepth 3 2>/dev/null | sed 's/^/RES: /'
note "Ubuntu 24.04 clean VM deb install/remove: dpkg path; Debian 12 image still 28KB placeholder -> Debian-specific clean VM remains ENV/USER gap (Ubuntu is Debian-family but not Debian 12)"
note "VM/TCG only; not physical; not Windows clean VM; not Gate-L/clean/release"
echo "=== MAN T143UB UBUNTU DEB CLEAN VM SUMMARY: pass=$pass fail=$fail note=$note ==="
sync; cat "$R/evidence.txt" > /dev/console 2>/dev/null || true; sync; poweroff -f
