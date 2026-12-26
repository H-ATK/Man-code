import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b8-r29-cases'); os.makedirs(D, exist_ok=True)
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
    C.append({'name': name, 'round': 'R29', 'kind': kind, 'role': role, 'src': src})
def wsrc(body, pre='    let mut w = W24(&mut p, &mut q, 7i64)\n'):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n' + pre + body + '}\n'
def vsrc(body):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n' + body + '}\n'
add('R29_R1_reborrow_w_r_plus_p', 'allow_fix', 'R1 allow: let r=&mut *w.r; r.b+p.b R28 reject -> R29 allow', wsrc('    let r = &mut *w.r\n    let x: i64 = r.b + p.b\n    return x\n'))
add('R29_R5_reborrow_call_p', 'allow_fix', 'R5 allow: let r=&mut *w.r; f(r.b,p.b)', wsrc('    let r = &mut *w.r\n    let x: i64 = f23(r.b, p.b)\n    return x\n'))
add('R29_R6_reborrow_tuple_p', 'allow_fix', 'R6 allow: let r=&mut *w.r; (r.b,p.b)', wsrc('    let r = &mut *w.r\n    let t = (r.b, p.b)\n    return t.0\n'))
add('R29_Q7_reborrow_vec_r_plus_p', 'allow_fix', 'Q7 allow: let r=&mut *v[0].r; r.b+p.b R28 reject -> R29 allow', vsrc('    let r = &mut *v[0].r\n    let x: i64 = r.b + p.b\n    return x\n'))
add('R29_R2_then_w_s_kept', 'reject_kept', 'R2 kept: r.b+p.b; w.s.b', wsrc('    let r = &mut *w.r\n    let x: i64 = r.b + p.b\n    let y: i64 = w.s.b\n    return x + y\n'))
add('R29_R3_then_w_r_a_kept', 'reject_kept', 'R3 kept: r.b+p.b; w.r.a', wsrc('    let r = &mut *w.r\n    let x: i64 = r.b + p.b\n    let y: i64 = w.r.a\n    return x + y\n'))
add('R29_R4_then_r_a_kept', 'reject_kept', 'R4 kept: r.b+p.b; r.a', wsrc('    let r = &mut *w.r\n    let x: i64 = r.b + p.b\n    let y: i64 = r.a\n    return x + y\n'))
add('R29_R7_root_first_kept', 'reject_kept', 'R7 kept: p.b + r.b', wsrc('    let r = &mut *w.r\n    let x: i64 = p.b + r.b\n    return x\n'))
add('R29_Z3_vec_bump_1_allow', 'allow', 'Z3 allow: v[0].r.bump(1) (R28 fixed)', vsrc('    let x: i64 = v[0].r.bump(1i64)\n    return x\n'))
add('R29_Z4_vec_bump_local_allow', 'allow', 'Z4 allow: v[0].r.bump(z1) (R28 fixed)', vsrc('    let z1: i64 = 9i64\n    let x: i64 = v[0].r.bump(z1)\n    return x\n'))
add('R29_Arr_X3_fp_kept', 'reject_kept', 'array X3 FP kept: a[0].r.bump(a[0].r.b+1) reject (Rust allow; R30+ not run)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n    let x: i64 = a[0].r.bump(a[0].r.b + 1i64)\n    return x\n}\n')
add('R29_Arr_X4_fp_kept', 'reject_kept', 'array X4 FP kept: a[0].r.add_mut(&mut *a[0].s) reject (Rust allow; R30+ not run)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n    let x: i64 = a[0].r.add_mut(&mut *a[0].s)\n    return x\n}\n')
add('R29_Vec_X3_nonfp_kept', 'reject_kept', 'Vec X3 non-FP kept: v[0].r.bump(v[0].r.b+1) reject (Rust E0502)', vsrc('    let x: i64 = v[0].r.bump(v[0].r.b + 1i64)\n    return x\n'))
add('R29_Vec_X4_nonfp_kept', 'reject_kept', 'Vec X4 non-FP kept: v[0].r.add_mut(&mut *v[0].s) reject (Rust E0499)', vsrc('    let x: i64 = v[0].r.add_mut(&mut *v[0].s)\n    return x\n'))
# regressions
add('R29_P1_regression', 'allow', 'P1 regression: o.v[0].r.b+p.b allow', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut o: OV = OV(vec_new(), 5i64)\n    vec_push(o.v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = o.v[0].r.b + p.b\n    return x\n}\n')
add('R29_P5_regression', 'reject_kept', 'P5 regression: o.v[0].r.b+p.b; o.v[0].s.b reject', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut o: OV = OV(vec_new(), 5i64)\n    vec_push(o.v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = o.v[0].r.b + p.b\n    let y: i64 = o.v[0].s.b\n    return x + y\n}\n')
add('R29_A10_regression', 'allow', 'A10 regression: if a[0].r.b>0 { x=p.b } allow', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n    let mut x: i64 = 0i64\n    if a[0].r.b > 0i64 {\n        x = p.b\n    }\n    return x\n}\n')
add('R29_X1_vec_kept', 'reject_kept', 'Vec X1 kept: v[0].r.bump(p.b) reject', vsrc('    let x: i64 = v[0].r.bump(p.b)\n    return x\n'))
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(BASE + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'R29 probes')
