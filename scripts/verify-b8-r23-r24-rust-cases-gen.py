import os, subprocess, re, json
D = r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b8-r23-r24-rust-cases'; os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct Pair { a: i64, b: i64 }
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn add_mut(&mut self, o: &mut P21) -> i64 { self.a += o.a; self.a }
}
struct W24<'a> { r: &'a mut P21, s: &'a mut P21, k: i64 }
struct W23<'a> { r: &'a mut Pair, s: &'a mut Pair }
struct W22<'a> { r: &'a mut Pair, s: &'a mut Pair }
fn f23(a: i64, b: i64) -> i64 { a + b }
'''
C = {}
def add(n, s): C[n] = s
def w23(body):
    return 'fn main() { let mut p=Pair{a:1,b:2}; let mut q=Pair{a:3,b:4}; let mut w=W23{r:&mut p,s:&mut q}; ' + body + ' }\n'
add('R23_C1_call_p', w23('let x=f23(w.r.b, p.b);'))
add('R23_C2_tuple_p', w23('let t=(w.r.b, p.b);'))
add('R23_C3_array_p', w23('let a=[w.r.b, p.b];'))
add('R23_C6_call_q', w23('let x=f23(w.r.b, q.b);'))
add('R23_C7_call_s', w23('let x=f23(w.r.b, w.s.b);'))
add('R23_C10_tuple_s', w23('let t=(w.r.b, w.s.b);'))
add('R23_C8_call_then_s_kept', w23('let x=f23(w.r.b, p.b); let y=w.s.b;'))
add('R23_C9_call_root_first_kept', w23('let x=f23(p.b, w.r.b);'))
add('R23_C11_tuple_root_first_kept', w23('let t=(p.b, w.r.b);'))
add('R23_C12_array_then_s_kept', w23('let a=[w.r.b, p.b]; let y=w.s.b;'))
def w24(body, pre='let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); '):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; ' + pre + body + ' }\n'
add('R24_V1_r_plus_p', w24('let x=v[0].r.b + p.b;'))
add('R24_V2_r_plus_q', w24('let x=v[0].r.b + q.b;'))
add('R24_V6_call_p', w24('let x=f23(v[0].r.b, p.b);'))
add('R24_V7_tuple_p', w24('let t=(v[0].r.b, p.b);'))
add('R24_V18_s_plus_q', w24('let x=v[0].s.b + q.b;'))
add('R24_Y1_k_plus_p', w24('let x=v[0].k + p.b;'))
add('R24_V4_then_s', w24('let x=v[0].r.b + p.b; let y=v[0].s.b;'))
add('R24_V8_root_first', w24('let x=p.b + v[0].r.b;'))
add('R24_V10_call_then_s', w24('let x=f23(v[0].r.b, p.b); let y=v[0].s.b;'))
add('R24_V12_call_root_first', w24('let x=f23(p.b, v[0].r.b);'))
add('R24_Y6_k_read_again', w24('let x=v[0].k + p.b; let y=v[0].k;'))
add('R24_V3_self_fields', w24('let x=v[0].r.b + v[0].s.b;'))
add('R24_V9_same_elem', w24('let x=v[0].r.b + v[0].r.a;'))
add('R24_V17_two_elems', w24('let x=v[0].r.b + v[1].r.b;', pre='let mut p2=P21{a:5,b:6}; let mut q2=P21{a:7,b:8}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); v.push(W24{r:&mut p2,s:&mut q2,k:8}); '))
def xc(body):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); ' + body + ' }\n'
add('IR78_X1_bump_p_b', xc('let vv=v[0].r.bump(p.b);'))
add('IR78_X2_bump_q_b', xc('let vv=v[0].r.bump(q.b);'))
add('IR78_X3_bump_self', xc('let vv=v[0].r.bump(v[0].r.b+1);'))
add('IR78_X4_add_mut_s', xc('let vv=v[0].r.add_mut(&mut *v[0].s);'))
add('IR78_X5_add_mut_p', xc('let vv=v[0].r.add_mut(&mut p);'))
add('IR78_X6_add_mut_q', xc('let vv=v[0].r.add_mut(&mut q);'))
add('IR78_X7_bump_p_a', xc('let vv=v[0].r.bump(p.a);'))
add('IR78_X8_then_s', xc('let vv=v[0].r.bump(p.b); let yy=v[0].s.b;'))
def w22(body):
    return 'fn main() { let mut p=Pair{a:1,b:2}; let mut q=Pair{a:3,b:4}; let mut w=W22{r:&mut p,s:&mut q}; ' + body + ' }\n'
add('R24W_W1_loop_cond_read_body_root', w22('let mut i=0i64; while w.r.b > 0 && i < 1 { let x=p.b; i=i+1; }'))
add('R24W_W2_loop_then_s', w22('let mut i=0i64; while w.r.b > 0 && i < 1 { let x=p.b; i=i+1; } let y=w.r.a;'))
add('R24W_B4_loop_body_q', w22('while w.r.b > 0 { let x=q.b; }'))
tmp = r'C:\Users\20823\AppData\Local\Temp\r23r24-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in C.items():
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:38s} rc={r.returncode} {','.join(codes) or '-'} {first[:50]}")
open(r'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-b8-r23-r24-rust-results.json', 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
