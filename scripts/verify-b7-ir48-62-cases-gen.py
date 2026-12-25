import os, json, subprocess, re
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b7-ir48-62-cases')
os.makedirs(D, exist_ok=True)
HEAD = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct SV { v: Vec<&mut i64> }
struct SA { a: [&mut i64; 2] }
struct SR { v: Vec<&i64> }
struct WR { r: &mut i64 }
struct Inner { v: Vec<&mut i64>, x: i64 }
struct Outer { i: Inner }
struct S { x: i64, v: Vec<&mut i64> }
fn g(r: &mut i64) i64 { return 0i64 }
fn gs(r: &i64) i64 { return *r }
'''
# (name, round, kind, role, src) kind: reject / allow / precision (fix allow) / precision_reject
C = []
def add(name, rnd, kind, role, src):
    C.append({'name': name, 'round': rnd, 'kind': kind, 'role': role, 'src': src})
# IR-48 (R1)
add('IR48_K3_q1_write_z1', 'R1', 'reject', 'IR-48/R1: field Vec q on [1], write sibling root z1', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    vec_push(sv.v, &mut z2)
    let q: &mut i64 = &mut *sv.v[1]
    z1 = 5i64
    *q = 6i64
    return 0
}
''')
add('IR48_K5_shared_q_write_z1', 'R1', 'reject', 'IR-48/R1: shared q on [1] active, write sibling root z1', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    vec_push(sv.v, &mut z2)
    let q: &i64 = &*sv.v[1]
    z1 = 5i64
    let t: i64 = *q
    return 0
}
''')
add('IR48_read_sibling_allow', 'R1', 'allow', 'IR-48/R1 allow: read sibling element while q on [0]', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    vec_push(sv.v, &mut z2)
    let q: &mut i64 = &mut *sv.v[0]
    let t: i64 = *sv.v[1]
    *q = 6i64
    return 0
}
''')
# IR-49 (R2)
add('IR49_push_while_q', 'R2', 'reject', 'IR-49/R2: vec_push while element q live (realloc/UAF)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let q: &mut i64 = &mut *sv.v[0]
    vec_push(sv.v, &mut z2)
    *q = 6i64
    return 0
}
''')
add('IR49_clear_while_q', 'R2', 'reject', 'IR-49/R2: vec_clear while element q live', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let q: &mut i64 = &mut *sv.v[0]
    vec_clear(sv.v)
    *q = 6i64
    return 0
}
''')
add('IR49_push_other_vec_allow', 'R2', 'allow', 'IR-49/R2 allow: push to other Vec while q live', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let q: &mut i64 = &mut *sv.v[0]
    let mut v2: Vec<&mut i64> = vec_new()
    vec_push(v2, &mut z2)
    *q = 6i64
    return 0
}
''')
# IR-50 (R3)
add('IR50_F2_replace_vec_new', 'R3', 'reject', 'IR-50/R3: sv.v = vec_new() while q live (drop old buffer; UAF)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let q: &mut i64 = &mut *sv.v[0]
    sv.v = vec_new()
    *q = 6i64
    return 0
}
''')
add('IR50_F5_shared_borrow_sv', 'R3', 'reject', 'IR-50/R3: &sv shared borrow while q live', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let q: &mut i64 = &mut *sv.v[0]
    let r: &SV = &sv
    *q = 6i64
    return 0
}
''')
add('IR50_G2_array_sibling_allow', 'R3', 'allow', 'IR-50/R3 allow: array field sibling slot write while q on [0]', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut y: i64 = 5i64
    let mut sa = SA([&mut z1, &mut z2])
    let q: &mut i64 = &mut *sa.a[0]
    sa.a[1] = &mut y
    *q = 6i64
    return 0
}
''')
# IR-51 (R4)
add('IR51_K11_nested_vec_new', 'R4', 'reject', 'IR-51/R4: o.i.v = vec_new() while q on nested element (drop inner buffer)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut o = Outer(Inner(vec_new(), 0i64))
    vec_push(o.i.v, &mut z1)
    let q: &mut i64 = &mut *o.i.v[0]
    o.i.v = vec_new()
    *q = 6i64
    return 0
}
''')
add('IR51_K12_nested_sibling_slot', 'R4', 'reject', 'IR-51/R4: o.i.v[0] = &mut x while q on [1]', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut x: i64 = 5i64
    let mut o = Outer(Inner(vec_new(), 0i64))
    vec_push(o.i.v, &mut z1)
    vec_push(o.i.v, &mut z2)
    let q: &mut i64 = &mut *o.i.v[1]
    o.i.v[0] = &mut x
    *q = 6i64
    return 0
}
''')
add('IR51_K10_scalar_field_allow', 'R4', 'allow', 'IR-51/R4 allow: nested scalar field write while q on element', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut o = Outer(Inner(vec_new(), 0i64))
    vec_push(o.i.v, &mut z1)
    let q: &mut i64 = &mut *o.i.v[0]
    o.i.x = 9i64
    *q = 6i64
    return 0
}
''')
# IR-52 (R7)
add('IR52_DB_two_copies', 'R7', 'reject', 'IR-52/R7: copy &mut element twice (two exclusive aliases)', '''fn main() i64 {
    let mut z1: i64 = 6i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let r: &mut i64 = sv.v[0]
    let s: &mut i64 = sv.v[0]
    *r = 6i64
    *s = 7i64
    return 0
}
''')
add('IR52_EC_field_copy', 'R7', 'reject', 'IR-52/R7: copy &mut out of reference field w.r', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut y: i64 = 4i64
    let mut w = WR(&mut y)
    w.r = &mut z1
    let r: &mut i64 = w.r
    *r = 6i64
    return 0
}
''')
add('IR52_reborrow_arg_allow', 'R7', 'allow', 'IR-52/R7 allow: explicit reborrow &mut *sv.v[0] passed to g', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let a: i64 = g(&mut *sv.v[0])
    return 0
}
''')
# IR-53 (R8)
add('IR53_KD_write_q_first', 'R8', 'reject', 'IR-53/R8: w.r = q; *q=7; *w.r=6 (q write while w alias live)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut y: i64 = 4i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let q: &mut i64 = &mut *sv.v[0]
    let mut w = WR(&mut y)
    w.r = q
    *q = 7i64
    *w.r = 6i64
    return 0
}
''')
add('IR53_IA_slot_assign_q', 'R8', 'reject', 'IR-53/R8: sv.v[0] = q; *sv.v[0]=6; *q=7', '''fn main() i64 {
    let mut z2: i64 = 4i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z2)
    let mut z1: i64 = 3i64
    let q: &mut i64 = &mut z1
    sv.v[0] = q
    *sv.v[0] = 6i64
    *q = 7i64
    return 0
}
''')
add('IR53_JC_reborrow_allow', 'R8', 'allow', 'IR-53/R8 allow: explicit reborrow w.r=&mut *q; *w.r=6; *q=7 (local q)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut y: i64 = 4i64
    let q: &mut i64 = &mut z1
    let mut w = WR(&mut y)
    w.r = &mut *q
    *w.r = 6i64
    *q = 7i64
    return 0
}
''')
# IR-54 (R10)
add('IR54_HE_vecget_write', 'R10', 'reject', 'IR-54/R10: *vec_get(sv.v,0)=6 while q on [0]', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let q: &mut i64 = &mut *sv.v[0]
    *vec_get(sv.v, 0usize) = 6i64
    *q = 7i64
    return 0
}
''')
add('IR54_FB_sibling_write', 'R10', 'reject', 'IR-54/R10: *sv.v[0]=6 while q on [1]', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    vec_push(sv.v, &mut z2)
    let q: &mut i64 = &mut *sv.v[1]
    *sv.v[0] = 6i64
    *q = 7i64
    return 0
}
''')
add('IR54_GB_array_sibling_allow', 'R10', 'allow', 'IR-54/R10 allow: *sa.a[1]=6 while q on a[0] (array sibling)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut sa = SA([&mut z1, &mut z2])
    let q: &mut i64 = &mut *sa.a[0]
    *sa.a[1] = 6i64
    *q = 7i64
    return 0
}
''')
# IR-55 (R11)
add('IR55_ID_vecget_same_read', 'R11', 'reject', 'IR-55/R11: *vec_get(sv.v,0) read while q on same [0]', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let q: &mut i64 = &mut *sv.v[0]
    let t: i64 = *vec_get(sv.v, 0usize)
    *q = 6i64
    return 0
}
''')
add('IR55_ID4_dynamic_read', 'R11', 'reject', 'IR-55/R11: *vec_get(sv.v,idx) dynamic read while q live', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let q: &mut i64 = &mut *sv.v[0]
    let idx: usize = 0usize
    let t: i64 = *vec_get(sv.v, idx)
    *q = 6i64
    return 0
}
''')
add('IR55_ID2_sibling_const_allow', 'R11', 'allow', 'IR-55/R11 allow: *vec_get(sv.v,1) read while q on [0]', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    vec_push(sv.v, &mut z2)
    let q: &mut i64 = &mut *sv.v[0]
    let t: i64 = *vec_get(sv.v, 1usize)
    *q = 6i64
    return 0
}
''')
# IR-56 (R12)
add('IR56_JD_push_q', 'R12', 'reject', 'IR-56/R12: vec_push(v,q); *q=7; *v[0]=6', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut v: Vec<&mut i64> = vec_new()
    let q: &mut i64 = &mut z1
    vec_push(v, q)
    *q = 7i64
    *v[0] = 6i64
    return 0
}
''')
add('IR56_KB_vec_set_q', 'R12', 'reject', 'IR-56/R12: vec_set(v,0,q); *q=7; *v[0]=6', '''fn main() i64 {
    let mut z2: i64 = 4i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z2)
    let mut z1: i64 = 3i64
    let q: &mut i64 = &mut z1
    vec_set(v, 0usize, q)
    *q = 7i64
    *v[0] = 6i64
    return 0
}
''')
add('IR56_KD_reborrow_push_allow', 'R12', 'allow', 'IR-56/R12 allow: vec_push(v,&mut *q); *v[0]=6 (q not used after)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut v: Vec<&mut i64> = vec_new()
    let q: &mut i64 = &mut z1
    vec_push(v, &mut *q)
    *v[0] = 6i64
    return 0
}
''')
# IR-57 (R13)
add('IR57_NB_vec_extend', 'R13', 'reject', 'IR-57/R13: vec_extend(v,&w) copies &mut elements; *v[0]=7; *w[0]', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut w: Vec<&mut i64> = vec_new()
    vec_push(w, &mut z1)
    let mut v: Vec<&mut i64> = vec_new()
    vec_extend(v, &w)
    *v[0] = 7i64
    let t: i64 = *w[0]
    return 0
}
''')
add('IR57_OA_array_slice_extend', 'R13', 'reject', 'IR-57/R13: vec_extend(v,&sa.a) &mut array slice', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut sa = SA([&mut z1, &mut z2])
    let mut v: Vec<&mut i64> = vec_new()
    vec_extend(v, &sa.a)
    *v[0] = 7i64
    return 0
}
''')
add('IR57_OB_i64_extend_allow', 'R13', 'allow', 'IR-57/R13 allow: vec_extend i64 array', '''fn main() i64 {
    let a: [i64; 2] = [1i64, 2i64]
    let mut v: Vec<i64> = vec_new()
    vec_extend(v, &a)
    return 0
}
''')
# IR-58 (R14)
add('IR58_QA_match_q_first', 'R14', 'reject', 'IR-58/R14: match branch takes q (first branch)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut y: i64 = 4i64
    let q: &mut i64 = &mut z1
    let k: i64 = 0i64
    let r: &mut i64 = match k { 0i64 => q, _ => &mut y }
    *q = 7i64
    *r = 6i64
    return 0
}
''')
add('IR58_QA2_match_q_second', 'R14', 'reject', 'IR-58/R14: match branch takes q (second branch)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut y: i64 = 4i64
    let q: &mut i64 = &mut z1
    let k: i64 = 0i64
    let r: &mut i64 = match k { 0i64 => &mut y, _ => q }
    *q = 7i64
    *r = 6i64
    return 0
}
''')
add('IR58_QA4_match_reborrow_allow', 'R14', 'allow', 'IR-58/R14 allow: match branch &mut *q reborrow; *r=6; *q=7', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut y: i64 = 4i64
    let q: &mut i64 = &mut z1
    let k: i64 = 0i64
    let r: &mut i64 = match k { 0i64 => &mut *q, _ => &mut y }
    *r = 6i64
    *q = 7i64
    return 0
}
''')
# IR-59 (R15)
add('IR59_CL3_capture_then_use', 'R15', 'reject', 'IR-59/R15: closure captures q; call; then *q=6', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let q: &mut i64 = &mut z1
    let f = || -> i64 {
        *q = 7i64
        return 0i64
    }
    let a: i64 = f()
    *q = 6i64
    return 0
}
''')
add('IR59_CL3c_two_closures', 'R15', 'reject', 'IR-59/R15: two closures capture same q', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let q: &mut i64 = &mut z1
    let f = || -> i64 {
        *q = 7i64
        return 0i64
    }
    let g2 = || -> i64 {
        *q = 8i64
        return 0i64
    }
    let a: i64 = f()
    let b: i64 = g2()
    return 0
}
''')
add('IR59_TD_capture_before_use_allow', 'R15', 'allow', 'IR-59/R15 allow: *q=1 before closure capture', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let q: &mut i64 = &mut z1
    *q = 1i64
    let f = || -> i64 {
        *q = 7i64
        return 0i64
    }
    let a: i64 = f()
    return 0
}
''')
# IR-60 (R16)
add('IR60_UA_wr_capture_then_write', 'R16', 'reject', 'IR-60/R16: closure captures w; *w.r=6 before call', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut w = WR(&mut z1)
    let f = || -> i64 {
        *w.r = 7i64
        return 0i64
    }
    *w.r = 6i64
    let a: i64 = f()
    return 0
}
''')
add('IR60_UD_two_closures_w', 'R16', 'reject', 'IR-60/R16: two closures capture same w', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut w = WR(&mut z1)
    let f = || -> i64 {
        *w.r = 7i64
        return 0i64
    }
    let g2 = || -> i64 {
        *w.r = 8i64
        return 0i64
    }
    let a: i64 = f()
    let b: i64 = g2()
    return 0
}
''')
add('IR60_UE_unused_after_allow', 'R16', 'allow', 'IR-60/R16 allow: capture w, call twice, w unused after', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut w = WR(&mut z1)
    let f = || -> i64 {
        *w.r = 7i64
        return 0i64
    }
    let a: i64 = f()
    let b: i64 = f()
    return 0
}
''')
# IR-61 (R17)
add('IR61_RB_match_field_proj', 'R17', 'reject', 'IR-61/R17: match branch copies field projection w.r &mut', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut y: i64 = 4i64
    let mut w = WR(&mut z1)
    let q: &mut i64 = &mut *w.r
    let k: i64 = 0i64
    let r: &mut i64 = match k { 0i64 => w.r, _ => &mut y }
    *q = 7i64
    *r = 6i64
    return 0
}
''')
add('IR61_RC_match_vecget', 'R17', 'reject', 'IR-61/R17: match branch copies vec_get &mut temp', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut y: i64 = 4i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let q: &mut i64 = &mut *sv.v[0]
    let k: i64 = 0i64
    let r: &mut i64 = match k { 0i64 => vec_get(sv.v, 0usize), _ => &mut y }
    *q = 7i64
    *r = 6i64
    return 0
}
''')
add('IR61_RF_match_tuple', 'R17', 'reject', 'IR-61/R17: match branch tuple (q,1) copies &mut q', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut y: i64 = 4i64
    let q: &mut i64 = &mut z1
    let k: i64 = 0i64
    let t: (&mut i64, i64) = match k { 0i64 => (q, 1i64), _ => (&mut y, 2i64) }
    *q = 7i64
    return 0
}
''')
add('IR61_AG_nested', 'R17', 'reject', 'IR-61/R17: nested aggregate ((q,1),2) copies &mut q', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let q: &mut i64 = &mut z1
    let n = ((q, 1i64), 2i64)
    *q = 7i64
    return 0
}
''')
add('IR61_allow_match_literal', 'R17', 'allow', 'IR-61/R17 allow: match two &mut literals', '''fn main() i64 {
    let mut y: i64 = 4i64
    let mut z2: i64 = 5i64
    let k: i64 = 0i64
    let r: &mut i64 = match k { 0i64 => &mut y, _ => &mut z2 }
    *r = 6i64
    return 0
}
''')
# IR-62 (R18)
add('IR62_XA_replace', 'R18', 'reject', 'IR-62/R18: &mut *vec_get; sv.v=sb.v; *q=7 (dangling/UAF)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut sb = SV(vec_new())
    vec_push(sb.v, &mut z2)
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let q: &mut i64 = &mut *vec_get(sv.v, 0usize)
    sv.v = sb.v
    *q = 7i64
    return 0
}
''')
add('IR62_XB_push', 'R18', 'reject', 'IR-62/R18: &mut *vec_get; vec_push; *q=7 (realloc)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let q: &mut i64 = &mut *vec_get(sv.v, 0usize)
    vec_push(sv.v, &mut z2)
    *q = 7i64
    return 0
}
''')
add('IR62_XN_write_z1', 'R18', 'reject', 'IR-62/R18: &mut *vec_get; z1=6; *q=7', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let q: &mut i64 = &mut *vec_get(sv.v, 0usize)
    z1 = 6i64
    *q = 7i64
    return 0
}
''')
add('IR62_XL_normal_allow', 'R18', 'allow', 'IR-62/R18 allow: &mut *vec_get then normal write/read', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let q: &mut i64 = &mut *vec_get(sv.v, 0usize)
    *q = 7i64
    let t: i64 = *q
    return 0
}
''')
# R5/R6/R9 precision and boundary
add('R5_R6_S4_array_replace_allow', 'R6', 'precision', 'R5 FP -> R6 allow: array field whole replace while q on old [0]; *q=6', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut y: i64 = 5i64
    let mut w: i64 = 6i64
    let mut sa = SA([&mut z1, &mut z2])
    let q: &mut i64 = &mut *sa.a[0]
    sa.a = [&mut y, &mut w]
    *q = 6i64
    return 0
}
''')
add('R5_R6_T1_old_z_after_replace', 'R6', 'reject', 'R6: array field replace + z1=7 (old root); reject z1', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut y: i64 = 5i64
    let mut w: i64 = 6i64
    let mut sa = SA([&mut z1, &mut z2])
    let q: &mut i64 = &mut *sa.a[0]
    sa.a = [&mut y, &mut w]
    z1 = 7i64
    *q = 6i64
    return 0
}
''')
add('R5_R6_array_sibling_slot_allow', 'R6', 'allow', 'R6 allow: array sibling slot replace while q on [0]', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut y: i64 = 5i64
    let mut sa = SA([&mut z1, &mut z2])
    let q: &mut i64 = &mut *sa.a[0]
    sa.a[1] = &mut y
    *q = 6i64
    return 0
}
''')
add('R9_GE_shared_ref_copy_allow', 'R9', 'precision', 'R8 FP -> R9 allow: copy shared &i64 element sr.v[0]', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut sr = SR(vec_new())
    vec_push(sr.v, &z1)
    let r: &i64 = sr.v[0]
    let t: i64 = *r
    return 0
}
''')
add('R9_GB_write_root_after_copy_reject', 'R9', 'reject', 'R9: shared copy then z1=5 (root write) reject', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut sr = SR(vec_new())
    vec_push(sr.v, &z1)
    let r: &i64 = sr.v[0]
    z1 = 5i64
    let t: i64 = *r
    return 0
}
''')
add('R9_mut_copy_still_reject', 'R9', 'reject', 'R9: &mut element copy still rejected (R7/R8 preserved)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let r: &mut i64 = sv.v[0]
    *r = 6i64
    return 0
}
''')
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(HEAD + c['src'])
meta = [{k: v for k, v in c.items() if k != 'src'} for c in C]
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'cases to', D)
# quick run on R28 and R18 if available
for tag, exe in (('R28', r'C:\tmp\ir47-r28-target\debug\lanc.exe'), ('R18', r'C:\tmp\b7-R18-target\debug\lanc.exe')):
    if not os.path.exists(exe):
        print(tag, 'exe missing; skip'); continue
    print('---', tag, '---')
    for c in C:
        p = subprocess.run([exe, '--check', os.path.join(D, c['name'] + '.man')], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=60)
        err = (p.stderr or '').strip().splitlines()
        first = next((x for x in err if x.startswith('error[')), '')
        print(f"{c['name']:36s} {c['round']:3s} {c['kind']:9s} rc={p.returncode} {first[:70]}")
