import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b9-r12-cases'); os.makedirs(D, exist_ok=True)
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
    C.append({'name': name, 'round': 'B9R12', 'kind': kind, 'role': role, 'src': src})
def base(extra=''):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut p2: P21 = P21(5i64, 6i64)\n    let mut q2: P21 = P21(7i64, 8i64)\n    let mut p3: P21 = P21(11i64, 12i64)\n    let mut q3: P21 = P21(13i64, 14i64)\n    let mut a: [W24; 2] = [W24(&mut p2, &mut q2, 7i64), W24(&mut p3, &mut q3, 8i64)]\n' + extra
head_bp='fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut p2: P21 = P21(5i64, 6i64)\n    let mut q2: P21 = P21(7i64, 8i64)\n    let mut a: [W24; 2] = [W24(&mut p, &mut q, 7i64), W24(&mut p2, &mut q2, 8i64)]\n'
add('B9R12_live_shared_read_allow', 'allow_fix', 'R11 FP closed: let x=&o; a[0].r.bump(o.i); let y=x.i R11 reject -> R12 allow', base('    let o: O21 = O21(1i64)\n    let x: &O21 = &o\n    let y: i64 = a[0].r.bump(o.i)\n    let z: i64 = x.i\n    return y + z\n}\n'))
add('B9R12_live_shared_binary_allow', 'allow_fix', 'R11 FP closed: a[0].r.bump(o.i+1); let y=x.i R11 reject -> R12 allow', base('    let o: O21 = O21(1i64)\n    let x: &O21 = &o\n    let y: i64 = a[0].r.bump(o.i + 1i64)\n    let z: i64 = x.i\n    return y + z\n}\n'))
add('B9R12_live_shared_loop_allow', 'allow_fix', 'R11 FP closed: loop a[0].r.bump(o.i); x after loop R11 reject -> R12 allow', base('    let o: O21 = O21(1i64)\n    let x: &O21 = &o\n    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        s += a[0].r.bump(o.i)\n    }\n    let z: i64 = x.i\n    return s + z\n}\n'))
add('B9R12_live_shared_o2_field_allow', 'allow_fix', 'R11 FP closed: let x=&o2; a[0].r.bump(o2.a); let y=x.a R11 reject -> R12 allow', base('    let o2: P21 = P21(9i64, 10i64)\n    let x: &P21 = &o2\n    let y: i64 = a[0].r.bump(o2.a)\n    let z: i64 = x.a\n    return y + z\n}\n'))
add('B9R12_live_mut_read_kept', 'reject_kept', 'live mut borrow + read kept: let x=&mut o2; a[0].r.bump(o2.a); let y=x.a (Rust E0503)', base('    let mut o2: P21 = P21(9i64, 10i64)\n    let x: &mut P21 = &mut o2\n    let y: i64 = a[0].r.bump(o2.a)\n    let z: i64 = x.a\n    return y + z\n}\n'))
add('B9R12_live_shared_mut_arg_kept', 'reject_kept', 'live shared + &mut arg kept: let x=&o2; a[0].r.add_mut(&mut o2); let y=x.a (Rust E0502)', base('    let mut o2: P21 = P21(9i64, 10i64)\n    let x: &P21 = &o2\n    let y: i64 = a[0].r.add_mut(&mut o2)\n    let z: i64 = x.a\n    return y + z\n}\n'))
add('B9R12_shared_unrelated_read_borrowed_kept', 'reject_kept', 'shared unrelated x + read p.b (p borrowed by a) kept (Rust E0503)', head_bp+'    let o: O21 = O21(1i64)\n    let x: &O21 = &o\n    let y: i64 = a[0].r.bump(p.b)\n    let z: i64 = x.i\n    return y + z\n}\n')
add('B9R12_Vec_live_shared_read_fp_kept', 'reject_kept', 'Vec live shared + read FP kept: let x=&o; v[0].r.bump(o.i); let y=x.i reject (Rust allow; R13+)', 'fn main() i64 {\n    let o: O21 = O21(1i64)\n    let x: &O21 = &o\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let y: i64 = v[0].r.bump(o.i)\n    let z: i64 = x.i\n    return y + z\n}\n')
add('B9R12_owner_alive_kept', 'reject_kept', 'owner alive kept: a[0].r.bump(p.b); let y=o.s.a reject', base('    let o: W24 = W24(&mut p, &mut q, 7i64)\n    let x: i64 = a[0].r.bump(p.b)\n    let y: i64 = o.s.a\n    return x + y\n}\n'))
add('B9R12_X1_borrowed_arg_kept', 'reject_kept', 'X1 kept: a[0].r.bump(p.b) with p borrowed by a', head_bp+'    let x: i64 = a[0].r.bump(p.b)\n    return x\n}\n')
add('B9R12_X5_borrowed_mut_kept', 'reject_kept', 'X5 kept: a[0].r.add_mut(&mut p) with p borrowed by a', head_bp+'    let x: i64 = a[0].r.add_mut(&mut p)\n    return x\n}\n')
add('B9R12_AR3_same_field_kept', 'reject_kept', 'AR3 kept: same-field &mut', base('    let x: i64 = a[0].r.add_mut(&mut *a[0].r)\n    return x\n}\n'))
add('B9R12_D13_borrowed_root_index_kept', 'reject_kept', 'D13 kept: a[p.a] borrowed root index E0503', head_bp+'    let x: i64 = a[p.a].r.bump(a[0].r.b + 1i64)\n    return x\n}\n')
add('B9R12_F_FN2_dead_holder_allow', 'allow', 'R11 F_FN2 allow: dead holder o; a[0].r.bump(p.b)', base('    let o: W24 = W24(&mut p, &mut q, 7i64)\n    let x: i64 = a[0].r.bump(p.b)\n    return x\n}\n'))
add('B9R12_dead_shared_allow', 'allow', 'R11 dead shared allow: let x=&o; a[0].r.bump(o.i) x unused', base('    let o: O21 = O21(1i64)\n    let x: &O21 = &o\n    let y: i64 = a[0].r.bump(o.i)\n    return y\n}\n'))
add('B9R12_G1_allow', 'allow', 'G1 allow: a[0].r.bump(o.i)', base('    let o: O21 = O21(1i64)\n    let x: i64 = a[0].r.bump(o.i)\n    return x\n}\n'))
add('B9R12_G8b_allow', 'allow', 'G8b allow: a[0].r.add_mut(&mut o2)', base('    let mut o2: P21 = P21(9i64, 10i64)\n    let x: i64 = a[0].r.add_mut(&mut o2)\n    return x\n}\n'))
add('B9R12_R9_G2_allow', 'allow', 'R9 G2 allow: a[o.i].r.bump(a[0].r.b+1)', base('    let o: O21 = O21(1i64)\n    let x: i64 = a[o.i].r.bump(a[0].r.b + 1i64)\n    return x\n}\n'))
add('B9R12_R7_X3_allow', 'allow', 'R7 X3 allow: a[0].r.bump(a[0].r.b+1)', base('    let x: i64 = a[0].r.bump(a[0].r.b + 1i64)\n    return x\n}\n'))
add('B9R12_A1_allow', 'allow', 'R4 A1 allow: immutable w; w.r.a=9', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let w: W24 = W24(&mut p, &mut q, 7i64)\n    w.r.a = 9i64\n    return w.r.a\n}\n')
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(BASE + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'B9-R12 probes')
