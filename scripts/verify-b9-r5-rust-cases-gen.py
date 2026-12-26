import os, subprocess, re, json
D = r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b9-r5-rust-cases'; os.makedirs(D, exist_ok=True)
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
def wsrc(body, pre='let mut w=W24{r:&mut p,s:&mut q,k:7}; '):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; ' + pre + body + ' }\n'
add('B9R5_D1_shared_s_r_bump_kept', wsrc('let s:&W24=&w; let x=s.r.bump(1);'))
add('B9R5_E1_mut_shared_rr_bump_kept', wsrc('let mut s:&W24=&w; let rr:&mut &W24=&mut s; let x=rr.r.bump(1);'))
add('B9R5_E3b_shared_vec_elem_bump_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let vr:&Vec<W24>=&v; let x=vr[0].r.bump(1); }\n')
add('B9R5_F6_fn_shared_param_bump', 'fn f6(s: &W24) -> i64 { s.r.bump(1) }\nfn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let w=W24{r:&mut p,s:&mut q,k:7}; let x=f6(&w); }\n')
add('B9R5_F1_fn_vec_param_bump', 'fn f1(v: Vec<W24>) -> i64 { v[0].r.bump(1) }\nfn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let x=f1(v); }\n')
add('B9R5_E2_mut_shared_sr_insert_kept', wsrc('let mut s:&W24=&w; let sr:&mut &W24=&mut s; sr.r.a = 9;'))
add('B9R5_E3_mut_shared_sr_plus_kept', wsrc('let mut s:&W24=&w; let sr:&mut &W24=&mut s; sr.r.a += 1;'))
add('B9R5_D2_mut_w_r_bump_allow', wsrc('let m:&mut W24=&mut w; let x=m.r.bump(1);'))
add('B9R5_D3_tuple_field_assign_allow', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut t=(W24{r:&mut p,s:&mut q,k:7},5); t.0.r.a = 9; }\n')
add('B9R5_D4_array_field_plus_allow', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; a[0].r.a += 1; }\n')
add('B9R5_E4_mut_vec_ref_bump_allow', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let mr:&mut Vec<W24>=&mut v; let x=mr[0].r.bump(1); }\n')
add('B9R5_E5_mut_v_bump_allow', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let x=v[0].r.bump(1); }\n')
add('B9R5_E6_array_bump_allow', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; let x=a[0].r.bump(1); }\n')
add('B9R5_E7_tuple_bump_allow', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut t=(W24{r:&mut p,s:&mut q,k:7},5); let x=t.0.r.bump(1); }\n')
add('B9R5_E8_mut_ref_bump_allow', 'fn main() { let mut p=P21{a:1,b:2}; let r:&mut P21=&mut p; let x=r.bump(1); }\n')
add('B9R5_B1_shared_field_assign_kept', wsrc('let s:&W24=&w; s.r.a = 9;'))
add('B9R5_E11_copy_mut_ref_kept', wsrc('let s:&W24=&w; let r:&mut P21=s.r;'))
add('B9R5_A1_regression_immut_w_assign', wsrc('w.r.a = 9;'))
add('B9R5_S7_regression', wsrc('let r=&mut *w.r; let r2=&mut *r; let x=r2.b + p.b;'))
add('B9R5_M4_regression', wsrc('let mut s=0i64; for i in 0..3 { s += w.r.b + p.b + i; }'))
add('B9R5_Arr_X3_fp_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; let x=a[0].r.bump(a[0].r.b+1); }\n')
add('B9R5_Arr_X4_fp_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; let x=a[0].r.add_mut(&mut *a[0].s); }\n')
add('B9R5_Vec_X3_nonfp_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let x=v[0].r.bump(v[0].r.b+1); }\n')
tmp = r'C:\Users\20823\AppData\Local\Temp\r5-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in C.items():
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:36s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(r'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-b9-r5-rust-results.json', 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
