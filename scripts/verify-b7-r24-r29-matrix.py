import os, json, subprocess, hashlib, time, concurrent.futures as cf
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'docs', 'l9.5'); T = r'C:\tmp'
newd = os.path.join(R, 'scripts', 'verify-b7-r24-r29-cases'); newmeta = json.load(open(os.path.join(newd, '_meta.json'), encoding='utf-8'))
oldd = os.path.join(R, 'scripts', 'verify-b7-r19-ir63-cases'); b7d = os.path.join(R, 'scripts', 'verify-b7-ir48-62-cases')
oldraw = json.load(open(os.path.join(D, 'verify-b7-r19-yd-r20-r24-matrix-raw.json'), encoding='utf-8'))
oldmeta = json.load(open(os.path.join(oldd, '_meta.json'), encoding='utf-8'))
# old set includes IR63/64/65/66/67 dirs; load meta from each dir
oldcases = []
for rel in ['scripts/verify-b7-r19-ir63-cases', 'scripts/verify-b7-r20-ir64-cases', 'scripts/verify-b7-r21-ir65-cases', 'scripts/verify-b7-r22-ir66-cases', 'scripts/verify-b7-r23-ir67-cases']:
    dd = os.path.join(R, rel); mm = json.load(open(os.path.join(dd, '_meta.json'), encoding='utf-8'))
    for m in mm: oldcases.append((m['name'], os.path.join(dd, m['name'] + '.man')))
b7cases = [(m['name'], os.path.join(b7d, m['name'] + '.man')) for m in json.load(open(os.path.join(b7d, '_meta.json'), encoding='utf-8'))]
b7task = json.load(open(os.path.join(D, 'verify-b7-r1-r18-ir48-62-repro-2026-12-25.json'), encoding='utf-8')); b7exp = b7task['probe_matrix']['matrix']['R18']
builds = {'R23': os.path.join(T, 'ir67-R23-target', 'debug', 'lanc.exe')}
for r in ['R24','R25','R26','R27','R28','R29']: builds[r] = os.path.join(T, f'ir68-{r}-target', 'debug', 'lanc.exe')
tags = list(builds.keys())
for t in tags:
    if not os.path.exists(builds[t]): raise SystemExit('missing ' + t)
def run_one(exe, f):
    p = subprocess.run([exe, '--check', f], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=60)
    err = p.stderr or ''
    first = next((l.strip() for l in err.splitlines() if l.startswith('error[')), '')
    return {'rc': p.returncode, 'actual': 'allow' if p.returncode == 0 else 'reject', 'eb': 'E-BORROW-CONFLICT' in err, 'first': first}
jobs = []
for t in tags:
    for m in newmeta: jobs.append(('new', t, m['name'], os.path.join(newd, m['name'] + '.man'), builds[t]))
    if t != 'R23':
        for n, f in oldcases: jobs.append(('old', t, n, f, builds[t]))
        for n, f in b7cases: jobs.append(('b7', t, n, f, builds[t]))
res = {}
t0 = time.time()
with cf.ThreadPoolExecutor(max_workers=8) as ex:
    fut = {ex.submit(run_one, j[4], j[3]): j for j in jobs}
    for k, futr in enumerate(cf.as_completed(fut), 1):
        j = fut[futr]; res[(j[0], j[1], j[2])] = futr.result()
        if k % 200 == 0: print('done', k, '/', len(jobs), f'{time.time()-t0:.0f}s', flush=True)
print('runs done', len(jobs), f'{time.time()-t0:.1f}s')
def exp_new(name, m, n):
    if name == 'IR68_S2b_residual_vecget_write': return 'allow' if n <= 24 else 'reject'
    if name == 'IR69_Q11_push_while_q_kept': return 'allow' if n == 23 else 'reject'
    if name == 'IR71_H6_array_elems_kept': return 'allow' if n <= 26 else 'reject'
    if name in ('IR72_N2_env_two_mut_same_root', 'IR72_N14_write_after_def_before_capture'): return 'reject' if n == 23 else ('allow' if n <= 27 else 'reject')
    if name in ('R29_P1_fnptr_shared_reborrow_twice','R29_P3_closure_shared_reborrow_twice','R29_P9_fnptr_mut_shared_plus_read','R29_P13_closure_mut_shared_plus_read','R29_P15_apply_sh_fnptr_param'): return 'allow' if n <= 26 else ('reject' if n <= 28 else 'allow')
    if name in ('R29_P2_fnptr_mut_same_root_kept','R29_P4_closure_mut_same_root_kept','R29_P5_fnptr_mut_and_read_kept','R29_P11_fnptr_mut_formal_r_r_kept','R29_P14_closure_mut_and_read_kept'): return 'allow' if n <= 26 else 'reject'
    if name in ('R29_R1_residual_ref_param_alias','R29_P16_residual_apply_mut'): return 'allow'
    k = m['kind']
    if k == 'reject_fix': return 'allow' if n < int(m['round'][1:]) else 'reject'
    if k == 'residual_fix': return 'allow'
    if k == 'reject_kept': return 'reject'
    if k in ('allow', 'allow_fix', 'residual_known'): return 'allow'
    return 'allow'
checks = []; violations = []
for m in newmeta:
    for t in tags:
        n = int(t[1:]); want = exp_new(m['name'], m, n); g = res[('new', t, m['name'])]
        ok = g['actual'] == want
        if want == 'reject': ok = ok and g['eb']
        checks.append({'set': 'new', 'case': m['name'], 'at': t, 'expected': want, 'actual': g['actual'], 'eb': g['eb'], 'ok': ok, 'first': g['first']})
        if not ok: violations.append(f"NEW {m['name']} @ {t} exp={want} act={g['actual']} eb={g['eb']} first={g['first']}")
for t in tags:
    if t == 'R23': continue
    for n, f in oldcases:
        e = oldraw['matrix']['R23'][n]; g = res[('old', t, n)]
        ok = g['actual'] == e['actual'] and (g['actual'] == 'allow' or g['eb'] == e['eb'])
        checks.append({'set': 'old55', 'case': n, 'at': t, 'expected': e['actual'], 'actual': g['actual'], 'eb': g['eb'], 'ok': ok, 'first': g['first']})
        if not ok: violations.append(f"OLD {n} @ {t} exp={e['actual']} act={g['actual']} eb={g['eb']}")
    for n, f in b7cases:
        e = b7exp[n]; g = res[('b7', t, n)]
        ok = g['actual'] == e['actual'] and (g['actual'] == 'allow' or g['eb'] == e['eb'])
        checks.append({'set': 'b7_54', 'case': n, 'at': t, 'expected': e['actual'], 'actual': g['actual'], 'eb': g['eb'], 'ok': ok, 'first': g['first']})
        if not ok: violations.append(f"B7 {n} @ {t} exp={e['actual']} act={g['actual']} eb={g['eb']}")
matrix_new = {t: {m['name']: res[('new', t, m['name'])] for m in newmeta} for t in tags}
old_matrix = {t: {n: res[('old', t, n)] for n, f in oldcases} for t in tags if t != 'R23'}
b7_matrix = {t: {n: res[('b7', t, n)] for n, f in b7cases} for t in tags if t != 'R23'}
raw = {'schema': 'man-verify-b7-r24-r29-matrix-raw/v1', 'at': time.strftime('%Y-%m-%dT%H:%M:%S%z'), 'note': '66 new probes (IR-68..72 + R29) x R23-R29; old 55 probes (IR-63..67) + B7 54 probes on R24-R29 regression; R23 baseline from prior raw', 'builds': {t: {'path': builds[t], 'sha256': hashlib.sha256(open(builds[t], 'rb').read()).hexdigest(), 'bytes': os.path.getsize(builds[t])} for t in tags}, 'new_cases': newmeta, 'new_matrix': matrix_new, 'old_matrix': old_matrix, 'b7_matrix': b7_matrix, 'checks_passed': sum(1 for c in checks if c['ok']), 'checks_total': len(checks), 'violations': violations, 'summary': {'new': f"{sum(1 for c in checks if c['set']=='new' and c['ok'])}/{sum(1 for c in checks if c['set']=='new')}", 'old55': f"{sum(1 for c in checks if c['set']=='old55' and c['ok'])}/{sum(1 for c in checks if c['set']=='old55')}", 'b7_54': f"{sum(1 for c in checks if c['set']=='b7_54' and c['ok'])}/{sum(1 for c in checks if c['set']=='b7_54')}"}}
open(os.path.join(D, 'verify-b7-r24-r29-matrix-raw.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(raw, ensure_ascii=False, indent=2) + '\n')
print('checks=', len(checks), 'passed=', raw['checks_passed'], 'violations=', len(violations), raw['summary'])
for v in violations[:20]: print('VIOL:', v)
