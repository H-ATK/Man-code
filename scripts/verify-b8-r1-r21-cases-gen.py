import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b8-r1-r21-cases'); os.makedirs(D, exist_ok=True)
BASE = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct WR { r: &mut i64 }
struct WR2 { r: &mut i64, s: &mut i64 }
struct O { w: WR }
struct Pair { a: i64, b: i64 }
struct S { a: i64, b: i64 }
fn two(a: &mut i64, b: &mut i64) i64 {
    *a = 1i64
    *b = 2i64
    return 0
}
fn take(a: &mut i64, b: i64) i64 {
    *a = 1i64
    return b
}
fn sh(a: &i64, b: &i64) i64 {
    return *a + *b
}
fn sh2(a: &i64, b: i64) i64 {
    return *a + b
}
fn tm(a: &mut i64, b: &mut i64) i64 {
    *a = 1i64
    *b = 2i64
    return 0
}
fn add2(a: i64, b: i64) i64 {
    return a + b
}
fn add3(a: i64, b: i64, c: i64) i64 {
    return a + b + c
}
fn take2(a: &mut i64, b: i64) i64 {
    *a = 1i64
    return b
}
fn take3(a: i64, b: &mut i64) i64 {
    *b = 1i64
    return a
}
fn f2(a: i64, b: &mut i64) i64 {
    *b = a
    return a
}
fn f3(a: &mut i64, b: i64) i64 {
    *a = b
    return b
}
'''
C = []
def add(name, rnd, kind, role, main, hdr=''):
    C.append({'name': name, 'round': rnd, 'kind': kind, 'role': role, 'hdr': hdr, 'src': main})
# ============ IR-73 / R1 ============
add('IR73_R1_two_param_alias', 'R1', 'reject_fix', 'R1: fn g(a:&mut i64){ two(a,a) } baseline allow -> R1 reject',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let v: i64 = g(&mut z1)\n    return v\n}\n',
    'fn g(a: &mut i64) i64 {\n    let v: i64 = two(a, a)\n    return v\n}\n')
add('IR73_P16_apply_mut_alias', 'R1', 'reject_fix', 'P16: apply_mut fn ptr f(a,a) baseline allow -> R1 reject',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let v: i64 = apply_mut(tm, &mut z1)\n    return v\n}\n',
    'fn apply_mut(f: fn(&mut i64, &mut i64) -> i64, a: &mut i64) i64 {\n    let v: i64 = f(a, a)\n    return v\n}\n')
add('IR73_T2_mut_and_reborrow', 'R1', 'reject_fix', 'T2: two(a,&mut *a) reject R1+',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let v: i64 = g(&mut z1)\n    return v\n}\n',
    'fn g(a: &mut i64) i64 {\n    let v: i64 = two(a, &mut *a)\n    return v\n}\n')
add('IR73_T3_local_reborrow', 'R1', 'reject_fix', 'T3: let r=&mut *a; two(a,r) reject R1+',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let v: i64 = g(&mut z1)\n    return v\n}\n',
    'fn g(a: &mut i64) i64 {\n    let r: &mut i64 = &mut *a\n    let v: i64 = two(a, r)\n    return v\n}\n')
add('IR73_T4_local_reborrow_read', 'R1', 'reject_fix', 'T4: let r=&mut *a; take(r,*a) reject R1+',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let v: i64 = g(&mut z1)\n    return v\n}\n',
    'fn g(a: &mut i64) i64 {\n    let r: &mut i64 = &mut *a\n    let v: i64 = take(r, *a)\n    return v\n}\n')
add('IR73_R3_take_a_read_a_allow', 'R1', 'allow', 'R3 allow: take(a,*a)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let v: i64 = g(&mut z1)\n    return v\n}\n',
    'fn g(a: &mut i64) i64 {\n    return take(a, *a)\n}\n')
add('IR73_T1_sh2_allow', 'R1', 'allow', 'T1 allow: sh2(a,*a)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let v: i64 = g(&mut z1)\n    return v\n}\n',
    'fn g(a: &mut i64) i64 {\n    return sh2(a, *a)\n}\n')
add('IR73_R4_sh_a_a_allow', 'R1', 'allow', 'R4 allow: sh(a,a) shared reborrow twice',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let v: i64 = g(&mut z1)\n    return v\n}\n',
    'fn g(a: &mut i64) i64 {\n    return sh(a, a)\n}\n')
add('IR73_R10_two_distinct_allow', 'R1', 'allow', 'R10 allow: two(a,b) distinct params',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let v: i64 = g(&mut z1, &mut z2)\n    return v\n}\n',
    'fn g(a: &mut i64, b: &mut i64) i64 {\n    return two(a, b)\n}\n')
add('IR73_P15_apply_sh_allow', 'R1', 'allow', 'P15 allow: apply_sh(sh,&mut z1)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let v: i64 = apply_sh(sh, &mut z1)\n    return v\n}\n',
    'fn apply_sh(f: fn(&i64, &i64) -> i64, r: &mut i64) i64 {\n    let v: i64 = f(r, r)\n    return v\n}\n')
# ============ IR-74 / R2 ============
add('IR74_C1_closure_agg_write', 'R2', 'reject_fix', 'C1: w=WR; c=||*w.r=7; z1=5; c(0)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut w: WR = WR(&mut z1)\n    let c = |d: i64| -> i64 {\n        *w.r = 7i64\n        return d\n    }\n    z1 = 5i64\n    let a: i64 = c(0i64)\n    return a\n}\n')
add('IR74_C2_closure_agg_read', 'R2', 'reject_fix', 'C2: closure reads *w.r; z1=5; c(0)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut w: WR = WR(&mut z1)\n    let c = |d: i64| -> i64 {\n        let x: i64 = *w.r\n        return x + d\n    }\n    z1 = 5i64\n    let a: i64 = c(0i64)\n    return a\n}\n')
add('IR74_C4_nested_closure_write', 'R2', 'reject_fix', 'C4: o=O(WR); c=||*o.w.r=7; z1=5; c(0)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut o: O = O(WR(&mut z1))\n    let c = |d: i64| -> i64 {\n        *o.w.r = 7i64\n        return d\n    }\n    z1 = 5i64\n    let a: i64 = c(0i64)\n    return a\n}\n')
add('IR74_C7_write_before_capture', 'R2', 'reject_fix', 'C7: w; z1=5; c=||*w.r=7; c(0)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut w: WR = WR(&mut z1)\n    z1 = 5i64\n    let c = |d: i64| -> i64 {\n        *w.r = 7i64\n        return d\n    }\n    let a: i64 = c(0i64)\n    return a\n}\n')
add('IR74_C12_env_same_root', 'R2', 'reject_fix', 'C12: env z1 + w same root',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut w: WR = WR(&mut z1)\n    let c = |d: i64| -> i64 {\n        z1 = 5i64\n        *w.r = 7i64\n        return d\n    }\n    let a: i64 = c(0i64)\n    return a\n}\n')
add('IR74_WR2_multi_root', 'R2', 'reject_fix', 'WR2 multi-root: z2=5 while closure holds w.r=z1',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut w: WR2 = WR2(&mut z1, &mut z2)\n    let c = |d: i64| -> i64 {\n        *w.r = 7i64\n        return d\n    }\n    z2 = 5i64\n    let a: i64 = c(0i64)\n    return a\n}\n')
add('IR74_C3_call_then_write_allow', 'R2', 'allow', 'C3 allow: c(0); z1=5',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut w: WR = WR(&mut z1)\n    let c = |d: i64| -> i64 {\n        *w.r = 7i64\n        return d\n    }\n    let a: i64 = c(0i64)\n    z1 = 5i64\n    return a\n}\n')
add('IR74_A2_write_before_agg_allow', 'R2', 'allow', 'A2 allow: z1=5 before w defined',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    z1 = 5i64\n    let mut w: WR = WR(&mut z1)\n    let c = |d: i64| -> i64 {\n        *w.r = 7i64\n        return d\n    }\n    let a: i64 = c(0i64)\n    return a\n}\n')
add('IR74_A3_w_not_captured_allow', 'R2', 'allow', 'A3 allow: w not captured; z1=5',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut w: WR = WR(&mut z1)\n    let c = |d: i64| -> i64 {\n        return d + 1i64\n    }\n    z1 = 5i64\n    let a: i64 = c(0i64)\n    return a\n}\n')
# ============ IR-75 / R3 ============
add('IR75_F1_field_reassign_write_old', 'R3', 'reject_fix', 'F1: w.r=&mut z2; z1=5; *w.r=7',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut w: WR = WR(&mut z1)\n    w.r = &mut z2\n    z1 = 5i64\n    *w.r = 7i64\n    return 0\n}\n')
add('IR75_J1_field_reassign_read_old', 'R3', 'reject_fix', 'J1: w.r=&mut z2; z1=5; read *w.r',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut w: WR = WR(&mut z1)\n    w.r = &mut z2\n    z1 = 5i64\n    let x: i64 = *w.r\n    return x\n}\n')
add('IR75_J2_field_reassign_q_old', 'R3', 'reject_fix', 'J2: w.r=&mut z2; z1=5; q=&mut *w.r; *q=7',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut w: WR = WR(&mut z1)\n    w.r = &mut z2\n    z1 = 5i64\n    let y: &mut i64 = &mut *w.r\n    *y = 7i64\n    return 0\n}\n')
add('IR75_J4_nested_reassign_old', 'R3', 'reject_fix', 'J4: o=O(WR(&mut z1)); o.w.r=&mut z2; z1=5; *o.w.r=7',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut o: O = O(WR(&mut z1))\n    o.w.r = &mut z2\n    z1 = 5i64\n    *o.w.r = 7i64\n    return 0\n}\n')
add('IR75_J7_write_old_before_last_use', 'R3', 'reject_fix', 'J7: w.r=&mut z2; *w.r=7; z1=5; *w.r=8',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut w: WR = WR(&mut z1)\n    w.r = &mut z2\n    *w.r = 7i64\n    z1 = 5i64\n    *w.r = 8i64\n    return 0\n}\n')
add('IR75_J8_second_reassign_old', 'R3', 'reject_fix', 'J8: w.r=&mut z2; w.r=&mut z3; z2=6; *w.r=7',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut z3: i64 = 5i64\n    let mut w: WR = WR(&mut z1)\n    w.r = &mut z2\n    w.r = &mut z3\n    z2 = 6i64\n    *w.r = 7i64\n    return 0\n}\n')
add('IR75_H1_w_unused_allow', 'R3', 'allow', 'H1 allow: w.r=&mut z2; z1=5; w unused',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut w: WR = WR(&mut z1)\n    w.r = &mut z2\n    z1 = 5i64\n    return 0\n}\n')
add('IR75_H2_write_new_then_old_allow', 'R3', 'allow', 'H2 allow: w.r=&mut z2; *w.r=7; z1=5',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut w: WR = WR(&mut z1)\n    w.r = &mut z2\n    *w.r = 7i64\n    z1 = 5i64\n    return 0\n}\n')
add('IR75_H3_write_new_root_allow', 'R3', 'allow', 'H3 allow: w.r=&mut z2; z2=5; z1=5',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut w: WR = WR(&mut z1)\n    w.r = &mut z2\n    z2 = 5i64\n    z1 = 5i64\n    return 0\n}\n')
add('IR75_H5_q_old_then_reassign_allow', 'R3', 'allow', 'H5 allow: q=&mut *w.r; w.r=&mut z2; *q=7',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut w: WR = WR(&mut z1)\n    let q: &mut i64 = &mut *w.r\n    w.r = &mut z2\n    *q = 7i64\n    return 0\n}\n')
# ============ IR-76 / R4 ============
add('IR76_L1_vec_pop_write_root', 'R4', 'reject_fix', 'L1: q=vec_pop(v); z1=5; *q=7',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let q: &mut i64 = vec_pop(v)\n    z1 = 5i64\n    *q = 7i64\n    return 0\n}\n')
add('IR76_L5_two_pops', 'R4', 'reject_fix', 'L5: q=pop(z2); r=pop(z1); z1=5; *r=7',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    vec_push(v, &mut z2)\n    let q: &mut i64 = vec_pop(v)\n    let r: &mut i64 = vec_pop(v)\n    z1 = 5i64\n    *r = 7i64\n    return 0\n}\n')
add('IR76_L7_pop_push_write_root', 'R4', 'reject_fix', 'L7: q=pop(z1); push z2; z1=5; *q=7',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let q: &mut i64 = vec_pop(v)\n    vec_push(v, &mut z2)\n    z1 = 5i64\n    *q = 7i64\n    return 0\n}\n')
add('IR76_L9_vec_remove_write_root', 'R4', 'reject_fix', 'L9: q=vec_remove(v,0); z1=5; *q=7',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    vec_push(v, &mut z2)\n    let q: &mut i64 = vec_remove(v, 0usize)\n    z1 = 5i64\n    *q = 7i64\n    return 0\n}\n')
add('IR76_M1_remove_write_z1', 'R4', 'reject_fix', 'M1: vec_remove(v,0) (z1); z1=5',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    vec_push(v, &mut z2)\n    let q: &mut i64 = vec_remove(v, 0usize)\n    z1 = 5i64\n    return 0\n}\n')
add('IR76_M3_remove_write_z2', 'R4', 'reject_fix', 'M3: vec_remove(v,1) (z2); z2=5',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    vec_push(v, &mut z2)\n    let q: &mut i64 = vec_remove(v, 1usize)\n    z2 = 5i64\n    return 0\n}\n')
add('IR76_M5_swap_remove_write_z1', 'R4', 'reject_fix', 'M5: vec_swap_remove(v,0) (z1); z1=5',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    vec_push(v, &mut z2)\n    let q: &mut i64 = vec_swap_remove(v, 0usize)\n    z1 = 5i64\n    return 0\n}\n')
add('IR76_L2_use_then_write_allow', 'R4', 'allow', 'L2 allow: q=pop; *q=7; z1=5',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let q: &mut i64 = vec_pop(v)\n    *q = 7i64\n    z1 = 5i64\n    return 0\n}\n')
add('IR76_L3_pop_unused_allow', 'R4', 'allow', 'L3 allow: q=pop; z1=5 (q unused)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let q: &mut i64 = vec_pop(v)\n    z1 = 5i64\n    return 0\n}\n')
add('IR76_L4_pop_push_allow', 'R4', 'allow', 'L4 allow: q=pop(z1); push z2; *q=7',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let q: &mut i64 = vec_pop(v)\n    vec_push(v, &mut z2)\n    *q = 7i64\n    return 0\n}\n')
add('IR76_M4_remove_use_then_write_allow', 'R4', 'allow', 'M4 allow: q=remove(0); *q=7; z1=5',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    vec_push(v, &mut z2)\n    let q: &mut i64 = vec_remove(v, 0usize)\n    *q = 7i64\n    z1 = 5i64\n    return 0\n}\n')
add('IR76_M2_remove_boundary_allow', 'R4', 'allow', 'M2 boundary allow: v.remove(0); z2=5 (Man allow; Rust E0506)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    vec_push(v, &mut z2)\n    let q: &mut i64 = vec_remove(v, 0usize)\n    z2 = 5i64\n    return 0\n}\n')
# ============ IR-77 / R5 ============
add('IR77_P1_vec_wr_pop_write', 'R5', 'reject_fix', 'P1: Vec<WR> pop; z1=5; *w.r=7',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut v: Vec<WR> = vec_new()\n    vec_push(v, WR(&mut z1))\n    let w: WR = vec_pop(v)\n    z1 = 5i64\n    *w.r = 7i64\n    return 0\n}\n')
add('IR77_P4_vec_wr_pop_q_write', 'R5', 'reject_fix', 'P4: w=pop; q=&mut *w.r; z1=5; *q=7',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut v: Vec<WR> = vec_new()\n    vec_push(v, WR(&mut z1))\n    let w: WR = vec_pop(v)\n    let q: &mut i64 = &mut *w.r\n    z1 = 5i64\n    *q = 7i64\n    return 0\n}\n')
add('IR77_P5_vec_wr2_pop_write_z2', 'R5', 'reject_fix', 'P5: Vec<WR2> pop; z2=5; *w.r=7',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut v: Vec<WR2> = vec_new()\n    vec_push(v, WR2(&mut z1, &mut z2))\n    let w: WR2 = vec_pop(v)\n    z2 = 5i64\n    *w.r = 7i64\n    return 0\n}\n')
add('IR77_P6_push_w0_pop_write', 'R5', 'reject_fix', 'P6: w0=WR(&mut z1); push(w0); w=pop; z1=5; *w.r=7',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut v: Vec<WR> = vec_new()\n    let w0: WR = WR(&mut z1)\n    vec_push(v, w0)\n    let w: WR = vec_pop(v)\n    z1 = 5i64\n    *w.r = 7i64\n    return 0\n}\n')
add('IR77_pop_write_then_root_allow', 'R5', 'allow', 'allow: Vec<WR> pop; *w.r=7; z1=5',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut v: Vec<WR> = vec_new()\n    vec_push(v, WR(&mut z1))\n    let w: WR = vec_pop(v)\n    *w.r = 7i64\n    z1 = 5i64\n    return 0\n}\n')
add('IR77_pop_unused_allow', 'R5', 'allow', 'allow: Vec<WR> pop; z1=5; w unused',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut v: Vec<WR> = vec_new()\n    vec_push(v, WR(&mut z1))\n    let w: WR = vec_pop(v)\n    z1 = 5i64\n    return 0\n}\n')
# ============ R6 ============
add('R6_G1_local_ref_reassign_allow', 'R6', 'allow_fix', 'G1 allow: r=&mut z1; q=&mut *r; r=&mut z2; *q=7',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut r: &mut i64 = &mut z1\n    let q: &mut i64 = &mut *r\n    r = &mut z2\n    *q = 7i64\n    return 0\n}\n')
add('R6_G2_whole_agg_reassign_allow', 'R6', 'allow_fix', 'G2 allow: w=WR(&mut z1); q=&mut *w.r; w=WR(&mut z2); *q=7',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut w: WR = WR(&mut z1)\n    let q: &mut i64 = &mut *w.r\n    w = WR(&mut z2)\n    *q = 7i64\n    return 0\n}\n')
add('R6_G1b_reassign_write_z1_kept', 'R6', 'reject_kept', 'G1b kept: r=&mut z2; z1=5; *q=7',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut r: &mut i64 = &mut z1\n    let q: &mut i64 = &mut *r\n    r = &mut z2\n    z1 = 5i64\n    *q = 7i64\n    return 0\n}\n')
add('R6_G2z_reassign_write_z1_kept', 'R6', 'reject_kept', 'G2z kept: w=WR(&mut z2); z1=5; *q=7',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut w: WR = WR(&mut z1)\n    let q: &mut i64 = &mut *w.r\n    w = WR(&mut z2)\n    z1 = 5i64\n    *q = 7i64\n    return 0\n}\n')
# ============ R7 ============
add('R7_T1_closure_last_use_then_ref_use_allow', 'R7', 'allow_fix', 'T1 allow: c(0); *r=8',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let r: &mut i64 = &mut z1\n    let c = |d: i64| -> i64 {\n        *r = 7i64\n        return d\n    }\n    let a: i64 = c(0i64)\n    *r = 8i64\n    return a\n}\n')
add('R7_T4_agg_closure_last_use_then_field_allow', 'R7', 'allow_fix', 'T4 allow: w=WR; c=||*w.r=7; c(0); *w.r=8',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut w: WR = WR(&mut z1)\n    let c = |d: i64| -> i64 {\n        *w.r = 7i64\n        return d\n    }\n    let a: i64 = c(0i64)\n    *w.r = 8i64\n    return a\n}\n')
add('R7_T9_unused_closure_then_ref_use_allow', 'R7', 'allow_fix', 'T9 allow: r=&mut z1; c=||*r=7; *r=8 (closure unused)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let r: &mut i64 = &mut z1\n    let c = |d: i64| -> i64 {\n        *r = 7i64\n        return d\n    }\n    *r = 8i64\n    return 0\n}\n')
add('R7_write_before_call_kept', 'R7', 'reject_kept', 'kept: r=&mut z1; c=||*r=7; z1=5; c(0)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let r: &mut i64 = &mut z1\n    let c = |d: i64| -> i64 {\n        *r = 7i64\n        return d\n    }\n    z1 = 5i64\n    let a: i64 = c(0i64)\n    return a\n}\n')
# ============ R8 ============
add('R8_N1a_add2_q_then_z1_allow', 'R8', 'allow_fix', 'N1a allow: q=&mut z1; add2(*q,z1)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = add2(*q, z1)\n    return r\n}\n')
add('R8_M7_add2_then_write_allow', 'R8', 'allow_fix', 'M7 allow: add2(*q,z1); z1=5',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = add2(*q, z1)\n    z1 = 5i64\n    return r\n}\n')
add('R8_N1c_add2_q_q_allow', 'R8', 'allow', 'N1c allow: add2(*q,*q)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = add2(*q, *q)\n    return r\n}\n')
add('R8_N1j_add2_1_z1_allow', 'R8', 'allow', 'N1j allow: add2(1,z1) (q unused)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = add2(1i64, z1)\n    return r\n}\n')
add('R8_N1h_add2_z1_q_kept', 'R8', 'reject_kept', 'N1h kept: add2(z1,*q)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = add2(z1, *q)\n    return r\n}\n')
add('R8_N1e_take2_q_z1_kept', 'R8', 'reject_kept', 'N1e kept: take2(q,z1)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = take2(q, z1)\n    return r\n}\n')
add('R8_N1f_take3_z1_q_kept', 'R8', 'reject_kept', 'N1f kept: take3(z1,q)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = take3(z1, q)\n    return r\n}\n')
add('R8_N1l_add3_q_z1_q_kept', 'R8', 'reject_kept', 'N1l kept: add3(*q,z1,*q)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = add3(*q, z1, *q)\n    return r\n}\n')
# ============ R9 ============
add('R9_M1_f2_q_temp_mut_allow', 'R9', 'allow_fix', 'M1 allow: q=&mut z1; f2(*q,&mut z1)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = f2(*q, &mut z1)\n    return r\n}\n')
add('R9_M1b_f2_z1_temp_mut_allow', 'R9', 'allow_fix', 'M1b allow: f2(z1,&mut z1)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let r: i64 = f2(z1, &mut z1)\n    return r\n}\n')
add('R9_M1g_q2_later_allow', 'R9', 'allow_fix', 'M1g allow: q=&mut z2; q2=&mut z3; f2(*q,&mut z2); *q2=9',
    'fn main() i64 {\n    let mut z2: i64 = 4i64\n    let mut z3: i64 = 5i64\n    let q: &mut i64 = &mut z2\n    let q2: &mut i64 = &mut z3\n    let r: i64 = f2(*q, &mut z2)\n    *q2 = 9i64\n    return r\n}\n')
add('R9_C3_shared_then_temp_mut_allow', 'R9', 'allow_fix', 'C3 allow: r=&z1; f2(*r,&mut z1)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let r: &i64 = &z1\n    let x: i64 = f2(*r, &mut z1)\n    return x\n}\n')
add('R9_M1c_f3_mut_read_kept', 'R9', 'reject_kept', 'M1c kept: f3(&mut z1,z1)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let r: i64 = f3(&mut z1, z1)\n    return r\n}\n')
add('R9_M1d_q_later_use_kept', 'R9', 'reject_kept', 'M1d kept: f2(*q,&mut z1); *q=9',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = f2(*q, &mut z1)\n    *q = 9i64\n    return r\n}\n')
add('R9_C1_two_named_mut_kept', 'R9', 'reject_kept', 'C1 kept: q=&mut z1; r=&mut z1; f2(*q,r)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: &mut i64 = &mut z1\n    let x: i64 = f2(*q, r)\n    return x\n}\n')
add('R9_C2_shared_later_use_kept', 'R9', 'reject_kept', 'C2 kept: r=&z1; f2(*r,&mut z1); let y=*r',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let r: &i64 = &z1\n    let x: i64 = f2(*r, &mut z1)\n    let y: i64 = *r\n    return x + y\n}\n')
# ============ R10 ============
add('R10_N1_take_array_elem_read_reject', 'R10', 'reject_fix', 'N1: take(&mut a[0],a[0]) baseline allow -> R10 reject',
    'fn main() i64 {\n    let mut a: [i64; 2] = [1i64, 2i64]\n    let r: i64 = take(&mut a[0], a[0])\n    return r\n}\n')
add('R10_N2_take_array_two_elems_reject', 'R10', 'reject_fix', 'N2: take(&mut a[0],a[1]) baseline allow -> R10 reject',
    'fn main() i64 {\n    let mut a: [i64; 2] = [1i64, 2i64]\n    let r: i64 = take(&mut a[0], a[1])\n    return r\n}\n')
add('R10_N5_take_array_compound_reject', 'R10', 'reject_fix', 'N5: take(&mut a[0],a[0]+a[1]) baseline allow -> R10 reject',
    'fn main() i64 {\n    let mut a: [i64; 2] = [1i64, 2i64]\n    let r: i64 = take(&mut a[0], a[0] + a[1])\n    return r\n}\n')
add('R10_N4_two_array_elems_kept', 'R10', 'reject_kept', 'N4 kept: two(&mut a[0],&mut a[1])',
    'fn main() i64 {\n    let mut a: [i64; 2] = [1i64, 2i64]\n    let r: i64 = two(&mut a[0], &mut a[1])\n    return r\n}\n')
add('R10_A1_array_via_q_allow', 'R10', 'allow', 'A1 allow: q=&mut a[0]; let x=*q; *q=7',
    'fn main() i64 {\n    let mut a: [i64; 2] = [1i64, 2i64]\n    let q: &mut i64 = &mut a[0]\n    let x: i64 = *q\n    *q = 7i64\n    return x\n}\n')
add('R10_A2_take_disjoint_fields_allow', 'R10', 'allow', 'A2 allow: take(&mut s.a, s.b)',
    'fn main() i64 {\n    let mut s: S = S(1i64, 2i64)\n    let r: i64 = take(&mut s.a, s.b)\n    return r\n}\n')
add('R10_A4_two_disjoint_fields_allow', 'R10', 'allow', 'A4 allow: two(&mut s.a,&mut s.b)',
    'fn main() i64 {\n    let mut s: S = S(1i64, 2i64)\n    let r: i64 = two(&mut s.a, &mut s.b)\n    return r\n}\n')
# ============ R11 ============
add('R11_B1_binary_q_plus_z1_allow', 'R11', 'allow_fix', 'B1 allow: *q + z1',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = *q + z1\n    return r\n}\n')
add('R11_B3_binary_eq_allow', 'R11', 'allow_fix', 'B3 allow: *q == z1',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let b: bool = *q == z1\n    if b { return 1i64 }\n    return 0\n}\n')
add('R11_C1_binary_q_then_write_allow', 'R11', 'allow_fix', 'C1 allow: *q + z1; z1=5',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = *q + z1\n    z1 = 5i64\n    return r\n}\n')
add('R11_B4_binary_q_q_allow', 'R11', 'allow', 'B4 allow: *q + *q',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = *q + *q\n    return r\n}\n')
add('R11_B2_binary_z1_plus_q_kept', 'R11', 'reject_kept', 'B2 kept: z1 + *q',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = z1 + *q\n    return r\n}\n')
add('R11_B5_binary_q_z1_q_kept', 'R11', 'reject_kept', 'B5 kept: *q + z1 + *q',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = *q + z1 + *q\n    return r\n}\n')
add('R11_C2_binary_q_later_use_kept', 'R11', 'reject_kept', 'C2 kept: *q + z1; *q=9',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = *q + z1\n    *q = 9i64\n    return r\n}\n')
# ============ R12 ============
add('R12_D2_array_z1_q_reject', 'R12', 'reject_fix', 'D2: q=&mut z1; [z1,*q] reject R12+',
    'fn main() i64 {\n    let mut z1: i64 = 4i64\n    let q: &mut i64 = &mut z1\n    let a: [i64; 2] = [z1, *q]\n    return a[0]\n}\n')
add('R12_D6_array_q_z1_q_live_reject', 'R12', 'reject_fix', 'D6: [*q,z1]; let b=*q reject R12+',
    'fn main() i64 {\n    let mut z1: i64 = 4i64\n    let q: &mut i64 = &mut z1\n    let a: [i64; 2] = [*q, z1]\n    let b: i64 = *q\n    return b\n}\n')
add('R12_F1_array_z1_z1_q_write_reject', 'R12', 'reject_fix', 'F1: [z1,z1]; *q=7 reject R12+',
    'fn main() i64 {\n    let mut z1: i64 = 4i64\n    let q: &mut i64 = &mut z1\n    let a: [i64; 2] = [z1, z1]\n    *q = 7i64\n    return 0\n}\n')
add('R12_D1_array_q_z1_allow', 'R12', 'allow', 'D1 allow: [*q,z1]',
    'fn main() i64 {\n    let mut z1: i64 = 4i64\n    let q: &mut i64 = &mut z1\n    let a: [i64; 2] = [*q, z1]\n    return a[1]\n}\n')
add('R12_D3_tuple_q_z1_allow', 'R12', 'allow', 'D3 allow: (*q,z1)',
    'fn main() i64 {\n    let mut z1: i64 = 4i64\n    let q: &mut i64 = &mut z1\n    let t = (*q, z1)\n    return t.0\n}\n')
add('R12_D5_array_q_q_allow', 'R12', 'allow', 'D5 allow: [*q,*q]',
    'fn main() i64 {\n    let mut z1: i64 = 4i64\n    let q: &mut i64 = &mut z1\n    let a: [i64; 2] = [*q, *q]\n    return a[0]\n}\n')
add('R12_F3_array_assign_q_z1_allow', 'R12', 'allow', 'F3 allow: a=[*q,z1]',
    'fn main() i64 {\n    let mut z1: i64 = 4i64\n    let q: &mut i64 = &mut z1\n    let mut a: [i64; 2] = [0i64, 0i64]\n    a = [*q, z1]\n    return a[0]\n}\n')
# ============ R13 ============
H13 = 'struct P13 { a: i64, b: i64 }\nimpl P13 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn bump2(&mut self, x: i64, y: i64) i64 {\n        self.a += x + y\n        return self.a\n    }\n}\nstruct S13 { a: P13, b: i64 }\nfn h13(x: &mut P13) i64 {\n    x.a += 1i64\n    return 0\n}\n'
add('R13_T1_method_compound_self_allow', 'R13', 'allow_fix', 'T1 allow: p.bump(p.b+1)',
    'fn main() i64 {\n    let mut p: P13 = P13(1i64, 2i64)\n    let v: i64 = p.bump(p.b + 1i64)\n    return v\n}\n', H13)
add('R13_T2_method_compound_two_fields_allow', 'R13', 'allow_fix', 'T2 allow: p.bump(p.a+p.b)',
    'fn main() i64 {\n    let mut p: P13 = P13(1i64, 2i64)\n    let v: i64 = p.bump(p.a + p.b)\n    return v\n}\n', H13)
add('R13_T3_method_compound_mul_allow', 'R13', 'allow_fix', 'T3 allow: p.bump(p.b*2)',
    'fn main() i64 {\n    let mut p: P13 = P13(1i64, 2i64)\n    let v: i64 = p.bump(p.b * 2i64)\n    return v\n}\n', H13)
add('R13_T5_method_two_args_compound_allow', 'R13', 'allow_fix', 'T5 allow: p.bump2(p.a+1,p.b+1)',
    'fn main() i64 {\n    let mut p: P13 = P13(1i64, 2i64)\n    let v: i64 = p.bump2(p.a + 1i64, p.b + 1i64)\n    return v\n}\n', H13)
add('R13_T7_nested_receiver_compound_allow', 'R13', 'allow_fix', 'T7 allow: s.a.bump(s.a.b+1)',
    'fn main() i64 {\n    let mut s: S13 = S13(P13(1i64, 2i64), 3i64)\n    let v: i64 = s.a.bump(s.a.b + 1i64)\n    return v\n}\n', H13)
add('R13_T4_method_direct_args_allow', 'R13', 'allow', 'T4 allow: p.bump2(p.a,p.b)',
    'fn main() i64 {\n    let mut p: P13 = P13(1i64, 2i64)\n    let v: i64 = p.bump2(p.a, p.b)\n    return v\n}\n', H13)
add('R13_T8_ref_receiver_orig_kept', 'R13', 'reject_kept', 'T8 kept: r=&mut p; r.bump(p.b+1)',
    'fn main() i64 {\n    let mut p: P13 = P13(1i64, 2i64)\n    let r: &mut P13 = &mut p\n    let v: i64 = r.bump(p.b + 1i64)\n    return v\n}\n', H13)
add('R13_M2_ref_receiver_orig_read_kept', 'R13', 'reject_kept', 'M2 kept: r=&mut p; r.bump(p.b)',
    'fn main() i64 {\n    let mut p: P13 = P13(1i64, 2i64)\n    let r: &mut P13 = &mut p\n    let v: i64 = r.bump(p.b)\n    return v\n}\n', H13)
add('R13_H1_arg_nested_mut_kept', 'R13', 'reject_kept', 'H1 kept: p.bump(h13(&mut p))',
    'fn main() i64 {\n    let mut p: P13 = P13(1i64, 2i64)\n    let v: i64 = p.bump(h13(&mut p))\n    return v\n}\n', H13)
add('R13_H2_arg_self_plus_nested_mut_kept', 'R13', 'reject_kept', 'H2 kept: p.bump(p.b + h13(&mut p))',
    'fn main() i64 {\n    let mut p: P13 = P13(1i64, 2i64)\n    let v: i64 = p.bump(p.b + h13(&mut p))\n    return v\n}\n', H13)
# ============ R14 ============
H14 = 'struct P14 { a: i64, b: i64 }\nimpl P14 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n}\nstruct S14 { a: P14, b: i64 }\n'
add('R14_X3_shared_then_receiver_allow', 'R14', 'allow_fix', 'X3 allow: let r=&p; p.bump(r.b)',
    'fn main() i64 {\n    let mut p: P14 = P14(1i64, 2i64)\n    let r: &P14 = &p\n    let v: i64 = p.bump(r.b)\n    return v\n}\n', H14)
add('R14_X5_shared_used_in_arg_then_self_allow', 'R14', 'allow_fix', 'X5 allow: p.bump(r.b); let x=p.a',
    'fn main() i64 {\n    let mut p: P14 = P14(1i64, 2i64)\n    let r: &P14 = &p\n    let v: i64 = p.bump(r.b)\n    let x: i64 = p.a\n    return v + x\n}\n', H14)
add('R14_X6_two_shared_args_allow', 'R14', 'allow_fix', 'X6 allow: r,s shared; p.bump(r.b+s.a)',
    'fn main() i64 {\n    let mut p: P14 = P14(1i64, 2i64)\n    let r: &P14 = &p\n    let s: &P14 = &p\n    let v: i64 = p.bump(r.b + s.a)\n    return v\n}\n', H14)
add('R14_X11_nested_shared_allow', 'R14', 'allow_fix', 'X11 allow: r=&s; s.a.bump(r.b)',
    'fn main() i64 {\n    let mut s: S14 = S14(P14(1i64, 2i64), 3i64)\n    let r: &S14 = &s\n    let v: i64 = s.a.bump(r.b)\n    return v\n}\n', H14)
add('R14_X4_shared_used_after_call_kept', 'R14', 'reject_kept', 'X4 kept: r=&p; p.bump(r.b); let x=r.a',
    'fn main() i64 {\n    let mut p: P14 = P14(1i64, 2i64)\n    let r: &P14 = &p\n    let v: i64 = p.bump(r.b)\n    let x: i64 = r.a\n    return v + x\n}\n', H14)
add('R14_X8_mut_shared_kept', 'R14', 'reject_kept', 'X8 kept: r=&mut p; p.bump(r.b)',
    'fn main() i64 {\n    let mut p: P14 = P14(1i64, 2i64)\n    let r: &mut P14 = &mut p\n    let v: i64 = p.bump(r.b)\n    return v\n}\n', H14)
# ============ R15 ============
H15 = 'struct P15 { a: i64, b: i64 }\ntrait Tr15 {\n    fn bumpT(&mut self, k: i64) i64\n    fn bump2T(&mut self, x: i64, y: i64) i64\n    fn addT(&mut self, o: &mut P15) i64\n}\nimpl Tr15 for P15 {\n    fn bumpT(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn bump2T(&mut self, x: i64, y: i64) i64 {\n        self.a += x + y\n        return self.a\n    }\n    fn addT(&mut self, o: &mut P15) i64 {\n        self.a += o.a\n        return self.a\n    }\n}\nstruct S15 { a: P15, b: P15 }\n'
add('R15_TR1_trait_compound_self_allow', 'R15', 'allow_fix', 'TR1 allow: p.bumpT(p.b+1)',
    'fn main() i64 {\n    let mut p: P15 = P15(1i64, 2i64)\n    let v: i64 = p.bumpT(p.b + 1i64)\n    return v\n}\n', H15)
add('R15_TR2_trait_direct_arg_allow', 'R15', 'allow_fix', 'TR2 allow: p.bumpT(p.b)',
    'fn main() i64 {\n    let mut p: P15 = P15(1i64, 2i64)\n    let v: i64 = p.bumpT(p.b)\n    return v\n}\n', H15)
add('R15_TR5_trait_shared_arg_allow', 'R15', 'allow_fix', 'TR5 allow: let r=&p; p.bumpT(r.b)',
    'fn main() i64 {\n    let mut p: P15 = P15(1i64, 2i64)\n    let r: &P15 = &p\n    let v: i64 = p.bumpT(r.b)\n    return v\n}\n', H15)
add('R15_TR10_trait_nested_compound_allow', 'R15', 'allow_fix', 'TR10 allow: s.a.bumpT(s.a.b+1)',
    'fn main() i64 {\n    let mut s: S15 = S15(P15(1i64, 2i64), P15(3i64, 4i64))\n    let v: i64 = s.a.bumpT(s.a.b + 1i64)\n    return v\n}\n', H15)
add('R15_TR11_trait_two_args_compound_allow', 'R15', 'allow_fix', 'TR11 allow: p.bump2T(p.a+1,p.b+1)',
    'fn main() i64 {\n    let mut p: P15 = P15(1i64, 2i64)\n    let v: i64 = p.bump2T(p.a + 1i64, p.b + 1i64)\n    return v\n}\n', H15)
add('R15_TR3_mut_shared_kept', 'R15', 'reject_kept', 'TR3 kept: r=&mut p; p.bumpT(r.b)',
    'fn main() i64 {\n    let mut p: P15 = P15(1i64, 2i64)\n    let r: &mut P15 = &mut p\n    let v: i64 = p.bumpT(r.b)\n    return v\n}\n', H15)
add('R15_TR4_shared_after_call_kept', 'R15', 'reject_kept', 'TR4 kept: r=&p; p.bumpT(r.b); let x=r.a',
    'fn main() i64 {\n    let mut p: P15 = P15(1i64, 2i64)\n    let r: &P15 = &p\n    let v: i64 = p.bumpT(r.b)\n    let x: i64 = r.a\n    return v + x\n}\n', H15)
add('R15_TR14_addT_mut_self_kept', 'R15', 'reject_kept', 'TR14 kept: p.addT(&mut p)',
    'fn main() i64 {\n    let mut p: P15 = P15(1i64, 2i64)\n    let v: i64 = p.addT(&mut p)\n    return v\n}\n', H15)
add('R15_TR15_nested_addT_same_kept', 'R15', 'reject_kept', 'TR15 kept: s.a.addT(&mut s.a)',
    'fn main() i64 {\n    let mut s: S15 = S15(P15(1i64, 2i64), P15(3i64, 4i64))\n    let v: i64 = s.a.addT(&mut s.a)\n    return v\n}\n', H15)
# ============ R16 ============
H16 = 'struct P16 { a: i64, b: i64 }\nimpl P16 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n}\nstruct S16 { a: P16, b: i64 }\n'
H16G = H16 + 'fn g16(s: &mut S16) i64 {\n    let v: i64 = s.a.bump(s.a.b + 1i64)\n    return v\n}\n'
add('R16_F_self_compound_allow', 'R16', 'allow_fix', 'F_self_compound allow: fn g(s:&mut S16){s.a.bump(s.a.b+1)}',
    'fn main() i64 {\n    let mut s: S16 = S16(P16(1i64, 2i64), 3i64)\n    let v: i64 = g16(&mut s)\n    return v\n}\n', H16G)
add('R16_F_ref_local_field_self_allow', 'R16', 'allow_fix', 'F_ref_local_field_self allow: r=&mut s; r.a.bump(r.a.b+1)',
    'fn main() i64 {\n    let mut s: S16 = S16(P16(1i64, 2i64), 3i64)\n    let r: &mut S16 = &mut s\n    let v: i64 = r.a.bump(r.a.b + 1i64)\n    return v\n}\n', H16)
add('R16_F_ref_local_field_orig_reject', 'R16', 'reject_fix', 'F_ref_local_field_orig: r=&mut s; r.a.bump(s.b+1) baseline allow -> R16 reject',
    'fn main() i64 {\n    let mut s: S16 = S16(P16(1i64, 2i64), 3i64)\n    let r: &mut S16 = &mut s\n    let v: i64 = r.a.bump(s.b + 1i64)\n    return v\n}\n', H16)
add('R16_R_a_orig_direct_reject', 'R16', 'reject_fix', 'R_a_orig_direct: r=&mut s; r.a.bump(s.b) baseline allow -> R16 reject',
    'fn main() i64 {\n    let mut s: S16 = S16(P16(1i64, 2i64), 3i64)\n    let r: &mut S16 = &mut s\n    let v: i64 = r.a.bump(s.b)\n    return v\n}\n', H16)
add('R16_F_self_direct_allow', 'R16', 'allow', 'F_self_direct allow: s.a.bump(s.a.b)',
    'fn main() i64 {\n    let mut s: S16 = S16(P16(1i64, 2i64), 3i64)\n    let v: i64 = s.a.bump(s.a.b)\n    return v\n}\n', H16)
add('R16_F_sibling_allow', 'R16', 'allow', 'F_sibling allow: s.a.bump(s.b+1)',
    'fn main() i64 {\n    let mut s: S16 = S16(P16(1i64, 2i64), 3i64)\n    let v: i64 = s.a.bump(s.b + 1i64)\n    return v\n}\n', H16)
add('R16_R_whole_orig_kept', 'R16', 'reject_kept', 'R_whole_orig kept: r=&mut p; r.bump(p.b+1)',
    'fn main() i64 {\n    let mut p: P16 = P16(1i64, 2i64)\n    let r: &mut P16 = &mut p\n    let v: i64 = r.bump(p.b + 1i64)\n    return v\n}\n', H16)
# ============ R17 ============
H17 = 'struct P17 { a: i64, b: i64 }\nimpl P17 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P17) i64 {\n        self.a += o.a\n        return self.a\n    }\n}\nstruct S17 { a: P17, b: P17 }\nstruct O17 { a: S17, b: i64 }\nimpl S17 {\n    fn add_all(&mut self, o: &mut P17) i64 {\n        self.a.a += o.a\n        return self.a.a\n    }\n}\n'
H17G = H17 + 'fn g17(s: &mut S17) i64 {\n    let v: i64 = s.a.add_mut(&mut s.b)\n    return v\n}\n'
add('R17_N1_disjoint_mut_arg_allow', 'R17', 'allow_fix', 'N1 allow: fn g(s:&mut S17){s.a.add_mut(&mut s.b)}',
    'fn main() i64 {\n    let mut s: S17 = S17(P17(1i64, 2i64), P17(3i64, 4i64))\n    let v: i64 = g17(&mut s)\n    return v\n}\n', H17G)
add('R17_N8_ref_local_disjoint_allow', 'R17', 'allow_fix', 'N8 allow: r=&mut s; r.a.add_mut(&mut r.b)',
    'fn main() i64 {\n    let mut s: S17 = S17(P17(1i64, 2i64), P17(3i64, 4i64))\n    let r: &mut S17 = &mut s\n    let v: i64 = r.a.add_mut(&mut r.b)\n    return v\n}\n', H17)
add('R17_N4_nested_disjoint_allow', 'R17', 'allow_fix', 'N4 allow: nested o.a.a.bump(o.b+1)',
    'fn main() i64 {\n    let mut o: O17 = O17(S17(P17(1i64, 2i64), P17(3i64, 4i64)), 5i64)\n    let v: i64 = o.a.a.bump(o.b + 1i64)\n    return v\n}\n', H17)
add('R17_N2_same_field_mut_kept', 'R17', 'reject_kept', 'N2 kept: s.a.add_mut(&mut s.a)',
    'fn main() i64 {\n    let mut s: S17 = S17(P17(1i64, 2i64), P17(3i64, 4i64))\n    let v: i64 = s.a.add_mut(&mut s.a)\n    return v\n}\n', H17)
add('R17_N3_whole_receiver_field_mut_kept', 'R17', 'reject_kept', 'N3 kept: s.add_all(&mut s.b)',
    'fn main() i64 {\n    let mut s: S17 = S17(P17(1i64, 2i64), P17(3i64, 4i64))\n    let v: i64 = s.add_all(&mut s.b)\n    return v\n}\n', H17)
add('R17_N6_orig_read_ancestor_kept', 'R17', 'reject_kept', 'N6 kept: rr=&mut s; rr.a.bump(s.b.a+1)',
    'fn main() i64 {\n    let mut s: S17 = S17(P17(1i64, 2i64), P17(3i64, 4i64))\n    let rr: &mut S17 = &mut s\n    let v: i64 = rr.a.bump(s.b.a + 1i64)\n    return v\n}\n', H17)
add('R17_N9_orig_mut_arg_kept', 'R17', 'reject_kept', 'N9 kept: r=&mut s; r.a.add_mut(&mut s.b)',
    'fn main() i64 {\n    let mut s: S17 = S17(P17(1i64, 2i64), P17(3i64, 4i64))\n    let r: &mut S17 = &mut s\n    let v: i64 = r.a.add_mut(&mut s.b)\n    return v\n}\n', H17)
# ============ R18 ============
H18 = 'struct P18 { a: i64, b: i64 }\nimpl P18 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n}\nstruct S18 { a: P18, b: i64 }\n'
H18G1 = H18 + 'fn g18(s: &mut S18) i64 {\n    let r: &S18 = &*s\n    let v: i64 = s.a.bump(r.b + 1i64)\n    return v\n}\n'
H18G2 = H18 + 'fn g18b(s: &mut S18) i64 {\n    let r: &S18 = &*s\n    let v: i64 = s.a.bump(r.a.b + 1i64)\n    return v\n}\n'
H18G7 = H18 + 'fn g18c(s: &mut S18) i64 {\n    let r: &S18 = &*s\n    let v: i64 = s.a.bump(r.b + s.a.b)\n    return v\n}\n'
add('R18_H1_shared_reborrow_allow', 'R18', 'allow_fix', 'H1 allow: fn g(s:&mut S18){r=&*s; s.a.bump(r.b+1)}',
    'fn main() i64 {\n    let mut s: S18 = S18(P18(1i64, 2i64), 3i64)\n    let v: i64 = g18(&mut s)\n    return v\n}\n', H18G1)
add('R18_H2_shared_reborrow_field_allow', 'R18', 'allow_fix', 'H2 allow: r=&*s; s.a.bump(r.a.b+1)',
    'fn main() i64 {\n    let mut s: S18 = S18(P18(1i64, 2i64), 3i64)\n    let v: i64 = g18b(&mut s)\n    return v\n}\n', H18G2)
add('R18_H7_shared_reborrow_mixed_allow', 'R18', 'allow_fix', 'H7 allow: r=&*s; s.a.bump(r.b+s.a.b)',
    'fn main() i64 {\n    let mut s: S18 = S18(P18(1i64, 2i64), 3i64)\n    let v: i64 = g18c(&mut s)\n    return v\n}\n', H18G7)
add('R18_H3_local_shared_allow', 'R18', 'allow', 'H3 allow: let r=&s; s.a.bump(r.b+1)',
    'fn main() i64 {\n    let mut s: S18 = S18(P18(1i64, 2i64), 3i64)\n    let r: &S18 = &s\n    let v: i64 = s.a.bump(r.b + 1i64)\n    return v\n}\n', H18)
add('R18_H5_shared_used_after_call_kept', 'R18', 'reject_kept', 'H5 kept: r=&*s; s.a.bump(r.b+1); let x=r.a.b',
    'fn main() i64 {\n    let mut s: S18 = S18(P18(1i64, 2i64), 3i64)\n    let r: &S18 = &s\n    let v: i64 = s.a.bump(r.b + 1i64)\n    let x: i64 = r.b\n    return v + x\n}\n', H18)
add('R18_H6_local_shared_after_call_kept', 'R18', 'reject_kept', 'H6 kept: r=&s; s.a.bump(r.b+1); let x=r.a.b',
    'fn main() i64 {\n    let mut s: S18 = S18(P18(1i64, 2i64), 3i64)\n    let r: &S18 = &s\n    let v: i64 = s.a.bump(r.b + 1i64)\n    let x: i64 = r.b\n    return v + x\n}\n', H18)
# ============ R19 ============
add('R19_A5_assign_rhs_q_allow', 'R19', 'allow_fix', 'A5 allow: q=&mut z1; z1=*q',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 = *q\n    return z1\n}\n')
add('R19_B5_assign_field_rhs_q_allow', 'R19', 'allow_fix', 'B5 allow: q=&mut p.a; p.a=*q',
    'fn main() i64 {\n    let mut p: Pair = Pair(1i64, 2i64)\n    let q: &mut i64 = &mut p.a\n    p.a = *q\n    return p.a\n}\n')
add('R19_C1_assign_array_rhs_q_allow', 'R19', 'allow_fix', 'C1 allow: q=&mut a[0]; a[0]=*q',
    'fn main() i64 {\n    let mut a: [i64; 2] = [1i64, 2i64]\n    let q: &mut i64 = &mut a[0]\n    a[0] = *q\n    return a[0]\n}\n')
add('R19_C3_assign_rhs_q_plus_z1_allow', 'R19', 'allow_fix', 'C3 allow: z1=*q+z1',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 = *q + z1\n    return z1\n}\n')
add('R19_C5_assign_field_then_other_allow', 'R19', 'allow_fix', 'C5 allow: p.a=*q; p.b=9',
    'fn main() i64 {\n    let mut p: Pair = Pair(1i64, 2i64)\n    let q: &mut i64 = &mut p.a\n    p.a = *q\n    p.b = 9i64\n    return p.a\n}\n')
add('R19_B1_assign_rhs_q_plus_1_allow', 'R19', 'allow_fix', 'B1 allow: z1=*q+1',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 = *q + 1i64\n    return z1\n}\n')
add('R19_A8_assign_q_then_q_kept', 'R19', 'reject_kept', 'A8 kept: z1=*q; *q=7',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 = *q\n    *q = 7i64\n    return z1\n}\n')
add('R19_C2_assign_array_q_then_q_kept', 'R19', 'reject_kept', 'C2 kept: a[0]=*q; *q=7',
    'fn main() i64 {\n    let mut a: [i64; 2] = [1i64, 2i64]\n    let q: &mut i64 = &mut a[0]\n    a[0] = *q\n    *q = 7i64\n    return a[0]\n}\n')
add('R19_A1_assign_through_q_kept', 'R19', 'reject_kept', 'A1 kept: *q=z1',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    *q = z1\n    return z1\n}\n')
add('R19_A4_compound_through_q_kept', 'R19', 'reject_kept', 'A4 kept: *q += z1',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    *q += z1\n    return z1\n}\n')
# ============ R20 ============
add('R20_A6_compound_rhs_q_allow', 'R20', 'allow_fix', 'G1/A6 allow: z1 += *q (R19 residual FP; R20 allow)',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 += *q\n    return z1\n}\n')
add('R20_G2_compound_sub_allow', 'R20', 'allow_fix', 'G2 allow: z1 -= *q',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 -= *q\n    return z1\n}\n')
add('R20_G3_compound_mul_allow', 'R20', 'allow_fix', 'G3 allow: z1 *= *q',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 *= *q\n    return z1\n}\n')
add('R20_G4_compound_div_allow', 'R20', 'allow_fix', 'G4 allow: z1 /= *q',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 /= *q\n    return z1\n}\n')
add('R20_G5_compound_rem_allow', 'R20', 'allow_fix', 'G5 allow: z1 %= *q',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 %= *q\n    return z1\n}\n')
add('R20_G6_compound_field_allow', 'R20', 'allow_fix', 'G6 allow: p.a += *q',
    'fn main() i64 {\n    let mut p: Pair = Pair(1i64, 2i64)\n    let q: &mut i64 = &mut p.a\n    p.a += *q\n    return p.a\n}\n')
add('R20_G8_compound_rhs_q_plus_1_allow', 'R20', 'allow_fix', 'G8 allow: z1 += *q + 1',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 += *q + 1i64\n    return z1\n}\n')
add('R20_G10_compound_through_q_allow', 'R20', 'allow_fix', 'G10 allow: *q += *q',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    *q += *q\n    return z1\n}\n')
add('R20_G13_compound_rhs_q_plus_z1_allow', 'R20', 'allow_fix', 'G13 allow: z1 += *q + z1',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 += *q + z1\n    return z1\n}\n')
add('R20_G7_compound_q_later_kept', 'R20', 'reject_kept', 'G7 kept: z1 += *q; *q=7',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 += *q\n    *q = 7i64\n    return z1\n}\n')
add('R20_G9_compound_rhs_z1_plus_q_kept', 'R20', 'reject_kept', 'G9 kept: z1 += z1 + *q',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 += z1 + *q\n    return z1\n}\n')
add('R20_G11_compound_through_q_rhs_root_kept', 'R20', 'reject_kept', 'G11 kept: *q += z1',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    *q += z1\n    return z1\n}\n')
add('R20_G14_compound_read_then_q_kept', 'R20', 'reject_kept', 'G14 kept: z1 += z1; *q=7',
    'fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 += z1\n    *q = 7i64\n    return z1\n}\n')
# ============ R21 ============
H21 = 'struct P21 { a: i64, b: i64 }\nimpl P21 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P21) i64 {\n        self.a += o.a\n        return self.a\n    }\n}\nstruct W21 { r: &mut P21, s: &mut P21 }\n'
add('R21_S2_ref_field_method_allow', 'R21', 'allow_fix', 'S2 allow: w.r.bump(1)',
    'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w: W21 = W21(&mut p, &mut q)\n    let v: i64 = w.r.bump(1i64)\n    return v\n}\n', H21)
add('R21_S5_ref_field_method_compound_allow', 'R21', 'allow_fix', 'S5 allow: w.r.bump(w.r.b+1)',
    'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w: W21 = W21(&mut p, &mut q)\n    let v: i64 = w.r.bump(w.r.b + 1i64)\n    return v\n}\n', H21)
add('R21_R3_ref_field_disjoint_ref_arg_allow', 'R21', 'allow_fix', 'R3 allow: w.r.add_mut(&mut *w.s)',
    'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w: W21 = W21(&mut p, &mut q)\n    let v: i64 = w.r.add_mut(&mut *w.s)\n    return v\n}\n', H21)
add('R21_R4_shared_then_self_allow', 'R21', 'allow_fix', 'R4 allow: let s=&w; w.r.bump(s.r.b+1)',
    'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w: W21 = W21(&mut p, &mut q)\n    let s: &W21 = &w\n    let v: i64 = w.r.bump(s.r.b + 1i64)\n    return v\n}\n', H21)
add('R21_S1_read_field_allow', 'R21', 'allow', 'S1 allow: read w.r.a',
    'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w: W21 = W21(&mut p, &mut q)\n    let x: i64 = w.r.a\n    return x\n}\n', H21)
add('R21_S4_assign_field_allow', 'R21', 'allow', 'S4 allow: w.r.a=9',
    'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w: W21 = W21(&mut p, &mut q)\n    w.r.a = 9i64\n    return 0\n}\n', H21)
add('R21_R2_orig_read_kept', 'R21', 'reject_kept', 'R2 kept: w.r.bump(p.b+1)',
    'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w: W21 = W21(&mut p, &mut q)\n    let v: i64 = w.r.bump(p.b + 1i64)\n    return v\n}\n', H21)
add('R21_X1_same_ref_arg_kept', 'R21', 'reject_kept', 'X1 kept: w.r.add_mut(&mut *w.r)',
    'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w: W21 = W21(&mut p, &mut q)\n    let v: i64 = w.r.add_mut(&mut *w.r)\n    return v\n}\n', H21)
add('R21_X2_explicit_reborrow_orig_kept', 'R21', 'reject_kept', 'X2 kept: r=&mut *w.r; r.bump(p.b+1)',
    'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w: W21 = W21(&mut p, &mut q)\n    let r: &mut P21 = &mut *w.r\n    let v: i64 = r.bump(p.b + 1i64)\n    return v\n}\n', H21)
add('R21_X3_ref_field_orig_add_mut_kept', 'R21', 'reject_kept', 'X3 kept: w.r.add_mut(&mut p)',
    'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w: W21 = W21(&mut p, &mut q)\n    let v: i64 = w.r.add_mut(&mut p)\n    return v\n}\n', H21)
add('R21_S6_residual_fp_kept', 'R21', 'residual_fp', 'S6 residual FP at R21 (candidate R22): w.r.b + p.b rustc allow; allow before R21, reject R21',
    'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w: W21 = W21(&mut p, &mut q)\n    let v: i64 = w.r.b + p.b\n    return v\n}\n', H21)
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(BASE + c['hdr'] + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'probes')
