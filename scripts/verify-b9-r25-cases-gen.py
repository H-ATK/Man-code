import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r25-cases'); os.makedirs(D, exist_ok=True)
BASE = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct P117 { a: i64, b: i64 }
impl P117 {
    fn bump(&mut self, k: i64) i64 {
        self.a += k
        return self.a
    }
}
struct Wn117 { r: &mut P117, s: &mut P117 }
struct W2117 { inner: Wn117, r: &mut P117, s: &mut P117 }
struct O2117 { w: W2117 }
struct SA117 { arr: [W2117; 2], w: W2117 }
fn take_w2(x: W2117) i64 {
    return x.inner.r.a
}
fn take_wn(x: Wn117) i64 {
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
    roots = ''.join(f'    let mut r{i}: P117 = P117({i*10}i64, {i*10+1}i64)\n' for i in range(1, 41))
    pre = '    let c: i64 = 1i64\n'
    sa = '    let mut sa: SA117 = SA117([W2117(Wn117(&mut r1, &mut r2), &mut r3, &mut r4), W2117(Wn117(&mut r5, &mut r6), &mut r7, &mut r8)], W2117(Wn117(&mut r9, &mut r10), &mut r11, &mut r12))\n'
    o = '    let mut o: O2117 = O2117(W2117(Wn117(&mut r13, &mut r14), &mut r15, &mut r16))\n'
    return 'fn main() i64 {\n' + roots + pre + sa + o + body + '}\n', extra
C = []
def add(n,k,role,body,extra=''): C.append((n,k,role,body,extra))
W2 = '    let w2: W2117 = W2117(Wn117(&mut r17, &mut r18), &mut r19, &mut r20)\n'
W2M = '    let mut w2: W2117 = W2117(Wn117(&mut r17, &mut r18), &mut r19, &mut r20)\n'
# ---- reject_fix: container API FN fixed (R24 allow -> R25 reject; Rust E0382) ----
add('B9R25_vec_push_reuse', 'reject_fix', 'container API fixed: vec_push(vv,w2); w2 reuse; R24 allow -> R25 reject (Rust E0382)', '    let mut vv: Vec<W2117> = vec_new()\n' + W2 + '    vec_push(vv, w2)\n    let z: i64 = w2.inner.r.bump(1i64)\n    return z\n')
add('B9R25_vec_set_reuse', 'reject_fix', 'container API fixed: vec_set(vv,0,w2); w2 reuse; R24 allow -> R25 reject (Rust E0382)', '    let mut vv: Vec<W2117> = vec_new()\n    let w1: W2117 = W2117(Wn117(&mut r21, &mut r22), &mut r23, &mut r24)\n    vec_push(vv, w1)\n' + W2 + '    vec_set(vv, 0usize, w2)\n    let y: i64 = w2.inner.r.a\n    return y\n')
# ---- allow_fix: R21 4 FP + P35d a/b/c fixed (R24 reject -> R25 allow; Rust allow) ----
add('B9R25_field_partial_ok', 'allow_fix', 'R21 FP fixed: let h = sa.w.inner; h used; source unused; R24 reject -> R25 allow; Rust allow', '    let h: Wn117 = sa.w.inner\n    let z: i64 = h.r.bump(1i64)\n    return z\n')
add('B9R25_field_w2_ok', 'allow_fix', 'R21 FP fixed: let h = sa.w; h used; R24 reject -> R25 allow; Rust allow', '    let h: W2117 = sa.w\n    let z: i64 = h.inner.r.bump(1i64)\n    return z\n')
add('B9R25_local_field_sibling_ok', 'allow_fix', 'R21 FP fixed: let h = w2.inner; sibling w2.r used; R24 reject -> R25 allow; Rust allow', W2 + '    let h: Wn117 = w2.inner\n    let z: i64 = w2.r.bump(1i64)\n    let y: i64 = h.r.a\n    return z + y\n')
add('B9R25_tuple_sibling_ok', 'allow_fix', 'R21 FP fixed: let h = t.0; sibling t.1 used; R24 reject -> R25 allow; Rust allow', '    let t: (Wn117, i64) = (Wn117(&mut r21, &mut r22), 5i64)\n    let h: Wn117 = t.0\n    let z: i64 = t.1\n    let y: i64 = h.r.a\n    return z + y\n')
add('B9R25_p35d_a_branch_field', 'allow_fix', 'P35d (a): branch field move / else field use; R24 reject -> R25 allow; Rust allow', '    let mut zz: i64 = 0i64\n    if c == 1i64 {\n        sa.arr[0] = sa.w\n    } else {\n        zz = sa.w.inner.r.bump(1i64)\n    }\n    return zz\n')
add('B9R25_p35d_b_both_move', 'allow_fix', 'P35d (b): both branches move sa.w; R24 reject -> R25 allow; Rust allow', '    if c == 1i64 {\n        sa.arr[0] = sa.w\n    } else {\n        sa.arr[0] = sa.w\n    }\n    return 0i64\n')
add('B9R25_p35d_c_field_reinit', 'allow_fix', 'P35d (c): field reinit after move then use; R24 reject -> R25 allow; Rust allow', '    sa.arr[0] = sa.w\n' + '    sa.w = W2117(Wn117(&mut r21, &mut r22), &mut r23, &mut r24)\n    let z: i64 = sa.w.inner.r.bump(1i64)\n    return z\n')
# ---- reject_kept: source reuse / writes / deref / element / R21 ① FP ----
add('B9R25_field_source_reuse_rej', 'reject_kept', 'source field reuse after partial move; R24/R25 reject; Rust E0382', '    let h: Wn117 = sa.w.inner\n    let z: i64 = h.r.a\n    let y: i64 = sa.w.inner.r.bump(1i64)\n    return z + y\n')
add('B9R25_w2_source_reuse_rej', 'reject_kept', 'sa.w source reuse; R24/R25 reject; Rust E0382', '    let h: W2117 = sa.w\n    let z: i64 = h.inner.r.a\n    let y: i64 = sa.w.inner.r.bump(1i64)\n    return z + y\n')
add('B9R25_local_field_reuse_rej', 'reject_kept', 'local field source reuse; R24/R25 reject; Rust E0382', W2 + '    let h: Wn117 = w2.inner\n    let z: i64 = h.r.a\n    let y: i64 = w2.inner.r.bump(1i64)\n    return z + y\n')
add('B9R25_tuple_reuse_rej', 'reject_kept', 'tuple t.0 source reuse; R24/R25 reject; Rust E0382', '    let t: (Wn117, i64) = (Wn117(&mut r21, &mut r22), 5i64)\n    let h: Wn117 = t.0\n    let z: i64 = t.0.r.bump(1i64)\n    let y: i64 = h.r.a\n    return z + y\n')
add('B9R25_branch_move_join_rej', 'reject_kept', 'field move in branch then join use; R24/R25 reject; Rust E0382', '    if c == 1i64 {\n        sa.arr[0] = sa.w\n    }\n    let z: i64 = sa.w.inner.r.bump(1i64)\n    return z\n')
add('B9R25_subfield_write_rej', 'reject_kept', 'write subfield after field move; R24/R25 reject; Rust E0382', '    sa.arr[0] = sa.w\n    sa.w.inner.r.a = 9i64\n    return 0i64\n')
add('B9R25_deref_move_rej', 'reject_kept', 'deref move let h = *r; R24 reject -> R25 reject (E0507); Rust E0507', W2M + '    let r: &mut W2117 = &mut w2\n    let h: W2117 = *r\n    let z: i64 = h.inner.r.a\n    return z\n')
add('B9R25_elem_local_move_rej', 'reject_kept', 'element source local move let h = sa.arr[0].inner; R24/R25 reject; Rust E0508', '    let h: Wn117 = sa.arr[0].inner\n    let z: i64 = h.r.a\n    return z\n')
add('B9R25_cross_local_reuse_rej', 'reject_kept', 'cross-local sa.arr[0]=sb.w; sb.w reuse; R24/R25 reject (E-BORROW-CONFLICT); Rust E0382', '    let mut sb: SA117 = SA117([W2117(Wn117(&mut r21, &mut r22), &mut r23, &mut r24), W2117(Wn117(&mut r25, &mut r26), &mut r27, &mut r28)], W2117(Wn117(&mut r29, &mut r30), &mut r31, &mut r32))\n    sa.arr[0] = sb.w\n    let z: i64 = sa.arr[0].inner.r.bump(1i64)\n    let y: i64 = sb.w.inner.r.bump(1i64)\n    return z + y\n')
add('B9R25_r21_arg_field_fp', 'reject_kept', 'R21 ① FP kept: take_wn(sa.w.inner) rejected; R24/R25 reject; Rust allow (FP -> R26+)', '    let z: i64 = take_wn(sa.w.inner)\n    return z\n')
add('B9R25_r21_arg_elem_rej', 'reject_kept', 'element arg projection take_wn(sa.arr[0].inner); R24/R25 reject; Rust E0508', '    let z: i64 = take_wn(sa.arr[0].inner)\n    return z\n')
# ---- allow: legal keeps ----
add('B9R25_vec_push_legal_ok', 'allow', 'legal vec_push; source unused; Rust allow', '    let mut vv: Vec<W2117> = vec_new()\n' + W2 + '    vec_push(vv, w2)\n    return 0i64\n')
add('B9R25_vec_set_legal_ok', 'allow', 'legal vec_set; source unused; Rust allow', '    let mut vv: Vec<W2117> = vec_new()\n    let w1: W2117 = W2117(Wn117(&mut r21, &mut r22), &mut r23, &mut r24)\n    vec_push(vv, w1)\n' + W2 + '    vec_set(vv, 0usize, w2)\n    return 0i64\n')
add('B9R25_C_target_use_ok', 'allow', 'C target use allowed; Rust allow', '    sa.arr[0] = sa.w\n    let z: i64 = sa.arr[0].inner.r.bump(1i64)\n    return z\n')
add('B9R25_C_target_sibling_ok', 'allow', 'C target+sibling allowed; Rust allow', '    sa.arr[0] = sa.w\n    let z: i64 = sa.arr[0].inner.r.a\n    let y: i64 = sa.arr[1].inner.r.bump(1i64)\n    return z + y\n')
add('B9R25_field_target_sibling_ok', 'allow', 'field target+sibling allowed; Rust allow', '    o.w = sa.w\n    let z: i64 = o.w.inner.r.a\n    let y: i64 = sa.arr[0].inner.r.bump(1i64)\n    return z + y\n')
add('B9R25_branch_excl_local_ok', 'allow', 'CFG branch exclusive local move; Rust allow', W2 + '    let mut zz: i64 = 0i64\n    if c == 1i64 {\n        let h: W2117 = w2\n        zz = h.inner.r.a\n    } else {\n        zz = w2.inner.r.bump(1i64)\n    }\n    return zz\n')
add('B9R25_branch_move_only_ok', 'allow', 'branch move, no later use; Rust allow', W2 + '    let mut zz: i64 = 0i64\n    if c == 1i64 {\n        let h: W2117 = w2\n        zz = h.inner.r.a\n    } else {\n        zz = 0i64\n    }\n    return zz\n')
add('B9R25_sort_heap_proxy_ok', 'allow', 'sort_heap fix proxy: &mut Vec<i64> param index read/write; Rust allow', '    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    let z: i64 = vget(&mut v)\n    vset(&mut v, 3i64)\n    return z + v[0]\n')
add('B9R25_legal_call_move_ok', 'allow', 'legal call move; Rust allow', W2 + '    let z: i64 = take_w2(w2)\n    return z\n')
add('B9R25_entry_reinit_ok', 'allow', 'entry reinit; Rust allow', W2M + '    let h: W2117 = w2\n    w2 = W2117(Wn117(&mut r21, &mut r22), &mut r23, &mut r24)\n    let z: i64 = w2.inner.r.bump(1i64)\n    return z\n')
meta=[]
for n,k,role,body,extra in C:
    src, ex = main(body, extra)
    open(os.path.join(D,n+'.man'),'w',encoding='utf-8',newline='\n').write(BASE+ex+src)
    meta.append({'name':n,'round':'B9R25','kind':k,'role':role})
open(os.path.join(D,'_meta.json'),'w',encoding='utf-8',newline='\n').write(json.dumps(meta,ensure_ascii=False,indent=2)+'\n')
print('wrote',len(C),'B9-R25 probes')
