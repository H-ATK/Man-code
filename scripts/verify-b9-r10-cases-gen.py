import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b9-r10-cases'); os.makedirs(D, exist_ok=True)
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
    C.append({'name': name, 'round': 'B9R10', 'kind': kind, 'role': role, 'src': src})
def aprobe(body, pre='    let o: O21 = O21(1i64)\n    let mut o2: P21 = P21(9i64, 10i64)\n'):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut p2: P21 = P21(5i64, 6i64)\n    let mut q2: P21 = P21(7i64, 8i64)\n    let mut a: [W24; 2] = [W24(&mut p, &mut q, 7i64), W24(&mut p2, &mut q2, 8i64)]\n    let mut p3: P21 = P21(11i64, 12i64)\n    let mut q3: P21 = P21(13i64, 14i64)\n    let mut av: [W24; 1] = [W24(&mut p3, &mut q3, 9i64)]\n' + pre + body + '}\n'
def vprobe(body, pre='    let o: O21 = O21(1i64)\n    let mut o2: P21 = P21(9i64, 10i64)\n'):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n' + pre + body + '}\n'
add('B9R10_G1_unrelated_root_scalar_arg_allow', 'allow_fix', 'G1 allow: a[0].r.bump(o.i) R9 reject -> R10 allow', aprobe('    let x: i64 = a[0].r.bump(o.i)\n    return x\n'))
add('B9R10_G4_vec_unrelated_root_arg_allow', 'allow_fix', 'G4 allow: v[0].r.bump(o.i) R9 reject -> R10 allow', vprobe('    let x: i64 = v[0].r.bump(o.i)\n    return x\n'))
add('B9R10_G5_unrelated_root_scalar_expr_allow', 'allow_fix', 'G5 allow: a[0].r.bump(a[0].r.b+o.i) R9 reject -> R10 allow', aprobe('    let x: i64 = a[0].r.bump(a[0].r.b + o.i)\n    return x\n'))
add('B9R10_G8b_unrelated_root_mut_arg_allow', 'allow_fix', 'G8b allow: a[0].r.add_mut(&mut o2) R9 reject -> R10 allow', aprobe('    let x: i64 = a[0].r.add_mut(&mut o2)\n    return x\n'))
add('B9R10_G9b_vec_unrelated_root_mut_allow', 'allow_fix', 'G9b allow: v[0].r.add_mut(&mut o2) R9 reject -> R10 allow', vprobe('    let x: i64 = v[0].r.add_mut(&mut o2)\n    return x\n'))
add('B9R10_G10_unrelated_root_scalar_expr2_allow', 'allow_fix', 'G10 allow: a[0].r.bump(o.i+1) R9 reject -> R10 allow', aprobe('    let x: i64 = a[0].r.bump(o.i + 1i64)\n    return x\n'))
add('B9R10_G11_other_array_read_allow', 'allow_fix', 'G11 allow: a[0].r.bump(av[0].r.b+1) (other array unrelated) R9 reject -> R10 allow', aprobe('    let x: i64 = a[0].r.bump(av[0].r.b + 1i64)\n    return x\n'))
add('B9R10_X1_borrowed_p_arg_kept', 'reject_kept', 'X1 kept: a[0].r.bump(p.b) (p borrowed by a init) reject', aprobe('    let x: i64 = a[0].r.bump(p.b)\n    return x\n'))
add('B9R10_X2_borrowed_q_arg_kept', 'reject_kept', 'X2 kept: a[0].r.bump(q.b) reject', aprobe('    let x: i64 = a[0].r.bump(q.b)\n    return x\n'))
add('B9R10_X5_borrowed_p_mut_kept', 'reject_kept', 'X5 kept: a[0].r.add_mut(&mut p) reject', aprobe('    let x: i64 = a[0].r.add_mut(&mut p)\n    return x\n'))
add('B9R10_X6_borrowed_q_mut_kept', 'reject_kept', 'X6 kept: a[0].r.add_mut(&mut q) reject', aprobe('    let x: i64 = a[0].r.add_mut(&mut q)\n    return x\n'))
add('B9R10_X7_borrowed_p_field_kept', 'reject_kept', 'X7 kept: a[0].r.bump(p.a) reject', aprobe('    let x: i64 = a[0].r.bump(p.a)\n    return x\n'))
add('B9R10_mix_borrowed_plus_unrelated_kept', 'reject_kept', 'p.b + o.i (borrowed root + unrelated) reject', aprobe('    let x: i64 = a[0].r.bump(p.b + o.i)\n    return x\n'))
add('B9R10_Vec_X1_borrowed_arg_kept', 'reject_kept', 'Vec X1 kept: v[0].r.bump(p.b) reject', vprobe('    let x: i64 = v[0].r.bump(p.b)\n    return x\n'))
add('B9R10_Vec_X5_borrowed_mut_kept', 'reject_kept', 'Vec X5 kept: v[0].r.add_mut(&mut p) reject', vprobe('    let x: i64 = v[0].r.add_mut(&mut p)\n    return x\n'))
add('B9R10_AR3_same_field_kept', 'reject_kept', 'AR3 kept: a[0].r.add_mut(&mut *a[0].r) reject (E0499)', aprobe('    let x: i64 = a[0].r.add_mut(&mut *a[0].r)\n    return x\n'))
add('B9R10_D13_borrowed_root_index_kept', 'reject_kept', 'D13 kept: a[p.a].r.bump(a[0].r.b+1) reject E0503-aligned', aprobe('    let x: i64 = a[p.a].r.bump(a[0].r.b + 1i64)\n    return x\n'))
add('B9R10_F_FN2_dead_borrow_fp_kept', 'reject_kept', 'F_FN2 FP kept: o=W(&mut p); a unrelated; a[0].r.bump(p.b) reject (NLL-dead; Rust allow; R11+)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut p2: P21 = P21(5i64, 6i64)\n    let mut q2: P21 = P21(7i64, 8i64)\n    let mut p3: P21 = P21(11i64, 12i64)\n    let mut q3: P21 = P21(13i64, 14i64)\n    let o: W24 = W24(&mut p, &mut q, 7i64)\n    let mut a: [W24; 2] = [W24(&mut p2, &mut q2, 7i64), W24(&mut p3, &mut q3, 8i64)]\n    let x: i64 = a[0].r.bump(p.b)\n    return x\n}\n')
add('B9R10_dead_shared_fp_kept', 'reject_kept', 'dead shared FP kept: let x=&o; a[0].r.bump(o.i) reject (Rust allow; R11+)', 'fn main() i64 {\n    let o: O21 = O21(1i64)\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut p2: P21 = P21(5i64, 6i64)\n    let mut q2: P21 = P21(7i64, 8i64)\n    let mut a: [W24; 2] = [W24(&mut p, &mut q, 7i64), W24(&mut p2, &mut q2, 8i64)]\n    let x: &O21 = &o\n    let y: i64 = a[0].r.bump(o.i)\n    return y\n}\n')
add('B9R10_R9_G2_allow', 'allow', 'R9 G2 allow: a[o.i].r.bump(a[0].r.b+1)', aprobe('    let x: i64 = a[o.i].r.bump(a[0].r.b + 1i64)\n    return x\n'))
add('B9R10_R7_X3_allow', 'allow', 'R7 X3 allow: a[0].r.bump(a[0].r.b+1)', aprobe('    let x: i64 = a[0].r.bump(a[0].r.b + 1i64)\n    return x\n'))
add('B9R10_A1_allow', 'allow', 'R4 A1 allow: immutable w; w.r.a=9', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let w: W24 = W24(&mut p, &mut q, 7i64)\n    w.r.a = 9i64\n    return w.r.a\n}\n')
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(BASE + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'B9-R10 probes')
