import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b8-r28-cases'); os.makedirs(D, exist_ok=True)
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
    fn add(&mut self, x: i64, y: i64) i64 {
        self.a += x + y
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
    C.append({'name': name, 'round': 'R28', 'kind': kind, 'role': role, 'src': src})
def vsrc(body, pre='    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n'):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n' + pre + body + '}\n'
def asrc(body):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n' + body + '}\n'
# Vec scalar args allow_fix R28
add('R28_VZ1_bump_1', 'allow_fix', 'VZ1 allow: v[0].r.bump(1) R27 reject -> R28 allow', vsrc('    let x: i64 = v[0].r.bump(1i64)\n    return x\n'))
add('R28_VZ2_bump_local', 'allow_fix', 'VZ2 allow: v[0].r.bump(z1) R27 reject -> R28 allow', vsrc('    let z1: i64 = 9i64\n    let x: i64 = v[0].r.bump(z1)\n    return x\n'))
add('R28_VZ4_add_1_2', 'allow_fix', 'VZ4 allow: v[0].r.add(1,2) R27 reject -> R28 allow', vsrc('    let x: i64 = v[0].r.add(1i64, 2i64)\n    return x\n'))
add('R28_VZ5_then_v_s', 'allow_fix', 'VZ5 allow: bump(1); let y=v[0].s.b', vsrc('    let r: i64 = v[0].r.bump(1i64)\n    let y: i64 = v[0].s.b\n    return r + y\n'))
add('R28_VZ6_then_root', 'allow_fix', 'VZ6 allow: bump(1); let x=p.b', vsrc('    let r: i64 = v[0].r.bump(1i64)\n    let x: i64 = p.b\n    return r + x\n'))
add('R28_VZ7_then_write_root', 'allow_fix', 'VZ7 allow: bump(1); p.b=5', vsrc('    let r: i64 = v[0].r.bump(1i64)\n    p.b = 5i64\n    return r\n'))
# array scalar args allow_fix R28
add('R28_AZ1_bump_1', 'allow_fix', 'AZ1 allow: a[0].r.bump(1) R27 reject -> R28 allow', asrc('    let x: i64 = a[0].r.bump(1i64)\n    return x\n'))
add('R28_AZ2_bump_local', 'allow_fix', 'AZ2 allow: a[0].r.bump(k2) R27 reject -> R28 allow', asrc('    let k2: i64 = 9i64\n    let x: i64 = a[0].r.bump(k2)\n    return x\n'))
add('R28_AZ3_then_root', 'allow_fix', 'AZ3 allow: bump(1); let x=p.b', asrc('    let r: i64 = a[0].r.bump(1i64)\n    let x: i64 = p.b\n    return r + x\n'))
# rejects kept: Vec/array X1/X2/X5/X6/X7
for pre, tag in [('v', 'Vec'), ('a', 'Arr')]:
    gen = (lambda b: vsrc(b)) if pre == 'v' else asrc
    add(f'R28_{tag}_X1_bump_p_b', 'reject_kept', f'{tag} X1 kept: {pre}[0].r.bump(p.b)', gen(f'    let x: i64 = {pre}[0].r.bump(p.b)\n    return x\n'))
    add(f'R28_{tag}_X2_bump_q_b', 'reject_kept', f'{tag} X2 kept: {pre}[0].r.bump(q.b)', gen(f'    let x: i64 = {pre}[0].r.bump(q.b)\n    return x\n'))
    add(f'R28_{tag}_X5_add_mut_p', 'reject_kept', f'{tag} X5 kept: {pre}[0].r.add_mut(&mut p)', gen(f'    let x: i64 = {pre}[0].r.add_mut(&mut p)\n    return x\n'))
    add(f'R28_{tag}_X6_add_mut_q', 'reject_kept', f'{tag} X6 kept: {pre}[0].r.add_mut(&mut q)', gen(f'    let x: i64 = {pre}[0].r.add_mut(&mut q)\n    return x\n'))
    add(f'R28_{tag}_X7_bump_p_a', 'reject_kept', f'{tag} X7 kept: {pre}[0].r.bump(p.a)', gen(f'    let x: i64 = {pre}[0].r.bump(p.a)\n    return x\n'))
# X3/X4 distinctions
add('R28_Vec_X3_bump_self_nonfp', 'reject_kept', 'Vec X3 non-FP: v[0].r.bump(v[0].r.b+1) reject; Rust E0502', vsrc('    let x: i64 = v[0].r.bump(v[0].r.b + 1i64)\n    return x\n'))
add('R28_Vec_X4_add_mut_s_nonfp', 'reject_kept', 'Vec X4 non-FP: v[0].r.add_mut(&mut *v[0].s) reject; Rust E0499', vsrc('    let x: i64 = v[0].r.add_mut(&mut *v[0].s)\n    return x\n'))
add('R28_Arr_X3_bump_self_fp', 'reject_kept', 'Arr X3 conservative FP: a[0].r.bump(a[0].r.b+1) reject R28; Rust allow; R29+', asrc('    let x: i64 = a[0].r.bump(a[0].r.b + 1i64)\n    return x\n'))
add('R28_Arr_X4_add_mut_s_fp', 'reject_kept', 'Arr X4 conservative FP: a[0].r.add_mut(&mut *a[0].s) reject R28; Rust allow; R29+', asrc('    let x: i64 = a[0].r.add_mut(&mut *a[0].s)\n    return x\n'))
# R27 struct/tuple field Vec regression
def ov(body, pre='    let mut o: OV = OV(vec_new(), 5i64)\n    vec_push(o.v, W24(&mut p, &mut q, 7i64))\n'):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n' + pre + body + '}\n'
add('R28_P1_regression', 'allow', 'P1 regression: o.v[0].r.b+p.b allow', ov('    let x: i64 = o.v[0].r.b + p.b\n    return x\n'))
add('R28_P5_regression', 'reject_kept', 'P5 regression: o.v[0].r.b+p.b; o.v[0].s.b reject', ov('    let x: i64 = o.v[0].r.b + p.b\n    let y: i64 = o.v[0].s.b\n    return x + y\n'))
add('R28_A10_regression', 'allow', 'A10 if-cond read allow (D230)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n    let mut x: i64 = 0i64\n    if a[0].r.b > 0i64 {\n        x = p.b\n    }\n    return x\n}\n')
add('R28_O5_regression', 'reject_kept', 'O5 regression: p.bump(v[0].r.b) reject', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = p.bump(v[0].r.b)\n    return x\n}\n')
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(BASE + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'R28 probes')
