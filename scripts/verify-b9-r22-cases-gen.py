import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r22-cases'); os.makedirs(D, exist_ok=True)
BASE = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct P113 { a: i64, b: i64 }
impl P113 {
    fn bump(&mut self, k: i64) i64 {
        self.a += k
        return self.a
    }
}
struct Wn113 { r: &mut P113, s: &mut P113 }
struct W2113 { inner: Wn113, r: &mut P113, s: &mut P113 }
struct O113 { w: W2113 }
struct OW113 { w: Wn113 }
struct SA113 { arr: [W2113; 2], w: W2113 }
struct SP113 { a: &mut i64, b: &mut i64 }
fn take_w2(x: W2113) i64 {
    return x.inner.r.a
}
fn take_wn(x: Wn113) i64 {
    return x.r.a
}
'''
def main(body):
    roots = ''.join(f'    let mut r{i}: P113 = P113({i*10}i64, {i*10+1}i64)\n' for i in range(1, 31))
    special = '    let mut za: i64 = 1i64\n    let mut wb: i64 = 2i64\n    let mut xc: i64 = 3i64\n    let mut yd: i64 = 4i64\n    let mut ze: i64 = 5i64\n    let mut wf: i64 = 6i64\n'
    sa = '    let mut sa: SA113 = SA113([W2113(Wn113(&mut r1, &mut r2), &mut r3, &mut r4), W2113(Wn113(&mut r5, &mut r6), &mut r7, &mut r8)], W2113(Wn113(&mut r9, &mut r10), &mut r11, &mut r12))\n'
    return 'fn main() i64 {\n' + roots + special + sa + body + '}\n'
C = []
def add(n,k,role,body): C.append((n,k,role,main(body)))
W2 = '    let w2: W2113 = W2113(Wn113(&mut r13, &mut r14), &mut r15, &mut r16)\n'
# ---- fixed (R21 allow -> R22 reject; Rust E0382) ----
add('B9R22_use_after_let_move', 'reject_fix', 'R22 fix: bare local W2 move then source reuse; R21 allow -> R22 reject (Rust E0382)', W2 + '    let h: W2113 = w2\n    let z: i64 = h.inner.r.bump(1i64)\n    let y: i64 = w2.inner.r.bump(1i64)\n    return z + y\n')
add('B9R22_use_after_wn_move', 'reject_fix', 'R22 fix: bare local Wn move then source reuse; R21 allow -> R22 reject (Rust E0382)', '    let w: Wn113 = Wn113(&mut r13, &mut r14)\n    let h: Wn113 = w\n    let z: i64 = h.r.bump(1i64)\n    let y: i64 = w.r.bump(1i64)\n    return z + y\n')
add('B9R22_use_after_agg_move', 'reject_fix', 'R22 fix: O113(w2) aggregate move then source reuse; R21 allow -> R22 reject (Rust E0382)', W2 + '    let o: O113 = O113(w2)\n    let z: i64 = o.w.inner.r.bump(1i64)\n    let y: i64 = w2.inner.r.bump(1i64)\n    return z + y\n')
add('B9R22_use_after_tuple_move', 'reject_fix', 'R22 fix: tuple move then source reuse; R21 allow -> R22 reject (Rust E0382)', W2 + '    let t: (W2113, i64) = (w2, 5i64)\n    let z: i64 = t.0.inner.r.a\n    let y: i64 = w2.inner.r.a\n    return z + y\n')
add('B9R22_read_moved_field', 'reject_fix', 'R22 fix: read moved field; R21 allow -> R22 reject (Rust E0382)', W2 + '    let h: W2113 = w2\n    let y: i64 = w2.inner.r.a\n    return y\n')
add('B9R22_write_moved_field', 'reject_fix', 'R22 fix: write moved field; R21 allow -> R22 reject (Rust E0382)', W2 + '    let h: W2113 = w2\n    w2.inner.r.a = 9i64\n    return h.inner.r.a\n')
add('B9R22_double_move', 'reject_fix', 'R22 fix: second move of same source; R21 allow -> R22 reject (Rust E0382)', W2 + '    let h: W2113 = w2\n    let o: O113 = O113(w2)\n    let z: i64 = h.inner.r.a + o.w.inner.r.a\n    return z\n')
add('B9R22_sa_w_eq_w', 'reject_fix', 'P35b correction: sa.w = w2 (bare local -> field) source reused; R21 allow -> R22 reject (Rust E0382)', W2 + '    sa.w = w2\n    let z: i64 = sa.w.inner.r.bump(1i64)\n    let y: i64 = w2.inner.r.bump(1i64)\n    return z + y\n')
add('B9R22_sa_arr0_eq_w', 'reject_fix', 'P35b correction: sa.arr[0] = w2 (bare local -> element) source reused; R21 allow -> R22 reject (Rust E0382)', W2 + '    sa.arr[0] = w2\n    let z: i64 = sa.arr[0].inner.r.bump(1i64)\n    let y: i64 = w2.inner.r.bump(1i64)\n    return z + y\n')
add('B9R22_sa_winner_eq_w', 'reject_fix', 'P35b correction: sa.w.inner = w (bare Wn -> field) source reused; R21 allow -> R22 reject (Rust E0382)', '    let w: Wn113 = Wn113(&mut r13, &mut r14)\n    sa.w.inner = w\n    let z: i64 = sa.w.inner.r.bump(1i64)\n    let y: i64 = w.r.bump(1i64)\n    return z + y\n')
add('B9R22_move_chain_source_use', 'reject_fix', 'R22 fix: a=b then b reused; R21 allow -> R22 reject (Rust E0382)', '    let mut a: SP113 = SP113(&mut za, &mut wb)\n    let b: SP113 = SP113(&mut xc, &mut yd)\n    a = b\n    *b.a = 9i64\n    return 0i64\n')
# ---- legal moves / chain / aggregate (R21 allow -> R22 allow; Rust allow) ----
add('B9R22_legal_let_move', 'allow', 'keep allow: let h = w2; source unused (Rust allow)', W2 + '    let h: W2113 = w2\n    let z: i64 = h.inner.r.bump(1i64)\n    return z\n')
add('B9R22_legal_wn_move', 'allow', 'keep allow: let h = w; source unused (Rust allow)', '    let w: Wn113 = Wn113(&mut r13, &mut r14)\n    let h: Wn113 = w\n    let z: i64 = h.r.bump(1i64)\n    return z\n')
add('B9R22_move_chain_ok', 'allow', 'keep allow: a=b; c=a; *c.a=9 (Rust allow)', '    let mut a: SP113 = SP113(&mut za, &mut wb)\n    let b: SP113 = SP113(&mut xc, &mut yd)\n    a = b\n    let mut c: SP113 = SP113(&mut ze, &mut wf)\n    c = a\n    *c.a = 9i64\n    return *c.b\n')
add('B9R22_legal_agg_move', 'allow', 'keep allow: O113(w2); source unused (Rust allow)', W2 + '    let o: O113 = O113(w2)\n    let z: i64 = o.w.inner.r.bump(1i64)\n    return z\n')
add('B9R22_sa_w_eq_w_unused', 'allow', 'P35b correction: sa.w = w2 with source unused -> allow (Rust allow)', W2 + '    sa.w = w2\n    let z: i64 = sa.w.inner.r.bump(1i64)\n    return z\n')
add('B9R22_sa_winner_eq_w_unused', 'allow', 'P35b correction: sa.w.inner = w with source unused -> allow (Rust allow)', '    let w: Wn113 = Wn113(&mut r13, &mut r14)\n    sa.w.inner = w\n    let z: i64 = sa.w.inner.r.bump(1i64)\n    return z\n')
# ---- still residual: element source -> field/element (R21 allow -> R22 allow; Rust E0508) ----
add('B9R22_resid_elem_to_field_w2', 'allow', 'RESIDUAL FN (IR-83 OPEN; R23+): sa.w = sa.arr[0]; R21/R22 allow; Rust E0508', '    sa.w = sa.arr[0]\n    let z: i64 = sa.w.inner.r.bump(1i64)\n    return z\n')
add('B9R22_resid_elem_to_elem', 'allow', 'RESIDUAL FN (IR-83 OPEN; R23+): sa.arr[0] = sa.arr[1]; R21/R22 allow; Rust E0508', '    sa.arr[0] = sa.arr[1]\n    let z: i64 = sa.arr[0].inner.r.bump(1i64)\n    return z\n')
add('B9R22_resid_elem_to_field_wn', 'allow', 'RESIDUAL FN (IR-83 OPEN; R23+): o.w = sa.arr[0].inner; R21/R22 allow; Rust E0508', '    let mut o: OW113 = OW113(Wn113(&mut r13, &mut r14))\n    o.w = sa.arr[0].inner\n    let z: i64 = o.w.r.bump(1i64)\n    return z\n')
add('B9R22_resid_local_arr_elem_to_elem', 'allow', 'RESIDUAL FN (IR-83 OPEN; R23+): a[0] = sa.arr[0].inner; R21/R22 allow; Rust E0508', '    let mut a: [Wn113; 1] = [Wn113(&mut r13, &mut r14)]\n    a[0] = sa.arr[0].inner\n    let z: i64 = a[0].r.bump(1i64)\n    return z\n')
# ---- P35b new FN A: call-arg move untracked (R22 allow; Rust E0382) ----
add('B9R22_fnA_callarg_then_use', 'allow', 'P35b NEW FN A (IR-83; R23+): take_w2(w2); w2 reused; R22 allow; Rust E0382', W2 + '    let z: i64 = take_w2(w2)\n    let y: i64 = w2.inner.r.bump(1i64)\n    return z + y\n')
add('B9R22_fnA_callarg_then_move', 'allow', 'P35b NEW FN A (IR-83; R23+): take_w2(w2); let h = w2; R22 allow; Rust E0382', W2 + '    let z: i64 = take_w2(w2)\n    let h: W2113 = w2\n    return h.inner.r.a + z\n')
add('B9R22_fnA_callarg_then_read', 'allow', 'P35b NEW FN A (IR-83; R23+): take_w2(w2); read w2; R22 allow; Rust E0382', W2 + '    let z: i64 = take_w2(w2)\n    let y: i64 = w2.inner.r.a\n    return z + y\n')
# ---- P35b new FN B: if/while reinit clears moved too broadly (R22 allow; Rust E0382) ----
add('B9R22_fnB_if_reinit_then_use', 'allow', 'P35b NEW FN B (IR-83; R23+): if c { w2=... } may not run; w2 used after; R22 allow; Rust E0382', '    let mut w2: W2113 = W2113(Wn113(&mut r13, &mut r14), &mut r15, &mut r16)\n' + '    let h: W2113 = w2\n    let c: i64 = 1i64\n    if c == 1i64 {\n        w2 = W2113(Wn113(&mut r17, &mut r18), &mut r19, &mut r20)\n    }\n    let z: i64 = w2.inner.r.bump(1i64)\n    return z\n')
add('B9R22_fnB_while_reinit_then_use', 'allow', 'P35b NEW FN B (IR-83; R23+): while c { w2=... } may not run; w2 used after; R22 allow; Rust E0382', '    let mut w2: W2113 = W2113(Wn113(&mut r13, &mut r14), &mut r15, &mut r16)\n' + '    let h: W2113 = w2\n    let mut c: i64 = 1i64\n    while c == 1i64 {\n        w2 = W2113(Wn113(&mut r17, &mut r18), &mut r19, &mut r20)\n        c = 0i64\n    }\n    let z: i64 = w2.inner.r.bump(1i64)\n    return z\n')
# ---- path-insensitive FP: exclusive branches move/use (R21 allow -> R22 reject; Rust allow) ----
add('B9R22_path_branch_exclusive_fp', 'reject_fix', 'FP path-insensitive (R23+): if c { move w2 } else { use w2 } exclusive; R21 allow -> R22 reject; Rust allow', '    let mut w2: W2113 = W2113(Wn113(&mut r13, &mut r14), &mut r15, &mut r16)\n    let c: i64 = 1i64\n    let mut z: i64 = 0i64\n    if c == 1i64 {\n        let h: W2113 = w2\n        z = h.inner.r.bump(1i64)\n    } else {\n        z = w2.inner.r.bump(1i64)\n    }\n    return z\n')
# ---- R21 FP kept (R21 reject -> R22 reject; Rust allow) ----
add('B9R22_r21_fp_local_partial', 'reject_kept', 'R21 FP kept (R23+): let h: Wn113 = sa.w.inner; R21/R22 reject; Rust allow', '    let h: Wn113 = sa.w.inner\n    let z: i64 = h.r.bump(1i64)\n    return z\n')
add('B9R22_r21_fp_tuple_local', 'reject_kept', 'R21 FP kept (R23+): let h = t.0; R21/R22 reject; Rust allow', '    let t: (Wn113, i64) = (Wn113(&mut r13, &mut r14), 5i64)\n    let h: Wn113 = t.0\n    let z: i64 = h.r.bump(1i64)\n    return z\n')
meta=[]
for n,k,role,src in C:
    open(os.path.join(D,n+'.man'),'w',encoding='utf-8',newline='\n').write(BASE+src)
    meta.append({'name':n,'round':'B9R22','kind':k,'role':role})
open(os.path.join(D,'_meta.json'),'w',encoding='utf-8',newline='\n').write(json.dumps(meta,ensure_ascii=False,indent=2)+'\n')
print('wrote',len(C),'B9-R22 probes')
