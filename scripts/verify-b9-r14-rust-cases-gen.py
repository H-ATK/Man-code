import os, subprocess, re, json
D = r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b9-r14-rust-cases'; os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn add_mut(&mut self, o: &mut P21) -> i64 { self.a += o.a; self.a }
}
struct W24<'a> { r: &'a mut P21, s: &'a mut P21 }
struct O21 { i: i64 }
struct SA<'a> { arr: [W24<'a>; 2], arr2: [W24<'a>; 2], w: W24<'a> }
'''
C = {}
def add(n, s): C[n] = s
def sa_main(body, pre=''):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut r=P21{a:5,b:6}; let mut s=P21{a:7,b:8}; let mut p3=P21{a:11,b:12}; let mut q3=P21{a:13,b:14}; let mut p4=P21{a:21,b:22}; let mut q4=P21{a:23,b:24}; let mut p5=P21{a:31,b:32}; let mut q5=P21{a:33,b:34}; let sa=SA{arr:[W24{r:&mut p,s:&mut q},W24{r:&mut r,s:&mut s}],arr2:[W24{r:&mut p4,s:&mut q4},W24{r:&mut p5,s:&mut q5}],w:W24{r:&mut p3,s:&mut q3}}; ' + pre + body + ' }\n'
def avec(body, pre=''):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut p2=P21{a:5,b:6}; let mut q2=P21{a:7,b:8}; let mut p3=P21{a:11,b:12}; let mut q3=P21{a:13,b:14}; let mut a:[W24;2]=[W24{r:&mut p2,s:&mut q2},W24{r:&mut p3,s:&mut q3}]; ' + pre + body + ' }\n'
def vbase(body, pre=''):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut p2=P21{a:5,b:6}; let mut q2=P21{a:7,b:8}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p2,s:&mut q2}); ' + pre + body + ' }\n'
add('B9R14_sib_read_allow', sa_main('let z=sa.arr[0].r.bump(sa.w.r.b);'))
add('B9R14_sib_read_s_allow', sa_main('let z=sa.arr[0].r.bump(sa.w.s.b);'))
add('B9R14_sib_binary_allow', sa_main('let z=sa.arr[0].r.bump(sa.w.r.b+1);'))
add('B9R14_sib_arr1_allow', sa_main('let z=sa.arr[1].r.bump(sa.w.r.b);'))
add('B9R14_sib_mut_r_allow', sa_main('let z=sa.arr[0].r.add_mut(&mut *sa.w.r);'))
add('B9R14_sib_mut_s_allow', sa_main('let z=sa.arr[0].r.add_mut(&mut *sa.w.s);'))
add('B9R14_self_read_allow', sa_main('let z=sa.arr[0].r.bump(sa.arr[0].r.b+1);'))
add('B9R14_other_idx_read_allow', sa_main('let z=sa.arr[0].r.bump(sa.arr[1].r.b);'))
add('B9R14_arr2_read_allow', sa_main('let z=sa.arr[0].r.bump(sa.arr2[0].r.b);'))
add('B9R14_w_self_allow', sa_main('let z=sa.w.r.bump(sa.w.r.b+1);'))
add('B9R14_w_read_arr_allow', sa_main('let z=sa.w.r.bump(sa.arr[0].r.b);'))
add('B9R14_root_p_kept', sa_main('let z=sa.arr[0].r.bump(p.b);'))
add('B9R14_mut_p_kept', sa_main('let z=sa.arr[0].r.add_mut(&mut p);'))
add('B9R14_mut_p3_kept', sa_main('let z=sa.arr[0].r.add_mut(&mut p3);'))
add('B9R14_mut_other_idx_kept', sa_main('let z=sa.arr[0].r.add_mut(&mut *sa.arr[1].r);'))
add('B9R14_mut_self_kept', sa_main('let z=sa.arr[0].r.add_mut(&mut *sa.arr[0].r);'))
add('B9R14_w_root_p3_kept', sa_main('let z=sa.w.r.bump(p3.b);'))
add('B9R14_array_cross_mut_kept', avec('let z=a[0].r.add_mut(&mut *a[1].r);'))
add('B9R14_F_w_mut_arr_fp_kept', sa_main('let z=sa.w.r.add_mut(&mut *sa.arr[0].r);'))
add('B9R14_F_arr_mut_arr2_fp_kept', sa_main('let z=sa.arr[0].r.add_mut(&mut *sa.arr2[0].r);'))
add('B9R14_F_vec_dead_mut_fp_kept', vbase('let z=v[0].r.bump(p.b);', 'let o=W24{r:&mut p,s:&mut q}; '))
add('B9R14_F_vec_loop_mut_fp_kept', vbase('let mut s2=0i64; for i in 0..3 { s2 += v[0].r.bump(p.b); }', 'let o=W24{r:&mut p,s:&mut q}; '))
add('B9R14_vec_live_shared_allow', vbase('let y=v[0].r.bump(o.i); let z=x.i;', 'let o=O21{i:1}; let x=&o; '))
add('B9R14_array_live_shared_allow', avec('let y=a[0].r.bump(o.i); let z=x.i;', 'let o=O21{i:1}; let x=&o; '))
tmp = r'C:\Users\20823\AppData\Local\Temp\r14-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in C.items():
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:46s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(r'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-b9-r14-rust-results.json', 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
