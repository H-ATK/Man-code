import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b9-r6-cases'); os.makedirs(D, exist_ok=True)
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
    C.append({'name': name, 'round': 'B9R6', 'kind': kind, 'role': role, 'src': src})
def wsrc(body, pre='    let w: W24 = W24(&mut p, &mut q, 7i64)\n'):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n' + pre + body + '}\n'
add('B9R6_H1_shared_r_mut_deref_kept', 'reject_fix', 'H1: s:&W; &mut *s.r R5 allow -> R6 reject (IR-82; Rust E0596)', wsrc('    let s: &W24 = &w\n    let r: &mut P21 = &mut *s.r\n    r.a = 9i64\n    return r.a\n'))
add('B9R6_H2_fn_shared_param_mut_deref', 'reject_fix', 'H2: fn f(s:&W){&mut *s.r} R5 allow -> R6 reject (E0596)', 'fn f2(s: &W24) i64 {\n    let r: &mut P21 = &mut *s.r\n    r.a = 9i64\n    return r.a\n}\nfn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let w: W24 = W24(&mut p, &mut q, 7i64)\n    return f2(&w)\n}\n')
add('B9R6_H3_mut_shared_rr_mut_deref', 'reject_fix', 'H3: rr:&mut &W; &mut *rr.r R5 allow -> R6 reject (E0596)', wsrc('    let mut s: &W24 = &w\n    let rr: &mut &W24 = &mut s\n    let r: &mut P21 = &mut *rr.r\n    r.a = 9i64\n    return r.a\n'))
add('B9R6_H5_fn_vec_param_mut_deref', 'reject_fix', 'H5: fn f(v:Vec<W>){&mut *v[0].r} R5 allow -> R6 reject (E0596)', 'fn f5(v: Vec<W24>) i64 {\n    let r: &mut P21 = &mut *v[0].r\n    r.a = 9i64\n    return r.a\n}\nfn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    return f5(v)\n}\n')
add('B9R6_H11_shared_star_assign_kept', 'reject_fix', 'H11: *s.r = Pair(7,8) via shared R5 allow -> R6 reject (Rust E0594)', wsrc('    let s: &W24 = &w\n    *s.r = P21(7i64, 8i64)\n    return 0\n'))
add('B9R6_I2_mut_s_r_borrow_kept', 'reject_fix', 'I2: &mut s.r via shared R5 allow -> R6 reject (E0596)', wsrc('    let s: &W24 = &w\n    let r: &mut &mut P21 = &mut s.r\n    return 0\n'))
add('B9R6_I6_double_deref_mut_kept', 'reject_fix', 'I6: &mut *(*s).r via shared R5 allow -> R6 reject (E0596)', wsrc('    let s: &W24 = &w\n    let r: &mut P21 = &mut *(*s).r\n    r.a = 9i64\n    return r.a\n'))
add('B9R6_H6_mut_v_mut_deref_allow', 'allow', 'H6 allow: mut v; &mut *v[0].r', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let r: &mut P21 = &mut *v[0].r\n    r.a = 9i64\n    return r.a\n}\n')
add('B9R6_H7_mut_w_mut_deref_allow', 'allow', 'H7 allow: m:&mut W; &mut *m.r', wsrc('    let m: &mut W24 = &mut w\n    let r: &mut P21 = &mut *m.r\n    r.a = 9i64\n    return r.a\n'))
add('B9R6_H8_owned_w_mut_deref_allow', 'allow', 'H8 allow: owned w; &mut *w.r', wsrc('    let r: &mut P21 = &mut *w.r\n    r.a = 9i64\n    return r.a\n'))
add('B9R6_H9_array_mut_deref_allow', 'allow', 'H9 allow: a[0].r; &mut *a[0].r', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n    let r: &mut P21 = &mut *a[0].r\n    r.a = 9i64\n    return r.a\n}\n')
add('B9R6_H10_tuple_mut_deref_allow', 'allow', 'H10 allow: t.0.r; &mut *t.0.r', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let t = (W24(&mut p, &mut q, 7i64), 5i64)\n    let r: &mut P21 = &mut *t.0.r\n    r.a = 9i64\n    return r.a\n}\n')
add('B9R6_I1_write_ref_slot_allow', 'allow', 'I1 allow: sr:&mut &Pair; *sr = &q (write ref slot)', 'fn main() i64 {\n    let p: P21 = P21(1i64, 2i64)\n    let q: P21 = P21(3i64, 4i64)\n    let mut s: &P21 = &p\n    let sr: &mut &P21 = &mut s\n    *sr = &q\n    return 0\n}\n')
add('B9R6_I3_mut_w_r_borrow_allow', 'allow', 'I3 allow: mut w; &mut w.r', wsrc('    let r: &mut &mut P21 = &mut w.r\n    return 0\n', '    let mut w: W24 = W24(&mut p, &mut q, 7i64)\n'))
add('B9R6_B1_shared_field_assign_kept', 'reject_kept', 'B1 kept: s:&W; s.r.a = 9 reject', wsrc('    let s: &W24 = &w\n    s.r.a = 9i64\n    return 0\n'))
add('B9R6_D1_ir81_kept', 'reject_kept', 'IR-81 D1 kept: s:&W; s.r.bump(1) reject', wsrc('    let s: &W24 = &w\n    let x: i64 = s.r.bump(1i64)\n    return x\n'))
add('B9R6_E2_ir81_kept', 'reject_kept', 'IR-81 E2 kept: sr:&mut &W; sr.r.a=9 reject', wsrc('    let mut s: &W24 = &w\n    let sr: &mut &W24 = &mut s\n    sr.r.a = 9i64\n    return 0\n'))
add('B9R6_D2_regression_allow', 'allow', 'R5 D2 regression: m:&mut W; m.r.bump(1) allow', wsrc('    let m: &mut W24 = &mut w\n    let x: i64 = m.r.bump(1i64)\n    return x\n'))
add('B9R6_A1_regression_allow', 'allow', 'R4 A1 regression: immutable w; w.r.a = 9 allow', wsrc('    w.r.a = 9i64\n    return w.r.a\n'))
add('B9R6_S7_regression_allow', 'allow', 'R3/R4 S7 nested reborrow allow', wsrc('    let r = &mut *w.r\n    let r2 = &mut *r\n    let x: i64 = r2.b + p.b\n    return x\n'))
add('B9R6_M4_regression_kept', 'reject_kept', 'R3 M4 loop read root reject (IR-80)', wsrc('    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        s += w.r.b + p.b + i\n    }\n    return s\n'))
add('B9R6_Arr_X3_fp_kept', 'reject_kept', 'array X3 FP kept (Rust allow; R7+)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n    let x: i64 = a[0].r.bump(a[0].r.b + 1i64)\n    return x\n}\n')
add('B9R6_Arr_X4_fp_kept', 'reject_kept', 'array X4 FP kept (Rust allow; R7+)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n    let x: i64 = a[0].r.add_mut(&mut *a[0].s)\n    return x\n}\n')
add('B9R6_Vec_X3_nonfp_kept', 'reject_kept', 'Vec X3 non-FP kept (Rust E0502)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = v[0].r.bump(v[0].r.b + 1i64)\n    return x\n}\n')
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(BASE + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'B9-R6 probes')
