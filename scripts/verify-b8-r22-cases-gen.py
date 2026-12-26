import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b8-r22-cases'); os.makedirs(D, exist_ok=True)
BASE = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Pair { a: i64, b: i64 }
struct W22 { r: &mut Pair, s: &mut Pair }
fn f(a: i64, b: i64) i64 {
    return a + b
}
'''
C = []
def add(n, kind, role, main):
    C.append({'name': n, 'round': 'R22', 'kind': kind, 'role': role, 'src': main})
def mk(body, pre=''):
    return 'fn main() i64 {\n    let mut p: Pair = Pair(1i64, 2i64)\n    let mut q: Pair = Pair(3i64, 4i64)\n    let mut w: W22 = W22(&mut p, &mut q)\n' + pre + body + '}\n'
add('R22_S6_rhs_p_root_allow', 'allow_fix', 'S6: w.r.b + p.b R21 reject -> R22 allow', mk('    let x: i64 = w.r.b + p.b\n    return x\n'))
add('R22_S6d_rhs_q_root_allow', 'allow_fix', 'S6d: w.r.b + q.b R21 reject -> R22 allow', mk('    let x: i64 = w.r.b + q.b\n    return x\n'))
add('R22_S6e_self_rhs_allow', 'allow', 'S6e allow: w.r.b + w.r.b (R21 already allowed)', mk('    let x: i64 = w.r.b + w.r.b\n    return x\n'))
add('R22_S6b_other_field_allow', 'allow', 'S6b allow: w.r.b + w.s.b (R21 already allowed)', mk('    let x: i64 = w.r.b + w.s.b\n    return x\n'))
add('R22_S7_two_fields_r_allow', 'allow', 'S7 allow: w.r.a + w.r.b', mk('    let x: i64 = w.r.a + w.r.b\n    return x\n'))
add('R22_S8_r_a_plus_s_b_allow', 'allow', 'S8 allow: w.r.a + w.s.b', mk('    let x: i64 = w.r.a + w.s.b\n    return x\n'))
add('R22_S6g_w_used_later_s_kept', 'reject_kept', 'S6g kept: w.r.b + p.b; let y=w.s.b', mk('    let x: i64 = w.r.b + p.b\n    let y: i64 = w.s.b\n    return x + y\n'))
add('R22_S6h_w_used_later_r_kept', 'reject_kept', 'S6h kept: w.r.b + p.b; let y=w.r.a', mk('    let x: i64 = w.r.b + p.b\n    let y: i64 = w.r.a\n    return x + y\n'))
add('R22_R1_root_first_kept', 'reject_kept', 'R1 kept: p.b + w.r.b', mk('    let x: i64 = p.b + w.r.b\n    return x\n'))
add('R22_R2_q_then_s_use_kept', 'reject_kept', 'R2 kept: w.r.b + q.b; let y=w.s.b', mk('    let x: i64 = w.r.b + q.b\n    let y: i64 = w.s.b\n    return x + y\n'))
add('R22_C1_call_arg_residual', 'reject_kept', 'C1 residual FP: f(w.r.b,p.b) R22 reject; candidate R23+', mk('    let x: i64 = f(w.r.b, p.b)\n    return x\n'))
add('R22_C2_tuple_residual', 'reject_kept', 'C2 residual FP: (w.r.b,p.b) R22 reject; candidate R23+', mk('    let t = (w.r.b, p.b)\n    return t.0\n'))
add('R22_C3_array_residual', 'reject_kept', 'C3 residual FP: [w.r.b,p.b] R22 reject; candidate R23+', mk('    let a: [i64; 2] = [w.r.b, p.b]\n    return a[0]\n'))
add('R22_C4_assign_binary_allow', 'allow', 'C4 allow: z = w.r.b + p.b', mk('    let mut z: i64 = 0i64\n    z = w.r.b + p.b\n    return z\n'))
add('R22_C5_vec_push_allow', 'allow', 'C5 allow: vec_push(v,w.r.b); p.b', mk('    let mut v: Vec<i64> = vec_new()\n    vec_push(v, w.r.b)\n    let y: i64 = p.b\n    return y\n'))
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(BASE + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'R22 probes')
