import os, subprocess, re, json
D = r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b9-r4-rust-cases'; os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn add_mut(&mut self, o: &mut P21) -> i64 { self.a += o.a; self.a }
}
struct W24<'a> { r: &'a mut P21, s: &'a mut P21, k: i64 }
struct OW<'a> { w: W24<'a> }
'''
C = {}
def add(n, s): C[n] = s
def wsrc(body, decl='let w=W24{r:&mut p,s:&mut q,k:7}; '):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; ' + decl + body + ' }\n'
add('B9R4_A1_immut_w_r_a_assign', wsrc('w.r.a = 9;'))
add('B9R4_A2_immut_w_r_a_loop', wsrc('for i in 0..3 { w.r.a = 9; }'))
add('B9R4_A3_immut_w_r_a_plus_eq', wsrc('w.r.a += 1;'))
add('B9R4_A4_immut_w_r_a_plus_eq_loop', wsrc('for i in 0..3 { w.r.a += 1; }'))
add('B9R4_A5_mut_w_r_a_assign', wsrc('w.r.a = 9;', 'let mut w=W24{r:&mut p,s:&mut q,k:7}; '))
add('B9R4_B3_deref_w_r_a_assign', wsrc('(*w.r).a = 9;'))
add('B9R4_B5_immut_arr_elem_assign', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; a[0].r.a = 9; }\n')
add('B9R4_B6_mut_vec_elem_assign', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); v[0].r.a = 9; }\n')
add('B9R4_B8_immut_o_w_r_a_assign', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let o=OW{w:W24{r:&mut p,s:&mut q,k:7}}; o.w.r.a = 9; }\n')
add('B9R4_B10_immut_w_r_bump', wsrc('let x=w.r.bump(1);'))
add('B9R4_B1_shared_ref_assign_kept', wsrc('let s:&W24=&w; s.r.a = 9;'))
add('B9R4_B2_immut_w_r_rebind_kept', wsrc('w.r = &mut q;'))
add('B9R4_C2_immut_arr_r_rebind_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; a[0].r = &mut q; }\n')
add('B9R4_E1_immut_local_assign_kept', 'fn main() { let x=1i64; x = 2; }\n')
add('B9R4_Arr_X3_fp_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; let x=a[0].r.bump(a[0].r.b+1); }\n')
add('B9R4_Arr_X4_fp_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; let x=a[0].r.add_mut(&mut *a[0].s); }\n')
add('B9R4_Vec_X3_nonfp_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let x=v[0].r.bump(v[0].r.b+1); }\n')
add('B9R4_S7_regression', wsrc('let r=&mut *w.r; let r2=&mut *r; let x=r2.b + p.b;'))
add('B9R4_M4_regression', wsrc('let mut s=0i64; for i in 0..3 { s += w.r.b + p.b + i; }'))
tmp = r'C:\Users\20823\AppData\Local\Temp\r4-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in C.items():
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:34s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(r'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-b9-r4-rust-results.json', 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
