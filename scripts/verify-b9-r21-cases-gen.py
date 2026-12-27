import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r21-cases'); os.makedirs(D, exist_ok=True)
BASE = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct P112 { a: i64, b: i64 }
impl P112 {
    fn bump(&mut self, k: i64) i64 {
        self.a += k
        return self.a
    }
}
struct Wn112 { r: &mut P112, s: &mut P112 }
struct W2112 { inner: Wn112, r: &mut P112, s: &mut P112 }
struct SA112 { arr: [W2112; 2], w: W2112 }
struct O112 { w: Wn112 }
fn take_wn(x: &mut Wn112) i64 {
    return x.r.bump(1i64)
}
fn take_val(x: Wn112) i64 {
    return x.r.a
}
'''
def main(body):
    roots = ''.join(f'    let mut r{i}: P112 = P112({i * 10}i64, {i * 10 + 1}i64)\n' for i in range(1, 29))
    sa = '    let mut sa: SA112 = SA112([W2112(Wn112(&mut r1, &mut r2), &mut r3, &mut r4), W2112(Wn112(&mut r5, &mut r6), &mut r7, &mut r8)], W2112(Wn112(&mut r9, &mut r10), &mut r11, &mut r12))\n'
    return 'fn main() i64 {\n' + roots + sa + body + '}\n'
C = []
def add(n, k, role, body): C.append((n, k, role, main(body)))
# rejects (R20 allow -> R21 reject)
add('B9R21_wn_from_elem_keep', 'reject_fix', 'new FN closed: let h: Wn112 = sa.arr[0].inner; R20 allow -> R21 reject (Rust E0508)', '    let h: Wn112 = sa.arr[0].inner\n    let z: i64 = h.r.bump(1i64)\n    return z\n')
add('B9R21_wn_elem_alias_keep', 'reject_fix', 'new FN closed: copy element inner + source reuse R20 allow -> R21 reject (Rust E0508)', '    let h: Wn112 = sa.arr[0].inner\n    let z: i64 = h.r.bump(1i64)\n    let w: i64 = sa.arr[0].inner.r.bump(1i64)\n    return z + w\n')
add('B9R21_w2_from_elem_keep', 'reject_fix', 'new FN closed: let h: W2112 = sa.arr[0] R20 allow -> R21 reject (Rust E0508)', '    let h: W2112 = sa.arr[0]\n    let z: i64 = h.inner.r.bump(1i64)\n    return z\n')
add('B9R21_wn_from_field_fp', 'reject_fix', 'FP->R22+: let h = sa.w.inner (Rust allow partial move; R20 allow -> R21 conservative reject)', '    let h: Wn112 = sa.w.inner\n    let z: i64 = h.r.bump(1i64)\n    return z\n')
add('B9R21_w2_from_field_fp', 'reject_fix', 'FP->R22+: let h: W2112 = sa.w (Rust allow partial move; R20 allow -> R21 conservative reject)', '    let h: W2112 = sa.w\n    let z: i64 = h.inner.r.bump(1i64)\n    return z\n')
add('B9R21_wn_local_field_fp', 'reject_fix', 'FP->R22+: let w2 = W2112(...); let h = w2.inner (Rust allow partial move; R20 allow -> R21 reject)', '    let w2: W2112 = W2112(Wn112(&mut r13, &mut r14), &mut r15, &mut r16)\n    let h: Wn112 = w2.inner\n    let z: i64 = h.r.bump(1i64)\n    return z\n')
add('B9R21_wn_tuple_fp', 'reject_fix', 'FP->R22+: let t: (Wn112, i64) = (...); let h = t.0 (Rust allow partial move; R20 allow -> R21 reject)', '    let t: (Wn112, i64) = (Wn112(&mut r17, &mut r18), 5i64)\n    let h: Wn112 = t.0\n    let z: i64 = h.r.bump(1i64)\n    return z\n')
add('B9R21_wn_local_array_keep', 'reject_fix', 'new FN closed: let a: [Wn112;1] = [...]; let h = a[0] R20 allow -> R21 reject (Rust E0508)', '    let a: [Wn112; 1] = [Wn112(&mut r19, &mut r20)]\n    let h: Wn112 = a[0]\n    let z: i64 = h.r.bump(1i64)\n    return z\n')
add('B9R21_call_arg_keep', 'reject_fix', 'new FN closed: take_val(sa.arr[0].inner) R20 allow -> R21 reject (Rust E0508)', '    let z: i64 = take_val(sa.arr[0].inner)\n    return z\n')
add('B9R21_tuple_arg_keep', 'reject_fix', 'new FN closed: (sa.arr[0].inner, 1i64) R20 allow -> R21 reject (Rust E0508)', '    let t: (Wn112, i64) = (sa.arr[0].inner, 1i64)\n    let z: i64 = t.0.r.a\n    return z\n')
# allows (keep)
add('B9R21_shr_whole_elem_allow', 'allow', 'keep allow: let x: &Wn112 = &sa.arr[0].inner', '    let x: &Wn112 = &sa.arr[0].inner\n    let z: i64 = x.r.a\n    return z\n')
add('B9R21_mut_whole_elem_allow', 'allow', 'keep allow: let x: &mut Wn112 = &mut sa.arr[0].inner', '    let x: &mut Wn112 = &mut sa.arr[0].inner\n    let z: i64 = x.r.bump(1i64)\n    return z\n')
add('B9R21_reborrow_twice_allow', 'allow', 'keep allow: take_wn(&mut sa.arr[0].inner) twice', '    let z: i64 = take_wn(&mut sa.arr[0].inner)\n    let z2: i64 = take_wn(&mut sa.arr[0].inner)\n    return z + z2\n')
add('B9R21_agg_move_bare_local_allow', 'allow', 'keep allow: let w = Wn112(...); let o = O112(w); o.w.r.a (bare local move)', '    let w: Wn112 = Wn112(&mut r21, &mut r22)\n    let o: O112 = O112(w)\n    let z: i64 = o.w.r.a\n    return z\n')
add('B9R21_take_wn_allow', 'allow', 'keep allow: take_wn(&mut sa.arr[0].inner)', '    let z: i64 = take_wn(&mut sa.arr[0].inner)\n    return z\n')
# residual FN
add('B9R21_residual_bare_local_w2_allow', 'allow', 'RESIDUAL FN (IR-83 OPEN; R22+): let h: W2112 = w2; h/w2 both used R20 allow -> R21 still allow (Rust E0382)', '    let w2: W2112 = W2112(Wn112(&mut r13, &mut r14), &mut r15, &mut r16)\n    let h: W2112 = w2\n    let z: i64 = h.inner.r.bump(1i64)\n    let y: i64 = w2.inner.r.bump(1i64)\n    return z + y\n')
add('B9R21_residual_bare_local_wn_allow', 'allow', 'RESIDUAL FN (IR-83 OPEN; P35a; R22+): let h: Wn112 = w (bare local Wn independent roots, both used) R21 allow (Rust E0382)', '    let w: Wn112 = Wn112(&mut r21, &mut r22)\n    let h: Wn112 = w\n    let z: i64 = h.r.bump(1i64)\n    let y: i64 = w.r.bump(1i64)\n    return z + y\n')
add('B9R21_residual_elem_to_field_allow', 'allow', 'RESIDUAL FN (IR-83 OPEN; P35a; R22+): o.w = sa.arr[0].inner (element source -> field target) R21 allow (Rust E0508)', '    let mut o: O112 = O112(Wn112(&mut r21, &mut r22))\n    o.w = sa.arr[0].inner\n    let z: i64 = o.w.r.bump(1i64)\n    return z\n')
add('B9R21_residual_bare_to_field_allow', 'allow', 'RESIDUAL FN (IR-83 OPEN; P35a; R22+): o.w = w (bare local -> field target; source reused) R21 allow (Rust E0382)', '    let w: Wn112 = Wn112(&mut r21, &mut r22)\n    let mut o: O112 = O112(Wn112(&mut r23, &mut r24))\n    o.w = w\n    let z: i64 = o.w.r.bump(1i64)\n    let y: i64 = w.r.bump(1i64)\n    return z + y\n')
add('B9R21_residual_elem_to_elem_allow', 'allow', 'RESIDUAL FN (IR-83 OPEN; P35a; R22+): a[0] = sa.arr[0].inner (element source -> element target) R21 allow (Rust E0508)', '    let mut a: [Wn112; 1] = [Wn112(&mut r21, &mut r22)]\n    a[0] = sa.arr[0].inner\n    let z: i64 = a[0].r.bump(1i64)\n    return z\n')
add('B9R21_sa_w_tuple_allow', 'allow', 'P35a FP note checked: sa.w = t.0 (tuple source -> field target) R21 allow; Rust allow -> NOT FP (FP is tuple -> named local let h: Wn112 = t.0)', '    let t: (W2112, i64) = (W2112(Wn112(&mut r13, &mut r14), &mut r15, &mut r16), 5i64)\n    sa.w = t.0\n    let z: i64 = sa.w.inner.r.bump(1i64)\n    return z\n')
meta=[]
for n,k,role,src in C:
    open(os.path.join(D,n+'.man'),'w',encoding='utf-8',newline='\n').write(BASE+src)
    meta.append({'name':n,'round':'B9R21','kind':k,'role':role})
open(os.path.join(D,'_meta.json'),'w',encoding='utf-8',newline='\n').write(json.dumps(meta,ensure_ascii=False,indent=2)+'\n')
print('wrote',len(C),'B9-R21 probes')
