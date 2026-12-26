import os, subprocess, re, json
D = r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b8-r29-rust-cases'; os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn bump0(&mut self) -> i64 { self.a }
    fn add_mut(&mut self, o: &mut P21) -> i64 { self.a += o.a; self.a }
    fn add(&mut self, x: i64, y: i64) -> i64 { self.a += x + y; self.a }
}
struct W24<'a> { r: &'a mut P21, s: &'a mut P21, k: i64 }
struct OV<'a> { v: Vec<W24<'a>>, k: i64 }
fn f23(a: i64, b: i64) -> i64 { a + b }
'''
C = {}
def add(n, s): C[n] = s
def wsrc(body):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut w=W24{r:&mut p,s:&mut q,k:7}; ' + body + ' }\n'
def vsrc(body):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); ' + body + ' }\n'
def asrc(body):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; ' + body + ' }\n'
add('R29_R1_reborrow_w_r_plus_p', wsrc('let r=&mut *w.r; let x=r.b + p.b;'))
add('R29_R5_reborrow_call_p', wsrc('let r=&mut *w.r; let x=f23(r.b, p.b);'))
add('R29_R6_reborrow_tuple_p', wsrc('let r=&mut *w.r; let t=(r.b, p.b);'))
add('R29_Q7_reborrow_vec_r_plus_p', vsrc('let r=&mut *v[0].r; let x=r.b + p.b;'))
add('R29_R2_then_w_s_kept', wsrc('let r=&mut *w.r; let x=r.b + p.b; let y=w.s.b;'))
add('R29_R3_then_w_r_a_kept', wsrc('let r=&mut *w.r; let x=r.b + p.b; let y=w.r.a;'))
add('R29_R4_then_r_a_kept', wsrc('let r=&mut *w.r; let x=r.b + p.b; let y=r.a;'))
add('R29_R7_root_first_kept', wsrc('let r=&mut *w.r; let x=p.b + r.b;'))
add('R29_Z3_vec_bump_1_allow', vsrc('let x=v[0].r.bump(1);'))
add('R29_Z4_vec_bump_local_allow', vsrc('let z1=9; let x=v[0].r.bump(z1);'))
add('R29_Arr_X3_fp_kept', asrc('let x=a[0].r.bump(a[0].r.b+1);'))
add('R29_Arr_X4_fp_kept', asrc('let x=a[0].r.add_mut(&mut *a[0].s);'))
add('R29_Vec_X3_nonfp_kept', vsrc('let x=v[0].r.bump(v[0].r.b+1);'))
add('R29_Vec_X4_nonfp_kept', vsrc('let x=v[0].r.add_mut(&mut *v[0].s);'))
add('R29_P1_regression', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut o=OV{v:Vec::new(),k:5}; o.v.push(W24{r:&mut p,s:&mut q,k:7}); let x=o.v[0].r.b + p.b; }\n')
add('R29_P5_regression', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut o=OV{v:Vec::new(),k:5}; o.v.push(W24{r:&mut p,s:&mut q,k:7}); let x=o.v[0].r.b + p.b; let y=o.v[0].s.b; }\n')
add('R29_A10_regression', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; let mut x=0i64; if a[0].r.b > 0 { x=p.b; } }\n')
add('R29_X1_vec_kept', vsrc('let x=v[0].r.bump(p.b);'))
tmp = r'C:\Users\20823\AppData\Local\Temp\r29-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in C.items():
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:32s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(r'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-b8-r29-rust-results.json', 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
