import os, subprocess, re, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r30-rust-cases'); os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P122 { a: i64, b: i64 }
impl P122 { fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a } }
struct Wn122<'a> { r: &'a mut P122, s: &'a mut P122 }
struct W2122<'a> { inner: Wn122<'a>, r: &'a mut P122, s: &'a mut P122 }
struct SA122<'a> { arr: [W2122<'a>; 2], w: W2122<'a>, ix: [i64; 2] }
fn take_w2(x: W2122) -> i64 { x.inner.r.a }
fn take_wn(x: Wn122) -> i64 { x.r.a }
'''
def main(body):
    roots = ''.join(f'let mut r{i}=P122{{a:{i*10},b:{i*10+1}}}; ' for i in range(1, 41))
    pre = ('let mut sa=SA122{arr:[W2122{inner:Wn122{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2122{inner:Wn122{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2122{inner:Wn122{r:&mut r9,s:&mut r10},r:&mut r11,s:&mut r12},ix:[7i64,8i64]}; '
           'let mut vv:Vec<SA122>=Vec::new(); let s1=SA122{arr:[W2122{inner:Wn122{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20},W2122{inner:Wn122{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}],w:W2122{inner:Wn122{r:&mut r25,s:&mut r26},r:&mut r27,s:&mut r28},ix:[7i64,8i64]}; vv.push(s1); ')
    return H + 'fn main(){' + roots + pre + body + '}\n'
C = [
 ('B9R30_arr_elem_read_ok', 'let z:i64=vv[0].arr[0].inner.r.a;', ''),
 ('B9R30_arr_elem_format_ok', 'let _s=format!("{}", vv[0].arr[0].inner.r.a);', ''),
 ('B9R30_arr_elem_add_ok', 'let z:i64=vv[0].arr[0].inner.r.a+1i64;', ''),
 ('B9R30_ix_read_ok', 'let z:i64=vv[0].ix[1];', ''),
 ('B9R30_w_field_read_ok', 'let z:i64=vv[0].w.inner.r.a;', ''),
 ('B9R30_shared_ref_w_ok', 'let q:&i64=&vv[0].w.inner.r.a; let z:i64=*q;', ''),
 ('B9R30_scalar_vec_get_ok', 'let mut vs:Vec<i64>=Vec::new(); vs.push(5i64); let z:i64=vs[0];', ''),
 ('B9R30_format_normal_ok', 'let _s=format!("{}", sa.w.inner.r.a);', ''),
 ('B9R30_vec_extend_scalar_ok', 'let mut v1:Vec<i64>=Vec::new(); let a:[i64;2]=[1i64,2i64]; v1.extend_from_slice(&a); let z=v1[1];', ''),
 ('B9R30_closure_normal_read_ok', 'let f=|| -> i64 { return sa.w.inner.r.a }; let z=f();', ''),
 ('B9R30_vec_remove_agg_ok', 'let w:SA122=vv.remove(0); let z=w.w.inner.r.a;', ''),
 ('B9R30_vec_mut_i64_reborrow_ok', 'let mut q=5i64; let mut qr=&mut q; let mut v2:Vec<&mut i64>=Vec::new(); v2.push(&mut *qr); let x:&mut i64=&mut *v2[0]; *x=7i64;', ''),
 ('B9R30_C_target_use_ok', 'sa.arr[0]=sa.w; let z=sa.arr[0].inner.r.bump(1);', ''),
 ('B9R30_arg_field_partial_ok', 'let z=take_wn(sa.w.inner);', ''),
 ('B9R30_sort_heap_proxy_ok', 'let mut v:Vec<i64>=Vec::new(); v.push(1i64); v.push(2i64); let z=v[0]; v[0]=v[1];', ''),
 ('B9R30_bind_elem_rej', 'let w:W2122=vv[0].arr[0]; let z=w.inner.r.a;', ''),
 ('B9R30_bind_whole_rej', 'let w:SA122=vv[0]; let z=w.w.inner.r.a;', ''),
 ('B9R30_bind_field_agg_rej', 'let h:Wn122=vv[0].w.inner; let z=h.r.a;', ''),
 ('B9R30_pass_elem_rej', 'let z=take_w2(vv[0].arr[0]);', ''),
 ('B9R30_pass_w_rej', 'let z=take_w2(vv[0].w);', ''),
 ('B9R30_mut_bump_rej', 'let z:i64=vv[0].arr[0].inner.r.bump(1);', ''),
 ('B9R30_fp_closure_target', 'sa.arr[0]=sa.w; let f=|| -> i64 { return sa.arr[0].inner.r.a }; let z=f();', ''),
 ('B9R30_fp_closure_sibling', 'sa.arr[0]=sa.w; let f=|| -> i64 { return sa.arr[1].inner.r.a }; let z=f();', ''),
]
tmp = os.path.join(os.environ['TEMP'], 'r30-rust-build'); os.makedirs(tmp, exist_ok=True)
out = {}
for n, body, ex in C:
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(main(body))
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:44s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(os.path.join(R, 'docs', 'l9.5', 'verify-b9-r30-rust-results.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
