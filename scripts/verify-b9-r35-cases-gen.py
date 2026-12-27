import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r35-cases'); os.makedirs(D, exist_ok=True)
BASE = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct P127 { a: i64, b: i64 }
impl P127 {
    fn bump(&mut self, k: i64) i64 {
        self.a += k
        return self.a
    }
}
struct Wn127 { r: &mut P127, s: &mut P127 }
struct W2127 { inner: Wn127, r: &mut P127, s: &mut P127 }
struct SA127 { arr: [W2127; 2], w: W2127 }
fn take_w2(x: W2127) i64 {
    return x.inner.r.a
}
fn take_wn(x: Wn127) i64 {
    return x.r.a
}
fn take_o2(x: W2127) i64 {
    return x.inner.r.a
}
'''
def main(body, extra=''):
    roots = ''.join(f'    let mut r{i}: P127 = P127({i*10}i64, {i*10+1}i64)\n' for i in range(1, 41))
    pre = '    let mut sa: SA127 = SA127([W2127(Wn127(&mut r1, &mut r2), &mut r3, &mut r4), W2127(Wn127(&mut r5, &mut r6), &mut r7, &mut r8)], W2127(Wn127(&mut r9, &mut r10), &mut r11, &mut r12))\n'
    return 'fn main() i64 {\n' + roots + pre + body + '}\n', extra
C = []
def add(n,k,role,body,extra=''): C.append((n,k,role,body,extra))
# ---- reject_fix: A29 FN fixed (R34 allow -> R35 reject; Rust E0382) ----
add('B9R35_G1_move_wn_then_use', 'reject_fix', 'A29 FN: closure moves sa.w.inner; after call outer uses sa.w.inner; R34 allow -> R35 reject; Rust E0382', '    let f = || -> i64 { return take_wn(sa.w.inner) }\n    let z: i64 = f()\n    let t: i64 = sa.w.inner.r.a\n    return z + t\n')
add('B9R35_G2_move_w_then_use', 'reject_fix', 'A29 FN: closure moves sa.w; after call outer uses sa.w.inner; R34 allow -> R35 reject; Rust E0382', '    let f = || -> i64 { return take_w2(sa.w) }\n    let z: i64 = f()\n    let t: i64 = sa.w.inner.r.a\n    return z + t\n')
# ---- allow: sibling/disjoint/read-read/reinit-after-call (H7/H8 FN-DIFF) ----
add('B9R35_A1_sibling_r_ok', 'allow', 'after closure moves wn, use sibling sa.w.r; Rust allow', '    let f = || -> i64 { return take_wn(sa.w.inner) }\n    let z: i64 = f()\n    let t: i64 = sa.w.r.a\n    return z + t\n')
add('B9R35_A2_arr_after_w_ok', 'allow', 'after closure moves w, use disjoint sa.arr; Rust allow', '    let f = || -> i64 { return take_w2(sa.w) }\n    let z: i64 = f()\n    let t: i64 = sa.arr[0].inner.r.a\n    return z + t\n')
add('B9R35_A3_arr_after_wn_ok', 'allow', 'after closure moves wn, use disjoint sa.arr; Rust allow', '    let f = || -> i64 { return take_wn(sa.w.inner) }\n    let z: i64 = f()\n    let t: i64 = sa.arr[0].inner.r.a\n    return z + t\n')
add('B9R35_A4_sibling_before_call_ok', 'allow', 'use sibling sa.w.r before closure call; Rust allow', '    let f = || -> i64 { return take_wn(sa.w.inner) }\n    let t: i64 = sa.w.r.a\n    let z: i64 = f()\n    return z + t\n')
add('B9R35_A5_read_read_ok', 'allow', 'closure reads wn then outer reads wn; Rust allow', '    let f = || -> i64 { let a: i64 = sa.w.inner.r.a\n        return a }\n    let z: i64 = f()\n    let t: i64 = sa.w.inner.r.a\n    return z + t\n')
add('B9R35_A6_H7_reassign_w_after_call', 'allow', 'FN-DIFF H7: after call reassign sa.w; Man allow; Rust E0499 conservative', '    let f = || -> i64 { return take_wn(sa.w.inner) }\n    let z: i64 = f()\n    sa.w = W2127(Wn127(&mut r17, &mut r18), &mut r19, &mut r20)\n    return z\n')
add('B9R35_A7_H8_reassign_inner_after_call', 'allow', 'FN-DIFF H8: after call reassign sa.w.inner; Man allow; Rust E0499 conservative', '    let f = || -> i64 { return take_wn(sa.w.inner) }\n    let z: i64 = f()\n    sa.w.inner = Wn127(&mut r17, &mut r18)\n    return z\n')
add('B9R35_A8_closure_normal_ok', 'allow', 'closure normal read keep; Rust allow', '    let f = || -> i64 { return sa.w.inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R35_A9_closure_target_ok', 'allow', 'R31/R32 closure target after move keep; Rust allow', '    sa.arr[0] = sa.w\n    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R35_A10_vec_get_index_read_ok', 'allow', 'R30 vec_get Index read keep; Rust allow', '    let mut vv: Vec<SA127> = vec_new()\n    let s1: SA127 = SA127([W2127(Wn127(&mut r17, &mut r18), &mut r19, &mut r20), W2127(Wn127(&mut r21, &mut r22), &mut r23, &mut r24)], W2127(Wn127(&mut r25, &mut r26), &mut r27, &mut r28))\n    vec_push(vv, s1)\n    let z: i64 = vec_get(vv, 0usize).arr[0].inner.r.a\n    return z\n')
# ---- reject_kept: closure alive conflicts + A26 regression ----
add('B9R35_K1_move_w_then_move_w_rej', 'reject_kept', 'closure moves sa.w then outer moves sa.w; R34/R35 reject; Rust E0382', '    let f = || -> i64 { return take_w2(sa.w) }\n    let g: W2127 = sa.w\n    let z: i64 = f()\n    let t: i64 = g.inner.r.a\n    return z + t\n')
add('B9R35_K2_reassign_w_alive_rej', 'reject_kept', 'closure alive: reassign sa.w before call; R34/R35 reject; Rust E0505', '    let f = || -> i64 { return take_wn(sa.w.inner) }\n    sa.w = W2127(Wn127(&mut r17, &mut r18), &mut r19, &mut r20)\n    let z: i64 = f()\n    return z\n')
add('B9R35_K3_move_wn_alive_rej', 'reject_kept', 'closure alive: move sa.w.inner before call; R34/R35 reject; Rust E0505', '    let f = || -> i64 { return take_wn(sa.w.inner) }\n    let h: Wn127 = sa.w.inner\n    let z: i64 = f()\n    let t: i64 = h.r.a\n    return z + t\n')
add('B9R35_K4_use_before_call_rej', 'reject_kept', 'closure created then outer uses sa.w.inner before call; R34/R35 reject; Rust E0382', '    let f = || -> i64 { return take_wn(sa.w.inner) }\n    let t: i64 = sa.w.inner.r.a\n    let z: i64 = f()\n    return z + t\n')
add('B9R35_K5_A26_elem_ret_rej', 'reject_kept', 'A26 regression: closure return take_wn(sa.arr[0].inner); R34/R35 reject; Rust E0507', '    let f = || -> i64 { return take_wn(sa.arr[0].inner) }\n    let z: i64 = f()\n    return z\n')
add('B9R35_K6_A26_take_w2_rej', 'reject_kept', 'A26 regression: closure return take_w2(sa.arr[0]); R34/R35 reject; Rust E0507', '    let f = || -> i64 { return take_w2(sa.arr[0]) }\n    let z: i64 = f()\n    return z\n')
add('B9R35_K7_A26_nested_rej', 'reject_kept', 'A26 regression: nested closure take_w2(sa.arr[0]); R34/R35 reject; Rust E0507', '    let f = || -> i64 { let g = || -> i64 { return take_w2(sa.arr[0]) }\n        return g() }\n    let z: i64 = f()\n    return z\n')
add('B9R35_K8_A26_la_rej', 'reject_kept', 'A26 regression: closure take_w2(la[0]); R34/R35 reject; Rust E0507', '    let la: [W2127; 2] = [W2127(Wn127(&mut r17, &mut r18), &mut r19, &mut r20), W2127(Wn127(&mut r21, &mut r22), &mut r23, &mut r24)]\n    let f = || -> i64 { return take_w2(la[0]) }\n    let z: i64 = f()\n    return z\n')
meta=[]
for n,k,role,body,extra in C:
    src, ex = main(body, extra)
    open(os.path.join(D,n+'.man'),'w',encoding='utf-8',newline='\n').write(BASE+ex+src)
    meta.append({'name':n,'round':'B9R35','kind':k,'role':role})
open(os.path.join(D,'_meta.json'),'w',encoding='utf-8',newline='\n').write(json.dumps(meta,ensure_ascii=False,indent=2)+'\n')
print('wrote',len(C),'B9-R35 probes')
