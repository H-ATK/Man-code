import os, subprocess, re, json
D = r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b7-r20-ir64-rust-cases'; os.makedirs(D, exist_ok=True)
H = "struct SV<'a> { v: Vec<&'a mut i64> }\n"
C = {}
C['IR64_F1_mut_vec_replace.rs'] = "fn f(v: &mut Vec<&mut i64>) { let q = &mut *v[0]; let nv: Vec<&mut i64> = Vec::new(); *v = nv; *q = 7; }\nfn main() { let mut z1 = 1; let mut v: Vec<&mut i64> = Vec::new(); v.push(&mut z1); f(&mut v); }\n"
C['IR64_F3_mut_sv_push.rs'] = "fn f(sv: &mut SV) { let mut y = 5; let q = &mut *sv.v[0]; sv.v.push(&mut y); *q = 7; }\nfn main() { let mut z1 = 1; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); f(&mut sv); }\n"
C['IR64_F4_mut_vec_push_deref.rs'] = "fn f(v: &mut Vec<&mut i64>) { let mut y = 5; let q = &mut *v[0]; v.push(&mut y); *q = 7; }\nfn main() { let mut z1 = 1; let mut v: Vec<&mut i64> = Vec::new(); v.push(&mut z1); f(&mut v); }\n"
C['IR64_G8_vec_set_deref.rs'] = "fn f(v: &mut Vec<&mut i64>) { let mut y = 5; let q = &mut *v[0]; v[0] = &mut y; *q = 7; }\nfn main() { let mut z1 = 1; let mut v: Vec<&mut i64> = Vec::new(); v.push(&mut z1); f(&mut v); }\n"
C['IR64_G4_shared_replace.rs'] = "fn f(v: &mut Vec<&mut i64>) { let s: &i64 = &v[0]; let nv: Vec<&mut i64> = Vec::new(); *v = nv; let t = *s; let _ = t; }\nfn main() { let mut z1 = 1; let mut v: Vec<&mut i64> = Vec::new(); v.push(&mut z1); f(&mut v); }\n"
C['IR64_G5_mut_sv_replace.rs'] = "fn f(sv: &mut SV) { let q = &mut *sv.v[0]; let mut y = 5; let mut nv: SV = SV{v:Vec::new()}; nv.v.push(&mut y); *sv = nv; *q = 7; }\nfn main() { let mut z1 = 1; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); f(&mut sv); }\n"
C['IR64_G6_dyn_param_push.rs'] = "fn f(v: &mut Vec<&mut i64>, idx: usize) { let mut y = 5; let q = &mut *v[idx]; v.push(&mut y); *q = 7; }\nfn main() { let mut z1 = 1; let mut v: Vec<&mut i64> = Vec::new(); v.push(&mut z1); f(&mut v, 0); }\n"
C['IR64_G7_dyn_field_push.rs'] = "fn f(sv: &mut SV, idx: usize) { let mut y = 5; let q = &mut *sv.v[idx]; sv.v.push(&mut y); *q = 7; }\nfn main() { let mut z1 = 1; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); f(&mut sv, 0); }\n"
C['IR64_G1_allow_param_rw.rs'] = "fn f(v: &mut Vec<&mut i64>) { let q = &mut *v[0]; *q = 7; let t = *q; let _ = t; }\nfn main() { let mut z1 = 1; let mut v: Vec<&mut i64> = Vec::new(); v.push(&mut z1); f(&mut v); }\n"
C['IR64_G2_allow_other_vec.rs'] = "fn f(sv: &mut SV, w: &mut Vec<&mut i64>) { let mut y = 5; let q = &mut *sv.v[0]; w.push(&mut y); *q = 7; }\nfn main() { let mut z1 = 1; let mut z2 = 2; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); let mut w: Vec<&mut i64> = Vec::new(); w.push(&mut z2); f(&mut sv, &mut w); }\n"
C['IR64_G3_allow_qdead_push.rs'] = "fn f(v: &mut Vec<&mut i64>) { let mut y = 5; let q = &mut *v[0]; v.push(&mut y); let _ = q; }\nfn main() { let mut z1 = 1; let mut v: Vec<&mut i64> = Vec::new(); v.push(&mut z1); f(&mut v); }\n"
C['IR64_H1_allow_reborrow_chain.rs'] = "fn main() { let mut z1 = 1; let mut v: Vec<&mut i64> = Vec::new(); v.push(&mut z1); let mut r: &mut Vec<&mut i64> = &mut v; let rr: &mut &mut Vec<&mut i64> = &mut r; let _ = rr; }\n"
C['IR64_H2_allow_push_param.rs'] = "fn f(r: &mut Vec<&mut i64>) { let mut y = 5; r.push(&mut y); }\nfn main() { let mut v: Vec<&mut i64> = Vec::new(); f(&mut v); }\n"
C['IR64_H3_allow_cond_ref.rs'] = "fn main() { let flag = true; let mut z1 = 1; let mut z2 = 2; let mut r: &mut i64 = &mut z1; if flag { r = &mut z2; } let q = &mut *r; *q = 7; }\n"
C['IR64_YL_allow_veclocal.rs'] = "fn main() { let mut z1 = 1; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); let q = &mut *sv.v[0]; *q = 7; let t = *q; let _ = t; }\n"
tmp = r'C:\Users\20823\AppData\Local\Temp\ir64-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in C.items():
    p = os.path.join(D, n); open(p, 'w', encoding='utf-8', newline='\n').write(H + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n[:-3] + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''; codes = sorted(set(re.findall(r'error\[(E\d+)\]', err))); first = next((l.strip() for l in err.splitlines() if l.startswith('error[')), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first}
    print(f"{n[:-3]:38s} rc={r.returncode} codes={','.join(codes) or '-'} {first[:70]}")
open(r'C:\Users\20823\Desktop\Man语言开发\docs\l9.5\verify-b7-r20-ir64-rust-results.json', 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust=', len(out))
