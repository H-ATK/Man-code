import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b9-r5-cases'); os.makedirs(D, exist_ok=True)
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
    C.append({'name': name, 'round': 'B9R5', 'kind': kind, 'role': role, 'src': src})
def wsrc(body, pre='    let mut w: W24 = W24(&mut p, &mut q, 7i64)\n'):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n' + pre + body + '}\n'
add('B9R5_D1_shared_s_r_bump_kept', 'reject_fix', 'D1: s:&W; s.r.bump(1) R4 allow -> R5 reject (IR-81; Rust E0596)', wsrc('    let s: &W24 = &w\n    let x: i64 = s.r.bump(1i64)\n    return x\n'))
add('B9R5_E1_mut_shared_rr_bump_kept', 'reject_fix', 'E1: rr:&mut &W; rr.r.bump(1) R4 allow -> R5 reject (Rust E0596)', wsrc('    let mut s: &W24 = &w\n    let rr: &mut &W24 = &mut s\n    let x: i64 = rr.r.bump(1i64)\n    return x\n'))
add('B9R5_E3b_shared_vec_elem_bump_kept', 'reject_fix', 'E3b: vr:&Vec<W>; vr[0].r.bump(1) R4 allow -> R5 reject (Rust E0596)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let vr: &Vec<W24> = &v\n    let x: i64 = vr[0].r.bump(1i64)\n    return x\n}\n')
add('B9R5_F6_fn_shared_param_bump', 'reject_fix', 'F6: fn f(s:&W){s.r.bump(1)} R4 allow -> R5 reject (Rust E0596)', 'fn f6(s: &W24) i64 {\n    return s.r.bump(1i64)\n}\nfn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let w: W24 = W24(&mut p, &mut q, 7i64)\n    return f6(&w)\n}\n')
add('B9R5_F1_fn_vec_param_bump', 'reject_fix', 'F1: fn f(v:Vec<W>){v[0].r.bump(1)} R4 allow -> R5 reject (Rust E0596)', 'fn f1(v: Vec<W24>) i64 {\n    return v[0].r.bump(1i64)\n}\nfn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    return f1(v)\n}\n')
add('B9R5_E2_mut_shared_sr_insert_kept', 'reject_fix', 'E2: sr:&mut &W; sr.r.a = 9 R4 allow -> R5 reject (Rust E0594)', wsrc('    let mut s: &W24 = &w\n    let sr: &mut &W24 = &mut s\n    sr.r.a = 9i64\n    return 0\n'))
add('B9R5_E3_mut_shared_sr_plus_kept', 'reject_fix', 'E3: sr:&mut &W; sr.r.a += 1 R4 allow -> R5 reject (Rust E0594)', wsrc('    let mut s: &W24 = &w\n    let sr: &mut &W24 = &mut s\n    sr.r.a += 1i64\n    return 0\n'))
add('B9R5_D2_mut_w_r_bump_allow', 'allow', 'D2 allow: m:&mut W; m.r.bump(1)', wsrc('    let m: &mut W24 = &mut w\n    let x: i64 = m.r.bump(1i64)\n    return x\n'))
add('B9R5_D3_tuple_field_assign_allow', 'allow', 'D3 allow: t.0.r.a = 9', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut t = (W24(&mut p, &mut q, 7i64), 5i64)\n    t.0.r.a = 9i64\n    return t.0.r.a\n}\n')
add('B9R5_D4_array_field_plus_allow', 'allow', 'D4 allow: a[0].r.a += 1', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n    a[0].r.a += 1i64\n    return a[0].r.a\n}\n')
add('B9R5_E4_mut_vec_ref_bump_allow', 'allow', 'E4 allow: mr:&mut Vec<W>; mr[0].r.bump(1)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let mr: &mut Vec<W24> = &mut v\n    let x: i64 = mr[0].r.bump(1i64)\n    return x\n}\n')
add('B9R5_E5_mut_v_bump_allow', 'allow', 'E5 allow: mut v; v[0].r.bump(1)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = v[0].r.bump(1i64)\n    return x\n}\n')
add('B9R5_E6_array_bump_allow', 'allow', 'E6 allow: a[0].r.bump(1)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n    let x: i64 = a[0].r.bump(1i64)\n    return x\n}\n')
add('B9R5_E7_tuple_bump_allow', 'allow', 'E7 allow: t.0.r.bump(1)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut t = (W24(&mut p, &mut q, 7i64), 5i64)\n    let x: i64 = t.0.r.bump(1i64)\n    return x\n}\n')
add('B9R5_E8_mut_ref_bump_allow', 'allow', 'E8 allow: r:&mut Pair; r.bump(1)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let r: &mut P21 = &mut p\n    let x: i64 = r.bump(1i64)\n    return x\n}\n')
add('B9R5_B1_shared_field_assign_kept', 'reject_kept', 'B1 kept: s:&W; s.r.a = 9 reject', wsrc('    let s: &W24 = &w\n    s.r.a = 9i64\n    return 0\n'))
add('B9R5_E11_copy_mut_ref_kept', 'reject_kept', 'E11 kept: let r:&mut Pair = s.r (copy &mut out of shared) reject', wsrc('    let s: &W24 = &w\n    let r: &mut P21 = s.r\n    return 0\n'))
add('B9R5_A1_regression_immut_w_assign', 'allow', 'R4 regression: immutable w; w.r.a = 9 allow (R21 S4)', wsrc('    w.r.a = 9i64\n    return w.r.a\n'))
add('B9R5_S7_regression', 'allow', 'R3/R4 regression: S7 nested reborrow allow', wsrc('    let r = &mut *w.r\n    let r2 = &mut *r\n    let x: i64 = r2.b + p.b\n    return x\n'))
add('B9R5_M4_regression', 'reject_kept', 'R3 regression: M4 loop read root reject (IR-80)', wsrc('    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        s += w.r.b + p.b + i\n    }\n    return s\n'))
add('B9R5_Arr_X3_fp_kept', 'reject_kept', 'array X3 FP kept (Rust allow; R6+)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n    let x: i64 = a[0].r.bump(a[0].r.b + 1i64)\n    return x\n}\n')
add('B9R5_Arr_X4_fp_kept', 'reject_kept', 'array X4 FP kept (Rust allow; R6+)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n    let x: i64 = a[0].r.add_mut(&mut *a[0].s)\n    return x\n}\n')
add('B9R5_Vec_X3_nonfp_kept', 'reject_kept', 'Vec X3 non-FP kept (Rust E0502)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = v[0].r.bump(v[0].r.b + 1i64)\n    return x\n}\n')
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(BASE + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'B9-R5 probes')
