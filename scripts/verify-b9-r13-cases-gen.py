import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b9-r13-cases'); os.makedirs(D, exist_ok=True)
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
    C.append({'name': name, 'round': 'B9R13', 'kind': kind, 'role': role, 'src': src})
def vbase(extra=''):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut p2: P21 = P21(5i64, 6i64)\n    let mut q2: P21 = P21(7i64, 8i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p2, &mut q2, 7i64))\n' + extra
def vbp(extra=''):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n' + extra
def abase(extra=''):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut p2: P21 = P21(5i64, 6i64)\n    let mut q2: P21 = P21(7i64, 8i64)\n    let mut p3: P21 = P21(11i64, 12i64)\n    let mut q3: P21 = P21(13i64, 14i64)\n    let mut a: [W24; 2] = [W24(&mut p2, &mut q2, 7i64), W24(&mut p3, &mut q3, 8i64)]\n' + extra
add('B9R13_vec_live_shared_read_allow', 'allow_fix', 'R12 FP closed: let x=&o; v[0].r.bump(o.i); let y=x.i R12 reject -> R13 allow', vbase('    let o: O21 = O21(1i64)\n    let x: &O21 = &o\n    let y: i64 = v[0].r.bump(o.i)\n    let z: i64 = x.i\n    return y + z\n}\n'))
add('B9R13_vec_live_shared_binary_allow', 'allow_fix', 'R12 FP closed: v[0].r.bump(o.i+1); let y=x.i R12 reject -> R13 allow', vbase('    let o: O21 = O21(1i64)\n    let x: &O21 = &o\n    let y: i64 = v[0].r.bump(o.i + 1i64)\n    let z: i64 = x.i\n    return y + z\n}\n'))
add('B9R13_vec_live_shared_loop_allow', 'allow_fix', 'R12 FP closed: loop v[0].r.bump(o.i); x after loop R12 reject -> R13 allow', vbase('    let o: O21 = O21(1i64)\n    let x: &O21 = &o\n    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        s += v[0].r.bump(o.i)\n    }\n    let z: i64 = x.i\n    return s + z\n}\n'))
add('B9R13_vec_live_shared_o2_allow', 'allow_fix', 'R12 FP closed: let x=&o2; v[0].r.bump(o2.a); let y=x.a R12 reject -> R13 allow', vbase('    let o2: P21 = P21(9i64, 10i64)\n    let x: &P21 = &o2\n    let y: i64 = v[0].r.bump(o2.a)\n    let z: i64 = x.a\n    return y + z\n}\n'))
add('B9R13_vec_dead_shared_allow', 'allow_fix', 'R12 FP closed: let x=&o; v[0].r.bump(o.i) (x unused) R12 reject -> R13 allow', vbase('    let o: O21 = O21(1i64)\n    let x: &O21 = &o\n    let y: i64 = v[0].r.bump(o.i)\n    return y\n}\n'))
add('B9R13_vec_G4_allow', 'allow', 'G4 allow: v[0].r.bump(o.i)', vbase('    let o: O21 = O21(1i64)\n    let x: i64 = v[0].r.bump(o.i)\n    return x\n}\n'))
add('B9R13_vec_G9b_allow', 'allow', 'G9b allow: v[0].r.add_mut(&mut o2)', vbase('    let mut o2: P21 = P21(9i64, 10i64)\n    let x: i64 = v[0].r.add_mut(&mut o2)\n    return x\n}\n'))
add('B9R13_vec_shared_mut_arg_kept', 'reject_kept', 'Vec shared + &mut arg kept: let x=&o2; v[0].r.add_mut(&mut o2); let y=x.a (Rust E0502)', vbase('    let mut o2: P21 = P21(9i64, 10i64)\n    let x: &P21 = &o2\n    let y: i64 = v[0].r.add_mut(&mut o2)\n    let z: i64 = x.a\n    return y + z\n}\n'))
add('B9R13_vec_live_mut_read_kept', 'reject_kept', 'Vec live mut + read kept: let x=&mut o2; v[0].r.bump(o2.a); let y=x.a (Rust E0503)', vbase('    let mut o2: P21 = P21(9i64, 10i64)\n    let x: &mut P21 = &mut o2\n    let y: i64 = v[0].r.bump(o2.a)\n    let z: i64 = x.a\n    return y + z\n}\n'))
add('B9R13_vec_owner_alive_kept', 'reject_kept', 'Vec owner alive kept: o=W(&mut p); v unrelated; v[0].r.bump(p.b); let y=o.s.a (E0503)', vbase('    let o: W24 = W24(&mut p, &mut q, 7i64)\n    let x: i64 = v[0].r.bump(p.b)\n    let y: i64 = o.s.a\n    return x + y\n}\n'))
add('B9R13_vec_X1_borrowed_arg_kept', 'reject_kept', 'Vec X1 kept: v[0].r.bump(p.b) (p borrowed by v)', vbp('    let x: i64 = v[0].r.bump(p.b)\n    return x\n}\n'))
add('B9R13_vec_X5_borrowed_mut_kept', 'reject_kept', 'Vec X5 kept: v[0].r.add_mut(&mut p) (p borrowed by v)', vbp('    let x: i64 = v[0].r.add_mut(&mut p)\n    return x\n}\n'))
add('B9R13_VX3_kept', 'reject_kept', 'VX3 kept: v[0].r.bump(v[0].r.b+1) (E0502)', vbp('    let x: i64 = v[0].r.bump(v[0].r.b + 1i64)\n    return x\n}\n'))
add('B9R13_VX4_kept', 'reject_kept', 'VX4 kept: v[0].r.bump(v[0].s.a+1) (E0502)', vbp('    let x: i64 = v[0].r.bump(v[0].s.a + 1i64)\n    return x\n}\n'))
add('B9R13_vec_dead_mut_holder_fp_kept', 'reject_kept', 'Vec dead mut holder FP kept: o=W(&mut p); v unrelated; v[0].r.bump(p.b) reject (Rust allow; R14+)', vbase('    let o: W24 = W24(&mut p, &mut q, 7i64)\n    let x: i64 = v[0].r.bump(p.b)\n    return x\n}\n'))
add('B9R13_vec_loop_mut_holder_fp_kept', 'reject_kept', 'Vec loop mut holder FP kept: o=W(&mut p); for { v[0].r.bump(p.b) } reject (Rust allow; R14+)', vbase('    let o: W24 = W24(&mut p, &mut q, 7i64)\n    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        s += v[0].r.bump(p.b)\n    }\n    return s\n}\n'))
add('B9R13_AR3_kept', 'reject_kept', 'AR3 kept: array same-field &mut', abase('    let x: i64 = a[0].r.add_mut(&mut *a[0].r)\n    return x\n}\n'))
add('B9R13_array_X1_kept', 'reject_kept', 'array X1 kept: a[0].r.bump(p.b) (p borrowed by a)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut p2: P21 = P21(5i64, 6i64)\n    let mut q2: P21 = P21(7i64, 8i64)\n    let mut a: [W24; 2] = [W24(&mut p, &mut q, 7i64), W24(&mut p2, &mut q2, 8i64)]\n    let x: i64 = a[0].r.bump(p.b)\n    return x\n}\n')
add('B9R13_array_F_FN2_allow', 'allow', 'array R11 F_FN2 allow: dead holder o; a[0].r.bump(p.b)', abase('    let o: W24 = W24(&mut p, &mut q, 7i64)\n    let x: i64 = a[0].r.bump(p.b)\n    return x\n}\n'))
add('B9R13_array_live_shared_allow', 'allow', 'array R12 live shared read allow: let x=&o; a[0].r.bump(o.i); let y=x.i', abase('    let o: O21 = O21(1i64)\n    let x: &O21 = &o\n    let y: i64 = a[0].r.bump(o.i)\n    let z: i64 = x.i\n    return y + z\n}\n'))
add('B9R13_R9_G2_allow', 'allow', 'R9 G2 allow: a[o.i].r.bump(a[0].r.b+1)', abase('    let o: O21 = O21(1i64)\n    let x: i64 = a[o.i].r.bump(a[0].r.b + 1i64)\n    return x\n}\n'))
add('B9R13_R7_X3_allow', 'allow', 'R7 X3 allow: a[0].r.bump(a[0].r.b+1)', abase('    let x: i64 = a[0].r.bump(a[0].r.b + 1i64)\n    return x\n}\n'))
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(BASE + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'B9-R13 probes')
