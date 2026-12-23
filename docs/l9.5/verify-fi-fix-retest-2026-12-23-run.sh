#!/bin/bash
# FI-FIND-01/02 retest (verify clean VM; C+2 archive assets + repair-485 install.sh; offline; root)
set -u
R=/opt/retest; P=/opt/man-r; E=$R/evidence.txt; : >"$E"
log(){ echo "$*" | tee -a "$E"; }
ver(){ "$1/bin/lanc" --version 2>&1 | head -2 | tr '\n' ' '; }
doc0(){ "$1/bin/lanc" doctor 2>&1 | grep -E 'errors|warnings' | tail -1; }
state(){ if [ -e "$1/bin/lanc" ]; then echo -n "bin/lanc=YES "; else echo -n "bin/lanc=NO "; fi; if [ -e "$1/lib/man" ]; then echo -n "lib/man=YES "; else echo -n "lib/man=NO "; fi; if [ -f "$1/lib/man/install-manifest.json" ]; then echo -n "manifest=YES"; else echo -n "manifest=NO"; fi; }
left(){ ls -A "$1" 2>/dev/null | tr '\n' ',' ; }
echo "=== MAN FI-FIX RETEST START $(date -u +%FT%TZ) ==="
log "ENV kernel=$(uname -r) os=$(lsb_release -ds 2>/dev/null)"
log "HASH new=$(sha256sum $R/install-new.sh | cut -d' ' -f1) old=$(sha256sum $R/install-old.sh | cut -d' ' -f1) c2tar=$(sha256sum $R/c2.tar.gz | cut -d' ' -f1) c1tar=$(sha256sum $R/c1.tar.gz | cut -d' ' -f1)"
for d in pkg-c2 pkg-c1; do cp "$R/install-new.sh" "$R/$d/install.sh"; done
rm -rf $R/c1-dmg $R/c2-dmg $R/c2-dmg2 $R/c2-old
cp -a $R/pkg-c1 $R/c1-dmg; : > $R/c1-dmg/bin/lanc
cp -a $R/pkg-c2 $R/c2-dmg; : > $R/c2-dmg/bin/lanc
cp -a $R/pkg-c2 $R/c2-dmg2; printf 'x' >> $R/c2-dmg2/README.md
cp -a $R/pkg-c2 $R/c2-old; cp $R/install-old.sh $R/c2-old/install.sh

echo "CASE A valid C+2 fresh (new installer)"
HOME=/root sh $R/pkg-c2/install.sh --prefix $P >/tmp/A.log 2>&1; a=$?
log "A_INSTALL_RC=$a"; grep -E 'payload validation|post-install' /tmp/A.log | head -3 | tee -a "$E"
log "A_STATE $(state $P)"; log "A_VERSION $(ver $P)"; log "A_DOCTOR $(doc0 $P)"

echo "CASE B FI-FIND-01: damaged incoming/old package rejected; existing install intact"
HOME=/root sh $R/c1-dmg/install.sh --force --prefix $P >/tmp/B1.log 2>&1; b=$?
log "B1_DAMAGED_C1_FORCE_RC=$b"; grep -E 'payload validation failed|refusing to install' /tmp/B1.log | head -2 | tee -a "$E"
log "B1_AFTER_VERSION $(ver $P)"; log "B1_AFTER_DOCTOR $(doc0 $P)"; log "B1_STATE $(state $P)"
HOME=/root sh $R/pkg-c1/install.sh --force --prefix $P >/tmp/B2.log 2>&1; b=$?
log "B2_VALID_C1_FORCE_RC=$b"; log "B2_VERSION $(ver $P)"; log "B2_DOCTOR $(doc0 $P)"
HOME=/root sh $R/c1-dmg/install.sh --force --prefix $P >/tmp/B3.log 2>&1; b=$?
log "B3_DAMAGED_C1_OVER_C1_RC=$b"; log "B3_VERSION $(ver $P)"; log "B3_DOCTOR $(doc0 $P)"
HOME=/root sh $R/c2-dmg/install.sh --force --prefix $P >/tmp/B4.log 2>&1; b=$?
log "B4_DAMAGED_C2_OVER_C1_RC=$b"; log "B4_VERSION $(ver $P)"; log "B4_DOCTOR $(doc0 $P)"
echo "user-data-keep" > $P/user-keep.txt; echo "user-data-keep2" > /root/user-keep2.txt
HOME=/root sh $R/pkg-c2/install.sh --force --prefix $P >/tmp/B5.log 2>&1; b=$?
log "B5_VALID_C2_FORCE_RC=$b"; log "B5_VERSION $(ver $P)"; log "B5_DOCTOR $(doc0 $P)"
log "B5_USER_DATA=$(cat $P/user-keep.txt 2>/dev/null) / $(cat /root/user-keep2.txt 2>/dev/null)"
HOME=/root sh $R/pkg-c2/install.sh --uninstall --prefix $P >/tmp/B6.log 2>&1; b=$?
log "B6_UNINSTALL_RC=$b"; log "B6_STATE $(state $P)"; log "B6_PREFIX_LEFT=$(left $P)"
log "B6_USER_KEEP=$(cat $P/user-keep.txt 2>/dev/null)"; log "B6_ROOT_KEEP=$(cat /root/user-keep2.txt 2>/dev/null)"

echo "CASE C FI-FIND-01: damaged fresh packages rejected with no partial install"
HOME=/root sh $R/c2-dmg/install.sh --prefix /opt/man-dmg >/tmp/C1.log 2>&1; c=$?
log "C1_DAMAGED_C2_FRESH_RC=$c"; grep -E 'payload validation failed' /tmp/C1.log | head -1 | tee -a "$E"
log "C1_STATE $(state /opt/man-dmg)"; log "C1_PREFIX_LEFT=$(left /opt/man-dmg)"
HOME=/root sh $R/c2-dmg2/install.sh --prefix /opt/man-dmg2 >/tmp/C2.log 2>&1; c=$?
log "C2_DAMAGED_README_FRESH_RC=$c"; grep -E 'payload validation failed' /tmp/C2.log | head -1 | tee -a "$E"
log "C2_STATE $(state /opt/man-dmg2)"; log "C2_PREFIX_LEFT=$(left /opt/man-dmg2)"
HOME=/root sh $R/pkg-c2/install.sh --prefix /opt/man-ok >/tmp/C3.log 2>&1; c=$?
log "C3_VALID_FRESH_RC=$c"; log "C3_STATE $(state /opt/man-ok)"; log "C3_VERSION $(ver /opt/man-ok)"; log "C3_DOCTOR $(doc0 /opt/man-ok)"
HOME=/root sh $R/pkg-c2/install.sh --uninstall --prefix /opt/man-ok >/tmp/C3u.log 2>&1; c=$?
log "C3_UNINSTALL_RC=$c"; log "C3_AFTER_STATE $(state /opt/man-ok)"; log "C3_PREFIX_LEFT=$(left /opt/man-ok)"

echo "CASE D FI-FIND-02: real ENOSPC on 220MB loop + half-install cleanup"
mkdir -p /opt/small; dd if=/dev/zero of=$R/small.img bs=1M count=220 status=none; mkfs.ext4 -q -F $R/small.img; mount -o loop $R/small.img /opt/small; log "D_DF=$(df -h /opt/small | tail -1)"
HOME=/root sh $R/pkg-c2/install.sh --prefix /opt/small/man >/tmp/D1.log 2>&1; d=$?
log "D1_NEW_ENOSPC_RC=$d"; grep -E 'No space|ENOSPC|cleanup|partial|failed|error' /tmp/D1.log | tail -4 | tee -a "$E"
log "D1_STATE $(state /opt/small/man)"; log "D1_LEFT=$(left /opt/small/man) | small=$(left /opt/small)"
HOME=/root sh $R/c2-old/install.sh --prefix /opt/small/man-old >/tmp/D2.log 2>&1; d=$?
log "D2_OLD_ENOSPC_RC=$d"; log "D2_HALF_STATE $(state /opt/small/man-old)"; log "D2_LEFT=$(left /opt/small/man-old)"
echo "keep-me" > /opt/small/user-keep.txt
HOME=/root sh $R/pkg-c2/install.sh --uninstall --prefix /opt/small/man-old >/tmp/D3.log 2>&1; d=$?
log "D3_PLAIN_UNINSTALL_HALF_RC=$d"; grep -E 'Refusing|partial|--uninstall --force|--clean-partial' /tmp/D3.log | head -2 | tee -a "$E"; log "D3_STATE $(state /opt/small/man-old)"
HOME=/root sh $R/pkg-c2/install.sh --uninstall --force --prefix /opt/small/man-old >/tmp/D4.log 2>&1; d=$?
log "D4_FORCE_UNINSTALL_RC=$d"; grep -E 'forced cleanup|removing|cleaned' /tmp/D4.log | head -2 | tee -a "$E"
log "D4_STATE $(state /opt/small/man-old)"; log "D4_LEFT=$(left /opt/small/man-old)"; log "D4_USER_KEEP=$(cat /opt/small/user-keep.txt 2>/dev/null)"
HOME=/root sh $R/c2-old/install.sh --prefix /opt/small/man-old2 >/tmp/D5a.log 2>&1; d=$?
log "D5_OLD_HALF_RC=$d"; log "D5_HALF_STATE $(state /opt/small/man-old2)"
HOME=/root sh $R/pkg-c2/install.sh --clean-partial --prefix /opt/small/man-old2 >/tmp/D5.log 2>&1; d=$?
log "D5_CLEAN_PARTIAL_RC=$d"; log "D5_STATE $(state /opt/small/man-old2)"; log "D5_LEFT=$(left /opt/small/man-old2)"
umount /opt/small; rm -f $R/small.img; log "D_LOOP_CLEANED"

echo "CASE E regression: corrupt manifest / non-root / modify-path / zero residue"
HOME=/root sh $R/pkg-c2/install.sh --prefix /opt/man-corr >/tmp/E1a.log 2>&1; e=$?
echo garbage > /opt/man-corr/lib/man/install-manifest.json
HOME=/root sh $R/pkg-c2/install.sh --uninstall --prefix /opt/man-corr >/tmp/E1.log 2>&1; e=$?
log "E1_CORRUPT_UNINSTALL_RC=$e"; grep -E 'corrupt|Refusing|manually' /tmp/E1.log | head -2 | tee -a "$E"; log "E1_STATE $(state /opt/man-corr)"; rm -rf /opt/man-corr
su -s /bin/sh nobody -c "HOME=/tmp sh $R/pkg-c2/install.sh --prefix /opt/man-nr" >/tmp/E2.log 2>&1; e=$?
log "E2_NONROOT_INSTALL_RC=$e"; grep -E 'root|permission|denied|error' /tmp/E2.log | head -2 | tee -a "$E"; log "E2_STATE $(state /opt/man-nr)"
HOME=/root sh $R/pkg-c2/install.sh --modify-path --prefix /opt/man-mp >/tmp/E3.log 2>&1; e=$?
log "E3_MODIFY_PATH_INSTALL_RC=$e"; log "E3_MARKER_AFTER_INSTALL=$(grep -c '>>> man-lang >>>' /root/.bashrc 2>/dev/null)"; log "E3_VERSION $(ver /opt/man-mp)"
HOME=/root sh $R/pkg-c2/install.sh --uninstall --prefix /opt/man-mp >/tmp/E3u.log 2>&1; e=$?
log "E3_UNINSTALL_RC=$e"; log "E3_MARKER_AFTER_UNINSTALL=$(grep -c '>>> man-lang >>>' /root/.bashrc 2>/dev/null)"; log "E3_STATE $(state /opt/man-mp)"; log "E3_PREFIX_LEFT=$(left /opt/man-mp)"
echo "RETEST_DONE $(date -u +%FT%TZ)"
sync; poweroff -f
