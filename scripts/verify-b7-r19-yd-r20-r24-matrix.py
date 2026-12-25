import os, json, subprocess, hashlib, time
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'docs', 'l9.5')
sets = [('IR63', 'scripts/verify-b7-r19-ir63-cases', 'R19'), ('IR64', 'scripts/verify-b7-r20-ir64-cases', 'R20'), ('IR65', 'scripts/verify-b7-r21-ir65-cases', 'R21'), ('IR66', 'scripts/verify-b7-r22-ir66-cases', 'R22')]
cases = []
for sname, rel, rnd in sets:
    dd = os.path.join(R, rel); meta = json.load(open(os.path.join(dd, '_meta.json'), encoding='utf-8'))
    for m in meta: cases.append({'name': m['name'], 'kind': m['kind'], 'set': sname, 'round': rnd, 'role': m['role'], 'dir': dd})
builds = {'R18': r'C:\tmp\ir63-R18-target\debug\lanc.exe', 'R19': r'C:\tmp\ir63-R19-target\debug\lanc.exe', 'R20': r'C:\tmp\ir64-R20-target\debug\lanc.exe', 'R21': r'C:\tmp\ir65-R21-target\debug\lanc.exe', 'R22': r'C:\tmp\ir66-R22-target\debug\lanc.exe'}
# optional later rounds: try common dirs
for r in ['R23','R24']:
    for p in [rf'C:\tmp\ir66-{r}-target\debug\lanc.exe', rf'C:\tmp\b7-{r}-target\debug\lanc.exe', rf'C:\tmp\ir67-{r}-target\debug\lanc.exe']:
        if os.path.exists(p): builds[r] = p; break
tags = [t for t in ['R18','R19','R20','R21','R22','R23','R24'] if t in builds]
for t in tags:
    if not os.path.exists(builds[t]): raise SystemExit(f'missing {t}: {builds[t]}')
def first_err(err):
    ls = [l.strip() for l in (err or '').replace('\r', '').splitlines()]
    for l in ls:
        if l.startswith('error['): return l
    for l in ls:
        if l: return l
    return ''
matrix = {t: {} for t in tags}; t0 = time.time()
for t in tags:
    for c in cases:
        p = subprocess.run([builds[t], '--check', os.path.join(c['dir'], c['name'] + '.man')], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=60)
        err = p.stderr or ''; text = ((p.stdout or '') + '\n' + err).replace('\r', '').strip()
        matrix[t][c['name']] = {'rc': p.returncode, 'actual': 'allow' if p.returncode == 0 else 'reject', 'eb': 'E-BORROW-CONFLICT' in text, 'first': first_err(err)}
    print(t, 'done', f'{time.time()-t0:.1f}s', flush=True)
checks = []; violations = []
def expect(name, tag, want, eb=False):
    g = matrix[tag][name]; ok = g['actual'] == want
    if want == 'reject' and eb: ok = ok and g['eb']
    checks.append({'case': name, 'at': tag, 'expected': want, 'actual': g['actual'], 'eb': g['eb'], 'ok': ok, 'first': g['first']})
    if not ok: violations.append(f'{name} @ {tag} expected={want} actual={g["actual"]} eb={g["eb"]} first={g["first"]}')
def idx(t): return int(t[1:])
for t in tags:
    n = idx(t)
    # IR-63
    for x in ['YA_dyn_replace_while_q', 'YB_dyn_push_while_q', 'YC_dyn_root_write_z2']: expect(x, t, 'allow' if n <= 18 else 'reject', n >= 19)
    expect('YD_const_idx0_write_z2_allow', t, 'reject' if n >= 20 else 'allow', n >= 20)
    for x in ['YD2_cond_always0_write_z2', 'YD3_nonstraight_const0_write_z2']: expect(x, t, 'allow' if n == 18 else 'reject', n >= 19)
    for x in ['YL_dyn_normal_rw_allow', 'YM_dyn_other_vec_allow', 'YN_dyn_q_unused_push_allow']: expect(x, t, 'allow')
    expect('R1_K4_q0_write_z2_control', t, 'reject', True)
    # IR-64
    for x in ['IR64_F1_mut_vec_replace', 'IR64_F3_mut_sv_push', 'IR64_F4_mut_vec_push_deref', 'IR64_G8_vec_set_deref', 'IR64_G4_shared_replace', 'IR64_G6_dyn_param_push', 'IR64_G7_dyn_field_push']: expect(x, t, 'reject' if n >= 20 else 'allow', n >= 20)
    expect('IR64_G5_mut_sv_replace', t, 'reject', True)
    for x in ['IR64_G1_allow_param_rw', 'IR64_G2_allow_other_vec', 'IR64_G3_allow_qdead_push', 'IR64_H1_allow_reborrow_chain', 'IR64_H2_allow_push_param', 'IR64_H3_allow_cond_ref', 'IR64_YL_allow_veclocal']: expect(x, t, 'allow')
    # IR-65
    for x in ['IR65_N3_nested_vec_replace', 'IR65_M1_inner_struct_replace', 'IR65_M4_outer_struct_replace', 'IR65_M3_nested_elem_slot_write', 'IR65_N6_dyn_index_replace', 'IR65_N7_mut_sv_whole_replace']: expect(x, t, 'reject' if n >= 21 else 'allow', n >= 21)
    expect('IR65_N5_vec_pop', t, 'reject' if n >= 20 else 'allow', n >= 20)
    expect('IR65_N2_direct_q_replace', t, 'reject', True)
    for x in ['IR65_M5_allow_read_len', 'IR65_M7_allow_qdead_replace', 'IR65_M10_allow_scalar_field_write', 'IR65_M11_allow_qdead_inner_replace']: expect(x, t, 'allow')
    # IR-66
    for x in ['IR66_Q2g_enum_A_write_z1', 'IR66_Q2k_enum_B_write_z2']: expect(x, t, 'reject' if n >= 22 else 'allow', n >= 22)
    for x in ['IR66_Q2b_enum_alive_write_z1', 'IR66_Q2o_shared_enum_write_z1']: expect(x, t, 'reject', True)
    for x in ['IR66_Q2e_write_after_last_use', 'IR66_Q2p_read_after_last_use', 'IR66_Q2n_write_unrelated_z2', 'IR66_Q2_normal_then_write']: expect(x, t, 'allow')
res = {'schema': 'man-verify-b7-r19-yd-r20-r24-matrix-raw/v2', 'at': time.strftime('%Y-%m-%dT%H:%M:%S%z'), 'note': '45 probes (IR-63 10 + IR-64 15 + IR-65 12 + IR-66 8) across R18..R24 available; R23-R24 new-candidate probes separate', 'builds': {t: {'path': builds[t], 'sha256': hashlib.sha256(open(builds[t], 'rb').read()).hexdigest(), 'bytes': os.path.getsize(builds[t])} for t in tags}, 'cases': cases, 'matrix': matrix, 'checks': checks, 'checks_passed': sum(1 for c in checks if c['ok']), 'checks_total': len(checks), 'violations': violations}
open(os.path.join(D, 'verify-b7-r19-yd-r20-r24-matrix-raw.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(res, ensure_ascii=False, indent=2) + '\n')
print('checks=', len(checks), 'passed=', res['checks_passed'], 'violations=', len(violations))
for v in violations[:12]: print('VIOL:', v)
