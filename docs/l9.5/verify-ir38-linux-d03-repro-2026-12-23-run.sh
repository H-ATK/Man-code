#!/bin/bash
# IR-38 / D03 Linux clean VM repro: corrupt installed install-manifest.json -> version/doctor/--uninstall/upgrade/forced reinstall behavior.
set -u
R=/opt/c3retest; P=/opt/man-d03; E=$R/evidence-d03.txt; : >"$E"
log(){ echo "$*" | tee -a "$E"; }
state(){ if [ -e "$1/bin/lanc" ]; then echo -n "bin/lanc=YES "; else echo -n "bin/lanc=NO "; fi; if [ -e "$1/lib/man" ]; then echo -n "lib/man=YES "; else echo -n "lib/man=NO "; fi; if [ -e "$1/lib/man/install-manifest.json" ]; then echo -n "manifest=YES "; else echo -n "manifest=NO "; fi; }
left(){ ls -A "$1" 2>/dev/null | tr '\n' ',' ; }
echo "=== D03 LINUX REPRO START $(date -u +%FT%TZ) ==="
log "HASH c3tar=$(sha256sum $R/c3.tar.gz | cut -d' ' -f1) install_sh=$(sha256sum $R/install-new.sh | cut -d' ' -f1) c2tar=$(sha256sum $R/c2.tar.gz | cut -d' ' -f1)"
MAN=$P/lib/man/install-manifest.json
corrupt(){ printf '{ "schema": 1, "files": [ BROKEN' > "$MAN"; }
# A: fresh E4 install
rm -rf $P; HOME=/root sh $R/pkg-c3/install.sh --prefix $P >/tmp/A.log 2>&1; a=$?
log "A_INSTALL_RC=$a"; grep -E 'payload validation|post-install' /tmp/A.log | head -2 | tee -a "$E"; log "A_STATE $(state $P)"
"$P/bin/lanc" --version >/tmp/av.log 2>&1; log "A_VERSION_RC=$? OUT=$(tr '\n' ' ' </tmp/av.log | cut -c1-160)"
"$P/bin/lanc" doctor >/tmp/ad.log 2>&1; log "A_DOCTOR_RC=$? SUMMARY=$(grep -E 'errors|warnings' /tmp/ad.log | tail -1)"
# B: corrupt installed manifest
cp "$MAN" /tmp/manifest.orig; log "MANIFEST_ORIG_SHA=$(sha256sum /tmp/manifest.orig | cut -d' ' -f1) SIZE=$(stat -c %s /tmp/manifest.orig)"
corrupt; log "B_CORRUPT_SHA=$(sha256sum $MAN | cut -d' ' -f1) SIZE=$(stat -c %s $MAN)"
"$P/bin/lanc" --version >/tmp/bv.log 2>&1; log "B_VERSION_RC=$? OUT=$(tr '\n' ' ' </tmp/bv.log | cut -c1-180)"
"$P/bin/lanc" doctor >/tmp/bd.log 2>&1; log "B_DOCTOR_RC=$? SUMMARY=$(grep -E 'errors|warnings' /tmp/bd.log | tail -1) MANIFEST_WORDS=$(grep -ci 'manifest' /tmp/bd.log || true)"
grep -iE 'manifest|warn|error' /tmp/bd.log | head -3 | tee -a "$E"
# C: plain uninstall with E4 installer over corrupt manifest
HOME=/root sh $R/pkg-c3/install.sh --uninstall --prefix $P >/tmp/c.log 2>&1; c=$?
log "C_PLAIN_UNINSTALL_RC=$c"; grep -iE 'manifest|refus|corrupt|invalid|fail|cannot' /tmp/c.log | head -3 | tee -a "$E"; log "C_STATE $(state $P) LEFT=$(left $P)"
# D: valid C+2 old installer --force over corrupt manifest (upgrade/rollback behavior)
rm -rf $R/c2-old; cp -a $R/pkg-c2 $R/c2-old; cp $R/install-old.sh $R/c2-old/install.sh
HOME=/root sh $R/c2-old/install.sh --force --prefix $P >/tmp/d.log 2>&1; d=$?
log "D_C2_FORCE_RC=$d"; grep -iE 'manifest|payload|refus|corrupt|fail|post-install' /tmp/d.log | head -3 | tee -a "$E"; log "D_STATE $(state $P)"
if [ -e "$P/bin/lanc" ]; then "$P/bin/lanc" --version >/tmp/dv.log 2>&1; log "D_VERSION_RC=$? OUT=$(tr '\n' ' ' </tmp/dv.log | cut -c1-160)"; "$P/bin/lanc" doctor >/tmp/dd.log 2>&1; log "D_DOCTOR_RC=$? SUMMARY=$(grep -E 'errors|warnings' /tmp/dd.log | tail -1)"; fi
# E: valid E4 installer --force back to E4 over the C+2 result
HOME=/root sh $R/pkg-c3/install.sh --force --prefix $P >/tmp/e.log 2>&1; e=$?
log "E_E4_FORCE_RC=$e"; grep -iE 'manifest|payload|refus|corrupt|fail|post-install' /tmp/e.log | head -2 | tee -a "$E"; log "E_STATE $(state $P)"
if [ -e "$P/bin/lanc" ]; then "$P/bin/lanc" --version >/tmp/ev.log 2>&1; log "E_VERSION_RC=$? OUT=$(tr '\n' ' ' </tmp/ev.log | cut -c1-160)"; "$P/bin/lanc" doctor >/tmp/ed.log 2>&1; log "E_DOCTOR_RC=$? SUMMARY=$(grep -E 'errors|warnings' /tmp/ed.log | tail -1)"; fi
# F: uninstall after repair
HOME=/root sh $R/pkg-c3/install.sh --uninstall --prefix $P >/tmp/f.log 2>&1; f=$?
log "F_UNINSTALL_RC=$f"; grep -iE 'manifest|refus|corrupt|fail|removed' /tmp/f.log | head -2 | tee -a "$E"; log "F_STATE $(state $P) LEFT=$(left $P)"
# G: corrupt + forced reinstall E4 (repair path)
HOME=/root sh $R/pkg-c3/install.sh --prefix $P >/tmp/g.log 2>&1; g=$?; corrupt
HOME=/root sh $R/pkg-c3/install.sh --force --prefix $P >/tmp/h.log 2>&1; h=$?
log "G_INSTALL_RC=$g H_CORRUPT_FORCE_REINSTALL_RC=$h"; grep -iE 'manifest|payload|refus|corrupt|fail|renam|backup|post-install' /tmp/h.log | head -3 | tee -a "$E"; log "H_STATE $(state $P)"
if [ -e "$P/bin/lanc" ]; then "$P/bin/lanc" --version >/tmp/hv.log 2>&1; log "H_VERSION_RC=$? OUT=$(tr '\n' ' ' </tmp/hv.log | cut -c1-160)"; "$P/bin/lanc" doctor >/tmp/hd.log 2>&1; log "H_DOCTOR_RC=$? SUMMARY=$(grep -E 'errors|warnings' /tmp/hd.log | tail -1)"; fi
HOME=/root sh $R/pkg-c3/install.sh --uninstall --prefix $P >/tmp/i.log 2>&1; i=$?
log "I_UNINSTALL_RC=$i STATE $(state $P) LEFT=$(left $P)"
echo "D03LIN_DONE $(date -u +%FT%TZ)"; sync; sleep 2; poweroff -f