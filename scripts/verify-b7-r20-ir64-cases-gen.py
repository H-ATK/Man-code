import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b7-r20-ir64-cases'); os.makedirs(D, exist_ok=True)
HEAD = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct SV { v: Vec<&mut i64> }
'''
C = {}
# IR-64 rejects
C['IR64_F1_mut_vec_replace'] = ('reject', 'F1: &mut Vec param; q via vec_get; *v=nv (replace) -> dangling; R19 allow -> R20 reject', '''fn f(v: &mut Vec<&mut i64>) i64 {
    let q: &mut i64 = &mut *vec_get(v, 0usize)
    let nv: Vec<&mut i64> = vec_new()
    *v = nv
    *q = 7i64
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    let a: i64 = f(&mut v)
    return 0
}
''')
C['IR64_F3_mut_sv_push'] = ('reject', 'F3: &mut SV param; q=&mut *sv.v[0]; vec_push(sv.v,..) -> dangling; R19 allow -> R20 reject', '''fn f(sv: &mut SV) i64 {
    let mut y: i64 = 5i64
    let q: &mut i64 = &mut *sv.v[0]
    vec_push(sv.v, &mut y)
    *q = 7i64
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let a: i64 = f(&mut sv)
    return 0
}
''')
C['IR64_F4_mut_vec_push_deref'] = ('reject', 'F4: &mut Vec param; q; vec_push(*v,..) -> realloc/dangling; R19 allow -> R20 reject', '''fn f(v: &mut Vec<&mut i64>) i64 {
    let mut y: i64 = 5i64
    let q: &mut i64 = &mut *vec_get(v, 0usize)
    vec_push(*v, &mut y)
    *q = 7i64
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    let a: i64 = f(&mut v)
    return 0
}
''')
C['IR64_G8_vec_set_deref'] = ('reject', 'G8: &mut Vec param; q; vec_set(*v,0,..) while q live; R19 allow -> R20 reject', '''fn f(v: &mut Vec<&mut i64>) i64 {
    let mut y: i64 = 5i64
    let q: &mut i64 = &mut *vec_get(v, 0usize)
    vec_set(*v, 0usize, &mut y)
    *q = 7i64
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    let a: i64 = f(&mut v)
    return 0
}
''')
C['IR64_G4_shared_replace'] = ('reject', 'G4: &mut Vec param; shared &*vec_get(v,0); *v=nv -> dangling; R19 allow -> R20 reject', '''fn f(v: &mut Vec<&mut i64>) i64 {
    let s: &i64 = &*vec_get(v, 0usize)
    let nv: Vec<&mut i64> = vec_new()
    *v = nv
    let t: i64 = *s
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    let a: i64 = f(&mut v)
    return 0
}
''')
C['IR64_G5_mut_sv_replace'] = ('reject', 'G5: &mut SV param; q; *sv=SV(nv) while q live (R19 already reject; keep)', '''fn f(sv: &mut SV) i64 {
    let q: &mut i64 = &mut *sv.v[0]
    let mut y: i64 = 5i64
    let mut nv = SV(vec_new())
    vec_push(nv.v, &mut y)
    *sv = nv
    *q = 7i64
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let a: i64 = f(&mut sv)
    return 0
}
''')
C['IR64_G6_dyn_param_push'] = ('reject', 'G6: &mut Vec param with dynamic idx; vec_get(v,idx); push(*v) -> realloc; R19 allow -> R20 reject', '''fn f(v: &mut Vec<&mut i64>, idx: usize) i64 {
    let mut y: i64 = 5i64
    let q: &mut i64 = &mut *vec_get(v, idx)
    vec_push(*v, &mut y)
    *q = 7i64
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    let idx: usize = 0usize
    let a: i64 = f(&mut v, idx)
    return 0
}
''')
C['IR64_G7_dyn_field_push'] = ('reject', 'G7: &mut SV param with dynamic idx; &mut *sv.v[idx]; vec_push(sv.v,..); R19 allow -> R20 reject', '''fn f(sv: &mut SV, idx: usize) i64 {
    let mut y: i64 = 5i64
    let q: &mut i64 = &mut *sv.v[idx]
    vec_push(sv.v, &mut y)
    *q = 7i64
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let idx: usize = 0usize
    let a: i64 = f(&mut sv, idx)
    return 0
}
''')
# IR-64 allows
C['IR64_G1_allow_param_rw'] = ('allow', 'G1: &mut Vec param q normal read/write (allow)', '''fn f(v: &mut Vec<&mut i64>) i64 {
    let q: &mut i64 = &mut *vec_get(v, 0usize)
    *q = 7i64
    let t: i64 = *q
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    let a: i64 = f(&mut v)
    return 0
}
''')
C['IR64_G2_allow_other_vec'] = ('allow', 'G2: &mut SV param q; mutate other Vec w (allow)', '''fn f(sv: &mut SV, w: &mut Vec<&mut i64>) i64 {
    let mut y: i64 = 5i64
    let q: &mut i64 = &mut *sv.v[0]
    vec_push(w, &mut y)
    *q = 7i64
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut z2: i64 = 2i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let mut w: Vec<&mut i64> = vec_new()
    vec_push(w, &mut z2)
    let a: i64 = f(&mut sv, &mut w)
    return 0
}
''')
C['IR64_G3_allow_qdead_push'] = ('allow', 'G3: &mut Vec param q unused after; direct vec_push (NLL allow)', '''fn f(v: &mut Vec<&mut i64>) i64 {
    let mut y: i64 = 5i64
    let q: &mut i64 = &mut *vec_get(v, 0usize)
    vec_push(*v, &mut y)
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    let a: i64 = f(&mut v)
    return 0
}
''')
C['IR64_H1_allow_reborrow_chain'] = ('allow', 'H1: rr=&mut r reborrow chain (allow; no false positive)', '''fn main() i64 {
    let mut z1: i64 = 1i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    let r: &mut Vec<&mut i64> = &mut v
    let rr: &mut &mut Vec<&mut i64> = &mut r
    return 0
}
''')
C['IR64_H2_allow_push_param'] = ('allow', 'H2: &mut Vec param vec_push(r,..) with no element q (allow)', '''fn f(r: &mut Vec<&mut i64>) i64 {
    let mut y: i64 = 5i64
    vec_push(r, &mut y)
    return 0
}
fn main() i64 {
    let mut v: Vec<&mut i64> = vec_new()
    let a: i64 = f(&mut v)
    return 0
}
''')
C['IR64_H3_allow_cond_ref'] = ('allow', 'H3: conditional ref r + *q only write (allow)', '''fn main() i64 {
    let mut flag: bool = true
    let mut z1: i64 = 1i64
    let mut z2: i64 = 2i64
    let mut r: &mut i64 = &mut z1
    if flag { r = &mut z2 }
    let q: &mut i64 = &mut *r
    *q = 7i64
    return 0
}
''')
C['IR64_YL_allow_veclocal'] = ('allow', 'YL: local Vec vec_get q normal read/write (allow; R18/R19/R20)', '''fn main() i64 {
    let mut z1: i64 = 1i64
    let mut sv = SV(vec_new())
    vec_push(sv.v, &mut z1)
    let q: &mut i64 = &mut *vec_get(sv.v, 0usize)
    *q = 7i64
    let t: i64 = *q
    return 0
}
''')
meta = []
for n, (kind, role, src) in C.items():
    open(os.path.join(D, n + '.man'), 'w', encoding='utf-8', newline='\n').write(HEAD + src)
    meta.append({'name': n, 'kind': kind, 'role': role})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'IR-64 cases')
