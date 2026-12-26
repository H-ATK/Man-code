import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b9-r7-cases'); os.makedirs(D, exist_ok=True)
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
    C.append({'name': name, 'round': 'B9R7', 'kind': kind, 'role': role, 'src': src})
def aprobe(body, two=False, pre=''):
    p2 = '    let mut p2: P21 = P21(5i64, 6i64)\n    let mut q2: P21 = P21(7i64, 8i64)\n' if two else ''
    arr = '    let mut a: [W24; 2] = [W24(&mut p, &mut q, 7i64), W24(&mut p2, &mut q2, 8i64)]\n' if two else '    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n'
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n' + p2 + arr + pre + body + '}\n'
add('B9R7_X3_array_self_arg_allow', 'allow_fix', 'X3 allow: a[0].r.bump(a[0].r.b+1) R6 reject -> R7 allow', aprobe('    let x: i64 = a[0].r.bump(a[0].r.b + 1i64)\n    return x\n'))
add('B9R7_X4_array_other_field_mut_allow', 'allow_fix', 'X4 allow: a[0].r.add_mut(&mut *a[0].s) R6 reject -> R7 allow', aprobe('    let x: i64 = a[0].r.add_mut(&mut *a[0].s)\n    return x\n'))
add('B9R7_AR4_same_elem_s_field_allow', 'allow_fix', 'AR4 allow: a[0].r.bump(a[0].s.b+1) R6 reject -> R7 allow', aprobe('    let x: i64 = a[0].r.bump(a[0].s.b + 1i64)\n    return x\n'))
add('B9R7_AR5_same_elem_two_fields_allow', 'allow_fix', 'AR5 allow: a[0].r.bump(a[0].r.b + a[0].s.b)', aprobe('    let x: i64 = a[0].r.bump(a[0].r.b + a[0].s.b)\n    return x\n'))
add('B9R7_AR9_diff_elem_read_allow', 'allow_fix', 'AR9 allow: a[0].r.bump(a[1].r.b+1) R6 reject -> R7 allow', aprobe('    let x: i64 = a[0].r.bump(a[1].r.b + 1i64)\n    return x\n', two=True))
add('B9R7_AR10_diff_elem_mut_allow', 'allow_fix', 'AR10 allow: a[0].r.add_mut(&mut *a[1].s) R6 reject -> R7 allow', aprobe('    let x: i64 = a[0].r.add_mut(&mut *a[1].s)\n    return x\n', two=True))
add('B9R7_AR16_reverse_diff_elem_allow', 'allow_fix', 'AR16 allow: a[1].r.bump(a[0].r.b+1) R6 reject -> R7 allow', aprobe('    let x: i64 = a[1].r.bump(a[0].r.b + 1i64)\n    return x\n', two=True))
add('B9R7_AR3_same_field_mut_kept', 'reject_kept', 'AR3 kept: a[0].r.add_mut(&mut *a[0].r) reject (Rust E0499)', aprobe('    let x: i64 = a[0].r.add_mut(&mut *a[0].r)\n    return x\n'))
add('B9R7_AR15_same_field_diff_elem_kept', 'reject_kept', 'AR15 kept: a[0].r.add_mut(&mut *a[1].r) reject (Rust E0499)', aprobe('    let x: i64 = a[0].r.add_mut(&mut *a[1].r)\n    return x\n', two=True))
add('B9R7_X1_array_root_arg_kept', 'reject_kept', 'X1 kept: a[0].r.bump(p.b) reject (Rust E0503)', aprobe('    let x: i64 = a[0].r.bump(p.b)\n    return x\n'))
add('B9R7_X5_array_add_mut_p_kept', 'reject_kept', 'X5 kept: a[0].r.add_mut(&mut p) reject (Rust E0499)', aprobe('    let x: i64 = a[0].r.add_mut(&mut p)\n    return x\n'))
add('B9R7_RB4_dynamic_index_fp_kept', 'reject_kept', 'RB4 FP kept: dynamic index a[i].r.b reject (Rust allow; R8+)', aprobe('    let i: i64 = 0i64\n    let x: i64 = a[i].r.b\n    return x\n'))
add('B9R7_Vec_X3_nonfp_kept', 'reject_kept', 'Vec X3 kept: v[0].r.bump(v[0].r.b+1) reject (Rust E0502)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = v[0].r.bump(v[0].r.b + 1i64)\n    return x\n}\n')
add('B9R7_Vec_X4_nonfp_kept', 'reject_kept', 'Vec X4 kept: v[0].r.add_mut(&mut *v[0].s) reject (Rust E0499)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = v[0].r.add_mut(&mut *v[0].s)\n    return x\n}\n')
add('B9R7_H1_ir82_kept', 'reject_kept', 'IR-82 H1 kept: s:&W; &mut *s.r reject', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let w: W24 = W24(&mut p, &mut q, 7i64)\n    let s: &W24 = &w\n    let r: &mut P21 = &mut *s.r\n    r.a = 9i64\n    return r.a\n}\n')
add('B9R7_E2_ir81_kept', 'reject_kept', 'IR-81 E2 kept: sr:&mut &W; sr.r.a=9 reject', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w: W24 = W24(&mut p, &mut q, 7i64)\n    let mut s: &W24 = &w\n    let sr: &mut &W24 = &mut s\n    sr.r.a = 9i64\n    return 0\n}\n')
add('B9R7_H6_mut_v_deref_allow', 'allow', 'R6 H6 allow: mut v; &mut *v[0].r', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let r: &mut P21 = &mut *v[0].r\n    r.a = 9i64\n    return r.a\n}\n')
add('B9R7_D2_regression_allow', 'allow', 'R5 D2 regression: m:&mut W; m.r.bump(1)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w: W24 = W24(&mut p, &mut q, 7i64)\n    let m: &mut W24 = &mut w\n    let x: i64 = m.r.bump(1i64)\n    return x\n}\n')
add('B9R7_A1_regression_allow', 'allow', 'R4 A1 regression: immutable w; w.r.a=9', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let w: W24 = W24(&mut p, &mut q, 7i64)\n    w.r.a = 9i64\n    return w.r.a\n}\n')
add('B9R7_M4_regression_kept', 'reject_kept', 'R3 M4 kept: loop read root reject (IR-80)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let w: W24 = W24(&mut p, &mut q, 7i64)\n    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        s += w.r.b + p.b + i\n    }\n    return s\n}\n')
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(BASE + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'B9-R7 probes')
