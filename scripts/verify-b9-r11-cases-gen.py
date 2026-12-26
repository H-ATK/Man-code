import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b9-r11-cases'); os.makedirs(D, exist_ok=True)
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
    fn add_mut(&mut self, o: &mut P21) i64 {
        self.a += o.a
        return self.a
    }
}
struct W24 { r: &mut P21, s: &mut P21, k: i64 }
struct O21 { i: i64 }
'''
C = []
def add(name, kind, role, src):
    C.append({'name': name, 'round': 'B9R11', 'kind': kind, 'role': role, 'src': src})
def base(extra=''):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut p2: P21 = P21(5i64, 6i64)\n    let mut q2: P21 = P21(7i64, 8i64)\n    let mut p3: P21 = P21(11i64, 12i64)\n    let mut q3: P21 = P21(13i64, 14i64)\n    let mut a: [W24; 2] = [W24(&mut p2, &mut q2, 7i64), W24(&mut p3, &mut q3, 8i64)]\n' + extra
add('B9R11_F_FN2_dead_holder_borrow_allow', 'allow_fix', 'F_FN2 allow: o=W(&mut p); a unrelated; a[0].r.bump(p.b) R10 reject -> R11 allow (Rust NLL allow)', base('    let o: W24 = W24(&mut p, &mut q, 7i64)\n    let x: i64 = a[0].r.bump(p.b)\n    return x\n}\n'))
add('B9R11_F_FN3_dead_holder_mut_allow', 'allow_fix', 'F_FN3 allow: o=W(&mut p); a unrelated; a[0].r.add_mut(&mut p) R10 reject -> R11 allow', base('    let o: W24 = W24(&mut p, &mut q, 7i64)\n    let x: i64 = a[0].r.add_mut(&mut p)\n    return x\n}\n'))
add('B9R11_dead_shared_holder_allow', 'allow_fix', 'dead shared allow: let x=&o; a[0].r.bump(o.i) (x unused) R10 reject -> R11 allow', base('    let o: O21 = O21(1i64)\n    let x: &O21 = &o\n    let y: i64 = a[0].r.bump(o.i)\n    return y\n}\n'))
add('B9R11_dead_method_holder_allow', 'allow_fix', 'dead method allow: o2.bump(1); a[0].r.bump(o2.a) R10 reject -> R11 allow', base('    let mut o2: P21 = P21(9i64, 10i64)\n    let d: i64 = o2.bump(1i64)\n    let y: i64 = a[0].r.bump(o2.a)\n    return y\n}\n'))
add('B9R11_owner_alive_kept', 'reject_kept', 'owner alive kept: a[0].r.bump(p.b); let y=o.s.a reject (Rust E0503)', base('    let o: W24 = W24(&mut p, &mut q, 7i64)\n    let x: i64 = a[0].r.bump(p.b)\n    let y: i64 = o.s.a\n    return x + y\n}\n'))
add('B9R11_loop_borrowed_arg_kept', 'reject_kept', 'loop borrowed arg kept: for { a[0].r.bump(p.b) } reject (Rust E0503)', base('    let o: W24 = W24(&mut p, &mut q, 7i64)\n    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        s += a[0].r.bump(p.b)\n    }\n    return s\n}\n'))
add('B9R11_loop_unrelated_holder_allow', 'allow', 'loop unrelated holder allow: for { a[0].r.bump(o.i) }', base('    let o: O21 = O21(1i64)\n    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        s += a[0].r.bump(o.i)\n    }\n    return s\n}\n'))
add('B9R11_active_shared_holder_fp_kept', 'reject_kept', 'active shared holder FP kept: let x=&o; a[0].r.bump(o.i); let y=x.i reject (Rust allow; R12+)', base('    let o: O21 = O21(1i64)\n    let x: &O21 = &o\n    let y: i64 = a[0].r.bump(o.i)\n    let z: i64 = x.i\n    return y + z\n}\n'))
add('B9R11_X1_borrowed_arg_kept', 'reject_kept', 'B9R11_X1_borrowed_arg_kept', '')
add('B9R11_X5_borrowed_mut_kept', 'reject_kept', 'B9R11_X5_borrowed_mut_kept', '')
add('B9R11_mix_borrowed_unrelated_kept', 'reject_kept', 'B9R11_mix_borrowed_unrelated_kept', '')
add('B9R11_AR3_same_field_kept', 'reject_kept', 'AR3 kept: same-field &mut', base('    let x: i64 = a[0].r.add_mut(&mut *a[0].r)\n    return x\n}\n'))
add('B9R11_D13_borrowed_root_index_kept', 'reject_kept', 'B9R11_D13_borrowed_root_index_kept', '')
add('B9R11_G1_allow', 'allow', 'G1 allow: a[0].r.bump(o.i)', base('    let o: O21 = O21(1i64)\n    let x: i64 = a[0].r.bump(o.i)\n    return x\n}\n'))
add('B9R11_G8b_allow', 'allow', 'G8b allow: a[0].r.add_mut(&mut o2)', base('    let mut o2: P21 = P21(9i64, 10i64)\n    let x: i64 = a[0].r.add_mut(&mut o2)\n    return x\n}\n'))
add('B9R11_R9_G2_allow', 'allow', 'R9 G2 allow: a[o.i].r.bump(a[0].r.b+1)', base('    let o: O21 = O21(1i64)\n    let x: i64 = a[o.i].r.bump(a[0].r.b + 1i64)\n    return x\n}\n'))
add('B9R11_R7_X3_allow', 'allow', 'R7 X3 allow: a[0].r.bump(a[0].r.b+1)', base('    let x: i64 = a[0].r.bump(a[0].r.b + 1i64)\n    return x\n}\n'))
add('B9R11_Vec_X3_kept', 'reject_kept', 'Vec X3 kept (E0502)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = v[0].r.bump(v[0].r.b + 1i64)\n    return x\n}\n')
add('B9R11_A1_allow', 'allow', 'R4 A1 allow: immutable w; w.r.a=9', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let w: W24 = W24(&mut p, &mut q, 7i64)\n    w.r.a = 9i64\n    return w.r.a\n}\n')
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(BASE + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'B9-R11 probes')
