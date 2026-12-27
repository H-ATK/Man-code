import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r31-cases'); os.makedirs(D, exist_ok=True)
BASE = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct P123 { a: i64, b: i64 }
impl P123 {
    fn bump(&mut self, k: i64) i64 {
        self.a += k
        return self.a
    }
}
struct Wn123 { r: &mut P123, s: &mut P123 }
struct W2123 { inner: Wn123, r: &mut P123, s: &mut P123 }
struct SA123 { arr: [W2123; 2], w: W2123 }
fn take_w2(x: W2123) i64 {
    return x.inner.r.a
}
fn take_wn(x: Wn123) i64 {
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
    roots = ''.join(f'    let mut r{i}: P123 = P123({i*10}i64, {i*10+1}i64)\n' for i in range(1, 41))
    pre = ('    let c: i64 = 1i64\n'
           '    let mut sa: SA123 = SA123([W2123(Wn123(&mut r1, &mut r2), &mut r3, &mut r4), W2123(Wn123(&mut r5, &mut r6), &mut r7, &mut r8)], W2123(Wn123(&mut r9, &mut r10), &mut r11, &mut r12))\n'
           '    let mut vv: Vec<SA123> = vec_new()\n    let s1: SA123 = SA123([W2123(Wn123(&mut r17, &mut r18), &mut r19, &mut r20), W2123(Wn123(&mut r21, &mut r22), &mut r23, &mut r24)], W2123(Wn123(&mut r25, &mut r26), &mut r27, &mut r28))\n    vec_push(vv, s1)\n')
    return 'fn main() i64 {\n' + roots + pre + body + '}\n', extra
C = []
def add(n,k,role,body,extra=''): C.append((n,k,role,body,extra))
# ---- allow_fix: closure disjoint capture after move (R30 reject -> R31 allow; Rust allow) ----
add('B9R31_closure_target_arr0_ok', 'allow_fix', 'FP fixed: after sa.arr[0]=sa.w closure reads sa.arr[0]; R30 reject -> R31 allow; Rust allow', '    sa.arr[0] = sa.w\n    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R31_closure_target_arr1_ok', 'allow_fix', 'FP fixed: after move closure reads sa.arr[1]; R30 reject -> R31 allow; Rust allow', '    sa.arr[0] = sa.w\n    let f = || -> i64 { return sa.arr[1].inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R31_closure_target_format_ok', 'allow_fix', 'FP fixed: after move closure format-reads sa.arr[0]; R30 reject -> R31 allow; Rust allow', '    sa.arr[0] = sa.w\n    let f = || -> i64 { print("@{sa.arr[0].inner.r.a}")\n        return 0i64 }\n    let z: i64 = f()\n    return z\n')
add('B9R31_closure_target_add_ok', 'allow_fix', 'FP fixed: after move closure reads sa.arr[0]+1; R30 reject -> R31 allow; Rust allow', '    sa.arr[0] = sa.w\n    let f = || -> i64 { return sa.arr[0].inner.r.a + 1i64 }\n    let z: i64 = f()\n    return z\n')
# ---- allow: normal closure read + R29/R30 read chain + standard keeps ----
add('B9R31_closure_normal_ok', 'allow', 'closure normal read arr[0] (R30 allow keep); Rust allow', '    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R31_closure_normal_format_ok', 'allow', 'closure normal format read; Rust allow', '    let f = || -> i64 { print("@{sa.w.inner.r.a}")\n        return 0i64 }\n    let z: i64 = f()\n    return z\n')
add('B9R31_vec_get_index_read_ok', 'allow', 'R30 vec_get Index read keep; Rust allow', '    let z: i64 = vec_get(vv, 0usize).arr[0].inner.r.a\n    return z\n')
add('B9R31_format_normal_ok', 'allow', 'format normal keep; Rust allow', '    print("@{sa.w.inner.r.a}")\n    return 0i64\n')
add('B9R31_C_target_use_ok', 'allow', 'C target use keep; Rust allow', '    sa.arr[0] = sa.w\n    let z: i64 = sa.arr[0].inner.r.bump(1i64)\n    return z\n')
add('B9R31_arg_field_partial_ok', 'allow', 'R26 take_wn(sa.w.inner) keep; Rust allow', '    let z: i64 = take_wn(sa.w.inner)\n    return z\n')
add('B9R31_vec_extend_scalar_ok', 'allow', 'R28 scalar vec_extend keep; Rust allow', '    let mut v1: Vec<i64> = vec_new()\n    let a: [i64; 2] = [1i64, 2i64]\n    vec_extend(v1, &a)\n    let z: i64 = vec_get(v1, 1usize)\n    return z\n')
add('B9R31_sort_heap_proxy_ok', 'allow', 'sort_heap proxy; Rust allow', '    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    let z: i64 = vget(&mut v)\n    vset(&mut v, 3i64)\n    return z + v[0]\n')
add('B9R31_scalar_vec_get_ok', 'allow', 'R27 scalar vec_get keep; Rust allow', '    let mut vs: Vec<i64> = vec_new()\n    vec_push(vs, 5i64)\n    let z: i64 = vec_get(vs, 0usize)\n    return z\n')
add('B9R31_vec_remove_agg_ok', 'allow', 'vec_remove agg keep; Rust allow', '    let w: SA123 = vec_remove(vv, 0usize)\n    let z: i64 = w.arr[0].inner.r.a\n    return z\n')
# ---- reject_kept: closure source / capture-then-move / bind elem / FP mut ----
add('B9R31_closure_source_after_move_rej', 'reject_kept', 'after move closure reads source sa.w; R30/R31 reject; Rust E0382', '    sa.arr[0] = sa.w\n    let f = || -> i64 { return sa.w.inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R31_closure_target_and_source_rej', 'reject_kept', 'after move closure reads target+source; R30/R31 reject; Rust E0382', '    sa.arr[0] = sa.w\n    let f = || -> i64 { let a: i64 = sa.arr[0].inner.r.a\n        let b: i64 = sa.w.inner.r.a\n        return a + b }\n    let z: i64 = f()\n    return z\n')
add('B9R31_capture_then_move_source_rej', 'reject_kept', 'closure capture source then move; R30/R31 reject; Rust E0505', '    let f = || -> i64 { return sa.w.inner.r.a }\n    sa.arr[0] = sa.w\n    let z: i64 = f()\n    return z\n')
add('B9R31_capture_then_move_target_rej', 'reject_kept', 'closure capture target then move; R30/R31 reject; Rust E0505', '    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    sa.arr[0] = sa.w\n    let z: i64 = f()\n    return z\n')
add('B9R31_closure_bind_elem_rej', 'reject_kept', 'closure inner bind element agg let x=sa.arr[0]; R30/R31 reject; Rust E0508', '    sa.arr[0] = sa.w\n    let f = || -> i64 { let x: W2123 = sa.arr[0]\n        return x.inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R31_fp_vec_get_mut_bump', 'reject_kept', 'FP (R32+): vec_get(vv,0).arr[0].inner.r.bump(1); R30/R31 reject; Rust allow', '    let z: i64 = vec_get(vv, 0usize).arr[0].inner.r.bump(1i64)\n    return z\n')
meta=[]
for n,k,role,body,extra in C:
    src, ex = main(body, extra)
    open(os.path.join(D,n+'.man'),'w',encoding='utf-8',newline='\n').write(BASE+ex+src)
    meta.append({'name':n,'round':'B9R31','kind':k,'role':role})
open(os.path.join(D,'_meta.json'),'w',encoding='utf-8',newline='\n').write(json.dumps(meta,ensure_ascii=False,indent=2)+'\n')
print('wrote',len(C),'B9-R31 probes')
