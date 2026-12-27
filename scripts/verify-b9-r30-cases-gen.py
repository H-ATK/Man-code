import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r30-cases'); os.makedirs(D, exist_ok=True)
BASE = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct P122 { a: i64, b: i64 }
impl P122 {
    fn bump(&mut self, k: i64) i64 {
        self.a += k
        return self.a
    }
}
struct Wn122 { r: &mut P122, s: &mut P122 }
struct W2122 { inner: Wn122, r: &mut P122, s: &mut P122 }
struct SA122 { arr: [W2122; 2], w: W2122, ix: [i64; 2] }
fn take_w2(x: W2122) i64 {
    return x.inner.r.a
}
fn take_wn(x: Wn122) i64 {
    return x.r.a
}
fn vget(v: &mut Vec<i64>) i64 {
    return v[0]
}
fn vset(v: &mut Vec<i64>, x: i64) {
    v[0] = x
}
'''
def main(body, extra=''):
    roots = ''.join(f'    let mut r{i}: P122 = P122({i*10}i64, {i*10+1}i64)\n' for i in range(1, 41))
    pre = ('    let c: i64 = 1i64\n'
           '    let mut sa: SA122 = SA122([W2122(Wn122(&mut r1, &mut r2), &mut r3, &mut r4), W2122(Wn122(&mut r5, &mut r6), &mut r7, &mut r8)], W2122(Wn122(&mut r9, &mut r10), &mut r11, &mut r12), [7i64, 8i64])\n'
           '    let mut vv: Vec<SA122> = vec_new()\n    let s1: SA122 = SA122([W2122(Wn122(&mut r17, &mut r18), &mut r19, &mut r20), W2122(Wn122(&mut r21, &mut r22), &mut r23, &mut r24)], W2122(Wn122(&mut r25, &mut r26), &mut r27, &mut r28), [7i64, 8i64])\n    vec_push(vv, s1)\n')
    return 'fn main() i64 {\n' + roots + pre + body + '}\n', extra
C = []
def add(n,k,role,body,extra=''): C.append((n,k,role,body,extra))
# ---- allow_fix: vec_get read chain Index read (R29 reject -> R30 allow; Rust allow) ----
add('B9R30_arr_elem_read_ok', 'allow_fix', 'R29 FP fixed: let z=vec_get(vv,0).arr[0].inner.r.a; R29 reject -> R30 allow; Rust allow', '    let z: i64 = vec_get(vv, 0usize).arr[0].inner.r.a\n    return z\n')
add('B9R30_arr_elem_format_ok', 'allow_fix', 'R29 FP fixed: print("@{vec_get(vv,0).arr[0].inner.r.a}"); R29 reject -> R30 allow; Rust allow', '    print("@{vec_get(vv, 0usize).arr[0].inner.r.a}")\n    return 0i64\n')
add('B9R30_arr_elem_add_ok', 'allow_fix', 'R29 FP fixed: vec_get(vv,0).arr[0].inner.r.a + 1; R29 reject -> R30 allow; Rust allow', '    let z: i64 = vec_get(vv, 0usize).arr[0].inner.r.a + 1i64\n    return z\n')
# ---- allow: R29 keeps + scalar array/field read + standard keeps ----
add('B9R30_ix_read_ok', 'allow', 'scalar array read vec_get(vv,0).ix[1] (R29 allow keep); Rust allow', '    let z: i64 = vec_get(vv, 0usize).ix[1]\n    return z\n')
add('B9R30_w_field_read_ok', 'allow', 'field read vec_get(vv,0).w.inner.r.a (R29 allow keep); Rust allow', '    let z: i64 = vec_get(vv, 0usize).w.inner.r.a\n    return z\n')
add('B9R30_shared_ref_w_ok', 'allow', 'R29 shared scalar ref keep via .w.inner.r.a; Rust allow', '    let q: &i64 = &vec_get(vv, 0usize).w.inner.r.a\n    let z: i64 = *q\n    return z\n')
add('B9R30_scalar_vec_get_ok', 'allow', 'R27 scalar vec_get keep; Rust allow', '    let mut vs: Vec<i64> = vec_new()\n    vec_push(vs, 5i64)\n    let z: i64 = vec_get(vs, 0usize)\n    return z\n')
add('B9R30_format_normal_ok', 'allow', 'R27 format normal keep; Rust allow', '    print("@{sa.w.inner.r.a}")\n    return 0i64\n')
add('B9R30_vec_extend_scalar_ok', 'allow', 'R28 scalar vec_extend keep; Rust allow', '    let mut v1: Vec<i64> = vec_new()\n    let a: [i64; 2] = [1i64, 2i64]\n    vec_extend(v1, &a)\n    let z: i64 = vec_get(v1, 1usize)\n    return z\n')
add('B9R30_closure_normal_read_ok', 'allow', 'R28 closure normal read keep; Rust allow', '    let f = || -> i64 { return sa.w.inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R30_vec_remove_agg_ok', 'allow', 'vec_remove aggregate keep (Vec<SA> remove); Rust allow', '    let w: SA122 = vec_remove(vv, 0usize)\n    let z: i64 = w.w.inner.r.a\n    return z\n')
add('B9R30_vec_mut_i64_reborrow_ok', 'allow', 'Vec<&mut i64> reborrow keep; Rust allow', '    let mut q: i64 = 5i64\n    let mut qr: &mut i64 = &mut q\n    let mut v2: Vec<&mut i64> = vec_new()\n    vec_push(v2, &mut *qr)\n    let x: &mut i64 = &mut *vec_get(v2, 0usize)\n    *x = 7i64\n    return *x\n')
add('B9R30_C_target_use_ok', 'allow', 'C target use keep; Rust allow', '    sa.arr[0] = sa.w\n    let z: i64 = sa.arr[0].inner.r.bump(1i64)\n    return z\n')
add('B9R30_arg_field_partial_ok', 'allow', 'R26 take_wn(sa.w.inner) keep; Rust allow', '    let z: i64 = take_wn(sa.w.inner)\n    return z\n')
add('B9R30_sort_heap_proxy_ok', 'allow', 'sort_heap proxy; Rust allow', '    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    let z: i64 = vget(&mut v)\n    vset(&mut v, 3i64)\n    return z + v[0]\n')
# ---- reject_kept: bind/pass/mut/write/closure FP ----
add('B9R30_bind_elem_rej', 'reject_kept', 'bind element aggregate let w=vec_get(vv,0).arr[0]; R29/R30 reject; Rust E0507', '    let w: W2122 = vec_get(vv, 0usize).arr[0]\n    let z: i64 = w.inner.r.a\n    return z\n')
add('B9R30_bind_whole_rej', 'reject_kept', 'bind whole let w=vec_get(vv,0); R29/R30 reject; Rust E0507', '    let w: SA122 = vec_get(vv, 0usize)\n    let z: i64 = w.w.inner.r.a\n    return z\n')
add('B9R30_bind_field_agg_rej', 'reject_kept', 'bind Wn let h=vec_get(vv,0).w.inner; R29/R30 reject; Rust E0507', '    let h: Wn122 = vec_get(vv, 0usize).w.inner\n    let z: i64 = h.r.a\n    return z\n')
add('B9R30_pass_elem_rej', 'reject_kept', 'pass element take_w2(vec_get(vv,0).arr[0]); R29/R30 reject; Rust E0507', '    let z: i64 = take_w2(vec_get(vv, 0usize).arr[0])\n    return z\n')
add('B9R30_pass_w_rej', 'reject_kept', 'pass field w take_w2(vec_get(vv,0).w); R29/R30 reject; Rust E0507', '    let z: i64 = take_w2(vec_get(vv, 0usize).w)\n    return z\n')
add('B9R30_mut_bump_rej', 'reject_kept', 'mutable method vec_get(vv,0).arr[0].inner.r.bump(1); R29/R30 reject; Rust allow (conservative FP -> R31+)', '    let z: i64 = vec_get(vv, 0usize).arr[0].inner.r.bump(1i64)\n    return z\n')
add('B9R30_fp_closure_target', 'reject_kept', 'FP (R31+): closure target read after move; R29/R30 reject; Rust allow', '    sa.arr[0] = sa.w\n    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R30_fp_closure_sibling', 'reject_kept', 'FP (R31+): closure sibling read after move; R29/R30 reject; Rust allow', '    sa.arr[0] = sa.w\n    let f = || -> i64 { return sa.arr[1].inner.r.a }\n    let z: i64 = f()\n    return z\n')
meta=[]
for n,k,role,body,extra in C:
    src, ex = main(body, extra)
    open(os.path.join(D,n+'.man'),'w',encoding='utf-8',newline='\n').write(BASE+ex+src)
    meta.append({'name':n,'round':'B9R30','kind':k,'role':role})
open(os.path.join(D,'_meta.json'),'w',encoding='utf-8',newline='\n').write(json.dumps(meta,ensure_ascii=False,indent=2)+'\n')
print('wrote',len(C),'B9-R30 probes')
