import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'
CORE = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) i64 {
        self.a += k
        return self.a
    }
    fn add_mut(&mut self, o: &mut P21) i64 {
        self.a += o.a
        return self.a
    }
}
struct O21 { i: i64 }
'''
def wr(path, names, base, cases):
    D = os.path.join(R, 'scripts', path); os.makedirs(D, exist_ok=True)
    meta = []
    for n, k, role, src in cases:
        open(os.path.join(D, n + '.man'), 'w', encoding='utf-8', newline='\n').write(base + src)
        meta.append({'name': n, 'round': names, 'kind': k, 'role': role})
    open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
    print(path, len(cases))

# ---------------- R16: Vec dead mut holder liveness ----------------
B16 = CORE + '''struct W24 { r: &mut P21, s: &mut P21 }
struct SA { arr: [W24; 2], arr2: [W24; 2], w: W24 }
'''
def vmain(extra, body):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut p2: P21 = P21(5i64, 6i64)\n    let mut q2: P21 = P21(7i64, 8i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p2, &mut q2))\n' + extra + body + '}\n'
def samain(body):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut r: P21 = P21(5i64, 6i64)\n    let mut s: P21 = P21(7i64, 8i64)\n    let mut p3: P21 = P21(11i64, 12i64)\n    let mut q3: P21 = P21(13i64, 14i64)\n    let mut p4: P21 = P21(21i64, 22i64)\n    let mut q4: P21 = P21(23i64, 24i64)\n    let mut p5: P21 = P21(31i64, 32i64)\n    let mut q5: P21 = P21(33i64, 34i64)\n    let sa: SA = SA([W24(&mut p, &mut q), W24(&mut r, &mut s)], [W24(&mut p4, &mut q4), W24(&mut p5, &mut q5)], W24(&mut p3, &mut q3))\n' + body + '}\n'
r16 = [
 ('B9R16_v_dead_unused_allow', 'allow_fix', 'R15 FP closed: o unused; v[0].r.bump(p.b) R15 reject -> R16 allow', vmain('    let o: W24 = W24(&mut p, &mut q)\n', '    let z: i64 = v[0].r.bump(p.b)\n    return z\n')),
 ('B9R16_v_dead_binary_allow', 'allow_fix', 'R15 FP closed: v[0].r.bump(p.b+q.b) R15 reject -> R16 allow', vmain('    let o: W24 = W24(&mut p, &mut q)\n', '    let z: i64 = v[0].r.bump(p.b + q.b)\n    return z\n')),
 ('B9R16_v_dead_mut_allow', 'allow_fix', 'R15 FP closed: v[0].r.add_mut(&mut p) R15 reject -> R16 allow', vmain('    let o: W24 = W24(&mut p, &mut q)\n', '    let z: i64 = v[0].r.add_mut(&mut p)\n    return z\n')),
 ('B9R16_v_read_before_allow', 'allow_fix', 'R15 FP closed: let y=o.s.a before call R15 reject -> R16 allow', vmain('    let o: W24 = W24(&mut p, &mut q)\n    let w: i64 = o.s.a\n', '    let z: i64 = v[0].r.bump(p.b)\n    return z + w\n')),
 ('B9R16_v_loop_dead_allow', 'allow_fix', 'R15 FP closed: loop v[0].r.bump(p.b) with o unused R15 reject -> R16 allow', vmain('    let o: W24 = W24(&mut p, &mut q)\n    let mut t: i64 = 0i64\n', '    for i in 0i64..3i64 {\n        t += v[0].r.bump(p.b)\n    }\n    return t\n')),
 ('B9R16_v_push_move_kept', 'reject_kept', 'kept reject: vec_push(v, o) move (Rust E0503)', vmain('    let o: W24 = W24(&mut p, &mut q)\n    let z: i64 = v[0].r.bump(p.b)\n', '    vec_push(v, o)\n    return z\n')),
 ('B9R16_v_borrowed_kept', 'reject_kept', 'kept reject: let x=&o; x used after; v[0].r.bump(p.b) (E0503)', vmain('    let o: W24 = W24(&mut p, &mut q)\n    let x: &W24 = &o\n', '    let z: i64 = v[0].r.bump(p.b)\n    let w: i64 = x.s.a\n    return z + w\n')),
 ('B9R16_v_after_kept', 'reject_kept', 'kept reject: o.s.a read after call (E0503)', vmain('    let o: W24 = W24(&mut p, &mut q)\n', '    let z: i64 = v[0].r.bump(p.b)\n    let w: i64 = o.s.a\n    return z + w\n')),
 ('B9R16_v_loop_after_kept', 'reject_kept', 'kept reject: loop then o.s.a read (E0503)', vmain('    let o: W24 = W24(&mut p, &mut q)\n    let mut t: i64 = 0i64\n', '    for i in 0i64..3i64 {\n        t += v[0].r.bump(p.b)\n    }\n    let w: i64 = o.s.a\n    return t + w\n')),
 ('B9R16_v_push_elem_p_kept', 'reject_kept', 'kept reject: vec_push(v, W(&mut p,...)); v[0].r.bump(p.b) (E0503)', vmain('', '    vec_push(v, W24(&mut p, &mut q))\n    let z: i64 = v[0].r.bump(p.b)\n    return z\n')),
 ('B9R16_v_self_kept', 'reject_kept', 'kept reject: v[0].r.bump(v[0].r.b+1) (E0502)', vmain('', '    let z: i64 = v[0].r.bump(v[0].r.b + 1i64)\n    return z\n')),
 ('B9R16_v_live_shared_allow', 'allow', 'R13 keep allow: let x=&o; v[0].r.bump(o.i); let y=x.i', vmain('    let o: O21 = O21(1i64)\n    let x: &O21 = &o\n', '    let z: i64 = v[0].r.bump(o.i)\n    let w: i64 = x.i\n    return z + w\n')),
 ('B9R16_F_w_mut_arr_kept', 'reject_kept', 'R16 FP kept: sa.w.r.add_mut(&mut *sa.arr[0].r) reject (Rust allow; R17+)', samain('    let z: i64 = sa.w.r.add_mut(&mut *sa.arr[0].r)\n    return z\n')),
]
wr('verify-b9-r16-cases', 'B9R16', B16, r16)

# ---------------- R17: borrow origin disjoint mut ----------------
B17 = CORE + '''struct W24 { r: &mut P21, s: &mut P21 }
struct SA { arr: [W24; 2], arr2: [W24; 2], w: W24 }
'''
SA17 = samain  # same as R16 samain
r17 = [
 ('B9R17_w_mut_arr_allow', 'allow_fix', 'R16 FP closed: sa.w.r.add_mut(&mut *sa.arr[0].r) R16 reject -> R17 allow', SA17('    let z: i64 = sa.w.r.add_mut(&mut *sa.arr[0].r)\n    return z\n')),
 ('B9R17_w_mut_arr_s_allow', 'allow_fix', 'R16 FP closed: sa.w.r.add_mut(&mut *sa.arr[0].s) R16 reject -> R17 allow', SA17('    let z: i64 = sa.w.r.add_mut(&mut *sa.arr[0].s)\n    return z\n')),
 ('B9R17_arr_mut_w_allow', 'allow_fix', 'R16 FP closed: sa.arr[0].r.add_mut(&mut *sa.w.r) R16 reject -> R17 allow', SA17('    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.w.r)\n    return z\n')),
 ('B9R17_arr_mut_w_s_allow', 'allow_fix', 'R16 FP closed: sa.arr[0].r.add_mut(&mut *sa.w.s) R16 reject -> R17 allow', SA17('    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.w.s)\n    return z\n')),
 ('B9R17_w_mut_w_s_allow', 'allow_fix', 'R16 FP closed: sa.w.r.add_mut(&mut *sa.w.s) R16 reject -> R17 allow', SA17('    let z: i64 = sa.w.r.add_mut(&mut *sa.w.s)\n    return z\n')),
 ('B9R17_arr_mut_arr_s_allow', 'allow_fix', 'R16 FP closed: sa.arr[0].r.add_mut(&mut *sa.arr[0].s) R16 reject -> R17 allow', SA17('    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr[0].s)\n    return z\n')),
 ('B9R17_w_self_kept', 'reject_kept', 'kept reject: sa.w.r.add_mut(&mut *sa.w.r) (E0499)', SA17('    let z: i64 = sa.w.r.add_mut(&mut *sa.w.r)\n    return z\n')),
 ('B9R17_arr_self_kept', 'reject_kept', 'kept reject: sa.arr[0].r.add_mut(&mut *sa.arr[0].r) (E0499)', SA17('    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr[0].r)\n    return z\n')),
 ('B9R17_arr_other_idx_kept', 'reject_kept', 'kept reject: sa.arr[0].r.add_mut(&mut *sa.arr[1].r) (E0499)', SA17('    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr[1].r)\n    return z\n')),
 ('B9R17_root_p_kept', 'reject_kept', 'kept reject: sa.arr[0].r.bump(p.b) (E0503)', SA17('    let z: i64 = sa.arr[0].r.bump(p.b)\n    return z\n')),
 ('B9R17_w_root_p3_kept', 'reject_kept', 'kept reject: sa.w.r.bump(p3.b) (E0503)', SA17('    let z: i64 = sa.w.r.bump(p3.b)\n    return z\n')),
 ('B9R17_arr2_mut_allow', 'allow', 'R15 keep allow: sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)', SA17('    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)\n    return z\n')),
 ('B9R17_w_read_arr_allow', 'allow', 'R14 keep allow: sa.w.r.bump(sa.arr[0].r.b)', SA17('    let z: i64 = sa.w.r.bump(sa.arr[0].r.b)\n    return z\n')),
]
wr('verify-b9-r17-cases', 'B9R17', B17, r17)

# ---------------- R18: nested sibling fields ----------------
B18 = CORE + '''struct W24 { r: &mut P21, s: &mut P21 }
struct IN { arr: [W24; 2], arr2: [W24; 2], w: W24 }
struct SA { inner: IN, inner2: IN }
'''
def sa18(body):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut r: P21 = P21(5i64, 6i64)\n    let mut s: P21 = P21(7i64, 8i64)\n    let mut p3: P21 = P21(11i64, 12i64)\n    let mut q3: P21 = P21(13i64, 14i64)\n    let mut p4: P21 = P21(21i64, 22i64)\n    let mut q4: P21 = P21(23i64, 24i64)\n    let mut p5: P21 = P21(31i64, 32i64)\n    let mut q5: P21 = P21(33i64, 34i64)\n    let mut pa: P21 = P21(41i64, 42i64)\n    let mut qa: P21 = P21(43i64, 44i64)\n    let mut pb: P21 = P21(45i64, 46i64)\n    let mut qb: P21 = P21(47i64, 48i64)\n    let sa: SA = SA(IN([W24(&mut p, &mut q), W24(&mut r, &mut s)], [W24(&mut p4, &mut q4), W24(&mut p5, &mut q5)], W24(&mut p3, &mut q3)), IN([W24(&mut pa, &mut qa), W24(&mut r, &mut s)], [W24(&mut p4, &mut q4), W24(&mut p5, &mut q5)], W24(&mut pb, &mut qb)))\n' + body + '}\n'
# NOTE: r/s reused in inner2 would double-borrow; use distinct p6/q6 etc. fix below in helper via fresh roots
def sa18(body):
    return 'fn main() i64 {\n' + ''.join(f'    let mut p{i}: P21 = P21({i}i64, {i+1}i64)\n' for i in range(1, 21)) + '    let sa: SA = SA(IN([W24(&mut p1, &mut p2), W24(&mut p3, &mut p4)], [W24(&mut p5, &mut p6), W24(&mut p7, &mut p8)], W24(&mut p9, &mut p10)), IN([W24(&mut p11, &mut p12), W24(&mut p13, &mut p14)], [W24(&mut p15, &mut p16), W24(&mut p17, &mut p18)], W24(&mut p19, &mut p20)))\n' + body + '}\n'
r18 = [
 ('B9R18_deep_read_allow', 'allow_fix', 'R17 FP closed: sa.inner.arr[0].r.bump(sa.inner.w.r.b) R17 reject -> R18 allow', sa18('    let z: i64 = sa.inner.arr[0].r.bump(sa.inner.w.r.b)\n    return z\n')),
 ('B9R18_deep_read_s_allow', 'allow_fix', 'R17 FP closed: sa.inner.arr[0].r.bump(sa.inner.w.s.b) R17 reject -> R18 allow', sa18('    let z: i64 = sa.inner.arr[0].r.bump(sa.inner.w.s.b)\n    return z\n')),
 ('B9R18_deep_mut_allow', 'allow_fix', 'R17 FP closed: sa.inner.arr[0].r.add_mut(&mut *sa.inner.w.r) R17 reject -> R18 allow', sa18('    let z: i64 = sa.inner.arr[0].r.add_mut(&mut *sa.inner.w.r)\n    return z\n')),
 ('B9R18_deep_mut_rev_allow', 'allow_fix', 'R17 FP closed: sa.inner.w.r.add_mut(&mut *sa.inner.arr[0].r) R17 reject -> R18 allow', sa18('    let z: i64 = sa.inner.w.r.add_mut(&mut *sa.inner.arr[0].r)\n    return z\n')),
 ('B9R18_deep_mut_arr2_allow', 'allow_fix', 'R17 FP closed: sa.inner.arr[0].r.add_mut(&mut *sa.inner.arr2[0].r) R17 reject -> R18 allow', sa18('    let z: i64 = sa.inner.arr[0].r.add_mut(&mut *sa.inner.arr2[0].r)\n    return z\n')),
 ('B9R18_inner2_read_allow', 'allow', 'R14 keep allow: sa.inner.arr[0].r.bump(sa.inner2.w.r.b)', sa18('    let z: i64 = sa.inner.arr[0].r.bump(sa.inner2.w.r.b)\n    return z\n')),
 ('B9R18_inner2_mut_allow', 'allow', 'R14 keep allow: sa.inner.arr[0].r.add_mut(&mut *sa.inner2.w.r)', sa18('    let z: i64 = sa.inner.arr[0].r.add_mut(&mut *sa.inner2.w.r)\n    return z\n')),
 ('B9R18_deep_borrowed_kept', 'reject_kept', 'kept reject: sa.inner.arr[0].r.bump(p.b) (E0503)', sa18('    let z: i64 = sa.inner.arr[0].r.bump(p1.b)\n    return z\n')),
 ('B9R18_deep_self_kept', 'reject_kept', 'kept reject: sa.inner.arr[0].r.add_mut(&mut *sa.inner.arr[0].r) (E0499)', sa18('    let z: i64 = sa.inner.arr[0].r.add_mut(&mut *sa.inner.arr[0].r)\n    return z\n')),
 ('B9R18_deep_other_idx_kept', 'reject_kept', 'kept reject: sa.inner.arr[0].r.add_mut(&mut *sa.inner.arr[1].r) (E0499)', sa18('    let z: i64 = sa.inner.arr[0].r.add_mut(&mut *sa.inner.arr[1].r)\n    return z\n')),
 ('B9R18_deep_w_root_kept', 'reject_kept', 'kept reject: sa.inner.w.r.bump(p9.b) (E0503)', sa18('    let z: i64 = sa.inner.w.r.bump(p9.b)\n    return z\n')),
 ('B9R18_deep_w_self_kept', 'reject_kept', 'kept reject: sa.inner.w.r.add_mut(&mut *sa.inner.w.r) (E0499)', sa18('    let z: i64 = sa.inner.w.r.add_mut(&mut *sa.inner.w.r)\n    return z\n')),
 ('B9R18_deep_self_read_allow', 'allow', 'keep allow: sa.inner.arr[0].r.bump(sa.inner.arr[0].r.b+1)', sa18('    let z: i64 = sa.inner.arr[0].r.bump(sa.inner.arr[0].r.b + 1i64)\n    return z\n')),
]
wr('verify-b9-r18-cases', 'B9R18', B18, r18)

# ---------------- R19: post-index nested sibling mut ----------------
B19 = CORE + '''struct WI { r: &mut P21, s: &mut P21 }
struct W24 { r: &mut P21, s: &mut P21, inner: WI }
struct SA { arr: [W24; 2], arr2: [W24; 2], w: W24 }
'''
def sa19(body):
    return 'fn main() i64 {\n' + ''.join(f'    let mut p{i}: P21 = P21({i}i64, {i+1}i64)\n' for i in range(1, 25)) + '    let sa: SA = SA([W24(&mut p1, &mut p2, WI(&mut p3, &mut p4)), W24(&mut p5, &mut p6, WI(&mut p7, &mut p8))], [W24(&mut p9, &mut p10, WI(&mut p11, &mut p12)), W24(&mut p13, &mut p14, WI(&mut p15, &mut p16))], W24(&mut p17, &mut p18, WI(&mut p19, &mut p20)))\n' + body + '}\n'
r19 = [
 ('B9R19_inner_mut_allow', 'allow_fix', 'R18 FP closed: sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].inner.s) R18 reject -> R19 allow', sa19('    let z: i64 = sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].inner.s)\n    return z\n')),
 ('B9R19_inner_mut_rev_allow', 'allow_fix', 'R18 FP closed: sa.arr[0].inner.s.add_mut(&mut *sa.arr[0].inner.r) R18 reject -> R19 allow', sa19('    let z: i64 = sa.arr[0].inner.s.add_mut(&mut *sa.arr[0].inner.r)\n    return z\n')),
 ('B9R19_cross_index_inner_allow', 'allow_fix', 'R18 FP closed: sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].inner.s) R18 reject -> R19 allow', sa19('    let z: i64 = sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].inner.s)\n    return z\n')),
 ('B9R19_inner_outer_allow', 'allow', 'R18 keep allow: sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].r)', sa19('    let z: i64 = sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].r)\n    return z\n')),
 ('B9R19_cross_index_diff_allow', 'allow', 'R19 locked allow: sa.arr[0].r.add_mut(&mut *sa.arr[1].s)', sa19('    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr[1].s)\n    return z\n')),
 ('B9R19_same_index_diff_allow', 'allow', 'R19 locked allow: sa.arr[0].r.add_mut(&mut *sa.arr[0].s)', sa19('    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr[0].s)\n    return z\n')),
 ('B9R19_inner_read_allow', 'allow', 'keep allow: sa.arr[0].inner.r.bump(sa.arr[0].inner.s.b)', sa19('    let z: i64 = sa.arr[0].inner.r.bump(sa.arr[0].inner.s.b)\n    return z\n')),
 ('B9R19_inner_same_kept', 'reject_kept', 'kept reject: sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].inner.r) (E0499)', sa19('    let z: i64 = sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].inner.r)\n    return z\n')),
 ('B9R19_cross_index_same_inner_kept', 'reject_kept', 'kept reject: sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].inner.r) (E0499)', sa19('    let z: i64 = sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].inner.r)\n    return z\n')),
 ('B9R19_borrowed_p_kept', 'reject_kept', 'kept reject: sa.arr[0].inner.r.bump(p1.b) (E0503)', sa19('    let z: i64 = sa.arr[0].inner.r.bump(p1.b)\n    return z\n')),
 ('B9R19_root_mut_kept', 'reject_kept', 'kept reject: sa.arr[0].inner.r.add_mut(&mut p1) (E0499)', sa19('    let z: i64 = sa.arr[0].inner.r.add_mut(&mut p1)\n    return z\n')),
 ('B9R19_cross_index_same_field_kept', 'reject_kept', 'kept reject: sa.arr[0].r.add_mut(&mut *sa.arr[1].r) (E0499)', sa19('    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr[1].r)\n    return z\n')),
]
wr('verify-b9-r19-cases', 'B9R19', B19, r19)
