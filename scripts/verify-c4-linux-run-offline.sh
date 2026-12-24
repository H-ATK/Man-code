#!/bin/bash
# C+4 clean Ubuntu VM offline (phase-2, -nic none) install/uninstall/SBOM/package validation.
# Pinned head 7539ff37; C+4 internal candidate, NOT release-ready; VM/TCG, not physical/air-gap.
set -u
R=/opt/c4
exec >/dev/ttyS0 2>&1
pass=0; fail=0; note=0
ck() { rc=$1; msg=$2; if [ "$rc" -eq 0 ]; then pass=$((pass+1)); echo "PASS: $msg"; else fail=$((fail+1)); echo "FAIL($rc): $msg"; fi; }
note() { note=$((note+1)); echo "NOTE/ENV: $1"; }
echo "=== MAN C+4 CLEAN VM OFFLINE TEST START $(date -u +%FT%TZ) host=$(hostname) pinned=7539ff37 ==="
. /etc/os-release 2>/dev/null; echo "OS=$PRETTY_NAME kernel=$(uname -r)"
echo "NET ifaces: $(ls /sys/class/net | tr '\n' ' ')"; echo "ISOLATION: -nic none (only lo expected)"
ip -brief addr 2>/dev/null | sed 's/^/ADDR: /'; ip route 2>/dev/null | sed 's/^/ROUTE: /'
df -h / | head -3
echo "--- A. C+4 tar fresh install /opt/man-c4 ---"
mkdir -p /opt/pkg-c4 /opt/hello
tar -xzf "$R/c4-tar.tar.gz" -C /opt/pkg-c4
cp "$R/install.sh" /opt/pkg-c4/install.sh
echo "user-keep-c4" > /opt/pkg-c4/user-keep.txt
HOME=/root sh /opt/pkg-c4/install.sh --prefix /opt/man-c4 > "$R/a-install.log" 2>&1; ck $? "A1 C+4 tar install.sh --prefix /opt/man-c4 exit0"
/opt/man-c4/bin/lanc --version > "$R/a-ver.txt" 2>&1; ck $? "A2 C+4 tar lanc --version"; cat "$R/a-ver.txt"
grep -q '7539ff37' "$R/a-ver.txt"; ck $? "A3 tar lanc version commit pinned 7539ff37"
grep -q 'LLVM 23.1.7' "$R/a-ver.txt"; ck $? "A4 tar lanc LLVM 23.1.7"
/opt/man-c4/bin/lanc doctor > "$R/a-doc.txt" 2>&1; ck $? "A5 C+4 tar lanc doctor exit0"
grep -q '0 errors, 0 warnings' "$R/a-doc.txt"; ck $? "A6 tar doctor 0 errors 0 warnings"
grep -q '7539ff37' /opt/man-c4/lib/man/install-manifest.json; ck $? "A7 installed manifest commit pinned"
test -f /opt/man-c4/lib/man/sbom.spdx.json; ck $? "A8 installed sbom.spdx.json (C+4 tar)"
grep -q 'LicenseRef-MITNC-1.0' /opt/man-c4/lib/man/sbom.spdx.json; ck $? "A9 installed sbom license MITNC"
grep -q 'SPDX-2.3' /opt/man-c4/lib/man/sbom.spdx.json; ck $? "A10 installed sbom SPDX-2.3"
grep -q 'NO CLAUDE' /opt/man-c4/lib/man/LICENSE; ck $? "A11 installed LICENSE MITNC (NO CLAUDE)"
echo "user-keep-c4" > /opt/man-c4/user-keep.txt
HOME=/root sh /opt/pkg-c4/install.sh --prefix /opt/man-c4 --uninstall > "$R/a-uninstall.log" 2>&1; ck $? "A12 C+4 tar uninstall exit0"
test ! -e /opt/man-c4/bin/lanc; ck $? "A13 uninstall: bin/lanc removed"
test ! -e /opt/man-c4/lib/man; ck $? "A14 uninstall: lib/man removed"
test -f /opt/man-c4/user-keep.txt; ck $? "A15 uninstall: user file kept"
HOME=/root sh /opt/pkg-c4/install.sh --prefix /opt/man-c4 --uninstall > "$R/a-uninstall2.log" 2>&1; ck $? "A16 second uninstall idempotent exit0"
echo "--- C. C+4 deb fresh install / remove (Ubuntu native dpkg) ---"
dpkg -i "$R/c4-deb.deb" > "$R/c-deb-install.log" 2>&1; ck $? "C1 dpkg -i C+4 deb exit0"
/usr/bin/lanc --version > "$R/c-ver.txt" 2>&1; ck $? "C2 deb lanc --version"; cat "$R/c-ver.txt"
grep -q '7539ff37' "$R/c-ver.txt"; ck $? "C3 deb version commit pinned 7539ff37"
grep -q 'LLVM 23.1.7' "$R/c-ver.txt"; ck $? "C4 deb version LLVM 23.1.7"
/usr/bin/lanc doctor > "$R/c-doc.txt" 2>&1; ck $? "C5 deb doctor exit0"
grep -q '0 errors, 0 warnings' "$R/c-doc.txt"; ck $? "C6 deb doctor 0/0"
test -f /usr/lib/man-lang/sbom.spdx.json; ck $? "C7 deb sbom @ /usr/lib/man-lang"
test -f /usr/share/man-lang/sbom.spdx.json; ck $? "C8 deb sbom @ /usr/share/man-lang"
cmp -s /usr/lib/man-lang/sbom.spdx.json /usr/share/man-lang/sbom.spdx.json; ck $? "C9 deb sbom two copies identical"
grep -q 'LicenseRef-MITNC-1.0' /usr/share/man-lang/sbom.spdx.json; ck $? "C10 deb sbom license MITNC"
echo "user-keep-deb" > /usr/share/man-lang/user-keep.txt
dpkg -r man-lang > "$R/c-deb-rm.log" 2>&1; ck $? "C11 dpkg -r man-lang exit0"
test ! -e /usr/bin/lanc; ck $? "C12 deb remove: /usr/bin/lanc absent"
test ! -e /usr/lib/man-lang; ck $? "C13 deb remove: /usr/lib/man-lang absent"
test -f /usr/share/man-lang/user-keep.txt; ck $? "C14 deb remove: user file kept"
echo "--- D. package/SBOM/source static checks ---"
ls -l "$R/c4-tar.tar.gz" "$R/c4-deb.deb" "$R/install.sh" | sed 's/^/ASSET: /'
sha256sum "$R/c4-tar.tar.gz" "$R/c4-deb.deb" "$R/install.sh" | sed 's/^/SHA: /'
HOME=/root sh /opt/pkg-c4/install.sh --help > "$R/d-help.txt" 2>&1; ck $? "D1 install.sh --help exit0"
test -f /opt/pkg-c4/install.sh; ck $? "D2 install.sh present in extracted tar"
grep -q 'payload validation' "$R/a-install.log"; ck $? "D3 install log payload validation"
grep -q '7539ff37' /opt/pkg-c4/lib/man/install-manifest.json; ck $? "D4 tar payload manifest commit pinned"
test -f /opt/pkg-c4/lib/man/sbom.spdx.json; ck $? "D5 tar payload sbom present"
echo "--- E. hello/check (new/--check) ---"
mkdir -p /opt/hello; cd /opt/hello
HOME=/root /opt/pkg-c4/bin/lanc new hello > "$R/e-new.txt" 2>&1; ck $? "E1 lanc new hello exit0"
test -f /opt/hello/hello/src/main.man -o -f /opt/hello/hello/main.man; ck $? "E2 hello project created"
HOME=/root /opt/pkg-c4/bin/lanc --version > /dev/null 2>&1; ck $? "E3 lanc --version"
note "E03 环境：clean Ubuntu 缺 crtbeginS.o/-lgcc，lanc build 基线可能失败（环境，非 C+4）；本 VM 不据此判产品失败"
echo "=== MAN C+4 CLEAN VM OFFLINE TEST SUMMARY: pass=$pass fail=$fail note=$note ==="
sync
poweroff -f
