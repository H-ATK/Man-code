import os, subprocess, re, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r28-rust-cases'); os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P120 { a: i64, b: i64 }
impl P120 { fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a } }
struct Wn120<'a> { r: &'a mut P120, s: &'a mut P120 }
struct W2120<'a> { inner: Wn120<'a>, r: &'a mut P120, s: &'a mut P120 }
struct SA120<'a> { arr: [W2120<'a>; 2], w: W2120<'a> }
struct SI120 { a: [i64; 2] }
fn take_wn(x: Wn120) -> i64 { x.r.a }
'''
def main(body):
    roots = ''.join(f'let mut r{i}=P120{{a:{i*10},b:{i*10+1}}}; ' for i in range(1, 41))
    sa = 'let mut sa=SA120{arr:[W2120{inner:Wn120{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2120{inner:Wn120{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2120{inner:Wn120{r:&mut r9,s:&mut r10},r:&mut r11,s:&mut r12}}; '
    si = 'let si=SI120{a:[1i64,2i64]}; '
    return H + 'fn main(){' + roots + sa + si + body + '}\n'
W1 = 'let w1=W2120{inner:Wn120{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}; '
C = [
 ('B9R28_vec_extend_agg_ignored', 'let mut v1:Vec<W2120>=Vec::new(); v1.push(sa.arr[0]);', ''),
 ('B9R28_vec_extend_agg_used', 'let mut v1:Vec<W2120>=Vec::new(); v1.push(sa.arr[0]); let z=sa.arr[0].inner.r.a;', ''),
 ('B9R28_vec_extend_local_w2', 'let mut v1:Vec<W2120>=Vec::new(); let a:[W2120;1]=[W2120{inner:Wn120{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}]; v1.push(a[0]);', ''),
 ('B9R28_vec_extend_local_wn', 'let mut v1:Vec<Wn120>=Vec::new(); let a:[Wn120;1]=[Wn120{r:&mut r17,s:&mut r18}]; v1.push(a[0]);', ''),
 ('B9R28_vec_extend_scalar_local', 'let mut v1:Vec<i64>=Vec::new(); let a:[i64;2]=[1i64,2i64]; v1.extend_from_slice(&a); let z=v1[1];', ''),
 ('B9R28_vec_extend_scalar_field', 'let mut v1:Vec<i64>=Vec::new(); v1.extend_from_slice(&si.a); let z=v1[1];', ''),
 ('B9R28_closure_normal_read', 'let f=|| -> i64 { return sa.w.inner.r.a }; let z=f();', ''),
 ('B9R28_vec_push_get_scalar', 'let mut v1:Vec<i64>=Vec::new(); v1.push(3i64); let z=v1[0];', ''),
 ('B9R28_vec_get_scalar_r27', 'let mut v1:Vec<i64>=Vec::new(); v1.push(5i64); let z=v1[0];', ''),
 ('B9R28_vec_remove_agg_ok', 'let mut v1:Vec<W2120>=Vec::new(); ' + W1 + 'v1.push(w1); let w:W2120=v1.remove(0); let z=w.inner.r.a;', ''),
 ('B9R28_C_target_use_ok', 'sa.arr[0]=sa.w; let z=sa.arr[0].inner.r.bump(1);', ''),
 ('B9R28_vec_push_field_ok', 'let mut v1:Vec<W2120>=Vec::new(); v1.push(sa.w);', ''),
 ('B9R28_sort_heap_proxy_ok', 'let mut v:Vec<i64>=Vec::new(); v.push(1i64); v.push(2i64); let z=v[0]; v[0]=v[1];', ''),
 ('B9R28_closure_after_move_rej', 'sa.arr[0]=sa.w; let f=|| -> i64 { return sa.w.inner.r.a }; let z=f();', ''),
 ('B9R28_closure_capture_then_move_rej', 'let f=|| -> i64 { return sa.w.inner.r.a }; sa.arr[0]=sa.w; let z=f();', ''),
 ('B9R28_fp_closure_target_read', 'sa.arr[0]=sa.w; let f=|| -> i64 { return sa.arr[0].inner.r.a }; let z=f();', ''),
 ('B9R28_fp_closure_sibling_read', 'sa.arr[0]=sa.w; let f=|| -> i64 { return sa.arr[1].inner.r.a }; let z=f();', ''),
 ('B9R28_fp_vec_get_field_read', 'let mut v1:Vec<W2120>=Vec::new(); ' + W1 + 'v1.push(w1); let z:i64=v1[0].inner.r.a;', ''),
 ('B9R28_vec_get_bind_agg_rej', 'let mut v1:Vec<W2120>=Vec::new(); ' + W1 + 'v1.push(w1); let w:W2120=v1[0]; let z=w.inner.r.a;', ''),
 ('B9R28_arg_field_partial_ok', 'let z=take_wn(sa.w.inner);', ''),
 ('B9R28_field_partial_ok', 'let h:Wn120=sa.w.inner; let z=h.r.bump(1);', ''),
 ('B9R28_vec_pop_agg_ok', 'let mut v1:Vec<W2120>=Vec::new(); ' + W1 + 'v1.push(w1); let w:W2120=v1.pop().unwrap(); let z=w.inner.r.a;', ''),
 ('B9R28_vec_mut_i64_reborrow_ok', 'let mut q=5i64; let mut qr=&mut q; let mut vv:Vec<&mut i64>=Vec::new(); vv.push(&mut *qr); let x:&mut i64=&mut *vv[0]; *x=7i64;', ''),
 ('B9R28_format_normal_ok', 'let _s=format!("{}", sa.w.inner.r.a);', ''),
 ('B9R28_branch_field_excl_ok', 'let mut zz=0i64; if c==1i64 { sa.arr[0]=sa.w; } else { zz=sa.w.inner.r.bump(1); }', ''),
]
# branch test needs c
C = [(n, (('let c=1i64; ' + b) if n == 'B9R28_branch_field_excl_ok' else b), e) for n, b, e in C]
tmp = os.path.join(os.environ['TEMP'], 'r28-rust-build'); os.makedirs(tmp, exist_ok=True)
out = {}
for n, body, ex in C:
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(main(body))
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:44s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(os.path.join(R, 'docs', 'l9.5', 'verify-b9-r28-rust-results.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
