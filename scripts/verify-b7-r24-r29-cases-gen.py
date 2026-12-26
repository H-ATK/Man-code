import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b7-r24-r29-cases'); os.makedirs(D, exist_ok=True)
HEAD = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct WR { r: &mut i64 }
struct WRV { v: Vec<&mut i64> }
struct O { w: WR }
struct O2 { w: WRV }
enum EW { A(WR), B(WR) }
enum EW3 { A(WRV), B(WRV) }
enum EO { A(O2), B(O2) }
fn two(a: &mut i64, b: &mut i64) i64 {
    *a = 1i64
    *b = 2i64
    return 0
}
fn take(a: &mut i64, b: i64) i64 {
    *a = 1i64
    return b
}
fn field(a: &mut WR, b: &mut WR) i64 {
    *a.r = 1i64
    *b.r = 2i64
    return 0
}
fn sh(a: &i64, b: &i64) i64 {
    return *a + *b
}
fn read2(a: &i64, b: i64, c: &i64) i64 {
    return *a + b + *c
}
fn fsh(a: &i64, b: i64) i64 {
    return *a + b
}
fn tm(a: &mut i64, b: &mut i64) i64 {
    *a = 1i64
    *b = 2i64
    return 0
}
fn fshm(a: &mut i64, b: i64) i64 {
    *a = 1i64
    return b
}
fn three(a: &mut i64, b: &mut i64, c: &mut i64) i64 {
    *a = 1i64
    *b = 2i64
    *c = 3i64
    return 0
}
'''
C = {}
def add(name, rnd, kind, role, src):
    C[name] = {'round': rnd, 'kind': kind, 'role': role, 'src': src}
# ===== IR-68 / R24 =====
add('IR68_S6_O_w_write_z1', 'R24', 'reject_fix', 'S6: O(w) aggregate move; z1=5 while o live', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let e: EW = EW::A(WR(&mut z1))
    let w = match e { EW::A(w) => w, EW::B(w) => w }
    let o = O(w)
    z1 = 5i64
    *o.w.r = 7i64
    return 0
}
''')
add('IR68_S6c_O_w_q_write_z1', 'R24', 'reject_fix', 'S6c: O(w); q=&mut *o.w.r; z1=5; *q=7', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let e: EW = EW::A(WR(&mut z1))
    let w = match e { EW::A(w) => w, EW::B(w) => w }
    let o = O(w)
    let q: &mut i64 = &mut *o.w.r
    z1 = 5i64
    *q = 7i64
    return 0
}
''')
add('IR68_S6d_tuple_write_z1', 'R24', 'reject_fix', 'S6d: let t=(w,1); z1=5; *t.0.r=7', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let e: EW = EW::A(WR(&mut z1))
    let w = match e { EW::A(w) => w, EW::B(w) => w }
    let t = (w, 1i64)
    z1 = 5i64
    *t.0.r = 7i64
    return 0
}
''')
add('IR68_S3b_WRV_push_while_q', 'R24', 'reject_fix', 'S3b: EW3::A(WRV(v)) -> w; q=vec_get(w.v,0); vec_push(w.v,..) while q', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    vec_push(v, &mut z2)
    let e: EW3 = EW3::A(WRV(v))
    let mut w = match e { EW3::A(w) => w, EW3::B(w) => w }
    let q: &mut i64 = &mut *vec_get(w.v, 0usize)
    let mut y: i64 = 5i64
    vec_push(w.v, &mut y)
    *q = 7i64
    return 0
}
''')
add('IR68_S2b_residual_vecget_write', 'R24', 'residual_fix', 'S2b: WRV w; q=vec_get(w.v,1); z1=5; *q=7 (R24 residual allow; R25 reject)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    vec_push(v, &mut z2)
    let e: EW3 = EW3::A(WRV(v))
    let w = match e { EW3::A(w) => w, EW3::B(w) => w }
    let q: &mut i64 = &mut *vec_get(w.v, 1usize)
    z1 = 5i64
    *q = 7i64
    return 0
}
''')
add('IR68_S6f_direct_O_kept_reject', 'R24', 'reject_kept', 'S6f kept: direct O(WR(&mut z1)); z1=5; *o.w.r=7 reject', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let o = O(WR(&mut z1))
    z1 = 5i64
    *o.w.r = 7i64
    return 0
}
''')
add('IR68_S2c_direct_subscript_kept_reject', 'R24', 'reject_kept', 'S2c kept: WRV w; q=&mut *w.v[1]; z1=5; *q=7 reject', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    vec_push(v, &mut z2)
    let e: EW3 = EW3::A(WRV(v))
    let w = match e { EW3::A(w) => w, EW3::B(w) => w }
    let q: &mut i64 = &mut *w.v[1]
    z1 = 5i64
    *q = 7i64
    return 0
}
''')
add('IR68_S6b_O_unused_allow', 'R24', 'allow', 'S6b allow: O(w); z1=5 (o unused)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let e: EW = EW::A(WR(&mut z1))
    let w = match e { EW::A(w) => w, EW::B(w) => w }
    let o = O(w)
    z1 = 5i64
    return 0
}
''')
add('IR68_S6g_write_then_root_allow', 'R24', 'allow', 'S6g allow: O(w); *o.w.r=7; z1=5', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let e: EW = EW::A(WR(&mut z1))
    let w = match e { EW::A(w) => w, EW::B(w) => w }
    let o = O(w)
    *o.w.r = 7i64
    z1 = 5i64
    return 0
}
''')
add('IR68_S4_WRV_unused_allow', 'R24', 'allow', 'S4 allow: EW3::A(WRV(v)); w unused; z1=5', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    let e: EW3 = EW3::A(WRV(v))
    let w = match e { EW3::A(w) => w, EW3::B(w) => w }
    z1 = 5i64
    return 0
}
''')
# ===== IR-69 / R25 =====
for nm, qidx, widx, role in [('IR69_Q1_vecget_write_z1','1usize','Q1','Q1: q=vec_get(w.v,1); z1=5; *q=7'), ('IR69_Q2_vecget_same_write_z1','0usize','Q2','Q2: q=vec_get(w.v,0); z1=5; *q=7'), ('IR69_Q7_vecget_write_z2','1usize','Q7','Q7: q=vec_get(w.v,1); z2=5; *q=7')]:
    add(nm, 'R25', 'reject_fix', role, f'''fn main() i64 {{
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    vec_push(v, &mut z2)
    let e: EW3 = EW3::A(WRV(v))
    let w = match e {{ EW3::A(w) => w, EW3::B(w) => w }}
    let q: &mut i64 = &mut *vec_get(w.v, {qidx})
    z1 = 5i64
    *q = 7i64
    return 0
}}
''')
add('IR69_Q11_push_while_q_kept', 'R25', 'reject_kept', 'Q11 kept: q=vec_get(w.v,0); vec_push(w.v,&mut y) reject', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    vec_push(v, &mut z2)
    let e: EW3 = EW3::A(WRV(v))
    let mut w = match e { EW3::A(w) => w, EW3::B(w) => w }
    let q: &mut i64 = &mut *vec_get(w.v, 0usize)
    let mut y: i64 = 5i64
    vec_push(w.v, &mut y)
    *q = 7i64
    return 0
}
''')
add('IR69_Q6_q_then_z1_allow', 'R25', 'allow', 'Q6 allow: q=vec_get(w.v,1); *q=7; z1=5', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    vec_push(v, &mut z2)
    let e: EW3 = EW3::A(WRV(v))
    let w = match e { EW3::A(w) => w, EW3::B(w) => w }
    let q: &mut i64 = &mut *vec_get(w.v, 1usize)
    *q = 7i64
    z1 = 5i64
    return 0
}
''')
add('IR69_Q9_only_q_allow', 'R25', 'allow', 'Q9 allow: q=vec_get(w.v,1); *q=7', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    vec_push(v, &mut z2)
    let e: EW3 = EW3::A(WRV(v))
    let w = match e { EW3::A(w) => w, EW3::B(w) => w }
    let q: &mut i64 = &mut *vec_get(w.v, 1usize)
    *q = 7i64
    return 0
}
''')
add('IR69_Q13_q_then_z2_allow', 'R25', 'allow', 'Q13 allow: q=vec_get(w.v,0); *q=7; z2=5', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    vec_push(v, &mut z2)
    let e: EW3 = EW3::A(WRV(v))
    let w = match e { EW3::A(w) => w, EW3::B(w) => w }
    let q: &mut i64 = &mut *vec_get(w.v, 0usize)
    *q = 7i64
    z2 = 5i64
    return 0
}
''')
# ===== IR-70 / R26 =====
add('IR70_C1_vec_of_vec_push_write', 'R26', 'reject_fix', 'C1: Vec<Vec<&mut>> push; z1=5; p still used', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    let mut p: Vec<Vec<&mut i64>> = vec_new()
    vec_push(p, v)
    z1 = 5i64
    let mut v2: Vec<&mut i64> = vec_new()
    vec_push(p, v2)
    return 0
}
''')
add('IR70_C3_vec_of_wrv_push_write', 'R26', 'reject_fix', 'C3: Vec<WRV> push WRV(v); z1=5; p still used', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    let mut p: Vec<WRV> = vec_new()
    vec_push(p, WRV(v))
    z1 = 5i64
    let mut v2: Vec<&mut i64> = vec_new()
    vec_push(p, WRV(v2))
    return 0
}
''')
add('IR70_C4_vec_wr_push_kept', 'R26', 'reject_kept', 'C4 kept: Vec<WR> push; z1=5 while p still used after', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let mut p: Vec<WR> = vec_new()
    vec_push(p, WR(&mut z1))
    z1 = 5i64
    vec_push(p, WR(&mut z2))
    return 0
}
''')
add('IR70_B3_O2_WRV_vecget_kept', 'R26', 'reject_kept', 'B3 kept: O2(WRV(v)); q=vec_get(o.w.v,0); z1=5', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    let o = O2(WRV(v))
    let q: &mut i64 = &mut *vec_get(o.w.v, 0usize)
    z1 = 5i64
    *q = 7i64
    return 0
}
''')
add('IR70_A2_vec_of_vec_unused_allow', 'R26', 'allow', 'A2 allow: Vec<Vec<&mut>> push; p unused; z1=5', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    let mut p: Vec<Vec<&mut i64>> = vec_new()
    vec_push(p, v)
    z1 = 5i64
    return 0
}
''')
add('IR70_C7_vec_wr_unused_allow', 'R26', 'allow', 'C7 allow: Vec<WR> push; p unused; z1=5', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut p: Vec<WR> = vec_new()
    vec_push(p, WR(&mut z1))
    z1 = 5i64
    return 0
}
''')
add('IR70_D1_p_dead_before_write_allow', 'R26', 'allow', 'D1 allow: p dead before z1=5', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    let mut p: Vec<Vec<&mut i64>> = vec_new()
    vec_push(p, v)
    let mut v2: Vec<&mut i64> = vec_new()
    vec_push(p, v2)
    z1 = 5i64
    return 0
}
''')
add('IR70_D2_vec_wrv_unused_allow', 'R26', 'allow', 'D2 allow: Vec<WRV> push; p unused; z1=5', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    let mut p: Vec<WRV> = vec_new()
    vec_push(p, WRV(v))
    z1 = 5i64
    return 0
}
''')
# ===== IR-71 / R27 =====
add('IR71_G1_two_mut_same_root', 'R27', 'reject_fix', 'G1: two(&mut z1,&mut z1)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let v: i64 = two(&mut z1, &mut z1)
    return v
}
''')
add('IR71_G3_two_reborrow_same_root', 'R27', 'reject_fix', 'G3: two(&mut *r,&mut *r)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let r: &mut i64 = &mut z1
    let v: i64 = two(&mut *r, &mut *r)
    return v
}
''')
add('IR71_G5_mut_and_read_same_root', 'R27', 'reject_fix', 'G5: take(&mut z1, z1)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let v: i64 = take(&mut z1, z1)
    return v
}
''')
add('IR71_G7_field_mut_same_root', 'R27', 'reject_fix', 'G7: field(&mut w,&mut w)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut w = WR(&mut z1)
    let v: i64 = field(&mut w, &mut w)
    return v
}
''')
add('IR71_G8_reborrow_and_direct', 'R27', 'reject_fix', 'G8: two(&mut *r, &mut z1)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let r: &mut i64 = &mut z1
    let v: i64 = two(&mut *r, &mut z1)
    return v
}
''')
add('IR71_G6_three_same_root', 'R27', 'reject_fix', 'G6: three(&mut z1,&mut z1,&mut z1)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let v: i64 = three(&mut z1, &mut z1, &mut z1)
    return v
}
''')
add('IR71_G2_mut_and_ref_kept', 'R27', 'reject_kept', 'G2 kept: two(&mut z1, r) with r:&mut z1', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let r: &mut i64 = &mut z1
    let v: i64 = two(&mut z1, r)
    return v
}
''')
add('IR71_G4_two_distinct_allow', 'R27', 'allow', 'G4 allow: two(&mut z1,&mut z2)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let v: i64 = two(&mut z1, &mut z2)
    return v
}
''')
add('IR71_shared_twice_allow', 'R27', 'allow', 'allow: sh(&z1,&z1)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let v: i64 = sh(&z1, &z1)
    return v
}
''')
add('IR71_read2_mut_as_shared_allow', 'R27', 'allow', 'allow: read2(r,1,r) (&mut actual to & formal)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let r: &mut i64 = &mut z1
    let v: i64 = read2(r, 1i64, r)
    return v
}
''')
add('IR71_H6_array_elems_kept', 'R27', 'reject_kept', 'H6 kept conservative: two(&mut a[0],&mut a[1]) reject', '''fn main() i64 {
    let mut a: [i64; 2] = [1i64, 2i64]
    let v: i64 = two(&mut a[0], &mut a[1])
    return v
}
''')
add('IR71_H9_array_elem_read_allow', 'R27', 'allow', 'H9 allow precision boundary: take(&mut a[0], a[0])', '''fn main() i64 {
    let mut a: [i64; 2] = [1i64, 2i64]
    let v: i64 = take(&mut a[0], a[0])
    return v
}
''')
# ===== IR-72 / R28 =====
add('IR72_N1_closure_capture_write_before_call', 'R28', 'reject_fix', 'N1: r=&mut z1; c=||*r=7; z1=5; c(0)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let r: &mut i64 = &mut z1
    let c = |d: i64| -> i64 {
        *r = 7i64
        return d
    }
    z1 = 5i64
    let a: i64 = c(0i64)
    return a
}
''')
add('IR72_N2_env_two_mut_same_root', 'R28', 'reject_fix', 'N2: closure env captures z1 and r (same root)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let r: &mut i64 = &mut z1
    let c = |d: i64| -> i64 {
        z1 = 5i64
        *r = 7i64
        return d
    }
    let a: i64 = c(0i64)
    return a
}
''')
add('IR72_N14_write_after_def_before_capture', 'R28', 'reject_fix', 'N14: r=&mut z1; z1=5; c=||*r=7; c(0)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let r: &mut i64 = &mut z1
    z1 = 5i64
    let c = |d: i64| -> i64 {
        *r = 7i64
        return d
    }
    let a: i64 = c(0i64)
    return a
}
''')
add('IR72_N17_two_level_ref_capture', 'R28', 'reject_fix', 'N17: r2=&mut *r; closure captures r2; z1=5', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let r: &mut i64 = &mut z1
    let r2: &mut i64 = &mut *r
    let c = |d: i64| -> i64 {
        *r2 = 7i64
        return d
    }
    z1 = 5i64
    let a: i64 = c(0i64)
    return a
}
''')
add('IR72_N18_loop_write_before_call', 'R28', 'reject_fix', 'N18: loop z1=5; c(0)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let r: &mut i64 = &mut z1
    let c = |d: i64| -> i64 {
        *r = 7i64
        return d
    }
    let mut i: i64 = 0i64
    while i < 1i64 {
        z1 = 5i64
        let a: i64 = c(0i64)
        i = i + 1i64
    }
    return 0
}
''')
add('IR72_N5_closure_unused_allow', 'R28', 'allow', 'N5 allow: closure unused; z1=5', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let r: &mut i64 = &mut z1
    let c = |d: i64| -> i64 {
        *r = 7i64
        return d
    }
    z1 = 5i64
    return 0
}
''')
add('IR72_N9_call_then_write_allow', 'R28', 'allow', 'N9 allow: c(0) then z1=5', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let r: &mut i64 = &mut z1
    let c = |d: i64| -> i64 {
        *r = 7i64
        return d
    }
    let a: i64 = c(0i64)
    z1 = 5i64
    return a
}
''')
add('IR72_N8_direct_capture_call_then_write_allow', 'R28', 'allow', 'N8 allow: closure directly captures z1; call then write root', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let c = |d: i64| -> i64 {
        z1 = 5i64
        return d
    }
    let a: i64 = c(0i64)
    z1 = 7i64
    return a
}
''')
add('IR72_N12_shared_capture_call_then_write_allow', 'R28', 'allow', 'N12 allow: shared capture; call then write root', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let rs: &i64 = &z1
    let c = |d: i64| -> i64 {
        return *rs + d
    }
    let a: i64 = c(0i64)
    z1 = 5i64
    return a
}
''')
add('IR72_N6_shared_capture_write_kept', 'R28', 'reject_kept', 'N6 kept: shared r + closure writes z1', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let rs: &i64 = &z1
    let c = |d: i64| -> i64 {
        z1 = 5i64
        return d
    }
    let a: i64 = c(0i64)
    return a
}
''')
add('IR72_N7_direct_capture_write_kept', 'R28', 'reject_kept', 'N7 kept: closure directly captures z1 writes root', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let c = |d: i64| -> i64 {
        z1 = 5i64
        return d
    }
    let a: i64 = c(0i64)
    return a
}
''')
add('IR72_N13_two_closures_same_mut_kept', 'R28', 'reject_kept', 'N13 kept: two closures capture same &mut', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let r: &mut i64 = &mut z1
    let c1 = |d: i64| -> i64 {
        *r = 7i64
        return d
    }
    let c2 = |d: i64| -> i64 {
        *r = 8i64
        return d
    }
    let a: i64 = c1(0i64)
    let b: i64 = c2(0i64)
    return a + b
}
''')
# ===== R29 FP fix =====
add('R29_P1_fnptr_shared_reborrow_twice', 'R29', 'allow_fix', 'P1: f(r,r) fn(&i64,&i64); r:&mut; R28 FP reject -> R29 allow', '''fn main() i64 {
    let f: fn(&i64, &i64) -> i64 = sh
    let mut z1: i64 = 3i64
    let r: &mut i64 = &mut z1
    let v: i64 = f(r, r)
    return v
}
''')
add('R29_P3_closure_shared_reborrow_twice', 'R29', 'allow_fix', 'P3: g(r,r) closure |&Pair,&Pair|; R28 FP reject -> R29 allow', '''fn main() i64 {
    let g = |a: &i64, b: &i64| -> i64 {
        return *a + *b
    }
    let mut z1: i64 = 3i64
    let r: &mut i64 = &mut z1
    let v: i64 = g(r, r)
    return v
}
''')
add('R29_P9_fnptr_mut_shared_plus_read', 'R29', 'allow_fix', 'P9: f(r,z1) fn(&i64,i64); R28 FP reject -> R29 allow', '''fn main() i64 {
    let f: fn(&i64, i64) -> i64 = fsh
    let mut z1: i64 = 3i64
    let r: &mut i64 = &mut z1
    let v: i64 = f(r, z1)
    return v
}
''')
add('R29_P13_closure_mut_shared_plus_read', 'R29', 'allow_fix', 'P13: g(r,z1) closure |&i64,i64|; R28 FP reject -> R29 allow', '''fn main() i64 {
    let g = |a: &i64, b: i64| -> i64 {
        return *a + b
    }
    let mut z1: i64 = 3i64
    let r: &mut i64 = &mut z1
    let v: i64 = g(r, z1)
    return v
}
''')
add('R29_P15_apply_sh_fnptr_param', 'R29', 'allow_fix', 'P15: apply_sh(f,r) f(r,r) fn ptr; R28 FP reject -> R29 allow', '''fn apply_sh(f: fn(&i64, &i64) -> i64, r: &mut i64) i64 {
    let v: i64 = f(r, r)
    return v
}
fn main() i64 {
    let mut z1: i64 = 3i64
    let v: i64 = apply_sh(sh, &mut z1)
    return v
}
''')
add('R29_P2_fnptr_mut_same_root_kept', 'R29', 'reject_kept', 'P2 kept: fn ptr &mut same root f(&mut z1,&mut z1)', '''fn main() i64 {
    let f: fn(&mut i64, &mut i64) -> i64 = tm
    let mut z1: i64 = 3i64
    let v: i64 = f(&mut z1, &mut z1)
    return v
}
''')
add('R29_P4_closure_mut_same_root_kept', 'R29', 'reject_kept', 'P4 kept: closure &mut same root', '''fn main() i64 {
    let g = |a: &mut i64, b: &mut i64| -> i64 {
        *a = 1i64
        *b = 2i64
        return 0
    }
    let mut z1: i64 = 3i64
    let v: i64 = g(&mut z1, &mut z1)
    return v
}
''')
add('R29_P5_fnptr_mut_and_read_kept', 'R29', 'reject_kept', 'P5 kept: fn ptr &mut + read same root f(&mut z1,z1)', '''fn main() i64 {
    let f: fn(&mut i64, i64) -> i64 = fshm
    let mut z1: i64 = 3i64
    let v: i64 = f(&mut z1, z1)
    return v
}
''')
add('R29_P11_fnptr_mut_formal_r_r_kept', 'R29', 'reject_kept', 'P11 kept: f(r,r) fn(&mut,&mut); r:&mut', '''fn main() i64 {
    let f: fn(&mut i64, &mut i64) -> i64 = tm
    let mut z1: i64 = 3i64
    let r: &mut i64 = &mut z1
    let v: i64 = f(r, r)
    return v
}
''')
add('R29_P14_closure_mut_and_read_kept', 'R29', 'reject_kept', 'P14 kept: closure &mut + read same root', '''fn main() i64 {
    let g = |a: &mut i64, b: i64| -> i64 {
        *a = 1i64
        return b
    }
    let mut z1: i64 = 3i64
    let v: i64 = g(&mut z1, z1)
    return v
}
''')
add('R29_P12_shared_closure_twice_allow', 'R29', 'allow', 'P12 allow: shared closure g(rs,rs) with rs:&i64', '''fn main() i64 {
    let g = |a: &i64, b: &i64| -> i64 {
        return *a + *b
    }
    let mut z1: i64 = 3i64
    let rs: &i64 = &z1
    let v: i64 = g(rs, rs)
    return v
}
''')
add('R29_R1_residual_ref_param_alias', 'R29', 'residual_known', 'R1 residual FN at R29: two(a,a) with a:&mut param (R27/R28 reject; R29 allow; B8-R1 fixed)', '''fn g_two(a: &mut i64) i64 {
    let v: i64 = two(a, a)
    return v
}
fn main() i64 {
    let mut z1: i64 = 3i64
    let v: i64 = g_two(&mut z1)
    return v
}
''')
add('R29_P16_residual_apply_mut', 'R29', 'residual_known', 'P16 residual FN at R29: apply_mut(f,a) f(a,a) (R27/R28 reject; R29 allow; B8-R1 fixed)', '''fn apply_mut(f: fn(&mut i64, &mut i64) -> i64, a: &mut i64) i64 {
    let v: i64 = f(a, a)
    return v
}
fn main() i64 {
    let mut z1: i64 = 3i64
    let v: i64 = apply_mut(tm, &mut z1)
    return v
}
''')
meta = []
for n, c in C.items():
    open(os.path.join(D, n + '.man'), 'w', encoding='utf-8', newline='\n').write(HEAD + c['src'])
    meta.append({'name': n, 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'R24-R29 cases')
