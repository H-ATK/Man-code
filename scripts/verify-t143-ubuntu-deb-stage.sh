#!/bin/bash
# task-143 follow-up (GL-01 deb gap): Ubuntu 24.04 clean VM (QEMU TCG; fresh overlay; host HTTP staging -> phase2 -nic none)
# Tests: current-tree deb install/use/remove/residual + tar install/uninstall quick check.
set -u
R=/opt/t143ub
mkdir -p "$R"; cd "$R"
echo "=== T143UB stage start $(date -u +%FT%TZ) ===" > /dev/console
for i in $(seq 1 40); do if ip route 2>/dev/null | grep -q default; then echo "NET_UP ${i}x2s" > /dev/console; break; fi; sleep 2; done; sleep 2
python3 - <<'PY'
import urllib.request, time
for f in ['current.deb','current.tar.gz','current-install.sh','expected.sha256']:
    ok=False
    for attempt in range(1,6):
        try:
            urllib.request.urlretrieve('http://10.0.2.2:8036/'+f, '/opt/t143ub/'+f)
            print('DL_OK', f, flush=True); ok=True; break
        except Exception as e:
            print('DL_FAIL', f, repr(e), flush=True); time.sleep(2)
    if not ok: print('DL_FATAL', f, flush=True)
PY
cd "$R"
sha256sum -c expected.sha256 > "$R/sha-check.log" 2>&1; echo "SHA_CHECK_RC=$?" > /dev/console; cat "$R/sha-check.log" > /dev/console
mkdir -p "$R/pkg-current"; tar -xzf "$R/current.tar.gz" -C "$R/pkg-current" && echo EXTRACT_OK > /dev/console
cp "$R/current-install.sh" "$R/pkg-current/install.sh"; chmod +x "$R/pkg-current/install.sh"
touch "$R/staged"
echo "T143UBVM_PHASE1_STAGE_DONE $(date -u +%FT%TZ)" > /dev/console
sync; sleep 2; poweroff -f
