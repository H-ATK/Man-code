import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r23-cases'); os.makedirs(D, exist_ok=True)
BASE = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct P115 { a: i64, b: i64 }
impl P115 {
    fn bump(&mut self, k: i64) i64 {
        self.a += k
        return self.a
    }
}
struct Wn115 { r: &mut P115, s: &mut P115 }
struct W2115 { inner: Wn115, r: &mut P115, s: &mut P115 }
struct OW115 { w: Wn115 }
struct O2115 { w: W2115 }
struct SA115 { arr: [W2115; 2], w: W2115 }
fn take_w2(x: W2115) i64 {
    return x.inner.r.a
}
fn vget(v: &mut Vec<i64>) i64 {
    return v[0]
}
fn vset(v: &mut Vec<i64>, x: i64) {
    v[0] = x
}
'''
def main(body, extra=''):
    roots = ''.join(f'    let mut r{i}: P115 = P115({i*10}i64, {i*10+1}i64)\n' for i in range(1, 31))
    sa = '    let mut sa: SA115 = SA115([W2115(Wn115(&mut r1, &mut r2), &mut r3, &mut r4), W2115(Wn115(&mut r5, &mut r6), &mut r7, &mut r8)], W2115(Wn115(&mut r9, &mut r10), &mut r11, &mut r12))\n'
    return 'fn main() i64 {\n' + roots + sa + body + '}\n', extra
C = []
def add(n,k,role,body,extra=''): C.append((n,k,role,body,extra))
W2 = '    let w2: W2115 = W2115(Wn115(&mut r13, &mut r14), &mut r15, &mut r16)\n'
SB = '    let mut sb: SA115 = SA115([W2115(Wn115(&mut r15, &mut r16), &mut r17, &mut r18), W2115(Wn115(&mut r19, &mut r20), &mut r21, &mut r22)], W2115(Wn115(&mut r23, &mut r24), &mut r25, &mut r26))\n'
# ---- reject_fix: R22 allow -> R23 reject (Rust E0508/E0382) ----
add('B9R23_elem_to_field_w2', 'reject_fix', '① elem->field: o.w = sa.arr[0]; R22 allow -> R23 reject (Rust E0508)', '    let mut o: O2115 = O2115(W2115(Wn115(&mut r17, &mut r18), &mut r19, &mut r20))\n    o.w = sa.arr[0]\n    let z: i64 = o.w.inner.r.bump(1i64)\n    return z\n')
add('B9R23_elem_to_field_sa_w', 'reject_fix', '① elem->field: sa.w = sa.arr[0]; R22 allow -> R23 reject (Rust E0508)', '    sa.w = sa.arr[0]\n    let z: i64 = sa.w.inner.r.bump(1i64)\n    return z\n')
add('B9R23_elem_to_elem', 'reject_fix', '① elem->elem: sa.arr[0] = sa.arr[1]; R22 allow -> R23 reject (Rust E0508)', '    sa.arr[0] = sa.arr[1]\n    let z: i64 = sa.arr[0].inner.r.bump(1i64)\n    return z\n')
add('B9R23_elem_to_field_wn', 'reject_fix', '① elem->field Wn: ow.w = sa.arr[0].inner; R22 allow -> R23 reject (Rust E0508)', '    let mut ow: OW115 = OW115(Wn115(&mut r17, &mut r18))\n    ow.w = sa.arr[0].inner\n    let z: i64 = ow.w.r.bump(1i64)\n    return z\n')
add('B9R23_elem_to_elem_wn', 'reject_fix', '① elem->elem Wn: aw[0] = sa.arr[0].inner; R22 allow -> R23 reject (Rust E0508)', '    let mut aw: [Wn115; 1] = [Wn115(&mut r17, &mut r18)]\n    aw[0] = sa.arr[0].inner\n    let z: i64 = aw[0].r.bump(1i64)\n    return z\n')
add('B9R23_elem_to_elem_w2', 'reject_fix', '① elem->elem W2: a[0] = sa.arr[0]; R22 allow -> R23 reject (Rust E0508)', '    let mut a: [W2115; 1] = [W2115(Wn115(&mut r17, &mut r18), &mut r19, &mut r20)]\n    a[0] = sa.arr[0]\n    let z: i64 = a[0].inner.r.bump(1i64)\n    return z\n')
add('B9R23_fnA_callarg_reuse', 'reject_fix', 'A call-arg move: take_w2(w2); w2 reused; R22 allow -> R23 reject (Rust E0382)', W2 + '    let z: i64 = take_w2(w2)\n    let y: i64 = w2.inner.r.bump(1i64)\n    return z + y\n')
add('B9R23_fnA_callarg_then_move', 'reject_fix', 'A call-arg move: take_w2(w2); let h = w2; R22 allow -> R23 reject (Rust E0382)', W2 + '    let z: i64 = take_w2(w2)\n    let h: W2115 = w2\n    return z + h.inner.r.a\n')
add('B9R23_fnB_if_reinit', 'reject_fix', 'B if reinit after move: if c { w2=W2 } w2 used; R22 allow -> R23 reject (Rust E0382)', '    let mut w2: W2115 = W2115(Wn115(&mut r13, &mut r14), &mut r15, &mut r16)\n    let h: W2115 = w2\n    let c: i64 = 1i64\n    if c == 1i64 {\n        w2 = W2115(Wn115(&mut r17, &mut r18), &mut r19, &mut r20)\n    }\n    let z: i64 = w2.inner.r.bump(1i64)\n    return z\n')
add('B9R23_fnB_while_reinit', 'reject_fix', 'B while reinit after move: while c { w2=W2; c=0 } w2 used; R22 allow -> R23 reject (Rust E0382)', '    let mut w2: W2115 = W2115(Wn115(&mut r13, &mut r14), &mut r15, &mut r16)\n    let h: W2115 = w2\n    let mut c: i64 = 1i64\n    while c == 1i64 {\n        w2 = W2115(Wn115(&mut r17, &mut r18), &mut r19, &mut r20)\n        c = 0i64\n    }\n    let z: i64 = w2.inner.r.bump(1i64)\n    return z\n')
# ---- FP: entry-block-external reinit (R22 allow -> R23 reject; Rust allow) ----
add('B9R23_fp_both_branch_reinit', 'reject_fix', 'FP (R24+): both branches reinit; R22 allow -> R23 reject; Rust allow', '    let mut w2: W2115 = W2115(Wn115(&mut r13, &mut r14), &mut r15, &mut r16)\n    let h: W2115 = w2\n    let c: i64 = 1i64\n    if c == 1i64 {\n        w2 = W2115(Wn115(&mut r17, &mut r18), &mut r19, &mut r20)\n    } else {\n        w2 = W2115(Wn115(&mut r21, &mut r22), &mut r23, &mut r24)\n    }\n    let z: i64 = w2.inner.r.bump(1i64)\n    return z\n')
add('B9R23_fp_join_reinit', 'reject_fix', 'FP (R24+): join-block reinit after if; R22 allow -> R23 reject; Rust allow', '    let mut w2: W2115 = W2115(Wn115(&mut r13, &mut r14), &mut r15, &mut r16)\n    let h: W2115 = w2\n    let c: i64 = 1i64\n    if c == 1i64 {\n    }\n    w2 = W2115(Wn115(&mut r17, &mut r18), &mut r19, &mut r20)\n    let z: i64 = w2.inner.r.bump(1i64)\n    return z\n')
add('B9R23_fp_loop_reinit', 'reject_fix', 'FP (R24+): loop { reinit; break } then w2 use; R22 allow -> R23 reject; Rust allow', '    let mut w2: W2115 = W2115(Wn115(&mut r13, &mut r14), &mut r15, &mut r16)\n    let h: W2115 = w2\n    loop {\n        w2 = W2115(Wn115(&mut r17, &mut r18), &mut r19, &mut r20)\n        break\n    }\n    let z: i64 = w2.inner.r.bump(1i64)\n    return z\n')
# ---- reject_kept: FP / aligned rejects ----
add('B9R23_fp_path_exclusive', 'reject_kept', 'FP path-insensitive (R24+): if move / else use exclusive; R22/R23 reject; Rust allow', '    let mut w2: W2115 = W2115(Wn115(&mut r13, &mut r14), &mut r15, &mut r16)\n    let c: i64 = 1i64\n    let mut z: i64 = 0i64\n    if c == 1i64 {\n        let h: W2115 = w2\n        z = h.inner.r.bump(1i64)\n    } else {\n        z = w2.inner.r.bump(1i64)\n    }\n    return z\n')
add('B9R23_cross_local_reuse', 'reject_kept', 'cross-local sa.arr[0]=sb.w + sb.w reuse: R22/R23 reject (E-BORROW-CONFLICT); Rust E0382; aligned reject (not FN); C is same-local only', SB + '    sa.arr[0] = sb.w\n    let z: i64 = sa.arr[0].inner.r.bump(1i64)\n    let y: i64 = sb.w.inner.r.bump(1i64)\n    return z + y\n')
add('B9R23_r21_fp_sa_w_inner', 'reject_kept', 'R21 FP kept: let h = sa.w.inner; R21/R22/R23 reject; Rust allow', '    let h: Wn115 = sa.w.inner\n    let z: i64 = h.r.bump(1i64)\n    return z\n')
add('B9R23_r21_fp_tuple_local', 'reject_kept', 'R21 FP kept: let h = t.0; R21/R22/R23 reject; Rust allow', '    let t: (Wn115, i64) = (Wn115(&mut r13, &mut r14), 5i64)\n    let h: Wn115 = t.0\n    let z: i64 = h.r.bump(1i64)\n    return z\n')
# ---- allow: legal keeps + residual FN ----
add('B9R23_legal_call_move', 'allow', 'keep allow: let z = take_w2(w2); return z (Rust allow)', W2 + '    let z: i64 = take_w2(w2)\n    return z\n')
add('B9R23_entry_reinit_ok', 'allow', 'keep allow: entry-block reinit w2=W2(..) after move; w2 used (Rust allow)', '    let mut w2: W2115 = W2115(Wn115(&mut r13, &mut r14), &mut r15, &mut r16)\n    let h: W2115 = w2\n    w2 = W2115(Wn115(&mut r17, &mut r18), &mut r19, &mut r20)\n    let z: i64 = w2.inner.r.bump(1i64)\n    return z\n')
add('B9R23_field_to_field_ok', 'allow', 'keep allow: o.w = sa.w (field->field rehang) (Rust allow)', '    let mut o: O2115 = O2115(W2115(Wn115(&mut r17, &mut r18), &mut r19, &mut r20))\n    o.w = sa.w\n    let z: i64 = o.w.inner.r.bump(1i64)\n    return z\n')
add('B9R23_field_bare_move_ok', 'allow', 'keep allow: o.w = w2 field target bare local, source unused (Rust allow)', W2 + '    let mut o: O2115 = O2115(W2115(Wn115(&mut r17, &mut r18), &mut r19, &mut r20))\n    o.w = w2\n    let z: i64 = o.w.inner.r.bump(1i64)\n    return z\n')
add('B9R23_vec_i64_local_index_ok', 'allow', 'sort_heap fix proxy: local Vec<i64> index read/write (Rust allow)', '    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    let zz: i64 = v[0]\n    v[0] = v[1]\n    return zz + v[0]\n')
add('B9R23_vec_i64_param_index_ok', 'allow', 'sort_heap fix proxy: &mut Vec<i64> param index read/write via helpers (Rust allow)', '    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    let z: i64 = vget(&mut v)\n    vset(&mut v, 3i64)\n    return z + v[0]\n')
add('B9R23_aw_elem_field_wn_ok', 'allow', 'legal allow: aw[0] = sa.w.inner (Wn element target <- field source, source unused); Rust allow; P35c note clarified (sa.arr[0]=sa.w.inner is type mismatch)', '    let mut aw: [Wn115; 1] = [Wn115(&mut r13, &mut r14)]\n    aw[0] = sa.w.inner\n    let z: i64 = aw[0].r.bump(1i64)\n    return z\n')
add('B9R23_cross_local_unused_ok', 'allow', 'legal allow: sa.arr[0] = sb.w (cross-local field source, sb unused); Rust allow', SB + '    sa.arr[0] = sb.w\n    let z: i64 = sa.arr[0].inner.r.bump(1i64)\n    return z\n')
add('B9R23_residC_same_local_reuse', 'allow', 'RESIDUAL FN C (IR-83 OPEN; R24+): sa.arr[0]=sa.w; ...; sa.w.inner.r.bump(1); R22/R23 allow; Rust E0382', '    sa.arr[0] = sa.w\n    let z: i64 = sa.arr[0].inner.r.bump(1i64)\n    let y: i64 = sa.w.inner.r.bump(1i64)\n    return z + y\n')
add('B9R23_vec_w2_legal_ok', 'allow', 'container API legal: vec_push(vv, w2); vv[0] use; R23 allow; Rust allow', '    let mut vv: Vec<W2115> = vec_new()\n' + W2 + '    vec_push(vv, w2)\n    let z: i64 = vv[0].inner.r.bump(1i64)\n    return z\n')
add('B9R23_resid_vec_w2_reuse', 'allow', 'RESIDUAL FN container API (IR-83/GAP-03; R24+): vec_push(vv, w2); w2 reused; R23 allow; Rust E0382', '    let mut vv: Vec<W2115> = vec_new()\n' + W2 + '    vec_push(vv, w2)\n    let y: i64 = w2.inner.r.a\n    return y\n')
meta=[]
for n,k,role,body,extra in C:
    src, ex = main(body, extra)
    open(os.path.join(D,n+'.man'),'w',encoding='utf-8',newline='\n').write(BASE+ex+src)
    meta.append({'name':n,'round':'B9R23','kind':k,'role':role})
open(os.path.join(D,'_meta.json'),'w',encoding='utf-8',newline='\n').write(json.dumps(meta,ensure_ascii=False,indent=2)+'\n')
print('wrote',len(C),'B9-R23 probes')
