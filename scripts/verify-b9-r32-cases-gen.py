import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r32-cases'); os.makedirs(D, exist_ok=True)
BASE = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct P124 { a: i64, b: i64 }
impl P124 {
    fn bump(&mut self, k: i64) i64 {
        self.a += k
        return self.a
    }
}
struct Wn124 { r: &mut P124, s: &mut P124 }
struct W2124 { inner: Wn124, r: &mut P124, s: &mut P124 }
struct SA124 { arr: [W2124; 2], w: W2124 }
fn take_w2(x: W2124) i64 {
    return x.inner.r.a
}
fn take_wn(x: Wn124) i64 {
    return x.r.a
}
fn take_sa(x: SA124) i64 {
    return x.arr[0].inner.r.a + x.w.inner.r.a
}
fn vget(v: &mut Vec<i64>) i64 {
    return v[0]
}
fn vset(v: &mut Vec<i64>, x: i64) {
    v[0] = x
}
'''
def main(body, extra=''):
    roots = ''.join(f'    let mut r{i}: P124 = P124({i*10}i64, {i*10+1}i64)\n' for i in range(1, 41))
    pre = ('    let c: i64 = 1i64\n'
           '    let mut sa: SA124 = SA124([W2124(Wn124(&mut r1, &mut r2), &mut r3, &mut r4), W2124(Wn124(&mut r5, &mut r6), &mut r7, &mut r8)], W2124(Wn124(&mut r9, &mut r10), &mut r11, &mut r12))\n'
           '    let mut vv: Vec<SA124> = vec_new()\n    let s1: SA124 = SA124([W2124(Wn124(&mut r17, &mut r18), &mut r19, &mut r20), W2124(Wn124(&mut r21, &mut r22), &mut r23, &mut r24)], W2124(Wn124(&mut r25, &mut r26), &mut r27, &mut r28))\n    vec_push(vv, s1)\n')
    return 'fn main() i64 {\n' + roots + pre + body + '}\n', extra
C = []
def add(n,k,role,body,extra=''): C.append((n,k,role,body,extra))
# ---- allow_fix: D318 FP fixed: capture arr then move disjoint w (R31 reject -> R32 allow; Rust allow) ----
add('B9R32_capture_arr0_move_w_ok', 'allow_fix', 'D318 FP fixed: closure captures sa.arr[0], then move disjoint sa.w; R31 reject -> R32 allow; Rust allow', '    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    let g: W2124 = sa.w\n    let z: i64 = f()\n    return z\n')
add('B9R32_capture_arr1_move_w_ok', 'allow_fix', 'D318 FP fixed: closure captures sa.arr[1], then move disjoint sa.w; R31 reject -> R32 allow; Rust allow', '    let f = || -> i64 { return sa.arr[1].inner.r.a }\n    let g: W2124 = sa.w\n    let z: i64 = f()\n    return z\n')
add('B9R32_capture_format_move_w_ok', 'allow_fix', 'D318 FP fixed: closure format-captures sa.arr[0], then move disjoint sa.w; R31 reject -> R32 allow; Rust allow', '    let f = || -> i64 { print("@{sa.arr[0].inner.r.a}")\n        return 0i64 }\n    let g: W2124 = sa.w\n    let z: i64 = f()\n    return z\n')
add('B9R32_capture_move_w_nocall_ok', 'allow', 'closure capture arr, move disjoint w, no call: R31/R32 allow; Rust allow', '    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    let g: W2124 = sa.w\n    return 0i64\n')
# ---- allow: R31 closure keeps + R30/R29/R27 keeps ----
add('B9R32_closure_normal_ok', 'allow', 'R31 closure normal read keep; Rust allow', '    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R32_closure_target_after_move_ok', 'allow', 'R31 closure target after move keep; Rust allow', '    sa.arr[0] = sa.w\n    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R32_closure_arr1_after_move_ok', 'allow', 'R31 closure arr1 after move keep; Rust allow', '    sa.arr[0] = sa.w\n    let f = || -> i64 { return sa.arr[1].inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R32_vec_get_index_read_ok', 'allow', 'R30 vec_get Index read keep; Rust allow', '    let z: i64 = vec_get(vv, 0usize).arr[0].inner.r.a\n    return z\n')
add('B9R32_format_normal_ok', 'allow', 'format normal keep; Rust allow', '    print("@{sa.w.inner.r.a}")\n    return 0i64\n')
add('B9R32_C_target_use_ok', 'allow', 'C target use keep; Rust allow', '    sa.arr[0] = sa.w\n    let z: i64 = sa.arr[0].inner.r.bump(1i64)\n    return z\n')
add('B9R32_arg_field_partial_ok', 'allow', 'R26 take_wn(sa.w.inner) keep; Rust allow', '    let z: i64 = take_wn(sa.w.inner)\n    return z\n')
add('B9R32_vec_extend_scalar_ok', 'allow', 'R28 scalar vec_extend keep; Rust allow', '    let mut v1: Vec<i64> = vec_new()\n    let a: [i64; 2] = [1i64, 2i64]\n    vec_extend(v1, &a)\n    let z: i64 = vec_get(v1, 1usize)\n    return z\n')
add('B9R32_sort_heap_proxy_ok', 'allow', 'sort_heap proxy; Rust allow', '    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    let z: i64 = vget(&mut v)\n    vset(&mut v, 3i64)\n    return z + v[0]\n')
add('B9R32_scalar_vec_get_ok', 'allow', 'R27 scalar vec_get keep; Rust allow', '    let mut vs: Vec<i64> = vec_new()\n    vec_push(vs, 5i64)\n    let z: i64 = vec_get(vs, 0usize)\n    return z\n')
# ---- reject_kept: overlapping capture/use; FP shared read; bind elem ----
add('B9R32_capture_arr_write_arr_rej', 'reject_kept', 'closure reads arr then write arr[1]=sa.w; R31/R32 reject; Rust E0506', '    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    sa.arr[1] = sa.w\n    let z: i64 = f()\n    return z\n')
add('B9R32_capture_w_move_w_rej', 'reject_kept', 'closure reads w then move w; R31/R32 reject; Rust E0505', '    let f = || -> i64 { return sa.w.inner.r.a }\n    let g: W2124 = sa.w\n    let z: i64 = f()\n    return z\n')
add('B9R32_capture_arr_w_move_w_rej', 'reject_kept', 'closure reads arr+w then move w; R31/R32 reject; Rust E0505', '    let f = || -> i64 { let a: i64 = sa.arr[0].inner.r.a\n        let b: i64 = sa.w.inner.r.a\n        return a + b }\n    let g: W2124 = sa.w\n    let z: i64 = f()\n    return z\n')
add('B9R32_take_sa_then_move_w_rej', 'reject_kept', 'whole-root take_sa(sa) then move sa.w; R31/R32 reject; Rust E0382', '    let h: i64 = take_sa(sa)\n    let g: W2124 = sa.w\n    return h\n')
add('B9R32_capture_source_then_move_rej', 'reject_kept', 'capture source w then move sa.w (R31 keep reject); Rust E0505', '    let f = || -> i64 { return sa.w.inner.r.a }\n    sa.arr[0] = sa.w\n    let z: i64 = f()\n    return z\n')
add('B9R32_capture_target_then_move_rej', 'reject_kept', 'capture target arr[0] then move sa.arr[0] (R31 keep reject); Rust E0506', '    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    sa.arr[0] = sa.w\n    let z: i64 = f()\n    return z\n')
add('B9R32_fp_shared_read_same_field', 'reject_kept', 'FP (R33+): closure captures arr[0] and shared-read arr[0] after; R31/R32 reject; Rust allow (shared+shared)', '    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    let z: i64 = sa.arr[0].inner.r.a\n    let y: i64 = f()\n    return z + y\n')
add('B9R32_fp_vec_get_mut_bump', 'reject_kept', 'FP (R33+): vec_get(vv,0).arr[0].inner.r.bump(1); R30-R32 reject; Rust allow', '    let z: i64 = vec_get(vv, 0usize).arr[0].inner.r.bump(1i64)\n    return z\n')
add('B9R32_closure_bind_elem_rej', 'reject_kept', 'closure inner bind element agg; R31/R32 reject; Rust E0508', '    sa.arr[0] = sa.w\n    let f = || -> i64 { let x: W2124 = sa.arr[0]\n        return x.inner.r.a }\n    let z: i64 = f()\n    return z\n')
meta=[]
for n,k,role,body,extra in C:
    src, ex = main(body, extra)
    open(os.path.join(D,n+'.man'),'w',encoding='utf-8',newline='\n').write(BASE+ex+src)
    meta.append({'name':n,'round':'B9R32','kind':k,'role':role})
open(os.path.join(D,'_meta.json'),'w',encoding='utf-8',newline='\n').write(json.dumps(meta,ensure_ascii=False,indent=2)+'\n')
print('wrote',len(C),'B9-R32 probes')
