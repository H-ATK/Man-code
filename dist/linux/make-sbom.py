#!/usr/bin/env python3
"""make-sbom.py - Linux counterpart of dist/sbom.ps1 (SPDX-2.3 JSON, same fields).

Input:  package manifest.json (version/commit/host/llvm/files[].bytes/sha256)
Output: sbom.spdx.json (UTF-8, no BOM)

F-01 / IR-22 (2026-12-22): the Linux full tar/deb/rpm now ship sbom.spdx.json
just like the Windows full/portable zips.  The document shape, field names,
LicenseRef-MITNC-1.0 license values, `host=... commit=... llvm=...` package
comment, per-file entries and DESCRIBES/CONTAINS relationships mirror
dist/sbom.ps1; only the creator string differs (Tool: dist/linux/make-sbom.py).

Fail-closed checks before writing:
  - manifest shape (product/version/commit/host/llvm/files[]);
  - every manifest file exists under the manifest's directory with matching
    bytes + sha256;
  - a LICENSE file is present and carries the MITNC-1.0 markers
    (MITNC / NO CLAUDE / LicenseRef-MITNC-1.0);
  - the manifest does not already list sbom.spdx.json (the caller adds the SBOM
    entry afterwards, same order as dist/package.ps1 step 3b).

Not deterministic by design (created timestamp + documentNamespace UUID), same
as dist/sbom.ps1.  This is an SBOM, not a signature (D48).

Usage:
    python3 dist/linux/make-sbom.py --manifest <dir>/manifest.json --out <dir>/sbom.spdx.json
"""
import argparse
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
if HERE not in sys.path:
    sys.path.insert(0, HERE)
import package_meta  # noqa: E402


def main():
    ap = argparse.ArgumentParser(description="generate sbom.spdx.json from a Linux package manifest")
    ap.add_argument("--manifest", required=True, help="path to package manifest.json")
    ap.add_argument("--out", required=True, help="output path for sbom.spdx.json")
    a = ap.parse_args()

    tree = os.path.dirname(os.path.abspath(a.manifest))
    manifest, err = package_meta.read_json(a.manifest)
    if manifest is None:
        raise SystemExit("make-sbom: cannot read manifest %s (%s)" % (a.manifest, err))

    findings = package_meta.manifest_shape_findings(manifest)
    if findings:
        raise SystemExit("make-sbom: invalid manifest: " + "; ".join(findings))
    if any(f.get("path") == package_meta.SBOM_FILE for f in manifest["files"]):
        raise SystemExit("make-sbom: manifest already lists %s; generate the SBOM first" % package_meta.SBOM_FILE)

    for f in manifest["files"]:
        path = f["path"]
        full = os.path.join(tree, path)
        if not os.path.isfile(full):
            findings.append("file-missing: %s" % path)
            continue
        if os.path.getsize(full) != f["bytes"]:
            findings.append("file-size-mismatch: %s (manifest %d vs actual %d)"
                            % (path, f["bytes"], os.path.getsize(full)))
        actual = package_meta.sha256_file(full)
        if actual != str(f["sha256"]).lower():
            findings.append("file-hash-mismatch: %s (manifest %s vs actual %s)"
                            % (path, f["sha256"], actual))
    lic = package_meta.read_text(os.path.join(tree, "LICENSE"))
    if lic is None:
        findings.append("license-missing: no LICENSE next to manifest")
    else:
        absent = [m for m in package_meta.LICENSE_MARKERS if m not in lic]
        if absent:
            findings.append("license-mismatch: LICENSE lacks MITNC-1.0 markers %s" % absent)
    if findings:
        raise SystemExit("make-sbom: package metadata is inconsistent: " + "; ".join(findings))

    doc = package_meta.build_sbom(manifest)
    package_meta.write_json(a.out, doc)
    print("SBOM: %s (%d files)" % (a.out, len(doc["files"])))


if __name__ == "__main__":
    main()
