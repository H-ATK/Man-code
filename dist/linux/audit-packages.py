#!/usr/bin/env python3
"""audit-packages.py - read-only SBOM/license/manifest audit for Linux release packages.

IR-22 / F-06 enhancement (2026-12-22, repair 481): the Windows audit
(scripts/install-verify-artifacts.ps1) reads zip internals; this script reads the
Linux tar.gz / deb (and rpm when rpm2cpio+cpio are available) without rebuilding,
extracting to the source tree, or installing anything:

  tar.gz  stream every member; check manifest.files (path/bytes/sha256), LICENSE
          MITNC-1.0 markers, sbom.spdx.json (SPDX-2.3, LicenseRef-MITNC-1.0,
          host/commit/llvm, files = manifest.files minus sbom, DESCRIBES+CONTAINS),
          full layout (bin/lanc, bundled LLVM tools, man-env.sh, mans.lock).
  .deb    parse ar (debian-binary, control.tar.gz, data.tar.gz); check control
          identity/version/Depends; payload under usr/lib/man-lang matches
          manifest+SBOM+LICENSE; compatibility copies under usr/share/man-lang
          and usr/share/doc; /usr/bin/lanc launcher.
  .rpm    requires rpm2cpio+cpio locally: extracts to a temp dir and validates
          the tree the same way.  Without those tools it is recorded as
          "payload not locally read" (limitation, not a pass for rpm internals).
  --tree  validate an unpacked full package tree (e.g. stage-full / installed layout).
  --sums  verify SHA256SUMS-linux line by line against the files beside it.

Read-only: writes only --json.  Exit 0 iff no findings (and --expect-commit
matches); exit 2 on any finding.  An "OK" here means package metadata is
self-consistent; it is NOT build provenance, NOT a signature (D48), NOT a
clean-VM install pass, and NOT a release declaration.

Usage:
    python3 dist/linux/audit-packages.py --tar man-lang-0.1.0-linux-x86_64-full.tar.gz \
        --deb man-lang_0.1.0_amd64.deb --sums SHA256SUMS-linux --expect-commit <sha> \
        --json audit.json
    python3 dist/linux/audit-packages.py --tree /tmp/stage-full --expect-commit <sha>
    python3 dist/linux/audit-packages.py --rpm man-lang-0.1.0-1.x86_64.rpm --expect-commit <sha>
"""
import argparse
import datetime
import gzip
import hashlib
import io
import json
import os
import shutil
import subprocess
import sys
import tarfile
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
if HERE not in sys.path:
    sys.path.insert(0, HERE)
import package_meta  # noqa: E402

FULL_LAYOUT = ("bin/lanc", "README.md", "mans.toml", "mans.lock", "man-env.sh",
               "LICENSE", "manifest.json", "sbom.spdx.json",
               "lib/man/llvm/bin/clang", "lib/man/llvm/bin/ld.lld", "lib/man/llvm/bin/llvm-as")
EXEC_LAYOUT = ("bin/lanc", "lib/man/llvm/bin/clang", "lib/man/llvm/bin/ld.lld",
               "lib/man/llvm/bin/llvm-as", "lib/man/llvm/bin/llvm-objcopy",
               "lib/man/llvm/bin/llvm-dwarfdump", "man-env.sh")
DEB_REQUIRED = ("usr/bin/lanc", "usr/lib/man-lang/bin/lanc", "usr/lib/man-lang/manifest.json",
                "usr/lib/man-lang/LICENSE", "usr/lib/man-lang/sbom.spdx.json",
                "usr/share/man-lang/LICENSE", "usr/share/man-lang/sbom.spdx.json")


def short8(s):
    s = (s or "").strip()
    return s[:8]


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def parse_json_bytes(b):
    if b is None:
        return None, "missing"
    try:
        return json.loads(b.decode("utf-8-sig")), None
    except Exception as e:  # noqa: BLE001 - report as finding
        return None, str(e)


def scan_tar(tf, keep=()):
    """Hash every regular member; capture bytes for names in keep.

    Returns (files, captured, modes, unsafe, duplicates); names are normalised
    by stripping a leading './'.
    """
    files, captured, modes = {}, {}, {}
    unsafe, dups = [], []
    for m in tf.getmembers():
        if m.isdir():
            continue
        name = m.name
        norm = name[2:] if name.startswith("./") else name
        if (not norm or norm.startswith("/") or ".." in norm.split("/")
                or norm.startswith("\\") or "\\" in norm):
            unsafe.append(name)
            continue
        if not m.isfile():
            unsafe.append(name + " (non-regular member)")
            continue
        if norm in files:
            dups.append(norm)
            continue
        f = tf.extractfile(m)
        if f is None:
            unsafe.append(name + " (unreadable member)")
            continue
        h = hashlib.sha256()
        size = 0
        chunks = []
        while True:
            chunk = f.read(1 << 20)
            if not chunk:
                break
            h.update(chunk)
            size += len(chunk)
            if norm in keep:
                chunks.append(chunk)
        files[norm] = (size, h.hexdigest())
        modes[norm] = m.mode
        if norm in keep:
            captured[norm] = b"".join(chunks)
    return files, captured, modes, unsafe, dups


def manifest_summary(m):
    if not isinstance(m, dict):
        return {}
    out = {}
    for k in ("schema", "product", "version", "commit", "llvm", "host", "kind", "llvm_bundled", "llvm_dir", "crt"):
        out[k] = m.get(k)
    out["n_files"] = len(m.get("files", [])) if isinstance(m.get("files"), list) else -1
    return out


def sbom_summary(sb):
    if not isinstance(sb, dict):
        return {}
    pk = (sb.get("packages") or [{}])[0] if isinstance(sb.get("packages"), list) else {}
    ci = sb.get("creationInfo") if isinstance(sb.get("creationInfo"), dict) else {}
    return {
        "spdxVersion": sb.get("spdxVersion"),
        "dataLicense": sb.get("dataLicense"),
        "name": sb.get("name"),
        "created": ci.get("created"),
        "creators": ci.get("creators"),
        "package": pk.get("name"),
        "licenseConcluded": pk.get("licenseConcluded"),
        "licenseDeclared": pk.get("licenseDeclared"),
        "package_comment": pk.get("comment"),
        "n_files": len(sb.get("files", [])) if isinstance(sb.get("files"), list) else -1,
        "n_relationships": len(sb.get("relationships", [])) if isinstance(sb.get("relationships"), list) else -1,
    }


def add_layout_findings(pkg, files, modes, payload_prefix=""):
    """Full-layout requirements on a {norm-path: ...} map."""
    findings = pkg["findings"]
    def present(name):
        return name in files
    for req in FULL_LAYOUT:
        if payload_prefix:
            key = payload_prefix + req
            ok = key in files
        else:
            ok = present(req)
        if not ok:
            findings.append("required-missing: " + req)
    for exe in EXEC_LAYOUT:
        key = (payload_prefix + exe) if payload_prefix else exe
        if key in modes and (modes[key] & 0o111) == 0:
            findings.append("mode-mismatch: %s is not executable (%o)" % (exe, modes[key]))


def check_expect(pkg, expect):
    commit = str((pkg.get("manifest") or {}).get("commit", ""))
    pkg["commit_matches_expect"] = bool(short8(commit) == short8(expect)) if expect else None
    if expect and not pkg["commit_matches_expect"]:
        pkg["findings"].append("commit-mismatch: manifest.commit=%s != expected %s" % (commit, expect))


def build_pkg(kind, path):
    return {
        "kind": kind,
        "path": os.path.abspath(path),
        "size_bytes": os.path.getsize(path),
        "sha256": sha256_file(path),
        "findings": [],
        "limits": [],
        "manifest": {},
        "sbom": {},
    }


def finish_meta(pkg, manifest, sbom, license_text, payload):
    if manifest is None:
        pkg["findings"].append("manifest-unreadable: manifest.json missing or not valid JSON")
        pkg["manifest"] = {}
    else:
        pkg["manifest"] = manifest_summary(manifest)
        f, info = package_meta.validate_metadata(manifest, sbom, license_text, payload)
        pkg["findings"].extend(f)
        pkg["info"] = info
    pkg["sbom"] = sbom_summary(sbom)


def audit_tar(path, expect):
    pkg = build_pkg("tar.gz", path)
    with tarfile.open(path, "r:gz") as tf:
        files, captured, modes, unsafe, dups = scan_tar(
            tf, keep=("manifest.json", "sbom.spdx.json", "LICENSE"))
    pkg["payload_files"] = len(files)
    pkg["findings"].extend("unsafe-member: " + u for u in unsafe[:5])
    pkg["findings"].extend("duplicate-member: " + d for d in dups[:5])
    manifest, merr = parse_json_bytes(captured.get("manifest.json"))
    if manifest is None:
        pkg["findings"].append("manifest-unreadable: manifest.json (%s)" % merr)
    sbom, serr = parse_json_bytes(captured.get("sbom.spdx.json"))
    if sbom is None and "sbom.spdx.json" in files:
        pkg["findings"].append("sbom-unreadable: sbom.spdx.json (%s)" % serr)
    lic_b = captured.get("LICENSE")
    lic = lic_b.decode("utf-8", errors="replace") if lic_b is not None else None
    payload = {p: v for p, v in files.items() if p != "manifest.json"}
    finish_meta(pkg, manifest, sbom, lic, payload)
    add_layout_findings(pkg, files, modes)
    check_expect(pkg, expect)
    return pkg


def read_ar(path):
    with open(path, "rb") as f:
        blob = f.read()
    if blob[:8] != b"!<arch>\n":
        raise ValueError("bad ar magic (not a .deb)")
    members, pos = [], 8
    while pos + 60 <= len(blob):
        hdr = blob[pos:pos + 60]
        name = hdr[:16].decode("ascii", "replace").rstrip().rstrip("/")
        size = int(hdr[48:58].decode("ascii").strip())
        data = blob[pos + 60:pos + 60 + size]
        members.append((name, data))
        pos += 60 + size + (size % 2)
    return members


def audit_deb(path, expect):
    pkg = build_pkg("deb", path)
    try:
        members = read_ar(path)
    except Exception as e:  # noqa: BLE001
        pkg["findings"].append("ar-unreadable: %s" % e)
        return pkg
    names = [n for n, _ in members]
    pkg["ar_members"] = names
    if names != ["debian-binary", "control.tar.gz", "data.tar.gz"]:
        pkg["findings"].append("ar-members: expected debian-binary/control.tar.gz/data.tar.gz, got %r" % (names,))
    by_name = dict(members)
    if by_name.get("debian-binary") != b"2.0\n":
        pkg["findings"].append("debian-binary: unexpected content %r" % (by_name.get("debian-binary"),))
    control_text = ""
    if "control.tar.gz" in by_name:
        try:
            with tarfile.open(fileobj=io.BytesIO(gzip.decompress(by_name["control.tar.gz"]))) as tf:
                cm = tf.getmembers()
                ctl = next((m for m in cm if m.name.endswith("control")), None)
                if ctl is None:
                    pkg["findings"].append("control-missing: control.tar.gz has no control file")
                else:
                    control_text = tf.extractfile(ctl).read().decode("utf-8", errors="replace")
        except Exception as e:  # noqa: BLE001
            pkg["findings"].append("control-unreadable: %s" % e)
    else:
        pkg["findings"].append("control.tar.gz missing")
    pkg["control"] = {k: v for k, v in (
        line.split(": ", 1) for line in control_text.splitlines() if ": " in line and not line.startswith(" "))}

    if "data.tar.gz" not in by_name:
        pkg["findings"].append("data.tar.gz missing")
        return pkg
    try:
        with tarfile.open(fileobj=io.BytesIO(gzip.decompress(by_name["data.tar.gz"]))) as tf:
            files, captured, modes, unsafe, dups = scan_tar(
                tf, keep=("usr/lib/man-lang/manifest.json", "usr/lib/man-lang/sbom.spdx.json",
                          "usr/lib/man-lang/LICENSE", "usr/share/man-lang/sbom.spdx.json",
                          "usr/share/man-lang/LICENSE", "usr/share/man-lang/mans.toml",
                          "usr/share/doc/man-lang/README.md"))
    except Exception as e:  # noqa: BLE001
        pkg["findings"].append("data-unreadable: %s" % e)
        return pkg
    pkg["payload_files"] = len(files)
    pkg["findings"].extend("unsafe-member: " + u for u in unsafe[:5])
    pkg["findings"].extend("duplicate-member: " + d for d in dups[:5])
    for req in DEB_REQUIRED:
        if req not in files:
            pkg["findings"].append("required-missing: " + req)
    if "usr/bin/lanc" in modes and (modes["usr/bin/lanc"] & 0o111) == 0:
        pkg["findings"].append("mode-mismatch: usr/bin/lanc is not executable")
    for req in ("usr/bin/lanc", "usr/lib/man-lang/bin/lanc", "usr/lib/man-lang/lib/man/llvm/bin/clang",
                "usr/lib/man-lang/lib/man/llvm/bin/ld.lld"):
        if req in modes and (modes[req] & 0o111) == 0:
            pkg["findings"].append("mode-mismatch: %s is not executable" % req)

    def get(name):
        b = captured.get(name)
        return b

    manifest, merr = parse_json_bytes(get("usr/lib/man-lang/manifest.json"))
    if manifest is None:
        pkg["findings"].append("manifest-unreadable: usr/lib/man-lang/manifest.json (%s)" % merr)
    sbom, serr = parse_json_bytes(get("usr/lib/man-lang/sbom.spdx.json"))
    if sbom is None and "usr/lib/man-lang/sbom.spdx.json" in files:
        pkg["findings"].append("sbom-unreadable: usr/lib/man-lang/sbom.spdx.json (%s)" % serr)
    lic_b = get("usr/lib/man-lang/LICENSE")
    lic = lic_b.decode("utf-8", errors="replace") if lic_b is not None else None
    prefix = "usr/lib/man-lang/"
    payload = {k[len(prefix):]: v for k, v in files.items()
               if k.startswith(prefix) and k != prefix + "manifest.json"}
    finish_meta(pkg, manifest, sbom, lic, payload)

    # Compatibility copies must be byte-identical to the /usr/lib/man-lang originals.
    for compat, origin in (("usr/share/man-lang/sbom.spdx.json", "usr/lib/man-lang/sbom.spdx.json"),
                           ("usr/share/man-lang/LICENSE", "usr/lib/man-lang/LICENSE"),
                           ("usr/share/man-lang/mans.toml", "usr/lib/man-lang/mans.toml"),
                           ("usr/share/doc/man-lang/README.md", "usr/lib/man-lang/README.md")):
        if compat not in files:
            pkg["findings"].append("compat-missing: " + compat)
        elif origin not in files:
            pkg["findings"].append("compat-origin-missing: " + origin)
        elif files[compat] != files[origin]:
            pkg["findings"].append("compat-mismatch: %s differs from %s" % (compat, origin))

    # control metadata must agree with the payload manifest.
    ctl = pkg.get("control", {})
    if ctl.get("Package") != "man-lang":
        pkg["findings"].append("control-package: expected man-lang, got %r" % (ctl.get("Package"),))
    if isinstance(manifest, dict) and ctl.get("Version") != str(manifest.get("version")):
        pkg["findings"].append("control-version: control=%r manifest=%r"
                               % (ctl.get("Version"), manifest.get("version")))
    if "libc6" not in str(ctl.get("Depends", "")):
        pkg["findings"].append("control-depends: expected libc6, got %r" % (ctl.get("Depends"),))
    check_expect(pkg, expect)
    return pkg


def audit_rpm(path, expect):
    pkg = build_pkg("rpm", path)
    with open(path, "rb") as f:
        magic = f.read(4)
    pkg["magic_hex"] = magic.hex()
    if magic != b"\xed\xab\xee\xdb":
        pkg["findings"].append("rpm-magic: unexpected magic %s" % magic.hex())
    rpm2cpio = shutil.which("rpm2cpio")
    cpio = shutil.which("cpio")
    if not rpm2cpio or not cpio:
        pkg["payload_read"] = False
        pkg["limits"].append("rpm payload not locally read: rpm2cpio/cpio unavailable; "
                             "only magic/sums checked here (use a host with rpm tools, or rely on CI)")
        return pkg
    tmp = tempfile.mkdtemp(prefix="man-audit-rpm-")
    try:
        r = subprocess.run(["sh", "-c", 'rpm2cpio "$1" | cpio -idmu --quiet', "sh", path],
                           cwd=tmp, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        if r.returncode != 0:
            pkg["findings"].append("rpm-extract-failed: %s" % r.stdout.strip()[:300])
            return pkg
        tree = os.path.join(tmp, "usr", "lib", "man-lang")
        if not os.path.isdir(tree):
            pkg["findings"].append("rpm-payload: usr/lib/man-lang missing after extraction")
            return pkg
        findings, info = package_meta.validate_stage_tree(tree)
        pkg["findings"].extend(findings)
        pkg["info"] = info
        pkg["payload_read"] = True
        manifest, _ = package_meta.read_json(os.path.join(tree, "manifest.json"))
        pkg["manifest"] = manifest_summary(manifest)
        sbom, _ = package_meta.read_json(os.path.join(tree, "sbom.spdx.json"))
        pkg["sbom"] = sbom_summary(sbom)
        pkg["payload_files"] = info.get("n_payload", -1)
        # compat copy + /usr/bin/lanc
        share_sbom = os.path.join(tmp, "usr", "share", "man-lang", "sbom.spdx.json")
        lib_sbom = os.path.join(tree, "sbom.spdx.json")
        if not os.path.isfile(share_sbom):
            pkg["findings"].append("compat-missing: /usr/share/man-lang/sbom.spdx.json")
        elif package_meta.read_text(share_sbom) != package_meta.read_text(lib_sbom):
            pkg["findings"].append("compat-mismatch: /usr/share/man-lang/sbom.spdx.json differs from /usr/lib/man-lang")
        share_lic = os.path.join(tmp, "usr", "share", "man-lang", "LICENSE")
        if not os.path.isfile(share_lic):
            pkg["findings"].append("compat-missing: /usr/share/man-lang/LICENSE")
        if not os.path.isfile(os.path.join(tmp, "usr", "bin", "lanc")):
            pkg["findings"].append("required-missing: /usr/bin/lanc")
        check_expect(pkg, expect)
        return pkg
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def audit_tree(tree, expect):
    pkg = {
        "kind": "tree", "path": os.path.abspath(tree), "findings": [], "limits": [],
        "manifest": {}, "sbom": {},
    }
    findings, info = package_meta.validate_stage_tree(tree)
    pkg["findings"].extend(findings)
    pkg["info"] = info
    manifest, _ = package_meta.read_json(os.path.join(tree, "manifest.json"))
    pkg["manifest"] = manifest_summary(manifest)
    sbom, _ = package_meta.read_json(os.path.join(tree, "sbom.spdx.json"))
    pkg["sbom"] = sbom_summary(sbom)
    pkg["payload_files"] = info.get("n_payload", -1)
    for exe in EXEC_LAYOUT:
        full = os.path.join(tree, exe)
        if not os.path.isfile(full):
            pkg["findings"].append("required-missing: " + exe)
        elif (os.stat(full).st_mode & 0o111) == 0:
            pkg["findings"].append("mode-mismatch: %s is not executable" % exe)
    check_expect(pkg, expect)
    return pkg


def check_sums(sums_path, audit_paths):
    out = {"file": os.path.abspath(sums_path), "entries": [], "ok": True, "findings": []}
    base = os.path.dirname(os.path.abspath(sums_path))
    audited = {os.path.abspath(p): p for p in audit_paths}
    try:
        text = open(sums_path, "r", encoding="utf-8", errors="replace").read()
    except OSError as e:
        out["findings"].append("sums-unreadable: %s" % e)
        out["ok"] = False
        return out
    for line in text.splitlines():
        line = line.strip()
        if not line:
            continue
        parts = line.split(None, 1)
        if len(parts) != 2 or len(parts[0]) != 64:
            out["findings"].append("sums-line: malformed line %r" % line)
            out["ok"] = False
            continue
        want, name = parts[0].lower(), parts[1].lstrip("*")
        full = os.path.join(base, name)
        entry = {"name": name, "expected_sha256": want, "present": os.path.isfile(full)}
        if entry["present"]:
            actual = sha256_file(full)
            entry["actual_sha256"] = actual
            entry["match"] = (actual == want)
            entry["audited"] = os.path.abspath(full) in audited
            if not entry["match"]:
                out["findings"].append("sums-mismatch: %s (%s != %s)" % (name, actual, want))
        else:
            entry["match"] = False
            out["findings"].append("sums-missing-file: %s" % name)
        out["entries"].append(entry)
    if not out["entries"]:
        out["findings"].append("sums-empty: no entries")
    out["ok"] = not out["findings"]
    return out


def main():
    ap = argparse.ArgumentParser(description="read-only Linux package SBOM/license/manifest audit (F-01/IR-22)")
    ap.add_argument("--tar", default="", help="Linux full tar.gz")
    ap.add_argument("--deb", default="", help="full .deb")
    ap.add_argument("--rpm", default="", help="full .rpm (payload read only if rpm2cpio+cpio exist)")
    ap.add_argument("--tree", default="", help="unpacked full package tree (e.g. stage-full)")
    ap.add_argument("--sums", default="", help="SHA256SUMS-linux to verify line by line")
    ap.add_argument("--expect-commit", default="", help="expected 8+ char commit prefix (manifest.commit)")
    ap.add_argument("--json", default="", help="write audit result JSON here")
    a = ap.parse_args()
    if not any((a.tar, a.deb, a.rpm, a.tree)):
        ap.error("nothing to audit: pass --tar/--deb/--rpm/--tree")

    packages = []
    audit_paths = []
    if a.tar:
        packages.append(audit_tar(a.tar, a.expect_commit))
        audit_paths.append(a.tar)
    if a.deb:
        packages.append(audit_deb(a.deb, a.expect_commit))
        audit_paths.append(a.deb)
    if a.rpm:
        packages.append(audit_rpm(a.rpm, a.expect_commit))
        audit_paths.append(a.rpm)
    if a.tree:
        packages.append(audit_tree(a.tree, a.expect_commit))

    findings = []
    limits = []
    for p in packages:
        for f in p["findings"]:
            findings.append("[%s] %s" % (p["kind"], f))
        for lim in p.get("limits", []):
            limits.append("[%s] %s" % (p["kind"], lim))

    sums = None
    if a.sums:
        sums = check_sums(a.sums, audit_paths)
        for f in sums["findings"]:
            findings.append("[sums] " + f)

    doc = {
        "schema": "man-linux-package-audit/v1",
        "generated_at": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "tool": "dist/linux/audit-packages.py",
        "basis": "read-only: hash/member decode of tar.gz/deb/rpm; no extraction to the source tree, no install, no build, no network",
        "expect_commit": a.expect_commit,
        "packages": packages,
        "sums": sums,
        "findings": findings,
        "limits": limits,
        "verdict": ("OK (metadata self-consistent for the stated scope; not build provenance, not a signature, not a clean-VM install pass)"
                    if not findings else "FINDINGS (%d): package metadata is NOT consistent" % len(findings)),
    }
    if a.json:
        package_meta.write_json(a.json, doc)
        print("json:", os.path.abspath(a.json))

    print("LINUX PACKAGE AUDIT (expect_commit=%s)" % (a.expect_commit or "<unset>"))
    for p in packages:
        print("  %-7s %s" % (p["kind"], p["path"]))
        print("          size=%s sha256=%s payload_files=%s findings=%d"
              % (p.get("size_bytes", "-"), p.get("sha256", "-"), p.get("payload_files", "-"), len(p["findings"])))
        for k in ("commit", "llvm", "host", "version", "kind"):
            if (p.get("manifest") or {}).get(k) is not None:
                print("          manifest.%s=%s" % (k, p["manifest"][k]))
        if p.get("sbom"):
            sb = p["sbom"]
            print("          sbom=%s spdx=%s license=%s files=%s rels=%s"
                  % (sb.get("name"), sb.get("spdxVersion"), sb.get("licenseConcluded"),
                     sb.get("n_files"), sb.get("n_relationships")))
    if sums:
        print("  sums    %s ok=%s entries=%d" % (sums["file"], sums["ok"], len(sums["entries"])))
    for lim in limits:
        print("  limit: " + lim)
    for f in findings:
        print("  FINDING: " + f)
    print("verdict:", doc["verdict"])
    if findings:
        sys.exit(2)
    sys.exit(0)


if __name__ == "__main__":
    main()
