import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r28-cases'); os.makedirs(D, exist_ok=True)
BASE = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct P120 { a: i64, b: i64 }
impl P120 {
    fn bump(&mut self, k: i64) i64 {
        self.a += k
        return self.a
    }
}
struct Wn120 { r: &mut P120, s: &mut P120 }
struct W2120 { inner: Wn120, r: &mut P120, s: &mut P120 }
struct SA120 { arr: [W2120; 2], w: W2120 }
struct SI120 { a: [i64; 2] }
fn take_w2(x: W2120) i64 {
    return x.inner.r.a
}
fn take_wn(x: Wn120) i64 {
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
    roots = ''.join(f'    let mut r{i}: P120 = P120({i*10}i64, {i*10+1}i64)\n' for i in range(1, 41))
    pre = '    let c: i64 = 1i64\n'
    sa = '    let mut sa: SA120 = SA120([W2120(Wn120(&mut r1, &mut r2), &mut r3, &mut r4), W2120(Wn120(&mut r5, &mut r6), &mut r7, &mut r8)], W2120(Wn120(&mut r9, &mut r10), &mut r11, &mut r12))\n'
    si = '    let si: SI120 = SI120([1i64, 2i64])\n'
    return 'fn main() i64 {\n' + roots + pre + sa + si + body + '}\n', extra
C = []
def add(n,k,role,body,extra=''): C.append((n,k,role,body,extra))
W2 = '    let w2: W2120 = W2120(Wn120(&mut r17, &mut r18), &mut r19, &mut r20)\n'
W1 = '    let w1: W2120 = W2120(Wn120(&mut r21, &mut r22), &mut r23, &mut r24)\n'
# ---- reject_fix: vec_extend aggregate slice (R27 allow -> R28 reject; Rust E0507/E0508) ----
add('B9R28_vec_extend_agg_ignored', 'reject_fix', 'vec_extend(v1,&sa.arr) ignored; R27 allow -> R28 reject (Rust E0507/E0508)', '    let mut v1: Vec<W2120> = vec_new()\n    vec_extend(v1, &sa.arr)\n    return 0i64\n')
add('B9R28_vec_extend_agg_used', 'reject_fix', 'vec_extend(v1,&sa.arr) then read sa.arr; R27 allow -> R28 reject (Rust E0507/E0508)', '    let mut v1: Vec<W2120> = vec_new()\n    vec_extend(v1, &sa.arr)\n    let z: i64 = sa.arr[0].inner.r.a\n    return z\n')
add('B9R28_vec_extend_local_w2', 'reject_fix', 'vec_extend(v1,&a) local [W2;1]; R27 allow -> R28 reject (Rust E0507/E0508)', '    let mut v1: Vec<W2120> = vec_new()\n    let a: [W2120; 1] = [W2120(Wn120(&mut r17, &mut r18), &mut r19, &mut r20)]\n    vec_extend(v1, &a)\n    return 0i64\n')
add('B9R28_vec_extend_local_wn', 'reject_fix', 'vec_extend(v1,&a) local [Wn;1]; R27 allow -> R28 reject (Rust E0507/E0508)', '    let mut v1: Vec<Wn120> = vec_new()\n    let a: [Wn120; 1] = [Wn120(&mut r17, &mut r18)]\n    vec_extend(v1, &a)\n    return 0i64\n')
# ---- allow: scalar vec_extend / closure normal read / scalar push-get / ev count ----
add('B9R28_vec_extend_scalar_local', 'allow', 'scalar Vec<i64> vec_extend local array; Rust allow', '    let mut v1: Vec<i64> = vec_new()\n    let a: [i64; 2] = [1i64, 2i64]\n    vec_extend(v1, &a)\n    let z: i64 = vec_get(v1, 1usize)\n    return z\n')
add('B9R28_vec_extend_scalar_field', 'allow', 'scalar Vec<i64> vec_extend &si.a; Rust allow', '    let mut v1: Vec<i64> = vec_new()\n    vec_extend(v1, &si.a)\n    let z: i64 = vec_get(v1, 1usize)\n    return z\n')
add('B9R28_closure_normal_read', 'allow', 'closure normal field read; Rust allow', '    let f = || -> i64 { return sa.w.inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R28_vec_push_get_scalar', 'allow', 'scalar vec_push/vec_get; Rust allow', '    let mut v1: Vec<i64> = vec_new()\n    vec_push(v1, 3i64)\n    let z: i64 = vec_get(v1, 0usize)\n    return z\n')
add('B9R28_vec_get_scalar_r27', 'allow', 'R27 scalar vec_get keep; Rust allow', '    let mut v1: Vec<i64> = vec_new()\n    vec_push(v1, 5i64)\n    let z: i64 = vec_get(v1, 0usize)\n    return z\n')
add('B9R28_vec_remove_agg_ok', 'allow', 'R27 vec_remove agg keep; Rust allow', '    let mut v1: Vec<W2120> = vec_new()\n' + W1 + '    vec_push(v1, w1)\n    let w: W2120 = vec_remove(v1, 0usize)\n    let z: i64 = w.inner.r.a\n    return z\n')
add('B9R28_C_target_use_ok', 'allow', 'C target use keep; Rust allow', '    sa.arr[0] = sa.w\n    let z: i64 = sa.arr[0].inner.r.bump(1i64)\n    return z\n')
add('B9R28_vec_push_field_ok', 'allow', 'vec_push(vv,sa.w) source unused keep; Rust allow', '    let mut v1: Vec<W2120> = vec_new()\n    vec_push(v1, sa.w)\n    return 0i64\n')
add('B9R28_sort_heap_proxy_ok', 'allow', 'sort_heap proxy; Rust allow', '    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    let z: i64 = vget(&mut v)\n    vset(&mut v, 3i64)\n    return z + v[0]\n')
# ---- reject_kept: closure boundaries / FP / R27 keeps ----
add('B9R28_closure_after_move_rej', 'reject_kept', 'closure reads moved source field after move; R27/R28 reject; Rust E0382', '    sa.arr[0] = sa.w\n    let f = || -> i64 { return sa.w.inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R28_closure_capture_then_move_rej', 'reject_kept', 'closure capture then move; R27/R28 reject; Rust E0505', '    let f = || -> i64 { return sa.w.inner.r.a }\n    sa.arr[0] = sa.w\n    let z: i64 = f()\n    return z\n')
add('B9R28_fp_closure_target_read', 'reject_kept', 'FP (R29+): closure reads target field after move; R27/R28 reject; Rust allow', '    sa.arr[0] = sa.w\n    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R28_fp_closure_sibling_read', 'reject_kept', 'FP (R29+): closure reads sibling field after move; R27/R28 reject; Rust allow', '    sa.arr[0] = sa.w\n    let f = || -> i64 { return sa.arr[1].inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R28_fp_vec_get_field_read', 'reject_kept', 'FP (R29+): vec_get(vv,0).inner.r.a field read; R27/R28 reject; Rust allow', '    let mut v1: Vec<W2120> = vec_new()\n' + W1 + '    vec_push(v1, w1)\n    let z: i64 = vec_get(v1, 0usize).inner.r.a\n    return z\n')
add('B9R28_vec_get_bind_agg_rej', 'reject_kept', 'vec_get aggregate bind; R27/R28 reject; Rust E0507', '    let mut v1: Vec<W2120> = vec_new()\n' + W1 + '    vec_push(v1, w1)\n    let w: W2120 = vec_get(v1, 0usize)\n    let z: i64 = w.inner.r.a\n    return z\n')
# ---- allow keeps from R27/R26/R25 ----
add('B9R28_arg_field_partial_ok', 'allow', 'R26 take_wn(sa.w.inner) keep; Rust allow', '    let z: i64 = take_wn(sa.w.inner)\n    return z\n')
add('B9R28_field_partial_ok', 'allow', 'R25 let h=sa.w.inner keep; Rust allow', '    let h: Wn120 = sa.w.inner\n    let z: i64 = h.r.bump(1i64)\n    return z\n')
add('B9R28_vec_pop_agg_ok', 'allow', 'R27 vec_pop agg keep; Rust allow', '    let mut v1: Vec<W2120> = vec_new()\n' + W1 + '    vec_push(v1, w1)\n    let w: W2120 = vec_pop(v1)\n    let z: i64 = w.inner.r.a\n    return z\n')
add('B9R28_vec_mut_i64_reborrow_ok', 'allow', 'R27 Vec<&mut i64> reborrow keep; Rust allow', '    let mut q: i64 = 5i64\n    let mut qr: &mut i64 = &mut q\n    let mut vv: Vec<&mut i64> = vec_new()\n    vec_push(vv, &mut *qr)\n    let x: &mut i64 = &mut *vec_get(vv, 0usize)\n    *x = 7i64\n    return *x\n')
add('B9R28_format_normal_ok', 'allow', 'R27 format normal keep; Rust allow', '    print("@{sa.w.inner.r.a}")\n    return 0i64\n')
add('B9R28_branch_field_excl_ok', 'allow', 'R25 branch field exclusive keep; Rust allow', '    let mut zz: i64 = 0i64\n    if c == 1i64 {\n        sa.arr[0] = sa.w\n    } else {\n        zz = sa.w.inner.r.bump(1i64)\n    }\n    return zz\n')
meta=[]
for n,k,role,body,extra in C:
    src, ex = main(body, extra)
    open(os.path.join(D,n+'.man'),'w',encoding='utf-8',newline='\n').write(BASE+ex+src)
    meta.append({'name':n,'round':'B9R28','kind':k,'role':role})
open(os.path.join(D,'_meta.json'),'w',encoding='utf-8',newline='\n').write(json.dumps(meta,ensure_ascii=False,indent=2)+'\n')
print('wrote',len(C),'B9-R28 probes')
