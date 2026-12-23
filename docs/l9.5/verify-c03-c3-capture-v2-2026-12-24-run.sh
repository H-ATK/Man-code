#!/bin/bash
# C03 v2: C+3 clean VM; pcap + IPv4 AND IPv6 egress LOG+DROP (correct rule order) + positive controls + 300s quiet
set -u
R=/opt/c03v2; P=/opt/man-c3; E=$R/evidence.txt; : >"$E"
log(){ echo "$*" | tee -a "$E"; }
echo "=== C03v2 START $(date -u +%FT%TZ) ==="
C3T=$(sha256sum $R/c3.tar.gz | cut -d' ' -f1); INS=$(sha256sum $R/install-new.sh | cut -d' ' -f1)
log "HASH c3tar=$C3T install_sh=$INS"
sleep 60
ss -tunap > /tmp/ss-before.txt 2>&1 || true; log "SS_BEFORE lines=$(wc -l </tmp/ss-before.txt)"
ip -6 addr show scope global 2>/dev/null | grep -E 'inet6' | tee -a "$E"
ip -6 route 2>/dev/null | tee -a "$E"
echo "--- arm IPv4+IPv6 LOG then DROP (LOG BEFORE DROP) ---"
EG=unknown; EG6=unknown
if command -v iptables >/dev/null 2>&1; then
  iptables -A OUTPUT ! -o lo -m limit --limit 60/min -j LOG --log-prefix 'EGRESS4: ' 2>/tmp/i4.err
  iptables -A OUTPUT ! -o lo -j DROP 2>>/tmp/i4.err
  iptables -S OUTPUT 2>/dev/null | grep -q 'DROP' && EG=iptables_v4_LOG_DROP
fi
if command -v ip6tables >/dev/null 2>&1; then
  ip6tables -A OUTPUT ! -o lo -m limit --limit 60/min -j LOG --log-prefix 'EGRESS6: ' 2>/tmp/i6.err
  ip6tables -A OUTPUT ! -o lo -j DROP 2>>/tmp/i6.err
  ip6tables -S OUTPUT 2>/dev/null | grep -q 'DROP' && EG6=ip6tables_v6_LOG_DROP
fi
if [ "$EG6" = unknown ] && command -v nft >/dev/null 2>&1; then
  nft add table inet c03v2 2>/dev/null; nft 'add chain inet c03v2 out { type filter hook output priority 0; policy accept; }' 2>/dev/null
  nft 'add rule inet c03v2 out oif != "lo" log prefix "EGRESS46: " limit rate 60/minute' 2>/dev/null
  nft 'add rule inet c03v2 out oif != "lo" drop' 2>/dev/null
  nft list table inet c03v2 2>/dev/null | grep -q drop && EG6=nft_inet_LOG_DROP
fi
if [ "$EG" = unknown ] && [ "$EG6" = unknown ]; then ip route del default 2>/dev/null; ip -6 route del default 2>/dev/null; EG=no_default_route; EG6=no_default_route; fi
log "EGRESS_MODE=$EG / $EG6"
log "RULES4=$(iptables -S OUTPUT 2>/dev/null | tr '\n' ' ' | cut -c1-200)"
log "RULES6=$(ip6tables -S OUTPUT 2>/dev/null | tr '\n' ' ' | cut -c1-200)"
echo "--- positive controls (UDP sends; expect EGRESS4/EGRESS6 log) ---"
log "POSCTL_START $(date -u +%FT%TZ)"
python3 - <<'PY' 2>&1 | tee -a "$E"
import socket
for fam, dst, tag in [(socket.AF_INET, ('1.1.1.1',123), 'v4'), (socket.AF_INET6, ('2620:2d:4000:1::3f',123), 'v6')]:
    try:
        s=socket.socket(fam, socket.SOCK_DGRAM); s.settimeout(2); s.sendto(b'man-posctl', dst); print('POSCTL_SENT', tag, dst)
    except Exception as e: print('POSCTL_ERR', tag, repr(e))
PY
sleep 3
dmesg 2>/dev/null | grep -E 'EGRESS4|EGRESS6' > /tmp/posctl.log || true
log "POSCTL_LOGS=$(wc -l </tmp/posctl.log)"; cat /tmp/posctl.log | tee -a "$E"
log "POSCTL_END $(date -u +%FT%TZ)"
echo "--- install/version/doctor/new/check under full egress deny ---"
rm -rf $P; HOME=/root sh $R/pkg-c3/install.sh --prefix $P >/tmp/inst.log 2>&1; log "INSTALL_RC=$?"; grep -E 'payload validation' /tmp/inst.log | head -1 | tee -a "$E"
log "VERSION_RC=$( "$P/bin/lanc" --version >/tmp/v.log 2>&1; echo $? ) OUT=$(tr '\n' ' ' </tmp/v.log | cut -c1-170)"
log "DOCTOR_RC=$( "$P/bin/lanc" doctor >/tmp/d.log 2>&1; echo $? ) SUM=$(grep -E 'errors|warnings' /tmp/d.log | tail -1)"
rm -rf /tmp/c03v2work; mkdir -p /tmp/c03v2work; cd /tmp/c03v2work; "$P/bin/lanc" new hello >/tmp/new.log 2>&1; log "NEW_RC=$?"
cd /tmp/c03v2work/hello 2>/dev/null && { "$P/bin/lanc" --check src/main.man >/tmp/chk.log 2>&1; log "CHECK_RC=$?"; }
echo "--- quiet observation 300s (v4+v6 denied+logged) ---"
log "QUIET_START $(date -u +%FT%TZ)"; sleep 300; log "QUIET_END $(date -u +%FT%TZ)"
dmesg 2>/dev/null | grep -E 'EGRESS4|EGRESS6' > /tmp/egress-all.log || true
grep -vE 'DST=1\.1\.1\.1|DST=2606:4700:4700::1111|DST=2620:2d:4000:1::3f' /tmp/egress-all.log > /tmp/egress-os.log || true
log "EGRESS_ALL=$(wc -l </tmp/egress-all.log) EGRESS_OS=$(wc -l </tmp/egress-os.log) POSCTL=$(wc -l </tmp/posctl.log)"
echo "OS attempt samples:"; head -25 /tmp/egress-os.log | tee -a "$E"
echo "OS attempt unique DST:DPT:"; grep -oE 'DST=[^ ]+ .*DPT=[0-9]+' /tmp/egress-os.log 2>/dev/null | sed 's/ .*DPT=/ DPT=/' | sort | uniq -c | sort -rn | head -15 | tee -a "$E"
ss -tunap > /tmp/ss-after.txt 2>&1 || true; log "SS_AFTER lines=$(wc -l </tmp/ss-after.txt) NON_OS=$(grep -viE 'systemd|snapd|chrony|ntp|dhcp|networkd|resolved|chronyd' /tmp/ss-after.txt | grep -c 'ESTAB\|SYN-SENT' || true)"
HOME=/root sh $R/pkg-c3/install.sh --uninstall --prefix $P >/tmp/un.log 2>&1; log "UNINSTALL_RC=$? PREFIX_LEFT=$(ls -A $P 2>/dev/null | tr '\n' ',')"
dmesg 2>/dev/null | grep -cE 'EGRESS4|EGRESS6' | sed 's/^/EGRESS_TOTAL_AFTER_ALL=/' | tee -a "$E"
echo "C03V2_DONE $(date -u +%FT%TZ)"; sync; sleep 2; poweroff -f
