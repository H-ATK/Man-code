import os, subprocess, re, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r22-rust-cases'); os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P113 { a: i64, b: i64 }
impl P113 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
}
struct Wn113<'a> { r: &'a mut P113, s: &'a mut P113 }
struct W2113<'a> { inner: Wn113<'a>, r: &'a mut P113, s: &'a mut P113 }
struct O113<'a> { w: W2113<'a> }
struct OW113<'a> { w: Wn113<'a> }
struct SA113<'a> { arr: [W2113<'a>; 2], w: W2113<'a> }
struct SP113<'a> { a: &'a mut i64, b: &'a mut i64 }
fn take_w2(x: W2113) -> i64 { x.inner.r.a }
fn take_wn(x: Wn113) -> i64 { x.r.a }
'''
def main(body):
    roots = ''.join(f'let mut r{i}=P113{{a:{i*10},b:{i*10+1}}}; ' for i in range(1, 31))
    special = 'let mut za=1i64; let mut wb=2i64; let mut xc=3i64; let mut yd=4i64; let mut ze=5i64; let mut wf=6i64; '
    sa = 'let mut sa=SA113{arr:[W2113{inner:Wn113{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2113{inner:Wn113{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2113{inner:Wn113{r:&mut r9,s:&mut r10},r:&mut r11,s:&mut r12}}; '
    return H + 'fn main() { ' + roots + special + sa + body + ' }\n'
W2 = 'let w2=W2113{inner:Wn113{r:&mut r13,s:&mut r14},r:&mut r15,s:&mut r16}; '
C = [
 ('B9R22_use_after_let_move', W2 + 'let h:W2113=w2; let z=h.inner.r.bump(1); let y=w2.inner.r.bump(1);'),
 ('B9R22_use_after_wn_move', 'let w=Wn113{r:&mut r13,s:&mut r14}; let h:Wn113=w; let z=h.r.bump(1); let y=w.r.bump(1);'),
 ('B9R22_use_after_agg_move', W2 + 'let o:O113=O113{w:w2}; let z=o.w.inner.r.bump(1); let y=w2.inner.r.bump(1);'),
 ('B9R22_use_after_tuple_move', W2 + 'let t:(W2113,i64)=(w2,5i64); let z=t.0.inner.r.a; let y=w2.inner.r.a;'),
 ('B9R22_read_moved_field', W2 + 'let h:W2113=w2; let y=w2.inner.r.a;'),
 ('B9R22_write_moved_field', W2 + 'let h:W2113=w2; w2.inner.r.a=9i64;'),
 ('B9R22_double_move', W2 + 'let h:W2113=w2; let o:O113=O113{w:w2};'),
 ('B9R22_sa_w_eq_w', W2 + 'sa.w=w2; let z=sa.w.inner.r.bump(1); let y=w2.inner.r.bump(1);'),
 ('B9R22_sa_arr0_eq_w', W2 + 'sa.arr[0]=w2; let z=sa.arr[0].inner.r.bump(1); let y=w2.inner.r.bump(1);'),
 ('B9R22_sa_winner_eq_w', 'let w=Wn113{r:&mut r13,s:&mut r14}; sa.w.inner=w; let z=sa.w.inner.r.bump(1); let y=w.r.bump(1);'),
 ('B9R22_move_chain_source_use', 'let mut a=SP113{a:&mut za,b:&mut wb}; let b=SP113{a:&mut xc,b:&mut yd}; a=b; *b.a=9i64;'),
 ('B9R22_legal_let_move', W2 + 'let h:W2113=w2; let z=h.inner.r.bump(1);'),
 ('B9R22_legal_wn_move', 'let w=Wn113{r:&mut r13,s:&mut r14}; let h:Wn113=w; let z=h.r.bump(1);'),
 ('B9R22_move_chain_ok', 'let mut a=SP113{a:&mut za,b:&mut wb}; let b=SP113{a:&mut xc,b:&mut yd}; a=b; let mut c=SP113{a:&mut ze,b:&mut wf}; c=a; *c.a=9i64;'),
 ('B9R22_legal_agg_move', W2 + 'let o:O113=O113{w:w2}; let z=o.w.inner.r.bump(1);'),
 ('B9R22_sa_w_eq_w_unused', W2 + 'sa.w=w2; let z=sa.w.inner.r.bump(1);'),
 ('B9R22_sa_winner_eq_w_unused', 'let w=Wn113{r:&mut r13,s:&mut r14}; sa.w.inner=w; let z=sa.w.inner.r.bump(1);'),
 ('B9R22_resid_elem_to_field_w2', 'sa.w=sa.arr[0]; let z=sa.w.inner.r.bump(1);'),
 ('B9R22_resid_elem_to_elem', 'sa.arr[0]=sa.arr[1]; let z=sa.arr[0].inner.r.bump(1);'),
 ('B9R22_resid_elem_to_field_wn', 'let mut o=OW113{w:Wn113{r:&mut r13,s:&mut r14}}; o.w=sa.arr[0].inner; let z=o.w.r.bump(1);'),
 ('B9R22_resid_local_arr_elem_to_elem', 'let mut a:[Wn113;1]=[Wn113{r:&mut r13,s:&mut r14}]; a[0]=sa.arr[0].inner; let z=a[0].r.bump(1);'),
 ('B9R22_fnA_callarg_then_use', W2 + 'let z=take_w2(w2); let y=w2.inner.r.bump(1);'),
 ('B9R22_fnA_callarg_then_move', W2 + 'take_w2(w2); let h:W2113=w2;'),
 ('B9R22_fnA_callarg_then_read', W2 + 'take_w2(w2); let y=w2.inner.r.a;'),
 ('B9R22_fnB_if_reinit_then_use', 'let mut w2=W2113{inner:Wn113{r:&mut r13,s:&mut r14},r:&mut r15,s:&mut r16}; let h:W2113=w2; let c=1i64; if c==1i64 { w2=W2113{inner:Wn113{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}; } let z=w2.inner.r.bump(1);'),
 ('B9R22_fnB_while_reinit_then_use', 'let mut w2=W2113{inner:Wn113{r:&mut r13,s:&mut r14},r:&mut r15,s:&mut r16}; let h:W2113=w2; let mut c=1i64; while c==1i64 { w2=W2113{inner:Wn113{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}; c=0i64; } let z=w2.inner.r.bump(1);'),
 ('B9R22_path_branch_exclusive_fp', 'let mut w2=W2113{inner:Wn113{r:&mut r13,s:&mut r14},r:&mut r15,s:&mut r16}; let c=1i64; let mut z=0i64; if c==1i64 { let h:W2113=w2; z=h.inner.r.bump(1); } else { z=w2.inner.r.bump(1); }'),
 ('B9R22_r21_fp_local_partial', 'let h:Wn113=sa.w.inner; let z=h.r.bump(1);'),
 ('B9R22_r21_fp_tuple_local', 'let t:(Wn113,i64)=(Wn113{r:&mut r13,s:&mut r14},5i64); let h:Wn113=t.0; let z=h.r.bump(1);'),
]
tmp = os.path.join(os.environ['TEMP'], 'r22-rust-build'); os.makedirs(tmp, exist_ok=True)
out = {}
for n, body in C:
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(main(body))
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:46s} rc={r.returncode} {','.join(codes) or '-'} {first[:38]}")
open(os.path.join(R, 'docs', 'l9.5', 'verify-b9-r22-rust-results.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
