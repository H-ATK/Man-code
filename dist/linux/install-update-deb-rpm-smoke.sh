#!/bin/sh
# D180 (spec ch.14 s3.9.10; GAP-35): deb/rpm package-manager update semantics smoke.
#
# IMPORTANT: deb/rpm updates are performed by the PACKAGE MANAGER (dpkg/rpm upgrade
# transaction), not by a literal "run old uninstaller then new installer" flow like the
# Inno installer / tar install.sh.  This test therefore verifies the package-manager
# semantics required by D180/GAP-35:
#   * old package's files (old-only) are removed and new files installed - no old-only
#     payload / old manifest remains, no old+new coexistence in the final state;
#   * user project/config files outside the package are preserved;
#   * downgrade and remove work; remove leaves no package files (residue=0);
#   * no preinst "force-delete old files" hack is used (standard package-manager transaction).
# Literal uninstall-old-first is implemented and tested for Inno (inno-upgrade-smoke.ps1)
# and tar (install-upgrade-smoke.sh); deb/rpm differ by design and are documented as such.
# Clean VM / real distro install (Fedora/RHEL/Debian) is NOT covered; GAP-35 stays OPEN.
#
# Usage (WSL/local POSIX; builds TEMP fixtures, never touches dist/out or real installs):
#   sh dist/linux/install-update-deb-rpm-smoke.sh [--evidence-dir <abs dir>]
#
set -u
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
repo=$(CDPATH= cd -- "$here/../.." && pwd)
ev=""
if [ "${1:-}" = "--evidence-dir" ] && [ -n "${2:-}" ]; then ev="$2"; fi
fail=0
ok() { echo "PASS: $*"; }
bad() { echo "FAIL: $*"; fail=1; }
W=$(mktemp -d /tmp/d180-pkg.XXXXXX 2>/dev/null || mktemp -d -t d180-pkg) || { echo "error: mktemp failed" >&2; exit 2; }
cleanup() { rm -rf "$W"; }
trap cleanup EXIT INT TERM

need() { command -v "$1" >/dev/null 2>&1; }
if ! need python3; then echo "SKIP: python3 missing"; exit 0; fi
if ! need dpkg || ! need dpkg-query; then echo "SKIP: dpkg/dpkg-query missing"; exit 0; fi
rpm_ok=1
if ! need rpm || ! need rpmbuild; then rpm_ok=0; fi
# rpm --root needs chroot; in WSL (uid 1000, no sudo) run it inside an unprivileged
# user namespace (uid 0 mapped to the test user).  If user namespaces are unavailable,
# the rpm part is SKIPPED/ENV_BLOCKED (never claimed).
RPMNS=0
if [ "$rpm_ok" = "1" ] && unshare -Ur true >/dev/null 2>&1; then RPMNS=1; fi
if [ "$rpm_ok" = "1" ] && [ "$RPMNS" != "1" ]; then
    echo "NOTE: rpm --root needs chroot and unprivileged user namespaces are unavailable -> rpm test SKIPPED (ENV_BLOCKED locally; not claimed)"
    rpm_ok=0
fi
rpm_ns() { if [ "$RPMNS" = "1" ]; then unshare -Ur rpm "$@"; else rpm "$@"; fi; }

echo "== 0. build D180 fixture stages + deb/rpm packages (TEMP; version A=0.1.0, B=0.1.1) =="
mkdir -p "$W/out"
python3 "$here/make-update-fixture-stage.py" --out "$W/stageA" --version 0.1.0 --only A-only --readme "A readme" >"$W/stageA.log" 2>&1 || { bad "fixture stage A failed"; cat "$W/stageA.log"; exit 1; }
python3 "$here/make-update-fixture-stage.py" --out "$W/stageB" --version 0.1.1 --only B-only --readme "B readme" >"$W/stageB.log" 2>&1 || { bad "fixture stage B failed"; cat "$W/stageB.log"; exit 1; }
ok "fixture full stages A (0.1.0, A-only) and B (0.1.1, B-only) validated by package_meta"

python3 "$here/make-deb.py" --full-tree "$W/stageA" --version 0.1.0 --arch amd64 --out "$W/out" >"$W/debA.log" 2>&1 || { bad "make-deb A failed"; cat "$W/debA.log"; exit 1; }
python3 "$here/make-deb.py" --full-tree "$W/stageB" --version 0.1.1 --arch amd64 --out "$W/out" >"$W/debB.log" 2>&1 || { bad "make-deb B failed"; cat "$W/debB.log"; exit 1; }
debA=$(ls "$W"/out/man-lang_0.1.0_amd64.deb 2>/dev/null | head -n 1)
debB=$(ls "$W"/out/man-lang_0.1.1_amd64.deb 2>/dev/null | head -n 1)
[ -n "$debA" ] && [ -n "$debB" ] && ok "built deb A and B ($(basename "$debA"), $(basename "$debB"))" || { bad "deb build missing"; exit 1; }

if [ "$rpm_ok" = "1" ]; then
    python3 "$here/make-rpm.py" --full-tree "$W/stageA" --version 0.1.0 --out "$W/out" >"$W/rpmA.log" 2>&1 || { bad "make-rpm A failed"; tail -5 "$W/rpmA.log"; rpm_ok=0; }
    python3 "$here/make-rpm.py" --full-tree "$W/stageB" --version 0.1.1 --out "$W/out" >"$W/rpmB.log" 2>&1 || { bad "make-rpm B failed"; tail -5 "$W/rpmB.log"; rpm_ok=0; }
else
    echo "NOTE: rpm/rpmbuild not installed -> rpm update test SKIPPED (ENV_BLOCKED locally; not claimed)"
fi
rpmA=$(ls "$W"/out/man-lang-0.1.0-1.*.rpm 2>/dev/null | head -n 1)
rpmB=$(ls "$W"/out/man-lang-0.1.1-1.*.rpm 2>/dev/null | head -n 1)
if [ "$rpm_ok" = "1" ]; then
    [ -n "$rpmA" ] && [ -n "$rpmB" ] && ok "built rpm A and B ($(basename "$rpmA"), $(basename "$rpmB"))" || { bad "rpm build missing"; rpm_ok=0; }
fi

usrfile() { # root path -> run the fixture lanc script (prints "lanc <ver>")
    sh "$1/$2" 2>/dev/null || true
}
mkuser() { # root
    mkdir -p "$1/home/u/proj" "$1/home/u/.config/man" "$1/etc/man"
    printf 'fn main() i64 { return 7 }\n' > "$1/home/u/proj/p.man"
    printf 'keep=1\n' > "$1/home/u/.config/man/settings.toml"
    printf 'user: keep\n' > "$1/etc/man/user.conf"
}
userkept() { # root when
    [ "$(cat "$1/home/u/proj/p.man" 2>/dev/null)" = "fn main() i64 { return 7 }" ] && \
    [ "$(cat "$1/home/u/.config/man/settings.toml" 2>/dev/null)" = "keep=1" ] && \
    [ "$(cat "$1/etc/man/user.conf" 2>/dev/null)" = "user: keep" ] && ok "$2: user project/config kept" || bad "$2: user project/config lost"
}
count_usr_files() { find "$1/usr" -type f 2>/dev/null | wc -l | tr -d ' '; }

echo "== 1. deb (dpkg fake root): install A -> upgrade B -> downgrade A -> purge =="
root="$W/deb-root"
mkdir -p "$root/var/lib/dpkg/info" "$root/var/lib/dpkg/updates" "$root/var/lib/dpkg/triggers" "$root/var/log" "$root/usr"
mkuser "$root"
dpkg --root="$root" --force-not-root --force-depends --log="$root/var/log/dpkg.log" -i "$debA" >"$W/deb-installA.log" 2>&1; rc=$?
[ "$rc" = "0" ] && ok "deb: install A exit 0" || { bad "deb: install A exit $rc"; tail -5 "$W/deb-installA.log"; }
[ -f "$root/usr/lib/man-lang/lib/man/llvm/share/A-only.txt" ] && ok "deb: A-only file installed" || bad "deb: A-only missing"
[ "$(usrfile "$root" usr/lib/man-lang/bin/lanc)" = "lanc 0.1.0" ] && ok "deb: installed lanc = 0.1.0" || bad "deb: lanc content wrong"
grep -q '"version": "0.1.0"' "$root/usr/lib/man-lang/manifest.json" 2>/dev/null && ok "deb: manifest version=0.1.0" || bad "deb: manifest A wrong"
grep -q 'A readme' "$root/usr/lib/man-lang/README.md" 2>/dev/null && ok "deb: README=A" || bad "deb: README A wrong"
dpkg-query --admindir="$root/var/lib/dpkg" -W -f='${Status} ${Version}\n' man-lang 2>/dev/null | grep -q 'install ok installed 0.1.0' && ok "deb: dpkg records single installed man-lang 0.1.0" || bad "deb: dpkg status wrong ($(dpkg-query --admindir="$root/var/lib/dpkg" -W -f='${Status} ${Version}' man-lang 2>/dev/null))"
userkept "$root" "deb install A"

dpkg --root="$root" --force-not-root --force-depends --log="$root/var/log/dpkg.log" -i "$debB" >"$W/deb-upgradeAB.log" 2>&1; rc=$?
[ "$rc" = "0" ] && ok "deb: upgrade A->B exit 0 (package manager transaction)" || { bad "deb: upgrade A->B exit $rc"; tail -5 "$W/deb-upgradeAB.log"; }
[ -f "$root/usr/lib/man-lang/lib/man/llvm/share/B-only.txt" ] && ok "deb upgrade: B-only file installed" || bad "deb upgrade: B-only missing"
[ ! -e "$root/usr/lib/man-lang/lib/man/llvm/share/A-only.txt" ] && ok "deb upgrade: old A-only file removed (no old payload left)" || bad "deb upgrade: A-only still present"
[ "$(usrfile "$root" usr/lib/man-lang/bin/lanc)" = "lanc 0.1.1" ] && ok "deb upgrade: installed lanc = 0.1.1" || bad "deb upgrade: lanc content wrong"
grep -q '"version": "0.1.1"' "$root/usr/lib/man-lang/manifest.json" 2>/dev/null && ok "deb upgrade: manifest version=0.1.1 (old manifest replaced)" || bad "deb upgrade: manifest B wrong"
grep -q 'B readme' "$root/usr/lib/man-lang/README.md" 2>/dev/null && ok "deb upgrade: README=B" || bad "deb upgrade: README B wrong"
dpkg-query --admindir="$root/var/lib/dpkg" -W -f='${Status} ${Version}\n' man-lang 2>/dev/null | grep -q 'install ok installed 0.1.1' && ok "deb upgrade: single package record now 0.1.1" || bad "deb upgrade: dpkg status wrong"
[ "$(dpkg-query --admindir="$root/var/lib/dpkg" -W -f='${Package}\n' 2>/dev/null | wc -l | tr -d ' ')" = "1" ] && ok "deb upgrade: exactly one package record (no old+new coexistence)" || bad "deb upgrade: multiple package records"
[ ! -e "$root/usr/lib/man-lang/lib/man/llvm/share/A-only.txt" ] && grep -q 'A-only' "$root/var/lib/dpkg/info/man-lang.list" 2>/dev/null && bad "deb upgrade: dpkg list still references A-only" || ok "deb upgrade: dpkg file list references only current payload"
userkept "$root" "deb upgrade A->B"

dpkg --root="$root" --force-not-root --force-depends --log="$root/var/log/dpkg.log" -i "$debA" >"$W/deb-downgradeBA.log" 2>&1; rc=$?
[ "$rc" = "0" ] && ok "deb: downgrade B->A exit 0" || { bad "deb: downgrade exit $rc"; tail -5 "$W/deb-downgradeBA.log"; }
[ -f "$root/usr/lib/man-lang/lib/man/llvm/share/A-only.txt" ] && [ ! -e "$root/usr/lib/man-lang/lib/man/llvm/share/B-only.txt" ] && ok "deb downgrade: A-only restored, B-only removed" || bad "deb downgrade: file state wrong"
grep -q '"version": "0.1.0"' "$root/usr/lib/man-lang/manifest.json" 2>/dev/null && grep -q 'A readme' "$root/usr/lib/man-lang/README.md" 2>/dev/null && ok "deb downgrade: manifest/README back to A" || bad "deb downgrade: manifest/README wrong"
userkept "$root" "deb downgrade B->A"

dpkg --root="$root" --force-not-root --force-depends --log="$root/var/log/dpkg.log" --purge man-lang >"$W/deb-purge.log" 2>&1; rc=$?
[ "$rc" = "0" ] && ok "deb: purge exit 0" || { bad "deb: purge exit $rc"; tail -5 "$W/deb-purge.log"; }
[ ! -e "$root/usr/bin/lanc" ] && [ ! -e "$root/usr/lib/man-lang" ] && [ ! -e "$root/usr/share/man-lang" ] && [ ! -e "$root/usr/share/doc/man-lang" ] && ok "deb purge: package files/dirs removed" || bad "deb purge: package residue remains"
[ "$(count_usr_files "$root")" = "0" ] && ok "deb purge: no files under /usr (residue=0)" || bad "deb purge: files under /usr remain: $(find "$root/usr" -type f 2>/dev/null | head -5 | tr '\n' ' ')"
[ -z "$(dpkg-query --admindir="$root/var/lib/dpkg" -W -f='${Package}\n' 2>/dev/null)" ] && ok "deb purge: no package record remains" || bad "deb purge: package record remains"
userkept "$root" "deb purge"

echo "== 2. rpm (rpm --root fake root): install A -> upgrade B -> downgrade A -> erase =="
if [ "$rpm_ok" != "1" ]; then
    echo "SKIP: rpm/rpmbuild not available; rpm update test not run (ENV_BLOCKED; not claimed)"
else
    root="$W/rpm-root"
    mkdir -p "$root/var/lib/rpm" "$root/usr" "$root/home" "$root/etc"
    mkuser "$root"
    rpm_ns --root "$root" --initdb >"$W/rpm-init.log" 2>&1 || { bad "rpm: --initdb failed"; tail -5 "$W/rpm-init.log"; }
    rpm_ns --root "$root" --nodeps --noscripts -i "$rpmA" >"$W/rpm-installA.log" 2>&1; rc=$?
    [ "$rc" = "0" ] && ok "rpm: install A exit 0" || { bad "rpm: install A exit $rc"; tail -5 "$W/rpm-installA.log"; }
    [ -f "$root/usr/lib/man-lang/lib/man/llvm/share/A-only.txt" ] && ok "rpm: A-only file installed" || bad "rpm: A-only missing"
    [ "$(usrfile "$root" usr/lib/man-lang/bin/lanc)" = "lanc 0.1.0" ] && ok "rpm: installed lanc = 0.1.0" || bad "rpm: lanc content wrong"
    grep -q '"version": "0.1.0"' "$root/usr/lib/man-lang/manifest.json" 2>/dev/null && ok "rpm: manifest version=0.1.0" || bad "rpm: manifest A wrong"
    rpm_ns --root "$root" -q --qf '%{VERSION}\n' man-lang 2>/dev/null | grep -q '^0.1.0$' && ok "rpm: package record 0.1.0" || bad "rpm: package record wrong"
    userkept "$root" "rpm install A"

    rpm_ns --root "$root" --nodeps --noscripts -U "$rpmB" >"$W/rpm-upgradeAB.log" 2>&1; rc=$?
    [ "$rc" = "0" ] && ok "rpm: upgrade A->B exit 0 (package manager transaction)" || { bad "rpm: upgrade A->B exit $rc"; tail -5 "$W/rpm-upgradeAB.log"; }
    [ -f "$root/usr/lib/man-lang/lib/man/llvm/share/B-only.txt" ] && ok "rpm upgrade: B-only file installed" || bad "rpm upgrade: B-only missing"
    [ ! -e "$root/usr/lib/man-lang/lib/man/llvm/share/A-only.txt" ] && ok "rpm upgrade: old A-only file removed (no old payload left)" || bad "rpm upgrade: A-only still present"
    [ "$(usrfile "$root" usr/lib/man-lang/bin/lanc)" = "lanc 0.1.1" ] && ok "rpm upgrade: installed lanc = 0.1.1" || bad "rpm upgrade: lanc content wrong"
    grep -q '"version": "0.1.1"' "$root/usr/lib/man-lang/manifest.json" 2>/dev/null && ok "rpm upgrade: manifest version=0.1.1 (old manifest replaced)" || bad "rpm upgrade: manifest B wrong"
    grep -q 'B readme' "$root/usr/lib/man-lang/README.md" 2>/dev/null && ok "rpm upgrade: README=B" || bad "rpm upgrade: README B wrong"
    [ "$(rpm_ns --root "$root" -qa 2>/dev/null | wc -l | tr -d ' ')" = "1" ] && ok "rpm upgrade: exactly one package installed (no old+new coexistence)" || bad "rpm upgrade: package count != 1"
    rpm_ns --root "$root" -q --qf '%{VERSION}\n' man-lang 2>/dev/null | grep -q '^0.1.1$' && ok "rpm upgrade: package record now 0.1.1" || bad "rpm upgrade: package record wrong"
    userkept "$root" "rpm upgrade A->B"

    rpm_ns --root "$root" --nodeps --noscripts -U --oldpackage "$rpmA" >"$W/rpm-downgradeBA.log" 2>&1; rc=$?
    [ "$rc" = "0" ] && ok "rpm: downgrade B->A exit 0" || { bad "rpm: downgrade exit $rc"; tail -5 "$W/rpm-downgradeBA.log"; }
    [ -f "$root/usr/lib/man-lang/lib/man/llvm/share/A-only.txt" ] && [ ! -e "$root/usr/lib/man-lang/lib/man/llvm/share/B-only.txt" ] && ok "rpm downgrade: A-only restored, B-only removed" || bad "rpm downgrade: file state wrong"
    grep -q '"version": "0.1.0"' "$root/usr/lib/man-lang/manifest.json" 2>/dev/null && ok "rpm downgrade: manifest back to 0.1.0" || bad "rpm downgrade: manifest wrong"
    userkept "$root" "rpm downgrade B->A"

    rpm_ns --root "$root" --nodeps --noscripts -e man-lang >"$W/rpm-erase.log" 2>&1; rc=$?
    [ "$rc" = "0" ] && ok "rpm: erase exit 0" || { bad "rpm: erase exit $rc"; tail -5 "$W/rpm-erase.log"; }
    [ ! -e "$root/usr/bin/lanc" ] && [ ! -e "$root/usr/lib/man-lang" ] && [ ! -e "$root/usr/share/man-lang" ] && [ ! -e "$root/usr/share/doc/man-lang" ] && ok "rpm erase: package files/dirs removed" || bad "rpm erase: package residue remains"
    [ "$(count_usr_files "$root")" = "0" ] && ok "rpm erase: no files under /usr (residue=0)" || bad "rpm erase: files under /usr remain"
    [ -z "$(rpm_ns --root "$root" -qa 2>/dev/null)" ] && ok "rpm erase: no package record remains" || bad "rpm erase: package record remains"
    userkept "$root" "rpm erase"
fi

echo ""
if [ -n "$ev" ]; then
    mkdir -p "$ev" 2>/dev/null || true
    # *.log is gitignored; evidence copies use .log.txt so they can be committed.
    for f in "$W"/*.log; do [ -f "$f" ] && cp "$f" "$ev/$(basename "$f").txt" 2>/dev/null || true; done
    {
        echo "{"
        echo "  \"schema\": \"man-deb-rpm-d180-update-smoke/v1\","
        echo "  \"tool\": \"dist/linux/install-update-deb-rpm-smoke.sh\","
        echo "  \"rpm_available\": $([ "$rpm_ok" = "1" ] && echo true || echo false),"
        echo "  \"failures\": $fail,"
        echo "  \"result\": \"$([ "$fail" = "0" ] && echo 'ALL PASS' || echo 'SOME FAILED')\","
        echo "  \"note\": \"deb/rpm use the package manager upgrade transaction (not a literal old-uninstaller-first flow); clean VM not covered; GAP-35 OPEN\""
        echo "}"
    } > "$ev/summary.json"
fi
if [ "$fail" = "0" ]; then echo "ALL PASS"; exit 0; else echo "SOME FAILED"; exit 1; fi
