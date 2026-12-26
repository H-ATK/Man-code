import os, subprocess, re, json
R = r'C:\Users\20823\Desktop\Man语言开发'
H = '''#![allow(unused)]
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) -> i64 { self.a += k; self.a }
    fn add_mut(&mut self, o: &mut P21) -> i64 { self.a += o.a; self.a }
}
struct O21 { i: i64 }
'''
def save(round_tag, cases):
    D = os.path.join(R, 'scripts', f'verify-b9-{round_tag.lower()}-rust-cases'); os.makedirs(D, exist_ok=True)
    tmp = os.path.join(os.environ['TEMP'], f'{round_tag.lower()}-rust-build'); os.makedirs(tmp, exist_ok=True)
    out = {}
    for n, src in cases:
        p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
        r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
        err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
        out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
        print(f"{n:44s} rc={r.returncode} {','.join(codes) or '-'} {first[:36]}")
    open(os.path.join(R, 'docs', 'l9.5', f'verify-b9-{round_tag.lower()}-rust-results.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
    print(round_tag, 'rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))

# ---------------- R16 ----------------
W16 = '''struct W24<'a> { r: &'a mut P21, s: &'a mut P21 }
struct SA<'a> { arr: [W24<'a>; 2], arr2: [W24<'a>; 2], w: W24<'a> }
'''
def vmain16(pre, body):
    return W16 + 'fn main() { let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut p2=P21{a:5,b:6}; let mut q2=P21{a:7,b:8}; let mut v:Vec<W24>=Vec::new(); v.push(W24{r:&mut p2,s:&mut q2}); ' + pre + body + ' }\n'
def samain16(body):
    return W16 + 'fn main() { let mut p1=P21{a:1,b:2}; let mut p2=P21{a:3,b:4}; let mut p3=P21{a:5,b:6}; let mut p4=P21{a:7,b:8}; let mut p5=P21{a:9,b:10}; let mut p6=P21{a:11,b:12}; let mut p7=P21{a:13,b:14}; let mut p8=P21{a:15,b:16}; let mut p9=P21{a:17,b:18}; let mut p10=P21{a:19,b:20}; let sa=SA{arr:[W24{r:&mut p1,s:&mut p2},W24{r:&mut p3,s:&mut p4}],arr2:[W24{r:&mut p5,s:&mut p6},W24{r:&mut p7,s:&mut p8}],w:W24{r:&mut p9,s:&mut p10}}; ' + body + ' }\n'
r16 = [
 ('B9R16_v_dead_unused_allow', vmain16('let o=W24{r:&mut p,s:&mut q}; ', 'let z=v[0].r.bump(p.b);')),
 ('B9R16_v_dead_binary_allow', vmain16('let o=W24{r:&mut p,s:&mut q}; ', 'let z=v[0].r.bump(p.b+q.b);')),
 ('B9R16_v_dead_mut_allow', vmain16('let o=W24{r:&mut p,s:&mut q}; ', 'let z=v[0].r.add_mut(&mut p);')),
 ('B9R16_v_read_before_allow', vmain16('let o=W24{r:&mut p,s:&mut q}; let w=o.s.a; ', 'let z=v[0].r.bump(p.b);')),
 ('B9R16_v_loop_dead_allow', vmain16('let o=W24{r:&mut p,s:&mut q}; let mut t=0i64; ', 'for i in 0..3 { t += v[0].r.bump(p.b); }')),
 ('B9R16_v_push_move_kept', vmain16('let o=W24{r:&mut p,s:&mut q}; let z=v[0].r.bump(p.b); ', 'vec_push(v, o);')),
 ('B9R16_v_borrowed_kept', vmain16('let o=W24{r:&mut p,s:&mut q}; let x=&o; ', 'let z=v[0].r.bump(p.b); let w=x.s.a;')),
 ('B9R16_v_after_kept', vmain16('let o=W24{r:&mut p,s:&mut q}; ', 'let z=v[0].r.bump(p.b); let w=o.s.a;')),
 ('B9R16_v_loop_after_kept', vmain16('let o=W24{r:&mut p,s:&mut q}; let mut t=0i64; ', 'for i in 0..3 { t += v[0].r.bump(p.b); } let w=o.s.a;')),
 ('B9R16_v_push_elem_p_kept', vmain16('', 'v.push(W24{r:&mut p,s:&mut q}); let z=v[0].r.bump(p.b);')),
 ('B9R16_v_self_kept', vmain16('', 'let z=v[0].r.bump(v[0].r.b+1);')),
 ('B9R16_v_live_shared_allow', vmain16('let o=O21{i:1}; let x=&o; ', 'let z=v[0].r.bump(o.i); let w=x.i;')),
 ('B9R16_F_w_mut_arr_kept', samain16('let z=sa.w.r.add_mut(&mut *sa.arr[0].r);')),
]
save('R16', r16)

# ---------------- R17 ----------------
r17 = [
 ('B9R17_w_mut_arr_allow', samain16('let z=sa.w.r.add_mut(&mut *sa.arr[0].r);')),
 ('B9R17_w_mut_arr_s_allow', samain16('let z=sa.w.r.add_mut(&mut *sa.arr[0].s);')),
 ('B9R17_arr_mut_w_allow', samain16('let z=sa.arr[0].r.add_mut(&mut *sa.w.r);')),
 ('B9R17_arr_mut_w_s_allow', samain16('let z=sa.arr[0].r.add_mut(&mut *sa.w.s);')),
 ('B9R17_w_mut_w_s_allow', samain16('let z=sa.w.r.add_mut(&mut *sa.w.s);')),
 ('B9R17_arr_mut_arr_s_allow', samain16('let z=sa.arr[0].r.add_mut(&mut *sa.arr[0].s);')),
 ('B9R17_w_self_kept', samain16('let z=sa.w.r.add_mut(&mut *sa.w.r);')),
 ('B9R17_arr_self_kept', samain16('let z=sa.arr[0].r.add_mut(&mut *sa.arr[0].r);')),
 ('B9R17_arr_other_idx_kept', samain16('let z=sa.arr[0].r.add_mut(&mut *sa.arr[1].r);')),
 ('B9R17_root_p_kept', samain16('let z=sa.arr[0].r.bump(p1.b);')),
 ('B9R17_w_root_p3_kept', samain16('let z=sa.w.r.bump(p9.b);')),
 ('B9R17_arr2_mut_allow', samain16('let z=sa.arr[0].r.add_mut(&mut *sa.arr2[0].r);')),
 ('B9R17_w_read_arr_allow', samain16('let z=sa.w.r.bump(sa.arr[0].r.b);')),
]
save('R17', r17)

# ---------------- R18 ----------------
H18 = '''struct W24<'a> { r: &'a mut P21, s: &'a mut P21 }
struct IN<'a> { arr: [W24<'a>; 2], arr2: [W24<'a>; 2], w: W24<'a> }
struct SA<'a> { inner: IN<'a>, inner2: IN<'a> }
'''
def sa18(body):
    roots = ''.join(f'let mut p{i}=P21{{a:{i},b:{i+1}}}; ' for i in range(1, 21))
    return H18 + 'fn main() { ' + roots + 'let sa=SA{inner:IN{arr:[W24{r:&mut p1,s:&mut p2},W24{r:&mut p3,s:&mut p4}],arr2:[W24{r:&mut p5,s:&mut p6},W24{r:&mut p7,s:&mut p8}],w:W24{r:&mut p9,s:&mut p10}},inner2:IN{arr:[W24{r:&mut p11,s:&mut p12},W24{r:&mut p13,s:&mut p14}],arr2:[W24{r:&mut p15,s:&mut p16},W24{r:&mut p17,s:&mut p18}],w:W24{r:&mut p19,s:&mut p20}}}; ' + body + ' }\n'
r18 = [
 ('B9R18_deep_read_allow', sa18('let z=sa.inner.arr[0].r.bump(sa.inner.w.r.b);')),
 ('B9R18_deep_read_s_allow', sa18('let z=sa.inner.arr[0].r.bump(sa.inner.w.s.b);')),
 ('B9R18_deep_mut_allow', sa18('let z=sa.inner.arr[0].r.add_mut(&mut *sa.inner.w.r);')),
 ('B9R18_deep_mut_rev_allow', sa18('let z=sa.inner.w.r.add_mut(&mut *sa.inner.arr[0].r);')),
 ('B9R18_deep_mut_arr2_allow', sa18('let z=sa.inner.arr[0].r.add_mut(&mut *sa.inner.arr2[0].r);')),
 ('B9R18_inner2_read_allow', sa18('let z=sa.inner.arr[0].r.bump(sa.inner2.w.r.b);')),
 ('B9R18_inner2_mut_allow', sa18('let z=sa.inner.arr[0].r.add_mut(&mut *sa.inner2.w.r);')),
 ('B9R18_deep_borrowed_kept', sa18('let z=sa.inner.arr[0].r.bump(p1.b);')),
 ('B9R18_deep_self_kept', sa18('let z=sa.inner.arr[0].r.add_mut(&mut *sa.inner.arr[0].r);')),
 ('B9R18_deep_other_idx_kept', sa18('let z=sa.inner.arr[0].r.add_mut(&mut *sa.inner.arr[1].r);')),
 ('B9R18_deep_w_root_kept', sa18('let z=sa.inner.w.r.bump(p9.b);')),
 ('B9R18_deep_w_self_kept', sa18('let z=sa.inner.w.r.add_mut(&mut *sa.inner.w.r);')),
 ('B9R18_deep_self_read_allow', sa18('let z=sa.inner.arr[0].r.bump(sa.inner.arr[0].r.b+1);')),
]
save('R18', r18)

# ---------------- R19 ----------------
H19 = '''struct WI<'a> { r: &'a mut P21, s: &'a mut P21 }
struct W24<'a> { r: &'a mut P21, s: &'a mut P21, inner: WI<'a> }
struct SA<'a> { arr: [W24<'a>; 2], arr2: [W24<'a>; 2], w: W24<'a> }
'''
def sa19(body):
    roots = ''.join(f'let mut p{i}=P21{{a:{i},b:{i+1}}}; ' for i in range(1, 25))
    return H19 + 'fn main() { ' + roots + 'let sa=SA{arr:[W24{r:&mut p1,s:&mut p2,inner:WI{r:&mut p3,s:&mut p4}},W24{r:&mut p5,s:&mut p6,inner:WI{r:&mut p7,s:&mut p8}}],arr2:[W24{r:&mut p9,s:&mut p10,inner:WI{r:&mut p11,s:&mut p12}},W24{r:&mut p13,s:&mut p14,inner:WI{r:&mut p15,s:&mut p16}}],w:W24{r:&mut p17,s:&mut p18,inner:WI{r:&mut p21,s:&mut p22}}}; ' + body + ' }\n'
r19 = [
 ('B9R19_inner_mut_allow', sa19('let z=sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].inner.s);')),
 ('B9R19_inner_mut_rev_allow', sa19('let z=sa.arr[0].inner.s.add_mut(&mut *sa.arr[0].inner.r);')),
 ('B9R19_cross_index_inner_allow', sa19('let z=sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].inner.s);')),
 ('B9R19_inner_outer_allow', sa19('let z=sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].r);')),
 ('B9R19_cross_index_diff_allow', sa19('let z=sa.arr[0].r.add_mut(&mut *sa.arr[1].s);')),
 ('B9R19_same_index_diff_allow', sa19('let z=sa.arr[0].r.add_mut(&mut *sa.arr[0].s);')),
 ('B9R19_inner_read_allow', sa19('let z=sa.arr[0].inner.r.bump(sa.arr[0].inner.s.b);')),
 ('B9R19_inner_same_kept', sa19('let z=sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].inner.r);')),
 ('B9R19_cross_index_same_inner_kept', sa19('let z=sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].inner.r);')),
 ('B9R19_borrowed_p_kept', sa19('let z=sa.arr[0].inner.r.bump(p1.b);')),
 ('B9R19_root_mut_kept', sa19('let z=sa.arr[0].inner.r.add_mut(&mut p1);')),
 ('B9R19_cross_index_same_field_kept', sa19('let z=sa.arr[0].r.add_mut(&mut *sa.arr[1].r);')),
]
save('R19', r19)
