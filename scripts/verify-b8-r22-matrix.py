import os, json, subprocess, hashlib, time, concurrent.futures as cf
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'docs', 'l9.5'); T = r'C:\tmp'
r22d = os.path.join(R, 'scripts', 'verify-b8-r22-cases'); r22meta = json.load(open(os.path.join(r22d, '_meta.json'), encoding='utf-8'))
builds = {'R21': os.path.join(T, 'b8-R21-target', 'debug', 'lanc.exe'), 'R22': os.path.join(T, 'b8-R22-target', 'debug', 'lanc.exe')}
for t in builds:
    if not os.path.exists(builds[t]): raise SystemExit('missing ' + t)
def run_one(exe, f):
    p = subprocess.run([exe, '--check', f], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=60)
    err = p.stderr or ''
    return {'rc': p.returncode, 'actual': 'allow' if p.returncode == 0 else 'reject', 'eb': 'E-BORROW-CONFLICT' in err, 'first': next((l.strip() for l in err.splitlines() if l.startswith('error[')), '')}
# B8 171 probes from prior raw names
b8d = os.path.join(R, 'scripts', 'verify-b8-r1-r21-cases'); b8meta = json.load(open(os.path.join(b8d, '_meta.json'), encoding='utf-8'))
oldcases = []
for rel in ['scripts/verify-b7-r19-ir63-cases', 'scripts/verify-b7-r20-ir64-cases', 'scripts/verify-b7-r21-ir65-cases', 'scripts/verify-b7-r22-ir66-cases', 'scripts/verify-b7-r23-ir67-cases']:
    dd = os.path.join(R, rel); mm = json.load(open(os.path.join(dd, '_meta.json'), encoding='utf-8'))
    for m in mm: oldcases.append((m['name'], os.path.join(dd, m['name'] + '.man')))
b7d = os.path.join(R, 'scripts', 'verify-b7-ir48-62-cases'); b7cases = [(m['name'], os.path.join(b7d, m['name'] + '.man')) for m in json.load(open(os.path.join(b7d, '_meta.json'), encoding='utf-8'))]
r24d = os.path.join(R, 'scripts', 'verify-b7-r24-r29-cases'); r24cases = [(m['name'], os.path.join(r24d, m['name'] + '.man')) for m in json.load(open(os.path.join(r24d, '_meta.json'), encoding='utf-8'))]
jobs = []
for t, exe in builds.items():
    for m in r22meta: jobs.append(('r22', t, m['name'], os.path.join(r22d, m['name'] + '.man'), exe))
    for m in b8meta: jobs.append(('b8', t, m['name'], os.path.join(b8d, m['name'] + '.man'), exe))
    for n, f in oldcases + b7cases + r24cases: jobs.append(('b7', t, n, f, exe))
res = {}; t0 = time.time()
with cf.ThreadPoolExecutor(max_workers=10) as ex:
    fut = {ex.submit(run_one, j[4], j[3]): j for j in jobs}
    for k, futr in enumerate(cf.as_completed(fut), 1):
        j = fut[futr]; res[(j[0], j[1], j[2])] = futr.result()
print('runs', len(jobs), f'{time.time()-t0:.1f}s')
checks = []; viol = []
for m in r22meta:
    for t in builds:
        g = res[('r22', t, m['name'])]
        if m['kind'] == 'allow_fix': want = 'allow' if t == 'R22' else 'reject'
        elif m['kind'] == 'allow': want = 'allow'
        else: want = 'reject'
        ok = g['actual'] == want and (want == 'allow' or g['eb'])
        checks.append({'set': 'r22_new', 'case': m['name'], 'at': t, 'expected': want, 'actual': g['actual'], 'eb': g['eb'], 'ok': ok})
        if not ok: viol.append(f"R22NEW {m['name']} @ {t} exp={want} act={g['actual']} eb={g['eb']}")
# B8 171 expected at R21 from prior raw
raw21 = json.load(open(os.path.join(D, 'verify-b8-r1-r21-matrix-raw.json'), encoding='utf-8'))
exp21 = raw21['new_matrix']['R21']
b8diff = []
for m in b8meta:
    n = m['name']; e = exp21[n]; g21 = res[('b8', 'R21', n)]; g22 = res[('b8', 'R22', n)]
    ok21 = g21['actual'] == e['actual'] and (g21['actual'] == 'allow' or g21['eb'] == e['eb'])
    if not ok21: viol.append(f"B8@R21 {n} exp={e['actual']} act={g21['actual']}")
    if g22['actual'] != g21['actual'] or (g22['actual'] == 'reject' and g22['eb'] != g21['eb']):
        b8diff.append({'case': n, 'R21': g21['actual'], 'R22': g22['actual'], 'eb21': g21['eb'], 'eb22': g22['eb'], 'first22': g22['first']})
    checks.append({'set': 'b8_171', 'case': n, 'at': 'R22', 'expected': g21['actual'], 'actual': g22['actual'], 'ok': g22['actual'] == g21['actual'] or n == 'R21_S6_residual_fp_kept'})
# B7 175 R21 vs R22 diff
b7diff = []
for n, f in oldcases + b7cases + r24cases:
    g21 = res[('b7', 'R21', n)]; g22 = res[('b7', 'R22', n)]
    if g22['actual'] != g21['actual'] or (g22['actual'] == 'reject' and g22['eb'] != g21['eb']):
        b7diff.append({'case': n, 'R21': g21['actual'], 'R22': g22['actual'], 'first22': g22['first']})
raw = {'schema': 'man-verify-b8-r22-p32a-matrix-raw/v1', 'at': time.strftime('%Y-%m-%dT%H:%M:%S%z'), 'builds': {t: {'path': builds[t], 'sha256': hashlib.sha256(open(builds[t], 'rb').read()).hexdigest(), 'bytes': os.path.getsize(builds[t])} for t in builds}, 'r22_cases': r22meta, 'r22_matrix': {t: {m['name']: res[('r22', t, m['name'])] for m in r22meta} for t in builds}, 'b8_171_r21_vs_r22': {'diffs': b8diff, 'note': 'expected only R21_S6 (R21 reject -> R22 allow)'}, 'b7_175_r21_vs_r22': {'diffs': b7diff, 'note': 'expected 0 diff'}, 'checks_passed': sum(1 for c in checks if c['ok']), 'checks_total': len(checks), 'violations': viol}
open(os.path.join(D, 'verify-b8-r22-matrix-raw.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(raw, ensure_ascii=False, indent=2) + '\n')
print('checks', raw['checks_passed'], '/', raw['checks_total'], 'viol', len(viol), 'b8diff', len(b8diff), 'b7diff', len(b7diff))
for x in b8diff[:8]: print('B8DIFF', x)
for x in b7diff[:8]: print('B7DIFF', x)
for x in viol[:8]: print('VIOL', x)
