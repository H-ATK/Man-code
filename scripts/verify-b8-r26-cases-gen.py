import os, json
R = r'C:\Users\20823\Desktop\Man语言开发'; D = os.path.join(R, 'scripts', 'verify-b8-r26-cases'); os.makedirs(D, exist_ok=True)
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
    fn bump0(&mut self) i64 {
        return self.a
    }
    fn add_mut(&mut self, o: &mut P21) i64 {
        self.a += o.a
        return self.a
    }
}
struct W24 { r: &mut P21, s: &mut P21, k: i64 }
fn f23(a: i64, b: i64) i64 {
    return a + b
}
'''
C = []
def add(name, kind, role, src):
    C.append({'name': name, 'round': 'R26', 'kind': kind, 'role': role, 'src': src})
def arr(body, pre='    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n'):
    return 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n' + pre + body + '}\n'
# A FP fixes
add('R26_A1_arr_r_plus_p', 'allow_fix', 'A1 allow: a[0].r.b+p.b R25 reject -> R26 allow', arr('    let x: i64 = a[0].r.b + p.b\n    return x\n'))
add('R26_A2_arr_r_plus_q', 'allow_fix', 'A2 allow: a[0].r.b+q.b', arr('    let x: i64 = a[0].r.b + q.b\n    return x\n'))
add('R26_A3_call', 'allow_fix', 'A3 allow: f(a[0].r.b,p.b)', arr('    let x: i64 = f23(a[0].r.b, p.b)\n    return x\n'))
add('R26_A4_tuple', 'allow_fix', 'A4 allow: (a[0].r.b,p.b)', arr('    let t = (a[0].r.b, p.b)\n    return t.0\n'))
add('R26_A5_then_p_b', 'allow_fix', 'A5 allow: a[0].r.b; p.b', arr('    let r: i64 = a[0].r.b\n    let x: i64 = p.b\n    return r + x\n'))
add('R26_A6_alone', 'allow_fix', 'A6 allow: a[0].r.b alone', arr('    let x: i64 = a[0].r.b\n    return x\n'))
add('R26_A7_then_s', 'allow_fix', 'A7 allow: a[0].r.b; a[0].s.b', arr('    let r: i64 = a[0].r.b\n    let s: i64 = a[0].s.b\n    return r + s\n'))
add('R26_A10_if_cond_read_root', 'allow_fix', 'A10 allow: if a[0].r.b>0 { p.b }', arr('    let x: i64 = 0i64\n    if a[0].r.b > 0i64 {\n        x = p.b\n    }\n    return x\n'))
add('R26_A10b_normal_field', 'allow_fix', 'normal field allow: a[0].k+p.b', arr('    let x: i64 = a[0].k + p.b\n    return x\n'))
add('R26_A8_then_s_kept', 'reject_kept', 'A8 kept: a[0].r.b; p.b; a[0].s.b', arr('    let r: i64 = a[0].r.b\n    let x: i64 = p.b\n    let s: i64 = a[0].s.b\n    return r + x + s\n'))
add('R26_A9_root_first_kept', 'reject_kept', 'A9 kept: p.b+a[0].r.b', arr('    let x: i64 = p.b + a[0].r.b\n    return x\n'))
add('R26_A11_while_read_kept', 'reject_kept', 'A11 kept: while a[0].r.b>0 { let x=p.b }', arr('    while a[0].r.b > 0i64 {\n        let x: i64 = p.b\n    }\n    return 0\n'))
# IR-79 array element receiver
def xa(body):
    return arr(body, pre='    let mut a: [W24; 1] = [W24(&mut p, &mut q, 7i64)]\n')
add('IR79_X1_bump_p_b', 'reject_fix', 'IR-79 X1: a[0].r.bump(p.b) R25 allow -> R26 reject (conservative fix; Rust E0503)', xa('    let vv: i64 = a[0].r.bump(p.b)\n    return vv\n'))
add('IR79_X2_bump_q_b', 'reject_fix', 'IR-79 X2: a[0].r.bump(q.b) R25 allow -> R26 reject', xa('    let vv: i64 = a[0].r.bump(q.b)\n    return vv\n'))
add('IR79_X5_add_mut_p', 'reject_fix', 'IR-79 X5: a[0].r.add_mut(&mut p) R25 allow -> R26 reject', xa('    let vv: i64 = a[0].r.add_mut(&mut p)\n    return vv\n'))
add('IR79_X6_add_mut_q', 'reject_fix', 'IR-79 X6: a[0].r.add_mut(&mut q) R25 allow -> R26 reject', xa('    let vv: i64 = a[0].r.add_mut(&mut q)\n    return vv\n'))
add('IR79_X7_bump_p_a', 'reject_fix', 'IR-79 X7: a[0].r.bump(p.a) R25 allow -> R26 reject', xa('    let vv: i64 = a[0].r.bump(p.a)\n    return vv\n'))
add('IR79_X3_bump_self', 'reject_fix', 'IR-79 X3: a[0].r.bump(a[0].r.b+1) R25 allow -> R26 reject (conservative FP; Rust allow)', xa('    let vv: i64 = a[0].r.bump(a[0].r.b + 1i64)\n    return vv\n'))
add('IR79_X4_add_mut_s', 'reject_fix', 'IR-79 X4: a[0].r.add_mut(&mut *a[0].s) R25 allow -> R26 reject (conservative FP; Rust allow)', xa('    let vv: i64 = a[0].r.add_mut(&mut *a[0].s)\n    return vv\n'))
add('IR79_Z1_bump0_allow', 'allow', 'Z1: a[0].r.bump0() allow', xa('    let vv: i64 = a[0].r.bump0()\n    return vv\n'))
add('IR79_Z2_bump0_then_p_b_allow', 'allow', 'Z2: bump0(); let x=p.b allow', xa('    let vv: i64 = a[0].r.bump0()\n    let x: i64 = p.b\n    return vv + x\n'))
add('IR79_Z3_bump_const_conservative_fp', 'reject_kept', 'Z3: a[0].r.bump(1) reject R25/R26 (conservative FP; Rust allow; R27 candidate)', xa('    let vv: i64 = a[0].r.bump(1i64)\n    return vv\n'))
add('IR79_Z4_bump_local_conservative_fp', 'reject_kept', 'Z4: a[0].r.bump(z1) reject R25/R26 (conservative FP; Rust allow; R27 candidate)', xa('    let z1: i64 = 9i64\n    let vv: i64 = a[0].r.bump(z1)\n    return vv\n'))
add('IR79_Z5_struct_receiver_allow', 'allow', 'Z5: struct w.r.bump(1) allow', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w = W24(&mut p, &mut q, 7i64)\n    let vv: i64 = w.r.bump(1i64)\n    return vv\n}\n')
add('IR79_Z6_struct_receiver_orig_kept', 'reject_kept', 'Z6: struct w.r.bump(p.b) reject', 'fn main() i64 {\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w = W24(&mut p, &mut q, 7i64)\n    let vv: i64 = w.r.bump(p.b)\n    return vv\n}\n')
meta = []
for c in C:
    open(os.path.join(D, c['name'] + '.man'), 'w', encoding='utf-8', newline='\n').write(BASE + c['src'])
    meta.append({'name': c['name'], 'round': c['round'], 'kind': c['kind'], 'role': c['role']})
open(os.path.join(D, '_meta.json'), 'w', encoding='utf-8', newline='\n').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
print('wrote', len(C), 'R26 probes')
