import os, json, subprocess, re
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b7-r19-ir63-cases'); os.makedirs(D, exist_ok=True)
HEAD = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct SV { v: Vec<&mut i64> }
'''
dynpre = '''    let mut z1: i64 = 1i64
    let mut z2: i64 = 2i64
    let mut flag: bool = true
    let mut idx: usize = 0usize
    if flag { idx = 1usize }
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    vec_push(sv.v, &mut z2)
    let q: &mut i64 = &mut *vec_get(sv.v, idx)
'''
C = {}
C['YA_dyn_replace_while_q'] = ('reject', 'IR-63/R19 YA: dynamic idx q; sv.v=nv (replace frees buffer -> dangling)', 'fn main() i64 {\n' + dynpre + '''    let mut nv: Vec<&mut i64> = vec_new()
    sv.v = nv
    *q = 7i64
    return 0
}
''')
C['YB_dyn_push_while_q'] = ('reject', 'IR-63/R19 YB: dynamic idx q; vec_push (realloc -> dangling)', 'fn main() i64 {\n' + dynpre + '''    let mut z3: i64 = 5i64
    vec_push(sv.v, &mut z3)
    *q = 7i64
    return 0
}
''')
C['YC_dyn_root_write_z2'] = ('reject', 'IR-63/R19 YC: dynamic idx (0/1) q; z2=6 (q may point z2)', 'fn main() i64 {\n' + dynpre + '''    z2 = 6i64
    *q = 7i64
    return 0
}
''')
C['YD_const_idx0_write_z2_allow'] = ('allow', 'IR-63/R19 YD: idx constant 0; z2=6 is safe sequential write (Man push-after-root-write semantics; not rejected)', '''fn main() i64 {
    let mut z1: i64 = 1i64
    let mut z2: i64 = 2i64
    let idx: usize = 0usize
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    vec_push(sv.v, &mut z2)
    let q: &mut i64 = &mut *vec_get(sv.v, idx)
    z2 = 6i64
    *q = 7i64
    return 0
}
''')
C['YL_dyn_normal_rw_allow'] = ('allow', 'IR-63/R19 YL: dynamic q normal read/write *q=7; *q', 'fn main() i64 {\n' + dynpre + '''    *q = 7i64
    let t: i64 = *q
    return 0
}
''')
C['YM_dyn_other_vec_allow'] = ('allow', 'IR-63/R19 YM: dynamic q; mutate other Vec', 'fn main() i64 {\n' + dynpre + '''    let mut z3: i64 = 5i64
    let mut v2: Vec<&mut i64> = vec_new()
    vec_push(v2, &mut z3)
    *q = 7i64
    return 0
}
''')
C['YN_dyn_q_unused_push_allow'] = ('allow', 'IR-63/R19 YN: dynamic q unused after; direct vec_push (NLL)', 'fn main() i64 {\n' + dynpre + '''    let mut z3: i64 = 5i64
    vec_push(sv.v, &mut z3)
    return 0
}
''')
meta = []
for n, (kind, role, src) in C.items():
    open(os.path.join(D, n + '.man'), 'w', encoding='utf-8', newline='\n').write(HEAD + src)
    meta.append({'name': n, 'kind': kind, 'role': role})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'IR-63 cases')
# Rust controls
RD = os.path.join(R, 'scripts', 'verify-b7-r19-ir63-rust-cases'); os.makedirs(RD, exist_ok=True)
RH = "struct SV<'a> { v: Vec<&'a mut i64> }\n"
pre = "let mut z1: i64 = 1; let mut z2: i64 = 2; let flag: bool = true; let mut idx: usize = 0; if flag { idx = 1; } let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); sv.v.push(&mut z2); let q = &mut *sv.v[idx]; "
RC = {
 'YA_dyn_replace_while_q.rs': "fn main() { " + pre + "let nv: Vec<&mut i64> = Vec::new(); sv.v = nv; *q = 7; }\n",
 'YB_dyn_push_while_q.rs': "fn main() { " + pre + "let mut z3: i64 = 5; sv.v.push(&mut z3); *q = 7; }\n",
 'YC_dyn_root_write_z2.rs': "fn main() { " + pre + "z2 = 6; *q = 7; }\n",
 'YD_const_idx0_write_z2_allow_manonly.rs': "fn main() { let mut z1: i64 = 1; let mut z2: i64 = 2; let idx: usize = 0; let mut sv: SV = SV{v:Vec::new()}; sv.v.push(&mut z1); sv.v.push(&mut z2); let q = &mut *sv.v[idx]; z2 = 6; *q = 7; }\n",
 'YL_dyn_normal_rw_allow.rs': "fn main() { " + pre + "*q = 7; let t = *q; let _ = t; }\n",
 'YM_dyn_other_vec_allow.rs': "fn main() { " + pre + "let mut z3: i64 = 5; let mut v2: Vec<&mut i64> = Vec::new(); v2.push(&mut z3); *q = 7; }\n",
 'YN_dyn_q_unused_push_allow.rs': "fn main() { " + pre + "let mut z3: i64 = 5; sv.v.push(&mut z3); }\n",
}
tmp = r'C:\Users\20823\AppData\Local\Temp\ir63-rust-build'; os.makedirs(tmp, exist_ok=True)
out = {}
for n, src in RC.items():
    p = os.path.join(RD, n); open(p, 'w', encoding='utf-8', newline='\n').write(RH + src)
    r = subprocess.run(['rustc', '--edition', '2021', '-o', os.path.join(tmp, n[:-3] + '.exe'), p], capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
    err = r.stderr or ''
    codes = sorted(set(re.findall(r'error\[(E\d+)\]', err)))
    first = next((l.strip() for l in err.splitlines() if l.startswith('error[')), '')
    out[n] = {'rc': r.returncode, 'codes': codes, 'first_error': first}
    print(f"{n[:-3]:42s} rc={r.returncode} codes={','.join(codes) or '-'} {first[:75]}")
open(os.path.join(R, 'docs', 'l9.5', 'verify-b7-r19-rust-results.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('rust results=', len(out))
