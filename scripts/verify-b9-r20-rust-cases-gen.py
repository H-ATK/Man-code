import os, subprocess, re, json
R = r'C:\Users\20823\Desktop\Man语言开发'
D = os.path.join(R, 'scripts', 'verify-b9-r20-rust-cases'); os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P111 { a: i64, b: i64 }
impl P111 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn add_mut(&mut self, o: &mut P111) -> i64 { self.a += o.a; self.a }
}
struct Wn111<'a> { r: &'a mut P111, s: &'a mut P111 }
struct W2111<'a> { inner: Wn111<'a>, r: &'a mut P111, s: &'a mut P111 }
struct SA111<'a> { arr: [W2111<'a>; 2], arr2: [W2111<'a>; 2], w: W2111<'a> }
'''
def main(body):
    roots = ''.join(f'let mut r{i}=P111{{a:{i},b:{i+1}}}; ' for i in range(1, 21))
    sa = 'let sa=SA111{arr:[W2111{inner:Wn111{r:&mut r1,s:&mut r2},r:&mut r3,s:&mut r4},W2111{inner:Wn111{r:&mut r5,s:&mut r6},r:&mut r7,s:&mut r8}],arr2:[W2111{inner:Wn111{r:&mut r9,s:&mut r10},r:&mut r11,s:&mut r12},W2111{inner:Wn111{r:&mut r13,s:&mut r14},r:&mut r15,s:&mut r16}],w:W2111{inner:Wn111{r:&mut r17,s:&mut r18},r:&mut r19,s:&mut r20}}; '
    return H + 'fn main() { ' + roots + sa + body + ' }\n'
C = [
 ('B9R20_self_deep_read_allow', 'let z=sa.arr[0].inner.r.bump(sa.arr[0].inner.r.b);'),
 ('B9R20_cross_elem_deep_read_allow', 'let z=sa.arr[0].inner.r.bump(sa.arr[1].inner.r.b);'),
 ('B9R20_w_cross_deep_read_allow', 'let z=sa.w.inner.r.bump(sa.arr[0].inner.s.b);'),
 ('B9R20_w_cross_deep_mut_allow', 'let z=sa.w.inner.r.add_mut(&mut *sa.arr[0].inner.s);'),
 ('B9R20_arr2_cross_read_allow', 'let z=sa.arr[0].inner.r.bump(sa.arr2[1].inner.s.b);'),
 ('B9R20_arr2_cross_mut_allow', 'let z=sa.arr[0].inner.r.add_mut(&mut *sa.arr2[1].inner.s);'),
 ('B9R20_r_vs_inner_r_other_elem_allow', 'let z=sa.arr[0].r.add_mut(&mut *sa.arr[1].inner.r);'),
 ('B9R20_inner_r_vs_r_other_elem_allow', 'let z=sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].r);'),
 ('B9R20_w_r_vs_inner_r_allow', 'let z=sa.w.r.add_mut(&mut *sa.w.inner.r);'),
 ('B9R20_w_inner_r_vs_r_allow', 'let z=sa.w.inner.r.add_mut(&mut *sa.w.r);'),
 ('B9R20_write_sibling_allow', 'let x:&mut P111=&mut *sa.arr[0].inner.r; sa.arr[0].inner.s.a=5i64; let y=x.a;'),
 ('B9R20_write_outer_r_allow', 'let x:&mut P111=&mut *sa.arr[0].inner.r; sa.arr[0].r.a=5i64; let y=x.a;'),
 ('B9R20_write_other_elem_sibling_allow', 'let x:&mut P111=&mut *sa.arr[0].inner.r; sa.arr[1].inner.s.a=5i64; let y=x.a;'),
 ('B9R20_write_arr2_sibling_allow', 'let x:&mut P111=&mut *sa.arr[0].inner.r; sa.arr2[0].inner.s.a=5i64; let y=x.a;'),
 ('B9R20_write_w_sibling_allow', 'let x:&mut P111=&mut *sa.arr[0].inner.r; sa.w.inner.s.a=5i64; let y=x.a;'),
 ('B9R20_write_then_self_read_allow', 'sa.arr[0].inner.s.a=5i64; let z=sa.arr[0].inner.r.bump(1i64);'),
 ('B9R20_write_then_sibling_read_allow', 'sa.arr[0].inner.r.a=5i64; let z=sa.arr[0].inner.s.bump(1i64);'),
 ('B9R20_write_same_leaf_kept', 'let x:&mut P111=&mut *sa.arr[0].inner.r; sa.arr[0].inner.r.a=5i64; let y=x.a;'),
 ('B9R20_write_other_elem_same_leaf_kept', 'let x:&mut P111=&mut *sa.arr[0].inner.r; sa.arr[1].inner.r.a=5i64; let y=x.a;'),
]
tmp = os.path.join(os.environ['TEMP'], 'r20-rust-build'); os.makedirs(tmp, exist_ok=True)
out = {}
for n, body in C:
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(main(body))
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:46s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(os.path.join(R, 'docs', 'l9.5', 'verify-b9-r20-rust-results.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
