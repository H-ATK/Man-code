import os, subprocess, re, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r38-rust-cases'); os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P128 { a: i64, b: i64 }
struct Wn128<'a> { r: &'a mut P128, s: &'a mut P128 }
struct W2128<'a> { inner: Wn128<'a>, r: &'a mut P128, s: &'a mut P128 }
struct SA128<'a> { arr: [W2128<'a>; 2], w: W2128<'a> }
fn take_w2(x: W2128) -> i64 { x.inner.r.a }
'''
def main(body):
    roots=''.join(f'let mut r{i}=P128{{a:{i*10},b:{i*10+1}}}; ' for i in range(1,14))
    pre='let mut p16=P128{a:33,b:34}; let mut q16=P128{a:35,b:36}; let mut sa=SA128{arr:[W2128{inner:Wn128{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2128{inner:Wn128{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2128{inner:Wn128{r:&mut p16,s:&mut q16},r:&mut r11,s:&mut r12}}; '
    return H + 'fn main(){'+roots+pre+body+'}\n'
F='let f=|| -> i64 { take_w2(sa.w) }; '
G='let g=|| -> i64 { f() }; '
C = [
 ('B9R38_K1_g_twice', F+G+'let z1=g(); let z2=g();'),
 ('B9R38_K2_g_twice_b', F+G+'let z1=g(); let z2=g();'),
 ('B9R38_K5_h_twice', F+G+'let h=g; let z1=g(); let z2=h();'),
 ('B9R38_K8_three_levels', F+G+'let h=|| -> i64 { g() }; let z1=h(); let z2=h();'),
 ('B9R38_K10_let_x_f', F+'let g=|| -> i64 { let x=f; x() }; let z1=g(); let z2=g();'),
 ('B9R38_K6_f_then_g', F+G+'let z1=f(); let z2=g();'),
 ('B9R38_K7_g_then_f', F+G+'let z1=g(); let z2=f();'),
 ('B9R38_K12_mix', F+G+'let z1=g(); let z2=g(); let z3=f();'),
 ('B9R38_K3_g_once', F+G+'let z=g();'),
 ('B9R38_K4_h_move', F+G+'let h=g; let z=h();'),
 ('B9R38_K9_readonly_nested', 'let f=|| -> i64 { sa.w.inner.r.a }; '+G+'let z1=g(); let z2=g();'),
]
tmp = os.path.join(os.environ['TEMP'], 'r38-rust-build'); os.makedirs(tmp, exist_ok=True)
out = {}
for n, body in C:
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(main(body))
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:40s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(os.path.join(R, 'docs', 'l9.5', 'verify-b9-r38-rust-results.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
