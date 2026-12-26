import os, subprocess, re, json
D = r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b9-r1-rust-cases'; os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn add_mut(&mut self, o: &mut P21) -> i64 { self.a += o.a; self.a }
}
struct W24<'a> { r: &'a mut P21, s: &'a mut P21, k: i64 }
fn f23(a: i64, b: i64) -> i64 { a + b }
'''
C = {}
def add(n, s): C[n] = s
def wsrc(body):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut w=W24{r:&mut p,s:&mut q,k:7}; ' + body + ' }\n'
def vsrc(body):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p,s:&mut q,k:7}); ' + body + ' }\n'
def asrc(body):
    return 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut a:[W24;1]=[W24{r:&mut p,s:&mut q,k:7}]; ' + body + ' }\n'
add('B9R1_S4_reborrow_other_root_q', wsrc('let r=&mut *w.r; let x=r.b + q.b;'))
add('B9R1_S5_call_other_root_q', wsrc('let r=&mut *w.r; let x=f23(r.b, q.b);'))
add('B9R1_S6_tuple_other_root_q', wsrc('let r=&mut *w.r; let t=(r.b, q.b);'))
add('B9R1_S1_self_bump_w_s', wsrc('let x=w.r.bump(w.s.b+1);'))
add('B9R1_S2_self_add_mut_w_s', wsrc('let x=w.r.add_mut(&mut *w.s);'))
add('B9R1_S3_reborrow_then_w_s', wsrc('let r=&mut *w.r; let x=r.b + w.s.b;'))
add('B9R1_S8_arr_reborrow_plus_p', asrc('let r=&mut *a[0].r; let x=r.b + p.b;'))
add('B9R1_S9_arr_reborrow_call_p', asrc('let r=&mut *a[0].r; let x=f23(r.b, p.b);'))
add('B9R1_T1_then_w_s_kept', wsrc('let r=&mut *w.r; let x=r.b + q.b; let y=w.s.b;'))
add('B9R1_T2_then_w_r_a_kept', wsrc('let r=&mut *w.r; let x=r.b + q.b; let y=w.r.a;'))
add('B9R1_T3_root_first_kept', wsrc('let r=&mut *w.r; let x=q.b + r.b;'))
add('B9R1_T4_tuple_then_s_kept', wsrc('let r=&mut *w.r; let t=(r.b, q.b); let y=w.s.b;'))
add('B9R1_T5_call_then_s_kept', wsrc('let r=&mut *w.r; let x=f23(r.b, q.b); let y=w.s.b;'))
add('B9R1_S7_nested_reborrow_fp', wsrc('let r=&mut *w.r; let r2=&mut *r; let x=r2.b + p.b;'))
add('B9R1_Arr_X3_fp_kept', asrc('let x=a[0].r.bump(a[0].r.b+1);'))
add('B9R1_Arr_X4_fp_kept', asrc('let x=a[0].r.add_mut(&mut *a[0].s);'))
add('B9R1_Vec_X3_nonfp_kept', vsrc('let x=v[0].r.bump(v[0].r.b+1);'))
add('B9R1_Vec_X4_nonfp_kept', vsrc('let x=v[0].r.add_mut(&mut *v[0].s);'))
add('B9R1_R29_R1_regression', wsrc('let r=&mut *w.r; let x=r.b + p.b;'))
add('B9R1_R29_R2_regression', wsrc('let r=&mut *w.r; let x=r.b + p.b; let y=w.s.b;'))
add('B9R1_R29_Q7_regression', vsrc('let r=&mut *v[0].r; let x=r.b + p.b;'))
add('B9R1_Z3_regression', vsrc('let x=v[0].r.bump(1);'))
tmp = r'C:\Users\20823\AppData\Local\Temp\b9r1-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in C.items():
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:32s} rc={r.returncode} {','.join(codes) or '-'} {first[:40]}")
open(r'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-b9-r1-rust-results.json', 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
