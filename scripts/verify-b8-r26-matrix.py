import os, json, subprocess, hashlib, time, concurrent.futures as cf
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'docs', 'l9.5'); T = r'C:\tmp'
cd = os.path.join(R, 'scripts', 'verify-b8-r26-cases'); cm = json.load(open(os.path.join(cd, '_meta.json'), encoding='utf-8'))
builds = {t: os.path.join(T, f'b8-{t}-target', 'debug', 'lanc.exe') for t in ['R25', 'R26']}
for t in builds:
    if not os.path.exists(builds[t]): raise SystemExit('missing ' + t)
def run_one(exe, f):
    p = subprocess.run([exe, '--check', f], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=60)
    err = p.stderr or ''
    return {'rc': p.returncode, 'actual': 'allow' if p.returncode == 0 else 'reject', 'eb': 'E-BORROW-CONFLICT' in err, 'first': next((l.strip() for l in err.splitlines() if l.startswith('error[')), '')}
def load(rel):
    dd = os.path.join(R, rel); mm = json.load(open(os.path.join(dd, '_meta.json'), encoding='utf-8'))
    return [(m['name'], os.path.join(dd, m['name'] + '.man')) for m in mm]
r25cases = load('scripts/verify-b8-r25-cases')
b8cases = load('scripts/verify-b8-r1-r21-cases')
b7cases = load('scripts/verify-b7-r19-ir63-cases') + load('scripts/verify-b7-r20-ir64-cases') + load('scripts/verify-b7-r21-ir65-cases') + load('scripts/verify-b7-r22-ir66-cases') + load('scripts/verify-b7-r23-ir67-cases') + load('scripts/verify-b7-ir48-62-cases') + load('scripts/verify-b7-r24-r29-cases')
jobs = []
for t in builds:
    for m in cm: jobs.append(('c', t, m['name'], os.path.join(cd, m['name'] + '.man'), builds[t]))
    for n, f in r25cases: jobs.append(('r25', t, n, f, builds[t]))
    for n, f in b8cases: jobs.append(('b8', t, n, f, builds[t]))
    for n, f in b7cases: jobs.append(('b7', t, n, f, builds[t]))
res = {}; t0 = time.time()
with cf.ThreadPoolExecutor(max_workers=10) as ex:
    fut = {ex.submit(run_one, j[4], j[3]): j for j in jobs}
    for k, futr in enumerate(cf.as_completed(fut), 1):
        j = fut[futr]; res[(j[0], j[1], j[2])] = futr.result()
print('runs', len(jobs), f'{time.time()-t0:.1f}s')
def exp(m, t):
    k = m['kind']
    if k == 'allow_fix': return 'allow' if t == 'R26' else 'reject'
    if k == 'reject_fix': return 'allow' if t == 'R25' else 'reject'
    if k == 'reject_kept': return 'reject'
    return 'allow'
checks = []; viol = []
for m in cm:
    for t in ['R25', 'R26']:
        want = exp(m, t); g = res[('c', t, m['name'])]
        ok = g['actual'] == want and (want == 'allow' or g['eb'])
        checks.append({'set': 'r26', 'case': m['name'], 'at': t, 'expected': want, 'actual': g['actual'], 'eb': g['eb'], 'ok': ok})
        if not ok: viol.append(f"{m['name']} @ {t} exp={want} act={g['actual']} eb={g['eb']} first={g['first'][:70]}")
diffs = {'r25_25': [], 'b8_171': [], 'b7_175': []}
for n, f in r25cases:
    a = res[('r25', 'R25', n)]; b = res[('r25', 'R26', n)]
    if a['actual'] != b['actual'] or (b['actual'] == 'reject' and a['eb'] != b['eb']): diffs['r25_25'].append({'case': n, 'from': a['actual'], 'to': b['actual'], 'first': b['first']})
for n, f in b8cases:
    a = res[('b8', 'R25', n)]; b = res[('b8', 'R26', n)]
    if a['actual'] != b['actual'] or (b['actual'] == 'reject' and a['eb'] != b['eb']): diffs['b8_171'].append({'case': n, 'from': a['actual'], 'to': b['actual'], 'first': b['first']})
for n, f in b7cases:
    a = res[('b7', 'R25', n)]; b = res[('b7', 'R26', n)]
    if a['actual'] != b['actual'] or (b['actual'] == 'reject' and a['eb'] != b['eb']): diffs['b7_175'].append({'case': n, 'from': a['actual'], 'to': b['actual'], 'first': b['first']})
raw = {'schema': 'man-verify-b8-r26-ir79-matrix/v1', 'at': time.strftime('%Y-%m-%dT%H:%M:%S%z'), 'builds': {t: {'path': builds[t], 'sha256': hashlib.sha256(open(builds[t], 'rb').read()).hexdigest(), 'bytes': os.path.getsize(builds[t])} for t in builds}, 'cases': cm, 'matrix': {t: {m['name']: res[('c', t, m['name'])] for m in cm} for t in ['R25', 'R26']}, 'r25_probe_diffs': diffs['r25_25'], 'b8_171_diffs': diffs['b8_171'], 'b7_175_diffs': diffs['b7_175'], 'checks_passed': sum(1 for c in checks if c['ok']), 'checks_total': len(checks), 'violations': viol}
open(os.path.join(D, 'verify-b8-r26-matrix-raw.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(raw, ensure_ascii=False, indent=2) + '\n')
print('checks', raw['checks_passed'], '/', raw['checks_total'], 'viol', len(viol), 'diffs', {k: len(v) for k, v in diffs.items()})
for k, v in diffs.items():
    for x in v[:6]: print(k.upper(), x)
for x in viol[:10]: print('VIOL', x)
