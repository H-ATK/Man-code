#!/bin/bash
# task-120 clean Ubuntu VM phase-1 online staging (host HTTP 10.0.2.2:8035 -> guest /opt/t120).
# VM/TCG only; not physical/air-gap. Assets: current-tree tar + install.sh; C4 old tar (rollback baseline).
set -u
R=/opt/t120
mkdir -p "$R"; cd "$R"
echo "=== T120 stage start $(date -u +%FT%TZ) ===" > /dev/console
for i in $(seq 1 40); do if ip route 2>/dev/null | grep -q default; then echo "NET_UP ${i}x2s" > /dev/console; break; fi; sleep 2; done; sleep 2
python3 - <<'PY'
import urllib.request, hashlib, time
files=['current.tar.gz','current-install.sh','old-c4.tar.gz','run-offline.sh','expected.sha256']
for f in files:
    ok=False
    for attempt in range(1,6):
        try:
            urllib.request.urlretrieve('http://10.0.2.2:8035/'+f, '/opt/t120/'+f)
            h=hashlib.sha256(open('/opt/t120/'+f,'rb').read()).hexdigest()
            print('DL_OK', f, h, flush=True); ok=True; break
        except Exception as e:
            print('DL_FAIL', f, repr(e), flush=True); time.sleep(2)
    if not ok: print('DL_FATAL', f, flush=True)
PY
sha256sum -c expected.sha256 > "$R/sha-check.log" 2>&1; echo "SHA_CHECK_RC=$?" > /dev/console; cat "$R/sha-check.log" > /dev/console
mkdir -p "$R/pkg-current" "$R/pkg-old"
tar -xzf "$R/current.tar.gz" -C "$R/pkg-current" && echo EXTRACT_CURRENT_OK > /dev/console
tar -xzf "$R/old-c4.tar.gz" -C "$R/pkg-old" && echo EXTRACT_OLD_OK > /dev/console
cp "$R/current-install.sh" "$R/pkg-current/install.sh"; cp "$R/current-install.sh" "$R/pkg-old/install.sh"
chmod +x "$R/pkg-current/install.sh" "$R/pkg-old/install.sh" "$R/run-offline.sh"
touch "$R/staged"
echo "T120VM_PHASE1_STAGE_DONE $(date -u +%FT%TZ)" > /dev/console
sync; sleep 2; poweroff -f
