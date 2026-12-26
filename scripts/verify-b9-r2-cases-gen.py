import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b9-r2-cases'); os.makedirs(D, exist_ok=True)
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
    C.append({'name': name, 'round': 'B9R2', 'kind': kind, 'role': role, 'src': src})
def wsrc(body, pre='    let mut w = W24(&mut p, &mut q, 7i64)\n'):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n' + pre + body + '}\n'
def asrc(body):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n' + body + '}\n'
def vsrc(body):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n' + body + '}\n'
add('B9R2_S7_nested_r2_plus_p', 'allow_fix', 'S7 allow: r=&mut *w.r; r2=&mut *r; r2.b+p.b R1 reject -> R2 allow', wsrc('    let r = &mut *w.r\n    let r2 = &mut *r\n    let x: i64 = r2.b + p.b\n    return x\n'))
add('B9R2_S7b_nested_r2_plus_q', 'allow_fix', 'S7b allow: r2.b+q.b', wsrc('    let r = &mut *w.r\n    let r2 = &mut *r\n    let x: i64 = r2.b + q.b\n    return x\n'))
add('B9R2_S7c_r3_nested_plus_p', 'allow_fix', 'S7c allow: r3=&mut *r2; r3.b+p.b', wsrc('    let r = &mut *w.r\n    let r2 = &mut *r\n    let r3 = &mut *r2\n    let x: i64 = r3.b + p.b\n    return x\n'))
add('B9R2_S7e_arr_nested_plus_p', 'allow_fix', 'S7e allow: r=&mut *a[0].r; r2=&mut *r; r2.b+p.b', asrc('    let r = &mut *a[0].r\n    let r2 = &mut *r\n    let x: i64 = r2.b + p.b\n    return x\n'))
add('B9R2_S7f_arr_nested_plus_q', 'allow_fix', 'S7f allow: array nested r2.b+q.b', asrc('    let r = &mut *a[0].r\n    let r2 = &mut *r\n    let x: i64 = r2.b + q.b\n    return x\n'))
add('B9R2_S7d_then_r_a_kept', 'reject_kept', 'S7d kept: r2.b+p.b; r.a', wsrc('    let r = &mut *w.r\n    let r2 = &mut *r\n    let x: i64 = r2.b + p.b\n    let y: i64 = r.a\n    return x + y\n'))
add('B9R2_S7g_then_w_s_kept', 'reject_kept', 'S7g kept: r2.b+p.b; w.s.b', wsrc('    let r = &mut *w.r\n    let r2 = &mut *r\n    let x: i64 = r2.b + p.b\n    let y: i64 = w.s.b\n    return x + y\n'))
add('B9R2_S4_regression', 'allow', 'S4 regression: r=&mut *w.r; r.b+q.b allow (B9-R1)', wsrc('    let r = &mut *w.r\n    let x: i64 = r.b + q.b\n    return x\n'))
add('B9R2_S1_regression', 'allow', 'S1 regression: w.r.bump(w.s.b+1) allow', wsrc('    let x: i64 = w.r.bump(w.s.b + 1i64)\n    return x\n'))
add('B9R2_S2_regression', 'allow', 'S2 regression: w.r.add_mut(&mut *w.s) allow', wsrc('    let x: i64 = w.r.add_mut(&mut *w.s)\n    return x\n'))
add('B9R2_S3_regression', 'allow', 'S3 regression: r.b+w.s.b allow', wsrc('    let r = &mut *w.r\n    let x: i64 = r.b + w.s.b\n    return x\n'))
add('B9R2_T1_regression', 'reject_kept', 'T1 regression: r.b+q.b; w.s.b reject', wsrc('    let r = &mut *w.r\n    let x: i64 = r.b + q.b\n    let y: i64 = w.s.b\n    return x + y\n'))
add('B9R2_Arr_X3_fp_kept', 'reject_kept', 'array X3 FP kept (Rust allow; B9-R3+ candidate)', asrc('    let x: i64 = a[0].r.bump(a[0].r.b + 1i64)\n    return x\n'))
add('B9R2_Arr_X4_fp_kept', 'reject_kept', 'array X4 FP kept (Rust allow)', asrc('    let x: i64 = a[0].r.add_mut(&mut *a[0].s)\n    return x\n'))
add('B9R2_Vec_X3_nonfp_kept', 'reject_kept', 'Vec X3 non-FP kept (Rust E0502)', vsrc('    let x: i64 = v[0].r.bump(v[0].r.b + 1i64)\n    return x\n'))
add('B9R2_Vec_X4_nonfp_kept', 'reject_kept', 'Vec X4 non-FP kept (Rust E0499)', vsrc('    let x: i64 = v[0].r.add_mut(&mut *v[0].s)\n    return x\n'))
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(BASE + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'B9-R2 probes')
