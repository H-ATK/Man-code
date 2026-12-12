#!/usr/bin/env python3
"""make-deb.py - build a Debian (.deb) package for the Man toolchain.

A .deb is an `ar` archive with exactly three members, in order:
    debian-binary   b"2.0\n"
    control.tar.gz  ./control
    data.tar.gz     ./usr/bin/lanc + ./usr/share/man-lang/* + ./usr/share/doc/man-lang/*

Why Python: this machine has no dpkg-deb, and Windows bsdtar records every file
as 0777/0666 (no real Unix modes). Python's tarfile lets us write exact modes
(0755 for lanc, 0644 for docs), uid/gid 0 and deterministic mtimes, and a
hand-written `ar` writer avoids GNU ar symbol-table members (a leading "/"
member confuses dpkg-deb).

Usage:
    python dist/linux/make-deb.py                     # uses target/x86_64-unknown-linux-musl/release/lanc
    python dist/linux/make-deb.py --lanc path --version 0.1.0 --arch amd64 --out dist/out
"""
import argparse
import gzip
import hashlib
import io
import os
import sys
import tarfile
import time

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
FIXED_MTIME = int(os.environ.get("SOURCE_DATE_EPOCH", "1734000000"))  # 2024-12-12, deterministic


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


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--lanc", default=os.path.join(REPO, "target", "x86_64-unknown-linux-musl", "release", "lanc"))
    ap.add_argument("--version", default="0.1.0")
    ap.add_argument("--arch", default="amd64")
    ap.add_argument("--out", default=os.path.join(REPO, "dist", "out"))
    ap.add_argument("--maintainer", default="Man Project <dev@localhost>")
    a = ap.parse_args()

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
        " This package installs the lanc compiler driver only; clang and ld.lld are\n"
        " runtime dependencies used by 'lanc build'.\n" % (a.version, a.arch, a.maintainer, installed_kb)
    ).encode("utf-8")

    data_entries = [("./usr/bin/lanc", 0o755, lanc)]
    if mans:
        data_entries.append(("./usr/share/man-lang/mans.toml", 0o644, mans))
    if lic:
        data_entries.append(("./usr/share/man-lang/LICENSE", 0o644, lic))
    if readme:
        data_entries.append(("./usr/share/doc/man-lang/README.md", 0o644, readme))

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
        if name == "data.tar.gz":
            with tarfile.open(fileobj=io.BytesIO(gzip.decompress(data))) as tf:
                m = {x.name: x for x in tf.getmembers()}
                entry = m.get("./usr/bin/lanc")
                assert entry is not None, sorted(m)
                assert entry.mode == 0o755, oct(entry.mode)
                assert tf.extractfile(entry).read() == lanc
    assert members == ["debian-binary", "control.tar.gz", "data.tar.gz"], members

    sha = hashlib.sha256(blob).hexdigest()
    print("deb:", out)
    print("size:", len(blob), "sha256:", sha)
    print("ar members:", " ".join(members))
    print("STRUCT_OK")


if __name__ == "__main__":
    main()
