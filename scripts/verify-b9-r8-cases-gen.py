import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b9-r8-cases'); os.makedirs(D, exist_ok=True)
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
'''
C = []
def add(name, kind, role, src):
    C.append({'name': name, 'round': 'B9R8', 'kind': kind, 'role': role, 'src': src})
def aprobe(body, pre=''):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut p2: P21 = P21(5i64, 6i64)\n    let mut q2: P21 = P21(7i64, 8i64)\n    let mut a: [W24; 2] = [W24(&mut p, &mut q, 7i64), W24(&mut p2, &mut q2, 8i64)]\n' + pre + body + '}\n'
add('B9R8_RB4_dynamic_read_allow', 'allow_fix', 'RB4 allow: fn param a[i].r.b R7 reject -> R8 allow', 'fn rb4(a: &[W24; 2], i: i64) i64 {\n    return a[i].r.b\n}\nfn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut p2: P21 = P21(5i64, 6i64)\n    let mut q2: P21 = P21(7i64, 8i64)\n    let a: [W24; 2] = [W24(&mut p, &mut q, 7i64), W24(&mut p2, &mut q2, 8i64)]\n    return rb4(&a, 1i64)\n}\n')
add('B9R8_D1_dyn_arg_idx1_allow', 'allow_fix', 'D1 allow: a[0].r.bump(a[i].r.b+1), i=1 R7 reject -> R8 allow', aprobe('    let i: i64 = 1i64\n    let x: i64 = a[0].r.bump(a[i].r.b + 1i64)\n    return x\n'))
add('B9R8_D2_dyn_arg_idx0_allow', 'allow_fix', 'D2 allow: a[0].r.bump(a[i].r.b+1), i=0 R7 reject -> R8 allow', aprobe('    let i: i64 = 0i64\n    let x: i64 = a[0].r.bump(a[i].r.b + 1i64)\n    return x\n'))
add('B9R8_D3_dyn_arg_other_field_mut_allow', 'allow_fix', 'D3 allow: a[0].r.add_mut(&mut *a[i].s), i=1 R7 reject -> R8 allow', aprobe('    let i: i64 = 1i64\n    let x: i64 = a[0].r.add_mut(&mut *a[i].s)\n    return x\n'))
add('B9R8_D6_dyn_receiver_dyn_arg_allow', 'allow_fix', 'D6 allow: a[i].r.bump(a[i].r.b+1) R7 reject -> R8 allow', aprobe('    let i: i64 = 0i64\n    let x: i64 = a[i].r.bump(a[i].r.b + 1i64)\n    return x\n'))
add('B9R8_D8_dyn_i_j_allow', 'allow_fix', 'D8 allow: a[i].r.bump(a[j].r.b+1) R7 reject -> R8 allow', aprobe('    let i: i64 = 0i64\n    let j: i64 = 1i64\n    let x: i64 = a[i].r.bump(a[j].r.b + 1i64)\n    return x\n'))
add('B9R8_D12_dyn_i_plus1_allow', 'allow_fix', 'D12 allow: a[i].r.add_mut(&mut *a[i+1].s) R7 reject -> R8 allow', aprobe('    let i: i64 = 0i64\n    let x: i64 = a[i].r.add_mut(&mut *a[i + 1i64].s)\n    return x\n'))
add('B9R8_D5_same_field_dyn_kept', 'reject_kept', 'D5 kept: a[0].r.add_mut(&mut *a[i].r) reject (Rust E0499)', aprobe('    let i: i64 = 1i64\n    let x: i64 = a[0].r.add_mut(&mut *a[i].r)\n    return x\n'))
add('B9R8_D10_same_field_dyn_ij_kept', 'reject_kept', 'D10 kept: a[i].r.add_mut(&mut *a[j].r) reject (Rust E0499)', aprobe('    let i: i64 = 0i64\n    let j: i64 = 1i64\n    let x: i64 = a[i].r.add_mut(&mut *a[j].r)\n    return x\n'))
add('B9R8_D11_root_p_kept', 'reject_kept', 'D11 kept: a[i].r.bump(p.b) reject (Rust E0503)', aprobe('    let i: i64 = 0i64\n    let x: i64 = a[i].r.bump(p.b)\n    return x\n'))
add('B9R8_D13_field_index_fp_kept', 'reject_kept', 'D13 FP kept: a[p.a] field-read index reject (R8 conservative; Rust type mismatch; R9+)', aprobe('    let x: i64 = a[p.a].r.b\n    return x\n'))
add('B9R8_R7_X3_allow', 'allow', 'R7 X3 allow: a[0].r.bump(a[0].r.b+1)', aprobe('    let x: i64 = a[0].r.bump(a[0].r.b + 1i64)\n    return x\n'))
add('B9R8_R7_AR3_kept', 'reject_kept', 'R7 AR3 kept: a[0].r.add_mut(&mut *a[0].r) reject (E0499)', aprobe('    let x: i64 = a[0].r.add_mut(&mut *a[0].r)\n    return x\n'))
add('B9R8_R7_X1_kept', 'reject_kept', 'R7 X1 kept: a[0].r.bump(p.b) reject (E0503)', aprobe('    let x: i64 = a[0].r.bump(p.b)\n    return x\n'))
add('B9R8_Vec_X3_nonfp_kept', 'reject_kept', 'Vec X3 kept (Rust E0502)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = v[0].r.bump(v[0].r.b + 1i64)\n    return x\n}\n')
add('B9R8_Vec_X4_nonfp_kept', 'reject_kept', 'Vec X4 kept (Rust E0499)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = v[0].r.add_mut(&mut *v[0].s)\n    return x\n}\n')
add('B9R8_H1_ir82_kept', 'reject_kept', 'IR-82 H1 kept: s:&W; &mut *s.r reject', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let w: W24 = W24(&mut p, &mut q, 7i64)\n    let s: &W24 = &w\n    let r: &mut P21 = &mut *s.r\n    r.a = 9i64\n    return r.a\n}\n')
add('B9R8_E2_ir81_kept', 'reject_kept', 'IR-81 E2 kept: sr:&mut &W; sr.r.a=9 reject', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w: W24 = W24(&mut p, &mut q, 7i64)\n    let mut s: &W24 = &w\n    let sr: &mut &W24 = &mut s\n    sr.r.a = 9i64\n    return 0\n}\n')
add('B9R8_M4_kept', 'reject_kept', 'IR-80 M4 kept: loop read root reject', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let w: W24 = W24(&mut p, &mut q, 7i64)\n    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        s += w.r.b + p.b + i\n    }\n    return s\n}\n')
add('B9R8_A1_allow', 'allow', 'R4 A1 allow: immutable w; w.r.a=9', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let w: W24 = W24(&mut p, &mut q, 7i64)\n    w.r.a = 9i64\n    return w.r.a\n}\n')
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(BASE + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'B9-R8 probes')
