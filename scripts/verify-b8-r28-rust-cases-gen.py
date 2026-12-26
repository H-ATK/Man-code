import os, subprocess, re, json
D = r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b8-r28-rust-cases'; os.makedirs(D, exist_ok=True)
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
def vsrc(body):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); ' + body + ' }\n'
def asrc(body):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; ' + body + ' }\n'
add('R28_VZ1_bump_1', vsrc('let x=v[0].r.bump(1);'))
add('R28_VZ2_bump_local', vsrc('let z1=9; let x=v[0].r.bump(z1);'))
add('R28_VZ4_add_1_2', vsrc('let x=v[0].r.add(1,2);'))
add('R28_VZ5_then_v_s', vsrc('let r=v[0].r.bump(1); let y=v[0].s.b;'))
add('R28_VZ6_then_root', vsrc('let r=v[0].r.bump(1); let x=p.b;'))
add('R28_VZ7_then_write_root', vsrc('let r=v[0].r.bump(1); p.b=5;'))
add('R28_AZ1_bump_1', asrc('let x=a[0].r.bump(1);'))
add('R28_AZ2_bump_local', asrc('let k2=9; let x=a[0].r.bump(k2);'))
add('R28_AZ3_then_root', asrc('let r=a[0].r.bump(1); let x=p.b;'))
for tag, fn in [('Vec', vsrc), ('Arr', asrc)]:
    p = 'v' if tag == 'Vec' else 'a'
    add(f'R28_{tag}_X1_bump_p_b', fn(f'let x={p}[0].r.bump(p.b);'))
    add(f'R28_{tag}_X2_bump_q_b', fn(f'let x={p}[0].r.bump(q.b);'))
    add(f'R28_{tag}_X5_add_mut_p', fn(f'let x={p}[0].r.add_mut(&mut p);'))
    add(f'R28_{tag}_X6_add_mut_q', fn(f'let x={p}[0].r.add_mut(&mut q);'))
    add(f'R28_{tag}_X7_bump_p_a', fn(f'let x={p}[0].r.bump(p.a);'))
add('R28_Vec_X3_bump_self', vsrc('let x=v[0].r.bump(v[0].r.b+1);'))
add('R28_Vec_X4_add_mut_s', vsrc('let x=v[0].r.add_mut(&mut *v[0].s);'))
add('R28_Arr_X3_bump_self', asrc('let x=a[0].r.bump(a[0].r.b+1);'))
add('R28_Arr_X4_add_mut_s', asrc('let x=a[0].r.add_mut(&mut *a[0].s);'))
add('R28_P1_regression', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut o=OV{v:Vec::new(),k:5}; o.v.push(W24{r:&mut p,s:&mut q,k:7}); let x=o.v[0].r.b + p.b; }\n')
add('R28_P5_regression', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut o=OV{v:Vec::new(),k:5}; o.v.push(W24{r:&mut p,s:&mut q,k:7}); let x=o.v[0].r.b + p.b; let y=o.v[0].s.b; }\n')
add('R28_A10_regression', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; let mut x=0i64; if a[0].r.b > 0 { x=p.b; } }\n')
add('R28_O5_regression', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let x=p.bump(v[0].r.b); }\n')
tmp = r'C:\Users\20823\AppData\Local\Temp\r28-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in C.items():
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:30s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(r'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-b8-r28-rust-results.json', 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
