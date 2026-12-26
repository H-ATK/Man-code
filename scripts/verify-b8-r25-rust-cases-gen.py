import os, subprocess, re, json
D = r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b8-r25-rust-cases'; os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn bump0(&mut self) -> i64 { self.a }
    fn add_mut(&mut self, o: &mut P21) -> i64 { self.a += o.a; self.a }
}
struct W24<'a> { r: &'a mut P21, s: &'a mut P21, k: i64 }
struct Pair { a: i64, b: i64 }
struct W22<'a> { r: &'a mut Pair, s: &'a mut Pair }
'''
C = {}
def add(n, s): C[n] = s
def xc(body):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); ' + body + ' }\n'
add('R25_X1_bump_p_b', xc('let vv=v[0].r.bump(p.b);'))
add('R25_X2_bump_q_b', xc('let vv=v[0].r.bump(q.b);'))
add('R25_X3_bump_self', xc('let vv=v[0].r.bump(v[0].r.b+1);'))
add('R25_X4_add_mut_s', xc('let vv=v[0].r.add_mut(&mut *v[0].s);'))
add('R25_X5_add_mut_p', xc('let vv=v[0].r.add_mut(&mut p);'))
add('R25_X6_add_mut_q', xc('let vv=v[0].r.add_mut(&mut q);'))
add('R25_X7_bump_p_a', xc('let vv=v[0].r.bump(p.a);'))
add('R25_X8_then_s', xc('let vv=v[0].r.bump(p.b); let yy=v[0].s.b;'))
add('R25_Z1_bump0', xc('let vv=v[0].r.bump0();'))
add('R25_Z2_bump0_p_b', xc('let vv=v[0].r.bump0(); let x=p.b;'))
add('R25_Z7_bump0_s', xc('let vv=v[0].r.bump0(); let y=v[0].s.b;'))
add('R25_Z8_bump0_p_assign', xc('let vv=v[0].r.bump0(); p.b=5;'))
add('R25_Z9_bump0_plus_p', xc('let x=v[0].r.bump0()+p.b;'))
add('R25_Z10_bump0_plus_q', xc('let x=v[0].r.bump0()+q.b;'))
add('R25_Z3_bump_const', xc('let vv=v[0].r.bump(1);'))
add('R25_Z4_bump_local', xc('let z1=9; let vv=v[0].r.bump(z1);'))
add('R25_Z5_struct_receiver', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut w=W24{r:&mut p,s:&mut q,k:7}; let vv=w.r.bump(1); }\n')
add('R25_Z6_struct_receiver_orig', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut w=W24{r:&mut p,s:&mut q,k:7}; let vv=w.r.bump(p.b); }\n')
add('R25_Z11_nested_arg', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut inner:Vec<W24>=Vec::new(); inner.push(W24{r:&mut p,s:&mut q,k:7}); let mut vv:Vec<Vec<W24>>=Vec::new(); vv.push(inner); let x=vv[0][0].r.bump(p.b); }\n')
add('R25_Z12_nested_bump0', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut inner:Vec<W24>=Vec::new(); inner.push(W24{r:&mut p,s:&mut q,k:7}); let mut vv:Vec<Vec<W24>>=Vec::new(); vv.push(inner); let x=vv[0][0].r.bump0(); }\n')
def w22(body):
    return 'fn main() { let mut p=Pair{a:1,b:2}; let mut q=Pair{a:3,b:4}; let mut w=W22{r:&mut p,s:&mut q}; ' + body + ' }\n'
add('R25_W1_loop_read', w22('let mut i=0i64; while w.r.b > 0 && i < 1 { let x=p.b; i=i+1; }'))
add('R25_W2_loop_read_then_s', w22('let mut i=0i64; while w.r.b > 0 && i < 1 { let x=p.b; i=i+1; } let y=w.r.a;'))
add('R25_B4_loop_read_q', w22('while w.r.b > 0 { let x=q.b; }'))
add('R25_D5_read', w22('let mut j=0i64; while w.r.b > 0 && j < 1 { let x=q.b; j=j+1; }'))
add('R25_D5_ignore', w22('let mut i=0i64; while w.r.b > 0 && i < 1 { let _=p.b; i=i+1; }'))
tmp = r'C:\Users\20823\AppData\Local\Temp\r25-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in C.items():
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:34s} rc={r.returncode} {','.join(codes) or '-'} {first[:50]}")
open(r'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-b8-r25-rust-results.json', 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
