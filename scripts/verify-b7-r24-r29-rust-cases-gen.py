import os, subprocess, re, json
D = r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b7-r24-r29-rust-cases'; os.makedirs(D, exist_ok=True)
H = '''struct WR<'a> { r: &'a mut i64 }
struct WRV<'a> { v: Vec<&'a mut i64> }
struct O<'a> { w: WR<'a> }
struct O2<'a> { w: WRV<'a> }
enum EW<'a> { A(WR<'a>), B(WR<'a>) }
enum EW3<'a> { A(WRV<'a>), B(WRV<'a>) }
fn two(a: &mut i64, b: &mut i64) -> i64 { *a = 1; *b = 2; 0 }
fn take(a: &mut i64, b: i64) -> i64 { *a = 1; b }
fn sh(a: &i64, b: &i64) -> i64 { *a + *b }
fn read2(a: &i64, b: i64, c: &i64) -> i64 { *a + b + *c }
fn fsh(a: &i64, b: i64) -> i64 { *a + b }
fn fshm(a: &mut i64, b: i64) -> i64 { *a = 1; b }
fn apply_sh(f: fn(&i64, &i64) -> i64, r: &mut i64) -> i64 { f(r, r) }
'''
C = {}
C['R24_S6_struct_move_root_write.rs'] = "fn main() { let mut z1=3; let e=EW::A(WR{r:&mut z1}); let w=match e { EW::A(w)=>w, EW::B(w)=>w }; let o=O{w}; z1=5; *o.w.r=7; }\n"
C['R24_S6d_tuple_root_write.rs'] = "fn main() { let mut z1=3; let e=EW::A(WR{r:&mut z1}); let w=match e { EW::A(w)=>w, EW::B(w)=>w }; let t=(w,1i64); z1=5; *t.0.r=7; }\n"
C['R24_S3b_nested_wrv_push_while_q.rs'] = "fn main() { let mut z1=3; let mut z2=4; let mut v:Vec<&mut i64>=Vec::new(); v.push(&mut z1); v.push(&mut z2); let e=EW3::A(WRV{v}); let mut w=match e { EW3::A(w)=>w, EW3::B(w)=>w }; let q=&mut *w.v[0]; let mut y=5; w.v.push(&mut y); *q=7; }\n"
C['R24_S6g_write_then_root_allow.rs'] = "fn main() { let mut z1=3; let e=EW::A(WR{r:&mut z1}); let w=match e { EW::A(w)=>w, EW::B(w)=>w }; let o=O{w}; *o.w.r=7; z1=5; }\n"
C['R25_Q1_vecget_sibling_root_write.rs'] = "fn main() { let mut z1=3; let mut z2=4; let mut v:Vec<&mut i64>=Vec::new(); v.push(&mut z1); v.push(&mut z2); let e=EW3::A(WRV{v}); let mut w=match e { EW3::A(w)=>w, EW3::B(w)=>w }; let q=&mut *w.v[1]; z1=5; *q=7; }\n"
C['R25_Q6_q_then_root_allow.rs'] = "fn main() { let mut z1=3; let mut z2=4; let mut v:Vec<&mut i64>=Vec::new(); v.push(&mut z1); v.push(&mut z2); let e=EW3::A(WRV{v}); let mut w=match e { EW3::A(w)=>w, EW3::B(w)=>w }; let q=&mut *w.v[1]; *q=7; z1=5; }\n"
C['R26_C1_vec_of_vec_push.rs'] = "fn main() { let mut z1=3; let mut v:Vec<&mut i64>=Vec::new(); v.push(&mut z1); let mut p:Vec<Vec<&mut i64>>=Vec::new(); p.push(v); z1=5; let v2:Vec<&mut i64>=Vec::new(); p.push(v2); }\n"
C['R26_C3_vec_of_wrv_push.rs'] = "fn main() { let mut z1=3; let mut v:Vec<&mut i64>=Vec::new(); v.push(&mut z1); let mut p:Vec<WRV>=Vec::new(); p.push(WRV{v}); z1=5; let v2:Vec<&mut i64>=Vec::new(); p.push(WRV{v:v2}); }\n"
C['R26_A2_p_unused_allow.rs'] = "fn main() { let mut z1=3; let mut v:Vec<&mut i64>=Vec::new(); v.push(&mut z1); let mut p:Vec<Vec<&mut i64>>=Vec::new(); p.push(v); z1=5; }\n"
C['R26_C4_vec_wr_push.rs'] = "fn main() { let mut z1=3; let mut z2=4; let mut p:Vec<WR>=Vec::new(); p.push(WR{r:&mut z1}); z1=5; p.push(WR{r:&mut z2}); }\n"
C['R27_G1_two_same_root.rs'] = "fn main() { let mut z1=3; two(&mut z1,&mut z1); }\n"
C['R27_G5_mut_and_read.rs'] = "fn main() { let mut z1=3; take(&mut z1,z1); }\n"
C['R27_G4_two_distinct_allow.rs'] = "fn main() { let mut z1=3; let mut z2=4; two(&mut z1,&mut z2); }\n"
C['R27_read2_shared_reborrow_allow.rs'] = "fn main() { let mut z1=3; let r=&mut z1; read2(r,1,r); }\n"
C['R27_H6_array_elems_rust_allow.rs'] = "fn main() { let mut a=[1i64,2i64]; two(&mut a[0],&mut a[1]); }\n"
C['R27_H9_array_elem_read_rust_reject.rs'] = "fn main() { let mut a=[1i64,2i64]; take(&mut a[0],a[0]); }\n"
C['R28_N1_closure_write_before_call.rs'] = "fn main() { let mut z1=3; let r=&mut z1; let mut c=|d:i64|->i64{*r=7; d}; z1=5; let a=c(0); let _=a; }\n"
C['R28_N2_env_two_mut_same_root.rs'] = "fn main() { let mut z1=3; let r=&mut z1; let mut c=|d:i64|->i64{z1=5; *r=7; d}; let a=c(0); let _=a; }\n"
C['R28_N5_closure_unused_allow.rs'] = "fn main() { let mut z1=3; let r=&mut z1; let c=|d:i64|->i64{*r=7; d}; z1=5; }\n"
C['R28_N6b_shared_read_write_kept.rs'] = "fn main() { let mut z1=3; let rs=&z1; let mut c=|d:i64|->i64{let t=*rs; z1=5; t+d}; let a=c(0); let _=a; }\n"
C['R28_N7b_direct_capture_write_kept.rs'] = "fn main() { let mut z1=3; let mut c=|d:i64|->i64{z1=5; d}; z1=7; let a=c(0); let _=a; }\n"
C['R28_N8_direct_capture_call_then_write_allow.rs'] = "fn main() { let mut z1=3; let mut c=|d:i64|->i64{z1=5; d}; let a=c(0); z1=7; let _=a; }\n"
C['R28_N13_two_closures_same_mut.rs'] = "fn main() { let mut z1=3; let r=&mut z1; let mut c1=|d:i64|->i64{*r=7; d}; let mut c2=|d:i64|->i64{*r=8; d}; c1(0); c2(0); }\n"
C['R29_P1_fnptr_shared_twice_allow.rs'] = "fn main() { let f: fn(&i64,&i64)->i64 = sh; let mut z1=3; let r=&mut z1; f(r,r); }\n"
C['R29_P3_closure_shared_twice_allow.rs'] = "fn main() { let g=|a:&i64,b:&i64|->i64{*a+*b}; let mut z1=3; let r=&mut z1; g(r,r); }\n"
C['R29_P2_fnptr_mut_same_root.rs'] = "fn main() { let f: fn(&mut i64,&mut i64)->i64 = two; let mut z1=3; f(&mut z1,&mut z1); }\n"
C['R29_P5_fnptr_mut_read.rs'] = "fn main() { let f: fn(&mut i64,i64)->i64 = fshm; let mut z1=3; f(&mut z1,z1); }\n"
C['R29_P15_apply_sh_allow.rs'] = "fn main() { let mut z1=3; apply_sh(sh,&mut z1); }\n"
C['R29_P12_shared_closure_twice_allow.rs'] = "fn main() { let g=|a:&i64,b:&i64|->i64{*a+*b}; let mut z1=3; let rs=&z1; g(rs,rs); }\n"
C['R29_R1_ref_param_alias_rust_reject.rs'] = "fn g_two(a: &mut i64) -> i64 { two(a, a) }\nfn main() { let mut z1=3; g_two(&mut z1); }\n"
C['R29_P16_apply_mut_rust_reject.rs'] = "fn apply_mut(f: fn(&mut i64, &mut i64) -> i64, a: &mut i64) -> i64 { f(a, a) }\nfn main() { let mut z1=3; apply_mut(two,&mut z1); }\n"
tmp = r'C:\Users\20823\AppData\Local\Temp\ir68-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in C.items():
    p = os.path.join(D, n); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n[:-3] + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:170]}
    print(f"{n[:-3]:42s} rc={r.returncode} {','.join(codes) or '-'} {first[:60]}")
open(r'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-b7-r24-r29-rust-results.json', 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
