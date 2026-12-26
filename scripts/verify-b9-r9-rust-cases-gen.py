import os, subprocess, re, json
D = r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b9-r9-rust-cases'; os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn add_mut(&mut self, o: &mut P21) -> i64 { self.a += o.a; self.a }
}
struct W24<'a> { r: &'a mut P21, s: &'a mut P21, k: i64 }
struct O21 { i: i64 }
'''
C = {}
def add(n, s): C[n] = s
def aprobe(body, pre='let o=O21{i:1}; let mut o2=P21{a:9,b:10}; '):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut p2=P21{a:5,b:6}; let mut q2=P21{a:7,b:8}; let mut a:[W24;2]=[W24{r:&mut p,s:&mut q,k:7},W24{r:&mut p2,s:&mut q2,k:8}]; ' + pre + body + ' }\n'
add('B9R9_G2_unrelated_root_field_index_allow', aprobe('let x=a[o.i as usize].r.bump(a[0].r.b+1);'))
add('B9R9_G3_unrelated_root_field_index_mut_allow', aprobe('let x=a[o.i as usize].r.add_mut(&mut *a[0].s);'))
add('B9R9_G6_unrelated_root_field_index_arg_allow', aprobe('let x=a[0].r.bump(a[o.i as usize].r.b+1);'))
add('B9R9_G7_unrelated_root_field_index_scalar_allow', aprobe('let x=a[o.i as usize].r.bump(1);'))
add('B9R9_G1_unrelated_root_scalar_arg_fp_kept', aprobe('let x=a[0].r.bump(o.i);'))
add('B9R9_G5_unrelated_root_scalar_expr_fp_kept', aprobe('let x=a[0].r.bump(a[0].r.b+o.i);'))
add('B9R9_G8b_unrelated_root_mut_arg_fp_kept', aprobe('let x=a[0].r.add_mut(&mut o2);'))
add('B9R9_G4_vec_unrelated_root_arg_fp_kept', 'fn main() { let o=O21{i:1}; let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let x=v[0].r.bump(o.i); }\n')
add('B9R9_G9b_vec_unrelated_root_mut_fp_kept', 'fn main() { let mut o2=P21{a:9,b:10}; let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let x=v[0].r.add_mut(&mut o2); }\n')
add('B9R9_D13_borrowed_root_index_e0503', aprobe('let x=a[p.a as usize].r.bump(a[0].r.b+1);'))
add('B9R9_X1s_borrowed_root_scalar_index', aprobe('let x=a[p.a as usize].r.bump(1);'))
add('B9R9_X2i_borrowed_q_index', aprobe('let x=a[q.a as usize].r.bump(1);'))
add('B9R9_X1_man_root_arg_kept', aprobe('let x=a[0].r.bump(p.b);'))
add('B9R9_X5_man_root_mut_arg_kept', aprobe('let x=a[0].r.add_mut(&mut p);'))
add('B9R9_AR3_same_field_kept', aprobe('let x=a[0].r.add_mut(&mut *a[0].r);'))
add('B9R9_Vec_X3_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let x=v[0].r.bump(v[0].r.b+1); }\n')
add('B9R9_H1_ir82_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let w=W24{r:&mut p,s:&mut q,k:7}; let s:&W24=&w; let r:&mut P21=&mut *s.r; r.a = 9; }\n')
add('B9R9_E2_ir81_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut w=W24{r:&mut p,s:&mut q,k:7}; let mut s:&W24=&w; let sr:&mut &W24=&mut s; sr.r.a = 9; }\n')
add('B9R9_M4_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let w=W24{r:&mut p,s:&mut q,k:7}; let mut s=0i64; for i in 0..3 { s += w.r.b + p.b + i; } }\n')
add('B9R9_R8_D1_allow', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut p2=P21{a:5,b:6}; let mut q2=P21{a:7,b:8}; let mut a:[W24;2]=[W24{r:&mut p,s:&mut q,k:7},W24{r:&mut p2,s:&mut q2,k:8}]; let i:usize=1; let x=a[0].r.bump(a[i].r.b+1); }\n')
add('B9R9_R7_X3_allow', aprobe('let x=a[0].r.bump(a[0].r.b+1);'))
add('B9R9_A1_allow', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let w=W24{r:&mut p,s:&mut q,k:7}; w.r.a = 9; }\n')
tmp = r'C:\Users\20823\AppData\Local\Temp\r9-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in C.items():
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:42s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(r'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-b9-r9-rust-results.json', 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
