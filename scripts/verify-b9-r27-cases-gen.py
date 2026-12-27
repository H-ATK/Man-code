import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r27-cases'); os.makedirs(D, exist_ok=True)
BASE = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct P119 { a: i64, b: i64 }
impl P119 {
    fn bump(&mut self, k: i64) i64 {
        self.a += k
        return self.a
    }
}
struct Wn119 { r: &mut P119, s: &mut P119 }
struct W2119 { inner: Wn119, r: &mut P119, s: &mut P119 }
struct O2119 { w: W2119 }
struct SA119 { arr: [W2119; 2], w: W2119 }
fn take_w2(x: W2119) i64 {
    return x.inner.r.a
}
fn take_wn(x: Wn119) i64 {
    return x.r.a
}
fn take_two(x: W2119, y: W2119) i64 {
    return x.inner.r.a + y.inner.r.a
}
fn vget(v: &mut Vec<i64>) i64 {
    return v[0]
}
fn vset(v: &mut Vec<i64>, x: i64) {
    v[0] = x
}
'''
def main(body, extra=''):
    roots = ''.join(f'    let mut r{i}: P119 = P119({i*10}i64, {i*10+1}i64)\n' for i in range(1, 41))
    pre = '    let c: i64 = 1i64\n'
    sa = '    let mut sa: SA119 = SA119([W2119(Wn119(&mut r1, &mut r2), &mut r3, &mut r4), W2119(Wn119(&mut r5, &mut r6), &mut r7, &mut r8)], W2119(Wn119(&mut r9, &mut r10), &mut r11, &mut r12))\n'
    return 'fn main() i64 {\n' + roots + pre + sa + body + '}\n', extra
C = []
def add(n,k,role,body,extra=''): C.append((n,k,role,body,extra))
W2 = '    let w2: W2119 = W2119(Wn119(&mut r17, &mut r18), &mut r19, &mut r20)\n'
W1 = '    let w1: W2119 = W2119(Wn119(&mut r21, &mut r22), &mut r23, &mut r24)\n'
# ---- reject_fix: vec_get aggregate element + Format field reads (R26 allow -> R27 reject) ----
add('B9R27_vec_get_agg_ignored', 'reject_fix', 'vec_get aggregate ignored: let w=vec_get(vv,0)/(Vec<W2>); R26 allow -> R27 reject (Rust E0507)', '    let mut vv: Vec<W2119> = vec_new()\n' + W1 + '    vec_push(vv, w1)\n    let w: W2119 = vec_get(vv, 0usize)\n    return 0i64\n')
add('B9R27_vec_get_agg_used', 'reject_fix', 'vec_get aggregate used: let w=vec_get(vv,0); w.inner.r.a; R26 allow -> R27 reject (Rust E0507)', '    let mut vv: Vec<W2119> = vec_new()\n' + W1 + '    vec_push(vv, w1)\n    let w: W2119 = vec_get(vv, 0usize)\n    let z: i64 = w.inner.r.a\n    return z\n')
add('B9R27_vec_get_wn', 'reject_fix', 'vec_get Wn element (Vec<Wn>); R26 allow -> R27 reject (Rust E0507)', '    let mut vv: Vec<Wn119> = vec_new()\n    let h1: Wn119 = Wn119(&mut r21, &mut r22)\n    vec_push(vv, h1)\n    let h: Wn119 = vec_get(vv, 0usize)\n    let z: i64 = h.r.a\n    return z\n')
add('B9R27_take_vec_get', 'reject_fix', 'take_w2(vec_get(vv,0)); R26 allow -> R27 reject (Rust E0507)', '    let mut vv: Vec<W2119> = vec_new()\n' + W1 + '    vec_push(vv, w1)\n    let z: i64 = take_w2(vec_get(vv, 0usize))\n    return z\n')
add('B9R27_format_after_move', 'reject_fix', 'print format reads moved field sa.w.inner.r.a after sa.arr[0]=sa.w; R26 allow -> R27 reject (Rust E0382)', '    sa.arr[0] = sa.w\n    print("@{sa.w.inner.r.a}")\n    return 0i64\n')
add('B9R27_format_after_arg', 'reject_fix', 'print format reads sa.w.inner.r.a after take_wn(sa.w.inner); R26 allow -> R27 reject (Rust E0382)', '    let z: i64 = take_wn(sa.w.inner)\n    print("@{sa.w.inner.r.a}")\n    return z\n')
# ---- allow: format reads / vec_get scalar / vec_remove/pop / reborrow / legal field push ----
add('B9R27_format_normal_ok', 'allow', 'format read unmoved field; Rust allow', '    print("@{sa.w.inner.r.a}")\n    return 0i64\n')
add('B9R27_format_target_ok', 'allow', 'format read target field after move; Rust allow', '    sa.arr[0] = sa.w\n    print("@{sa.arr[0].inner.r.a}")\n    return 0i64\n')
add('B9R27_format_sibling_ok', 'allow', 'format read sibling field after move; Rust allow', '    sa.arr[0] = sa.w\n    print("@{sa.arr[1].inner.r.a}")\n    return 0i64\n')
add('B9R27_vec_get_i64_ok', 'allow', 'scalar vec_get on Vec<i64>; Rust allow', '    let mut vv: Vec<i64> = vec_new()\n    vec_push(vv, 1i64)\n    let x: i64 = vec_get(vv, 0usize)\n    return x\n')
add('B9R27_vec_remove_agg_ok', 'allow', 'vec_remove aggregate element; Rust allow', '    let mut vv: Vec<W2119> = vec_new()\n' + W1 + '    vec_push(vv, w1)\n    let w: W2119 = vec_remove(vv, 0usize)\n    let z: i64 = w.inner.r.a\n    return z\n')
add('B9R27_vec_pop_agg_ok', 'allow', 'vec_pop aggregate element; Rust allow', '    let mut vv: Vec<W2119> = vec_new()\n' + W1 + '    vec_push(vv, w1)\n    let w: W2119 = vec_pop(vv)\n    let z: i64 = w.inner.r.a\n    return z\n')
add('B9R27_vec_mut_i64_reborrow_ok', 'allow', 'Vec<&mut i64> reborrow: vec_push(vv,&mut *qr); &mut *vec_get(vv,0); Rust allow', '    let mut q: i64 = 5i64\n    let mut qr: &mut i64 = &mut q\n    let mut vv: Vec<&mut i64> = vec_new()\n    vec_push(vv, &mut *qr)\n    let x: &mut i64 = &mut *vec_get(vv, 0usize)\n    *x = 7i64\n    return *x\n')
add('B9R27_vec_push_field_ok', 'allow', 'legal vec_push(vv,sa.w), source unused; Rust allow', '    let mut vv: Vec<W2119> = vec_new()\n    vec_push(vv, sa.w)\n    return 0i64\n')
# ---- reject_kept: conservative FP + element/double-move/write ----
add('B9R27_fp_vec_get_field_read', 'reject_kept', 'conservative FP (R28+): vec_get(vv,0).inner.r.a field read; R26/R27 reject; Rust allow', '    let mut vv: Vec<W2119> = vec_new()\n' + W1 + '    vec_push(vv, w1)\n    let z: i64 = vec_get(vv, 0usize).inner.r.a\n    return z\n')
add('B9R27_arg_elem_rej', 'reject_kept', 'element arg take_wn(sa.arr[0].inner); R26/R27 reject; Rust E0508', '    let z: i64 = take_wn(sa.arr[0].inner)\n    return z\n')
add('B9R27_tuple_same_rej', 'reject_kept', 'tuple double move (sa.w, sa.w); R26/R27 reject; Rust E0382', '    let tt: (W2119, W2119) = (sa.w, sa.w)\n    let z: i64 = tt.0.inner.r.a\n    return z\n')
add('B9R27_subfield_write_rej', 'reject_kept', 'write subfield after field move; R26/R27 reject; Rust E0382', '    sa.arr[0] = sa.w\n    sa.w.inner.r.a = 9i64\n    return 0i64\n')
add('B9R27_take_two_same_rej', 'reject_kept', 'same-statement double move take_two(sa.w,sa.w); R26/R27 reject; Rust E0382', '    let z: i64 = take_two(sa.w, sa.w)\n    return z\n')
# ---- allow keeps from R26/R21/R25 ----
add('B9R27_arg_field_partial_ok', 'allow', 'R21 (1) fix: take_wn(sa.w.inner) source unused; Rust allow', '    let z: i64 = take_wn(sa.w.inner)\n    return z\n')
add('B9R27_field_partial_ok', 'allow', 'R21 4 FP: let h=sa.w.inner; h used; Rust allow', '    let h: Wn119 = sa.w.inner\n    let z: i64 = h.r.bump(1i64)\n    return z\n')
add('B9R27_agg_field_move_ok', 'allow', 'R21 (1) fix: O(sa.w) aggregate field move; Rust allow', '    let o2: O2119 = O2119(sa.w)\n    let z: i64 = o2.w.inner.r.a\n    return z\n')
add('B9R27_arg_tuple_partial_ok', 'allow', 'R21 (1) fix: take_w2(t.0)+t.1; Rust allow', '    let t: (W2119, i64) = (W2119(Wn119(&mut r21, &mut r22), &mut r23, &mut r24), 5i64)\n    let z: i64 = take_w2(t.0)\n    return z + t.1\n')
add('B9R27_C_target_use_ok', 'allow', 'C target use; Rust allow', '    sa.arr[0] = sa.w\n    let z: i64 = sa.arr[0].inner.r.bump(1i64)\n    return z\n')
add('B9R27_branch_field_excl_ok', 'allow', 'branch field move/else use; Rust allow', '    let mut zz: i64 = 0i64\n    if c == 1i64 {\n        sa.arr[0] = sa.w\n    } else {\n        zz = sa.w.inner.r.bump(1i64)\n    }\n    return zz\n')
add('B9R27_vec_push_bare_ok', 'allow', 'legal vec_push(vv,w2); Rust allow', '    let mut vv: Vec<W2119> = vec_new()\n' + W2 + '    vec_push(vv, w2)\n    return 0i64\n')
add('B9R27_sort_heap_proxy_ok', 'allow', 'sort_heap proxy: &mut Vec<i64> param index; Rust allow', '    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    let z: i64 = vget(&mut v)\n    vset(&mut v, 3i64)\n    return z + v[0]\n')
add('B9R27_tuple_sibling_ok', 'allow', 'R21 4 FP: let h=t.0; sibling t.1; Rust allow', '    let t: (Wn119, i64) = (Wn119(&mut r21, &mut r22), 5i64)\n    let h: Wn119 = t.0\n    let z: i64 = t.1\n    let y: i64 = h.r.a\n    return z + y\n')
meta=[]
for n,k,role,body,extra in C:
    src, ex = main(body, extra)
    open(os.path.join(D,n+'.man'),'w',encoding='utf-8',newline='\n').write(BASE+ex+src)
    meta.append({'name':n,'round':'B9R27','kind':k,'role':role})
open(os.path.join(D,'_meta.json'),'w',encoding='utf-8',newline='\n').write(json.dumps(meta,ensure_ascii=False,indent=2)+'\n')
print('wrote',len(C),'B9-R27 probes')
