import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b9-r1-cases'); os.makedirs(D, exist_ok=True)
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
    fn bump0(&mut self) i64 {
        return self.a
    }
    fn add_mut(&mut self, o: &mut P21) i64 {
        self.a += o.a
        return self.a
    }
    fn add(&mut self, x: i64, y: i64) i64 {
        self.a += x + y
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
    C.append({'name': name, 'round': 'B9R1', 'kind': kind, 'role': role, 'src': src})
def wsrc(body, pre='    let mut w = W24(&mut p, &mut q, 7i64)\n'):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n' + pre + body + '}\n'
def vsrc(body):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n' + body + '}\n'
def asrc(body):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n' + body + '}\n'
add('B9R1_S4_reborrow_other_root_q', 'allow_fix', 'S4 allow: r=&mut *w.r; r.b+q.b R29 reject -> B9-R1 allow', wsrc('    let r = &mut *w.r\n    let x: i64 = r.b + q.b\n    return x\n'))
add('B9R1_S5_call_other_root_q', 'allow_fix', 'S5 allow: f(r.b,q.b)', wsrc('    let r = &mut *w.r\n    let x: i64 = f23(r.b, q.b)\n    return x\n'))
add('B9R1_S6_tuple_other_root_q', 'allow_fix', 'S6 allow: (r.b,q.b)', wsrc('    let r = &mut *w.r\n    let t = (r.b, q.b)\n    return t.0\n'))
add('B9R1_S1_self_bump_w_s', 'allow', 'S1 allow: w.r.bump(w.s.b+1)', wsrc('    let x: i64 = w.r.bump(w.s.b + 1i64)\n    return x\n'))
add('B9R1_S2_self_add_mut_w_s', 'allow', 'S2 allow: w.r.add_mut(&mut *w.s)', wsrc('    let x: i64 = w.r.add_mut(&mut *w.s)\n    return x\n'))
add('B9R1_S3_reborrow_then_w_s', 'allow', 'S3 allow: r=&mut *w.r; r.b+w.s.b', wsrc('    let r = &mut *w.r\n    let x: i64 = r.b + w.s.b\n    return x\n'))
add('B9R1_S8_arr_reborrow_plus_p', 'allow', 'S8 allow: r=&mut *a[0].r; r.b+p.b', asrc('    let r = &mut *a[0].r\n    let x: i64 = r.b + p.b\n    return x\n'))
add('B9R1_S9_arr_reborrow_call_p', 'allow', 'S9 allow: r=&mut *a[0].r; f(r.b,p.b)', asrc('    let r = &mut *a[0].r\n    let x: i64 = f23(r.b, p.b)\n    return x\n'))
add('B9R1_T1_then_w_s_kept', 'reject_kept', 'T1 kept: r.b+q.b; w.s.b', wsrc('    let r = &mut *w.r\n    let x: i64 = r.b + q.b\n    let y: i64 = w.s.b\n    return x + y\n'))
add('B9R1_T2_then_w_r_a_kept', 'reject_kept', 'T2 kept: r.b+q.b; w.r.a', wsrc('    let r = &mut *w.r\n    let x: i64 = r.b + q.b\n    let y: i64 = w.r.a\n    return x + y\n'))
add('B9R1_T3_root_first_kept', 'reject_kept', 'T3 kept: q.b+r.b', wsrc('    let r = &mut *w.r\n    let x: i64 = q.b + r.b\n    return x\n'))
add('B9R1_T4_tuple_then_s_kept', 'reject_kept', 'T4 kept: (r.b,q.b); w.s.b', wsrc('    let r = &mut *w.r\n    let t = (r.b, q.b)\n    let y: i64 = w.s.b\n    return t.0 + y\n'))
add('B9R1_T5_call_then_s_kept', 'reject_kept', 'T5 kept: f(r.b,q.b); w.s.b', wsrc('    let r = &mut *w.r\n    let x: i64 = f23(r.b, q.b)\n    let y: i64 = w.s.b\n    return x + y\n'))
add('B9R1_S7_nested_reborrow_fp', 'reject_kept', 'S7 FP kept: r=&mut *w.r; r2=&mut *r; r2.b+p.b reject R29/B9-R1; Rust allow; B9-R2+', wsrc('    let r = &mut *w.r\n    let r2 = &mut *r\n    let x: i64 = r2.b + p.b\n    return x\n'))
add('B9R1_Arr_X3_fp_kept', 'reject_kept', 'array X3 FP kept (Rust allow; B9-R2+)', asrc('    let x: i64 = a[0].r.bump(a[0].r.b + 1i64)\n    return x\n'))
add('B9R1_Arr_X4_fp_kept', 'reject_kept', 'array X4 FP kept (Rust allow; B9-R2+)', asrc('    let x: i64 = a[0].r.add_mut(&mut *a[0].s)\n    return x\n'))
add('B9R1_Vec_X3_nonfp_kept', 'reject_kept', 'Vec X3 non-FP kept (Rust E0502)', vsrc('    let x: i64 = v[0].r.bump(v[0].r.b + 1i64)\n    return x\n'))
add('B9R1_Vec_X4_nonfp_kept', 'reject_kept', 'Vec X4 non-FP kept (Rust E0499)', vsrc('    let x: i64 = v[0].r.add_mut(&mut *v[0].s)\n    return x\n'))
add('B9R1_R29_R1_regression', 'allow', 'R29 R1 regression: r=&mut *w.r; r.b+p.b allow', wsrc('    let r = &mut *w.r\n    let x: i64 = r.b + p.b\n    return x\n'))
add('B9R1_R29_R2_regression', 'reject_kept', 'R29 R2 regression: r.b+p.b; w.s.b reject', wsrc('    let r = &mut *w.r\n    let x: i64 = r.b + p.b\n    let y: i64 = w.s.b\n    return x + y\n'))
add('B9R1_R29_Q7_regression', 'allow', 'R29 Q7 regression: r=&mut *v[0].r; r.b+p.b allow', vsrc('    let r = &mut *v[0].r\n    let x: i64 = r.b + p.b\n    return x\n'))
add('B9R1_Z3_regression', 'allow', 'Z3 regression: v[0].r.bump(1) allow', vsrc('    let x: i64 = v[0].r.bump(1i64)\n    return x\n'))
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(BASE + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'B9-R1 probes')
