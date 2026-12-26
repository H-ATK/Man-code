import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b8-r23-r24-cases'); os.makedirs(D, exist_ok=True)
PANC = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Pair { a: i64, b: i64 }
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) i64 {
        self.a += k
        return self.a
    }
    fn add_mut(&mut self, o: &mut P21) i64 {
        self.a += o.a
        return self.a
    }
}
struct W24 { r: &mut P21, s: &mut P21, k: i64 }
fn f23(a: i64, b: i64) i64 {
    return a + b
}
'''
B23 = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Pair { a: i64, b: i64 }
struct W23 { r: &mut Pair, s: &mut Pair }
fn f23(a: i64, b: i64) i64 {
    return a + b
}
'''
B23M = B23 + '''struct P23 { a: i64, b: i64 }
impl P23 {
    fn bump(&mut self, k: i64) i64 {
        self.a += k
        return self.a
    }
}
struct W23P { r: &mut P23, s: &mut P23 }
'''
C = []
def add(name, rnd, kind, role, base, main, extra=''):
    C.append({'name': name, 'round': rnd, 'kind': kind, 'role': role, 'base': base, 'extra': extra, 'src': main})
def m23(body, pre=''):
    return 'fn main() i64 {\n    let mut p: Pair = Pair(1i64, 2i64)\n    let mut q: Pair = Pair(3i64, 4i64)\n    let mut w: W23 = W23(&mut p, &mut q)\n' + pre + body + '}\n'
# R23
add('R23_C1_call_p', 'R23', 'allow_fix', 'C1 f(w.r.b,p.b) R22 reject -> R23 allow', B23, m23('    let x: i64 = f23(w.r.b, p.b)\n    return x\n'))
add('R23_C2_tuple_p', 'R23', 'allow_fix', 'C2 (w.r.b,p.b) R22 reject -> R23 allow', B23, m23('    let t = (w.r.b, p.b)\n    return t.0\n'))
add('R23_C3_array_p', 'R23', 'allow_fix', 'C3 [w.r.b,p.b] R22 reject -> R23 allow', B23, m23('    let a: [i64; 2] = [w.r.b, p.b]\n    return a[0]\n'))
add('R23_C6_call_q', 'R23', 'allow_fix', 'C6 f(w.r.b,q.b) R22 reject -> R23 allow', B23, m23('    let x: i64 = f23(w.r.b, q.b)\n    return x\n'))
add('R23_C7_call_s', 'R23', 'allow_fix', 'C7 f(w.r.b,w.s.b) R22 reject -> R23 allow', B23, m23('    let x: i64 = f23(w.r.b, w.s.b)\n    return x\n'))
add('R23_C10_tuple_s', 'R23', 'allow_fix', 'C10 (w.r.b,w.s.b) R22 reject -> R23 allow', B23, m23('    let t = (w.r.b, w.s.b)\n    return t.0\n'))
add('R23_C8_call_then_s_kept', 'R23', 'reject_kept', 'C8 kept: f(w.r.b,p.b); let y=w.s.b', B23, m23('    let x: i64 = f23(w.r.b, p.b)\n    let y: i64 = w.s.b\n    return x + y\n'))
add('R23_C9_call_root_first_kept', 'R23', 'reject_kept', 'C9 kept: f(p.b,w.r.b)', B23, m23('    let x: i64 = f23(p.b, w.r.b)\n    return x\n'))
add('R23_C11_tuple_root_first_kept', 'R23', 'reject_kept', 'C11 kept: (p.b,w.r.b)', B23, m23('    let t = (p.b, w.r.b)\n    return t.0\n'))
add('R23_C12_array_then_s_kept', 'R23', 'reject_kept', 'C12 kept: [w.r.b,p.b]; let y=w.s.b', B23, m23('    let a: [i64; 2] = [w.r.b, p.b]\n    let y: i64 = w.s.b\n    return a[0] + y\n'))
add('R23_M1_method_orig_kept', 'R23', 'reject_kept', 'M1 kept: w.r.bump(p.b) E0503', B23M, 'fn main() i64 {\n    let mut p: P23 = P23(1i64, 2i64)\n    let mut q: P23 = P23(3i64, 4i64)\n    let mut w: W23P = W23P(&mut p, &mut q)\n    let v: i64 = w.r.bump(p.b)\n    return v\n}\n')
add('R23_M2_method_self_allow', 'R23', 'allow', 'M2 allow: w.r.bump(w.r.b+1)', B23M, 'fn main() i64 {\n    let mut p: P23 = P23(1i64, 2i64)\n    let mut q: P23 = P23(3i64, 4i64)\n    let mut w: W23P = W23P(&mut p, &mut q)\n    let v: i64 = w.r.bump(w.r.b + 1i64)\n    return v\n}\n')
# R24 V/Y
def m24(body, pre='    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n'):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n' + pre + body + '}\n'
add('R24_V1_vec_elem_r_plus_p_allow', 'R24', 'allow_fix', 'V1 allow: v[0].r.b + p.b R23 reject -> R24 allow', PANC, m24('    let x: i64 = v[0].r.b + p.b\n    return x\n'))
add('R24_V2_vec_elem_r_plus_q_allow', 'R24', 'allow_fix', 'V2 allow: v[0].r.b + q.b R23 reject -> R24 allow', PANC, m24('    let x: i64 = v[0].r.b + q.b\n    return x\n'))
add('R24_V6_call_vec_elem_allow', 'R24', 'allow_fix', 'V6 allow: f(v[0].r.b,p.b) R23 reject -> R24 allow', PANC, m24('    let x: i64 = f23(v[0].r.b, p.b)\n    return x\n'))
add('R24_V7_tuple_vec_elem_allow', 'R24', 'allow_fix', 'V7 allow: (v[0].r.b,p.b) R23 reject -> R24 allow', PANC, m24('    let t = (v[0].r.b, p.b)\n    return t.0\n'))
add('R24_V18_vec_elem_s_plus_q_allow', 'R24', 'allow_fix', 'V18 allow: v[0].s.b + q.b R23 reject -> R24 allow', PANC, m24('    let x: i64 = v[0].s.b + q.b\n    return x\n'))
add('R24_Y1_vec_elem_k_plus_p_allow', 'R24', 'allow_fix', 'Y1 allow: v[0].k + p.b R23 reject -> R24 allow', PANC, m24('    let x: i64 = v[0].k + p.b\n    return x\n'))
add('R24_V4_then_s_kept', 'R24', 'reject_kept', 'V4 kept: v[0].r.b+p.b; v[0].s.b', PANC, m24('    let x: i64 = v[0].r.b + p.b\n    let y: i64 = v[0].s.b\n    return x + y\n'))
add('R24_V8_root_first_kept', 'R24', 'reject_kept', 'V8 kept: p.b + v[0].r.b', PANC, m24('    let x: i64 = p.b + v[0].r.b\n    return x\n'))
add('R24_V10_call_then_s_kept', 'R24', 'reject_kept', 'V10 kept: f(v[0].r.b,p.b); v[0].s.b', PANC, m24('    let x: i64 = f23(v[0].r.b, p.b)\n    let y: i64 = v[0].s.b\n    return x + y\n'))
add('R24_V12_call_root_first_kept', 'R24', 'reject_kept', 'V12 kept: f(p.b,v[0].r.b)', PANC, m24('    let x: i64 = f23(p.b, v[0].r.b)\n    return x\n'))
add('R24_Y6_k_read_again_kept', 'R24', 'reject_kept', 'Y6 kept: v[0].k+p.b; v[0].k', PANC, m24('    let x: i64 = v[0].k + p.b\n    let y: i64 = v[0].k\n    return x + y\n'))
add('R24_V3_self_fields_allow', 'R24', 'allow', 'V3 allow: v[0].r.b + v[0].s.b', PANC, m24('    let x: i64 = v[0].r.b + v[0].s.b\n    return x\n'))
add('R24_V9_same_elem_allow', 'R24', 'allow', 'V9 allow: v[0].r.b + v[0].r.a', PANC, m24('    let x: i64 = v[0].r.b + v[0].r.a\n    return x\n'))
add('R24_V17_two_elems_allow', 'R24', 'allow', 'V17 allow: v[0].r.b + v[1].r.b', PANC, m24('    let x: i64 = v[0].r.b + v[1].r.b\n    return x\n', pre='    let mut p2: P21 = P21(5i64, 6i64)\n    let mut q2: P21 = P21(7i64, 8i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    vec_push(v, W24(&mut p2, &mut q2, 8i64))\n'))
# IR-78 X1-X8 (allow R21-R24; expected FN)
def x_case(body):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n' + body + '}\n'
for n, body, role in [
 ('IR78_X1_bump_p_b', '    let vv: i64 = v[0].r.bump(p.b)\n    return vv\n', 'X1: v[0].r.bump(p.b)'),
 ('IR78_X2_bump_q_b', '    let vv: i64 = v[0].r.bump(q.b)\n    return vv\n', 'X2: v[0].r.bump(q.b)'),
 ('IR78_X3_bump_self', '    let vv: i64 = v[0].r.bump(v[0].r.b + 1i64)\n    return vv\n', 'X3: v[0].r.bump(v[0].r.b+1)'),
 ('IR78_X4_add_mut_s', '    let vv: i64 = v[0].r.add_mut(&mut *v[0].s)\n    return vv\n', 'X4: v[0].r.add_mut(&mut *v[0].s)'),
 ('IR78_X5_add_mut_p', '    let vv: i64 = v[0].r.add_mut(&mut p)\n    return vv\n', 'X5: v[0].r.add_mut(&mut p)'),
 ('IR78_X6_add_mut_q', '    let vv: i64 = v[0].r.add_mut(&mut q)\n    return vv\n', 'X6: v[0].r.add_mut(&mut q)'),
 ('IR78_X7_bump_p_a', '    let vv: i64 = v[0].r.bump(p.a)\n    return vv\n', 'X7: v[0].r.bump(p.a)'),
 ('IR78_X8_then_s_reject', '    let vv: i64 = v[0].r.bump(p.b)\n    let yy: i64 = v[0].s.b\n    return vv + yy\n', 'X8: v[0].r.bump(p.b); let y=v[0].s.b (reject, consistent)'),
]:
    kind = 'reject_kept' if n == 'IR78_X8_then_s_reject' else 'allow_fn'
    add(n, 'R24', kind, role + ' (IR-78; R21-R24 allow FN; Rust reject; R25 fix expected)', PANC, x_case(body))
# W residual (loop condition ref-field read then body root read; R21-R24 reject residual FP; R25 candidate)
W22 = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Pair { a: i64, b: i64 }
struct W22 { r: &mut Pair, s: &mut Pair }
'''
def wm(body):
    return 'fn main() i64 {\n    let mut p: Pair = Pair(1i64, 2i64)\n    let mut q: Pair = Pair(3i64, 4i64)\n    let mut w: W22 = W22(&mut p, &mut q)\n' + body + '}\n'
add('R24W_W1_loop_cond_read_body_root', 'R24', 'allow_fn', 'W1: while w.r.b>0 && i<1 { let x=p.b; i+=1 } (residual FP; Rust allow; R25 candidate)', W22, wm('    let mut i: i64 = 0i64\n    while w.r.b > 0i64 && i < 1i64 {\n        let x: i64 = p.b\n        i = i + 1i64\n    }\n    return 0\n'))
add('R24W_W2_loop_cond_read_body_root_then_s', 'R24', 'allow_fn', 'W2: W1 + after w.r.a (residual FP; Rust allow; R25 candidate)', W22, wm('    let mut i: i64 = 0i64\n    while w.r.b > 0i64 && i < 1i64 {\n        let x: i64 = p.b\n        i = i + 1i64\n    }\n    let y: i64 = w.r.a\n    return y\n'))
add('R24W_B4_loop_cond_read_body_q', 'R24', 'allow_fn', 'B4: while w.r.b>0 { let x=q.b } (residual FP; Rust allow; R25 candidate)', W22, wm('    while w.r.b > 0i64 {\n        let x: i64 = q.b\n    }\n    return 0\n'))
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(c['base'] + c['extra'] + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'R23/R24/IR78/W probes')
