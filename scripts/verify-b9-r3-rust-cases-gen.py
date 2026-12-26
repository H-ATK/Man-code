import os, subprocess, re, json
D = r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b9-r3-rust-cases'; os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn add_mut(&mut self, o: &mut P21) -> i64 { self.a += o.a; self.a }
}
struct W24<'a> { r: &'a mut P21, s: &'a mut P21, k: i64 }
fn f23(a: i64, b: i64) -> i64 { a + b }
'''
C = {}
def add(n, s): C[n] = s
def wsrc(body):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut w=W24{r:&mut p,s:&mut q,k:7}; ' + body + ' }\n'
add('B9R3_M4_for_binary_root', wsrc('let mut s=0i64; for i in 0..3 { s = s + w.r.b + p.b + i; }'))
add('B9R3_N4_for_let_binary_root', wsrc('let mut s=0i64; for i in 0..3 { let x = w.r.b + p.b; s = s + x + i; }'))
add('B9R3_N8_for_nested_if', wsrc('let mut s=0i64; for i in 0..3 { if w.r.b > 0 { s = s + w.r.b + p.b + i; } }'))
add('B9R3_P1_for_call_arg', wsrc('let mut s=0i64; for i in 0..3 { s = s + f23(w.r.b, p.b) + i; }'))
add('B9R3_P2_for_tuple', wsrc('let mut s=0i64; for i in 0..3 { let t = (w.r.b, p.b); s = s + t.0 + i; }'))
add('B9R3_P3_reborrow_local_for', wsrc('let mut s=0i64; let r=&mut *w.r; for i in 0..3 { s = s + r.b + p.b + i; }'))
add('B9R3_P4_for_other_root_q', wsrc('let mut s=0i64; for i in 0..3 { s = s + w.r.b + q.b + i; }'))
add('B9R3_M3_for_range_w_r_b_allow', wsrc('let mut s=0i64; for i in 0..w.r.b { s = s + p.b + i; }'))
add('B9R3_N2_while_body_read_break_allow', wsrc('let mut s=0i64; while w.r.b > 0 { let x = p.b; s = s + x; break; }'))
add('B9R3_N7_while_read_break_allow', wsrc('let mut s=0i64; while w.r.b > 0 { s = s + w.r.b + p.b; break; }'))
add('B9R3_P5_for_range_preheader_allow', wsrc('let mut s=0i64; for i in 0..(w.r.b + p.b) { s = s + i; }'))
add('B9R3_N3_let_then_root_kept', wsrc('let mut s=0i64; for i in 0..3 { let x = w.r.b; s = s + x + p.b + i; }'))
add('B9R3_N5_root_first_kept', wsrc('let mut s=0i64; for i in 0..3 { s = s + p.b + w.r.b + i; }'))
add('B9R3_N6_then_w_r_a_kept', wsrc('let mut s=0i64; for i in 0..3 { let x = w.r.b + p.b; let y = w.r.a; s = s + x + y + i; }'))
add('B9R3_S7_regression', wsrc('let r=&mut *w.r; let r2=&mut *r; let x=r2.b + p.b;'))
add('B9R3_Arr_X3_fp_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; let x=a[0].r.bump(a[0].r.b+1); }\n')
add('B9R3_Arr_X4_fp_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; let x=a[0].r.add_mut(&mut *a[0].s); }\n')
add('B9R3_Vec_X3_nonfp_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let x=v[0].r.bump(v[0].r.b+1); }\n')
add('B9R3_Vec_X4_nonfp_kept', 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); let x=v[0].r.add_mut(&mut *v[0].s); }\n')
tmp = r'C:\Users\20823\AppData\Local\Temp\r3-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in C.items():
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:34s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(r'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-b9-r3-rust-results.json', 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
