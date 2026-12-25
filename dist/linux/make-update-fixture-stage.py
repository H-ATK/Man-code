#!/usr/bin/env python3
"""Build a minimal valid FULL stage tree for D180 deb/rpm update fixtures.

Used only by dist/linux/install-update-deb-rpm-smoke.sh (TEMP fixtures; never a
release artifact).  Every file is listed in manifest.json with sha256/bytes, and
sbom.spdx.json is generated with dist/linux/package_meta.py so the real
make-deb.py --full-tree / make-rpm.py validation passes.

Usage:
  python3 dist/linux/make-update-fixture-stage.py --out <stage-dir> --version 0.1.0 \
      --only A-only --readme "A readme"

Each fixture version carries a version-specific file under lib/man/llvm/share/
(so deb/rpm upgrade must remove the old-only file and install the new-only one).
"""
import argparse
import hashlib
import json
import os
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, "..", ".."))
if HERE not in sys.path:
    sys.path.insert(0, HERE)
import package_meta  # noqa: E402


def sha(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def write(path, data, mode=0o644):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    if isinstance(data, str):
        data = data.encode("utf-8")
    with open(path, "wb") as f:
        f.write(data)
    os.chmod(path, mode)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("--version", required=True)
    ap.add_argument("--only", required=True, help="version-specific file name under lib/man/llvm/share/")
    ap.add_argument("--readme", default="fixture readme")
    a = ap.parse_args()
    out = os.path.abspath(a.out)
    if os.path.isdir(out):
        shutil.rmtree(out)
    os.makedirs(out)

    write(os.path.join(out, "bin", "lanc"), "#!/bin/sh\necho \"lanc %s\"\n" % a.version, 0o755)
    for tool in ("clang", "ld.lld", "llvm-as"):
        write(os.path.join(out, "lib", "man", "llvm", "bin", tool), "#!/bin/sh\necho %s\n" % tool, 0o755)
    write(os.path.join(out, "lib", "man", "llvm", "lib", "libfake.txt"), "fake bundled lib\n")
    write(os.path.join(out, "lib", "man", "llvm", "share", a.only + ".txt"), "only " + a.version + "\n")
    write(os.path.join(out, "README.md"), a.readme + "\n")
    write(os.path.join(out, "mans.toml"), 'name = "x"\n')
    write(os.path.join(out, "mans.lock"), '{"version":1}\n')
    write(os.path.join(out, "man-env.sh"), "# fixture env\n", 0o755)
    lic = os.path.join(REPO, "LICENSE")
    if not os.path.isfile(lic):
        raise SystemExit("repo LICENSE missing: " + lic)
    shutil.copyfile(lic, os.path.join(out, "LICENSE"))

    files = []
    for dirpath, dirnames, filenames in os.walk(out):
        dirnames.sort()
        for fn in sorted(filenames):
            full = os.path.join(dirpath, fn)
            rel = os.path.relpath(full, out).replace(os.sep, "/")
            if rel in ("manifest.json", "sbom.spdx.json"):
                continue
            files.append({"path": rel, "bytes": os.path.getsize(full), "sha256": sha(full)})
    files.sort(key=lambda f: f["path"])

    manifest = {
        "schema": 1,
        "product": "man-lang",
        "version": a.version,
        "commit": "fixture-" + a.version,
        "host": "x86_64-linux-gnu",
        "llvm": "23.1.7",
        "kind": "full",
        "files": files,
    }
    sbom = package_meta.build_sbom(manifest, created="2026-12-25T00:00:00Z", nonce="fixture-" + a.version)
    sbom_path = os.path.join(out, "sbom.spdx.json")
    with open(sbom_path, "w", encoding="utf-8") as f:
        json.dump(sbom, f, indent=1)
        f.write("\n")
    files.append({"path": "sbom.spdx.json", "bytes": os.path.getsize(sbom_path), "sha256": sha(sbom_path)})
    manifest["files"] = files
    with open(os.path.join(out, "manifest.json"), "w", encoding="utf-8") as f:
        json.dump(manifest, f, indent=1)
        f.write("\n")

    findings, _info = package_meta.validate_stage_tree(out)
    if findings:
        raise SystemExit("fixture stage invalid: " + "; ".join(findings))
    print("fixture stage OK: %s (version=%s, only=%s, files=%d)" % (out, a.version, a.only, len(files)))


if __name__ == "__main__":
    main()
