import os, json, subprocess, hashlib, time, concurrent.futures as cf, sys
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'docs', 'l9.5')
cfg = json.load(open(sys.argv[1], encoding='utf-8'))
tagA, tagB, pdir, outname, exeA, exeB = cfg['tagA'], cfg['tagB'], cfg['pdir'], cfg['out'], cfg['exeA'], cfg['exeB']
reg = cfg['reg']  # list of (kind, dir, key)
cd = os.path.join(R, pdir); cm = json.load(open(os.path.join(cd, '_meta.json'), encoding='utf-8'))
builds = {tagA: exeA, tagB: exeB}
for t in builds:
    if not os.path.exists(builds[t]): raise SystemExit('missing ' + t)
def run_one(exe, f):
    p = subprocess.run([exe, '--check', f], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=60)
    err = p.stderr or ''
    return {'rc': p.returncode, 'actual': 'allow' if p.returncode == 0 else 'reject', 'eb': 'E-BORROW-CONFLICT' in err, 'first': next((l.strip() for l in err.splitlines() if l.startswith('error[')), '')}
def load(rel):
    dd = os.path.join(R, rel); mm = json.load(open(os.path.join(dd, '_meta.json'), encoding='utf-8'))
    return [(m['name'], os.path.join(dd, m['name'] + '.man')) for m in mm]
jobs = []
for t in builds:
    for m in cm: jobs.append(('c', t, m['name'], os.path.join(cd, m['name'] + '.man'), builds[t]))
    for kind, rel, key in reg:
        for n, f in load(rel): jobs.append((kind, t, n, f, builds[t]))
res = {}; t0 = time.time()
with cf.ThreadPoolExecutor(max_workers=10) as ex:
    fut = {ex.submit(run_one, j[4], j[3]): j for j in jobs}
    for k, futr in enumerate(cf.as_completed(fut), 1):
        j = fut[futr]; res[(j[0], j[1], j[2])] = futr.result()
print('runs', len(jobs), f'{time.time()-t0:.1f}s')
def exp(m, t):
    k = m['kind']
    if k == 'allow_fix': return 'allow' if t == tagB else 'reject'
    if k == 'reject_fix': return 'allow' if t == tagA else 'reject'
    if k == 'reject_kept': return 'reject'
    return 'allow'
checks = []; viol = []
for m in cm:
    for t in [tagA, tagB]:
        want = exp(m, t); g = res[('c', t, m['name'])]
        ok = g['actual'] == want and (want == 'allow' or g['eb'] or 'E-ASSIGN-IMMUTABLE' in g['first'] or 'E-TYPE-MISMATCH' in g['first'])
        checks.append({'set': outname, 'case': m['name'], 'at': t, 'expected': want, 'actual': g['actual'], 'eb': g['eb'], 'ok': ok})
        if not ok: viol.append(f"{m['name']} @ {t} exp={want} act={g['actual']} eb={g['eb']} first={g['first'][:70]}")
diffs = {}
for kind, rel, key in reg:
    dl = []
    for n, f in load(rel):
        a = res[(kind, tagA, n)]; b = res[(kind, tagB, n)]
        if a['actual'] != b['actual'] or (b['actual'] == 'reject' and a['eb'] != b['eb']): dl.append({'case': n, 'from': a['actual'], 'to': b['actual'], 'first': b['first']})
    diffs[key] = dl
raw = {'schema': 'man-verify-' + outname + '/v1', 'at': time.strftime('%Y-%m-%dT%H:%M:%S%z'), 'tagA': tagA, 'tagB': tagB, 'builds': {t: {'path': builds[t], 'sha256': hashlib.sha256(open(builds[t], 'rb').read()).hexdigest(), 'bytes': os.path.getsize(builds[t])} for t in builds}, 'cases': cm, 'matrix': {t: {m['name']: res[('c', t, m['name'])] for m in cm} for t in [tagA, tagB]}, 'diffs': diffs, 'checks_passed': sum(1 for c in checks if c['ok']), 'checks_total': len(checks), 'violations': viol}
open(os.path.join(D, outname + '-matrix-raw.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(raw, ensure_ascii=False, indent=2) + '\n')
print('checks', raw['checks_passed'], '/', raw['checks_total'], 'viol', len(viol), 'diffs', {k: len(v) for k, v in diffs.items()})
for k, v in diffs.items():
    for x in v[:8]: print(k.upper(), x)
for x in viol[:10]: print('VIOL', x)
