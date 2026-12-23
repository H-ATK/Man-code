#!/bin/bash
# C03 (C+3 clean VM packet capture + egress-deny LOG) + E03-Linux injection (entry/clang/ld.lld/LLVM missing)
set -u
R=/opt/c03c3; P=/opt/man-c3; E=$R/evidence.txt; : >"$E"
log(){ echo "$*" | tee -a "$E"; }
ver(){ "$1/bin/lanc" --version 2>&1 | tr '\n' ' ' | cut -c1-220; }
docsum(){ "$1/bin/lanc" doctor 2>&1 | grep -E 'errors|warnings' | tail -1; }
echo "=== C03/E03 C+3 START $(date -u +%FT%TZ) ==="
C3T=$(sha256sum $R/c3.tar.gz | cut -d' ' -f1); INS=$(sha256sum $R/install-new.sh | cut -d' ' -f1)
log "HASH c3tar=$C3T install_sh=$INS"
log "TAR_COMMIT=$(tar -xOzf $R/c3.tar.gz ./manifest.json 2>/dev/null | python3 -c 'import sys,json;print(json.load(sys.stdin).get("commit",""))' 2>/dev/null) INSTALLER_ENTRIES=$(tar -tzf $R/c3.tar.gz 2>/dev/null | grep -c 'install\.sh' || true)"
echo "--- boot settle 60s; baseline ss ---"
sleep 60
ss -tunap > /tmp/ss-before.txt 2>&1 || true
log "SS_BEFORE lines=$(wc -l </tmp/ss-before.txt)"
echo "--- arm egress deny + LOG (iptables preferred; fallback nft; fallback no default route) ---"
EG=unknown
if command -v iptables >/dev/null 2>&1; then
  iptables -I OUTPUT ! -o lo -m limit --limit 60/min -j LOG --log-prefix 'EGRESS: ' 2>/tmp/ipt.err
  iptables -I OUTPUT ! -o lo -j DROP 2>>/tmp/ipt.err
  if iptables -S OUTPUT 2>/dev/null | grep -q 'DROP'; then EG=iptables_LOG_DROP; fi
fi
if [ "$EG" = unknown ] && command -v nft >/dev/null 2>&1; then
  nft add table inet c03eg 2>/dev/null; nft 'add chain inet c03eg out { type filter hook output priority 0; policy accept; }' 2>/dev/null
  nft 'add rule inet c03eg out oif != "lo" log prefix "EGRESS: " limit rate 60/minute' 2>/dev/null
  nft 'add rule inet c03eg out oif != "lo" drop' 2>/dev/null
  if nft list table inet c03eg 2>/dev/null | grep -q drop; then EG=nft_LOG_DROP; fi
fi
if [ "$EG" = unknown ]; then ip route del default 2>/dev/null; EG=no_default_route; fi
log "EGRESS_MODE=$EG RULES=$( (iptables -S OUTPUT 2>/dev/null || nft list table inet c03eg 2>/dev/null || ip route 2>/dev/null) | tr '\n' ' ' | cut -c1-240 )"
echo "--- install C+3 (offline-equivalent local assets) ---"
rm -rf $P; HOME=/root sh $R/pkg-c3/install.sh --prefix $P >/tmp/inst.log 2>&1; IRC=$?
log "INSTALL_RC=$IRC"; grep -E 'payload validation|post-install' /tmp/inst.log | head -3 | tee -a "$E"
if [ -e "$P/bin/lanc" ]; then log "VERSION_RC=$( "$P/bin/lanc" --version >/tmp/v.log 2>&1; echo $? ) OUT=$(tr '\n' ' ' </tmp/v.log | cut -c1-150)"; log "DOCTOR_RC=$( "$P/bin/lanc" doctor >/tmp/d.log 2>&1; echo $? ) SUM=$(grep -E 'errors|warnings' /tmp/d.log | tail -1)"; fi
echo "--- workload: lanc new/check/build/run hello (may use network? should not) ---"
rm -rf /tmp/c03work; mkdir -p /tmp/c03work; cd /tmp/c03work
"$P/bin/lanc" new hello >/tmp/new.log 2>&1; log "NEW_RC=$?"
cd /tmp/c03work/hello 2>/dev/null && { "$P/bin/lanc" --check src/main.man >/tmp/chk.log 2>&1; log "CHECK_RC=$? OUT=$(tr '\n' ' ' </tmp/chk.log | cut -c1-120)"; "$P/bin/lanc" --run src/main.man >/tmp/run.log 2>&1; log "RUN_RC=$? OUT=$(tr '\n' ' ' </tmp/run.log | cut -c1-150)"; "$P/bin/lanc" build src/main.man >/tmp/bld.log 2>&1; log "BUILD_RC=$? OUT=$(tr '\n' ' ' </tmp/bld.log | cut -c1-150)"; }
echo "--- quiet observation 300s (egress denied+logged) ---"
log "QUIET_START $(date -u +%FT%TZ)"; sleep 300; log "QUIET_END $(date -u +%FT%TZ)"
dmesg 2>/dev/null | grep -E 'EGRESS' > /tmp/egress.log || true
log "EGRESS_ATTEMPTS=$(wc -l </tmp/egress.log)"
head -20 /tmp/egress.log | tee -a "$E"
ss -tunap > /tmp/ss-after.txt 2>&1 || true
log "SS_AFTER lines=$(wc -l </tmp/ss-after.txt) NON_OS=$(grep -viE 'systemd|snapd|chrony|ntp|dhcp|networkd|resolved|chronyd' /tmp/ss-after.txt | grep -c 'ESTAB\|SYN-SENT' || true)"
echo "--- E03-Linux injections (entry/clang/ld.lld/LLVM missing) ---"
LB=$P/lib/man/bin/lanc; LLVM=$P/lib/man/llvm
ls -l $P/bin/lanc $LB $LLVM/bin/clang $LLVM/bin/ld.lld 2>/dev/null | sed 's#/opt/man-c3/##' | tee -a "$E"
echo "E03-A entry corrupted (truncate lanc)"
cp -a $LB /tmp/lanc.orig 2>/dev/null; printf 'BROKEN' > $LB 2>/dev/null
"$P/bin/lanc" --version >/tmp/e1v.log 2>&1; log "E03A_VERSION_RC=$? OUT=$(tr '\n' ' ' </tmp/e1v.log | cut -c1-160)"
"$P/bin/lanc" doctor >/tmp/e1d.log 2>&1; log "E03A_DOCTOR_RC=$? OUT=$(tr '\n' ' ' </tmp/e1d.log | cut -c1-160)"
cp -a /tmp/lanc.orig $LB 2>/dev/null; "$P/bin/lanc" --version >/dev/null 2>&1; log "E03A_RESTORED_RC=$?"
echo "E03-B missing clang"
mv $LLVM/bin/clang $LLVM/bin/clang.bak 2>/dev/null
log "E03B_VERSION_RC=$( "$P/bin/lanc" --version >/tmp/e2v.log 2>&1; echo $? ) OUT=$(tr '\n' ' ' </tmp/e2v.log | cut -c1-140)"
log "E03B_DOCTOR_RC=$( "$P/bin/lanc" doctor >/tmp/e2d.log 2>&1; echo $? ) SUM=$(grep -E 'errors|warnings' /tmp/e2d.log | tail -1)"
cd /tmp/c03work/hello 2>/dev/null && { rm -rf target; "$P/bin/lanc" build src/main.man >/tmp/e2b.log 2>&1; log "E03B_BUILD_RC=$? OUT=$(tr '\n' ' ' </tmp/e2b.log | cut -c1-200)"; }
mv $LLVM/bin/clang.bak $LLVM/bin/clang 2>/dev/null
echo "E03-C missing ld.lld"
mv $LLVM/bin/ld.lld $LLVM/bin/ld.lld.bak 2>/dev/null
cd /tmp/c03work/hello 2>/dev/null && { rm -rf target; "$P/bin/lanc" build src/main.man >/tmp/e3b.log 2>&1; log "E03C_BUILD_RC=$? OUT=$(tr '\n' ' ' </tmp/e3b.log | cut -c1-200)"; }
mv $LLVM/bin/ld.lld.bak $LLVM/bin/ld.lld 2>/dev/null
echo "E03-D missing LLVM dir"
mv $LLVM $LLVM.bak 2>/dev/null
log "E03D_VERSION_RC=$( "$P/bin/lanc" --version >/tmp/e4v.log 2>&1; echo $? ) OUT=$(tr '\n' ' ' </tmp/e4v.log | cut -c1-140)"
log "E03D_DOCTOR_RC=$( "$P/bin/lanc" doctor >/tmp/e4d.log 2>&1; echo $? ) SUM=$(grep -E 'errors|warnings' /tmp/e4d.log | tail -1)"
cd /tmp/c03work/hello 2>/dev/null && { rm -rf target; "$P/bin/lanc" build src/main.man >/tmp/e4b.log 2>&1; log "E03D_BUILD_RC=$? OUT=$(tr '\n' ' ' </tmp/e4b.log | cut -c1-200)"; }
mv $LLVM.bak $LLVM 2>/dev/null
echo "--- cleanup: uninstall ---"
HOME=/root sh $R/pkg-c3/install.sh --uninstall --prefix $P >/tmp/un.log 2>&1; log "UNINSTALL_RC=$? PREFIX_LEFT=$(ls -A $P 2>/dev/null | tr '\n' ',' )"
dmesg 2>/dev/null | grep -c EGRESS | sed 's/^/EGRESS_TOTAL_AFTER_ALL=/' | tee -a "$E"
echo "C03E03_DONE $(date -u +%FT%TZ)"; sync; sleep 2; poweroff -f
