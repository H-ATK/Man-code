import os, json, subprocess, hashlib, time, concurrent.futures as cf
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'docs', 'l9.5'); T = r'C:\tmp'
cd = os.path.join(R, 'scripts', 'verify-b8-r23-r24-cases'); cm = json.load(open(os.path.join(cd, '_meta.json'), encoding='utf-8'))
builds = {'R21': os.path.join(T, 'b8-R21-target', 'debug', 'lanc.exe'), 'R22': os.path.join(T, 'b8-R22-target', 'debug', 'lanc.exe'), 'R23': os.path.join(T, 'b8-R23-target', 'debug', 'lanc.exe'), 'R24': os.path.join(T, 'b8-R24-target', 'debug', 'lanc.exe')}
for t in builds:
    if not os.path.exists(builds[t]): raise SystemExit('missing ' + t)
def run_one(exe, f):
    p = subprocess.run([exe, '--check', f], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=60)
    err = p.stderr or ''
    return {'rc': p.returncode, 'actual': 'allow' if p.returncode == 0 else 'reject', 'eb': 'E-BORROW-CONFLICT' in err, 'first': next((l.strip() for l in err.splitlines() if l.startswith('error[')), '')}
b8d = os.path.join(R, 'scripts', 'verify-b8-r1-r21-cases'); b8m = json.load(open(os.path.join(b8d, '_meta.json'), encoding='utf-8'))
oldcases = []
for rel in ['scripts/verify-b7-r19-ir63-cases', 'scripts/verify-b7-r20-ir64-cases', 'scripts/verify-b7-r21-ir65-cases', 'scripts/verify-b7-r22-ir66-cases', 'scripts/verify-b7-r23-ir67-cases']:
    dd = os.path.join(R, rel); mm = json.load(open(os.path.join(dd, '_meta.json'), encoding='utf-8'))
    for m in mm: oldcases.append((m['name'], os.path.join(dd, m['name'] + '.man')))
b7d = os.path.join(R, 'scripts', 'verify-b7-ir48-62-cases'); b7cases = [(m['name'], os.path.join(b7d, m['name'] + '.man')) for m in json.load(open(os.path.join(b7d, '_meta.json'), encoding='utf-8'))]
r24d = os.path.join(R, 'scripts', 'verify-b7-r24-r29-cases'); r24cases = [(m['name'], os.path.join(r24d, m['name'] + '.man')) for m in json.load(open(os.path.join(r24d, '_meta.json'), encoding='utf-8'))]
tags = ['R21', 'R22', 'R23', 'R24']
jobs = []
for t in tags:
    for m in cm: jobs.append(('c', t, m['name'], os.path.join(cd, m['name'] + '.man'), builds[t]))
    for m in b8m: jobs.append(('b8', t, m['name'], os.path.join(b8d, m['name'] + '.man'), builds[t]))
    for n, f in oldcases + b7cases + r24cases: jobs.append(('b7', t, n, f, builds[t]))
res = {}; t0 = time.time()
with cf.ThreadPoolExecutor(max_workers=10) as ex:
    fut = {ex.submit(run_one, j[4], j[3]): j for j in jobs}
    for k, futr in enumerate(cf.as_completed(fut), 1):
        j = fut[futr]; res[(j[0], j[1], j[2])] = futr.result()
print('runs', len(jobs), f'{time.time()-t0:.1f}s')
def exp(name, m, n):
    if name.startswith('R23_'):
        if m['kind'] == 'allow_fix': return 'allow' if n >= 23 else 'reject'
        if m['kind'] == 'reject_kept': return 'reject'
        return 'allow'
    if name.startswith('R24_'):
        if m['kind'] == 'allow_fix': return 'allow' if n >= 24 else 'reject'
        if m['kind'] == 'reject_kept': return 'reject'
        return 'allow'
    if name.startswith('IR78_'):
        if name.startswith('IR78_X8'): return 'reject'
        return 'allow'
    if name.startswith('R24W_'):
        return 'reject'  # R21-R24 residual FP; R25 expected fix
    return 'allow'
checks = []; viol = []
for m in cm:
    for t in tags:
        n = int(t[1:]); want = exp(m['name'], m, n); g = res[('c', t, m['name'])]
        ok = g['actual'] == want and (want == 'allow' or g['eb'])
        checks.append({'set': 'r23r24', 'case': m['name'], 'at': t, 'expected': want, 'actual': g['actual'], 'eb': g['eb'], 'ok': ok})
        if not ok: viol.append(f"{m['name']} @ {t} exp={want} act={g['actual']} eb={g['eb']} first={g['first'][:70]}")
b8diff = {}; b7diff = {}
for t1, t2 in [('R22', 'R23'), ('R23', 'R24')]:
    d = []
    for m in b8m:
        n = m['name']; a = res[('b8', t1, n)]; b = res[('b8', t2, n)]
        if a['actual'] != b['actual'] or (b['actual'] == 'reject' and a['eb'] != b['eb']): d.append({'case': n, 'from': a['actual'], 'to': b['actual'], 'first': b['first']})
    b8diff[f'{t1}->{t2}'] = d
    d = []
    for n, f in oldcases + b7cases + r24cases:
        a = res[('b7', t1, n)]; b = res[('b7', t2, n)]
        if a['actual'] != b['actual'] or (b['actual'] == 'reject' and a['eb'] != b['eb']): d.append({'case': n, 'from': a['actual'], 'to': b['actual'], 'first': b['first']})
    b7diff[f'{t1}->{t2}'] = d
raw = {'schema': 'man-verify-b8-r23-r24-p32b-c-matrix/v1', 'at': time.strftime('%Y-%m-%dT%H:%M:%S%z'), 'builds': {t: {'path': builds[t], 'sha256': hashlib.sha256(open(builds[t], 'rb').read()).hexdigest(), 'bytes': os.path.getsize(builds[t])} for t in tags}, 'cases': cm, 'matrix': {t: {m['name']: res[('c', t, m['name'])] for m in cm} for t in tags}, 'b8_171_diffs': b8diff, 'b7_175_diffs': b7diff, 'checks_passed': sum(1 for c in checks if c['ok']), 'checks_total': len(checks), 'violations': viol}
open(os.path.join(D, 'verify-b8-r23-r24-matrix-raw.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(raw, ensure_ascii=False, indent=2) + '\n')
print('checks', raw['checks_passed'], '/', raw['checks_total'], 'viol', len(viol))
for k, v in b8diff.items(): print('B8DIFF', k, len(v), v[:6])
for k, v in b7diff.items(): print('B7DIFF', k, len(v), v[:4])
for v in viol[:12]: print('VIOL', v)
