#!/usr/bin/env python3
"""make-deb.py - build a Debian (.deb) package for the Man toolchain.

A .deb is an `ar` archive with exactly three members, in order:
    debian-binary   b"2.0\n"
    control.tar.gz  ./control
    data.tar.gz     payload

Two payload modes:

* slim (default, developer package, NOT a release asset): ./usr/bin/lanc + docs.
  clang/ld.lld are runtime dependencies taken from the system (system LLVM
  required).  Slim has no manifest/SBOM; release deb is always --full-tree.
* full (--full-tree <stage>, D53 default): a self-contained toolchain.
      ./usr/bin/lanc                              launcher (sets LD_LIBRARY_PATH)
      ./usr/lib/man-lang/bin/lanc                 the compiler driver
      ./usr/lib/man-lang/lib/man/llvm/bin/*       private clang/ld.lld/llvm-*
      ./usr/lib/man-lang/lib/man/llvm/lib/*.so*   bundled non-system shared libs
      ./usr/lib/man-lang/{README.md,mans.toml,mans.lock,LICENSE,manifest.json,man-env.sh,sbom.spdx.json}
      ./usr/share/doc/man-lang/README.md, ./usr/share/man-lang/{mans.toml,LICENSE,sbom.spdx.json}
  lanc resolves tools exe-relative (<exe>/../lib/man/llvm/bin), so the launcher
  simply execs /usr/lib/man-lang/bin/lanc with LD_LIBRARY_PATH pointing at the
  bundled libs. The host libc/CRT is used (sysroot gap documented in manifest).

481 (2026-12-22, F-01/IR-22): the full deb carries sbom.spdx.json (SPDX-2.3,
LicenseRef-MITNC-1.0) in /usr/lib/man-lang plus a compatibility copy in
/usr/share/man-lang, same as /usr/lib/man-lang/LICENSE.  The stage is validated
fail-closed before building (manifest/SBOM/LICENSE/commit/llvm consistency) and
the written data.tar.gz is re-checked by an independent read path below.

Why Python: this machine has no dpkg-deb, and Windows bsdtar records every file
as 0777/0666 (no real Unix modes). Python's tarfile lets us write exact modes
(0755 for executables, 0644 for docs/libs), uid/gid 0 and deterministic mtimes,
and a hand-written `ar` writer avoids GNU ar symbol-table members (a leading "/"
member confuses dpkg-deb).

Usage:
    python dist/linux/make-deb.py                     # slim; uses target/x86_64-unknown-linux-musl/release/lanc
    python dist/linux/make-deb.py --lanc path --version 0.1.0 --arch amd64 --out dist/out
    python dist/linux/make-deb.py --full-tree dist/out/stage-full --version 0.1.0 --out dist/out
"""
import argparse
import gzip
import hashlib
import io
import json
import os
import sys
import tarfile
import time

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
HERE = os.path.dirname(os.path.abspath(__file__))
if HERE not in sys.path:
    sys.path.insert(0, HERE)
import package_meta  # noqa: E402

FIXED_MTIME = int(os.environ.get("SOURCE_DATE_EPOCH", "1734000000"))  # 2024-12-12, deterministic

LAUNCHER = """#!/bin/sh
# Man full toolchain launcher (D53). The self-contained toolchain lives under
# /usr/lib/man-lang; bundled LLVM/LLD libraries are not on the system paths.
MAN_LANG_ROOT=/usr/lib/man-lang
LD_LIBRARY_PATH="${MAN_LANG_ROOT}/lib/man/llvm/lib${LD_LIBRARY_PATH:+:${LD_LIBRARY_PATH}}"
export LD_LIBRARY_PATH
exec "${MAN_LANG_ROOT}/bin/lanc" "$@"
"""


def tar_bytes(entries):
    """entries: list of (arcname, mode, data-or-None). Returns gzip'd tar bytes."""
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode="w", format=tarfile.GNU_FORMAT) as tf:
        # directory members first, deterministic order
        seen = set()
        for arc, mode, data in entries:
            parts = arc.split("/")[:-1] if data is not None else arc.split("/")
            for i in range(1, len(parts) + 1):
                d = "/".join(parts[:i]) + "/"
                if d in seen:
                    continue
                seen.add(d)
                ti = tarfile.TarInfo(d)
                ti.type = tarfile.DIRTYPE
                ti.mode = 0o755
                ti.uid = ti.gid = 0
                ti.mtime = FIXED_MTIME
                tf.addfile(ti)
            if data is None:
                continue
            ti = tarfile.TarInfo(arc)
            ti.size = len(data)
            ti.mode = mode
            ti.uid = ti.gid = 0
            ti.mtime = FIXED_MTIME
            tf.addfile(ti, io.BytesIO(data))
    return gzip.compress(raw.getvalue(), 9, mtime=0)


def ar_member(name, data):
    if len(name) > 16:
        raise SystemExit("ar member name too long: " + name)
    hdr = (name.ljust(16) + str(FIXED_MTIME).ljust(12) + "0".ljust(6) + "0".ljust(6)
           + "100644".ljust(8) + str(len(data)).ljust(10) + "`\n").encode("ascii")
    assert len(hdr) == 60, len(hdr)
    out = hdr + data
    if len(data) % 2:
        out += b"\n"
    return out


def read_file(path):
    with open(path, "rb") as f:
        return f.read()


def walk_files(root):
    """Sorted POSIX relative paths of all regular files under root."""
    out = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames.sort()
        for fn in sorted(filenames):
            full = os.path.join(dirpath, fn)
            if not os.path.isfile(full):
                continue
            rel = os.path.relpath(full, root).replace(os.sep, "/")
            out.append(rel)
    return out


def full_data_entries(tree):
    """Build the data.tar entries for the self-contained (D53 full) layout."""
    req = ["bin/lanc", "lib/man/llvm/bin/clang", "lib/man/llvm/bin/ld.lld",
           "lib/man/llvm/bin/llvm-as", "manifest.json", "LICENSE", "sbom.spdx.json"]
    for r in req:
        if not os.path.isfile(os.path.join(tree, r)):
            raise SystemExit("full stage missing required file: %s (tree=%s; run package-full.sh)" % (r, tree))
    if not os.path.isdir(os.path.join(tree, "lib/man/llvm/lib")):
        raise SystemExit("full stage missing lib/man/llvm/lib (tree=%s)" % tree)

    # F-01/IR-22 fail-closed: manifest/SBOM/LICENSE/commit/llvm must agree before
    # we package anything (a stage without sbom.spdx.json cannot become a deb).
    findings, _info = package_meta.validate_stage_tree(tree)
    if findings:
        raise SystemExit("full stage metadata is inconsistent (F-01/SBOM): " + "; ".join(findings))

    entries = [("./usr/bin/lanc", 0o755, LAUNCHER.encode("utf-8"))]
    for rel in walk_files(tree):
        if rel.startswith("lib/man/llvm/"):
            arc = "./usr/lib/man-lang/" + rel
            mode = 0o755 if rel.startswith("lib/man/llvm/bin/") else 0o644
            entries.append((arc, mode, read_file(os.path.join(tree, rel))))
        elif rel in ("bin/lanc", "README.md", "mans.toml", "mans.lock", "LICENSE",
                     "manifest.json", "man-env.sh", "sbom.spdx.json"):
            arc = "./usr/lib/man-lang/" + rel
            mode = 0o755 if rel in ("bin/lanc", "man-env.sh") else 0o644
            entries.append((arc, mode, read_file(os.path.join(tree, rel))))
    # Compatibility copies for distro-style paths.
    for src, dst in (("README.md", "./usr/share/doc/man-lang/README.md"),
                     ("mans.toml", "./usr/share/man-lang/mans.toml"),
                     ("LICENSE", "./usr/share/man-lang/LICENSE"),
                     ("sbom.spdx.json", "./usr/share/man-lang/sbom.spdx.json")):
        p = os.path.join(tree, src)
        if os.path.isfile(p):
            entries.append((dst, 0o644, read_file(p)))
    return entries


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--lanc", default=os.path.join(REPO, "target", "x86_64-unknown-linux-musl", "release", "lanc"))
    ap.add_argument("--full-tree", default="", help="stage-full dir; build the self-contained (D53) deb")
    ap.add_argument("--version", default="0.1.0")
    ap.add_argument("--arch", default="amd64")
    ap.add_argument("--out", default=os.path.join(REPO, "dist", "out"))
    ap.add_argument("--maintainer", default="Man Project <dev@localhost>")
    a = ap.parse_args()

    full = bool(a.full_tree)
    if full:
        data_entries = full_data_entries(a.full_tree)
        stage_manifest, _merr = package_meta.read_json(os.path.join(a.full_tree, "manifest.json"))
        stage_sbom_bytes = read_file(os.path.join(a.full_tree, "sbom.spdx.json"))
        stage_license = read_file(os.path.join(a.full_tree, "LICENSE"))
        total = sum(len(d) for _, _, d in data_entries)
        installed_kb = total // 1024 + 1
        control = (
            "Package: man-lang\n"
            "Version: %s\n"
            "Architecture: %s\n"
            "Maintainer: %s\n"
            "Installed-Size: %d\n"
            "Depends: libc6\n"
            "Section: devel\n"
            "Priority: optional\n"
            "Description: Man language toolchain (full: lanc + private LLVM/LLD)\n"
            " Man is a systems language with an LLVM backend (L0-L7 v1).\n"
            " This is the full, self-contained package (D53): it bundles the lanc compiler\n"
            " driver, private LLVM/LLD tools and their non-system shared libraries under\n"
            " /usr/lib/man-lang, so no system LLVM/clang is required. /usr/bin/lanc is a\n"
            " launcher that sets LD_LIBRARY_PATH to the bundled libs. The host libc/CRT is\n"
            " used (sysroot gap, see /usr/lib/man-lang/manifest.json).\n"
            % (a.version, a.arch, a.maintainer, installed_kb)
        ).encode("utf-8")
    else:
        if not os.path.isfile(a.lanc):
            raise SystemExit("lanc not found: %s (build --target x86_64-unknown-linux-musl)" % a.lanc)
        lanc = read_file(a.lanc)
        readme = read_file(os.path.join(REPO, "README.md")) if os.path.isfile(os.path.join(REPO, "README.md")) else b""
        mans = read_file(os.path.join(REPO, "mans.toml")) if os.path.isfile(os.path.join(REPO, "mans.toml")) else b""
        lic = read_file(os.path.join(REPO, "LICENSE")) if os.path.isfile(os.path.join(REPO, "LICENSE")) else b""
        installed_kb = (len(lanc) + len(readme) + len(mans) + len(lic)) // 1024 + 1
        control = (
            "Package: man-lang\n"
            "Version: %s\n"
            "Architecture: %s\n"
            "Maintainer: %s\n"
            "Installed-Size: %d\n"
            "Section: devel\n"
            "Priority: optional\n"
            "Description: Man language toolchain (lanc compiler)\n"
            " Man is a systems language with an LLVM backend (L0-L7 v1).\n"
            " This is the slim developer package: it installs the lanc compiler driver\n"
            " only; clang and ld.lld are runtime dependencies used by 'lanc build'.\n"
            " For a self-contained install use the full tar or the full .deb.\n"
            % (a.version, a.arch, a.maintainer, installed_kb)
        ).encode("utf-8")

        data_entries = [("./usr/bin/lanc", 0o755, lanc)]
        if mans:
            data_entries.append(("./usr/share/man-lang/mans.toml", 0o644, mans))
        if lic:
            data_entries.append(("./usr/share/man-lang/LICENSE", 0o644, lic))
        if readme:
            data_entries.append(("./usr/share/doc/man-lang/README.md", 0o644, readme))

    names = [e[0] for e in data_entries]
    if len(names) != len(set(names)):
        raise SystemExit("duplicate archive entries in data.tar")

    ctl_tgz = tar_bytes([("./control", 0o644, control)])
    data_tgz = tar_bytes(data_entries)
    ar = (b"!<arch>\n" + ar_member("debian-binary", b"2.0\n")
          + ar_member("control.tar.gz", ctl_tgz) + ar_member("data.tar.gz", data_tgz))

    os.makedirs(a.out, exist_ok=True)
    out = os.path.join(a.out, "man-lang_%s_%s.deb" % (a.version, a.arch))
    with open(out, "wb") as f:
        f.write(ar)

    # ---- verify what we just wrote (independent read path) ----
    blob = read_file(out)
    assert blob[:8] == b"!<arch>\n", "bad ar magic"
    members, pos = [], 8
    while pos + 60 <= len(blob):
        hdr = blob[pos:pos + 60]
        name = hdr[:16].decode("ascii").rstrip()
        size = int(hdr[48:58].decode("ascii").rstrip())
        members.append(name)
        data = blob[pos + 60: pos + 60 + size]
        pos += 60 + size + (size % 2)
        if name == "control.tar.gz":
            with tarfile.open(fileobj=io.BytesIO(gzip.decompress(data))) as tf:
                names = tf.getnames()
                assert any(n.endswith("control") for n in names), names
                ctl = tf.extractfile([m for m in tf.getmembers() if m.name.endswith("control")][0]).read()
                assert b"Package: man-lang" in ctl and b"Version: " + a.version.encode() in ctl
                if full:
                    assert b"Depends: libc6" in ctl, ctl
        if name == "data.tar.gz":
            with tarfile.open(fileobj=io.BytesIO(gzip.decompress(data))) as tf:
                m = {x.name: x for x in tf.getmembers()}
                entry = m.get("./usr/bin/lanc")
                assert entry is not None, sorted(m)
                assert entry.mode == 0o755, oct(entry.mode)
                if full:
                    assert tf.extractfile(entry).read() == LAUNCHER.encode("utf-8"), "launcher mismatch"
                    for req in ("./usr/lib/man-lang/bin/lanc",
                                "./usr/lib/man-lang/lib/man/llvm/bin/clang",
                                "./usr/lib/man-lang/lib/man/llvm/bin/ld.lld",
                                "./usr/lib/man-lang/manifest.json",
                                "./usr/lib/man-lang/LICENSE",
                                "./usr/lib/man-lang/sbom.spdx.json",
                                "./usr/share/man-lang/LICENSE",
                                "./usr/share/man-lang/sbom.spdx.json"):
                        e = m.get(req)
                        assert e is not None, "missing " + req
                        if req.endswith("/lanc") or req.endswith("/clang") or req.endswith("/ld.lld"):
                            assert e.mode == 0o755, (req, oct(e.mode))
                    # 481 (F-01/IR-22): independent read-path checks for SBOM/LICENSE/manifest.
                    lib_sbom = tf.extractfile(m["./usr/lib/man-lang/sbom.spdx.json"]).read()
                    share_sbom = tf.extractfile(m["./usr/share/man-lang/sbom.spdx.json"]).read()
                    assert lib_sbom == stage_sbom_bytes, "payload SBOM differs from stage sbom.spdx.json"
                    assert share_sbom == stage_sbom_bytes, "compat SBOM copy differs from stage sbom.spdx.json"
                    lib_lic = tf.extractfile(m["./usr/lib/man-lang/LICENSE"]).read()
                    share_lic = tf.extractfile(m["./usr/share/man-lang/LICENSE"]).read()
                    assert lib_lic == stage_license and share_lic == stage_license, "LICENSE copy differs from stage LICENSE"
                    data_manifest = json.loads(
                        tf.extractfile(m["./usr/lib/man-lang/manifest.json"]).read().decode("utf-8"))
                    assert data_manifest == stage_manifest, "payload manifest differs from stage manifest.json"
                    sbom_doc = json.loads(lib_sbom.decode("utf-8"))
                    assert sbom_doc.get("spdxVersion") == "SPDX-2.3", sbom_doc.get("spdxVersion")
                    pk = (sbom_doc.get("packages") or [{}])[0]
                    assert pk.get("licenseConcluded") == package_meta.LICENSE_SPDX, pk.get("licenseConcluded")
                    assert pk.get("licenseDeclared") == package_meta.LICENSE_SPDX, pk.get("licenseDeclared")
                    assert ("commit=" + str(stage_manifest.get("commit"))) in str(pk.get("comment", "")), pk.get("comment")
                    assert ("llvm=" + str(stage_manifest.get("llvm"))) in str(pk.get("comment", "")), pk.get("comment")
                    assert any(f.get("path") == "sbom.spdx.json" for f in data_manifest.get("files", [])), \
                        "manifest.files does not list sbom.spdx.json"
                    for f in data_manifest.get("files", []):
                        assert ("./usr/lib/man-lang/" + f["path"]) in m, "manifest file missing in deb: " + f["path"]
                    assert not any(".." in n for n in m), "unsafe entry in data.tar"
                else:
                    assert tf.extractfile(entry).read() == lanc
    assert members == ["debian-binary", "control.tar.gz", "data.tar.gz"], members

    sha = hashlib.sha256(blob).hexdigest()
    print("deb:", out)
    print("kind:", "full" if full else "slim")
    print("size:", len(blob), "sha256:", sha)
    print("entries:", len(data_entries))
    print("ar members:", " ".join(members))
    if full:
        print("sbom: sbom.spdx.json + LICENSE under /usr/lib/man-lang and /usr/share/man-lang")
    else:
        print("sbom: none (slim dev package; not a release asset)")
    print("STRUCT_OK")


if __name__ == "__main__":
    main()
