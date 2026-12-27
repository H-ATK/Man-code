import os, subprocess, re, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r26-rust-cases'); os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P118 { a: i64, b: i64 }
impl P118 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
}
struct Wn118<'a> { r: &'a mut P118, s: &'a mut P118 }
struct W2118<'a> { inner: Wn118<'a>, r: &'a mut P118, s: &'a mut P118 }
struct O2118<'a> { w: W2118<'a> }
struct SA118<'a> { arr: [W2118<'a>; 2], w: W2118<'a> }
fn take_w2(x: W2118) -> i64 { x.inner.r.a }
fn take_wn(x: Wn118) -> i64 { x.r.a }
fn take_two(x: W2118, y: W2118) -> i64 { x.inner.r.a + y.inner.r.a }
fn vget(v: &mut Vec<i64>) -> i64 { v[0] }
fn vset(v: &mut Vec<i64>, x: i64) { v[0] = x }
'''
def main(body, extra=''):
    roots = ''.join(f'let mut r{i}=P118{{a:{i*10},b:{i*10+1}}}; ' for i in range(1, 41))
    pre = 'let c=1i64; '
    sa = 'let mut sa=SA118{arr:[W2118{inner:Wn118{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2118{inner:Wn118{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2118{inner:Wn118{r:&mut r9,s:&mut r10},r:&mut r11,s:&mut r12}}; '
    return H + extra + 'fn main(){' + roots + pre + sa + body + '}\n'
W2 = 'let w2=W2118{inner:Wn118{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}; '
W1 = 'let w1=W2118{inner:Wn118{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}; '
C = [
 ('B9R26_A_vec_push_field_reuse', 'let mut vv:Vec<W2118>=Vec::new(); vv.push(sa.w); let z=sa.w.inner.r.bump(1);', ''),
 ('B9R26_B_vec_push_inner_reuse', 'let mut vv:Vec<Wn118>=Vec::new(); vv.push(sa.w.inner); let z=sa.w.inner.r.bump(1);', ''),
 ('B9R26_C_vec_push_elem', 'let mut vv:Vec<W2118>=Vec::new(); vv.push(sa.arr[0]);', ''),
 ('B9R26_D_vec_set_field_reuse', 'let mut vv:Vec<W2118>=Vec::new(); ' + W1 + 'vv.push(w1); vv[0]=sa.w; let y=sa.w.inner.r.a;', ''),
 ('B9R26_E_vec_insert_field_reuse', 'let mut vv:Vec<W2118>=Vec::new(); ' + W1 + 'vv.push(w1); vv.insert(0,sa.w); let y=sa.w.inner.r.a;', ''),
 ('B9R26_vec_push_elem_inner', 'let mut vv:Vec<Wn118>=Vec::new(); vv.push(sa.arr[0].inner);', ''),
 ('B9R26_vec_push_deref', 'let mut vv:Vec<W2118>=Vec::new(); let mut w2=W2118{inner:Wn118{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}; let r:&mut W2118=&mut w2; vv.push(*r);', ''),
 ('B9R26_arg_field_partial_ok', 'let z=take_wn(sa.w.inner);', ''),
 ('B9R26_arg_field_w2_ok', 'let z=take_w2(sa.w);', ''),
 ('B9R26_agg_field_move_ok', 'let o2=O2118{w:sa.w}; let z=o2.w.inner.r.a;', ''),
 ('B9R26_arg_tuple_partial_ok', 'let t:(W2118,i64)=(W2118{inner:Wn118{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24},5i64); let z=take_w2(t.0); let y=z+t.1;', ''),
 ('B9R26_tuple_agg_field_move_ok', 'let tt:(W2118,i64)=(sa.w,5i64); let z=tt.0.inner.r.a; let y=z+tt.1;', ''),
 ('B9R26_local_field_arg_ok', W2 + 'let z=take_wn(w2.inner);', ''),
 ('B9R26_arg_field_reuse_rej', 'let z=take_wn(sa.w.inner); let y=sa.w.inner.r.bump(1);', ''),
 ('B9R26_take_two_same_rej', 'let z=take_two(sa.w, sa.w);', ''),
 ('B9R26_tuple_same_rej', 'let tt:(W2118,W2118)=(sa.w, sa.w); let z=tt.0.inner.r.a;', ''),
 ('B9R26_arg_elem_rej', 'let z=take_wn(sa.arr[0].inner);', ''),
 ('B9R26_agg_elem_rej', 'let o2=O2118{w:sa.arr[0]}; let z=o2.w.inner.r.a;', ''),
 ('B9R26_arg_deref_rej', 'let mut w2=W2118{inner:Wn118{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}; let r:&mut W2118=&mut w2; let z=take_w2(*r);', ''),
 ('B9R26_vec_push_field_ok', 'let mut vv:Vec<W2118>=Vec::new(); vv.push(sa.w);', ''),
 ('B9R26_vec_push_inner_ok', 'let mut vv:Vec<Wn118>=Vec::new(); vv.push(sa.w.inner);', ''),
 ('B9R26_vec_set_field_ok', 'let mut vv:Vec<W2118>=Vec::new(); ' + W1 + 'vv.push(w1); vv[0]=sa.w;', ''),
 ('B9R26_vec_insert_field_ok', 'let mut vv:Vec<W2118>=Vec::new(); ' + W1 + 'vv.push(w1); vv.insert(0,sa.w);', ''),
 ('B9R26_vec_push_bare_ok', 'let mut vv:Vec<W2118>=Vec::new(); ' + W2 + 'vv.push(w2);', ''),
 ('B9R26_C_target_use_ok', 'sa.arr[0]=sa.w; let z=sa.arr[0].inner.r.bump(1);', ''),
 ('B9R26_branch_field_excl_ok', 'let mut zz=0i64; if c==1i64 { sa.arr[0]=sa.w; } else { zz=sa.w.inner.r.bump(1); }', ''),
 ('B9R26_legal_call_bare_ok', W2 + 'let z=take_w2(w2);', ''),
 ('B9R26_sort_heap_proxy_ok', 'let mut v:Vec<i64>=Vec::new(); v.push(1i64); v.push(2i64); let z=vget(&mut v); vset(&mut v,3i64);', ''),
 ('B9R26_field_partial_ok', 'let h:Wn118=sa.w.inner; let z=h.r.bump(1);', ''),
 ('B9R26_tuple_sibling_ok', 'let t:(Wn118,i64)=(Wn118{r:&mut r21,s:&mut r22},5i64); let h:Wn118=t.0; let z=t.1; let y=h.r.a;', ''),
]
tmp = os.path.join(os.environ['TEMP'], 'r26-rust-build'); os.makedirs(tmp, exist_ok=True)
out = {}
for n, body, ex in C:
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(main(body, ex))
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:44s} rc={r.returncode} {','.join(codes) or '-'} {first[:36]}")
open(os.path.join(R, 'docs', 'l9.5', 'verify-b9-r26-rust-results.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
