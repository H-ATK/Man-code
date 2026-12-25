import os, json, subprocess, hashlib, re, time
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'docs', 'l9.5'); CD = os.path.join(R, 'scripts', 'verify-b7-ir48-62-cases')
meta = json.load(open(os.path.join(CD, '_meta.json'), encoding='utf-8'))
names = [m['name'] for m in meta]
by_name = {m['name']: m for m in meta}
R28 = r'C:\tmp\ir47-r28-target\debug\lanc.exe'
rounds = [f'R{i}' for i in range(1, 19)]
builds = {'R28': R28}
for r in rounds: builds[r] = rf'C:\tmp\b7-{r}-target\debug\lanc.exe'
tags = ['R28'] + rounds
for t in tags:
    if not os.path.exists(builds[t]): raise SystemExit(f'missing build {t}: {builds[t]}')
def first_err(err):
    lines = [l.strip() for l in (err or '').replace('\r', '').splitlines()]
    for l in lines:
        if l.startswith('error['): return l
    for l in lines:
        if l: return l
    return ''
matrix = {t: {} for t in tags}
full = {}
t0 = time.time()
for ti, t in enumerate(tags):
    exe = builds[t]
    for m in meta:
        n = m['name']; f = os.path.join(CD, n + '.man')
        p = subprocess.run([exe, '--check', f], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=60)
        err = p.stderr or ''
        text = ((p.stdout or '') + '\n' + err).replace('\r', '').strip()
        actual = 'allow' if p.returncode == 0 else 'reject'
        eb = 'E-BORROW-CONFLICT' in text
        matrix[t][n] = {'rc': p.returncode, 'actual': actual, 'eb': eb, 'first': first_err(err)}
        if t in ('R28', 'R18', m['round']):
            full[f'{t}|{n}'] = text
    print(f'{t} done {ti+1}/{len(tags)} {time.time()-t0:.1f}s', flush=True)
def rn(r): return int(r[1:])
overrides = {
 'R5_R6_T1_old_z_after_replace': {'R28': 'reject', 'R5': 'reject', 'R6': 'reject', 'R18': 'reject'},
 'R9_mut_copy_still_reject': {'R28': 'allow', 'R7': 'reject', 'R8': 'reject', 'R9': 'reject', 'R18': 'reject'},
 'R9_GB_write_root_after_copy_reject': {'R28': 'reject', 'R8': 'reject', 'R9': 'reject', 'R18': 'reject'},
 'R5_R6_S4_array_replace_allow': {'R28': 'reject', 'R5': 'reject', 'R6': 'allow', 'R18': 'allow'},
 'R9_GE_shared_ref_copy_allow': {'R28': 'reject', 'R8': 'reject', 'R9': 'allow', 'R18': 'allow'},
}
checks = []; violations = []
for m in meta:
    n = m['name']; rnd = m['round']; kind = m['kind']
    exp = {}
    if n in overrides: exp = overrides[n]
    elif kind == 'reject':
        prev = 'R28' if rnd == 'R1' else f'R{rn(rnd)-1}'
        exp = {'R28': 'allow', prev: 'allow', rnd: 'reject', 'R18': 'reject'}
    elif kind == 'allow':
        exp = {'R28': 'allow', rnd: 'allow', 'R18': 'allow'}
    elif kind == 'precision':
        if rnd == 'R6': exp = {'R28': 'reject', 'R5': 'reject', 'R6': 'allow', 'R18': 'allow'}
        elif rnd == 'R9': exp = {'R28': 'reject', 'R8': 'reject', 'R9': 'allow', 'R18': 'allow'}
    for t, want in exp.items():
        got = matrix[t][n]
        ok = got['actual'] == want
        if want == 'reject' and t in (rnd, 'R18'): ok = ok and got['eb']
        checks.append({'case': n, 'round': rnd, 'kind': kind, 'at': t, 'expected': want, 'actual': got['actual'], 'eb': got['eb'], 'ok': ok, 'first': got['first']})
        if not ok: violations.append(f"{n} @ {t} expected={want} actual={got['actual']} eb={got['eb']} first={got['first']}")
per_round = []
for r in rounds:
    rc = [m for m in meta if m['round'] == r]
    rk = [c for c in checks if c['round'] == r]
    per_round.append({'round': r, 'cases': len(rc), 'checks': len(rk), 'passed': sum(1 for x in rk if x['ok']), 'failed': sum(1 for x in rk if not x['ok']), 'cases_names': [m['name'] for m in rc]})
r28 = {
 'fn_reject_probes': [m['name'] for m in meta if m['kind'] == 'reject' and matrix['R28'][m['name']]['actual'] == 'allow'],
 'fp_precision_probes': [m['name'] for m in meta if m['kind'] == 'precision' and matrix['R28'][m['name']]['actual'] == 'reject'],
 'allow_probes': [m['name'] for m in meta if m['kind'] == 'allow' and matrix['R28'][m['name']]['actual'] == 'allow'],
 'r28_reject_other': [m['name'] for m in meta if matrix['R28'][m['name']]['actual'] == 'reject'],
}
res = {
 'schema': 'man-verify-b7-ir48-62-repro/v1', 'at': time.strftime('%Y-%m-%dT%H:%M:%S%z'),
 'task': 'task-72 (verify-release); B7 R1-R18 / IR-48..62 [P0] independent reproduction (R28 baseline -> per-round fix; R5/R6/R9 precision/boundary)',
 'ir_status': 'IR-48..62 CLOSED_BY_REVIEW [P0] per P27 b4dd78e5 / Lead D190 74551ea8 / v38 (62/CLOSED 46/OPEN 7; P0 3: IR-01/02/03); B7 R1-R18 verification; verify did not close/sign off; B7 R19 WIP/IR-63 candidate not in scope',
 'cases_dir': CD, 'cases': meta, 'cases_sha256': {},
 'builds': {}, 'matrix': matrix, 'checks': checks, 'per_round': per_round,
 'default_checks_passed': sum(1 for c in checks if c['ok']), 'default_checks_total': len(checks),
 'violations': violations, 'r28_baseline': r28,
 'verdict': {'all_checks_ok': len(violations) == 0, 'violations_count': len(violations), 'r28_fn_reject_count': len(r28['fn_reject_probes']), 'r28_fp_precision': r28['fp_precision_probes'], 'r18_all_ok': all(c['ok'] for c in checks if c['at'] == 'R18')},
 'full_output': full,
}
for f in sorted(os.listdir(CD)):
    if f.endswith('.man'): res['cases_sha256'][f] = hashlib.sha256(open(os.path.join(CD, f), 'rb').read()).hexdigest()
for t in tags:
    p = builds[t]; b = os.path.basename(os.path.dirname(os.path.dirname(p)))
    res['builds'][t] = {'path': p, 'sha256': hashlib.sha256(open(p, 'rb').read()).hexdigest(), 'bytes': os.path.getsize(p), 'label': b}
open(os.path.join(D, 'verify-b7-r1-r18-ir48-62-repro-2026-12-25.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(res, ensure_ascii=False, indent=2) + '\n')
print(f'checks={len(checks)} passed={res["default_checks_passed"]} violations={len(violations)} R28 FN={len(r28["fn_reject_probes"])} R28 FPprec={r28["fp_precision_probes"]}')
for v in violations[:20]: print('VIOL:', v)
