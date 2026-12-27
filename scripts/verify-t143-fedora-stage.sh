#!/bin/bash
# task-143: second-distro clean VM (Fedora 43 cloud image; QEMU TCG; fresh overlay).
# Phase-1 staging: prefer LOCAL-DISK assets (vvfat /dev/vdb, no asset HTTP); fallback host HTTP (10.0.2.2:8035).
# Network is used only for cloud-init NoCloud seed (user-net); no external internet exercised. Phase-2 is -nic none.
set -u
R=/opt/t143
mkdir -p "$R"; cd "$R"
echo "=== T143 stage start $(date -u +%FT%TZ) ===" > /dev/console
SRC=none
mkdir -p /mnt/assets 2>/dev/null
if mount -t vfat -o ro /dev/vdb /mnt/assets 2>/dev/null; then
  if [ -f /mnt/assets/current.tar.gz ]; then SRC=local-disk; fi
fi
echo "ASSETS_SOURCE=$SRC" > /dev/console
FILES="current.tar.gz current-install.sh current.deb current.rpm old-c4.tar.gz run-offline.sh expected.sha256"
if [ "$SRC" = "local-disk" ]; then
  for f in $FILES; do cp "/mnt/assets/$f" "$R/$f" 2>/dev/null || echo "COPY_FAIL $f" > /dev/console; done
else
  for i in $(seq 1 40); do if ip route 2>/dev/null | grep -q default; then echo "NET_UP ${i}x2s" > /dev/console; break; fi; sleep 2; done; sleep 2
  python3 - <<'PY'
import urllib.request, time
for f in ['current.tar.gz','current-install.sh','current.deb','current.rpm','old-c4.tar.gz','run-offline.sh','expected.sha256']:
    ok=False
    for attempt in range(1,6):
        try:
            urllib.request.urlretrieve('http://10.0.2.2:8035/'+f, '/opt/t143/'+f)
            print('DL_OK', f, flush=True); ok=True; break
        except Exception as e:
            print('DL_FAIL', f, repr(e), flush=True); time.sleep(2)
    if not ok: print('DL_FATAL', f, flush=True)
PY
  echo "ASSETS_SOURCE=http" > /dev/console
fi
cd "$R"
sha256sum -c expected.sha256 > "$R/sha-check.log" 2>&1; echo "SHA_CHECK_RC=$?" > /dev/console; cat "$R/sha-check.log" > /dev/console
mkdir -p "$R/pkg-current" "$R/pkg-old"
tar -xzf "$R/current.tar.gz" -C "$R/pkg-current" && echo EXTRACT_CURRENT_OK > /dev/console
tar -xzf "$R/old-c4.tar.gz" -C "$R/pkg-old" && echo EXTRACT_OLD_OK > /dev/console
cp "$R/current-install.sh" "$R/pkg-current/install.sh"; cp "$R/current-install.sh" "$R/pkg-old/install.sh"
chmod +x "$R/pkg-current/install.sh" "$R/pkg-old/install.sh" "$R/run-offline.sh"
touch "$R/staged"
echo "T143VM_PHASE1_STAGE_DONE $(date -u +%FT%TZ)" > /dev/console
sync; sleep 2; poweroff -f
