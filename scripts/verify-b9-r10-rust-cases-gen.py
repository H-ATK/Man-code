import os, subprocess, re, json
D = r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b9-r10-rust-cases'; os.makedirs(D, exist_ok=True)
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
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut p2=P21{a:5,b:6}; let mut q2=P21{a:7,b:8}; let mut p3=P21{a:11,b:12}; let mut q3=P21{a:13,b:14}; let mut a:[W24;2]=[W24{r:&mut p,s:&mut q,k:7},W24{r:&mut p2,s:&mut q2,k:8}]; let mut av:[W24;1]=[W24{r:&mut p3,s:&mut q3,k:9}]; ' + pre + body + ' }\n'
def vprobe(body, pre='let o=O21{i:1}; let mut o2=P21{a:9,b:10}; '):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); ' + pre + body + ' }\n'
add('B9R10_G1_unrelated_root_scalar_arg_allow', aprobe('let x=a[0].r.bump(o.i);'))
add('B9R10_G4_vec_unrelated_root_arg_allow', vprobe('let x=v[0].r.bump(o.i);'))
add('B9R10_G5_unrelated_root_scalar_expr_allow', aprobe('let x=a[0].r.bump(a[0].r.b+o.i);'))
add('B9R10_G8b_unrelated_root_mut_arg_allow', aprobe('let x=a[0].r.add_mut(&mut o2);'))
add('B9R10_G9b_vec_unrelated_root_mut_allow', vprobe('let x=v[0].r.add_mut(&mut o2);'))
add('B9R10_G10_unrelated_root_scalar_expr2_allow', aprobe('let x=a[0].r.bump(o.i+1);'))
add('B9R10_G11_other_array_read_allow', aprobe('let x=a[0].r.bump(av[0].r.b+1);'))
add('B9R10_X1_borrowed_p_arg_kept', aprobe('let x=a[0].r.bump(p.b);'))
add('B9R10_X2_borrowed_q_arg_kept', aprobe('let x=a[0].r.bump(q.b);'))
add('B9R10_X5_borrowed_p_mut_kept', aprobe('let x=a[0].r.add_mut(&mut p);'))
add('B9R10_X6_borrowed_q_mut_kept', aprobe('let x=a[0].r.add_mut(&mut q);'))
add('B9R10_X7_borrowed_p_field_kept', aprobe('let x=a[0].r.bump(p.a);'))
add('B9R10_mix_borrowed_plus_unrelated_kept', aprobe('let x=a[0].r.bump(p.b+o.i);'))
add('B9R10_Vec_X1_borrowed_arg_kept', vprobe('let x=v[0].r.bump(p.b);'))
add('B9R10_Vec_X5_borrowed_mut_kept', vprobe('let x=v[0].r.add_mut(&mut p);'))
add('B9R10_AR3_same_field_kept', aprobe('let x=a[0].r.add_mut(&mut *a[0].r);'))
add('B9R10_D13_borrowed_root_index_kept', aprobe('let x=a[p.a as usize].r.bump(a[0].r.b+1);'))
add('B9R10_F_FN2_dead_borrow_fp_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut p2=P21{a:5,b:6}; let mut q2=P21{a:7,b:8}; let mut p3=P21{a:11,b:12}; let mut q3=P21{a:13,b:14}; let o=W24{r:&mut p,s:&mut q,k:7}; let mut a:[W24;2]=[W24{r:&mut p2,s:&mut q2,k:7},W24{r:&mut p3,s:&mut q3,k:8}]; let x=a[0].r.bump(p.b); }\n')
add('B9R10_dead_shared_fp_kept', 'fn main() { let o=O21{i:1}; let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut p2=P21{a:5,b:6}; let mut q2=P21{a:7,b:8}; let mut a:[W24;2]=[W24{r:&mut p,s:&mut q,k:7},W24{r:&mut p2,s:&mut q2,k:8}]; let x=&o; let y=a[0].r.bump(o.i); }\n')
add('B9R10_R9_G2_allow', aprobe('let x=a[o.i as usize].r.bump(a[0].r.b+1);'))
add('B9R10_R7_X3_allow', aprobe('let x=a[0].r.bump(a[0].r.b+1);'))
add('B9R10_A1_allow', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let w=W24{r:&mut p,s:&mut q,k:7}; w.r.a = 9; }\n')
tmp = r'C:\Users\20823\AppData\Local\Temp\r10-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in C.items():
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:44s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(r'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-b9-r10-rust-results.json', 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))