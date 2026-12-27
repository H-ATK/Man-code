import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r37-fn2-cases'); os.makedirs(D, exist_ok=True)
BASE = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct P128 { a: i64, b: i64 }
impl P128 {
    fn bump(&mut self, k: i64) i64 {
        self.a += k
        return self.a
    }
}
struct Wn128 { r: &mut P128, s: &mut P128 }
struct W2128 { inner: Wn128, r: &mut P128, s: &mut P128 }
struct SA128 { arr: [W2128; 2], w: W2128 }
fn take_w2(x: W2128) i64 {
    return x.inner.r.a
}
'''
def main(body, pre_extra=''):
    roots = ''.join(f'    let mut r{i}: P128 = P128({i*10}i64, {i*10+1}i64)\n' for i in range(1, 41))
    pre = ('    let mut p16: P128 = P128(33i64, 34i64)\n'
           '    let mut q16: P128 = P128(35i64, 36i64)\n'
           '    let mut sa: SA128 = SA128([W2128(Wn128(&mut r1, &mut r2), &mut r3, &mut r4), W2128(Wn128(&mut r5, &mut r6), &mut r7, &mut r8)], W2128(Wn128(&mut p16, &mut q16), &mut r11, &mut r12))\n'
           '    let mut vv: Vec<W2128> = vec_new()\n' + pre_extra)
    return 'fn main() i64 {\n' + roots + pre + body + '}\n'
LABELS = '''
    print("a0=@{vv[0].inner.r.a} a1=@{vv[1].inner.r.a}")
    vv[0].inner.r.a = 99i64
    print("b1=@{vv[1].inner.r.a}")
'''
LABEL1 = '''
    print("a0=@{vv[0].inner.r.a}")
    vv[0].inner.r.a = 99i64
    print("b0=@{vv[0].inner.r.a}")
'''
C = []
def add(n,k,role,body): C.append((n,k,role,body))
# runtime alias FN-2 (R35 allow with alias; R37 expect reject)
add('B9R37FN2_rt_dc_push', 'runtime_fn', 'FN-2 runtime alias: closure pushes sa.w; called twice; R35 --run a0=33 a1=33 b1=99; R37 expect reject; Rust E0382', '    let f = || -> i64 { vec_push(vv, sa.w)\n        return 0i64 }\n    let z1: i64 = f()\n    let z2: i64 = f()\n' + LABELS + '\n    return 0i64\n')
add('B9R37FN2_rt_dc_copy', 'runtime_fn', 'FN-2 runtime alias: let g=f; f(); g(); R35 --run a0=33 a1=33 b1=99; R37 expect reject; Rust E0382', '    let f = || -> i64 { vec_push(vv, sa.w)\n        return 0i64 }\n    let g = f\n    let z1: i64 = f()\n    let z2: i64 = g()\n' + LABELS + '\n    return 0i64\n')
# runtime safe / legal keeps (R35 allow; R37 expect allow; Rust allow)
add('B9R37FN2_rt_single_push', 'runtime_ok', 'single call; safe; Rust allow; R37 allow; --run a0=33 b0=99', '    let f = || -> i64 { vec_push(vv, sa.w)\n        return 0i64 }\n    let z: i64 = f()\n' + LABEL1 + '\n    return 0i64\n')
add('B9R37FN2_rt_move_single', 'runtime_ok', 'let g=f; g() single call after move; safe; Rust allow; R37 allow; --run a0=33 b0=99', '    let f = || -> i64 { vec_push(vv, sa.w)\n        return 0i64 }\n    let g = f\n    let z: i64 = g()\n' + LABEL1 + '\n    return 0i64\n')
add('B9R37FN2_rt_readonly_twice', 'allow', 'readonly closure called twice; Rust Fn allow; R37 allow', '    let f = || -> i64 { return sa.w.inner.r.a }\n    let z1: i64 = f()\n    let z2: i64 = f()\n    return z1 + z2\n')
add('B9R37FN2_rt_shared_arr_twice', 'allow', 'readonly closure reading arr called twice; Rust allow; R37 allow', '    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    let z1: i64 = f()\n    let z2: i64 = f()\n    return z1 + z2\n')
add('B9R37FN2_rt_move_then_g', 'allow', 'let g=f; single call g(); Rust allow; R37 allow', '    let f = || -> i64 { return take_w2(sa.w) }\n    let g = f\n    let z: i64 = g()\n    return z\n')
add('B9R37FN2_rt_readonly_move', 'allow', 'readonly closure moved then called once; Rust allow; R37 allow', '    let f = || -> i64 { return sa.w.inner.r.a }\n    let g = f\n    let z: i64 = g()\n    return z\n')
# rejects (R35 already reject; R37 keep; Rust reject)
add('B9R37FN2_rt_two_closures_same', 'reject_kept', 'two closures each move sa.w; R35/R37 reject; Rust E0382', '    let f = || -> i64 { return take_w2(sa.w) }\n    let g = || -> i64 { return take_w2(sa.w) }\n    let z: i64 = f() + g()\n    return z\n')
add('B9R37FN2_rt_body_double_move', 'reject_kept', 'closure body double-moves sa.w; R35/R37 reject; Rust E0382', '    let f = || -> i64 { vec_push(vv, sa.w)\n        let h: W2128 = sa.w\n        return h.inner.r.a }\n    let z: i64 = f()\n    return z\n')
add('B9R37FN2_rt_call_then_move', 'reject_kept', 'call f then let g=f then g(); Rust E0382; R37 expect reject', '    let f = || -> i64 { return take_w2(sa.w) }\n    let z: i64 = f()\n    let g = f\n    let z2: i64 = g()\n    return z + z2\n')
add('B9R37FN2_rt_move_then_call_old', 'reject_kept', 'let g=f then f(); Rust E0382; R37 expect reject', '    let f = || -> i64 { return take_w2(sa.w) }\n    let g = f\n    let z: i64 = f()\n    return z\n')
add('B9R37FN2_rt_copy_then_call_both', 'reject_kept', 'let g=f; f(); g(); Rust E0382; R37 expect reject', '    let f = || -> i64 { return take_w2(sa.w) }\n    let g = f\n    let z1: i64 = f()\n    let z2: i64 = g()\n    return z1 + z2\n')
add('B9R37FN2_rt_call_then_move_g', 'reject_kept', 'call f; let g=f; g(); Rust E0382; R37 expect reject', '    let f = || -> i64 { return take_w2(sa.w) }\n    let z: i64 = f()\n    let g = f\n    let z2: i64 = g()\n    return z + z2\n')
meta=[]
for n,k,role,body in C:
    open(os.path.join(D,n+'.man'),'w',encoding='utf-8',newline='\n').write(BASE+main(body))
    meta.append({'name':n,'round':'B9R37FN2','kind':k,'role':role})
open(os.path.join(D,'_meta.json'),'w',encoding='utf-8',newline='\n').write(json.dumps(meta,ensure_ascii=False,indent=2)+'\n')
print('wrote',len(C),'R37FN2 probes')
