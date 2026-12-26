import os, subprocess, re, json
D = r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b9-r6-rust-cases'; os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn add_mut(&mut self, o: &mut P21) -> i64 { self.a += o.a; self.a }
}
struct W24<'a> { r: &'a mut P21, s: &'a mut P21, k: i64 }
'''
C = {}
def add(n, s): C[n] = s
def wsrc(body, pre='let w=W24{r:&mut p,s:&mut q,k:7}; '):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; ' + pre + body + ' }\n'
add('B9R6_H1_shared_r_mut_deref_kept', wsrc('let s:&W24=&w; let r:&mut P21=&mut *s.r; r.a = 9;'))
add('B9R6_H2_fn_shared_param_mut_deref', 'fn f2(s: &W24) -> i64 { let r: &mut P21 = &mut *s.r; r.a = 9; r.a }\nfn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let w=W24{r:&mut p,s:&mut q,k:7}; let x=f2(&w); }\n')
add('B9R6_H3_mut_shared_rr_mut_deref', wsrc('let mut s:&W24=&w; let rr:&mut &W24=&mut s; let r:&mut P21=&mut *rr.r; r.a = 9;'))
add('B9R6_H5_fn_vec_param_mut_deref', 'fn f5(v: Vec<W24>) -> i64 { let r: &mut P21 = &mut *v[0].r; r.a = 9; r.a }\nfn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let x=f5(v); }\n')
add('B9R6_H11_shared_star_assign_kept', wsrc('let s:&W24=&w; *s.r = P21{a:7,b:8};'))
add('B9R6_I2_mut_s_r_borrow_kept', wsrc('let s:&W24=&w; let r:&mut &mut P21=&mut s.r;'))
add('B9R6_I6_double_deref_mut_kept', wsrc('let s:&W24=&w; let r:&mut P21=&mut *(*s).r; r.a = 9;'))
add('B9R6_H6_mut_v_mut_deref_allow', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let r:&mut P21=&mut *v[0].r; r.a = 9; }\n')
add('B9R6_H7_mut_w_mut_deref_allow', wsrc('let m:&mut W24=&mut w; let r:&mut P21=&mut *m.r; r.a = 9;', 'let mut w=W24{r:&mut p,s:&mut q,k:7}; '))
add('B9R6_H8_owned_w_mut_deref_allow', wsrc('let r:&mut P21=&mut *w.r; r.a = 9;'))
add('B9R6_H9_array_mut_deref_allow', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; let r:&mut P21=&mut *a[0].r; r.a = 9; }\n')
add('B9R6_H10_tuple_mut_deref_allow', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let t=(W24{r:&mut p,s:&mut q,k:7},5); let r:&mut P21=&mut *t.0.r; r.a = 9; }\n')
add('B9R6_I1_write_ref_slot_allow', 'fn main() { let p=P21{a:1,b:2}; let q=P21{a:3,b:4}; let mut s:&P21=&p; let sr:&mut &P21=&mut s; *sr = &q; }\n')
add('B9R6_I3_mut_w_r_borrow_allow', wsrc('let r:&mut &mut P21=&mut w.r;', 'let mut w=W24{r:&mut p,s:&mut q,k:7}; '))
add('B9R6_B1_shared_field_assign_kept', wsrc('let s:&W24=&w; s.r.a = 9;'))
add('B9R6_D1_ir81_kept', wsrc('let s:&W24=&w; let x=s.r.bump(1);'))
add('B9R6_E2_ir81_kept', wsrc('let mut s:&W24=&w; let sr:&mut &W24=&mut s; sr.r.a = 9;'))
add('B9R6_D2_regression_allow', wsrc('let m:&mut W24=&mut w; let x=m.r.bump(1);', 'let mut w=W24{r:&mut p,s:&mut q,k:7}; '))
add('B9R6_A1_regression_allow', wsrc('w.r.a = 9;'))
add('B9R6_S7_regression_allow', wsrc('let r=&mut *w.r; let r2=&mut *r; let x=r2.b + p.b;'))
add('B9R6_M4_regression_kept', wsrc('let mut s=0i64; for i in 0..3 { s += w.r.b + p.b + i; }'))
add('B9R6_Arr_X3_fp_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; let x=a[0].r.bump(a[0].r.b+1); }\n')
add('B9R6_Arr_X4_fp_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; let x=a[0].r.add_mut(&mut *a[0].s); }\n')
add('B9R6_Vec_X3_nonfp_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let x=v[0].r.bump(v[0].r.b+1); }\n')
tmp = r'C:\Users\20823\AppData\Local\Temp\r6-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in C.items():
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:36s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(r'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-b9-r6-rust-results.json', 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
