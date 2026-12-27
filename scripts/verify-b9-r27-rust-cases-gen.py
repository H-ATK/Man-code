import os, subprocess, re, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r27-rust-cases'); os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P119 { a: i64, b: i64 }
impl P119 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
}
struct Wn119<'a> { r: &'a mut P119, s: &'a mut P119 }
struct W2119<'a> { inner: Wn119<'a>, r: &'a mut P119, s: &'a mut P119 }
struct O2119<'a> { w: W2119<'a> }
struct SA119<'a> { arr: [W2119<'a>; 2], w: W2119<'a> }
fn take_w2(x: W2119) -> i64 { x.inner.r.a }
fn take_wn(x: Wn119) -> i64 { x.r.a }
fn take_two(x: W2119, y: W2119) -> i64 { x.inner.r.a + y.inner.r.a }
'''
def main(body, extra=''):
    roots = ''.join(f'let mut r{i}=P119{{a:{i*10},b:{i*10+1}}}; ' for i in range(1, 41))
    pre = 'let c=1i64; '
    sa = 'let mut sa=SA119{arr:[W2119{inner:Wn119{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2119{inner:Wn119{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2119{inner:Wn119{r:&mut r9,s:&mut r10},r:&mut r11,s:&mut r12}}; '
    return H + extra + 'fn main(){' + roots + pre + sa + body + '}\n'
W2 = 'let w2=W2119{inner:Wn119{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}; '
W1 = 'let w1=W2119{inner:Wn119{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}; '
C = [
 ('B9R27_vec_get_agg_ignored', 'let mut vv:Vec<W2119>=Vec::new(); ' + W1 + 'vv.push(w1); let w:W2119=vv[0];', ''),
 ('B9R27_vec_get_agg_used', 'let mut vv:Vec<W2119>=Vec::new(); ' + W1 + 'vv.push(w1); let w:W2119=vv[0]; let z=w.inner.r.a;', ''),
 ('B9R27_vec_get_wn', 'let mut vv:Vec<Wn119>=Vec::new(); let h1=Wn119{r:&mut r21,s:&mut r22}; vv.push(h1); let h:Wn119=vv[0]; let z=h.r.a;', ''),
 ('B9R27_take_vec_get', 'let mut vv:Vec<W2119>=Vec::new(); ' + W1 + 'vv.push(w1); let z=take_w2(vv[0]);', ''),
 ('B9R27_format_after_move', 'sa.arr[0]=sa.w; let _s=format!("{}", sa.w.inner.r.a);', ''),
 ('B9R27_format_after_arg', 'let z=take_wn(sa.w.inner); let _s=format!("{}", sa.w.inner.r.a);', ''),
 ('B9R27_format_normal_ok', 'let _s=format!("{}", sa.w.inner.r.a);', ''),
 ('B9R27_format_target_ok', 'sa.arr[0]=sa.w; let _s=format!("{}", sa.arr[0].inner.r.a);', ''),
 ('B9R27_format_sibling_ok', 'sa.arr[0]=sa.w; let _s=format!("{}", sa.arr[1].inner.r.a);', ''),
 ('B9R27_vec_get_i64_ok', 'let mut vv:Vec<i64>=Vec::new(); vv.push(1i64); let x:i64=vv[0];', ''),
 ('B9R27_vec_remove_agg_ok', 'let mut vv:Vec<W2119>=Vec::new(); ' + W1 + 'vv.push(w1); let w:W2119=vv.remove(0); let z=w.inner.r.a;', ''),
 ('B9R27_vec_pop_agg_ok', 'let mut vv:Vec<W2119>=Vec::new(); ' + W1 + 'vv.push(w1); let w:W2119=vv.pop().unwrap(); let z=w.inner.r.a;', ''),
 ('B9R27_vec_mut_i64_reborrow_ok', 'let mut q=5i64; let mut qr=&mut q; let mut vv:Vec<&mut i64>=Vec::new(); vv.push(&mut *qr); let x:&mut i64=&mut *vv[0]; *x=7i64;', ''),
 ('B9R27_vec_push_field_ok', 'let mut vv:Vec<W2119>=Vec::new(); vv.push(sa.w);', ''),
 ('B9R27_fp_vec_get_field_read', 'let mut vv:Vec<W2119>=Vec::new(); ' + W1 + 'vv.push(w1); let z:i64=vv[0].inner.r.a;', ''),
 ('B9R27_arg_elem_rej', 'let z=take_wn(sa.arr[0].inner);', ''),
 ('B9R27_tuple_same_rej', 'let tt:(W2119,W2119)=(sa.w, sa.w); let z=tt.0.inner.r.a;', ''),
 ('B9R27_subfield_write_rej', 'sa.arr[0]=sa.w; sa.w.inner.r.a=9i64;', ''),
 ('B9R27_take_two_same_rej', 'let z=take_two(sa.w, sa.w);', ''),
 ('B9R27_arg_field_partial_ok', 'let z=take_wn(sa.w.inner);', ''),
 ('B9R27_field_partial_ok', 'let h:Wn119=sa.w.inner; let z=h.r.bump(1);', ''),
 ('B9R27_agg_field_move_ok', 'let o2=O2119{w:sa.w}; let z=o2.w.inner.r.a;', ''),
 ('B9R27_arg_tuple_partial_ok', 'let t:(W2119,i64)=(W2119{inner:Wn119{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24},5i64); let z=take_w2(t.0); let y=z+t.1;', ''),
 ('B9R27_C_target_use_ok', 'sa.arr[0]=sa.w; let z=sa.arr[0].inner.r.bump(1);', ''),
 ('B9R27_branch_field_excl_ok', 'let mut zz=0i64; if c==1i64 { sa.arr[0]=sa.w; } else { zz=sa.w.inner.r.bump(1); }', ''),
 ('B9R27_vec_push_bare_ok', 'let mut vv:Vec<W2119>=Vec::new(); ' + W2 + 'vv.push(w2);', ''),
 ('B9R27_sort_heap_proxy_ok', 'let mut v:Vec<i64>=Vec::new(); v.push(1i64); v.push(2i64); let z=v[0]; v[0]=v[1];', ''),
 ('B9R27_tuple_sibling_ok', 'let t:(Wn119,i64)=(Wn119{r:&mut r21,s:&mut r22},5i64); let h:Wn119=t.0; let z=t.1; let y=h.r.a;', ''),
]
tmp = os.path.join(os.environ['TEMP'], 'r27-rust-build'); os.makedirs(tmp, exist_ok=True)
out = {}
for n, body, ex in C:
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(main(body, ex))
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:44s} rc={r.returncode} {','.join(codes) or '-'} {first[:36]}")
open(os.path.join(R, 'docs', 'l9.5', 'verify-b9-r27-rust-results.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
