#!/bin/bash
# task-154: STRICT air-gap clean VM (Fedora 43; QEMU TCG; fresh overlay; NO NIC in phase1 or phase2).
# Assets: local vvfat disks (split <516MB each; /dev/vdb1 + /dev/vdc1); cloud-init seed via cidata ISO (cdrom).
# No host HTTP, no user-net, no external network. Phase-2 offline is also -nic none.
set -u
R=/opt/t143
mkdir -p "$R"; cd "$R"
echo "=== T143 AG stage start $(date -u +%FT%TZ) ===" > /dev/console
SRC=none
for dev in /dev/vdb /dev/vdc /dev/vdd /dev/vde; do
  [ -b "$dev" ] || continue
  for cand in "$dev" "${dev}1"; do
    [ -b "$cand" ] || continue
    mkdir -p /mnt/ag
    if mount -t vfat -o ro "$cand" /mnt/ag 2>/dev/null; then
      if [ -f /mnt/ag/current.tar.gz ] || [ -f /mnt/ag/current.deb ]; then
        SRC=local-disk
        echo "ASSET_DEV=$cand" > /dev/console
        for f in current.tar.gz current-install.sh current.deb current.rpm old-c4.tar.gz run-offline.sh expected.sha256; do
          [ -f "/mnt/ag/$f" ] && cp "/mnt/ag/$f" "$R/$f" 2>/dev/null
        done
      fi
      umount /mnt/ag 2>/dev/null
    fi
  done
done
echo "ASSETS_SOURCE=$SRC" > /dev/console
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
