import os, subprocess, re, json
D = r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b8-r1-r21-rust-cases'; os.makedirs(D, exist_ok=True)
H = '''#![allow(unused)]
struct WR<'a> { r: &'a mut i64 }
struct WR2<'a> { r: &'a mut i64, s: &'a mut i64 }
struct O<'a> { w: WR<'a> }
fn two(a: &mut i64, b: &mut i64) -> i64 { *a = 1; *b = 2; 0 }
fn take(a: &mut i64, b: i64) -> i64 { *a = 1; b }
fn sh(a: &i64, b: &i64) -> i64 { *a + *b }
fn sh2(a: &i64, b: i64) -> i64 { *a + b }
fn tm(a: &mut i64, b: &mut i64) -> i64 { *a = 1; *b = 2; 0 }
fn add2(a: i64, b: i64) -> i64 { a + b }
fn add3(a: i64, b: i64, c: i64) -> i64 { a + b + c }
fn take2(a: &mut i64, b: i64) -> i64 { *a = 1; b }
fn take3(a: i64, b: &mut i64) -> i64 { *b = 1; a }
fn f2(a: i64, b: &mut i64) -> i64 { *b = a; a }
fn f3(a: &mut i64, b: i64) -> i64 { *a = b; b }
fn apply_sh(f: fn(&i64, &i64) -> i64, r: &mut i64) -> i64 { f(r, r) }
'''
C = {}
def add(n, s): C[n] = s
# IR-73 / R1
add('IR73_R1_ref_param_alias', 'fn g_two(a: &mut i64) -> i64 { two(a, a) }\nfn main(){ let mut z1=3; g_two(&mut z1); }\n')
add('IR73_T2_mut_and_reborrow', 'fn g(a: &mut i64) -> i64 { two(a, &mut *a) }\nfn main(){ let mut z1=3; g(&mut z1); }\n')
add('IR73_T4_local_reborrow_read', 'fn g(a: &mut i64) -> i64 { let r=&mut *a; take(r, *a) }\nfn main(){ let mut z1=3; g(&mut z1); }\n')
add('IR73_R3_take_a_read_a_allow', 'fn g(a: &mut i64) -> i64 { take(a, *a) }\nfn main(){ let mut z1=3; g(&mut z1); }\n')
add('IR73_R4_sh_a_a_allow', 'fn g(a: &mut i64) -> i64 { sh(a, a) }\nfn main(){ let mut z1=3; g(&mut z1); }\n')
add('IR73_P15_apply_sh_allow', 'fn main(){ let mut z1=3; apply_sh(sh, &mut z1); }\n')
# IR-74 / R2
add('IR74_C1_closure_agg_write', 'fn main(){ let mut z1=3; let mut w=WR{r:&mut z1}; let c=|d:i64|->i64{*w.r=7; d}; z1=5; c(0); }\n')
add('IR74_C2_closure_agg_read', 'fn main(){ let mut z1=3; let mut w=WR{r:&mut z1}; let c=|d:i64|->i64{let x=*w.r; x+d}; z1=5; c(0); }\n')
add('IR74_C12_env_same_root', 'fn main(){ let mut z1=3; let mut w=WR{r:&mut z1}; let c=|d:i64|->i64{z1=5; *w.r=7; d}; c(0); }\n')
add('IR74_C3_call_then_write_allow', 'fn main(){ let mut z1=3; let mut w=WR{r:&mut z1}; let c=|d:i64|->i64{*w.r=7; d}; c(0); z1=5; }\n')
# IR-75 / R3
add('IR75_F1_field_reassign_write_old', 'fn main(){ let mut z1=3; let mut z2=4; let mut w=WR{r:&mut z1}; w.r=&mut z2; z1=5; *w.r=7; }\n')
add('IR75_J4_nested_reassign_old', 'fn main(){ let mut z1=3; let mut z2=4; let mut o=O{w:WR{r:&mut z1}}; o.w.r=&mut z2; z1=5; *o.w.r=7; }\n')
add('IR75_H1_w_unused_allow', 'fn main(){ let mut z1=3; let mut z2=4; let mut w=WR{r:&mut z1}; w.r=&mut z2; z1=5; }\n')
add('IR75_H5_q_old_then_reassign_allow', 'fn main(){ let mut z1=3; let mut z2=4; let mut w=WR{r:&mut z1}; let q=&mut *w.r; w.r=&mut z2; *q=7; }\n')
# IR-76 / R4
add('IR76_L1_vec_pop_write_root', 'fn main(){ let mut z1=3; let mut v:Vec<&mut i64>=Vec::new(); v.push(&mut z1); let q=v.pop().unwrap(); z1=5; *q=7; }\n')
add('IR76_L5_two_pops', 'fn main(){ let mut z1=3; let mut z2=4; let mut v:Vec<&mut i64>=Vec::new(); v.push(&mut z1); v.push(&mut z2); let q=v.pop().unwrap(); let r=v.pop().unwrap(); z1=5; *r=7; }\n')
add('IR76_M2_remove_boundary_rust_reject', 'fn main(){ let mut z1=3; let mut z2=4; let mut v:Vec<&mut i64>=Vec::new(); v.push(&mut z1); v.push(&mut z2); let q=v.remove(0); z2=5; }\n')
add('IR76_L2_use_then_write_allow', 'fn main(){ let mut z1=3; let mut v:Vec<&mut i64>=Vec::new(); v.push(&mut z1); let q=v.pop().unwrap(); *q=7; z1=5; }\n')
# IR-77 / R5
add('IR77_P1_vec_wr_pop_write', 'fn main(){ let mut z1=3; let mut v:Vec<WR>=Vec::new(); v.push(WR{r:&mut z1}); let w=v.pop().unwrap(); z1=5; *w.r=7; }\n')
add('IR77_P5_vec_wr2_pop_write_z2', 'fn main(){ let mut z1=3; let mut z2=4; let mut v:Vec<WR2>=Vec::new(); v.push(WR2{r:&mut z1,s:&mut z2}); let w=v.pop().unwrap(); z2=5; *w.r=7; }\n')
add('IR77_pop_write_then_root_allow', 'fn main(){ let mut z1=3; let mut v:Vec<WR>=Vec::new(); v.push(WR{r:&mut z1}); let w=v.pop().unwrap(); *w.r=7; z1=5; }\n')
# R6
add('R6_G1_local_ref_reassign_allow', 'fn main(){ let mut z1=3; let mut z2=4; let mut r=&mut z1; let q=&mut *r; r=&mut z2; *q=7; }\n')
add('R6_G1b_reassign_write_z1_kept', 'fn main(){ let mut z1=3; let mut z2=4; let mut r=&mut z1; let q=&mut *r; r=&mut z2; z1=5; *q=7; }\n')
# R7
add('R7_T1_closure_last_use_then_ref_use_allow', 'fn main(){ let mut z1=3; let r=&mut z1; let mut c=|d:i64|->i64{*r=7; d}; c(0); *r=8; }\n')
add('R7_write_before_call_kept', 'fn main(){ let mut z1=3; let r=&mut z1; let mut c=|d:i64|->i64{*r=7; d}; z1=5; c(0); }\n')
# R8
add('R8_N1a_add2_q_then_z1_allow', 'fn main(){ let mut z1=3; let q=&mut z1; add2(*q, z1); }\n')
add('R8_N1h_add2_z1_q_kept', 'fn main(){ let mut z1=3; let q=&mut z1; add2(z1, *q); }\n')
# R9
add('R9_M1_f2_q_temp_mut_allow', 'fn main(){ let mut z1=3; let q=&mut z1; f2(*q, &mut z1); }\n')
add('R9_M1c_f3_mut_read_kept', 'fn main(){ let mut z1=3; f3(&mut z1, z1); }\n')
# R10
add('R10_N1_take_array_elem_read_reject', 'fn main(){ let mut a=[1i64,2i64]; take(&mut a[0], a[0]); }\n')
add('R10_A2_take_disjoint_fields_allow', 'struct S{a:i64,b:i64}\nfn main(){ let mut s=S{a:1,b:2}; take(&mut s.a, s.b); }\n')
# R11
add('R11_B1_binary_q_plus_z1_allow', 'fn main(){ let mut z1=3; let q=&mut z1; let r=*q + z1; }\n')
add('R11_B2_binary_z1_plus_q_kept', 'fn main(){ let mut z1=3; let q=&mut z1; let r=z1 + *q; }\n')
# R12
add('R12_D2_array_z1_q_reject', 'fn main(){ let mut z1=4; let q=&mut z1; let a=[z1, *q]; }\n')
add('R12_D1_array_q_z1_allow', 'fn main(){ let mut z1=4; let q=&mut z1; let a=[*q, z1]; }\n')
# R13
H13 = 'struct P13{a:i64,b:i64}\nimpl P13{ fn bump(&mut self,k:i64)->i64{ self.a+=k; self.a } fn bump2(&mut self,x:i64,y:i64)->i64{ self.a+=x+y; self.a } }\nfn h13(x:&mut P13)->i64{ x.a+=1; 0 }\n'
add('R13_T1_method_compound_self_allow', H13 + 'fn main(){ let mut p=P13{a:1,b:2}; let v=p.bump(p.b+1); }\n')
add('R13_T8_ref_receiver_orig_kept', H13 + 'fn main(){ let mut p=P13{a:1,b:2}; let r=&mut p; let v=r.bump(p.b+1); }\n')
# R14
H14 = 'struct P14{a:i64,b:i64}\nimpl P14{ fn bump(&mut self,k:i64)->i64{ self.a+=k; self.a } }\n'
add('R14_X3_shared_then_receiver_allow', H14 + 'fn main(){ let mut p=P14{a:1,b:2}; let r=&p; let v=p.bump(r.b); }\n')
add('R14_X4_shared_used_after_call_kept', H14 + 'fn main(){ let mut p=P14{a:1,b:2}; let r=&p; let v=p.bump(r.b); let x=r.a; }\n')
# R15
H15 = 'struct P15{a:i64,b:i64}\ntrait Tr15{ fn bumpT(&mut self,k:i64)->i64; fn addT(&mut self,o:&mut P15)->i64; }\nimpl Tr15 for P15{ fn bumpT(&mut self,k:i64)->i64{ self.a+=k; self.a } fn addT(&mut self,o:&mut P15)->i64{ self.a+=o.a; self.a } }\n'
add('R15_TR1_trait_compound_self_allow', H15 + 'fn main(){ let mut p=P15{a:1,b:2}; let v=p.bumpT(p.b+1); }\n')
add('R15_TR3_mut_shared_kept', H15 + 'fn main(){ let mut p=P15{a:1,b:2}; let r=&mut p; let v=p.bumpT(r.b); }\n')
# R16
H16 = 'struct P16{a:i64,b:i64}\nimpl P16{ fn bump(&mut self,k:i64)->i64{ self.a+=k; self.a } }\nstruct S16{a:P16,b:i64}\n'
add('R16_F_self_compound_allow', H16 + 'fn g16(s:&mut S16)->i64{ s.a.bump(s.a.b+1) }\nfn main(){ let mut s=S16{a:P16{a:1,b:2},b:3}; g16(&mut s); }\n')
add('R16_F_ref_local_field_orig_reject', H16 + 'fn main(){ let mut s=S16{a:P16{a:1,b:2},b:3}; let r=&mut s; let v=r.a.bump(s.b+1); }\n')
# R17
H17 = 'struct P17{a:i64,b:i64}\nimpl P17{ fn bump(&mut self,k:i64)->i64{ self.a+=k; self.a } fn add_mut(&mut self,o:&mut P17)->i64{ self.a+=o.a; self.a } }\nstruct S17{a:P17,b:P17}\n'
add('R17_N1_disjoint_mut_arg_allow', H17 + 'fn main(){ let mut s=S17{a:P17{a:1,b:2},b:P17{a:3,b:4}}; s.a.add_mut(&mut s.b); }\n')
add('R17_N2_same_field_mut_kept', H17 + 'fn main(){ let mut s=S17{a:P17{a:1,b:2},b:P17{a:3,b:4}}; s.a.add_mut(&mut s.a); }\n')
# R18
H18 = 'struct P18{a:i64,b:i64}\nimpl P18{ fn bump(&mut self,k:i64)->i64{ self.a+=k; self.a } }\nstruct S18{a:P18,b:i64}\n'
add('R18_H1_shared_reborrow_allow', H18 + 'fn g18(s:&mut S18)->i64{ let r:&S18=&*s; s.a.bump(r.b+1) }\nfn main(){ let mut s=S18{a:P18{a:1,b:2},b:3}; g18(&mut s); }\n')
add('R18_H5_shared_used_after_call_kept', H18 + 'fn main(){ let mut s=S18{a:P18{a:1,b:2},b:3}; let r:&S18=&s; let v=s.a.bump(r.b+1); let x=r.b; }\n')
# R19
add('R19_A5_assign_rhs_q_allow', 'fn main(){ let mut z1=3; let q=&mut z1; z1=*q; }\n')
add('R19_A8_assign_q_then_q_kept', 'fn main(){ let mut z1=3; let q=&mut z1; z1=*q; *q=7; }\n')
# R20
add('R20_G1_compound_rhs_q_allow', 'fn main(){ let mut z1=3; let q=&mut z1; z1 += *q; }\n')
add('R20_G7_compound_q_later_kept', 'fn main(){ let mut z1=3; let q=&mut z1; z1 += *q; *q=7; }\n')
# R21
H21 = 'struct P21{a:i64,b:i64}\nimpl P21{ fn bump(&mut self,k:i64)->i64{ self.a+=k; self.a } fn add_mut(&mut self,o:&mut P21)->i64{ self.a+=o.a; self.a } }\nstruct W21<\'a>{r:&\'a mut P21,s:&\'a mut P21}\n'
add('R21_S2_ref_field_method_allow', H21 + 'fn main(){ let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut w=W21{r:&mut p,s:&mut q}; w.r.bump(1); }\n')
add('R21_R2_orig_read_kept', H21 + 'fn main(){ let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut w=W21{r:&mut p,s:&mut q}; let v=w.r.bump(p.b+1); }\n')
add('R21_S6_residual_fp_rust_allow', H21 + 'fn main(){ let mut p=P21{a:1,b:2}; let mut q=P21{a:3,b:4}; let mut w=W21{r:&mut p,s:&mut q}; let v=w.r.b+p.b; }\n')
tmp = r'C:\Users\20823\AppData\Local\Temp\b8-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in C.items():
    p = os.path.join(D, n + '.rs'); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n:44s} rc={r.returncode} {','.join(codes) or '-'} {first[:50]}")
open(r'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-b8-r1-r21-rust-results.json', 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
