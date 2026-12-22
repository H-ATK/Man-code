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
#   ./install.sh                      # install to ~/.local (no sudo)
#   ./install.sh --prefix /usr/local  # may need sudo
#   ./install.sh --force              # upgrade: back up old install, remove old manifest-listed install, then install (auto-rollback on failure)
#   ./install.sh --modify-path        # also add a marked PATH block to your shell profile
#   ./install.sh --uninstall          # remove exactly what install-manifest.json lists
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
uninstall=0
modify_path=0

usage() {
    sed -n '2,26p' "$0"
    exit 0
}

while [ $# -gt 0 ]; do
    case "$1" in
        --prefix) [ $# -ge 2 ] || { echo "error: --prefix needs a directory" >&2; exit 2; }; prefix="$2"; shift 2 ;;
        --prefix=*) prefix="${1#--prefix=}"; shift ;;
        --force) force=1; shift ;;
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
        if [ -e "$libdir/bin/lanc" ] || [ -e "$bindir/lanc" ]; then
            die "no $manifest (pre-D61 install?). Refusing to guess paths. Remove manually: $libdir and $bindir/lanc"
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
if [ -d "$libdir" ] || [ -e "$bindir/lanc" ]; then
    if [ "$force" != "1" ]; then
        die "$libdir already exists (use --force to upgrade, --uninstall to remove)"
    fi
    if [ ! -f "$manifest" ]; then
        die "existing install has no install-manifest.json; refusing to guess. Remove manually: $libdir and $bindir/lanc"
    fi
    # F-02 (2026-12-22): refuse to act on a corrupt / non-Man installed manifest.
    if ! grep -q '"product": "man-lang"' "$manifest" 2>/dev/null || ! grep -q '"files"' "$manifest" 2>/dev/null || ! grep -q '"install_root"' "$manifest" 2>/dev/null; then
        die "$manifest is corrupt or not a Man install manifest; refusing to guess or delete anything. Remove manually: $libdir and $bindir/lanc"
    fi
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
    echo "upgrade: backed up previous install ($(wc -l < "$backup_dir/backed-up.txt" 2>/dev/null || echo 0) files); removing the previous manifest-listed install"
    do_uninstall "$manifest"
fi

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
    if [ ! -f "$fail_marker" ]; then
        echo "rollback: previous install restored" >&2
        rm -rf "$backup_dir" 2>/dev/null || true
    else
        echo "rollback: AUTOMATIC RESTORE FAILED; previous files kept at $backup_dir" >&2
    fi
}

on_exit() {
    rc=$?
    trap - EXIT INT TERM
    if [ "$install_done" != "1" ] && [ "$upgrade" = "1" ] && [ -n "$backup_dir" ]; then
        rollback_upgrade
    fi
    rm -rf "$work" 2>/dev/null || true
    exit "$rc"
}
trap on_exit EXIT INT TERM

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
