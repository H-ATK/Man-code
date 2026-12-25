import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b7-r23-ir67-cases'); os.makedirs(D, exist_ok=True)
HEAD = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct WR { r: &mut i64 }
enum EW { A(WR), B(WR) }
enum EVV { A(Vec<&mut i64>), B(Vec<&mut i64>) }
enum EVB { A(&mut i64), B(&mut i64) }
struct O { w: WR }
'''
C = {}
C['IR67_R1f_struct_payload_write_z1'] = ('reject', 'R1f: EW::A(WR(&mut z1)) -> w; z1=5 while w live; R22 allow -> R23 reject', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let e: EW = EW::A(WR(&mut z1))
    let w = match e { EW::A(w) => w, EW::B(w) => w }
    z1 = 5i64
    *w.r = 7i64
    return 0
}
''')
C['IR67_R2c_vec_payload_q_write_z1'] = ('reject', 'R2c: EVV::A(v) -> w; q=&mut *w[0]; z1=5 while q live; R22 allow -> R23 reject', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    let e: EVV = EVV::A(v)
    let w: Vec<&mut i64> = match e { EVV::A(w) => w, EVV::B(w) => w }
    let q: &mut i64 = &mut *w[0]
    z1 = 5i64
    *q = 7i64
    return 0
}
''')
C['IR67_R2d_vec_payload_before_q'] = ('reject', 'R2d: EVV::A(v) -> w; z1=5 before q; R22 allow -> R23 reject', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    let e: EVV = EVV::A(v)
    let w: Vec<&mut i64> = match e { EVV::A(w) => w, EVV::B(w) => w }
    z1 = 5i64
    let q: &mut i64 = &mut *w[0]
    *q = 7i64
    return 0
}
''')
C['IR67_R2b_vec_push_while_q_kept'] = ('reject', 'R2b (kept): w; q=&mut *w[0]; vec_push(w,&mut y) -> reject R22/R23', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    let e: EVV = EVV::A(v)
    let w: Vec<&mut i64> = match e { EVV::A(w) => w, EVV::B(w) => w }
    let q: &mut i64 = &mut *w[0]
    let mut y: i64 = 5i64
    vec_push(w, &mut y)
    *q = 7i64
    return 0
}
''')
C['IR67_R9_field_move_kept'] = ('reject', 'R9 (kept): let w=o.w field move; z1=5 -> reject R22/R23', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let o = O(WR(&mut z1))
    let w = o.w
    z1 = 5i64
    *w.r = 7i64
    return 0
}
''')
C['IR67_R10_arm_copyout_kept'] = ('reject', 'R10 (kept): w.r copy-out from aggregate payload -> reject R22/R23', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let e: EW = EW::A(WR(&mut z1))
    let w = match e { EW::A(w) => w, EW::B(w) => w }
    let r: &mut i64 = w.r
    *r = 7i64
    return 0
}
''')
C['IR67_R1b_write_after_last_use'] = ('allow', 'R1b allow: *w.r=7 then z1=5 (w dead)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let e: EW = EW::A(WR(&mut z1))
    let w = match e { EW::A(w) => w, EW::B(w) => w }
    *w.r = 7i64
    z1 = 5i64
    return 0
}
''')
C['IR67_R2e_q_then_write'] = ('allow', 'R2e allow: *q=7 then z1=5 (q dead)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    let e: EVV = EVV::A(v)
    let w: Vec<&mut i64> = match e { EVV::A(w) => w, EVV::B(w) => w }
    let q: &mut i64 = &mut *w[0]
    *q = 7i64
    z1 = 5i64
    return 0
}
''')
C['IR67_R2f_only_q'] = ('allow', 'R2f allow: only *q=7', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut v: Vec<&mut i64> = vec_new()
    vec_push(v, &mut z1)
    let e: EVV = EVV::A(v)
    let w: Vec<&mut i64> = match e { EVV::A(w) => w, EVV::B(w) => w }
    let q: &mut i64 = &mut *w[0]
    *q = 7i64
    return 0
}
''')
C['IR67_R7_other_branch_allow'] = ('allow', 'R7 allow: EVB::B(&mut z2); r; z1=5 (z1 not borrowed)', '''fn main() i64 {
    let mut z1: i64 = 3i64
    let mut z2: i64 = 4i64
    let e: EVB = EVB::B(&mut z2)
    let r: &mut i64 = match e { EVB::A(r) => r, EVB::B(r) => r }
    z1 = 5i64
    *r = 7i64
    return 0
}
''')
meta = []
for n, (kind, role, src) in C.items():
    open(os.path.join(D, n + '.man'), 'w', encoding='utf-8', newline='\n').write(HEAD + src)
    meta.append({'name': n, 'kind': kind, 'role': role})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'IR-67 cases')
