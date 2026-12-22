#!/usr/bin/env python3
"""package_meta.py - shared metadata model for the Linux release packages (F-01/IR-22).

The Linux full tar/deb/rpm all carry the same three metadata files:

    manifest.json   package inventory (path/bytes/sha256) + version/commit/llvm/host
    LICENSE         MITNC-1.0 (D92; SPDX LicenseRef-MITNC-1.0)
    sbom.spdx.json  SPDX-2.3 JSON, same shape as dist/sbom.ps1 (Windows)

Ordering rule (same as dist/package.ps1 step 3b):

    manifest.files lists every package file except manifest.json; it INCLUDES
    sbom.spdx.json.  sbom.spdx.json lists every manifest.files entry except
    itself; relationships = DESCRIBES(package) + CONTAINS(file) per file.

This module is imported by make-sbom.py, make-deb.py, make-rpm.py and
audit-packages.py.  Stdlib only (Python 3.6+); ASCII-only source.

Honest boundaries: this is an SBOM, not a signature (D48 / 1.0 unsigned);
sbom.spdx.json is not deterministic (creationInfo.created + documentNamespace
UUID, same as dist/sbom.ps1).  Commit/license checks prove metadata
self-consistency, not build provenance or clean-VM installation.
"""
import datetime
import hashlib
import json
import os
import re
import uuid

LICENSE_SPDX = "LicenseRef-MITNC-1.0"
COPYRIGHT = "Copyright (c) 2026 Man Language contributors"
SBOM_FILE = "sbom.spdx.json"
MANIFEST_FILE = "manifest.json"
GENERATOR = "Tool: dist/linux/make-sbom.py"
PACKAGE_SPDXID = "SPDXRef-Package-man-lang"
DOCUMENT_SPDXID = "SPDXRef-DOCUMENT"
NAMESPACE_PREFIX = "https://man-lang.invalid/spdx/"
LICENSE_MARKERS = ("MITNC", "NO CLAUDE", "LicenseRef-MITNC-1.0")

_HEX64 = re.compile(r"^[0-9a-fA-F]{64}$")
_CREATED = re.compile(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$")
_DRIVE = re.compile(r"^[A-Za-z]:")


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def spdx_id(path):
    """SPDXRef-File-<sanitised path>; identical rule to dist/sbom.ps1."""
    return "SPDXRef-File-" + re.sub(r"[^A-Za-z0-9.-]", "-", path)


def is_safe_rel(rel):
    """Relative package path: POSIX separators, no drive/root/.. escape."""
    if not isinstance(rel, str) or not rel:
        return False
    if rel.startswith("/") or rel.startswith("\\") or "\\" in rel:
        return False
    if _DRIVE.match(rel):
        return False
    return ".." not in rel.split("/")


def read_json(path):
    """Return (obj, error).  Tolerates a UTF-8 BOM (like doctor D16)."""
    try:
        with open(path, "r", encoding="utf-8-sig") as f:
            return json.load(f), None
    except FileNotFoundError:
        return None, "missing"
    except Exception as e:  # noqa: BLE001 - report as audit finding, never crash
        return None, "unreadable: %s" % e


def read_text(path):
    try:
        with open(path, "r", encoding="utf-8", errors="replace") as f:
            return f.read()
    except OSError:
        return None


def write_json(path, obj):
    """Write UTF-8 without BOM, LF newlines (deterministic separators)."""
    d = os.path.dirname(os.path.abspath(path))
    if d and not os.path.isdir(d):
        os.makedirs(d, exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(json.dumps(obj, ensure_ascii=False, indent=2))
        f.write("\n")


def manifest_shape_findings(manifest):
    """Structural checks only (no payload/sbom comparison)."""
    out = []
    if not isinstance(manifest, dict):
        return ["manifest-not-object"]
    if manifest.get("schema") != 1:
        out.append("manifest-schema: expected 1, got %r" % (manifest.get("schema"),))
    if manifest.get("product") != "man-lang":
        out.append("manifest-product: expected man-lang, got %r" % (manifest.get("product"),))
    for k in ("version", "commit", "host", "llvm", "kind"):
        v = manifest.get(k)
        if not isinstance(v, str) or not v:
            out.append("manifest-field: %s missing or empty" % k)
    files = manifest.get("files")
    if not isinstance(files, list) or not files:
        out.append("manifest-files: missing or empty files[]")
        return out
    seen = set()
    for i, f in enumerate(files):
        if not isinstance(f, dict):
            out.append("manifest-entry-%d: not an object" % i)
            continue
        p = f.get("path")
        if not is_safe_rel(p):
            out.append("manifest-entry-%d: unsafe/missing path %r" % (i, p))
            continue
        if p in seen:
            out.append("manifest-entry: duplicate path %s" % p)
            continue
        seen.add(p)
        sha = f.get("sha256")
        if not isinstance(sha, str) or not _HEX64.match(sha):
            out.append("manifest-entry %s: sha256 is not 64 hex chars" % p)
        b = f.get("bytes")
        if isinstance(b, bool) or not isinstance(b, int) or b < 0:
            out.append("manifest-entry %s: bytes is not a non-negative integer" % p)
    return out


def _sbom_findings(manifest, sbom, declared):
    """Compare sbom.spdx.json with manifest fields + declared files (excluding sbom)."""
    out = []

    def bad(code, detail):
        out.append("%s: %s" % (code, detail))

    version = str(manifest.get("version", ""))
    commit = str(manifest.get("commit", ""))
    host = str(manifest.get("host", ""))
    llvm = str(manifest.get("llvm", ""))

    if sbom.get("spdxVersion") != "SPDX-2.3":
        bad("sbom-spdxVersion", "expected SPDX-2.3, got %r" % (sbom.get("spdxVersion"),))
    if sbom.get("dataLicense") != "CC0-1.0":
        bad("sbom-dataLicense", "expected CC0-1.0, got %r" % (sbom.get("dataLicense"),))
    if sbom.get("SPDXID") != DOCUMENT_SPDXID:
        bad("sbom-SPDXID", "expected %s, got %r" % (DOCUMENT_SPDXID, sbom.get("SPDXID")))
    expected_name = "man-lang-%s-%s-portable" % (version, host)
    if sbom.get("name") != expected_name:
        bad("sbom-name", "expected %r (dist/sbom.ps1 parity), got %r" % (expected_name, sbom.get("name")))
    ns = sbom.get("documentNamespace")
    expected_ns = NAMESPACE_PREFIX + "%s/%s/" % (version, commit)
    if not isinstance(ns, str) or not ns.startswith(expected_ns):
        bad("sbom-namespace", "expected prefix %r, got %r" % (expected_ns, ns))

    ci = sbom.get("creationInfo") if isinstance(sbom.get("creationInfo"), dict) else {}
    created = ci.get("created")
    if not isinstance(created, str) or not _CREATED.match(created):
        bad("sbom-created", "creationInfo.created must be UTC YYYY-MM-DDTHH:MM:SSZ, got %r" % (created,))
    creators = ci.get("creators")
    if not isinstance(creators, list) or GENERATOR not in creators:
        bad("sbom-creators", "creationInfo.creators must contain %r, got %r" % (GENERATOR, creators))

    pkgs = sbom.get("packages")
    pkg = pkgs[0] if isinstance(pkgs, list) and len(pkgs) == 1 and isinstance(pkgs[0], dict) else None
    if pkg is None:
        bad("sbom-packages", "expected exactly one package object, got %r" % (pkgs,))
        pkg = {}
    checks = (
        ("name", "man-lang"),
        ("SPDXID", PACKAGE_SPDXID),
        ("versionInfo", version),
        ("downloadLocation", "NOASSERTION"),
        ("filesAnalyzed", True),
        ("licenseConcluded", LICENSE_SPDX),
        ("licenseDeclared", LICENSE_SPDX),
        ("copyrightText", COPYRIGHT),
        ("comment", "host=%s commit=%s llvm=%s" % (host, commit, llvm)),
    )
    for key, want in checks:
        if pkg.get(key) != want:
            bad("sbom-package-%s" % key, "expected %r, got %r" % (want, pkg.get(key)))

    expected_files = {p: f for p, f in declared.items() if p != SBOM_FILE}
    sfiles = sbom.get("files")
    seen = {}
    if not isinstance(sfiles, list):
        bad("sbom-files", "files[] missing or not a list")
        sfiles = []
    for i, fe in enumerate(sfiles):
        if not isinstance(fe, dict):
            bad("sbom-file-%d" % i, "not an object")
            continue
        fn = fe.get("fileName")
        if not is_safe_rel(fn):
            bad("sbom-file-%d" % i, "unsafe/missing fileName %r" % (fn,))
            continue
        if fn in seen:
            bad("sbom-file-duplicate", fn)
            continue
        seen[fn] = fe
        want = expected_files.get(fn)
        if want is None:
            bad("sbom-unexpected-file", fn)
            continue
        want_sha = str(want.get("sha256", "")).lower()
        checksums = fe.get("checksums")
        csum = None
        if isinstance(checksums, list):
            for c in checksums:
                if isinstance(c, dict) and c.get("algorithm") == "SHA256":
                    csum = c.get("checksumValue")
        if csum != want_sha:
            bad("sbom-file-sha256", "%s: expected %s, got %r" % (fn, want_sha, csum))
        if fe.get("SPDXID") != spdx_id(fn):
            bad("sbom-file-SPDXID", "%s: expected %s, got %r" % (fn, spdx_id(fn), fe.get("SPDXID")))
        if fe.get("licenseConcluded") != LICENSE_SPDX:
            bad("sbom-file-license", "%s: expected %s, got %r" % (fn, LICENSE_SPDX, fe.get("licenseConcluded")))
        if fe.get("copyrightText") != COPYRIGHT:
            bad("sbom-file-copyright", "%s: unexpected copyrightText" % fn)
        if fe.get("comment") != "sha256 from package manifest":
            bad("sbom-file-comment", "%s: unexpected comment" % fn)

    missing = sorted(set(expected_files) - set(seen))
    for fn in missing[:5]:
        bad("sbom-missing-file", fn)
    if len(missing) > 5:
        bad("sbom-missing-file", "... and %d more" % (len(missing) - 5))

    rels = sbom.get("relationships")
    if not isinstance(rels, list) or not rels:
        bad("sbom-relationships", "relationships[] missing or empty")
    else:
        desires = {"spdxElementId": DOCUMENT_SPDXID,
                   "relationshipType": "DESCRIBES",
                   "relatedSpdxElement": PACKAGE_SPDXID}
        if rels[0] != desires:
            bad("sbom-describes", "first relationship must be %r, got %r" % (desires, rels[0]))
        contains = {}
        for r in rels[1:]:
            if not isinstance(r, dict):
                bad("sbom-relationship", "non-object relationship %r" % (r,))
                continue
            if (r.get("spdxElementId") != PACKAGE_SPDXID
                    or r.get("relationshipType") != "CONTAINS"):
                bad("sbom-relationship", "unexpected relationship %r" % (r,))
                continue
            contains.setdefault(r.get("relatedSpdxElement"), 0)
            contains[r.get("relatedSpdxElement")] += 1
        for fn in sorted(expected_files):
            sid = spdx_id(fn)
            n = contains.pop(sid, 0)
            if n != 1:
                bad("sbom-contains", "%s: expected exactly one CONTAINS relationship, got %d" % (fn, n))
        for extra in sorted(contains):
            bad("sbom-contains-extra", "%s" % extra)
        if len(rels) != 1 + len(expected_files):
            bad("sbom-relationships-count", "expected %d, got %d" % (1 + len(expected_files), len(rels)))
    return out


def validate_metadata(manifest, sbom, license_text, payload):
    """Validate package metadata against actual file payload.

    manifest: parsed manifest.json (dict)
    sbom: parsed sbom.spdx.json (dict) or None
    license_text: LICENSE text (str) or None
    payload: {path: (size, sha256)} for every package file EXCEPT manifest.json
             (i.e. manifest.files entries + sbom.spdx.json).  sha256 lowercase.

    Returns (findings, info).  Never raises on malformed package data.
    """
    findings = list(manifest_shape_findings(manifest))
    info = {}
    if not isinstance(manifest, dict):
        return findings, info
    version = str(manifest.get("version", ""))
    commit = str(manifest.get("commit", ""))
    host = str(manifest.get("host", ""))
    llvm = str(manifest.get("llvm", ""))
    info.update({"name": "man-lang-%s-%s-portable" % (version, host), "version": version,
                 "commit": commit, "host": host, "llvm": llvm})

    files = manifest.get("files") if isinstance(manifest.get("files"), list) else []
    declared = {}
    for f in files:
        if isinstance(f, dict) and is_safe_rel(f.get("path")) and f.get("path") not in declared:
            sha = f.get("sha256")
            declared[f["path"]] = {"path": f["path"], "bytes": f.get("bytes"),
                                   "sha256": str(sha).lower() if isinstance(sha, str) else ""}

    payload = payload if isinstance(payload, dict) else {}
    info["n_declared"] = len(declared)
    info["n_payload"] = len(payload)

    missing_files = sorted(set(declared) - set(payload))
    extra_files = sorted(set(payload) - set(declared))
    for p in missing_files[:5]:
        findings.append("file-missing: %s (declared in manifest, absent from package)" % p)
    if len(missing_files) > 5:
        findings.append("file-missing: ... and %d more" % (len(missing_files) - 5))
    for p in extra_files[:5]:
        findings.append("unlisted-file: %s (present in package, not in manifest.files)" % p)
    if len(extra_files) > 5:
        findings.append("unlisted-file: ... and %d more" % (len(extra_files) - 5))

    for p in sorted(set(declared) & set(payload)):
        size, sha = payload[p]
        d = declared[p]
        if isinstance(d["bytes"], int) and not isinstance(d["bytes"], bool) and d["bytes"] != size:
            findings.append("file-size-mismatch: %s (manifest %r vs actual %d)" % (p, d["bytes"], size))
        if d["sha256"] and d["sha256"] != str(sha).lower():
            findings.append("file-hash-mismatch: %s (manifest %s vs actual %s)" % (p, d["sha256"], sha))

    if SBOM_FILE not in declared:
        findings.append("manifest-no-sbom: manifest.files does not list %s" % SBOM_FILE)
    if SBOM_FILE not in payload:
        findings.append("sbom-missing: package does not contain %s" % SBOM_FILE)

    if license_text is None:
        findings.append("license-missing: package has no readable LICENSE")
        lic_bytes = 0
        lic_sha = ""
    else:
        lic_bytes = len(license_text.encode("utf-8", errors="replace"))
        lic_sha = payload.get("LICENSE", (0, ""))[1]
        absent = [m for m in LICENSE_MARKERS if m not in license_text]
        if absent:
            findings.append("license-mismatch: LICENSE lacks MITNC-1.0 markers %s" % absent)
        elif "LICENSE" not in declared:
            findings.append("license-unlisted: LICENSE present but not in manifest.files")

    if sbom is None:
        findings.append("sbom-unreadable: %s missing or not valid JSON" % SBOM_FILE)
    elif not isinstance(sbom, dict):
        findings.append("sbom-unreadable: %s is not a JSON object" % SBOM_FILE)
    else:
        findings.extend(_sbom_findings(manifest, sbom, declared))
        info["n_sbom_files"] = len(sbom.get("files", [])) if isinstance(sbom.get("files"), list) else -1

    info["sbom_sha256"] = payload.get(SBOM_FILE, (0, ""))[1]
    info["sbom_bytes"] = payload.get(SBOM_FILE, (0, 0))[0]
    info["license_sha256"] = lic_sha
    info["license_bytes"] = lic_bytes
    return findings, info


def read_tree_payload(tree):
    """{rel: (bytes, sha256)} for every regular file under tree (POSIX rel paths)."""
    payload = {}
    for dirpath, dirnames, filenames in os.walk(tree):
        dirnames.sort()
        for fn in sorted(filenames):
            full = os.path.join(dirpath, fn)
            if not os.path.isfile(full):
                continue
            rel = os.path.relpath(full, tree).replace(os.sep, "/")
            payload[rel] = (os.path.getsize(full), sha256_file(full))
    return payload


def validate_stage_tree(tree):
    """Validate an unpacked full package tree (e.g. stage-full or installed layout)."""
    manifest, err = read_json(os.path.join(tree, MANIFEST_FILE))
    if manifest is None:
        return (["manifest-unreadable: %s (%s)" % (MANIFEST_FILE, err)], {})
    payload = read_tree_payload(tree)
    manifest_entry = payload.pop(MANIFEST_FILE, None)
    sbom, _sbom_err = read_json(os.path.join(tree, SBOM_FILE))
    license_text = read_text(os.path.join(tree, "LICENSE"))
    findings, info = validate_metadata(manifest, sbom, license_text, payload)
    info["manifest_sha256"] = manifest_entry[1] if manifest_entry else ""
    info["manifest_bytes"] = manifest_entry[0] if manifest_entry else 0
    return findings, info


def build_sbom(manifest, created=None, nonce=None):
    """Build the SPDX-2.3 document from an initial manifest (no sbom entry yet).

    Mirrors dist/sbom.ps1 field-for-field:
      name   = man-lang-<version>-<host>-portable  (Windows generator always
               uses the -portable suffix, including full zips; kept for parity)
      files  = manifest.files (all files except manifest.json and sbom.spdx.json)
      rels   = DESCRIBES + CONTAINS per file
    """
    findings = manifest_shape_findings(manifest)
    if isinstance(manifest, dict) and isinstance(manifest.get("files"), list):
        if any(isinstance(f, dict) and f.get("path") == SBOM_FILE for f in manifest["files"]):
            findings.append("manifest-already-lists-sbom: generate SBOM before adding it to manifest.files")
    if findings:
        raise ValueError("invalid manifest for SBOM generation: " + "; ".join(findings))

    version = str(manifest["version"])
    commit = str(manifest["commit"])
    host = str(manifest["host"])
    llvm = str(manifest["llvm"])
    if created is None:
        created = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    if nonce is None:
        nonce = str(uuid.uuid4())

    file_entries = []
    relationships = []
    for f in manifest["files"]:
        path = f["path"]
        sid = spdx_id(path)
        file_entries.append({
            "fileName": path,
            "SPDXID": sid,
            "checksums": [{"algorithm": "SHA256", "checksumValue": str(f["sha256"]).lower()}],
            "licenseConcluded": LICENSE_SPDX,
            "copyrightText": COPYRIGHT,
            "comment": "sha256 from package manifest",
        })
        relationships.append({
            "spdxElementId": PACKAGE_SPDXID,
            "relationshipType": "CONTAINS",
            "relatedSpdxElement": sid,
        })

    return {
        "spdxVersion": "SPDX-2.3",
        "dataLicense": "CC0-1.0",
        "SPDXID": DOCUMENT_SPDXID,
        "name": "man-lang-%s-%s-portable" % (version, host),
        "documentNamespace": NAMESPACE_PREFIX + "%s/%s/%s" % (version, commit, nonce),
        "creationInfo": {"created": created, "creators": [GENERATOR]},
        "packages": [{
            "name": "man-lang",
            "SPDXID": PACKAGE_SPDXID,
            "versionInfo": version,
            "downloadLocation": "NOASSERTION",
            "filesAnalyzed": True,
            "licenseConcluded": LICENSE_SPDX,
            "licenseDeclared": LICENSE_SPDX,
            "copyrightText": COPYRIGHT,
            "comment": "host=%s commit=%s llvm=%s" % (host, commit, llvm),
        }],
        "files": file_entries,
        "relationships": [{
            "spdxElementId": DOCUMENT_SPDXID,
            "relationshipType": "DESCRIBES",
            "relatedSpdxElement": PACKAGE_SPDXID,
        }] + relationships,
    }
