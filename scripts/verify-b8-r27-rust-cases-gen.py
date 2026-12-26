import os, subprocess, re, json
D = r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b8-r27-rust-cases'; os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn bump0(&mut self) -> i64 { self.a }
    fn add_mut(&mut self, o: &mut P21) -> i64 { self.a += o.a; self.a }
}
struct W24<'a> { r: &'a mut P21, s: &'a mut P21, k: i64 }
struct OV { v: Vec<W24<'static>>, k: i64 }
struct OT { v: Vec<W24<'static>> }
struct OI { inner: OT }
fn f23(a: i64, b: i64) -> i64 { a + b }
'''
# NOTE: Rust lifetimes make Vec<W24> with p/q borrows tricky; use inline functions with W24<'a> instead.
H = '''#![allow(unused)]
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn bump0(&mut self) -> i64 { self.a }
    fn add_mut(&mut self, o: &mut P21) -> i64 { self.a += o.a; self.a }
}
struct W24<'a> { r: &'a mut P21, s: &'a mut P21, k: i64 }
struct OV<'a> { v: Vec<W24<'a>>, k: i64 }
struct OT<'a> { v: Vec<W24<'a>> }
struct OI<'a> { inner: OT<'a> }
fn f23(a: i64, b: i64) -> i64 { a + b }
'''
C = {}
def add(n, s): C[n] = s
def ov(body):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut o=OV{v:Vec::new(),k:5}; o.v.push(W24{r:&mut p,s:&mut q,k:7}); ' + body + ' }\n'
add('R27_P1_r_plus_p', ov('let x=o.v[0].r.b + p.b;'))
add('R27_P2_r_plus_q', ov('let x=o.v[0].r.b + q.b;'))
add('R27_P3_call', ov('let x=f23(o.v[0].r.b, p.b);'))
add('R27_P4_tuple', ov('let t=(o.v[0].r.b, p.b);'))
add('R27_P6_normal_field', ov('let x=o.v[0].k + p.b;'))
add('R27_P8_tuple_field_vec', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut t=(OT{v:Vec::new()},5); t.0.v.push(W24{r:&mut p,s:&mut q,k:7}); let x=t.0.v[0].r.b + p.b; }\n')
add('R27_P9_nested_field_vec', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut o=OI{inner:OT{v:Vec::new()}}; o.inner.v.push(W24{r:&mut p,s:&mut q,k:7}); let x=o.inner.v[0].r.b + p.b; }\n')
add('R27_P5_then_s_kept', ov('let x=o.v[0].r.b + p.b; let y=o.v[0].s.b;'))
add('R27_P7_root_first_kept', ov('let x=p.b + o.v[0].r.b;'))
add('R27_O5_p_bump_v_elem', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let x=p.bump(v[0].r.b); }\n')
add('R27_O6_p_bump_a_elem', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; let x=p.bump(a[0].r.b); }\n')
add('R27_O7_p_bump_w_r', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut w=W24{r:&mut p,s:&mut q,k:7}; let x=p.bump(w.r.b); }\n')
add('R27_O8_v_bump_w_s', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut w=W24{r:&mut p,s:&mut q,k:7}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let x=v[0].r.bump(w.s.b+1); }\n')
add('R27_O9_w_bump_v_s', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut w=W24{r:&mut p,s:&mut q,k:7}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let x=w.r.bump(v[0].s.b+1); }\n')
add('R27_A10_if_cond_read', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; let mut x=0i64; if a[0].r.b > 0 { x=p.b; } }\n')
add('R27_A10b_normal_field', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; let x=a[0].k + p.b; }\n')
add('R27_X3_v_bump_self', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let x=v[0].r.bump(v[0].r.b+1); }\n')
add('R27_X4_v_add_mut_s', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let x=v[0].r.add_mut(&mut *v[0].s); }\n')
add('R27_Z3_v_bump_const', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let x=v[0].r.bump(1); }\n')
add('R27_Z4_v_bump_local', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let z1=9; let x=v[0].r.bump(z1); }\n')
tmp = r'C:\Users\20823\AppData\Local\Temp\r27-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in C.items():
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:34s} rc={r.returncode} {','.join(codes) or '-'} {first[:45]}")
open(r'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-b8-r27-rust-results.json', 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
