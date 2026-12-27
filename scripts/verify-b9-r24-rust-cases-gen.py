import os, subprocess, re, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r24-rust-cases'); os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P116 { a: i64, b: i64 }
impl P116 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
}
struct Wn116<'a> { r: &'a mut P116, s: &'a mut P116 }
struct W2116<'a> { inner: Wn116<'a>, r: &'a mut P116, s: &'a mut P116 }
struct O2116<'a> { w: W2116<'a> }
struct OW116<'a> { w: Wn116<'a> }
struct SA116<'a> { arr: [W2116<'a>; 2], w: W2116<'a> }
fn take_w2(x: W2116) -> i64 { x.inner.r.a }
fn vget(v: &mut Vec<i64>) -> i64 { v[0] }
fn vset(v: &mut Vec<i64>, x: i64) { v[0] = x }
'''
def main(body, extra=''):
    roots = ''.join(f'let mut r{i}=P116{{a:{i*10},b:{i*10+1}}}; ' for i in range(1, 41))
    pre = 'let c=1i64; '
    sa = 'let mut sa=SA116{arr:[W2116{inner:Wn116{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2116{inner:Wn116{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2116{inner:Wn116{r:&mut r9,s:&mut r10},r:&mut r11,s:&mut r12}}; '
    o = 'let mut o=O2116{w:W2116{inner:Wn116{r:&mut r13,s:&mut r14},r:&mut r15,s:&mut r16}}; '
    return H + extra + 'fn main(){' + roots + pre + sa + o + body + '}\n'
W2 = 'let w2=W2116{inner:Wn116{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}; '
W2M = 'let mut w2=W2116{inner:Wn116{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}; '
SB = 'let mut sb=SA116{arr:[W2116{inner:Wn116{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24},W2116{inner:Wn116{r:&mut r25,s:&mut r26},r:&mut r27,s:&mut r28}],w:W2116{inner:Wn116{r:&mut r29,s:&mut r30},r:&mut r39,s:&mut r40}}; '
C = [
 ('B9R24_C_same_local_reuse', 'sa.arr[0]=sa.w; let z=sa.w.inner.r.bump(1);', ''),
 ('B9R24_C_target_then_reuse', 'sa.arr[0]=sa.w; let z=sa.arr[0].inner.r.a; let y=sa.w.inner.r.bump(1);', ''),
 ('B9R24_C_read', 'sa.arr[0]=sa.w; let z=sa.w.inner.r.a;', ''),
 ('B9R24_C_field_target_reuse', 'o.w=sa.w; let z=o.w.inner.r.a; let y=sa.w.inner.r.a;', ''),
 ('B9R24_cfg_branch_excl_then', W2 + 'let mut zz=0i64; if c==1i64 { let h:W2116=w2; zz=h.inner.r.a; } else { zz=w2.inner.r.bump(1); }', ''),
 ('B9R24_cfg_branch_excl_else', W2 + 'let mut zz=0i64; if c==1i64 { zz=w2.inner.r.a; } else { let h:W2116=w2; zz=h.inner.r.a; }', ''),
 ('B9R24_cfg_both_reinit', W2M + 'let h:W2116=w2; if c==1i64 { w2=W2116{inner:Wn116{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}; } else { w2=W2116{inner:Wn116{r:&mut r25,s:&mut r26},r:&mut r27,s:&mut r28}; } let z=w2.inner.r.bump(1);', ''),
 ('B9R24_cfg_join_reinit', W2M + 'let h:W2116=w2; if c==1i64 { } w2=W2116{inner:Wn116{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}; let z=w2.inner.r.bump(1);', ''),
 ('B9R24_cfg_loop_reinit', W2M + 'let h:W2116=w2; loop { w2=W2116{inner:Wn116{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}; break; } let z=w2.inner.r.bump(1);', ''),
 ('B9R24_cfg_call_excl', W2 + 'let mut zz=0i64; if c==1i64 { zz=take_w2(w2); } else { zz=w2.inner.r.a; }', ''),
 ('B9R24_cfg_both_move', W2 + 'let mut zz=0i64; if c==1i64 { let h:W2116=w2; zz=h.inner.r.a; } else { let h2:W2116=w2; zz=h2.inner.r.a; }', ''),
 ('B9R24_rej_single_branch_reinit', W2M + 'let h:W2116=w2; if c==1i64 { w2=W2116{inner:Wn116{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}; } let z=w2.inner.r.bump(1);', ''),
 ('B9R24_rej_while_reinit', W2M + 'let h:W2116=w2; let mut cc=1i64; while cc==1i64 { w2=W2116{inner:Wn116{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}; cc=0i64; } let z=w2.inner.r.bump(1);', ''),
 ('B9R24_rej_move_branch_join', W2 + 'let mut zz=0i64; if c==1i64 { let h:W2116=w2; zz=h.inner.r.a; } zz=zz+w2.inner.r.a;', ''),
 ('B9R24_rej_call_branch_join', W2 + 'let mut zz=0i64; if c==1i64 { zz=take_w2(w2); } zz=zz+w2.inner.r.a;', ''),
 ('B9R24_rej_else_use_moved', W2M + 'let h:W2116=w2; let mut zz=0i64; if c==1i64 { w2=W2116{inner:Wn116{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}; } else { zz=w2.inner.r.a; }', ''),
 ('B9R24_rej_cross_local_reuse', SB + 'sa.arr[0]=sb.w; let z=sa.arr[0].inner.r.bump(1); let y=sb.w.inner.r.bump(1);', ''),
 ('B9R24_C_target_use', 'sa.arr[0]=sa.w; let z=sa.arr[0].inner.r.bump(1);', ''),
 ('B9R24_C_target_sibling', 'sa.arr[0]=sa.w; let z=sa.arr[0].inner.r.a; let y=sa.arr[1].inner.r.bump(1);', ''),
 ('B9R24_C_field_target_sibling', 'o.w=sa.w; let z=o.w.inner.r.a; let y=sa.arr[0].inner.r.bump(1);', ''),
 ('B9R24_legal_call_move', W2 + 'let z=take_w2(w2);', ''),
 ('B9R24_entry_reinit_ok', W2M + 'let h:W2116=w2; w2=W2116{inner:Wn116{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}; let z=w2.inner.r.bump(1);', ''),
 ('B9R24_vec_i64_param_index_ok', 'let mut v:Vec<i64>=Vec::new(); v.push(1i64); v.push(2i64); let z=vget(&mut v); vset(&mut v,3i64);', ''),
 ('B9R24_branch_no_move_ok', W2 + 'let mut zz=0i64; if c==1i64 { zz=w2.inner.r.a; } else { zz=w2.inner.r.bump(1); }', ''),
 ('B9R24_branch_move_only_ok', W2 + 'let mut zz=0i64; if c==1i64 { let h:W2116=w2; zz=h.inner.r.a; } else { zz=0i64; }', ''),
 ('B9R24_vec_push_legal_ok', 'let mut vv:Vec<W2116>=Vec::new(); ' + W2 + 'vv.push(w2); let z=vv[0].inner.r.bump(1);', ''),
 ('B9R24_resid_vec_push_reuse', 'let mut vv:Vec<W2116>=Vec::new(); ' + W2 + 'vv.push(w2); let y=w2.inner.r.a;', ''),
 ('B9R24_r21_fp_sa_w_inner', 'let h:Wn116=sa.w.inner; let z=h.r.bump(1);', ''),
 ('B9R24_r21_fp_tuple_local', 'let t:(Wn116,i64)=(Wn116{r:&mut r17,s:&mut r18},5i64); let h:Wn116=t.0; let z=h.r.bump(1);', ''),
]
tmp = os.path.join(os.environ['TEMP'], 'r24-rust-build'); os.makedirs(tmp, exist_ok=True)
out = {}
for n, body, ex in C:
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(main(body, ex))
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:46s} rc={r.returncode} {','.join(codes) or '-'} {first[:36]}")
open(os.path.join(R, 'docs', 'l9.5', 'verify-b9-r24-rust-results.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
