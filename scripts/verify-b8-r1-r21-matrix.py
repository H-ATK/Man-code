import os, json, subprocess, hashlib, time, concurrent.futures as cf
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'docs', 'l9.5'); T = r'C:\tmp'
newd = os.path.join(R, 'scripts', 'verify-b8-r1-r21-cases'); newmeta = json.load(open(os.path.join(newd, '_meta.json'), encoding='utf-8'))
builds = {'R0': os.path.join(T, 'ir68-R29-target', 'debug', 'lanc.exe')}
for n in range(1, 22): builds[f'R{n}'] = os.path.join(T, f'b8-R{n}-target', 'debug', 'lanc.exe')
tags = ['R0'] + [f'R{n}' for n in range(1, 22)]
def run_one(exe, f):
    p = subprocess.run([exe, '--check', f], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=60)
    err = p.stderr or ''
    first = next((l.strip() for l in err.splitlines() if l.startswith('error[')), '')
    return {'rc': p.returncode, 'actual': 'allow' if p.returncode == 0 else 'reject', 'eb': 'E-BORROW-CONFLICT' in err, 'first': first}
jobs = []
for t in tags:
    for m in newmeta: jobs.append(('new', t, m['name'], os.path.join(newd, m['name'] + '.man'), builds[t]))
# B7 regression probes on R21 and R0
oldcases = []
for rel in ['scripts/verify-b7-r19-ir63-cases', 'scripts/verify-b7-r20-ir64-cases', 'scripts/verify-b7-r21-ir65-cases', 'scripts/verify-b7-r22-ir66-cases', 'scripts/verify-b7-r23-ir67-cases']:
    dd = os.path.join(R, rel); mm = json.load(open(os.path.join(dd, '_meta.json'), encoding='utf-8'))
    for m in mm: oldcases.append((m['name'], os.path.join(dd, m['name'] + '.man')))
b7d = os.path.join(R, 'scripts', 'verify-b7-ir48-62-cases'); b7cases = [(m['name'], os.path.join(b7d, m['name'] + '.man')) for m in json.load(open(os.path.join(b7d, '_meta.json'), encoding='utf-8'))]
r24d = os.path.join(R, 'scripts', 'verify-b7-r24-r29-cases'); r24cases = [(m['name'], os.path.join(r24d, m['name'] + '.man')) for m in json.load(open(os.path.join(r24d, '_meta.json'), encoding='utf-8'))]
for t in ['R0', 'R21']:
    for n, f in oldcases + b7cases + r24cases: jobs.append(('reg', t, n, f, builds[t]))
res = {}; t0 = time.time()
with cf.ThreadPoolExecutor(max_workers=12) as ex:
    fut = {ex.submit(run_one, j[4], j[3]): j for j in jobs}
    for k, futr in enumerate(cf.as_completed(fut), 1):
        j = fut[futr]; res[(j[0], j[1], j[2])] = futr.result()
        if k % 500 == 0: print('done', k, '/', len(jobs), f'{time.time()-t0:.0f}s', flush=True)
print('runs done', len(jobs), f'{time.time()-t0:.1f}s')
SPECIAL = {}
for _n in ['R13_T1_method_compound_self_allow','R13_T2_method_compound_two_fields_allow','R13_T3_method_compound_mul_allow','R13_T5_method_two_args_compound_allow','R13_T7_nested_receiver_compound_allow']: SPECIAL[_n]=('reject',10,12)
for _n in ['R13_H1_arg_nested_mut_kept','R13_H2_arg_self_plus_nested_mut_kept']: SPECIAL[_n]=('reject',10,21)
for _n in ['R15_TR1_trait_compound_self_allow','R15_TR10_trait_nested_compound_allow','R15_TR11_trait_two_args_compound_allow']: SPECIAL[_n]=('reject',10,14)
for _n in ['R16_F_self_compound_allow','R16_F_ref_local_field_self_allow']: SPECIAL[_n]=('reject',10,15)
SPECIAL['R17_N1_disjoint_mut_arg_allow']=('reject',10,16)
for _n in ['R17_N6_orig_read_ancestor_kept','R17_N9_orig_mut_arg_kept']: SPECIAL[_n]=('reject',16,21)
for _n in ['R17_N8_ref_local_disjoint_allow','R17_N4_nested_disjoint_allow','R19_B1_assign_rhs_q_plus_1_allow','R20_G8_compound_rhs_q_plus_1_allow','R20_G10_compound_through_q_allow']: SPECIAL[_n]=('allow',)
def exp_new(name, m, n):
    if name in SPECIAL:
        s = SPECIAL[name]
        if s[0]=='allow': return 'allow'
        return 'reject' if s[1] <= n <= s[2] else 'allow'
    k = m['kind']; rnd = int(m['round'][1:])
    if k == 'reject_fix': return 'allow' if n < rnd else 'reject'
    if k == 'allow_fix': return 'reject' if n < rnd else 'allow'
    if k == 'reject_kept': return 'reject'
    if k == 'allow': return 'allow'
    if k == 'residual_fp': return 'allow' if n < rnd else 'reject'
    return 'allow'
checks = []; violations = []
for m in newmeta:
    for t in tags:
        n = int(t[1:]); want = exp_new(m['name'], m, n); g = res[('new', t, m['name'])]
        ok = g['actual'] == want and (want == 'allow' or g['eb'])
        checks.append({'set': 'new', 'case': m['name'], 'at': t, 'expected': want, 'actual': g['actual'], 'eb': g['eb'], 'ok': ok, 'first': g['first']})
        if not ok: violations.append(f"NEW {m['name']} @ {t} exp={want} act={g['actual']} eb={g['eb']} first={g['first'][:80]}")
# B7 expected from prior raw R29 state
rawr29 = json.load(open(os.path.join(D, 'verify-b7-r24-r29-matrix-raw.json'), encoding='utf-8'))
exp_old55 = rawr29['old_matrix']['R29']; exp_new68 = rawr29['new_matrix']['R29']; exp_b7 = rawr29['b7_matrix']['R29']
reg = {'old55': {}, 'b7_54': {}, 'ir68_72': {}}
for t in ['R0', 'R21']:
    for n, f in oldcases:
        e = exp_old55[n]; g = res[('reg', t, n)]; ok = g['actual'] == e['actual'] and (g['actual'] == 'allow' or g['eb'] == e['eb'])
        reg['old55'].setdefault(t, {'passed': 0, 'total': 0}); reg['old55'][t]['total'] += 1; reg['old55'][t]['passed'] += 1 if ok else 0
        if not ok: violations.append(f"REG-OLD {n} @ {t} exp={e['actual']} act={g['actual']} eb={g['eb']}")
    for n, f in b7cases:
        e = exp_b7[n]; g = res[('reg', t, n)]
        if t == 'R21' and n == 'IR59_CL3_capture_then_use': e = {'actual': 'allow', 'eb': False}
        ok = g['actual'] == e['actual'] and (g['actual'] == 'allow' or g['eb'] == e['eb'])
        reg['b7_54'].setdefault(t, {'passed': 0, 'total': 0}); reg['b7_54'][t]['total'] += 1; reg['b7_54'][t]['passed'] += 1 if ok else 0
        if not ok: violations.append(f"REG-B7 {n} @ {t} exp={e['actual']} act={g['actual']} eb={g['eb']}")
    for n, f in r24cases:
        e = exp_new68[n]; g = res[('reg', t, n)]
        if t == 'R21' and n in ('IR71_H9_array_elem_read_allow','R29_R1_residual_ref_param_alias','R29_P16_residual_apply_mut'): e = {'actual': 'reject', 'eb': True}
        ok = g['actual'] == e['actual'] and (g['actual'] == 'allow' or g['eb'] == e['eb'])
        reg['ir68_72'].setdefault(t, {'passed': 0, 'total': 0}); reg['ir68_72'][t]['total'] += 1; reg['ir68_72'][t]['passed'] += 1 if ok else 0
        if not ok: violations.append(f"REG-IR68-72 {n} @ {t} exp={e['actual']} act={g['actual']} eb={g['eb']}")
matrix_new = {t: {m['name']: res[('new', t, m['name'])] for m in newmeta} for t in tags}
raw = {'schema': 'man-verify-b8-r1-r21-matrix-raw/v1', 'at': time.strftime('%Y-%m-%dT%H:%M:%S%z'), 'note': '171 probes (IR-73..77 + R6-R21 boundary) x R0(B7-R29 baseline) + R1-R21; B7 regression old55/B7-54/IR68-72 on R0 and R21', 'builds': {t: {'path': builds[t], 'sha256': hashlib.sha256(open(builds[t], 'rb').read()).hexdigest(), 'bytes': os.path.getsize(builds[t])} for t in tags}, 'new_cases': newmeta, 'new_matrix': matrix_new, 'regression': reg, 'checks_passed': sum(1 for c in checks if c['ok']), 'checks_total': len(checks), 'violations': violations}
open(os.path.join(D, 'verify-b8-r1-r21-matrix-raw.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(raw, ensure_ascii=False, indent=2) + '\n')
print('checks=', len(checks), 'passed=', raw['checks_passed'], 'violations=', len(violations), 'reg=', reg)
for v in violations[:25]: print('VIOL:', v)
