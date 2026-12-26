import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b9-r4-cases'); os.makedirs(D, exist_ok=True)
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
struct OW { w: W24 }
fn f23(a: i64, b: i64) i64 {
    return a + b
}
'''
C = []
def add(name, kind, role, src):
    C.append({'name': name, 'round': 'B9R4', 'kind': kind, 'role': role, 'src': src})
def wsrc(body, wdecl='    let w: W24 = W24(&mut p, &mut q, 7i64)\n'):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n' + wdecl + body + '}\n'
add('B9R4_A1_immut_w_r_a_assign', 'allow_fix', 'A1 allow: immutable w; w.r.a = 9 R3 reject -> R4 allow', wsrc('    w.r.a = 9i64\n    return w.r.a\n'))
add('B9R4_A2_immut_w_r_a_loop', 'allow_fix', 'A2 allow: immutable w; loop w.r.a = 9', wsrc('    for i in 0i64..3i64 {\n        w.r.a = 9i64\n    }\n    return w.r.a\n'))
add('B9R4_A3_immut_w_r_a_plus_eq', 'allow_fix', 'A3 allow: immutable w; w.r.a += 1', wsrc('    w.r.a += 1i64\n    return w.r.a\n'))
add('B9R4_A4_immut_w_r_a_plus_eq_loop', 'allow_fix', 'A4 allow: immutable w; loop w.r.a += 1', wsrc('    for i in 0i64..3i64 {\n        w.r.a += 1i64\n    }\n    return w.r.a\n'))
add('B9R4_A5_mut_w_r_a_assign', 'allow', 'A5 allow: mut w; w.r.a = 9', wsrc('    w.r.a = 9i64\n    return w.r.a\n', '    let mut w: W24 = W24(&mut p, &mut q, 7i64)\n'))
add('B9R4_B3_deref_w_r_a_assign', 'allow_fix', 'B3 allow: (*w.r).a = 9', wsrc('    (*w.r).a = 9i64\n    return w.r.a\n'))
add('B9R4_B5_immut_arr_elem_assign', 'allow_fix', 'B5 allow: immutable a; a[0].r.a = 9', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n    a[0].r.a = 9i64\n    return a[0].r.a\n}\n')
add('B9R4_B6_mut_vec_elem_assign', 'allow_fix', 'B6 allow: mut v; v[0].r.a = 9', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    v[0].r.a = 9i64\n    return v[0].r.a\n}\n')
add('B9R4_B8_immut_o_w_r_a_assign', 'allow_fix', 'B8 allow: immutable o; o.w.r.a = 9', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let o: OW = OW(W24(&mut p, &mut q, 7i64))\n    o.w.r.a = 9i64\n    return o.w.r.a\n}\n')
add('B9R4_B10_immut_w_r_bump', 'allow', 'B10 allow: immutable w; w.r.bump(1) (R21 method receiver)', wsrc('    let x: i64 = w.r.bump(1i64)\n    return x\n'))
add('B9R4_B1_shared_ref_assign_kept', 'reject_kept', 'B1 kept: s:&W24; s.r.a = 9 reject (Rust E0594)', wsrc('    let s: &W24 = &w\n    s.r.a = 9i64\n    return 0\n'))
add('B9R4_B2_immut_w_r_rebind_kept', 'reject_kept', 'B2 kept: immutable w; w.r = &mut q reject (Rust E0594)', wsrc('    w.r = &mut q\n    return 0\n'))
add('B9R4_C2_immut_arr_r_rebind_kept', 'reject_kept', 'C2 kept: immutable a; a[0].r = &mut q reject (Rust E0594)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n    a[0].r = &mut q\n    return 0\n}\n')
add('B9R4_E1_immut_local_assign_kept', 'reject_kept', 'E1 kept: x=1; x=2 reject', 'fn main() i64 {\n    let x: i64 = 1i64\n    x = 2i64\n    return x\n}\n')
add('B9R4_Arr_X3_fp_kept', 'reject_kept', 'array X3 FP kept (Rust allow; R5+)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n    let x: i64 = a[0].r.bump(a[0].r.b + 1i64)\n    return x\n}\n')
add('B9R4_Arr_X4_fp_kept', 'reject_kept', 'array X4 FP kept (Rust allow; R5+)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n    let x: i64 = a[0].r.add_mut(&mut *a[0].s)\n    return x\n}\n')
add('B9R4_Vec_X3_nonfp_kept', 'reject_kept', 'Vec X3 non-FP kept (Rust E0502)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = v[0].r.bump(v[0].r.b + 1i64)\n    return x\n}\n')
add('B9R4_S7_regression', 'allow', 'S7 regression: nested reborrow r2.b+p.b allow (B9-R2)', wsrc('    let r = &mut *w.r\n    let r2 = &mut *r\n    let x: i64 = r2.b + p.b\n    return x\n'))
add('B9R4_M4_regression', 'reject_kept', 'M4 regression: loop read root reject (IR-80; B9-R3)', wsrc('    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        s += w.r.b + p.b + i\n    }\n    return s\n'))
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(BASE + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'B9-R4 probes')
