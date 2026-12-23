#!/usr/bin/env python3
"""C+3 10-item delivery consistency checker (verify-release; read-only).

Checks an archive directory (or unzipped delivery dir) for C+3 (D114):
  10 items = 6 binaries + SHA256SUMS + SHA256SUMS-linux + install.sh + release-provenance.json
  - SHA256SUMS / SHA256SUMS-linux: every listed file exists & sha matches; union = 6 binaries + install.sh;
    install.sh listed and its sha256 == --expect-install-sha (delivery/retest hash).
  - release-provenance.json: commit.short == --expect-commit; assets (files except sums/provenance) = 6 binaries + install.sh;
    sums_ok=true; unlisted_in_sums=[]; is_signed=false; is_release=false; asset sha matches disk.
  - ARCHIVE-SHA256.json (optional): files match 10 items and hashes.
  - Extra allowed archive docs: ARCHIVE-README.md, ARCHIVE-SHA256.json, *.log, README, run*.sh (not counted).
No writes to the archive; only writes --json (optional).
"""
import argparse, hashlib, json, os, sys

BINARIES = [
    'man-lang-0.1.0-linux-x86_64-full.tar.gz',
    'man-lang_0.1.0_amd64.deb',
    'man-lang-0.1.0-1.x86_64.rpm',
    'man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip',
    'man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip',
    'ManLang-Setup-0.1.0-x64.exe',
]
SUMS = ['SHA256SUMS', 'SHA256SUMS-linux']
ALLOW_EXTRA = {'ARCHIVE-README.md', 'ARCHIVE-SHA256.json', 'README.md', 'README', 'LOCAL-BUILD.md', 'download.log', 'audit-step.log', 'archive-audit-step.log', 'rpm-wsl-audit.log', 'postprocess-step.log', 'provenance-step.log'}  # *.log also allowed below

def sha256(p):
    h = hashlib.sha256()
    with open(p, 'rb') as f:
        for c in iter(lambda: f.read(1 << 20), b''): h.update(c)
    return h.hexdigest()

def parse_sums(path):
    out = []
    for ln in open(path, encoding='utf-8'):
        ln = ln.strip()
        if not ln: continue
        parts = ln.split(None, 1)
        if len(parts) != 2: return None, f'bad line: {ln[:80]}'
        out.append((parts[1].lstrip('*'), parts[0].lower()))
    return out, None

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--dir', required=True)
    ap.add_argument('--expect-commit', required=True)
    ap.add_argument('--expect-install-sha', default='')
    ap.add_argument('--items', type=int, default=10)
    ap.add_argument('--json', default='')
    a = ap.parse_args()
    d = os.path.abspath(a.dir)
    findings, checks = [], []
    def chk(cid, ok, detail):
        checks.append({'id': cid, 'ok': bool(ok), 'detail': detail})
        if not ok: findings.append({'id': cid, 'detail': detail})
    exp = a.expect_commit[:8].lower()
    has_installer = a.items >= 10
    # 1) items
    listing = sorted(f for f in os.listdir(d) if os.path.isfile(os.path.join(d, f)))
    allow = set(ALLOW_EXTRA) | {f for f in listing if f.endswith('.log') or f.startswith('install-verify-artifacts')}
    expected = set(BINARIES + SUMS + ['release-provenance.json'] + (['install.sh'] if has_installer else []))
    extras = sorted(set(listing) - expected - allow)
    missing = sorted(expected - set(listing))
    chk('items-set', not missing and not extras and (len(listing) - len(set(listing) & allow)) == a.items,
        f'files={len(listing)} items={a.items} missing={missing} extras={extras} allowed_extra={sorted(set(listing) & allow)}')
    # 2) sums
    union = set()
    for sn in SUMS:
        p = os.path.join(d, sn)
        if not os.path.exists(p):
            chk('sums-' + sn, False, 'missing'); continue
        ents, err = parse_sums(p)
        if err:
            chk('sums-' + sn, False, err); continue
        bad = []
        for name, h in ents:
            fp = os.path.join(d, name)
            if not os.path.exists(fp): bad.append(name + ':missing'); continue
            if sha256(fp) != h: bad.append(name + ':sha-mismatch')
            union.add(name)
        chk('sums-' + sn, not bad, f'entries={len(ents)} bad={bad}')
    exp_union = set(BINARIES) | ({'install.sh'} if has_installer else set())
    chk('sums-union', union == exp_union, f'union={sorted(union)} expected={sorted(exp_union)}')
    # 3) install.sh hash in sums & disk
    if has_installer:
        p = os.path.join(d, 'install.sh')
        if os.path.exists(p):
            ish = sha256(p)
            chk('install-sh-sha', (not a.expect_install_sha) or ish == a.expect_install_sha.lower(), f'sha256={ish} expected={a.expect_install_sha}')
            listed = []
            for sn in SUMS:
                ents, _ = parse_sums(os.path.join(d, sn))
                listed += [h for n, h in (ents or []) if n == 'install.sh']
            chk('install-sh-in-sums', bool(listed) and all(h == ish for h in listed), f'listed_hashes={listed}')
        else:
            chk('install-sh-sha', False, 'install.sh missing')
    # 4) provenance
    pp = os.path.join(d, 'release-provenance.json')
    if os.path.exists(pp):
        pr = json.load(open(pp, encoding='utf-8'))
        c = pr.get('commit', {}); cshort = (c.get('short') or c.get('full', '')[:8] or '').lower()
        chk('provenance-commit', cshort == exp, f'commit.short={cshort} expected={exp}')
        exp_prov = set(exp_union) | set(SUMS)  # provenance lists sums too (C+2: 8 assets = 6 binaries + 2 sums; C+3: 9 = +install.sh)
        pnames = sorted(x.get('name') for x in pr.get('assets', []))
        chk('provenance-assets', pnames == sorted(exp_prov), f'assets={pnames} expected={sorted(exp_prov)}')
        bad = []
        for x in pr.get('assets', []):
            fp = os.path.join(d, x.get('name', ''))
            if not os.path.exists(fp) or sha256(fp) != (x.get('sha256') or '').lower(): bad.append(x.get('name'))
        chk('provenance-hashes', not bad, f'bad={bad}')
        chk('provenance-sums-ok', pr.get('sums_ok') is True, f'sums_ok={pr.get("sums_ok")}')
        chk('provenance-unlisted', (pr.get('unlisted_in_sums') or []) == [], f'unlisted={pr.get("unlisted_in_sums")}')
        chk('provenance-flags', pr.get('is_signed') is False and pr.get('is_release') is False, f'is_signed={pr.get("is_signed")} is_release={pr.get("is_release")}')
    else:
        chk('provenance', False, 'release-provenance.json missing')
    # 5) archive sha (optional)
    ap_ = os.path.join(d, 'ARCHIVE-SHA256.json')
    if os.path.exists(ap_):
        ar = json.load(open(ap_, encoding='utf-8'))
        anames = sorted(x.get('name') for x in ar.get('files', []))
        chk('archive-files', anames == sorted(expected), f'files={anames} expected={sorted(expected)}')
        bad = [x.get('name') for x in ar.get('files', []) if not os.path.exists(os.path.join(d, x.get('name', ''))) or sha256(os.path.join(d, x.get('name', ''))) != (x.get('sha256') or '').lower()]
        chk('archive-hashes', not bad, f'bad={bad}')
    else:
        checks.append({'id': 'archive-files', 'ok': None, 'detail': 'ARCHIVE-SHA256.json absent (optional for pre-archive dir)'})
    ok = not findings
    res = {'schema': 'man-c3-10-consistency/v1', 'dir': d, 'expect_commit': exp, 'expect_install_sha': a.expect_install_sha,
           'items': a.items, 'pass': ok, 'checks': checks, 'findings': findings}
    if a.json:
        json.dump(res, open(a.json, 'w', encoding='utf-8', newline='\n'), ensure_ascii=False, indent=2)
    print(('PASS' if ok else 'FAIL') + f': {sum(1 for c in checks if c["ok"])} ok / {len(findings)} findings; items={a.items}; commit={exp}')
    for c in checks:
        if c['ok'] is False: print('  FAIL', c['id'], '|', c['detail'])
    sys.exit(0 if ok else 1)

if __name__ == '__main__':
    main()
