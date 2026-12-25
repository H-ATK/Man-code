#!/bin/sh
# Man Language toolchain -- Linux/macOS installer (portable tarball layout).
#
# L7p / spec ch.14 s3.9: per-prefix install, no admin unless prefix needs it,
# never touches system LLVM.
# D61 (spec ch.14 s3.9.4.1): every install writes <prefix>/lib/man/install-manifest.json;
# --uninstall deletes ONLY what the manifest lists (files/symlinks/dirs/profile marker),
# never user files, never follows symlinks out of the install root, and is repeatable.
#
# Usage:
#   ./install.sh                      # install to ~/.local (no sudo); if a valid old install exists,
#                                     #   update = uninstall old first, verify cleared, then install new (D180)
#   ./install.sh --prefix /usr/local  # may need sudo
#   ./install.sh --update             # explicit update: same D180 uninstall-old-first flow (requires old install)
#   ./install.sh --force              # compatibility alias for update/reinstall (same D180 flow; D180: no in-place
#                                     #   overwrite: validate incoming payload, back up old, uninstall old, verify
#                                     #   cleared, install new; auto-rollback on failure)
#   ./install.sh --modify-path        # also add a marked PATH block to your shell profile
#   ./install.sh --uninstall          # remove exactly what install-manifest.json lists
#   ./install.sh --uninstall --force  # force-clean a partial/unknown install (no manifest), e.g. after ENOSPC/hard kill
#   ./install.sh --clean-partial      # alias of --uninstall --force (removes <prefix>/lib/man and <prefix>/bin/lanc)
#
# D180 (spec ch.14 s3.9.10): "安装新版本 = 先卸载旧版，再安装新版".  When a valid old install
# exists (install-manifest.json present), the installer backs it up for rollback, runs the same
# uninstall procedure as `--uninstall`, verifies the old manifest-listed files/symlinks/profile
# markers and product paths are gone, and only then installs the new version.  If the old
# uninstall fails or is incomplete, the installer aborts, restores the old install from the
# backup, and does not install the new version (no in-place overwrite / mixed versions).  A
# no-manifest partial install is still handled only by explicit `--uninstall --force` /
# `--clean-partial` (never treated as a valid old version); user files are never deleted.
#
# Payload validation (FI-FIND-01, 2026-12-23): before touching any existing install, the
# incoming package is verified against its manifest.json `files` list (sha256 + bytes,
# including bin/lanc). A corrupt/truncated/unvalidated payload is rejected fail-closed
# (rc != 0, nothing changed). After copying, every installed file is re-verified and the
# installed `lanc --version` self-check must run; on failure an upgrade rolls back to the
# backup (which is itself verified) and a fresh install is cleaned up (FI-FIND-02).
#
# What it does:
#   1. copies bin/lanc, README.md, mans.toml, manifest.json (package manifest), targets/,
#      lib/ (D53 bundled LLVM/CRT payload when present), LICENSE and sbom.spdx.json under <prefix>/lib/man
#   2. symlinks <prefix>/bin/lanc -> <prefix>/lib/man/bin/lanc (copy if `ln` is unavailable)
#   3. writes <prefix>/lib/man/install-manifest.json (the uninstall whitelist)
#   4. prints the PATH line to add (only --modify-path edits a profile, as a marked block)
#
# What it does NOT do (spec s3.9.10): edit .bashrc/.zshrc by default, overwrite system
# clang/LLVM, download anything, install an OS service.

set -eu

product="man-lang"
marker="man-lang"
schema=1

prefix="${PREFIX:-$HOME/.local}"
force=0
update=0
uninstall=0
modify_path=0

usage() {
    awk 'NR >= 2 { if ($0 == "set -eu") exit; print }' "$0"
    exit 0
}

while [ $# -gt 0 ]; do
    case "$1" in
        --prefix) [ $# -ge 2 ] || { echo "error: --prefix needs a directory" >&2; exit 2; }; prefix="$2"; shift 2 ;;
        --prefix=*) prefix="${1#--prefix=}"; shift ;;
        --force) force=1; shift ;;
        --update) update=1; shift ;;
        --clean-partial) uninstall=1; force=1; shift ;;
        --modify-path) modify_path=1; shift ;;
        --uninstall) uninstall=1; shift ;;
        -h|--help) usage ;;
        *) echo "unknown option: $1" >&2; exit 2 ;;
    esac
done

die() { echo "error: $*" >&2; exit 1; }
warn() { echo "warning: $*" >&2; }

# Tab for TSV and `read`.
tab=$(printf '\t')

json_escape() {
    printf '%s' "$1" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g'
}

sha256_of() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | awk '{print $1}'
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$1" | awk '{print $1}'
    elif command -v openssl >/dev/null 2>&1; then
        openssl dgst -sha256 "$1" 2>/dev/null | sed 's/.*= //'
    else
        printf '\n'
    fi
}

version_of() {
    [ -f "$1" ] || { printf 'unknown\n'; return; }
    v=$(sed -n 's/.*"version"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' "$1" | head -n 1)
    [ -n "$v" ] && printf '%s\n' "$v" || printf 'unknown\n'
}

# A relative path that cannot escape the install root.
safe_rel() {
    case "$1" in
        ""|/*) return 1 ;;
    esac
    case "/$1/" in
        *"/../"*|*"/./"*) return 1 ;;
    esac
    return 0
}

file_bytes_of() {
    wc -c < "$1" 2>/dev/null | tr -d ' \t\r\n'
}

# FI-FIND-01 (2026-12-23): parse the package manifest's `files` array
# ({"path":"...","bytes":N,"sha256":"..."} objects; compact or pretty-printed).
# Prints "rel<TAB>bytes<TAB>sha256" per file.
package_manifest_files() {
    tr -d ' \t\r\n' < "$1" 2>/dev/null \
        | grep -o '{"path":"[^"]*","bytes":[0-9]*,"sha256":"[0-9a-fA-F]*"}' \
        | sed -n 's/^{"path":"\([^"]*\)","bytes":\([0-9]*\),"sha256":"\([0-9a-fA-F]*\)"}$/\1\t\2\t\3/p'
}

# Verify the incoming package payload against manifest.json (sha256 + bytes) BEFORE any
# backup/uninstall/copy. Fail-closed: truncated/corrupt payload (e.g. bin/lanc truncated to
# 0 bytes) or a manifest without a verifiable files list is rejected with rc != 0 and the
# existing install is left untouched. Requires bin/lanc to be covered by a hash.
verify_package_payload() {
    pm="$root_pkg/manifest.json"
    [ -f "$pm" ] || die "package manifest.json missing -- cannot validate payload"
    list="$work/pkg-files.tsv"
    package_manifest_files "$pm" > "$list" 2>/dev/null || true
    [ -s "$list" ] || die "package manifest.json has no verifiable files/bytes/sha256 list -- refusing to install an unvalidated payload"
    bad=0
    total=0
    has_lanc=0
    while IFS="$tab" read -r rel bytes sha; do
        [ -n "$rel" ] || continue
        total=$((total + 1))
        case "$rel" in
            /*) die "unsafe path in package manifest: $rel" ;;
        esac
        case "/$rel/" in
            *"/../"*|*"/./"*) die "unsafe path in package manifest: $rel" ;;
        esac
        [ "$rel" = "bin/lanc" ] && has_lanc=1
        src="$root_pkg/$rel"
        if [ ! -f "$src" ]; then
            echo "error: payload validation failed: $rel is missing from the package" >&2
            bad=$((bad + 1)); continue
        fi
        actual_bytes=$(file_bytes_of "$src")
        if [ "$actual_bytes" != "$bytes" ]; then
            echo "error: payload validation failed: $rel is $actual_bytes bytes, manifest says $bytes (truncated/corrupt?)" >&2
            bad=$((bad + 1)); continue
        fi
        actual_sha=$(sha256_of "$src")
        if [ -z "$actual_sha" ]; then
            echo "error: payload validation failed: cannot compute sha256 for $rel (no sha256sum/shasum/openssl)" >&2
            bad=$((bad + 1)); continue
        fi
        if [ "$actual_sha" != "$sha" ]; then
            echo "error: payload validation failed: $rel sha256 mismatch (manifest $sha, actual $actual_sha)" >&2
            bad=$((bad + 1)); continue
        fi
    done < "$list"
    if [ "$has_lanc" != "1" ]; then
        echo "error: payload validation failed: manifest.json does not list bin/lanc (compiler not covered by a hash)" >&2
        bad=$((bad + 1))
    fi
    if [ "$bad" -gt 0 ]; then
        die "package payload validation failed ($bad problem(s) in $total manifest file(s)); refusing to install corrupt/unvalidated payload (existing install untouched)"
    fi
    echo "payload validation: $total files verified against manifest.json (sha256+bytes; includes bin/lanc)"
}

# Verify the tree under $root against an install-manifest.json: file entries must exist and
# match their recorded sha256; symlink entries must exist as links/files. Prints the number
# of problems (0 = all good). Used for post-install verification and rollback verification.
verify_tree_against_manifest() {
    vm="$1"
    if [ ! -f "$vm" ]; then echo 1; return 0; fi
    vbad=0
    manifest_files_sha "$vm" > "$work/verify-list.tsv" 2>/dev/null || true
    while IFS="$tab" read -r kind p sha; do
        [ -n "$p" ] || continue
        if ! safe_rel "$p"; then echo "verify: unsafe manifest path: $p" >&2; vbad=$((vbad + 1)); continue; fi
        full="$root/$p"
        case "$kind" in
            symlink)
                if [ ! -L "$full" ] && [ ! -e "$full" ]; then echo "verify: missing symlink: $p" >&2; vbad=$((vbad + 1)); fi
                ;;
            file)
                if [ ! -f "$full" ]; then echo "verify: missing file: $p" >&2; vbad=$((vbad + 1)); continue; fi
                if [ -z "$sha" ]; then echo "verify: no recorded sha256 for: $p" >&2; vbad=$((vbad + 1)); continue; fi
                got=$(sha256_of "$full")
                if [ "$got" != "$sha" ]; then echo "verify: sha256 mismatch: $p (manifest $sha, actual $got)" >&2; vbad=$((vbad + 1)); fi
                ;;
        esac
    done < "$work/verify-list.tsv"
    printf '%s\n' "$vbad"
    return 0
}

# FI-FIND-01: verify the tree just copied by this attempt (work/files.tsv: sha256 recorded
# from the already-validated source) and run the installed compiler's `--version` self-check.
verify_installed_tree() {
    vbad=0
    vtotal=0
    while IFS="$tab" read -r kind rel sha; do
        [ -n "$rel" ] || continue
        vtotal=$((vtotal + 1))
        full="$root/$rel"
        case "$kind" in
            symlink)
                if [ ! -L "$full" ] && [ ! -e "$full" ]; then echo "error: post-install check: symlink missing: $rel" >&2; vbad=$((vbad + 1)); fi
                ;;
            file)
                if [ ! -f "$full" ]; then echo "error: post-install check: file missing: $rel" >&2; vbad=$((vbad + 1)); continue; fi
                got=$(sha256_of "$full")
                if [ -n "$sha" ] && [ "$got" != "$sha" ]; then echo "error: post-install check: sha256 mismatch: $rel" >&2; vbad=$((vbad + 1)); fi
                ;;
        esac
    done < "$work/files.tsv"
    if [ "$vbad" -gt 0 ]; then
        echo "error: post-install verification failed: $vbad problem(s) among $vtotal copied entries" >&2
        return 1
    fi
    lanc_bin="$libdir/bin/lanc"
    if [ ! -x "$lanc_bin" ]; then
        echo "error: post-install self-check: $lanc_bin is not executable" >&2
        return 1
    fi
    if ! sver=$("$lanc_bin" --version 2>&1); then
        echo "error: post-install self-check: installed lanc --version failed (corrupt/incompatible binary?)" >&2
        return 1
    fi
    if [ -z "$sver" ]; then
        echo "error: post-install self-check: installed lanc --version produced no output" >&2
        return 1
    fi
    first_line=$(printf '%s\n' "$sver" | head -n 1)
    echo "post-install verification: $vtotal copied entries verified; self-check: $first_line"
    return 0
}

# Install root = <prefix>; files are recorded relative to it.
# created_root tells uninstall whether <prefix> itself was created by this installer
# (only then may it be removed when empty).
root_created=0
if [ -d "$prefix" ]; then
    prefix=$(CDPATH= cd -- "$prefix" && pwd)
else
    mkdir -p "$prefix" || die "cannot create $prefix"
    prefix=$(CDPATH= cd -- "$prefix" && pwd)
    root_created=1
fi
root="$prefix"
libdir="$root/lib/man"
bindir="$root/bin"
manifest="$libdir/install-manifest.json"
package_manifest="$libdir/manifest.json"

# ---------------------------------------------------------------- uninstall

# Print "kind<TAB>path" for manifest files (one entry per line in the JSON).
manifest_files() {
    sed -n 's/^[[:space:]]*{"path": "\([^"]*\)", "sha256": "[^"]*", "kind": "\([^"]*\)"}.*$/\2\t\1/p' "$1"
}

# Print "kind<TAB>path<TAB>sha256" for manifest files (for hash verification).
manifest_files_sha() {
    sed -n 's/^[[:space:]]*{"path": "\([^"]*\)", "sha256": "\([^"]*\)", "kind": "\([^"]*\)"}.*$/\3\t\1\t\2/p' "$1"
}

# Print one dir per line (from the `"dirs"` array block).
manifest_dirs() {
    sed -n '/"dirs": \[/,/^[[:space:]]*\],\{0,1\}[[:space:]]*$/p' "$1" \
        | sed -n 's/^[[:space:]]*"\([^"]*\)",\{0,1\}[[:space:]]*$/\1/p'
}

# Print "marker<TAB>profile-path" for recorded profile edits.
manifest_profiles() {
    sed -n 's/^[[:space:]]*{"path": "\([^"]*\)", "marker": "\([^"]*\)"}.*$/\2\t\1/p' "$1"
}

remove_marker_block() {
    profile=$1
    [ -f "$profile" ] || return 0
    tmp="$profile.man-tmp.$$"
    begin="# >>> $marker >>>"
    end="# <<< $marker <<<"
    awk -v begin="$begin" -v end="$end" '
        $0 == begin { skip = 1; next }
        $0 == end   { skip = 0; next }
        !skip       { print }
    ' "$profile" > "$tmp" && mv "$tmp" "$profile"
}

# Remove exactly what the manifest lists. Returns 0 even when things are already gone
# (repeatable). Refuses paths that escape the root; warnings do not abort.
do_uninstall() {
    m=$1
    [ -f "$m" ] || return 0

    created_root=0
    if sed -n 's/.*"created_root": \(true\|false\).*/\1/p' "$m" | grep -q '^true$'; then
        created_root=1
    fi

    dirs_file=$(mktemp 2>/dev/null || mktemp -t man-dirs)
    # Snapshot the manifest-listed dirs BEFORE deleting the manifest (deepest first).
    manifest_dirs "$m" | awk '{ print length($0) "\t" $0 }' | sort -rn | cut -f2- > "$dirs_file"

    # 1) profile marker blocks (only the ones we recorded)
    manifest_profiles "$m" | while IFS="$tab" read -r _mk pf; do
        [ -n "$pf" ] || continue
        case "$pf" in
            /*) ;;
            *) warn "skip profile edit with non-absolute path: $pf"; continue ;;
        esac
        remove_marker_block "$pf"
    done

    # 2) files / symlinks (rm -f never follows a symlink; it removes the link itself)
    manifest_files "$m" | while IFS="$tab" read -r kind p; do
        [ -n "$p" ] || continue
        if ! safe_rel "$p"; then
            warn "refusing unsafe manifest path: $p"
            continue
        fi
        full="$root/$p"
        case "$full" in
            "$root"/*) ;;
            *) warn "refusing path outside install root: $full"; continue ;;
        esac
        [ "$kind" = "dir" ] && continue
        rm -f "$full" 2>/dev/null || warn "could not remove: $full"
    done

    # 3) manifest last (spec s3.9.4.1)
    rm -f "$m" 2>/dev/null || warn "could not remove: $m"

    # 4) dirs from the snapshot, deepest first (rmdir only succeeds when empty ->
    #    a directory that still holds user files stays, and is left alone).
    while IFS= read -r d; do
        [ -n "$d" ] || continue
        safe_rel "$d" || { warn "refusing unsafe manifest dir: $d"; continue; }
        full="$root/$d"
        case "$full" in "$root"/*) ;; *) continue ;; esac
        rmdir "$full" 2>/dev/null || true
    done < "$dirs_file"
    rm -f "$dirs_file" 2>/dev/null || true
    if [ "$created_root" = "1" ]; then
        rmdir "$root" 2>/dev/null || true
    fi
    return 0
}

if [ "$uninstall" = "1" ]; then
    if [ ! -f "$manifest" ]; then
        partial=0
        if [ -e "$libdir/bin/lanc" ] || [ -e "$bindir/lanc" ] || [ -f "$libdir/manifest.json" ] || [ -d "$libdir/bin" ] || [ -d "$libdir/lib" ] || [ -d "$libdir/targets" ]; then
            partial=1
        fi
        if [ "$partial" = "1" ]; then
            if [ "$force" = "1" ]; then
                # FI-FIND-02 (2026-12-23): explicit forced cleanup of a partial/unknown install
                # (e.g. a fresh install interrupted by ENOSPC or a hard kill -> no manifest).
                # Removes ONLY product paths; user files outside them are kept.
                echo "forced cleanup: no $manifest (partial/unknown install); removing:" >&2
                echo "  $libdir (recursively)" >&2
                echo "  $bindir/lanc" >&2
                rm -rf "$libdir" 2>/dev/null || die "cannot remove $libdir; remove it manually"
                rm -f "$bindir/lanc" 2>/dev/null || true
                rmdir "$root/lib" 2>/dev/null || true
                rmdir "$bindir" 2>/dev/null || true
                if [ -d "$libdir" ] || [ -e "$bindir/lanc" ]; then
                    die "forced cleanup incomplete; remove manually: $libdir and $bindir/lanc"
                fi
                echo "forced cleanup done: removed $libdir and $bindir/lanc (user files outside these paths kept)."
                exit 0
            fi
            die "no $manifest (partial install or pre-D61 install). Refusing to guess paths. Re-run with --uninstall --force (or --clean-partial) to remove the partial install ($libdir and $bindir/lanc), or remove manually."
        fi
        echo "nothing to uninstall"
        exit 0
    fi
    if ! grep -q '"product": "man-lang"' "$manifest" 2>/dev/null || ! grep -q '"files"' "$manifest" 2>/dev/null || ! grep -q '"install_root"' "$manifest" 2>/dev/null; then
        die "$manifest is corrupt or not a Man install manifest; refusing to guess or delete anything. Remove manually: $libdir and $bindir/lanc"
    fi
    do_uninstall "$manifest"
    echo "uninstalled: files listed in $manifest are gone (user files kept)."
    exit 0
fi

# ---------------------------------------------------------------- install

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root_pkg=$here

[ -f "$root_pkg/bin/lanc" ] || die "$root_pkg/bin/lanc not found -- run this from an unpacked package"
[ -f "$root_pkg/manifest.json" ] || die "$root_pkg/manifest.json missing -- the package is incomplete"

work=$(mktemp -d 2>/dev/null || mktemp -d -t man-install)
: > "$work/files.tsv"
: > "$work/dirs.tsv"
: > "$work/profiles.tsv"

backup_dir=""
install_done=0
upgrade=0
existing=0
install_started=0

rollback_upgrade() {
    [ -n "$backup_dir" ] || return 0
    [ -d "$backup_dir" ] || return 0
    echo "upgrade failed; rolling back to the previous install..." >&2
    fail_marker="$work/rollback-fail"
    rm -f "$fail_marker" 2>/dev/null || true
    # 1) remove files/symlinks copied by this failed attempt
    if [ -f "$work/files.tsv" ]; then
        while IFS="$tab" read -r kind rel sha; do
            [ -n "$rel" ] || continue
            case "$rel" in lib/man/install-manifest.json) continue ;; esac
            safe_rel "$rel" || continue
            rm -f "$root/$rel" 2>/dev/null || true
        done < "$work/files.tsv"
    fi
    # 2) remove directories created by this attempt (deepest first; rmdir only when empty)
    if [ -f "$work/dirs.tsv" ]; then
        awk '{ print length($0) "\t" $0 }' "$work/dirs.tsv" | sort -rn | cut -f2- | while IFS= read -r d; do
            [ -n "$d" ] || continue
            safe_rel "$d" || continue
            rmdir "$root/$d" 2>/dev/null || true
        done
    fi
    # 3) restore old files (from the backup) and the old manifest
    if [ -d "$backup_dir/files" ]; then
        ( cd "$backup_dir/files" && find . \( -type f -o -type l \) -print ) | sed 's#^\./##' > "$work/restore-list.txt"
        while IFS= read -r f; do
            [ -n "$f" ] || continue
            dst="$root/$f"
            mkdir -p "$(dirname "$dst")" 2>/dev/null || { echo x > "$fail_marker"; continue; }
            cp -P "$backup_dir/files/$f" "$dst" 2>/dev/null || echo x > "$fail_marker"
        done < "$work/restore-list.txt"
    fi
    cp "$backup_dir/install-manifest.json" "$manifest" 2>/dev/null || echo x > "$fail_marker"
    # 4) restore profile marker blocks the old install had recorded (idempotent)
    manifest_profiles "$backup_dir/install-manifest.json" 2>/dev/null | while IFS="$tab" read -r _mk pf; do
        [ -n "$pf" ] || continue
        case "$pf" in /*) ;; *) continue ;; esac
        if [ -f "$pf" ] && ! grep -qxF "# >>> $marker >>>" "$pf" 2>/dev/null; then
            printf '# >>> %s >>>\n' "$marker" >> "$pf"
            printf 'export PATH="%s:$PATH"\n' "$bindir" >> "$pf"
            printf '# <<< %s <<<\n' "$marker" >> "$pf"
        fi
    done
    # FI-FIND-01: verify the restored tree against the old manifest before declaring success
    # (a corrupt old payload / failed copy must not be reported as a successful rollback).
    if [ ! -f "$fail_marker" ]; then
        rv=$(verify_tree_against_manifest "$backup_dir/install-manifest.json")
        if [ "$rv" != "0" ]; then
            echo "rollback: restored tree verification failed ($rv problem(s))" >&2
            echo x > "$fail_marker"
        fi
    fi
    if [ ! -f "$fail_marker" ]; then
        echo "rollback: previous install restored" >&2
        rm -rf "$backup_dir" 2>/dev/null || true
    else
        echo "rollback: AUTOMATIC RESTORE FAILED; previous files kept at $backup_dir" >&2
    fi
}

# FI-FIND-02 (2026-12-23): fresh-install failure cleanup. A failed FRESH install must not leave
# a half-installed tree without a manifest (the old behaviour: ENOSPC -> rc1 + half install that
# --uninstall/--force refused). Removes only product paths created by this attempt; user files
# outside them stay. If cleanup itself cannot complete, says so and points at --uninstall --force.
cleanup_fresh() {
    echo "install failed; cleaning up partial fresh install..." >&2
    if [ -f "$work/profiles.tsv" ]; then
        while IFS="$tab" read -r _mk pf; do
            [ -n "$pf" ] || continue
            case "$pf" in /*) remove_marker_block "$pf" ;; esac
        done < "$work/profiles.tsv"
    fi
    if [ -d "$libdir" ]; then
        rm -rf "$libdir" 2>/dev/null || warn "cleanup: could not fully remove $libdir"
    fi
    if [ -e "$bindir/lanc" ] || [ -L "$bindir/lanc" ]; then
        rm -f "$bindir/lanc" 2>/dev/null || warn "cleanup: could not remove $bindir/lanc"
    fi
    if [ -f "$work/dirs.tsv" ]; then
        awk '{ print length($0) "\t" $0 }' "$work/dirs.tsv" | sort -rn | cut -f2- | while IFS= read -r d; do
            [ -n "$d" ] || continue
            safe_rel "$d" || continue
            rmdir "$root/$d" 2>/dev/null || true
        done
    fi
    if [ "$root_created" = "1" ]; then
        rmdir "$root" 2>/dev/null || true
    fi
    if [ -d "$libdir" ] || [ -e "$bindir/lanc" ]; then
        echo "cleanup: PARTIAL install remains; re-run: install.sh --uninstall --force --prefix \"$root\"" >&2
    else
        echo "cleanup: partial fresh install removed (user files kept)" >&2
    fi
}

on_exit() {
    rc=$?
    trap - EXIT INT TERM
    if [ "$install_done" != "1" ]; then
        if [ "$upgrade" = "1" ] && [ -n "$backup_dir" ] && [ "$install_started" = "1" ]; then
            rollback_upgrade
        elif [ "$existing" = "0" ]; then
            if [ "$install_started" = "1" ]; then
                cleanup_fresh
            elif [ "$root_created" = "1" ]; then
                rmdir "$root" 2>/dev/null || true
            fi
        fi
    fi
    if [ -f "$work/rollback-fail" ]; then
        # FI-D01: automatic restore failed -> keep the backup so the user can recover; the
        # rollback message already prints its path.
        echo "upgrade: automatic restore failed; backup kept at $backup_dir (do not delete until recovered)" >&2
    else
        rm -rf "$work" 2>/dev/null || true
    fi
    exit "$rc"
}
trap on_exit EXIT INT TERM

# Detect an existing install first (checks only; nothing is modified yet).
if [ -d "$libdir" ] || [ -e "$bindir/lanc" ]; then
    existing=1
    # D180: running a newer installer against a valid old install performs the update
    # automatically (uninstall old -> verify cleared -> install new); no --force needed.
    # --force remains a compatibility alias; --update is the explicit entry.
    if [ ! -f "$manifest" ]; then
        die "existing install has no install-manifest.json; refusing to guess. Re-run with --uninstall --force to clean a partial install, or remove manually: $libdir and $bindir/lanc"
    fi
    # F-02 (2026-12-22): refuse to act on a corrupt / non-Man installed manifest.
    if ! grep -q '"product": "man-lang"' "$manifest" 2>/dev/null || ! grep -q '"files"' "$manifest" 2>/dev/null || ! grep -q '"install_root"' "$manifest" 2>/dev/null; then
        die "$manifest is corrupt or not a Man install manifest; refusing to guess or delete anything. Remove manually: $libdir and $bindir/lanc"
    fi
fi
if [ "$update" = "1" ] && [ "$existing" != "1" ]; then
    die "--update: no existing install at $prefix to update (run without --update for a fresh install)"
fi

# FI-FIND-01 (2026-12-23): validate the incoming payload BEFORE backup/uninstall/copy.
# Corrupt/truncated/unvalidated packages are rejected fail-closed; existing install untouched.
verify_package_payload

if [ "$existing" = "1" ]; then
    # F-02/F-03 (2026-12-22): transactional upgrade. Back up the old manifest + listed files
    # first; if removing the old install or copying the new payload fails (conflict / permission /
    # IO), the EXIT trap rolls back to the backup, so a failed upgrade never leaves the user
    # without the previous working install. (Hard power loss is still not journaled.)
    upgrade=1
    backup_dir="$work/upgrade-backup"
    mkdir -p "$backup_dir/files" || die "cannot create backup dir $backup_dir"
    cp "$manifest" "$backup_dir/install-manifest.json" || die "cannot back up $manifest; upgrade aborted, nothing changed"
    manifest_files "$manifest" > "$backup_dir/list.tsv" 2>/dev/null || true
    while IFS="$tab" read -r kind p; do
        [ -n "$p" ] || continue
        case "$kind" in file|symlink) ;; *) continue ;; esac
        safe_rel "$p" || { warn "skip unsafe manifest path in backup: $p"; continue; }
        src="$root/$p"
        if [ -e "$src" ] || [ -L "$src" ]; then
            dst="$backup_dir/files/$p"
            mkdir -p "$(dirname "$dst")" || die "cannot back up $p; upgrade aborted, nothing changed"
            cp -P "$src" "$dst" || die "cannot back up $p; upgrade aborted, nothing changed"
            printf '%s\n' "$p" >> "$backup_dir/backed-up.txt"
        fi
    done < "$backup_dir/list.tsv"
    manifest_profiles "$manifest" > "$backup_dir/profiles.tsv" 2>/dev/null || true
    echo "update: backed up previous install ($(wc -l < "$backup_dir/backed-up.txt" 2>/dev/null || echo 0) files); uninstalling the old version first (D180)"
    install_started=1
    do_uninstall "$manifest"

    # D180: confirm the old install items are cleared BEFORE installing the new version.
    # (Old manifest-listed files/symlinks, product entry points, profile marker blocks.)
    old_res=""
    [ -f "$manifest" ] && old_res="$old_res manifest"
    { [ -e "$bindir/lanc" ] || [ -L "$bindir/lanc" ]; } && old_res="$old_res bin/lanc"
    { [ -e "$libdir/bin/lanc" ] || [ -L "$libdir/bin/lanc" ]; } && old_res="$old_res lib/man/bin/lanc"
    [ -f "$libdir/manifest.json" ] && old_res="$old_res lib/man/manifest.json"
    while IFS="$tab" read -r kind p; do
        [ -n "$p" ] || continue
        case "$kind" in file|symlink) ;; *) continue ;; esac
        safe_rel "$p" || continue
        if [ -e "$root/$p" ] || [ -L "$root/$p" ]; then
            old_res="$old_res $p"
        fi
    done < "$backup_dir/list.tsv"
    while IFS="$tab" read -r _mk pf; do
        [ -n "$pf" ] || continue
        case "$pf" in /*) ;; *) continue ;; esac
        if [ -f "$pf" ] && grep -qxF "# >>> $marker >>>" "$pf" 2>/dev/null; then
            old_res="$old_res profile-marker:$pf"
        fi
    done < "$backup_dir/profiles.tsv"
    if [ -n "$old_res" ]; then
        echo "update: old install was not fully removed:$old_res" >&2
        die "old uninstall failed/incomplete; refusing to install the new version (previous install will be restored from backup)"
    fi
    echo "update: old install uninstalled and verified cleared; installing the new version"
fi


record_dir() {
    d=$1
    [ "$d" = "$root" ] && return 0
    case "$d" in "$root"/*) ;; *) return 0 ;; esac
    rel=${d#"$root"/}
    grep -qxF "$rel" "$work/dirs.tsv" 2>/dev/null && return 0
    printf '%s\n' "$rel" >> "$work/dirs.tsv"
}

# mkdir -p, recording each directory component that did not exist before.
record_mkdir() {
    target=$1
    cur=""
    oldIFS=$IFS
    IFS=/
    for part in $target; do
        [ -n "$part" ] || continue
        cur="$cur/$part"
        if [ ! -d "$cur" ]; then
            mkdir "$cur" 2>/dev/null || die "cannot create $cur"
            record_dir "$cur"
        fi
    done
    IFS=$oldIFS
}

record_file() {
    kind=$1
    src=$2
    dst=$3
    rel=${dst#"$root"/}
    sha=$(sha256_of "$src")
    printf '%s\t%s\t%s\n' "$kind" "$rel" "$sha" >> "$work/files.tsv"
}

install_started=1
record_mkdir "$libdir/bin"
if [ ! -d "$bindir" ]; then
    mkdir "$bindir" 2>/dev/null || die "cannot create $bindir"
    record_dir "$bindir"
fi

cp "$root_pkg/bin/lanc" "$libdir/bin/lanc"
chmod 755 "$libdir/bin/lanc" 2>/dev/null || true
record_file file "$root_pkg/bin/lanc" "$libdir/bin/lanc"

for f in README.md mans.toml manifest.json LICENSE sbom.spdx.json; do
    if [ -f "$root_pkg/$f" ]; then
        cp "$root_pkg/$f" "$libdir/$f"
        record_file file "$root_pkg/$f" "$libdir/$f"
    fi
done

if [ -d "$root_pkg/targets" ]; then
    cp -R "$root_pkg/targets" "$libdir/targets"
    # Record every directory and file under targets/ so uninstall leaves no empty skeleton.
    if command -v find >/dev/null 2>&1; then
        find "$libdir/targets" -type d | while IFS= read -r d; do record_dir "$d"; done
        find "$libdir/targets" -type f | while IFS= read -r f; do
            record_file file "$f" "$f"
        done
    fi
fi

# F-03/F-02 (2026-12-22): D53 full packages bundle the private LLVM/LLD under lib/man/llvm/.
# The installed lanc looks for it exe-relative ($libdir/lib/man/llvm/bin). Copy the whole
# lib/ tree; without this a full .tar.gz install silently fell back to a system LLVM (or
# failed) and `doctor` reported D4/D16 errors (observed in WSL with a clean env: installed
# lanc showed LLVM 21.1.8 + 1 error/1 warning, while the package dir itself showed 23.1.7/0+0).
if [ -d "$root_pkg/lib" ]; then
    cp -R "$root_pkg/lib" "$libdir/lib"
    # Record every directory / file / symlink under lib/ so uninstall leaves no residue.
    if command -v find >/dev/null 2>&1; then
        find "$libdir/lib" -type d | while IFS= read -r d; do record_dir "$d"; done
        find "$libdir/lib" -type f | while IFS= read -r f; do
            record_file file "$f" "$f"
        done
        find "$libdir/lib" -type l | while IFS= read -r f; do
            record_file symlink "$f" "$f"
        done
    fi
fi

# F-03/F-02 (2026-12-22): copy any OTHER package root files (e.g. mans.lock, man-env.sh) and
# non-bin/targets/lib directories, so the installed tree matches the package manifest (D16).
# Fixed-list copy left mans.lock/man-env.sh behind -> installed `doctor` reported
# "[FAIL] D16 ... man-env.sh (文件不见了)、mans.lock (文件不见了)" (observed in WSL).
for entry in "$root_pkg"/*; do
    [ -f "$entry" ] || continue
    base=$(basename "$entry")
    case "$base" in
        README.md|mans.toml|manifest.json|LICENSE|sbom.spdx.json|install.sh) continue ;;
    esac
    cp "$entry" "$libdir/$base"
    record_file file "$entry" "$libdir/$base"
done
for entry in "$root_pkg"/*; do
    [ -d "$entry" ] || continue
    base=$(basename "$entry")
    case "$base" in
        bin|targets|lib) continue ;;
    esac
    cp -R "$entry" "$libdir/$base"
    if command -v find >/dev/null 2>&1; then
        find "$libdir/$base" -type d | while IFS= read -r d; do record_dir "$d"; done
        find "$libdir/$base" -type f | while IFS= read -r f; do record_file file "$f" "$f"; done
    fi
done

# bin/lanc: symlink when possible, otherwise a copy (both recorded).
if ln -sf "$libdir/bin/lanc" "$bindir/lanc" 2>/dev/null; then
    record_file symlink "$libdir/bin/lanc" "$bindir/lanc"
else
    cp "$libdir/bin/lanc" "$bindir/lanc"
    chmod 755 "$bindir/lanc" 2>/dev/null || true
    record_file file "$root_pkg/bin/lanc" "$bindir/lanc"
fi

# --modify-path: only an explicit request edits a profile, and only a marked block.
if [ "$modify_path" = "1" ]; then
    profile=""
    if [ -n "${SHELL:-}" ]; then
        case "$SHELL" in
            *zsh) [ -f "$HOME/.zshrc" ] && profile="$HOME/.zshrc" ;;
            *bash) [ -f "$HOME/.bashrc" ] && profile="$HOME/.bashrc" ;;
        esac
    fi
    if [ -z "$profile" ]; then
        for cand in "$HOME/.bashrc" "$HOME/.zshrc" "$HOME/.profile"; do
            if [ -f "$cand" ]; then profile=$cand; break; fi
        done
    fi
    [ -n "$profile" ] || profile="$HOME/.profile"

    if ! grep -qxF "# >>> $marker >>>" "$profile" 2>/dev/null; then
        # Keep the file newline-terminated before appending the block.
        if [ -s "$profile" ] && [ "$(tail -c 1 "$profile" | wc -l)" = "0" ]; then
            printf '\n' >> "$profile"
        fi
        {
            printf '# >>> %s >>>\n' "$marker"
            printf 'export PATH="%s:$PATH"\n' "$bindir"
            printf '# <<< %s <<<\n' "$marker"
        } >> "$profile"
    fi
    printf '%s\t%s\n' "$marker" "$profile" >> "$work/profiles.tsv"
fi

# D180: an update preserves the old install's --modify-path choice.  The old marker block
# was removed by the old uninstall; re-add the same marked block to the previously recorded
# profile(s) when the update is not invoked with --modify-path (installer config, not a user
# file; user-created profile content is never touched).  Uninstall still removes only the
# marked block.
if [ "$upgrade" = "1" ] && [ -f "$backup_dir/profiles.tsv" ]; then
    while IFS="$tab" read -r _mk pf; do
        [ -n "$pf" ] || continue
        case "$pf" in /*) ;; *) continue ;; esac
        if [ -f "$pf" ] && ! grep -qxF "# >>> $marker >>>" "$pf" 2>/dev/null; then
            if [ -s "$pf" ] && [ "$(tail -c 1 "$pf" | wc -l)" = "0" ]; then
                printf '\n' >> "$pf"
            fi
            {
                printf '# >>> %s >>>\n' "$marker"
                printf 'export PATH="%s:$PATH"\n' "$bindir"
                printf '# <<< %s <<<\n' "$marker"
            } >> "$pf"
            echo "update: preserved previous --modify-path block in $pf"
        fi
        grep -qF "$pf" "$work/profiles.tsv" 2>/dev/null || printf '%s\t%s\n' "$marker" "$pf" >> "$work/profiles.tsv"
    done < "$backup_dir/profiles.tsv"
fi

# ---- post-install verification (FI-FIND-01) --------------------------------
# 1) every copied file matches the sha256 recorded from the (already validated) source;
# 2) the installed compiler actually runs (`lanc --version` prints and exits 0).
# On failure: upgrade -> rollback to backup (verified); fresh -> partial install cleaned up.
if ! verify_installed_tree; then
    die "post-install verification failed; refusing to declare a corrupt install (upgrade: rolling back / fresh: cleaning up)"
fi

# ---- install-manifest.json (D61: the only uninstall whitelist) --------------

{
    printf '{\n'
    printf '  "schema": %s,\n' "$schema"
    printf '  "product": "%s",\n' "$product"
    printf '  "version": "%s",\n' "$(json_escape "$(version_of "$root_pkg/manifest.json")")"
    printf '  "install_root": "%s",\n' "$(json_escape "$root")"
    if [ "$root_created" = "1" ]; then
        printf '  "created_root": true,\n'
    else
        printf '  "created_root": false,\n'
    fi
    printf '  "files": [\n'
    first=1
    while IFS="$tab" read -r kind rel sha; do
        [ -n "$rel" ] || continue
        if [ "$first" = "1" ]; then first=0; else printf ',\n'; fi
        printf '    {"path": "%s", "sha256": "%s", "kind": "%s"}' \
            "$(json_escape "$rel")" "$sha" "$kind"
    done < "$work/files.tsv"
    printf '\n  ],\n'
    printf '  "dirs": [\n'
    first=1
    while IFS= read -r d; do
        [ -n "$d" ] || continue
        if [ "$first" = "1" ]; then first=0; else printf ',\n'; fi
        printf '    "%s"' "$(json_escape "$d")"
    done < "$work/dirs.tsv"
    printf '\n  ],\n'
    printf '  "path_entries": [],\n'
    printf '  "env": [],\n'
    printf '  "registry": [],\n'
    printf '  "shortcuts": [],\n'
    printf '  "associations": [],\n'
    printf '  "cache_roots": [],\n'
    printf '  "uninstaller": "",\n'
    printf '  "profile_edits": [\n'
    first=1
    while IFS="$tab" read -r mk pf; do
        [ -n "$pf" ] || continue
        if [ "$first" = "1" ]; then first=0; else printf ',\n'; fi
        printf '    {"path": "%s", "marker": "%s"}' "$(json_escape "$pf")" "$mk"
    done < "$work/profiles.tsv"
    printf '\n  ]\n'
    printf '}\n'
} > "$manifest.tmp"
mv "$manifest.tmp" "$manifest"
install_done=1

# ---- report ----------------------------------------------------------------
if [ "$upgrade" = "1" ]; then
    echo "update: previous version uninstalled and verified cleared before installing this version (D180)."
fi
echo "installed:"
echo "  $libdir/bin/lanc"
echo "  $bindir/lanc -> $libdir/bin/lanc"
echo "  $manifest"
echo ""
if command -v lanc >/dev/null 2>&1; then
    echo "self-check:"
    lanc doctor || true
else
    if [ "$modify_path" = "1" ]; then
        echo "PATH: added a marked block to $profile -- open a new shell."
    else
        echo "add this to your shell profile (we did NOT edit it for you):"
        echo "  export PATH=\"$bindir:\$PATH\""
    fi
    echo ""
    echo "then:  lanc doctor"
fi
