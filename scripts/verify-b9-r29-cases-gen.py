import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r29-cases'); os.makedirs(D, exist_ok=True)
BASE = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct P121 { a: i64, b: i64 }
impl P121 {
    fn bump(&mut self, k: i64) i64 {
        self.a += k
        return self.a
    }
}
struct Wn121 { r: &mut P121, s: &mut P121 }
struct W2121 { inner: Wn121, r: &mut P121, s: &mut P121 }
struct SA121 { arr: [W2121; 2], w: W2121 }
struct WA121 { arr: [W2121; 2] }
fn take_wn(x: Wn121) i64 {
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
    roots = ''.join(f'    let mut r{i}: P121 = P121({i*10}i64, {i*10+1}i64)\n' for i in range(1, 41))
    pre = '    let c: i64 = 1i64\n'
    sa = '    let mut sa: SA121 = SA121([W2121(Wn121(&mut r1, &mut r2), &mut r3, &mut r4), W2121(Wn121(&mut r5, &mut r6), &mut r7, &mut r8)], W2121(Wn121(&mut r9, &mut r10), &mut r11, &mut r12))\n'
    vecs = ('    let mut vv: Vec<W2121> = vec_new()\n    let w1: W2121 = W2121(Wn121(&mut r21, &mut r22), &mut r23, &mut r24)\n    vec_push(vv, w1)\n'
            '    let mut vn: Vec<Wn121> = vec_new()\n    let h1: Wn121 = Wn121(&mut r25, &mut r26)\n    vec_push(vn, h1)\n'
            '    let mut vw: Vec<WA121> = vec_new()\n    let xw: WA121 = WA121([W2121(Wn121(&mut r27, &mut r28), &mut r29, &mut r30), W2121(Wn121(&mut r31, &mut r32), &mut r33, &mut r34)])\n    vec_push(vw, xw)\n')
    return 'fn main() i64 {\n' + roots + pre + sa + vecs + body + '}\n', extra
C = []
def add(n,k,role,body,extra=''): C.append((n,k,role,body,extra))
# ---- allow_fix: vec_get shared scalar read chain (R28 reject -> R29 allow; Rust allow) ----
add('B9R29_vec_get_field_read_ok', 'allow_fix', 'P35g FP fixed: let z=vec_get(vv,0).inner.r.a; R28 reject -> R29 allow; Rust allow', '    let z: i64 = vec_get(vv, 0usize).inner.r.a\n    return z\n')
add('B9R29_vec_get_format_read_ok', 'allow_fix', 'P35g FP fixed: print("@{vec_get(vv,0).inner.r.a}"); R28 reject -> R29 allow; Rust allow', '    print("@{vec_get(vv, 0usize).inner.r.a}")\n    return 0i64\n')
add('B9R29_vec_get_add_ok', 'allow_fix', 'P35g FP fixed: vec_get(vv,0).inner.r.a + 1; R28 reject -> R29 allow; Rust allow', '    let z: i64 = vec_get(vv, 0usize).inner.r.a + 1i64\n    return z\n')
add('B9R29_vec_get_shared_ref_ok', 'allow_fix', 'P35g FP fixed: &vec_get(vv,0).inner.r.a shared scalar ref; R28 reject -> R29 allow; Rust allow', '    let q: &i64 = &vec_get(vv, 0usize).inner.r.a\n    let z: i64 = *q\n    return z\n')
add('B9R29_vec_get_wn_read_ok', 'allow_fix', 'P35g FP fixed: vec_get(vn,0).r.a (Vec<Wn>); R28 reject -> R29 allow; Rust allow', '    let z: i64 = vec_get(vn, 0usize).r.a\n    return z\n')
# ---- reject_kept: bind/whole/pass/mut/unused/index/FP/closure ----
add('B9R29_vec_get_bind_whole_rej', 'reject_kept', 'bind whole let w=vec_get(vv,0); R28/R29 reject; Rust E0507', '    let w: W2121 = vec_get(vv, 0usize)\n    let z: i64 = w.inner.r.a\n    return z\n')
add('B9R29_vec_get_bind_wn_rej', 'reject_kept', 'bind Wn let h=vec_get(vv,0).inner; R28/R29 reject; Rust E0507', '    let h: Wn121 = vec_get(vv, 0usize).inner\n    let z: i64 = h.r.a\n    return z\n')
add('B9R29_vec_get_pass_wn_rej', 'reject_kept', 'pass Wn take_wn(vec_get(vv,0).inner); R28/R29 reject; Rust E0507', '    let z: i64 = take_wn(vec_get(vv, 0usize).inner)\n    return z\n')
add('B9R29_vec_get_mut_bump_rej', 'reject_kept', 'mutable method vec_get(vv,0).inner.r.bump(1); R28/R29 reject; Rust allow (conservative FP -> R30+)', '    let z: i64 = vec_get(vv, 0usize).inner.r.bump(1i64)\n    return z\n')
add('B9R29_vec_get_unused_rej', 'reject_kept', 'unused bind let w=vec_get(vv,0); R28/R29 reject; Rust E0507', '    let w: W2121 = vec_get(vv, 0usize)\n    return 0i64\n')
add('B9R29_fp_vec_get_index_read', 'reject_kept', 'FP (R30+): vec_get(vw,0).arr[0].inner.r.a (field then index); R28/R29 reject; Rust allow', '    let z: i64 = vec_get(vw, 0usize).arr[0].inner.r.a\n    return z\n')
add('B9R29_fp_closure_target_read', 'reject_kept', 'FP (R30+): closure target field read after move; R28/R29 reject; Rust allow', '    sa.arr[0] = sa.w\n    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R29_fp_closure_sibling_read', 'reject_kept', 'FP (R30+): closure sibling field read after move; R28/R29 reject; Rust allow', '    sa.arr[0] = sa.w\n    let f = || -> i64 { return sa.arr[1].inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R29_format_after_move_rej', 'reject_kept', 'format memory: format reads moved field; R28/R29 reject; Rust E0382', '    sa.arr[0] = sa.w\n    print("@{sa.w.inner.r.a}")\n    return 0i64\n')
# ---- allow keeps ----
add('B9R29_format_normal_ok', 'allow', 'format normal keep; Rust allow', '    print("@{sa.w.inner.r.a}")\n    return 0i64\n')
add('B9R29_vec_get_scalar_ok', 'allow', 'scalar vec_get keep; Rust allow', '    let mut vs: Vec<i64> = vec_new()\n    vec_push(vs, 5i64)\n    let z: i64 = vec_get(vs, 0usize)\n    return z\n')
add('B9R29_vec_remove_agg_ok', 'allow', 'vec_remove agg keep; Rust allow', '    let mut v1: Vec<W2121> = vec_new()\n    let w9: W2121 = W2121(Wn121(&mut r17, &mut r18), &mut r19, &mut r20)\n    vec_push(v1, w9)\n    let w: W2121 = vec_remove(v1, 0usize)\n    let z: i64 = w.inner.r.a\n    return z\n')
add('B9R29_vec_mut_i64_reborrow_ok', 'allow', 'Vec<&mut i64> reborrow keep; Rust allow', '    let mut q: i64 = 5i64\n    let mut qr: &mut i64 = &mut q\n    let mut vv2: Vec<&mut i64> = vec_new()\n    vec_push(vv2, &mut *qr)\n    let x: &mut i64 = &mut *vec_get(vv2, 0usize)\n    *x = 7i64\n    return *x\n')
add('B9R29_vec_push_field_ok', 'allow', 'legal vec_push(vv,sa.w) keep; Rust allow', '    let mut v1: Vec<W2121> = vec_new()\n    vec_push(v1, sa.w)\n    return 0i64\n')
add('B9R29_arg_field_partial_ok', 'allow', 'R26 take_wn(sa.w.inner) keep; Rust allow', '    let z: i64 = take_wn(sa.w.inner)\n    return z\n')
add('B9R29_C_target_use_ok', 'allow', 'C target use keep; Rust allow', '    sa.arr[0] = sa.w\n    let z: i64 = sa.arr[0].inner.r.bump(1i64)\n    return z\n')
add('B9R29_sort_heap_proxy_ok', 'allow', 'sort_heap proxy; Rust allow', '    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    let z: i64 = vget(&mut v)\n    vset(&mut v, 3i64)\n    return z + v[0]\n')
add('B9R29_vec_extend_scalar_ok', 'allow', 'R28 scalar vec_extend keep; Rust allow', '    let mut v1: Vec<i64> = vec_new()\n    let a: [i64; 2] = [1i64, 2i64]\n    vec_extend(v1, &a)\n    let z: i64 = vec_get(v1, 1usize)\n    return z\n')
add('B9R29_closure_normal_read_ok', 'allow', 'R28 closure normal read keep; Rust allow', '    let f = || -> i64 { return sa.w.inner.r.a }\n    let z: i64 = f()\n    return z\n')
meta=[]
for n,k,role,body,extra in C:
    src, ex = main(body, extra)
    open(os.path.join(D,n+'.man'),'w',encoding='utf-8',newline='\n').write(BASE+ex+src)
    meta.append({'name':n,'round':'B9R29','kind':k,'role':role})
open(os.path.join(D,'_meta.json'),'w',encoding='utf-8',newline='\n').write(json.dumps(meta,ensure_ascii=False,indent=2)+'\n')
print('wrote',len(C),'B9-R29 probes')
