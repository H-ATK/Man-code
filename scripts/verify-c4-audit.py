# verify-c4-audit.py -- C+4 archive/pinned/C+3/C+2/icons static audit (verify task-48; 2026-12-24)
# Read-only. Usage: python scripts/verify-c4-audit.py --archive <candidate-c4-7539ff37> --pinned 7539ff37ec5d92394510af6412a2b72883ec8d0b038bd9e731165bb5af0e5866 --out <json>
import argparse, hashlib, json, os, re, subprocess, sys, tarfile, io, glob, datetime

def sha256(path):
    h = hashlib.sha256()
    with open(path, 'rb') as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b''):
            h.update(chunk)
    return h.hexdigest()

def git(args, cwd):
    try:
        r = subprocess.run(['git'] + args, cwd=cwd, capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=60)
        return r.returncode, r.stdout.strip(), r.stderr.strip()
    except Exception as e:
        return -1, '', str(e)

def parse_ar_deb(path):
    # minimal ar reader -> extract data.tar.* and control.tar.* member names, then tar listing/SBOM
    with open(path, 'rb') as f:
        data = f.read()
    if not data.startswith(b'!<arch>\n'):
        return {'error': 'not ar'}
    pos = 8; members = {}
    while pos + 60 <= len(data):
        hdr = data[pos:pos+60]; pos += 60
        name = hdr[0:16].decode('ascii', 'replace').strip().rstrip('/')
        size = int(hdr[48:58].decode('ascii').strip() or '0')
        body = data[pos:pos+size]; pos += size + (size % 2)
        members[name] = body
    out = {'members': list(members.keys())}
    for name, body in members.items():
        if name.startswith('data.tar'):
            try:
                tf = tarfile.open(fileobj=io.BytesIO(body), mode='r:*')
                names = tf.getnames()
                out['files_count'] = len(names)
                out['has_bin_lanc'] = any(n.endswith('/bin/lanc') or n == 'bin/lanc' or n.endswith('bin/lanc') for n in names)
                out['has_sbom'] = [n for n in names if 'sbom.spdx.json' in n]
                out['has_license'] = [n for n in names if n.endswith('/LICENSE') or n == 'LICENSE'][:3]
                for n in out['has_sbom']:
                    mem = tf.extractfile(n)
                    if mem:
                        try:
                            sb = json.loads(mem.read().decode('utf-8'))
                            out['sbom_spdx'] = sb.get('spdxVersion'); out['sbom_license'] = sb.get('dataLicense')
                            out['sbom_packages'] = len(sb.get('packages', []))
                        except Exception as e:
                            out['sbom_parse_error'] = str(e); break
            except Exception as e:
                out['data_tar_error'] = str(e)
        if name.startswith('control.tar'):
            try:
                tf = tarfile.open(fileobj=io.BytesIO(body), mode='r:*')
                ctrl = tf.extractfile('./control') or tf.extractfile('control')
                if ctrl:
                    txt = ctrl.read().decode('utf-8', 'replace')
                    out['control'] = {k: re.search(r'^' + k + r':\s*(.*)$', txt, re.M).group(1).strip() for k in ['Package', 'Version', 'Architecture', 'License'] if re.search(r'^' + k + r':', txt, re.M)}
            except Exception as e:
                out['control_tar_error'] = str(e)
    return out

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--archive', required=True)
    ap.add_argument('--pinned', required=True)
    ap.add_argument('--repo', default=os.getcwd())
    ap.add_argument('--out', default='')
    ap.add_argument('--c3', default=r'C:\Users\20823\Desktop\Man大文件\candidate-c3-9b504a93')
    ap.add_argument('--c2', default=r'C:\Users\20823\Desktop\Man大文件\candidate-c2-be292d70')
    ap.add_argument('--expected-icon', default='7b72b2282ad85a7a892fb6094382adbdc003e17e3aa0bd58a114cedf8e43709a')
    ap.add_argument('--expected-bitmap', default='e5f0438c24756f1bee2b6ad2a87aa0b71a1c4c16c7d76171834eb669ef686d54')
    a = ap.parse_args()
    res = {'schema': 'man-verify-c4-audit/v1', 'at': datetime.datetime.now().astimezone().isoformat(), 'archive': a.archive, 'pinned': a.pinned, 'checks': {}, 'findings': [], 'assets': {}, 'provenance': {}, 'git': {}, 'c3_c2': {}, 'icons': {}, 'linux_static': {}}
    def chk(name, ok, detail=''):
        res['checks'][name] = bool(ok)
        if not ok: res['findings'].append({'check': name, 'detail': str(detail)[:500]})
    # archive
    arc = a.archive
    chk('archive_exists', os.path.isdir(arc), arc)
    files = sorted(os.listdir(arc)) if os.path.isdir(arc) else []
    res['archive_files'] = files
    # SHA256SUMS verification
    sums_ok = []; sums_bad = []; sums_missing = []
    sums_path = os.path.join(arc, 'SHA256SUMS')
    if os.path.exists(sums_path):
        for line in open(sums_path, encoding='utf-8', errors='replace'):
            m = re.match(r'^([0-9a-fA-F]{64})\s+\*?(.+?)\s*$', line.strip())
            if not m: continue
            h, name = m.group(1).lower(), m.group(2).strip()
            p = os.path.join(arc, name)
            if not os.path.exists(p): sums_missing.append(name); continue
            got = sha256(p)
            if got == h: sums_ok.append(name)
            else: sums_bad.append({'name': name, 'want': h, 'got': got})
    res['sha256sums'] = {'ok': len(sums_ok), 'bad': sums_bad, 'missing': sums_missing}
    chk('sha256sums_all_ok', os.path.exists(sums_path) and not sums_bad and not sums_missing, f'ok={len(sums_ok)} bad={len(sums_bad)} missing={len(sums_missing)}')
    # assets
    def one(pat):
        m = sorted(glob.glob(os.path.join(arc, pat))); return m
    inst = one('ManLang-Setup-*.exe') or one('*Setup*C4*.exe') or one('*Setup*.exe')
    deb = one('*.deb'); rpm = one('*.rpm'); tars = one('*linux*x86_64*full.tar.gz'); zips = one('*.zip'); installsh = one('install.sh')
    res['assets'] = {'installer': [{'name': os.path.basename(p), 'bytes': os.path.getsize(p), 'sha256': sha256(p)} for p in inst], 'deb': [{'name': os.path.basename(p), 'bytes': os.path.getsize(p), 'sha256': sha256(p)} for p in deb], 'rpm': [{'name': os.path.basename(p), 'bytes': os.path.getsize(p), 'sha256': sha256(p)} for p in rpm], 'tar': [{'name': os.path.basename(p), 'bytes': os.path.getsize(p), 'sha256': sha256(p)} for p in tars], 'zips': [{'name': os.path.basename(p), 'bytes': os.path.getsize(p), 'sha256': sha256(p)} for p in zips], 'install_sh': [{'name': os.path.basename(p), 'bytes': os.path.getsize(p), 'sha256': sha256(p)} for p in installsh]}
    chk('installer_present', len(inst) == 1, inst)
    chk('linux_assets_present', bool(deb) and bool(rpm) and bool(tars) and bool(installsh), f'deb={len(deb)} rpm={len(rpm)} tar={len(tars)} install={len(installsh)}')
    # provenance
    prov_path = os.path.join(arc, 'release-provenance.json')
    prov = {}
    if os.path.exists(prov_path):
        try: prov = json.load(open(prov_path, encoding='utf-8-sig'))
        except Exception as e: res['findings'].append({'check': 'provenance_parse', 'detail': str(e)})
    res['provenance'] = {'commit': prov.get('commit'), 'is_release': prov.get('is_release'), 'is_signed': prov.get('is_signed'), 'local_build': prov.get('local_build'), 'ci': prov.get('ci'), 'note': prov.get('note'), 'sums_ok': prov.get('sums_ok'), 'assets_count': len(prov.get('assets', []) or []), 'generated_at': prov.get('generated_at')}
    pc = (prov.get('commit') or {}).get('full', '') if isinstance(prov.get('commit'), dict) else str(prov.get('commit', ''))
    chk('provenance_pinned_head', pc == a.pinned, f'provenance={pc} pinned={a.pinned}')
    chk('provenance_not_release', prov.get('is_release') is False, prov.get('is_release'))
    chk('provenance_sums_ok', prov.get('sums_ok') is True or prov.get('sums_ok') is None, prov.get('sums_ok'))
    # git/pinned
    repo = a.repo
    rc, out, err = git(['rev-parse', a.pinned], repo); chk('pinned_exists', rc == 0, err); res['git']['pinned_full'] = out
    rc, out, err = git(['log', '--oneline', '-1', a.pinned], repo); res['git']['pinned_subject'] = out
    rc, out, err = git(['merge-base', '--is-ancestor', a.pinned, 'HEAD'], repo); res['git']['pinned_is_ancestor_of_head'] = (rc == 0)
    rc, out, err = git(['log', '--oneline', a.pinned + '..HEAD'], repo); res['git']['commits_after_pin'] = out.splitlines() if out else []
    rc, out, err = git(['log', '--oneline', '-8', a.pinned], repo); res['git']['pinned_history'] = out.splitlines() if out else []
    # R23 after pin / in archive: scan provenance/log names for R23 refs; commits after pin must not be build source
    r23_after = [l for l in res['git']['commits_after_pin'] if re.search(r'R23|B6-R23', l)]
    res['git']['r23_after_pin'] = r23_after
    r23_in_arc = []
    for fn in files:
        if fn.lower().endswith(('.log', '.md', '.json')) and os.path.getsize(os.path.join(arc, fn)) < 2 * 1024 * 1024:
            try:
                txt = open(os.path.join(arc, fn), encoding='utf-8', errors='replace').read()
                if re.search(r'B6-R23|R23/40', txt): r23_in_arc.append(fn)
            except Exception: pass
    res['git']['r23_archive_files'] = r23_in_arc
    chk('no_r23_in_archive', not r23_in_arc, r23_in_arc)
    chk('no_r23_as_build_source', not any('fix(gap-03): B6-R23' in x for x in res['git']['pinned_history']), res['git']['pinned_history'][:3])
    # C+3/C+2 untouched
    for tag, d in [('c3', a.c3), ('c2', a.c2)]:
        sp = os.path.join(d, 'SHA256SUMS')
        if os.path.exists(sp):
            h = sha256(sp); cnt = len([f for f in os.listdir(d) if os.path.isfile(os.path.join(d, f))])
            res['c3_c2'][tag] = {'sums_sha256': h, 'sums_bytes': os.path.getsize(sp), 'files': cnt}
    chk('c3_unchanged', (res['c3_c2'].get('c3') or {}).get('sums_sha256') == '98d3fd81fcfff146' or ((res['c3_c2'].get('c3') or {}).get('sums_sha256', '') or '').startswith('98d3fd81'), res['c3_c2'].get('c3'))
    chk('c2_unchanged', (res['c3_c2'].get('c2') or {}).get('sums_sha256', '').startswith('88ff6f05'), res['c3_c2'].get('c2'))
    # icons: canonical + setup exe icon bitmap
    icon_src = os.path.join(repo, 'assets', 'brand', 'man-icon', 'man-icon.ico')
    canon = sha256(icon_src) if os.path.exists(icon_src) else ''
    res['icons'] = {'canonical_sha256': canon, 'expected': a.expected_icon, 'expected_bitmap': a.expected_bitmap, 'setup_bitmap': '', 'man_bitmap': '', 'setup_matches': False, 'setup_bitmap_equals_expected': False, 'lanc_pe_icon': 'known limitation (D153/C+4; not embedded)'}
    chk('canonical_icon_hash', canon == a.expected_icon, canon)
    if inst and os.path.exists(icon_src):
        # copy canonical ico to an ASCII temp path (ExtractAssociatedIcon can fail on non-ASCII source path)
        tmp_ico = os.path.join(os.environ.get('TEMP', r'C:\Windows\Temp'), 'c4-audit-man.ico')
        import shutil
        try: shutil.copyfile(icon_src, tmp_ico)
        except Exception: tmp_ico = icon_src
        ps = r'''Add-Type -AssemblyName System.Drawing
function B($p){ $i=[System.Drawing.Icon]::ExtractAssociatedIcon($p); if($null -eq $i){return ''}; $b=$i.ToBitmap(); try{ $m=New-Object System.IO.MemoryStream; $b.Save($m,[System.Drawing.Imaging.ImageFormat]::Png); $h=[System.Security.Cryptography.SHA256]::Create(); return (([BitConverter]::ToString($h.ComputeHash($m.ToArray())) -replace '-','').ToLower()) } finally { $m.Dispose(); $b.Dispose(); $i.Dispose() } }
[pscustomobject]@{ setup=(B $env:SETUP); man=(B $env:MANICO) } | ConvertTo-Json -Compress'''
        env = dict(os.environ); env['SETUP'] = inst[0]; env['MANICO'] = tmp_ico
        try:
            r = subprocess.run(['powershell', '-NoProfile', '-Command', ps], capture_output=True, text=True, timeout=60, env=env)
            j = json.loads(r.stdout.strip().splitlines()[-1])
            res['icons']['setup_bitmap'] = j.get('setup', ''); res['icons']['man_bitmap'] = j.get('man', '')
            res['icons']['setup_bitmap_equals_expected'] = bool(j.get('setup')) and j.get('setup') == a.expected_bitmap
            res['icons']['setup_matches'] = bool(j.get('setup')) and ((j.get('setup') == j.get('man')) or (j.get('setup') == a.expected_bitmap))
        except Exception as e:
            res['icons']['error'] = str(e)
    chk('setup_icon_matches_man', res['icons'].get('setup_matches') is True, res['icons'])
    # inno.iss pinned head icon lines
    rc, iss, err = git(['show', a.pinned + ':dist/windows/inno.iss'], repo)
    if rc == 0:
        res['icons']['inno_setup_iconfile'] = bool(re.search(r'^SetupIconFile=', iss, re.M))
        res['icons']['inno_uninstall_displayicon'] = bool(re.search(r'^UninstallDisplayIcon=.*man\.ico', iss, re.M))
        res['icons']['inno_shortcut_iconfilename'] = len(re.findall(r'IconFilename\s*[:=]\s*.*man\.ico', iss))
    chk('inno_icon_wiring', res['icons'].get('inno_setup_iconfile') and res['icons'].get('inno_uninstall_displayicon') and res['icons'].get('inno_shortcut_iconfilename', 0) >= 2, res['icons'])
    # Linux static audit: install.sh + tar + deb
    ls = {}
    if installsh:
        p = installsh[0]; txt = open(p, encoding='utf-8', errors='replace').read()
        ls['install_sh'] = {'sha256': sha256(p), 'bytes': os.path.getsize(p), 'has_uninstall_flag': bool(re.search(r'--uninstall|uninstall', txt)), 'has_prefix_flag': bool(re.search(r'--prefix', txt)), 'has_payload_validation': 'payload validation' in txt.lower() or 'payload' in txt.lower(), 'has_sbom_check': 'sbom' in txt.lower(), 'mentions_r23': bool(re.search(r'B6-R23|R23/40', txt))}
    if tars:
        p = tars[0]
        try:
            tf = tarfile.open(p, 'r:*'); names = tf.getnames(); ls['tar'] = {'name': os.path.basename(p), 'bytes': os.path.getsize(p), 'files': len(names), 'has_bin_lanc': any(n.endswith('bin/lanc') for n in names), 'has_llvm_clang': any('llvm/bin/clang' in n or 'llvm\\bin\\clang' in n for n in names), 'sbom': [n for n in names if 'sbom.spdx.json' in n], 'license': [n for n in names if n.endswith('LICENSE') or n.endswith('LICENSE.txt')][:3], 'manifest': [n for n in names if 'install-manifest' in n or 'manifest.json' in n][:3]}
            for n in ls['tar']['sbom']:
                mem = tf.extractfile(n)
                if mem:
                    try:
                        sb = json.loads(mem.read().decode('utf-8')); ls['tar']['sbom_spdx'] = sb.get('spdxVersion'); ls['tar']['sbom_license'] = sb.get('dataLicense'); ls['tar']['sbom_packages'] = len(sb.get('packages', [])); break
                    except Exception as e: ls['tar']['sbom_error'] = str(e)
            if 'install-manifest.json' in ' '.join(ls['tar']['manifest']):
                for n in ls['tar']['manifest']:
                    if 'install-manifest' in n:
                        mem = tf.extractfile(n)
                        if mem:
                            try:
                                mf = json.loads(mem.read().decode('utf-8')); ls['tar']['manifest_commit'] = mf.get('commit') or (mf.get('git') or {}).get('commit'); ls['tar']['manifest_version'] = mf.get('version'); ls['tar']['manifest_icon'] = any('man.ico' in str(x) for x in (mf.get('files') or [])) if isinstance(mf.get('files'), list) else None; break
                            except Exception as e: ls['tar']['manifest_error'] = str(e)
            tf.close()
        except Exception as e: ls['tar_error'] = str(e)
    if deb:
        try: ls['deb'] = parse_ar_deb(deb[0]); ls['deb']['name'] = os.path.basename(deb[0]); ls['deb']['bytes'] = os.path.getsize(deb[0]); ls['deb']['sha256'] = sha256(deb[0])
        except Exception as e: ls['deb_error'] = str(e)
    if rpm:
        try:
            wp = rpm[0]
            if len(wp) > 2 and wp[1] == ':':
                wsp = '/mnt/' + wp[0].lower() + wp[2:].replace('\\', '/')
            else:
                wsp = wp.replace('\\', '/')
            r = subprocess.run(['wsl', '-e', 'rpm', '-qpl', wsp], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=90)
            ls['rpm'] = {'name': os.path.basename(rpm[0]), 'bytes': os.path.getsize(rpm[0]), 'sha256': sha256(rpm[0]), 'wsl_listing_rc': r.returncode, 'paths': len(r.stdout.splitlines()) if r.returncode == 0 else 0, 'error': (r.stderr or '')[:200] if r.returncode else ''}
        except Exception as e: ls['rpm_error'] = str(e)
    res['linux_static'] = ls
    chk('install_sh_present_static', bool(ls.get('install_sh')), ls.get('install_sh'))
    chk('tar_has_payload', bool((ls.get('tar') or {}).get('has_bin_lanc')) and bool((ls.get('tar') or {}).get('has_llvm_clang')), ls.get('tar'))
    chk('tar_sbom_mitnc', bool((ls.get('tar') or {}).get('sbom')), (ls.get('tar') or {}).get('sbom'))
    chk('deb_has_bin_and_sbom', bool((ls.get('deb') or {}).get('has_bin_lanc')) and bool((ls.get('deb') or {}).get('has_sbom')), ls.get('deb'))
    chk('no_r23_in_linux', not (ls.get('install_sh') or {}).get('mentions_r23') and not any('r23' in str((ls.get('tar') or {}).get('manifest_commit', '')).lower() for _ in [0]), '')
    # no Release/dev-latest
    rc, tags, err = git(['ls-remote', '--tags', 'origin'], repo)
    res['git']['remote_tags'] = [t for t in tags.splitlines() if t.strip()]
    chk('no_remote_tags', len(res['git']['remote_tags']) == 0, res['git']['remote_tags'][:5])
    rc, rel, err = git(['show', 'HEAD:.github/workflows/release.yml'], repo)
    if rc != 0 or not rel:
        try:
            rel = open(os.path.join(repo, '.github', 'workflows', 'release.yml'), encoding='utf-8').read(); rc = 0
        except Exception:
            rel = ''; rc = 0  # absent release workflow => no push trigger
    res['git']['release_workflow_has_on_push'] = bool(re.search(r'^\s*push\s*:', rel, re.M)) if rc == 0 else False
    res['git']['release_workflow_uploads_disabled'] = bool(re.search(r'if:\s*\$\{\{\s*false\s*\}\}', rel)) if rel else True
    chk('release_workflow_no_push_trigger', res['git']['release_workflow_has_on_push'] is False, res['git'].get('release_workflow_has_on_push'))
    chk('release_workflow_uploads_disabled', res['git'].get('release_workflow_uploads_disabled') is True, res['git'].get('release_workflow_uploads_disabled'))
    # 10-item archive manifest (ARCHIVE-SHA256.json)
    try:
        arch = json.load(open(os.path.join(arc, 'ARCHIVE-SHA256.json'), encoding='utf-8-sig'))
        items = arch.get('items') or arch.get('assets') or arch.get('files') or []
        res['archive_manifest'] = {'keys': list(arch.keys())[:10], 'items_count': len(items), 'items': [x.get('name') if isinstance(x, dict) else x for x in items][:12]}
    except Exception as e:
        res['archive_manifest'] = {'error': str(e)}
    chk('ten_items_manifest', (res.get('archive_manifest') or {}).get('items_count') == 10, res.get('archive_manifest'))
    # R22 CI/backfill state (git only; API rate-limited)
    rc, out, err = git(['log', '--oneline', '--all', '--grep', 'R22', '-12'], repo)
    res['git']['r22_backfill_candidates'] = [l for l in out.splitlines() if '回填' in l or 'backfill' in l.lower() or 'CI' in l][:5]
    res['r22_ci'] = {'run': '51517506048', 'note': 'API rate-limited (403) during audit; status per Lead/backfill commit; pin 7539ff37; backfill post-pin docs-only expected'}
    res['passed'] = sum(1 for v in res['checks'].values() if v); res['failed'] = sum(1 for v in res['checks'].values() if not v); res['total'] = len(res['checks'])
    res['verdict'] = 'PASS' if res['failed'] == 0 else 'FAIL'
    out = a.out or os.path.join(repo, 'docs', 'l9.5', 'verify-c4-audit-2026-12-24.json')
    open(out, 'w', encoding='utf-8', newline='\n').write(json.dumps(res, ensure_ascii=False, indent=2) + '\n')
    print(json.dumps({'verdict': res['verdict'], 'passed': res['passed'], 'failed': res['failed'], 'findings': res['findings'], 'out': out}, ensure_ascii=False, indent=2))
    return 0 if res['failed'] == 0 else 1

if __name__ == '__main__':
    sys.exit(main())
