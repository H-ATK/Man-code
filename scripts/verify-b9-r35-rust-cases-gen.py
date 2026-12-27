import os, subprocess, re, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r35-rust-cases'); os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P127 { a: i64, b: i64 }
impl P127 { fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a } }
struct Wn127<'a> { r: &'a mut P127, s: &'a mut P127 }
struct W2127<'a> { inner: Wn127<'a>, r: &'a mut P127, s: &'a mut P127 }
struct SA127<'a> { arr: [W2127<'a>; 2], w: W2127<'a> }
fn take_w2(x: W2127) -> i64 { x.inner.r.a }
fn take_wn(x: Wn127) -> i64 { x.r.a }
'''
def main(body):
    roots = ''.join(f'let mut r{i}=P127{{a:{i*10},b:{i*10+1}}}; ' for i in range(1, 41))
    pre = 'let mut sa=SA127{arr:[W2127{inner:Wn127{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2127{inner:Wn127{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2127{inner:Wn127{r:&mut r9,s:&mut r10},r:&mut r11,s:&mut r12}}; '
    return H + 'fn main(){' + roots + pre + body + '}\n'
C = [
 ('B9R35_G1_move_wn_then_use', 'let f=|| -> i64 { return take_wn(sa.w.inner) }; let z=f(); let t:i64=sa.w.inner.r.a;', ''),
 ('B9R35_G2_move_w_then_use', 'let f=|| -> i64 { return take_w2(sa.w) }; let z=f(); let t:i64=sa.w.inner.r.a;', ''),
 ('B9R35_A1_sibling_r_ok', 'let f=|| -> i64 { return take_wn(sa.w.inner) }; let z=f(); let t:i64=sa.w.r.a;', ''),
 ('B9R35_A2_arr_after_w_ok', 'let f=|| -> i64 { return take_w2(sa.w) }; let z=f(); let t:i64=sa.arr[0].inner.r.a;', ''),
 ('B9R35_A3_arr_after_wn_ok', 'let f=|| -> i64 { return take_wn(sa.w.inner) }; let z=f(); let t:i64=sa.arr[0].inner.r.a;', ''),
 ('B9R35_A4_sibling_before_call_ok', 'let f=|| -> i64 { return take_wn(sa.w.inner) }; let t:i64=sa.w.r.a; let z=f();', ''),
 ('B9R35_A5_read_read_ok', 'let f=|| -> i64 { let a:i64=sa.w.inner.r.a; return a }; let z=f(); let t:i64=sa.w.inner.r.a;', ''),
 ('B9R35_A6_H7_reassign_w_after_call', 'let f=|| -> i64 { return take_wn(sa.w.inner) }; let z=f(); sa.w=W2127{inner:Wn127{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20};', ''),
 ('B9R35_A7_H8_reassign_inner_after_call', 'let f=|| -> i64 { return take_wn(sa.w.inner) }; let z=f(); sa.w.inner=Wn127{r:&mut r17,s:&mut r18};', ''),
 ('B9R35_A8_closure_normal_ok', 'let f=|| -> i64 { return sa.w.inner.r.a }; let z=f();', ''),
 ('B9R35_A9_closure_target_ok', 'sa.arr[0]=sa.w; let f=|| -> i64 { return sa.arr[0].inner.r.a }; let z=f();', ''),
 ('B9R35_A10_vec_get_index_read_ok', 'let mut vv:Vec<SA127>=Vec::new(); let s1=SA127{arr:[W2127{inner:Wn127{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20},W2127{inner:Wn127{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}],w:W2127{inner:Wn127{r:&mut r25,s:&mut r26},r:&mut r27,s:&mut r28}}; vv.push(s1); let z:i64=vv[0].arr[0].inner.r.a;', ''),
 ('B9R35_K1_move_w_then_move_w_rej', 'let f=|| -> i64 { return take_w2(sa.w) }; let g:W2127=sa.w; let z=f(); let t:i64=g.inner.r.a;', ''),
 ('B9R35_K2_reassign_w_alive_rej', 'let f=|| -> i64 { return take_wn(sa.w.inner) }; sa.w=W2127{inner:Wn127{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}; let z=f();', ''),
 ('B9R35_K3_move_wn_alive_rej', 'let f=|| -> i64 { return take_wn(sa.w.inner) }; let h:Wn127=sa.w.inner; let z=f(); let t:i64=h.r.a;', ''),
 ('B9R35_K4_use_before_call_rej', 'let f=|| -> i64 { return take_wn(sa.w.inner) }; let t:i64=sa.w.inner.r.a; let z=f();', ''),
 ('B9R35_K5_A26_elem_ret_rej', 'let f=|| -> i64 { return take_wn(sa.arr[0].inner) }; let z=f();', ''),
 ('B9R35_K6_A26_take_w2_rej', 'let f=|| -> i64 { return take_w2(sa.arr[0]) }; let z=f();', ''),
 ('B9R35_K7_A26_nested_rej', 'let f=|| -> i64 { let g=|| -> i64 { return take_w2(sa.arr[0]) }; return g() }; let z=f();', ''),
 ('B9R35_K8_A26_la_rej', 'let la:[W2127;2]=[W2127{inner:Wn127{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20},W2127{inner:Wn127{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}]; let f=|| -> i64 { return take_w2(la[0]) }; let z=f();', ''),
]
tmp = os.path.join(os.environ['TEMP'], 'r35-rust-build'); os.makedirs(tmp, exist_ok=True)
out = {}
for n, body, ex in C:
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(main(body))
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:44s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(os.path.join(R, 'docs', 'l9.5', 'verify-b9-r35-rust-results.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
