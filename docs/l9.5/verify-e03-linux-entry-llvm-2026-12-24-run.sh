#!/bin/bash
set -u
R=/opt/c03c3; P=/opt/man-c3; E=$R/evidence-e03fix.txt; : >"$E"
log(){ echo "$*" | tee -a "$E"; }
echo "=== E03-FIX START $(date -u +%FT%TZ) ==="
LB=$P/lib/man/bin/lanc; LLVM=$P/lib/man/lib/man/llvm; BIN=$LLVM/bin
rm -rf $P; HOME=/root sh $R/pkg-c3/install.sh --prefix $P >/tmp/i.log 2>&1; log "INSTALL_RC=$?"; grep -E 'payload validation' /tmp/i.log | head -1 | tee -a "$E"
find $P/lib/man -maxdepth 4 \( -type d -name llvm -o -type f -name clang \) 2>/dev/null | sed 's#/opt/man-c3/##' | tee -a "$E"
cd /tmp; rm -rf e03work; mkdir e03work; cd e03work; "$P/bin/lanc" new hello >/tmp/new.log 2>&1; log "NEW_RC=$?"
echo "--- baseline build (no injection; env may lack crtbeginS.o/libgcc) ---"
cd /tmp/e03work/hello; rm -rf target; "$P/bin/lanc" build >/tmp/base.log 2>&1; log "BASE_BUILD_RC=$? OUT=$(tr '\n' ' ' </tmp/base.log | cut -c1-240)"
echo "--- E03A entry corrupt (truncate lib/man/bin/lanc) ---"
cp -a $LB /tmp/lanc.orig 2>/dev/null; printf 'BROKEN' > $LB 2>/dev/null
"$P/bin/lanc" --version >/tmp/a.log 2>&1; log "E03A_VERSION_RC=$? OUT=$(tr '\n' ' ' </tmp/a.log | cut -c1-180)"
cp -a /tmp/lanc.orig $LB 2>/dev/null; "$P/bin/lanc" --version >/dev/null 2>&1; log "E03A_RESTORED_RC=$?"
echo "--- E03B missing clang ---"
mv $BIN/clang $BIN/clang.bak 2>/dev/null; log "E03B_MOVED=$([ -e $BIN/clang.bak ] && echo yes || echo no)"
"$P/bin/lanc" --version >/tmp/bv.log 2>&1; log "E03B_VERSION_RC=$? OUT=$(tr '\n' ' ' </tmp/bv.log | cut -c1-180)"
"$P/bin/lanc" doctor >/tmp/bd.log 2>&1; log "E03B_DOCTOR_RC=$? SUM=$(grep -E 'errors|warnings' /tmp/bd.log | tail -1)"; grep -iE 'clang|llvm|error|错误|not found|未找到' /tmp/bd.log | head -3 | tee -a "$E"
cd /tmp/e03work/hello; rm -rf target; "$P/bin/lanc" build >/tmp/bb.log 2>&1; log "E03B_BUILD_RC=$? OUT=$(tr '\n' ' ' </tmp/bb.log | cut -c1-240)"
mv $BIN/clang.bak $BIN/clang 2>/dev/null
echo "--- E03C missing ld.lld ---"
mv $BIN/ld.lld $BIN/ld.lld.bak 2>/dev/null; log "E03C_MOVED=$([ -e $BIN/ld.lld.bak ] && echo yes || echo no)"
cd /tmp/e03work/hello; rm -rf target; "$P/bin/lanc" build >/tmp/cb.log 2>&1; log "E03C_BUILD_RC=$? OUT=$(tr '\n' ' ' </tmp/cb.log | cut -c1-240)"
mv $BIN/ld.lld.bak $BIN/ld.lld 2>/dev/null
echo "--- E03D missing LLVM dir ---"
mv $LLVM $LLVM.bak 2>/dev/null; log "E03D_MOVED=$([ -e $LLVM.bak ] && echo yes || echo no)"
"$P/bin/lanc" --version >/tmp/dv.log 2>&1; log "E03D_VERSION_RC=$? OUT=$(tr '\n' ' ' </tmp/dv.log | cut -c1-180)"
"$P/bin/lanc" doctor >/tmp/dd.log 2>&1; log "E03D_DOCTOR_RC=$? SUM=$(grep -E 'errors|warnings' /tmp/dd.log | tail -1)"; grep -iE 'LLVM|error|错误|not found|未找到' /tmp/dd.log | head -4 | tee -a "$E"
cd /tmp/e03work/hello; rm -rf target; "$P/bin/lanc" build >/tmp/db.log 2>&1; log "E03D_BUILD_RC=$? OUT=$(tr '\n' ' ' </tmp/db.log | cut -c1-240)"
mv $LLVM.bak $LLVM 2>/dev/null; "$P/bin/lanc" --version >/dev/null 2>&1; log "RESTORED_RC=$?"
echo "--- cleanup uninstall ---"
HOME=/root sh $R/pkg-c3/install.sh --uninstall --prefix $P >/tmp/u.log 2>&1; log "UNINSTALL_RC=$? PREFIX_LEFT=$(ls -A $P 2>/dev/null | tr '\n' ',')"
echo "E03FIX_DONE $(date -u +%FT%TZ)"; sync; poweroff -f
