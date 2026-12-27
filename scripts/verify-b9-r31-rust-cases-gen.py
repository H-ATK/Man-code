import os, subprocess, re, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r31-rust-cases'); os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P123 { a: i64, b: i64 }
impl P123 { fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a } }
struct Wn123<'a> { r: &'a mut P123, s: &'a mut P123 }
struct W2123<'a> { inner: Wn123<'a>, r: &'a mut P123, s: &'a mut P123 }
struct SA123<'a> { arr: [W2123<'a>; 2], w: W2123<'a> }
fn take_w2(x: W2123) -> i64 { x.inner.r.a }
fn take_wn(x: Wn123) -> i64 { x.r.a }
'''
def main(body):
    roots = ''.join(f'let mut r{i}=P123{{a:{i*10},b:{i*10+1}}}; ' for i in range(1, 41))
    pre = ('let mut sa=SA123{arr:[W2123{inner:Wn123{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2123{inner:Wn123{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],w:W2123{inner:Wn123{r:&mut r9,s:&mut r10},r:&mut r11,s:&mut r12}}; '
           'let mut vv:Vec<SA123>=Vec::new(); let s1=SA123{arr:[W2123{inner:Wn123{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20},W2123{inner:Wn123{r:&mut r21,s:&mut r22},r:&mut r23,s:&mut r24}],w:W2123{inner:Wn123{r:&mut r25,s:&mut r26},r:&mut r27,s:&mut r28}}; vv.push(s1); ')
    return H + 'fn main(){' + roots + pre + body + '}\n'
C = [
 ('B9R31_closure_target_arr0_ok', 'sa.arr[0]=sa.w; let f=|| -> i64 { return sa.arr[0].inner.r.a }; let z=f();', ''),
 ('B9R31_closure_target_arr1_ok', 'sa.arr[0]=sa.w; let f=|| -> i64 { return sa.arr[1].inner.r.a }; let z=f();', ''),
 ('B9R31_closure_target_format_ok', 'sa.arr[0]=sa.w; let f=|| -> i64 { let _s=format!("{}", sa.arr[0].inner.r.a); return 0i64 }; let z=f();', ''),
 ('B9R31_closure_target_add_ok', 'sa.arr[0]=sa.w; let f=|| -> i64 { return sa.arr[0].inner.r.a + 1i64 }; let z=f();', ''),
 ('B9R31_closure_normal_ok', 'let f=|| -> i64 { return sa.arr[0].inner.r.a }; let z=f();', ''),
 ('B9R31_closure_normal_format_ok', 'let f=|| -> i64 { let _s=format!("{}", sa.w.inner.r.a); return 0i64 }; let z=f();', ''),
 ('B9R31_vec_get_index_read_ok', 'let z:i64=vv[0].arr[0].inner.r.a;', ''),
 ('B9R31_format_normal_ok', 'let _s=format!("{}", sa.w.inner.r.a);', ''),
 ('B9R31_C_target_use_ok', 'sa.arr[0]=sa.w; let z=sa.arr[0].inner.r.bump(1);', ''),
 ('B9R31_arg_field_partial_ok', 'let z=take_wn(sa.w.inner);', ''),
 ('B9R31_vec_extend_scalar_ok', 'let mut v1:Vec<i64>=Vec::new(); let a:[i64;2]=[1i64,2i64]; v1.extend_from_slice(&a); let z=v1[1];', ''),
 ('B9R31_sort_heap_proxy_ok', 'let mut v:Vec<i64>=Vec::new(); v.push(1i64); v.push(2i64); let z=v[0]; v[0]=v[1];', ''),
 ('B9R31_scalar_vec_get_ok', 'let mut vs:Vec<i64>=Vec::new(); vs.push(5i64); let z:i64=vs[0];', ''),
 ('B9R31_vec_remove_agg_ok', 'let w:SA123=vv.remove(0); let z=w.arr[0].inner.r.a;', ''),
 ('B9R31_closure_source_after_move_rej', 'sa.arr[0]=sa.w; let f=|| -> i64 { return sa.w.inner.r.a }; let z=f();', ''),
 ('B9R31_closure_target_and_source_rej', 'sa.arr[0]=sa.w; let f=|| -> i64 { let a:i64=sa.arr[0].inner.r.a; let b:i64=sa.w.inner.r.a; return a+b }; let z=f();', ''),
 ('B9R31_capture_then_move_source_rej', 'let f=|| -> i64 { return sa.w.inner.r.a }; sa.arr[0]=sa.w; let z=f();', ''),
 ('B9R31_capture_then_move_target_rej', 'let f=|| -> i64 { return sa.arr[0].inner.r.a }; sa.arr[0]=sa.w; let z=f();', ''),
 ('B9R31_closure_bind_elem_rej', 'sa.arr[0]=sa.w; let f=|| -> i64 { let x:W2123=sa.arr[0]; return x.inner.r.a }; let z=f();', ''),
 ('B9R31_fp_vec_get_mut_bump', 'let z:i64=vv[0].arr[0].inner.r.bump(1);', ''),
]
tmp = os.path.join(os.environ['TEMP'], 'r31-rust-build'); os.makedirs(tmp, exist_ok=True)
out = {}
for n, body, ex in C:
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(main(body))
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:44s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(os.path.join(R, 'docs', 'l9.5', 'verify-b9-r31-rust-results.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
