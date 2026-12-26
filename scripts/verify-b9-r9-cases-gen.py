import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b9-r9-cases'); os.makedirs(D, exist_ok=True)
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
    C.append({'name': name, 'round': 'B9R9', 'kind': kind, 'role': role, 'src': src})
def aprobe(body, pre='    let o: O21 = O21(1i64)\n    let mut o2: P21 = P21(9i64, 10i64)\n'):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut p2: P21 = P21(5i64, 6i64)\n    let mut q2: P21 = P21(7i64, 8i64)\n    let mut a: [W24; 2] = [W24(&mut p, &mut q, 7i64), W24(&mut p2, &mut q2, 8i64)]\n' + pre + body + '}\n'
add('B9R9_G2_unrelated_root_field_index_allow', 'allow_fix', 'G2 allow: a[o.i].r.bump(a[0].r.b+1) R8 reject -> R9 allow', aprobe('    let x: i64 = a[o.i].r.bump(a[0].r.b + 1i64)\n    return x\n'))
add('B9R9_G3_unrelated_root_field_index_mut_allow', 'allow_fix', 'G3 allow: a[o.i].r.add_mut(&mut *a[0].s) R8 reject -> R9 allow', aprobe('    let x: i64 = a[o.i].r.add_mut(&mut *a[0].s)\n    return x\n'))
add('B9R9_G6_unrelated_root_field_index_arg_allow', 'allow_fix', 'G6 allow: a[0].r.bump(a[o.i].r.b+1) R8 reject -> R9 allow', aprobe('    let x: i64 = a[0].r.bump(a[o.i].r.b + 1i64)\n    return x\n'))
add('B9R9_G7_unrelated_root_field_index_scalar_allow', 'allow', 'G7 allow: a[o.i].r.bump(1) (R8 already allow)', aprobe('    let x: i64 = a[o.i].r.bump(1i64)\n    return x\n'))
add('B9R9_G1_unrelated_root_scalar_arg_fp_kept', 'reject_kept', 'G1 FP kept: a[0].r.bump(o.i) reject (Rust allow; R10+)', aprobe('    let x: i64 = a[0].r.bump(o.i)\n    return x\n'))
add('B9R9_G5_unrelated_root_scalar_expr_fp_kept', 'reject_kept', 'G5 FP kept: a[0].r.bump(a[0].r.b+o.i) reject (Rust allow; R10+)', aprobe('    let x: i64 = a[0].r.bump(a[0].r.b + o.i)\n    return x\n'))
add('B9R9_G8b_unrelated_root_mut_arg_fp_kept', 'reject_kept', 'G8b FP kept: a[0].r.add_mut(&mut o2) reject (Rust allow; R10+)', aprobe('    let x: i64 = a[0].r.add_mut(&mut o2)\n    return x\n'))
add('B9R9_G4_vec_unrelated_root_arg_fp_kept', 'reject_kept', 'G4 FP kept: v[0].r.bump(o.i) reject (Rust allow; R10+)', 'fn main() i64 {\n    let o: O21 = O21(1i64)\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = v[0].r.bump(o.i)\n    return x\n}\n')
add('B9R9_G9b_vec_unrelated_root_mut_fp_kept', 'reject_kept', 'G9b FP kept: v[0].r.add_mut(&mut o2) reject (Rust allow; R10+)', 'fn main() i64 {\n    let mut o2: P21 = P21(9i64, 10i64)\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = v[0].r.add_mut(&mut o2)\n    return x\n}\n')
add('B9R9_D13_borrowed_root_index_e0503', 'reject_kept', 'D13 correction: a[p.a] where p borrowed by a[0].r -> reject E0503-aligned (non-FP; R8 label corrected)', aprobe('    let x: i64 = a[p.a].r.bump(a[0].r.b + 1i64)\n    return x\n'))
add('B9R9_X1s_borrowed_root_scalar_index', 'reject_kept', 'X1s: a[p.a].r.bump(1) borrowed root index -> E0503-aligned reject', aprobe('    let x: i64 = a[p.a].r.bump(1i64)\n    return x\n'))
add('B9R9_X2i_borrowed_q_index', 'reject_kept', 'X2i: a[q.a].r.bump(1) borrowed root index -> E0503-aligned reject', aprobe('    let x: i64 = a[q.a].r.bump(1i64)\n    return x\n'))
add('B9R9_X1_man_root_arg_kept', 'reject_kept', 'X1 kept: a[0].r.bump(p.b) reject (Rust E0503)', aprobe('    let x: i64 = a[0].r.bump(p.b)\n    return x\n'))
add('B9R9_X5_man_root_mut_arg_kept', 'reject_kept', 'X5 kept: a[0].r.add_mut(&mut p) reject (Rust E0499)', aprobe('    let x: i64 = a[0].r.add_mut(&mut p)\n    return x\n'))
add('B9R9_AR3_same_field_kept', 'reject_kept', 'AR3 kept: a[0].r.add_mut(&mut *a[0].r) reject (E0499)', aprobe('    let x: i64 = a[0].r.add_mut(&mut *a[0].r)\n    return x\n'))
add('B9R9_Vec_X3_kept', 'reject_kept', 'Vec X3 kept: v[0].r.bump(v[0].r.b+1) reject (E0502)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = v[0].r.bump(v[0].r.b + 1i64)\n    return x\n}\n')
add('B9R9_H1_ir82_kept', 'reject_kept', 'IR-82 H1 kept: s:&W; &mut *s.r reject', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let w: W24 = W24(&mut p, &mut q, 7i64)\n    let s: &W24 = &w\n    let r: &mut P21 = &mut *s.r\n    r.a = 9i64\n    return r.a\n}\n')
add('B9R9_E2_ir81_kept', 'reject_kept', 'IR-81 E2 kept: sr:&mut &W; sr.r.a=9 reject', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w: W24 = W24(&mut p, &mut q, 7i64)\n    let mut s: &W24 = &w\n    let sr: &mut &W24 = &mut s\n    sr.r.a = 9i64\n    return 0\n}\n')
add('B9R9_M4_kept', 'reject_kept', 'IR-80 M4 kept: loop read root reject', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let w: W24 = W24(&mut p, &mut q, 7i64)\n    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        s += w.r.b + p.b + i\n    }\n    return s\n}\n')
add('B9R9_R8_D1_allow', 'allow', 'R8 D1 allow: a[0].r.bump(a[i].r.b+1)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut p2: P21 = P21(5i64, 6i64)\n    let mut q2: P21 = P21(7i64, 8i64)\n    let mut a: [W24; 2] = [W24(&mut p, &mut q, 7i64), W24(&mut p2, &mut q2, 8i64)]\n    let i: i64 = 1i64\n    let x: i64 = a[0].r.bump(a[i].r.b + 1i64)\n    return x\n}\n')
add('B9R9_R7_X3_allow', 'allow', 'R7 X3 allow: a[0].r.bump(a[0].r.b+1)', aprobe('    let x: i64 = a[0].r.bump(a[0].r.b + 1i64)\n    return x\n'))
add('B9R9_A1_allow', 'allow', 'R4 A1 allow: immutable w; w.r.a=9', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let w: W24 = W24(&mut p, &mut q, 7i64)\n    w.r.a = 9i64\n    return w.r.a\n}\n')
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(BASE + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'B9-R9 probes')
