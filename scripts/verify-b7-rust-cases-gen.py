import os, subprocess, re, json
D = r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b7-rust-cases'; os.makedirs(D, exist_ok=True)
H = """struct SV<'a> { v: Vec<&'a mut i64> }
struct SA<'a> { a: [&'a mut i64; 2] }
struct SR<'a> { v: Vec<&'a i64> }
struct WR<'a> { r: &'a mut i64 }
struct Inner<'a> { v: Vec<&'a mut i64>, x: i64 }
struct Outer<'a> { i: Inner<'a> }
fn g(_r: &mut i64) -> i64 { 0 }
"""
C = {}
# reject main probes, one per IR
C['IR48_K3_q1_write_z1.rs'] = "fn main() { let mut z1=3; let mut z2=4; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); sv.v.push(&mut z2); let q = &mut *sv.v[1]; z1 = 5; *q = 6; }\n"
C['IR49_push_while_q.rs'] = "fn main() { let mut z1=3; let mut z2=4; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); let q = &mut *sv.v[0]; sv.v.push(&mut z2); *q = 6; }\n"
C['IR50_F2_replace_vec_new.rs'] = "fn main() { let mut z1=3; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); let q = &mut *sv.v[0]; sv.v = Vec::new(); *q = 6; }\n"
C['IR51_K11_nested_vec_new.rs'] = "fn main() { let mut z1=3; let mut o: Outer = Outer{i:Inner{v:Vec::new(), x:0}}; o.i.v.push(&mut z1); let q = &mut *o.i.v[0]; o.i.v = Vec::new(); *q = 6; }\n"
C['IR52_DB_two_copies.rs'] = "fn main() { let mut z1=6; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); let r: &mut i64 = sv.v[0]; let s: &mut i64 = sv.v[0]; *r = 6; *s = 7; }\n"
C['IR53_KD_write_q_first.rs'] = "fn main() { let mut z1=3; let mut y=4; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); let q: &mut i64 = &mut *sv.v[0]; let mut w = WR{r:&mut y}; w.r = q; *q = 7; *w.r = 6; }\n"
C['IR54_HE_vecget_write.rs'] = "fn main() { let mut z1=3; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); let q = &mut *sv.v[0]; *sv.v[0] = 6; *q = 7; }\n"
C['IR55_ID_vecget_same_read.rs'] = "fn main() { let mut z1=3; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); let q = &mut *sv.v[0]; let t = *sv.v[0]; *q = 6; let _ = t; }\n"
C['IR56_JD_push_q.rs'] = "fn main() { let mut z1=3; let mut v: Vec<&mut i64> = Vec::new(); let q: &mut i64 = &mut z1; v.push(q); *q = 7; *v[0] = 6; }\n"
C['IR57_NB_vec_extend.rs'] = "fn main() { let mut z1=3; let mut w: Vec<&mut i64> = Vec::new(); w.push(&mut z1); let mut v: Vec<&mut i64> = Vec::new(); v.extend(&w); *v[0] = 7; let t = *w[0]; let _ = t; }\n"
C['IR58_QA_match_q_first.rs'] = "fn main() { let mut z1=3; let mut y=4; let q: &mut i64 = &mut z1; let k: i64 = 0; let r: &mut i64 = match k { 0 => q, _ => &mut y }; *q = 7; *r = 6; }\n"
C['IR59_CL3_capture_then_use.rs'] = "fn main() { let mut z1=3; let q: &mut i64 = &mut z1; let mut f = || -> i64 { *q = 7; 0 }; let a = f(); *q = 6; let _ = a; }\n"
C['IR60_UA_wr_capture_then_write.rs'] = "fn main() { let mut z1=3; let mut w = WR{r:&mut z1}; let mut f = || -> i64 { *w.r = 7; 0 }; *w.r = 6; let a = f(); let _ = a; }\n"
C['IR61_RB_match_field_proj.rs'] = "fn main() { let mut z1=3; let mut y=4; let mut w = WR{r:&mut z1}; let q: &mut i64 = &mut *w.r; let k: i64 = 0; let r: &mut i64 = match k { 0 => w.r, _ => &mut y }; *q = 7; *r = 6; }\n"
C['IR62_XA_replace.rs'] = "fn main() { let mut z1=3; let mut z2=4; let mut sb: SV = SV{v:Vec::new()}; sb.v.push(&mut z2); let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); let q = &mut *sv.v[0]; sv.v = sb.v; *q = 7; }\n"
C['IR59_CL3c_two_closures.rs'] = "fn main() { let mut z1=3; let q: &mut i64 = &mut z1; let mut f = || -> i64 { *q = 7; 0 }; let mut g2 = || -> i64 { *q = 8; 0 }; let a = f(); let b = g2(); let _ = (a,b); }\n"
C['IR60_UD_two_closures_w.rs'] = "fn main() { let mut z1=3; let mut w = WR{r:&mut z1}; let mut f = || -> i64 { *w.r = 7; 0 }; let mut g2 = || -> i64 { *w.r = 8; 0 }; let a = f(); let b = g2(); let _ = (a,b); }\n"
# precision / boundary
C['R5_R6_T1_old_z_after_replace.rs'] = "fn main() { let mut z1=3; let mut z2=4; let mut y=5; let mut w=6; let mut sa = SA{a:[&mut z1, &mut z2]}; let q = &mut *sa.a[0]; sa.a = [&mut y, &mut w]; z1 = 7; *q = 6; }\n"
C['R9_GE_shared_ref_copy_allow.rs'] = "fn main() { let mut z1=3; let mut sr: SR = SR{v:Vec::new()}; sr.v.push(&z1); let r: &i64 = sr.v[0]; let t = *r; let _ = t; }\n"
C['R9_GB_write_root_after_copy_reject.rs'] = "fn main() { let mut z1=3; let mut sr: SR = SR{v:Vec::new()}; sr.v.push(&z1); let r: &i64 = sr.v[0]; z1 = 5; let t = *r; let _ = t; }\n"
C['R9_mut_copy_still_reject.rs'] = "fn main() { let mut z1=3; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); let r: &mut i64 = sv.v[0]; *r = 6; }\n"
# allows
C['A_IR52_reborrow_arg_allow.rs'] = "fn main() { let mut z1=3; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); let a = g(&mut *sv.v[0]); let _ = a; }\n"
C['A_IR53_JC_reborrow_allow.rs'] = "fn main() { let mut z1=3; let mut y=4; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); let q: &mut i64 = &mut *sv.v[0]; let mut w = WR{r:&mut y}; w.r = &mut *q; *w.r = 6; *q = 7; }\n"
C['A_IR56_KD_reborrow_push_allow.rs'] = "fn main() { let mut z1=3; let mut v: Vec<&mut i64> = Vec::new(); let q: &mut i64 = &mut z1; v.push(&mut *q); *v[0] = 6; }\n"
C['A_IR58_QA4_match_reborrow_allow.rs'] = "fn main() { let mut z1=3; let mut y=4; let q: &mut i64 = &mut z1; let k: i64 = 0; let r: &mut i64 = match k { 0 => &mut *q, _ => &mut y }; *r = 6; *q = 7; }\n"
C['A_IR59_TE_unused_after_allow.rs'] = "fn main() { let mut z1=3; let q: &mut i64 = &mut z1; let mut f = || -> i64 { *q = 7; 0 }; let a = f(); let b = f(); let _ = (a,b); }\n"
C['A_IR60_UE_unused_after_allow.rs'] = "fn main() { let mut z1=3; let mut w = WR{r:&mut z1}; let mut f = || -> i64 { *w.r = 7; 0 }; let a = f(); let b = f(); let _ = (a,b); }\n"
C['A_IR61_match_literal_allow.rs'] = "fn main() { let mut y=4; let mut z2=5; let k: i64 = 0; let r: &mut i64 = match k { 0 => &mut y, _ => &mut z2 }; *r = 6; }\n"
C['A_IR62_XL_normal_allow.rs'] = "fn main() { let mut z1=3; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); let q = &mut *sv.v[0]; *q = 7; let t = *q; let _ = t; }\n"
C['A_IR50_G2_array_sibling_allow.rs'] = "fn main() { let mut z1=3; let mut z2=4; let mut y=5; let mut sa = SA{a:[&mut z1, &mut z2]}; let q = &mut *sa.a[0]; sa.a[1] = &mut y; *q = 6; }\n"
C['A_IR54_GB_array_sibling_allow.rs'] = "fn main() { let mut z1=3; let mut z2=4; let mut sa = SA{a:[&mut z1, &mut z2]}; let q = &mut *sa.a[0]; *sa.a[1] = 6; *q = 7; }\n"
C['A_R5_R6_S4_array_replace_allow.rs'] = "fn main() { let mut z1=3; let mut z2=4; let mut y=5; let mut w=6; let mut sa = SA{a:[&mut z1, &mut z2]}; let q = &mut *sa.a[0]; sa.a = [&mut y, &mut w]; *q = 6; }\n"
C['A_IR57_OB_i64_extend_allow.rs'] = "fn main() { let a: [i64; 2] = [1, 2]; let mut v: Vec<i64> = Vec::new(); v.extend(&a); }\n"
tmp = r'C:\Users\20823\AppData\Local\Temp\b7-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in C.items():
    p = os.path.join(D, n); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n[:-3] + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''
    codes = sorted(set(re.findall(r'error\[(E\d+)\]', err)))
    first = next((l.strip() for l in err.splitlines() if l.startswith('error[')), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first}
    print(f"{n[:-3]:40s} rc={r.returncode} codes={','.join(codes) or '-'} {first[:80]}")
rp = r'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-b7-rust-results.json'
open(rp, 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust results=', len(out))
