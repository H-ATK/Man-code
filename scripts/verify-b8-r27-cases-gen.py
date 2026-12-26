import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b8-r27-cases'); os.makedirs(D, exist_ok=True)
BASE = '''#[panic_handler]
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
struct OV { v: Vec<W24>, k: i64 }
struct OT { v: Vec<W24> }
struct OI { inner: OT }
fn f23(a: i64, b: i64) i64 {
    return a + b
}
'''
C = []
def add(name, kind, role, src):
    C.append({'name': name, 'round': 'R27', 'kind': kind, 'role': role, 'src': src})
def ov(body, pre='    let mut o: OV = OV(vec_new(), 5i64)\n    vec_push(o.v, W24(&mut p, &mut q, 7i64))\n'):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n' + pre + body + '}\n'
add('R27_P1_ov_v_r_plus_p', 'allow_fix', 'P1 allow: o.v[0].r.b+p.b R26 reject -> R27 allow', ov('    let x: i64 = o.v[0].r.b + p.b\n    return x\n'))
add('R27_P2_ov_v_r_plus_q', 'allow_fix', 'P2 allow: +q.b', ov('    let x: i64 = o.v[0].r.b + q.b\n    return x\n'))
add('R27_P3_call', 'allow_fix', 'P3 allow: f(o.v[0].r.b,p.b)', ov('    let x: i64 = f23(o.v[0].r.b, p.b)\n    return x\n'))
add('R27_P4_tuple', 'allow_fix', 'P4 allow: (o.v[0].r.b,p.b)', ov('    let t = (o.v[0].r.b, p.b)\n    return t.0\n'))
add('R27_P6_normal_field', 'allow_fix', 'P6 allow: o.v[0].k+p.b', ov('    let x: i64 = o.v[0].k + p.b\n    return x\n'))
add('R27_P8_tuple_field_vec', 'allow_fix', 'P8 allow: t.0.v[0].r.b+p.b', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut t: OT = OT(vec_new())\n    vec_push(t.v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = t.0.v[0].r.b + p.b\n    return x\n}\n')
add('R27_P9_nested_field_vec', 'allow_fix', 'P9 allow: o.inner.v[0].r.b+p.b', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut o: OI = OI(vec_new())\n    vec_push(o.inner, W24(&mut p, &mut q, 7i64))\n    let x: i64 = o.inner.v[0].r.b + p.b\n    return x\n}\n')
add('R27_P5_then_s_kept', 'reject_kept', 'P5 kept: o.v[0].r.b+p.b; o.v[0].s.b', ov('    let x: i64 = o.v[0].r.b + p.b\n    let y: i64 = o.v[0].s.b\n    return x + y\n'))
add('R27_P7_root_first_kept', 'reject_kept', 'P7 kept: p.b+o.v[0].r.b', ov('    let x: i64 = p.b + o.v[0].r.b\n    return x\n'))
# O root/receiver conflicts
add('R27_O5_p_bump_v_elem', 'reject_kept', 'O5 kept: p.bump(v[0].r.b)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = p.bump(v[0].r.b)\n    return x\n}\n')
add('R27_O6_p_bump_a_elem', 'reject_kept', 'O6 kept: p.bump(a[0].r.b)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n    let x: i64 = p.bump(a[0].r.b)\n    return x\n}\n')
add('R27_O7_p_bump_w_r', 'reject_kept', 'O7 kept: p.bump(w.r.b)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w = W24(&mut p, &mut q, 7i64)\n    let x: i64 = p.bump(w.r.b)\n    return x\n}\n')
add('R27_O8_v_bump_w_s', 'reject_kept', 'O8 kept: v[0].r.bump(w.s.b+1)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w = W24(&mut p, &mut q, 7i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = v[0].r.bump(w.s.b + 1i64)\n    return x\n}\n')
add('R27_O9_w_bump_v_s', 'reject_kept', 'O9 kept: w.r.bump(v[0].s.b+1)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w = W24(&mut p, &mut q, 7i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = w.r.bump(v[0].s.b + 1i64)\n    return x\n}\n')
# A10 / A10b / A1 comparisons and X3/X4/Z3/Z4 residuals
add('R27_A10_if_cond_read', 'allow', 'A10 if-cond read: R25/R26/R27 allow (D230 correction)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n    let mut x: i64 = 0i64\n    if a[0].r.b > 0i64 {\n        x = p.b\n    }\n    return x\n}\n')
add('R27_A10b_normal_field_allow', 'allow', 'A10b normal field: a[0].k+p.b allow (R25 reject -> R26/R27 allow)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n    let x: i64 = a[0].k + p.b\n    return x\n}\n')
for n, body, role in [
 ('R27_X3_v_bump_self_residual', 'v[0].r.bump(v[0].r.b + 1i64)', 'X3 residual: v[0].r.bump(v[0].r.b+1) R26/R27 reject (conservative FP; Rust allow; R28+)'),
 ('R27_X4_v_add_mut_s_residual', 'v[0].r.add_mut(&mut *v[0].s)', 'X4 residual: add_mut(&mut *v[0].s) R26/R27 reject (conservative FP; Rust allow; R28+)'),
 ('R27_Z3_v_bump_const_residual', 'v[0].r.bump(1i64)', 'Z3 residual: v[0].r.bump(1) R26/R27 reject (conservative FP; Rust allow; R28+)'),
 ('R27_Z4_v_bump_local_residual', 'v[0].r.bump(9i64)', 'Z4 residual: v[0].r.bump(z1) R26/R27 reject (conservative FP; Rust allow; R28+)'),
]:
    add(n, 'reject_kept', role, 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = ' + body + '\n    return x\n}\n')
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(BASE + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'R27 probes')
