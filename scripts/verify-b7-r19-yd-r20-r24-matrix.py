import os, json, subprocess, hashlib, time
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'docs', 'l9.5')
CD63 = os.path.join(R, 'scripts', 'verify-b7-r19-ir63-cases'); CD64 = os.path.join(R, 'scripts', 'verify-b7-r20-ir64-cases')
m63 = json.load(open(os.path.join(CD63, '_meta.json'), encoding='utf-8')); m64 = json.load(open(os.path.join(CD64, '_meta.json'), encoding='utf-8'))
cases = []
for m in m63: cases.append({'name': m['name'], 'kind': m['kind'], 'set': 'IR63', 'round': 'R19', 'role': m['role'], 'dir': CD63})
for m in m64: cases.append({'name': m['name'], 'kind': m['kind'], 'set': 'IR64', 'round': 'R20', 'role': m['role'], 'dir': CD64})
builds = {'R18': r'C:\tmp\ir63-R18-target\debug\lanc.exe', 'R19': r'C:\tmp\ir63-R19-target\debug\lanc.exe', 'R20': r'C:\tmp\ir64-R20-target\debug\lanc.exe'}
for r in ['R21','R22','R23','R24']:
    p = rf'C:\tmp\ir64-{r}-target\debug\lanc.exe'
    if os.path.exists(p): builds[r] = p
tags = list(builds.keys())
for t, p in builds.items():
    if not os.path.exists(p): raise SystemExit(f'missing {t}: {p}')
def first_err(err):
    lines = [l.strip() for l in (err or '').replace('\r', '').splitlines()]
    for l in lines:
        if l.startswith('error['): return l
    for l in lines:
        if l: return l
    return ''
matrix = {t: {} for t in tags}; t0 = time.time()
for t in tags:
    for c in cases:
        p = subprocess.run([builds[t], '--check', os.path.join(c['dir'], c['name'] + '.man')], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=60)
        err = p.stderr or ''; text = ((p.stdout or '') + '\n' + err).replace('\r', '').strip()
        matrix[t][c['name']] = {'rc': p.returncode, 'actual': 'allow' if p.returncode == 0 else 'reject', 'eb': 'E-BORROW-CONFLICT' in text, 'first': first_err(err)}
    print(t, 'done', f'{time.time()-t0:.1f}s', flush=True)
# expected checks
checks = []; violations = []
def expect(name, tag, want, eb_required=False):
    got = matrix[tag][name]; ok = got['actual'] == want
    if want == 'reject' and eb_required: ok = ok and got['eb']
    checks.append({'case': name, 'at': tag, 'expected': want, 'actual': got['actual'], 'eb': got['eb'], 'ok': ok, 'first': got['first']})
    if not ok: violations.append(f'{name} @ {tag} expected={want} actual={got["actual"]} eb={got["eb"]} first={got["first"]}')
ir63_rej = ['YA_dyn_replace_while_q','YB_dyn_push_while_q','YC_dyn_root_write_z2']
ir63_allow = ['YL_dyn_normal_rw_allow','YM_dyn_other_vec_allow','YN_dyn_q_unused_push_allow']
for t in tags:
    for n in ir63_rej: expect(n, t, 'allow' if t == 'R18' else 'reject', eb_required=(t != 'R18'))
    expect('YD_const_idx0_write_z2_allow', t, 'reject' if t in ('R20','R21','R22','R23','R24') else 'allow', eb_required=True)
    expect('YD3_nonstraight_const0_write_z2', t, 'reject' if t != 'R18' else 'allow', eb_required=True)
    expect('YD2_cond_always0_write_z2', t, 'reject' if t != 'R18' else 'allow', eb_required=True)
    for n in ir63_allow: expect(n, t, 'allow')
    expect('R1_K4_q0_write_z2_control', t, 'reject', eb_required=True)
ir64_rej = ['IR64_F1_mut_vec_replace','IR64_F3_mut_sv_push','IR64_F4_mut_vec_push_deref','IR64_G8_vec_set_deref','IR64_G4_shared_replace','IR64_G5_mut_sv_replace','IR64_G6_dyn_param_push','IR64_G7_dyn_field_push']
ir64_allow = ['IR64_G1_allow_param_rw','IR64_G2_allow_other_vec','IR64_G3_allow_qdead_push','IR64_H1_allow_reborrow_chain','IR64_H2_allow_push_param','IR64_H3_allow_cond_ref','IR64_YL_allow_veclocal']
for t in tags:
    for n in ir64_rej:
        if n == 'IR64_G5_mut_sv_replace': expect(n, t, 'reject', eb_required=True)
        else: expect(n, t, 'reject' if t not in ('R18','R19') else 'allow', eb_required=(t not in ('R18','R19')))
    for n in ir64_allow: expect(n, t, 'allow')
res = {'schema': 'man-verify-b7-r19-yd-r20-ir63-64-matrix/v1', 'at': time.strftime('%Y-%m-%dT%H:%M:%S%z'), 'note': 'R18 baseline -> R19 -> R20 (R21-R24 when available); IR-63 YD recheck + IR-64 probes', 'builds': {t: {'path': p, 'sha256': hashlib.sha256(open(p, 'rb').read()).hexdigest(), 'bytes': os.path.getsize(p)} for t, p in builds.items()}, 'cases': cases, 'matrix': matrix, 'checks': checks, 'checks_passed': sum(1 for c in checks if c['ok']), 'checks_total': len(checks), 'violations': violations}
open(os.path.join(D, 'verify-b7-r19-yd-r20-r24-ir63-64-repro-2026-12-25.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(res, ensure_ascii=False, indent=2) + '\n')
print('checks=', len(checks), 'passed=', res['checks_passed'], 'violations=', len(violations))
for v in violations[:20]: print('VIOL:', v)
