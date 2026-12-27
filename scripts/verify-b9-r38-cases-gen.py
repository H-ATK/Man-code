import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r38-cases'); os.makedirs(D, exist_ok=True)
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
    pre='    let mut p16: P128 = P128(33i64, 34i64)\n    let mut q16: P128 = P128(35i64, 36i64)\n    let mut sa: SA128 = SA128([W2128(Wn128(&mut r1, &mut r2), &mut r3, &mut r4), W2128(Wn128(&mut r5, &mut r6), &mut r7, &mut r8)], W2128(Wn128(&mut p16, &mut q16), &mut r11, &mut r12))\n'
    return 'fn main() i64 {\n'+roots+pre+body+'}\n'
C=[]
def add(n,k,role,body): C.append((n,k,role,body))
F='    let f = || -> i64 { return take_w2(sa.w) }\n'
G='    let g = || -> i64 { return f() }\n'
# reject_fix: nested FN-2 A43 (R37 allow -> R38 reject; Rust E0382)
add('B9R38_K1_g_twice','reject_fix','A43: f consumable; g calls f; g() twice -> R38 reject (R37 allow); Rust E0382', F+G+'    let z1: i64 = g()\n    let z2: i64 = g()\n    return z1 + z2\n')
add('B9R38_K2_g_twice_b','reject_fix','A43: g() twice variant; Rust E0382', F+G+'    let z1: i64 = g()\n    let z2: i64 = g()\n    return z1 + z2 + 0i64\n')
add('B9R38_K5_h_twice','reject_fix','A43: let h=g; g(); h() -> R38 reject; Rust E0382', F+G+'    let h = g\n    let z1: i64 = g()\n    let z2: i64 = h()\n    return z1 + z2\n')
add('B9R38_K8_three_levels','reject_fix','A43: three levels h twice -> R38 reject; Rust E0382', F+G+'    let h = || -> i64 { return g() }\n    let z1: i64 = h()\n    let z2: i64 = h()\n    return z1 + z2\n')
add('B9R38_K10_let_x_f','reject_fix','A43: g=||{let x=f; x()}; g() twice -> R38 reject; Rust E0382', F+'    let g = || -> i64 { let x = f\n        return x() }\n    let z1: i64 = g()\n    let z2: i64 = g()\n    return z1 + z2\n')
add('B9R38_K6_f_then_g','reject_fix','A43: f(); g() mix -> R38 reject; Rust E0382', F+G+'    let z1: i64 = f()\n    let z2: i64 = g()\n    return z1 + z2\n')
add('B9R38_K7_g_then_f','reject_fix','A43: g(); f() mix -> R38 reject; Rust E0382', F+G+'    let z1: i64 = g()\n    let z2: i64 = f()\n    return z1 + z2\n')
add('B9R38_K12_mix','reject_fix','A43: g() twice + f() mix -> R38 reject; Rust E0382', F+G+'    let z1: i64 = g()\n    let z2: i64 = g()\n    let z3: i64 = f()\n    return z1 + z2 + z3\n')
# allow: legal nested
add('B9R38_K3_g_once','allow','A43 legal: g() once -> allow; Rust allow', F+G+'    let z: i64 = g()\n    return z\n')
add('B9R38_K4_h_move','allow','A43 legal: let h=g; h() once -> allow; Rust allow', F+G+'    let h = g\n    let z: i64 = h()\n    return z\n')
add('B9R38_K9_readonly_nested','allow','A43 legal: readonly nested g twice -> allow; Rust Fn allow', '    let f = || -> i64 { return sa.w.inner.r.a }\n'+G+'    let z1: i64 = g()\n    let z2: i64 = g()\n    return z1 + z2\n')
meta=[]
for n,k,role,body in C:
    open(os.path.join(D,n+'.man'),'w',encoding='utf-8',newline='\n').write(BASE+main(body))
    meta.append({'name':n,'round':'B9R38','kind':k,'role':role})
open(os.path.join(D,'_meta.json'),'w',encoding='utf-8',newline='\n').write(json.dumps(meta,ensure_ascii=False,indent=2)+'\n')
print('wrote',len(C),'R38 probes')
