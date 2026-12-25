import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b7-r22-ir66-cases'); os.makedirs(D, exist_ok=True)
HEAD = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
enum EV { A(&mut i64), B(&mut i64) }
enum ES { A(&i64), B(&i64) }
'''
C = {}
C['IR66_Q2g_enum_A_write_z1'] = ('reject', 'Q2g: e=EV::A(&mut z1); r=match payload; z1=5 while r live; R21 allow -> R22 reject', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let e: EV = EV::A(&mut z1)
    let r: &mut i64 = match e { EV::A(q) => q, EV::B(q) => q }
    z1 = 5i64
    *r = 7i64
    return 0
}
''')
C['IR66_Q2k_enum_B_write_z2'] = ('reject', 'Q2k: e=EV::B(&mut z2); r=match; z2=5 while r live; R21 allow -> R22 reject', '''fn main() i64 {
    let mut z2: i64 = 4i64
    let e: EV = EV::B(&mut z2)
    let r: &mut i64 = match e { EV::A(q) => q, EV::B(q) => q }
    z2 = 5i64
    *r = 7i64
    return 0
}
''')
C['IR66_Q2j_or_pattern_write_z1'] = ('reject', 'Q2j: or-pattern EV::A(q)|EV::B(q) => q; z1=5 while r live; R21 allow -> R22 reject', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let e: EV = EV::A(&mut z1)
    let r: &mut i64 = match e { EV::A(q) | EV::B(q) => q }
    z1 = 5i64
    *r = 7i64
    return 0
}
''')
C['IR66_Q2b_enum_alive_write_z1'] = ('reject', 'Q2b (kept): e alive; z1=5 while e alive; R21/R22 reject', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let e: EV = EV::A(&mut z1)
    z1 = 5i64
    let r: &mut i64 = match e { EV::A(q) => q, EV::B(q) => q }
    *r = 7i64
    return 0
}
''')
C['IR66_Q2o_shared_enum_write_z1'] = ('reject', 'Q2o (kept): shared ES::A(&z1); z1=5 while e alive; R21/R22 reject', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let e: ES = ES::A(&z1)
    z1 = 5i64
    let r: &i64 = match e { ES::A(q) => q, ES::B(q) => q }
    let t: i64 = *r
    return t
}
''')
C['IR66_Q2e_write_after_last_use'] = ('allow', 'Q2e allow: r last use *r=7; then z1=5', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let e: EV = EV::A(&mut z1)
    let r: &mut i64 = match e { EV::A(q) => q, EV::B(q) => q }
    *r = 7i64
    z1 = 5i64
    return 0
}
''')
C['IR66_Q2p_read_after_last_use'] = ('allow', 'Q2p allow: r last use *r=7; then read z1', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let e: EV = EV::A(&mut z1)
    let r: &mut i64 = match e { EV::A(q) => q, EV::B(q) => q }
    *r = 7i64
    let t: i64 = z1
    return t
}
''')
C['IR66_Q2n_write_unrelated_z2'] = ('allow', 'Q2n allow: *r=7; z2=6 (unrelated)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let e: EV = EV::A(&mut z1)
    let r: &mut i64 = match e { EV::A(q) => q, EV::B(q) => q }
    *r = 7i64
    z2 = 6i64
    return 0
}
''')
C['IR66_Q2_normal_then_write'] = ('allow', 'Q2 allow: normal *r=7 then write z1 (r dead)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let e: EV = EV::A(&mut z1)
    let r: &mut i64 = match e { EV::A(q) => q, EV::B(q) => q }
    *r = 7i64
    z1 = 5i64
    return 0
}
''')
meta = []
for n, (kind, role, src) in C.items():
    open(os.path.join(D, n + '.man'), 'w', encoding='utf-8', newline='\n').write(HEAD + src)
    meta.append({'name': n, 'kind': kind, 'role': role})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'IR-66 cases')
