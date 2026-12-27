import os, subprocess, re, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r39-fn-rust-cases'); os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P128 { a: i64, b: i64 }
struct Wn128<'a> { r: &'a mut P128, s: &'a mut P128 }
struct W2128<'a> { inner: Wn128<'a>, r: &'a mut P128, s: &'a mut P128 }
struct SA128<'a> { arr: [W2128<'a>; 2], w: W2128<'a> }
fn take_w2(x: W2128) -> i64 { x.inner.r.a }
'''
def main(body):
    roots=''.join(f'let mut r{i}=P128{{a:{i*10},b:{i*10+1}}}; ' for i in range(1,14))
    pre='let mut p16=P128{a:33,b:34}; let mut q16=P128{a:35,b:36}; let mut sa=SA128{arr:[W2128{inner:Wn128{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2128{inner:Wn128{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2128{inner:Wn128{r:&mut p16,s:&mut q16},r:&mut r11,s:&mut r12}}; let mut vv:Vec<W2128>=Vec::new(); '
    return H + 'fn main(){'+roots+pre+body+'}\n'
FP='let f=|| -> i64 { vv.push(sa.w); 1i64 }; '
C = [
 ('B9R39_FnA_push', FP+'let g=|| -> i64 { let a=f(); let b=f(); a+b }; let z=g();'),
 ('B9R39_FnA_take', 'let f=|| -> i64 { take_w2(sa.w) }; let g=|| -> i64 { let a=f(); let b=f(); a+b }; let z=g();'),
 ('B9R39_FnB_push', FP+'let g=|| -> i64 { f() }; let x=g; let h=|| -> i64 { x() }; let z1=h(); let z2=h();'),
 ('B9R39_FnB_three', 'let f=|| -> i64 { take_w2(sa.w) }; let g=|| -> i64 { f() }; let x=g; let y=x; let h=|| -> i64 { y() }; let z1=h(); let z2=h();'),
 ('B9R39_FnB_h_then_x', 'let f=|| -> i64 { take_w2(sa.w) }; let g=|| -> i64 { f() }; let x=g; let h=|| -> i64 { x() }; let z1=h(); let z2=x();'),
 ('B9R39_FnB_single', 'let f=|| -> i64 { take_w2(sa.w) }; let g=|| -> i64 { f() }; let x=g; let h=|| -> i64 { x() }; let z=h();'),
 ('B9R39_FnB_h_then_g', 'let f=|| -> i64 { take_w2(sa.w) }; let g=|| -> i64 { f() }; let h=|| -> i64 { g() }; let z1=h(); let z2=g();'),
 ('B9R39_FnB_alias_direct', 'let f=|| -> i64 { take_w2(sa.w) }; let x=f; let g=|| -> i64 { x() }; let z1=g(); let z2=g();'),
]
tmp = os.path.join(os.environ['TEMP'], 'r39fn-rust-build'); os.makedirs(tmp, exist_ok=True)
out = {}
for n, body in C:
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(main(body))
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:32s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(os.path.join(R, 'docs', 'l9.5', 'verify-b9-r39-fn-rust-results.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
