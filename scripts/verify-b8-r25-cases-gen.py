import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b8-r25-cases'); os.makedirs(D, exist_ok=True)
PANC = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) i64 {
        self.a += k
        return self.a
    }
    fn bump0(&mut self) i64 {
        return self.a
    }
    fn add_mut(&mut self, o: &mut P21) i64 {
        self.a += o.a
        return self.a
    }
}
struct W24 { r: &mut P21, s: &mut P21, k: i64 }
'''
W22 = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Pair { a: i64, b: i64 }
struct W22 { r: &mut Pair, s: &mut Pair }
'''
C = []
def add(name, kind, role, base, src, extra=''):
    C.append({'name': name, 'round': 'R25', 'kind': kind, 'role': role, 'base': base, 'extra': extra, 'src': src})
def xc(body):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n' + body + '}\n'
for n, body, role in [
 ('R25_X1_bump_p_b', '    let vv: i64 = v[0].r.bump(p.b)\n    return vv\n', 'X1: v[0].r.bump(p.b) R24 allow -> R25 reject'),
 ('R25_X2_bump_q_b', '    let vv: i64 = v[0].r.bump(q.b)\n    return vv\n', 'X2: v[0].r.bump(q.b) R24 allow -> R25 reject'),
 ('R25_X3_bump_self', '    let vv: i64 = v[0].r.bump(v[0].r.b + 1i64)\n    return vv\n', 'X3: v[0].r.bump(v[0].r.b+1) R24 allow -> R25 reject'),
 ('R25_X4_add_mut_s', '    let vv: i64 = v[0].r.add_mut(&mut *v[0].s)\n    return vv\n', 'X4: v[0].r.add_mut(&mut *v[0].s) R24 allow -> R25 reject'),
 ('R25_X5_add_mut_p', '    let vv: i64 = v[0].r.add_mut(&mut p)\n    return vv\n', 'X5: v[0].r.add_mut(&mut p) R24 allow -> R25 reject'),
 ('R25_X6_add_mut_q', '    let vv: i64 = v[0].r.add_mut(&mut q)\n    return vv\n', 'X6: v[0].r.add_mut(&mut q) R24 allow -> R25 reject'),
 ('R25_X7_bump_p_a', '    let vv: i64 = v[0].r.bump(p.a)\n    return vv\n', 'X7: v[0].r.bump(p.a) R24 allow -> R25 reject'),
]:
    add(n, 'reject_fix', role, PANC, xc(body))
add('R25_X8_then_s_kept', 'reject_kept', 'X8: v[0].r.bump(p.b); v[0].s.b reject (R24/R25)', PANC, xc('    let vv: i64 = v[0].r.bump(p.b)\n    let yy: i64 = v[0].s.b\n    return vv + yy\n'))
add('R25_Z1_bump0_allow', 'allow', 'Z1: v[0].r.bump0() allow', PANC, xc('    let vv: i64 = v[0].r.bump0()\n    return vv\n'))
add('R25_Z2_bump0_then_p_b_allow', 'allow', 'Z2: bump0(); let x=p.b allow', PANC, xc('    let vv: i64 = v[0].r.bump0()\n    let x: i64 = p.b\n    return vv + x\n'))
add('R25_Z7_bump0_then_s_allow', 'allow', 'Z7: bump0(); v[0].s.b allow', PANC, xc('    let vv: i64 = v[0].r.bump0()\n    let y: i64 = v[0].s.b\n    return vv + y\n'))
add('R25_Z8_bump0_then_p_assign_allow', 'allow', 'Z8: bump0(); p.b=5 allow', PANC, xc('    let vv: i64 = v[0].r.bump0()\n    p.b = 5i64\n    return vv\n'))
add('R25_Z9_bump0_plus_p_b_allow', 'allow', 'Z9: bump0()+p.b allow', PANC, xc('    let x: i64 = v[0].r.bump0() + p.b\n    return x\n'))
add('R25_Z10_bump0_plus_q_b_allow', 'allow', 'Z10: bump0()+q.b allow', PANC, xc('    let x: i64 = v[0].r.bump0() + q.b\n    return x\n'))
add('R25_Z3_bump_const_conservative_fp', 'reject_fix', 'Z3: v[0].r.bump(1) R24 allow -> R25 reject (conservative FP; Rust allow; known cost)', PANC, xc('    let vv: i64 = v[0].r.bump(1i64)\n    return vv\n'))
add('R25_Z4_bump_local_conservative_fp', 'reject_fix', 'Z4: v[0].r.bump(z1) R24 allow -> R25 reject (conservative FP; Rust allow)', PANC, xc('    let z1: i64 = 9i64\n    let vv: i64 = v[0].r.bump(z1)\n    return vv\n'))
add('R25_Z5_struct_receiver_allow', 'allow', 'Z5: struct w.r.bump(1) allow (R21/R25)', PANC, 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w = W24(&mut p, &mut q, 7i64)\n    let vv: i64 = w.r.bump(1i64)\n    return vv\n}\n')
add('R25_Z6_struct_receiver_orig_kept', 'reject_kept', 'Z6: struct w.r.bump(p.b) reject (R21/R25)', PANC, 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w = W24(&mut p, &mut q, 7i64)\n    let vv: i64 = w.r.bump(p.b)\n    return vv\n}\n')
# nested vv[0][0]
NEST = '''fn main() i64 {
    let mut p: P21 = P21(1i64, 2i64)
    let mut q: P21 = P21(3i64, 4i64)
    let mut inner: Vec<W24> = vec_new()
    vec_push(inner, W24(&mut p, &mut q, 7i64))
    let mut vv: Vec<Vec<W24>> = vec_new()
    vec_push(vv, inner)
'''
add('R25_Z11_nested_arg_reject', 'reject_fix', 'Z11: nested vv[0][0].r.bump(p.b) R24 allow -> R25 reject', PANC, NEST + '    let vv0: i64 = vv[0][0].r.bump(p.b)\n    return vv0\n}\n')
add('R25_Z12_nested_bump0_allow', 'allow', 'Z12: nested vv[0][0].r.bump0() allow', PANC, NEST + '    let vv0: i64 = vv[0][0].r.bump0()\n    return vv0\n}\n')
# W / D5
def wm(body, pre='    let mut i: i64 = 0i64\n'):
    return 'fn main() i64 {\n    let mut p: Pair = Pair(1i64, 2i64)\n    let mut q: Pair = Pair(3i64, 4i64)\n    let mut w: W22 = W22(&mut p, &mut q)\n' + pre + body + '}\n'
add('R25_W1_loop_read_root_kept', 'reject_kept', 'W1 real read: while w.r.b>0 && i<1 { let x=p.b; i+=1 } reject (Rust E0503; D226)', W22, wm('    while w.r.b > 0i64 && i < 1i64 {\n        let x: i64 = p.b\n        i = i + 1i64\n    }\n    return 0\n'))
add('R25_W2_loop_read_then_s_kept', 'reject_kept', 'W2 real read + after w.r.a: reject (Rust E0503; D226)', W22, wm('    while w.r.b > 0i64 && i < 1i64 {\n        let x: i64 = p.b\n        i = i + 1i64\n    }\n    let y: i64 = w.r.a\n    return y\n'))
add('R25_B4_loop_read_q_kept', 'reject_kept', 'B4 real read: while w.r.b>0 { let x=q.b } reject (Rust E0503; D226)', W22, wm('    while w.r.b > 0i64 {\n        let x: i64 = q.b\n    }\n    return 0\n', pre=''))
add('R25_D5_read_kept', 'reject_kept', 'D5 real read form: while w.r.b>0 && i<1 { let x=q.b; i+=1 } reject (Rust E0503; D226)', W22, wm('    let mut j: i64 = 0i64\n    while w.r.b > 0i64 && j < 1i64 {\n        let x: i64 = q.b\n        j = j + 1i64\n    }\n    return 0\n', pre=''))
add('R25_D5_ignore_form', 'reject_kept', 'D5 ignore form: while w.r.b>0 && i<1 { let _=p.b; i+=1 } (R24 report probe; Rust allow; Man reject is conservative FP; not FN)', W22, wm('    while w.r.b > 0i64 && i < 1i64 {\n        let _ = p.b\n        i = i + 1i64\n    }\n    return 0\n'))
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(c['base'] + c['extra'] + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'R25 probes')
