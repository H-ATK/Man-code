import os, subprocess, re, json
D = r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b9-r7-rust-cases'; os.makedirs(D, exist_ok=True)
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
def aprobe(body, two=False):
    pre = 'let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; '
    if two:
        pre += 'let mut p2=P21{a:5,b:6}; let mut q2=P21{a:7,b:8}; let mut a:[W24;2]=[W24{r:&mut p,s:&mut q,k:7},W24{r:&mut p2,s:&mut q2,k:8}]; '
    else:
        pre += 'let mut a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; '
    return 'fn main() { ' + pre + body + ' }\n'
add('B9R7_X3_array_self_arg_allow', aprobe('let x=a[0].r.bump(a[0].r.b+1);'))
add('B9R7_X4_array_other_field_mut_allow', aprobe('let x=a[0].r.add_mut(&mut *a[0].s);'))
add('B9R7_AR4_same_elem_s_field_allow', aprobe('let x=a[0].r.bump(a[0].s.b+1);'))
add('B9R7_AR5_same_elem_two_fields_allow', aprobe('let x=a[0].r.bump(a[0].r.b+a[0].s.b);'))
add('B9R7_AR9_diff_elem_read_allow', aprobe('let x=a[0].r.bump(a[1].r.b+1);', True))
add('B9R7_AR10_diff_elem_mut_allow', aprobe('let x=a[0].r.add_mut(&mut *a[1].s);', True))
add('B9R7_AR16_reverse_diff_elem_allow', aprobe('let x=a[1].r.bump(a[0].r.b+1);', True))
add('B9R7_AR3_same_field_mut_kept', aprobe('let x=a[0].r.add_mut(&mut *a[0].r);'))
add('B9R7_AR15_same_field_diff_elem_kept', aprobe('let x=a[0].r.add_mut(&mut *a[1].r);', True))
add('B9R7_X1_array_root_arg_kept', aprobe('let x=a[0].r.bump(p.b);'))
add('B9R7_X5_array_add_mut_p_kept', aprobe('let x=a[0].r.add_mut(&mut p);'))
add('B9R7_RB4_dynamic_index_fp_kept', 'fn rb4(a: &[W24;2], i: usize) -> i64 { a[i].r.b }\nfn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut p2=P21{a:5,b:6}; let mut q2=P21{a:7,b:8}; let a:[W24;2]=[W24{r:&mut p,s:&mut q,k:7},W24{r:&mut p2,s:&mut q2,k:8}]; let x=rb4(&a,1); }\n')
add('B9R7_Vec_X3_nonfp_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let x=v[0].r.bump(v[0].r.b+1); }\n')
add('B9R7_Vec_X4_nonfp_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let x=v[0].r.add_mut(&mut *v[0].s); }\n')
add('B9R7_H1_ir82_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let w=W24{r:&mut p,s:&mut q,k:7}; let s:&W24=&w; let r:&mut P21=&mut *s.r; r.a = 9; }\n')
add('B9R7_E2_ir81_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut w=W24{r:&mut p,s:&mut q,k:7}; let mut s:&W24=&w; let sr:&mut &W24=&mut s; sr.r.a = 9; }\n')
add('B9R7_H6_mut_v_deref_allow', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let r:&mut P21=&mut *v[0].r; r.a = 9; }\n')
add('B9R7_D2_regression_allow', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut w=W24{r:&mut p,s:&mut q,k:7}; let m:&mut W24=&mut w; let x=m.r.bump(1); }\n')
add('B9R7_A1_regression_allow', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let w=W24{r:&mut p,s:&mut q,k:7}; w.r.a = 9; }\n')
add('B9R7_M4_regression_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let w=W24{r:&mut p,s:&mut q,k:7}; let mut s=0i64; for i in 0..3 { s += w.r.b + p.b + i; } }\n')
tmp = r'C:\Users\20823\AppData\Local\Temp\r7-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in C.items():
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:36s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(r'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-b9-r7-rust-results.json', 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
