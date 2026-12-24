#!/bin/bash
# C+4 clean Ubuntu VM phase-1 online staging (host HTTP 10.0.2.2:8033 -> guest /opt/c4).
R=/opt/c4
mkdir -p "$R"; cd "$R"
echo "=== C4 stage start $(date -u +%FT%TZ) ===" > /dev/console
for i in $(seq 1 40); do if ip route 2>/dev/null | grep -q default; then echo "NET_UP ${i}x2s" > /dev/console; break; fi; sleep 2; done; sleep 2
python3 - <<'PY'
import urllib.request, hashlib, time
for f in ['c4-tar.tar.gz','c4-deb.deb','install.sh','run-offline.sh']:
    ok=False
    for attempt in range(1,5):
        try:
            urllib.request.urlretrieve('http://10.0.2.2:8033/'+f, '/opt/c4/'+f)
            h=hashlib.sha256(open('/opt/c4/'+f,'rb').read()).hexdigest()
            print('DL_OK', f, h, flush=True); ok=True; break
        except Exception as e:
            print('DL_FAIL', f, repr(e), flush=True); time.sleep(2)
    if not ok: print('DL_FATAL', f, flush=True)
PY
mkdir -p "$R/pkg"; tar -xzf "$R/c4-tar.tar.gz" -C "$R/pkg" && echo EXTRACT_OK > /dev/console
cp "$R/install.sh" "$R/pkg/install.sh"; chmod +x "$R/run-offline.sh"
touch "$R/staged"
echo "C4VM_PHASE1_STAGE_DONE $(date -u +%FT%TZ)" > /dev/console
sync; sleep 2; poweroff -f
