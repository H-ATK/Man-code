import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b9-r3-cases'); os.makedirs(D, exist_ok=True)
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
fn f23(a: i64, b: i64) i64 {
    return a + b
}
'''
C = []
def add(name, kind, role, src):
    C.append({'name': name, 'round': 'B9R3', 'kind': kind, 'role': role, 'src': src})
def wsrc(body, pre='    let mut w = W24(&mut p, &mut q, 7i64)\n'):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n' + pre + body + '}\n'
add('B9R3_M4_for_binary_root', 'reject_fix', 'M4: for ... { s += w.r.b+p.b+i } R2 allow -> R3 reject (IR-80; Rust E0503)', wsrc('    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        s = s + w.r.b + p.b + i\n    }\n    return s\n'))
add('B9R3_N4_for_let_binary_root', 'reject_fix', 'N4: for ... { let x=w.r.b+p.b; s+=x } R2 allow -> R3 reject', wsrc('    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        let x: i64 = w.r.b + p.b\n        s = s + x + i\n    }\n    return s\n'))
add('B9R3_N8_for_nested_if', 'reject_fix', 'N8: for ... { if w.r.b>0 { s+=w.r.b+p.b+i } } R2 allow -> R3 reject', wsrc('    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        if w.r.b > 0i64 {\n            s = s + w.r.b + p.b + i\n        }\n    }\n    return s\n'))
add('B9R3_P1_for_call_arg', 'reject_fix', 'P1: for ... { s+=f(w.r.b,p.b)+i } R2 allow -> R3 reject', wsrc('    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        s = s + f23(w.r.b, p.b) + i\n    }\n    return s\n'))
add('B9R3_P2_for_tuple', 'reject_fix', 'P2: for ... { let t=(w.r.b,p.b); s+=t.0+i } R2 allow -> R3 reject', wsrc('    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        let t = (w.r.b, p.b)\n        s = s + t.0 + i\n    }\n    return s\n'))
add('B9R3_P3_reborrow_local_for', 'reject_fix', 'P3: r=&mut *w.r; for ... { s+=r.b+p.b+i } R2 allow -> R3 reject', wsrc('    let mut s: i64 = 0i64\n    let r = &mut *w.r\n    for i in 0i64..3i64 {\n        s = s + r.b + p.b + i\n    }\n    return s\n'))
add('B9R3_P4_for_other_root_q', 'reject_fix', 'P4: for ... { s+=w.r.b+q.b+i } R2 allow -> R3 reject', wsrc('    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        s = s + w.r.b + q.b + i\n    }\n    return s\n'))
add('B9R3_M3_for_range_w_r_b_allow', 'allow', 'M3 allow: for i in 0..w.r.b { s+=p.b+i }', wsrc('    let mut s: i64 = 0i64\n    for i in 0i64..w.r.b {\n        s = s + p.b + i\n    }\n    return s\n'))
add('B9R3_N2_while_body_read_break_allow', 'allow', 'N2 allow: while w.r.b>0 { let x=p.b; s+=x; break }', wsrc('    let mut s: i64 = 0i64\n    while w.r.b > 0i64 {\n        let x: i64 = p.b\n        s = s + x\n        break\n    }\n    return s\n'))
add('B9R3_N7_while_read_break_allow', 'allow', 'N7 allow: while w.r.b>0 { s+=w.r.b+p.b; break }', wsrc('    let mut s: i64 = 0i64\n    while w.r.b > 0i64 {\n        s = s + w.r.b + p.b\n        break\n    }\n    return s\n'))
add('B9R3_P5_for_range_preheader_allow', 'allow', 'P5 allow: for i in 0..(w.r.b+p.b) { s+=i }', wsrc('    let mut s: i64 = 0i64\n    for i in 0i64..(w.r.b + p.b) {\n        s = s + i\n    }\n    return s\n'))
add('B9R3_N3_let_then_root_kept', 'reject_kept', 'N3 kept: for ... { let x=w.r.b; s+=x+p.b+i } reject (Rust E0503)', wsrc('    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        let x: i64 = w.r.b\n        s = s + x + p.b + i\n    }\n    return s\n'))
add('B9R3_N5_root_first_kept', 'reject_kept', 'N5 kept: for ... { s+=p.b+w.r.b+i } reject', wsrc('    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        s = s + p.b + w.r.b + i\n    }\n    return s\n'))
add('B9R3_N6_then_w_r_a_kept', 'reject_kept', 'N6 kept: for ... { let x=w.r.b+p.b; let y=w.r.a; ... } reject', wsrc('    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        let x: i64 = w.r.b + p.b\n        let y: i64 = w.r.a\n        s = s + x + y + i\n    }\n    return s\n'))
add('B9R3_S7_regression', 'allow', 'S7 regression: nested reborrow r2.b+p.b allow (B9-R2)', wsrc('    let r = &mut *w.r\n    let r2 = &mut *r\n    let x: i64 = r2.b + p.b\n    return x\n'))
add('B9R3_Arr_X3_fp_kept', 'reject_kept', 'array X3 FP kept (Rust allow; B9-R4+ candidate)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n    let x: i64 = a[0].r.bump(a[0].r.b + 1i64)\n    return x\n}\n')
add('B9R3_Arr_X4_fp_kept', 'reject_kept', 'array X4 FP kept (Rust allow)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n    let x: i64 = a[0].r.add_mut(&mut *a[0].s)\n    return x\n}\n')
add('B9R3_Vec_X3_nonfp_kept', 'reject_kept', 'Vec X3 non-FP kept (Rust E0502)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = v[0].r.bump(v[0].r.b + 1i64)\n    return x\n}\n')
add('B9R3_Vec_X4_nonfp_kept', 'reject_kept', 'Vec X4 non-FP kept (Rust E0499)', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n    let x: i64 = v[0].r.add_mut(&mut *v[0].s)\n    return x\n}\n')
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(BASE + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'B9-R3 probes')
