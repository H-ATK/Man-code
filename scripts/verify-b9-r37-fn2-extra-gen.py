import os,json
R=r'C:\Users\20823\Desktop\Man语言开发'
D=os.path.join(R,'scripts','verify-b9-r37-fn2-extra'); os.makedirs(D,exist_ok=True)
BASE='''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct P128 { a: i64, b: i64 }
struct Wn128 { r: &mut P128, s: &mut P128 }
struct W2128 { inner: Wn128, r: &mut P128, s: &mut P128 }
struct SA128 { arr: [W2128; 2], w: W2128 }
fn take_w2(x: W2128) i64 {
    return x.inner.r.a
}
'''
def main(body):
    roots=''.join(f'    let mut r{i}: P128 = P128({i*10}i64, {i*10+1}i64)\n' for i in range(1,14))
    pre='    let mut p16: P128 = P128(33i64, 34i64)\n    let mut q16: P128 = P128(35i64, 36i64)\n    let mut sa: SA128 = SA128([W2128(Wn128(&mut r1, &mut r2), &mut r3, &mut r4), W2128(Wn128(&mut r5, &mut r6), &mut r7, &mut r8)], W2128(Wn128(&mut p16, &mut q16), &mut r11, &mut r12))\n    let c: i64 = 1i64\n'
    return 'fn main() i64 {\n'+roots+pre+body+'}\n'
C={
 'B9R37X_A40_if_else_each_once':'    let f = || -> i64 { return take_w2(sa.w) }\n    let z: i64 = if c > 0i64 {\n        f()\n    } else {\n        f()\n    }\n    return z\n',
 'B9R37X_loop_call':'    let f = || -> i64 { return take_w2(sa.w) }\n    let mut i: i64 = 0i64\n    let mut s: i64 = 0i64\n    while i < 2i64 {\n        let z: i64 = f()\n        s += z\n        i += 1i64\n    }\n    return s\n',
 'B9R37X_g_twice':'    let f = || -> i64 { return take_w2(sa.w) }\n    let g = f\n    let z1: i64 = g()\n    let z2: i64 = g()\n    return z1 + z2\n',
 'B9R37X_if_single_once':'    let f = || -> i64 { return take_w2(sa.w) }\n    let mut s: i64 = 0i64\n    if c > 0i64 {\n        let z: i64 = f()\n        s += z\n    }\n    return s\n',
 'B9R37X_shared_capture_twice':'    let r: &i64 = &sa.w.inner.r.a\n    let f = || -> i64 { return *r }\n    let z1: i64 = f()\n    let z2: i64 = f()\n    return z1 + z2\n',
}
meta=[]
for n,b in C.items():
    open(os.path.join(D,n+'.man'),'w',encoding='utf-8',newline='\n').write(BASE+main(b))
    meta.append({'name':n,'round':'B9R37X','kind':'extra'})
open(os.path.join(D,'_meta.json'),'w',encoding='utf-8',newline='\n').write(json.dumps(meta,ensure_ascii=False,indent=2)+'\n')
print('wrote',len(C),'extra probes')