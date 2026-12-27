import os, subprocess, re, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r23-rust-cases'); os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P115 { a: i64, b: i64 }
impl P115 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
}
struct Wn115<'a> { r: &'a mut P115, s: &'a mut P115 }
struct W2115<'a> { inner: Wn115<'a>, r: &'a mut P115, s: &'a mut P115 }
struct OW115<'a> { w: Wn115<'a> }
struct O2115<'a> { w: W2115<'a> }
struct SA115<'a> { arr: [W2115<'a>; 2], w: W2115<'a> }
fn take_w2(x: W2115) -> i64 { x.inner.r.a }
fn vget(v: &mut Vec<i64>) -> i64 { v[0] }
fn vset(v: &mut Vec<i64>, x: i64) { v[0] = x }
'''
def main(body, extra=''):
    roots = ''.join(f'let mut r{i}=P115{{a:{i*10},b:{i*10+1}}}; ' for i in range(1, 31))
    sa = 'let mut sa=SA115{arr:[W2115{inner:Wn115{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2115{inner:Wn115{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2115{inner:Wn115{r:&mut r9,s:&mut r10},r:&mut r11,s:&mut r12}}; '
    return H + extra + 'fn main(){' + roots + sa + body + '}\n'
W2 = 'let w2=W2115{inner:Wn115{r:&mut r13,s:&mut r14},r:&mut r15,s:&mut r16}; '
SB = 'let mut sb=SA115{arr:[W2115{inner:Wn115{r:&mut r15,s:&mut r16},r:&mut r17,s:&mut r18},W2115{inner:Wn115{r:&mut r19,s:&mut r20},r:&mut r21,s:&mut r22}],w:W2115{inner:Wn115{r:&mut r23,s:&mut r24},r:&mut r25,s:&mut r26}}; '
C = [
 ('B9R23_elem_to_field_w2', 'let mut o=O2115{w:W2115{inner:Wn115{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}}; o.w=sa.arr[0]; let z=o.w.inner.r.bump(1);', ''),
 ('B9R23_elem_to_field_sa_w', 'sa.w=sa.arr[0]; let z=sa.w.inner.r.bump(1);', ''),
 ('B9R23_elem_to_elem', 'sa.arr[0]=sa.arr[1]; let z=sa.arr[0].inner.r.bump(1);', ''),
 ('B9R23_elem_to_field_wn', 'let mut ow=OW115{w:Wn115{r:&mut r17,s:&mut r18}}; ow.w=sa.arr[0].inner; let z=ow.w.r.bump(1);', ''),
 ('B9R23_elem_to_elem_wn', 'let mut aw:[Wn115;1]=[Wn115{r:&mut r17,s:&mut r18}]; aw[0]=sa.arr[0].inner; let z=aw[0].r.bump(1);', ''),
 ('B9R23_elem_to_elem_w2', 'let mut a:[W2115;1]=[W2115{inner:Wn115{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}]; a[0]=sa.arr[0]; let z=a[0].inner.r.bump(1);', ''),
 ('B9R23_fnA_callarg_reuse', W2 + 'let z=take_w2(w2); let y=w2.inner.r.bump(1);', ''),
 ('B9R23_fnA_callarg_then_move', W2 + 'let z=take_w2(w2); let h:W2115=w2;', ''),
 ('B9R23_fnB_if_reinit', 'let mut w2=W2115{inner:Wn115{r:&mut r13,s:&mut r14},r:&mut r15,s:&mut r16}; let h:W2115=w2; let c=1i64; if c==1i64 { w2=W2115{inner:Wn115{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}; } let z=w2.inner.r.bump(1);', ''),
 ('B9R23_fnB_while_reinit', 'let mut w2=W2115{inner:Wn115{r:&mut r13,s:&mut r14},r:&mut r15,s:&mut r16}; let h:W2115=w2; let mut c=1i64; while c==1i64 { w2=W2115{inner:Wn115{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}; c=0i64; } let z=w2.inner.r.bump(1);', ''),
 ('B9R23_fp_both_branch_reinit', 'let mut w2=W2115{inner:Wn115{r:&mut r13,s:&mut r14},r:&mut r15,s:&mut r16}; let h:W2115=w2; let c=1i64; if c==1i64 { w2=W2115{inner:Wn115{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}; } else { w2=W2115{inner:Wn115{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}; } let z=w2.inner.r.bump(1);', ''),
 ('B9R23_fp_join_reinit', 'let mut w2=W2115{inner:Wn115{r:&mut r13,s:&mut r14},r:&mut r15,s:&mut r16}; let h:W2115=w2; let c=1i64; if c==1i64 { } w2=W2115{inner:Wn115{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}; let z=w2.inner.r.bump(1);', ''),
 ('B9R23_fp_loop_reinit', 'let mut w2=W2115{inner:Wn115{r:&mut r13,s:&mut r14},r:&mut r15,s:&mut r16}; let h:W2115=w2; loop { w2=W2115{inner:Wn115{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}; break; } let z=w2.inner.r.bump(1);', ''),
 ('B9R23_fp_path_exclusive', 'let mut w2=W2115{inner:Wn115{r:&mut r13,s:&mut r14},r:&mut r15,s:&mut r16}; let c=1i64; let mut z=0i64; if c==1i64 { let h:W2115=w2; z=h.inner.r.bump(1); } else { z=w2.inner.r.bump(1); }', ''),
 ('B9R23_cross_local_reuse', SB + 'sa.arr[0]=sb.w; let z=sa.arr[0].inner.r.bump(1); let y=sb.w.inner.r.bump(1);', ''),
 ('B9R23_r21_fp_sa_w_inner', 'let h:Wn115=sa.w.inner; let z=h.r.bump(1);', ''),
 ('B9R23_r21_fp_tuple_local', 'let t:(Wn115,i64)=(Wn115{r:&mut r13,s:&mut r14},5i64); let h:Wn115=t.0; let z=h.r.bump(1);', ''),
 ('B9R23_legal_call_move', W2 + 'let z=take_w2(w2);', ''),
 ('B9R23_entry_reinit_ok', 'let mut w2=W2115{inner:Wn115{r:&mut r13,s:&mut r14},r:&mut r15,s:&mut r16}; let h:W2115=w2; w2=W2115{inner:Wn115{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}; let z=w2.inner.r.bump(1);', ''),
 ('B9R23_field_to_field_ok', 'let mut o=O2115{w:W2115{inner:Wn115{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}}; o.w=sa.w; let z=o.w.inner.r.bump(1);', ''),
 ('B9R23_field_bare_move_ok', W2 + 'let mut o=O2115{w:W2115{inner:Wn115{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}}; o.w=w2; let z=o.w.inner.r.bump(1);', ''),
 ('B9R23_vec_i64_local_index_ok', 'let mut v:Vec<i64>=Vec::new(); v.push(1i64); v.push(2i64); let zz=v[0]; v[0]=v[1];', ''),
 ('B9R23_vec_i64_param_index_ok', 'let mut v:Vec<i64>=Vec::new(); v.push(1i64); v.push(2i64); let z=vget(&mut v); vset(&mut v,3i64);', ''),
 ('B9R23_aw_elem_field_wn_ok', 'let mut aw:[Wn115;1]=[Wn115{r:&mut r13,s:&mut r14}]; aw[0]=sa.w.inner; let z=aw[0].r.bump(1);', ''),
 ('B9R23_cross_local_unused_ok', SB + 'sa.arr[0]=sb.w; let z=sa.arr[0].inner.r.bump(1);', ''),
 ('B9R23_residC_same_local_reuse', 'sa.arr[0]=sa.w; let z=sa.arr[0].inner.r.bump(1); let y=sa.w.inner.r.bump(1);', ''),
 ('B9R23_vec_w2_legal_ok', 'let mut vv:Vec<W2115>=Vec::new(); ' + W2 + 'vv.push(w2); let z=vv[0].inner.r.bump(1);', ''),
 ('B9R23_resid_vec_w2_reuse', 'let mut vv:Vec<W2115>=Vec::new(); ' + W2 + 'vv.push(w2); let y=w2.inner.r.a;', ''),
]
tmp = os.path.join(os.environ['TEMP'], 'r23-rust-build'); os.makedirs(tmp, exist_ok=True)
out = {}
for n, body, ex in C:
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(main(body, ex))
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:44s} rc={r.returncode} {','.join(codes) or '-'} {first[:36]}")
open(os.path.join(R, 'docs', 'l9.5', 'verify-b9-r23-rust-results.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
