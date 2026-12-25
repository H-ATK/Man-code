import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b7-r21-ir65-cases'); os.makedirs(D, exist_ok=True)
HEAD = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Inner { v: Vec<&mut i64>, x: i64 }
struct Outer { i: Inner }
struct SV { v: Vec<&mut i64> }
'''
C = {}
# new rejects (R20 allow -> R21 reject)
C['IR65_N3_nested_vec_replace'] = ('reject', 'N3: &mut Outer param; q=&mut *vec_get(o.i.v,0); o.i.v=nv -> dangling; R20 allow -> R21 reject', '''fn f(o: &mut Outer) i64 {
    let q: &mut i64 = &mut *vec_get(o.i.v, 0usize)
    let nv: Vec<&mut i64> = vec_new()
    o.i.v = nv
    *q = 7i64
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut o = Outer(Inner(vec_new(), 0i64))
    vec_push(o.i.v, &mut z1)
    let a: i64 = f(&mut o)
    return 0
}
''')
C['IR65_M1_inner_struct_replace'] = ('reject', 'M1: &mut Outer; q; o.i=Inner(nv,1) -> drops inner Vec; R20 allow -> R21 reject', '''fn f(o: &mut Outer) i64 {
    let q: &mut i64 = &mut *vec_get(o.i.v, 0usize)
    let mut nv: Vec<&mut i64> = vec_new()
    o.i = Inner(nv, 1i64)
    *q = 7i64
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut o = Outer(Inner(vec_new(), 0i64))
    vec_push(o.i.v, &mut z1)
    let a: i64 = f(&mut o)
    return 0
}
''')
C['IR65_M4_outer_struct_replace'] = ('reject', 'M4: &mut Outer; q; *o=Outer(Inner(nv,1)) -> whole replace; R20 allow -> R21 reject', '''fn f(o: &mut Outer) i64 {
    let q: &mut i64 = &mut *vec_get(o.i.v, 0usize)
    let mut nv: Vec<&mut i64> = vec_new()
    *o = Outer(Inner(nv, 1i64))
    *q = 7i64
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut o = Outer(Inner(vec_new(), 0i64))
    vec_push(o.i.v, &mut z1)
    let a: i64 = f(&mut o)
    return 0
}
''')
C['IR65_M3_nested_elem_slot_write'] = ('reject', 'M3: &mut Outer; q; o.i.v[0]=&mut y -> element slot write; R20 allow -> R21 reject', '''fn f(o: &mut Outer) i64 {
    let mut y: i64 = 5i64
    let q: &mut i64 = &mut *vec_get(o.i.v, 0usize)
    o.i.v[0] = &mut y
    *q = 7i64
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut o = Outer(Inner(vec_new(), 0i64))
    vec_push(o.i.v, &mut z1)
    let a: i64 = f(&mut o)
    return 0
}
''')
# kept rejects
C['IR65_N2_direct_q_replace'] = ('reject', 'N2 (kept): direct q=&mut *o.i.v[0]; o.i.v=nv; R20/R21 reject', '''fn f(o: &mut Outer) i64 {
    let q: &mut i64 = &mut *o.i.v[0]
    let nv: Vec<&mut i64> = vec_new()
    o.i.v = nv
    *q = 7i64
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut o = Outer(Inner(vec_new(), 0i64))
    vec_push(o.i.v, &mut z1)
    let a: i64 = f(&mut o)
    return 0
}
''')
C['IR65_N5_vec_pop'] = ('reject', 'N5 (kept): q on o.i.v element; vec_pop(o.i.v) -> container mutation; R20/R21 reject', '''fn f(o: &mut Outer) i64 {
    let q: &mut i64 = &mut *vec_get(o.i.v, 0usize)
    let p: &mut i64 = vec_pop(o.i.v)
    *q = 7i64
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut o = Outer(Inner(vec_new(), 0i64))
    vec_push(o.i.v, &mut z1)
    let a: i64 = f(&mut o)
    return 0
}
''')
C['IR65_N6_dyn_index_replace'] = ('reject', 'N6 (kept): dynamic idx q; o.i.v=nv; R20/R21 reject', '''fn f(o: &mut Outer, idx: usize) i64 {
    let q: &mut i64 = &mut *vec_get(o.i.v, idx)
    let nv: Vec<&mut i64> = vec_new()
    o.i.v = nv
    *q = 7i64
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut o = Outer(Inner(vec_new(), 0i64))
    vec_push(o.i.v, &mut z1)
    let a: i64 = f(&mut o, 0usize)
    return 0
}
''')
C['IR65_N7_mut_sv_whole_replace'] = ('reject', 'N7 (kept): &mut SV; q; *sv=SV(nv); R20/R21 reject', '''fn f(sv: &mut SV) i64 {
    let q: &mut i64 = &mut *vec_get(sv.v, 0usize)
    let mut nv = SV(vec_new())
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
# allows
C['IR65_M5_allow_read_len'] = ('allow', 'M5 allow: read vec_len(o.i.v) while q live', '''fn f(o: &mut Outer) i64 {
    let q: &mut i64 = &mut *vec_get(o.i.v, 0usize)
    let n: usize = vec_len(o.i.v)
    *q = 7i64
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut o = Outer(Inner(vec_new(), 0i64))
    vec_push(o.i.v, &mut z1)
    let a: i64 = f(&mut o)
    return 0
}
''')
C['IR65_M7_allow_qdead_replace'] = ('allow', 'M7 allow: q unused after; o.i.v=nv (NLL)', '''fn f(o: &mut Outer) i64 {
    let q: &mut i64 = &mut *vec_get(o.i.v, 0usize)
    let nv: Vec<&mut i64> = vec_new()
    o.i.v = nv
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut o = Outer(Inner(vec_new(), 0i64))
    vec_push(o.i.v, &mut z1)
    let a: i64 = f(&mut o)
    return 0
}
''')
C['IR65_M10_allow_scalar_field_write'] = ('allow', 'M10 allow: write unrelated scalar o.i.x while q live', '''fn f(o: &mut Outer) i64 {
    let q: &mut i64 = &mut *vec_get(o.i.v, 0usize)
    o.i.x = 9i64
    *q = 7i64
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut o = Outer(Inner(vec_new(), 0i64))
    vec_push(o.i.v, &mut z1)
    let a: i64 = f(&mut o)
    return 0
}
''')
C['IR65_M11_allow_qdead_inner_replace'] = ('allow', 'M11 allow: q unused; o.i=Inner(nv,1) (NLL)', '''fn f(o: &mut Outer) i64 {
    let q: &mut i64 = &mut *vec_get(o.i.v, 0usize)
    let mut nv: Vec<&mut i64> = vec_new()
    o.i = Inner(nv, 1i64)
    return 0
}
fn main() i64 {
    let mut z1: i64 = 1i64
    let mut o = Outer(Inner(vec_new(), 0i64))
    vec_push(o.i.v, &mut z1)
    let a: i64 = f(&mut o)
    return 0
}
''')
meta = []
for n, (kind, role, src) in C.items():
    open(os.path.join(D, n + '.man'), 'w', encoding='utf-8', newline='\n').write(HEAD + src)
    meta.append({'name': n, 'kind': kind, 'role': role})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'IR-65 cases')
