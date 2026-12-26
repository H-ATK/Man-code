import os, subprocess, re, json
D = r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b8-r22-rust-cases'; os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct Pair { a: i64, b: i64 }
struct W22<'a> { r: &'a mut Pair, s: &'a mut Pair }
fn f(a: i64, b: i64) -> i64 { a + b }
'''
C = {}
def add(n, s): C[n] = s
def mk(body): return 'fn main(){ let mut p=Pair{a:1,b:2}; let mut q=Pair{a:3,b:4}; let mut w=W22{r:&mut p,s:&mut q}; ' + body + ' }\n'
add('R22_S6_rhs_p_root_allow', mk('let x=w.r.b + p.b;'))
add('R22_S6d_rhs_q_root_allow', mk('let x=w.r.b + q.b;'))
add('R22_S6e_self_rhs_allow', mk('let x=w.r.b + w.r.b;'))
add('R22_S6b_other_field_allow', mk('let x=w.r.b + w.s.b;'))
add('R22_S6g_w_used_later_s_kept', mk('let x=w.r.b + p.b; let y=w.s.b;'))
add('R22_S6h_w_used_later_r_kept', mk('let x=w.r.b + p.b; let y=w.r.a;'))
add('R22_R1_root_first_kept', mk('let x=p.b + w.r.b;'))
add('R22_R2_q_then_s_use_kept', mk('let x=w.r.b + q.b; let y=w.s.b;'))
add('R22_C1_call_arg_rust_allow', mk('let x=f(w.r.b, p.b);'))
add('R22_C2_tuple_rust_allow', mk('let t=(w.r.b, p.b);'))
add('R22_C3_array_rust_allow', mk('let a=[w.r.b, p.b];'))
add('R22_C4_assign_binary_allow', mk('let mut z=0i64; z=w.r.b + p.b;'))
tmp = r'C:\Users\20823\AppData\Local\Temp\r22-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in C.items():
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:36s} rc={r.returncode} {','.join(codes) or '-'} {first[:55]}")
open(r'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-b8-r22-rust-results.json', 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
