import os, subprocess, re, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r37-fn2-rust-cases'); os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P128 { a: i64, b: i64 }
impl P128 { fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a } }
struct Wn128<'a> { r: &'a mut P128, s: &'a mut P128 }
struct W2128<'a> { inner: Wn128<'a>, r: &'a mut P128, s: &'a mut P128 }
struct SA128<'a> { arr: [W2128<'a>; 2], w: W2128<'a> }
fn take_w2(x: W2128) -> i64 { x.inner.r.a }
'''
def main(body):
    roots = ''.join(f'let mut r{i}=P128{{a:{i*10},b:{i*10+1}}}; ' for i in range(1, 41))
    pre = 'let mut p16=P128{a:33,b:34}; let mut q16=P128{a:35,b:36}; let mut sa=SA128{arr:[W2128{inner:Wn128{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2128{inner:Wn128{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2128{inner:Wn128{r:&mut p16,s:&mut q16},r:&mut r11,s:&mut r12}}; let mut vv:Vec<W2128>=Vec::new(); '
    return H + 'fn main(){' + roots + pre + body + '}\n'
C = [
 ('B9R37FN2_rt_dc_push', 'let f=|| -> i64 { vv.push(sa.w); 0i64 }; f(); f(); let _s=format!("{} {}", vv[0].inner.r.a, vv[1].inner.r.a);'),
 ('B9R37FN2_rt_dc_copy', 'let f=|| -> i64 { vv.push(sa.w); 0i64 }; let g=f; f(); g();'),
 ('B9R37FN2_rt_single_push', 'let f=|| -> i64 { vv.push(sa.w); 0i64 }; f(); let _s=format!("{}", vv[0].inner.r.a);'),
 ('B9R37FN2_rt_move_single', 'let f=|| -> i64 { vv.push(sa.w); 0i64 }; let g=f; g();'),
 ('B9R37FN2_rt_readonly_twice', 'let f=|| -> i64 { sa.w.inner.r.a }; let z1=f(); let z2=f();'),
 ('B9R37FN2_rt_shared_arr_twice', 'let f=|| -> i64 { sa.arr[0].inner.r.a }; let z1=f(); let z2=f();'),
 ('B9R37FN2_rt_move_then_g', 'let f=|| -> i64 { take_w2(sa.w) }; let g=f; let z=g();'),
 ('B9R37FN2_rt_readonly_move', 'let f=|| -> i64 { sa.w.inner.r.a }; let g=f; let z=g();'),
 ('B9R37FN2_rt_two_closures_same', 'let f=|| -> i64 { take_w2(sa.w) }; let g=|| -> i64 { take_w2(sa.w) }; let z=f()+g();'),
 ('B9R37FN2_rt_body_double_move', 'let f=|| -> i64 { vv.push(sa.w); let h:W2128=sa.w; h.inner.r.a }; let z=f();'),
 ('B9R37FN2_rt_call_then_move', 'let f=|| -> i64 { take_w2(sa.w) }; let z=f(); let g=f; let z2=g();'),
 ('B9R37FN2_rt_move_then_call_old', 'let f=|| -> i64 { take_w2(sa.w) }; let g=f; let z=f();'),
 ('B9R37FN2_rt_copy_then_call_both', 'let f=|| -> i64 { take_w2(sa.w) }; let g=f; let z1=f(); let z2=g();'),
 ('B9R37FN2_rt_call_then_move_g', 'let f=|| -> i64 { take_w2(sa.w) }; let z=f(); let g=f; let z2=g();'),
]
tmp = os.path.join(os.environ['TEMP'], 'r37fn2-rust-build'); os.makedirs(tmp, exist_ok=True)
out = {}
for n, body in C:
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(main(body))
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:44s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(os.path.join(R, 'docs', 'l9.5', 'verify-b9-r37-fn2-rust-results.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
