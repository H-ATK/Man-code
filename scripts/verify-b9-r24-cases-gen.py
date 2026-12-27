import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r24-cases'); os.makedirs(D, exist_ok=True)
BASE = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct P116 { a: i64, b: i64 }
impl P116 {
    fn bump(&mut self, k: i64) i64 {
        self.a += k
        return self.a
    }
}
struct Wn116 { r: &mut P116, s: &mut P116 }
struct W2116 { inner: Wn116, r: &mut P116, s: &mut P116 }
struct O2116 { w: W2116 }
struct OW116 { w: Wn116 }
struct SA116 { arr: [W2116; 2], w: W2116 }
fn take_w2(x: W2116) i64 {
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
    roots = ''.join(f'    let mut r{i}: P116 = P116({i*10}i64, {i*10+1}i64)\n' for i in range(1, 41))
    pre = '    let c: i64 = 1i64\n'
    sa = '    let mut sa: SA116 = SA116([W2116(Wn116(&mut r1, &mut r2), &mut r3, &mut r4), W2116(Wn116(&mut r5, &mut r6), &mut r7, &mut r8)], W2116(Wn116(&mut r9, &mut r10), &mut r11, &mut r12))\n'
    o = '    let mut o: O2116 = O2116(W2116(Wn116(&mut r13, &mut r14), &mut r15, &mut r16))\n'
    return 'fn main() i64 {\n' + roots + pre + sa + o + body + '}\n', extra
C = []
def add(n,k,role,body,extra=''): C.append((n,k,role,body,extra))
W2 = '    let w2: W2116 = W2116(Wn116(&mut r17, &mut r18), &mut r19, &mut r20)\n'
W2M = '    let mut w2: W2116 = W2116(Wn116(&mut r17, &mut r18), &mut r19, &mut r20)\n'
# ---- reject_fix: C fixed (R23 allow -> R24 reject; Rust E0382) ----
add('B9R24_C_same_local_reuse', 'reject_fix', 'C fixed: sa.arr[0]=sa.w; sa.w reused; R23 allow -> R24 reject (Rust E0382)', '    sa.arr[0] = sa.w\n    let z: i64 = sa.w.inner.r.bump(1i64)\n    return z\n')
add('B9R24_C_target_then_reuse', 'reject_fix', 'C fixed: sa.arr[0]=sa.w; target use then sa.w reuse; R23 allow -> R24 reject (Rust E0382)', '    sa.arr[0] = sa.w\n    let z: i64 = sa.arr[0].inner.r.a\n    let y: i64 = sa.w.inner.r.bump(1i64)\n    return z + y\n')
add('B9R24_C_read', 'reject_fix', 'C fixed: sa.arr[0]=sa.w; read sa.w; R23 allow -> R24 reject (Rust E0382)', '    sa.arr[0] = sa.w\n    let z: i64 = sa.w.inner.r.a\n    return z\n')
add('B9R24_C_field_target_reuse', 'reject_fix', 'C field target: o.w=sa.w; sa.w reused; R23 allow -> R24 reject (Rust E0382)', '    o.w = sa.w\n    let z: i64 = o.w.inner.r.a\n    let y: i64 = sa.w.inner.r.a\n    return z + y\n')
# ---- allow_fix: CFG path-sensitive FP narrowed (R23 reject -> R24 allow; Rust allow) ----
add('B9R24_cfg_branch_excl_then', 'allow_fix', 'CFG FP narrowed: if c { move w2 } else { use w2 }; R23 reject -> R24 allow; Rust allow', W2 + '    let mut zz: i64 = 0i64\n    if c == 1i64 {\n        let h: W2116 = w2\n        zz = h.inner.r.a\n    } else {\n        zz = w2.inner.r.bump(1i64)\n    }\n    return zz\n')
add('B9R24_cfg_branch_excl_else', 'allow', 'branch exclusive else-move: R23/R24 allow; Rust allow', W2 + '    let mut zz: i64 = 0i64\n    if c == 1i64 {\n        zz = w2.inner.r.a\n    } else {\n        let h: W2116 = w2\n        zz = h.inner.r.a\n    }\n    return zz\n')
add('B9R24_cfg_both_reinit', 'allow_fix', 'CFG FP narrowed: both branches reinit; R23 reject -> R24 allow; Rust allow', W2M + '    let h: W2116 = w2\n    if c == 1i64 {\n        w2 = W2116(Wn116(&mut r21, &mut r22), &mut r23, &mut r24)\n    } else {\n        w2 = W2116(Wn116(&mut r25, &mut r26), &mut r27, &mut r28)\n    }\n    let z: i64 = w2.inner.r.bump(1i64)\n    return z\n')
add('B9R24_cfg_join_reinit', 'allow_fix', 'CFG FP narrowed: join reinit; R23 reject -> R24 allow; Rust allow', W2M + '    let h: W2116 = w2\n    if c == 1i64 {\n    }\n    w2 = W2116(Wn116(&mut r21, &mut r22), &mut r23, &mut r24)\n    let z: i64 = w2.inner.r.bump(1i64)\n    return z\n')
add('B9R24_cfg_loop_reinit', 'allow_fix', 'CFG FP narrowed: loop { reinit; break } then use; R23 reject -> R24 allow; Rust allow', W2M + '    let h: W2116 = w2\n    loop {\n        w2 = W2116(Wn116(&mut r21, &mut r22), &mut r23, &mut r24)\n        break\n    }\n    let z: i64 = w2.inner.r.bump(1i64)\n    return z\n')
add('B9R24_cfg_call_excl', 'allow_fix', 'CFG FP narrowed: if c { take_w2(w2) } else { use w2 }; R23 reject -> R24 allow; Rust allow', W2 + '    let mut zz: i64 = 0i64\n    if c == 1i64 {\n        zz = take_w2(w2)\n    } else {\n        zz = w2.inner.r.a\n    }\n    return zz\n')
add('B9R24_cfg_both_move', 'allow_fix', 'CFG FP narrowed: both exclusive branches move w2; R23 reject -> R24 allow; Rust allow', W2 + '    let mut zz: i64 = 0i64\n    if c == 1i64 {\n        let h: W2116 = w2\n        zz = h.inner.r.a\n    } else {\n        let h2: W2116 = w2\n        zz = h2.inner.r.a\n    }\n    return zz\n')
# ---- reject_kept: still rejects (Rust E0382 / aligned) ----
add('B9R24_rej_single_branch_reinit', 'reject_kept', 'still reject: only one branch reinit; R23/R24 reject; Rust E0382', W2M + '    let h: W2116 = w2\n    if c == 1i64 {\n        w2 = W2116(Wn116(&mut r21, &mut r22), &mut r23, &mut r24)\n    }\n    let z: i64 = w2.inner.r.bump(1i64)\n    return z\n')
add('B9R24_rej_while_reinit', 'reject_kept', 'still reject: while reinit; R23/R24 reject; Rust E0382', W2M + '    let h: W2116 = w2\n    let mut cc: i64 = 1i64\n    while cc == 1i64 {\n        w2 = W2116(Wn116(&mut r21, &mut r22), &mut r23, &mut r24)\n        cc = 0i64\n    }\n    let z: i64 = w2.inner.r.bump(1i64)\n    return z\n')
add('B9R24_rej_move_branch_join', 'reject_kept', 'still reject: move in branch then join use; R23/R24 reject; Rust E0382', W2 + '    let mut zz: i64 = 0i64\n    if c == 1i64 {\n        let h: W2116 = w2\n        zz = h.inner.r.a\n    }\n    zz = zz + w2.inner.r.a\n    return zz\n')
add('B9R24_rej_call_branch_join', 'reject_kept', 'still reject: call move in branch then join use; R23/R24 reject; Rust E0382', W2 + '    let mut zz: i64 = 0i64\n    if c == 1i64 {\n        zz = take_w2(w2)\n    }\n    zz = zz + w2.inner.r.a\n    return zz\n')
add('B9R24_rej_else_use_moved', 'reject_kept', 'still reject: then reinit, else uses moved w2; R23/R24 reject; Rust E0382', W2M + '    let h: W2116 = w2\n    let mut zz: i64 = 0i64\n    if c == 1i64 {\n        w2 = W2116(Wn116(&mut r21, &mut r22), &mut r23, &mut r24)\n    } else {\n        zz = w2.inner.r.a\n    }\n    return zz\n')
add('B9R24_rej_cross_local_reuse', 'reject_kept', 'still reject: cross-local sa.arr[0]=sb.w; sb.w reuse; R23/R24 reject (E-BORROW-CONFLICT); Rust E0382', '    let mut sb: SA116 = SA116([W2116(Wn116(&mut r21, &mut r22), &mut r23, &mut r24), W2116(Wn116(&mut r25, &mut r26), &mut r27, &mut r28)], W2116(Wn116(&mut r29, &mut r30), &mut r39, &mut r40))\n    sa.arr[0] = sb.w\n    let z: i64 = sa.arr[0].inner.r.bump(1i64)\n    let y: i64 = sb.w.inner.r.bump(1i64)\n    return z + y\n')
# ---- allow: C target/sibling, legal moves, sort_heap, branch patterns, container legal ----
add('B9R24_C_target_use', 'allow', 'C target use allowed: sa.arr[0]=sa.w; sa.arr[0] used; Rust allow', '    sa.arr[0] = sa.w\n    let z: i64 = sa.arr[0].inner.r.bump(1i64)\n    return z\n')
add('B9R24_C_target_sibling', 'allow', 'C target+sibling allowed: sa.arr[0]=sa.w; arr[0] and arr[1] used; Rust allow', '    sa.arr[0] = sa.w\n    let z: i64 = sa.arr[0].inner.r.a\n    let y: i64 = sa.arr[1].inner.r.bump(1i64)\n    return z + y\n')
add('B9R24_C_field_target_sibling', 'allow', 'C field target+sibling allowed: o.w=sa.w; o.w and sa.arr[0] used; Rust allow', '    o.w = sa.w\n    let z: i64 = o.w.inner.r.a\n    let y: i64 = sa.arr[0].inner.r.bump(1i64)\n    return z + y\n')
add('B9R24_legal_call_move', 'allow', 'keep allow: let z = take_w2(w2); return z (Rust allow)', W2 + '    let z: i64 = take_w2(w2)\n    return z\n')
add('B9R24_entry_reinit_ok', 'allow', 'keep allow: entry reinit w2=W2(..); w2 used (Rust allow)', W2M + '    let h: W2116 = w2\n    w2 = W2116(Wn116(&mut r21, &mut r22), &mut r23, &mut r24)\n    let z: i64 = w2.inner.r.bump(1i64)\n    return z\n')
add('B9R24_vec_i64_param_index_ok', 'allow', 'sort_heap fix proxy: &mut Vec<i64> param index read/write; Rust allow', '    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    let z: i64 = vget(&mut v)\n    vset(&mut v, 3i64)\n    return z + v[0]\n')
add('B9R24_branch_no_move_ok', 'allow', 'branch without moves allowed; Rust allow', W2 + '    let mut zz: i64 = 0i64\n    if c == 1i64 {\n        zz = w2.inner.r.a\n    } else {\n        zz = w2.inner.r.bump(1i64)\n    }\n    return zz\n')
add('B9R24_branch_move_only_ok', 'allow', 'move in branch, no use after; Rust allow', W2 + '    let mut zz: i64 = 0i64\n    if c == 1i64 {\n        let h: W2116 = w2\n        zz = h.inner.r.a\n    } else {\n        zz = 0i64\n    }\n    return zz\n')
add('B9R24_vec_push_legal_ok', 'allow', 'container API legal: vec_push(vv,w2); vv[0] used; R24 allow; Rust allow', '    let mut vv: Vec<W2116> = vec_new()\n' + W2 + '    vec_push(vv, w2)\n    let z: i64 = vv[0].inner.r.bump(1i64)\n    return z\n')
add('B9R24_resid_vec_push_reuse', 'allow', 'RESIDUAL FN container API (R25+): vec_push(vv,w2); w2 reused; R23/R24 allow; Rust E0382', '    let mut vv: Vec<W2116> = vec_new()\n' + W2 + '    vec_push(vv, w2)\n    let y: i64 = w2.inner.r.a\n    return y\n')
# ---- R21 FP kept ----
add('B9R24_r21_fp_sa_w_inner', 'reject_kept', 'R21 FP kept: let h = sa.w.inner; R21/R22/R23/R24 reject; Rust allow', '    let h: Wn116 = sa.w.inner\n    let z: i64 = h.r.bump(1i64)\n    return z\n')
add('B9R24_r21_fp_tuple_local', 'reject_kept', 'R21 FP kept: let h = t.0; R21..R24 reject; Rust allow', '    let t: (Wn116, i64) = (Wn116(&mut r17, &mut r18), 5i64)\n    let h: Wn116 = t.0\n    let z: i64 = h.r.bump(1i64)\n    return z\n')
meta=[]
for n,k,role,body,extra in C:
    src, ex = main(body, extra)
    open(os.path.join(D,n+'.man'),'w',encoding='utf-8',newline='\n').write(BASE+ex+src)
    meta.append({'name':n,'round':'B9R24','kind':k,'role':role})
open(os.path.join(D,'_meta.json'),'w',encoding='utf-8',newline='\n').write(json.dumps(meta,ensure_ascii=False,indent=2)+'\n')
print('wrote',len(C),'B9-R24 probes')
