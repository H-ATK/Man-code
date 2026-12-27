import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r39-fn-cases'); os.makedirs(D, exist_ok=True)
BASE = '''#[panic_handler]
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
    pre='    let mut p16: P128 = P128(33i64, 34i64)\n    let mut q16: P128 = P128(35i64, 36i64)\n    let mut sa: SA128 = SA128([W2128(Wn128(&mut r1, &mut r2), &mut r3, &mut r4), W2128(Wn128(&mut r5, &mut r6), &mut r7, &mut r8)], W2128(Wn128(&mut p16, &mut q16), &mut r11, &mut r12))\n    let mut vv: Vec<W2128> = vec_new()\n'
    return 'fn main() i64 {\n'+roots+pre+body+'}\n'
LABELS='''    print("a0=@{vv[0].inner.r.a} a1=@{vv[1].inner.r.a}")
    vv[0].inner.r.a = 99i64
    print("b1=@{vv[1].inner.r.a}")
'''
C=[]
def add(n,k,role,body): C.append((n,k,role,body))
FP='    let f = || -> i64 { vec_push(vv, sa.w)\n        return 1i64 }\n'
# FN-A: outer closure calls consumable inner closure twice in one body
add('B9R39_FnA_push','reject_fix','FN-A (D344): outer g calls consumable f twice in body; single g() -> R38 --run alias a0=33 a1=33 b1=99; R39 expect reject; Rust E0382', FP+'    let g = || -> i64 { let a: i64 = f()\n        let b: i64 = f()\n        return a + b }\n    let z: i64 = g()\n'+LABELS+'\n    return z\n')
add('B9R39_FnA_take','reject_fix','FN-A take_w2 version: g calls f twice; R38 allow; R39 expect reject; Rust E0382', '    let f = || -> i64 { return take_w2(sa.w) }\n    let g = || -> i64 { let a: i64 = f()\n        let b: i64 = f()\n        return a + b }\n    let z: i64 = g()\n    return z\n')
# FN-B: alias chain then nested closure
add('B9R39_FnB_push','reject_fix','FN-B (D344): alias x=g; h=|| x(); h(); h() -> R38 --run alias; R39 expect reject; Rust E0382', FP+'    let g = || -> i64 { return f() }\n    let x = g\n    let h = || -> i64 { return x() }\n    let z1: i64 = h()\n    let z2: i64 = h()\n'+LABELS+'\n    return z1 + z2\n')
add('B9R39_FnB_three','reject_fix','FN-B three-level alias: x=g; y=x; h=|| y(); h(); h(); R38 allow; R39 reject; Rust E0382', '    let f = || -> i64 { return take_w2(sa.w) }\n    let g = || -> i64 { return f() }\n    let x = g\n    let y = x\n    let h = || -> i64 { return y() }\n    let z1: i64 = h()\n    let z2: i64 = h()\n    return z1 + z2\n')
add('B9R39_FnB_h_then_x','reject_fix','FN-B: x=g; h=|| x(); h(); x() -> R38 allow; R39 reject; Rust E0382', '    let f = || -> i64 { return take_w2(sa.w) }\n    let g = || -> i64 { return f() }\n    let x = g\n    let h = || -> i64 { return x() }\n    let z1: i64 = h()\n    let z2: i64 = x()\n    return z1 + z2\n')
add('B9R39_FnB_single','allow','FN-B legal: x=g; h=|| x(); h() once -> allow; Rust allow', '    let f = || -> i64 { return take_w2(sa.w) }\n    let g = || -> i64 { return f() }\n    let x = g\n    let h = || -> i64 { return x() }\n    let z: i64 = h()\n    return z\n')
add('B9R39_FnB_h_then_g','reject_kept','FN-B: h=|| g(); h(); g() reject (R38 already); Rust E0382', '    let f = || -> i64 { return take_w2(sa.w) }\n    let g = || -> i64 { return f() }\n    let h = || -> i64 { return g() }\n    let z1: i64 = h()\n    let z2: i64 = g()\n    return z1 + z2\n')
add('B9R39_FnB_alias_direct','reject_kept','FN-B: x=f; g=|| x(); g(); g() reject (R38 already); Rust E0382', '    let f = || -> i64 { return take_w2(sa.w) }\n    let x = f\n    let g = || -> i64 { return x() }\n    let z1: i64 = g()\n    let z2: i64 = g()\n    return z1 + z2\n')
meta=[]
for n,k,role,body in C:
    open(os.path.join(D,n+'.man'),'w',encoding='utf-8',newline='\n').write(BASE+main(body))
    meta.append({'name':n,'round':'B9R39','kind':k,'role':role})
open(os.path.join(D,'_meta.json'),'w',encoding='utf-8',newline='\n').write(json.dumps(meta,ensure_ascii=False,indent=2)+'\n')
print('wrote',len(C),'R39 FN-A/FN-B probes')
