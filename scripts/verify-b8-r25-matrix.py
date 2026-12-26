import os, json, subprocess, hashlib, time, concurrent.futures as cf
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'docs', 'l9.5'); T = r'C:\tmp'
cd = os.path.join(R, 'scripts', 'verify-b8-r25-cases'); cm = json.load(open(os.path.join(cd, '_meta.json'), encoding='utf-8'))
builds = {t: os.path.join(T, f'b8-{t}-target', 'debug', 'lanc.exe') for t in ['R21', 'R22', 'R23', 'R24', 'R25']}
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
tags = ['R21', 'R22', 'R23', 'R24', 'R25']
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
def exp(m, n):
    k = m['kind']
    if k == 'reject_fix': return 'allow' if n < 25 else 'reject'
    if k == 'reject_kept': return 'reject'
    return 'allow'
checks = []; viol = []
for m in cm:
    for t in tags:
        n = int(t[1:]); want = exp(m, n); g = res[('c', t, m['name'])]
        ok = g['actual'] == want and (want == 'allow' or g['eb'])
        checks.append({'set': 'r25', 'case': m['name'], 'at': t, 'expected': want, 'actual': g['actual'], 'eb': g['eb'], 'ok': ok})
        if not ok: viol.append(f"{m['name']} @ {t} exp={want} act={g['actual']} eb={g['eb']} first={g['first'][:70]}")
b8diff = []; b7diff = []
for m in b8m:
    n = m['name']; a = res[('b8', 'R24', n)]; b = res[('b8', 'R25', n)]
    if a['actual'] != b['actual'] or (b['actual'] == 'reject' and a['eb'] != b['eb']): b8diff.append({'case': n, 'from': a['actual'], 'to': b['actual'], 'first': b['first']})
for n, f in oldcases + b7cases + r24cases:
    a = res[('b7', 'R24', n)]; b = res[('b7', 'R25', n)]
    if a['actual'] != b['actual'] or (b['actual'] == 'reject' and a['eb'] != b['eb']): b7diff.append({'case': n, 'from': a['actual'], 'to': b['actual'], 'first': b['first']})
raw = {'schema': 'man-verify-b8-r25-ir78-conservative-matrix/v1', 'at': time.strftime('%Y-%m-%dT%H:%M:%S%z'), 'builds': {t: {'path': builds[t], 'sha256': hashlib.sha256(open(builds[t], 'rb').read()).hexdigest(), 'bytes': os.path.getsize(builds[t])} for t in tags}, 'cases': cm, 'matrix': {t: {m['name']: res[('c', t, m['name'])] for m in cm} for t in tags}, 'b8_171_R24_to_R25': b8diff, 'b7_175_R24_to_R25': b7diff, 'checks_passed': sum(1 for c in checks if c['ok']), 'checks_total': len(checks), 'violations': viol}
open(os.path.join(D, 'verify-b8-r25-matrix-raw.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(raw, ensure_ascii=False, indent=2) + '\n')
print('checks', raw['checks_passed'], '/', raw['checks_total'], 'viol', len(viol), 'b8diff', len(b8diff), 'b7diff', len(b7diff))
for x in b8diff[:8]: print('B8DIFF', x)
for x in b7diff[:6]: print('B7DIFF', x)
for x in viol[:12]: print('VIOL', x)
