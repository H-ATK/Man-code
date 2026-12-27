import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r34-fn-cases'); os.makedirs(D, exist_ok=True)
BASE = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct P125 { a: i64, b: i64 }
impl P125 {
    fn bump(&mut self, k: i64) i64 {
        self.a += k
        return self.a
    }
}
struct Wn125 { r: &mut P125, s: &mut P125 }
struct W2125 { inner: Wn125, r: &mut P125, s: &mut P125 }
struct O2125 { w: W2125 }
struct SA125 { arr: [W2125; 2], w: W2125 }
fn take_w2(x: W2125) i64 {
    return x.inner.r.a
}
fn take_wn(x: Wn125) i64 {
    return x.r.a
}
fn take_o2(x: O2125) i64 {
    return x.w.inner.r.a
}
'''
def main(body, extra=''):
    roots = ''.join(f'    let mut r{i}: P125 = P125({i*10}i64, {i*10+1}i64)\n' for i in range(1, 41))
    pre = ('    let c: i64 = 1i64\n'
           '    let mut sa: SA125 = SA125([W2125(Wn125(&mut r1, &mut r2), &mut r3, &mut r4), W2125(Wn125(&mut r5, &mut r6), &mut r7, &mut r8)], W2125(Wn125(&mut r9, &mut r10), &mut r11, &mut r12))\n')
    return 'fn main() i64 {\n' + roots + pre + body + '}\n', extra
C = []
def add(n,k,role,body,extra=''): C.append((n,k,role,body,extra))
LA = '    let la: [W2125; 2] = [W2125(Wn125(&mut r17, &mut r18), &mut r19, &mut r20), W2125(Wn125(&mut r21, &mut r22), &mut r23, &mut r24)]\n'
# ---- FN candidates: closure body element source by value (expect R32 allow = FN; R34+ reject) ----
add('B9R34FN_closure_ret_take_wn', 'fn_fix', 'FN: closure body return take_wn(sa.arr[0].inner); R32 allow (FN) -> expect reject; Rust E0507', '    let f = || -> i64 { return take_wn(sa.arr[0].inner) }\n    let z: i64 = f()\n    return z\n')
add('B9R34FN_closure_ret_take_w2', 'fn_fix', 'FN: closure body return take_w2(sa.arr[0]); Rust E0507', '    let f = || -> i64 { return take_w2(sa.arr[0]) }\n    let z: i64 = f()\n    return z\n')
add('B9R34FN_closure_local_take_wn', 'fn_fix', 'FN: closure body let z = take_wn(sa.arr[0].inner); Rust E0507', '    let f = || -> i64 { let z: i64 = take_wn(sa.arr[0].inner)\n        return z }\n    let z: i64 = f()\n    return z\n')
add('B9R34FN_closure_if', 'fn_fix', 'FN: closure body if take_wn(sa.arr[0].inner) > 0; Rust E0507', '    let f = || -> i64 { if take_wn(sa.arr[0].inner) > 0i64 {\n            return 1i64\n        }\n        return 0i64 }\n    let z: i64 = f()\n    return z\n')
add('B9R34FN_closure_format', 'fn_fix', 'FN: closure body print("@{take_wn(sa.arr[0].inner)}"); Rust E0507', '    let f = || -> i64 { print("@{take_wn(sa.arr[0].inner)}")\n        return 0i64 }\n    let z: i64 = f()\n    return z\n')
add('B9R34FN_closure_o2', 'fn_fix', 'FN: closure body take_o2(O2125(sa.arr[0])); Rust E0507', '    let f = || -> i64 { return take_o2(O2125(sa.arr[0])) }\n    let z: i64 = f()\n    return z\n')
add('B9R34FN_closure_tuple', 'fn_fix', 'FN: closure body let t=(sa.arr[0].inner,1); Rust E0507', '    let f = || -> i64 { let t: (Wn125, i64) = (sa.arr[0].inner, 1i64)\n        return t.0.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R34FN_closure_la', 'fn_fix', 'FN: closure body take_w2(la[0]) local array; Rust E0507', LA + '    let f = || -> i64 { return take_w2(la[0]) }\n    let z: i64 = f()\n    return z\n')
add('B9R34FN_closure_after_move', 'fn_fix', 'FN: sa.arr[0]=sa.w then closure take_w2(sa.arr[0]); Rust E0507', '    sa.arr[0] = sa.w\n    let f = || -> i64 { return take_w2(sa.arr[0]) }\n    let z: i64 = f()\n    return z\n')
add('B9R34FN_closure_bind_wn', 'fn_fix', 'FN?: closure body let h: Wn = sa.arr[0].inner; Rust E0507', '    let f = || -> i64 { let h: Wn125 = sa.arr[0].inner\n        return h.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R34FN_nested_closure', 'fn_fix', 'FN: nested closure take_w2(sa.arr[0]); Rust E0507', '    let f = || -> i64 { let g = || -> i64 { return take_w2(sa.arr[0]) }\n        return g() }\n    let z: i64 = f()\n    return z\n')
# ---- keeps: closure read/move/capture + outside element reject ----
add('B9R34FN_closure_normal_read_ok', 'allow', 'closure normal read sa.arr[0].inner.r.a; Rust allow', '    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R34FN_closure_target_after_move_ok', 'allow', 'R31/R32: after move closure reads target; Rust allow', '    sa.arr[0] = sa.w\n    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R34FN_closure_format_after_move_ok', 'allow', 'R31/R32: after move closure format target; Rust allow', '    sa.arr[0] = sa.w\n    let f = || -> i64 { print("@{sa.arr[0].inner.r.a}")\n        return 0i64 }\n    let z: i64 = f()\n    return z\n')
add('B9R34FN_outside_elem_arg_rej', 'reject_kept', 'outside closure take_wn(sa.arr[0].inner) correctly rejected; Rust E0507', '    let z: i64 = take_wn(sa.arr[0].inner)\n    return z\n')
add('B9R34FN_closure_source_after_move_rej', 'reject_kept', 'after move closure reads source sa.w; R31/R32 reject; Rust E0382', '    sa.arr[0] = sa.w\n    let f = || -> i64 { return sa.w.inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R34FN_closure_bind_w2_after_move_rej', 'reject_kept', 'sa.arr[0]=sa.w then closure let x: W2=sa.arr[0]; R31/R32 reject; Rust E0507', '    sa.arr[0] = sa.w\n    let f = || -> i64 { let x: W2125 = sa.arr[0]\n        return x.inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R34FN_closure_capture_then_move_rej', 'reject_kept', 'closure capture target then move; R31/R32 reject; Rust E0506', '    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    sa.arr[0] = sa.w\n    let z: i64 = f()\n    return z\n')
add('B9R34FN_vec_get_index_read_ok', 'allow', 'R30/R31/R32 vec_get Index read keep; Rust allow', '    let mut vv: Vec<SA125> = vec_new()\n    let s1: SA125 = SA125([W2125(Wn125(&mut r17, &mut r18), &mut r19, &mut r20), W2125(Wn125(&mut r21, &mut r22), &mut r23, &mut r24)], W2125(Wn125(&mut r25, &mut r26), &mut r27, &mut r28))\n    vec_push(vv, s1)\n    let z: i64 = vec_get(vv, 0usize).arr[0].inner.r.a\n    return z\n')
add('B9R34FN_closure_target_and_source_rej', 'reject_kept', 'after move closure reads target+source; R31/R32 reject; Rust E0382', '    sa.arr[0] = sa.w\n    let f = || -> i64 { let a: i64 = sa.arr[0].inner.r.a\n        let b: i64 = sa.w.inner.r.a\n        return a + b }\n    let z: i64 = f()\n    return z\n')
meta=[]
for n,k,role,body,extra in C:
    src, ex = main(body, extra)
    open(os.path.join(D,n+'.man'),'w',encoding='utf-8',newline='\n').write(BASE+ex+src)
    meta.append({'name':n,'round':'B9R34FN','kind':k,'role':role})
open(os.path.join(D,'_meta.json'),'w',encoding='utf-8',newline='\n').write(json.dumps(meta,ensure_ascii=False,indent=2)+'\n')
print('wrote',len(C),'R34FN probes')
