import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r20-cases'); os.makedirs(D, exist_ok=True)
BASE = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct P111 { a: i64, b: i64 }
impl P111 {
    fn bump(&mut self, k: i64) i64 {
        self.a += k
        return self.a
    }
    fn add_mut(&mut self, o: &mut P111) i64 {
        self.a += o.a
        return self.a
    }
}
struct Wn111 { r: &mut P111, s: &mut P111 }
struct W2111 { inner: Wn111, r: &mut P111, s: &mut P111 }
struct SA111 { arr: [W2111; 2], arr2: [W2111; 2], w: W2111 }
'''
def main(body):
    return 'fn main() i64 {\n' + ''.join(f'    let mut r{i}: P111 = P111({i}i64, {i+1}i64)\n' for i in range(1, 22)) + '    let sa: SA111 = SA111([W2111(Wn111(&mut r1, &mut r2), &mut r3, &mut r4), W2111(Wn111(&mut r5, &mut r6), &mut r7, &mut r8)], [W2111(Wn111(&mut r9, &mut r10), &mut r11, &mut r12), W2111(Wn111(&mut r13, &mut r14), &mut r15, &mut r16)], W2111(Wn111(&mut r17, &mut r18), &mut r19, &mut r20))\n' + body + '}\n'
C = []
def add(n,k,role,body): C.append((n,k,role,main(body)))
add('B9R20_self_deep_read_allow','allow','self deep read: sa.arr[0].inner.r.bump(sa.arr[0].inner.r.b)','    let z: i64 = sa.arr[0].inner.r.bump(sa.arr[0].inner.r.b)\n    return z\n')
add('B9R20_cross_elem_deep_read_allow','allow','cross-element same-leaf read: sa.arr[0].inner.r.bump(sa.arr[1].inner.r.b)','    let z: i64 = sa.arr[0].inner.r.bump(sa.arr[1].inner.r.b)\n    return z\n')
add('B9R20_w_cross_deep_read_allow','allow','w x arr deep read: sa.w.inner.r.bump(sa.arr[0].inner.s.b)','    let z: i64 = sa.w.inner.r.bump(sa.arr[0].inner.s.b)\n    return z\n')
add('B9R20_w_cross_deep_mut_allow','allow','w x arr deep mut: sa.w.inner.r.add_mut(&mut *sa.arr[0].inner.s)','    let z: i64 = sa.w.inner.r.add_mut(&mut *sa.arr[0].inner.s)\n    return z\n')
add('B9R20_arr2_cross_read_allow','allow','cross-array deep read: sa.arr[0].inner.r.bump(sa.arr2[1].inner.s.b)','    let z: i64 = sa.arr[0].inner.r.bump(sa.arr2[1].inner.s.b)\n    return z\n')
add('B9R20_arr2_cross_mut_allow','allow','cross-array deep mut: sa.arr[0].inner.r.add_mut(&mut *sa.arr2[1].inner.s)','    let z: i64 = sa.arr[0].inner.r.add_mut(&mut *sa.arr2[1].inner.s)\n    return z\n')
add('B9R20_r_vs_inner_r_other_elem_allow','allow','outer r vs inner r other element: sa.arr[0].r.add_mut(&mut *sa.arr[1].inner.r)','    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr[1].inner.r)\n    return z\n')
add('B9R20_inner_r_vs_r_other_elem_allow','allow','inner r vs outer r other element: sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].r)','    let z: i64 = sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].r)\n    return z\n')
add('B9R20_w_r_vs_inner_r_allow','allow','w r vs w inner r: sa.w.r.add_mut(&mut *sa.w.inner.r)','    let z: i64 = sa.w.r.add_mut(&mut *sa.w.inner.r)\n    return z\n')
add('B9R20_w_inner_r_vs_r_allow','allow','w inner r vs w r: sa.w.inner.r.add_mut(&mut *sa.w.r)','    let z: i64 = sa.w.inner.r.add_mut(&mut *sa.w.r)\n    return z\n')
add('B9R20_write_sibling_allow','allow','write sibling while inner.r borrowed: x=&mut *sa.arr[0].inner.r; sa.arr[0].inner.s.a=5','    let x: &mut P111 = &mut *sa.arr[0].inner.r\n    sa.arr[0].inner.s.a = 5i64\n    let y: i64 = x.a\n    return y\n')
add('B9R20_write_outer_r_allow','allow','write outer r while inner.r borrowed: x=&mut *sa.arr[0].inner.r; sa.arr[0].r.a=5','    let x: &mut P111 = &mut *sa.arr[0].inner.r\n    sa.arr[0].r.a = 5i64\n    let y: i64 = x.a\n    return y\n')
add('B9R20_write_other_elem_sibling_allow','allow','write other-element sibling while inner.r borrowed: sa.arr[1].inner.s.a=5','    let x: &mut P111 = &mut *sa.arr[0].inner.r\n    sa.arr[1].inner.s.a = 5i64\n    let y: i64 = x.a\n    return y\n')
add('B9R20_write_arr2_sibling_allow','allow','write arr2 sibling while inner.r borrowed: sa.arr2[0].inner.s.a=5','    let x: &mut P111 = &mut *sa.arr[0].inner.r\n    sa.arr2[0].inner.s.a = 5i64\n    let y: i64 = x.a\n    return y\n')
add('B9R20_write_w_sibling_allow','allow','write w sibling while inner.r borrowed: sa.w.inner.s.a=5','    let x: &mut P111 = &mut *sa.arr[0].inner.r\n    sa.w.inner.s.a = 5i64\n    let y: i64 = x.a\n    return y\n')
add('B9R20_write_then_self_read_allow','allow','write sibling then self read: inner.s.a=5; inner.r.bump(1)','    sa.arr[0].inner.s.a = 5i64\n    let z: i64 = sa.arr[0].inner.r.bump(1i64)\n    return z\n')
add('B9R20_write_then_sibling_read_allow','allow','write sibling then sibling read: inner.r.a=5; inner.s.bump(1)','    sa.arr[0].inner.r.a = 5i64\n    let z: i64 = sa.arr[0].inner.s.bump(1i64)\n    return z\n')
add('B9R20_write_same_leaf_kept','reject_kept','kept reject: write same leaf while &mut *inner.r active (Rust E0506)','    let x: &mut P111 = &mut *sa.arr[0].inner.r\n    sa.arr[0].inner.r.a = 5i64\n    let y: i64 = x.a\n    return y\n')
add('B9R20_write_other_elem_same_leaf_kept','reject_kept','kept reject: write cross-element same leaf while &mut *arr[0].inner.r active (R20 doc says Rust E0506; verify)','    let x: &mut P111 = &mut *sa.arr[0].inner.r\n    sa.arr[1].inner.r.a = 5i64\n    let y: i64 = x.a\n    return y\n')
meta=[]
for n,k,role,src in C:
    open(os.path.join(D,n+'.man'),'w',encoding='utf-8',newline='\n').write(BASE+src)
    meta.append({'name':n,'round':'B9R20','kind':k,'role':role})
open(os.path.join(D,'_meta.json'),'w',encoding='utf-8',newline='\n').write(json.dumps(meta,ensure_ascii=False,indent=2)+'\n')
print('wrote',len(C),'B9-R20 probes')
