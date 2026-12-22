#!/usr/bin/env python3
"""make-rpm.py - build a full (self-contained, D53) RPM package for the Man toolchain.

Payload layout mirrors the full .deb / full tar:
    /usr/bin/lanc                              small launcher (sets LD_LIBRARY_PATH)
    /usr/lib/man-lang/bin/lanc                 compiler driver
    /usr/lib/man-lang/lib/man/llvm/bin/*       private clang/ld.lld/llvm-*
    /usr/lib/man-lang/lib/man/llvm/lib/*.so*   bundled non-system shared libs
    /usr/lib/man-lang/{README.md,mans.toml,mans.lock,LICENSE,manifest.json,man-env.sh,sbom.spdx.json}
    /usr/share/doc/man-lang/README.md, /usr/share/man-lang/{mans.toml,LICENSE,sbom.spdx.json}

481 (2026-12-22, F-01/IR-22): sbom.spdx.json (SPDX-2.3, LicenseRef-MITNC-1.0)
travels with the stage payload (cp -a) and gets a /usr/share/man-lang copy, same
as LICENSE.  The stage is validated fail-closed before rpmbuild; after building,
`rpm -qpl` / `rpm -qp --qf '%{LICENSE}'` assert SBOM/LICENSE paths and license.

Requires `rpmbuild` + `rpm` (Ubuntu: `apt-get install -y rpm`). This script only
orchestrates rpmbuild with a generated spec; stdlib only (package_meta.py sits
next to it).  `--dry-run` writes the spec without rpmbuild.

Usage:
    python3 dist/linux/make-rpm.py --full-tree dist/out/stage-full --version 0.1.0 --out dist/out
    python3 dist/linux/make-rpm.py --full-tree ... --dry-run   # write the spec + print it, build nothing
"""
import argparse
import datetime
import hashlib
import os
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
if HERE not in sys.path:
    sys.path.insert(0, HERE)
import package_meta  # noqa: E402

LAUNCHER = """#!/bin/sh
# Man full toolchain launcher (D53). The self-contained toolchain lives under
# /usr/lib/man-lang; bundled LLVM/LLD libraries are not on the system paths.
MAN_LANG_ROOT=/usr/lib/man-lang
LD_LIBRARY_PATH="${MAN_LANG_ROOT}/lib/man/llvm/lib${LD_LIBRARY_PATH:+:${LD_LIBRARY_PATH}}"
export LD_LIBRARY_PATH
exec "${MAN_LANG_ROOT}/bin/lanc" "$@"
"""


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def check_tree(tree):
    req = ["bin/lanc", "lib/man/llvm/bin/clang", "lib/man/llvm/bin/ld.lld",
           "lib/man/llvm/bin/llvm-as", "manifest.json", "LICENSE", "sbom.spdx.json"]
    for r in req:
        if not os.path.isfile(os.path.join(tree, r)):
            raise SystemExit("full stage missing required file: %s (tree=%s; run package-full.sh)" % (r, tree))
    if not os.path.isdir(os.path.join(tree, "lib/man/llvm/lib")):
        raise SystemExit("full stage missing lib/man/llvm/lib (tree=%s)" % tree)
    # F-01/IR-22 fail-closed: manifest/SBOM/LICENSE/commit/llvm must agree before
    # we package anything (a stage without sbom.spdx.json cannot become an rpm).
    findings, _info = package_meta.validate_stage_tree(tree)
    if findings:
        raise SystemExit("full stage metadata is inconsistent (F-01/SBOM): " + "; ".join(findings))


def make_spec(tree, version, release, arch, launcher_path, date_str):
    tree = os.path.abspath(tree)
    copytree = "%{buildroot}/usr/lib/man-lang"
    lines = [
        "%define __os_install_post %{nil}",
        "%define debug_package %{nil}",
        "%define _build_id_links none",
        "Name: man-lang",
        "Version: %s" % version,
        "Release: %s" % release,
        "Summary: Man language toolchain (full: lanc + private LLVM/LLD)",
        "License: LicenseRef-MITNC-1.0",
        "URL: https://github.com/H-ATK/Man-code",
        "BuildArch: %s" % arch,
        "AutoReqProv: no",
        "Requires: glibc",
        "",
        "%description",
        "Man is a systems language with an LLVM backend (L0-L7 v1).",
        "This is the full, self-contained package (D53): it bundles the lanc compiler",
        "driver, private LLVM/LLD tools and their non-system shared libraries under",
        "/usr/lib/man-lang, so no system LLVM/clang is required. /usr/bin/lanc is a",
        "launcher that sets LD_LIBRARY_PATH to the bundled libs. The host libc/CRT is",
        "used (sysroot gap, see /usr/lib/man-lang/manifest.json).",
        "",
        "%install",
        "rm -rf %{buildroot}",
        "mkdir -p %{buildroot}/usr/lib/man-lang %{buildroot}/usr/bin %{buildroot}/usr/share/doc/man-lang %{buildroot}/usr/share/man-lang",
        'cp -a "%s/." "%s/"' % (tree, copytree),
        'install -m 0755 "%s" "%%{buildroot}/usr/bin/lanc"' % launcher_path,
    ]
    for src, dst in (("README.md", "%{buildroot}/usr/share/doc/man-lang/README.md"),
                     ("mans.toml", "%{buildroot}/usr/share/man-lang/mans.toml"),
                     ("LICENSE", "%{buildroot}/usr/share/man-lang/LICENSE"),
                     ("sbom.spdx.json", "%{buildroot}/usr/share/man-lang/sbom.spdx.json")):
        p = os.path.join(tree, src)
        if os.path.isfile(p):
            lines.append('install -m 0644 "%s" "%s"' % (p, dst))
    lines += [
        "",
        "%files",
        "%defattr(-,root,root,-)",
        "/usr/bin/lanc",
        "/usr/lib/man-lang",
        "/usr/share/doc/man-lang",
        "/usr/share/man-lang",
        "",
        "%changelog",
        "* %s Man Project <dev@localhost> - %s-%s" % (date_str, version, release),
        "- Full self-contained toolchain (bundled LLVM/LLD).",
        "",
    ]
    return "\n".join(lines)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--full-tree", required=True, help="stage-full dir produced by package-full.sh")
    ap.add_argument("--version", default="0.1.0")
    ap.add_argument("--release", default="1")
    ap.add_argument("--arch", default="x86_64")
    ap.add_argument("--out", default="dist/out")
    ap.add_argument("--maintainer", default="Man Project <dev@localhost>")
    ap.add_argument("--dry-run", action="store_true", help="write the spec and print it; do not run rpmbuild")
    a = ap.parse_args()

    tree = os.path.abspath(a.full_tree)
    check_tree(tree)
    out_dir = os.path.abspath(a.out)
    os.makedirs(out_dir, exist_ok=True)

    # Build a date for the changelog (deterministic if SOURCE_DATE_EPOCH is set).
    epoch = os.environ.get("SOURCE_DATE_EPOCH")
    if epoch and epoch.isdigit():
        dt = datetime.datetime.fromtimestamp(int(epoch), datetime.timezone.utc)
    else:
        dt = datetime.datetime.now(datetime.timezone.utc)
    date_str = dt.strftime("%a %b %d %Y")

    tmp = tempfile.mkdtemp(prefix="man-rpm-")
    try:
        for d in ("BUILD", "RPMS", "SOURCES", "SPECS", "SRPMS", "BUILDROOT"):
            os.makedirs(os.path.join(tmp, d), exist_ok=True)
        launcher_path = os.path.join(tmp, "lanc-launcher")
        with open(launcher_path, "w", encoding="utf-8", newline="\n") as f:
            f.write(LAUNCHER)
        os.chmod(launcher_path, 0o755)
        spec_text = make_spec(tree, a.version, a.release, a.arch, launcher_path, date_str)
        spec_path = os.path.join(tmp, "SPECS", "man-lang.spec")
        with open(spec_path, "w", encoding="utf-8", newline="\n") as f:
            f.write(spec_text)

        if a.dry_run:
            dry_path = os.path.join(out_dir, "man-lang.spec")
            with open(dry_path, "w", encoding="utf-8", newline="\n") as f:
                f.write(spec_text)
            print("spec:", dry_path)
            print("DRY_RUN_OK")
            return

        if shutil.which("rpmbuild") is None:
            raise SystemExit("rpmbuild not found (Ubuntu: apt-get install -y rpm; Fedora: rpm-build)")
        cmd = [
            "rpmbuild", "-bb",
            "--define", "_topdir " + tmp,
            "--define", "_rpmdir " + tmp + "/RPMS",
            "--define", "_build_id_links none",
            "--target", a.arch,
            spec_path,
        ]
        print("+", " ".join(cmd))
        r = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        sys.stdout.write(r.stdout)
        if r.returncode != 0:
            raise SystemExit("rpmbuild failed (exit %d)" % r.returncode)

        rpms = []
        for dirpath, _dirs, files in os.walk(os.path.join(tmp, "RPMS")):
            for fn in files:
                if fn.endswith(".rpm"):
                    rpms.append(os.path.join(dirpath, fn))
        if len(rpms) != 1:
            raise SystemExit("expected exactly one rpm, got: %r" % rpms)
        final = os.path.join(out_dir, os.path.basename(rpms[0]))
        shutil.copyfile(rpms[0], final)
        # 481 (F-01/IR-22): post-build self-check on the real rpm payload listing.
        rpm_bin = shutil.which("rpm")
        if rpm_bin is None:
            print("WARNING: rpm CLI not found; skipping rpm -qpl SBOM/LICENSE self-check")
        else:
            listing = subprocess.run([rpm_bin, "-qpl", final], stdout=subprocess.PIPE,
                                     stderr=subprocess.STDOUT, text=True)
            if listing.returncode != 0:
                raise SystemExit("rpm -qpl failed: %s" % listing.stdout.strip())
            plist = set(listing.stdout.splitlines())
            required = ("/usr/lib/man-lang/sbom.spdx.json", "/usr/share/man-lang/sbom.spdx.json",
                        "/usr/lib/man-lang/LICENSE", "/usr/share/man-lang/LICENSE",
                        "/usr/lib/man-lang/manifest.json")
            missing = [r for r in required if r not in plist]
            if missing:
                raise SystemExit("rpm payload missing required metadata: " + ", ".join(missing))
            q = subprocess.run([rpm_bin, "-qp", "--qf", "%{LICENSE}", final],
                               stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
            lic = q.stdout.strip()
            if q.returncode != 0 or lic != package_meta.LICENSE_SPDX:
                raise SystemExit("rpm License tag mismatch: exit=%d value=%r (expected %r)"
                                 % (q.returncode, lic, package_meta.LICENSE_SPDX))
            print("rpm -qpl: SBOM/LICENSE/manifest present; License=%s" % lic)
        size = os.path.getsize(final)
        print("rpm:", final)
        print("kind: full")
        print("size:", size, "sha256:", sha256_file(final))
        print("STRUCT_OK")
        if size >= 838860800:
            raise SystemExit("rpm exceeds 800MB: %d" % size)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    main()
