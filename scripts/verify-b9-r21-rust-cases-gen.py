import os, subprocess, re, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r21-rust-cases'); os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P112 { a: i64, b: i64 }
impl P112 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
}
struct Wn112<'a> { r: &'a mut P112, s: &'a mut P112 }
struct W2112<'a> { inner: Wn112<'a>, r: &'a mut P112, s: &'a mut P112 }
struct SA112<'a> { arr: [W2112<'a>; 2], w: W2112<'a> }
struct O112<'a> { w: Wn112<'a> }
fn take_wn(x: &mut Wn112) -> i64 { x.r.bump(1) }
fn take_val(x: Wn112) -> i64 { x.r.a }
'''
def main(body):
    roots = ''.join(f'let mut r{i}=P112{{a:{i*10},b:{i*10+1}}}; ' for i in range(1, 29))
    sa = 'let mut sa=SA112{arr:[W2112{inner:Wn112{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2112{inner:Wn112{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2112{inner:Wn112{r:&mut r9,s:&mut r10},r:&mut r11,s:&mut r12}}; '
    return H + 'fn main() { ' + roots + sa + body + ' }\n'
C = [
 ('B9R21_wn_from_elem_keep', 'let h:Wn112=sa.arr[0].inner; let z=h.r.bump(1);'),
 ('B9R21_wn_elem_alias_keep', 'let h:Wn112=sa.arr[0].inner; let z=h.r.bump(1); let w=sa.arr[0].inner.r.bump(1);'),
 ('B9R21_w2_from_elem_keep', 'let h:W2112=sa.arr[0]; let z=h.inner.r.bump(1);'),
 ('B9R21_wn_from_field_fp', 'let h:Wn112=sa.w.inner; let z=h.r.bump(1);'),
 ('B9R21_w2_from_field_fp', 'let h:W2112=sa.w; let z=h.inner.r.bump(1);'),
 ('B9R21_wn_local_field_fp', 'let w2=W2112{inner:Wn112{r:&mut r13,s:&mut r14},r:&mut r15,s:&mut r16}; let h:Wn112=w2.inner; let z=h.r.bump(1);'),
 ('B9R21_wn_tuple_fp', 'let t:(Wn112,i64)=(Wn112{r:&mut r17,s:&mut r18},5i64); let h:Wn112=t.0; let z=h.r.bump(1);'),
 ('B9R21_wn_local_array_keep', 'let a:[Wn112;1]=[Wn112{r:&mut r19,s:&mut r20}]; let h:Wn112=a[0]; let z=h.r.bump(1);'),
 ('B9R21_call_arg_keep', 'let z=take_val(sa.arr[0].inner);'),
 ('B9R21_tuple_arg_keep', 'let t:(Wn112,i64)=(sa.arr[0].inner,1i64); let z=t.0.r.a;'),
 ('B9R21_shr_whole_elem_allow', 'let x:&Wn112=&sa.arr[0].inner; let z=x.r.a;'),
 ('B9R21_mut_whole_elem_allow', 'let x:&mut Wn112=&mut sa.arr[0].inner; let z=x.r.bump(1);'),
 ('B9R21_reborrow_twice_allow', 'let z=take_wn(&mut sa.arr[0].inner); let z2=take_wn(&mut sa.arr[0].inner);'),
 ('B9R21_agg_move_bare_local_allow', 'let w=Wn112{r:&mut r21,s:&mut r22}; let o=O112{w}; let z=o.w.r.a;'),
 ('B9R21_take_wn_allow', 'let z=take_wn(&mut sa.arr[0].inner);'),
 ('B9R21_residual_bare_local_wn_allow', 'let w=Wn112{r:&mut r21,s:&mut r22}; let h:Wn112=w; let z=h.r.bump(1); let y=w.r.bump(1);'),
 ('B9R21_residual_elem_to_field_allow', 'let mut o=O112{w:Wn112{r:&mut r21,s:&mut r22}}; o.w=sa.arr[0].inner; let z=o.w.r.bump(1);'),
 ('B9R21_residual_bare_to_field_allow', 'let w=Wn112{r:&mut r21,s:&mut r22}; let mut o=O112{w:Wn112{r:&mut r23,s:&mut r24}}; o.w=w; let z=o.w.r.bump(1); let y=w.r.bump(1);'),
 ('B9R21_residual_elem_to_elem_allow', 'let mut a:[Wn112;1]=[Wn112{r:&mut r21,s:&mut r22}]; a[0]=sa.arr[0].inner; let z=a[0].r.bump(1);'),
 ('B9R21_sa_w_tuple_allow', 'let t:(W2112,i64)=(W2112{inner:Wn112{r:&mut r13,s:&mut r14},r:&mut r15,s:&mut r16},5i64); sa.w=t.0; let z=sa.w.inner.r.bump(1);'),
 ('B9R21_residual_bare_local_w2_allow', 'let w2=W2112{inner:Wn112{r:&mut r13,s:&mut r14},r:&mut r15,s:&mut r16}; let h:W2112=w2; let z=h.inner.r.bump(1); let y=w2.inner.r.bump(1);'),
]
tmp = os.path.join(os.environ['TEMP'], 'r21-rust-build'); os.makedirs(tmp, exist_ok=True)
out = {}
for n, body in C:
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(main(body))
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:46s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(os.path.join(R, 'docs', 'l9.5', 'verify-b9-r21-rust-results.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
