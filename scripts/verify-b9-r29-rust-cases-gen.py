import os, subprocess, re, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r29-rust-cases'); os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P121 { a: i64, b: i64 }
impl P121 { fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a } }
struct Wn121<'a> { r: &'a mut P121, s: &'a mut P121 }
struct W2121<'a> { inner: Wn121<'a>, r: &'a mut P121, s: &'a mut P121 }
struct SA121<'a> { arr: [W2121<'a>; 2], w: W2121<'a> }
struct WA121<'a> { arr: [W2121<'a>; 2] }
fn take_wn(x: Wn121) -> i64 { x.r.a }
'''
def main(body):
    roots = ''.join(f'let mut r{i}=P121{{a:{i*10},b:{i*10+1}}}; ' for i in range(1, 41))
    sa = 'let mut sa=SA121{arr:[W2121{inner:Wn121{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2121{inner:Wn121{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2121{inner:Wn121{r:&mut r9,s:&mut r10},r:&mut r11,s:&mut r12}}; '
    vecs = ('let mut vv:Vec<W2121>=Vec::new(); let w1=W2121{inner:Wn121{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}; vv.push(w1); '
            'let mut vn:Vec<Wn121>=Vec::new(); let h1=Wn121{r:&mut r25,s:&mut r26}; vn.push(h1); '
            'let mut vw:Vec<WA121>=Vec::new(); let xw=WA121{arr:[W2121{inner:Wn121{r:&mut r27,s:&mut r28},r:&mut r29,s:&mut r30},W2121{inner:Wn121{r:&mut r31,s:&mut r32},r:&mut r33,s:&mut r34}]}; vw.push(xw); ')
    return H + 'fn main(){' + roots + sa + vecs + body + '}\n'
C = [
 ('B9R29_vec_get_field_read_ok', 'let z:i64=vv[0].inner.r.a;', ''),
 ('B9R29_vec_get_format_read_ok', 'let _s=format!("{}", vv[0].inner.r.a);', ''),
 ('B9R29_vec_get_add_ok', 'let z:i64=vv[0].inner.r.a+1i64;', ''),
 ('B9R29_vec_get_shared_ref_ok', 'let q:&i64=&vv[0].inner.r.a; let z:i64=*q;', ''),
 ('B9R29_vec_get_wn_read_ok', 'let z:i64=vn[0].r.a;', ''),
 ('B9R29_vec_get_bind_whole_rej', 'let w:W2121=vv[0]; let z=w.inner.r.a;', ''),
 ('B9R29_vec_get_bind_wn_rej', 'let h:Wn121=vv[0].inner; let z=h.r.a;', ''),
 ('B9R29_vec_get_pass_wn_rej', 'let z=take_wn(vv[0].inner);', ''),
 ('B9R29_vec_get_mut_bump_rej', 'let z:i64=vv[0].inner.r.bump(1);', ''),
 ('B9R29_vec_get_unused_rej', 'let w:W2121=vv[0];', ''),
 ('B9R29_fp_vec_get_index_read', 'let z:i64=vw[0].arr[0].inner.r.a;', ''),
 ('B9R29_fp_closure_target_read', 'sa.arr[0]=sa.w; let f=|| -> i64 { return sa.arr[0].inner.r.a }; let z=f();', ''),
 ('B9R29_fp_closure_sibling_read', 'sa.arr[0]=sa.w; let f=|| -> i64 { return sa.arr[1].inner.r.a }; let z=f();', ''),
 ('B9R29_format_after_move_rej', 'sa.arr[0]=sa.w; let _s=format!("{}", sa.w.inner.r.a);', ''),
 ('B9R29_format_normal_ok', 'let _s=format!("{}", sa.w.inner.r.a);', ''),
 ('B9R29_vec_get_scalar_ok', 'let mut vs:Vec<i64>=Vec::new(); vs.push(5i64); let z:i64=vs[0];', ''),
 ('B9R29_vec_remove_agg_ok', 'let mut v1:Vec<W2121>=Vec::new(); let w9=W2121{inner:Wn121{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}; v1.push(w9); let w:W2121=v1.remove(0); let z=w.inner.r.a;', ''),
 ('B9R29_vec_mut_i64_reborrow_ok', 'let mut q=5i64; let mut qr=&mut q; let mut vv2:Vec<&mut i64>=Vec::new(); vv2.push(&mut *qr); let x:&mut i64=&mut *vv2[0]; *x=7i64;', ''),
 ('B9R29_vec_push_field_ok', 'let mut v1:Vec<W2121>=Vec::new(); v1.push(sa.w);', ''),
 ('B9R29_arg_field_partial_ok', 'let z=take_wn(sa.w.inner);', ''),
 ('B9R29_C_target_use_ok', 'sa.arr[0]=sa.w; let z=sa.arr[0].inner.r.bump(1);', ''),
 ('B9R29_sort_heap_proxy_ok', 'let mut v:Vec<i64>=Vec::new(); v.push(1i64); v.push(2i64); let z=v[0]; v[0]=v[1];', ''),
 ('B9R29_vec_extend_scalar_ok', 'let mut v1:Vec<i64>=Vec::new(); let a:[i64;2]=[1i64,2i64]; v1.extend_from_slice(&a); let z=v1[1];', ''),
 ('B9R29_closure_normal_read_ok', 'let f=|| -> i64 { return sa.w.inner.r.a }; let z=f();', ''),
]
tmp = os.path.join(os.environ['TEMP'], 'r29-rust-build'); os.makedirs(tmp, exist_ok=True)
out = {}
for n, body, ex in C:
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(main(body))
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:44s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(os.path.join(R, 'docs', 'l9.5', 'verify-b9-r29-rust-results.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
