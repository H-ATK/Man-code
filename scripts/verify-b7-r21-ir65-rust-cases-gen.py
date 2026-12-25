import os, subprocess, re, json
D = r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b7-r21-ir65-rust-cases'; os.makedirs(D, exist_ok=True)
H = "struct Inner<'a> { v: Vec<&'a mut i64>, x: i64 }\nstruct Outer<'a> { i: Inner<'a> }\nstruct SV<'a> { v: Vec<&'a mut i64> }\n"
C = {}
C['IR65_N3_nested_vec_replace.rs'] = "fn f<'a>(o: &mut Outer<'a>) { let q = &mut *o.i.v[0]; let nv: Vec<&'a mut i64> = Vec::new(); o.i.v = nv; *q = 7; }\nfn main() { let mut z1 = 1; let mut o: Outer = Outer{i:Inner{v:Vec::new(),x:0}}; o.i.v.push(&mut z1); f(&mut o); }\n"
C['IR65_M1_inner_struct_replace.rs'] = "fn f<'a>(o: &mut Outer<'a>) { let q = &mut *o.i.v[0]; let nv: Vec<&'a mut i64> = Vec::new(); o.i = Inner{v:nv, x:1}; *q = 7; }\nfn main() { let mut z1 = 1; let mut o: Outer = Outer{i:Inner{v:Vec::new(),x:0}}; o.i.v.push(&mut z1); f(&mut o); }\n"
C['IR65_M4_outer_struct_replace.rs'] = "fn f<'a>(o: &mut Outer<'a>) { let q = &mut *o.i.v[0]; let nv: Vec<&'a mut i64> = Vec::new(); *o = Outer{i:Inner{v:nv, x:1}}; *q = 7; }\nfn main() { let mut z1 = 1; let mut o: Outer = Outer{i:Inner{v:Vec::new(),x:0}}; o.i.v.push(&mut z1); f(&mut o); }\n"
C['IR65_M3_nested_elem_slot_write.rs'] = "fn f<'a>(o: &mut Outer<'a>, y: &'a mut i64) { let q = &mut *o.i.v[0]; o.i.v[0] = y; *q = 7; }\nfn main() { let mut z1 = 1; let mut y = 5; let mut o: Outer = Outer{i:Inner{v:Vec::new(),x:0}}; o.i.v.push(&mut z1); f(&mut o, &mut y); }\n"
C['IR65_N2_direct_q_replace.rs'] = "fn f<'a>(o: &mut Outer<'a>) { let q = &mut *o.i.v[0]; let nv: Vec<&'a mut i64> = Vec::new(); o.i.v = nv; *q = 7; }\nfn main() { let mut z1 = 1; let mut o: Outer = Outer{i:Inner{v:Vec::new(),x:0}}; o.i.v.push(&mut z1); f(&mut o); }\n"
C['IR65_N5_vec_pop.rs'] = "fn f<'a>(o: &mut Outer<'a>) { let q = &mut *o.i.v[0]; o.i.v.pop(); *q = 7; }\nfn main() { let mut z1 = 1; let mut o: Outer = Outer{i:Inner{v:Vec::new(),x:0}}; o.i.v.push(&mut z1); f(&mut o); }\n"
C['IR65_N6_dyn_index_replace.rs'] = "fn f<'a>(o: &mut Outer<'a>, idx: usize) { let q = &mut *o.i.v[idx]; let nv: Vec<&'a mut i64> = Vec::new(); o.i.v = nv; *q = 7; }\nfn main() { let mut z1 = 1; let mut o: Outer = Outer{i:Inner{v:Vec::new(),x:0}}; o.i.v.push(&mut z1); f(&mut o, 0); }\n"
C['IR65_N7_mut_sv_whole_replace.rs'] = "fn f<'a>(sv: &mut SV<'a>) { let q = &mut *sv.v[0]; let nv: Vec<&'a mut i64> = Vec::new(); *sv = SV{v:nv}; *q = 7; }\nfn main() { let mut z1 = 1; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); f(&mut sv); }\n"
C['IR65_M5_allow_read_len.rs'] = "fn f<'a>(o: &mut Outer<'a>) { let q = &mut *o.i.v[0]; let n = o.i.v.len(); *q = 7; let _ = n; }\nfn main() { let mut z1 = 1; let mut o: Outer = Outer{i:Inner{v:Vec::new(),x:0}}; o.i.v.push(&mut z1); f(&mut o); }\n"
C['IR65_M7_allow_qdead_replace.rs'] = "fn f<'a>(o: &mut Outer<'a>) { let q = &mut *o.i.v[0]; let nv: Vec<&'a mut i64> = Vec::new(); o.i.v = nv; let _ = q; }\nfn main() { let mut z1 = 1; let mut o: Outer = Outer{i:Inner{v:Vec::new(),x:0}}; o.i.v.push(&mut z1); f(&mut o); }\n"
C['IR65_M10_allow_scalar_field_write.rs'] = "fn f<'a>(o: &mut Outer<'a>) { let q = &mut *o.i.v[0]; o.i.x = 9; *q = 7; }\nfn main() { let mut z1 = 1; let mut o: Outer = Outer{i:Inner{v:Vec::new(),x:0}}; o.i.v.push(&mut z1); f(&mut o); }\n"
C['IR65_M11_allow_qdead_inner_replace.rs'] = "fn f<'a>(o: &mut Outer<'a>) { let q = &mut *o.i.v[0]; let nv: Vec<&'a mut i64> = Vec::new(); o.i = Inner{v:nv, x:1}; let _ = q; }\nfn main() { let mut z1 = 1; let mut o: Outer = Outer{i:Inner{v:Vec::new(),x:0}}; o.i.v.push(&mut z1); f(&mut o); }\n"
tmp = r'C:\Users\20823\AppData\Local\Temp\ir65-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in C.items():
    p = os.path.join(D, n); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n[:-3] + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if 'error' in l), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first[:180]}
    print(f"{n[:-3]:36s} rc={r.returncode} codes={','.join(codes) or '-'} {first[:70]}")
open(r'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-b7-r21-ir65-rust-results.json', 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out), 'rej=', sum(1 for v in out.values() if v['rc'] != 0), 'allow=', sum(1 for v in out.values() if v['rc'] == 0))
