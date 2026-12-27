import os, subprocess, re, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r34-fn-rust-cases'); os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P125 { a: i64, b: i64 }
impl P125 { fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a } }
struct Wn125<'a> { r: &'a mut P125, s: &'a mut P125 }
struct W2125<'a> { inner: Wn125<'a>, r: &'a mut P125, s: &'a mut P125 }
struct O2125<'a> { w: W2125<'a> }
struct SA125<'a> { arr: [W2125<'a>; 2], w: W2125<'a> }
fn take_w2(x: W2125) -> i64 { x.inner.r.a }
fn take_wn(x: Wn125) -> i64 { x.r.a }
fn take_o2(x: O2125) -> i64 { x.w.inner.r.a }
'''
def main(body):
    roots = ''.join(f'let mut r{i}=P125{{a:{i*10},b:{i*10+1}}}; ' for i in range(1, 41))
    pre = 'let mut sa=SA125{arr:[W2125{inner:Wn125{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2125{inner:Wn125{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2125{inner:Wn125{r:&mut r9,s:&mut r10},r:&mut r11,s:&mut r12}}; '
    return H + 'fn main(){' + roots + pre + body + '}\n'
LA = 'let la:[W2125;2]=[W2125{inner:Wn125{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20},W2125{inner:Wn125{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}]; '
C = [
 ('B9R34FN_closure_ret_take_wn', 'let f=|| -> i64 { return take_wn(sa.arr[0].inner) }; let z=f();', ''),
 ('B9R34FN_closure_ret_take_w2', 'let f=|| -> i64 { return take_w2(sa.arr[0]) }; let z=f();', ''),
 ('B9R34FN_closure_local_take_wn', 'let f=|| -> i64 { let z:i64=take_wn(sa.arr[0].inner); return z }; let z2=f();', ''),
 ('B9R34FN_closure_if', 'let f=|| -> i64 { if take_wn(sa.arr[0].inner)>0i64 { return 1i64 } return 0i64 }; let z=f();', ''),
 ('B9R34FN_closure_format', 'let f=|| -> i64 { let _s=format!("{}", take_wn(sa.arr[0].inner)); return 0i64 }; let z=f();', ''),
 ('B9R34FN_closure_o2', 'let f=|| -> i64 { return take_o2(O2125{w:sa.arr[0]}) }; let z=f();', ''),
 ('B9R34FN_closure_tuple', 'let f=|| -> i64 { let t:(Wn125,i64)=(sa.arr[0].inner,1i64); return t.0.r.a }; let z=f();', ''),
 ('B9R34FN_closure_la', LA + 'let f=|| -> i64 { return take_w2(la[0]) }; let z=f();', ''),
 ('B9R34FN_closure_after_move', 'sa.arr[0]=sa.w; let f=|| -> i64 { return take_w2(sa.arr[0]) }; let z=f();', ''),
 ('B9R34FN_closure_bind_wn', 'let f=|| -> i64 { let h:Wn125=sa.arr[0].inner; return h.r.a }; let z=f();', ''),
 ('B9R34FN_nested_closure', 'let f=|| -> i64 { let g=|| -> i64 { return take_w2(sa.arr[0]) }; return g() }; let z=f();', ''),
 ('B9R34FN_closure_normal_read_ok', 'let f=|| -> i64 { return sa.arr[0].inner.r.a }; let z=f();', ''),
 ('B9R34FN_closure_target_after_move_ok', 'sa.arr[0]=sa.w; let f=|| -> i64 { return sa.arr[0].inner.r.a }; let z=f();', ''),
 ('B9R34FN_closure_format_after_move_ok', 'sa.arr[0]=sa.w; let f=|| -> i64 { let _s=format!("{}", sa.arr[0].inner.r.a); return 0i64 }; let z=f();', ''),
 ('B9R34FN_outside_elem_arg_rej', 'let z=take_wn(sa.arr[0].inner);', ''),
 ('B9R34FN_closure_source_after_move_rej', 'sa.arr[0]=sa.w; let f=|| -> i64 { return sa.w.inner.r.a }; let z=f();', ''),
 ('B9R34FN_closure_bind_w2_after_move_rej', 'sa.arr[0]=sa.w; let f=|| -> i64 { let x:W2125=sa.arr[0]; return x.inner.r.a }; let z=f();', ''),
 ('B9R34FN_closure_capture_then_move_rej', 'let f=|| -> i64 { return sa.arr[0].inner.r.a }; sa.arr[0]=sa.w; let z=f();', ''),
 ('B9R34FN_vec_get_index_read_ok', 'let mut vv:Vec<SA125>=Vec::new(); let s1=SA125{arr:[W2125{inner:Wn125{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20},W2125{inner:Wn125{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}],w:W2125{inner:Wn125{r:&mut r25,s:&mut r26},r:&mut r27,s:&mut r28}}; vv.push(s1); let z:i64=vv[0].arr[0].inner.r.a;', ''),
 ('B9R34FN_closure_target_and_source_rej', 'sa.arr[0]=sa.w; let f=|| -> i64 { let a:i64=sa.arr[0].inner.r.a; let b:i64=sa.w.inner.r.a; return a+b }; let z=f();', ''),
]
tmp = os.path.join(os.environ['TEMP'], 'r34fn-rust-build'); os.makedirs(tmp, exist_ok=True)
out = {}
for n, body, ex in C:
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(main(body))
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:44s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(os.path.join(R, 'docs', 'l9.5', 'verify-b9-r34-fn-rust-results.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
