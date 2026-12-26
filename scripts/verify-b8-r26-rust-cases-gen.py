import os, subprocess, re, json
D = r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b8-r26-rust-cases'; os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn bump0(&mut self) -> i64 { self.a }
    fn add_mut(&mut self, o: &mut P21) -> i64 { self.a += o.a; self.a }
}
struct W24<'a> { r: &'a mut P21, s: &'a mut P21, k: i64 }
fn f23(a: i64, b: i64) -> i64 { a + b }
'''
C = {}
def add(n, s): C[n] = s
def arr(body):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; ' + body + ' }\n'
add('R26_A1_r_plus_p', arr('let x=a[0].r.b + p.b;'))
add('R26_A2_r_plus_q', arr('let x=a[0].r.b + q.b;'))
add('R26_A3_call', arr('let x=f23(a[0].r.b, p.b);'))
add('R26_A4_tuple', arr('let t=(a[0].r.b, p.b);'))
add('R26_A5_then_p', arr('let r=a[0].r.b; let x=p.b;'))
add('R26_A6_alone', arr('let x=a[0].r.b;'))
add('R26_A7_then_s', arr('let r=a[0].r.b; let s=a[0].s.b;'))
add('R26_A10_if_read', arr('let mut x=0i64; if a[0].r.b > 0 { x=p.b; }'))
add('R26_A10b_normal_field', arr('let x=a[0].k + p.b;'))
add('R26_A8_then_s_kept', arr('let r=a[0].r.b; let x=p.b; let s=a[0].s.b;'))
add('R26_A9_root_first_kept', arr('let x=p.b + a[0].r.b;'))
add('R26_A11_while_read_kept', arr('while a[0].r.b > 0 { let x=p.b; }'))
add('IR79_X1_bump_p_b', arr('let vv=a[0].r.bump(p.b);'))
add('IR79_X2_bump_q_b', arr('let vv=a[0].r.bump(q.b);'))
add('IR79_X5_add_mut_p', arr('let vv=a[0].r.add_mut(&mut p);'))
add('IR79_X6_add_mut_q', arr('let vv=a[0].r.add_mut(&mut q);'))
add('IR79_X7_bump_p_a', arr('let vv=a[0].r.bump(p.a);'))
add('IR79_X3_bump_self', arr('let vv=a[0].r.bump(a[0].r.b+1);'))
add('IR79_X4_add_mut_s', arr('let vv=a[0].r.add_mut(&mut *a[0].s);'))
add('IR79_Z1_bump0', arr('let vv=a[0].r.bump0();'))
add('IR79_Z2_bump0_p_b', arr('let vv=a[0].r.bump0(); let x=p.b;'))
add('IR79_Z3_bump_const', arr('let vv=a[0].r.bump(1);'))
add('IR79_Z4_bump_local', arr('let z1=9; let vv=a[0].r.bump(z1);'))
add('IR79_Z5_struct_receiver', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut w=W24{r:&mut p,s:&mut q,k:7}; let vv=w.r.bump(1); }\n')
add('IR79_Z6_struct_receiver_orig', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut w=W24{r:&mut p,s:&mut q,k:7}; let vv=w.r.bump(p.b); }\n')
tmp = r'C:\Users\20823\AppData\Local\Temp\r26-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in C.items():
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:34s} rc={r.returncode} {','.join(codes) or '-'} {first[:45]}")
open(r'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-b8-r26-rust-results.json', 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
