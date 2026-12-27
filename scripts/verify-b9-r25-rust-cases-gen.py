import os, subprocess, re, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r25-rust-cases'); os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P117 { a: i64, b: i64 }
impl P117 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
}
struct Wn117<'a> { r: &'a mut P117, s: &'a mut P117 }
struct W2117<'a> { inner: Wn117<'a>, r: &'a mut P117, s: &'a mut P117 }
struct O2117<'a> { w: W2117<'a> }
struct SA117<'a> { arr: [W2117<'a>; 2], w: W2117<'a> }
fn take_w2(x: W2117) -> i64 { x.inner.r.a }
fn take_wn(x: Wn117) -> i64 { x.r.a }
fn vget(v: &mut Vec<i64>) -> i64 { v[0] }
fn vset(v: &mut Vec<i64>, x: i64) { v[0] = x }
'''
def main(body, extra=''):
    roots = ''.join(f'let mut r{i}=P117{{a:{i*10},b:{i*10+1}}}; ' for i in range(1, 41))
    pre = 'let c=1i64; '
    sa = 'let mut sa=SA117{arr:[W2117{inner:Wn117{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2117{inner:Wn117{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2117{inner:Wn117{r:&mut r9,s:&mut r10},r:&mut r11,s:&mut r12}}; '
    o = 'let mut o=O2117{w:W2117{inner:Wn117{r:&mut r13,s:&mut r14},r:&mut r15,s:&mut r16}}; '
    return H + extra + 'fn main(){' + roots + pre + sa + o + body + '}\n'
W2 = 'let w2=W2117{inner:Wn117{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}; '
W2M = 'let mut w2=W2117{inner:Wn117{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}; '
C = [
 ('B9R25_vec_push_reuse', 'let mut vv:Vec<W2117>=Vec::new(); ' + W2 + 'vv.push(w2); let z=w2.inner.r.bump(1);', ''),
 ('B9R25_vec_set_reuse', 'let mut vv:Vec<W2117>=Vec::new(); let w1=W2117{inner:Wn117{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}; vv.push(w1); ' + W2 + 'vv[0]=w2; let y=w2.inner.r.a;', ''),
 ('B9R25_field_partial_ok', 'let h:Wn117=sa.w.inner; let z=h.r.bump(1);', ''),
 ('B9R25_field_w2_ok', 'let h:W2117=sa.w; let z=h.inner.r.bump(1);', ''),
 ('B9R25_local_field_sibling_ok', W2 + 'let h:Wn117=w2.inner; let z=w2.r.bump(1); let y=h.r.a;', ''),
 ('B9R25_tuple_sibling_ok', 'let t:(Wn117,i64)=(Wn117{r:&mut r21,s:&mut r22},5i64); let h:Wn117=t.0; let z=t.1; let y=h.r.a;', ''),
 ('B9R25_p35d_a_branch_field', 'let mut zz=0i64; if c==1i64 { sa.arr[0]=sa.w; } else { zz=sa.w.inner.r.bump(1); }', ''),
 ('B9R25_p35d_b_both_move', 'if c==1i64 { sa.arr[0]=sa.w; } else { sa.arr[0]=sa.w; }', ''),
 ('B9R25_p35d_c_field_reinit', 'sa.arr[0]=sa.w; sa.w=W2117{inner:Wn117{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}; let z=sa.w.inner.r.bump(1);', ''),
 ('B9R25_field_source_reuse_rej', 'let h:Wn117=sa.w.inner; let z=h.r.a; let y=sa.w.inner.r.bump(1);', ''),
 ('B9R25_w2_source_reuse_rej', 'let h:W2117=sa.w; let z=h.inner.r.a; let y=sa.w.inner.r.bump(1);', ''),
 ('B9R25_local_field_reuse_rej', W2 + 'let h:Wn117=w2.inner; let z=h.r.a; let y=w2.inner.r.bump(1);', ''),
 ('B9R25_tuple_reuse_rej', 'let t:(Wn117,i64)=(Wn117{r:&mut r21,s:&mut r22},5i64); let h:Wn117=t.0; let z=t.0.r.bump(1); let y=h.r.a;', ''),
 ('B9R25_branch_move_join_rej', 'if c==1i64 { sa.arr[0]=sa.w; } let z=sa.w.inner.r.bump(1);', ''),
 ('B9R25_subfield_write_rej', 'sa.arr[0]=sa.w; sa.w.inner.r.a=9i64;', ''),
 ('B9R25_deref_move_rej', W2M + 'let r:&mut W2117=&mut w2; let h:W2117=*r; let z=h.inner.r.a;', ''),
 ('B9R25_elem_local_move_rej', 'let h:Wn117=sa.arr[0].inner; let z=h.r.a;', ''),
 ('B9R25_cross_local_reuse_rej', 'let mut sb=SA117{arr:[W2117{inner:Wn117{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24},W2117{inner:Wn117{r:&mut r25,s:&mut r26},r:&mut r27,s:&mut r28}],w:W2117{inner:Wn117{r:&mut r29,s:&mut r30},r:&mut r31,s:&mut r32}}; sa.arr[0]=sb.w; let z=sa.arr[0].inner.r.bump(1); let y=sb.w.inner.r.bump(1);', ''),
 ('B9R25_r21_arg_field_fp', 'let z=take_wn(sa.w.inner);', ''),
 ('B9R25_r21_arg_elem_rej', 'let z=take_wn(sa.arr[0].inner);', ''),
 ('B9R25_vec_push_legal_ok', 'let mut vv:Vec<W2117>=Vec::new(); ' + W2 + 'vv.push(w2);', ''),
 ('B9R25_vec_set_legal_ok', 'let mut vv:Vec<W2117>=Vec::new(); let w1=W2117{inner:Wn117{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}; vv.push(w1); ' + W2 + 'vv[0]=w2;', ''),
 ('B9R25_C_target_use_ok', 'sa.arr[0]=sa.w; let z=sa.arr[0].inner.r.bump(1);', ''),
 ('B9R25_C_target_sibling_ok', 'sa.arr[0]=sa.w; let z=sa.arr[0].inner.r.a; let y=sa.arr[1].inner.r.bump(1);', ''),
 ('B9R25_field_target_sibling_ok', 'o.w=sa.w; let z=o.w.inner.r.a; let y=sa.arr[0].inner.r.bump(1);', ''),
 ('B9R25_branch_excl_local_ok', W2 + 'let mut zz=0i64; if c==1i64 { let h:W2117=w2; zz=h.inner.r.a; } else { zz=w2.inner.r.bump(1); }', ''),
 ('B9R25_branch_move_only_ok', W2 + 'let mut zz=0i64; if c==1i64 { let h:W2117=w2; zz=h.inner.r.a; } else { zz=0i64; }', ''),
 ('B9R25_sort_heap_proxy_ok', 'let mut v:Vec<i64>=Vec::new(); v.push(1i64); v.push(2i64); let z=vget(&mut v); vset(&mut v,3i64);', ''),
 ('B9R25_legal_call_move_ok', W2 + 'let z=take_w2(w2);', ''),
 ('B9R25_entry_reinit_ok', W2M + 'let h:W2117=w2; w2=W2117{inner:Wn117{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}; let z=w2.inner.r.bump(1);', ''),
]
tmp = os.path.join(os.environ['TEMP'], 'r25-rust-build'); os.makedirs(tmp, exist_ok=True)
out = {}
for n, body, ex in C:
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(main(body, ex))
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:46s} rc={r.returncode} {','.join(codes) or '-'} {first[:36]}")
open(os.path.join(R, 'docs', 'l9.5', 'verify-b9-r25-rust-results.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
