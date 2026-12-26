import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b9-r15-cases'); os.makedirs(D, exist_ok=True)
BASE = '''#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct P21 { a: i64, b: i64 }
impl P21 {
    fn bump(&mut self, k: i64) i64 {
        self.a += k
        return self.a
    }
    fn add_mut(&mut self, o: &mut P21) i64 {
        self.a += o.a
        return self.a
    }
}
struct W24 { r: &mut P21, s: &mut P21 }
struct O21 { i: i64 }
struct SA { arr: [W24; 2], arr2: [W24; 2], w: W24 }
'''
C = []
def add(name, kind, role, src):
    C.append({'name': name, 'round': 'B9R15', 'kind': kind, 'role': role, 'src': src})
def sa(body):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut r: P21 = P21(5i64, 6i64)\n    let mut s: P21 = P21(7i64, 8i64)\n    let mut p3: P21 = P21(11i64, 12i64)\n    let mut q3: P21 = P21(13i64, 14i64)\n    let mut p4: P21 = P21(21i64, 22i64)\n    let mut q4: P21 = P21(23i64, 24i64)\n    let mut p5: P21 = P21(31i64, 32i64)\n    let mut q5: P21 = P21(33i64, 34i64)\n    let sa: SA = SA([W24(&mut p, &mut q), W24(&mut r, &mut s)], [W24(&mut p4, &mut q4), W24(&mut p5, &mut q5)], W24(&mut p3, &mut q3))\n' + body + '}\n'
def avec(extra=''):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut p2: P21 = P21(5i64, 6i64)\n    let mut q2: P21 = P21(7i64, 8i64)\n    let mut p3: P21 = P21(11i64, 12i64)\n    let mut q3: P21 = P21(13i64, 14i64)\n    let mut a: [W24; 2] = [W24(&mut p2, &mut q2), W24(&mut p3, &mut q3)]\n' + extra
def vbase(extra=''):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut p2: P21 = P21(5i64, 6i64)\n    let mut q2: P21 = P21(7i64, 8i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p2, &mut q2))\n' + extra + '}\n'
add('B9R15_arr_mut_arr2_0_allow', 'allow_fix', 'R14 FP closed: sa.arr[0].r.add_mut(&mut *sa.arr2[0].r) R14 reject -> R15 allow', sa('    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)\n    return z\n'))
add('B9R15_arr_mut_arr2_1_allow', 'allow_fix', 'R14 FP closed: sa.arr[0].r.add_mut(&mut *sa.arr2[1].r) R14 reject -> R15 allow', sa('    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr2[1].r)\n    return z\n'))
add('B9R15_arr_mut_arr2_s_allow', 'allow_fix', 'R14 FP closed: sa.arr[0].r.add_mut(&mut *sa.arr2[0].s) R14 reject -> R15 allow', sa('    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr2[0].s)\n    return z\n'))
add('B9R15_arr1_mut_arr2_allow', 'allow_fix', 'R14 FP closed: sa.arr[1].r.add_mut(&mut *sa.arr2[0].r) R14 reject -> R15 allow', sa('    let z: i64 = sa.arr[1].r.add_mut(&mut *sa.arr2[0].r)\n    return z\n'))
add('B9R15_arr2_mut_arr_allow', 'allow_fix', 'R14 FP closed: sa.arr2[0].r.add_mut(&mut *sa.arr[0].r) R14 reject -> R15 allow', sa('    let z: i64 = sa.arr2[0].r.add_mut(&mut *sa.arr[0].r)\n    return z\n'))
add('B9R15_cross_array_read_allow', 'allow', 'keep allow: sa.arr[0].r.bump(sa.arr2[0].r.b)', sa('    let z: i64 = sa.arr[0].r.bump(sa.arr2[0].r.b)\n    return z\n'))
add('B9R15_sib_read_allow', 'allow', 'R14 keep allow: sa.arr[0].r.bump(sa.w.r.b)', sa('    let z: i64 = sa.arr[0].r.bump(sa.w.r.b)\n    return z\n'))
add('B9R15_self_read_allow', 'allow', 'keep allow: sa.arr[0].r.bump(sa.arr[0].r.b+1)', sa('    let z: i64 = sa.arr[0].r.bump(sa.arr[0].r.b + 1i64)\n    return z\n'))
add('B9R15_other_idx_read_allow', 'allow', 'keep allow: sa.arr[0].r.bump(sa.arr[1].r.b)', sa('    let z: i64 = sa.arr[0].r.bump(sa.arr[1].r.b)\n    return z\n'))
add('B9R15_w_read_arr_allow', 'allow', 'keep allow: sa.w.r.bump(sa.arr[0].r.b)', sa('    let z: i64 = sa.w.r.bump(sa.arr[0].r.b)\n    return z\n'))
add('B9R15_mut_self_kept', 'reject_kept', 'same element kept: sa.arr[0].r.add_mut(&mut *sa.arr[0].r) (E0499)', sa('    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr[0].r)\n    return z\n'))
add('B9R15_mut_other_idx_kept', 'reject_kept', 'cross-index same field kept: sa.arr[0].r.add_mut(&mut *sa.arr[1].r) (E0499)', sa('    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr[1].r)\n    return z\n'))
add('B9R15_arr2_cross_kept', 'reject_kept', 'arr2 cross-index same field kept: sa.arr2[0].r.add_mut(&mut *sa.arr2[1].r) (E0499)', sa('    let z: i64 = sa.arr2[0].r.add_mut(&mut *sa.arr2[1].r)\n    return z\n'))
add('B9R15_root_p_kept', 'reject_kept', 'root p kept: sa.arr[0].r.bump(p.b) (E0503)', sa('    let z: i64 = sa.arr[0].r.bump(p.b)\n    return z\n'))
add('B9R15_mut_p_kept', 'reject_kept', 'mut p kept: sa.arr[0].r.add_mut(&mut p) (E0499)', sa('    let z: i64 = sa.arr[0].r.add_mut(&mut p)\n    return z\n'))
add('B9R15_mut_p3_kept', 'reject_kept', 'mut p3 kept: sa.arr[0].r.add_mut(&mut p3) (E0499)', sa('    let z: i64 = sa.arr[0].r.add_mut(&mut p3)\n    return z\n'))
add('B9R15_w_root_p3_kept', 'reject_kept', 'w root p3 kept: sa.w.r.bump(p3.b) (E0503)', sa('    let z: i64 = sa.w.r.bump(p3.b)\n    return z\n'))
add('B9R15_F_w_mut_arr_fp_kept', 'reject_kept', 'R14 FP kept: sa.w.r.add_mut(&mut *sa.arr[0].r) reject (Rust allow; R16+)', sa('    let z: i64 = sa.w.r.add_mut(&mut *sa.arr[0].r)\n    return z\n'))
add('B9R15_F_vec_dead_mut_fp_kept', 'reject_kept', 'R13 FP kept: Vec dead mut holder o=W(&mut p); v unrelated; v[0].r.bump(p.b) reject (Rust allow; R16+)', vbase('    let o: W24 = W24(&mut p, &mut q)\n    let z: i64 = v[0].r.bump(p.b)\n    return z\n'))
add('B9R15_F_vec_loop_mut_fp_kept', 'reject_kept', 'R13 FP kept: Vec loop mut holder o=W(&mut p); for { v[0].r.bump(p.b) } reject (Rust allow; R16+)', vbase('    let o: W24 = W24(&mut p, &mut q)\n    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        s += v[0].r.bump(p.b)\n    }\n    return s\n'))
add('B9R15_vec_live_shared_allow', 'allow', 'R13 keep allow: let x=&o; v[0].r.bump(o.i); let y=x.i', vbase('    let o: O21 = O21(1i64)\n    let x: &O21 = &o\n    let y: i64 = v[0].r.bump(o.i)\n    let z: i64 = x.i\n    return y + z\n'))
add('B9R15_array_live_shared_allow', 'allow', 'R12 keep allow: let x=&o; a[0].r.bump(o.i); let y=x.i', avec('    let o: O21 = O21(1i64)\n    let x: &O21 = &o\n    let y: i64 = a[0].r.bump(o.i)\n    let z: i64 = x.i\n    return y + z\n}\n'))
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(BASE + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'B9-R15 probes')
