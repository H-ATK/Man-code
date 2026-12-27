import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r26-cases'); os.makedirs(D, exist_ok=True)
BASE = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct P118 { a: i64, b: i64 }
impl P118 {
    fn bump(&mut self, k: i64) i64 {
        self.a += k
        return self.a
    }
}
struct Wn118 { r: &mut P118, s: &mut P118 }
struct W2118 { inner: Wn118, r: &mut P118, s: &mut P118 }
struct O2118 { w: W2118 }
struct SA118 { arr: [W2118; 2], w: W2118 }
fn take_w2(x: W2118) i64 {
    return x.inner.r.a
}
fn take_wn(x: Wn118) i64 {
    return x.r.a
}
fn take_two(x: W2118, y: W2118) i64 {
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
    roots = ''.join(f'    let mut r{i}: P118 = P118({i*10}i64, {i*10+1}i64)\n' for i in range(1, 41))
    pre = '    let c: i64 = 1i64\n'
    sa = '    let mut sa: SA118 = SA118([W2118(Wn118(&mut r1, &mut r2), &mut r3, &mut r4), W2118(Wn118(&mut r5, &mut r6), &mut r7, &mut r8)], W2118(Wn118(&mut r9, &mut r10), &mut r11, &mut r12))\n'
    return 'fn main() i64 {\n' + roots + pre + sa + body + '}\n', extra
C = []
def add(n,k,role,body,extra=''): C.append((n,k,role,body,extra))
W2 = '    let w2: W2118 = W2118(Wn118(&mut r17, &mut r18), &mut r19, &mut r20)\n'
W1 = '    let w1: W2118 = W2118(Wn118(&mut r21, &mut r22), &mut r23, &mut r24)\n'
# ---- reject_fix: P35e A-E + element/deref container sources (R25 allow -> R26 reject) ----
add('B9R26_A_vec_push_field_reuse', 'reject_fix', 'P35e A: vec_push(vv,sa.w); sa.w reuse; R25 allow -> R26 reject (Rust E0382)', '    let mut vv: Vec<W2118> = vec_new()\n    vec_push(vv, sa.w)\n    let z: i64 = sa.w.inner.r.bump(1i64)\n    return z\n')
add('B9R26_B_vec_push_inner_reuse', 'reject_fix', 'P35e B: vec_push(vv,sa.w.inner); reuse; R25 allow -> R26 reject (Rust E0382)', '    let mut vv: Vec<Wn118> = vec_new()\n    vec_push(vv, sa.w.inner)\n    let z: i64 = sa.w.inner.r.bump(1i64)\n    return z\n')
add('B9R26_C_vec_push_elem', 'reject_fix', 'P35e C: vec_push(vv,sa.arr[0]) (source unused); R25 allow -> R26 reject (Rust E0508)', '    let mut vv: Vec<W2118> = vec_new()\n    vec_push(vv, sa.arr[0])\n    return 0i64\n')
add('B9R26_D_vec_set_field_reuse', 'reject_fix', 'P35e D: vec_set(vv,0,sa.w); reuse; R25 allow -> R26 reject (Rust E0382)', '    let mut vv: Vec<W2118> = vec_new()\n' + W1 + '    vec_push(vv, w1)\n    vec_set(vv, 0usize, sa.w)\n    let y: i64 = sa.w.inner.r.a\n    return y\n')
add('B9R26_E_vec_insert_field_reuse', 'reject_fix', 'P35e E: vec_insert(vv,0,sa.w); reuse; R25 allow -> R26 reject (Rust E0382)', '    let mut vv: Vec<W2118> = vec_new()\n' + W1 + '    vec_push(vv, w1)\n    vec_insert(vv, 0usize, sa.w)\n    let y: i64 = sa.w.inner.r.a\n    return y\n')
add('B9R26_vec_push_elem_inner', 'reject_fix', 'vec_push(vv,sa.arr[0].inner); R25 allow -> R26 reject (Rust E0508)', '    let mut vv: Vec<Wn118> = vec_new()\n    vec_push(vv, sa.arr[0].inner)\n    return 0i64\n')
add('B9R26_vec_push_deref', 'reject_fix', 'vec_push(vv,*r) deref source; R25 allow -> R26 reject (Rust E0507)', '    let mut vv: Vec<W2118> = vec_new()\n    let mut w2: W2118 = W2118(Wn118(&mut r17, &mut r18), &mut r19, &mut r20)\n    let r: &mut W2118 = &mut w2\n    vec_push(vv, *r)\n    return 0i64\n')
# ---- allow_fix: R21 ① field/tuple arg/agg partial move FP fixed (R25 reject -> R26 allow; Rust allow) ----
add('B9R26_arg_field_partial_ok', 'allow_fix', 'R21 ① FP fixed: take_wn(sa.w.inner) source unused; R25 reject -> R26 allow; Rust allow', '    let z: i64 = take_wn(sa.w.inner)\n    return z\n')
add('B9R26_arg_field_w2_ok', 'allow_fix', 'R21 ① FP fixed: take_w2(sa.w) source unused; R25 reject -> R26 allow; Rust allow', '    let z: i64 = take_w2(sa.w)\n    return z\n')
add('B9R26_agg_field_move_ok', 'allow_fix', 'R21 ① FP fixed: O2118(sa.w) aggregate field move; R25 reject -> R26 allow; Rust allow', '    let o2: O2118 = O2118(sa.w)\n    let z: i64 = o2.w.inner.r.a\n    return z\n')
add('B9R26_arg_tuple_partial_ok', 'allow_fix', 'R21 ① FP fixed: take_w2(t.0) then t.1; R25 reject -> R26 allow; Rust allow', '    let t: (W2118, i64) = (W2118(Wn118(&mut r21, &mut r22), &mut r23, &mut r24), 5i64)\n    let z: i64 = take_w2(t.0)\n    return z + t.1\n')
add('B9R26_tuple_agg_field_move_ok', 'allow_fix', 'R21 ① FP fixed: (sa.w,5) tuple agg; R25 reject -> R26 allow; Rust allow', '    let tt: (W2118, i64) = (sa.w, 5i64)\n    let z: i64 = tt.0.inner.r.a\n    return z + tt.1\n')
add('B9R26_local_field_arg_ok', 'allow_fix', 'R21 ① FP fixed: take_wn(w2.inner) local; R25 reject -> R26 allow; Rust allow', W2 + '    let z: i64 = take_wn(w2.inner)\n    return z\n')
# ---- reject_kept: source reuse / double move / element+deref args (R25 reject -> R26 reject; Rust reject) ----
add('B9R26_arg_field_reuse_rej', 'reject_kept', 'arg field move then source reuse; R25/R26 reject; Rust E0382', '    let z: i64 = take_wn(sa.w.inner)\n    let y: i64 = sa.w.inner.r.bump(1i64)\n    return z + y\n')
add('B9R26_take_two_same_rej', 'reject_kept', 'same-statement double move take_two(sa.w, sa.w); R25/R26 reject; Rust E0382', '    let z: i64 = take_two(sa.w, sa.w)\n    return z\n')
add('B9R26_tuple_same_rej', 'reject_kept', 'same-statement tuple double move (sa.w, sa.w); R25/R26 reject; Rust E0382', '    let tt: (W2118, W2118) = (sa.w, sa.w)\n    let z: i64 = tt.0.inner.r.a\n    return z\n')
add('B9R26_arg_elem_rej', 'reject_kept', 'element arg take_wn(sa.arr[0].inner); R25/R26 reject; Rust E0508', '    let z: i64 = take_wn(sa.arr[0].inner)\n    return z\n')
add('B9R26_agg_elem_rej', 'reject_kept', 'element aggregate O2118(sa.arr[0]); R25/R26 reject; Rust E0508', '    let o2: O2118 = O2118(sa.arr[0])\n    let z: i64 = o2.w.inner.r.a\n    return z\n')
add('B9R26_arg_deref_rej', 'reject_kept', 'deref arg take_w2(*r); R25/R26 reject; Rust E0507', '    let mut w2: W2118 = W2118(Wn118(&mut r17, &mut r18), &mut r19, &mut r20)\n    let r: &mut W2118 = &mut w2\n    let z: i64 = take_w2(*r)\n    return z\n')
# ---- allow: legal container field sources, C, branch, calls, sort_heap, R21 partial FP ----
add('B9R26_vec_push_field_ok', 'allow', 'legal vec_push(vv,sa.w), source unused; Rust allow', '    let mut vv: Vec<W2118> = vec_new()\n    vec_push(vv, sa.w)\n    return 0i64\n')
add('B9R26_vec_push_inner_ok', 'allow', 'legal vec_push(vv,sa.w.inner), source unused; Rust allow', '    let mut vv: Vec<Wn118> = vec_new()\n    vec_push(vv, sa.w.inner)\n    return 0i64\n')
add('B9R26_vec_set_field_ok', 'allow', 'legal vec_set(vv,0,sa.w), source unused; Rust allow', '    let mut vv: Vec<W2118> = vec_new()\n' + W1 + '    vec_push(vv, w1)\n    vec_set(vv, 0usize, sa.w)\n    return 0i64\n')
add('B9R26_vec_insert_field_ok', 'allow', 'legal vec_insert(vv,0,sa.w), source unused; Rust allow', '    let mut vv: Vec<W2118> = vec_new()\n' + W1 + '    vec_push(vv, w1)\n    vec_insert(vv, 0usize, sa.w)\n    return 0i64\n')
add('B9R26_vec_push_bare_ok', 'allow', 'legal vec_push(vv,w2) bare local; Rust allow', '    let mut vv: Vec<W2118> = vec_new()\n' + W2 + '    vec_push(vv, w2)\n    return 0i64\n')
add('B9R26_C_target_use_ok', 'allow', 'C target use allowed; Rust allow', '    sa.arr[0] = sa.w\n    let z: i64 = sa.arr[0].inner.r.bump(1i64)\n    return z\n')
add('B9R26_branch_field_excl_ok', 'allow', 'branch field move/else use allowed; Rust allow', '    let mut zz: i64 = 0i64\n    if c == 1i64 {\n        sa.arr[0] = sa.w\n    } else {\n        zz = sa.w.inner.r.bump(1i64)\n    }\n    return zz\n')
add('B9R26_legal_call_bare_ok', 'allow', 'legal take_w2(w2) bare local; Rust allow', W2 + '    let z: i64 = take_w2(w2)\n    return z\n')
add('B9R26_sort_heap_proxy_ok', 'allow', 'sort_heap proxy: &mut Vec<i64> param index; Rust allow', '    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    let z: i64 = vget(&mut v)\n    vset(&mut v, 3i64)\n    return z + v[0]\n')
add('B9R26_field_partial_ok', 'allow', 'R21 4 FP: let h = sa.w.inner; h used; Rust allow', '    let h: Wn118 = sa.w.inner\n    let z: i64 = h.r.bump(1i64)\n    return z\n')
add('B9R26_tuple_sibling_ok', 'allow', 'R21 4 FP: let h = t.0; t.1 used; Rust allow', '    let t: (Wn118, i64) = (Wn118(&mut r21, &mut r22), 5i64)\n    let h: Wn118 = t.0\n    let z: i64 = t.1\n    let y: i64 = h.r.a\n    return z + y\n')
meta=[]
for n,k,role,body,extra in C:
    src, ex = main(body, extra)
    open(os.path.join(D,n+'.man'),'w',encoding='utf-8',newline='\n').write(BASE+ex+src)
    meta.append({'name':n,'round':'B9R26','kind':k,'role':role})
open(os.path.join(D,'_meta.json'),'w',encoding='utf-8',newline='\n').write(json.dumps(meta,ensure_ascii=False,indent=2)+'\n')
print('wrote',len(C),'B9-R26 probes')
