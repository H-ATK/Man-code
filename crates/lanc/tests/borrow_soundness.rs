//! GAP-02：借用健全性反例集（v1 词法借用已覆盖的部分）。
//!
//! 目的：把"借用错误必须被拒绝"的 30+ 例钉进 CI，防止后续改动（尤其是
//! `noalias`/`nonnull` 等优化假设）把错误重新放过去。
//!
//! **边界（诚实）**：这是 v1 词法借用能查的部分；路径敏感数据流（循环回边/
//! 分支 join/读-写别名）仍是 GAP-02 未关闭的部分，见 22 章 GAP-02。

use std::path::PathBuf;
use std::process::Command;

const HEADER: &str = "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n\nstruct P {\n    a: i64,\n    b: i64,\n}\n\nstruct P2 {\n    a: i64,\n}\n\nimpl P2 {\n    fn bump(&mut self) i64 {\n        return self.a + 1i64\n    }\n}\n\nfn use_it(v: i64) i64 {\n    return v\n}\n";

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-borrow-soundness-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn check(name: &str, src: &str) -> (bool, String) {
    let p = dir().join(format!("{name}.man"));
    std::fs::write(&p, src).expect("写源码");
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&p)
        .output()
        .expect("跑 lanc");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn program(body: &str) -> String {
    format!("{HEADER}\nfn main() i64 {{\n{body}}}\n")
}

fn must_reject_src(name: &str, src: &str, code: &str) {
    let (ok, stderr) = check(name, src);
    assert!(!ok, "[{name}] 应被拒绝，但 compiles：\n{src}");
    assert!(
        stderr.contains(code),
        "[{name}] 诊断里没有 {code}：\n{stderr}"
    );
}

fn must_reject(name: &str, body: &str, code: &str) {
    let src = program(body);
    let (ok, stderr) = check(name, &src);
    assert!(!ok, "[{name}] 应被拒绝，但 compiles：\n{src}");
    assert!(
        stderr.contains(code),
        "[{name}] 诊断里没有 {code}：\n{stderr}"
    );
}

fn conflict(name: &str, body: &str) {
    must_reject(name, body, "E-BORROW-CONFLICT");
}

fn must_accept(name: &str, body: &str) {
    let src = program(body);
    let (ok, stderr) = check(name, &src);
    assert!(ok, "[{name}] 不应被拒绝：\n{stderr}\n{src}");
}

// ---------------------------------------------------------------- 反例（30）

#[test]
fn write_after_shared_borrow_is_rejected() {
    conflict(
        "gap02_write_after_shared",
        "    let mut x: i64 = 1\n    let r: &i64 = &x\n    x = 2\n    return *r\n",
    );
}

#[test]
fn read_while_mut_borrow_is_rejected() {
    conflict(
        "gap02_read_while_mut",
        "    let mut x: i64 = 1\n    let m: &mut i64 = &mut x\n    let y: i64 = x\n    *m = 2\n    return y\n",
    );
}

#[test]
fn two_mut_borrows_are_rejected() {
    conflict(
        "gap02_two_mut",
        "    let mut x: i64 = 1\n    let a: &mut i64 = &mut x\n    let b: &mut i64 = &mut x\n    *a = 1\n    *b = 2\n    return 0i64\n",
    );
}

#[test]
fn mut_then_shared_borrow_is_rejected() {
    conflict(
        "gap02_mut_then_shared",
        "    let mut x: i64 = 1\n    let a: &mut i64 = &mut x\n    let b: &i64 = &x\n    *a = 2\n    return *b\n",
    );
}

#[test]
fn shared_then_mut_borrow_is_rejected() {
    conflict(
        "gap02_shared_then_mut",
        "    let mut x: i64 = 1\n    let a: &i64 = &x\n    let b: &i64 = &x\n    let m: &mut i64 = &mut x\n    *m = 2\n    return *a + *b\n",
    );
}

#[test]
fn returned_reference_is_rejected() {
    let src = format!(
        "{HEADER}\nfn f(a: &i64) &i64 {{\n    return a\n}}\nfn main() i64 {{\n    let x: i64 = 1\n    return *f(&x)\n}}\n"
    );
    must_reject_src("gap02_return_ref", &src, "E-BORROW-ESCAPE");
}

#[test]
fn reference_arithmetic_is_rejected() {
    must_reject(
        "gap02_ref_arith",
        "    let x: i64 = 1\n    let p: &i64 = &x\n    let q = p + 1\n    return *q\n",
        "E-REF-ARITH",
    );
}

#[test]
fn loop_write_while_shared_borrow() {
    conflict(
        "gap02_loop_write",
        "    let mut x: i64 = 1\n    let r: &i64 = &x\n    let mut i: i64 = 0\n    while i < 2i64 {\n        x = i\n        i = i + 1i64\n    }\n    return *r\n",
    );
}

#[test]
fn loop_condition_read_while_mut_borrow() {
    conflict(
        "gap02_loop_cond_read",
        "    let mut x: i64 = 1\n    let m: &mut i64 = &mut x\n    let mut i: i64 = 0\n    while x > 0i64 {\n        i = i + 1i64\n        if i > 2i64 {\n            return i\n        }\n    }\n    *m = 3\n    return i\n",
    );
}

#[test]
fn if_write_while_shared_borrow() {
    conflict(
        "gap02_if_write",
        "    let mut x: i64 = 1\n    let r: &i64 = &x\n    let c: bool = true\n    if c {\n        x = 2\n    }\n    return *r\n",
    );
}

#[test]
fn if_read_while_mut_borrow() {
    conflict(
        "gap02_if_read",
        "    let mut x: i64 = 1\n    let m: &mut i64 = &mut x\n    let c: bool = true\n    if c {\n        let y: i64 = x\n        *m = y\n    }\n    return 0i64\n",
    );
}

#[test]
fn else_write_while_shared_borrow() {
    conflict(
        "gap02_else_write",
        "    let mut x: i64 = 1\n    let r: &i64 = &x\n    let c: bool = false\n    if c {\n        x = 2\n    } else {\n        x = 3\n    }\n    return *r\n",
    );
}

#[test]
fn while_body_write_while_shared_borrow() {
    conflict(
        "gap02_while_body_write",
        "    let mut x: i64 = 1\n    let r: &i64 = &x\n    let mut i: i64 = 0\n    while i < 2i64 {\n        x = i\n        i = i + 1i64\n    }\n    return *r\n",
    );
}

#[test]
fn while_body_read_while_mut_borrow() {
    conflict(
        "gap02_while_body_read",
        "    let mut x: i64 = 1\n    let m: &mut i64 = &mut x\n    let mut i: i64 = 0\n    while i < 2i64 {\n        let v: i64 = x\n        *m = v\n        i = i + 1i64\n    }\n    return 0i64\n",
    );
}

#[test]
fn call_argument_read_while_mut_borrow() {
    conflict(
        "gap02_call_read",
        "    let mut x: i64 = 1\n    let m: &mut i64 = &mut x\n    let y = use_it(x)\n    *m = 2\n    return y\n",
    );
}

#[test]
fn return_value_read_while_mut_borrow() {
    // R23 NLL：`*m = 2` 是 `m` 的最后一次使用 → 之后读 `x` 合法；这里在读之后再用 `*m` 才保持冲突。
    conflict(
        "gap02_return_read",
        "    let mut x: i64 = 1\n    let m: &mut i64 = &mut x\n    let y: i64 = x\n    *m = 2\n    return y + *m\n",
    );
}

#[test]
fn assign_add_while_shared_borrow() {
    conflict(
        "gap02_assign_add",
        "    let mut x: i64 = 1\n    let r: &i64 = &x\n    x += 1\n    return *r\n",
    );
}

#[test]
fn field_write_while_field_shared_borrow() {
    conflict(
        "gap02_field_write",
        "    let mut p = P(1i64, 2i64)\n    let r: &i64 = &p.a\n    p.a = 3\n    return *r\n",
    );
}

#[test]
fn field_read_while_field_mut_borrow() {
    conflict(
        "gap02_field_read",
        "    let mut p = P(1i64, 2i64)\n    let m: &mut i64 = &mut p.a\n    let v: i64 = p.a\n    *m = 3\n    return v\n",
    );
}

#[test]
fn array_element_write_while_array_shared_borrow() {
    // R23 NLL：`r` 不再使用则借用立即结束（未使用借用后写数组合法）；这里写后仍用 `r[0]` 才保持冲突。
    conflict(
        "gap02_index_write",
        "    let mut a: [i64; 2] = [1i64, 2i64]\n    let r = a[0..2]\n    a[1] = 3\n    return r[1]\n",
    );
}

#[test]
fn array_element_read_while_element_mut_borrow() {
    conflict(
        "gap02_index_read",
        "    let mut a: [i64; 2] = [1i64, 2i64]\n    let m: &mut i64 = &mut a[0]\n    let v: i64 = a[0]\n    *m = 3\n    return v\n",
    );
}

#[test]
fn struct_whole_write_while_field_borrowed() {
    conflict(
        "gap02_struct_whole_write",
        "    let mut p = P(1i64, 2i64)\n    let r: &i64 = &p.a\n    p = P(3i64, 4i64)\n    return *r\n",
    );
}

#[test]
fn array_whole_write_while_element_borrowed() {
    conflict(
        "gap02_array_whole_write",
        "    let mut a: [i64; 2] = [1i64, 2i64]\n    let m: &mut i64 = &mut a[0]\n    a = [3i64, 4i64]\n    *m = 5\n    return 0i64\n",
    );
}

#[test]
fn drop_while_borrowed_is_rejected() {
    conflict(
        "gap02_drop_borrowed",
        "    let s = string_new()\n    let r: &String = &s\n    drop(s)\n    let _ = r\n    return 0i64\n",
    );
}

#[test]
fn move_owned_while_shared_borrowed_is_rejected() {
    conflict(
        "gap02_move_shared",
        "    let s = string_new()\n    let r: &String = &s\n    let t = s\n    let _ = t\n    let _ = r\n    return 0i64\n",
    );
}

#[test]
fn method_receiver_read_while_mut_borrowed() {
    conflict(
        "gap02_method_receiver",
        "    let mut p = P2(1i64)\n    let m: &mut P2 = &mut p\n    let v: i64 = p.a\n    let w = m.bump()\n    return v + w\n",
    );
}

#[test]
fn two_mut_derefs_are_rejected() {
    // R23 NLL：reborrow `r` 在 `*r = 2` 后结束 → 再用 `p` 合法；这里写后用 `*r` 才保持冲突。
    conflict(
        "gap02_two_mut_deref",
        "    let mut x: i64 = 1\n    let p: &mut i64 = &mut x\n    let r: &mut i64 = &mut *p\n    *r = 2\n    *p = 3\n    *r = 4\n    return 0i64\n",
    );
}

#[test]
fn read_two_operands_while_mut_borrowed() {
    conflict(
        "gap02_read_two_ops",
        "    let mut x: i64 = 1\n    let m: &mut i64 = &mut x\n    let y: i64 = x + x\n    *m = 2\n    return y\n",
    );
}

#[test]
fn nested_if_write_while_shared_borrow() {
    conflict(
        "gap02_nested_if_write",
        "    let mut x: i64 = 1\n    let r: &i64 = &x\n    let c: bool = true\n    if c {\n        if c {\n            x = 2\n        }\n    }\n    return *r\n",
    );
}

#[test]
fn borrow_created_inside_loop_then_write() {
    conflict(
        "gap02_loop_borrow_then_write",
        "    let mut x: i64 = 1\n    let mut i: i64 = 0\n    while i < 2i64 {\n        let r: &i64 = &x\n        x = i\n        i = i + 1i64\n        let _ = r\n    }\n    return x\n",
    );
}

#[test]
fn use_after_move_is_rejected() {
    must_reject(
        "gap02_use_after_move",
        "    let s = string_new()\n    let t = s\n    let u = s\n    let _ = t\n    let _ = u\n    return 0i64\n",
        "E-USE-AFTER-MOVE",
    );
}

#[test]
fn double_drop_is_rejected() {
    must_reject(
        "gap02_double_drop",
        "    let s = string_new()\n    drop(s)\n    drop(s)\n    return 0i64\n",
        "E-DOUBLE-DROP",
    );
}

// ---------------------------------------------------------------- 正例（3）

#[test]
fn shared_reads_are_allowed() {
    must_accept(
        "gap02_shared_reads_ok",
        "    let x: i64 = 1\n    let a: &i64 = &x\n    let b: &i64 = &x\n    let v: i64 = x\n    return *a + *b + v\n",
    );
}

#[test]
fn disjoint_struct_fields_are_allowed() {
    must_accept(
        "gap02_disjoint_fields_ok",
        "    let mut p = P(1i64, 2i64)\n    let m: &mut i64 = &mut p.a\n    *m = 3\n    p.b = 4\n    return p.b\n",
    );
}

#[test]
fn shared_borrow_then_read_is_allowed() {
    must_accept(
        "gap02_shared_then_read_ok",
        "    let x: i64 = 1\n    let r: &i64 = &x\n    let v: i64 = x\n    return *r + v\n",
    );
}

#[test]
fn move_owned_while_mut_borrowed_is_rejected() {
    conflict(
        "gap02_move_mut_borrowed",
        "    let mut s = string_new()\n    let m: &mut String = &mut s\n    let t = s\n    let _ = t\n    *m = string_new()\n    return 0i64\n",
    );
}

#[test]
fn else_read_while_mut_borrow() {
    conflict(
        "gap02_else_read",
        "    let mut x: i64 = 1\n    let m: &mut i64 = &mut x\n    let c: bool = false\n    if c {\n        x = 2\n    } else {\n        let y: i64 = x\n        *m = y\n    }\n    return 0i64\n",
    );
}

#[test]
fn while_condition_read_while_mut_borrow() {
    conflict(
        "gap02_while_cond_read",
        "    let mut x: i64 = 1\n    let m: &mut i64 = &mut x\n    let mut i: i64 = 0\n    while x > 0i64 {\n        i = i + 1i64\n        if i > 1i64 {\n            break\n        }\n    }\n    *m = 2\n    return i\n",
    );
}

#[test]
fn asm_input_read_while_mut_borrowed_is_rejected() {
    conflict(
        "gap02_asm_input",
        "    let mut x: i64 = 1\n    let m: &mut i64 = &mut x\n    unsafe { asm!(\"nop\", in(reg) x) }\n    *m = 2\n    return 0i64\n",
    );
}

#[test]
fn asm_output_write_while_shared_borrowed_is_rejected() {
    conflict(
        "gap02_asm_output",
        "    let mut x: i64 = 1\n    let r: &i64 = &x\n    unsafe { asm!(\"movq $$0, $0\", out(reg) x) }\n    let _ = r\n    return 0i64\n",
    );
}

#[test]
fn enum_read_while_mut_borrowed_is_rejected() {
    let src = format!(
        "{HEADER}\nenum E {{\n    A,\n    B(i64),\n}}\nfn main() i64 {{\n    let mut e = E::A\n    let m: &mut E = &mut e\n    let t: i64 = match e {{\n        E::A => 1i64,\n        E::B(v) => v,\n    }}\n    *m = E::B(t)\n    return t\n}}\n"
    );
    must_reject_src("gap02_enum_read", &src, "E-BORROW-CONFLICT");
}

#[test]
fn nested_reference_read_is_allowed() {
    must_accept(
        "gap02_nested_ref_ok",
        "    let x: i64 = 1
    let p: &i64 = &x
    let pp: & &i64 = &p
    return **pp
",
    );
}

// ---------------------------------------------------------------- B2-R30（GAP-03）
/// B2-R30（GAP-03）：`&mut` 借用的基必须是可写地点——`let mut` 局部/字段/下标、`&mut T` 解引用
/// （`&mut *p`）可；不可变局部/不可变结构体字段/不可变数组元素/`&T` 解引用/`for` 变量 →
/// `E-ASSIGN-IMMUTABLE`（此前 `let x: i64 = 5; let p: &mut i64 = &mut x; *p = 9` 静默改写不可变绑定）。
#[test]
fn mut_borrow_requires_mutable_place() {
    must_accept(
        "r30_mut_local",
        "    let mut x: i64 = 5i64\n    let p: &mut i64 = &mut x\n    *p = 9i64\n    return x - 9i64\n",
    );
    must_accept(
        "r30_mut_field",
        "    let mut s: P = P(1i64, 2i64)\n    let p: &mut i64 = &mut s.a\n    *p = 3i64\n    return s.a - 3i64\n",
    );
    must_accept(
        "r30_mut_ref_deref",
        "    let mut x: i64 = 1i64\n    let p: &mut i64 = &mut x\n    let r: &mut i64 = &mut *p\n    *r = 2i64\n    return x - 2i64\n",
    );
    must_reject(
        "r30_immut_local",
        "    let x: i64 = 5i64\n    let p: &mut i64 = &mut x\n    *p = 9i64\n    return x - 9i64\n",
        "E-ASSIGN-IMMUTABLE",
    );
    must_reject(
        "r30_immut_field",
        "    let s: P = P(1i64, 2i64)\n    let p: &mut i64 = &mut s.a\n    return 0i64\n",
        "E-ASSIGN-IMMUTABLE",
    );
    must_reject(
        "r30_immut_array_elem",
        "    let a: [i64; 2] = [1i64, 2i64]\n    let p: &mut i64 = &mut a[0]\n    return 0i64\n",
        "E-ASSIGN-IMMUTABLE",
    );
    must_reject(
        "r30_through_shared_ref",
        "    let x: i64 = 1i64\n    let r: &i64 = &x\n    let p: &mut i64 = &mut (*r)\n    return 0i64\n",
        "E-ASSIGN-IMMUTABLE",
    );
    must_reject(
        "r30_for_var",
        "    for i in 0..2 {\n        let p: &mut i64 = &mut i\n    }\n    return 0i64\n",
        "E-ASSIGN-IMMUTABLE",
    );
}

/// B2-R30 续（GAP-03）：参数不可变（Man 无 `mut` 参数语法）→ `&mut x` 拒绝；不可变 `static` 的
/// `&mut (*X)` 在函数内也拒绝（R29 起）；`static mut` 的 `&mut (*X)` 在 `unsafe` 里允许；
/// `*const T` 解引用不可取 `&mut`（`E-ASSIGN-IMMUTABLE`）；`*mut T` 解引用可取 `&mut`。
#[test]
fn mut_borrow_of_immutable_param_and_static_guard() {
    must_reject_src(
        "r30_immut_param",
        &format!(
            "{HEADER}\nfn f(x: i64) i64 {{\n    let p: &mut i64 = &mut x\n    return 0i64\n}}\nfn main() i64 {{ return f(1i64) }}\n"
        ),
        "E-ASSIGN-IMMUTABLE",
    );
    must_reject_src(
        "r30_immut_static_fn",
        &format!(
            "{HEADER}\nstatic X: i64 = 5i64\nfn main() i64 {{\n    let p: &mut i64 = &mut (*X)\n    return 0i64\n}}\n"
        ),
        "E-ASSIGN-IMMUTABLE",
    );
    let src = format!(
        "{HEADER}\nstatic mut X: i64 = 5i64\nfn main() i64 {{\n    let mut v: i64 = 0i64\n    unsafe {{\n        let p: &mut i64 = &mut (*X)\n        *p = 9i64\n    }}\n    unsafe {{ v = *X }}\n    return v - 9i64\n}}\n"
    );
    let (ok, err) = check("r30_static_mut_refmut_ok", &src);
    assert!(ok, "[r30_static_mut_refmut_ok] 应通过：{err}");
    let src = format!(
        "{HEADER}\nfn main() i64 {{\n    let x: i64 = 1i64\n    let q: *const i64 = &x as *const i64\n    let r: &mut i64 = &mut (*q)\n    return 0i64\n}}\n"
    );
    let (ok, err) = check("r30_const_ptr_deref_refmut", &src);
    assert!(!ok, "[r30_const_ptr_deref_refmut] 应被拒绝");
    assert!(
        err.contains("E-ASSIGN-IMMUTABLE"),
        "[r30_const_ptr_deref_refmut] 应含 E-ASSIGN-IMMUTABLE：{err}"
    );
    let src = format!(
        "{HEADER}\nfn main() i64 {{\n    let mut x: i64 = 1i64\n    let p: *mut i64 = &mut x as *mut i64\n    let r: &mut i64 = &mut (*p)\n    *r = 2i64\n    return x - 2i64\n}}\n"
    );
    let (ok, err) = check("r30_mut_ptr_deref_refmut", &src);
    assert!(ok, "[r30_mut_ptr_deref_refmut] 应通过：{err}");
}

// ---------------------------------------------------------------- B5-R26（GAP-03）：重借用链根贷款
/// B5-R26（GAP-03 缺陷修复）：**重借用链的根贷款**——`let a: &mut Vec = &mut v; let b: &Vec = &*a;
/// vec_push(v, 2); use b` 旧允许（b 的借用事实挂在 a 上；a 的贷款在重借用后 NLL 释放 → 写 v 不冲突）。
/// 修：重借用 `&*a`/`&mut *a` 的借用事实改挂**最终根**（root=v；path=a 的根路径+余下投影）并记
/// `ancestors=[a,...]`；创建与“经派生引用访问”时排除祖先持有者事实（同一条贷款）。
/// 反例：派生引用活跃时写/移/析构根；`&mut *p` 派生活跃时经源 `*p` 写。
/// 正例：派生读后写根；`&mut` 重借用写后源使用；共享派生存活时读源；源存活时读派生；NLL 交替。
#[test]
fn reborrow_chain_keeps_root_loan_live() {
    conflict(
        "r26_write_root_shared_reborrow",
        "    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let a: &mut Vec<i64> = &mut v\n    let b: &Vec<i64> = &*a\n    vec_push(v, 2i64)\n    let n = b[0usize]\n    return n\n",
    );
    conflict(
        "r26_write_root_mut_reborrow",
        "    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let a: &mut Vec<i64> = &mut v\n    let b: &mut Vec<i64> = &mut *a\n    vec_push(v, 2i64)\n    vec_push(b, 3i64)\n    return 0i64\n",
    );
    conflict(
        "r26_write_root_shared_chain",
        "    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let a: &Vec<i64> = &v\n    let b: &Vec<i64> = &*a\n    vec_push(v, 2i64)\n    let n = b[0usize]\n    return n\n",
    );
    conflict(
        "r26_write_root_chain3",
        "    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let a: &mut Vec<i64> = &mut v\n    let b: &mut Vec<i64> = &mut *a\n    let c: &Vec<i64> = &*b\n    vec_push(v, 2i64)\n    let n = c[0usize]\n    return n\n",
    );
    conflict(
        "r26_drop_root_shared_reborrow",
        "    let mut s: String = string_from(\"a\")\n    let a: &mut String = &mut s\n    let b: &String = &*a\n    drop(s)\n    let n = string_len(b) as i64\n    return n\n",
    );
    conflict(
        "r26_move_root_shared_reborrow",
        "    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let a: &mut Vec<i64> = &mut v\n    let b: &Vec<i64> = &*a\n    let w: Vec<i64> = v\n    let n = b[0usize] + vec_len(w) as i64\n    return n\n",
    );
    must_accept(
        "r26_read_then_write_root_shared",
        "    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let a: &mut Vec<i64> = &mut v\n    let b: &Vec<i64> = &*a\n    let n = b[0usize]\n    vec_push(v, 2i64)\n    return n\n",
    );
    must_accept(
        "r26_mut_reborrow_write_then_source",
        "    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let a: &mut Vec<i64> = &mut v\n    let b: &mut Vec<i64> = &mut *a\n    vec_push(b, 2i64)\n    vec_push(a, 3i64)\n    return 0i64\n",
    );
    must_accept(
        "r26_read_source_while_shared_reborrow",
        "    let mut x: i64 = 1i64\n    let a: &mut i64 = &mut x\n    let b: &i64 = &*a\n    let y: i64 = *a\n    let z: i64 = *b\n    return y + z\n",
    );
    must_accept(
        "r26_read_reborrow_while_source",
        "    let mut x: i64 = 1i64\n    let a: &mut i64 = &mut x\n    let b: &mut i64 = &mut *a\n    let y: i64 = *b\n    let z: i64 = *a\n    return y + z\n",
    );
    must_accept(
        "r26_nll_alternate_source_after_reborrow",
        "    let mut x: i64 = 1i64\n    let p: &mut i64 = &mut x\n    let r: &mut i64 = &mut *p\n    *r = 2i64\n    *p = 3i64\n    return x - 3i64\n",
    );
}

// ---------------------------------------------------------------- B5-R27（GAP-03）：共享重借用自 `&mut` 的根排他读
/// B5-R27（GAP-03 续）：R26 边界余项——**共享重借用/复制自 `&mut` 后直接读根**旧允许
/// （`let a: &mut i64 = &mut x; let b: &i64 = &*a; let y: i64 = x`；`let s: &i64 = a; let y = x`）——
/// 与 Rust 不一致（E0502：`x` 仍被 `&mut` 贷款排他占用）。修：重借用事实若**原始为共享且基础贷款含
/// `&mut`**（`ref_bases.base_mut`）→ 有效 kind=Mut（直接读/写/移/析构根拒绝）、`soft_shared=true`
/// （渲染 `&`；按共享传播持有者；经源/派生**读**豁免：读 `*a`/`*b`/`*c` 与 Rust 一致允许）。
/// 正例：`a=&x; b=&*a; 读 x`（共享链，允许）；写源/写根（拒绝）；NLL 后读根（允许）。
#[test]
fn shared_reborrow_from_mut_keeps_root_exclusive_read() {
    conflict(
        "r27_read_root_shared_reborrow",
        "    let mut x: i64 = 1i64\n    let a: &mut i64 = &mut x\n    let b: &i64 = &*a\n    let y: i64 = x\n    let z: i64 = *b\n    return y + z\n",
    );
    conflict(
        "r27_read_root_copy_from_mut",
        "    let mut x: i64 = 1i64\n    let a: &mut i64 = &mut x\n    let s: &i64 = a\n    let y: i64 = x\n    let z: i64 = *s\n    return y + z\n",
    );
    conflict(
        "r27_read_root_copy_chain",
        "    let mut x: i64 = 1i64\n    let a: &mut i64 = &mut x\n    let b: &i64 = &*a\n    let c: &i64 = b\n    let y: i64 = x\n    let z: i64 = *c\n    return y + z\n",
    );
    conflict(
        "r27_read_root_reborrow_chain",
        "    let mut x: i64 = 1i64\n    let a: &mut i64 = &mut x\n    let b: &i64 = &*a\n    let c: &i64 = &*b\n    let y: i64 = x\n    let z: i64 = *c\n    return y + z\n",
    );
    conflict(
        "r27_read_root_mut_reborrow",
        "    let mut x: i64 = 1i64\n    let a: &mut i64 = &mut x\n    let b: &mut i64 = &mut *a\n    let y: i64 = x\n    let z: i64 = *b\n    return y + z\n",
    );
    conflict(
        "r27_write_source_while_shared_reborrow",
        "    let mut x: i64 = 1i64\n    let a: &mut i64 = &mut x\n    let b: &i64 = &*a\n    *a = 5i64\n    let z: i64 = *b\n    return z\n",
    );
    must_accept(
        "r27_read_source_while_shared_reborrow",
        "    let mut x: i64 = 1i64\n    let a: &mut i64 = &mut x\n    let b: &i64 = &*a\n    let y: i64 = *a\n    let z: i64 = *b\n    return y + z\n",
    );
    must_accept(
        "r27_read_source_while_copy_shared",
        "    let mut x: i64 = 1i64\n    let a: &mut i64 = &mut x\n    let s: &i64 = a\n    let y: i64 = *a\n    let z: i64 = *s\n    return y + z\n",
    );
    must_accept(
        "r27_read_b_while_copy_alive",
        "    let mut x: i64 = 1i64\n    let a: &mut i64 = &mut x\n    let b: &i64 = &*a\n    let c: &i64 = b\n    let y: i64 = *b\n    let z: i64 = *c\n    return y + z\n",
    );
    must_accept(
        "r27_shared_chain_read_root_allowed",
        "    let mut x: i64 = 1i64\n    let a: &i64 = &x\n    let b: &i64 = &*a\n    let y: i64 = x\n    let z: i64 = *b\n    return y + z\n",
    );
    must_accept(
        "r27_read_root_after_shared_reborrow_dead",
        "    let mut x: i64 = 1i64\n    let a: &mut i64 = &mut x\n    let b: &i64 = &*a\n    let z: i64 = *b\n    let y: i64 = x\n    return y + z\n",
    );
}

// ---------------------------------------------------------------- B5-R28（GAP-03）：`&mut T` 参数的基础贷款
/// B5-R28（GAP-03 续）：R26/R27 余项——**`&mut T` 参数无本地最终根**：经参数重借用的链仍漏：
/// `fn f(a: &mut Vec<i64>) { let b: &Vec = &*a; let c: &Vec = b; vec_push(a, 2); use c }` 旧允许；
/// `fn f(a: &mut i64) { let b=&*a; let c=b; *a=5; *c }`、`let b=&mut *a; let c=&mut *b; *a=5; *c=7`、
/// `let b=&*a; *a=5; *b`、`let b=&*a; g(a)`（传 &mut 参数）旧允许。
/// 修：对被经 Deref 重借用的 `&mut T` 参数登记抽象根（root=参数、path=[]、base_mut=true）+ 函数入口
/// **合成基贷款事实**（root=a、holder=a、Mut；NLL：a 不再活跃即释放）；重借事实改挂 root=a + 祖先链；
/// 读/拷贝参数值本身（`g(a)`）按独占交出（probe=Mut）并排除自身合成事实。
/// 正例：读源 `*a`（共享 b 存活）、b 死后再写 `*a`、`&mut *a` 写后源用、`g(a)` 无别名、字段拆分。
#[test]
fn param_mut_ref_reborrow_keeps_param_loan() {
    let rej = |name: &str, body: &str| {
        let src = format!("{HEADER}\n{body}");
        let (ok, err) = check(name, &src);
        assert!(!ok, "[{name}] 应被拒绝：\n{src}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, body: &str| {
        let src = format!("{HEADER}\n{body}");
        let (ok, err) = check(name, &src);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{src}");
    };
    rej(
        "r28_param_copy_chain_write",
        "fn f(a: &mut Vec<i64>) i64 {\n    let b: &Vec<i64> = &*a\n    let c: &Vec<i64> = b\n    vec_push(a, 2i64)\n    let n = c[0usize]\n    return n\n}\nfn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    return f(&mut v)\n}\n",
    );
    rej(
        "r28_param_scalar_copy_chain",
        "fn f(a: &mut i64) i64 {\n    let b: &i64 = &*a\n    let c: &i64 = b\n    *a = 5i64\n    return *c\n}\nfn main() i64 {\n    let mut x: i64 = 1i64\n    return f(&mut x)\n}\n",
    );
    rej(
        "r28_param_mut_chain_write",
        "fn f(a: &mut i64) i64 {\n    let b: &mut i64 = &mut *a\n    let c: &mut i64 = &mut *b\n    *a = 5i64\n    *c = 7i64\n    return 0i64\n}\nfn main() i64 {\n    let mut x: i64 = 1i64\n    return f(&mut x)\n}\n",
    );
    rej(
        "r28_param_write_source_shared",
        "fn f(a: &mut i64) i64 {\n    let b: &i64 = &*a\n    *a = 5i64\n    return *b\n}\nfn main() i64 {\n    let mut x: i64 = 1i64\n    return f(&mut x)\n}\n",
    );
    rej(
        "r28_param_call_while_shared",
        "fn g(a: &mut i64) {\n    *a = 1i64\n}\nfn f(a: &mut i64) i64 {\n    let b: &i64 = &*a\n    g(a)\n    return *b\n}\nfn main() i64 {\n    let mut x: i64 = 1i64\n    return f(&mut x)\n}\n",
    );
    acc(
        "r28_param_read_source_shared",
        "fn f(a: &mut i64) i64 {\n    let b: &i64 = &*a\n    let y: i64 = *a\n    let z: i64 = *b\n    return y + z\n}\nfn main() i64 {\n    let mut x: i64 = 1i64\n    return f(&mut x)\n}\n",
    );
    acc(
        "r28_param_write_after_shared_dead",
        "fn f(a: &mut i64) i64 {\n    let b: &i64 = &*a\n    let z: i64 = *b\n    *a = 5i64\n    return z\n}\nfn main() i64 {\n    let mut x: i64 = 1i64\n    return f(&mut x) + x\n}\n",
    );
    acc(
        "r28_param_mut_write_then_source",
        "fn f(a: &mut i64) i64 {\n    let b: &mut i64 = &mut *a\n    *b = 2i64\n    *a = 3i64\n    return 0i64\n}\nfn main() i64 {\n    let mut x: i64 = 1i64\n    return f(&mut x)\n}\n",
    );
    acc(
        "r28_param_call_no_alias",
        "fn g(a: &mut i64) {\n    *a = 1i64\n}\nfn f(a: &mut i64) {\n    g(a)\n    *a = 2i64\n}\nfn main() i64 {\n    let mut x: i64 = 0i64\n    f(&mut x)\n    return x\n}\n",
    );
    acc(
        "r28_param_field_split",
        "struct S {\n    a: i64,\n    b: i64,\n}\nfn f(s: &mut S) i64 {\n    let r: &mut i64 = &mut s.a\n    let n: i64 = s.b\n    *r = 5i64\n    return n + s.a\n}\nfn main() i64 {\n    let mut s = S(1i64, 2i64)\n    return f(&mut s)\n}\n",
    );
}

// ---------------------------------------------------------------- B6-R1（GAP-03）：聚合/字段/数组元素中的引用重借用链
/// B6-R1（GAP-03 续）：R6 把引用装进聚合/字段/数组后的事实传给持有者，但**经字段/元素里的引用再重借用**
/// 仍漏：`let w = Rm(&mut s); let q: &mut String = &mut *w.r; s = ...; *q`（q 事实旧 root=w；w 的
/// 贷款 root=s holder=w 在 w 最后使用后释放 → 写 s 不冲突；数组 `[&mut a]` 的 `&mut *arr[0]` 同；
/// 共享字段 `R(&s)` 的 `&*w.r` 后 drop s 同）。修：记录“持有引用的局部”的基贷款（holder_base），
/// 新建经 `h.字段/下标.*` 的重借事实改挂基 root + 祖先链；`map_read_place` 把 `*w.r`/`*arr[i]` 读也
/// 映射到基 root（读 `*w.r` 与派生 q 冲突；写 `*w.r` 与 q 冲突；w 死后的派生 q 仍约束根）。
/// 正例：q 写/读后根写（q 已死）、读 `*q` 后 drop 根、仅 q 操作。
#[test]
fn aggregate_ref_reborrow_keeps_base_loan() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    rej(
        "b6r1_rm_field_reborrow_write_root",
        "struct Rm {\n    r: &mut String\n}\nfn main() i64 {\n    let mut s: String = string_from(\"a\")\n    let w = Rm(&mut s)\n    let q: &mut String = &mut *w.r\n    s = string_from(\"zzzz\")\n    return string_len(*q) as i64\n}\n",
    );
    rej(
        "b6r1_struct_i64_field_reborrow",
        "struct H {\n    r: &mut i64\n}\nfn main() i64 {\n    let mut s: i64 = 1i64\n    let w = H(&mut s)\n    let q: &mut i64 = &mut *w.r\n    s = 5i64\n    *q = 6i64\n    return s\n}\n",
    );
    rej(
        "b6r1_array_mutref_elem_reborrow",
        "fn main() i64 {\n    let mut a: i64 = 1i64\n    let mut arr: [&mut i64; 1] = [&mut a]\n    let q: &mut i64 = &mut *arr[0]\n    a = 5i64\n    *q = 6i64\n    return a\n}\n",
    );
    rej(
        "b6r1_write_q_then_root",
        "struct Rm {\n    r: &mut String\n}\nfn main() i64 {\n    let mut s: String = string_from(\"a\")\n    let w = Rm(&mut s)\n    let q: &mut String = &mut *w.r\n    *q = string_from(\"b\")\n    s = string_from(\"c\")\n    return string_len(*q) as i64\n}\n",
    );
    rej(
        "b6r1_shared_field_reborrow_drop_root",
        "struct R {\n    r: &String\n}\nfn main() i64 {\n    let mut s: String = string_from(\"a\")\n    let w = R(&s)\n    let q: &String = &*w.r\n    drop(s)\n    return string_len(*q) as i64\n}\n",
    );
    rej(
        "b6r1_read_w_while_q_alive",
        "struct Rm {\n    r: &mut String\n}\nfn main() i64 {\n    let mut s: String = string_from(\"a\")\n    let w = Rm(&mut s)\n    let q: &mut String = &mut *w.r\n    let n = string_len(*w.r)\n    let m = string_len(*q)\n    return (n + m) as i64\n}\n",
    );
    acc(
        "b6r1_write_read_q_then_root",
        "struct Rm {\n    r: &mut String\n}\nfn main() i64 {\n    let mut s: String = string_from(\"a\")\n    let w = Rm(&mut s)\n    let q: &mut String = &mut *w.r\n    *q = string_from(\"b\")\n    let n = string_len(*q)\n    s = string_from(\"c\")\n    return n as i64\n}\n",
    );
    acc(
        "b6r1_shared_field_read_then_drop",
        "struct R {\n    r: &String\n}\nfn main() i64 {\n    let mut s: String = string_from(\"a\")\n    let w = R(&s)\n    let q: &String = &*w.r\n    let n = string_len(*q)\n    drop(s)\n    return n as i64\n}\n",
    );
    acc(
        "b6r1_rm_write_then_read_q_root_after",
        "struct Rm {\n    r: &mut String\n}\nfn main() i64 {\n    let mut s: String = string_from(\"a\")\n    let w = Rm(&mut s)\n    let q: &mut String = &mut *w.r\n    *q = string_from(\"b\")\n    let n = string_len(*q)\n    s = string_from(\"c\")\n    return n as i64\n}\n",
    );
    acc(
        "b6r1_field_i64_read_then_source_after_q_dead",
        "struct H {\n    r: &mut i64\n}\nfn main() i64 {\n    let mut s: i64 = 1i64\n    let w = H(&mut s)\n    let q: &mut i64 = &mut *w.r\n    *q = 2i64\n    let x: i64 = *q\n    s = 5i64\n    return x + s\n}\n",
    );
}

// ---------------------------------------------------------------- B6-R2（GAP-03）：多基引用字段的逐字段基贷款
/// B6-R2（GAP-03 续）：R1 的 `holder_base` 对**同持有者多基**（`struct P { a: &mut i64, b: &mut i64 }`，
/// `let w = PM(&mut x, &mut y)`）因“多基歧义”回退旧行为 → `let q = &mut *w.a; x = 5; *q`、
/// `&mut *w.b; y = 5` 仍漏（写根不冲突）。修：聚合赋值时按字段记录基贷款（struct 字段名 / tuple 位置 /
/// 数组仅同基），创建期重借按**字段前缀**查基（先字段、再回退整持有者唯一基）。
/// 正例：字段拆分（q 在 a、写 y 允许）、写 q 后根写（q 已死）、b-only 写后根写、无 q 读字段。
#[test]
fn aggregate_multi_base_fields_keep_own_loans() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let def = "struct PM {\n    a: &mut i64,\n    b: &mut i64\n}\n";
    rej(
        "b6r2_multi_field_a_write_root",
        &format!("{def}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let w = PM(&mut x, &mut y)\n    let q: &mut i64 = &mut *w.a\n    x = 5i64\n    *q = 6i64\n    return x\n}}\n"),
    );
    rej(
        "b6r2_multi_field_b_write_root",
        &format!("{def}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let w = PM(&mut x, &mut y)\n    let q: &mut i64 = &mut *w.b\n    y = 5i64\n    *q = 6i64\n    return y\n}}\n"),
    );
    rej(
        "b6r2_multi_field_write_q_then_root",
        &format!("{def}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let w = PM(&mut x, &mut y)\n    let q: &mut i64 = &mut *w.a\n    *q = 5i64\n    x = 6i64\n    let n: i64 = *q\n    return n + x\n}}\n"),
    );
    rej(
        "b6r2_multi_field_b_write_root_then_use",
        &format!("{def}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let w = PM(&mut x, &mut y)\n    let q: &mut i64 = &mut *w.b\n    y = 5i64\n    let n: i64 = *q\n    return n + y\n}}\n"),
    );
    rej(
        "b6r2_multi_field_split_other_write",
        &format!("{def}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let w = PM(&mut x, &mut y)\n    let q: &mut i64 = &mut *w.a\n    y = 5i64\n    *q = 6i64\n    let n: i64 = *q\n    return n + y\n}}\n"),
    );
    acc(
        "b6r2_multi_field_b_only",
        &format!("{def}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let w = PM(&mut x, &mut y)\n    let q: &mut i64 = &mut *w.b\n    *q = 7i64\n    let n: i64 = *q\n    y = 9i64\n    return n + y\n}}\n"),
    );
    acc(
        "b6r2_multi_field_write_q_then_root_after",
        &format!("{def}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let w = PM(&mut x, &mut y)\n    let q: &mut i64 = &mut *w.a\n    *q = 5i64\n    let n: i64 = *q\n    x = 6i64\n    return n + x\n}}\n"),
    );
    acc(
        "b6r2_multi_field_read_no_q",
        &format!("{def}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let w = PM(&mut x, &mut y)\n    let n: i64 = *w.a\n    let m: i64 = *w.b\n    return n + m\n}}\n"),
    );
}

// ---------------------------------------------------------------- B6-R3（GAP-03）：多基引用字段的读/写经字段映射
/// B6-R3（GAP-03 续）：R2 的 `field_base` 只用于**创建期重借**；多基字段的**读** `*w.a` 与**写经字段**
/// `*w.a = 5` 仍走旧 probe（root=w），与派生 q（`q = &mut *w.a`）并存时仍漏。修：`Borrow.holder_path`
/// 记录聚合字段事实的字段偏移 + 创建后标记；`map_read_place` 先按字段前缀选事实（多基各归各的），
/// 再回退整持有者唯一基。
/// 正例：读/写另一字段（q 在 a 时 `*w.b` 读/写）、无 q 读写字面量、写 q 后 `*w.a` 读/写（q 已死）、
/// q 在 b 时读 `*w.a`。
#[test]
fn aggregate_multi_base_fields_rw_mapped() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let def = "struct PM {\n    a: &mut i64,\n    b: &mut i64\n}\n";
    rej(
        "b6r3_read_a_while_q_alive",
        &format!("{def}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let w = PM(&mut x, &mut y)\n    let q: &mut i64 = &mut *w.a\n    let n: i64 = *w.a\n    let m: i64 = *q\n    return n + m\n}}\n"),
    );
    rej(
        "b6r3_write_a_while_q_alive",
        &format!("{def}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let w = PM(&mut x, &mut y)\n    let q: &mut i64 = &mut *w.a\n    *w.a = 5i64\n    let m: i64 = *q\n    return m\n}}\n"),
    );
    rej(
        "b6r3_read_b_while_qb_alive",
        &format!("{def}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let w = PM(&mut x, &mut y)\n    let q: &mut i64 = &mut *w.b\n    let n: i64 = *w.b\n    let m: i64 = *q\n    return n + m\n}}\n"),
    );
    rej(
        "b6r3_write_b_while_qb_alive",
        &format!("{def}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let w = PM(&mut x, &mut y)\n    let q: &mut i64 = &mut *w.b\n    *w.b = 5i64\n    let m: i64 = *q\n    return m\n}}\n"),
    );
    acc(
        "b6r3_read_other_field_while_q_alive",
        &format!("{def}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let w = PM(&mut x, &mut y)\n    let q: &mut i64 = &mut *w.a\n    let n: i64 = *w.b\n    *q = 6i64\n    return n + *q\n}}\n"),
    );
    acc(
        "b6r3_write_other_field_while_q_alive",
        &format!("{def}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let w = PM(&mut x, &mut y)\n    let q: &mut i64 = &mut *w.a\n    *w.b = 5i64\n    *q = 6i64\n    return *w.b + *q\n}}\n"),
    );
    acc(
        "b6r3_rw_fields_no_q",
        &format!("{def}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let w = PM(&mut x, &mut y)\n    *w.a = 5i64\n    let n: i64 = *w.a\n    *w.b = 6i64\n    let m: i64 = *w.b\n    return n + m\n}}\n"),
    );
    acc(
        "b6r3_write_read_a_after_q_dead",
        &format!("{def}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let w = PM(&mut x, &mut y)\n    let q: &mut i64 = &mut *w.a\n    *q = 5i64\n    let n: i64 = *q\n    *w.a = 6i64\n    let m: i64 = *w.a\n    return n + m\n}}\n"),
    );
}

// ---------------------------------------------------------------- B6-R4（GAP-03）：match/枚举 payload 绑定来源的重借用链
/// B6-R4（GAP-03 续）：引用装进枚举（`enum E { A(&mut i64) }`）经 match 绑定 `E::A(r)` 后重借用
/// `&mut *r` 仍漏：r 是 payload 绑定（`r = payload(e, v, f)`），预先的 `ref_bases` 未继承枚举变体字段的基
/// → `&mut *r` 事实与老 `e` 贷款（root=x holder=e）在 e 死（match 结束）后脱钩：
/// `let q = match e { E::A(r) => &mut *r, E::B => &mut y }; x = 5; *q = 6` 旧允许；共享 `&String` 的
/// `&*r` 后 `drop(s)` 同。修：聚合枚举时按 (e,变体,payload 下标) 记录字段基；`EnumPayload` 绑定继承基
/// （祖先补 e）→ R26 重借链改挂 x、祖先 `[r, e]`。
/// 正例：q 仅操作、q 死后再写根、共享 enum 读后 drop、arm 内直接读 `*r`。
#[test]
fn enum_payload_reborrow_keeps_base_loan() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let edef = "enum E {\n    A(&mut i64),\n    B\n}\n";
    rej(
        "b6r4_enum_mut_match_write_root",
        &format!("{edef}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let e = E::A(&mut x)\n    let q: &mut i64 = match e {{\n        E::A(r) => &mut *r,\n        E::B => &mut y\n    }}\n    x = 5i64\n    *q = 6i64\n    return x\n}}\n"),
    );
    rej(
        "b6r4_enum_mut_write_q_then_root",
        &format!("{edef}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let e = E::A(&mut x)\n    let q: &mut i64 = match e {{\n        E::A(r) => &mut *r,\n        E::B => &mut y\n    }}\n    *q = 6i64\n    x = 5i64\n    let n: i64 = *q\n    return n + x\n}}\n"),
    );
    rej(
        "b6r4_enum_shared_drop_root",
        "enum E {\n    A(&String),\n    B\n}\nfn main() i64 {\n    let mut s: String = string_from(\"a\")\n    let e = E::A(&s)\n    let q: &String = match e {\n        E::A(r) => &*r,\n        E::B => &s\n    }\n    drop(s)\n    let n = string_len(*q)\n    return n as i64\n}\n",
    );
    rej(
        "b6r4_enum_two_payload_second",
        "enum E2 {\n    A(&mut i64, &mut i64),\n    B\n}\nfn main() i64 {\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let e = E2::A(&mut x, &mut y)\n    let q: &mut i64 = match e {\n        E2::A(r, s) => &mut *s,\n        E2::B => &mut y\n    }\n    y = 5i64\n    *q = 6i64\n    return y\n}\n",
    );
    acc(
        "b6r4_enum_mut_q_only",
        &format!("{edef}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let e = E::A(&mut x)\n    let q: &mut i64 = match e {{\n        E::A(r) => &mut *r,\n        E::B => &mut y\n    }}\n    *q = 6i64\n    let n: i64 = *q\n    return n\n}}\n"),
    );
    acc(
        "b6r4_enum_mut_after_q_dead",
        &format!("{edef}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let e = E::A(&mut x)\n    let q: &mut i64 = match e {{\n        E::A(r) => &mut *r,\n        E::B => &mut y\n    }}\n    *q = 6i64\n    let n: i64 = *q\n    x = 5i64\n    return n + x\n}}\n"),
    );
    acc(
        "b6r4_enum_shared_read_then_drop",
        "enum E {\n    A(&String),\n    B\n}\nfn main() i64 {\n    let mut s: String = string_from(\"a\")\n    let e = E::A(&s)\n    let q: &String = match e {\n        E::A(r) => &*r,\n        E::B => &s\n    }\n    let n = string_len(*q)\n    drop(s)\n    return n as i64\n}\n",
    );
    acc(
        "b6r4_enum_mut_read_r_in_arm",
        &format!("{edef}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let e = E::A(&mut x)\n    let n: i64 = match e {{\n        E::A(r) => *r,\n        E::B => 0i64\n    }}\n    return n\n}}\n"),
    );
}

// ---------------------------------------------------------------- B6-R5（GAP-03）：数组 / Vec 元素按元素下标的基贷款
/// B6-R5（GAP-03 续）：R1–R4 只覆盖“唯一基/字段前缀（`[Index]` 不记下标）”——混合基数组
/// `let arr: [&mut i64; 2] = [&mut a, &mut b]; let q = &mut *arr[0]; a = 5; *q` 与
/// `Vec<&mut i64>` 两次 `vec_push` 后 `&mut *v[0]` + 写根旧允许（`arr[1]`/`v[1]` 同）。
/// 修：数组聚合按元素下标记基 `[Field("#i")]`；Vec 在入口块按 `vec_push` 推入序号记 `[Field("#i")]`；
/// 重借用/读写用**最后一个 Deref** 定位元素、用 `key_from_projections`（Index 常量下标，含经局部常量
/// 中继如 `_9 = const 0u64`）选元素基。字段拆分保持：`q=arr[0]` 时写/读 `arr[1]` 的 b 允许。
/// 正例：数组拆分写 b、读 `*arr[1]`、Vec 拆分写 b、读 `*v[1]`。
#[test]
fn array_vec_element_reborrow_keeps_element_loan() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let arr_head = "fn main() i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let arr: [&mut i64; 2] = [&mut a, &mut b]\n";
    let vec_head = "fn main() i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut a)\n    vec_push(v, &mut b)\n";
    rej(
        "b6r5_array_first_write_root",
        &format!("{arr_head}    let q: &mut i64 = &mut *arr[0]\n    a = 5i64\n    *q = 6i64\n    return a\n}}\n"),
    );
    rej(
        "b6r5_array_second_write_root",
        &format!("{arr_head}    let q: &mut i64 = &mut *arr[1]\n    b = 5i64\n    *q = 6i64\n    return b\n}}\n"),
    );
    rej(
        "b6r5_vec_first_write_root",
        &format!("{vec_head}    let q: &mut i64 = &mut *v[0]\n    a = 5i64\n    *q = 6i64\n    return a\n}}\n"),
    );
    rej(
        "b6r5_vec_second_write_root",
        &format!("{vec_head}    let q: &mut i64 = &mut *v[1]\n    b = 5i64\n    *q = 6i64\n    return b\n}}\n"),
    );
    rej(
        "b6r5_array_split_write_other",
        &format!("{arr_head}    let q: &mut i64 = &mut *arr[0]\n    b = 5i64\n    *q = 6i64\n    let n: i64 = *q\n    return n + b\n}}\n"),
    );
    acc(
        "b6r5_array_read_other",
        &format!("{arr_head}    let q: &mut i64 = &mut *arr[0]\n    let n: i64 = *arr[1]\n    *q = 6i64\n    return n + *q\n}}\n"),
    );
    rej(
        "b6r5_vec_split_write_other",
        &format!("{vec_head}    let q: &mut i64 = &mut *v[0]\n    b = 5i64\n    *q = 6i64\n    let n: i64 = *q\n    return n + b\n}}\n"),
    );
    acc(
        "b6r5_vec_read_other",
        &format!("{vec_head}    let q: &mut i64 = &mut *v[0]\n    let n: i64 = *v[1]\n    *q = 6i64\n    return n + *q\n}}\n"),
    );
}

// ---------------------------------------------------------------- B6-R6（GAP-03）：嵌套聚合字段前缀传播
/// B6-R6（GAP-03 续）：R1–R5 的 `field_base` 只记录**直接**引用字段/元素；嵌套聚合 `Outer{h:Inner{r:&mut x}, k:&mut y}`
/// 的 `&mut *o.h.r` 因 `holder_base[o]` 多基歧义回退 → 写 x 旧允许；结构体字段里的数组 `o.a[0]`、嵌套元组
/// `p.a.0.r` 同。修：聚合时把操作数（内层聚合局部）的 `field_list` 前缀传播成 `[字段段]+内层前缀`；
/// `key_from_projections` 的 Index key 保留“最后一个 Deref 之后的 Field 段”（`o.a[0]` → `[Field a, #0]`）。
/// 正例：写/读另一字段（`o.k`/`o.a[1]`）、q 死后再写根。
#[test]
fn nested_aggregate_field_reborrow_keeps_base_loan() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let outer =
        "struct Inner {\n    r: &mut i64\n}\nstruct Outer {\n    h: Inner,\n    k: &mut i64\n}\n";
    let oa = "struct OA {\n    a: [&mut i64; 2]\n}\n";
    rej(
        "b6r6_nested_multi_write_root",
        &format!("{outer}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let o = Outer(Inner(&mut x), &mut y)\n    let q: &mut i64 = &mut *o.h.r\n    x = 5i64\n    *q = 6i64\n    return x\n}}\n"),
    );
    rej(
        "b6r6_nested_read_while_q",
        &format!("{outer}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let o = Outer(Inner(&mut x), &mut y)\n    let q: &mut i64 = &mut *o.h.r\n    let n: i64 = *o.h.r\n    *q = 6i64\n    return n + *q\n}}\n"),
    );
    rej(
        "b6r6_outer_array_first_write_root",
        &format!("{oa}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let o = OA([&mut x, &mut y])\n    let q: &mut i64 = &mut *o.a[0]\n    x = 5i64\n    *q = 6i64\n    return x\n}}\n"),
    );
    rej(
        "b6r6_nested_tuple_write_root",
        "struct Inner {\n    r: &mut i64\n}\nstruct Pair {\n    a: (Inner, &mut i64)\n}\nfn main() i64 {\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let p = Pair((Inner(&mut x), &mut y))\n    let q: &mut i64 = &mut *p.a.0.r\n    x = 5i64\n    *q = 6i64\n    return x\n}\n",
    );
    rej(
        "b6r6_nested_split_write_k",
        &format!("{outer}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let o = Outer(Inner(&mut x), &mut y)\n    let q: &mut i64 = &mut *o.h.r\n    y = 5i64\n    *q = 6i64\n    let n: i64 = *q\n    return n + y\n}}\n"),
    );
    rej(
        "b6r6_outer_array_split_write_other",
        &format!("{oa}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let o = OA([&mut x, &mut y])\n    let q: &mut i64 = &mut *o.a[0]\n    y = 5i64\n    *q = 6i64\n    let n: i64 = *q\n    return n + y\n}}\n"),
    );
    acc(
        "b6r6_outer_array_read_other",
        &format!("{oa}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let o = OA([&mut x, &mut y])\n    let q: &mut i64 = &mut *o.a[0]\n    let n: i64 = *o.a[1]\n    *q = 6i64\n    return n + *q\n}}\n"),
    );
    acc(
        "b6r6_nested_write_root_after_q_dead",
        &format!("{outer}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let o = Outer(Inner(&mut x), &mut y)\n    let q: &mut i64 = &mut *o.h.r\n    *q = 6i64\n    let n: i64 = *q\n    x = 5i64\n    return n + x\n}}\n"),
    );
}

// ---------------------------------------------------------------- B6-R7（GAP-03）：下标表达式常量传播（`let i = 0; arr[i as usize]`）
/// B6-R7（GAP-03 续）：R5 用常量下标精确选元素，但写成变量 `let i: i64 = 0; &mut *arr[i as usize]`
/// 时 MIR 下标是 `_8 = cast(copy _6)` 中继（`const_index` 可能缺失）→ key 退化 `[Index]` → 混合基不映射，
/// 写根旧允许（`Vec` 的 `v[i as usize]` 同）。修：`const_local_value` 沿 `const`/`cast`/`use` 链解析
/// 下标局部（唯一赋值、深度 8、无环），得到常量下标 → `[#i]` 元素 key。
/// 正例：`i=0` 时 `arr[i]` 借用 a、写 b 允许；`i=1` 时借用 b、写 a 允许；Vec 同。
#[test]
fn index_expr_const_propagation_keeps_element_loan() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    // B7-R1：本测试的 sibling-allow 用例均已改 rej（无 acc 用例）→ 移除未用闭包。
    let arr = "fn main() i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let arr: [&mut i64; 2] = [&mut a, &mut b]\n    let i: i64 = 0i64\n";
    let vec = "fn main() i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut a)\n    vec_push(v, &mut b)\n    let i: i64 = 0i64\n";
    rej(
        "b6r7_array_i0_write_a",
        &format!("{arr}    let q: &mut i64 = &mut *arr[i as usize]\n    a = 5i64\n    *q = 6i64\n    return a\n}}\n"),
    );
    rej(
        "b6r7_array_i1_write_b",
        "fn main() i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let arr: [&mut i64; 2] = [&mut a, &mut b]\n    let i: i64 = 1i64\n    let q: &mut i64 = &mut *arr[i as usize]\n    b = 5i64\n    *q = 6i64\n    return b\n}\n",
    );
    rej(
        "b6r7_vec_i0_write_a",
        &format!("{vec}    let q: &mut i64 = &mut *v[i as usize]\n    a = 5i64\n    *q = 6i64\n    return a\n}}\n"),
    );
    rej(
        "b6r7_vec_i1_write_b",
        "fn main() i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut a)\n    vec_push(v, &mut b)\n    let i: i64 = 1i64\n    let q: &mut i64 = &mut *v[i as usize]\n    b = 5i64\n    *q = 6i64\n    return b\n}\n",
    );
    rej(
        "b6r7_array_i0_write_b",
        &format!("{arr}    let q: &mut i64 = &mut *arr[i as usize]\n    b = 5i64\n    *q = 6i64\n    let n: i64 = *q\n    return n + b\n}}\n"),
    );
    rej(
        "b6r7_array_i1_write_a",
        "fn main() i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let arr: [&mut i64; 2] = [&mut a, &mut b]\n    let i: i64 = 1i64\n    let q: &mut i64 = &mut *arr[i as usize]\n    a = 5i64\n    *q = 6i64\n    let n: i64 = *q\n    return n + a\n}\n",
    );
    rej(
        "b6r7_vec_i0_write_b",
        &format!("{vec}    let q: &mut i64 = &mut *v[i as usize]\n    b = 5i64\n    *q = 6i64\n    let n: i64 = *q\n    return n + b\n}}\n"),
    );
    rej(
        "b6r7_vec_i1_write_a",
        "fn main() i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut a)\n    vec_push(v, &mut b)\n    let i: i64 = 1i64\n    let q: &mut i64 = &mut *v[i as usize]\n    a = 5i64\n    *q = 6i64\n    let n: i64 = *q\n    return n + a\n}\n",
    );
}

// ---------------------------------------------------------------- B6-R8（GAP-03）：嵌套枚举 payload + 结构体字段里的 Vec
/// B6-R8（GAP-03 续）：① 嵌套枚举 payload `enum E { A(Inner) }`：match 绑定 `E::A(h)` 的 h 是聚合局部
/// （`h = payload(e, v, f) -> Inner`），`&mut *h.r` 旧挂 root=h（e 死后脱钩）→ 写 x 旧允许；
/// ② 结构体字段里的 Vec：`struct VS { v: Vec<&mut i64> }` 的 `vec_push(s.v, &mut a)` 旧只认裸 Vec 局部；
/// `&mut *s.v[0]` 写 a（`s.v[1]`/b 同）旧允许。
/// 修：`enum_base` 值改为 `(内层前缀, 基)` 列表（聚合 Enum 时从 payload 操作数聚合局部取 `field_list`），
/// `EnumPayload` 绑到聚合局部时把内层前缀传播为字段基（祖先补 e）；Vec 映射键改 `(根, 字段前缀)`，
/// `key_from_projections` 识别 `ptr`+Deref 前导（`*s.v[0]`→`[Field v,#0]`）。
/// 正例：嵌套枚举写另一字段 y；arm 内读 `*h.r`；`s.v[0]` 时写/读 `s.v[1]`；q 死后再写根。
/// **B7-R1 更正**：q 借一个元素期间写**兄弟元素根**（`b`/`y`）旧允——rustc 拒（同聚合仍活跃）；现改拒（见 R1）。
#[test]
fn enum_nested_payload_and_field_vec_keep_base_loans() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let en = "struct Inner {\n    r: &mut i64\n}\nenum E {\n    A(Inner),\n    B\n}\n";
    let vs = "struct VS {\n    v: Vec<&mut i64>\n}\n";
    rej(
        "b6r8_nested_enum_write_root",
        &format!("{en}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let e = E::A(Inner(&mut x))\n    let q: &mut i64 = match e {{\n        E::A(h) => &mut *h.r,\n        E::B => &mut y\n    }}\n    x = 5i64\n    *q = 6i64\n    return x\n}}\n"),
    );
    rej(
        "b6r8_enum_two_level_write_root",
        "struct Inner {\n    r: &mut i64\n}\nstruct Mid {\n    h: Inner,\n    k: &mut i64\n}\nenum E {\n    A(Mid),\n    B\n}\nfn main() i64 {\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let e = E::A(Mid(Inner(&mut x), &mut y))\n    let q: &mut i64 = match e {\n        E::A(m) => &mut *m.h.r,\n        E::B => &mut y\n    }\n    x = 5i64\n    *q = 6i64\n    return x\n}\n",
    );
    rej(
        "b6r8_field_vec_first_write_root",
        &format!("{vs}fn main() i64 {{\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut s = VS(vec_new())\n    vec_push(s.v, &mut a)\n    vec_push(s.v, &mut b)\n    let q: &mut i64 = &mut *s.v[0]\n    a = 5i64\n    *q = 6i64\n    return a\n}}\n"),
    );
    rej(
        "b6r8_field_vec_second_write_root",
        &format!("{vs}fn main() i64 {{\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut s = VS(vec_new())\n    vec_push(s.v, &mut a)\n    vec_push(s.v, &mut b)\n    let q: &mut i64 = &mut *s.v[1]\n    b = 5i64\n    *q = 6i64\n    return b\n}}\n"),
    );
    acc(
        "b6r8_nested_enum_split_write_y",
        &format!("{en}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let e = E::A(Inner(&mut x))\n    let q: &mut i64 = match e {{\n        E::A(h) => &mut *h.r,\n        E::B => &mut y\n    }}\n    *q = 6i64\n    let n: i64 = *q\n    y = 5i64\n    return n + y\n}}\n"),
    );
    acc(
        "b6r8_nested_enum_read_arm",
        &format!("{en}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let e = E::A(Inner(&mut x))\n    let n: i64 = match e {{\n        E::A(h) => *h.r,\n        E::B => 0i64\n    }}\n    return n\n}}\n"),
    );
    rej(
        "b6r8_field_vec_split_write_other",
        &format!("{vs}fn main() i64 {{\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut s = VS(vec_new())\n    vec_push(s.v, &mut a)\n    vec_push(s.v, &mut b)\n    let q: &mut i64 = &mut *s.v[0]\n    b = 5i64\n    *q = 6i64\n    let n: i64 = *q\n    return n + b\n}}\n"),
    );
    acc(
        "b6r8_field_vec_read_other",
        &format!("{vs}fn main() i64 {{\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut s = VS(vec_new())\n    vec_push(s.v, &mut a)\n    vec_push(s.v, &mut b)\n    let q: &mut i64 = &mut *s.v[0]\n    let n: i64 = *s.v[1]\n    *q = 6i64\n    return n + *q\n}}\n"),
    );
}

// ---------------------------------------------------------------- B6-R14（GAP-03）：运行时下标 + 多基聚合保守化
/// B6-R14（GAP-03 续）：**运行时下标（无法常量解析的 Index）在混合基数组 / 引用元素 Vec 上保守全基**。
/// 旧：`let q = &mut *arr[i]`（i 为参数/运行时值）在 `arr: [&mut i64; 2]` 上按最后元素基或整体路径挂事实，
/// 写/读 `a`、`b`、`arr[0]`、`vec_push(v,..)`、`vec_len(v)` 等旧允许（Rust 因 i 未知按整聚合借用，全部拒绝）。
/// 修（`check.rs` 创建期）：key 为 `[Index]` 且多基未解析时，补建「整聚合代理事实」（root=聚合根，path=聚合字段前缀，
/// 覆盖 arr[i]/arr[0]/v[0]/len/push 等整聚合访问）+「逐元素基事实」（root=a/b，祖先 [聚合]++;
/// 覆盖写/读 a、b、共享动态借用写 a）。`*q` 读写仍允许（多事实歧义 → 走 probe 自身）。
/// 正例：仅 `*q=6`；q 最后一次使用后再写 a/b；结构体 `s.v[i]` 借用期间写兄弟字段 `s.x`；q 未使用（NLL）。
#[test]
fn runtime_index_multi_base_reborrow_keeps_element_loans() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let arr = "fn f(i: u64) i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut arr: [&mut i64; 2] = [&mut a, &mut b]\n";
    let vec = "fn f(i: u64) i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut a)\n    vec_push(v, &mut b)\n";
    let tail = "    return 0\n}\nfn main() i64 {\n    let n: i64 = f(0u64)\n    return n\n}\n";
    let fs = "struct FS {\n    v: Vec<&mut i64>,\n    x: i64\n}\nfn f(i: u64) i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut c: i64 = 3i64\n    let mut s = FS(vec_new(), 0i64)\n    vec_push(s.v, &mut a)\n    vec_push(s.v, &mut b)\n";
    // 拒绝：运行时下标 q 活跃期间写/读任一元基、整体/元素访问、push/len。
    rej(
        "b6r14_arr_first_write_root",
        &format!("{arr}    let q: &mut i64 = &mut *arr[i]\n    a = 5i64\n    *q = 6i64\n{tail}"),
    );
    rej(
        "b6r14_arr_second_write_root",
        &format!("{arr}    let q: &mut i64 = &mut *arr[i]\n    b = 5i64\n    *q = 6i64\n{tail}"),
    );
    rej(
        "b6r14_arr_read_first_while_q",
        &format!("{arr}    let q: &mut i64 = &mut *arr[i]\n    let x: i64 = a\n    *q = 6i64\n    return x\n}}\nfn main() i64 {{\n    let n: i64 = f(0u64)\n    return n\n}}\n"),
    );
    rej(
        "b6r14_arr_elem_write_while_q",
        &format!("{arr}    let mut c: i64 = 3i64\n    let q: &mut i64 = &mut *arr[i]\n    arr[0] = &mut c\n    *q = 6i64\n{tail}"),
    );
    rej(
        "b6r14_arr_dyn_read_while_q",
        &format!("{arr}    let q: &mut i64 = &mut *arr[i]\n    let x: i64 = *arr[i]\n    *q = 6i64\n    return x\n}}\nfn main() i64 {{\n    let n: i64 = f(0u64)\n    return n\n}}\n"),
    );
    rej(
        "b6r14_vec_first_write_root",
        &format!("{vec}    let q: &mut i64 = &mut *v[i]\n    a = 5i64\n    *q = 6i64\n{tail}"),
    );
    rej(
        "b6r14_vec_second_write_root",
        &format!("{vec}    let q: &mut i64 = &mut *v[i]\n    b = 5i64\n    *q = 6i64\n{tail}"),
    );
    rej(
        "b6r14_vec_push_while_q",
        &format!("{vec}    let mut c: i64 = 3i64\n    let q: &mut i64 = &mut *v[i]\n    vec_push(v, &mut c)\n    *q = 6i64\n{tail}"),
    );
    rej(
        "b6r14_vec_len_while_q",
        &format!("{vec}    let q: &mut i64 = &mut *v[i]\n    let n: u64 = vec_len(v)\n    *q = 6i64\n    return n as i64\n}}\nfn main() i64 {{\n    let n: i64 = f(0u64)\n    return n\n}}\n"),
    );
    rej(
        "b6r14_shared_dyn_write_root",
        &format!("{arr}    let q: &i64 = &*arr[i]\n    a = 5i64\n    return *q\n}}\nfn main() i64 {{\n    let n: i64 = f(0u64)\n    return n\n}}\n"),
    );
    // 正例：仅 *q 读写；q 末次使用后再写根；兄弟字段 s.x；q 未使用（NLL）；plain 数组 q 死后再写。
    acc(
        "b6r14_arr_q_write_only",
        &format!("{arr}    let q: &mut i64 = &mut *arr[i]\n    *q = 6i64\n{tail}"),
    );
    acc(
        "b6r14_arr_after_q_scope",
        &format!("{arr}    let q: &mut i64 = &mut *arr[i]\n    *q = 6i64\n    a = 5i64\n    b = 7i64\n{tail}"),
    );
    acc(
        "b6r14_vec_q_write_only",
        &format!("{vec}    let q: &mut i64 = &mut *v[i]\n    *q = 6i64\n{tail}"),
    );
    acc(
        "b6r14_vec_after_q_scope",
        &format!("{vec}    let q: &mut i64 = &mut *v[i]\n    *q = 6i64\n    a = 5i64\n{tail}"),
    );
    acc(
        "b6r14_field_vec_disjoint_sibling",
        &format!("{fs}    let q: &mut i64 = &mut *s.v[i]\n    s.x = 5i64\n    *q = 6i64\n    return s.x\n}}\nfn main() i64 {{\n    let n: i64 = f(0u64)\n    return n\n}}\n"),
    );
    acc(
        "b6r14_unused_q_write_root",
        &format!("{arr}    let q: &mut i64 = &mut *arr[i]\n    a = 5i64\n{tail}"),
    );
    acc(
        "b6r14_plain_arr_after_q_scope",
        "fn f(i: u64) i64 {\n    let mut arr: [i64; 2] = [1i64, 2i64]\n    let q: &mut i64 = &mut arr[i]\n    *q = 6i64\n    arr[0] = 5i64\n    return arr[0]\n}\nfn main() i64 {\n    let n: i64 = f(0u64)\n    return n\n}\n",
    );
}

// ---------------------------------------------------------------- B6-R15（GAP-03）：聚合/字段/Vec 重赋值——清旧映射、结束旧贷款、保留新贷款
/// B6-R15（GAP-03 续）：**重赋值后旧元素映射/旧贷款残留**——
/// ① `s.v = vec_new()` / `v = vec_new()` / `s = S(vec_new())`：旧 Vec 元素映射未清、推入计数沿用旧值 →
///    `s.v[0]` 仍映射旧基（漏报新元素写/误报旧元素写）；
/// ② `s = P(&mut x, &mut y)`（聚合重赋值）：NLL 在聚合赋值前把「holder=目标局部」的新贷款提前释放 →
///    `s` 之后仍用（`*s.a=6`）时写 `x` 旧允许；旧 z/w 贷款也不结束（或误留）。
/// 修：`check.rs` scan 期识别 Vec 重置（含 `_t=vec_new(); v=_t` fresh 形态）、字段/Vec/聚合重赋值清旧映射并
/// 传播新映射；liveness 把聚合赋值目标计为 use；run 期对重赋值的旧事实按「新根/字段前缀/holder」结束。
/// 正例：旧 z/w/a/x 写允许（旧贷款结束）；新贷款保持（写新 x/y/b/z 拒）；s 未用 → 新贷款 NLL 结束。
#[test]
fn reassign_resets_stale_element_loans_and_keeps_new() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let sv = "struct SV {\n    v: Vec<&mut i64>\n}\n";
    let sa = "struct SA {\n    a: [&mut i64; 2]\n}\n";
    let sp = "struct SP {\n    a: &mut i64,\n    b: &mut i64\n}\n";
    // ① 字段 Vec 重置：旧 a 结束、新 b 持有；`s.v[0]` 应指向 b。
    rej(
        "b6r15_field_vec_reset_new_b",
        &format!("{sv}fn main() i64 {{\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut s = SV(vec_new())\n    vec_push(s.v, &mut a)\n    s.v = vec_new()\n    vec_push(s.v, &mut b)\n    let q: &mut i64 = &mut *s.v[0]\n    b = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b6r15_field_vec_reset_old_a",
        &format!("{sv}fn main() i64 {{\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut s = SV(vec_new())\n    vec_push(s.v, &mut a)\n    s.v = vec_new()\n    vec_push(s.v, &mut b)\n    let q: &mut i64 = &mut *s.v[0]\n    a = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    // ② 裸 Vec 重置（`v = vec_new()` lowering 为 `_t = vec_new(); v = _t`）。
    rej(
        "b6r15_bare_vec_reset_new_b",
        "fn main() i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut a)\n    v = vec_new()\n    vec_push(v, &mut b)\n    let q: &mut i64 = &mut *v[0]\n    b = 5i64\n    *q = 6i64\n    return 0\n}\n",
    );
    acc(
        "b6r15_bare_vec_reset_old_a",
        "fn main() i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut a)\n    v = vec_new()\n    vec_push(v, &mut b)\n    let q: &mut i64 = &mut *v[0]\n    a = 5i64\n    *q = 6i64\n    return 0\n}\n",
    );
    // ③ 父结构体重赋值：`s = S(vec_new())`。
    rej(
        "b6r15_struct_reassign_new_b",
        &format!("{sv}fn main() i64 {{\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut s = SV(vec_new())\n    vec_push(s.v, &mut a)\n    s = SV(vec_new())\n    vec_push(s.v, &mut b)\n    let q: &mut i64 = &mut *s.v[0]\n    b = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b6r15_struct_reassign_old_a",
        &format!("{sv}fn main() i64 {{\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut s = SV(vec_new())\n    vec_push(s.v, &mut a)\n    s = SV(vec_new())\n    vec_push(s.v, &mut b)\n    let q: &mut i64 = &mut *s.v[0]\n    a = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    // ④ 聚合引用重赋值：`s = P(&mut x, &mut y)`——新贷款保持（s 之后仍用）、旧 z/w 贷款结束；s 未用 → 新贷款也结束。
    rej(
        "b6r15_ref_reassign_new_x",
        &format!("{sp}fn main() i64 {{\n    let mut z: i64 = 1i64\n    let mut w: i64 = 2i64\n    let mut x: i64 = 3i64\n    let mut y: i64 = 4i64\n    let mut s = SP(&mut z, &mut w)\n    s = SP(&mut x, &mut y)\n    x = 5i64\n    *s.a = 6i64\n    return 0\n}}\n"),
    );
    rej(
        "b6r15_ref_reassign_new_y",
        &format!("{sp}fn main() i64 {{\n    let mut z: i64 = 1i64\n    let mut w: i64 = 2i64\n    let mut x: i64 = 3i64\n    let mut y: i64 = 4i64\n    let mut s = SP(&mut z, &mut w)\n    s = SP(&mut x, &mut y)\n    y = 5i64\n    *s.a = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b6r15_ref_reassign_old_z",
        &format!("{sp}fn main() i64 {{\n    let mut z: i64 = 1i64\n    let mut w: i64 = 2i64\n    let mut x: i64 = 3i64\n    let mut y: i64 = 4i64\n    let mut s = SP(&mut z, &mut w)\n    s = SP(&mut x, &mut y)\n    z = 5i64\n    w = 7i64\n    *s.a = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b6r15_ref_reassign_new_x_s_unused",
        &format!("{sp}fn main() i64 {{\n    let mut z: i64 = 1i64\n    let mut w: i64 = 2i64\n    let mut x: i64 = 3i64\n    let mut y: i64 = 4i64\n    let mut s = SP(&mut z, &mut w)\n    s = SP(&mut x, &mut y)\n    x = 5i64\n    return 0\n}}\n"),
    );
    // ⑤ 字段数组重赋值 `s.a = [&mut z,&mut w]` 与整结构重赋值 `s = S([&mut z,&mut w])`。
    rej(
        "b6r15_field_arr_reassign_new_z",
        &format!("{sa}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let mut z: i64 = 3i64\n    let mut w: i64 = 4i64\n    let mut s = SA([&mut x, &mut y])\n    s.a = [&mut z, &mut w]\n    let q: &mut i64 = &mut *s.a[0]\n    z = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b6r15_field_arr_reassign_old_x",
        &format!("{sa}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let mut z: i64 = 3i64\n    let mut w: i64 = 4i64\n    let mut s = SA([&mut x, &mut y])\n    s.a = [&mut z, &mut w]\n    let q: &mut i64 = &mut *s.a[0]\n    x = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    rej(
        "b6r15_struct_arr_reassign_new_z",
        &format!("{sa}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let mut z: i64 = 3i64\n    let mut w: i64 = 4i64\n    let mut s = SA([&mut x, &mut y])\n    s = SA([&mut z, &mut w])\n    z = 5i64\n    *s.a[0] = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b6r15_struct_arr_reassign_old_x",
        &format!("{sa}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let mut z: i64 = 3i64\n    let mut w: i64 = 4i64\n    let mut s = SA([&mut x, &mut y])\n    s = SA([&mut z, &mut w])\n    x = 5i64\n    *s.a[0] = 6i64\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B6-R16（GAP-03）：移动/字段移动——贷款持有者重挂到目标
/// B6-R16（GAP-03 续）：**移动后贷款持有者重挂**——`v = w`（Vec 局部移动）、`s.v = w`（Vec 移到字段）、
/// `s = s2`（聚合移动）后，源事实 holder 旧为源局部（源被移动后其贷款随源 NLL 结束）→ 目标持有引用却无事实：
/// `s = s2; x=5; *s.a=6` 写新 x 旧允许、`v=w; ...; b=5` 写新 b 旧允许。
/// 修：① 赋值顺序扫描把 holder==源 的事实改挂到目标（字段移动同时把字段前缀拼到 `holder_path`），重算 `holder_base`；
/// ② NLL：Vec/聚合的 `Use(p)` 移动赋值把目标计 use（目标重赋值前可能“未活跃”，否则新事实在赋值前被释放）；
/// ③ 运行期重赋值结束旧贷款时按「新根」保留重挂的新事实（Vec/字段/聚合），旧根事实结束。
/// 正例：旧 z/w/a 写允许（旧贷款结束）；s 未用 → 新贷款 NLL 结束；新贷款在 s/v 仍用时保持。
#[test]
fn move_rehomes_ref_loans_to_holder() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let sv = "struct SV {\n    v: Vec<&mut i64>\n}\n";
    let sp = "struct SP {\n    a: &mut i64,\n    b: &mut i64\n}\n";
    // ① Vec 局部移动 `v = w`
    rej(
        "b6r16_vec_move_new_b",
        "fn main() i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut a)\n    let mut w: Vec<&mut i64> = vec_new()\n    vec_push(w, &mut b)\n    v = w\n    let q: &mut i64 = &mut *v[0]\n    b = 5i64\n    *q = 6i64\n    return 0\n}\n",
    );
    acc(
        "b6r16_vec_move_old_a",
        "fn main() i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut a)\n    let mut w: Vec<&mut i64> = vec_new()\n    vec_push(w, &mut b)\n    v = w\n    let q: &mut i64 = &mut *v[0]\n    a = 5i64\n    *q = 6i64\n    return 0\n}\n",
    );
    // ② Vec 移到字段 `s.v = w`
    rej(
        "b6r16_field_vec_move_new_b",
        &format!("{sv}fn main() i64 {{\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut s = SV(vec_new())\n    vec_push(s.v, &mut a)\n    let mut w: Vec<&mut i64> = vec_new()\n    vec_push(w, &mut b)\n    s.v = w\n    let q: &mut i64 = &mut *s.v[0]\n    b = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b6r16_field_vec_move_old_a",
        &format!("{sv}fn main() i64 {{\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut s = SV(vec_new())\n    vec_push(s.v, &mut a)\n    let mut w: Vec<&mut i64> = vec_new()\n    vec_push(w, &mut b)\n    s.v = w\n    let q: &mut i64 = &mut *s.v[0]\n    a = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    // ③ 聚合移动 `s = s2`（引用字段）
    rej(
        "b6r16_struct_move_new_x",
        &format!("{sp}fn main() i64 {{\n    let mut z: i64 = 1i64\n    let mut w: i64 = 2i64\n    let mut x: i64 = 3i64\n    let mut y: i64 = 4i64\n    let mut s = SP(&mut z, &mut w)\n    let mut s2 = SP(&mut x, &mut y)\n    s = s2\n    x = 5i64\n    *s.a = 6i64\n    return 0\n}}\n"),
    );
    rej(
        "b6r16_struct_move_new_y",
        &format!("{sp}fn main() i64 {{\n    let mut z: i64 = 1i64\n    let mut w: i64 = 2i64\n    let mut x: i64 = 3i64\n    let mut y: i64 = 4i64\n    let mut s = SP(&mut z, &mut w)\n    let mut s2 = SP(&mut x, &mut y)\n    s = s2\n    y = 5i64\n    *s.a = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b6r16_struct_move_old_z",
        &format!("{sp}fn main() i64 {{\n    let mut z: i64 = 1i64\n    let mut w: i64 = 2i64\n    let mut x: i64 = 3i64\n    let mut y: i64 = 4i64\n    let mut s = SP(&mut z, &mut w)\n    let mut s2 = SP(&mut x, &mut y)\n    s = s2\n    z = 5i64\n    w = 7i64\n    *s.a = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b6r16_struct_move_new_x_unused",
        &format!("{sp}fn main() i64 {{\n    let mut z: i64 = 1i64\n    let mut w: i64 = 2i64\n    let mut x: i64 = 3i64\n    let mut y: i64 = 4i64\n    let mut s = SP(&mut z, &mut w)\n    let mut s2 = SP(&mut x, &mut y)\n    s = s2\n    x = 5i64\n    return 0\n}}\n"),
    );
    // ④ 聚合移动 `s = s2`（Vec 字段）
    rej(
        "b6r16_struct_vec_move_new_b",
        &format!("{sv}fn main() i64 {{\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut s = SV(vec_new())\n    vec_push(s.v, &mut a)\n    let mut s2 = SV(vec_new())\n    vec_push(s2.v, &mut b)\n    s = s2\n    let q: &mut i64 = &mut *s.v[0]\n    b = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b6r16_struct_vec_move_old_a",
        &format!("{sv}fn main() i64 {{\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut s = SV(vec_new())\n    vec_push(s.v, &mut a)\n    let mut s2 = SV(vec_new())\n    vec_push(s2.v, &mut b)\n    s = s2\n    let q: &mut i64 = &mut *s.v[0]\n    a = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    // ⑤ 嵌套字段里的 Vec 移动 `o.v = w`
    rej(
        "b6r16_field_inner_vec_move_new_b",
        "struct Inner {\n    v: Vec<&mut i64>\n}\nfn main() i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut o = Inner(vec_new())\n    vec_push(o.v, &mut a)\n    let mut w: Vec<&mut i64> = vec_new()\n    vec_push(w, &mut b)\n    o.v = w\n    let q: &mut i64 = &mut *o.v[0]\n    b = 5i64\n    *q = 6i64\n    return 0\n}\n",
    );
    acc(
        "b6r16_field_inner_vec_move_old_a",
        "struct Inner {\n    v: Vec<&mut i64>\n}\nfn main() i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut o = Inner(vec_new())\n    vec_push(o.v, &mut a)\n    let mut w: Vec<&mut i64> = vec_new()\n    vec_push(w, &mut b)\n    o.v = w\n    let q: &mut i64 = &mut *o.v[0]\n    a = 5i64\n    *q = 6i64\n    return 0\n}\n",
    );
}

// ---------------------------------------------------------------- B6-R17（GAP-03）：多级移动链——只重挂当前值事实（陈旧旧事实不重挂）
/// B6-R17（GAP-03 续）：**多级移动链的“陈旧事实重挂”**——`a = b; c = a` 时静态重挂把 holder==a 的事实
/// 全部改挂 c，但其中还混着 a **旧值**已被丢弃的贷款事实（`a` 首次持有的 z/w）：旧事实被挂到 c 且
/// `c = a` 时按“新根”保留 → 写旧 z 误报；修复：重挂只针对**源当前映射根**的事实（源 `field_base`/`ref_bases`
/// 根；无映射如 `Holder<&dyn>` 时退回全量），旧事实保持 holder=源并在 `a = b` 时结束。
/// 同时回归 R16 边界：`s = S(v2)`（Vec 局部作聚合实参）、`v = w` 后 `vec_push` 计数传递、
/// `Holder<&dyn>` 聚合移动（旧 c 析构允许 / 新 c2 析构拒绝）。
#[test]
fn move_chain_does_not_rehome_stale_loans() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let sp = "struct SP {\n    a: &mut i64,\n    b: &mut i64\n}\n";
    // ① 多级移动链 `a=b; c=a`：x 写拒（c 持有 &mut x）；旧 z/p 写允（陈旧事实不重挂/旧值结束）。
    let chain_body = "    let mut z: i64 = 1i64\n    let mut w: i64 = 2i64\n    let mut x: i64 = 3i64\n    let mut y: i64 = 4i64\n    let mut p: i64 = 5i64\n    let mut q: i64 = 6i64\n    let mut a = SP(&mut z, &mut w)\n    let mut b = SP(&mut x, &mut y)\n    a = b\n    let mut c = SP(&mut p, &mut q)\n    c = a\n";
    rej(
        "b6r17_chain_x",
        &format!(
            "{sp}fn main() i64 {{\n{chain_body}    x = 5i64\n    *c.a = 6i64\n    return 0\n}}\n"
        ),
    );
    acc(
        "b6r17_chain_old_z_p",
        &format!("{sp}fn main() i64 {{\n{chain_body}    z = 5i64\n    p = 7i64\n    *c.a = 6i64\n    return 0\n}}\n"),
    );
    // ② `s = S(v2)`：Vec 局部作聚合实参再移动到字段；b 写拒、旧 a 允。
    let sv = "struct SV {\n    v: Vec<&mut i64>\n}\n";
    rej(
        "b6r17_struct_vec_arg_new_b",
        &format!("{sv}fn main() i64 {{\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut s = SV(vec_new())\n    vec_push(s.v, &mut a)\n    let mut v2: Vec<&mut i64> = vec_new()\n    vec_push(v2, &mut b)\n    s = SV(v2)\n    let q: &mut i64 = &mut *s.v[0]\n    b = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b6r17_struct_vec_arg_old_a",
        &format!("{sv}fn main() i64 {{\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut s = SV(vec_new())\n    vec_push(s.v, &mut a)\n    let mut v2: Vec<&mut i64> = vec_new()\n    vec_push(v2, &mut b)\n    s = SV(v2)\n    let q: &mut i64 = &mut *s.v[0]\n    a = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    // ③ `v = w` 后继续 `vec_push`：计数传递正确（v[0]=b、v[1]=c）；旧 a 允。
    rej(
        "b6r17_vec_move_push_new_c",
        "fn main() i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut c: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut a)\n    let mut w: Vec<&mut i64> = vec_new()\n    vec_push(w, &mut b)\n    v = w\n    vec_push(v, &mut c)\n    let q: &mut i64 = &mut *v[1]\n    c = 5i64\n    *q = 6i64\n    return 0\n}\n",
    );
    rej(
        "b6r17_vec_move_push_new_b",
        "fn main() i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut c: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut a)\n    let mut w: Vec<&mut i64> = vec_new()\n    vec_push(w, &mut b)\n    v = w\n    vec_push(v, &mut c)\n    let q: &mut i64 = &mut *v[0]\n    b = 5i64\n    *q = 6i64\n    return 0\n}\n",
    );
    acc(
        "b6r17_vec_move_push_old_a",
        "fn main() i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut c: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut a)\n    let mut w: Vec<&mut i64> = vec_new()\n    vec_push(w, &mut b)\n    v = w\n    vec_push(v, &mut c)\n    let q: &mut i64 = &mut *v[0]\n    a = 5i64\n    *q = 6i64\n    return 0\n}\n",
    );
    // ④ `Holder<&dyn Trait>` 聚合移动：旧 c 析构允许（旧贷款结束）；新 c2 析构拒绝（h 仍持有 c2）。
    let dyn_hdr = "trait Op {\n    fn run(&self, x: i64) i64\n}\nstruct S {\n    s: String\n}\nimpl Op for S {\n    fn run(&self, x: i64) i64 {\n        return string_len(self.s) as i64 + x\n    }\n}\nstruct Holder {\n    op: &dyn Op\n}\n";
    rej(
        "b6r17_holder_move_drop_new_c2",
        &format!("{dyn_hdr}fn main() i64 {{\n    let c: S = S(string_from(\"abcd\"))\n    let mut h: Holder = Holder(&c as &dyn Op)\n    let c2: S = S(string_from(\"efgh\"))\n    let mut h2: Holder = Holder(&c2 as &dyn Op)\n    h = h2\n    drop(c2)\n    if h.op.run(1i64) != 5i64 {{\n        return 1i64\n    }}\n    return 0\n}}\n"),
    );
    acc(
        "b6r17_holder_move_drop_old_c",
        &format!("{dyn_hdr}fn main() i64 {{\n    let c: S = S(string_from(\"abcd\"))\n    let mut h: Holder = Holder(&c as &dyn Op)\n    let c2: S = S(string_from(\"efgh\"))\n    let mut h2: Holder = Holder(&c2 as &dyn Op)\n    h = h2\n    drop(c)\n    if h.op.run(1i64) != 5i64 {{\n        return 1i64\n    }}\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B6-R18（GAP-03）：字段到字段 Vec 移动 `sa.v = sb.v`（含嵌套）
/// B6-R18（GAP-03 续）：**字段到字段的 Vec 移动**——`sa.v = sb.v` lowering 为 `_11 = _7.v; drop(_3.v); _3.v = _11`：
/// R18 前 ① `_11 = <字段 Vec>` 未复制 `(sb,[Field v])` 的元素映射（目标标歧义）；② 字段清理把旧 `field_list`
/// 项删掉 → 旧 a 事实 `holder_path` 为空，字段重赋值按前缀结束旧贷款漏杀 → `a=5` 误报；新 b 无映射 → `b=5`
/// 漏报（q 回退 holder_base 旧 a）。
/// 修：① `target_is_vec` 识别纯字段 Vec 源（`sb.v`/`o.i.v`）复制元素映射/计数/歧义与其 `field_list`；
/// ② 静态重挂新增 `_11 = _7.v`：sb 在字段前缀下的 ref 事实改挂 `_11`（hp 去前缀、ancestors+=sb），随后
/// `_3.v = _11` 的字段移动再挂到 sa（hp 拼回字段前缀）→ 新贷款保持到 sa 最后使用；
/// ③ 字段重赋值结束旧事实：hp 前缀匹配 **或 hp 为空** 且 root 不在新根集（旧 field_list 已清时的旧事实）。
/// 覆盖 `sa.v=sb.v`（b 拒/旧 a 允；sa 仍用写 b 拒；sa 最后使用后写 b 允）与嵌套 `o.i.v=sb.v`。
#[test]
fn field_to_field_vec_move_rehomes() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let sv = "struct SV {\n    v: Vec<&mut i64>\n}\n";
    let f2f = "fn main() i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut sa = SV(vec_new())\n    vec_push(sa.v, &mut a)\n    let mut sb = SV(vec_new())\n    vec_push(sb.v, &mut b)\n    sa.v = sb.v\n";
    rej(
        "b6r18_field_to_field_new_b",
        &format!("{sv}{f2f}    let q: &mut i64 = &mut *sa.v[0]\n    b = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    rej(
        "b6r18_field_to_field_new_b_live_sa",
        &format!(
            "{sv}{f2f}    b = 5i64\n    let n: u64 = vec_len(sa.v)\n    return n as i64\n}}\n"
        ),
    );
    acc(
        "b6r18_field_to_field_old_a",
        &format!("{sv}{f2f}    let q: &mut i64 = &mut *sa.v[0]\n    a = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b6r18_field_to_field_b_after_last_use",
        &format!(
            "{sv}{f2f}    let n: u64 = vec_len(sa.v)\n    b = 5i64\n    return n as i64\n}}\n"
        ),
    );
    let inner = "struct Inner {\n    v: Vec<&mut i64>\n}\nstruct Outer {\n    i: Inner\n}\n";
    let nested = "fn main() i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut o = Outer(Inner(vec_new()))\n    vec_push(o.i.v, &mut a)\n    let mut sb = Inner(vec_new())\n    vec_push(sb.v, &mut b)\n    o.i.v = sb.v\n";
    rej(
        "b6r18_nested_field_to_field_new_b",
        &format!("{inner}{nested}    let q: &mut i64 = &mut *o.i.v[0]\n    b = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b6r18_nested_field_to_field_old_a",
        &format!("{inner}{nested}    let q: &mut i64 = &mut *o.i.v[0]\n    a = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B6-R19（GAP-03）：字段到字段数组/聚合移动 `sa.a = sb.a`（含嵌套）
/// B6-R19（GAP-03 续）：**字段到字段数组/聚合移动**——与 Vec 不同，`sa.a = sb.a`（`[&mut i64; 2]` 字段）
/// 是**单条** MIR `_5.a = _9.a`（RHS 为字段地点 `Use(p)` 非空投影，无临时）：R19 前字段分支只处理
/// RHS 空投影（局部/临时），字段源既不复制映射（q 不指向 y1 → 写 y1 漏报），旧 x1 事实 hp=[] 也不
/// 被正确关联。修：字段目标分支识别纯字段 RHS（源 `sb`、前缀 `[Field a]`）复制 `field_base`/
/// `field_list`/计数/歧义到 `(root, 前缀+尾部)`；post-pass 把源字段前缀下的事实重挂到目标（hp=前缀+旧尾、
/// ancestors+=源）；运行期字段杀 new_roots 取源字段映射根 + 重挂事实根（旧 x1/x2 结束、新 y1/y2 保留）。
/// 覆盖 `sa.a=sb.a`（y1/y2 写拒、旧 x1 允、兄弟下标写允）与嵌套 `o.i.a=sb.a`。
#[test]
fn field_to_field_array_move_rehomes() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let sa = "struct SA {\n    a: [&mut i64; 2]\n}\n";
    let f2f = "fn main() i64 {\n    let mut x1: i64 = 1i64\n    let mut x2: i64 = 2i64\n    let mut y1: i64 = 3i64\n    let mut y2: i64 = 4i64\n    let mut sa = SA([&mut x1, &mut x2])\n    let mut sb = SA([&mut y1, &mut y2])\n    sa.a = sb.a\n";
    rej(
        "b6r19_field_arr_new_y1",
        &format!("{sa}{f2f}    let q: &mut i64 = &mut *sa.a[0]\n    y1 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    rej(
        "b6r19_field_arr_new_y2",
        &format!("{sa}{f2f}    let q: &mut i64 = &mut *sa.a[1]\n    y2 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b6r19_field_arr_old_x1",
        &format!("{sa}{f2f}    let q: &mut i64 = &mut *sa.a[0]\n    x1 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b6r19_field_arr_sibling_y2",
        &format!("{sa}{f2f}    let q: &mut i64 = &mut *sa.a[0]\n    y2 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    let inner = "struct Inner {\n    a: [&mut i64; 2]\n}\nstruct Outer {\n    i: Inner\n}\n";
    let nested = "fn main() i64 {\n    let mut x1: i64 = 1i64\n    let mut x2: i64 = 2i64\n    let mut y1: i64 = 3i64\n    let mut y2: i64 = 4i64\n    let mut o = Outer(Inner([&mut x1, &mut x2]))\n    let mut sb = Inner([&mut y1, &mut y2])\n    o.i.a = sb.a\n";
    rej(
        "b6r19_nested_field_arr_new_y1",
        &format!("{inner}{nested}    let q: &mut i64 = &mut *o.i.a[0]\n    y1 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b6r19_nested_field_arr_old_x1",
        &format!("{inner}{nested}    let q: &mut i64 = &mut *o.i.a[0]\n    x1 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B6-R20（GAP-03）：双重/多重引用链 `&mut **r`、`&mut ***r2`
/// B6-R20（GAP-03 续）：**引用链的基解析与重借用别名**——`r0=&mut x; r=&mut r0; q=&mut **r`：
/// R20 前 ① 新事实只经 `ref_bases` 解**一层**（q 事实 root=r0 而非 x）→ `x=5` 漏报、`r.*.*` 也映射不到 x；
/// ② 经被借用的中间引用再重借用（`r=&mut r0; q=&mut *r0`）未拒（Rust E0499）。
/// 修：① ref_bases 基与 R26 事实重写都**逐层**解引用链（`r→r0→x`、`***r2`）；② 直接解引用访问
/// （`**r` 写/读）在解析失败/经链时与派生事实冲突（祖先含被解引用中间引用）→ `r4` 拒；③ 新建事实的首祖先
/// 为被直接解引用的引用局部且该局部正被借用（非自身基事实）→ 拒（`r2/q=&mut *r0`）。
/// 正例：`**r=5; r0=&mut y; *r0=7` 允许（Rust 同，r0 已不被需要）；`q=&mut **r; *q=6` 允许。
#[test]
fn double_ref_chain_resolves_base_and_aliases() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    rej(
        "b6r20_double_ref_q_write_x",
        "fn main() i64 {\n    let mut x: i64 = 1i64\n    let mut r0: &mut i64 = &mut x\n    let r: &mut &mut i64 = &mut r0\n    let q: &mut i64 = &mut **r\n    x = 5i64\n    *q = 6i64\n    return 0\n}\n",
    );
    rej(
        "b6r20_triple_ref_q_write_x",
        "fn main() i64 {\n    let mut x: i64 = 1i64\n    let mut r0: &mut i64 = &mut x\n    let mut r1: &mut &mut i64 = &mut r0\n    let mut r2: &mut &mut &mut i64 = &mut r1\n    let q: &mut i64 = &mut ***r2\n    x = 5i64\n    *q = 6i64\n    return 0\n}\n",
    );
    rej(
        "b6r20_direct_deref_borrowed_mid",
        "fn main() i64 {\n    let mut x: i64 = 1i64\n    let mut r0: &mut i64 = &mut x\n    let r: &mut &mut i64 = &mut r0\n    let q: &mut i64 = &mut *r0\n    x = 5i64\n    *q = 6i64\n    return 0\n}\n",
    );
    rej(
        "b6r20_write_double_while_q",
        "fn main() i64 {\n    let mut x: i64 = 1i64\n    let mut r0: &mut i64 = &mut x\n    let r: &mut &mut i64 = &mut r0\n    let q: &mut i64 = &mut **r\n    **r = 5i64\n    *q = 6i64\n    return 0\n}\n",
    );
    rej(
        "b6r20_q_via_r0_write_x",
        "fn main() i64 {\n    let mut x: i64 = 1i64\n    let mut r0: &mut i64 = &mut x\n    let r: &mut &mut i64 = &mut r0\n    let q: &mut i64 = &mut *r0\n    x = 5i64\n    *q = 6i64\n    return 0\n}\n",
    );
    acc(
        "b6r20_double_ref_write_then_reassign",
        "fn main() i64 {\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let mut r0: &mut i64 = &mut x\n    let r: &mut &mut i64 = &mut r0\n    **r = 5i64\n    r0 = &mut y\n    *r0 = 7i64\n    return 0\n}\n",
    );
    acc(
        "b6r20_double_ref_q_write_only",
        "fn main() i64 {\n    let mut x: i64 = 1i64\n    let mut r0: &mut i64 = &mut x\n    let r: &mut &mut i64 = &mut r0\n    let q: &mut i64 = &mut **r\n    *q = 6i64\n    return 0\n}\n",
    );
}

// ---------------------------------------------------------------- B6-R21（IR-42 / R-12）：同函数跨轮组合——直线块 vec_push 映射
/// B6-R21（IR-42；R-12 分诊）：**同函数内先 Vec 元素借用、再 R18 字段到字段 Vec 移动**——`q=&mut *v[0]`
/// 的越界检查把后续语句放进非入口块（bb0 switch → bb1 panic / bb2 直线）；R5 起 scan 只对**入口块**
/// `vec_push` 记元素基（非入口块一律标歧义），于是 bb2 里 R18 的 `vec_push(sa.v/sb.v)` 丢映射 →
/// `sa.v=sb.v` 后旧 `a3` 事实被字段杀结束、新 `b3` 无映射：q3 重借用回退静态 `holder_base[sa]`=旧 a3 →
/// 写旧 `a3` 误报（FP）+ 写新 `b3` 漏报（FN，R18 保证失效）。
/// 修：**直线块判定**——非入口块若“避开它就无法到达任何 Return”（panic/unreachable 分支不算）且前驱 ≤1，
/// 其 `vec_push` 也按推入序号记元素基（顺序块/越界检查后的连续块）；条件/循环块仍歧义（保守）。
/// 本测试锁：同函数 R16→R18 / 仅 Vec 元素借用→R18：旧 a3 允、新 b3 拒。
#[test]
fn same_fn_vec_borrow_then_field_vec_move() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let sv = "struct SV {\n    v: Vec<&mut i64>\n}\n";
    // ① 同函数 R16（v=w; q; a=5; *q=6）→ R18 字段到字段（sa.v=sb.v）
    let combo = "fn main() i64 {\n    let mut a: i64 = 1i64\n    let mut b: i64 = 2i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut a)\n    let mut w: Vec<&mut i64> = vec_new()\n    vec_push(w, &mut b)\n    v = w\n    let q: &mut i64 = &mut *v[0]\n    a = 5i64\n    *q = 6i64\n    let mut a3: i64 = 3i64\n    let mut b3: i64 = 4i64\n    let mut sa = SV(vec_new())\n    vec_push(sa.v, &mut a3)\n    let mut sb = SV(vec_new())\n    vec_push(sb.v, &mut b3)\n    sa.v = sb.v\n    let q3: &mut i64 = &mut *sa.v[0]\n";
    acc(
        "r12_combo_old_a3_allowed",
        &format!("{sv}{combo}    a3 = 5i64\n    *q3 = 6i64\n    let n3: u64 = vec_len(sa.v)\n    b3 = 7i64\n    if n3 != 1u64 {{ return 1i64 }}\n    return 0\n}}\n"),
    );
    rej(
        "r12_combo_new_b3_rejected",
        &format!("{sv}{combo}    b3 = 5i64\n    *q3 = 6i64\n    return 0\n}}\n"),
        "b3",
    );
    // ② 仅 Vec 元素借用（q=&mut *v[0]; *q=6）→ R18
    let borrow_then = "fn main() i64 {\n    let mut a: i64 = 1i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut a)\n    let q: &mut i64 = &mut *v[0]\n    *q = 6i64\n    let mut a3: i64 = 3i64\n    let mut b3: i64 = 4i64\n    let mut sa = SV(vec_new())\n    vec_push(sa.v, &mut a3)\n    let mut sb = SV(vec_new())\n    vec_push(sb.v, &mut b3)\n    sa.v = sb.v\n    let q3: &mut i64 = &mut *sa.v[0]\n";
    acc(
        "r12_vec_elem_then_r18_old_a3_allowed",
        &format!("{sv}{borrow_then}    a3 = 5i64\n    *q3 = 6i64\n    let n3: u64 = vec_len(sa.v)\n    b3 = 7i64\n    if n3 != 1u64 {{ return 1i64 }}\n    return 0\n}}\n"),
    );
    rej(
        "r12_vec_elem_then_r18_new_b3_rejected",
        &format!("{sv}{borrow_then}    b3 = 5i64\n    *q3 = 6i64\n    return 0\n}}\n"),
        "b3",
    );
}

// ---------------------------------------------------------------- B6-R22：R20 边界回归——直接经引用局部解引用（`*r0` 读写）
/// B6-R22（R20 边界实测锁定）：R20 证据把“`*r0` 直接读写 while r0 被借”列为未系统覆盖；R22 实测确认
/// 现有 orig-probe 回退已覆盖并与 Rust 一致：`*r0` 写 while `s=&r0`（共享）或 `r=&mut r0`（可变）活跃 → 拒；
/// `*r0` 读 while `r=&mut r0` 活跃 → 拒；`*r0` 读 while `s=&r0`（共享）活跃 → 允；`r` 死后（NLL）`*r0` 读写允。
#[test]
fn direct_deref_of_borrowed_ref_local() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    rej(
        "r22_direct_write_r0_while_mut_borrowed",
        "fn main() i64 {\n    let mut x: i64 = 1i64\n    let mut r0: &mut i64 = &mut x\n    let r: &mut &mut i64 = &mut r0\n    *r0 = 5i64\n    let z: i64 = **r\n    return z - 5i64\n}\n",
        "E-BORROW-CONFLICT",
    );
    rej(
        "r22_direct_write_r0_while_shared_borrowed",
        "fn main() i64 {\n    let mut x: i64 = 1i64\n    let mut r0: &mut i64 = &mut x\n    let s = &r0\n    *r0 = 5i64\n    let z: i64 = **s\n    return z - 5i64\n}\n",
        "E-BORROW-CONFLICT",
    );
    rej(
        "r22_direct_read_r0_while_mut_borrowed",
        "fn main() i64 {\n    let mut x: i64 = 1i64\n    let mut r0: &mut i64 = &mut x\n    let r: &mut &mut i64 = &mut r0\n    let y: i64 = *r0\n    let z: i64 = **r\n    return y + z\n}\n",
        "E-BORROW-CONFLICT",
    );
    acc(
        "r22_direct_read_r0_while_shared_borrowed",
        "fn main() i64 {\n    let mut x: i64 = 1i64\n    let mut r0: &mut i64 = &mut x\n    let s = &r0\n    let y: i64 = *r0\n    let z: i64 = **s\n    return y + z\n}\n",
    );
    acc(
        "r22_direct_read_r0_mut_borrow_dead",
        "fn main() i64 {\n    let mut x: i64 = 1i64\n    let mut r0: &mut i64 = &mut x\n    let r: &mut &mut i64 = &mut r0\n    let y: i64 = *r0\n    return y\n}\n",
    );
    acc(
        "r22_direct_write_r0_mut_borrow_dead",
        "fn main() i64 {\n    let mut x: i64 = 1i64\n    let mut r0: &mut i64 = &mut x\n    let r: &mut &mut i64 = &mut r0\n    *r0 = 5i64\n    let y: i64 = *r0\n    return y - 5i64\n}\n",
    );
}

// ---------------------------------------------------------------- B6-R23（IR-43）：条件/循环多候选 `vec_push` 重借用保守多基
/// B6-R23（IR-43，P0 unsound FN，audit 3f0c90e2/P22 确认）：条件分支把 `&mut a3`/`&mut b3` 分别 push 进
/// 同一 Vec（`if flag { vec_push(sv.v,&mut a3) } else { vec_push(sv.v,&mut b3) }`），再 `q=&mut *sv.v[0]`：
/// R22 前 q 映射缺失 → `holder_base[sv]` 歧义 None → q 事实回退聚合 `sv`，写 `a3`/`b3` 均 exit 0（FN）。
/// 修：非直线块 `vec_push` 记录**候选元素基**（`vec_candidates`）；重借用经该 Vec 元素而映射缺失时，
/// 复用 R14 `dyn_whole`/`dyn_elem_bases` 生成整 Vec 代理 + 逐候选基事实 → 写任一候选基在 q 活跃时拒；
/// 条件单候选仍保守挂唯一候选（写它拒、写无关基允）；`*q` 读写允；q 死后（NLL）候选基写允。
#[test]
fn conditional_multi_candidate_vec_push_rejects_aliases() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let sv = "struct SV {\n    v: Vec<&mut i64>\n}\n";
    let cond = "fn main() i64 {\n    let mut a3: i64 = 1i64\n    let mut b3: i64 = 2i64\n    let mut flag: bool = false\n    let mut sv = SV(vec_new())\n    if flag { vec_push(sv.v, &mut a3) } else { vec_push(sv.v, &mut b3) }\n    let q: &mut i64 = &mut *sv.v[0]\n";
    // C1：else 路径（sv 持 &mut b3）→ 写 b3 拒
    rej(
        "r23_cond_multi_write_b3",
        &format!("{sv}{cond}    b3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "b3",
    );
    // C2：then 路径（sv 持 &mut a3）→ 写 a3 拒
    rej(
        "r23_cond_multi_write_a3",
        &format!("{sv}{cond}    a3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "a3",
    );
    // C3：同时写 a3/b3 → 拒（任一候选基）
    rej(
        "r23_cond_multi_write_both",
        &format!("{sv}{cond}    a3 = 5i64\n    b3 = 7i64\n    *q = 6i64\n    return 0\n}}\n"),
        "E-BORROW-CONFLICT",
    );
    // 循环单候选（L1）：`while i<1 { push a3 }` → 写 a3 拒（与 R22 一致，方向安全）
    rej(
        "r23_loop_single_write_a3",
        &format!("{sv}fn main() i64 {{\n    let mut a3: i64 = 1i64\n    let mut sv = SV(vec_new())\n    let mut i: i64 = 0i64\n    while i < 1i64 {{\n        vec_push(sv.v, &mut a3)\n        i = i + 1i64\n    }}\n    let q: &mut i64 = &mut *sv.v[0]\n    a3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "a3",
    );
    // 条件单候选：仅 push a3 → 写 a3 拒、写无关 b3 允
    rej(
        "r23_cond_single_write_a3",
        &format!("{sv}fn main() i64 {{\n    let mut a3: i64 = 1i64\n    let mut flag: bool = true\n    let mut sv = SV(vec_new())\n    if flag {{ vec_push(sv.v, &mut a3) }}\n    let q: &mut i64 = &mut *sv.v[0]\n    a3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "a3",
    );
    acc(
        "r23_cond_single_write_other_allowed",
        &format!("{sv}fn main() i64 {{\n    let mut a3: i64 = 1i64\n    let mut b3: i64 = 2i64\n    let mut flag: bool = true\n    let mut sv = SV(vec_new())\n    if flag {{ vec_push(sv.v, &mut a3) }}\n    let q: &mut i64 = &mut *sv.v[0]\n    b3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    // `*q` 写允许（无其他活跃借用）
    acc(
        "r23_cond_multi_q_write_allowed",
        &format!("{sv}{cond}    *q = 6i64\n    return 0\n}}\n"),
    );
    // q 死（NLL）后写候选基允许
    acc(
        "r23_cond_multi_after_q_dead_allowed",
        &format!("{sv}{cond}    *q = 6i64\n    a3 = 5i64\n    b3 = 7i64\n    return 0\n}}\n"),
    );
    // 写无关 c3 允许
    acc(
        "r23_cond_multi_write_unrelated_allowed",
        &format!("{sv}fn main() i64 {{\n    let mut a3: i64 = 1i64\n    let mut b3: i64 = 2i64\n    let mut c3: i64 = 3i64\n    let mut flag: bool = true\n    let mut sv = SV(vec_new())\n    if flag {{ vec_push(sv.v, &mut a3) }} else {{ vec_push(sv.v, &mut b3) }}\n    let q: &mut i64 = &mut *sv.v[0]\n    c3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B6-R24（IR-43 扩展覆盖）：条件多候选的泛化
/// B6-R24（IR-43 扩展；R23 修复的泛化回归）：条件多候选 `vec_push` 的候选基/传播机制覆盖——
/// ① 3 候选（if/else if/else）写任一候选基拒、仅 `*q`/q 死后允；② 嵌套字段 `o.i.v` 条件 push 写候选基拒；
/// ③ 条件 push 后 R18 覆盖（`sa.v=sb.v` 清旧候选，写旧 a3 允、写新 b3 拒）；④ 条件 push 作为 R18 源
///（`sb.v` 条件候选 → `sa.v=sb.v`、嵌套 `o.i.v=sb.v`）写候选基拒；⑤ 运行时下标 `&mut *sv.v[idx]` 多候选写 b3 拒、仅 `*q` 允；
/// ⑥ 循环内 if 多候选保守拒（rustc 亦拒 loop push）。
#[test]
fn conditional_multi_candidate_vec_push_extended_coverage() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct SV {\n    v: Vec<&mut i64>\n}\nstruct Inner {\n    v: Vec<&mut i64>\n}\nstruct Outer {\n    i: Inner\n}\n";
    let three = "fn main() i64 {\n    let mut a3: i64 = 1i64\n    let mut b3: i64 = 2i64\n    let mut c3: i64 = 3i64\n    let mut f1: bool = false\n    let mut f2: bool = true\n    let mut sv = SV(vec_new())\n    if f1 { vec_push(sv.v, &mut a3) } else if f2 { vec_push(sv.v, &mut b3) } else { vec_push(sv.v, &mut c3) }\n    let q: &mut i64 = &mut *sv.v[0]\n";
    rej(
        "r24_three_candidates_write_b3",
        &format!("{st}{three}    b3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "b3",
    );
    rej(
        "r24_three_candidates_write_c3",
        &format!("{st}{three}    c3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "c3",
    );
    acc(
        "r24_three_candidates_q_then_writes_allowed",
        &format!("{st}{three}    *q = 6i64\n    a3 = 9i64\n    b3 = 9i64\n    c3 = 9i64\n    return 0\n}}\n"),
    );
    rej(
        "r24_nested_field_cond_write_b3",
        &format!("{st}fn main() i64 {{\n    let mut a3: i64 = 1i64\n    let mut b3: i64 = 2i64\n    let mut flag: bool = false\n    let mut o = Outer(Inner(vec_new()))\n    if flag {{ vec_push(o.i.v, &mut a3) }} else {{ vec_push(o.i.v, &mut b3) }}\n    let q: &mut i64 = &mut *o.i.v[0]\n    b3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "b3",
    );
    // 条件 push 后 R18 覆盖：旧 a3 候选被清（可写），新 b3 映射保留（写拒）
    acc(
        "r24_cond_then_r18_overwrite_old_a3_allowed",
        &format!("{st}fn main() i64 {{\n    let mut a3: i64 = 1i64\n    let mut b3: i64 = 2i64\n    let mut flag: bool = true\n    let mut sa = SV(vec_new())\n    let mut sb = SV(vec_new())\n    vec_push(sb.v, &mut b3)\n    if flag {{ vec_push(sa.v, &mut a3) }}\n    sa.v = sb.v\n    let q: &mut i64 = &mut *sa.v[0]\n    a3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    rej(
        "r24_cond_then_r18_overwrite_new_b3_rejected",
        &format!("{st}fn main() i64 {{\n    let mut a3: i64 = 1i64\n    let mut b3: i64 = 2i64\n    let mut flag: bool = true\n    let mut sa = SV(vec_new())\n    let mut sb = SV(vec_new())\n    vec_push(sb.v, &mut b3)\n    if flag {{ vec_push(sa.v, &mut a3) }}\n    sa.v = sb.v\n    let q: &mut i64 = &mut *sa.v[0]\n    b3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "b3",
    );
    // 条件 push 作为 R18 源（普通 + 嵌套）
    let cond_src = "    let mut a3: i64 = 1i64\n    let mut b3: i64 = 2i64\n    let mut flag: bool = false\n    let mut sb = SV(vec_new())\n    if flag { vec_push(sb.v, &mut a3) } else { vec_push(sb.v, &mut b3) }\n";
    rej(
        "r24_r18_from_cond_source_write_b3",
        &format!("{st}fn main() i64 {{\n{cond_src}    let mut sa = SV(vec_new())\n    sa.v = sb.v\n    let q: &mut i64 = &mut *sa.v[0]\n    b3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "b3",
    );
    rej(
        "r24_nested_r18_from_cond_source_write_b3",
        &format!("{st}fn main() i64 {{\n{cond_src}    let mut o = Outer(Inner(vec_new()))\n    o.i.v = sb.v\n    let q: &mut i64 = &mut *o.i.v[0]\n    b3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "b3",
    );
    // 运行时下标多候选
    let rt = "fn main() i64 {\n    let mut a3: i64 = 1i64\n    let mut b3: i64 = 2i64\n    let mut flag: bool = false\n    let mut idx: usize = 0usize\n    let mut sv = SV(vec_new())\n    if flag { vec_push(sv.v, &mut a3) } else { vec_push(sv.v, &mut b3) }\n    let q: &mut i64 = &mut *sv.v[idx]\n";
    rej(
        "r24_runtime_index_cond_write_b3",
        &format!("{st}{rt}    b3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "b3",
    );
    acc(
        "r24_runtime_index_cond_q_only_allowed",
        &format!("{st}{rt}    *q = 6i64\n    return 0\n}}\n"),
    );
    // 循环内 if 多候选：保守拒（rustc 亦拒 loop push）
    rej(
        "r24_loop_if_multi_rejected",
        &format!("{st}fn main() i64 {{\n    let mut a3: i64 = 1i64\n    let mut b3: i64 = 2i64\n    let mut flag: bool = false\n    let mut sv = SV(vec_new())\n    let mut i: i64 = 0i64\n    while i < 1i64 {{\n        if flag {{ vec_push(sv.v, &mut a3) }} else {{ vec_push(sv.v, &mut b3) }}\n        i = i + 1i64\n    }}\n    let q: &mut i64 = &mut *sv.v[0]\n    b3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "E-BORROW-CONFLICT",
    );
}

// ---------------------------------------------------------------- B6-R25（条件分支多次移动）：last-wins 映射 → 保守多源
/// B6-R25（新发现 P0 FN 族；R25 修复）：条件分支对同一目标多次移动/覆盖（`if c { sa.v=sb.v } else { sa.v=sc.v }`
/// 等）时，R24 前扫描按“最后一条赋值”精确映射 → 重借用只挂最后分支的基 → 写较早分支/旧值漏报（unsound FN）。
/// 修：非必经块（条件分支/循环体）的字段/Vec/聚合移动改为“旧目标基 ∪ RHS 源基”记入 `vec_candidates`（按目标
/// 字段/Vec 键），清精确映射 → 重借用走 R14 多基；必经 join 仍按无条件覆盖清旧候选（R24 回归）。
/// 覆盖：两分支字段 Vec 移动、两分支 Vec 局部移动、单分支字段旧值、两分支数组字段、单分支/两分支聚合局部、
/// 聚合源移动（`s = t`）；写任一分支/旧值在 q 活跃时拒；`*q`/q 死后/无关值允。
#[test]
fn conditional_multiple_moves_conservative_multibase() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct SV {\n    v: Vec<&mut i64>\n}\nstruct SA {\n    a: [&mut i64; 2]\n}\nstruct SP2 {\n    a: &mut i64,\n    b: &mut i64\n}\n";
    // 两分支字段 Vec 移动：写较早分支值 b3 拒 / 写较后分支值 c3 拒
    let cond_field = "fn main() i64 {\n    let mut b3: i64 = 2i64\n    let mut c3: i64 = 3i64\n    let mut flag: bool = true\n    let mut sa = SV(vec_new())\n    let mut sb = SV(vec_new())\n    let mut sc = SV(vec_new())\n    vec_push(sb.v, &mut b3)\n    vec_push(sc.v, &mut c3)\n    if flag { sa.v = sb.v } else { sa.v = sc.v }\n    let q: &mut i64 = &mut *sa.v[0]\n";
    rej(
        "r25_cond_field_write_b3",
        &format!("{st}{cond_field}    b3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "b3",
    );
    rej(
        "r25_cond_field_write_c3",
        &format!("{st}{cond_field}    c3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "c3",
    );
    acc(
        "r25_cond_field_q_only_allowed",
        &format!("{st}{cond_field}    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "r25_cond_field_q_dead_writes_allowed",
        &format!("{st}{cond_field}    *q = 6i64\n    b3 = 5i64\n    c3 = 7i64\n    return 0\n}}\n"),
    );
    // 单分支字段移动：旧值 d3 仍可能被 q 借用（flag=false 时 sa 保留旧 Vec）→ 写 d3 拒
    rej(
        "r25_cond_single_field_old_d3",
        &format!("{st}fn main() i64 {{\n    let mut d3: i64 = 4i64\n    let mut b3: i64 = 2i64\n    let mut flag: bool = true\n    let mut sa = SV(vec_new())\n    vec_push(sa.v, &mut d3)\n    let mut sb = SV(vec_new())\n    vec_push(sb.v, &mut b3)\n    if flag {{ sa.v = sb.v }}\n    let q: &mut i64 = &mut *sa.v[0]\n    d3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "d3",
    );
    // 两分支 Vec 局部移动（`if flag { v=w } else { v=u }`）：写较早分支值 b3 拒
    rej(
        "r25_cond_vec_local_write_b3",
        &format!("{st}fn main() i64 {{\n    let mut b3: i64 = 2i64\n    let mut c3: i64 = 3i64\n    let mut flag: bool = true\n    let mut w: Vec<&mut i64> = vec_new()\n    let mut u: Vec<&mut i64> = vec_new()\n    vec_push(w, &mut b3)\n    vec_push(u, &mut c3)\n    let mut v: Vec<&mut i64> = vec_new()\n    if flag {{ v = w }} else {{ v = u }}\n    let q: &mut i64 = &mut *v[0]\n    b3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "b3",
    );
    acc(
        "r25_cond_vec_local_q_dead_writes_allowed",
        &format!("{st}fn main() i64 {{\n    let mut b3: i64 = 2i64\n    let mut c3: i64 = 3i64\n    let mut flag: bool = true\n    let mut w: Vec<&mut i64> = vec_new()\n    let mut u: Vec<&mut i64> = vec_new()\n    vec_push(w, &mut b3)\n    vec_push(u, &mut c3)\n    let mut v: Vec<&mut i64> = vec_new()\n    if flag {{ v = w }} else {{ v = u }}\n    let q: &mut i64 = &mut *v[0]\n    *q = 6i64\n    b3 = 5i64\n    c3 = 7i64\n    return 0\n}}\n"),
    );
    // 两分支数组字段移动：写较早分支值 y1 拒
    rej(
        "r25_cond_array_write_y1",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 9i64\n    let mut z2: i64 = 8i64\n    let mut y1: i64 = 3i64\n    let mut y2: i64 = 4i64\n    let mut x1: i64 = 1i64\n    let mut x2: i64 = 2i64\n    let mut flag: bool = true\n    let mut sc = SA([&mut z1, &mut z2])\n    let mut sd = SA([&mut y1, &mut y2])\n    let mut se = SA([&mut x1, &mut x2])\n    if flag {{ sc.a = sd.a }} else {{ sc.a = se.a }}\n    let q: &mut i64 = &mut *sc.a[0]\n    y1 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "y1",
    );
    // 单分支聚合局部移动：旧值 z 仍可能被 q 借用 → 写 z 拒
    rej(
        "r25_cond_agg_single_old_z",
        &format!("{st}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let mut z: i64 = 3i64\n    let mut w: i64 = 4i64\n    let mut flag: bool = true\n    let mut s = SP2(&mut z, &mut w)\n    if flag {{ s = SP2(&mut x, &mut y) }}\n    let q: &mut i64 = &mut *s.a\n    z = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "z",
    );
    // 两分支聚合局部移动：写较早分支值 x 拒
    rej(
        "r25_cond_agg_two_branch_x",
        &format!("{st}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let mut e: i64 = 3i64\n    let mut f: i64 = 4i64\n    let mut g: i64 = 5i64\n    let mut h: i64 = 6i64\n    let mut flag: bool = true\n    let mut s = SP2(&mut e, &mut f)\n    if flag {{ s = SP2(&mut x, &mut y) }} else {{ s = SP2(&mut g, &mut h) }}\n    let q: &mut i64 = &mut *s.a\n    x = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "x",
    );
    // 聚合源移动（`s = t`）单分支：旧值 z 仍可能被 q 借用 → 写 z 拒
    rej(
        "r25_cond_agg_use_move_old_z",
        &format!("{st}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let mut t = SP2(&mut x, &mut y)\n    let mut z: i64 = 3i64\n    let mut w: i64 = 4i64\n    let mut flag: bool = true\n    let mut s = SP2(&mut z, &mut w)\n    if flag {{ s = t }}\n    let q: &mut i64 = &mut *s.a\n    z = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "z",
    );
    acc(
        "r25_cond_agg_q_dead_writes_allowed",
        &format!("{st}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let mut z: i64 = 3i64\n    let mut w: i64 = 4i64\n    let mut flag: bool = true\n    let mut s = SP2(&mut z, &mut w)\n    if flag {{ s = SP2(&mut x, &mut y) }}\n    let q: &mut i64 = &mut *s.a\n    *q = 6i64\n    x = 9i64\n    z = 9i64\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B6-R26（IR-45 候选扩展）：条件分支聚合 RHS 字段投影/嵌套
/// B6-R26（R25 新 P0 族扩展；R25 代码仍 exit 0 的 FN，rustc 1.100.1 拒）：条件分支移动的 RHS 为
/// **聚合构造且字段操作数带字段投影/嵌套聚合**：
/// `if flag { o.i = Inner(sb.v) } else { o.i = Inner(sc.v) }`（N5）、单分支（N5a）、
/// `if flag { s = SV2(sb.v) } else { s = SV2(sc.v) }`（N5b）、`o = Outer(Inner(sb.v))`（N5c）。
/// 根因：R25 候选收集对 Aggregate 操作数跳过非空投影/嵌套临时，且字段目标未把源临时按字段键保存的候选
/// 并入前缀 → 候选空 → q 无多基 → 写分支值漏报。修：Aggregate 字段操作数支持字段投影（按字段名+尾部）
/// 与空局部全候选（含字段/元素键）；字段目标 RHS（Use 局部/临时、Aggregate 空局部）把源全部候选扁平
/// 并入目标前缀（q 键以前缀匹配）。
#[test]
fn conditional_aggregate_rhs_field_projection() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct SV {\n    v: Vec<&mut i64>\n}\nstruct SV2 {\n    v: Vec<&mut i64>\n}\nstruct Inner {\n    v: Vec<&mut i64>\n}\nstruct Outer {\n    i: Inner\n}\n";
    let two_src = "    let mut b3: i64 = 2i64\n    let mut c3: i64 = 3i64\n    let mut flag: bool = true\n    let mut sb = SV(vec_new())\n    let mut sc = SV(vec_new())\n    vec_push(sb.v, &mut b3)\n    vec_push(sc.v, &mut c3)\n";
    // N5：两分支字段聚合 RHS（`o.i = Inner(sb.v)` / `Inner(sc.v)`）→ 写分支值 b3 拒
    rej(
        "r26_field_agg_rhs_write_b3",
        &format!("{st}fn main() i64 {{\n{two_src}    let mut o = Outer(Inner(vec_new()))\n    if flag {{ o.i = Inner(sb.v) }} else {{ o.i = Inner(sc.v) }}\n    let q: &mut i64 = &mut *o.i.v[0]\n    b3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "b3",
    );
    // N5a：单分支字段聚合 RHS → 写 b3 拒
    rej(
        "r26_single_field_agg_rhs_write_b3",
        &format!("{st}fn main() i64 {{\n    let mut b3: i64 = 2i64\n    let mut flag: bool = true\n    let mut sb = SV(vec_new())\n    vec_push(sb.v, &mut b3)\n    let mut o = Outer(Inner(vec_new()))\n    if flag {{ o.i = Inner(sb.v) }}\n    let q: &mut i64 = &mut *o.i.v[0]\n    b3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "b3",
    );
    // N5b：两分支聚合局部 RHS 字段投影（`s = SV2(sb.v)`）→ 写 b3 拒
    rej(
        "r26_agg_local_field_proj_write_b3",
        &format!("{st}fn main() i64 {{\n{two_src}    let mut s = SV2(vec_new())\n    if flag {{ s = SV2(sb.v) }} else {{ s = SV2(sc.v) }}\n    let q: &mut i64 = &mut *s.v[0]\n    b3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "b3",
    );
    // N5c：嵌套聚合 `o = Outer(Inner(sb.v))` → 写 b3 拒
    rej(
        "r26_outer_agg_nested_write_b3",
        &format!("{st}fn main() i64 {{\n{two_src}    let mut o = Outer(Inner(vec_new()))\n    if flag {{ o = Outer(Inner(sb.v)) }} else {{ o = Outer(Inner(sc.v)) }}\n    let q: &mut i64 = &mut *o.i.v[0]\n    b3 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "b3",
    );
    // 允许：仅 `*q`；q 死后写分支值；聚合字段投影仅 `*q`/q 死后；嵌套仅 *q
    acc(
        "r26_field_agg_rhs_q_only_allowed",
        &format!("{st}fn main() i64 {{\n{two_src}    let mut o = Outer(Inner(vec_new()))\n    if flag {{ o.i = Inner(sb.v) }} else {{ o.i = Inner(sc.v) }}\n    let q: &mut i64 = &mut *o.i.v[0]\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "r26_field_agg_rhs_q_dead_writes_allowed",
        &format!("{st}fn main() i64 {{\n{two_src}    let mut o = Outer(Inner(vec_new()))\n    if flag {{ o.i = Inner(sb.v) }} else {{ o.i = Inner(sc.v) }}\n    let q: &mut i64 = &mut *o.i.v[0]\n    *q = 6i64\n    b3 = 5i64\n    c3 = 7i64\n    return 0\n}}\n"),
    );
    acc(
        "r26_agg_local_field_proj_q_dead_allowed",
        &format!("{st}fn main() i64 {{\n{two_src}    let mut s = SV2(vec_new())\n    if flag {{ s = SV2(sb.v) }} else {{ s = SV2(sc.v) }}\n    let q: &mut i64 = &mut *s.v[0]\n    *q = 6i64\n    b3 = 5i64\n    c3 = 7i64\n    return 0\n}}\n"),
    );
    acc(
        "r26_outer_agg_nested_q_only_allowed",
        &format!("{st}fn main() i64 {{\n{two_src}    let mut o = Outer(Inner(vec_new()))\n    if flag {{ o = Outer(Inner(sb.v)) }} else {{ o = Outer(Inner(sc.v)) }}\n    let q: &mut i64 = &mut *o.i.v[0]\n    *q = 6i64\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B6-R27（新 P0 候选）：引用局部重赋值（直写/条件写）
/// B6-R27（R26 后边界探测发现新 P0 FN 族；R26 代码 exit 0；rustc 1.100.1 拒）：
/// `let mut r: &mut i64 = &mut z; r = &mut x`（直写，M0）或 `if flag { r=&mut x } else { r=&mut y }`（条件，M1）
/// 后 `q=&mut *r; x=5` → R26 放行（`ref_bases[r]` 因多次不同基置 None → `*r` 链断 → q 事实 root=r，
/// 写 x/y/z 不冲突）。修：`ref_candidates` 记录引用局部候选；必经直写覆盖为最后基（旧值可写，M0b）；
/// 条件写/多候选保持多基（`*r` 走元素基 + 整引用局部代理，写任一候选/旧值拒）；`*q`/q 死后/无关值允。
#[test]
fn ref_local_reassignment_candidates() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    // M0：直写重赋 `r = &mut x` → 写 x 拒（M0b：旧 z 允）
    let straight = "fn main() i64 {\n    let mut x: i64 = 1i64\n    let mut z: i64 = 3i64\n    let mut r: &mut i64 = &mut z\n    r = &mut x\n    let q: &mut i64 = &mut *r\n";
    rej(
        "r27_straight_ref_reassign_write_x",
        &format!("{straight}    x = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "x",
    );
    acc(
        "r27_straight_ref_reassign_old_z_allowed",
        &format!("{straight}    z = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "r27_straight_ref_q_dead_write_allowed",
        &format!("{straight}    *q = 6i64\n    x = 5i64\n    return 0\n}}\n"),
    );
    // M1：两分支条件重赋 → 写 x / 写 y 拒；仅 `*q` 允；q 死后写 x/y/z 允；无关 w 允
    let cond = "fn main() i64 {\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let mut z: i64 = 3i64\n    let mut flag: bool = true\n    let mut r: &mut i64 = &mut z\n    if flag { r = &mut x } else { r = &mut y }\n    let q: &mut i64 = &mut *r\n";
    rej(
        "r27_cond_ref_reassign_write_x",
        &format!("{cond}    x = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "x",
    );
    rej(
        "r27_cond_ref_reassign_write_y",
        &format!("{cond}    y = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "y",
    );
    acc(
        "r27_cond_ref_q_only_allowed",
        &format!("{cond}    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "r27_cond_ref_q_dead_writes_allowed",
        &format!(
            "{cond}    *q = 6i64\n    x = 5i64\n    y = 5i64\n    z = 5i64\n    return 0\n}}\n"
        ),
    );
    acc(
        "r27_cond_ref_unrelated_allowed",
        &format!(
            "{cond}    let mut w: i64 = 4i64\n    w = 5i64\n    *q = 6i64\n    return 0\n}}\n"
        ),
    );
    // M2/M3：单分支条件重赋（旧 z 仍可能被 q 借用）→ 写 x / 写旧 z 拒
    let single = "fn main() i64 {\n    let mut x: i64 = 1i64\n    let mut z: i64 = 3i64\n    let mut flag: bool = true\n    let mut r: &mut i64 = &mut z\n    if flag { r = &mut x }\n    let q: &mut i64 = &mut *r\n";
    rej(
        "r27_cond_single_ref_write_x",
        &format!("{single}    x = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "x",
    );
    rej(
        "r27_cond_single_ref_write_old_z",
        &format!("{single}    z = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "z",
    );
    // q 活跃时重赋 r（`r = &mut w`）→ 拒（代理事实；rustc 亦拒）
    rej(
        "r27_cond_ref_reassign_r_while_q_live",
        &format!(
            "{cond}    let mut w: i64 = 4i64\n    r = &mut w\n    *q = 6i64\n    return 0\n}}\n"
        ),
        "E-BORROW-CONFLICT",
    );
}

// ---------------------------------------------------------------- B6-R28（新 P0 候选）：元素/引用槽赋值 + 条件引用字段直接 `&mut`
/// B6-R28（R27 后边界探测发现新 P0 FN 族；R27 代码 exit 0；rustc 1.100.1 拒）：
/// ① **元素/引用槽赋值** `sv.v[0] = &mut x`（直写/条件）、`sc.a[0] = &mut x`、`sv.v[0] = r`（引用局部源）——
///    R27 扫描对含 Index 的目标直接跳过 → 映射不更新（直写保留旧 vec_push 基：写旧 z 误报 FP、写新 x 漏报 FN）；
///    条件写更无候选；修：元素目标扫描（直写更新 `(root,key)` 映射；条件/动态/多源 → 旧基∪RHS 基候选 +
///    清精确映射）；运行期替换该槽旧值（杀 `holder==root && holder_path==key` 旧事实）；`Use` 引用局部移动
///    重挂到元素槽（`holder_path=key`）。
/// ② **条件引用字段直接 `&mut`** `if flag { w.r = &mut x } else { w.r = &mut y }`（RHS 直接 `Rvalue::Ref`）——
///    字段目标非必经分支 RHS 缺 Ref 臂 → 候选空；修：加 Ref 臂（引用链经 ref_bases/ref_candidates 解析）。
#[test]
fn element_ref_slot_and_ref_field_conditional() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct SV {\n    v: Vec<&mut i64>\n}\nstruct SA {\n    a: [&mut i64; 2]\n}\nstruct W {\n    r: &mut i64\n}\n";
    // 直写元素：`sv.v[0] = &mut x` → 写 x 拒；写旧 z 允（旧借用已结束）
    let straight_vec = "fn main() i64 {\n    let mut x: i64 = 1i64\n    let mut z: i64 = 3i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z)\n    sv.v[0] = &mut x\n    let q: &mut i64 = &mut *sv.v[0]\n";
    rej(
        "r28_straight_vec_elem_write_x",
        &format!("{st}{straight_vec}    x = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "x",
    );
    acc(
        "r28_straight_vec_elem_old_z_allowed",
        &format!("{st}{straight_vec}    z = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    // 条件元素：`if flag { sv.v[0]=&mut x } else { sv.v[0]=&mut y }` → 写 x / 写 y 拒；仅 `*q`/q 死后允
    let cond_vec = "fn main() i64 {\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let mut z: i64 = 3i64\n    let mut flag: bool = true\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z)\n    if flag { sv.v[0] = &mut x } else { sv.v[0] = &mut y }\n    let q: &mut i64 = &mut *sv.v[0]\n";
    rej(
        "r28_cond_vec_elem_write_x",
        &format!("{st}{cond_vec}    x = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "x",
    );
    acc(
        "r28_cond_vec_elem_q_only_allowed",
        &format!("{st}{cond_vec}    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "r28_cond_vec_elem_q_dead_writes_allowed",
        &format!("{st}{cond_vec}    *q = 6i64\n    x = 5i64\n    y = 5i64\n    z = 5i64\n    return 0\n}}\n"),
    );
    // 数组元素：直写 `sc.a[0]=&mut x` 写 x 拒；条件 `else` 写 y 拒
    rej(
        "r28_straight_array_elem_write_x",
        &format!("{st}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sc = SA([&mut z1, &mut z2])\n    sc.a[0] = &mut x\n    let q: &mut i64 = &mut *sc.a[0]\n    x = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "x",
    );
    rej(
        "r28_cond_array_elem_else_write_y",
        &format!("{st}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut flag: bool = false\n    let mut sc = SA([&mut z1, &mut z2])\n    if flag {{ sc.a[0] = &mut x }} else {{ sc.a[0] = &mut y }}\n    let q: &mut i64 = &mut *sc.a[0]\n    y = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "y",
    );
    // 元素槽从引用局部移动：`sv.v[0] = r`（直写）/ 条件 → 写 x 拒
    rej(
        "r28_straight_elem_refvar_write_x",
        &format!("{st}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut z: i64 = 3i64\n    let mut r: &mut i64 = &mut x\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z)\n    sv.v[0] = r\n    let q: &mut i64 = &mut *sv.v[0]\n    x = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "x",
    );
    rej(
        "r28_cond_elem_refvar_write_x",
        &format!("{st}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let mut z: i64 = 3i64\n    let mut flag: bool = true\n    let mut r: &mut i64 = &mut x\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z)\n    if flag {{ sv.v[0] = r }} else {{ sv.v[0] = &mut y }}\n    let q: &mut i64 = &mut *sv.v[0]\n    x = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "x",
    );
    // 条件引用字段直接 `&mut`：`if flag { w.r=&mut x } else { w.r=&mut y }` → 写 y 拒
    rej(
        "r28_cond_ref_field_else_write_y",
        &format!("{st}fn main() i64 {{\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let mut z: i64 = 3i64\n    let mut flag: bool = false\n    let mut w = W(&mut z)\n    if flag {{ w.r = &mut x }} else {{ w.r = &mut y }}\n    let q: &mut i64 = &mut *w.r\n    y = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "y",
    );
}

// ---------------------------------------------------------------- B7-R1（新发现 P0 候选）：元素借用保活整个聚合——兄弟元素根写拒
/// B7-R1（B7 首轮边界探测；R28 代码 exit 0；rustc 1.100.1 拒）：
/// **聚合/字段 Vec 中某元素被重借用期间，同聚合其它元素的贷款仍须保活**——
/// `vec_push(sv.v,&mut z1); vec_push(sv.v,&mut z2); q=&mut *sv.v[1]; z1=5`（或 q 在 [0] 写 z2；
/// 共享 `&*sv.v[1]` 写 z1；数组/嵌套字段同）旧 exit 0（FN）；根因：q 事实 `ancestors` 含聚合持有者
/// `sv`，但 NLL 释放只按 MIR `live` 判持有者 → `sv` 无后续使用即被杀；且 `vec_push` 事实
/// `holder_path` 为空，R28 运行期槽替换只杀 `holder_path==key` → 旧 z 事实残存/误杀不精确。
/// 修：① NLL 释放时**祖先链保活**（仅计数自身活跃的命名持有者事实的 `ancestors`；tmp/pending 不计）；
/// ② 元素槽直写替换旧值时按扫描期记录的旧基 root 杀旧贷款事实（`slot_old_roots`）→ 旧 z 允、
/// 兄弟根写拒；③ 回归更正：旧测试把「q 借一个元素时写兄弟元素根」当 allow（`b`/`y`/`a`）——
/// rustc 拒（同聚合仍活跃），改为 rej（见 R2/R5/R6/R7/R8 相应用例）。
#[test]
fn element_borrow_keeps_aggregate_siblings() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct SV {\n    v: Vec<&mut i64>\n}\nstruct SA {\n    a: [&mut i64; 2]\n}\nstruct WR {\n    r: &mut i64\n}\nstruct WO {\n    i: WR,\n    k: &mut i64\n}\n";
    // 字段 Vec：q 在 [1] 写 z1；q 在 [0] 写 z2；共享读 q 在 [1] 写 z1 → 均拒
    rej(
        "b7r1_vec_q1_write_z1",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n    let q: &mut i64 = &mut *sv.v[1]\n    z1 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "z1",
    );
    rej(
        "b7r1_vec_q0_write_z2",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n    let q: &mut i64 = &mut *sv.v[0]\n    z2 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "z2",
    );
    rej(
        "b7r1_vec_shared_q1_write_z1",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n    let q: &i64 = &*sv.v[1]\n    z1 = 5i64\n    let n: i64 = *q\n    return n\n}}\n"),
        "z1",
    );
    // 数组字段 & 嵌套字段同族：q 借一个元素，写兄弟根 → 拒
    rej(
        "b7r1_array_q0_write_z2",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sa = SA([&mut z1, &mut z2])\n    let q: &mut i64 = &mut *sa.a[0]\n    z2 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "z2",
    );
    rej(
        "b7r1_nested_q_write_y",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut wo = WO(WR(&mut z1), &mut z2)\n    let q: &mut i64 = &mut *wo.i.r\n    z2 = 5i64\n    *q = 6i64\n    return 0\n}}\n"),
        "z2",
    );
    // 正例：读兄弟元素允；q 死后再写兄弟根允
    acc(
        "b7r1_vec_read_sibling_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n    let q: &mut i64 = &mut *sv.v[0]\n    let n: i64 = *sv.v[1]\n    *q = 6i64\n    return n\n}}\n"),
    );
    acc(
        "b7r1_vec_after_q_dead_write_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n    let q: &mut i64 = &mut *sv.v[1]\n    *q = 6i64\n    z1 = 5i64\n    z2 = 5i64\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B7-R2（新发现 P0 候选）：Vec 变更与元素借用互斥（重分配/搬移 → 元素引用悬垂）
/// B7-R2（B7 二轮边界探测；R1 `9fd186bf` 代码 exit 0；rustc 1.100.1 拒 E0499）：
/// **Vec 元素借用活跃期间不能变更容器**——`q = &mut *sv.v[0]`（或 `*v[0]`/共享 `&*sv.v[0]`）后
/// `vec_push(sv.v, &mut z2)` / `vec_clear(sv.v)` / `vec_pop(sv.v)` 等旧 exit 0（FN）；
/// push/clear 可能重分配或搬移元素 → q 悬垂（UAF）。根因：写 `sv.v` 的 probe root=sv，
/// 不匹配 q 事实（root=z1、ancestors=[sv]），R20 祖先冲突只覆盖 probe 路径以 Deref 开头。
/// 修：`check_vec_mut`（普通写冲突未命中时）补**祖先冲突**——仅计数 holder 为引用类型局部
/// （q 重借用）且 `ancestors` 含容器根的事实（R18 字段移动重挂事实 holder 为结构体/临时，不算）；
/// 覆盖 VecPush/VecExtend/VecPop/VecClear/VecShrinkToFit/VecReverse/VecTruncate/VecDrain/
/// VecSet/VecInsert/VecRemove/VecSwapRemove/VecRetain/VecSort/VecReserve/VecTryReserve 及 `&mut v[a..b]`。
#[test]
fn vec_mutation_while_element_borrowed() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct SV {\n    v: Vec<&mut i64>\n}\n";
    // q（&mut）活跃：push / clear / pop / 共享 q 时 push → 拒
    rej(
        "b7r2_push_while_q_live",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *sv.v[0]\n    vec_push(sv.v, &mut z2)\n    *q = 6i64\n    return 0\n}}\n"),
        "sv.v",
    );
    rej(
        "b7r2_clear_while_q_live",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *sv.v[0]\n    vec_clear(sv.v)\n    *q = 6i64\n    return 0\n}}\n"),
        "sv.v",
    );
    rej(
        "b7r2_pop_while_q_live",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n    let q: &mut i64 = &mut *sv.v[0]\n    let p = vec_pop(sv.v)\n    *q = 6i64\n    return 0\n}}\n"),
        "sv.v",
    );
    rej(
        "b7r2_shared_push_while_q_live",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &i64 = &*sv.v[0]\n    vec_push(sv.v, &mut z2)\n    let n: i64 = *q\n    return n\n}}\n"),
        "sv.v",
    );
    // 裸 Vec 局部同样拒（`v` 根）
    rej(
        "b7r2_bare_push_while_q_live",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let q: &mut i64 = &mut *v[0]\n    vec_push(v, &mut z2)\n    *q = 6i64\n    return 0\n}\n",
        "`v`",
    );
    // 正例：q 死后再 push 并写旧根；向**别的** Vec push 不受影响
    acc(
        "b7r2_q_dead_then_push_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *sv.v[0]\n    *q = 6i64\n    vec_push(sv.v, &mut z2)\n    z1 = 5i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r2_push_other_vec_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    let mut sw = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *sv.v[0]\n    vec_push(sw.v, &mut z2)\n    *q = 6i64\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B7-R3（新发现 P0 候选）：容器整体替换/借用 与 元素借用互斥（drop 旧缓冲区 → q 悬垂）
/// B7-R3（B7 三轮边界探测；R2 `152baa88` 代码 exit 0；rustc 1.100.1 拒）：
/// **元素借用活跃期间不能整体替换/借用容器**——`q = &mut *sv.v[0]` 后：
/// `sv.v = sb.v` / `sv.v = vec_new()`（drop 旧缓冲区 → q 悬垂/UAF）、`sv = SV(vec_new())`、
/// `let r: &SV = &sv` / `let r: &Vec<&mut i64> = &sv.v`（共享借用容器与 q 冲突）旧均 exit 0（FN）。
/// 根因：写/借用 `sv`/`sv.v` 的 probe root=sv 不匹配 q 事实（root=z1、ancestors=[sv]）；
/// R20 祖先冲突只覆盖 probe 路径以 Deref 开头；R2 只覆盖 Vec 变更操作。
/// 修：① `check_write_place` 未命中时补容器冲突（仅 `container_write`：目标为空或首字段类型 Vec：
/// `sv.v=..`/`sv=..`/`sv.v[0]=..`；写标量字段 `s.x`、数组字段 `sa.a[1]=` 仍允，rustc 对数组允许）；
/// ② 创建期：新借用 root 为非引用容器且已有元素 q（holder 引用局部、`ancestors.first()==新 root`）→
/// 「无法借用 `sv`」（`&sv`/`&sv.v`/`&mut sv`）；排除 `new.root` 为引用局部（R27 `*r` 条件重借用）。
#[test]
fn container_replace_or_borrow_while_element_borrowed() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct SV {\n    v: Vec<&mut i64>\n}\nstruct SA {\n    a: [&mut i64; 2]\n}\nstruct FS {\n    v: Vec<&mut i64>,\n    x: i64\n}\n";
    // 整体替换 Vec/结构体 while q live → 拒（drop 旧缓冲区 → q 悬垂）
    rej(
        "b7r3_field_vec_overwrite_while_q",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sb = SV(vec_new())\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *sv.v[0]\n    sv.v = sb.v\n    *q = 6i64\n    return 0\n}}\n"),
        "sv.v",
    );
    rej(
        "b7r3_field_vec_new_while_q",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *sv.v[0]\n    sv.v = vec_new()\n    *q = 6i64\n    return 0\n}}\n"),
        "sv.v",
    );
    rej(
        "b7r3_struct_reassign_while_q",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *sv.v[0]\n    sv = SV(vec_new())\n    *q = 6i64\n    return 0\n}}\n"),
        "sv",
    );
    // 共享借用容器本身/字段 while q live → 拒
    rej(
        "b7r3_shared_ref_struct_while_q",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *sv.v[0]\n    let r: &SV = &sv\n    *q = 6i64\n    return 0\n}}\n"),
        "sv",
    );
    rej(
        "b7r3_shared_ref_vec_while_q",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *sv.v[0]\n    let r: &Vec<&mut i64> = &sv.v\n    *q = 6i64\n    return 0\n}}\n"),
        "sv",
    );
    // Vec 元素槽写 sibling while q live → 拒（rustc 对 Vec 亦拒）；数组字段/标量字段写仍允（与 rustc 一致）
    rej(
        "b7r3_vec_place_sibling_while_q",
        &format!("{st}fn main() i64 {{\n    let mut y: i64 = 2i64\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n    let q: &mut i64 = &mut *sv.v[1]\n    sv.v[0] = &mut y\n    *q = 6i64\n    return 0\n}}\n"),
        "sv.v",
    );
    acc(
        "b7r3_array_place_sibling_allowed",
        &format!("{st}fn main() i64 {{\n    let mut y: i64 = 2i64\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sa = SA([&mut z1, &mut z2])\n    let q: &mut i64 = &mut *sa.a[0]\n    sa.a[1] = &mut y\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r3_scalar_field_write_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut s = FS(vec_new(), 1i64)\n    vec_push(s.v, &mut z1)\n    let q: &mut i64 = &mut *s.v[0]\n    s.x = 9i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    // 正例：q 死后再替换/共享借用允
    acc(
        "b7r3_q_dead_then_replace_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sv = SV(vec_new())\n    let mut sb = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *sv.v[0]\n    *q = 6i64\n    sv.v = sb.v\n    return 0\n}}\n"),
    );
    acc(
        "b7r3_q_dead_then_shared_ref_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *sv.v[0]\n    *q = 6i64\n    let r: &SV = &sv\n    let n: i64 = *sv.v[0]\n    return n\n}}\n"),
    );
}

// ---------------------------------------------------------------- B7-R4（IR-51 候选 / IR-50 族扩展）：嵌套容器/聚合整体替换 与 元素借用互斥
/// B7-R4（B7 四轮边界探测；R3 `a7ff0f21` 代码 exit 0；rustc 1.100.1 拒）：
/// **嵌套 Vec/聚合整体替换**——`q=&mut *o.i.v[0]` 后：`o.i.v = sb.v`、`o.i.v = vec_new()`、
/// `o.i = Inner(..)`（drop 内层 Vec 缓冲区 → q 悬垂/UAF）、`o = Outer(..)`、`o.i.v[0] = &mut y`（嵌套 Vec
/// sibling 写）旧均 exit 0（FN）。根因：R3 `container_write` 只认「空 place/首字段为 Vec」——
/// `o.i.v` 首字段 `i` 是 Inner（非 Vec）、`o.i` 目标类型含 Vec 但非首字段 Vec，均漏。
/// 修：`container_write` 扩为「空 place || 目标类型递归含 Vec || Index 前字段含 Vec」；
/// 保留：`o.i.x = 9`（嵌套标量字段）、`w.r = &mut y`（引用字段替换，rustc 允）、`w.b = &mut y`
/// （多字段另一字段，rustc 允）、q 死后替换。
#[test]
fn nested_container_replace_while_element_borrowed() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct Inner {\n    v: Vec<&mut i64>,\n    x: i64\n}\nstruct Outer {\n    i: Inner\n}\nstruct WR {\n    r: &mut i64\n}\nstruct PM {\n    a: &mut i64,\n    b: &mut i64\n}\n";
    let init = format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut o = Outer(Inner(vec_new(), 0i64))\n    vec_push(o.i.v, &mut z1)\n    let q: &mut i64 = &mut *o.i.v[0]\n");
    // 嵌套 Vec 替换 / 内层聚合替换 / 外层聚合整体替换 → 拒
    rej(
        "b7r4_nested_vec_replace",
        &format!("{init}    let mut sb = Inner(vec_new(), 0i64)\n    o.i.v = sb.v\n    *q = 6i64\n    return 0\n}}\n"),
        "o.i.v",
    );
    rej(
        "b7r4_nested_vec_new",
        &format!("{init}    o.i.v = vec_new()\n    *q = 6i64\n    return 0\n}}\n"),
        "o.i.v",
    );
    rej(
        "b7r4_nested_struct_replace",
        &format!("{init}    o.i = Inner(vec_new(), 9i64)\n    *q = 6i64\n    return 0\n}}\n"),
        "o.i",
    );
    rej(
        "b7r4_outer_replace",
        &format!("{init}    o = Outer(Inner(vec_new(), 9i64))\n    *q = 6i64\n    return 0\n}}\n"),
        "o",
    );
    // 嵌套 Vec 元素槽 sibling 写 while q live → 拒（rustc 对 Vec 拒）
    rej(
        "b7r4_nested_vec_elem_sibling",
        &format!("{st}fn main() i64 {{\n    let mut y: i64 = 2i64\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut o = Outer(Inner(vec_new(), 0i64))\n    vec_push(o.i.v, &mut z1)\n    vec_push(o.i.v, &mut z2)\n    let q: &mut i64 = &mut *o.i.v[1]\n    o.i.v[0] = &mut y\n    *q = 6i64\n    return 0\n}}\n"),
        "o.i.v",
    );
    // 正例：嵌套标量字段写 / 引用字段替换（rustc 允）/ 多字段另一字段替换（rustc 允）/ q 死后替换
    acc(
        "b7r4_nested_scalar_field_allowed",
        &format!("{init}    o.i.x = 9i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r4_ref_field_replace_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 2i64\n    let mut w = WR(&mut z1)\n    let q: &mut i64 = &mut *w.r\n    w.r = &mut y\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r4_other_field_replace_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut y: i64 = 2i64\n    let mut w = PM(&mut z1, &mut z2)\n    let q: &mut i64 = &mut *w.a\n    w.b = &mut y\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r4_q_dead_then_nested_replace_allowed",
        &format!("{init}    *q = 6i64\n    o.i.v = vec_new()\n    o.i = Inner(vec_new(), 9i64)\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B7-R5 边界回归固化（元素/聚合借用族；非语义变更）
/// B7-R5（B7 五轮；**边界回归固化，不改语义**）：把 B7-R1..R4 边界探测中确认的「保守拒绝」与
/// 「允许（rustc 允 / 安全保守差异）」锁成回归，防后续精度轮误伤；完整口径见
/// `docs/l9.5/b7-r5-boundary-regression-2026-12-25.md` 与 `KNOWN_PITFALLS.md` P-198。
///
/// **保守拒绝**（当前 Man 拒；rustc 允或拒，均为保守方向）：① q 在数组字段整体替换前创建 + 替换后
/// 写旧根/新根（T1/T2；rustc 拒、Man 亦拒）；② `r.v=sb.v`（经 `&mut SV` 引用写容器）；
/// ③ `&mut Vec` 参数 push；④ Box 重赋值/取走 while `&mut *b` 借用。
/// （注：原 ①「数组字段整体替换 `sa.a=[&mut y,&mut w]` while q」的保守 FP 已由 **B7-R6** 修复——
/// 创建期改用扫描期程序点映射，现与 rustc 一致为**允许**；见 `array_field_replace_element_borrow_order_precision`。）
///
/// **允许**：数组字段整体替换 `sa.a=[&mut y,&mut w]` while q（B7-R6 起；rustc 允）、引用字段替换
/// `w.r=&mut y`（rustc 允）、多字段另一字段 `w.b=&mut y`（rustc 允）、数组 sibling 槽写
/// `sa.a[1]=&mut y`（rustc 允）、标量字段写 `s.x=9`（rustc 允）、未使用 `&mut sv` 后建 q
/// （rustc 允）、`take(sv.v)`/`EV::A(sv.v)` 移动容器 while q（rustc 拒，Man 安全允：q 指向栈上
/// 被借根，不指向 Vec 缓冲区）。
#[test]
fn element_borrow_boundary_conservative_and_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝（保守口径）：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct SV {\n    v: Vec<&mut i64>\n}\nstruct SA {\n    a: [&mut i64; 2]\n}\nstruct FS {\n    v: Vec<&mut i64>,\n    x: i64\n}\nstruct WR {\n    r: &mut i64\n}\nstruct PM {\n    a: &mut i64,\n    b: &mut i64\n}\n";
    // 保守拒绝：q 在替换前创建，替换后写旧根 z1 / 新根 y（T1/T2；rustc 拒；Man 拒）
    rej(
        "b7r5_q_before_replace_write_old",
        &format!("{st}fn main() i64 {{\n    let mut y: i64 = 2i64\n    let mut w: i64 = 5i64\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sa = SA([&mut z1, &mut z2])\n    let q: &mut i64 = &mut *sa.a[0]\n    sa.a = [&mut y, &mut w]\n    z1 = 7i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    rej(
        "b7r5_q_before_replace_write_new",
        &format!("{st}fn main() i64 {{\n    let mut y: i64 = 2i64\n    let mut w: i64 = 5i64\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sa = SA([&mut z1, &mut z2])\n    let q: &mut i64 = &mut *sa.a[0]\n    sa.a = [&mut y, &mut w]\n    y = 7i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    // 保守拒绝：经 `&mut SV` 引用写容器 / `&mut Vec` 参数 push / Box 重赋值
    rej(
        "b7r5_ref_container_write_while_q",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sb = SV(vec_new())\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let r: &mut SV = &mut sv\n    let q: &mut i64 = &mut *sv.v[0]\n    r.v = sb.v\n    *q = 6i64\n    return 0\n}}\n"),
    );
    rej(
        "b7r5_param_vec_push_while_q",
        "fn f(v: &mut Vec<&mut i64>, z2: &mut i64) i64 {\n    let q: &mut i64 = &mut *v[0]\n    vec_push(v, z2)\n    *q = 6i64\n    return 0\n}\nfn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    return f(&mut v, &mut z2)\n}\n",
    );
    rej(
        "b7r5_box_reassign_while_r",
        "fn main() i64 {\n    let mut b: Box<i64> = box_new(1i64)\n    let r: &mut i64 = &mut *b\n    b = box_new(2i64)\n    *r = 5i64\n    return 0\n}\n",
    );
    // 允许（rustc 允）：引用字段替换 / 多字段另一字段 / 数组 sibling 槽写 / 标量字段写 / 未用 &mut sv 后建 q
    acc(
        "b7r5_ref_field_replace_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 2i64\n    let mut w = WR(&mut z1)\n    let q: &mut i64 = &mut *w.r\n    w.r = &mut y\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r5_other_field_replace_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut y: i64 = 2i64\n    let mut w = PM(&mut z1, &mut z2)\n    let q: &mut i64 = &mut *w.a\n    w.b = &mut y\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r5_array_sibling_place_allowed",
        &format!("{st}fn main() i64 {{\n    let mut y: i64 = 2i64\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sa = SA([&mut z1, &mut z2])\n    let q: &mut i64 = &mut *sa.a[0]\n    sa.a[1] = &mut y\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r5_scalar_field_write_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut s = FS(vec_new(), 1i64)\n    vec_push(s.v, &mut z1)\n    let q: &mut i64 = &mut *s.v[0]\n    s.x = 9i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r5_unused_mut_ref_before_q_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let r: &mut SV = &mut sv\n    let q: &mut i64 = &mut *sv.v[0]\n    *q = 6i64\n    return 0\n}}\n"),
    );
    // 允许（B7-R6 起；rustc 允）：数组字段整体替换 while q（扫描期程序点映射 → q 挂旧根 z1；替换后 *q 写 z1 安全）
    acc(
        "b7r5_array_whole_replace_allowed",
        &format!("{st}fn main() i64 {{\n    let mut y: i64 = 2i64\n    let mut w: i64 = 5i64\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sa = SA([&mut z1, &mut z2])\n    let q: &mut i64 = &mut *sa.a[0]\n    sa.a = [&mut y, &mut w]\n    *q = 6i64\n    return 0\n}}\n"),
    );
    // 允许（安全保守差异；rustc 拒）：移动容器 while q（q 指向栈上被借根，不指向 Vec 缓冲区）
    acc(
        "b7r5_take_vec_while_q_allowed",
        &format!("{st}fn take(v: Vec<&mut i64>) i64 {{\n    return 0\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *sv.v[0]\n    let n: i64 = take(sv.v)\n    *q = 6i64\n    return n\n}}\n"),
    );
}

// ---------------------------------------------------------------- B7-R6（精度轮）：数组字段替换 × 元素借用——扫描期程序点映射（修 R5 S4 FP）
/// B7-R6（B7 六轮；**精度修复，无新 P0**）：`q=&mut *sa.a[0]` 早于 `sa.a=[&mut y,&mut w]` 时，旧实现
/// 创建期用**最终** field_base 把 q 错挂到新根 y（与替换新事实 root=y 假冲突 → 拒合法代码 S4/K14；
/// rustc 允）。修：扫描期按程序点记录 Ref 的字段/元素基解析（`scan_ref_base`），创建期优先使用；
/// 效果：S4 允许（rustc 允）；T1/T2（替换后写旧根 z1 / 新根 y）仍拒且诊断改为正确的 `z1`/`y`
/// （rustc 拒）；T4（q 后建、写旧根 z1）允（安全保守差异；rustc 拒 E0506）；数组同槽替换/兄弟槽写允
/// （rustc 允）；Vec 元素槽/字段替换仍拒（rustc 拒）。
#[test]
fn array_field_replace_element_borrow_order_precision() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct SA {\n    a: [&mut i64; 2]\n}\nstruct SV {\n    v: Vec<&mut i64>\n}\n";
    let base = format!("{st}fn main() i64 {{\n    let mut y: i64 = 2i64\n    let mut w: i64 = 5i64\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sa = SA([&mut z1, &mut z2])\n");
    // T1/T2：q 在替换前创建；替换后写旧根 z1 / 新根 y → 拒（正确诊断）
    rej(
        "b7r6_t1_q_before_write_old_z1",
        &format!("{base}    let q: &mut i64 = &mut *sa.a[0]\n    sa.a = [&mut y, &mut w]\n    z1 = 7i64\n    *q = 6i64\n    return 0\n}}\n"),
        "z1",
    );
    rej(
        "b7r6_t2_q_before_write_new_y",
        &format!("{base}    let q: &mut i64 = &mut *sa.a[0]\n    sa.a = [&mut y, &mut w]\n    y = 7i64\n    *q = 6i64\n    return 0\n}}\n"),
        "y",
    );
    // S4：q 在替换前创建；替换后仅 *q 写旧根 z1 → 允（rustc 允；R5 保守 FP 修复）
    acc(
        "b7r6_s4_array_replace_while_q_allowed",
        &format!("{base}    let q: &mut i64 = &mut *sa.a[0]\n    sa.a = [&mut y, &mut w]\n    *q = 6i64\n    return 0\n}}\n"),
    );
    // T4：q 在替换后创建；写旧根 z1 → 允（安全保守差异；rustc 拒 E0506；q 挂新根 y，z1 旧贷款已结束）
    acc(
        "b7r6_t4_q_after_write_old_z1_allowed",
        &format!("{base}    sa.a = [&mut y, &mut w]\n    let q: &mut i64 = &mut *sa.a[0]\n    z1 = 7i64\n    *q = 6i64\n    return 0\n}}\n"),
    );
    // 数组同槽替换 while q（q 指向旧根 z1；替换只 drop 旧 &mut z1）→ 允；数组 sibling 槽写 → 允（rustc 均允）
    acc(
        "b7r6_array_same_slot_replace_allowed",
        &format!("{base}    let q: &mut i64 = &mut *sa.a[0]\n    sa.a[0] = &mut y\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r6_array_sibling_slot_allowed",
        &format!("{base}    let q: &mut i64 = &mut *sa.a[0]\n    sa.a[1] = &mut y\n    *q = 6i64\n    return 0\n}}\n"),
    );
    // 回归：Vec 元素槽替换/字段整体替换 while q 仍拒（rustc 拒；不得被 R6 放松）
    rej(
        "b7r6_vec_elem_replace_still_rejected",
        &format!("{st}fn main() i64 {{\n    let mut y: i64 = 2i64\n    let mut z1: i64 = 3i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *sv.v[0]\n    sv.v[0] = &mut y\n    *q = 6i64\n    return 0\n}}\n"),
        "sv.v",
    );
    rej(
        "b7r6_vec_container_replace_still_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sb = SV(vec_new())\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *sv.v[0]\n    sv.v = sb.v\n    *q = 6i64\n    return 0\n}}\n"),
        "sv.v",
    );
}

// ---------------------------------------------------------------- B7-R7（新发现 P0 候选，IR-52 候选）：`&mut` 引用从容器元素/字段/下标按值复制出来（重复独占别名）
/// B7-R7（B7 七轮边界探测；R6 `e4f34957` 代码；rustc 1.100.1 拒 E0507/E0499/E0506）：
/// **不能把 `&mut` 引用从容器元素/字段/下标按值复制出来**——旧实现允许：
/// `let r: &mut i64 = sv.v[0]`（两次复制 DB / 复制后写根 DC）、`let r: &mut i64 = w.r`（EC）、
/// `g(sv.v[0])`（EB 传参）、`let r = vec_get(sv.v,0)`（DE）、`for x in v`（Vec<&mut> 按值 for-each 循环变量
/// 复制元素引用；BI/BJ/CC/CD）、`for x in a`（数组 for-each；BL）→ 得到两个 `&mut` 独占别名（q 与副本/
/// 两副本同时活），旧均 exit 0（FN；rustc 拒）。
/// 修：`check_mut_ref_copy_out`——① 实参/聚合字段中把投影场所的 `&mut` 按值复制 → 拒；② 具名 `&mut` 局部
/// 从投影场所复制（`Use`）或来自 `VecGet`（vec_get / Vec 按值 for-each 循环变量）→ 拒。
/// 允许：显式重借用 `&mut *place`、`for x in &v` 借用遍历、`*sv.v[1]`/`*vec_get(v,i)` 编译期临时复制后解引用读、
/// `&mut` 局部传递、共享 `&`/`&dyn` 复制。
/// 保守差异：`for x in v`（Vec<&mut>/[&mut] 按值 for-each）一律拒（含 q 已死 CE / 无 q DD）——Man 的 Vec 不消费
/// 元素（D63），循环变量是复制引用；rustc 消费式 for 允许（DD/CE rustc 允）→ Man 保守拒。
#[test]
fn mut_ref_copy_out_of_container_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct SV {\n    v: Vec<&mut i64>\n}\nstruct WR {\n    r: &mut i64\n}\nstruct SA {\n    a: [&mut i64; 2]\n}\n";
    // DB：两次复制 `sv.v[0]` → 两个 &mut 别名
    rej(
        "b7r7_two_copies_mut_elem",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let r: &mut i64 = sv.v[0]\n    let s: &mut i64 = sv.v[0]\n    *r = 6i64\n    *s = 7i64\n    return 0\n}}\n"),
        "冲突",
    );
    // DC：复制后写根 z1（r 仍活）→ 拒
    rej(
        "b7r7_copy_then_write_root",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let r: &mut i64 = sv.v[0]\n    z1 = 5i64\n    *r = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // EC：复制字段 `w.r`
    rej(
        "b7r7_copy_mut_field",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut w = WR(&mut z1)\n    let r: &mut i64 = w.r\n    z1 = 5i64\n    *r = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // EB：`g(sv.v[0])` 把元素 &mut 按值传给函数（q 仍活）
    rej(
        "b7r7_pass_elem_by_value",
        &format!("{st}fn g(r: &mut i64) i64 {{\n    *r = 9i64\n    return 0\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *sv.v[0]\n    let n: i64 = g(sv.v[0])\n    *q = 6i64\n    return n\n}}\n"),
        "按值复制出来",
    );
    // DE：`vec_get` 复制 &mut 元素
    rej(
        "b7r7_vec_get_mut_elem",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *sv.v[0]\n    let r: &mut i64 = vec_get(sv.v, 0usize)\n    *q = 6i64\n    *r = 7i64\n    return 0\n}}\n"),
        "不能把 `Vec<&mut T>`",
    );
    // BI：Vec<&mut> 按值 for-each（q 活，循环变量与 q 同元素别名）
    rej(
        "b7r7_for_vec_mut_elem_while_q",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n    let q: &mut i64 = &mut *sv.v[0]\n    let mut s: i64 = 0i64\n    for x in sv.v {{\n        let t: i64 = *x\n        *q = 6i64\n        s = s + t\n    }}\n    return s\n}}\n"),
        "不能把 `Vec<&mut T>`",
    );
    // BL：数组 [&mut;2] 按值 for-each（q 活）
    rej(
        "b7r7_for_array_mut_elem_while_q",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut a: [&mut i64; 2] = [&mut z1, &mut z2]\n    let q: &mut i64 = &mut *a[0]\n    let mut s: i64 = 0i64\n    for x in a {{\n        let t: i64 = *x\n        *q = 6i64\n        s = s + t\n    }}\n    return s\n}}\n"),
        "不能复制",
    );
    // DD/CE：按值 for-each over Vec<&mut>（无 q / q 已死）——Man 保守拒（rustc 消费式 for 允）
    rej(
        "b7r7_for_vec_mut_elem_no_q_conservative",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n    let mut s: i64 = 0i64\n    for x in sv.v {{\n        *x = 6i64\n        s = s + *x\n    }}\n    return s\n}}\n"),
        "不能把 `Vec<&mut T>`",
    );
    rej(
        "b7r7_for_vec_mut_elem_q_dead_conservative",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n    let q: &mut i64 = &mut *sv.v[0]\n    *q = 1i64\n    let mut s: i64 = 0i64\n    for x in sv.v {{\n        let t: i64 = *x\n        s = s + t\n    }}\n    return s\n}}\n"),
        "不能把 `Vec<&mut T>`",
    );
    // 允许：显式重借用传参 / 重借用循环 / 借用遍历 / 兄弟读（临时复制后解引用）/ `*vec_get` 读
    acc(
        "b7r7_reborrow_pass_allowed",
        &format!("{st}fn g(r: &mut i64) i64 {{\n    *r = 9i64\n    return 0\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let n: i64 = g(&mut *sv.v[0])\n    return n\n}}\n"),
    );
    acc(
        "b7r7_reborrow_loop_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n    let mut i: u64 = 0u64\n    let mut n: u64 = vec_len(sv.v)\n    let mut s: i64 = 0i64\n    while i < n {{\n        let x: &mut i64 = &mut *sv.v[i]\n        *x = 6i64\n        s = s + *x\n        i = i + 1u64\n    }}\n    return s\n}}\n"),
    );
    acc(
        "b7r7_borrow_each_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n    let mut s: i64 = 0i64\n    for x in &sv.v {{\n        let t: i64 = **x\n        s = s + t\n    }}\n    return s\n}}\n"),
    );
    acc(
        "b7r7_sibling_read_via_index_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n    let q: &mut i64 = &mut *sv.v[0]\n    let t: i64 = *sv.v[1]\n    *q = 6i64\n    return t\n}}\n"),
    );
    acc(
        "b7r7_vec_get_temp_read_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n    let q: &mut i64 = &mut *sv.v[0]\n    let t: i64 = *vec_get(sv.v, 1usize)\n    *q = 7i64\n    return t\n}}\n"),
    );
}

// ---------------------------------------------------------------- B7-R8（新发现 P0 候选，IR-53 候选）：`&mut` 按值赋给字段/元素 未建立移动/重借用跟踪（重复独占别名）
/// B7-R8（B7 八轮边界探测；R7 `663c0efa` 代码；rustc 1.100.1 对 HB/HA/IA 视为移动/重借用并跟踪）：
/// **不能把 `&mut` 引用按值赋给字段/元素**——`w.r = q`（HB/KD）、`w.r = sv.v[0]`（HA）、`sv.v[0] = q`（IA）
/// 旧均 exit 0：既未移动 `q`（q 仍可用），也未建重借用事实（w 仍活时写 `*q`/`z1` 被误允）→ 两个独占别名
/// （KD：`w.r = q; *q=7; *w.r=6` 旧允；rustc 拒）。Man 仅跟踪 `w.r = &mut *q` 显式重借用
/// （KA：`w.r=&mut *q; *q=7; *w.r=6` 旧已拒；JC：`w.r=&mut *q; *w.r=6; *q=7` 旧允、rustc 亦允）。
/// 修：`check_mut_ref_copy_out` 目标扩为「任意 `&mut` 场所」——字段/元素目标 + `Use(&mut)`（源非编译期临时）
/// → 拒「按值赋给字段/元素」；`VecGet` 进字段/元素 → 拒；显式重借用 RHS（`&mut y`/`&mut *q`）保持；
/// 编译期临时（`w.r = &mut y` 落 temp）保持。
/// 已知边界（记录，未改）：`*vec_get(sv.v,0)=6` 临时写（HE）、`*vec_get` 同元素读（ID）仍允；KC `sv.v[0]=&mut *q`
/// （w 先用后 q）仍保守拒（rustc 或允）。
#[test]
fn mut_ref_assign_to_field_or_elem_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct SV {\n    v: Vec<&mut i64>\n}\nstruct WR {\n    r: &mut i64\n}\n";
    // HB：`w.r = q` 后 q 仍可用 → 拒
    rej(
        "b7r8_field_assign_from_local_q",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 2i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let mut w = WR(&mut y)\n    let q: &mut i64 = &mut *sv.v[0]\n    w.r = q\n    *w.r = 6i64\n    *q = 7i64\n    return 0\n}}\n"),
        "按值赋给字段/元素",
    );
    // KD：`w.r = q` 后先写 *q 再写 *w.r（w 仍活）→ 拒
    rej(
        "b7r8_field_assign_q_write_before_w",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 2i64\n    let mut w = WR(&mut y)\n    let q: &mut i64 = &mut z1\n    w.r = q\n    *q = 7i64\n    *w.r = 6i64\n    return 0\n}}\n"),
        "按值赋给字段/元素",
    );
    // HA：`w.r = sv.v[0]`（元素 &mut 复制进字段）→ 拒
    rej(
        "b7r8_field_assign_from_elem",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 2i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let mut w = WR(&mut y)\n    w.r = sv.v[0]\n    *w.r = 6i64\n    z1 = 7i64\n    return 0\n}}\n"),
        "按值赋给字段/元素",
    );
    // IA：`sv.v[0] = q`（元素槽赋 &mut 局部）→ 拒
    rej(
        "b7r8_elem_slot_assign_from_local_q",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut y: i64 = 2i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n    let q: &mut i64 = &mut y\n    sv.v[0] = q\n    *sv.v[0] = 6i64\n    *q = 7i64\n    return 0\n}}\n"),
        "按值赋给字段/元素",
    );
    // KA：显式重借用 `w.r = &mut *q` 后先写 *q（w 仍活）→ 既有重借用事实仍拒
    rej(
        "b7r8_field_reborrow_q_write_while_w",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 2i64\n    let mut w = WR(&mut y)\n    let q: &mut i64 = &mut z1\n    w.r = &mut *q\n    *q = 7i64\n    *w.r = 6i64\n    return 0\n}}\n"),
        "q.*",
    );
    // 允许：显式重借用 `w.r = &mut *q`，w 先死后用 q（JC，rustc 允）；`w.r = &mut y` 基线；局部重借用（JA，rustc 允）
    acc(
        "b7r8_field_reborrow_w_dead_then_q_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 2i64\n    let mut w = WR(&mut y)\n    let q: &mut i64 = &mut z1\n    w.r = &mut *q\n    *w.r = 6i64\n    *q = 7i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r8_field_assign_reborrow_literal_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 2i64\n    let mut w = WR(&mut z1)\n    let q: &mut i64 = &mut *w.r\n    w.r = &mut y\n    *q = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r8_local_reborrow_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: &mut i64 = &mut *q\n    *r = 1i64\n    *q = 2i64\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B7-R9（精度轮/FP 修复，无新 IR）：共享 `&` 引用从含堆聚合/字段复制出来（修 R7/R8 记录的 GE FP）
/// B7-R9（B7 九轮；**精度修复，无新 P0**）：`let r: &i64 = sr.v[0]`（`sr: SR { v: Vec<&i64> }`）——
/// 旧实现按**根聚合** `needs_drop=true` 把场所当移动（kind=Mut）→ 报「无法移动 `sr.v.ptr.*[…]`：它正被 `&z1` 借用」
/// （GE；rustc 1.100.1 允：`&i64` 是 Copy，复制读出）；根因：`Rvalue::Use` 的读/移动 kind 用**根局部类型**而非
/// **场所类型**（`sr.v[0]` 类型 `&i64` 无需 drop）。修：根含堆但场所类型是 `Ref`（`&T`/`&mut T`）→ 按 Shared 拷贝读
/// （`&mut` 仍被 R7/R8 复制规则拒）；共享复制由既有 `&z1` 事实跟踪：`let r = sr.v[0]; z1 = 5; *r` 仍拒
/// （`无法写入 z1`）。允许：共享 `&` 元素复制（一/两次）、`&String`、传参 `g(sr.v[0])`、字段 `w.r` 共享复制；
/// 安全保守允许：`let r = sr.v[0]; vec_push(sr.v, &mut z2)` / `sr.v = sb.v`（r 指向栈上 z1，不指向缓冲区）。
#[test]
fn shared_ref_copy_out_allowed() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct SR {\n    v: Vec<&i64>\n}\nstruct SR2 {\n    v: Vec<&String>\n}\nstruct WS {\n    v: Vec<i64>,\n    r: &i64\n}\n";
    // GA：共享 & 元素复制（GE 旧 FP）
    acc(
        "b7r9_shared_elem_copy_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sr = SR(vec_new())\n    vec_push(sr.v, &z1)\n    let r: &i64 = sr.v[0]\n    let t: i64 = *r\n    return t\n}}\n"),
    );
    // 两次共享复制
    acc(
        "b7r9_shared_two_copies_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sr = SR(vec_new())\n    vec_push(sr.v, &z1)\n    let r: &i64 = sr.v[0]\n    let s: &i64 = sr.v[0]\n    let t: i64 = *r + *s\n    return t\n}}\n"),
    );
    // `&String` 共享元素复制
    acc(
        "b7r9_shared_string_copy_allowed",
        &format!("{st}fn main() i64 {{\n    let mut s: String = string_from(\"abc\")\n    let mut sr = SR2(vec_new())\n    vec_push(sr.v, &s)\n    let r: &String = sr.v[0]\n    let n: usize = string_len(*r)\n    return n as i64\n}}\n"),
    );
    // 共享 & 元素按值传参
    acc(
        "b7r9_shared_pass_to_fn_allowed",
        &format!("{st}fn g(r: &i64) i64 {{\n    return *r\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sr = SR(vec_new())\n    vec_push(sr.v, &z1)\n    let n: i64 = g(sr.v[0])\n    return n\n}}\n"),
    );
    // 共享 & 字段复制
    acc(
        "b7r9_shared_field_copy_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut w = WS(vec_new(), &z1)\n    let r: &i64 = w.r\n    let t: i64 = *r\n    return t\n}}\n"),
    );
    // 跟踪仍有效：复制后写根 z1（r 仍活）→ 拒
    rej(
        "b7r9_shared_copy_then_write_root_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sr = SR(vec_new())\n    vec_push(sr.v, &z1)\n    let r: &i64 = sr.v[0]\n    z1 = 5i64\n    let t: i64 = *r\n    return t\n}}\n"),
        "z1",
    );
}

// ---------------------------------------------------------------- B7-R10（新发现 P0 候选，IR-54 候选）：经元素引用/`vec_get` 临时写 Vec 元素 while 容器有活跃元素借用
/// B7-R10（B7 十轮边界探测；R9 `1ead6f05` 代码；rustc 1.100.1 拒 IndexMut/借写）：
/// **元素借用活跃期间不能经元素引用或 `vec_get` 临时写 Vec 元素**——旧实现允许：
/// `*vec_get(sv.v,0)=6`/`*vec_get(sv.v,1)=6`（HE/HC，临时与槽/ q 别名）、`*sv.v[0]=6`/`*sv.v[1]=6`
/// while q on sibling（FB/IC；R1「兄弟根写拒」的经元素引用变体）→ 旧均 exit 0（FN）。
/// 根因：① `vec_get` 临时 `&mut` 无 provenance，写 `tmp.*` 不查容器 q；② 经元素引用写 `sv.v[...].*`
/// 的 map_read_place 排除自身槽事实、不查容器其他元素 q 事实。
/// 修：① `vec_elem_temps`（Vec 元素/`vec_get` 复制出的临时 `&mut` → 容器根）——经临时写 `tmp.*` 时
/// 容器有活跃 q（holder 引用局部、root≠容器根、ancestors.first()==容器根）→ 拒「不能通过元素临时 `&mut` 写元素」；
/// ② `check_write_place`：写场所含 Deref 且首个 Index 前有 Vec 字段（`sv.v[...]`/`o.i.v[...]`/`t.0[...]`；
/// 数组字段 `sa.a[...]` 不记，rustc 对数组允许兄弟写）→ 容器有活跃 q → 拒「无法写入」。
/// 允许：数组 sibling 元素写 `*sa.a[0]=6` while q on [1]（rustc 允）、q 死后经元素/`vec_get` 写、
/// 兄弟读 `*sv.v[1]`（R1 语义）、`*vec_get` 读（ID 仍允，记录边界）。
#[test]
fn vec_elem_write_through_ref_while_borrowed() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct SV {\n    v: Vec<&mut i64>\n}\nstruct SA {\n    a: [&mut i64; 2]\n}\n";
    let build = format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n");
    // HE/HC：经 `vec_get` 临时写（同元素/兄弟元素）while q 活 → 拒
    rej(
        "b7r10_vec_get_write_same_while_q",
        &format!("{build}    let q: &mut i64 = &mut *sv.v[0]\n    *vec_get(sv.v, 0usize) = 6i64\n    *q = 7i64\n    return 0\n}}\n"),
        "不能通过元素临时",
    );
    rej(
        "b7r10_vec_get_write_sibling_while_q",
        &format!("{build}    let q: &mut i64 = &mut *sv.v[0]\n    *vec_get(sv.v, 1usize) = 6i64\n    *q = 7i64\n    return 0\n}}\n"),
        "不能通过元素临时",
    );
    // FB/IC：经元素引用写 sibling（`*sv.v[0]=6` while q on [1]；`*sv.v[1]=6` while q on [0]）→ 拒
    rej(
        "b7r10_deref_write_sibling_q1",
        &format!("{build}    let q: &mut i64 = &mut *sv.v[1]\n    *sv.v[0] = 6i64\n    *q = 7i64\n    return 0\n}}\n"),
        "无法写入",
    );
    rej(
        "b7r10_deref_write_sibling_q0",
        &format!("{build}    let q: &mut i64 = &mut *sv.v[0]\n    *sv.v[1] = 6i64\n    *q = 7i64\n    return 0\n}}\n"),
        "无法写入",
    );
    // FA：经元素引用写同元素 while q 活 → 拒（既有/新增均拒）
    rej(
        "b7r10_deref_write_same_while_q",
        &format!("{build}    let q: &mut i64 = &mut *sv.v[0]\n    *sv.v[0] = 6i64\n    *q = 7i64\n    return 0\n}}\n"),
        "无法写入",
    );
    // 允许：数组 sibling 元素写（rustc 允）；q 死后写；兄弟读；无 q 时 vec_get 写
    acc(
        "b7r10_array_sibling_elem_write_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sa = SA([&mut z1, &mut z2])\n    let q: &mut i64 = &mut *sa.a[1]\n    *sa.a[0] = 6i64\n    *q = 7i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r10_q_dead_then_deref_write_allowed",
        &format!("{build}    let q: &mut i64 = &mut *sv.v[1]\n    *q = 1i64\n    *sv.v[0] = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r10_q_dead_then_vec_get_write_allowed",
        &format!("{build}    let q: &mut i64 = &mut *sv.v[1]\n    *q = 1i64\n    *vec_get(sv.v, 0usize) = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r10_sibling_read_allowed",
        &format!("{build}    let q: &mut i64 = &mut *sv.v[0]\n    let t: i64 = *sv.v[1]\n    *q = 7i64\n    return t\n}}\n"),
    );
    acc(
        "b7r10_vec_get_write_no_q_allowed",
        &format!("{build}    *vec_get(sv.v, 0usize) = 6i64\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B7-R11（新发现 P0 候选，IR-55 候选；IR-54 读侧）：`*vec_get(v, idx)` 临时读与元素借用互斥
/// B7-R11（B7 十一轮边界探测；R10 `83930562` 代码；rustc 1.100.1 拒 IndexMut/别名读）：
/// **元素借用活跃期间不能经 `vec_get` 临时读被借用元素**——`let t = *vec_get(sv.v, 0)` while q on [0]
/// （ID）、动态下标 `*vec_get(sv.v, idx)` while 容器有 q（ID4）旧均 exit 0（FN；经 `vec_get` 复制出的
/// `&mut` 临时与 q 别名读；`*sv.v[0]` 同元素读 HF 旧已拒 → 读侧不一致）。根因：`vec_get` 临时无 provenance，
/// 读 `tmp.*` 不查容器 q；动态下标无法确定元素 → 保守。
/// 修：扫描期 `scan_vecget_root[(bi,si)] = (容器根, 元素基 root)`（`vec_get(v, const i)` 按 `field_base`
/// 解析）；运行期 `vecget_container/vecget_elem`：`*tmp` 读时——同元素 q（root==元素基）→ 拒「同一元素」；
/// 动态下标（无解析）→ 拒「动态下标临时读」；兄弟常量读（root 不同）→ 允（R1/EA/FC 语义）。
/// 允许：兄弟元素常量读（q on [0] 读 [1]；q on [1] 读 [0]）、q 死后读、其它容器读。
#[test]
fn vec_get_read_element_borrow_conflict() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct SV {\n    v: Vec<&mut i64>\n}\n";
    let build = format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n");
    // ID：同元素 `*vec_get(sv.v,0)` 读 while q on [0] → 拒
    rej(
        "b7r11_vec_get_read_same_elem",
        &format!("{build}    let q: &mut i64 = &mut *sv.v[0]\n    let t: i64 = *vec_get(sv.v, 0usize)\n    *q = 7i64\n    return t\n}}\n"),
        "被借用的同一元素",
    );
    // ID4：动态下标读 while q 活 → 拒（下标未知，保守）
    rej(
        "b7r11_vec_get_read_dynamic_idx",
        &format!("{build}    let mut idx: usize = 0usize\n    let mut flag: bool = true\n    if flag {{\n        idx = 1usize\n    }}\n    let q: &mut i64 = &mut *sv.v[0]\n    let t: i64 = *vec_get(sv.v, idx)\n    *q = 7i64\n    return t\n}}\n"),
        "动态下标临时读",
    );
    // 允许：兄弟元素常量读（q on [0] 读 [1]；q on [1] 读 [0]）、q 死后读、其它容器读
    acc(
        "b7r11_vec_get_read_sibling_1_allowed",
        &format!("{build}    let q: &mut i64 = &mut *sv.v[0]\n    let t: i64 = *vec_get(sv.v, 1usize)\n    *q = 7i64\n    return t\n}}\n"),
    );
    acc(
        "b7r11_vec_get_read_sibling_0_allowed",
        &format!("{build}    let q: &mut i64 = &mut *sv.v[1]\n    let t: i64 = *vec_get(sv.v, 0usize)\n    *q = 7i64\n    return t\n}}\n"),
    );
    acc(
        "b7r11_vec_get_read_q_dead_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *sv.v[0]\n    *q = 1i64\n    let t: i64 = *vec_get(sv.v, 0usize)\n    return t\n}}\n"),
    );
    acc(
        "b7r11_vec_get_read_other_vec_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut y1: i64 = 5i64\n    let mut sv = SV(vec_new())\n    let mut sw = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sw.v, &mut y1)\n    let q: &mut i64 = &mut *sv.v[0]\n    let t: i64 = *vec_get(sw.v, 0usize)\n    *q = 7i64\n    return t\n}}\n"),
    );
}

// ---------------------------------------------------------------- B7-R12（新发现 P0 候选，IR-56 候选）：`vec_push/vec_set/vec_insert` 把局部/投影 `&mut` 按值放进 Vec（与 q 别名）
/// B7-R12（B7 十二轮边界探测；R11 `692dcd02` 代码；rustc 1.100.1 移动 q 后 `*q` E0382 拒）：
/// **不能把 `&mut` 引用（局部 q 或元素/字段投影）按值放进 Vec**——`vec_push(v, q); *q=7; *v[0]=6`（JD）、
/// `vec_push(v, q); *q=7; *v[0]` 读（KF）、`vec_set(v,0,q)`（KB）、`vec_insert(v,0,q)`（KC）、
/// `vec_push(v, sv.v[0])`（LA 元素复制）、`vec_push(v, w.r)`（LB 字段复制）旧均 exit 0（FN；Vec 元素与 q 别名）。
/// 根因：`check_mut_ref_copy_out` 仅覆盖 Call 实参/Aggregate 字段，`VecPush/VecSet/VecInsert` 的 `value`
/// 操作数未查；局部 q 无投影被 `continue` 跳过。struct/tuple/array 字面量 `WR(q)`/`(q,..)`/`[q,..]`
/// 旧已由既有「&mut 不能直接复制」拒（JA/JB/JC/JE/JF）。
/// 修：①a 对 `VecPush/VecSet/VecInsert` 的 value 操作数：类型 `&mut` 且非编译期重借用临时（`&mut *q`/`&mut y`
/// 落 temp）→ 拒「不能把 &mut 引用（…）按值放进 Vec（vec_push/vec_set/vec_insert）：会得到两个独占别名」；
/// 显式重借用保持（KA：`vec_push(v,&mut *q); *q=7` 旧已拒；KD：`vec_push(v,&mut *q); *v[0]=6` 允、rustc 允）；
/// `g(q)` 调用实参保持（LC 允、rustc 允）；`vec_push(v,&mut z)` 正常允（LD）。
/// 保守：`vec_push(v, q)` 且 q 之后不用（KE；rustc 移动允）现一律拒。
#[test]
fn mut_ref_pushed_into_vec_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct SV {\n    v: Vec<&mut i64>\n}\nstruct WR {\n    r: &mut i64\n}\n";
    // JD：vec_push(v,q) + *q + *v[0] → 拒
    rej(
        "b7r12_vec_push_local_q",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    let q: &mut i64 = &mut z1\n    vec_push(v, q)\n    *q = 7i64\n    *v[0] = 6i64\n    return 0\n}}\n"),
        "按值放进 Vec",
    );
    // KF：vec_push(v,q) + *q 写 + 读 *v[0] → 拒
    rej(
        "b7r12_vec_push_q_write_then_read",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    let q: &mut i64 = &mut z1\n    vec_push(v, q)\n    *q = 7i64\n    let t: i64 = *v[0]\n    return t\n}}\n"),
        "按值放进 Vec",
    );
    // KB/KC：vec_set / vec_insert 局部 q → 拒
    rej(
        "b7r12_vec_set_local_q",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z2)\n    let q: &mut i64 = &mut z1\n    vec_set(v, 0usize, q)\n    *q = 7i64\n    *v[0] = 6i64\n    return 0\n}}\n"),
        "按值放进 Vec",
    );
    rej(
        "b7r12_vec_insert_local_q",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z2)\n    let q: &mut i64 = &mut z1\n    vec_insert(v, 0usize, q)\n    *q = 7i64\n    *v[0] = 6i64\n    return 0\n}}\n"),
        "按值放进 Vec",
    );
    // KE：vec_push(v,q) 且 q 之后不用（rustc 移动允；Man 保守拒）
    rej(
        "b7r12_vec_push_q_unused_conservative",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    let q: &mut i64 = &mut z1\n    vec_push(v, q)\n    *v[0] = 6i64\n    return 0\n}}\n"),
        "按值放进 Vec",
    );
    // LA/LB：vec_push 元素/字段投影里的 &mut → 拒
    rej(
        "b7r12_vec_push_elem_projection",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, sv.v[0])\n    *sv.v[0] = 6i64\n    return 0\n}}\n"),
        "按值放进 Vec",
    );
    rej(
        "b7r12_vec_push_field_projection",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut w = WR(&mut z1)\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, w.r)\n    *w.r = 6i64\n    return 0\n}}\n"),
        "按值放进 Vec",
    );
    // 允许：显式重借用 `&mut *q`（KD；q 不再用）、正常 `&mut z`（LD）、`g(q)` 调用实参（LC，rustc 允）
    acc(
        "b7r12_vec_push_reborrow_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    let q: &mut i64 = &mut z1\n    vec_push(v, &mut *q)\n    *v[0] = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r12_vec_push_normal_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    *v[0] = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r12_call_reborrow_allowed",
        &format!("{st}fn g(r: &mut i64) i64 {{\n    *r = 9i64\n    return 0\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let a: i64 = g(q)\n    let b: i64 = g(q)\n    *q = 7i64\n    return a + b\n}}\n"),
    );
}

// ---------------------------------------------------------------- B7-R13（新发现 P0 候选，IR-57 候选）：`vec_extend` 复制 `&mut` 引用元素（slice of `&mut`）
/// B7-R13（B7 十三轮边界探测；R12 `36e07f32` 代码；rustc 1.100.1 对 `&mut` 切片 extend 拒）：
/// **不能用 `vec_extend` 复制 `&mut` 引用元素**——`vec_extend(v, &w)`（`w: Vec<&mut i64>`）或
/// `vec_extend(v, &sa.a)`（`&[&mut i64; 2]`）旧 exit 0（NA/NB/NC/OA）：把切片里的 `&mut` 引用复制进 Vec，
/// 源 `w[0]`/`sa.a[0]` 与 `v[0]` 成为两个独占别名（`*v[0]=7` 与 `*w[0]` 读/写重叠）。
/// 根因：`VecExtend` 未检查元素类型为 `&mut`（R12 只覆盖 VecPush/VecSet/VecInsert 的 value 操作数）。
/// 修：`check_mut_ref_copy_out` ①z——`Rvalue::VecExtend { elem }` 且 `elem` 为 `&mut T` → 拒
/// 「不能用 `vec_extend` 复制 `&mut` 引用元素（`&mut T`）：会得到两个独占别名」；普通 `i64`/`String`/
/// 结构体元素 `vec_extend` 保持（OB/OC 及既有 checks R16 用例）。
#[test]
fn vec_extend_mut_ref_elements_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct SA {\n    a: [&mut i64; 2]\n}\n";
    let build = format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut w: Vec<&mut i64> = vec_new()\n    vec_push(w, &mut z1)\n    let mut v: Vec<&mut i64> = vec_new()\n");
    // NB：extend 后写 *v[0] 再读 *w[0] → 拒
    rej(
        "b7r13_vec_extend_then_v_write",
        &format!("{build}    vec_extend(v, &w)\n    *v[0] = 7i64\n    let t: i64 = *w[0]\n    return t\n}}\n"),
        "vec_extend",
    );
    // NC：extend 后读 *v[0] → 拒
    rej(
        "b7r13_vec_extend_then_v_read",
        &format!("{build}    vec_extend(v, &w)\n    let t: i64 = *v[0]\n    return t\n}}\n"),
        "vec_extend",
    );
    // NA：extend 后写 *w[0] → 拒（即使 &w 借用规则也会拒；新规则先命中）
    rej(
        "b7r13_vec_extend_then_w_write",
        &format!("{build}    vec_extend(v, &w)\n    *w[0] = 6i64\n    return 0\n}}\n"),
        "vec_extend",
    );
    // OA：`vec_extend(v, &sa.a)`（数组字段切片 &mut）→ 拒
    rej(
        "b7r13_vec_extend_array_slice",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sa = SA([&mut z1, &mut z2])\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_extend(v, &sa.a)\n    *v[0] = 7i64\n    *sa.a[0] = 6i64\n    return 0\n}}\n"),
        "vec_extend",
    );
    // 允许：普通 i64 数组/字面量（既有 R16 语义）
    acc(
        "b7r13_vec_extend_i64_array_allowed",
        "fn main() i64 {\n    let a = [1i64, 2i64]\n    let mut v: Vec<i64> = vec_new()\n    vec_extend(v, &a)\n    let t: i64 = vec_get(v, 0usize)\n    return t\n}\n",
    );
    acc(
        "b7r13_vec_extend_i64_literal_allowed",
        "fn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_extend(v, &[1i64, 2i64])\n    let t: i64 = vec_get(v, 0usize)\n    return t\n}\n",
    );
}

// ---------------------------------------------------------------- B7-R14（新发现 P0 候选，IR-58 候选）：`match` 分支把具名 `&mut` 局部/参数按值复制到临时（与 q 别名）
/// B7-R14（B7 十四轮边界探测；R13 `4055195d` 代码；rustc 1.100.1 移动 q 后 `*q` E0382 拒）：
/// **`match` 分支不能用裸 `&mut` 局部/参数作分支值**——`let r: &mut i64 = match k { 0i64 => q, _ => &mut y }`
/// 后 `*q=7; *r=6`（QA/QA2；q 在第一/第二分支）、函数参数 q 同（QA5）→ 旧均 exit 0（FN；匹配 lowering 把 q
/// 复制到内部临时 `_7 = _4`，P6「具名→具名」只查 `let b = a`/`b = a`，临时目标被跳过 → q 未移动、无借用事实）。
/// 根因：P6 复制规则跳过内部名目标；`match` 分支复制恰走「具名 &mut 局部 → 内部临时」。
/// 修：`check_mut_ref_copy_out`——目标为内部临时 `&mut` 且 `Rvalue::Use(src)` 源为**具名 `&mut` 局部**
/// （非内部名、无投影）→ 拒「不能复制 `&mut` 引用（`q`）到临时：`match` 分支/临时传递会得到两个独占别名」；
/// 具名 ← 具名仍由 P6 报既有「&mut 引用不能直接复制」（QB）；`&mut *q` 走 Ref 重借用保持（QA3：`*q` 先写拒；
/// QA4：`*r` 先写后 `*q` 允，rustc 亦允）。
/// 保守：QA7（match 取 q 且 q 之后不用；rustc 移动允）现拒。
#[test]
fn match_arm_mut_ref_copy_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    // QA/QA2：match 分支取 q（第一/第二分支）→ 拒
    rej(
        "b7r14_match_arm_q_first",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 2i64\n    let mut k: i64 = 0i64\n    let q: &mut i64 = &mut z1\n    let r: &mut i64 = match k {\n        0i64 => q,\n        _ => &mut y\n    }\n    *q = 7i64\n    *r = 6i64\n    return 0\n}\n",
        "到临时",
    );
    rej(
        "b7r14_match_arm_q_second",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 2i64\n    let mut k: i64 = 1i64\n    let q: &mut i64 = &mut z1\n    let r: &mut i64 = match k {\n        0i64 => &mut y,\n        _ => q\n    }\n    *q = 7i64\n    *r = 6i64\n    return 0\n}\n",
        "到临时",
    );
    // QA5：函数参数 q 作分支值 → 拒
    rej(
        "b7r14_match_arm_param_q",
        "fn f(q: &mut i64, k: i64) i64 {\n    let mut y: i64 = 2i64\n    let r: &mut i64 = match k {\n        0i64 => q,\n        _ => &mut y\n    }\n    *q = 7i64\n    *r = 6i64\n    return 0\n}\nfn main() i64 {\n    let mut z1: i64 = 3i64\n    return f(&mut z1, 0i64)\n}\n",
        "到临时",
    );
    // QA7：match 取 q 且 q 之后不用（rustc 移动允；Man 保守拒）
    rej(
        "b7r14_match_arm_q_unused_conservative",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 2i64\n    let mut k: i64 = 0i64\n    let q: &mut i64 = &mut z1\n    let r: &mut i64 = match k {\n        0i64 => q,\n        _ => &mut y\n    }\n    *r = 6i64\n    return 0\n}\n",
        "到临时",
    );
    // QA3：分支显式重借用 `&mut *q` 后先写 *q（r 仍活）→ 既有重借用事实仍拒
    rej(
        "b7r14_match_reborrow_q_write_while_r",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 2i64\n    let mut k: i64 = 0i64\n    let q: &mut i64 = &mut z1\n    let r: &mut i64 = match k {\n        0i64 => &mut *q,\n        _ => &mut y\n    }\n    *q = 7i64\n    *r = 6i64\n    return 0\n}\n",
        "q.*",
    );
    // 允许：分支显式重借用 `&mut *q` 且 r 先死（QA4，rustc 允）；两分支字面量 `&mut y`/`&mut z`
    acc(
        "b7r14_match_reborrow_r_dead_then_q_allowed",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 2i64\n    let mut k: i64 = 0i64\n    let q: &mut i64 = &mut z1\n    let r: &mut i64 = match k {\n        0i64 => &mut *q,\n        _ => &mut y\n    }\n    *r = 6i64\n    *q = 7i64\n    return 0\n}\n",
    );
    acc(
        "b7r14_match_two_literals_allowed",
        "fn main() i64 {\n    let mut y: i64 = 2i64\n    let mut z: i64 = 2i64\n    let mut k: i64 = 0i64\n    let r: &mut i64 = match k {\n        0i64 => &mut y,\n        _ => &mut z\n    }\n    *r = 6i64\n    return 0\n}\n",
    );
    acc(
        "b7r14_match_two_reborrows_allowed",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut k: i64 = 0i64\n    let q1: &mut i64 = &mut z1\n    let q2: &mut i64 = &mut z2\n    let r: &mut i64 = match k {\n        0i64 => &mut *q1,\n        _ => &mut *q2\n    }\n    *r = 6i64\n    *q1 = 7i64\n    *q2 = 8i64\n    return 0\n}\n",
    );
}

// ---------------------------------------------------------------- B7-R15（新发现 P0 候选，IR-59 候选）：闭包 env 捕获具名 `&mut` 局部后原局部仍可用 / 可再次捕获（与 env 别名）
/// B7-R15（B7 十五轮边界探测；R14 `0506c5f5` 代码；rustc 1.100.1 闭包捕获 `&mut` 局部后为 move/借入，之后再写 `*q` 或二次捕获均拒）：
/// **闭包 env 对具名 `&mut` 局部的捕获是复制（`_4 = aggregate (&mut i64,){copy q}`）**——捕获后原 `q` 仍可使用、
/// 且可被多个闭包捕获：`f=||{*q=7}; f(); *q=6`（CL3）、`f=||{*q=7}; *q=6; f()`（CL3b）、两个闭包都捕获 q（CL3c）、
/// 只读闭包 `||{return *q}` 后 `*q=6`（TA）→ 旧均 exit 0（FN；与 env 中的 `&mut` 同时活）。
/// 根因：闭包捕获在 MIR 是把具名 `&mut` 局部 copy 进 env 内层聚合（P6 因目标内部名/闭包 env 豁免跳过）；
/// 捕获后未移动 `q`、未建借用事实。
/// 修：`check_closure_mut_capture`（独立于 facts，早退前）——① 同一具名 `&mut` 局部被第二个闭包捕获 → 拒
/// 「不能再次被另一个闭包捕获」；② 闭包存活期间（捕获后、最后一次使用前）对该局部的使用（`*q` 写/读、传参等；同块捕获前使用允许）→ 拒；
/// 「已被闭包捕获（env 复制了一份 `&mut`）…会与闭包 env 中的 `&mut` 形成两个独占别名」。
/// 允许：捕获前使用（TD）、捕获后不再用 q（TE；f 可多次调用）、不同 `&mut` 局部各被一个闭包捕获（CL3e）、
/// CL3/CL3d/TA（闭包最后一次使用后/未用后再用 q；rustc NLL 允；R7 起允）、
/// 字段/整结构捕获 `w`（TB；不在此规则）。
/// R7 起：CL3/CL3d（闭包最后一次使用后/闭包未用后再用 q；rustc NLL 允许）→ **允**（闭包存活窗口外）；
/// 存活期间（捕获后、最后一次使用前）再用 q 仍拒（CL3b 等）。
#[test]
fn closure_mut_capture_alias_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    // CL3：闭包捕获 q，调用 f() 后再写 *q（闭包最后一次使用后；R7 起允；rustc NLL 允）
    acc(
        "b7r15_closure_capture_then_q_write",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let f = || -> i64 {\n        *q = 7i64\n        return 0i64\n    }\n    let a: i64 = f()\n    *q = 6i64\n    return a\n}\n",
    );
    // CL3b：捕获 q 后、再次调用 f 之前写 *q → 拒
    rej(
        "b7r15_closure_capture_q_write_before_f",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let f = || -> i64 {\n        *q = 7i64\n        return 0i64\n    }\n    *q = 6i64\n    let a: i64 = f()\n    return a\n}\n",
        "已被闭包捕获",
    );
    // CL3c：两个闭包都捕获同一 q → 拒
    rej(
        "b7r15_two_closures_same_q",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let f = || -> i64 {\n        *q = 7i64\n        return 0i64\n    }\n    let g = || -> i64 {\n        *q = 8i64\n        return 0i64\n    }\n    let a: i64 = f()\n    let b: i64 = g()\n    return a + b\n}\n",
        "不能再次被另一个闭包捕获",
    );
    // CL3d：闭包创建后未用，再写 *q（rustc NLL 允许；R7 起允）
    acc(
        "b7r15_closure_unused_then_q_conservative",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let f = || -> i64 {\n        *q = 7i64\n        return 0i64\n    }\n    *q = 6i64\n    return 0i64\n}\n",
    );
    // TA：只读闭包捕获 q，f() 后写 *q（闭包最后一次使用后；R7 起允；rustc NLL 允）
    acc(
        "b7r15_read_closure_capture_then_q_write",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let f = || -> i64 { return *q }\n    let a: i64 = f()\n    *q = 6i64\n    return a\n}\n",
    );
    // 允许：捕获前使用（TD）；捕获后不再用 q（TE）；不同 q 各一闭包（CL3e）；整结构捕获 w（TB，记录）
    acc(
        "b7r15_q_use_before_capture_allowed",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    *q = 1i64\n    let f = || -> i64 {\n        *q = 7i64\n        return 0i64\n    }\n    let a: i64 = f()\n    return a\n}\n",
    );
    acc(
        "b7r15_q_unused_after_capture_allowed",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let f = || -> i64 {\n        *q = 7i64\n        return 0i64\n    }\n    let a: i64 = f()\n    let b: i64 = f()\n    return a + b\n}\n",
    );
    acc(
        "b7r15_two_closures_diff_q_allowed",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 2i64\n    let q: &mut i64 = &mut z1\n    let r: &mut i64 = &mut y\n    let f = || -> i64 {\n        *q = 7i64\n        return 0i64\n    }\n    let g = || -> i64 {\n        *r = 8i64\n        return 0i64\n    }\n    let a: i64 = f()\n    let b: i64 = g()\n    return a + b\n}\n",
    );
    // B7-R16 收窄：整结构捕获 `w` 后**捕获后使用 w** 改为拒（见 closure_aggregate_mut_capture_rejected）；
    // 这里保留「捕获后不再用 w（f 可多次调用）」为允许（UE）。
    acc(
        "b7r15_struct_field_capture_unused_after_allowed",
        "struct WR {\n    r: &mut i64\n}\nfn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut w = WR(&mut z1)\n    let f = || -> i64 {\n        *w.r = 7i64\n        return 0i64\n    }\n    let a: i64 = f()\n    let b: i64 = f()\n    return a + b\n}\n",
    );
}

// ---------------------------------------------------------------- B7-R16（新发现 P0 候选，IR-60 候选；IR-59 收窄）：闭包 env 复制含 `&mut` 的聚合值（结构体/元组/数组）后仍可使用/可再次捕获
/// B7-R16（B7 十六轮边界探测；R15 `62b16adc` 代码；rustc 1.100.1 闭包捕获 `w`（含 `&mut` 字段结构体）按 `&mut` 借入，
/// 在闭包仍会被再次使用前写 `*w.r` 或二次捕获均拒）：`w=WR(&mut z1); f=||{*w.r=7}; *w.r=6; f()`（UA）→ 旧 exit 0；
/// `f`/`g` 两闭包都捕获 `w`（UD）→ 旧 exit 0（FN）。根因：R15 只覆盖**具名 `&mut` 局部**（env 字段类型 `&mut T`）；
/// 含 `&mut` 字段的非 drop 聚合（`WR` 结构体、`(&mut i64, &mut i64)` 元组、`[&mut i64; 2]` 数组）被闭包 env
/// **按值复制**（`_5 = aggregate (WR,) { copy w }`）而非移动/借用 → w 仍可用、可二次捕获（env 与 w 各持一份 `&mut`）。
/// 修：`check_closure_mut_capture` 的 env 字段条件扩展为「具名局部，类型为 `&mut T` **或**含 `&mut` 且不含 Vec」；
/// 消息泛化为「`&mut` 局部或含 `&mut` 的值」；其余（二次捕获/捕获后使用）同 R15。
/// 允许：捕获后不再用 w（UE）、捕获前使用（UF）。保守：TB（`f(); *w.r=6`）、UB（数组）、UC（元组）捕获后用拒
///（rustc NLL 在闭包末次使用后允许）。
#[test]
fn closure_aggregate_mut_capture_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct WR {\n    r: &mut i64\n}\nstruct SA {\n    a: [&mut i64; 2]\n}\n";
    // UA：w 捕获后、再次调用 f 前写 *w.r → 拒
    rej(
        "b7r16_closure_w_write_then_call",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut w = WR(&mut z1)\n    let f = || -> i64 {{\n        *w.r = 7i64\n        return 0i64\n    }}\n    *w.r = 6i64\n    let a: i64 = f()\n    return a\n}}\n"),
        "已被闭包捕获",
    );
    // TB：f() 后再写 *w.r（rustc NLL 允；R7 起允）
    acc(
        "b7r16_closure_w_write_after_call_conservative",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut w = WR(&mut z1)\n    let f = || -> i64 {{\n        *w.r = 7i64\n        return 0i64\n    }}\n    let a: i64 = f()\n    *w.r = 6i64\n    return a\n}}\n"),
    );
    // UD：两个闭包都捕获同一 w → 拒
    rej(
        "b7r16_two_closures_same_w",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut w = WR(&mut z1)\n    let f = || -> i64 {{\n        *w.r = 7i64\n        return 0i64\n    }}\n    let g = || -> i64 {{\n        *w.r = 8i64\n        return 0i64\n    }}\n    let a: i64 = f()\n    let b: i64 = g()\n    return a + b\n}}\n"),
        "不能再次被另一个闭包捕获",
    );
    // UB：数组字段 sa 捕获后使用（rustc NLL 允；R7 起允）
    acc(
        "b7r16_closure_array_capture_then_use_conservative",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sa = SA([&mut z1, &mut z2])\n    let f = || -> i64 {{\n        *sa.a[0] = 7i64\n        return 0i64\n    }}\n    let a: i64 = f()\n    *sa.a[0] = 6i64\n    return a\n}}\n"),
    );
    // UC：元组 t 捕获后使用（rustc NLL 允；R7 起允）
    acc(
        "b7r16_closure_tuple_capture_then_use_conservative",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 2i64\n    let mut t = (&mut z1, &mut y)\n    let f = || -> i64 {{\n        *t.0 = 7i64\n        return 0i64\n    }}\n    let a: i64 = f()\n    *t.0 = 6i64\n    return a\n}}\n"),
    );
    // 允许：捕获后不再用 w（UE，f 两次）；捕获前使用（UF）
    acc(
        "b7r16_closure_w_unused_after_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut w = WR(&mut z1)\n    let f = || -> i64 {{\n        *w.r = 7i64\n        return 0i64\n    }}\n    let a: i64 = f()\n    let b: i64 = f()\n    return a + b\n}}\n"),
    );
    acc(
        "b7r16_closure_w_use_before_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut w = WR(&mut z1)\n    *w.r = 1i64\n    let f = || -> i64 {{\n        *w.r = 7i64\n        return 0i64\n    }}\n    let a: i64 = f()\n    return a\n}}\n"),
    );
}

// ---------------------------------------------------------------- B7-R17（新发现 P0 候选，IR-61 候选）：`match` 分支的投影/`vec_get`/聚合并发复制 `&mut`（RB/RC/RF/AG_nested）
/// B7-R17（B7 十七轮边界探测；R16 `8656d67d` 代码；rustc 1.100.1 拒 E0507/E0382/E0502 类）：
/// **R14 只覆盖「match 分支局部 `&mut` 局部 → 内部临时」，分支值经投影/`vec_get`/聚合仍复制别名**：
/// - RB `match { 0 => w.r, _ => &mut y }`（`w=WR(&mut z1)`；q on w.r）→ 旧 exit 0；
/// - RC `match { 0 => vec_get(sv.v,0), _ => &mut y }`（q on 元素）→ 旧 exit 0；
/// - RF `let t: (&mut i64, i64) = match { 0 => (q, 1i64), _ => (&mut y, 2i64) }` → 旧 exit 0；
/// - AG_nested `let t = ((q, 1i64), 2i64); *q=7; *t.0.0=6` → 旧 exit 0（嵌套聚合临时 `_4 = aggregate (&mut i64,i64){copy q}`；
///   P6 聚合规则只查具名目标）。
///
/// 根因：P6/R7 只覆盖具名目标/投影字段；内部临时目标（match 结果 `_7`、嵌套聚合 `_4`）被跳过。
/// 修（`check_mut_ref_copy_out` + `is_vecget_temp`）：① 内部临时 `&mut` 目标 ← `Use(投影 &mut)` → 拒「到临时」（RB）；
/// ② 内部临时聚合（非闭包 env：`is_closure_env_temp`）字段为具名 `&mut` 局部 → 拒「放进聚合/临时」（RF/AG_nested；
/// 闭包 env 的 `&mut` 捕获仍由 `check_closure_mut_capture` 跟踪）；③ 具名 `&mut` 目标 ← `Use(vec_get 临时)` → 拒
/// 「不能把 `Vec<&mut T>` 的元素复制出来（`vec_get` 到 match 分支/临时）」（RC；读/写元素值 `_t.*` 目标非 `&mut` 不受影响）。
/// 允许：普通元组 `(&mut y, 1)`、match 两分支字面量 `&mut y`/`&mut z2`、match 两分支元组字面量、match 分支 `&mut *q`
/// 重借用（既有重借用跟踪）；R10/R11 的 `vec_get` 读/写临时保持。
#[test]
fn match_arm_aggregate_projection_copy_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct SV {\n    v: Vec<&mut i64>\n}\nstruct WR {\n    r: &mut i64\n}\n";
    // RB：match 分支取字段投影 w.r → 拒
    rej(
        "b7r17_match_arm_field_projection",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 2i64\n    let mut k: i64 = 0i64\n    let mut w = WR(&mut z1)\n    let q: &mut i64 = &mut *w.r\n    let r: &mut i64 = match k {{\n        0i64 => w.r,\n        _ => &mut y\n    }}\n    *q = 7i64\n    *r = 6i64\n    return 0\n}}\n"),
        "到临时",
    );
    // RC：match 分支取 vec_get 临时 → 拒
    rej(
        "b7r17_match_arm_vec_get",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 2i64\n    let mut k: i64 = 0i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *sv.v[0]\n    let r: &mut i64 = match k {{\n        0i64 => vec_get(sv.v, 0usize),\n        _ => &mut y\n    }}\n    *q = 7i64\n    *r = 6i64\n    return 0\n}}\n"),
        "Vec<&mut T>",
    );
    // RF：match 分支元组 (q, 1) → 拒
    rej(
        "b7r17_match_arm_tuple_q",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 2i64\n    let mut k: i64 = 0i64\n    let q: &mut i64 = &mut z1\n    let t: (&mut i64, i64) = match k {\n        0i64 => (q, 1i64),\n        _ => (&mut y, 2i64)\n    }\n    *q = 7i64\n    let x: i64 = *t.0\n    return x\n}\n",
        "放进聚合/临时",
    );
    // AG_nested：嵌套聚合 ((q,1),2) → 拒
    rej(
        "b7r17_nested_aggregate_q",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let t = ((q, 1i64), 2i64)\n    *q = 7i64\n    *t.0.0 = 6i64\n    return 0\n}\n",
        "放进聚合/临时",
    );
    // 允许：普通元组临时 `&mut y`；match 两分支字面量；match 两分支元组字面量；match 分支 `&mut *q` 重借用
    acc(
        "b7r17_plain_tuple_temp_allowed",
        "fn main() i64 {\n    let mut y: i64 = 2i64\n    let t = (&mut y, 1i64)\n    *t.0 = 6i64\n    return 0\n}\n",
    );
    acc(
        "b7r17_match_literals_allowed",
        "fn main() i64 {\n    let mut y: i64 = 2i64\n    let mut z2: i64 = 4i64\n    let mut k: i64 = 0i64\n    let r: &mut i64 = match k {\n        0i64 => &mut y,\n        _ => &mut z2\n    }\n    *r = 6i64\n    return 0\n}\n",
    );
    acc(
        "b7r17_match_tuple_literals_allowed",
        "fn main() i64 {\n    let mut y: i64 = 2i64\n    let mut z2: i64 = 4i64\n    let mut k: i64 = 0i64\n    let t: (&mut i64, i64) = match k {\n        0i64 => (&mut y, 1i64),\n        _ => (&mut z2, 2i64)\n    }\n    *t.0 = 6i64\n    return 0\n}\n",
    );
    acc(
        "b7r17_match_reborrow_allowed",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 2i64\n    let mut k: i64 = 0i64\n    let q: &mut i64 = &mut z1\n    let r: &mut i64 = match k {\n        0i64 => &mut *q,\n        _ => &mut y\n    }\n    *r = 6i64\n    *q = 7i64\n    return 0\n}\n",
    );
}

// ---------------------------------------------------------------- B7-R18（新发现 P0 候选，IR-62 候选）：`&mut *vec_get(v,i)` 重借用未挂容器事实 → 容器替换/变更漏报（悬垂/UAF）
/// B7-R18（B7 十八轮边界探测；R17 `654dab40` 代码；rustc 1.100.1：元素借用期间替换/变更容器（drop 旧缓冲）→ 拒）：
/// **经 `&mut *vec_get(v,i)`/`&*vec_get(v,i)` 重借用的元素，必须受容器替换/变更约束**——
/// - XA `let q: &mut i64 = &mut *vec_get(sv.v,0); sv.v = sb.v; *q=7` → 旧 exit 0（替换释放旧 Vec 缓冲 → q 悬垂/UAF）；
/// - XB `let q = &mut *vec_get(sv.v,0); vec_push(sv.v, &mut z2); *q=7` → 旧 exit 0（push 重分配 → 悬垂）；
/// - XAshared `let s: &i64 = &*vec_get(sv.v,0); sv.v = sb.v; *s` → 旧 exit 0（共享悬垂）；
/// - XN `let q = &mut *vec_get(sv.v,0); z1=6; *q=7` → 旧 exit 0（根写与 q 别名）。
///
/// 根因：`&mut *vec_get(...)` 的 MIR 为 `_8 = vec_get(...)`；`_7 = ref mut _8.*`——Ref 重借用的是 **VecGet 临时**，
/// 事实 root 落临时 `_8`、ancestors 空，未挂元素基/容器 → R1/R2/R3 的「ancestors.first()==容器」规则全部漏掉。
/// 修：扫描期 `vecget_temp_origin[temp] = (容器根, 元素基 RefBase)`（同 R11 提示）；事实构建时 `Ref` 重借用
/// VecGet 临时（`temp.*`）→ 改挂元素基 root + 祖先 `[容器]`（同 `&mut *sv.v[0]` R1）；共享重借用自 `&mut`
/// 基 → soft_shared（XAshared）。
/// 允许：XL 重借用后正常读写（`*q=7; *q`）；XK `q` 之后不再用、直接 `vec_push`（NLL；q 借用已死）；XM 变更**其它** Vec。
#[test]
fn vec_get_reborrow_container_mutation_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct SV {\n    v: Vec<&mut i64>\n}\n";
    let two = format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sb = SV(vec_new())\n    vec_push(sb.v, &mut z2)\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n");
    // XA：替换容器（Drop 旧 Vec）→ 拒
    rej(
        "b7r18_vec_get_reborrow_then_replace",
        &format!("{two}    let q: &mut i64 = &mut *vec_get(sv.v, 0usize)\n    sv.v = sb.v\n    *q = 7i64\n    return 0\n}}\n"),
        "sv.v",
    );
    // XB：vec_push 同一容器（可能重分配）→ 拒
    rej(
        "b7r18_vec_get_reborrow_then_push",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *vec_get(sv.v, 0usize)\n    vec_push(sv.v, &mut z2)\n    *q = 7i64\n    return 0\n}}\n"),
        "sv.v",
    );
    // XAshared：共享重借用后替换容器 → 拒
    rej(
        "b7r18_vec_get_shared_reborrow_then_replace",
        &format!("{two}    let s: &i64 = &*vec_get(sv.v, 0usize)\n    sv.v = sb.v\n    let t: i64 = *s\n    return t\n}}\n"),
        "sv.v",
    );
    // XN：根写 z1 与 q 别名 → 拒
    rej(
        "b7r18_vec_get_reborrow_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *vec_get(sv.v, 0usize)\n    z1 = 6i64\n    *q = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // 允许：XL 正常读写；XK q 之后不再用（NLL）直接 push；XM 变更其它 Vec
    acc(
        "b7r18_vec_get_reborrow_read_write_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n    let q: &mut i64 = &mut *vec_get(sv.v, 0usize)\n    *q = 7i64\n    let t: i64 = *q\n    return t\n}}\n"),
    );
    acc(
        "b7r18_vec_get_reborrow_dead_before_push_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *vec_get(sv.v, 0usize)\n    vec_push(sv.v, &mut z2)\n    return 0\n}}\n"),
    );
    acc(
        "b7r18_vec_get_reborrow_other_vec_push_allowed",
        &format!("{two}    let mut y: i64 = 5i64\n    let q: &mut i64 = &mut *vec_get(sv.v, 0usize)\n    vec_push(sb.v, &mut y)\n    *q = 7i64\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B7-R19（新发现 P0 候选，IR-63 候选）：动态下标 `&mut *vec_get(v, i)` 重借用未挂容器事实（R18 动态残留）
/// B7-R19（B7 十九轮边界探测；R18 `9cc3add2` 代码；rustc 1.100.1：动态下标元素借用期间替换/变更容器/写被借根 → 拒）：
/// **R18 只覆盖常量下标 `&mut *vec_get(sv.v, 0)`；动态下标（条件赋值/非直线块 push）仍无元素基/容器事实**——
/// - YA `idx` 条件赋值；`&mut *vec_get(sv.v, idx)` 后 `sv.v = sb.v; *q=7` → 旧 exit 0（替换释放旧缓冲 → 悬垂）；
/// - YB 同上后 `vec_push(sv.v, &mut z2); *q=7` → 旧 exit 0（重分配 → 悬垂）；
/// - YC/YD 动态 q 后写元素根 `z2=6`（q 可能指向 z2）→ 旧 exit 0（别名根写）。
///
/// 根因：动态下标 `const_local_value` 解析失败（或常量解析成功但扫描期无精确映射——非直线块 push）→ `vecget_temp_origin`
/// 未命中；事实 root 落 VecGet 临时、ancestors 空。
/// 修：扫描期 `vecget_dyn_origin[temp] = (容器根, Vec 前缀, **扫描期元素基快照**)`（field_base ∪ vec_candidates；
/// 必须扫描期快照，后续 `sv.v=nv` 会清映射）；事实构建时 `Ref` 重借用该临时 → 走 R14 动态多基（整聚合代理 root=容器
/// + 逐元素基事实 root=z1/z2、祖先 [容器]）。
///
/// 允许：YL 正常读写（`*q=7; *q`）；YM 变更其它 Vec；YN `q` 之后不再用、直接 push（NLL）。
///
/// 注：YD（idx 恒 0、q 必指 z1 时写 z2）为安全顺序写（与 Man「push 后根写允许」语义一致），不作拒绝；
///
/// 保守：YC（idx 条件 0/1）写任一元素根均拒。
#[test]
fn dynamic_vec_get_reborrow_container_mutation_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct SV {\n    v: Vec<&mut i64>\n}\n";
    // YA：动态下标 q + 替换容器（非直线块 push；`sv.v = nv` 清映射）→ 拒
    rej(
        "b7r19_dyn_vec_get_reborrow_replace",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut idx: usize = 0usize\n    let mut flag: bool = true\n    if flag {{\n        idx = 0usize\n    }}\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *vec_get(sv.v, idx)\n    let mut nv: Vec<&mut i64> = vec_new()\n    sv.v = nv\n    *q = 7i64\n    return 0\n}}\n"),
        "sv.v",
    );
    // YB：动态下标 q + 同一容器 vec_push → 拒
    rej(
        "b7r19_dyn_vec_get_reborrow_push",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut idx: usize = 0usize\n    let mut flag: bool = true\n    if flag {{\n        idx = 0usize\n    }}\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let q: &mut i64 = &mut *vec_get(sv.v, idx)\n    vec_push(sv.v, &mut z2)\n    *q = 7i64\n    return 0\n}}\n"),
        "sv.v",
    );
    // YC：动态下标 q（idx 可能为 1）后写 z2 根 → 拒
    rej(
        "b7r19_dyn_vec_get_reborrow_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut idx: usize = 0usize\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n    let mut flag: bool = true\n    if flag {{\n        idx = 1usize\n    }}\n    let q: &mut i64 = &mut *vec_get(sv.v, idx)\n    z2 = 6i64\n    *q = 7i64\n    return 0\n}}\n"),
        "z2",
    );
    // 允许：YL 正常读写；YM 变更其它 Vec；YN q 不再用后直接 push（NLL）
    acc(
        "b7r19_dyn_vec_get_reborrow_read_write_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut idx: usize = 0usize\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n    let mut flag: bool = true\n    if flag {{\n        idx = 1usize\n    }}\n    let q: &mut i64 = &mut *vec_get(sv.v, idx)\n    *q = 7i64\n    let t: i64 = *q\n    return t\n}}\n"),
    );
    acc(
        "b7r19_dyn_vec_get_reborrow_other_vec_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut y: i64 = 5i64\n    let mut idx: usize = 0usize\n    let mut sb = SV(vec_new())\n    vec_push(sb.v, &mut z2)\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let mut flag: bool = true\n    if flag {{\n        idx = 0usize\n    }}\n    let q: &mut i64 = &mut *vec_get(sv.v, idx)\n    vec_push(sb.v, &mut y)\n    *q = 7i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r19_dyn_vec_get_reborrow_dead_before_push_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut idx: usize = 0usize\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let mut flag: bool = true\n    if flag {{\n        idx = 0usize\n    }}\n    let q: &mut i64 = &mut *vec_get(sv.v, idx)\n    vec_push(sv.v, &mut z2)\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B7-R20（新发现 P0 候选，IR-64 候选）：`&mut` 容器参数上的元素借用未挂容器/元素事实
/// B7-R20（B7 二十轮边界探测；R19 `aa2cdc55` 代码；rustc 1.100.1：`&mut` 容器参数上的元素借用期间替换/变更容器 → 拒）：
/// **`&mut SV` / `&mut Vec<&mut T>` 参数上的元素借用（`&mut *vec_get(v,i)`、`&mut *sv.v[i]`）未挂容器事实**——
/// - F1 `fn f(v: &mut Vec<&mut i64>) { q=&mut *vec_get(v,0); *v=nv; *q=7 }` → 旧 exit 0（替换释放旧缓冲 → 悬垂）；
/// - F3/F4 `fn f(sv:&mut SV)` 内 `vec_push(sv.v,&mut y)` / `fn f(v:&mut Vec<..>)` 内 `vec_push(*v,&mut y)` → 旧 exit 0（重分配 → 悬垂）；
/// - G6/G7 参数容器动态下标 `&mut *vec_get(sv.v,idx)` / `&mut *sv.v[idx]` 后 `vec_push(sv.v,..)` → 旧 exit 0；
/// - G8 `vec_set(*v,0,&mut y)` while q live → 旧 exit 0；G4 共享 `&*vec_get(v,0)` + `*v=nv` → 旧 exit 0；
/// - **YD（D198/P28 `92502d10` 必做；R19 残留 FN）**：`idx` 条件恒 0（非直线块）/常量 0（直线/非直线）→
///   `&mut *vec_get(sv.v, idx)` 后写兄弟根 `z2=6`：R18/R19 允（与 R1 K4 直接 `&mut *sv.v[0]`、Rust E0506、YC 不一致）
///   → **R20 起拒**：`vec_get` 重借用统一走动态多基（R14 代理 + 逐元素基，含兄弟元素；常量下标同样）——消息与 K4 一致。
///
/// 根因：R19 的 `vec_get` 动态 origin 只处理字段型地点且要求快照非空（参数容器无 field_base 元素映射）；
/// 直接元素重借用 `&mut *sv.v[i]` 经 `&mut SV` 参数时事实 root=参数、祖先 [参数]，R2/R3 旧要求 `root != 容器` → 漏。
/// 修：① 扫描期 VecGet 支持 `&mut` 容器参数地点（`[Deref]`/`[Deref,Field...]`），记空快照动态 origin；事实构建
/// 容器为 ref 局部时建代理事实 root=容器（祖先=holders，避免「中间引用」误报）→ R2/R3 识别；② R2（vec 变更）与
/// R3（容器写）对参数容器放行「祖先首=容器」或「容器为 ref 局部且事实 root=容器且 ancestors.first==holder」
/// （排除 `rr=&mut r` 这类纯重借用链事实 → H1 不误报）；③ R14 代理祖先仅对非多候选 ref 容器去容器（R27 多候选保持原链）；
/// ④ **YD 修复**：扫描期**所有** `vec_get` 都记动态 origin + 扫描期元素基快照（field_base ∪ vec_candidates），事实
/// 构建先走动态多基（常量下标亦含兄弟元素）——写兄弟根 `z2` 拒；R18 常量精确路径仅作回退。
///
/// 允许：G1 参数容器元素正常读写；G2 变更其它 Vec；G3 q 死后 push（NLL）；H1 `rr` 重借用链；H3 条件引用 `*q` 只写；
/// XL 常量 q 读写；YD 只 `*q` 读写（不写根）仍允。
#[test]
fn mut_ref_param_container_element_borrow_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct SV {\n    v: Vec<&mut i64>\n}\n";
    // F1：&mut Vec 参数上 vec_get 元素借用 + *v 替换 → 拒
    rej(
        "b7r20_param_vec_replace",
        &format!("{st}fn f(v: &mut Vec<&mut i64>) i64 {{\n    let q: &mut i64 = &mut *vec_get(v, 0usize)\n    let nv: Vec<&mut i64> = vec_new()\n    *v = nv\n    *q = 7i64\n    return 0\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    return f(&mut v)\n}}\n"),
        "v.*",
    );
    // F3：&mut SV 参数上直接元素借用 + vec_push(sv.v,..) → 拒
    rej(
        "b7r20_param_struct_push",
        &format!("{st}fn f(sv: &mut SV) i64 {{\n    let mut y: i64 = 5i64\n    let q: &mut i64 = &mut *sv.v[0]\n    vec_push(sv.v, &mut y)\n    *q = 7i64\n    return 0\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    return f(&mut sv)\n}}\n"),
        "sv.*.v",
    );
    // F4：&mut Vec 参数上 vec_get 元素借用 + vec_push(*v,..) → 拒
    rej(
        "b7r20_param_vec_push",
        &format!("{st}fn f(v: &mut Vec<&mut i64>) i64 {{\n    let mut y: i64 = 5i64\n    let q: &mut i64 = &mut *vec_get(v, 0usize)\n    vec_push(*v, &mut y)\n    *q = 7i64\n    return 0\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    return f(&mut v)\n}}\n"),
        "v.*",
    );
    // G8：&mut Vec 参数上 vec_get 元素借用 + vec_set(*v,..) → 拒
    rej(
        "b7r20_param_vec_set",
        &format!("{st}fn f(v: &mut Vec<&mut i64>) i64 {{\n    let mut y: i64 = 5i64\n    let q: &mut i64 = &mut *vec_get(v, 0usize)\n    vec_set(*v, 0usize, &mut y)\n    *q = 7i64\n    return 0\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    return f(&mut v)\n}}\n"),
        "v.*",
    );
    // G6：&mut SV 参数上动态下标 vec_get + vec_push(sv.v,..) → 拒
    rej(
        "b7r20_param_struct_dyn_vec_get_push",
        &format!("{st}fn f(sv: &mut SV, idx: usize) i64 {{\n    let mut y: i64 = 5i64\n    let q: &mut i64 = &mut *vec_get(sv.v, idx)\n    vec_push(sv.v, &mut y)\n    *q = 7i64\n    return 0\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    return f(&mut sv, 0usize)\n}}\n"),
        "sv.*.v",
    );
    // G4：&mut Vec 参数上共享元素借用 + *v 替换 → 拒（共享借用也阻止释放/替换）
    rej(
        "b7r20_param_shared_replace",
        &format!("{st}fn f(v: &mut Vec<&mut i64>) i64 {{\n    let s: &i64 = &*vec_get(v, 0usize)\n    let nv: Vec<&mut i64> = vec_new()\n    *v = nv\n    let t: i64 = *s\n    return t\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    return f(&mut v)\n}}\n"),
        "v.*",
    );
    // G5：&mut SV 整体替换 `*sv = SV(nv)` while q live → 拒
    rej(
        "b7r20_param_struct_whole_replace",
        &format!("{st}fn f(sv: &mut SV) i64 {{\n    let q: &mut i64 = &mut *sv.v[0]\n    let nv: Vec<&mut i64> = vec_new()\n    *sv = SV(nv)\n    *q = 7i64\n    return 0\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    return f(&mut sv)\n}}\n"),
        "sv.*",
    );
    // YD（D198/P28 必做）：常量/条件恒 0 下标 ^vec_get 后写兄弟根 z2 → 拒（与 R1 K4/Rust E0506/YC 一致）
    rej(
        "b7r20_yd_cond0_nonstraight_sibling_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut idx: usize = 0usize\n    let mut flag: bool = true\n    if flag {{\n        idx = 0usize\n    }}\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n    let q: &mut i64 = &mut *vec_get(sv.v, idx)\n    z2 = 6i64\n    *q = 7i64\n    return 0\n}}\n"),
        "z2",
    );
    rej(
        "b7r20_yd_straight_const0_sibling_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n    let q: &mut i64 = &mut *vec_get(sv.v, 0usize)\n    z2 = 6i64\n    *q = 7i64\n    return 0\n}}\n"),
        "z2",
    );
    rej(
        "b7r20_yd_nonstraight_const0_sibling_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut flag: bool = true\n    if flag {{\n        return 0\n    }}\n    let mut sv = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    vec_push(sv.v, &mut z2)\n    let q: &mut i64 = &mut *vec_get(sv.v, 0usize)\n    z2 = 6i64\n    *q = 7i64\n    return 0\n}}\n"),
        "z2",
    );
    // 允许：G1 正常读写；G2 其它 Vec；G3 q 死后 push（NLL）；H1 rr 重借用链；H3 条件引用 *q 只写
    acc(
        "b7r20_param_read_write_allowed",
        "fn f(v: &mut Vec<&mut i64>) i64 {\n    let q: &mut i64 = &mut *vec_get(v, 0usize)\n    *q = 7i64\n    let t: i64 = *q\n    return t\n}\nfn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    return f(&mut v)\n}\n",
    );
    acc(
        "b7r20_param_other_vec_allowed",
        "fn f(v: &mut Vec<&mut i64>, w: &mut Vec<&mut i64>) i64 {\n    let mut y: i64 = 5i64\n    let q: &mut i64 = &mut *vec_get(v, 0usize)\n    vec_push(*w, &mut y)\n    *q = 7i64\n    return 0\n}\nfn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut v: Vec<&mut i64> = vec_new()\n    let mut w: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    vec_push(w, &mut z2)\n    return f(&mut v, &mut w)\n}\n",
    );
    acc(
        "b7r20_param_q_dead_push_allowed",
        "fn f(v: &mut Vec<&mut i64>) i64 {\n    let mut y: i64 = 5i64\n    let q: &mut i64 = &mut *vec_get(v, 0usize)\n    vec_push(*v, &mut y)\n    return 0\n}\nfn main() i64 {\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    return f(&mut v)\n}\n",
    );
    acc(
        "b7r20_rr_chain_allowed",
        "fn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    let mut r: &mut Vec<i64> = &mut v\n    vec_push(r, 1i64)\n    let mut rr: &mut &mut Vec<i64> = &mut r\n    vec_push(*rr, 4i64)\n    let d = vec_len(v) as i64\n    return d\n}\n",
    );
    acc(
        "b7r20_cond_ref_q_only_allowed",
        "fn main() i64 {\n    let mut x: i64 = 1i64\n    let mut y: i64 = 2i64\n    let mut z: i64 = 3i64\n    let mut flag: bool = true\n    let mut r: &mut i64 = &mut z\n    if flag { r = &mut x } else { r = &mut y }\n    let q: &mut i64 = &mut *r\n    *q = 6i64\n    return 0\n}\n",
    );
}

// ---------------------------------------------------------------- B7-R21（新发现 P0 候选，IR-65 候选）：`&mut` 参数字段/嵌套容器写漏挂元素借用事实
/// B7-R21（B7 二十一轮边界探测；R20 `e59bfca9` 代码；rustc 1.100.1：`&mut` 参数字段/嵌套容器替换期间元素借用 → 拒）：
/// **`&mut Outer` 参数上 `q=&mut *vec_get(o.i.v,0)` 后经字段/嵌套容器写/替换漏报**——`map_read_place` 对
/// `o.*.i.v`（首 Deref、无 holder==参数 事实）返回 None → `check_write_place` 早退、R3 容器写不执行：
/// - N3 `o.i.v = nv`（替换 Vec 字段）→ 旧 exit 0（释放旧缓冲 → q 悬垂；rustc E0506）；
/// - M1 `o.i = Inner(nv)`（替换嵌套结构体字段）→ 旧 exit 0（drop 内 Vec → 悬垂；E0506）；
/// - M4 `*o = Outer(Inner(nv))`（整体替换参数 referent）→ 旧 exit 0（E0506）；
/// - M3 `o.i.v[0] = &mut y`（元素槽写）→ 旧 exit 0（E0499）。
///
/// 修：`alt_deref_param_probe`——首投影 Deref 且 local 为 ref 局部时，探针取 root=参数、path=去掉首 Deref 的剩余路径；
/// `check_write_place` 在 map_read_place None（且非 Box 根）时用该探针：若与活跃事实冲突 → 以它为 probe 走通用/R3 检查；
/// 否则保持 None。`check_drop` 同样回退（M6 字段 drop 语法不支持，对称完备）。
///
/// 允许：M5 只读 `vec_len(o.i.v)`；M7 q 死后替换 `o.i.v=nv`（NLL）；M10 写无关标量字段 `o.i.x`；M11 q 死后 `o.i=Inner(nv)`。
///
/// 保持：N2 `&mut *o.i.v[0]` + `o.i.v=nv` 拒；M8/M9 直接 q 嵌套替换拒；N4 双重元素借用拒；N5 pop/N6 动态下标替换拒；N7 `*sv=SV(nv)` 拒。
#[test]
fn mut_ref_param_field_container_write_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st =
        "struct Inner {\n    v: Vec<&mut i64>,\n    x: i64\n}\nstruct Outer {\n    i: Inner\n}\n";
    let q_dyn = "    let q: &mut i64 = &mut *vec_get(o.i.v, 0usize)\n";
    // N3：o.i.v = nv → 拒
    rej(
        "b7r21_nested_param_vec_field_replace",
        &format!("{st}fn f(o: &mut Outer) i64 {{\n{q_dyn}    let mut nv: Vec<&mut i64> = vec_new()\n    o.i.v = nv\n    *q = 7i64\n    return 0\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut o = Outer(Inner(vec_new(), 1i64))\n    vec_push(o.i.v, &mut z1)\n    return f(&mut o)\n}}\n"),
        "o.*.i.v",
    );
    // M1：o.i = Inner(nv) → 拒
    rej(
        "b7r21_nested_param_inner_replace",
        &format!("{st}fn f(o: &mut Outer) i64 {{\n{q_dyn}    let mut nv: Vec<&mut i64> = vec_new()\n    o.i = Inner(nv, 1i64)\n    *q = 7i64\n    return 0\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut o = Outer(Inner(vec_new(), 1i64))\n    vec_push(o.i.v, &mut z1)\n    return f(&mut o)\n}}\n"),
        "o.*.i",
    );
    // M4：*o = Outer(Inner(nv)) → 拒
    rej(
        "b7r21_nested_param_whole_outer_replace",
        &format!("{st}fn f(o: &mut Outer) i64 {{\n{q_dyn}    let mut nv: Vec<&mut i64> = vec_new()\n    *o = Outer(Inner(nv, 1i64))\n    *q = 7i64\n    return 0\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut o = Outer(Inner(vec_new(), 1i64))\n    vec_push(o.i.v, &mut z1)\n    return f(&mut o)\n}}\n"),
        "o.*",
    );
    // M3：o.i.v[0] = &mut y（元素槽写）→ 拒
    rej(
        "b7r21_nested_param_elem_slot_write",
        &format!("{st}fn f(o: &mut Outer) i64 {{\n    let mut y: i64 = 5i64\n{q_dyn}    o.i.v[0] = &mut y\n    *q = 7i64\n    return 0\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut o = Outer(Inner(vec_new(), 1i64))\n    vec_push(o.i.v, &mut z1)\n    return f(&mut o)\n}}\n"),
        "o.*.i.v",
    );
    // 允许：M5 只读；M7 q 死后替换；M10 写无关标量；M11 q 死后整 Inner 替换
    acc(
        "b7r21_nested_param_read_len_allowed",
        &format!("{st}fn f(o: &mut Outer) i64 {{\n{q_dyn}    let n: i64 = vec_len(o.i.v) as i64\n    *q = 7i64\n    return n\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut o = Outer(Inner(vec_new(), 1i64))\n    vec_push(o.i.v, &mut z1)\n    return f(&mut o)\n}}\n"),
    );
    acc(
        "b7r21_nested_param_q_dead_vec_replace_allowed",
        &format!("{st}fn f(o: &mut Outer) i64 {{\n{q_dyn}    *q = 7i64\n    let mut nv: Vec<&mut i64> = vec_new()\n    o.i.v = nv\n    return 0\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut o = Outer(Inner(vec_new(), 1i64))\n    vec_push(o.i.v, &mut z1)\n    return f(&mut o)\n}}\n"),
    );
    acc(
        "b7r21_nested_param_scalar_field_write_allowed",
        &format!("{st}fn f(o: &mut Outer) i64 {{\n{q_dyn}    o.i.x = 9i64\n    *q = 7i64\n    return o.i.x\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut o = Outer(Inner(vec_new(), 1i64))\n    vec_push(o.i.v, &mut z1)\n    return f(&mut o)\n}}\n"),
    );
    acc(
        "b7r21_nested_param_q_dead_inner_replace_allowed",
        &format!("{st}fn f(o: &mut Outer) i64 {{\n{q_dyn}    *q = 7i64\n    let mut nv: Vec<&mut i64> = vec_new()\n    o.i = Inner(nv, 1i64)\n    return 0\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut o = Outer(Inner(vec_new(), 1i64))\n    vec_push(o.i.v, &mut z1)\n    return f(&mut o)\n}}\n"),
    );
}

// ---------------------------------------------------------------- B7-R22（新发现 P0 候选，IR-66 候选）：match 枚举 payload 移动取出的 `&mut` 绑定别名漏挂事实
/// B7-R22（B7 二十二轮边界探测；R21 `52274c2c` 代码；rustc 1.100.1：枚举 payload 取出的 &mut 绑定存活期间写被借根 → 拒）：
/// **`let e = EV::A(&mut z1); let r: &mut i64 = match e { EV::A(q) => q, EV::B(q) => q }; z1=5; *r=7` 旧 exit 0**（FN；rustc E0506）。
/// 根因：枚举 payload 移动（`EnumPayload`）到临时/具名 ref 局部链只更新 `ref_bases`/`ref_candidates`（B6-R4/R27），
/// **未为取出的 `&mut` 绑定建立事实**；写被借根 `z1` 时无 fact 命中（`z1` 旧事实 holder=_4 已随 e 移动结束）。
/// 修：事实构建后补一段——具名 mut-ref 目标由 `EnumPayload` 或临时链（`Use(tmp)`）赋值、且候选基链含 Enum 祖先时，
/// 为每个候选基建事实（root=基、holder=目标、祖先=基链+[目标]）；多候选（A/B 两臂 q）覆盖两根基（z1/z2）。
/// 允许：Q2e/r 死后写根；Q2p `*r=7` 后 return z1；Q2n `*r=7` 后写无关 z2；Q2 正常 `*r=7` 后写 z1（r 已死）。
/// 保持：Q2b `e` 存活时写 z1 拒；Q2o 共享 `&i64` 枚举写根拒；`let r = q` 直接复制 &mut 拒；Q5/Q2o 既有路径。
#[test]
fn enum_payload_match_mut_ref_root_write_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "enum EV {\n    A(&mut i64),\n    B(&mut i64)\n}\nenum ES {\n    A(&i64),\n    B(&i64)\n}\n";
    // Q2g：e=A(z1)；r 取自 match；z1=5 while r live → 拒
    rej(
        "b7r22_enum_match_r_live_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let e: EV = EV::A(&mut z1)\n    let r: &mut i64 = match e {{ EV::A(q) => q, EV::B(q) => q }}\n    z1 = 5i64\n    *r = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // Q2k：e=B(z2)；z2=5 while r live → 拒
    rej(
        "b7r22_enum_match_b_branch_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let e: EV = EV::B(&mut z2)\n    let r: &mut i64 = match e {{ EV::A(q) => q, EV::B(q) => q }}\n    z2 = 5i64\n    *r = 7i64\n    return 0\n}}\n"),
        "z2",
    );
    // Q2b：e 存活时写 z1 → 拒（保持）
    rej(
        "b7r22_enum_e_live_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let e: EV = EV::A(&mut z1)\n    z1 = 5i64\n    let r: &mut i64 = match e {{ EV::A(q) => q, EV::B(q) => q }}\n    *r = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // Q2o：共享 &i64 枚举写根 → 拒（保持）
    rej(
        "b7r22_shared_enum_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let e: ES = ES::A(&z1)\n    let s: &i64 = match e {{ ES::A(q) => q, ES::B(q) => q }}\n    z1 = 5i64\n    let t: i64 = *s\n    return t\n}}\n"),
        "z1",
    );
    // 允许：Q2e r 死后写根；Q2p `*r=7` 后 return z1；Q2n `*r=7` 后写无关 z2；Q2 正常 *r
    acc(
        "b7r22_enum_match_r_dead_root_write_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let e: EV = EV::A(&mut z1)\n    let r: &mut i64 = match e {{ EV::A(q) => q, EV::B(q) => q }}\n    *r = 7i64\n    z1 = 5i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r22_enum_match_use_then_return_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let e: EV = EV::A(&mut z1)\n    let r: &mut i64 = match e {{ EV::A(q) => q, EV::B(q) => q }}\n    *r = 7i64\n    return z1\n}}\n"),
    );
    acc(
        "b7r22_enum_match_r_dead_unrelated_write_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let e: EV = EV::A(&mut z1)\n    let r: &mut i64 = match e {{ EV::A(q) => q, EV::B(q) => q }}\n    *r = 7i64\n    z2 = 6i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r22_enum_match_r_only_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let e: EV = EV::A(&mut z1)\n    let r: &mut i64 = match e {{ EV::A(q) => q, EV::B(q) => q }}\n    *r = 7i64\n    z1 = 5i64\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B7-R23（新发现 P0 候选，IR-67 候选）：枚举 payload 聚合（含 &mut 的 struct / Vec）经 match 取出后别名事实丢失
/// B7-R23（B7 二十三轮边界探测；R22 `f5dea3b0` 代码；rustc 1.100.1：枚举 payload 聚合取出的 &mut 别名存活期间写被借根 → 拒）：
/// **`enum EW { A(WR), B(WR) }`（`WR{r:&mut i64}`）/ `EVV { A(Vec<&mut i64>), B(...) }`；`let w = match e { EW::A(w)=>w, EW::B(w)=>w }` 后
/// 事实 holder 仍在被搬进枚举的源（`&mut` 临时 / `v`），match 移动 e 后事实随源结束、聚合 w 未继承 → 写 z1 漏报**：
/// - R1f `let e=EW::A(WR(&mut z1)); let w=match e{...}; z1=5; *w.r=7` → 旧 exit 0（FN；rustc E0506）；
/// - R2c `let e=EVV::A(v); let mut w=match e{...}; let q=&mut *w[0]; z1=5; *q=7` → 旧 exit 0（FN；E0506）；
/// - R2d `...; z1=5; let q=&mut *w[0]; *q=7` → 旧 exit 0（FN；E0506）；
///
/// 根因：R22 只处理 ref 型 payload 目标；聚合 payload 的 `EnumPayload` 目标（WR/Vec 临时）未重挂 holder；后续 `Use` 聚合/Vec 移动链
/// 也未把事实带到 w；且 `q=&mut *w[0]` 的引用事实 root=w（holder_base[w] 在事实构建期尚未建立）写 z1 不命中。
/// 修：① 顺序扫描维护 `moved[局部]`=已搬入源集合（Aggregate/Use/EnumPayload 传播）；`EnumPayload→聚合/Vec 目标`处把
/// holder∈moved[源]∪{源} 的事实改挂到目标（重构 holder_base）；② 派生链上 `Use` 聚合/Vec 移动预重挂（与 R18 一致）；
/// ③ 后处理：派生局部 h（holder_base[h].root≠h）上 root==h 的引用事实改挂基 root+祖先 [h]（R2c 的 q）。
///
/// 允许：R1b `*w.r=7` 后 z1=5（w 死/NLL）；R2e `*q=7` 后 z1=5；R2f 仅 `*q=7`；R7 `EVB::B` 单臂。保持：R2b push while q 拒；
/// R9 `o.w` 字段移动拒（R18）；R10 臂内 `w.r` copy-out 拒；R3/R5/R6（R22）拒；R1/R2 其它。
#[test]
fn enum_payload_aggregate_extract_mut_alias_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct WR {\n    r: &mut i64\n}\nenum EW {\n    A(WR),\n    B(WR)\n}\nenum EVV {\n    A(Vec<&mut i64>),\n    B(Vec<&mut i64>)\n}\nenum EVB {\n    A(&mut i64),\n    B\n}\n";
    // R1f：EW::A(WR(&mut z1)) 取 w；z1=5 while w live → 拒
    rej(
        "b7r23_enum_wr_payload_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let e: EW = EW::A(WR(&mut z1))\n    let w = match e {{ EW::A(w) => w, EW::B(w) => w }}\n    z1 = 5i64\n    *w.r = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // R2c：EVV::A(v) 取 w；q=&mut *w[0]；z1=5 while q live → 拒
    rej(
        "b7r23_enum_vec_payload_q_live_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let e: EVV = EVV::A(v)\n    let mut w: Vec<&mut i64> = match e {{ EVV::A(w) => w, EVV::B(w) => w }}\n    let q: &mut i64 = &mut *w[0]\n    z1 = 5i64\n    *q = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // R2d：同 R2c 但 z1=5 在 q 之前（w 持有 &mut z1）→ 拒
    rej(
        "b7r23_enum_vec_payload_root_write_before_q",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let e: EVV = EVV::A(v)\n    let mut w: Vec<&mut i64> = match e {{ EVV::A(w) => w, EVV::B(w) => w }}\n    z1 = 5i64\n    let q: &mut i64 = &mut *w[0]\n    *q = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // R2b：取 w 后 q live + vec_push(w,..) → 拒（回归保持）
    rej(
        "b7r23_enum_vec_payload_push_while_q",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 5i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let e: EVV = EVV::A(v)\n    let mut w: Vec<&mut i64> = match e {{ EVV::A(w) => w, EVV::B(w) => w }}\n    let q: &mut i64 = &mut *w[0]\n    vec_push(w, &mut y)\n    *q = 7i64\n    return 0\n}}\n"),
        "w",
    );
    // 允许：R1b w 死后再写根；R2e q 死后写根；R2f 仅 *q；R7 EVB::B 单臂
    acc(
        "b7r23_enum_wr_payload_dead_root_write_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let e: EW = EW::A(WR(&mut z1))\n    let w = match e {{ EW::A(w) => w, EW::B(w) => w }}\n    *w.r = 7i64\n    z1 = 5i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r23_enum_vec_payload_q_dead_root_write_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let e: EVV = EVV::A(v)\n    let mut w: Vec<&mut i64> = match e {{ EVV::A(w) => w, EVV::B(w) => w }}\n    let q: &mut i64 = &mut *w[0]\n    *q = 7i64\n    z1 = 5i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r23_enum_vec_payload_q_only_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let e: EVV = EVV::A(v)\n    let mut w: Vec<&mut i64> = match e {{ EVV::A(w) => w, EVV::B(w) => w }}\n    let q: &mut i64 = &mut *w[0]\n    *q = 7i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r23_enum_b_only_arm_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let e: EVB = EVB::B\n    let r: &mut i64 = match e {{ EVB::A(q) => q, EVB::B => &mut z2 }}\n    z1 = 5i64\n    *r = 7i64\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B7-R24（新发现 P0 候选，IR-68 候选）：聚合构造搬入 &mut 别名（`O(w)`/`(w,1)`）+ 嵌套 WRV 的 vec_get 元素借用事实丢失
/// B7-R24（B7 二十四轮边界探测；R23 `2f5aae87` 代码；rustc 1.100.1：`E0506`/`E0499` 拒）：
/// 1. **聚合构造搬入**：`let e=EW::A(WR(&mut z1)); let w=match e{EW::A(w)=>w,EW::B(w)=>w}; let o=O(w); z1=5; *o.w.r=7`
///    （S6）旧 exit 0（FN；rustc E0506）——w 搬入 o 后事实 holder=w 随 w 结束，o 未继承；`let q=&mut *o.w.r; z1=5`（S6c）、
///    `let t=(w,1i64); z1=5; *t.0.r=7`（S6d）同（旧 FN）；直接 `O(w)` 无 match 的 `O(WR(&mut z1))` 旧已拒（S6f 保持；S6g 允许）。
///
/// 2. **嵌套 Vec 字段**：`enum EW3{A(WRV),B(WRV)}`（`WRV{v:Vec<&mut i64>}`）；取 w 后 `q=&mut *vec_get(w.v,0)`；
///    `vec_push(w.v,&mut y)` while q（S3b）旧 exit 0（FN；rustc E0499）——`vec_get` 临时根未挂 w；`&mut *w.v[1]` 直接下标旧已拒（S2c 保持）。
///    **残留（未修；诚实）**：S2b `let mut w=match...; q=&mut *vec_get(w.v,1); z1=5; *q=7` 仍允（FN；rustc E0506）——vec_get 临时事实
///    在 NLL 下未保活 w 的根事实；记 R25 候选/IR-68 边界（不进本测试）。
///
/// 修：① R23 moved/derived 重挂扩展到 **Aggregate 聚合目标**（`O(w)`/`(w,1)`；holder∈sources → o；derived+holder_base）；
/// ② `vec_get` 临时根（`vecget_dyn_origin`）容器为派生聚合且扫描快照为空 → 引用事实 root=容器 + 祖先 [容器]（S3b 拒）。
///
/// 允许：S6b `let o=O(w); z1=5`（o 未使用；Rust 允）、S6e `*o.w.r=7` 后 `z1=5`（o 死）、S6g 直接 `O(WR)` 后写（dead）、
/// S4 `WRV` 取 w 未使用后 `z1=5`（Rust 允：w 未被借用到 z1 写）；S8 `EW::B` 写无关 z1 允。
#[test]
fn aggregate_construction_move_mut_alias_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct WR {\n    r: &mut i64\n}\nstruct O {\n    w: WR\n}\nenum EW {\n    A(WR),\n    B(WR)\n}\nstruct WRV {\n    v: Vec<&mut i64>\n}\nenum EW3 {\n    A(WRV),\n    B(WRV)\n}\n";
    let wr_match = "    let e: EW = EW::A(WR(&mut z1))\n    let w = match e { EW::A(w) => w, EW::B(w) => w }\n";
    // S6：O(w) 搬入；z1=5 while o live（且随后 *o.w.r=7）→ 拒
    rej(
        "b7r24_struct_move_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n{wr_match}    let o = O(w)\n    z1 = 5i64\n    *o.w.r = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // S6c：O(w) 后 q=&mut *o.w.r；z1=5 while q live → 拒
    rej(
        "b7r24_struct_move_q_live_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n{wr_match}    let o = O(w)\n    let q: &mut i64 = &mut *o.w.r\n    z1 = 5i64\n    *q = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // S6d：元组 (w,1) 搬入；z1=5 while t live → 拒
    rej(
        "b7r24_tuple_move_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n{wr_match}    let t = (w, 1i64)\n    z1 = 5i64\n    *t.0.r = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // S3b：WRV 取 w；q=&mut *vec_get(w.v,0)；vec_push(w.v,&mut y) while q → 拒
    rej(
        "b7r24_nested_wrv_vecget_push_while_q",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 5i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let e: EW3 = EW3::A(WRV(v))\n    let mut w = match e {{ EW3::A(w) => w, EW3::B(w) => w }}\n    let q: &mut i64 = &mut *vec_get(w.v, 0usize)\n    vec_push(w.v, &mut y)\n    *q = 7i64\n    return 0\n}}\n"),
        "w",
    );
    // 允许：S6b o 未使用；S6e o 死后再写；S6g 直接 O(WR) 后写（dead）；S4 WRV 取 w 未使用后写根（Rust 允）
    acc(
        "b7r24_struct_move_o_unused_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n{wr_match}    let o = O(w)\n    z1 = 5i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r24_struct_move_o_dead_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n{wr_match}    let o = O(w)\n    *o.w.r = 7i64\n    z1 = 5i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r24_direct_struct_move_dead_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let o = O(WR(&mut z1))\n    *o.w.r = 7i64\n    z1 = 5i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r24_enum_wrv_unused_root_write_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let e: EW3 = EW3::A(WRV(v))\n    let w = match e {{ EW3::A(w) => w, EW3::B(w) => w }}\n    z1 = 5i64\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B7-R25：枚举 payload 派生的嵌套 WRV + vec_get 元素引用（R24 残留 S2b/Q1）事实→代理
/// B7-R25（B7 二十五轮；R24 `b5a4e039` 代码；补齐 R24 残留 **S2b**；rustc 1.100.1：E0506/E0499 拒）：
/// `enum EW3{A(WRV),B(WRV)}`（`WRV{v:Vec<&mut i64>}`）；`let mut w=match e{...}` 取 w；`let q=&mut *vec_get(w.v,1)`
/// 的临时根（`vecget_dyn_origin`）容器=派生聚合 w、扫描快照空 → R24 只把 q 事实 root 改挂 w；写兄弟/同元素根不命中：
/// - Q1 `q=vec_get(w.v,1); z1=5; *q=7`（写兄弟根 while q live）旧 exit 0（FN；E0506）；
/// - Q2 `q=vec_get(w.v,0); z1=5; *q=7`（写同元素根 while q live）旧 exit 0（FN；E0506）；
/// - Q7 `q=vec_get(w.v,1); z2=5; *q=7`（写所借元素根 while q live）旧 exit 0（FN；E0506）；
///
/// 修：按容器 w 的当前元素根（holder==w 事实 root）为 q 追加**代理事实** root=z1/z2（holder=q，祖先含 w；仅在多元素根时；
/// 唯一根由 R23 第二段 root 改挂覆盖）；写 z1/z2 while q live 命中；`*q` 仍允；`vec_push(w.v)` 仍拒（Q11 保持，额外出现
/// 一条 `&mut y` 自冲突诊断，保守方向；不宣称诊断精简）；q 死/NLL 后代理随 q 结束（Q6 允）。
///
/// 允许：Q6 `q=vec_get(w.v,1); *q=7; z1=5`；Q9 仅 `*q=7`；Q10 `*q=7` 后 z1=5；S4 `w` 未使用后 `z1=5`（均 Rust 允）。
#[test]
fn enum_payload_nested_wrv_vecget_root_write_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct WRV {\n    v: Vec<&mut i64>\n}\nenum EW3 {\n    A(WRV),\n    B(WRV)\n}\n";
    let head = "    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    vec_push(v, &mut z2)\n    let e: EW3 = EW3::A(WRV(v))\n    let mut w = match e { EW3::A(w) => w, EW3::B(w) => w }\n";
    // Q1：q 取元素 1；写兄弟根 z1 while q live → 拒
    rej(
        "b7r25_enum_wrv_vecget_sibling_root",
        &format!("{st}fn main() i64 {{\n{head}    let q: &mut i64 = &mut *vec_get(w.v, 1usize)\n    z1 = 5i64\n    *q = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // Q2：q 取元素 0；写同元素根 z1 while q live → 拒
    rej(
        "b7r25_enum_wrv_vecget_same_elem_root",
        &format!("{st}fn main() i64 {{\n{head}    let q: &mut i64 = &mut *vec_get(w.v, 0usize)\n    z1 = 5i64\n    *q = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // Q7：q 取元素 1；写所借元素根 z2 while q live → 拒
    rej(
        "b7r25_enum_wrv_vecget_elem_root",
        &format!("{st}fn main() i64 {{\n{head}    let q: &mut i64 = &mut *vec_get(w.v, 1usize)\n    z2 = 5i64\n    *q = 7i64\n    return 0\n}}\n"),
        "z2",
    );
    // Q11：取 w 后 q=vec_get(w.v,0)；vec_push(w.v,&mut y) while q → 拒（回归保持）
    rej(
        "b7r25_enum_wrv_vecget_push_while_q",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 5i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let e: EW3 = EW3::A(WRV(v))\n    let mut w = match e {{ EW3::A(w) => w, EW3::B(w) => w }}\n    let q: &mut i64 = &mut *vec_get(w.v, 0usize)\n    vec_push(w.v, &mut y)\n    *q = 7i64\n    return 0\n}}\n"),
        "w.v",
    );
    // 允许：Q9 仅 *q；Q10 *q 后 z1=5；Q6 *q 后 z1=5（同 Q10）；S4 w 未使用后 z1=5
    acc(
        "b7r25_enum_wrv_vecget_q_only_allowed",
        &format!("{st}fn main() i64 {{\n{head}    let q: &mut i64 = &mut *vec_get(w.v, 1usize)\n    *q = 7i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r25_enum_wrv_vecget_q_dead_then_root_allowed",
        &format!("{st}fn main() i64 {{\n{head}    let q: &mut i64 = &mut *vec_get(w.v, 1usize)\n    *q = 7i64\n    z1 = 5i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r25_enum_wrv_unused_root_write_allowed",
        &format!("{st}fn main() i64 {{\n{head}    z1 = 5i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r25_enum_wrv_vecget_sibling_after_q_dead_allowed",
        &format!("{st}fn main() i64 {{\n{head}    let q: &mut i64 = &mut *vec_get(w.v, 0usize)\n    *q = 7i64\n    z2 = 5i64\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B7-R26：`vec_push(p, v)` 把含 &mut 的聚合/嵌套 Vec 搬进 Vec p（元素事实未重挂）
/// B7-R26（B7 二十六轮；R25 `d8245cf9` 代码；rustc 1.100.1：E0506 拒）：
/// **`Vec<T>` 的 T = `Vec<&mut i64>` 或含 `Vec<&mut i64>` 的 struct（`WRV`）**：`vec_push(p, v)` 把含 &mut 的聚合搬进 p；
/// 元素事实 holder 仍在 v/临时，移动后随 v 结束，p 未继承 → 写被借根漏报：
/// - C1 `Vec<Vec<&mut i64>>`：`vec_push(v,&mut z1); vec_push(p,v); z1=5; vec_push(p,v2)`（p 之后仍用）旧 exit 0（FN；E0506）；
/// - C3 `Vec<WRV>`：`vec_push(p, WRV(v)); z1=5; 再 vec_push(p, WRV(v2))` 旧 exit 0（FN；E0506）；
///
/// 修（R23 moved/derived 扫描新增 `Rvalue::VecPush`）：按 value 源集合（`moved[arg]∪{arg}`）把 holder 重挂到容器 p
/// （`derived.insert(p)`；重算 holder_base；`moved[p]` 并入源）；p 未使用/在 z1 写前已死 → 按 NLL 放行（A2/C7/D1/D2 允）。
///
/// 保持：C4 `Vec<WR>`（R2 既有元素事实）、B2/B3 `O2(WRV)` + `vec_get`（R24/R25 既有）仍拒。
///
/// 允许：A2 `Vec<Vec>` p 未使用后 z1=5；C7 `Vec<WR>` p 未使用；D1 `Vec<Vec>` p 在 z1 写前已死；D2 `Vec<WRV>` p 未使用
/// （均 Rust 允）。
#[test]
fn vec_push_aggregate_containing_mut_alias_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct WR {\n    r: &mut i64\n}\nstruct WRV {\n    v: Vec<&mut i64>\n}\nstruct O2 {\n    w: WRV\n}\n";
    // C1：Vec<Vec<&mut>>；p 在 z1=5 之后仍用（second push）→ 拒
    rej(
        "b7r26_vecvec_push_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 5i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let mut p: Vec<Vec<&mut i64>> = vec_new()\n    vec_push(p, v)\n    z1 = 5i64\n    let mut v2: Vec<&mut i64> = vec_new()\n    vec_push(v2, &mut y)\n    vec_push(p, v2)\n    return 0\n}}\n"),
        "z1",
    );
    // C3：Vec<WRV>；p 在 z1=5 之后仍用 → 拒
    rej(
        "b7r26_vec_wrv_push_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 5i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let mut p: Vec<WRV> = vec_new()\n    vec_push(p, WRV(v))\n    z1 = 5i64\n    let mut v2: Vec<&mut i64> = vec_new()\n    vec_push(v2, &mut y)\n    vec_push(p, WRV(v2))\n    return 0\n}}\n"),
        "z1",
    );
    // C4：Vec<WR>；WR(&mut z1) 入 Vec 后 z1=5 while p live → 拒（R2 既有保持）
    rej(
        "b7r26_vec_wr_push_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 5i64\n    let mut p: Vec<WR> = vec_new()\n    vec_push(p, WR(&mut z1))\n    z1 = 5i64\n    vec_push(p, WR(&mut y))\n    return 0\n}}\n"),
        "z1",
    );
    // B3：O2(WRV(v)) 后 vec_get(o.w.v,0) 取 q；z1=5 while q live → 拒（R24/R25 既有保持）
    rej(
        "b7r26_o2_wrv_vecget_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let o = O2(WRV(v))\n    let q: &mut i64 = &mut *vec_get(o.w.v, 0usize)\n    z1 = 5i64\n    *q = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // 允许：A2 p 未使用；C7 Vec<WR> p 未使用；D1 p 在 z1 前已死；D2 Vec<WRV> p 未使用
    acc(
        "b7r26_vecvec_p_unused_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let mut p: Vec<Vec<&mut i64>> = vec_new()\n    vec_push(p, v)\n    z1 = 5i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r26_vec_wr_p_unused_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut p: Vec<WR> = vec_new()\n    vec_push(p, WR(&mut z1))\n    z1 = 5i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r26_vecvec_p_dead_before_root_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut y: i64 = 5i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let mut p: Vec<Vec<&mut i64>> = vec_new()\n    vec_push(p, v)\n    let mut v2: Vec<&mut i64> = vec_new()\n    vec_push(v2, &mut y)\n    vec_push(p, v2)\n    z1 = 5i64\n    return 0\n}}\n"),
    );
    acc(
        "b7r26_vec_wrv_p_unused_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let mut p: Vec<WRV> = vec_new()\n    vec_push(p, WRV(v))\n    z1 = 5i64\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B7-R27：同一调用的多个实参别名（`two(&mut z1, &mut z1)` 等）未检
/// B7-R27（B7 二十七轮；R26 `f2c2bc48` 代码；rustc 1.100.1：E0499/E0503 拒）：
/// 同一调用多个实参指向同一处：`two(&mut z1, &mut z1)`（G1）、`two(&mut *r, &mut *r)`（G3）、
/// `take(&mut z1, z1)`（G5）、`field(&mut w, &mut w)`（G7）、`two(&mut *r, &mut z1)`（G8）旧 exit 0（FN）。
/// 根因：实参 `&mut z1` 的引用临时事实在各自语句末按 tmp 作用域移出 state；调用点看不到两个实参的借用。
/// 修：`Rvalue::Call` 实参检查——按实参收集引用事实（tmp 持有者/活跃事实；非引用实参按根+字段/下标读，Shared）两两
/// `conflicts` 判定；冲突报「同一调用的实参冲突」。保持：G2 `two(&mut z1, r)`/G9 `two(w.r,w.r)` 既有拒。
/// 允许（Rust 允/既有语义保持）：G4 `two(&mut z1,&mut z2)`；`read2(r,1i64,r)`/`C::sum(r,r)`（`&mut` 实参传 `&` 形参
/// 共享重借用两次，B5-R3）；`p.bump(p.b)`（两阶段接收者，nll_driver #3）；H4 `two(&mut s.a,&mut s.b)`（不同字段）。
/// 边界：H6 `two(&mut a[0],&mut a[1])` 拒（Man 数组元素借用既有保守规则 J1/J4 同；非 R27 新 FP）；H9 `take(&mut a[0],a[0])`
/// 仍允（数组元素非引用实参路径与事实 Index 段不匹配；既有数组下标路径精度限制）。
#[test]
fn call_argument_mut_alias_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct S {\n    a: i64,\n    b: i64\n}\nstruct WR {\n    r: &mut i64\n}\nstruct Pair {\n    a: i64,\n    b: i64\n}\nimpl Pair {\n    fn bump(&mut self, k: i64) i64 {\n        self.a = self.a + k\n        return self.a\n    }\n}\nstruct C {\n    n: i64\n}\nimpl C {\n    fn sum(a: &C, b: &C) i64 {\n        return a.n + b.n\n    }\n}\nfn two(a: &mut i64, b: &mut i64) i64 {\n    *a = 1i64\n    *b = 2i64\n    return 0\n}\nfn sh(a: &i64, b: &i64) i64 {\n    return *a + *b\n}\nfn take(a: &mut i64, b: i64) i64 {\n    *a = 1i64\n    return b\n}\nfn field(a: &mut WR, b: &mut WR) i64 {\n    *a.r = 1i64\n    *b.r = 2i64\n    return 0\n}\nfn read2(p: &C, k: i64, q: &C) i64 {\n    return p.n + k + q.n\n}\n";
    // G1：two(&mut z1, &mut z1) → 拒
    rej(
        "b7r27_two_mut_same_root",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    return two(&mut z1, &mut z1)\n}}\n"),
        "z1",
    );
    // G3：two(&mut *r, &mut *r) → 拒
    rej(
        "b7r27_two_reborrow_same_r",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let r: &mut i64 = &mut z1\n    return two(&mut *r, &mut *r)\n}}\n"),
        "z1",
    );
    // G5：take(&mut z1, z1) → 拒
    rej(
        "b7r27_mut_and_read_same_root",
        &format!(
            "{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    return take(&mut z1, z1)\n}}\n"
        ),
        "z1",
    );
    // G7：field(&mut w, &mut w) → 拒
    rej(
        "b7r27_field_two_same_w",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut w: WR = WR(&mut z1)\n    return field(&mut w, &mut w)\n}}\n"),
        "w",
    );
    // 允许：G4 不同根；read2(r,1,r)（&mut→& 共享重借用两次，B5-R3 保持）；Pair::bump(p.b)（两阶段接收者，nll_driver #3 保持）；
    // H4 不同字段
    acc(
        "b7r27_two_different_roots_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    return two(&mut z1, &mut z2)\n}}\n"),
    );
    acc(
        "b7r27_shared_reborrow_twice_allowed",
        &format!("{st}fn main() i64 {{\n    let mut c = C(5i64)\n    let r: &mut C = &mut c\n    let b = read2(r, 1i64, r)\n    let f = C::sum(r, r)\n    return b + f\n}}\n"),
    );
    acc(
        "b7r27_method_two_phase_receiver_allowed",
        &format!("{st}fn main() i64 {{\n    let mut p = Pair(1i64, 2i64)\n    let v = p.bump(p.b)\n    return v\n}}\n"),
    );
    acc(
        "b7r27_disjoint_fields_allowed",
        &format!("{st}fn main() i64 {{\n    let mut s = S(3i64, 4i64)\n    return two(&mut s.a, &mut s.b)\n}}\n"),
    );
}

// ---------------------------------------------------------------- B7-R28：闭包捕获 `&mut` 引用局部后，闭包存活期间写/读被借根未检
/// B7-R28（B7 二十八轮；R27 `3ac30fc1` 代码；rustc 1.100.1：E0506/E0499 拒）：
/// 闭包捕获本地 `&mut` 引用 r（或 r2 = &mut *r 两级）后，**闭包存活期间**（r 定义后、闭包最后一次使用前）写/读被借根 z1：
/// - N1 `let r=&mut z1; let c=||*r=7; z1=5; c(0)` / M1 → 旧 exit 0（FN；E0506）；
/// - N2 `let r=&mut z1; let c=||{ z1=5; *r=7 }; c(0)`（闭包同时捕获 z1 与 r → env 两个 &mut 同根）→ 旧 exit 0（FN；E0499）；
/// - N14 `let r=&mut z1; z1=5; let c=||*r=7; c(0)`（捕获前、r 定义后写根）→ 旧 exit 0（FN；E0506）；
/// - N17 `let r=&mut z1; let r2=&mut *r; let c=||*r2=7; z1=5; c(0)`（两级引用，根解析）→ 旧 exit 0（FN；E0506）；
///
/// 修（`check_closure_mut_capture`）：① `&mut` 引用局部→根映射（传递 r2→r→z1）；闭包 env 字段根重复 → 拒（N2）；
/// ② 捕获的 `&mut` 引用 q：求闭包别名链/最后使用；窗口（q 定义后、最后使用前）内写/读根 → 拒（N1/N14/N17/N18）。
///
/// 保持：N6/N7/N10（共享捕获/直接捕获写根）拒；N13 两个闭包捕获同一 `&mut` 拒；N12 共享调用后写根允。
///
/// 允许（Rust 允）：N5 闭包未使用后写根；N9 调用后写根（NLL）；N8 直接捕获调用后写根；N12 共享捕获调用后写根。
///
/// 边界：捕获**含 &mut 的聚合**（如 `w:WR`）时根写仍不追（R28 只追 `&mut` 引用局部）；闭包经参数/返回逃逸时窗口按本地最后使用近似。
#[test]
fn closure_captured_mut_ref_root_write_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    // N1：r 捕获后、调用闭包前写 z1 → 拒（含「闭包捕获」/z1）
    rej(
        "b7r28_closure_write_before_call",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let r: &mut i64 = &mut z1\n    let c = |d: i64| -> i64 {\n        *r = 7i64\n        return d\n    }\n    z1 = 5i64\n    let a = c(0i64)\n    return a\n}\n",
        "z1",
    );
    // N2：闭包同时捕获 z1 与 r（env 两个 &mut 同根）→ 拒
    rej(
        "b7r28_closure_env_duplicate_root",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let r: &mut i64 = &mut z1\n    let c = |d: i64| -> i64 {\n        z1 = 5i64\n        *r = 7i64\n        return d\n    }\n    let a = c(0i64)\n    return a\n}\n",
        "同一处",
    );
    // N14：r 定义后、捕获前写 z1 → 拒
    rej(
        "b7r28_write_before_capture",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let r: &mut i64 = &mut z1\n    z1 = 5i64\n    let c = |d: i64| -> i64 {\n        *r = 7i64\n        return d\n    }\n    let a = c(0i64)\n    return a\n}\n",
        "z1",
    );
    // N17：两级引用 r2=&mut *r；闭包捕获 r2；调用前写 z1 → 拒
    rej(
        "b7r28_two_level_ref_capture",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let r: &mut i64 = &mut z1\n    let r2: &mut i64 = &mut *r\n    let c = |d: i64| -> i64 {\n        *r2 = 7i64\n        return d\n    }\n    z1 = 5i64\n    let a = c(0i64)\n    return a\n}\n",
        "z1",
    );
    // 允许：N5 闭包未使用后写根；N9 调用后写根；N8 直接捕获调用后写根；N12 共享捕获调用后写根
    acc(
        "b7r28_unused_closure_root_write_allowed",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let r: &mut i64 = &mut z1\n    let c = |d: i64| -> i64 {\n        *r = 7i64\n        return d\n    }\n    z1 = 5i64\n    return 0\n}\n",
    );
    acc(
        "b7r28_closure_call_then_root_write_allowed",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let r: &mut i64 = &mut z1\n    let c = |d: i64| -> i64 {\n        *r = 7i64\n        return d\n    }\n    let a = c(0i64)\n    z1 = 5i64\n    return a + z1\n}\n",
    );
    acc(
        "b7r28_direct_capture_call_then_root_write_allowed",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let c = |d: i64| -> i64 {\n        z1 = 7i64\n        return z1 + d\n    }\n    let a = c(0i64)\n    z1 = 5i64\n    return a + z1\n}\n",
    );
    acc(
        "b7r28_shared_capture_call_then_root_write_allowed",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let r: &i64 = &z1\n    let c = |d: i64| -> i64 {\n        return *r + d\n    }\n    let a = c(0i64)\n    z1 = 5i64\n    return a + z1\n}\n",
    );
}

// ---------------------------------------------------------------- B7-R29：间接调用（fn 指针）/闭包调用形参种类（R27 近似修正；FP 修复）
/// B7-R29（B7 二十九轮；R28 `16162997` 代码；R27 称「间接/闭包调用不做形参细化」——本座修其 FP）：
/// R27 Call 实参检查只看直接 `Fn` 的形参种类：fn 指针 `f: fn(&i64,&i64)->i64` 与闭包 `g: |&Pair,&Pair|` 的实参
/// 仍按事实 kind 计（`r: &mut` 传 `&` 形参被当 Mut）→ **误报**：
/// - P1 `let f: fn(&i64,&i64)->i64 = sh; let r:&mut i64=&mut z1; f(r,r)` 旧拒（FN-FP；rustc 允）；
/// - P3 `g(r,r)`（`g=|a:&Pair,b:&Pair|`）旧拒（FP；rustc 允）；
/// - P9 `f: fn(&i64,i64)`；`f(r, z1)` 旧拒（FP；rustc 允）；P13 闭包 `g(r, z1)` 旧拒（FP）；
/// - P15 `fn apply_sh(f: fn(&i64,&i64)->i64, r:&mut i64){ f(r,r) }` 旧拒（FP；rustc 允）。
///
/// 修：`Rvalue::Call` 的形参种类扩到 `Callee::Indirect{ptr}`（地点类型 `Fn{params}`）与 `Callee::Closure{code}`
/// （`Closure` 调用 args[0] 为 env 指针，偏移 1；代码地点类型 `Fn{params}`）；`&mut` 实参→`&` 形参按 Shared（共享重借用），
/// `&mut` 形参保持 Mut；两两冲突判定不变。
///
/// 保持：P2 `f(&mut z1,&mut z1)`、P4 闭包 `g(&mut z1,&mut z1)`、P5 `f(&mut z1, z1)`、P11 `f(r,r)`（fn ptr &mut 形参）、
/// P14 闭包 `g(&mut z1, z1)` 拒；P12 共享闭包 `g(r,r)` 允。
///
/// **残留（诚实；R30 候选）**：R1 `fn g(a:&mut i64){ two(a,a) }`、P16 `fn apply_mut(f: fn(&mut i64,&mut i64), a:&mut i64){ f(a,a) }`
/// 仍允（rustc E0499）——引用参数无 holder 事实且 `facts.is_empty()` 早退使调用点检查不跑/无条目；R29 试修该族因
/// `take(a,*a)`（rustc 允）与直接/读拆分及多测试回归未收口，回退；记 R30。
#[test]
fn indirect_call_formal_reborrow_and_alias() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct Pair {\n    a: i64,\n    b: i64\n}\nfn two(a: &mut i64, b: &mut i64) i64 {\n    *a = 1i64\n    *b = 2i64\n    return 0\n}\nfn sh(a: &i64, b: &i64) i64 {\n    return *a + *b\n}\nfn take(a: &mut i64, b: i64) i64 {\n    *a = 1i64\n    return b\n}\nfn sh_take(a: &i64, b: i64) i64 {\n    return *a + b\n}\nfn apply_sh(f: fn(&i64, &i64) -> i64, r: &mut i64) i64 {\n    return f(r, r)\n}\n";
    // P2：fn 指针 &mut 形参 + 同根两次 → 拒
    rej(
        "b7r29_fnptr_mut_same_root",
        &format!("{st}fn main() i64 {{\n    let f: fn(&mut i64, &mut i64) -> i64 = two\n    let mut z1: i64 = 3i64\n    let v = f(&mut z1, &mut z1)\n    return v\n}}\n"),
        "z1",
    );
    // P4：闭包 &mut 形参 + 同根两次 → 拒
    rej(
        "b7r29_closure_mut_same_root",
        &format!("{st}fn main() i64 {{\n    let g = |a: &mut i64, b: &mut i64| -> i64 {{\n        *a = 1i64\n        *b = 2i64\n        return 0i64\n    }}\n    let mut z1: i64 = 3i64\n    let v = g(&mut z1, &mut z1)\n    return v\n}}\n"),
        "z1",
    );
    // P5：fn 指针 &mut + 读同根 → 拒
    rej(
        "b7r29_fnptr_mut_and_read",
        &format!("{st}fn main() i64 {{\n    let f: fn(&mut i64, i64) -> i64 = take\n    let mut z1: i64 = 3i64\n    let v = f(&mut z1, z1)\n    return v\n}}\n"),
        "z1",
    );
    // P14：闭包 &mut + 读同根 → 拒
    rej(
        "b7r29_closure_mut_and_read",
        &format!("{st}fn main() i64 {{\n    let g = |a: &mut i64, b: i64| -> i64 {{\n        *a = 1i64\n        return b\n    }}\n    let mut z1: i64 = 3i64\n    let v = g(&mut z1, z1)\n    return v\n}}\n"),
        "z1",
    );
    // 允许：P1 fn 指针共享重借用两次；P3 闭包共享重借用两次；P9 fn 指针共享+读；P15 fn 指针形参内共享两次
    acc(
        "b7r29_fnptr_shared_reborrow_twice_allowed",
        &format!("{st}fn main() i64 {{\n    let f: fn(&i64, &i64) -> i64 = sh\n    let mut z1: i64 = 3i64\n    let r: &mut i64 = &mut z1\n    let v = f(r, r)\n    return v\n}}\n"),
    );
    acc(
        "b7r29_closure_shared_reborrow_twice_allowed",
        &format!("{st}fn main() i64 {{\n    let mut c = Pair(5i64, 6i64)\n    let r: &mut Pair = &mut c\n    let g = |a: &Pair, b: &Pair| -> i64 {{ return a.a + b.a }}\n    let v = g(r, r)\n    return v\n}}\n"),
    );
    acc(
        "b7r29_fnptr_shared_and_read_allowed",
        &format!("{st}fn main() i64 {{\n    let f: fn(&i64, i64) -> i64 = sh_take\n    let mut z1: i64 = 3i64\n    let r: &mut i64 = &mut z1\n    let v = f(r, z1)\n    return v\n}}\n"),
    );
    acc(
        "b7r29_fnptr_param_shared_twice_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let v = apply_sh(sh, &mut z1)\n    return v\n}}\n"),
    );
}

// ---------------------------------------------------------------- B8-R1：`&mut` 引用参数多实参别名（R29 残留 FN；R1/P16）
/// B8-R1（B8 第一轮；B7-R29 `8275d8d7` 代码；rustc 1.100.1：E0499 拒）：
/// 引用参数 `a: &mut i64` 无 holder 事实 / `facts.is_empty()` 早退，使 `fn g(a:&mut i64){ two(a,a) }`（R1）、
/// `fn apply_mut(f: fn(&mut i64,&mut i64), a:&mut i64){ f(a,a) }`（P16）旧允（FN；E0499）；`two(a,a)` 同根两次直接参数。
///
/// 修（`check_fn` 调用点）：
/// - `facts.is_empty()` 早退放宽到「无 Ref/Fn/Closure 局部/参数」——含引用参数/函数指针的函数也跑调用点检查；
/// - Call 实参：**直接引用参数**（`p` 无投影且 local 是 ref 参数）合成 root=参数 的 Mut/Shared 条目（含 param base 事实时标 direct）；
///   经地点访问（`*a`/`a.f`）按根+投影读（Shared）；直接参数与后续非引用读按 Rust 两阶段放行（`take(a,*a)`/`sh2(a,*a)`）；
///   同根两次直接参数（R1）或与显式重借用（T2/T3）仍冲突；`take(r,*a)`（r 局部，非参数）不豁免（T4 拒）。
///
/// 保持：`take(a,*a)`（R3）、`sh2(a,*a)`（T1）、`sh(a,a)`（R4）、`two(a,b)`（R10）、`apply_sh` 内 `f(r,r)`（P15）允；
/// `two(a,&mut *a)`（T2）、`two(a,r)`（T3）、`take(r,*a)`（T4）、`apply_mut` 内 `f(a,a)`（P16）拒。
///
/// 边界：豁免仅限函数参数的直接引用（局部 `r` 不豁免）；`&mut` 参数与**写/移动**同根仍由既有点位检查；`facts.is_empty` 快路径对含引用参数函数不再跳过。
#[test]
fn ref_param_call_alias_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "fn two(a: &mut i64, b: &mut i64) i64 {\n    *a = 1i64\n    *b = 2i64\n    return 0\n}\nfn take(a: &mut i64, b: i64) i64 {\n    *a = 1i64\n    return b\n}\nfn sh(a: &i64, b: &i64) i64 {\n    return *a + *b\n}\nfn sh2(a: &i64, b: i64) i64 {\n    return *a + b\n}\nfn apply_sh(f: fn(&i64, &i64) -> i64, r: &mut i64) i64 {\n    return f(r, r)\n}\n";
    // R1：`two(a,a)`（a:&mut 参数同根两次）→ 拒
    rej(
        "b8r1_two_a_a",
        &format!("{st}fn g(a: &mut i64) i64 {{\n    return two(a, a)\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    return g(&mut z1)\n}}\n"),
        "a",
    );
    // T2：`two(a, &mut *a)`（直接参数 + 显式重借用）→ 拒
    rej(
        "b8r1_two_a_explicit_reborrow",
        &format!("{st}fn g(a: &mut i64) i64 {{\n    return two(a, &mut *a)\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    return g(&mut z1)\n}}\n"),
        "a",
    );
    // T3：`let r=&mut *a; two(a, r)` → 拒
    rej(
        "b8r1_two_a_local_reborrow",
        &format!("{st}fn g(a: &mut i64) i64 {{\n    let r: &mut i64 = &mut *a\n    return two(a, r)\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    return g(&mut z1)\n}}\n"),
        "a",
    );
    // P16：fn 指针形参 `f(&mut i64,&mut i64)`；`f(a,a)` → 拒
    rej(
        "b8r1_fnptr_param_mut_twice",
        &format!("{st}fn apply_mut(f: fn(&mut i64, &mut i64) -> i64, a: &mut i64) i64 {{\n    return f(a, a)\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    return apply_mut(two, &mut z1)\n}}\n"),
        "a",
    );
    // 允许：R3 `take(a,*a)`；T1 `sh2(a,*a)`；R4 `sh(a,a)`；P15 `apply_sh` 内 `f(r,r)`
    acc(
        "b8r1_take_a_deref_allowed",
        &format!("{st}fn g(a: &mut i64) i64 {{\n    return take(a, *a)\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    return g(&mut z1)\n}}\n"),
    );
    acc(
        "b8r1_sh2_a_deref_allowed",
        &format!("{st}fn g(a: &mut i64) i64 {{\n    return sh2(a, *a)\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    return g(&mut z1)\n}}\n"),
    );
    acc(
        "b8r1_sh_a_a_allowed",
        &format!("{st}fn g(a: &mut i64) i64 {{\n    return sh(a, a)\n}}\nfn main() i64 {{\n    let mut z1: i64 = 3i64\n    return g(&mut z1)\n}}\n"),
    );
    acc(
        "b8r1_fnptr_param_shared_twice_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    return apply_sh(sh, &mut z1)\n}}\n"),
    );
}

// ---------------------------------------------------------------- B8-R2：闭包捕获含 &mut 的聚合（WR/O/WR2）后，闭包存活期间写/读被借根未检
/// B8-R2（B8 第二轮；B8-R1 `d8227738` 代码；rustc 1.100.1：E0506/E0499 拒）：
/// R28 的闭包根窗口只追 `&mut` **引用局部**（`r:&mut z1`）；闭包捕获**含 &mut 的聚合**（`w=WR(&mut z1)`、`o=O(WR(&mut z1))`、
/// `WR2(&mut z1,&mut z2)`）时，根写/读在闭包存活窗口内未检（C1/C2/C4/C7 旧允 FN）；同时捕获 `z1` 与 `w` 时 env 同根未判（C12 旧允 FN）：
/// - C1 `w=WR(&mut z1); c=||*w.r=7; z1=5; c(0)` → 旧 exit 0（FN；E0506）；
/// - C2 `w=WR(&mut z1); c=||{ let x=*w.r; x+d }; z1=5; c(0)` → 旧 exit 0（FN；E0506）；
/// - C4 `o=O(WR(&mut z1)); c=||*o.w.r=7; z1=5; c(0)`（嵌套聚合）→ 旧 exit 0（FN；E0506）；
/// - C7 `w=WR(&mut z1); z1=5; c=||*w.r=7; c(0)`（捕获前、聚合定义后写根）→ 旧 exit 0（FN；E0506）；
/// - C12 `w=WR(&mut z1); c=||{ z1=5; *w.r=7 }; c(0)`（env 同根：z1 + w）→ 旧 exit 0（FN；E0499）。
///
/// 修（`check_closure_mut_capture`）：① 聚合根表 `agg_roots`（`WR`/`O`/`WR2` 归一化为根集合；嵌套递归；`&mut` 引用传递解析）；
/// ② env 字段根重复用 `roots_of`（含聚合）→ 拒（C12）；③ 捕获的聚合 q 的根集合 = `roots_of(q)`；q 定义位置改为 `Ref|Aggregate`
/// 定义语句（C7）；窗口（定义后、闭包最后一次使用前）内任一 root 出现在 uses/defs → 拒（C1/C2/C4/C7；WR2 任一）。
///
/// 保持：C8/C11（捕获后再用 w）拒；C3/A4（调用后写根）、A2（w 定义前写根）、A3（w 未被捕获，调用后写根）允。
///
/// 边界：含 `&mut` 的 **Vec** 聚合（`Vec<&mut T>`）仍按 R15 排除（不追根）；共享聚合（`&i64` 字段）不追；逃逸窗口近似。
#[test]
fn closure_captured_aggregate_mut_root_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct WR {\n    r: &mut i64\n}\nstruct O {\n    w: WR\n}\nstruct WR2 {\n    r: &mut i64,\n    s: &mut i64\n}\n";
    // C1：WR 聚合捕获；调用前写根 → 拒
    rej(
        "b8r2_wr_closure_write_before_call",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut w: WR = WR(&mut z1)\n    let c = |d: i64| -> i64 {{\n        *w.r = 7i64\n        return d\n    }}\n    z1 = 5i64\n    let a = c(0i64)\n    return a\n}}\n"),
        "z1",
    );
    // C2：WR 聚合捕获（闭包内读 *w.r）；调用前写根 → 拒
    rej(
        "b8r2_wr_closure_read_before_call",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let w: WR = WR(&mut z1)\n    let c = |d: i64| -> i64 {{\n        let x: i64 = *w.r\n        return x + d\n    }}\n    z1 = 5i64\n    let a = c(0i64)\n    return a\n}}\n"),
        "z1",
    );
    // C4：嵌套 O(WR) 聚合捕获；调用前写根 → 拒
    rej(
        "b8r2_nested_aggregate_closure_before_call",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut o: O = O(WR(&mut z1))\n    let c = |d: i64| -> i64 {{\n        *o.w.r = 7i64\n        return d\n    }}\n    z1 = 5i64\n    let a = c(0i64)\n    return a\n}}\n"),
        "z1",
    );
    // C7：聚合定义后、捕获前写根 → 拒
    rej(
        "b8r2_wr_write_before_capture",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut w: WR = WR(&mut z1)\n    z1 = 5i64\n    let c = |d: i64| -> i64 {{\n        *w.r = 7i64\n        return d\n    }}\n    let a = c(0i64)\n    return a\n}}\n"),
        "z1",
    );
    // 允许：C3 调用后写根；A4 读闭包调用后写根；A2 w 定义前写根；A3 w 未被捕获、调用后写根
    acc(
        "b8r2_wr_closure_call_then_write_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut w: WR = WR(&mut z1)\n    let c = |d: i64| -> i64 {{\n        *w.r = 7i64\n        return d\n    }}\n    let a = c(0i64)\n    z1 = 5i64\n    return a + z1\n}}\n"),
    );
    acc(
        "b8r2_wr_read_closure_call_then_write_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let w: WR = WR(&mut z1)\n    let c = |d: i64| -> i64 {{\n        let x: i64 = *w.r\n        return x + d\n    }}\n    let a = c(0i64)\n    z1 = 5i64\n    return a + z1\n}}\n"),
    );
    acc(
        "b8r2_write_before_wr_creation_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    z1 = 5i64\n    let mut w: WR = WR(&mut z1)\n    let c = |d: i64| -> i64 {{\n        *w.r = 7i64\n        return d\n    }}\n    let a = c(0i64)\n    return a\n}}\n"),
    );
    acc(
        "b8r2_wr_not_captured_call_then_write_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let w: WR = WR(&mut z1)\n    let c = |d: i64| -> i64 {{ return d + 1i64 }}\n    let a = c(0i64)\n    z1 = 5i64\n    return a + z1\n}}\n"),
    );
}

// ---------------------------------------------------------------- B8-R3：重赋值 `&mut` 引用字段后，旧根借用未随聚合存活（F1/m2/m4/J4/J7/J8）
/// B8-R3（B8 第三轮；B8-R2 `b190f221` 代码；rustc 1.100.1：E0506/E0499 拒）：
/// `w.r = &mut z2` 重赋值聚合的 `&mut` 引用字段后，旧根 z1 的借用**不随字段覆盖结束**，而是随聚合 w 存活到其最后一次使用
/// （Rust 语义；局部 `r=&mut z2` 重赋值不同：旧借用结束，m1 允）：
/// - F1 `w=WR(&mut z1); w.r=&mut z2; z1=5; *w.r=7` → 旧 exit 0（FN；E0506；f1b/f1c 在 w 最后使用后写 z1 允）；
/// - J1（m2）`w.r=&mut z2; z1=5; let x=*w.r; return x` → 旧 exit 0（FN；E0506）；
/// - J4 嵌套 `o=O(WR(&mut z1)); o.w.r=&mut z2; z1=5; *o.w.r=7` → 旧 exit 0（FN；E0506）；
/// - J7 `w.r=&mut z2; *w.r=7; z1=5; *w.r=8`（最后使用前写旧根）→ 旧 exit 0（FN；E0506）；
/// - J8 二次重赋值 `w.r=&mut z2; w.r=&mut z3; z2=6; *w.r=7`（旧根 z2）→ 旧 exit 0（FN；E0506）。
///
/// 修（`check.rs`）：字段重赋值（`place` 字段投影且**字段类型为 `&mut` 引用**）在杀旧事实前记录被覆盖的 Mut 根 `(owner, old_root, pos)`；
/// 运行期循环后：求 owner 最后一次使用 `last`；窗口（pos, last] 内 old_root 出现在 uses/defs → 拒（`重赋值 w 的 &mut 字段后，旧根 z1…`）。
/// 限制为 `&mut` 引用字段（聚合/Vec 字段整值替换 `sa.v=sb.v` 旧值被 drop、旧根结束；R12 combo 允）。
///
/// 保持/允许：H1 `w.r=&mut z2; z1=5`（w 未再用）；H2 `w.r=&mut z2; *w.r=7; z1=5`；H3 `w.r=&mut z2; z2=5; z1=5`；
/// H5 `q=&mut *w.r; w.r=&mut z2; *q=7`（不涉旧根）；J5 嵌套写新后写旧；J3 `z1=5` 在重赋值前（旧事实既有拒）；J6 同根（既有拒）。
///
/// 边界：仅 `&mut` 引用字段重赋值；**局部引用重赋值**（`r=&mut z2` 后旧根结束，m1 允）与**整聚合重赋值**（`w=WR(&mut z2)`，g2 允）
/// 仍是 Man 保守多基近似（G1/G2 旧 FP，未在 R3 修）；窗口按最后使用线性近似；聚合字段聚合/Vec 整值替换不追旧根（Rust 亦结束）。
#[test]
fn reassigned_mut_field_old_root_borrow_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct WR {\n    r: &mut i64\n}\nstruct O {\n    w: WR\n}\n";
    // F1：字段重赋值后、w 仍使用（*w.r=7）期间写旧根 z1 → 拒
    rej(
        "b8r3_reassign_field_then_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut w: WR = WR(&mut z1)\n    w.r = &mut z2\n    z1 = 5i64\n    *w.r = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // J1（m2）：重赋值后、w 仍使用（读 *w.r）期间写旧根 z1 → 拒
    rej(
        "b8r3_reassign_field_then_read_then_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut w: WR = WR(&mut z1)\n    w.r = &mut z2\n    z1 = 5i64\n    let x: i64 = *w.r\n    return x\n}}\n"),
        "z1",
    );
    // J4：嵌套字段 `o.w.r = &mut z2` 后写旧根 z1 → 拒
    rej(
        "b8r3_nested_field_reassign_then_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut o: O = O(WR(&mut z1))\n    o.w.r = &mut z2\n    z1 = 5i64\n    *o.w.r = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // J7：重赋值→写新→写旧根→再写新（w 最后使用前写旧根）→ 拒
    rej(
        "b8r3_reassign_write_new_then_old_root",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut w: WR = WR(&mut z1)\n    w.r = &mut z2\n    *w.r = 7i64\n    z1 = 5i64\n    *w.r = 8i64\n    return 0\n}}\n"),
        "z1",
    );
    // 允许：H1/H2/H3（w 最后使用后写旧根）；H5（重借用后仅 *q 用，不涉旧根）
    acc(
        "b8r3_reassign_then_root_write_w_unused_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut w: WR = WR(&mut z1)\n    w.r = &mut z2\n    z1 = 5i64\n    return 0\n}}\n"),
    );
    acc(
        "b8r3_reassign_write_new_then_root_write_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut w: WR = WR(&mut z1)\n    w.r = &mut z2\n    *w.r = 7i64\n    z1 = 5i64\n    return 0\n}}\n"),
    );
    acc(
        "b8r3_reassign_then_new_and_old_root_write_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut w: WR = WR(&mut z1)\n    w.r = &mut z2\n    z2 = 5i64\n    z1 = 5i64\n    return 0\n}}\n"),
    );
    acc(
        "b8r3_reborrow_then_reassign_use_reborrow_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut w: WR = WR(&mut z1)\n    let q: &mut i64 = &mut *w.r\n    w.r = &mut z2\n    *q = 7i64\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B8-R4：`vec_pop`/`vec_remove`/`vec_swap_remove` 取出的 `&mut` 元素未建事实
/// B8-R4（B8 第四轮；B8-R3 `ef06a329` 代码；rustc 1.100.1：E0506 拒）：
/// `q = vec_pop(v)` / `vec_remove(v,i)` / `vec_swap_remove(v,i)` 从 `Vec<&mut T>` 取出元素后，Man 未为 q 建根事实 →
/// 根写/读在 q 存活期间未检（L1/L5/L7/L9 旧允 FN）；容器旧元素事实也未随弹出释放（会误报 `*q`）：
/// - L1 `v.push(&mut z1); let q=&mut i64=vec_pop(v); z1=5; *q=7` → 旧 exit 0（FN；E0506）；
/// - L5 两弹：`q=pop; r=pop; z1=5; *r=7`（r=z1）→ 旧 exit 0（FN；E0506）；
/// - L7 `q=pop(z1); vec_push(v,&mut z2); z1=5; *q=7` → 旧 exit 0（FN；E0506）；
/// - L9 `q=vec_remove(v,0); z1=5; *q=7` → 旧 exit 0（FN；E0506）。
///
/// 修（`check.rs`）：扫描期按容器元素栈跟踪 `vec_push` 基（`ref_bases`）；`VecPop` 弹栈取被弹基、`VecRemove/SwapRemove` 常量下标取该元素基
/// （动态下标取全部基，保守）；直线/入口块记录 `vec_pop_roots[(bi,si)] = (容器, 基列表)`（非直线/循环清栈）。事实：为 q 建 `holder=q` 的 Mut 根事实
/// （`root=元素根`；`stmt_new` 登记）；运行期在 `VecPop/Remove` 语句先释放容器对该元素的旧事实（`holder==容器 && root∈弹/删根`），再按新事实检查
/// → `z1=5` 与 `&mut q` 冲突；再次 push 同根与 q 冲突（L6/L8 保持拒）。
///
/// 保持/允许（rustc 允）：L2 `q=pop; *q=7; z1=5`；L3 `q=pop; z1=5`（q 未用）；L4 `q=pop(z1); push z2; *q=7`；M4 `q=remove(0); *q=7; z1=5`。
///
/// 边界：聚合元素（`Vec<WR>` pop 出含 &mut 聚合）不追（R5 候选）；**容器未再用即释放元素事实**是 Man 既有模型近似（M2 `v.remove(0); z2=5`
/// Rust 因 Vec drop 仍 E0506，Man 允——既有边界，不在 R4 改）；动态下标 `vec_remove` 取全部元素基（保守多基）；非直线/循环不建（清栈）。
#[test]
fn vec_pop_remove_mut_elem_alias_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let vv = "fn main() i64 {\n    let mut z1: i64 = 3i64\n";
    // L1：pop 后、调用前写根 → 拒
    rej(
        "b8r4_pop_then_root_write_then_use",
        &format!("{vv}    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let q: &mut i64 = vec_pop(v)\n    z1 = 5i64\n    *q = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // L5：两弹后写旧根（r=z1）→ 拒
    rej(
        "b8r4_two_pops_old_root_write",
        &format!("{vv}    let mut z2: i64 = 4i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    vec_push(v, &mut z2)\n    let q: &mut i64 = vec_pop(v)\n    let r: &mut i64 = vec_pop(v)\n    z1 = 5i64\n    *r = 7i64\n    let a: i64 = *q\n    return a\n}}\n"),
        "z1",
    );
    // L7：pop(z1)、push z2、写 z1 → 拒
    rej(
        "b8r4_pop_push_other_then_root_write",
        &format!("{vv}    let mut z2: i64 = 4i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let q: &mut i64 = vec_pop(v)\n    vec_push(v, &mut z2)\n    z1 = 5i64\n    *q = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // L9：vec_remove(v,0) 取出的 q；写根 → 拒
    rej(
        "b8r4_vec_remove_mut_elem",
        &format!("{vv}    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let q: &mut i64 = vec_remove(v, 0u64)\n    z1 = 5i64\n    *q = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // 允许：L2 先用后写根；L3 q 未用后写根；L4 pop 后 push 其它、用 q；M4 remove 后先 *q 再写根
    acc(
        "b8r4_pop_use_then_root_write_allowed",
        &format!("{vv}    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let q: &mut i64 = vec_pop(v)\n    *q = 7i64\n    z1 = 5i64\n    return 0\n}}\n"),
    );
    acc(
        "b8r4_pop_then_root_write_unused_allowed",
        &format!("{vv}    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let q: &mut i64 = vec_pop(v)\n    z1 = 5i64\n    return 0\n}}\n"),
    );
    acc(
        "b8r4_pop_then_push_other_use_allowed",
        &format!("{vv}    let mut z2: i64 = 4i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let q: &mut i64 = vec_pop(v)\n    vec_push(v, &mut z2)\n    *q = 7i64\n    return 0\n}}\n"),
    );
    acc(
        "b8r4_remove_use_q_then_root_write_allowed",
        &format!("{vv}    let mut z2: i64 = 4i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    vec_push(v, &mut z2)\n    let q: &mut i64 = vec_remove(v, 0u64)\n    *q = 7i64\n    z1 = 5i64\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B8-R5：聚合元素（`Vec<WR>`/`Vec<WR2>`）pop/remove 取出的含 &mut 聚合未建事实
/// B8-R5（B8 第五轮；B8-R4 `b46e6ca6` 代码；rustc 1.100.1：E0506 拒）：
/// R4 只追 `Vec<&mut T>` 的 `&mut` 引用元素；**聚合元素**（`Vec<WR>`/`Vec<WR2>`，聚合内含 `&mut`）经 `vec_pop`/`vec_remove` 取出后
/// 未为 w 建根事实 → 根写/读未检（P1/P5/P6/P7 旧允 FN）；`&mut *w.r` 重借用也因无 holder_base 漏（P4 旧允 FN）：
/// - P1 `v.push(WR(&mut z1)); let w:WR=vec_pop(v); z1=5; *w.r=7` → 旧 exit 0（FN；E0506）；
/// - P4 `w=pop; let q=&mut *w.r; z1=5; *q=7` → 旧 exit 0（FN；E0506）；
/// - P5 `Vec<WR2>` pop 后写 z2（w.r/w.s 双根）→ 旧 exit 0（FN；E0506）；
/// - P7 `let w:WR=vec_remove(v,0); z1=5; *w.r=7` → 旧 exit 0（FN；E0506）；P6（先存局部 w0 再 push/pop）同族。
///
/// 修（`check.rs`）：① `agg_roots_scan`：含 &mut 非 Vec 聚合构造根表（`WR(&mut z1)`→[z1]；`WR2`→[z1,z2]；字段 ref 基 `ref_bases` + 内层递归）；
/// VecPush 压栈时聚合值回退到 `agg_roots_scan`；② `q_tracked` 扩到「&mut 引用 或 含 &mut 非 Vec 聚合」→ `vec_pop_roots` 记录；为 w 建 holder=w 的根事实
/// （多根 WR2 建多条；`holder_base[w]` 单根=基/多根=歧义）；③ `agg_pop_base` 预计算并在 R26 重借用解析中回退 → `&mut *w.r` 改挂根 z1 + 祖先 [w]（P4）。
///
/// 保持/允许（rustc 允）：P2 `*w.r=7; z1=5`；P3 `w=pop; z1=5`（w 未用）；A1 读 `*w.r` 后写根；A2 pop 后 push 其它 WR、用 w；A3 写无关 z2、用 w。
///
/// 边界：`Vec<Vec<&mut>>` 等嵌套容器元素不追；Vec 元素事实「容器未再用即释放」等既有近似（R4）；动态下标 remove 保守多基；非直线/循环清栈。
#[test]
fn vec_pop_remove_aggregate_mut_elem_rejected() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st =
        "struct WR {\n    r: &mut i64\n}\nstruct WR2 {\n    r: &mut i64,\n    s: &mut i64\n}\n";
    // P1：WR 聚合 pop 后、w 仍使用（*w.r=7）期间写根 z1 → 拒
    rej(
        "b8r5_pop_wr_root_write_before_use",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<WR> = vec_new()\n    vec_push(v, WR(&mut z1))\n    let w: WR = vec_pop(v)\n    z1 = 5i64\n    *w.r = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // P4：WR pop 后经 w.r 重借用 q；写根 z1 → 拒
    rej(
        "b8r5_pop_wr_then_reborrow_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<WR> = vec_new()\n    vec_push(v, WR(&mut z1))\n    let w: WR = vec_pop(v)\n    let q: &mut i64 = &mut *w.r\n    z1 = 5i64\n    *q = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // P5：WR2 双根聚合 pop 后写第二根 z2 → 拒
    rej(
        "b8r5_pop_wr2_two_roots",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut v: Vec<WR2> = vec_new()\n    vec_push(v, WR2(&mut z1, &mut z2))\n    let w: WR2 = vec_pop(v)\n    z2 = 5i64\n    *w.r = 7i64\n    return 0\n}}\n"),
        "z2",
    );
    // P7：vec_remove 取出的 WR 聚合；写根 z1 → 拒
    rej(
        "b8r5_remove_wr_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<WR> = vec_new()\n    vec_push(v, WR(&mut z1))\n    let w: WR = vec_remove(v, 0u64)\n    z1 = 5i64\n    *w.r = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // 允许：A1 读 *w.r 后写根；A2 pop 后 push 其它 WR、用 w；A3 写无关 z2、用 w；P3 w 未用后写根
    acc(
        "b8r5_pop_wr_read_then_root_write_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<WR> = vec_new()\n    vec_push(v, WR(&mut z1))\n    let w: WR = vec_pop(v)\n    let a: i64 = *w.r\n    z1 = 5i64\n    return a\n}}\n"),
    );
    acc(
        "b8r5_pop_wr_then_push_other_use_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut v: Vec<WR> = vec_new()\n    vec_push(v, WR(&mut z1))\n    let w: WR = vec_pop(v)\n    vec_push(v, WR(&mut z2))\n    *w.r = 7i64\n    return 0\n}}\n"),
    );
    acc(
        "b8r5_pop_wr_write_other_root_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut v: Vec<WR> = vec_new()\n    vec_push(v, WR(&mut z1))\n    let w: WR = vec_pop(v)\n    z2 = 5i64\n    *w.r = 7i64\n    return 0\n}}\n"),
    );
    acc(
        "b8r5_pop_wr_then_root_write_unused_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<WR> = vec_new()\n    vec_push(v, WR(&mut z1))\n    let w: WR = vec_pop(v)\n    z1 = 5i64\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B8-R6：重赋值旧借结束语义（局部引用重赋值 / 整聚合重赋值 → 旧借随旧值结束；FP 修复）
/// B8-R6（B8 第六轮；B8-R5 `7688170a` 代码；rustc 1.100.1 对照）：R3/R5 边界——**局部引用重赋值**与**整聚合（非 Vec）重赋值**
/// 后旧借随旧值结束（Rust 允），Man 旧保守多基/祖先规则误报（G1/G2 旧 FP）：
/// - G1 `r=&mut z1; q=&mut *r; r=&mut z2; *q=7` → 旧 exit 1（FP；Rust 允：q 仍指向 z1）；
/// - G2 `w=WR(&mut z1); q=&mut *w.r; w=WR(&mut z2); *q=7` → 旧 exit 1（FP；`无法写入 w`；Rust 允：q 仍指向 z1）；
/// - K8 `WR2` 整聚合重赋值 + q；G2o 嵌套 `O(WR)` 整聚合重赋值；T1 元组重赋值；G1d `*r=7; *q=8` 两借均用 → 均应允。
///
/// 修（`check.rs`）：① `scan_deref_base` 顺序扫描引用局部当前基（`r=&mut z1` → z1；`r=&mut r0` → **r0 本身** 保留中间层；
/// 非直线/分支 → None 回退保守多候选）；`&mut *r` 事实构建首层用该程序点快照（q 挂 z1，不挂最终 z2；G1/G1b/G1d）；
/// ② `check_write_place` 祖先冲突回退仅对 **Vec 容器写/整体替换** 生效（`local_whole_has_vec || target_has_vec || 字段 Vec 下标`）：
/// 整聚合（非 Vec：WR/O/WR2/元组）重赋值不使 `q=&mut *w.r` 悬垂（旧 WR 被 drop；q 指向 z1）→ 允（G2/G2o/K8/T1）；
/// Vec 整体/字段替换仍拒（V1 `v=vec_new()`、V2 `s.v=vec_new()`；drop 旧缓冲区 → E0506）。
///
/// 保持（Rust 拒）：G1b `r=&mut z2; z1=5; *q=7`（旧根 z1 写）；G2z `w=WR(&mut z2); z1=5; *q=7`；V1/V2；H4（R3）；R20 双引用链
/// (`**r=5` while q) 保持拒；H5（R3 `q; w.r=&mut z2; *q=7`）允。
///
/// 边界：非直线/分支重赋值仍回退既有保守多候选（条件写 FP 保留）；仅整体写（非 Vec 聚合）；Vec 元素借用祖先规则保留；
/// 聚合含 Vec（`O{ v: Vec<..> }` 整替换）仍拒。
#[test]
fn reassign_old_borrow_ended_allowed() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct WR {\n    r: &mut i64\n}\nstruct O {\n    w: WR\n}\nstruct WR2 {\n    a: &mut i64,\n    b: &mut i64\n}\nstruct SV {\n    v: Vec<&mut i64>\n}\n";
    // G1：局部引用重赋值 + q；*q 写（q 仍指 z1）→ 允
    acc(
        "b8r6_local_ref_reassign_while_reborrow_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut r: &mut i64 = &mut z1\n    let q: &mut i64 = &mut *r\n    r = &mut z2\n    *q = 7i64\n    return 0\n}}\n"),
    );
    // G1d：重赋值后 *r=7（z2）与 *q=8（z1）两借均用 → 允
    acc(
        "b8r6_local_ref_reassign_use_both_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut r: &mut i64 = &mut z1\n    let q: &mut i64 = &mut *r\n    r = &mut z2\n    *r = 7i64\n    *q = 8i64\n    return 0\n}}\n"),
    );
    // G2：整 WR 重赋值 + q；*q 写（q 仍指 z1）→ 允
    acc(
        "b8r6_whole_wr_reassign_while_reborrow_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut w: WR = WR(&mut z1)\n    let q: &mut i64 = &mut *w.r\n    w = WR(&mut z2)\n    *q = 7i64\n    return 0\n}}\n"),
    );
    // K8：WR2 整聚合重赋值 + q；*q 写 → 允
    acc(
        "b8r6_wr2_whole_reassign_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut z3: i64 = 5i64\n    let mut z4: i64 = 6i64\n    let mut w: WR2 = WR2(&mut z1, &mut z2)\n    let q: &mut i64 = &mut *w.a\n    w = WR2(&mut z3, &mut z4)\n    *q = 7i64\n    return 0\n}}\n"),
    );
    // G1b：重赋值后写旧根 z1（q 仍活着）→ 拒
    rej(
        "b8r6_local_reassign_then_old_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut r: &mut i64 = &mut z1\n    let q: &mut i64 = &mut *r\n    r = &mut z2\n    z1 = 5i64\n    *q = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // G2z：整 WR 重赋值后写旧根 z1 → 拒
    rej(
        "b8r6_whole_reassign_then_old_root_write",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut w: WR = WR(&mut z1)\n    let q: &mut i64 = &mut *w.r\n    w = WR(&mut z2)\n    z1 = 5i64\n    *q = 7i64\n    return 0\n}}\n"),
        "z1",
    );
    // V1：Vec 整体重赋值（drop 旧缓冲区）while 元素借用 → 拒
    rej(
        "b8r6_vec_whole_reassign_while_elem_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    let q: &mut i64 = &mut *vec_get(v, 0)\n    v = vec_new()\n    *q = 7i64\n    return 0\n}}\n"),
        "v",
    );
    // V2：Vec 字段重赋值 while 元素借用 → 拒
    rej(
        "b8r6_sv_field_reassign_while_elem_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut s: SV = SV(vec_new())\n    vec_push(s.v, &mut z1)\n    let q: &mut i64 = &mut *vec_get(s.v, 0)\n    s.v = vec_new()\n    *q = 7i64\n    return 0\n}}\n"),
        "s.v",
    );
}

// ---------------------------------------------------------------- B8-R7：闭包捕获 ③ 窗口化（闭包最后一次使用后用 q / 未用闭包后用 q → 允；R15/R16 保守 FP 修复）
/// B8-R7（B8 第七轮；B8-R6 `07cd5366` 代码；rustc 1.100.1 对照）：R15/R16 的「捕获后任何使用 q → 拒」过保守——
/// 闭包**最后一次使用之后**（或闭包未用）再使用捕获的 `&mut` 局部/聚合，Rust NLL 允（T1/T4/T9/TA）：
/// - T1 `r=&mut z1; c=||*r=7; c(0); *r=8` → 旧 exit 1（FP；Rust 允）；
/// - T4 `w=WR(&mut z1); c=||*w.r=7; c(0); *w.r=8` → 旧 exit 1（FP；Rust 允）；
/// - T9 `r=&mut z1; c=||*r=7; *r=8`（闭包未用）→ 旧 exit 1（FP；Rust 允）；
/// - TA `f=||*q; f(); *q=6`（只读闭包后写）→ 旧 exit 1（FP；Rust 允）。
///
/// 修（`check_closure_mut_capture` ③）：与 R28 同法求闭包别名链（`Use` 复制/移动）与**最后一次使用** `last`；
/// 仅窗口（捕获后、`last` 前）内使用 q → 拒；`last` 之后/闭包未用 → 允。
///
/// 保持（Rust 拒）：T2 `*r=8; c(0)`；T3 `c(0); *r=8; c(1)`（两调用之间）；T5/C8 `*w.r=8; c(0)`；CL3b（写前调用）；
/// 两闭包同捕获（CL3c/UD）仍拒；RA1 `r=&mut z2` 在闭包存活期间（rustc 允：捕获 *r 而非 r）→ 允；
/// 条件/循环窗口按 (bi,si) 线性近似；被捕获 q 的**根**写仍由 R28/R2 窗口（c 最后使用前）拒。
#[test]
fn closure_capture_use_after_last_use_allowed() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct WR {\n    r: &mut i64\n}\n";
    // 允许：T1 调用后写 *r；T4 调用后写 *w.r；T9 闭包未用后写 *r；TA 只读闭包调用后写 *q
    acc(
        "b8r7_use_ref_after_call_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let r: &mut i64 = &mut z1\n    let c = |d: i64| -> i64 {{\n        *r = 7i64\n        return d\n    }}\n    let a: i64 = c(0i64)\n    *r = 8i64\n    return a\n}}\n"),
    );
    acc(
        "b8r7_use_wr_field_after_call_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut w: WR = WR(&mut z1)\n    let c = |d: i64| -> i64 {{\n        *w.r = 7i64\n        return d\n    }}\n    let a: i64 = c(0i64)\n    *w.r = 8i64\n    return a\n}}\n"),
    );
    acc(
        "b8r7_unused_closure_then_use_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let r: &mut i64 = &mut z1\n    let c = |d: i64| -> i64 {{\n        *r = 7i64\n        return d\n    }}\n    *r = 8i64\n    return 0\n}}\n"),
    );
    acc(
        "b8r7_read_closure_call_then_write_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let f = || -> i64 {{ return *q }}\n    let a: i64 = f()\n    *q = 6i64\n    return a\n}}\n"),
    );
    // 允许：r 重赋值在闭包存活期间（rustc 允：闭包捕获 *r 而非 r 本身；RA1）
    rej(
        "b8r7_use_ref_before_call_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let r: &mut i64 = &mut z1\n    let c = |d: i64| -> i64 {{\n        *r = 7i64\n        return d\n    }}\n    *r = 8i64\n    let a: i64 = c(0i64)\n    return a\n}}\n"),
        "已被闭包捕获",
    );
    rej(
        "b8r7_use_ref_between_calls_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let r: &mut i64 = &mut z1\n    let c = |d: i64| -> i64 {{\n        *r = 7i64\n        return d\n    }}\n    let a: i64 = c(0i64)\n    *r = 8i64\n    let b: i64 = c(1i64)\n    return a + b\n}}\n"),
        "已被闭包捕获",
    );
    rej(
        "b8r7_use_wr_field_before_call_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut w: WR = WR(&mut z1)\n    let c = |d: i64| -> i64 {{\n        *w.r = 7i64\n        return d\n    }}\n    *w.r = 8i64\n    let a: i64 = c(0i64)\n    return a\n}}\n"),
        "已被闭包捕获",
    );
    acc(
        "b8r7_reassign_ref_while_closure_live_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut r: &mut i64 = &mut z1\n    let c = |d: i64| -> i64 {{\n        *r = 7i64\n        return d\n    }}\n    r = &mut z2\n    let a: i64 = c(0i64)\n    return a\n}}\n"),
    );
}

// ---------------------------------------------------------------- B8-R8：实参从左到右 NLL（`add2(*q, z1)`；q 最后使用在较早实参 → 后续读根允）
/// B8-R8（B8 第八轮；B8-R7 `de7b8ef9` 代码；rustc 1.100.1 对照）：调用实参从左到右求值——`q=&mut z1; add2(*q, z1)`：
/// arg0 `*q` 是 q 的最后使用（读穿引用），之后 arg1 读 z1 不再与 q 冲突（Rust 允；Man 旧按全 state 检查 arg1 → FP）：
/// - N1a `let q=&mut z1; add2(*q, z1)` → 旧 exit 1（FP；Rust 允）；
/// - N1c `add2(*q,*q)`、N1j q 未用 `add2(1,z1)`、M7 `add2(*q,z1); z1=5` → 均应允。
///
/// 修（`check_reads_in_rvalue` Call 臂逐实参）：传递 `(bi,si)`；对每个实参 ai 构造 `call_state`——对较早实参 aj<ai 为
/// **读穿引用**（`*h`，非引用值传递）且 h 在 args[ai..]/后续 stmt 不再使用时，移除 holder==h 的事实后再查该实参
/// → `add2(*q, z1)` arg1 不再与 q 冲突。
///
/// 保持（Rust 拒）：N1h `add2(z1,*q)`（arg0 读 z1 时 q 仍活）；N1e `take2(q, z1)`（q 作引用实参，借用持续到调用返回）；
/// N1f `take3(z1,q)`；N1l `add3(*q,z1,*q)`（q 在后续实参仍用）。
///
/// 边界：`f2(*q, &mut z1)`（M1；arg1 `&mut` 临时事实在调用前语句创建，早于 arg0 的 `*q` 最后使用）仍 Man 保守拒（Rust 允；
/// 需临时借用延迟到实参次序，R9 候选）；`check_move_or_read_operand` 仍按 `call_state`；条件/循环/逃逸按 stmt 线性近似。
#[test]
fn call_arg_left_to_right_nll_allowed() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "fn add2(x: i64, y: i64) i64 {\n    return x + y\n}\nfn take2(x: &mut i64, y: i64) i64 {\n    *x = 1i64\n    return y\n}\nfn take3(x: i64, y: &mut i64) i64 {\n    *y = 2i64\n    return x\n}\nfn add3(x: i64, y: i64, z: i64) i64 {\n    return x + y + z\n}\n";
    // 允许：N1a；N1c；N1j（q 未用）；M7（调用后写根）
    acc(
        "b8r8_call_read_q_then_root_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = add2(*q, z1)\n    return r\n}}\n"),
    );
    acc(
        "b8r8_call_read_q_twice_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = add2(*q, *q)\n    return r\n}}\n"),
    );
    acc(
        "b8r8_call_q_unused_root_read_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = add2(1i64, z1)\n    return r\n}}\n"),
    );
    acc(
        "b8r8_call_read_q_then_root_then_write_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = add2(*q, z1)\n    z1 = 5i64\n    return r + z1\n}}\n"),
    );
    // 拒：N1h；N1e；N1f；N1l
    rej(
        "b8r8_call_root_before_read_q_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = add2(z1, *q)\n    return r\n}}\n"),
        "z1",
    );
    rej(
        "b8r8_call_ref_arg_then_root_read_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = take2(q, z1)\n    return r\n}}\n"),
        "z1",
    );
    rej(
        "b8r8_call_root_then_ref_arg_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = take3(z1, q)\n    return r\n}}\n"),
        "z1",
    );
    rej(
        "b8r8_call_read_q_root_read_q_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = add3(*q, z1, *q)\n    return r\n}}\n"),
        "z1",
    );
}

// ---------------------------------------------------------------- B8-R9：实参临时 `&mut` 借用次序（`f2(*q, &mut z1)` / `f2(z1, &mut z1)`；R8 边界收口 FP）
/// B8-R9（B8 第九轮；B8-R8 `7ca47073` 代码；rustc 1.100.1 对照）：调用实参从左到右求值，`&mut` 实参的临时借用
/// 概念上在其实参位置创建；lowering 把 `tmp = ref mut z1` 放在调用前语句，旧检查在临时创建点就与「更早实参的最后使用」
/// 冲突（R8 记录的 M1 残留 FP）：
/// - M1 `let q=&mut z1; f2(*q, &mut z1)` → 旧 exit 1（FP；rustc 允：arg0 读 *q 是 q 最后使用 → arg1 借 &mut z1）；
/// - M1b `f2(z1, &mut z1)` → 旧 exit 1（FP；Rust 求值顺序：先读 z1 完成，再借 &mut z1）；
/// - M1g `q=&mut z2; q2=&mut z3; f2(*q, &mut z2); *q2=9` → 旧 exit 1（FP；q 最后使用 arg0，&mut z2 随后）；
/// - C3 `r=&z1; f2(*r, &mut z1)`（r 最后使用 arg0）→ 旧 exit 1（FP）；均允。
///
/// 修（`check.rs`）：① 新事实创建点（`Rvalue::Ref` 临时，holder 名 `tmp`）——若该临时将被后续 Call 用作 arg j，
/// 且冲突事实持有者 h 是较早实参 i<j 的读穿引用（`*h`）且 h 在 args[j..]/后续 stmt 不再使用 → 延迟到 arg j 再判
///（defer，跳过该冲突）；具名局部（C1 `r=&mut z1`）/引用实参/后续仍用（M1d）/q 在后续实参仍用（C4）不延迟；
/// ② 同一调用实参两两检查：较早实参为非引用读（arg_reads[i]）、较后实参为临时 `&mut`（全部 entry Mut 且 holder tmp）
/// → 求值顺序允许（M1b）；反序 `f3(&mut z1, z1)`（M1c）仍拒。
///
/// 保持（Rust 拒）：M1c `f3(&mut z1, z1)`；M1d `f2(*q,&mut z1); *q=9`；C1 `q=&mut z1; r=&mut z1; f2(*q, r)`；
/// C2 `r=&z1; f2(*r,&mut z1); *r`；C4 `f4(*q,&mut z1,*q)`；C8 具名 r 后写；M1e/M1j/C5 允（确认）。
///
/// 边界：仅 `tmp` 引用临时可延迟；Call 后的临时若被别的语句先用、跨块/循环 → 不延迟（保守）；逃逸按 stmt 线性近似。
#[test]
fn call_arg_temp_mut_order_allowed() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") && err.contains(needle),
            "[{name}] 应含 E-BORROW-CONFLICT/{needle}：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "fn f2(a: i64, b: &mut i64) i64 {\n    *b = 1i64\n    return a\n}\nfn f3(a: &mut i64, b: i64) i64 {\n    *a = 1i64\n    return b\n}\nfn f4(a: i64, b: &mut i64, c: i64) i64 {\n    *b = 1i64\n    return a + c\n}\n";
    // 允许：M1；M1b；M1g；C3
    acc(
        "b8r9_call_read_q_then_mut_root_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = f2(*q, &mut z1)\n    return r\n}}\n"),
    );
    acc(
        "b8r9_call_read_root_then_mut_root_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let r: i64 = f2(z1, &mut z1)\n    return r\n}}\n"),
    );
    acc(
        "b8r9_call_read_q_then_mut_root_other_ref_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z2: i64 = 4i64\n    let mut z3: i64 = 5i64\n    let q: &mut i64 = &mut z2\n    let q2: &mut i64 = &mut z3\n    let r: i64 = f2(*q, &mut z2)\n    *q2 = 9i64\n    return r\n}}\n"),
    );
    acc(
        "b8r9_call_read_shared_q_then_mut_root_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let r: &i64 = &z1\n    let x: i64 = f2(*r, &mut z1)\n    return x\n}}\n"),
    );
    // 拒：M1c；M1d；C1；C2
    rej(
        "b8r9_call_mut_root_then_read_root_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let r: i64 = f3(&mut z1, z1)\n    return r\n}}\n"),
        "同一调用的实参冲突",
    );
    rej(
        "b8r9_call_read_q_mut_root_then_q_use_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = f2(*q, &mut z1)\n    *q = 9i64\n    return r\n}}\n"),
        "E-BORROW-CONFLICT",
    );
    rej(
        "b8r9_named_mut_before_call_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: &mut i64 = &mut z1\n    let x: i64 = f2(*q, r)\n    return x\n}}\n"),
        "E-BORROW-CONFLICT",
    );
    rej(
        "b8r9_shared_used_after_call_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let r: &i64 = &z1\n    let x: i64 = f2(*r, &mut z1)\n    let y: i64 = *r\n    return x + y\n}}\n"),
        "E-BORROW-CONFLICT",
    );
}

// ---------------------------------------------------------------- B8-R10：实参临时 `&mut` 借用活到调用（元素借用的后续实参读取/别名；R27/R1 边界 FN 修复）
/// B8-R10（B8 第十轮；B8-R9 `74af7799` 代码；rustc 1.100.1 对照）：调用实参临时 `&mut` 的借用活到调用返回——
/// `take(&mut a[0], a[0])`（H9）：arg0 temp `ref mut a[0]` 事实在 tmp 语句末即释放，arg1 读 a[0] / 续实参求值语句
/// 看不到借用 → 旧 allow（FN；rustc E0503）；数组/Vec 下标按整容器借用（`&mut a[0]` 与读 `a[1]`、`&mut *vec_get(v,0)`
/// 与读 `*vec_get(v,1)` 均拒；rustc 同）：
/// - N1 `take(&mut a[0], a[0])`、N2 `take(&mut a[0], a[1])`、N3 `take(&mut s.a[0], s.a[0])`、
///   N5 `take(&mut a[0], a[0]+a[1])`（add 溢出检查把 call 放后续块）、N6 `take(&mut *vec_get(sv.v,0), *vec_get(sv.v,0))`、
///   N7 `take(&mut *vec_get(v,0), *vec_get(v,1))` → 旧 allow（FN）；N4 `two(&mut a[0],&mut a[1])`、N8 `two(&mut *vec_get(v,0),&mut *vec_get(v,1))` 已拒。
///
/// 修（`check.rs`）：① 预扫描「tmp 引用临时 → 跨块首次使用为 Call 的 arg j」；其事实保留到调用语句末
///（`arg_tmp_keep`/`call_arg_tmps`；tmp 语句末不再释放，调用语句末释放）→ 后续实参求值语句读到借用；
/// ② Call 臂逐实参 `call_state` 按实参次序排除：更后实参的临时事实（taj>ai）、两阶段接收者 arg0（is_method &&
/// arg_reads）、直接引用参数（arg_directs）、共享重借用临时 + 非引用读（`f(r,*r)`/`f(r,r)`）；独占临时不豁免；
/// ③ `中间引用` 检查：兼容共享重借用可共存（`f(r,r)` 内 `&*r` 两次；`apply_sh` 参数 r 的临时借 root=r）。
///
/// 保持/允：A1 `let q=&mut a[0]; let x=*q; *q=7`（经 q 读写）；A2 `take(&mut s.a, s.b)`（不同字段）；A3 不同根；
/// A4 `two(&mut s.a,&mut s.b)`；R8 N1a/N1c/N1j/M7、R9 M1/M1b/M1g/C3、`p.bump(p.b)`、`take(a,*a)`（直接参数）、
/// `f(r,r)` 共享重借用两次（P1/P15）保持允。
///
/// 边界：仅 tmp 引用临时作实参时保留到调用；临时经非 Call 先用/逃逸 → 不保留（保守）；跨块按块序首次使用近似；
/// 循环/分支内实参求值保守；数组/Vec 元素按整容器借用（与 rustc 同）。
#[test]
fn call_arg_element_borrow_alias_rejected() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct S {\n    a: i64,\n    b: i64\n}\nstruct SA {\n    a: [i64; 2]\n}\nstruct SV {\n    v: Vec<&mut i64>\n}\nfn take(a: &mut i64, b: i64) i64 {\n    *a = 1i64\n    return b\n}\nfn two(a: &mut i64, b: &mut i64) i64 {\n    *a = 1i64\n    *b = 2i64\n    return 0\n}\n";
    // 拒：N1 同元素读；N2 兄弟元素读；N4 两 mut 兄弟元素；N5 复合表达式读；N6/N8 Vec 元素借用 + 读/借
    rej(
        "b8r10_take_mut_array_elem_read_same",
        &format!("{st}fn main() i64 {{\n    let mut a: [i64; 2] = [1i64, 2i64]\n    let r: i64 = take(&mut a[0], a[0])\n    return r\n}}\n"),
    );
    rej(
        "b8r10_take_mut_array_elem_read_sibling",
        &format!("{st}fn main() i64 {{\n    let mut a: [i64; 2] = [1i64, 2i64]\n    let r: i64 = take(&mut a[0], a[1])\n    return r\n}}\n"),
    );
    rej(
        "b8r10_two_mut_array_sibling_elems",
        &format!("{st}fn main() i64 {{\n    let mut a: [i64; 2] = [1i64, 2i64]\n    let r: i64 = two(&mut a[0], &mut a[1])\n    return r\n}}\n"),
    );
    rej(
        "b8r10_take_mut_array_elem_read_sum",
        &format!("{st}fn main() i64 {{\n    let mut a: [i64; 2] = [1i64, 2i64]\n    let r: i64 = take(&mut a[0], a[0] + a[1])\n    return r\n}}\n"),
    );
    rej(
        "b8r10_take_mut_vec_elem_read_same",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut sv: SV = SV(vec_new())\n    vec_push(sv.v, &mut z1)\n    let r: i64 = take(&mut *vec_get(sv.v, 0), *vec_get(sv.v, 0))\n    return r\n}}\n"),
    );
    rej(
        "b8r10_two_mut_vec_sibling_elems",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let mut v: Vec<&mut i64> = vec_new()\n    vec_push(v, &mut z1)\n    vec_push(v, &mut z2)\n    let r: i64 = two(&mut *vec_get(v, 0), &mut *vec_get(v, 1))\n    return r\n}}\n"),
    );
    // 允：A1 经 q 读写；A2 不同字段 &mut + 读；A3 不同根；A4 两 mut 不同字段
    acc(
        "b8r10_array_elem_reborrow_through_q_allowed",
        &format!("{st}fn main() i64 {{\n    let mut a: [i64; 2] = [1i64, 2i64]\n    let q: &mut i64 = &mut a[0]\n    let x: i64 = *q\n    *q = 7i64\n    return x\n}}\n"),
    );
    acc(
        "b8r10_disjoint_field_mut_and_read_allowed",
        &format!("{st}fn main() i64 {{\n    let mut s: S = S(3i64, 4i64)\n    let r: i64 = take(&mut s.a, s.b)\n    return r\n}}\n"),
    );
    acc(
        "b8r10_distinct_roots_mut_and_read_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let mut z2: i64 = 4i64\n    let r: i64 = take(&mut z1, z2)\n    return r\n}}\n"),
    );
    acc(
        "b8r10_disjoint_mut_fields_allowed",
        &format!("{st}fn main() i64 {{\n    let mut s: S = S(3i64, 4i64)\n    let r: i64 = two(&mut s.a, &mut s.b)\n    return r\n}}\n"),
    );
}

// ---------------------------------------------------------------- B8-R11：二元操作数从左到右 NLL（`*q + z1` / `*q == z1`；R8 边界收口 FP）
/// B8-R11（B8 第十一轮；B8-R10 `4e49337a` 代码；rustc 1.100.1 对照）：二元运算操作数从左到右求值——`q=&mut z1; *q + z1`：
/// lhs `*q` 是 q 的最后使用（读穿引用），之后 rhs 读 z1 不再与 q 冲突（Rust 允；Man 旧按全 state 检查 rhs → FP）：
/// - B1 `let r = *q + z1` → 旧 exit 1（FP；Rust 允）；B3 `*q == z1` → 旧 exit 1（FP；Rust 允）；
/// - C1 `*q + z1; z1=5`、C6 `*q < z1`、B4 `*q + *q`、C8 `*q + *q; z1=5`、C14 `*q + z2 + z1` → 允（确认）。
///
/// 修（`check_reads_in_rvalue` 新增 `Rvalue::Binary/BinaryUnchecked` 臂）：先查 lhs（全 state）；lhs 为读穿引用 `*h`
/// 且 h 在 rhs 与后续 stmt 不再使用 → 剥离 holder==h 的事实后查 rhs（`overflow_flag` 同表达式复读不算后续使用）；
/// 否则（B2 `z1 + *q`、B5 `*q+z1+*q`、C2 调用后再用 q、C7 `z1 < *q`、C15）保持拒。
///
/// 保持（Rust 拒）：B2 `z1 + *q`；B5 `*q + z1 + *q`；C2 `*q+z1; *q=9`；C7 `z1 < *q`；C3 `z1+*q; z1=5`；C15。
///
/// 边界：仅二元（算术/比较/位）；聚合/元组构造 B6/B7/B8 仍拒（Rust 拒）；逻辑短路/其他 rvalue 未改；条件/循环按 stmt 线性近似。
#[test]
fn binary_operand_left_to_right_nll_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    // 允：B1；B3；C1；C6
    acc(
        "b8r11_binary_read_q_then_root_allowed",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = *q + z1\n    return r\n}\n",
    );
    acc(
        "b8r11_binary_eq_read_q_then_root_allowed",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let b: bool = *q == z1\n    return 0\n}\n",
    );
    acc(
        "b8r11_binary_read_q_root_then_root_write_allowed",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = *q + z1\n    z1 = 5i64\n    return r + z1\n}\n",
    );
    acc(
        "b8r11_binary_lt_read_q_then_root_allowed",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let b: bool = *q < z1\n    return 0\n}\n",
    );
    // 拒：B2；B5；C2；C7
    rej(
        "b8r11_binary_root_before_read_q_rejected",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = z1 + *q\n    return r\n}\n",
    );
    rej(
        "b8r11_binary_read_q_root_read_q_rejected",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = *q + z1 + *q\n    return r\n}\n",
    );
    rej(
        "b8r11_binary_read_q_root_then_q_use_rejected",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let r: i64 = *q + z1\n    *q = 9i64\n    return r\n}\n",
    );
    rej(
        "b8r11_binary_lt_root_before_read_q_rejected",
        "fn main() i64 {\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let b: bool = z1 < *q\n    return 0\n}\n",
    );
}

// ---------------------------------------------------------------- B8-R12：聚合字段从左到右 NLL + 重挂仅限含引用聚合（R8/R24 边界；FN+FP）
/// B8-R12（B8 第十二轮；B8-R11 `fd7eb8a7` 代码；rustc 1.100.1 对照）：聚合（数组/元组/结构体）字段从左到右求值；
/// 普通数据聚合里的 `*q` 只是读穿引用，q 未被搬入聚合（B7-R24 重挂曾把 q 事实挂到聚合目标 → 在聚合前按 NLL 释放）：
/// - D2 `[z1, *q]` → 旧 allow（FN；rustc E0503：字段0 读 z1 时 q 仍活）；D6 `[*q, z1]; let b=*q` → 旧 allow（FN；
///   q 后续仍用 → 字段1 读 z1 冲突）；G1/G3/G4/G5 同类 → 现拒；
/// - D1 `[*q, z1]`、D3 `(*q, z1)`、D4 `S12(*q, z1)`、D5 `[*q,*q]` → 允（字段0 `*q` 为 q 最后使用，字段1 读 z1 不再冲突）。
///
/// 修（`check.rs`）：① 聚合字段检查改为从左到右：字段 i 为读穿引用 `*h` 且 h 在后续字段/后续 stmt 不再用 → 剥离
/// holder==h 后查后续字段；`&mut` 聚合字段（`M12(&mut z1, z1)`）不剥离，仍拒；② B7-R24 聚合重挂仅限**含引用聚合**
///（`O12(w)`/`[W12]`/`(W12,..)`）；普通数据聚合不再重挂（q 事实留在 q → NLL 正确到字段/后续使用）。
///
/// 保持（Rust 拒）：B6/B7/B8 `M12(&mut a[0], a[0])`/`(&mut a[0], a[0])`/`M12(&mut z1, z1)`；F1 `[z1,z1]; *q=7`；
/// R1 `o=O12(w); z1=5; *o.w.r=7`、R2 `[W12(&mut z1)]`、R3 `(W12(&mut z1),9)` 重挂仍拒。
///
/// 边界：仅读穿引用 `*h` 且最后使用在当前字段才剥离；聚合字段里的 `&mut` 临时（`M12(&mut z1,z1)`）不剥离；跨块按 stmt 线性近似。
#[test]
fn aggregate_field_order_nll_and_rehome() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct S12 {\n    a: i64,\n    b: i64\n}\nstruct M12 {\n    a: &mut i64,\n    b: i64\n}\nstruct W12 {\n    r: &mut i64\n}\nstruct O12 {\n    w: W12\n}\n";
    // 允：D1；D3；D4；D5
    acc(
        "b8r12_array_read_q_then_root_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let a: [i64; 2] = [*q, z1]\n    return a[0] + a[1]\n}}\n"),
    );
    acc(
        "b8r12_tuple_read_q_then_root_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let t: (i64, i64) = (*q, z1)\n    return t.0 + t.1\n}}\n"),
    );
    acc(
        "b8r12_struct_read_q_then_root_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let p: S12 = S12(*q, z1)\n    return p.a + p.b\n}}\n"),
    );
    acc(
        "b8r12_array_read_q_twice_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let a: [i64; 2] = [*q, *q]\n    return a[0] + a[1]\n}}\n"),
    );
    // 拒：D2；D6；F1；B8；R1 重挂；R2 重挂
    rej(
        "b8r12_array_root_before_read_q_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let a: [i64; 2] = [z1, *q]\n    return a[0] + a[1]\n}}\n"),
    );
    rej(
        "b8r12_array_read_q_root_then_q_use_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let a: [i64; 2] = [*q, z1]\n    let b: i64 = *q\n    return a[0] + a[1] + b\n}}\n"),
    );
    rej(
        "b8r12_array_root_reads_while_q_live_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    let a: [i64; 2] = [z1, z1]\n    *q = 7i64\n    return a[0] + a[1]\n}}\n"),
    );
    rej(
        "b8r12_struct_mut_and_read_same_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let p: M12 = M12(&mut z1, z1)\n    *p.a = 7i64\n    return p.b\n}}\n"),
    );
    rej(
        "b8r12_rehome_o_w_root_write_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let w: W12 = W12(&mut z1)\n    let o: O12 = O12(w)\n    z1 = 5i64\n    *o.w.r = 7i64\n    return 0\n}}\n"),
    );
    rej(
        "b8r12_rehome_array_wr_root_write_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let a: [W12; 1] = [W12(&mut z1)]\n    z1 = 5i64\n    *a[0].r = 7i64\n    return 0\n}}\n"),
    );
}

// ---------------------------------------------------------------- B8-R13：方法接收者两阶段保留期——复合实参里的共享读（R27/R8 边界 FP）
/// B8-R13（B8 第十三轮；B8-R12 `4858e9d4` 代码；rustc 1.100.1 对照）：方法接收者 `&mut self` 是两阶段借用
/// （保留→激活）：实参求值期间允许共享读接收者（`p.bump(p.b + 1)`）；旧实现把接收者临时事实在实参求值语句中当
/// 活跃 Mut 借用 → FP：
/// - T1 `p.bump(p.b + 1)`、T2 `p.bump(p.a + p.b)`、T3 `p.bump(p.b * 2)`、T5 `p.bump2(p.a+1, p.b+1)`、
///   T7 `s.a.bump(s.a.b + 1)`、T10 `p.bump(p.b + 1)` → 旧 exit 1（FP；rustc 允）；
/// - 允许：T4 `p.bump2(p.a, p.b)`、T6、T9 `r.bump(r.b + 1)`、M1 `r.bump(r.b)`、M3 `s.a.bump(s.a.b)`、
///   M4 `s.a.bump(s.b)`、M5 `p.bump(p.b)`、P1 形参接收者 `p.bump(p.b+1)`/`p.bump(p.b)`。
///
/// 修（`check.rs`）：B8-R10 预扫描记录方法调用 arg0 接收者临时（`receiver_reserved`）；实参求值语句
/// （接收者临时语句之后、调用语句之前）的**读检查**用剥离「直接接收者事实（ancestors 为空）」的 `read_state`
///（`p`/`s.a` 直接接收者）；独占写/新借仍用全 state（H1 `p.bump(helper(&mut p))` 仍拒）；经引用局部接收者
///（ancestors 含 r）不豁免（T8 `r.bump(p.b+1)`/M2 `r.bump(p.b)` 仍拒）。
///
/// 保持（Rust 拒）：T8、M2、H1、H2 `p.bump(p.b + helper(&mut p))`、K4 `add_mut(&mut p.b)`、自由函数 `take(r, p.b)`（N4）。
///
/// 边界：仅方法接收者直接地点；仅读检查窗口（temp 语句 ≤ pos < call 语句）；`&mut` 嵌套实参/写仍冲突；跨块按序近似。
#[test]
fn method_two_phase_compound_arg_read_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P13 {\n    a: i64,\n    b: i64\n}\nimpl P13 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn bump2(&mut self, x: i64, y: i64) i64 {\n        self.a += x + y\n        return self.a\n    }\n}\nstruct S13 {\n    a: P13,\n    b: i64\n}\nfn h13(x: &mut P13) i64 {\n    x.a += 1i64\n    return 0\n}\n";
    // 允：T1；T2；T5；T7
    acc(
        "b8r13_method_arg_compound_self_read_allowed",
        &format!("{st}fn main() i64 {{\n    let mut p: P13 = P13(1i64, 2i64)\n    let v: i64 = p.bump(p.b + 1i64)\n    return v\n}}\n"),
    );
    acc(
        "b8r13_method_arg_sum_self_reads_allowed",
        &format!("{st}fn main() i64 {{\n    let mut p: P13 = P13(1i64, 2i64)\n    let v: i64 = p.bump(p.a + p.b)\n    return v\n}}\n"),
    );
    acc(
        "b8r13_method_two_args_compound_reads_allowed",
        &format!("{st}fn main() i64 {{\n    let mut p: P13 = P13(1i64, 2i64)\n    let v: i64 = p.bump2(p.a + 1i64, p.b + 1i64)\n    return v\n}}\n"),
    );
    acc(
        "b8r13_nested_field_receiver_compound_self_allowed",
        &format!("{st}fn main() i64 {{\n    let mut s: S13 = S13(P13(1i64, 2i64), 3i64)\n    let v: i64 = s.a.bump(s.a.b + 1i64)\n    return v\n}}\n"),
    );
    // 拒：T8；M2；H1；H2
    rej(
        "b8r13_ref_receiver_orig_compound_rejected",
        &format!("{st}fn main() i64 {{\n    let mut p: P13 = P13(1i64, 2i64)\n    let r: &mut P13 = &mut p\n    let v: i64 = r.bump(p.b + 1i64)\n    return v\n}}\n"),
    );
    rej(
        "b8r13_ref_receiver_orig_read_rejected",
        &format!("{st}fn main() i64 {{\n    let mut p: P13 = P13(1i64, 2i64)\n    let r: &mut P13 = &mut p\n    let v: i64 = r.bump(p.b)\n    return v\n}}\n"),
    );
    rej(
        "b8r13_method_arg_nested_mut_receiver_rejected",
        &format!("{st}fn main() i64 {{\n    let mut p: P13 = P13(1i64, 2i64)\n    let v: i64 = p.bump(h13(&mut p))\n    return v\n}}\n"),
    );
    rej(
        "b8r13_method_arg_self_plus_nested_mut_rejected",
        &format!("{st}fn main() i64 {{\n    let mut p: P13 = P13(1i64, 2i64)\n    let v: i64 = p.bump(p.b + h13(&mut p))\n    return v\n}}\n"),
    );
}

// ---------------------------------------------------------------- B8-R14：方法接收者两阶段「保留」创建与共享借用（R13 边界 FP）
/// B8-R14（B8 第十四轮；B8-R13 `c7e66662` 代码；rustc 1.100.1 对照）：方法接收者 `&mut self` 是两阶段借用；
/// **保留创建**（`_t = ref mut p`）可与共享借用共存，只要该共享借用在调用激活前已结束（其持有者不在调用后活跃）：
/// - X3 `let r=&p; p.bump(r.b)` → 旧 exit 1（FP；rustc 允：r 最后使用在实参，激活前结束）；
/// - X5 `...; p.bump(r.b); let x=p.a`、X6 两个共享 `r,s` 均最后用于实参、X11 `r=&s; s.a.bump(r.a.b)`、
///   X20 `p.bump2(r.b, r.a)`、X21 循环内局部共享 `while { let r=&p; p.bump(r.b) }` → 均允（旧拒 = FP）。
///
/// 修（`check.rs`）：新事实创建循环对**方法接收者保留创建**（当前 stmt 在 `receiver_reserved` 中）放行冲突的
/// **共享/soft 事实**：其持有者 h 在调用之后无线性使用且不在 `nll.live_after[call]`（含循环回边/分支）→ 跳过冲突；
/// 否则仍拒（X4 `...; let x=r.a`；X15 `while { p.bump(r.b) }` r 跨迭代活跃；X19 第二个共享 s 调用后用）。
///
/// 保持（Rust 拒）：X4、X8 `let r=&mut p; p.bump(r.b)`（独占）、X15、X19；M8 `p.add_mut(&mut p)`；H1/H2。
///
/// 边界：仅共享/soft 事实可放行；NLL `live_after[call]` + 线性后续使用双判（保守）；循环回边由 NLL 捕获；跨分支保守。
#[test]
fn method_two_phase_shared_receiver_borrow_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P14 {\n    a: i64,\n    b: i64\n}\nimpl P14 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n}\nstruct S14 {\n    a: P14,\n    b: i64\n}\n";
    // 允：X3；X6；X11；X21
    acc(
        "b8r14_shared_ref_arg_last_use_allowed",
        &format!("{st}fn main() i64 {{\n    let mut p: P14 = P14(1i64, 2i64)\n    let r: &P14 = &p\n    let v: i64 = p.bump(r.b)\n    return v\n}}\n"),
    );
    acc(
        "b8r14_two_shared_args_allowed",
        &format!("{st}fn main() i64 {{\n    let mut p: P14 = P14(1i64, 2i64)\n    let r: &P14 = &p\n    let s: &P14 = &p\n    let v: i64 = p.bump(r.b + s.a)\n    return v\n}}\n"),
    );
    acc(
        "b8r14_shared_parent_ref_field_arg_allowed",
        &format!("{st}fn main() i64 {{\n    let mut s: S14 = S14(P14(1i64, 2i64), 3i64)\n    let r: &S14 = &s\n    let v: i64 = s.a.bump(r.a.b)\n    return v\n}}\n"),
    );
    acc(
        "b8r14_loop_local_shared_arg_allowed",
        &format!("{st}fn main() i64 {{\n    let mut p: P14 = P14(1i64, 2i64)\n    let mut i: i64 = 0i64\n    while i < 2i64 {{\n        let r: &P14 = &p\n        let v: i64 = p.bump(r.b)\n        i += 1i64\n    }}\n    return 0\n}}\n"),
    );
    // 拒：X4；X8；X15；X19
    rej(
        "b8r14_shared_used_after_call_rejected",
        &format!("{st}fn main() i64 {{\n    let mut p: P14 = P14(1i64, 2i64)\n    let r: &P14 = &p\n    let v: i64 = p.bump(r.b)\n    let x: i64 = r.a\n    return v + x\n}}\n"),
    );
    rej(
        "b8r14_mut_ref_arg_self_rejected",
        &format!("{st}fn main() i64 {{\n    let mut p: P14 = P14(1i64, 2i64)\n    let r: &mut P14 = &mut p\n    let v: i64 = p.bump(r.b)\n    return v\n}}\n"),
    );
    rej(
        "b8r14_loop_shared_carried_rejected",
        &format!("{st}fn main() i64 {{\n    let mut p: P14 = P14(1i64, 2i64)\n    let r: &P14 = &p\n    let mut i: i64 = 0i64\n    while i < 2i64 {{\n        let v: i64 = p.bump(r.b)\n        i += 1i64\n    }}\n    return 0\n}}\n"),
    );
    rej(
        "b8r14_second_shared_used_after_rejected",
        &format!("{st}fn main() i64 {{\n    let mut p: P14 = P14(1i64, 2i64)\n    let r: &P14 = &p\n    let s: &P14 = &p\n    let v: i64 = p.bump(r.b)\n    let x: i64 = s.a\n    return v + x\n}}\n"),
    );
}

// ---------------------------------------------------------------- B8-R15：trait impl 方法接收者两阶段（`impl_*`；R27/R13 边界 FP）
/// B8-R15（B8 第十五轮；B8-R14 `019e65a6` 代码；rustc 1.100.1 对照）：trait impl 方法（MIR 名 `impl_Tr_Pair_bumpT`）
/// 同样是方法接收者 `&mut self` 两阶段借用；R27/R13/R14 的方法判定只认 `inherent_*` → trait impl 方法被当自由函数：
/// - TR1 `p.bumpT(p.b + 1)` → 旧 exit 1（FP；rustc 允）；TR2 `p.bumpT(p.b)` → 旧 exit 1（同一调用实参冲突；rustc 允）；
/// - TR5 `let r=&p; p.bumpT(r.b)`、TR10 `s.a.bumpT(s.a.b + 1)`、TR11 `p.bump2T(p.a+1, p.b+1)`、
///   TR12 `s.a.addT(&mut s.b)`（不同字段）、TR13 两个共享 `p.bumpT(r.b + s.a)` → 均允（旧拒 = FP）。
///
/// 修（`check.rs`）：方法判定统一为 `is_method_name` = `inherent_*` **或** `impl_*`（R13 接收者保留记录 / R10 per-arg
/// 两阶段排除 / R27 实参两两两阶段豁免三处）；自由函数与静态关联函数（无 self；ST1 `P15::assoc(&mut p, p.b)`）不享两阶段。
///
/// 保持（Rust 拒）：TR3 `let r=&mut p; p.bumpT(r.b)`（独占）；TR4 `let r=&p; p.bumpT(r.b); let x=r.a`（调用后仍用）；
/// TR14 `p.addT(&mut p)`；ST1 静态关联 `P15::assoc(&mut p, p.b)`（无 self，自由函数语义）。
///
/// 边界：仅 `inherent_*`/`impl_*` 方法（含 self 接收者调用形态）；静态关联函数/自由函数不享两阶段；dyn/trait 对象方法
///（若为间接调用）仍按既有间接调用规则；跨分支保守；R13/R14 保留窗口与共享放行同样适用于 trait impl 方法。
#[test]
fn trait_impl_method_two_phase_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P15 {\n    a: i64,\n    b: i64\n}\nimpl P15 {\n    fn assoc(x: &mut P15, k: i64) i64 {\n        x.a += k\n        return x.a\n    }\n}\ntrait Tr15 {\n    fn bumpT(&mut self, k: i64) i64\n    fn bump2T(&mut self, x: i64, y: i64) i64\n    fn addT(&mut self, o: &mut P15) i64\n}\nimpl Tr15 for P15 {\n    fn bumpT(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn bump2T(&mut self, x: i64, y: i64) i64 {\n        self.a += x + y\n        return self.a\n    }\n    fn addT(&mut self, o: &mut P15) i64 {\n        self.a += o.a\n        return self.a\n    }\n}\nstruct S15 {\n    a: P15,\n    b: P15\n}\n";
    // 允：TR1；TR2；TR10；TR12
    acc(
        "b8r15_trait_impl_compound_self_allowed",
        &format!("{st}fn main() i64 {{\n    let mut p: P15 = P15(1i64, 2i64)\n    let v: i64 = p.bumpT(p.b + 1i64)\n    return v\n}}\n"),
    );
    acc(
        "b8r15_trait_impl_direct_self_allowed",
        &format!("{st}fn main() i64 {{\n    let mut p: P15 = P15(1i64, 2i64)\n    let v: i64 = p.bumpT(p.b)\n    return v\n}}\n"),
    );
    acc(
        "b8r15_trait_impl_field_receiver_compound_allowed",
        &format!("{st}fn main() i64 {{\n    let mut s: S15 = S15(P15(1i64, 2i64), P15(3i64, 4i64))\n    let v: i64 = s.a.bumpT(s.a.b + 1i64)\n    return v\n}}\n"),
    );
    acc(
        "b8r15_trait_impl_disjoint_mut_arg_allowed",
        &format!("{st}fn main() i64 {{\n    let mut s: S15 = S15(P15(1i64, 2i64), P15(3i64, 4i64))\n    let v: i64 = s.a.addT(&mut s.b)\n    return v\n}}\n"),
    );
    // 拒：TR3；TR4；TR14；ST1
    rej(
        "b8r15_trait_impl_mut_ref_arg_rejected",
        &format!("{st}fn main() i64 {{\n    let mut p: P15 = P15(1i64, 2i64)\n    let r: &mut P15 = &mut p\n    let v: i64 = p.bumpT(r.b)\n    return v\n}}\n"),
    );
    rej(
        "b8r15_trait_impl_shared_used_after_rejected",
        &format!("{st}fn main() i64 {{\n    let mut p: P15 = P15(1i64, 2i64)\n    let r: &P15 = &p\n    let v: i64 = p.bumpT(r.b)\n    let x: i64 = r.a\n    return v + x\n}}\n"),
    );
    rej(
        "b8r15_trait_impl_same_root_mut_arg_rejected",
        &format!("{st}fn main() i64 {{\n    let mut p: P15 = P15(1i64, 2i64)\n    let v: i64 = p.addT(&mut p)\n    return v\n}}\n"),
    );
    rej(
        "b8r15_inherent_static_mut_read_rejected",
        &format!("{st}fn main() i64 {{\n    let mut p: P15 = P15(1i64, 2i64)\n    let v: i64 = P15::assoc(&mut p, p.b)\n    return v\n}}\n"),
    );
}

// ---------------------------------------------------------------- B8-R16：经 `&mut` 参数/引用的字段接收者两阶段（R13 边界 FP+FN）
/// B8-R16（B8 第十六轮；B8-R15 `46b7bf14` 代码；rustc 1.100.1 对照）：方法接收者是**经 `&mut` 参数/引用的字段**
///（`fn g(s:&mut SA){ s.a.bump(..) }`、`let r=&mut s; r.a.bump(..)`）时同样是两阶段保留；R13 只豁免了
/// 直接地点接收者（事实 ancestors 为空）：
/// - FP：F_self_compound `fn g(s:&mut SA){ s.a.bump(s.a.b + 1) }`、F_ref_local_field_self
///   `let r=&mut s; r.a.bump(r.a.b + 1)` 旧 exit 1（`无法读取 s.*.a.b：它正被 &mut s.a 借用`；rustc 允）；
/// - FN：F_ref_local_field_orig `let r=&mut s; r.a.bump(s.b + 1)`、R_a_orig_direct `r.a.bump(s.b)` 旧 allow
///   （rustc E0503：经原地点 `s.b` 读祖先 `r` 的 &mut 根）；
/// - 允许（确认）：F_self_direct、F_sibling_compound/direct、F_after_sibling_write、F_after_field_write；
///   R_a_self_plus_one（经 `r` 读）；B1 Box 方法自读、L1 循环复合自读、N1 嵌套异接收者。
///
/// 修（`check.rs`）：R13 保留窗口 `read_state` 扩展——接收者事实 ancestors 非空时，仅当本 stmt 的聚合/引用读局部
/// 全在 ancestors 内（经该祖先引用访问）才豁免；并新增「经原地点读祖先借用的根」检查（`r=&mut s; r.a.bump(s.b+1)`
/// → 读 `s` 非经 `r` → 拒；rustc E0503）。`p.bump(p.b+1)` 等直接地点路径保持；`r.bump(p.b)`/`r.bump(p.b+1)` 仍拒。
///
/// 边界：读局部按聚合/引用型过滤（标量索引忽略）；仅保留窗口（temp ≤ stmt ≤ call）；跨分支保守；非经祖先的原地点读拒。
#[test]
fn field_receiver_through_ref_two_phase() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P16 {\n    a: i64,\n    b: i64\n}\nimpl P16 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n}\nstruct S16 {\n    a: P16,\n    b: i64\n}\nfn g16(s: &mut S16) i64 {\n    let v: i64 = s.a.bump(s.a.b + 1i64)\n    return v\n}\n";
    // 允：F_self_compound；F_ref_local_field_self；F_after_sibling_write；F_after_field_write
    acc(
        "b8r16_param_field_receiver_compound_self_allowed",
        &format!("{st}fn main() i64 {{\n    let mut s: S16 = S16(P16(1i64, 2i64), 3i64)\n    return g16(&mut s)\n}}\n"),
    );
    acc(
        "b8r16_ref_local_field_receiver_self_allowed",
        &format!("{st}fn main() i64 {{\n    let mut s: S16 = S16(P16(1i64, 2i64), 3i64)\n    let r: &mut S16 = &mut s\n    let v: i64 = r.a.bump(r.a.b + 1i64)\n    return v\n}}\n"),
    );
    acc(
        "b8r16_param_field_receiver_then_sibling_write_allowed",
        &format!("{st}fn h16(s: &mut S16) i64 {{\n    let v: i64 = s.a.bump(s.a.b + 1i64)\n    s.b = 9i64\n    return v + s.b\n}}\nfn main() i64 {{\n    let mut s: S16 = S16(P16(1i64, 2i64), 3i64)\n    return h16(&mut s)\n}}\n"),
    );
    acc(
        "b8r16_param_field_receiver_then_field_write_allowed",
        &format!("{st}fn h16(s: &mut S16) i64 {{\n    let v: i64 = s.a.bump(s.a.b + 1i64)\n    s.a.b = 9i64\n    return v + s.a.b\n}}\nfn main() i64 {{\n    let mut s: S16 = S16(P16(1i64, 2i64), 3i64)\n    return h16(&mut s)\n}}\n"),
    );
    // 拒：F_ref_local_field_orig；R_a_orig_direct；R_whole_orig_compound；r.bump(p.b)
    rej(
        "b8r16_ref_local_field_receiver_orig_compound_rejected",
        &format!("{st}fn main() i64 {{\n    let mut s: S16 = S16(P16(1i64, 2i64), 3i64)\n    let r: &mut S16 = &mut s\n    let v: i64 = r.a.bump(s.b + 1i64)\n    return v\n}}\n"),
    );
    rej(
        "b8r16_ref_local_field_receiver_orig_direct_rejected",
        &format!("{st}fn main() i64 {{\n    let mut s: S16 = S16(P16(1i64, 2i64), 3i64)\n    let r: &mut S16 = &mut s\n    let v: i64 = r.a.bump(s.b)\n    return v\n}}\n"),
    );
    rej(
        "b8r16_ref_receiver_orig_compound_rejected",
        &format!("{st}fn main() i64 {{\n    let mut p: P16 = P16(1i64, 2i64)\n    let r: &mut P16 = &mut p\n    let v: i64 = r.bump(p.b + 1i64)\n    return v\n}}\n"),
    );
    rej(
        "b8r16_ref_receiver_orig_direct_rejected",
        &format!("{st}fn main() i64 {{\n    let mut p: P16 = P16(1i64, 2i64)\n    let r: &mut P16 = &mut p\n    let v: i64 = r.bump(p.b)\n    return v\n}}\n"),
    );
}

// ---------------------------------------------------------------- B8-R17：经 `&mut` 参数/引用的字段接收者 + 不相交 `&mut` 实参（R16 边界 FP）
/// B8-R17（B8 第十七轮；B8-R16 `9c7d8bcf` 代码；rustc 1.100.1 对照）：方法接收者是经 `&mut` 参数/引用的字段
///（`s.a` / `r.a`）且实参是对**不相交字段**的 `&mut`（`s.b` / `r.b`）→ Rust 允许（接收者保留期 + 不相交）；
/// 旧 R10 中间引用检查把保留的 `&mut s.a` 当「中间引用 s 被借」→ FP：
/// - N1 `fn g(s:&mut SA){ s.a.add_mut(&mut s.b) }` 旧 exit 1（`无法借用 s：中间引用 s 正被 &mut s.a 借用`；rustc 允）；
/// - 允许（确认）：N4 嵌套 `o.a.a.bump(o.b+1)`；N5 reborrow `rr.a.bump(rr.a.b+1)`；N7 `r.a.bump(r.b.a+1)`；
///   N8 `r.a.add_mut(&mut r.b)`；N10 局部 `s.a.add_mut(&mut s.b)`。
///
/// 修（`check.rs`）：中间引用拒绝中，对**方法接收者保留创建**（`receiver_reserved` 窗口）的现有事实，若新事实路径与
/// 之 `paths_disjoint`（[b] vs [a]）→ 不按中间引用拒；同字段（N2 `&mut s.a`）、整对象（N3 `s.add_all(&mut s.b)`，
/// 接收者事实路径 [] 与 [b] 相交）→ 仍拒（路径相交/通用冲突）。
///
/// 保持拒：N6 `rr.a.bump(s.b.a+1)`（经原地点读祖先根）；N9 `r.a.add_mut(&mut s.b)`（原地点写根）；N11 `r.a.add_mut(&mut s.a)`。
///
/// 边界：仅保留窗口内接收者事实 + 路径 disjoint 豁免；相交路径仍拒；读豁免见 R16；跨分支保守。
#[test]
fn method_field_receiver_disjoint_mut_arg_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P17 {\n    a: i64,\n    b: i64\n}\nimpl P17 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P17) i64 {\n        self.a += o.a\n        return self.a\n    }\n}\nstruct S17 {\n    a: P17,\n    b: P17\n}\nimpl S17 {\n    fn add_all(&mut self, o: &mut P17) i64 {\n        self.a.a += o.a\n        return self.a.a\n    }\n}\nstruct O17 {\n    a: S17,\n    b: i64\n}\nfn g17(s: &mut S17) i64 {\n    let v: i64 = s.a.add_mut(&mut s.b)\n    return v\n}\n";
    // 允：N1；N8；N4；N7
    acc(
        "b8r17_param_field_receiver_disjoint_mut_arg_allowed",
        &format!("{st}fn main() i64 {{\n    let mut s: S17 = S17(P17(1i64, 2i64), P17(3i64, 4i64))\n    return g17(&mut s)\n}}\n"),
    );
    acc(
        "b8r17_ref_field_receiver_disjoint_mut_via_ref_allowed",
        &format!("{st}fn main() i64 {{\n    let mut s: S17 = S17(P17(1i64, 2i64), P17(3i64, 4i64))\n    let r: &mut S17 = &mut s\n    let v: i64 = r.a.add_mut(&mut r.b)\n    return v\n}}\n"),
    );
    acc(
        "b8r17_nested_field_receiver_sibling_read_allowed",
        &format!("{st}fn h17(o: &mut O17) i64 {{\n    let v: i64 = o.a.a.bump(o.b + 1i64)\n    return v\n}}\nfn main() i64 {{\n    let mut o: O17 = O17(S17(P17(1i64, 2i64), P17(3i64, 4i64)), 5i64)\n    return h17(&mut o)\n}}\n"),
    );
    acc(
        "b8r17_ref_local_field_receiver_sibling_via_ref_allowed",
        &format!("{st}fn main() i64 {{\n    let mut s: S17 = S17(P17(1i64, 2i64), P17(3i64, 4i64))\n    let r: &mut S17 = &mut s\n    let v: i64 = r.a.bump(r.b.a + 1i64)\n    return v\n}}\n"),
    );
    // 拒：N2；N3；N9；N6
    rej(
        "b8r17_param_field_receiver_same_field_mut_arg_rejected",
        &format!("{st}fn h17(s: &mut S17) i64 {{\n    let v: i64 = s.a.add_mut(&mut s.a)\n    return v\n}}\nfn main() i64 {{\n    let mut s: S17 = S17(P17(1i64, 2i64), P17(3i64, 4i64))\n    return h17(&mut s)\n}}\n"),
    );
    rej(
        "b8r17_param_whole_receiver_field_mut_arg_rejected",
        &format!("{st}fn h17(s: &mut S17) i64 {{\n    let v: i64 = s.add_all(&mut s.b)\n    return v\n}}\nfn main() i64 {{\n    let mut s: S17 = S17(P17(1i64, 2i64), P17(3i64, 4i64))\n    return h17(&mut s)\n}}\n"),
    );
    rej(
        "b8r17_ref_field_receiver_orig_mut_arg_rejected",
        &format!("{st}fn main() i64 {{\n    let mut s: S17 = S17(P17(1i64, 2i64), P17(3i64, 4i64))\n    let r: &mut S17 = &mut s\n    let v: i64 = r.a.add_mut(&mut s.b)\n    return v\n}}\n"),
    );
    rej(
        "b8r17_reborrow_field_receiver_orig_read_rejected",
        &format!("{st}fn main() i64 {{\n    let mut s: S17 = S17(P17(1i64, 2i64), P17(3i64, 4i64))\n    let r: &mut S17 = &mut s\n    let rr: &mut S17 = &mut *r\n    let v: i64 = rr.a.bump(s.b.a + 1i64)\n    return v\n}}\n"),
    );
}

// ---------------------------------------------------------------- B8-R18：接收者根上的共享重借用用于字段接收者实参（R16 边界 FP）
/// B8-R18（B8 第十八轮；B8-R17 `a2ac0398` 代码；rustc 1.100.1 对照）：经 `&mut` 参数/引用的字段接收者
///（`s.a`）两阶段保留期间，从该根共享重借用出的引用 `r:&SA=&*s` 用于实参读（`r.b`/`r.a.b`）→ rustc 允；
/// 旧 R10 中间引用检查把 `&*s` 共享事实当「中间引用 s 被借」→ FP：
/// - H1 `fn g(s:&mut SA){ let r:&SA=&*s; s.a.bump(r.b+1) }` 旧 exit 1（`无法借用 s：中间引用 s 正被 &s 借用`；rustc 允）；
/// - H2 `s.a.bump(r.a.b+1)`、H7 `s.a.bump(r.b + s.a.b)` → 旧 exit 1（FP；rustc 允）；
/// - H3/H4 局部 `let r=&s; s.a.bump(r.b+1)`/`r.a.b+1` → 允（确认）。
///
/// 修（`check.rs`）：① 中间引用拒绝对**共享/soft 现有事实**在接收者保留创建时放行——其持有者在调用后不再活跃
/// （`holder_used_after_call`：线性后续使用 + `nll.live_after[call]`；H5/H6 `...; let x=r.a` 仍拒）；
/// ② `read_state` 的「经祖先访问」扩展：读局部为从祖先共享重借用出的引用（事实 ancestors 含祖先）也算经祖先
///（H1/H2/H7）。
///
/// 保持拒：H5 `let r:&SA=&*s; s.a.bump(r.b+1); let x=r.a.b`（r 调用后仍用；E0502）；H6 局部同；
/// `let r=&mut s; r.a.bump(s.b+1)`（R16 原地点读）；`let r=&mut s; r.bump(s.b+1)`（T8）。
///
/// 边界：仅共享/soft 现有事实 + 调用后不活跃；r 调用后用仍拒；`&mut` 现有事实（R16 原地点拒）不豁免；跨分支保守。
#[test]
fn param_shared_reborrow_in_field_receiver_args_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P18 {\n    a: i64,\n    b: i64\n}\nimpl P18 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n}\nstruct S18 {\n    a: P18,\n    b: i64\n}\nfn g18(s: &mut S18) i64 {\n    let r: &S18 = &*s\n    let v: i64 = s.a.bump(r.b + 1i64)\n    return v\n}\n";
    // 允：H1；H2；H7；H3
    acc(
        "b8r18_param_shared_reborrow_sibling_arg_allowed",
        &format!("{st}fn main() i64 {{\n    let mut s: S18 = S18(P18(1i64, 2i64), 3i64)\n    return g18(&mut s)\n}}\n"),
    );
    acc(
        "b8r18_param_shared_reborrow_receiver_field_arg_allowed",
        &format!("{st}fn h18(s: &mut S18) i64 {{\n    let r: &S18 = &*s\n    let v: i64 = s.a.bump(r.a.b + 1i64)\n    return v\n}}\nfn main() i64 {{\n    let mut s: S18 = S18(P18(1i64, 2i64), 3i64)\n    return h18(&mut s)\n}}\n"),
    );
    acc(
        "b8r18_param_shared_reborrow_both_reads_allowed",
        &format!("{st}fn h18(s: &mut S18) i64 {{\n    let r: &S18 = &*s\n    let v: i64 = s.a.bump(r.b + s.a.b)\n    return v\n}}\nfn main() i64 {{\n    let mut s: S18 = S18(P18(1i64, 2i64), 3i64)\n    return h18(&mut s)\n}}\n"),
    );
    acc(
        "b8r18_local_shared_reborrow_sibling_arg_allowed",
        &format!("{st}fn main() i64 {{\n    let mut s: S18 = S18(P18(1i64, 2i64), 3i64)\n    let r: &S18 = &s\n    let v: i64 = s.a.bump(r.b + 1i64)\n    return v\n}}\n"),
    );
    // 拒：H5；H6；R16 原地点读；T8 整接收者原地点读
    rej(
        "b8r18_param_shared_reborrow_used_after_rejected",
        &format!("{st}fn h18(s: &mut S18) i64 {{\n    let r: &S18 = &*s\n    let v: i64 = s.a.bump(r.b + 1i64)\n    let x: i64 = r.a.b\n    return v + x\n}}\nfn main() i64 {{\n    let mut s: S18 = S18(P18(1i64, 2i64), 3i64)\n    return h18(&mut s)\n}}\n"),
    );
    rej(
        "b8r18_local_shared_reborrow_used_after_rejected",
        &format!("{st}fn main() i64 {{\n    let mut s: S18 = S18(P18(1i64, 2i64), 3i64)\n    let r: &S18 = &s\n    let v: i64 = s.a.bump(r.b + 1i64)\n    let x: i64 = r.a.b\n    return v + x\n}}\n"),
    );
    rej(
        "b8r18_ref_field_receiver_orig_read_rejected",
        &format!("{st}fn main() i64 {{\n    let mut s: S18 = S18(P18(1i64, 2i64), 3i64)\n    let r: &mut S18 = &mut s\n    let v: i64 = r.a.bump(s.b + 1i64)\n    return v\n}}\n"),
    );
    rej(
        "b8r18_ref_receiver_orig_read_rejected",
        &format!("{st}fn main() i64 {{\n    let mut p: P18 = P18(1i64, 2i64)\n    let r: &mut P18 = &mut p\n    let v: i64 = r.bump(p.b + 1i64)\n    return v\n}}\n"),
    );
}

// ---------------------------------------------------------------- B8-R19：赋值先求值 RHS 再写目标——RHS 直读 `*q`（R19 新族 FP）
/// B8-R19（B8 第十九轮；B8-R18 `69f65ac1` 代码；rustc 1.100.1 对照）：赋值是**先求值 RHS、再写目标**：
/// `let q=&mut z1; z1 = *q`（A5）、`let q=&mut p.a; p.a = *q`（B5）、`let q=&mut a[0]; a[0] = *q`（C1）
/// → RHS 读穿 `*q` 后 q 借用结束（q 最后使用即本语句），写目标不再被 q 借 → rustc 允；旧实现先查写目标
/// （state 仍含 q 事实）→ FP：
/// - A5 `z1 = *q` 旧 exit 1（`无法写入 z1：它正被 &mut z1 借用`）；B5 `p.a = *q`；C1 `a[0] = *q`；
/// - C5 `p.a = *q; p.b = 9`、C3 `z1 = *q + z1`（R11 先剥离 q）、C4 `z1 = *q + *q`、A2 `*q = *q` → 允。
///
/// 修（`check.rs`）：`Statement::Assign` 且 RHS 为 `Rvalue::Use`（直接读）时，若 RHS 使用的持有者 h 不是写目标
/// 局部（排除 `*q = ..`）且 `!holder_used_after_call(h, (bi,si))`（q 本语句后不再活跃）→ 构造 `assign_state`
/// 剥离 h 事实用于写检查与 RHS 读检查；q 语句后仍用（A8/B9/C6）、写目标经 q（A1）、RHS 读根而 q 活跃（A3/A4/B4）仍拒。
///
/// 保持拒（Rust 拒）：A8 `z1=*q; *q=7`（E0506）；B9 同；C2 `a[0]=*q; *q=7`；C6 循环后用；A1 `*q=z1`（E0503）；
/// A3 `*q=z1+1`；A4 `*q+=z1`；B4 `z1=z1+*q`（E0503）。
///
/// 已知残留（Rust 允、本实现仍拒；候选 R20）：复合赋值 `z1 += *q`（A6；MIR 降为 lhs 先读的 add）——不以本轮通过。
///
/// 边界：仅 `Rvalue::Use` 直接 RHS；仅写目标局部 != h、h 语句后不活跃；`*q = ..` 目标不剥离；复合赋值残留。
#[test]
fn assign_rhs_deref_before_write_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P19 {\n    a: i64,\n    b: i64\n}\n";
    // 允：A5；B5；C1；C5
    acc(
        "b8r19_root_assign_deref_rhs_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 = *q\n    return z1\n}}\n"),
    );
    acc(
        "b8r19_field_assign_deref_rhs_allowed",
        &format!("{st}fn main() i64 {{\n    let mut p: P19 = P19(1i64, 2i64)\n    let q: &mut i64 = &mut p.a\n    p.a = *q\n    return p.a\n}}\n"),
    );
    acc(
        "b8r19_array_assign_deref_rhs_allowed",
        &format!("{st}fn main() i64 {{\n    let mut a: [i64; 2] = [1i64, 2i64]\n    let q: &mut i64 = &mut a[0]\n    a[0] = *q\n    return a[0]\n}}\n"),
    );
    acc(
        "b8r19_field_assign_deref_then_sibling_allowed",
        &format!("{st}fn main() i64 {{\n    let mut p: P19 = P19(1i64, 2i64)\n    let q: &mut i64 = &mut p.a\n    p.a = *q\n    p.b = 9i64\n    return p.a + p.b\n}}\n"),
    );
    // 拒：A8；A1；B4；C6
    rej(
        "b8r19_root_assign_deref_then_use_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 = *q\n    *q = 7i64\n    return z1\n}}\n"),
    );
    rej(
        "b8r19_deref_assign_root_rhs_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    *q = z1\n    return z1\n}}\n"),
    );
    rej(
        "b8r19_root_assign_root_plus_deref_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 = z1 + *q\n    return z1\n}}\n"),
    );
    rej(
        "b8r19_root_assign_deref_then_loop_use_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 = *q\n    let mut i: i64 = 0i64\n    while i < 1i64 {{\n        *q = 7i64\n        i += 1i64\n    }}\n    return z1\n}}\n"),
    );
}

// ---------------------------------------------------------------- B8-R20：复合赋值先求值 RHS 再读旧值（R19 残留 A6；lowering 修复 FP）
/// B8-R20（B8 第二十轮；B8-R19 `28127bb7` 代码；rustc 1.100.1 对照）：复合赋值 `L op= RHS` 按 Rust 语义
/// **先求值 RHS、再读旧值**；`z1 += *q` 中 RHS 读穿 `*q` 后 q 借用结束，随后读旧值 z1 不再冲突 → rustc 允。
/// R19 因 MIR 降为 `add(copy z1, copy q.*)`（lhs 先读）仍拒（A6 残留 FP）：
/// - G1 `z1 += *q`、G2 `z1 -= *q`、G3 `z1 *= *q`、G4 `z1 /= *q`、G5 `z1 %= *q`、G6 `p.a += *q`、
///   G12 `a[0] += *q` 旧拒（FP；rustc 允）；
/// - 允许（确认）：G8 `z1 += *q + 1`、G10 `*q += *q`、G13 `z1 += *q + z1`。
///
/// 修（`crates/l-mir/src/lower.rs` AssignOp）：RHS 为带投影地点读（`*q`/`p.a`/`a[i]`）时先物化成临时
///（`_r = q.*`）再读旧值（`add(copy z1, copy _r)`）；简单局部/常量不物化（`z1 += 2` 不变）。
///
/// 保持拒（rustc 拒）：G7 `z1 += *q; *q=7`（q 调用后仍用）；G9 `z1 += z1 + *q`（RHS 内先读 z1 时 q 活）；
/// G11 `*q += z1`（写目标经 q，RHS 读根）；G14 `z1 += z1; *q=7`（读 z1 时 q 活）。
///
/// 边界：仅 RHS 带投影地点读物化；RHS 简单局部（`z1 += z1`）保持原序；`-=`/`*=`/`/=`/`%=` 同修；
/// 位/移位复合（`&=` 等）语言不支持（E-PARSE-EXPR）；`lowering` 变更，check.rs 逻辑未改。
#[test]
fn compound_assign_rhs_deref_before_old_read_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P20 {\n    a: i64,\n    b: i64\n}\n";
    // 允：G1；G2；G6；G12
    acc(
        "b8r20_add_assign_deref_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 += *q\n    return z1\n}}\n"),
    );
    acc(
        "b8r20_sub_assign_deref_allowed",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 -= *q\n    return z1\n}}\n"),
    );
    acc(
        "b8r20_field_add_assign_deref_allowed",
        &format!("{st}fn main() i64 {{\n    let mut p: P20 = P20(1i64, 2i64)\n    let q: &mut i64 = &mut p.a\n    p.a += *q\n    return p.a\n}}\n"),
    );
    acc(
        "b8r20_array_add_assign_deref_allowed",
        &format!("{st}fn main() i64 {{\n    let mut a: [i64; 2] = [1i64, 2i64]\n    let q: &mut i64 = &mut a[0]\n    a[0] += *q\n    return a[0]\n}}\n"),
    );
    // 拒：G7；G9；G11；G14
    rej(
        "b8r20_add_assign_deref_then_use_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 += *q\n    *q = 7i64\n    return z1\n}}\n"),
    );
    rej(
        "b8r20_add_assign_root_plus_deref_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 += z1 + *q\n    return z1\n}}\n"),
    );
    rej(
        "b8r20_deref_add_assign_root_rhs_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    *q += z1\n    return z1\n}}\n"),
    );
    rej(
        "b8r20_add_assign_root_then_use_rejected",
        &format!("{st}fn main() i64 {{\n    let mut z1: i64 = 3i64\n    let q: &mut i64 = &mut z1\n    z1 += z1\n    *q = 7i64\n    return z1\n}}\n"),
    );
}

// ---------------------------------------------------------------- B8-R21：`&mut` 引用字段的方法接收者自动重借用（lowering 修复 FP）
/// B8-R21（B8 第二十一轮；B8-R20 `cb156138` 代码；rustc 1.100.1 对照）：方法接收者是结构体里的 `&mut` 引用字段
///（`w.r.bump(..)`；`w.r: &mut Pair`）时，Rust 对方法接收者**自动重借用** `&mut *w.r`（不是把 `&mut` 按值复制出来）；
/// 旧 lowering 直接 `copy w.r` → `check_mut_ref_copy_out` 报「不能把 `&mut` 引用（`w.r`）按值复制出来」→ FP：
/// - S2 `w.r.bump(1)`、S5 `w.r.bump(w.r.b + 1)`、R1 `w.r.bump(w.r.b + 1)`、R3 `w.r.add_mut(&mut *w.s)`、
///   R4 `let s=&w; w.r.bump(s.r.b + 1)` 旧 exit 1（FP；rustc 允）；
/// - 允许（确认）：S1 `w.r.a` 读；S3 显式 `&mut *w.r`；S4 `w.r.a = 9`（`let mut w` 与否均可）；B1 Box 复合自读；B3、B4。
///
/// 修（`crates/l-mir/src/lower.rs` MethodCall Static）：接收者类型已是目标 `&mut self`（`already`）且接收者地点带投影
///（字段/下标/解引用）时，先 `Deref` 一步取 `&mut` 重借用临时（`_t = ref mut w.*.r.*`）作为接收者实参（与显式
/// `&mut *w.r` 同形）；局部 `&mut` 变量仍直接传（既有 R6/B5 语义）。
///
/// 保持拒（rustc 拒）：R2 `w.r.bump(p.b + 1)`（E0503：经原地点读）；X1 `w.r.add_mut(&mut *w.r)`（E0499 同一引用两次）；
/// X2 `let r=&mut *w.r; r.bump(p.b+1)`（E0503）；X3 `w.r.add_mut(&mut p)`（E0499）；B2 `let q=&mut b.a; b.bump(*q+1)`
/// （Box 整体解引用 E0499）。
///
/// 已知残留 FP（rustc 允、本实现仍拒；候选 R22）：S6 `w.r.b + p.b`（经 `&mut` 引用字段读后根读；R11 仅剥离 `*h` 形）。
///
/// 边界：仅方法接收者（非接收者的 `&mut` 字段复制仍拒）；仅 `&mut` 目标接收者；仅带投影地点；`&` 字段方法不变。
#[test]
fn ref_field_method_receiver_auto_reborrow_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") || err.contains("E-MOVE"),
            "[{name}] 应含借用/移动错误：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P21 {\n    a: i64,\n    b: i64\n}\nimpl P21 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P21) i64 {\n        self.a += o.a\n        return self.a\n    }\n}\nstruct W21 {\n    r: &mut P21,\n    s: &mut P21\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P21 = P21(1i64, 2i64)\n    let mut q: P21 = P21(3i64, 4i64)\n    let mut w: W21 = W21(&mut p, &mut q)\n{body}}}\n")
    };
    // 允：S2；S5；R4；R3
    acc(
        "b8r21_ref_field_method_simple_allowed",
        &mk("    let v: i64 = w.r.bump(1i64)\n    return v\n"),
    );
    acc(
        "b8r21_ref_field_method_compound_self_allowed",
        &mk("    let v: i64 = w.r.bump(w.r.b + 1i64)\n    return v\n"),
    );
    acc(
        "b8r21_ref_field_method_shared_then_self_allowed",
        &mk("    let s: &W21 = &w\n    let v: i64 = w.r.bump(s.r.b + 1i64)\n    return v\n"),
    );
    acc(
        "b8r21_ref_field_method_disjoint_ref_arg_allowed",
        &mk("    let v: i64 = w.r.add_mut(&mut *w.s)\n    return v\n"),
    );
    // 拒：R2；X1；X2；B2
    rej(
        "b8r21_ref_field_method_orig_read_rejected",
        &mk("    let v: i64 = w.r.bump(p.b + 1i64)\n    return v\n"),
    );
    rej(
        "b8r21_ref_field_method_same_ref_arg_rejected",
        &mk("    let v: i64 = w.r.add_mut(&mut *w.r)\n    return v\n"),
    );
    rej(
        "b8r21_explicit_reborrow_orig_read_rejected",
        &mk("    let r: &mut P21 = &mut *w.r\n    let v: i64 = r.bump(p.b + 1i64)\n    return v\n"),
    );
    rej(
        "b8r21_box_field_borrow_compound_rejected",
        &format!("{st}fn main() i64 {{\n    let mut b: Box<P21> = box_new(P21(1i64, 2i64))\n    let q: &mut i64 = &mut b.a\n    let v: i64 = b.bump(*q + 1i64)\n    return v\n}}\n"),
    );
}

// ---------------------------------------------------------------- B8-R22：经 `&mut` 引用字段读后读根（R21 残留 S6；R11 边界 FP）
/// B8-R22（B8 第二十二轮；B8-R21 `0215873d` 代码；rustc 1.100.1 对照）：二元 lhs 经**结构体 `&mut` 引用字段**读
///（`w.r.b`；w: W{r:&mut Pair, s:&mut Pair}），rhs 读该字段借用的根（`p.b`）——Rust NLL：lhs 是 `w.r` 借用的最后
/// 使用（w 之后不再用）→ 求值 rhs 时 w.r 借 p 已结束 → 允；旧 R11 只剥离 `*h` 形式 → 拒（R21 残留 S6）：
/// - S6 `w.r.b + p.b`、S6d `w.r.b + q.b`（w.s 借用 q 未被使用 → NLL 已死；rustc 允）、S6e `w.r.b + w.r.b`、
///   S6b `w.r.b + w.s.b`、S7 `w.r.a + w.r.b`、S8 `w.r.a + w.s.b` 旧拒（FP；rustc 允）。
///
/// 修（`check.rs` R11 Binary）：lhs 经字段 `Deref`（首 Deref 前的字段段 = holder_path，如 `[Field r]`）；若存在
/// 事实 `holder==lhs.local && holder_path==prefix` → 取其为该字段借用；`w` 在 rhs/后续不再用（跳过 overflow_flag）
/// 时求值 rhs 前剥离：该 holder_path 的事实 + 若 rhs 不经 w 则 w 的**其它字段**事实（S6/S6d；w.s 未被使用已死）；
/// rhs 经 w（`w.s.b`/`w.r.a`）保留其它字段事实（S6b/S7）。
///
/// 保持拒（rustc 拒）：S6g `w.r.b+p.b; let y=w.s.b`（w 后续仍用 → 不剥离；E0503）；S6h `...; let y=w.r.a`；
/// R1 `p.b + w.r.b`（根在前）；R2 `w.r.b+q.b; let y=w.s.b`（q.b 读时 w.s 仍活）；`w.r.b + p.b; w.r.a`。
///
/// 已知残留（Rust 允、本实现仍拒；候选 R23+）：C1 `f(w.r.b, p.b)`（调用实参）、C2 `(w.r.b, p.b)`、C3 `[w.r.b, p.b]`
/// （聚合字段）——R8/R12 只处理 `*h` 形式；不以本轮通过。
///
/// 边界：仅 Binary lhs；仅字段 `&mut`/`&` 引用且 holder_path 命中；w 后续仍用保守不剥离；非经 w 的 rhs 才剥离其它字段；跨分支保守。
#[test]
fn ref_field_binary_rhs_root_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P22 {\n    a: i64,\n    b: i64\n}\nstruct W22 {\n    r: &mut P22,\n    s: &mut P22\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P22 = P22(1i64, 2i64)\n    let mut q: P22 = P22(3i64, 4i64)\n    let w: W22 = W22(&mut p, &mut q)\n{body}}}\n")
    };
    // 允：S6；S6d；S6e；S6b
    acc(
        "b8r22_ref_field_binary_root_rhs_allowed",
        &mk("    let x: i64 = w.r.b + p.b\n    return x\n"),
    );
    acc(
        "b8r22_ref_field_binary_other_root_rhs_allowed",
        &mk("    let x: i64 = w.r.b + q.b\n    return x\n"),
    );
    acc(
        "b8r22_ref_field_binary_same_ref_allowed",
        &mk("    let x: i64 = w.r.b + w.r.b\n    return x\n"),
    );
    acc(
        "b8r22_ref_field_binary_other_field_rhs_allowed",
        &mk("    let x: i64 = w.r.b + w.s.b\n    return x\n"),
    );
    // 拒：S6g；S6h；R1；R2
    rej(
        "b8r22_ref_field_binary_then_other_field_rejected",
        &mk("    let x: i64 = w.r.b + p.b\n    let y: i64 = w.s.b\n    return x + y\n"),
    );
    rej(
        "b8r22_ref_field_binary_then_same_field_rejected",
        &mk("    let x: i64 = w.r.b + p.b\n    let y: i64 = w.r.a\n    return x + y\n"),
    );
    rej(
        "b8r22_root_then_ref_field_binary_rejected",
        &mk("    let x: i64 = p.b + w.r.b\n    return x\n"),
    );
    rej(
        "b8r22_ref_field_binary_other_root_then_ref_rejected",
        &mk("    let x: i64 = w.r.b + q.b\n    let y: i64 = w.s.b\n    return x + y\n"),
    );
}

// ---------------------------------------------------------------- B8-R23：经 `&mut` 引用字段读在调用实参/聚合字段（R22 残留 C1–C3；R8/R12 边界 FP）
/// B8-R23（B8 第二十三轮；B8-R22 `0b2b508c` 代码；rustc 1.100.1 对照）：经 `&mut` 引用字段读（`w.r.b`）后读根
///（`p.b`）在**调用实参**/`Tuple`/`Array` 字段中——Rust NLL：该实参/字段是 `w.r` 借用最后使用（w 之后不再用）
/// → 后续实参/字段读 p.b 允；旧 R8 实参 / R12 聚合只剥离 `*h` 引用局部形式 → 拒（R22 残留 C1–C3）：
/// - C1 `f(w.r.b, p.b)`、C2 `(w.r.b, p.b)`、C3 `[w.r.b, p.b]`、C6 `f(w.r.b, q.b)`、C7 `f(w.r.b, w.s.b)`、
///   C10 `(w.r.b, w.s.b)` 旧拒（FP；rustc 允）。
///
/// 修（`check.rs`）：新增 `ref_field_strip_prefix`（引用局部 `*h` → 空前缀；字段 `&mut` 引用读 → 第一处 Deref 前
/// 字段段，holder_path 命中）；R8 实参逐参剥离、R12 聚合逐字段剥离扩展到字段引用读：该 arg/field 为 w.r 借用最后
/// 使用（w 在后续实参/字段/后续 stmt 不再用）→ 剥离该 holder_path 事实；后续实参/字段不经 w 时 w 其它字段借用
/// 一并剥离（C6/C7；w.s 未用已死）；后续经 w 保留（C10/C7）。
///
/// 保持拒（rustc 拒）：C8 `f(w.r.b,p.b); let y=w.s.b`（w 后续仍用；E0503）；C9 `f(p.b, w.r.b)`（根在前）；
/// C11 `(p.b, w.r.b)`；C12 `[w.r.b,p.b]; let y=w.s.b`；M1 `w.r.bump(p.b)`（方法接收者两阶段 w.r + 原地点读；
/// E0503）；M2 `w.r.bump(w.r.b+1)` 仍允（R21/R22 语义）。
///
/// 边界：仅 R8 实参/R12 聚合字段/R22 Binary；w 后续仍用保守不剥离；聚合 R12 重挂仅含引用聚合不变；跨分支保守。
#[test]
fn ref_field_read_in_call_and_aggregate_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P23 {\n    a: i64,\n    b: i64\n}\nimpl P23 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n}\nstruct W23 {\n    r: &mut P23,\n    s: &mut P23\n}\nfn f23(x: i64, y: i64) i64 {\n    return x + y\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P23 = P23(1i64, 2i64)\n    let mut q: P23 = P23(3i64, 4i64)\n    let w: W23 = W23(&mut p, &mut q)\n{body}}}\n")
    };
    // 允：C1；C2；C3；C10；C6
    acc(
        "b8r23_call_args_ref_field_then_root_allowed",
        &mk("    let z: i64 = f23(w.r.b, p.b)\n    return z\n"),
    );
    acc(
        "b8r23_tuple_ref_field_then_root_allowed",
        &mk("    let t: (i64, i64) = (w.r.b, p.b)\n    return t.0 + t.1\n"),
    );
    acc(
        "b8r23_array_ref_field_then_root_allowed",
        &mk("    let a: [i64; 2] = [w.r.b, p.b]\n    return a[0] + a[1]\n"),
    );
    acc(
        "b8r23_tuple_ref_field_then_other_field_allowed",
        &mk("    let t: (i64, i64) = (w.r.b, w.s.b)\n    return t.0 + t.1\n"),
    );
    acc(
        "b8r23_call_args_ref_field_then_other_root_allowed",
        &mk("    let z: i64 = f23(w.r.b, q.b)\n    return z\n"),
    );
    // 拒：C8；C9；C11；C12；M1
    rej(
        "b8r23_call_args_ref_field_then_other_field_rejected",
        &mk("    let z: i64 = f23(w.r.b, p.b)\n    let y: i64 = w.s.b\n    return z + y\n"),
    );
    rej(
        "b8r23_call_args_root_first_rejected",
        &mk("    let z: i64 = f23(p.b, w.r.b)\n    return z\n"),
    );
    rej(
        "b8r23_tuple_root_first_rejected",
        &mk("    let t: (i64, i64) = (p.b, w.r.b)\n    return t.0 + t.1\n"),
    );
    rej(
        "b8r23_array_ref_field_then_other_field_rejected",
        &mk("    let a: [i64; 2] = [w.r.b, p.b]\n    let y: i64 = w.s.b\n    return a[0] + a[1] + y\n"),
    );
    rej(
        "b8r23_method_arg_orig_read_rejected",
        &mk("    let z: i64 = w.r.bump(p.b)\n    return z\n"),
    );
}

// ---------------------------------------------------------------- B8-R24：Vec 元素里的 `&mut` 引用字段读后读根（R23 边界 FP；Vec 元素）
/// B8-R24（B8 第二十四轮；B8-R23 `57fa1a0d` 代码；rustc 1.100.1 对照）：Vec 元素聚合含 `&mut` 引用字段
///（`v: Vec<W>`；`W { r: &mut Pair, s: &mut Pair }`），经元素字段引用读（`v[0].r.b`）后读根（`p.b`/`q.b`）在
/// 二元/调用实参/聚合字段中——Rust NLL：`v[0]` 访问是 v 的最后使用（v 之后不再用）→ 元素内 &mut 借用按 NLL
/// 结束 → 后续读根允；旧 `ref_field_strip_prefix` 只认结构体字段前缀 `[Field r]`（W 直接持有）→ Vec 元素
///（`[Field ptr, Deref, Index, Field r, Deref]`；R5 元素事实 `holder==v, holder_path==[]`）不命中 → 拒：
/// - V1 `v[0].r.b + p.b`、V2 `v[0].r.b + q.b`、V6 `f(v[0].r.b, p.b)`、V7 `(v[0].r.b, p.b)`、
///   V18 `v[0].s.b + q.b`、Y1 `v[0].k + p.b`（普通字段读同 v 最后使用；Rust 允）旧拒（FP；rustc 允）。
///
/// 修（`check.rs`）：`ref_field_strip_prefix` 增 Vec 元素情形——首 Deref 前 `[Field "ptr"]` 且 local 为 Vec、
/// 存在事实 `holder==v && holder_path==[]` → 与 `*h` 同返回空前缀（剥 holder 全部事实）；R22 Binary 改调该 helper；
/// R8 Call/R12 Aggregate 共用同一 helper（R23）。
///
/// 保持拒（rustc 拒）：V4 `v[0].r.b+p.b; let y=v[0].s.b`（v 后续仍用；E0503）；V8 `p.b + v[0].r.b`（根在前）；
/// V10 `f(v[0].r.b,p.b); v[0].s.b`；V12 `f(p.b, v[0].r.b)`；Y6 `v[0].k+p.b; v[0].k`（v 后续仍用）；均保持拒。
///
/// **新 P0 候选（IR-78；R24 发现、未在本轮修复/未关闭）**：Vec 元素 `&mut` 引用字段**方法接收者**自动重借用
///（R21 lowering）事实根记录为容器 `v` 路径 `[Field ptr, Deref, Index, Field r, Deref]` 而非元素引用根 `p`：
/// `v[0].r.bump(p.b)`（X1）、`v[0].r.bump(q.b)`（X2）、`v[0].r.bump(p.a)`（X7）、`v[0].r.bump(v[0].r.b+1)`（X3）、
/// `v[0].r.add_mut(&mut *v[0].s)`（X4）、`v[0].r.add_mut(&mut p)`（X5）、`v[0].r.add_mut(&mut q)`（X6）Man 允
/// 而 rustc 拒（E0503/E0502/E0499）；X8（后续用 v）拒；根因 R21 lowering 只对结构体字段 W 解析到根 p，Vec 元素
/// 未解析；R21 前 `copy v[0].r` 会拒（FP），R21 自动重借用引入该 FN；**R21 已随 P31 复核通过，需 Lead/P32 处理**；
/// 候选 IR-78（P0）报 Lead 登记，不自行关闭、不在本轮测试中断言为允。
///
/// 边界：仅 Vec 元素字段引用读（含普通字段读）；w/v 后续仍用保守不剥离；根在前仍拒；**循环条件字段引用读后
/// 循环体读根（W1/W2/B4/D5；rustc 允）仍拒，残留候选 R25**；R21 Vec 元素接收者 FN 候选 IR-78；跨分支保守。
#[test]
fn vec_elem_ref_field_read_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P24 {\n    a: i64,\n    b: i64\n}\nstruct W24 {\n    r: &mut P24,\n    s: &mut P24,\n    k: i64\n}\nfn f24(x: i64, y: i64) i64 {\n    return x + y\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P24 = P24(1i64, 2i64)\n    let mut q: P24 = P24(3i64, 4i64)\n    let mut v: Vec<W24> = vec_new()\n    vec_push(v, W24(&mut p, &mut q, 7i64))\n{body}}}\n")
    };
    // 允：V1；V2；V6；V7；V18；Y1
    acc(
        "b8r24_vec_elem_ref_bin_root_allowed",
        &mk("    let x: i64 = v[0].r.b + p.b\n    return x\n"),
    );
    acc(
        "b8r24_vec_elem_ref_bin_other_root_allowed",
        &mk("    let x: i64 = v[0].r.b + q.b\n    return x\n"),
    );
    acc(
        "b8r24_vec_elem_ref_call_root_allowed",
        &mk("    let x: i64 = f24(v[0].r.b, p.b)\n    return x\n"),
    );
    acc(
        "b8r24_vec_elem_ref_tuple_root_allowed",
        &mk("    let t: (i64, i64) = (v[0].r.b, p.b)\n    return t.0 + t.1\n"),
    );
    acc(
        "b8r24_vec_elem_s_field_bin_root_allowed",
        &mk("    let x: i64 = v[0].s.b + q.b\n    return x\n"),
    );
    acc(
        "b8r24_vec_elem_plain_field_bin_root_allowed",
        &mk("    let x: i64 = v[0].k + p.b\n    return x\n"),
    );
    rej(
        "b8r24_vec_elem_ref_bin_then_v_used_rejected",
        &mk("    let x: i64 = v[0].r.b + p.b\n    let y: i64 = v[0].s.b\n    return x + y\n"),
    );
    rej(
        "b8r24_vec_elem_root_first_rejected",
        &mk("    let x: i64 = p.b + v[0].r.b\n    return x\n"),
    );
    rej(
        "b8r24_vec_elem_ref_call_then_v_used_rejected",
        &mk("    let x: i64 = f24(v[0].r.b, p.b)\n    let y: i64 = v[0].s.b\n    return x + y\n"),
    );
    rej(
        "b8r24_vec_elem_ref_call_root_first_rejected",
        &mk("    let x: i64 = f24(p.b, v[0].r.b)\n    return x\n"),
    );
    rej(
        "b8r24_vec_elem_plain_field_then_v_used_rejected",
        &mk("    let x: i64 = v[0].k + p.b\n    let y: i64 = v[0].k\n    return x + y\n"),
    );
}

// ---------------------------------------------------------------- B8-R25：IR-78 [P0] 保守收口（Vec 元素 `&mut` 引用字段接收者 + 实参）
/// B8-R25（B8 第二十五轮；B8-R24 `61d953a9` 代码；rustc 1.100.1 对照；**IR-78 [P0] 收口**）：
/// R21 lowering 对 **Vec 元素**里的 `&mut` 引用字段方法接收者（`v[0].r.bump(..)`；投影含 Vec 内部
/// `Field "ptr"`）自动重借用只把事实挂在容器 `v`（root=v 路径 `[ptr,Deref,Index,r,Deref]`），未解析
/// 到元素引用根 p/q → 有实参时实参读/借原根（X1–X7）漏检（rustc E0503/E0502/E0499；IR-78）：
/// - X1 `v[0].r.bump(p.b)`、X2 `...q.b`、X3 `...v[0].r.b+1`、X4 `v[0].r.add_mut(&mut *v[0].s)`、
///   X5 `...&mut p`、X6 `...&mut q`、X7 `...p.a`、X8（+ 后续 `v[0].s.b`）旧允（FN）；Z11 嵌套 `vv[0][0]` 同。
///
/// 修（`crates/l-mir/src/lower.rs` R21 自动重借用条件）：接收者投影含 `Field "ptr"`（Vec 元素）且方法
/// **有实参**（`!args.is_empty()`）→ **不自动重借用**，回落 `copy v[0].r` → `check_mut_ref_copy_out` 拒绝
///（消 FN；X1–X8/Z11 全部拒）。零实参 `v[0].r.bump0()` 仍自动重借用允许（无实参无根冲突；Z1/Z2/Z7/Z8/Z9/Z10
/// 与 rustc 一致）；结构体字段接收者 `w.r.bump(..)` 不受影响（Z5 允；Z6 `w.r.bump(p.b)` 仍拒）。
///
/// **保守代价（已知 FP；记录报告/P-248；待后续真正根解析）**：`v[0].r.bump(1)`（Z3）、`v[0].r.bump(z1)`
///（Z4）等**有实参但实参不涉元素根**的合法调用由旧 FP 变拒；后续修复方向：R21 自动重借用解析到元素引用根
/// p/q（r→p、s→q）并按 v 被借/根读判冲突，或对实参只含标量/无关局部时允许；本轮不以 FN 换 FP 之外的削弱。
/// 更正（D226/P32c/verify `06c64e2c`）：W1/W2/B4/D5 **不是 FP**——真实读（`let x = p.b`）rustc 报 E0503 拒，
/// 先前“rustc 允”源于 `let _ = p.b` 探针不构成读；Man 拒与 rustc 一致；R25 不改允（否则新 FN）；本轮只收口 IR-78。
/// 残留（R26→R28）：Vec 元素接收者 + 实参；**Z3/Z4（字面量/纯标量局部）R28 已允（rustc 允）**；根/字段/借用实参
///（X1–X7）仍保守拒；X3/X4（Vec 自读/借同元素）Rust E0502/E0499 非 FP（D231）；真正根解析/实参分析待后续。
///
/// 边界：仅 Vec 元素接收者（投影含 `Field "ptr"`）+ 有实参 → 保守拒；零实参/结构体字段接收者不变；跨分支保守。
#[test]
fn vec_elem_receiver_ir78_conservative() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") || err.contains("E-MOVE"),
            "[{name}] 应含 E-BORROW-CONFLICT/E-MOVE：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P25 {\n    a: i64,\n    b: i64\n}\nimpl P25 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn bump0(&mut self) i64 {\n        self.a += 1i64\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P25) i64 {\n        self.a += o.b\n        return self.a\n    }\n}\nstruct W25 {\n    r: &mut P25,\n    s: &mut P25\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P25 = P25(1i64, 2i64)\n    let mut q: P25 = P25(3i64, 4i64)\n    let mut v: Vec<W25> = vec_new()\n    vec_push(v, W25(&mut p, &mut q))\n{body}}}\n")
    };
    // 允：Z1；Z2；Z7；Z8；Z9；Z10；Z5（结构体接收者）
    acc(
        "b8r25_zero_arg_vec_recv_allowed",
        &mk("    let z: i64 = v[0].r.bump0()\n    return z\n"),
    );
    acc(
        "b8r25_zero_arg_vec_recv_then_root_allowed",
        &mk("    let z: i64 = v[0].r.bump0()\n    let y: i64 = p.b\n    return z + y\n"),
    );
    acc(
        "b8r25_zero_arg_vec_recv_then_other_field_allowed",
        &mk("    let z: i64 = v[0].r.bump0()\n    let y: i64 = v[0].s.b\n    return z + y\n"),
    );
    acc(
        "b8r25_zero_arg_vec_recv_then_write_root_allowed",
        &mk("    let z: i64 = v[0].r.bump0()\n    p.b = 5i64\n    return z + p.b\n"),
    );
    acc(
        "b8r25_zero_arg_vec_recv_bin_root_allowed",
        &mk("    let z: i64 = v[0].r.bump0() + p.b\n    return z\n"),
    );
    acc(
        "b8r25_zero_arg_vec_recv_bin_other_root_allowed",
        &mk("    let z: i64 = v[0].r.bump0() + q.b\n    return z\n"),
    );
    acc(
        "b8r25_struct_recv_arg_allowed",
        &mk(
            "    let w: W25 = W25(&mut p, &mut q)\n    let z: i64 = w.r.bump(1i64)\n    return z\n",
        ),
    );
    // 拒：IR-78 X1–X8；嵌套 Z11；结构体根实参 Z6（Z3/Z4 于 R28 改允，见下）
    rej(
        "b8r25_x1_vec_recv_root_arg_rejected",
        &mk("    let z: i64 = v[0].r.bump(p.b)\n    return z\n"),
    );
    rej(
        "b8r25_x2_vec_recv_other_root_arg_rejected",
        &mk("    let z: i64 = v[0].r.bump(q.b)\n    return z\n"),
    );
    rej(
        "b8r25_x3_vec_recv_self_read_arg_rejected",
        &mk("    let z: i64 = v[0].r.bump(v[0].r.b + 1i64)\n    return z\n"),
    );
    rej(
        "b8r25_x4_vec_recv_mut_s_same_rejected",
        &mk("    let z: i64 = v[0].r.add_mut(&mut *v[0].s)\n    return z\n"),
    );
    rej(
        "b8r25_x5_vec_recv_mut_root_rejected",
        &mk("    let z: i64 = v[0].r.add_mut(&mut p)\n    return z\n"),
    );
    rej(
        "b8r25_x6_vec_recv_mut_q_rejected",
        &mk("    let z: i64 = v[0].r.add_mut(&mut q)\n    return z\n"),
    );
    rej(
        "b8r25_x7_vec_recv_arg_read_root_rejected",
        &mk("    let z: i64 = v[0].r.bump(p.a)\n    return z\n"),
    );
    rej(
        "b8r25_x8_vec_recv_then_other_field_rejected",
        &mk("    let z: i64 = v[0].r.bump(p.b)\n    let y: i64 = v[0].s.b\n    return z + y\n"),
    );
    rej("b8r25_z11_nested_vec_recv_arg_rejected", &mk("    let mut vv: Vec<Vec<W25>> = vec_new()\n    let mut v2: Vec<W25> = vec_new()\n    vec_push(v2, W25(&mut p, &mut q))\n    vec_push(vv, v2)\n    let z: i64 = vv[0][0].r.bump(p.b)\n    return z\n"));
    // B8-R28：Z3/Z4（Vec 接收者 + 字面量/纯标量局部实参；实参不涉根）→ 允（rustc 允；R25 保守 FP 已修）
    acc(
        "b8r25_z3_literal_arg_allowed_r28",
        &mk("    let z: i64 = v[0].r.bump(1i64)\n    return z\n"),
    );
    acc(
        "b8r25_z4_unrelated_arg_allowed_r28",
        &mk("    let mut z1: i64 = 7i64\n    let z: i64 = v[0].r.bump(z1)\n    return z\n"),
    );
    rej(
        "b8r25_z6_struct_recv_root_arg_rejected",
        &mk("    let w: W25 = W25(&mut p, &mut q)\n    let z: i64 = w.r.bump(p.b)\n    return z\n"),
    );
}

// ---------------------------------------------------------------- B8-R26：数组元素里的 `&mut` 引用字段读后读根（A1–A4 边界 FP）+ 数组元素接收者 IR-79 候选保守收口
/// B8-R26（B8 第二十六轮；B8-R25 `bfc b0c29` 代码；rustc 1.100.1 对照）：`a: [W; 1]` 数组元素聚合含 `&mut`
/// 引用字段，经元素字段引用读（`a[0].r.b`）后读根（`p.b`/`q.b`）在二元/调用/聚合中——Rust NLL：`a[0]` 是 a 的
/// 最后使用 → 元素内借用结束 → 后续读根允；旧 `ref_field_strip_prefix` 只认结构体字段/Vec 元素（`Field "ptr"`），
/// 数组事实 `holder_path==[Field "#0", Field r]` 与投影 `[Index(0), Field r, Deref, ...]` 不命中 → 拒：
/// - A1 `a[0].r.b + p.b`、A2 `+ q.b`、A3 `f(a[0].r.b,p.b)`、A4 `(a[0].r.b,p.b)` 旧拒（FP；rustc 允）。
///
/// 修（`check.rs` `ref_field_strip_prefix`）：前缀构建把**常量** Index 归一为 `Field("#i")`（与 R6 数组元素事实
/// 一致；动态下标保留 Index 保守）；精确 holder_path 命中 → 返该前缀；数组**普通字段**读（`a[0].k + p.b`）无精确
/// 命中时，若存在元素事实 holder_path 以元素前缀（`[Field "#0"]`）开头 → 返空前缀（与 Vec 普通字段 Y1 同：
/// a 最后使用且 rhs 不经 a → 该 holder 借用已死）。R22 Binary / R8 Call / R12 Aggregate 共用 helper（R23）。
///
/// 保持拒（rustc 拒）：A8 `a[0].r.b; p.b; a[0].s.b`；A9 `p.b + a[0].r.b`（根在前）；A11 while 体真实读 p.b
/// （D226：真实读 rustc E0503；`let _` 假读不算）；A5/A6/A7/A10 允（a 最后使用/条件；rustc 允）。
///
/// **新 P0 候选 IR-79（B8-R26 发现；同类 R21 数组元素接收者 FN；R26 已保守收口，报 Lead 登记/复核）**：
/// 数组元素 `&mut` 引用字段方法接收者（`a[0].r.bump(..)`；R25 仅覆盖 Vec 的 `Field "ptr"`，数组 `Index` 未覆盖）
/// 有实参时 R21–R25 Man 允而 rustc 拒：X1 `a[0].r.bump(p.b)`、X2 `...q.b`、X5 `a[0].r.add_mut(&mut p)`、
/// X6 `...&mut q`、X7 `...p.a`（E0503/E0499）；X3 `v[0]`/`a[0]` 自读、X4 `add_mut(&mut *a[0].s)` rustc 允。
/// 修（`lower.rs` R21 条件）：R25 的 Vec 条件扩展为「接收者路径含 `Index`（Vec 或数组元素）」+ 有实参 →
/// 保守不自动重借用 → 拒（X1/X2/X5/X6/X7 拒；X3/X4 与 Z3/Z4 同成保守 FP；零实参仍允 Z1/Z2）；结构体字段
/// 接收者（无 Index：`w.r.bump`）保持 R21。**Z3/Z4（Vec/数组接收者 + 字面量/无关标量实参；rustc 允）仍为
/// 保守 FP（R27 候选；真正根解析/实参分析）**。
///
/// 边界：仅数组元素字段引用读 + 普通字段读（常量下标）；动态下标保守不匹配；a 后续仍用不剥离；根在前仍拒；
/// Vec/结构体接收者语义保持（R24/R25 回归）；跨分支保守。
#[test]
fn array_ref_field_read_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P26 {\n    a: i64,\n    b: i64\n}\nstruct W26 {\n    r: &mut P26,\n    s: &mut P26,\n    k: i64\n}\nfn f26(x: i64, y: i64) i64 {\n    return x + y\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P26 = P26(1i64, 2i64)\n    let mut q: P26 = P26(3i64, 4i64)\n    let a: [W26; 1] = [W26(&mut p, &mut q, 7i64)]\n{body}}}\n")
    };
    // 允：A1；A2；A3；A4；A5；A6；A7；A10
    acc(
        "b8r26_array_ref_bin_root_allowed",
        &mk("    let x: i64 = a[0].r.b + p.b\n    return x\n"),
    );
    acc(
        "b8r26_array_ref_bin_other_root_allowed",
        &mk("    let x: i64 = a[0].r.b + q.b\n    return x\n"),
    );
    acc(
        "b8r26_array_ref_call_root_allowed",
        &mk("    let x: i64 = f26(a[0].r.b, p.b)\n    return x\n"),
    );
    acc(
        "b8r26_array_ref_tuple_root_allowed",
        &mk("    let t: (i64, i64) = (a[0].r.b, p.b)\n    return t.0 + t.1\n"),
    );
    acc(
        "b8r26_array_ref_then_root_allowed",
        &mk("    let x: i64 = a[0].r.b\n    let y: i64 = p.b\n    return x + y\n"),
    );
    acc(
        "b8r26_array_ref_alone_allowed",
        &mk("    let x: i64 = a[0].r.b\n    return x\n"),
    );
    acc(
        "b8r26_array_two_reads_allowed",
        &mk("    let x: i64 = a[0].r.b\n    let y: i64 = a[0].s.b\n    return x + y\n"),
    );
    acc(
        "b8r26_array_cond_branch_root_allowed",
        &mk("    if a[0].r.b > 0i64 {\n        return p.b\n    }\n    return 0\n"),
    );
    acc(
        "b8r26_array_plain_field_bin_root_allowed",
        &mk("    let x: i64 = a[0].k + p.b\n    return x\n"),
    );
    rej("b8r26_array_read_root_read_rejected", &mk("    let x: i64 = a[0].r.b\n    let y: i64 = p.b\n    let z: i64 = a[0].s.b\n    return x + y + z\n"));
    rej(
        "b8r26_array_root_first_rejected",
        &mk("    let x: i64 = p.b + a[0].r.b\n    return x\n"),
    );
    rej("b8r26_array_while_body_root_rejected", &mk("    let mut i: i64 = 0i64\n    while a[0].r.b > 0i64 && i < 1i64 {\n        let x: i64 = p.b\n        i += 1i64\n    }\n    return i\n"));
}
/// B8-R26（**新 P0 候选 IR-79** 保守收口）：数组元素 `&mut` 引用字段方法接收者（`a[0].r.bump(..)`）+ 实参——
///
/// R25 的保守条件只覆盖 Vec 的 `Field "ptr"`，数组 `a[0]`（`Index` 投影）未覆盖 → R21–R25 有实参时 Man 允而
/// rustc 拒：X1 `a[0].r.bump(p.b)`、X2 `...q.b`、X5 `a[0].r.add_mut(&mut p)`、X6 `...&mut q`、X7 `...p.a`
/// （E0503/E0499）；修：`lower.rs` R21 条件扩展为「接收者路径含 `Index`（Vec/数组元素）」+ 有实参 → 不自动
/// 重借用 → 拒（X1/X2/X5/X6/X7 拒）；**Z3/Z4（字面量/纯标量局部实参）R28 已允**；**array X3/X4（rustc 允）仍为
/// 保守 FP（R29+）**；零实参 `a[0].r.bump0()` 仍允（Z1/Z2；rustc 允）；结构体字段接收者
/// `w.r.bump(..)` 保持 R21（w 允 / 根实参拒）；嵌套 `vv[0][0]`/`o.arr[0]` 亦覆盖。
#[test]
fn array_elem_receiver_ir79_conservative() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") || err.contains("E-MOVE"),
            "[{name}] 应含 E-BORROW-CONFLICT/E-MOVE：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P26 {\n    a: i64,\n    b: i64\n}\nimpl P26 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn bump0(&mut self) i64 {\n        self.a += 1i64\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P26) i64 {\n        self.a += o.b\n        return self.a\n    }\n}\nstruct W26 {\n    r: &mut P26,\n    s: &mut P26\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P26 = P26(1i64, 2i64)\n    let mut q: P26 = P26(3i64, 4i64)\n    let a: [W26; 1] = [W26(&mut p, &mut q)]\n{body}}}\n")
    };
    acc(
        "b8r26_array_zero_arg_allowed",
        &mk("    let z: i64 = a[0].r.bump0()\n    return z\n"),
    );
    acc(
        "b8r26_array_zero_arg_then_root_allowed",
        &mk("    let z: i64 = a[0].r.bump0()\n    let y: i64 = p.b\n    return z + y\n"),
    );
    acc(
        "b8r26_struct_recv_arg_allowed",
        &mk(
            "    let w: W26 = W26(&mut p, &mut q)\n    let z: i64 = w.r.bump(1i64)\n    return z\n",
        ),
    );
    rej(
        "b8r26_ir79_x1_array_recv_root_rejected",
        &mk("    let z: i64 = a[0].r.bump(p.b)\n    return z\n"),
    );
    rej(
        "b8r26_ir79_x2_array_recv_q_rejected",
        &mk("    let z: i64 = a[0].r.bump(q.b)\n    return z\n"),
    );
    // B9-R7：array X3/X4（同元素自读/借不同字段；rustc 允）由保守 FP 改为允许。
    acc(
        "b9r7_array_elem_self_read_allowed",
        &mk("    let z: i64 = a[0].r.bump(a[0].r.b + 1i64)\n    return z\n"),
    );
    acc(
        "b9r7_array_elem_mut_other_field_allowed",
        &mk("    let z: i64 = a[0].r.add_mut(&mut *a[0].s)\n    return z\n"),
    );
    rej(
        "b8r26_ir79_x5_array_recv_mut_root_rejected",
        &mk("    let z: i64 = a[0].r.add_mut(&mut p)\n    return z\n"),
    );
    rej(
        "b8r26_ir79_x6_array_recv_mut_q_rejected",
        &mk("    let z: i64 = a[0].r.add_mut(&mut q)\n    return z\n"),
    );
    rej(
        "b8r26_ir79_x7_array_recv_arg_read_rejected",
        &mk("    let z: i64 = a[0].r.bump(p.a)\n    return z\n"),
    );
    // B8-R28：array Z3/Z4（字面量/纯标量局部实参；不涉根）→ 允（rustc 允；R26 保守 FP 已修）
    acc(
        "b8r26_ir79_z3_array_literal_allowed_r28",
        &mk("    let z: i64 = a[0].r.bump(1i64)\n    return z\n"),
    );
    acc(
        "b8r26_ir79_z4_array_unrelated_arg_allowed_r28",
        &mk("    let mut k2: i64 = 7i64\n    let z: i64 = a[0].r.bump(k2)\n    return z\n"),
    );
    rej(
        "b8r26_struct_recv_root_arg_rejected",
        &mk("    let w: W26 = W26(&mut p, &mut q)\n    let z: i64 = w.r.bump(p.b)\n    return z\n"),
    );
}

// ---------------------------------------------------------------- B8-R27：结构体/元组字段里的 Vec 元素 `&mut` 引用字段读后读根（R26 边界 FP）
/// B8-R27（B8 第二十七轮；B8-R26 `31282152` 代码；rustc 1.100.1 对照）：Vec 元素聚合含 `&mut` 引用字段，
/// 但 Vec 位于**结构体/元组字段**（`o.v[0]`/`t.0.v[0]`/`o.inner.v[0]`；投影 `[Field v, Field ptr, Deref,
/// Index, Field r, Deref, ...]`），经元素字段引用读后读根（`p.b`/`q.b`）在二元/调用/聚合——Rust NLL：`o.v[0]`
/// 是 o 最后使用 → 元素内借用结束 → 后续读根允；R26 helper 的 Vec 情形只认裸 Vec 前缀 `[Field "ptr"]`（或
/// Vec local），结构体前缀 `[Field v, Field ptr]` 不命中 → 拒：
/// - P1 `o.v[0].r.b + p.b`、P2 `+ q.b`、P3 `f(o.v[0].r.b,p.b)`、P4 `(o.v[0].r.b,p.b)`、P6 普通字段
///   `o.v[0].k + p.b`、P8 元组字段 `t.0.v[0].r.b + p.b`、P9 嵌套 `o.inner.v[0].r.b + p.b` 旧拒（FP；rustc 允）。
///
/// 修（`check.rs` `ref_field_strip_prefix`）：Vec 情形由「裸 Vec 前缀 `[Field "ptr"]`」扩展为「前缀以
/// `Field "ptr"` 结尾且存在事实 holder==local、holder_path==[]」→ 返空前缀（剥 holder 全部事实；与裸 Vec
/// 同：o 最后使用且 rhs 不经 o）；R22 Binary/R8 Call/R12 Aggregate 共用 helper。
///
/// 保持拒（rustc 拒）：P5 `o.v[0].r.b+p.b; let y=o.v[0].s.b`（o 后续仍用；E0503）；P7 `p.b + o.v[0].r.b`
/// （根在前）；静态数组 O2/O3/O4 保持；Vec 裸 R1–R10 / 数组 A1–A11 / 结构体 W 保持（回归）。
///
/// 边界：仅 Vec 元素读（含结构体/元组/嵌套字段）；o 后续仍用不剥离；根在前仍拒；动态下标保守；跨分支保守；
/// Z3/Z4 于 R28 已允（rustc 允）；**array X3/X4 保守 FP 仍待 R29+**；**Vec X3/X4 非 FP（Rust E0502/E0499；D231）**；IR-78/IR-79 不重开。
#[test]
fn struct_field_vec_ref_field_read_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P27 {\n    a: i64,\n    b: i64\n}\nstruct W27 {\n    r: &mut P27,\n    s: &mut P27,\n    k: i64\n}\nstruct OV27 {\n    v: Vec<W27>,\n    k: i64\n}\nstruct OI27 {\n    inner: OV27,\n    k: i64\n}\nfn f27(x: i64, y: i64) i64 {\n    return x + y\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P27 = P27(1i64, 2i64)\n    let mut q: P27 = P27(3i64, 4i64)\n    let mut o: OV27 = OV27(vec_new(), 5i64)\n    vec_push(o.v, W27(&mut p, &mut q, 7i64))\n{body}}}\n")
    };
    // 允：P1；P2；P3；P4；P6；P8；P9
    acc(
        "b8r27_struct_vec_bin_root_allowed",
        &mk("    let x: i64 = o.v[0].r.b + p.b\n    return x\n"),
    );
    acc(
        "b8r27_struct_vec_bin_other_root_allowed",
        &mk("    let x: i64 = o.v[0].r.b + q.b\n    return x\n"),
    );
    acc(
        "b8r27_struct_vec_call_root_allowed",
        &mk("    let x: i64 = f27(o.v[0].r.b, p.b)\n    return x\n"),
    );
    acc(
        "b8r27_struct_vec_tuple_root_allowed",
        &mk("    let t: (i64, i64) = (o.v[0].r.b, p.b)\n    return t.0 + t.1\n"),
    );
    acc(
        "b8r27_struct_vec_plain_field_root_allowed",
        &mk("    let x: i64 = o.v[0].k + p.b\n    return x\n"),
    );
    acc(
        "b8r27_tuple_vec_bin_root_allowed",
        &mk("    let t: (OV27, i64) = (o, 5i64)\n    let x: i64 = t.0.v[0].r.b + p.b\n    return x\n"),
    );
    acc(
        "b8r27_nested_struct_vec_bin_root_allowed",
        &mk("    let oi: OI27 = OI27(o, 9i64)\n    let x: i64 = oi.inner.v[0].r.b + p.b\n    return x\n"),
    );
    rej(
        "b8r27_struct_vec_bin_then_o_used_rejected",
        &mk("    let x: i64 = o.v[0].r.b + p.b\n    let y: i64 = o.v[0].s.b\n    return x + y\n"),
    );
    rej(
        "b8r27_struct_vec_root_first_rejected",
        &mk("    let x: i64 = p.b + o.v[0].r.b\n    return x\n"),
    );
}

// ---------------------------------------------------------------- B8-R28：元素接收者 + 纯标量/字面量实参（Z3/Z4 FP 收口；Vec/数组 X3/X4 区分）
/// B8-R28（B8 第二十八轮；B8-R27 `eae13d3c` 代码；rustc 1.100.1 对照；**D231 X3/X4 区分**）：Vec/数组元素
/// `&mut` 引用字段方法接收者带实参时，R25/R26 保守一律拒（消 IR-78/IR-79 FN）；但**实参为纯标量字面量/
/// 常量/标量局部**（Int/Float/Bool/Char；不含字段读/二元/借用/引用局部）时实参不涉任何根借用 → 自动重借用
/// 安全（rustc 允）：Z3 `v[0].r.bump(1)`、Z4 `v[0].r.bump(z1)`、`v[0].r.bump(C1)`、`v[0].r.add(1,2)`；
/// 数组 Z3 `a[0].r.bump(1)`、Z4 `a[0].r.bump(k2)`；标量后读 v/根/写根（VZ5/VZ6/VZ7、AZ3）允。
/// 修（`crates/l-mir/src/lower.rs` R21）：元素接收者（路径含 Index）+ 实参时，若**全部实参**为标量字面量/
/// 常量/标量局部 → 自动重借用（允）；否则（Field/Binary/Unary/引用局部）仍保守不自动重借用 → 拒。
/// 保持拒（rustc 拒 / 非 FP）：X1 `v[0].r.bump(p.b)`、X2 `...q.b`、X5 `add_mut(&mut p)`、X6 `...&mut q`、
/// X7 `...p.a`（E0503/E0499）；**Vec X3 `v[0].r.bump(v[0].r.b+1)`（E0502）、Vec X4 `v[0].r.add_mut(&mut *v[0].s)`
/// （E0499）非 FP（D231：Man 拒与 rustc 一致）**；array X1/X2/X5/X6/X7 同拒。
/// 仍为保守 FP（R29+）：**array X3 `a[0].r.bump(a[0].r.b+1)`、array X4 `a[0].r.add_mut(&mut *a[0].s)`**
/// （rustc 允、Man 拒；自读/借同元素；真正根解析/实参分析待后续）。
/// 边界：仅纯标量字面量/常量/标量局部实参放行；其余实参保守拒；零实参允；结构体接收者不变；嵌套同；
/// 跨分支保守；IR-78/IR-79 保持 CLOSED_BY_REVIEW（不重开）；Vec X3/X4 非 FP（D231）。
#[test]
fn elem_receiver_scalar_args_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT") || err.contains("E-MOVE"),
            "[{name}] 应含 E-BORROW-CONFLICT/E-MOVE：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "const C28: i64 = 3i64\nstruct P28 {\n    a: i64,\n    b: i64\n}\nimpl P28 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn add(&mut self, x: i64, y: i64) i64 {\n        self.a += x + y\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P28) i64 {\n        self.a += o.b\n        return self.a\n    }\n}\nstruct W28 {\n    r: &mut P28,\n    s: &mut P28\n}\n";
    let mkv = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P28 = P28(1i64, 2i64)\n    let mut q: P28 = P28(3i64, 4i64)\n    let mut v: Vec<W28> = vec_new()\n    vec_push(v, W28(&mut p, &mut q))\n{body}}}\n")
    };
    let mka = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P28 = P28(1i64, 2i64)\n    let mut q: P28 = P28(3i64, 4i64)\n    let a: [W28; 1] = [W28(&mut p, &mut q)]\n{body}}}\n")
    };
    acc(
        "b8r28_vec_literal_arg_allowed",
        &mkv("    let z: i64 = v[0].r.bump(1i64)\n    return z\n"),
    );
    acc(
        "b8r28_vec_scalar_local_arg_allowed",
        &mkv("    let mut z1: i64 = 7i64\n    let z: i64 = v[0].r.bump(z1)\n    return z\n"),
    );
    acc(
        "b8r28_vec_const_arg_allowed",
        &mkv("    let z: i64 = v[0].r.bump(C28)\n    return z\n"),
    );
    acc(
        "b8r28_vec_two_scalar_args_allowed",
        &mkv("    let z: i64 = v[0].r.add(1i64, 2i64)\n    return z\n"),
    );
    acc(
        "b8r28_vec_scalar_arg_then_v_allowed",
        &mkv("    let z: i64 = v[0].r.bump(1i64)\n    let y: i64 = v[0].s.b\n    return z + y\n"),
    );
    acc(
        "b8r28_vec_scalar_arg_then_root_allowed",
        &mkv("    let z: i64 = v[0].r.bump(1i64)\n    let y: i64 = p.b\n    return z + y\n"),
    );
    acc(
        "b8r28_vec_scalar_arg_then_write_root_allowed",
        &mkv("    let z: i64 = v[0].r.bump(1i64)\n    p.b = 5i64\n    return z + p.b\n"),
    );
    acc(
        "b8r28_array_literal_arg_allowed",
        &mka("    let z: i64 = a[0].r.bump(1i64)\n    return z\n"),
    );
    acc(
        "b8r28_array_scalar_local_arg_allowed",
        &mka("    let mut k2: i64 = 7i64\n    let z: i64 = a[0].r.bump(k2)\n    return z\n"),
    );
    acc(
        "b8r28_array_scalar_arg_then_root_allowed",
        &mka("    let z: i64 = a[0].r.bump(1i64)\n    let y: i64 = p.b\n    return z + y\n"),
    );
    rej(
        "b8r28_vec_root_arg_rejected",
        &mkv("    let z: i64 = v[0].r.bump(p.b)\n    return z\n"),
    );
    rej(
        "b8r28_vec_other_root_arg_rejected",
        &mkv("    let z: i64 = v[0].r.bump(q.b)\n    return z\n"),
    );
    rej(
        "b8r28_vec_mut_root_arg_rejected",
        &mkv("    let z: i64 = v[0].r.add_mut(&mut p)\n    return z\n"),
    );
    rej(
        "b8r28_vec_mut_q_arg_rejected",
        &mkv("    let z: i64 = v[0].r.add_mut(&mut q)\n    return z\n"),
    );
    rej(
        "b8r28_vec_arg_read_root_rejected",
        &mkv("    let z: i64 = v[0].r.bump(p.a)\n    return z\n"),
    );
    rej(
        "b8r28_vec_x3_self_read_rejected_nonfp",
        &mkv("    let z: i64 = v[0].r.bump(v[0].r.b + 1i64)\n    return z\n"),
    );
    rej(
        "b8r28_vec_x4_mut_s_rejected_nonfp",
        &mkv("    let z: i64 = v[0].r.add_mut(&mut *v[0].s)\n    return z\n"),
    );
    rej(
        "b8r28_array_root_arg_rejected",
        &mka("    let z: i64 = a[0].r.bump(p.b)\n    return z\n"),
    );
    rej(
        "b8r28_array_mut_root_arg_rejected",
        &mka("    let z: i64 = a[0].r.add_mut(&mut p)\n    return z\n"),
    );
    // B9-R7：array X3/X4 改为允许（同元素自读/借不同字段；rustc 允）。
    acc(
        "b9r7_array_self_read_allowed_r28",
        &mka("    let z: i64 = a[0].r.bump(a[0].r.b + 1i64)\n    return z\n"),
    );
    acc(
        "b9r7_array_mut_other_field_allowed_r28",
        &mka("    let z: i64 = a[0].r.add_mut(&mut *a[0].s)\n    return z\n"),
    );
}

// ---------------------------------------------------------------- B8-R29：重借用局部 `r = &mut *w.r` 后二元/调用/聚合读根（R28 边界 FP）
/// B8-R29（B8 第二十九轮；B8-R28 `298aac98` 代码；rustc 1.100.1 对照）：重借用局部 `r = &mut *w.r`（r 事实
/// ancestors 含 w）后，二元 `r.b + p.b` / 调用 `f(r.b, p.b)` / 聚合 `(r.b, p.b)`——`r.b` 是 r 的最后使用（w 之后
/// 不再用）→ 求值 rhs/后续字段时 r 与其祖先 w 的同根借用均已结束 → 读根允；旧剥离只删 holder==r 事实，祖先 w
/// 的 root p 事实仍在（r 事实祖先链保留 w 事实）→ 拒：R1 `let r=&mut *w.r; r.b + p.b`、R5 `f(r.b,p.b)`、
/// R6 `(r.b,p.b)`、Q7 `let r=&mut *v[0].r; r.b + p.b`（Vec 元素重借用）旧拒（FP；rustc 允）。
/// 修（`check.rs`）：新增 `holder_used_in_ops_or_later`（剩余操作数 + 后续 stmt；跳过 overflow）；R22 Binary /
/// R8 Call / R12 Aggregate 在剥离 holder==h 事实时，收集被剥事实的祖先 `ancestors` 与根，若祖先持有者在剩余
/// 操作数/后续 stmt 不再用 → 一并剥离该祖先持有的同根事实（`w` 的 root p）→ 允。
/// 保持拒（rustc 拒）：R2 `...; let y=w.s.b`（w 后续仍用）、R3 `...; let y=w.r.a`、R4 `...; let y=r.a`（r 后续
/// 仍用）、R7 `p.b + r.b`（根在前）；均保持拒（E0503）。
/// 边界：仅重借用局部祖先同根事实随最后使用剥离；祖先后续仍用/根在前仍拒；跨分支保守；Z3/Z4 已 R28 允；
/// array X3/X4 仍 FP（R29+ 未修）；Vec X3/X4 非 FP（D231）；IR-78/IR-79 CLOSED_BY_REVIEW（不重开）。
#[test]
fn reborrow_local_ancestor_strip_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P29 {\n    a: i64,\n    b: i64\n}\nstruct W29 {\n    r: &mut P29,\n    s: &mut P29\n}\nfn f29(x: i64, y: i64) i64 {\n    return x + y\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P29 = P29(1i64, 2i64)\n    let mut q: P29 = P29(3i64, 4i64)\n    let w: W29 = W29(&mut p, &mut q)\n{body}}}\n")
    };
    let mkv = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P29 = P29(1i64, 2i64)\n    let mut q: P29 = P29(3i64, 4i64)\n    let mut v: Vec<W29> = vec_new()\n    vec_push(v, W29(&mut p, &mut q))\n{body}}}\n")
    };
    // 允：R1；R5；R6；Q7
    acc(
        "b8r29_reborrow_local_bin_root_allowed",
        &mk("    let r: &mut P29 = &mut *w.r\n    let x: i64 = r.b + p.b\n    return x\n"),
    );
    acc(
        "b8r29_reborrow_local_call_root_allowed",
        &mk("    let r: &mut P29 = &mut *w.r\n    let x: i64 = f29(r.b, p.b)\n    return x\n"),
    );
    acc("b8r29_reborrow_local_tuple_root_allowed", &mk("    let r: &mut P29 = &mut *w.r\n    let t: (i64, i64) = (r.b, p.b)\n    return t.0 + t.1\n"));
    acc(
        "b8r29_vec_reborrow_local_bin_root_allowed",
        &mkv("    let r: &mut P29 = &mut *v[0].r\n    let x: i64 = r.b + p.b\n    return x\n"),
    );
    // 拒：R2；R3；R4；R7
    rej("b8r29_then_w_used_rejected", &mk("    let r: &mut P29 = &mut *w.r\n    let x: i64 = r.b + p.b\n    let y: i64 = w.s.b\n    return x + y\n"));
    rej("b8r29_then_w_r_used_rejected", &mk("    let r: &mut P29 = &mut *w.r\n    let x: i64 = r.b + p.b\n    let y: i64 = w.r.a\n    return x + y\n"));
    rej("b8r29_then_r_used_rejected", &mk("    let r: &mut P29 = &mut *w.r\n    let x: i64 = r.b + p.b\n    let y: i64 = r.a\n    return x + y\n"));
    rej(
        "b8r29_root_first_rejected",
        &mk("    let r: &mut P29 = &mut *w.r\n    let x: i64 = p.b + r.b\n    return x\n"),
    );
}

// ---------------------------------------------------------------- B9-R1：重借用局部跨根祖先事实（R29 边界 FP 修复；array X3/X4 仍 FP）
/// B9-R1（B9 第一轮；基线 B8 R29 `00fd1cdf`；rustc 1.100.1 对照）：`let r = &mut *w.r`（r 事实 ancestors 含 w）
/// 后，二元 `r.b + q.b` / 调用 `f(r.b, q.b)` / 聚合 `(r.b, q.b)`——r.b 最后使用（w 之后不再用）→ r 与其祖先 w
/// 的全部同根/其它根借用均结束 → 读另一根 q 允（rustc 允）；R29 剥离祖先事实时只剥**与 r 同根**（p）的 w 事实，
/// w 的 root q 事实（w.s）仍在 → 拒：S4 `r.b+q.b`、S5 `f(r.b,q.b)`、S6 `(r.b,q.b)` 旧拒（FP）；S8 `r=&mut *a[0].r;
/// r.b+p.b`/S9 `f(r.b,p.b)`（数组元素重借用）已允（保持）。
/// 修（`check.rs` R22/R8/R12）：祖先 a 不再用时剥离其**全部**根事实（`holder==a`；不再限同根）→ S4/S5/S6 允；
/// w 后续仍用（T1 `...; w.s.b`、T2 `...; w.r.a`、T4/T5 后 `w.s.b`）→ 保留 → 仍拒（E0503）；根在前 T3 `q.b+r.b` 拒。
/// 边界：仅重借用局部祖先同持有者事实随最后使用剥离；w 后续仍用/根在前仍拒；S7 嵌套重借用 `r2=&mut *r; r2.b+p.b`
/// 仍 FP→B9-R2+；array X3/X4 仍 FP；Vec X3/X4 非 FP；Z3/Z4 已允；IR-78/IR-79 CLOSED_BY_REVIEW（不重开）。
#[test]
fn reborrow_local_other_root_ancestor_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P91 {\n    a: i64,\n    b: i64\n}\nstruct W91 {\n    r: &mut P91,\n    s: &mut P91\n}\nfn f91(x: i64, y: i64) i64 {\n    return x + y\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P91 = P91(1i64, 2i64)\n    let mut q: P91 = P91(3i64, 4i64)\n    let w: W91 = W91(&mut p, &mut q)\n{body}}}\n")
    };
    let mka = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P91 = P91(1i64, 2i64)\n    let mut q: P91 = P91(3i64, 4i64)\n    let a: [W91; 1] = [W91(&mut p, &mut q)]\n{body}}}\n")
    };
    // 允：S4；S5；S6；S8；S9
    acc(
        "b9r1_reborrow_other_root_bin_allowed",
        &mk("    let r: &mut P91 = &mut *w.r\n    let x: i64 = r.b + q.b\n    return x\n"),
    );
    acc(
        "b9r1_reborrow_other_root_call_allowed",
        &mk("    let r: &mut P91 = &mut *w.r\n    let x: i64 = f91(r.b, q.b)\n    return x\n"),
    );
    acc("b9r1_reborrow_other_root_tuple_allowed", &mk("    let r: &mut P91 = &mut *w.r\n    let t: (i64, i64) = (r.b, q.b)\n    return t.0 + t.1\n"));
    acc(
        "b9r1_array_reborrow_bin_allowed",
        &mka("    let r: &mut P91 = &mut *a[0].r\n    let x: i64 = r.b + p.b\n    return x\n"),
    );
    acc(
        "b9r1_array_reborrow_call_allowed",
        &mka("    let r: &mut P91 = &mut *a[0].r\n    let x: i64 = f91(r.b, p.b)\n    return x\n"),
    );
    // 拒：T1；T2；T3；T4；T5
    rej("b9r1_other_root_then_w_s_rejected", &mk("    let r: &mut P91 = &mut *w.r\n    let x: i64 = r.b + q.b\n    let y: i64 = w.s.b\n    return x + y\n"));
    rej("b9r1_other_root_then_w_r_rejected", &mk("    let r: &mut P91 = &mut *w.r\n    let x: i64 = r.b + q.b\n    let y: i64 = w.r.a\n    return x + y\n"));
    rej(
        "b9r1_other_root_first_rejected",
        &mk("    let r: &mut P91 = &mut *w.r\n    let x: i64 = q.b + r.b\n    return x\n"),
    );
    rej("b9r1_tuple_other_root_then_w_s_rejected", &mk("    let r: &mut P91 = &mut *w.r\n    let t: (i64, i64) = (r.b, q.b)\n    let y: i64 = w.s.b\n    return t.0 + t.1 + y\n"));
    rej("b9r1_call_other_root_then_w_s_rejected", &mk("    let r: &mut P91 = &mut *w.r\n    let x: i64 = f91(r.b, q.b)\n    let y: i64 = w.s.b\n    return x + y\n"));
}

// ---------------------------------------------------------------- B9-R2：嵌套重借用 `r2 = &mut *r`（B7-R3 字段重借用豁免；B9-R1 边界 FP）
/// B9-R2（B9 第二轮；基线 B9-R1 `f2b1c0c0`；rustc 1.100.1 对照）：`let r = &mut *w.r; let r2 = &mut *r;`——
/// lowering 把 `*r` 内联为 `w.r.*`（new.root=w、new.path=[Field r, Deref]）；B7-R3「容器整体借用 vs 元素借用」
/// 检查见 w 的 root p 事实 + r 的 root p 事实（ancestors 首 w）→ 误判「无法借用 w」→ 拒（FP）；
/// 实际是**续借同一字段引用**（w.r 的 p），不是借容器 w 整体 → 允：S7 `r2.b+p.b`、S7b `r2.b+q.b`、S7c `r3=&mut *r2; r3.b+p.b`、
/// S7e/S7f 数组元素嵌套重借用 `r=&mut *a[0].r; r2=&mut *r; r2.b+p.b/q.b`（rustc 允）。
/// 修（`check.rs` B7-R3 检查）：若 new.path == [Field f, Deref] 且存在 holder==new.root、同 root、holder_path==[Field f]
/// 的事实 → 视为同一字段引用续借（`field_reborrow`）→ 不按容器借用拒。
/// 保持拒（rustc 拒）：S7d `r2.b+p.b; let y=r.a`（r 后续仍用；E0503）；S7g `r2.b+p.b; let y=w.s.b`（w 后续仍用；E0503）；
/// B7-R3 容器整体借用（`&mut *sv`/`&mut sv` 与元素借用）保持拒（B7 回归）。
/// 边界：仅 [Field f, Deref] 同字段续借豁免；容器整体借用仍拒；r/w 后续仍用仍拒；array X3/X4 仍 FP→B9-R3+；
/// Vec X3/X4 非 FP；Z3/Z4 已允；IR-78/IR-79 CLOSED_BY_REVIEW（不重开）。
#[test]
fn nested_reborrow_field_reborrow_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P92 {\n    a: i64,\n    b: i64\n}\nstruct W92 {\n    r: &mut P92,\n    s: &mut P92\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P92 = P92(1i64, 2i64)\n    let mut q: P92 = P92(3i64, 4i64)\n    let w: W92 = W92(&mut p, &mut q)\n{body}}}\n")
    };
    let mka = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P92 = P92(1i64, 2i64)\n    let mut q: P92 = P92(3i64, 4i64)\n    let a: [W92; 1] = [W92(&mut p, &mut q)]\n{body}}}\n")
    };
    // 允：S7；S7b；S7c；S7e；S7f
    acc("b9r2_nested_reborrow_root_allowed", &mk("    let r: &mut P92 = &mut *w.r\n    let r2: &mut P92 = &mut *r\n    let x: i64 = r2.b + p.b\n    return x\n"));
    acc("b9r2_nested_reborrow_other_root_allowed", &mk("    let r: &mut P92 = &mut *w.r\n    let r2: &mut P92 = &mut *r\n    let x: i64 = r2.b + q.b\n    return x\n"));
    acc("b9r2_triple_nested_reborrow_allowed", &mk("    let r: &mut P92 = &mut *w.r\n    let r2: &mut P92 = &mut *r\n    let r3: &mut P92 = &mut *r2\n    let x: i64 = r3.b + p.b\n    return x\n"));
    acc("b9r2_array_nested_reborrow_root_allowed", &mka("    let r: &mut P92 = &mut *a[0].r\n    let r2: &mut P92 = &mut *r\n    let x: i64 = r2.b + p.b\n    return x\n"));
    acc("b9r2_array_nested_reborrow_other_root_allowed", &mka("    let r: &mut P92 = &mut *a[0].r\n    let r2: &mut P92 = &mut *r\n    let x: i64 = r2.b + q.b\n    return x\n"));
    // 拒：S7d；S7g
    rej("b9r2_nested_then_r_used_rejected", &mk("    let r: &mut P92 = &mut *w.r\n    let r2: &mut P92 = &mut *r\n    let x: i64 = r2.b + p.b\n    let y: i64 = r.a\n    return x + y\n"));
    rej("b9r2_nested_then_w_used_rejected", &mk("    let r: &mut P92 = &mut *w.r\n    let r2: &mut P92 = &mut *r\n    let x: i64 = r2.b + p.b\n    let y: i64 = w.s.b\n    return x + y\n"));
}

// ---------------------------------------------------------------- B9-R3：循环回边持有者使用（新 P0 候选 FN 收口；loop-body 字段引用读+根）
/// B9-R3（B9 第三轮；**新 P0 候选**；基线 B9-R2 `7fa90759`；rustc 1.100.1 对照）：R22/R8/R12 的 `used_later`
/// 只按程序顺序线性扫后续 stmt，漏掉**循环回边**——`for i in 0..3 { w.r.b + p.b }` 中 w.r.b 是 lhs，但下一轮
/// 还会再借 w.r（回边）；rustc 以 E0503 拒，旧 Man 剥离后允 = **FN**：M4 `for ... { s += w.r.b + p.b + i }`、
/// N4 `let x=w.r.b+p.b`、N8 嵌套 if、P1 `f(w.r.b,p.b)`、P2 `(w.r.b,p.b)`、P3 `r=&mut *w.r; for ... { r.b+p.b }`、
/// P4 `w.r.b+q.b`（旧允；Rust 拒）。
/// 修（`check.rs`）：新增 `loop_uses_any`——可达表找回边 u→v（v 可达 u），循环块 = v 可达且可达 u（含 u）；
/// 若当前 (bi,si) 在该循环内且循环 stmts/终结符使用 holders（h 或其祖先）任一 → used_later=true → 不剥离
/// → 拒（M4/N4/N8/P1/P2/P3/P4 改拒）；`for` range 在 preheader（不在循环块）→ P5 `for i in 0..(w.r.b+p.b)` 仍允。
/// 保持允（rustc 允）：M3 `for i in 0..w.r.b { s += p.b+i }`、N2 `while w.r.b>0 { let x=p.b; i+=1; break }`、
/// N7 `while w.r.b>0 { s += w.r.b+p.b; break }`（break 无回边）、N9 `for i in 0..w.r.b { ... } let y=p.b`、P5、
/// M1 `match w.r.b { 0=>p.b, _=>p.a }`。
/// 保持拒（rustc 拒）：N3 `let x=w.r.b; s+=x+p.b`、N5 根在前、N6 后 `w.r.a`（E0503）；B9-R2 嵌套重借用保持允。
/// 边界：循环回边持有者使用保守不剥离；break 无回边场景按可达表自然允（N2/N7）；跨分支/嵌套循环保守；
/// array X3/X4 仍 FP→B9-R4+；Vec X3/X4 非 FP；IR-78/IR-79 CLOSED_BY_REVIEW（不重开）。
#[test]
fn loop_body_field_ref_read_fp_closed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P93 {\n    a: i64,\n    b: i64\n}\nstruct W93 {\n    r: &mut P93,\n    s: &mut P93\n}\nfn f93(x: i64, y: i64) i64 {\n    return x + y\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P93 = P93(1i64, 2i64)\n    let mut q: P93 = P93(3i64, 4i64)\n    let w: W93 = W93(&mut p, &mut q)\n{body}}}\n")
    };
    // 拒：M4；N4；N8；P1；P2；P3；P4；N3
    rej("b9r3_for_body_bin_root_rejected", &mk("    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        s += w.r.b + p.b + i\n    }\n    return s\n"));
    rej("b9r3_for_body_let_bin_root_rejected", &mk("    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        let x: i64 = w.r.b + p.b\n        s += x + i\n    }\n    return s\n"));
    rej("b9r3_for_nested_if_bin_root_rejected", &mk("    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        if w.r.b > 0i64 {\n            s += w.r.b + p.b\n        }\n        s += i\n    }\n    return s\n"));
    rej("b9r3_for_call_root_rejected", &mk("    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        s += f93(w.r.b, p.b) + i\n    }\n    return s\n"));
    rej("b9r3_for_tuple_root_rejected", &mk("    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        let t: (i64, i64) = (w.r.b, p.b)\n        s += t.0 + t.1 + i\n    }\n    return s\n"));
    rej("b9r3_reborrow_outside_loop_rejected", &mk("    let r: &mut P93 = &mut *w.r\n    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        s += r.b + p.b + i\n    }\n    return s\n"));
    rej("b9r3_for_body_other_root_rejected", &mk("    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        s += w.r.b + q.b + i\n    }\n    return s\n"));
    rej("b9r3_for_sep_stmts_rejected", &mk("    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        let x: i64 = w.r.b\n        s += x + p.b + i\n    }\n    return s\n"));
    // 允：M3；N2；N7；N9；P5；M1
    acc("b9r3_for_range_field_body_root_allowed", &mk("    let mut s: i64 = 0i64\n    for i in 0i64..w.r.b {\n        s += p.b + i\n    }\n    return s\n"));
    acc("b9r3_while_body_root_break_allowed", &mk("    let mut i: i64 = 0i64\n    while w.r.b > 0i64 {\n        let x: i64 = p.b\n        i += x\n        break\n    }\n    return i\n"));
    acc("b9r3_while_cond_body_bin_break_allowed", &mk("    let mut s: i64 = 0i64\n    while w.r.b > 0i64 {\n        s += w.r.b + p.b\n        break\n    }\n    return s\n"));
    acc("b9r3_for_range_root_after_allowed", &mk("    let mut s: i64 = 0i64\n    for i in 0i64..w.r.b {\n        s += i\n    }\n    let y: i64 = p.b\n    return s + y\n"));
    acc("b9r3_for_range_bin_offset_allowed", &mk("    let mut s: i64 = 0i64\n    for i in 0i64..(w.r.b + p.b) {\n        s += i\n    }\n    return s\n"));
    acc("b9r3_match_arms_roots_allowed", &mk("    let x: i64 = match w.r.b {\n        0i64 => p.b\n        _ => p.a\n    }\n    return x\n"));
}

// ---------------------------------------------------------------- B9-R4：经 `&mut` 引用字段赋值（`w.r.a = 9`/`+=`）不再要求 `let mut w`（FP 修复；R21 S4 报告更正）
/// B9-R4（B9 第四轮；基线 B9-R3 `b127669d`；rustc 1.100.1 对照）：`w: W { r: &mut Pair, s: &mut Pair }` 不可变绑定；
/// 经 `&mut` 字段写 referent——`w.r.a = 9`、`w.r.a += 1`、循环内 `w.r.a = 9`、`a[0].r.a = 9`（`a: [W;1]` 不可变）、
/// `o.w.r.a = 9`（`o: O { w: W }` 不可变）、`v[0].r.a = 9`（`mut v`）、`(*w.r).a = 9`、`w.r.bump(1)`——Rust 均允
/// （写的是 referent，不要求容器 `let mut`；数组下标是 place，不要求 mut a）；旧 `place_mutability` 对
/// `Field`/`Index` 只递归 base → `w` 不可变 → 误报「这个变量没有用 `let mut` 声明」→ 拒（FP；**R21 报告 §4 S4
/// 「`let mut w` 与否均可」与实现不符，B9-R4 更正并修复**）。
/// 修（`crates/l-hir/src/check.rs`）：`place_mutability` 的 `Field`/`Index` 分支——base 类型为 `&mut T` 且
/// `behind_shared(base)` 为假 → `Yes`；`&T` base → `No("不能通过 &T 写")`；其余递归；新增 `behind_shared`
/// （Local 共享引用 / Field 递归+base 共享 / Deref 同理 / Index 递归+base 共享或 Vec；数组下标不视为屏障）。
/// 保持拒（rustc 拒）：B1 `s: &W; s.r.a = 9`（E0594；`不能通过 &T 写`）；B2 `w.r = &mut q`（不可变 w；E0594）；
/// C2 `a[0].r = &mut q`（不可变 a；E0594）；E1 `x = 1`（不可变局部）、`g()` 通过 `&T` 写等既有规则不变。
/// 边界：仅 `&mut` 引用字段/自动解引用的写；`&T`/共享引用之后仍拒；`&mut` 局部保持；raw ptr/Box 既有逻辑不变；
/// array X3/X4 仍 FP→B9-R5+；Vec X3/X4 非 FP；IR-80 CLOSED_BY_REVIEW（不重开）。
#[test]
fn ref_field_assign_mut_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(
            err.contains("E-ASSIGN-IMMUTABLE") || err.contains("E-BORROW-CONFLICT"),
            "[{name}] 应含 E-ASSIGN-IMMUTABLE/E-BORROW-CONFLICT：{err}"
        );
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P94 {\n    a: i64,\n    b: i64\n}\nimpl P94 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n}\nstruct W94 {\n    r: &mut P94,\n    s: &mut P94\n}\nstruct O94 {\n    w: W94\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P94 = P94(1i64, 2i64)\n    let mut q: P94 = P94(3i64, 4i64)\n    let w: W94 = W94(&mut p, &mut q)\n{body}}}\n")
    };
    let mka = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P94 = P94(1i64, 2i64)\n    let mut q: P94 = P94(3i64, 4i64)\n    let a: [W94; 1] = [W94(&mut p, &mut q)]\n{body}}}\n")
    };
    let mkv = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P94 = P94(1i64, 2i64)\n    let mut q: P94 = P94(3i64, 4i64)\n    let mut v: Vec<W94> = vec_new()\n    vec_push(v, W94(&mut p, &mut q))\n{body}}}\n")
    };
    // 允：A1；A2；A3；A4；A5；A6；B3；B5；B6；B8；B10
    acc(
        "b9r4_assign_through_mut_field_allowed",
        &mk("    w.r.a = 9i64\n    return w.r.b\n"),
    );
    acc("b9r4_assign_through_mut_field_in_loop_allowed", &mk("    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        w.r.a = 9i64\n        s += i\n    }\n    return s + w.r.b\n"));
    acc(
        "b9r4_compound_assign_through_mut_field_allowed",
        &mk("    w.r.a += 1i64\n    return w.r.b\n"),
    );
    acc("b9r4_compound_assign_in_loop_allowed", &mk("    let mut s: i64 = 0i64\n    for i in 0i64..3i64 {\n        w.r.a += 1i64\n        s += i\n    }\n    return s + w.r.b\n"));
    acc(
        "b9r4_explicit_deref_assign_allowed",
        &mk("    (*w.r).a = 9i64\n    return w.r.b\n"),
    );
    acc(
        "b9r4_array_elem_mut_field_assign_allowed",
        &mka("    a[0].r.a = 9i64\n    return a[0].r.b\n"),
    );
    acc(
        "b9r4_vec_elem_mut_field_assign_allowed",
        &mkv("    v[0].r.a = 9i64\n    return v[0].r.b\n"),
    );
    acc(
        "b9r4_nested_struct_mut_field_assign_allowed",
        &mk("    let o: O94 = O94(w)\n    o.w.r.a = 9i64\n    return o.w.r.b\n"),
    );
    acc(
        "b9r4_method_on_mut_field_still_allowed",
        &mk("    let z: i64 = w.r.bump(1i64)\n    return z\n"),
    );
    // 拒：B1；B2；C2
    rej(
        "b9r4_shared_ref_field_assign_rejected",
        &mk("    let s: &W94 = &w\n    s.r.a = 9i64\n    return s.r.b\n"),
    );
    rej(
        "b9r4_ref_field_reassign_immutable_rejected",
        &mk("    w.r = &mut q\n    return w.r.b\n"),
    );
    rej(
        "b9r4_array_ref_field_reassign_immutable_rejected",
        &mka("    a[0].r = &mut q\n    return a[0].r.b\n"),
    );
}

// ---------------------------------------------------------------- B9-R5：共享引用屏障（⚠ 新 P0 候选 IR-81：经共享引用调 `&mut self`/写 `&mut` 字段；+ `&mut &W`/不可变 Vec）
/// B9-R5（B9 第五轮；**⚠ 新 P0 候选 IR-81**；基线 B9-R4 `22bf0702`；rustc 1.100.1 对照）：**经共享引用调 `&mut self`
/// 方法 / 写 `&mut` 字段仍可变更**——`let s: &W = &w; s.r.bump(1)`（`s.r` 类型已是 `&mut Pair`，旧 `recv_ty ==
/// m.recv_ty` 直接跳过接收者检查 → 允 = **FN**；Rust E0596）；同类：`rr: &mut &W; rr.r.bump(1)`（E0596）、
/// `vr: &Vec<W>; vr[0].r.bump(1)`（E0596）、`sr: &mut &W; sr.r.a = 9`（E0594；旧 `place_mutability` 落到 Local
/// `&mut` → 允 = **FN**；Rust 拒）、`fn f(s: &W) { s.r.bump(1) }`（E0596）、`fn f(v: Vec<W>) { v[0].r.bump(1) }`
/// （E0596：需 `mut v`）；Rust 全拒，旧 Man 允。
/// 修（`crates/l-hir/src/check.rs`）：新增 `type_behind_shared`（类型链 `&`/`&mut`/`Box` 含共享引用）、
/// `behind_shared_ref`（共享引用屏障，不含 Vec mut 要求）、`vec_index_immutable`（接收者链经不可写 Vec 下标）；
/// 方法接收者 `&mut self`：`behind_shared_ref(recv)` → 拒「不能通过 &T 调用 &mut self 方法」；`vec_index_immutable`
/// → 拒「要求接收者可写（let mut）」；`place_mutability` Field/Index：base 为 `&mut T` 且 `behind_shared_ref(base)`
/// → 拒「不能通过 &T 写」；Vec 下标屏障仍落回递归判 mut v。
/// 保持允（rustc 允）：D2 `m: &mut W; m.r.bump`；D3 `t.0.r.a = 9`（元组）；D4 `a[0].r.a += 1`（数组）；E4
/// `mr: &mut Vec<W>; mr[0].r.bump`；E5 `mut v; v[0].r.bump`；E6 `a[0].r.bump`；E7 `t.0.r.bump`；E8 `r: &mut Pair;
/// r.bump`；F3/F4/F5 数组/元组/结构体参数方法；B9-R4 A1–A6/B3/B5/B6/B8/B10 回归（w.r.a=9、不可变数组 a[0].r.a=9、
/// mut v[0].r.a=9 等）。
/// 保持拒（rustc 拒）：B1 `s.r.a=9`；B2 `w.r=&mut q`；C2 `a[0].r=&mut q`；E11 `let r:&mut Pair = s.r`（不能复制）。
/// 边界：共享引用（含 `&mut &W` 内层 `&W`、`&Vec`、不可写 Vec 下标的 `&mut self`）→ 拒；`&mut W`/owned/数组/元组
/// 经 `&mut` 字段 → 允；array X3/X4 仍 FP→B9-R6+；Vec X3/X4 非 FP；IR-78/79/80 CLOSED_BY_REVIEW（不重开）。
#[test]
fn shared_ref_mut_field_method_fp_closed() {
    let rej = |name: &str, src: &str, code: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(err.contains(code), "[{name}] 应含 {code}：{err}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P95 {\n    a: i64,\n    b: i64\n}\nimpl P95 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n}\nstruct W95 {\n    r: &mut P95,\n    s: &mut P95\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P95 = P95(1i64, 2i64)\n    let mut q: P95 = P95(3i64, 4i64)\n    let w: W95 = W95(&mut p, &mut q)\n{body}}}\n")
    };
    let mka = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P95 = P95(1i64, 2i64)\n    let mut q: P95 = P95(3i64, 4i64)\n    let a: [W95; 1] = [W95(&mut p, &mut q)]\n{body}}}\n")
    };
    let mkt = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P95 = P95(1i64, 2i64)\n    let mut q: P95 = P95(3i64, 4i64)\n    let t: (W95, i64) = (W95(&mut p, &mut q), 5i64)\n{body}}}\n")
    };
    let mkv = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P95 = P95(1i64, 2i64)\n    let mut q: P95 = P95(3i64, 4i64)\n    let mut v: Vec<W95> = vec_new()\n    vec_push(v, W95(&mut p, &mut q))\n{body}}}\n")
    };
    // 拒（FN 收口）：D1；E1；E3b；E2；E3；F1；F6
    rej(
        "b9r5_shared_struct_receiver_rejected",
        &mk("    let s: &W95 = &w\n    let z: i64 = s.r.bump(1i64)\n    return z\n"),
        "不能通过 `&T` 调用",
    );
    rej(
        "b9r5_mutmut_shared_receiver_rejected",
        &mk("    let rr: &mut &W95 = &mut &w\n    let z: i64 = rr.r.bump(1i64)\n    return z\n"),
        "不能通过 `&T` 调用",
    );
    rej(
        "b9r5_shared_vec_receiver_rejected",
        &mkv("    let vr: &Vec<W95> = &v\n    let z: i64 = vr[0].r.bump(1i64)\n    return z\n"),
        "不能通过 `&T` 调用",
    );
    rej(
        "b9r5_mutmut_shared_assign_rejected",
        &mk("    let sr: &mut &W95 = &mut &w\n    sr.r.a = 9i64\n    return sr.r.b\n"),
        "不能通过 `&T` 写",
    );
    rej("b9r5_shared_param_method_rejected", &format!("{st}fn f(s: &W95) i64 {{\n    let z: i64 = s.r.bump(1i64)\n    return z\n}}\nfn main() i64 {{\n    let mut p: P95 = P95(1i64, 2i64)\n    let mut q: P95 = P95(3i64, 4i64)\n    let w: W95 = W95(&mut p, &mut q)\n    return f(&w)\n}}\n"), "不能通过 `&T` 调用");
    rej("b9r5_immut_vec_param_method_rejected", &format!("{st}fn f(v: Vec<W95>) i64 {{\n    let z: i64 = v[0].r.bump(1i64)\n    return z\n}}\nfn main() i64 {{\n    let mut p: P95 = P95(1i64, 2i64)\n    let mut q: P95 = P95(3i64, 4i64)\n    let mut v: Vec<W95> = vec_new()\n    vec_push(v, W95(&mut p, &mut q))\n    return f(v)\n}}\n"), "要求接收者可写");
    // 允（rustc 允）：D2；D3；D4；E4；E5；E6；E7；E8
    acc("b9r5_mut_ref_struct_receiver_allowed", &mk("    let m: &mut W95 = &mut W95(&mut p, &mut q)\n    let z: i64 = m.r.bump(1i64)\n    return z\n"));
    acc(
        "b9r5_tuple_field_assign_allowed",
        &mkt("    t.0.r.a = 9i64\n    return t.0.r.b\n"),
    );
    acc(
        "b9r5_array_elem_compound_assign_allowed",
        &mka("    a[0].r.a += 1i64\n    return a[0].r.b\n"),
    );
    acc("b9r5_mutref_vec_receiver_allowed", &mkv("    let mr: &mut Vec<W95> = &mut v\n    let z: i64 = mr[0].r.bump(1i64)\n    return z\n"));
    acc(
        "b9r5_mut_vec_receiver_allowed",
        &mkv("    let z: i64 = v[0].r.bump(1i64)\n    return z\n"),
    );
    acc(
        "b9r5_array_elem_receiver_allowed",
        &mka("    let z: i64 = a[0].r.bump(1i64)\n    return z\n"),
    );
    acc(
        "b9r5_tuple_elem_receiver_allowed",
        &mkt("    let z: i64 = t.0.r.bump(1i64)\n    return z\n"),
    );
    acc(
        "b9r5_mut_ref_pair_receiver_allowed",
        &mk("    let r: &mut P95 = &mut p\n    let z: i64 = r.bump(1i64)\n    return z\n"),
    );
}

// ---------------------------------------------------------------- B9-R6：显式 `&mut *s.r`/`*s.r = …` 共享引用屏障（⚠ 新 P0 候选 IR-82；`deref_behind_shared`）
/// B9-R6（B9 第六轮；**⚠ 新 P0 候选 IR-82**；基线 B9-R5 `8275f102`；rustc 1.100.1 对照）：**经共享引用字段显式取
/// `&mut`/解引用写**——`let s: &W = &w; let r: &mut Pair = &mut *s.r`（旧 `place_mutability` Unary Deref 只看
/// `inner.ty` 为 `&mut Pair` → 允 = **FN**；Rust **E0596**）；同类：`fn f(s:&W){ &mut *s.r }`（E0596）、
/// `rr:&mut &W; &mut *rr.r`（E0596）、`vr:&Vec<W>; &mut *vr[0].r`（E0596）、`fn f(v:Vec<W>){ &mut *v[0].r }`
/// （E0596：需 mut v）、`*s.r = Pair(...)`（E0594）；`&mut s.r`（借引用槽本身）已由 Field mut 拒；Rust 全拒，
/// 旧 Man 允。
/// 修（`crates/l-hir/src/check.rs`）：`place_mutability` Unary Deref——inner 类型 `&mut`/`*mut` 时：
/// `deref_behind_shared(inner)`（inner 非本地且 `behind_shared_ref(inner)`）→ 拒「不能通过 &T 写」；
/// `vec_index_immutable(inner)` → 拒「这个变量没有用 let mut 声明」；其余 Yes；新增 `deref_behind_shared`
/// （本地 `sr:&mut &Pair` 的 `*sr = &q` 写引用槽 → false，Rust 允）。
/// 保持允（rustc 允）：H6 `mut v; &mut *v[0].r`；H7 `m:&mut W; &mut *m.r`；H8 `let w=W; &mut *w.r`；H9 `a[0].r`；
/// H10 `t.0.r`；I1 `sr:&mut &Pair; *sr=&q`；I3 `mut w; &mut w.r`；I5 `mut v; &mut *v[0].r`；`&mut *r`（r:&mut Pair）。
/// 保持拒（rustc 拒）：H1/H2/H3/H5/H11/I2/I4/I6；B1/B2/C2/E11；B9-R5 D1/E1/E3b/F1/F6/E2/E3 收口保持；B9-R4 回归。
/// 边界：共享引用/`&mut &W` 内层 `&W`/`&Vec`/不可写 Vec 下标 → 拒；owned/`&mut W`/数组/元组/`&mut Vec`/引用槽
/// → 允；array X3/X4 仍 FP→B9-R7+；Vec X3/X4 非 FP；IR-78/79/80/81 CLOSED_BY_REVIEW（不重开）。
#[test]
fn shared_ref_deref_borrow_fp_closed() {
    let rej = |name: &str, src: &str, code: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：\n{s}");
        assert!(err.contains(code), "[{name}] 应含 {code}：{err}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P96 {\n    a: i64,\n    b: i64\n}\nstruct W96 {\n    r: &mut P96,\n    s: &mut P96\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P96 = P96(1i64, 2i64)\n    let mut q: P96 = P96(3i64, 4i64)\n    let w: W96 = W96(&mut p, &mut q)\n{body}}}\n")
    };
    let mka = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P96 = P96(1i64, 2i64)\n    let mut q: P96 = P96(3i64, 4i64)\n    let a: [W96; 1] = [W96(&mut p, &mut q)]\n{body}}}\n")
    };
    let mkt = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P96 = P96(1i64, 2i64)\n    let mut q: P96 = P96(3i64, 4i64)\n    let t: (W96, i64) = (W96(&mut p, &mut q), 5i64)\n{body}}}\n")
    };
    let mkv = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P96 = P96(1i64, 2i64)\n    let mut q: P96 = P96(3i64, 4i64)\n    let mut v: Vec<W96> = vec_new()\n    vec_push(v, W96(&mut p, &mut q))\n{body}}}\n")
    };
    // 拒（FN 收口）：H1；H2；H3；H5；H11；I2；I6
    rej("b9r6_shared_borrow_mut_deref_rejected", &mk("    let s: &W96 = &w\n    let r: &mut P96 = &mut *s.r\n    r.a = 9i64\n    return r.b\n"), "不能通过 `&T` 写");
    rej("b9r6_shared_param_borrow_mut_deref_rejected", &format!("{st}fn f(s: &W96) i64 {{\n    let r: &mut P96 = &mut *s.r\n    r.a = 9i64\n    return r.b\n}}\nfn main() i64 {{\n    let mut p: P96 = P96(1i64, 2i64)\n    let mut q: P96 = P96(3i64, 4i64)\n    let w: W96 = W96(&mut p, &mut q)\n    return f(&w)\n}}\n"), "不能通过 `&T` 写");
    rej("b9r6_mutmut_shared_borrow_mut_deref_rejected", &mk("    let rr: &mut &W96 = &mut &w\n    let r: &mut P96 = &mut *rr.r\n    r.a = 9i64\n    return r.b\n"), "不能通过 `&T` 写");
    rej("b9r6_immut_vec_param_borrow_mut_deref_rejected", &format!("{st}fn f(v: Vec<W96>) i64 {{\n    let r: &mut P96 = &mut *v[0].r\n    r.a = 9i64\n    return r.b\n}}\nfn main() i64 {{\n    let mut p: P96 = P96(1i64, 2i64)\n    let mut q: P96 = P96(3i64, 4i64)\n    let mut v: Vec<W96> = vec_new()\n    vec_push(v, W96(&mut p, &mut q))\n    return f(v)\n}}\n"), "没有用 `let mut`");
    rej(
        "b9r6_shared_deref_assign_rejected",
        &mk("    let s: &W96 = &w\n    *s.r = P96(7i64, 8i64)\n    return s.r.b\n"),
        "不能通过 `&T` 写",
    );
    rej(
        "b9r6_shared_borrow_field_rejected",
        &mk("    let s: &W96 = &w\n    let r: &mut &mut P96 = &mut s.r\n    return s.r.b\n"),
        "不能通过 `&T` 写",
    );
    rej("b9r6_double_deref_shared_rejected", &mk("    let s: &W96 = &w\n    let r: &mut P96 = &mut *(*s).r\n    r.a = 9i64\n    return r.b\n"), "不能通过 `&T` 写");
    // 允（rustc 允）：H6；H7；H8；H9；H10；I1；I3；I5
    acc(
        "b9r6_mut_vec_borrow_mut_deref_allowed",
        &mkv("    let r: &mut P96 = &mut *v[0].r\n    r.a = 9i64\n    return r.b\n"),
    );
    acc("b9r6_mutref_struct_borrow_mut_deref_allowed", &mk("    let m: &mut W96 = &mut W96(&mut p, &mut q)\n    let r: &mut P96 = &mut *m.r\n    r.a = 9i64\n    return r.b\n"));
    acc(
        "b9r6_owned_struct_borrow_mut_deref_allowed",
        &mk("    let r: &mut P96 = &mut *w.r\n    r.a = 9i64\n    return r.b\n"),
    );
    acc(
        "b9r6_array_elem_borrow_mut_deref_allowed",
        &mka("    let r: &mut P96 = &mut *a[0].r\n    r.a = 9i64\n    return r.b\n"),
    );
    acc(
        "b9r6_tuple_elem_borrow_mut_deref_allowed",
        &mkt("    let r: &mut P96 = &mut *t.0.r\n    r.a = 9i64\n    return r.b\n"),
    );
    acc(
        "b9r6_assign_ref_slot_allowed",
        &mk("    let sr: &mut &P96 = &mut &p\n    *sr = &q\n    return sr.b\n"),
    );
    acc("b9r6_borrow_ref_field_mut_container_allowed", &mk("    let mut w2: W96 = W96(&mut p, &mut q)\n    let r: &mut &mut P96 = &mut w2.r\n    (*r).a = 9i64\n    return r.b\n"));
    acc(
        "b9r6_mut_vec_borrow_deref_assign_allowed",
        &mkv("    let r: &mut P96 = &mut *v[0].r\n    *r = P96(7i64, 8i64)\n    return r.b\n"),
    );
}

// ---------------------------------------------------------------- B9-R7：数组元素接收者同元素/同字段实参（array X3/X4 FP 收口；Vec X3/X4 仍拒）
/// B9-R7（B9 第七轮；基线 B9-R6 `0ca19b69`；rustc 1.100.1 对照）：**数组元素接收者 + 同元素自读/借不同字段实参**
/// ——R25–R28 保守一律拒（array X3/X4 FP）；rustc 允：X3 `a[0].r.bump(a[0].r.b + 1)`、X4
/// `a[0].r.add_mut(&mut *a[0].s)`（`a: [W;1]`；`a[0].r`→p、`a[0].s`→q）；同类：`a[0].r.bump(a[0].s.b + 1)`、
/// `a[0].r.bump(a[0].r.b + a[0].s.b)`、不同元素 `a[0].r.bump(a[1].r.b + 1)` / `a[0].r.add_mut(&mut *a[1].s)`
/// （`[W(p,q),W(r,s)]`；rustc 允）、反向 `a[1].r.bump(a[0].r.b + 1)`。
/// 修（`crates/l-mir/src/lower.rs` R21 元素接收者）：`elem_args_safe`（R28 纯标量）之外新增
/// `elem_args_same`——仅**数组**接收者（首 Index 的基类型 Array；Vec 仍拒）且全部实参满足：根局部==接收者根、
/// 常量索引个数==接收者索引个数；字段/下标/一元/二元/强转递归；`&mut` 目标（`&mut *a[0].s`）必须**同元素或不同
/// 元素的不同字段**（首字段 != 接收者首字段；同字段 `&mut *a[0].r`/`&mut *a[1].r` → 拒，rustc E0499；整元素 →
/// 拒；其它根 `p`/`q` → 拒）。
/// 保持拒（rustc 拒）：X1 `a[0].r.bump(p.b)`、X2 `q.b`、X5 `add_mut(&mut p)`、X6 `&mut q`、X7 `p.a`；AR3
/// `a[0].r.add_mut(&mut *a[0].r)`、AR15 `a[0].r.add_mut(&mut *a[1].r)`（同字段 E0499）；AR17 `&mut a[1]`（不可写）；
/// **Vec X3 `v[0].r.bump(v[0].r.b+1)`、Vec X4 `v[0].r.add_mut(&mut *v[0].s)` 保持拒（D231 非 FP：Rust E0502/E0499）**。
/// 保持允：array Z3/Z4（标量实参）、零实参、结构体接收者、不同元素读/不同字段借。
/// 边界：仅数组接收者（Vec 拒）；仅常量索引且个数一致（动态下标/不同长度索引/调用/块 → 保守拒）；`&mut` 仅按
/// 字段后缀判（rustc `a[_]` 模型）；array X3/X4 至此收口；array 其它根/同字段仍拒；GAP-03 余项仍 OPEN。
#[test]
fn array_elem_same_element_args_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P97 {\n    a: i64,\n    b: i64\n}\nimpl P97 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P97) i64 {\n        self.a += o.a\n        return self.a\n    }\n}\nstruct W97 {\n    r: &mut P97,\n    s: &mut P97\n}\n";
    let mk1 = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P97 = P97(1i64, 2i64)\n    let mut q: P97 = P97(3i64, 4i64)\n    let a: [W97; 1] = [W97(&mut p, &mut q)]\n{body}}}\n")
    };
    let mk2 = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P97 = P97(1i64, 2i64)\n    let mut q: P97 = P97(3i64, 4i64)\n    let mut r: P97 = P97(5i64, 6i64)\n    let mut s: P97 = P97(7i64, 8i64)\n    let a: [W97; 2] = [W97(&mut p, &mut q), W97(&mut r, &mut s)]\n{body}}}\n")
    };
    let mkv = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P97 = P97(1i64, 2i64)\n    let mut q: P97 = P97(3i64, 4i64)\n    let mut v: Vec<W97> = vec_new()\n    vec_push(v, W97(&mut p, &mut q))\n{body}}}\n")
    };
    // 允：X3；X4；读另一字段；同读两字段；不同元素读/借；反向
    acc(
        "b9r7_x3_self_read_allowed",
        &mk1("    let z: i64 = a[0].r.bump(a[0].r.b + 1i64)\n    return z\n"),
    );
    acc(
        "b9r7_x4_mut_other_field_allowed",
        &mk1("    let z: i64 = a[0].r.add_mut(&mut *a[0].s)\n    return z\n"),
    );
    acc(
        "b9r7_read_other_field_allowed",
        &mk1("    let z: i64 = a[0].r.bump(a[0].s.b + 1i64)\n    return z\n"),
    );
    acc(
        "b9r7_read_both_fields_allowed",
        &mk1("    let z: i64 = a[0].r.bump(a[0].r.b + a[0].s.b)\n    return z\n"),
    );
    acc(
        "b9r7_other_elem_read_allowed",
        &mk2("    let z: i64 = a[0].r.bump(a[1].r.b + 1i64)\n    return z\n"),
    );
    acc(
        "b9r7_other_elem_mut_other_field_allowed",
        &mk2("    let z: i64 = a[0].r.add_mut(&mut *a[1].s)\n    return z\n"),
    );
    acc(
        "b9r7_reverse_other_elem_read_allowed",
        &mk2("    let z: i64 = a[1].r.bump(a[0].r.b + 1i64)\n    return z\n"),
    );
    // 拒：同字段 &mut（同/不同下标）；根实参；Vec X3/X4 保持拒
    rej(
        "b9r7_same_field_mut_rejected",
        &mk1("    let z: i64 = a[0].r.add_mut(&mut *a[0].r)\n    return z\n"),
    );
    rej(
        "b9r7_same_field_other_elem_mut_rejected",
        &mk2("    let z: i64 = a[0].r.add_mut(&mut *a[1].r)\n    return z\n"),
    );
    rej(
        "b9r7_root_p_arg_rejected",
        &mk1("    let z: i64 = a[0].r.add_mut(&mut p)\n    return z\n"),
    );
    rej(
        "b9r7_root_q_arg_rejected",
        &mk1("    let z: i64 = a[0].r.add_mut(&mut q)\n    return z\n"),
    );
    rej(
        "b9r7_vec_x3_rejected",
        &mkv("    let z: i64 = v[0].r.bump(v[0].r.b + 1i64)\n    return z\n"),
    );
    rej(
        "b9r7_vec_x4_rejected",
        &mkv("    let z: i64 = v[0].r.add_mut(&mut *v[0].s)\n    return z\n"),
    );
}

// ---------------------------------------------------------------- B9-R8：动态下标数组元素接收者同元素/同字段实参（RB4 等 FP 收口；字段下标/根/同字段仍拒）
/// B9-R8（B9 第八轮；基线 B9-R7 `91b62647`；rustc 1.100.1 对照）：R7 允许数组元素接收者同元素/同字段实参，但
/// `place_parts` 只接受**常量** Index → 动态下标（`a[i]`、`a[i+1]`）仍保守拒（R7 边界 FP）：RB4
/// `let i=1; a[0].r.bump(a[i].r.b + 1)`、D2 `i=0`、D3 `a[0].r.add_mut(&mut *a[i].s)`、D4 `i=1`、D6
/// `a[i].r.bump(a[i].r.b + 1)`、D8 `a[i].r.bump(a[j].r.b + 1)`、D9 `a[i].r.add_mut(&mut *a[i].s)`、D12
/// `a[i].r.add_mut(&mut *a[i + 1].s)`——Rust 均允（`a[_]` 模型；同字段 `&mut` 仍 E0499）；旧 Man 拒。
/// 修（`crates/l-mir/src/lower.rs` R21）：新增 `idx_expr_ok`（常量/标量局部/标量二元·一元·强转；字段读/调用等保守拒）；
/// `place_parts` 的 Index 接受安全动态下标（占位，仅索引个数参与同根判定）；其余 R7 规则（仅数组接收者、根局部==
/// 接收者根、`&mut` 字段后缀首字段非空且 != 接收者首字段）不变。
/// 保持拒（rustc 拒/保守）：D5 `a[0].r.add_mut(&mut *a[i].r)`、D10 `a[i].r.add_mut(&mut *a[j].r)`（同字段
/// E0499）；D11 `a[i].r.bump(p.b)`（根 p，E0503）；D13 `a[p.a]` 字段读下标（Man 保守拒；Rust 需 usize 索引，
/// 类型层面本不支持；FP 边界）；Vec X3/X4 保持拒（D231）；X1/X2/X5/X6/X7 保持拒；动态下标 + 不同根/同字段不变。
/// 边界：动态下标仅限安全标量表达式（局部/常量/标量运算/强转）；`a[p.a]`/调用索引 → 保守拒；R7 的常量索引
/// 同元素/同字段规则不变。
#[test]
fn array_elem_dynamic_index_args_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P98 {\n    a: i64,\n    b: i64\n}\nimpl P98 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P98) i64 {\n        self.a += o.a\n        return self.a\n    }\n}\nstruct W98 {\n    r: &mut P98,\n    s: &mut P98\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P98 = P98(1i64, 2i64)\n    let mut q: P98 = P98(3i64, 4i64)\n    let mut r: P98 = P98(5i64, 6i64)\n    let mut s: P98 = P98(7i64, 8i64)\n    let a: [W98; 2] = [W98(&mut p, &mut q), W98(&mut r, &mut s)]\n{body}}}\n")
    };
    // 允：D1；D2；D3；D4；D6；D8；D9；D12
    acc(
        "b9r8_dyn_arg_const_recv_allowed",
        &mk("    let i: i64 = 1i64\n    let z: i64 = a[0].r.bump(a[i].r.b + 1i64)\n    return z\n"),
    );
    acc(
        "b9r8_dyn_arg_self_allowed",
        &mk("    let i: i64 = 0i64\n    let z: i64 = a[0].r.bump(a[i].r.b + 1i64)\n    return z\n"),
    );
    acc(
        "b9r8_dyn_mut_other_allowed",
        &mk("    let i: i64 = 0i64\n    let z: i64 = a[0].r.add_mut(&mut *a[i].s)\n    return z\n"),
    );
    acc(
        "b9r8_dyn_mut_other2_allowed",
        &mk("    let i: i64 = 1i64\n    let z: i64 = a[0].r.add_mut(&mut *a[i].s)\n    return z\n"),
    );
    acc(
        "b9r8_dyn_recv_self_allowed",
        &mk("    let i: i64 = 0i64\n    let z: i64 = a[i].r.bump(a[i].r.b + 1i64)\n    return z\n"),
    );
    acc("b9r8_dyn_both_allowed", &mk("    let i: i64 = 1i64\n    let j: i64 = 0i64\n    let z: i64 = a[i].r.bump(a[j].r.b + 1i64)\n    return z\n"));
    acc(
        "b9r8_dyn_recv_mut_allowed",
        &mk("    let i: i64 = 0i64\n    let z: i64 = a[i].r.add_mut(&mut *a[i].s)\n    return z\n"),
    );
    acc("b9r8_dyn_plus_one_allowed", &mk("    let i: i64 = 0i64\n    let z: i64 = a[i].r.add_mut(&mut *a[i + 1i64].s)\n    return z\n"));
    // 拒：D5；D10；D11；D13
    rej(
        "b9r8_dyn_same_field_rejected",
        &mk("    let i: i64 = 0i64\n    let z: i64 = a[0].r.add_mut(&mut *a[i].r)\n    return z\n"),
    );
    rej("b9r8_dyn_same_field_ij_rejected", &mk("    let i: i64 = 0i64\n    let j: i64 = 1i64\n    let z: i64 = a[i].r.add_mut(&mut *a[j].r)\n    return z\n"));
    rej(
        "b9r8_dyn_recv_root_rejected",
        &mk("    let i: i64 = 0i64\n    let z: i64 = a[i].r.bump(p.b)\n    return z\n"),
    );
    // B9-R9 更正：`a[p.a]` 字段读下标读的是被 a 借用的根 p → rustc 类比 E0503；Man 拒与 Rust
    // 一致（非 FP；D13 分类更正）。原 R8 标签 "conservative" 更正为 borrowed-root reject。
    rej(
        "b9r9_field_index_borrowed_root_rejected",
        &mk("    let z: i64 = a[p.a].r.bump(a[0].r.b + 1i64)\n    return z\n"),
    );
}

// ---------------------------------------------------------------- B9-R9：字段读下标（无关根放行 / 被借用根拒=E0503；D13 更正）；无关根实参仍 FP
/// B9-R9（B9 第九轮；基线 B9-R8 `7910c7d4`；rustc 1.100.1 对照）：R8 的 `place_parts`/`idx_expr_ok` 只接受
/// 常量/标量局部/标量运算下标；字段读下标 `a[o.i]`（o 无关）一律保守拒 → G2/G3/G6 为 FP：
/// G2 `a[o.i].r.bump(a[0].r.b + 1)`、G3 `a[o.i].r.add_mut(&mut *a[0].s)`、G6
/// `a[0].r.bump(a[o.i].r.b + 1)`、G7 `a[o.i].r.bump(1)`——Rust 均允（`o` 与 `a` 无关）。
/// 修（`crates/l-mir/src/lower.rs` R21）：`idx_expr_ok` 允许**标量字段读**下标（`index_place_ok` 限
/// 字段/下标/解引用链 + 安全索引）；字段读**被容器借用的根**（`a[p.a]`/`a[q.a]`）仍被借用检查拒绝
/// （`无法读取 p.a：它正被 &mut p 借用`；rustc E0503；D13 **非 FP**，R8/D249 分类更正）；
/// 实参规则保持 R8 保守（仅同容器根/纯标量；`p.b`/`q.b`/`&mut p`/`&mut q`/`p.a` → 拒）。
/// 保持拒（rustc 拒）：D13 `a[p.a].r.bump(a[0].r.b+1)`、X1s `a[p.a].r.bump(1)`、X2i
/// `a[q.a].r.bump(1)`、`a[p.a].r.add_mut(&mut *a[0].s)`（被借用根字段读 E0503）；X1/X2/X5/X6/X7；
/// Vec X1–X7；AR3/AR15 同字段 `&mut`；D13 等。
/// 剩余保守 FP（rustc 允、Man 仍拒→R10+）：无关根实参 G1 `a[0].r.bump(o.i)`、G4 `v[0].r.bump(o.i)`、
/// G5 `a[0].r.bump(a[0].r.b + o.i)`、G8b `a[0].r.add_mut(&mut o2)`、G9b `v[0].r.add_mut(&mut o2)`
/// （R9 曾尝试全部放行，但借用检查无法在数组自动重借用事实下拦住 `p.b`/`&mut p` → X1/X2/X5/X6/X7 变允，
/// 已回退；**B9-R10 以函数级借用根计数 + 非引用/指针根判定修 G1/G4/G5/G8b/G9b → 允**；本测试五例已
/// 转 `acc`；剩余 FP 为「已死亡借用的根」——NLL 可释放但 R10 计数保守拒→R11+）。
#[test]
fn field_index_unrelated_root_allowed_borrowed_root_rejected() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P99 {\n    a: i64,\n    b: i64\n}\nimpl P99 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P99) i64 {\n        self.a += o.a\n        return self.a\n    }\n}\nstruct W99 {\n    r: &mut P99,\n    s: &mut P99\n}\nstruct O99 {\n    i: i64\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P99 = P99(1i64, 2i64)\n    let mut q: P99 = P99(3i64, 4i64)\n    let mut r: P99 = P99(5i64, 6i64)\n    let mut s: P99 = P99(7i64, 8i64)\n    let a: [W99; 2] = [W99(&mut p, &mut q), W99(&mut r, &mut s)]\n    let o: O99 = O99(1i64)\n    let mut o2: P99 = P99(9i64, 10i64)\n{body}}}\n")
    };
    let mkv = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P99 = P99(1i64, 2i64)\n    let mut q: P99 = P99(3i64, 4i64)\n    let mut v: Vec<W99> = vec_new()\n    vec_push(v, W99(&mut p, &mut q))\n    let o: O99 = O99(1i64)\n    let mut o2: P99 = P99(9i64, 10i64)\n{body}}}\n")
    };
    // 允：G2；G3；G6；G7
    acc(
        "b9r9_field_index_self_read_allowed",
        &mk("    let z: i64 = a[o.i].r.bump(a[0].r.b + 1i64)\n    return z\n"),
    );
    acc(
        "b9r9_field_index_mut_other_allowed",
        &mk("    let z: i64 = a[o.i].r.add_mut(&mut *a[0].s)\n    return z\n"),
    );
    acc(
        "b9r9_field_index_arg_allowed",
        &mk("    let z: i64 = a[0].r.bump(a[o.i].r.b + 1i64)\n    return z\n"),
    );
    acc(
        "b9r9_field_index_scalar_arg_allowed",
        &mk("    let z: i64 = a[o.i].r.bump(1i64)\n    return z\n"),
    );
    // 拒：被借用根字段读（E0503）；X1s/X2i；同场景 &mut
    rej(
        "b9r9_d13_borrowed_root_field_index_rejected",
        &mk("    let z: i64 = a[p.a].r.bump(a[0].r.b + 1i64)\n    return z\n"),
    );
    rej(
        "b9r9_field_index_scalar_borrowed_root_rejected",
        &mk("    let z: i64 = a[p.a].r.bump(1i64)\n    return z\n"),
    );
    rej(
        "b9r9_field_index_q_borrowed_root_rejected",
        &mk("    let z: i64 = a[q.a].r.bump(1i64)\n    return z\n"),
    );
    rej(
        "b9r9_field_index_borrowed_mut_rejected",
        &mk("    let z: i64 = a[p.a].r.add_mut(&mut *a[0].s)\n    return z\n"),
    );
    // B9-R10：五例无关根实参已由 R10 修（G1/G4/G5/G8b/G9b）→ 允；锁定 R9 旧 FP 收口。
    acc(
        "b9r10_unrelated_scalar_arg_allowed",
        &mk("    let z: i64 = a[0].r.bump(o.i)\n    return z\n"),
    );
    acc(
        "b9r10_unrelated_scalar_binary_allowed",
        &mk("    let z: i64 = a[0].r.bump(a[0].r.b + o.i)\n    return z\n"),
    );
    acc(
        "b9r10_unrelated_mut_arg_allowed",
        &mk("    let z: i64 = a[0].r.add_mut(&mut o2)\n    return z\n"),
    );
    acc(
        "b9r10_vec_unrelated_scalar_arg_allowed",
        &mkv("    let z: i64 = v[0].r.bump(o.i)\n    return z\n"),
    );
    acc(
        "b9r10_vec_unrelated_mut_arg_allowed",
        &mkv("    let z: i64 = v[0].r.add_mut(&mut o2)\n    return z\n"),
    );
}

// ---------------------------------------------------------------- B9-R10：接收者作用域/循环控制/嵌套数组/&mut Vec 回归矩阵（P33 B9 R1–R10 收尾）
/// B9-R10（B9 第十轮；基线 B9-R9 `034556fa`；rustc 1.100.1 对照；**R10 为 P33 B9 R1–R10 收尾轮**）：
/// R9 探针覆盖但未入测试的接收者作用域/控制流边界，全部以 rustc 对照锁定：
/// 允（rustc 允）：T1 `t.0.r.bump(t.0.r.b+1)`、T2 `t.0.r.add_mut(&mut *t.0.s)`、O1 `o.w.r.bump(o.w.r.b+1)`、
/// O2 `o.w.r.add_mut(&mut *o.w.s)`、O4 `o.arr[0].r.bump(o.arr[0].r.b+1)`、O5 `o.arr[0].r.add_mut(&mut *o.arr[0].s)`、
/// U1 `t.0.r.a=9`、U3 `o.arr[0].r.a=9`、MA9 `aa[0][1].r.bump(aa[0][1].r.b+1)`、MA10
/// `aa[0][0].r.add_mut(&mut *aa[0][0].s)`、Q2 循环内 break 后读根 `p.b`（w 不再使用）。
/// 拒（rustc 拒/保守）：T3 `t.0.r.bump(p.b)`、T4 同字段 `&mut *t.0.r`、O3 `o.w.r.bump(p.b)`、O6
/// `o.arr[0].r.bump(r.b)`、V1/V2/V3 `&mut Vec` 接收者（`mr[0].r.bump(mr[0].r.b+1)` /
/// `mr[0].r.add_mut(&mut *mr[0].s)` / `mr[0].r.bump(p.b)`；Rust E0502/E0499/E0503；D231 非 FP）；
/// Q1 循环 continue 读根、Q3 条件 break 读根、Q4 循环内 w/p 同迭代、Q5 循环内先 w 后根、Q6 循环后 w 读根、
/// Q7 循环读根后 w、MA11 嵌套数组同字段不同下标 `&mut *aa[0][1].r`（E0499）。
/// 说明：R9 已把「无关根实参 G1/G4/G5/G8b/G9b」登记为剩余 FP→R11+（需真正根解析；R9 曾放宽但 X1/X2/X5/X6/X7
/// 变允已回退）；本轮不重复其拒绝用例（R9 测试已锁）。
#[test]
fn receiver_scope_and_loop_control_matrix() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P100 {\n    a: i64,\n    b: i64\n}\nimpl P100 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P100) i64 {\n        self.a += o.a\n        return self.a\n    }\n}\nstruct W100 {\n    r: &mut P100,\n    s: &mut P100\n}\nstruct O100 {\n    w: W100,\n    arr: [W100; 1]\n}\n";
    // t: (W, i64)
    let mk_t = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P100 = P100(1i64, 2i64)\n    let mut q: P100 = P100(3i64, 4i64)\n    let t: (W100, i64) = (W100(&mut p, &mut q), 5i64)\n{body}}}\n")
    };
    // o: O { w: W(p,q), arr: [W(r,s)] }（w 借 p/q；arr 借 r/s）
    let mk_o = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P100 = P100(1i64, 2i64)\n    let mut q: P100 = P100(3i64, 4i64)\n    let mut r: P100 = P100(5i64, 6i64)\n    let mut s: P100 = P100(7i64, 8i64)\n    let o: O100 = O100(W100(&mut p, &mut q), [W100(&mut r, &mut s)])\n{body}}}\n")
    };
    // aa: [[W;2];1]（aa[0][0] 借 p/q；aa[0][1] 借 r/s）
    let mk_aa = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P100 = P100(1i64, 2i64)\n    let mut q: P100 = P100(3i64, 4i64)\n    let mut r: P100 = P100(5i64, 6i64)\n    let mut s: P100 = P100(7i64, 8i64)\n    let aa: [[W100; 2]; 1] = [[W100(&mut p, &mut q), W100(&mut r, &mut s)]]\n{body}}}\n")
    };
    // mr: &mut Vec<W> = &mut v（v 借 p/q）
    let mk_mr = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P100 = P100(1i64, 2i64)\n    let mut q: P100 = P100(3i64, 4i64)\n    let mut v: Vec<W100> = vec_new()\n    vec_push(v, W100(&mut p, &mut q))\n    let mr: &mut Vec<W100> = &mut v\n{body}}}\n")
    };
    // 允：元组/结构体字段接收者（同元素自读/不同字段 &mut）；数组字段元素；嵌套数组；循环 break 后读根
    acc(
        "b9r10_tuple_self_read_allowed",
        &mk_t("    let z: i64 = t.0.r.bump(t.0.r.b + 1i64)\n    return z\n"),
    );
    acc(
        "b9r10_tuple_mut_other_allowed",
        &mk_t("    let z: i64 = t.0.r.add_mut(&mut *t.0.s)\n    return z\n"),
    );
    acc(
        "b9r10_struct_self_read_allowed",
        &mk_o("    let z: i64 = o.w.r.bump(o.w.r.b + 1i64)\n    return z\n"),
    );
    acc(
        "b9r10_struct_mut_other_allowed",
        &mk_o("    let z: i64 = o.w.r.add_mut(&mut *o.w.s)\n    return z\n"),
    );
    acc(
        "b9r10_struct_array_self_read_allowed",
        &mk_o("    let z: i64 = o.arr[0].r.bump(o.arr[0].r.b + 1i64)\n    return z\n"),
    );
    acc(
        "b9r10_struct_array_mut_other_allowed",
        &mk_o("    let z: i64 = o.arr[0].r.add_mut(&mut *o.arr[0].s)\n    return z\n"),
    );
    acc(
        "b9r10_tuple_field_assign_allowed",
        &mk_t("    t.0.r.a = 9i64\n    return t.0.r.b\n"),
    );
    acc(
        "b9r10_struct_array_field_assign_allowed",
        &mk_o("    o.arr[0].r.a = 9i64\n    return o.arr[0].r.b\n"),
    );
    acc(
        "b9r10_nested_array_self_read_allowed",
        &mk_aa("    let z: i64 = aa[0][1].r.bump(aa[0][1].r.b + 1i64)\n    return z\n"),
    );
    acc(
        "b9r10_nested_array_mut_other_allowed",
        &mk_aa("    let z: i64 = aa[0][0].r.add_mut(&mut *aa[0][0].s)\n    return z\n"),
    );
    acc("b9r10_loop_break_then_root_allowed", &mk_o("    for i in 0i64..3i64 {\n        let x: i64 = o.w.r.b\n        if i > 0i64 {\n            break\n        }\n        if x > 100i64 {\n            break\n        }\n    }\n    let y: i64 = p.b\n    return y\n"));
    // 拒：根实参/同字段 &mut；&mut Vec 接收者；循环控制读根；嵌套数组同字段不同下标
    rej(
        "b9r10_tuple_root_arg_rejected",
        &mk_t("    let z: i64 = t.0.r.bump(p.b)\n    return z\n"),
    );
    rej(
        "b9r10_tuple_same_field_mut_rejected",
        &mk_t("    let z: i64 = t.0.r.add_mut(&mut *t.0.r)\n    return z\n"),
    );
    rej(
        "b9r10_struct_root_arg_rejected",
        &mk_o("    let z: i64 = o.w.r.bump(p.b)\n    return z\n"),
    );
    rej(
        "b9r10_struct_array_root_arg_rejected",
        &mk_o("    let z: i64 = o.arr[0].r.bump(r.b)\n    return z\n"),
    );
    rej(
        "b9r10_mutvec_self_read_rejected",
        &mk_mr("    let z: i64 = mr[0].r.bump(mr[0].r.b + 1i64)\n    return z\n"),
    );
    rej(
        "b9r10_mutvec_mut_other_rejected",
        &mk_mr("    let z: i64 = mr[0].r.add_mut(&mut *mr[0].s)\n    return z\n"),
    );
    rej(
        "b9r10_mutvec_root_arg_rejected",
        &mk_mr("    let z: i64 = mr[0].r.bump(p.b)\n    return z\n"),
    );
    rej("b9r10_loop_continue_root_rejected", &mk_o("    let mut s2: i64 = 0i64\n    for i in 0i64..3i64 {\n        if i > 1i64 {\n            continue\n        }\n        s2 += o.w.r.b + p.b + i\n    }\n    return s2\n"));
    rej("b9r10_loop_cond_break_root_rejected", &mk_o("    for i in 0i64..3i64 {\n        let x: i64 = o.w.r.b\n        if i > 0i64 {\n            break\n        }\n        let z: i64 = p.b\n        if z > 100i64 {\n            break\n        }\n        let y: i64 = x + z\n        if y > 100i64 {\n            break\n        }\n    }\n    return 0\n"));
    rej("b9r10_loop_both_reads_rejected", &mk_o("    loop {\n        let x: i64 = o.w.r.b\n        let y: i64 = p.b\n        if x + y > 0i64 {\n            break\n        }\n    }\n    return 0\n"));
    rej("b9r10_loop_before_w_break_rejected", &mk_o("    loop {\n        if o.w.r.b > 0i64 {\n            break\n        }\n        let y: i64 = p.b\n    }\n    return 0\n"));
    rej("b9r10_loop_root_then_w_after_rejected", &mk_o("    let mut s2: i64 = 0i64\n    loop {\n        s2 += p.b\n        if s2 > 0i64 {\n            break\n        }\n    }\n    let z: i64 = o.w.r.b\n    return z\n"));
    rej("b9r10_for_root_then_w_after_rejected", &mk_o("    let mut s2: i64 = 0i64\n    for i in 0i64..3i64 {\n        s2 += p.b + i\n    }\n    let z: i64 = o.w.r.b\n    return z\n"));
    rej(
        "b9r10_nested_array_same_field_mut_rejected",
        &mk_aa("    let z: i64 = aa[0][0].r.add_mut(&mut *aa[0][1].r)\n    return z\n"),
    );
}

// ---------------------------------------------------------------- B9-R10：无关根实参放行（G1/G4/G5/G8b/G9b/G10–G13/FN5–FN6）；死亡借用根仍保守拒（FP）
/// B9-R10（B9 第十轮；基线 B9-R9 `034556fa`；rustc 1.100.1 对照；**P33 B9 R1–R10 收尾**）：
/// R9 把 G1/G4/G5/G8b/G9b 记为剩余 FP→R10+；R10 修：`lower.rs` 新增函数级 `scan_fn_borrows`（统计
/// 函数体内 `&`/`&mut`/方法接收者/调用实参的借用根次数；match/closure/asm 等未支持表达式 → 关闭放行、
/// 回退 R9 保守），方法调用实参判定：
/// `arg_same_element`（数组接收者）：只读标量字段/下标或 `&mut` 目标，若根**不是**接收者根、且该根
/// 借用**全部**发生在当前调用实参内（`total > arg_bcounts` 则拒；容器初始化里的 `&mut p` 等仍计入）、
/// 且根类型非引用/指针 → 放行（`plain_ok`）；同容器根仍走 R7–R9 规则（`a[_]` 字段模型）。
/// `vec_plain_arg`（Vec 接收者）：标量/只读标量/`&mut` 目标且 `plain_ok`（含 v 的 X3/X4 与曾被借用根
/// X1/X2/X5/X6/X7 仍拒）。
/// 允（rustc 允）：G1 `a[0].r.bump(o.i)`、G4 `v[0].r.bump(o.i)`、G5 `a[0].r.bump(a[0].r.b+o.i)`、G8b
/// `a[0].r.add_mut(&mut o2)`、G9b `v[0].r.add_mut(&mut o2)`、G10 `o.i + 1`、G11 另一数组 `av[0].r.b`、
/// G12 另一数组 `&mut *av[0].s`、G13 `o.r.a`（o 持有无关根 p/q；a 持 r3/s3）、FN5 `o.r.b`、FN6
/// `&mut *o.r`。
/// 保持拒（rustc 拒）：X1/X2/X5/X6/X7（p/q 被 a 初始化借用）；D13/X1s（p.a 被借用 E0503）；Vec
/// X1–X7；AR3/AR15 同字段 `&mut`；`p.b + o.i`（p 被 a 借用 E0503）。
/// B9-R11：F_FN2/F_FN3/dead shared/dead method 四例由上界计数 FP 改为允（借用持有者死亡→NLL 释放；
/// 见 R11 测试）；R10 保留的保守 FP 为「持有者仍活跃的共享借用」`let x=&o; …; x.i`（Rust 共享+读允，
/// Man 仍拒→R12+）与循环内使用持有者（保守视为跨回边活跃）。
#[test]
fn unrelated_root_args_allowed_and_liveness_fp_boundary() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P101 {\n    a: i64,\n    b: i64\n}\nimpl P101 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P101) i64 {\n        self.a += o.a\n        return self.a\n    }\n}\nstruct W101 {\n    r: &mut P101,\n    s: &mut P101\n}\nstruct O101 {\n    i: i64\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P101 = P101(1i64, 2i64)\n    let mut q: P101 = P101(3i64, 4i64)\n    let mut r: P101 = P101(5i64, 6i64)\n    let mut s: P101 = P101(7i64, 8i64)\n    let a: [W101; 2] = [W101(&mut p, &mut q), W101(&mut r, &mut s)]\n    let o: O101 = O101(1i64)\n    let mut o2: P101 = P101(9i64, 10i64)\n{body}}}\n")
    };
    let mkv = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P101 = P101(1i64, 2i64)\n    let mut q: P101 = P101(3i64, 4i64)\n    let mut v: Vec<W101> = vec_new()\n    vec_push(v, W101(&mut p, &mut q))\n    let o: O101 = O101(1i64)\n    let mut o2: P101 = P101(9i64, 10i64)\n{body}}}\n")
    };
    // 允：G1；G4；G5；G8b；G9b；G10
    acc(
        "b9r10_g1_unrelated_scalar_arg_allowed",
        &mk("    let z: i64 = a[0].r.bump(o.i)\n    return z\n"),
    );
    acc(
        "b9r10_g4_vec_unrelated_scalar_allowed",
        &mkv("    let z: i64 = v[0].r.bump(o.i)\n    return z\n"),
    );
    acc(
        "b9r10_g5_unrelated_binary_allowed",
        &mk("    let z: i64 = a[0].r.bump(a[0].r.b + o.i)\n    return z\n"),
    );
    acc(
        "b9r10_g8b_unrelated_mut_arg_allowed",
        &mk("    let z: i64 = a[0].r.add_mut(&mut o2)\n    return z\n"),
    );
    acc(
        "b9r10_g9b_vec_unrelated_mut_arg_allowed",
        &mkv("    let z: i64 = v[0].r.add_mut(&mut o2)\n    return z\n"),
    );
    acc(
        "b9r10_g10_unrelated_expr_allowed",
        &mk("    let z: i64 = a[0].r.bump(o.i + 1i64)\n    return z\n"),
    );
    // 允：G11–G13（另一容器/持有无关根的 W）
    let mk_av = format!("{st}fn main() i64 {{\n    let mut p: P101 = P101(1i64, 2i64)\n    let mut q: P101 = P101(3i64, 4i64)\n    let mut r: P101 = P101(5i64, 6i64)\n    let mut s: P101 = P101(7i64, 8i64)\n    let a: [W101; 2] = [W101(&mut p, &mut q), W101(&mut r, &mut s)]\n    let mut p2: P101 = P101(11i64, 12i64)\n    let mut q2: P101 = P101(13i64, 14i64)\n    let av: [W101; 1] = [W101(&mut p2, &mut q2)]\n{{body}}}}\n");
    acc(
        "b9r10_g11_other_array_read_allowed",
        &mk_av.replace(
            "{body}",
            "    let z: i64 = a[0].r.bump(av[0].r.b + 1i64)\n    return z\n",
        ),
    );
    acc(
        "b9r10_g12_other_array_mut_allowed",
        &mk_av.replace(
            "{body}",
            "    let z: i64 = a[0].r.add_mut(&mut *av[0].s)\n    return z\n",
        ),
    );
    let mk_o = format!("{st}fn main() i64 {{\n    let mut p: P101 = P101(1i64, 2i64)\n    let mut q: P101 = P101(3i64, 4i64)\n    let mut r: P101 = P101(5i64, 6i64)\n    let mut s: P101 = P101(7i64, 8i64)\n    let mut r3: P101 = P101(15i64, 16i64)\n    let mut s3: P101 = P101(17i64, 18i64)\n    let o: W101 = W101(&mut p, &mut q)\n    let a: [W101; 1] = [W101(&mut r3, &mut s3)]\n{{body}}}}\n");
    acc(
        "b9r10_g13_owner_field_read_allowed",
        &mk_o.replace(
            "{body}",
            "    let z: i64 = a[0].r.bump(o.r.a)\n    return z\n",
        ),
    );
    acc(
        "b9r10_fn5_owner_ref_field_read_allowed",
        &mk_o.replace(
            "{body}",
            "    let z: i64 = a[0].r.bump(o.r.b)\n    return z\n",
        ),
    );
    acc(
        "b9r10_fn6_owner_ref_field_mut_allowed",
        &mk_o.replace(
            "{body}",
            "    let z: i64 = a[0].r.add_mut(&mut *o.r)\n    return z\n",
        ),
    );
    // 拒：借用根（rustc 拒）；见 R7/R9/R10 矩阵；此处锁 p.b + o.i 混合
    rej(
        "b9r10_borrowed_root_mixed_rejected",
        &mk("    let z: i64 = a[0].r.bump(p.b + o.i)\n    return z\n"),
    );
    // B9-R11：死亡持有者（o 不再使用）→ NLL 释放 p 借用；原 R10 保守 FP 改为允。
    acc(
        "b9r11_dead_owner_read_allowed",
        &mk_o.replace(
            "{body}",
            "    let z: i64 = a[0].r.bump(p.b)\n    return z\n",
        ),
    );
    acc(
        "b9r11_dead_owner_mut_allowed",
        &mk_o.replace(
            "{body}",
            "    let z: i64 = a[0].r.add_mut(&mut p)\n    return z\n",
        ),
    );
    acc(
        "b9r11_dead_shared_borrow_allowed",
        &mk("    let x: &O101 = &o\n    let z: i64 = a[0].r.bump(o.i)\n    return z\n"),
    );
    acc(
        "b9r11_dead_method_borrow_allowed",
        &mk("    o2.bump(1i64)\n    let z: i64 = a[0].r.bump(o2.a)\n    return z\n"),
    );
}

// ---------------------------------------------------------------- B9-R11：借用持有者 NLL 近似活跃性（死亡持有者放行；活跃共享借用仍保守拒）
/// B9-R11（B9 第十一轮；基线 B9-R10 `9131995e`；rustc 1.100.1 对照；**P34=B9 R11–R20 首轮**）：
/// R10「曾借用」上界导致死亡借用根的 FP：F_FN2/F_FN3（`o=W(&mut p,…)` 后 o 不再使用 → NLL 释放 p 借用；
/// `a[0].r.bump(p.b)` / `add_mut(&mut p)` 应允）、`let x=&o; a[0].r.bump(o.i)`（x 死亡 → 共享借用结束）、
/// `o2.bump(1); a[0].r.bump(o2.a)`（方法借用结束）。R11 在 `lower.rs` 以**持久借用记录（根, 持有者）+
/// 持有者活跃性**替代上界计数：
/// `scan_fn_borrows` 重写为 `PersistScan`：`let` 初始化/赋值的借用归持有者；方法实参借用归接收者根
/// （裸局部接收者归该局部）；自由函数实参归当前持有者或首参裸局部容器；方法接收者借用与其它临时借用
/// 忽略；记录每个局部 `last_use`（Local 出现最大 span.end）与 `loop_used`（循环体内出现/声明）；
/// 未支持表达式（match/closure/asm/format 等）→ disabled 回退 R10 保守。
/// `plain_ok`：根持久借用中**持有者活跃**（持有者==接收者根 / `loop_used` / `last_use > 调用接收者起点`）
/// 的计数减去当前实参借用（`arg_bcounts`）后须为 0；活跃持有者共享借用仍计（保守）。
/// 允（rustc 允）：F_FN2 `o=W(&mut p,…); a=…; a[0].r.bump(p.b)`、F_FN3 同 `&mut p`、dead shared
/// `let x=&o; a[0].r.bump(o.i)`（x 未用）、dead method `o2.bump(1); a[0].r.bump(o2.a)`、
/// `for i { a[0].r.bump(o.i) }`（o 无关）；R10 的 G1/G4/G5/G8b/G9b/G10–G13/FN5/FN6 保持允。
/// 保持拒（rustc 拒）：X1/X2/X5/X6/X7；D13/X1s；`p.b + o.i`；Vec X1–X7；AR3/AR15；R_owner_alive
/// `a[0].r.bump(p.b); let y=o.s.a`（o 活跃 → Rust E0503）；`for { a[0].r.bump(p.b) }`（E0503）。

#[test]
fn dead_borrow_holder_liveness_allowed_and_shared_live_fp_boundary() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P102 {\n    a: i64,\n    b: i64\n}\nimpl P102 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P102) i64 {\n        self.a += o.a\n        return self.a\n    }\n}\nstruct W102 {\n    r: &mut P102,\n    s: &mut P102\n}\nstruct O102 {\n    i: i64\n}\n";
    // o 持有 p/q；a 持有 r3/s3
    let mk_o = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P102 = P102(1i64, 2i64)\n    let mut q: P102 = P102(3i64, 4i64)\n    let mut r3: P102 = P102(15i64, 16i64)\n    let mut s3: P102 = P102(17i64, 18i64)\n    let o: W102 = W102(&mut p, &mut q)\n    let a: [W102; 1] = [W102(&mut r3, &mut s3)]\n{body}}}\n")
    };
    // a 持有 p/q/r/s；o:O102
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P102 = P102(1i64, 2i64)\n    let mut q: P102 = P102(3i64, 4i64)\n    let mut r: P102 = P102(5i64, 6i64)\n    let mut s: P102 = P102(7i64, 8i64)\n    let a: [W102; 2] = [W102(&mut p, &mut q), W102(&mut r, &mut s)]\n    let o: O102 = O102(1i64)\n    let mut o2: P102 = P102(9i64, 11i64)\n{body}}}\n")
    };
    // 允：死亡持有者（F_FN2/F_FN3/dead shared/dead method）；循环内无关根
    acc(
        "b9r11_dead_owner_read_allowed",
        &mk_o("    let z: i64 = a[0].r.bump(p.b)\n    return z\n"),
    );
    acc(
        "b9r11_dead_owner_mut_allowed",
        &mk_o("    let z: i64 = a[0].r.add_mut(&mut p)\n    return z\n"),
    );
    acc(
        "b9r11_dead_shared_borrow_allowed",
        &mk("    let x: &O102 = &o\n    let z: i64 = a[0].r.bump(o.i)\n    return z\n"),
    );
    acc(
        "b9r11_dead_method_borrow_allowed",
        &mk("    o2.bump(1i64)\n    let z: i64 = a[0].r.bump(o2.a)\n    return z\n"),
    );
    acc("b9r11_for_unrelated_arg_allowed", &mk("    for i in 0i64..2i64 {\n        let z: i64 = a[0].r.bump(o.i)\n        if z > 100i64 {\n            break\n        }\n    }\n    return 0\n"));
    // 拒（rustc 拒）：o 活跃（o.s 后用）→ E0503；循环内借用根 → E0503；混合
    rej(
        "b9r11_owner_alive_read_rejected",
        &mk_o("    let z: i64 = a[0].r.bump(p.b)\n    let y: i64 = o.s.a\n    return z + y\n"),
    );
    rej("b9r11_for_borrowed_arg_rejected", &mk("    for i in 0i64..2i64 {\n        let z: i64 = a[0].r.bump(p.b)\n        if z > 100i64 {\n            break\n        }\n    }\n    return 0\n"));
    rej(
        "b9r11_borrowed_root_mixed_rejected",
        &mk("    let z: i64 = a[0].r.bump(p.b + o.i)\n    return z\n"),
    );
}

// ---------------------------------------------------------------- B9-R12：借用种类区分（活跃共享借用 + 只读放行；活跃可变/共享+&mut 拒）
/// B9-R12（B9 第十二轮；基线 B9-R11 `25d6e991`；rustc 1.100.1 对照；**P34=B9 R11–R20**）：
/// R11 活跃持有者一律计 → `let x=&o; a[0].r.bump(o.i); let y=x.i` 为保守 FP（Rust 共享+读允）。
/// 修（`crates/l-mir/src/lower.rs` R21）：`PersistScan` 持久借用记录增**借用种类**（`Unary Ref`=shared /
/// `RefMut`=mut）；`plain_ok(x, need_mut)`：数组接收者只读访问（`need_mut=false`）只与活跃**可变**借用
/// 冲突；`&mut` 访问（`need_mut=true`）与任何活跃借用冲突；Vec 仍用 R10 上界（不变）。
/// 允（rustc 允）：`let x=&o; a[0].r.bump(o.i); let y=x.i`、`o.i + 1`、`for { a[0].r.bump(o.i) }`
/// （x 循环后用）、`let x=&o2; a[0].r.bump(o2.a); let y=x.a`；R11 的 F_FN2/F_FN3/dead shared/dead method
/// 与 R10 G1/G4/G5/G8b/G9b/G10–G13 保持允。
/// 拒（rustc 拒）：`let x=&mut o2; a[0].r.bump(o2.a); let y=x.a`（活跃可变借用 + 读 → E0503）；
/// `let x=&o2; a[0].r.add_mut(&mut o2); let y=x.a`（共享 + `&mut` → E0502）；`let x=&o; a[0].r.bump(p.b);
/// let y=x.i`（p 被 a 可变借用 → E0503）；`o` 活跃 `a[0].r.bump(p.b); let y=o.s.a`（E0503）；X1/X2/X5/X6/X7；
/// Vec X1–X7；AR3/AR15；`p.b + o.i`。
/// 剩余保守 FP（→R13+）：Vec 接收者共享借用+读（`let x=&o; v[0].r.bump(o.i); let y=x.i`；Vec 仍用 R10
/// 上界全计数 → 拒；Rust 允）；循环内使用可变持有者保守视为跨回边活跃。
#[test]
fn live_shared_borrow_read_allowed_and_live_mut_or_mut_access_rejected() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P103 {\n    a: i64,\n    b: i64\n}\nimpl P103 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P103) i64 {\n        self.a += o.a\n        return self.a\n    }\n}\nstruct W103 {\n    r: &mut P103,\n    s: &mut P103\n}\nstruct O103 {\n    i: i64\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P103 = P103(1i64, 2i64)\n    let mut q: P103 = P103(3i64, 4i64)\n    let mut r: P103 = P103(5i64, 6i64)\n    let mut s: P103 = P103(7i64, 8i64)\n    let a: [W103; 2] = [W103(&mut p, &mut q), W103(&mut r, &mut s)]\n    let o: O103 = O103(1i64)\n    let mut o2: P103 = P103(9i64, 10i64)\n{body}}}\n")
    };
    // 允：活跃共享借用 + 只读（read / binary / loop / o2）
    acc("b9r12_live_shared_read_allowed", &mk("    let x: &O103 = &o\n    let z: i64 = a[0].r.bump(o.i)\n    let y: i64 = x.i\n    return z + y\n"));
    acc("b9r12_live_shared_binary_allowed", &mk("    let x: &O103 = &o\n    let z: i64 = a[0].r.bump(o.i + 1i64)\n    let y: i64 = x.i\n    return z + y\n"));
    acc("b9r12_live_shared_loop_allowed", &mk("    let x: &O103 = &o\n    for i in 0i64..2i64 {\n        let z: i64 = a[0].r.bump(o.i)\n        if z > 100i64 {\n            break\n        }\n    }\n    let y: i64 = x.i\n    return y\n"));
    acc("b9r12_live_shared_o2_allowed", &mk("    let x: &P103 = &o2\n    let z: i64 = a[0].r.bump(o2.a)\n    let y: i64 = x.a\n    return z + y\n"));
    // 拒：活跃可变借用 + 读；共享 + &mut；共享无关 + 读被 a 借用的根；o 活跃
    rej("b9r12_live_mut_read_rejected", &mk("    let x: &mut P103 = &mut o2\n    let z: i64 = a[0].r.bump(o2.a)\n    let y: i64 = x.a\n    return z + y\n"));
    rej("b9r12_live_shared_mut_arg_rejected", &mk("    let x: &P103 = &o2\n    let z: i64 = a[0].r.add_mut(&mut o2)\n    let y: i64 = x.a\n    return z + y\n"));
    rej("b9r12_live_shared_borrowed_root_read_rejected", &mk("    let x: &O103 = &o\n    let z: i64 = a[0].r.bump(p.b)\n    let y: i64 = x.i\n    return z + y\n"));
    rej(
        "b9r12_owner_alive_read_rejected",
        &mk("    let z: i64 = a[0].r.bump(p.b)\n    let y: i64 = o.i\n    return z + y\n"),
    );
}

// ---------------------------------------------------------------- B9-R13：Vec 共享借用+只读放行（可变借用仍 R10 上界；Vec 死亡可变持有者保守 FP→R14+）
/// B9-R13（B9 第十三轮；基线 B9-R12 `f0b5d74c`；rustc 1.100.1 对照；**P34=B9 R11–R20**）：
/// R12 数组已按借用种类区分，但 Vec 仍用 R10 全计数 → `let x=&o; v[0].r.bump(o.i); let y=x.i` 等
/// 「Vec 共享借用 + 只读」保守 FP（Rust 共享+读允）。修（`crates/l-mir/src/lower.rs` R21）：
/// 新增 `borrow_all_mut_counts`（全部可变借用根计数：RefMut/方法接收者；不含共享借用）；Vec 分支
/// 只读访问用 `all_mut_counts`（活跃共享借用不冲突）；`&mut` 访问用 `all_mut_counts + 活跃共享借用`；
/// 可变借用仍 R10 上界（含当前实参；`&mut Vec` 别名/嵌套容器 VX1/VX2/VX5/Z11 保持拒）；`arg_bcounts`
/// 仍全计数用于减当前实参。
/// 允（rustc 允）：`let x=&o; v[0].r.bump(o.i); let y=x.i`、`o.i + 1`、`for { v[0].r.bump(o.i) }`
/// （x 循环后用）、`let x=&o2; v[0].r.bump(o2.a); let y=x.a`、dead shared `let x=&o; v[0].r.bump(o.i)`
/// （x 未用）、G4/G9b；数组 R11/R12 全部用例保持。
/// 拒（rustc 拒）：`let x=&o2; v[0].r.add_mut(&mut o2); let y=x.a`（共享+`&mut` → E0502）；
/// `let x=&mut o2; v[0].r.bump(o2.a); let y=x.a`（活跃可变+读 → E0503）；`o` 活跃 `v[0].r.bump(p.b);
/// let y=o.s.a`（E0503）；Vec X1/X2/X5/X6/X7、X3/X4、AR3/AR15；数组 X1/X2/X5/X6/X7 等保持拒。
/// B9-R16：Vec 死亡可变持有者（o 未用）已修→允；容器借入/逃逸/活跃仍拒（见 R16 测试）。
/// 保守 FP（→R15+；R14 改修结构兄弟字段，Vec 不变）：Vec 死亡可变持有者 `o=W(&mut p,…); v=…; v[0].r.bump(p.b)`（o 不再用 → Rust NLL
/// 释放；Vec 仍 R10 可变上界 → 拒）；Vec 可变持有者在循环内使用保守。
#[test]
fn vec_shared_read_allowed_and_mut_conservative() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P104 {\n    a: i64,\n    b: i64\n}\nimpl P104 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P104) i64 {\n        self.a += o.a\n        return self.a\n    }\n}\nstruct W104 {\n    r: &mut P104,\n    s: &mut P104\n}\nstruct O104 {\n    i: i64\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P104 = P104(1i64, 2i64)\n    let mut q: P104 = P104(3i64, 4i64)\n    let mut v: Vec<W104> = vec_new()\n    vec_push(v, W104(&mut p, &mut q))\n    let o: O104 = O104(1i64)\n    let mut o2: P104 = P104(9i64, 10i64)\n{body}}}\n")
    };
    // 允：Vec 共享借用 + 只读 / 死共享 / G4 / G9b
    acc("b9r13_vec_live_shared_read_allowed", &mk("    let x: &O104 = &o\n    let z: i64 = v[0].r.bump(o.i)\n    let y: i64 = x.i\n    return z + y\n"));
    acc("b9r13_vec_live_shared_binary_allowed", &mk("    let x: &O104 = &o\n    let z: i64 = v[0].r.bump(o.i + 1i64)\n    let y: i64 = x.i\n    return z + y\n"));
    acc("b9r13_vec_live_shared_loop_allowed", &mk("    let x: &O104 = &o\n    for i in 0i64..2i64 {\n        let z: i64 = v[0].r.bump(o.i)\n        if z > 100i64 {\n            break\n        }\n    }\n    let y: i64 = x.i\n    return y\n"));
    acc("b9r13_vec_live_shared_o2_allowed", &mk("    let x: &P104 = &o2\n    let z: i64 = v[0].r.bump(o2.a)\n    let y: i64 = x.a\n    return z + y\n"));
    acc(
        "b9r13_vec_dead_shared_read_allowed",
        &mk("    let x: &O104 = &o\n    let z: i64 = v[0].r.bump(o.i)\n    return z\n"),
    );
    acc(
        "b9r13_vec_g4_allowed",
        &mk("    let z: i64 = v[0].r.bump(o.i)\n    return z\n"),
    );
    acc(
        "b9r13_vec_g9b_allowed",
        &mk("    let z: i64 = v[0].r.add_mut(&mut o2)\n    return z\n"),
    );
    // 拒：共享 + &mut；活跃可变 + 读；Vec X1/X2/X5/X6/X7；自读；跨字段
    rej("b9r13_vec_live_shared_mut_arg_rejected", &mk("    let x: &P104 = &o2\n    let z: i64 = v[0].r.add_mut(&mut o2)\n    let y: i64 = x.a\n    return z + y\n"));
    rej("b9r13_vec_live_mut_read_rejected", &mk("    let x: &mut P104 = &mut o2\n    let z: i64 = v[0].r.bump(o2.a)\n    let y: i64 = x.a\n    return z + y\n"));
    rej(
        "b9r13_vec_root_read_rejected",
        &mk("    let z: i64 = v[0].r.bump(p.b)\n    return z\n"),
    );
    rej(
        "b9r13_vec_root_read2_rejected",
        &mk("    let z: i64 = v[0].r.bump(q.b)\n    return z\n"),
    );
    rej(
        "b9r13_vec_root_mut_rejected",
        &mk("    let z: i64 = v[0].r.add_mut(&mut p)\n    return z\n"),
    );
    rej(
        "b9r13_vec_root_mut2_rejected",
        &mk("    let z: i64 = v[0].r.add_mut(&mut q)\n    return z\n"),
    );
    rej(
        "b9r13_vec_root_field_rejected",
        &mk("    let z: i64 = v[0].r.bump(p.a)\n    return z\n"),
    );
    rej(
        "b9r13_vec_self_read_rejected",
        &mk("    let z: i64 = v[0].r.bump(v[0].r.b + 1i64)\n    return z\n"),
    );
    rej(
        "b9r13_vec_self_mut_rejected",
        &mk("    let z: i64 = v[0].r.add_mut(&mut *v[0].s)\n    return z\n"),
    );
    rej(
        "b9r13_vec_owner_alive_rejected",
        &mk("    let z: i64 = v[0].r.bump(p.b)\n    let y: i64 = o.i\n    return z + y\n"),
    );
}

// ---------------------------------------------------------------- B9-R14：结构字段兄弟区（`sa.arr[0].r` vs `sa.w.r`）放行；同元素/跨界仍拒
/// B9-R14（B9 第十四轮；基线 B9-R13 `af95bbff`；rustc 1.100.1 对照；**P34=B9 R11–R20**）：
/// 结构体内数组字段上的元素接收者与**另一字段**（兄弟区）互斥借用：Rust 字段模型允许「`sa.arr[0].r`
/// 可变借用 + 读/`&mut` `sa.w.r`（或 `sa.w.s`）」；R13 及以前 `arg_same_element` 仅按同根/下标数判
/// → `sa.arr[0].r.bump(sa.w.r.b)`、`sa.arr[0].r.add_mut(&mut *sa.w.r)` 被保守拒（FP）。
/// 修（`crates/l-mir/src/lower.rs` R21）：`place_segments`（根 + 完整段序列：`f:` 字段/`i:` 下标/`d` 解引用）；
/// `arg_same_element` 增 `recv_first`（接收者根后首段）与 `sibling`：同根、根后首段不同（如 `f:arr` vs `f:w`）
/// → 只读 Field/Index 与 `&mut` 目标放行；同首段仍按原规则（同元素同字段拒、不同字段允）。
/// 允（rustc 允）：`sa.arr[0].r.bump(sa.w.r.b)` / `sa.w.s.b` / `sa.w.r.b + 1`、`sa.arr[1].r.bump(sa.w.r.b)`、
/// `sa.arr[0].r.add_mut(&mut *sa.w.r)` / `&mut *sa.w.s`；`sa.arr[0].r.bump(sa.arr[1].r.b)`、
/// `sa.arr[0].r.bump(sa.arr[0].r.b + 1)`、`sa.arr[0].r.bump(sa.arr2[0].r.b)`、`sa.w.r.bump(sa.w.r.b + 1)`、
/// `sa.w.r.bump(sa.arr[0].r.b)` 保持允；数组/R11–R13 全部用例保持。
/// 拒（rustc 拒）：`sa.arr[0].r.bump(p.b)`（E0503）、`sa.arr[0].r.add_mut(&mut p)`（E0499）、
/// `sa.arr[0].r.add_mut(&mut p3)`（p3 在 sa.w；E0499）、`sa.arr[0].r.add_mut(&mut *sa.arr[1].r)`（E0499）、
/// `sa.arr[0].r.add_mut(&mut *sa.arr[0].r)`（E0499）、`sa.w.r.bump(p3.b)`（E0503）；a[0]/a[1] 跨索引等保持。
/// B9-R15：`sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)` 已修（`same_place` 增下标前字段前缀 → 允）。
/// B9-R16：Vec 死亡可变持有者已修。
/// B9-R17：`sa.w.r.add_mut(&mut *sa.arr[0].r)` 已修（`Borrow.origin` 首段字段互斥 → 允）。
#[test]
fn struct_sibling_field_receiver_allowed_and_same_element_mut_rejected() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P105 {\n    a: i64,\n    b: i64\n}\nimpl P105 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P105) i64 {\n        self.a += o.a\n        return self.a\n    }\n}\nstruct W105 {\n    r: &mut P105,\n    s: &mut P105\n}\nstruct SA105 {\n    arr: [W105; 2],\n    arr2: [W105; 2],\n    w: W105\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P105 = P105(1i64, 2i64)\n    let mut q: P105 = P105(3i64, 4i64)\n    let mut r: P105 = P105(5i64, 6i64)\n    let mut s: P105 = P105(7i64, 8i64)\n    let mut p3: P105 = P105(11i64, 12i64)\n    let mut q3: P105 = P105(13i64, 14i64)\n    let mut p4: P105 = P105(21i64, 22i64)\n    let mut q4: P105 = P105(23i64, 24i64)\n    let mut p5: P105 = P105(31i64, 32i64)\n    let mut q5: P105 = P105(33i64, 34i64)\n    let sa: SA105 = SA105([W105(&mut p, &mut q), W105(&mut r, &mut s)], [W105(&mut p4, &mut q4), W105(&mut p5, &mut q5)], W105(&mut p3, &mut q3))\n{body}}}\n")
    };
    // 允：兄弟字段（w）只读 / 兄弟字段 W.s / 二元 / 另一元素 / 兄弟 &mut；既有自读/跨索引/arr2 读保持
    acc(
        "b9r14_sibling_read_allowed",
        &mk("    let z: i64 = sa.arr[0].r.bump(sa.w.r.b)\n    return z\n"),
    );
    acc(
        "b9r14_sibling_s_read_allowed",
        &mk("    let z: i64 = sa.arr[0].r.bump(sa.w.s.b)\n    return z\n"),
    );
    acc(
        "b9r14_sibling_read_binary_allowed",
        &mk("    let z: i64 = sa.arr[0].r.bump(sa.w.r.b + 1i64)\n    return z\n"),
    );
    acc(
        "b9r14_sibling_other_index_allowed",
        &mk("    let z: i64 = sa.arr[1].r.bump(sa.w.r.b)\n    return z\n"),
    );
    acc(
        "b9r14_sibling_mut_allowed",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.w.r)\n    return z\n"),
    );
    acc(
        "b9r14_sibling_mut_s_allowed",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.w.s)\n    return z\n"),
    );
    acc(
        "b9r14_self_read_allowed",
        &mk("    let z: i64 = sa.arr[0].r.bump(sa.arr[0].r.b + 1i64)\n    return z\n"),
    );
    acc(
        "b9r14_cross_index_read_allowed",
        &mk("    let z: i64 = sa.arr[0].r.bump(sa.arr[1].r.b)\n    return z\n"),
    );
    acc(
        "b9r14_cross_array_read_allowed",
        &mk("    let z: i64 = sa.arr[0].r.bump(sa.arr2[0].r.b)\n    return z\n"),
    );
    acc(
        "b9r14_w_self_allowed",
        &mk("    let z: i64 = sa.w.r.bump(sa.w.r.b + 1i64)\n    return z\n"),
    );
    acc(
        "b9r14_w_receiver_arr_arg_allowed",
        &mk("    let z: i64 = sa.w.r.bump(sa.arr[0].r.b)\n    return z\n"),
    );
    // 拒：借根 p/q/p3；同元素 / 同字段跨索引 &mut；w 根读
    rej(
        "b9r14_borrowed_root_p_rejected",
        &mk("    let z: i64 = sa.arr[0].r.bump(p.b)\n    return z\n"),
    );
    rej(
        "b9r14_borrowed_root_q_rejected",
        &mk("    let z: i64 = sa.arr[0].r.bump(q.b)\n    return z\n"),
    );
    rej(
        "b9r14_borrowed_root_p3_rejected",
        &mk("    let z: i64 = sa.arr[0].r.bump(p3.b)\n    return z\n"),
    );
    rej(
        "b9r14_borrowed_root_q3_rejected",
        &mk("    let z: i64 = sa.arr[0].r.bump(q3.b)\n    return z\n"),
    );
    rej(
        "b9r14_w_root_rejected",
        &mk("    let z: i64 = sa.w.r.bump(p3.b)\n    return z\n"),
    );
    rej(
        "b9r14_mut_root_p_rejected",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut p)\n    return z\n"),
    );
    rej(
        "b9r14_mut_root_p3_rejected",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut p3)\n    return z\n"),
    );
    rej(
        "b9r14_mut_self_rejected",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr[0].r)\n    return z\n"),
    );
    rej(
        "b9r14_mut_other_index_rejected",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr[1].r)\n    return z\n"),
    );
    // 保守 FP（rustc 允、Man 拒→R15+）：w 接收者 + arr &mut；arr vs arr2 &mut（同字段名、下标前字段不同）
}

// ---------------------------------------------------------------- B9-R15：同字段名跨数组字段（`arr` vs `arr2`）互斥借用放行；同数组跨索引/同元素 &mut 仍拒
/// B9-R15（B9 第十五轮；基线 B9-R14 `6d6c3e4a`；rustc 1.100.1 对照；**P34=B9 R11–R20**）：
/// R14 以「根后首段不同」放行结构兄弟字段；但 `same_place` 只按「同根+同下标数」判同元素，忽略
/// 下标前字段 → `sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)`（同字段名 `r`、`arr` vs `arr2` 不同字段）
/// 被误判同元素而拒（Rust 允：互斥字段）。修（`crates/l-mir/src/lower.rs` R21）：`same_place` 增加
/// **下标前字段前缀**比较（`recv_prefix`，`place_segments` 在首个 `i:` 前的前缀）；前缀不同 → 非同一
/// 元素（交由 `sibling`/`plain_ok` 判）；前缀相同仍按原规则（同元素同字段 `&mut` 拒、不同字段允、
/// 跨索引同字段 `&mut` 拒）。
/// 允（rustc 允）：`sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)` / `sa.arr2[1].r` / `sa.arr2[0].s`、
/// `sa.arr[1].r.add_mut(&mut *sa.arr2[0].r)`、`sa.arr2[0].r.add_mut(&mut *sa.arr[0].r)`；R14 兄弟字段
/// （`sa.w`）/自读/跨索引读/跨数组读全部保持允。
/// 拒（rustc 拒）：同元素同字段 `sa.arr[0].r.add_mut(&mut *sa.arr[0].r)`（E0499）、跨索引同字段
/// `sa.arr[0].r.add_mut(&mut *sa.arr[1].r)`（E0499）、`sa.arr[0].r.bump(p.b)`（E0503）、`sa.w.r.bump(p3.b)`
/// （E0503）；R14 全部拒保持。
/// 保守 FP（→R16+）：`sa.w.r.add_mut(&mut *sa.arr[0].r)`（Rust 允；Man 借用检查器根 sa 借 p3 后再借 sa）；
/// Vec 死亡可变持有者/循环可变持有者（R13 边界保留）。
#[test]
fn same_field_name_cross_array_field_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P106 {\n    a: i64,\n    b: i64\n}\nimpl P106 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P106) i64 {\n        self.a += o.a\n        return self.a\n    }\n}\nstruct W106 {\n    r: &mut P106,\n    s: &mut P106\n}\nstruct SA106 {\n    arr: [W106; 2],\n    arr2: [W106; 2],\n    w: W106\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P106 = P106(1i64, 2i64)\n    let mut q: P106 = P106(3i64, 4i64)\n    let mut r: P106 = P106(5i64, 6i64)\n    let mut s: P106 = P106(7i64, 8i64)\n    let mut p3: P106 = P106(11i64, 12i64)\n    let mut q3: P106 = P106(13i64, 14i64)\n    let mut p4: P106 = P106(21i64, 22i64)\n    let mut q4: P106 = P106(23i64, 24i64)\n    let mut p5: P106 = P106(31i64, 32i64)\n    let mut q5: P106 = P106(33i64, 34i64)\n    let sa: SA106 = SA106([W106(&mut p, &mut q), W106(&mut r, &mut s)], [W106(&mut p4, &mut q4), W106(&mut p5, &mut q5)], W106(&mut p3, &mut q3))\n{body}}}\n")
    };
    // 允：arr vs arr2 不同字段、同字段名 r、不同/相同索引
    acc(
        "b9r15_arr_mut_arr2_allowed",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)\n    return z\n"),
    );
    acc(
        "b9r15_arr_mut_arr2_other_allowed",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr2[1].r)\n    return z\n"),
    );
    acc(
        "b9r15_arr1_mut_arr2_allowed",
        &mk("    let z: i64 = sa.arr[1].r.add_mut(&mut *sa.arr2[0].r)\n    return z\n"),
    );
    acc(
        "b9r15_arr2_mut_arr_allowed",
        &mk("    let z: i64 = sa.arr2[0].r.add_mut(&mut *sa.arr[0].r)\n    return z\n"),
    );
    acc(
        "b9r15_arr_mut_arr2_s_allowed",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr2[0].s)\n    return z\n"),
    );
    acc(
        "b9r15_arr_cross_read_allowed",
        &mk("    let z: i64 = sa.arr[0].r.bump(sa.arr2[0].r.b)\n    return z\n"),
    );
    acc(
        "b9r15_sibling_read_allowed",
        &mk("    let z: i64 = sa.arr[0].r.bump(sa.w.r.b)\n    return z\n"),
    );
    acc(
        "b9r15_self_read_allowed",
        &mk("    let z: i64 = sa.arr[0].r.bump(sa.arr[0].r.b + 1i64)\n    return z\n"),
    );
    acc(
        "b9r15_cross_index_read_allowed",
        &mk("    let z: i64 = sa.arr[0].r.bump(sa.arr[1].r.b)\n    return z\n"),
    );
    // 拒：同元素同字段；跨索引同字段；借根；w 根；R14 拒保持
    rej(
        "b9r15_mut_self_rejected",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr[0].r)\n    return z\n"),
    );
    rej(
        "b9r15_mut_other_index_rejected",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr[1].r)\n    return z\n"),
    );
    rej(
        "b9r15_mut_root_p_rejected",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut p)\n    return z\n"),
    );
    rej(
        "b9r15_borrowed_root_p_rejected",
        &mk("    let z: i64 = sa.arr[0].r.bump(p.b)\n    return z\n"),
    );
    rej(
        "b9r15_borrowed_root_q_rejected",
        &mk("    let z: i64 = sa.arr[0].r.bump(q.b)\n    return z\n"),
    );
    rej(
        "b9r15_w_root_rejected",
        &mk("    let z: i64 = sa.w.r.bump(p3.b)\n    return z\n"),
    );
    rej(
        "b9r15_mut_root_p3_rejected",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut p3)\n    return z\n"),
    );
    // 保守 FP（rustc 允、Man 拒→R16+）：w 接收者 + arr &mut
}

// ---------------------------------------------------------------- B9-R16：Vec 死亡可变持有者放行；逃逸/被借/后续使用/容器别名仍拒
/// B9-R16（B9 第十六轮；基线 B9-R15 `f2757418`；rustc 1.100.1 对照；**P34=B9 R11–R20**）：
/// R13 Vec 可变借用仍按 R10 全量计数 → `let o: W = W(&mut p,&mut q); let mut v=…; vec_push(v,W(&mut r3,&mut s3));
/// v[0].r.bump(p.b)`（o 未用 → Rust 允：NLL 下 o 的借用已死）被保守拒（FP）。
/// 修（`crates/l-mir/src/lower.rs` R21）：PersistScan 增 `escaped`（裸局部出现于实参/`&`/`&mut`/返回/赋值目标/
/// 非字段只读链 → 逃逸）；数组/Vec 统一用持久持有者活跃性：持有者 = 接收者根 / 逃逸 / 循环内使用 / 文本最后
/// 使用晚于本调用；只读只与活跃可变冲突、`&mut` 与任何活跃借用冲突；当前实参由 arg_bcounts 抵消。
/// 允（rustc 允）：`let o=W(&mut p,&mut q)` 未用（o 死）→ `v[0].r.bump(p.b)` / `p.b+q.b` / `add_mut(&mut p)`；
/// `let y=o.s.a` 在调用**前**读（o 最后使用在前 → 死）；循环内调用而 o 未用（`let o` 在循环外且未用）；
/// 容器自建 `vec_push(v, W(&mut r3,&mut s3))` 的 r3/s3 不影响 p。
/// 拒（rustc 拒）：`vec_push(v,o)` 移动（o 逃逸 → E0503）；`let x=&o; … x.s.a` 借出（o 逃逸 → E0503）；
/// `o.s.a` 在调用后读（o 活跃 → E0503）；循环后读 `o.s.a`（活跃 → E0503）；`mr=&mut v` 容器别名（`vec_push`/`mr` 逃逸）；
/// `v[0].r.bump(p.b)` 且 p 经 `vec_push(v,W(&mut p,…))` 借入（容器借 → 仍拒）；`v[0].r.bump(v[0].r.b)` 自读。
/// 保守 FP（→R17+）：`sa.w.r.add_mut(&mut *sa.arr[0].r)`（Rust 允；Man 借用检查器根 sa 借 p3 后再借 sa）。
#[test]
fn vec_dead_holder_liveness_and_escape_conservative() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P107 {\n    a: i64,\n    b: i64\n}\nimpl P107 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P107) i64 {\n        self.a += o.a\n        return self.a\n    }\n}\nstruct W107 {\n    r: &mut P107,\n    s: &mut P107\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P107 = P107(1i64, 2i64)\n    let mut q: P107 = P107(3i64, 4i64)\n    let mut r3: P107 = P107(21i64, 22i64)\n    let mut s3: P107 = P107(23i64, 24i64)\n{body}}}\n")
    };
    // 允：o 未用（死）；调用前读 o；循环内调用且 o 未用
    acc("b9r16_vec_dead_owner_read_allowed", &mk("    let o: W107 = W107(&mut p, &mut q)\n    let mut v: Vec<W107> = vec_new()\n    vec_push(v, W107(&mut r3, &mut s3))\n    let z: i64 = v[0].r.bump(p.b)\n    return z\n"));
    acc("b9r16_vec_dead_owner_binary_allowed", &mk("    let o: W107 = W107(&mut p, &mut q)\n    let mut v: Vec<W107> = vec_new()\n    vec_push(v, W107(&mut r3, &mut s3))\n    let z: i64 = v[0].r.bump(p.b + q.b)\n    return z\n"));
    acc("b9r16_vec_dead_owner_mut_allowed", &mk("    let o: W107 = W107(&mut p, &mut q)\n    let mut v: Vec<W107> = vec_new()\n    vec_push(v, W107(&mut r3, &mut s3))\n    let z: i64 = v[0].r.add_mut(&mut p)\n    return z\n"));
    acc("b9r16_vec_owner_read_before_allowed", &mk("    let o: W107 = W107(&mut p, &mut q)\n    let y: i64 = o.s.a\n    let mut v: Vec<W107> = vec_new()\n    vec_push(v, W107(&mut r3, &mut s3))\n    let z: i64 = v[0].r.bump(p.b)\n    return z + y\n"));
    acc("b9r16_vec_loop_owner_unused_allowed", &mk("    let mut p2: P107 = P107(11i64, 12i64)\n    let mut q2: P107 = P107(13i64, 14i64)\n    let o: W107 = W107(&mut p2, &mut q2)\n    let mut v: Vec<W107> = vec_new()\n    vec_push(v, W107(&mut r3, &mut s3))\n    let mut i: i64 = 0i64\n    let mut acc: i64 = 0i64\n    while i < 2i64 {\n        let z: i64 = v[0].r.bump(p2.b)\n        acc += z\n        i += 1i64\n    }\n    return acc\n"));
    // 拒：移动逃逸；借出逃逸；调用后读（活跃）；循环后读；容器别名；容器借入；自读
    rej("b9r16_vec_escaped_move_rejected", &mk("    let o: W107 = W107(&mut p, &mut q)\n    let mut v: Vec<W107> = vec_new()\n    vec_push(v, o)\n    let z: i64 = v[0].r.bump(p.b)\n    return z\n"));
    rej("b9r16_vec_borrowed_owner_rejected", &mk("    let o: W107 = W107(&mut p, &mut q)\n    let x: &W107 = &o\n    let mut v: Vec<W107> = vec_new()\n    vec_push(v, W107(&mut r3, &mut s3))\n    let z: i64 = v[0].r.bump(p.b)\n    let y: i64 = x.s.a\n    return z + y\n"));
    rej("b9r16_vec_owner_alive_rejected", &mk("    let o: W107 = W107(&mut p, &mut q)\n    let mut v: Vec<W107> = vec_new()\n    vec_push(v, W107(&mut r3, &mut s3))\n    let z: i64 = v[0].r.bump(p.b)\n    let y: i64 = o.s.a\n    return z + y\n"));
    rej("b9r16_vec_loop_owner_alive_rejected", &mk("    let mut p2: P107 = P107(11i64, 12i64)\n    let mut q2: P107 = P107(13i64, 14i64)\n    let o: W107 = W107(&mut p2, &mut q2)\n    let mut v: Vec<W107> = vec_new()\n    vec_push(v, W107(&mut r3, &mut s3))\n    let mut i: i64 = 0i64\n    let mut acc: i64 = 0i64\n    while i < 2i64 {\n        let z: i64 = v[0].r.bump(p2.b)\n        acc += z\n        i += 1i64\n    }\n    let y: i64 = o.s.a\n    return acc + y\n"));
    rej("b9r16_vec_mr_alias_rejected", &mk("    let mut v: Vec<W107> = vec_new()\n    vec_push(v, W107(&mut p, &mut q))\n    let mr: &mut Vec<W107> = &mut v\n    let z: i64 = mr[0].r.bump(p.b)\n    return z\n"));
    rej("b9r16_vec_root_borrowed_rejected", &mk("    let mut v: Vec<W107> = vec_new()\n    vec_push(v, W107(&mut p, &mut q))\n    let z: i64 = v[0].r.bump(p.b)\n    return z\n"));
    rej("b9r16_vec_self_read_rejected", &mk("    let o: W107 = W107(&mut p, &mut q)\n    let mut v: Vec<W107> = vec_new()\n    vec_push(v, W107(&mut r3, &mut s3))\n    let z: i64 = v[0].r.bump(v[0].r.b)\n    return z\n"));
}

// ---------------------------------------------------------------- B9-R17：字段引用链兄弟区 `&mut`——`sa.w.r.add_mut(&mut *sa.arr[0].r)` 等放行；同字段/同元素/借根仍拒
/// B9-R17（B9 第十七轮；基线 B9-R16 `8abe93ea`；rustc 1.100.1 对照；**P34=B9 R11–R20**）：
/// 接收者 `sa.w.r`（&mut 字段）自动重借用把事实挂到根 p3、祖先 sa（origin=[Field w, Field r]）；
/// 实参 `&mut *sa.arr[0].r` 新借用 root=sa、path 首段 Field(arr)。B7-R3「容器借用 vs 元素借用」按
/// 祖先首段=sa 判冲突 → `sa.w.r.add_mut(&mut *sa.arr[0].r)`、`sa.arr[0].r.add_mut(&mut *sa.w.r)` 被保守拒（FP）。
/// 修（`crates/l-borrow/src/{lib.rs,check.rs}` R21）：`Borrow` 增 `origin`（祖先→根字段来源路径，Deref 前）；
/// B7-R3 条件增：新借用首段与既有事实 `origin` 首段均为 Field 且不同 → 不同字段兄弟区，不冲突。
/// 允（rustc 允）：`sa.w.r.add_mut(&mut *sa.arr[0].r)` / `&mut *sa.arr[0].s`、`sa.arr[0].r.add_mut(&mut *sa.w.r)` /
/// `&mut *sa.w.s`、`sa.w.r.add_mut(&mut *sa.w.s)`、`sa.arr[0].r.add_mut(&mut *sa.arr[0].s)`、
/// `sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)`（R15 保持）、`sa.w.r.bump(sa.arr[0].r.b)` / 反向（R14/R15 保持）。
/// 拒（rustc 拒）：`sa.w.r.add_mut(&mut *sa.w.r)`（E0499 同字段）；`sa.arr[0].r.add_mut(&mut *sa.arr[0].r)`
/// （E0499 同元素）；`sa.arr[0].r.add_mut(&mut *sa.arr[1].r)`（E0499 跨索引）；`sa.arr[0].r.bump(p.b)`（E0503）；
/// `sa.w.r.bump(p3.b)`（E0503）；`sa.w.r.add_mut(&mut p3)`（E0499）；B7-R3 容器整体借用/替换（`&sv`/`&sv.v`/
/// `sv.v = …`/`sv = …`；R3 回归）保持拒；B9-R2 S7/S7d/S7g 保持；R11–R16 全部保持。
/// 保守 FP（→R18+）：本轮未发现新 FP（w→arr &mut 收口）；R7–R16 其余边界保留。
#[test]
fn sibling_field_mut_borrow_origin_disjoint() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P108 {\n    a: i64,\n    b: i64\n}\nimpl P108 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P108) i64 {\n        self.a += o.a\n        return self.a\n    }\n}\nstruct W108 {\n    r: &mut P108,\n    s: &mut P108\n}\nstruct SA108 {\n    arr: [W108; 2],\n    arr2: [W108; 2],\n    w: W108\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P108 = P108(1i64, 2i64)\n    let mut q: P108 = P108(3i64, 4i64)\n    let mut r: P108 = P108(5i64, 6i64)\n    let mut s: P108 = P108(7i64, 8i64)\n    let mut p3: P108 = P108(11i64, 12i64)\n    let mut q3: P108 = P108(13i64, 14i64)\n    let mut p4: P108 = P108(21i64, 22i64)\n    let mut q4: P108 = P108(23i64, 24i64)\n    let mut p5: P108 = P108(31i64, 32i64)\n    let mut q5: P108 = P108(33i64, 34i64)\n    let sa: SA108 = SA108([W108(&mut p, &mut q), W108(&mut r, &mut s)], [W108(&mut p4, &mut q4), W108(&mut p5, &mut q5)], W108(&mut p3, &mut q3))\n{body}}}\n")
    };
    // 允：w↔arr / w↔w.s / arr→arr.s 兄弟字段 &mut；跨索引读/跨数组读保持
    acc(
        "b9r17_w_mut_arr_allowed",
        &mk("    let z: i64 = sa.w.r.add_mut(&mut *sa.arr[0].r)\n    return z\n"),
    );
    acc(
        "b9r17_w_mut_arr_s_allowed",
        &mk("    let z: i64 = sa.w.r.add_mut(&mut *sa.arr[0].s)\n    return z\n"),
    );
    acc(
        "b9r17_arr_mut_w_allowed",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.w.r)\n    return z\n"),
    );
    acc(
        "b9r17_arr_mut_w_s_allowed",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.w.s)\n    return z\n"),
    );
    acc(
        "b9r17_w_mut_w_s_allowed",
        &mk("    let z: i64 = sa.w.r.add_mut(&mut *sa.w.s)\n    return z\n"),
    );
    acc(
        "b9r17_arr_mut_arr_s_allowed",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr[0].s)\n    return z\n"),
    );
    acc(
        "b9r17_arr_mut_arr2_allowed",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)\n    return z\n"),
    );
    acc(
        "b9r17_w_bump_arr_allowed",
        &mk("    let z: i64 = sa.w.r.bump(sa.arr[0].r.b)\n    return z\n"),
    );
    acc(
        "b9r17_arr_bump_w_allowed",
        &mk("    let z: i64 = sa.arr[0].r.bump(sa.w.r.b)\n    return z\n"),
    );
    // 拒：同字段 w→w；同元素/跨索引 arr；借根；w 根读；w add_mut(&mut p3)；容器整体借用（B7-R3 回归）
    rej(
        "b9r17_w_mut_w_r_rejected",
        &mk("    let z: i64 = sa.w.r.add_mut(&mut *sa.w.r)\n    return z\n"),
    );
    rej(
        "b9r17_arr_mut_self_rejected",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr[0].r)\n    return z\n"),
    );
    rej(
        "b9r17_arr_mut_other_rejected",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr[1].r)\n    return z\n"),
    );
    rej(
        "b9r17_borrowed_p_rejected",
        &mk("    let z: i64 = sa.arr[0].r.bump(p.b)\n    return z\n"),
    );
    rej(
        "b9r17_w_root_p3_rejected",
        &mk("    let z: i64 = sa.w.r.bump(p3.b)\n    return z\n"),
    );
    rej(
        "b9r17_w_mut_root_p3_rejected",
        &mk("    let z: i64 = sa.w.r.add_mut(&mut p3)\n    return z\n"),
    );
}

// ---------------------------------------------------------------- B9-R18：嵌套结构兄弟字段（`sa.inner.arr[0].r` vs `sa.inner.w.r`）读写/`&mut` 放行；同字段/同元素/跨索引/借根仍拒
/// B9-R18（B9 第十八轮；基线 B9-R17 `7b9c9458`；rustc 1.100.1 对照；**P34=B9 R11–R20**）：
/// R14/R17 兄弟区只看「根后首段」；嵌套结构 `sa.inner.arr[0].r` 与 `sa.inner.w.r` 根后首段同为
/// `inner`（或 `inner2` 场景下 R14 只比较首段）→ 兄弟判定失败：读被 R14 `elem_args_same` 拒、`&mut`
/// 被 B7-R3 祖先冲突拒（Rust 允：`inner.arr` 与 `inner.w` 不同字段）。
/// 修（R21）：`lower.rs` `sibling` 与 `check.rs` `origin_disjoint` 由「首段比较」改为**逐段比较、
/// 首个不同段两侧均为字段且字段名不同 → 兄弟区**（一方为前缀/首异段非字段对 → 保守非兄弟）。
/// 允（rustc 允）：`sa.inner.arr[0].r.bump(sa.inner.w.r.b)` / `sa.inner.w.s.b`、
/// `sa.inner.arr[0].r.add_mut(&mut *sa.inner.w.r)` 与反向、`sa.inner.arr[0].r.add_mut(&mut *sa.inner.arr2[0].r)`、
/// `sa.inner.arr[0].r.bump(sa.inner2.w.r.b)` / `add_mut(&mut *sa.inner2.w.r)`；R14–R17 全部允许保持。
/// 拒（rustc 拒）：`sa.inner.arr[0].r.bump(p.b)`（E0503）、`sa.inner.arr[0].r.add_mut(&mut *sa.inner.arr[0].r)` /
/// `&mut *sa.inner.arr[1].r`（E0499）、`sa.inner.w.r.bump(p3.b)`（E0503）、`sa.inner.w.r.add_mut(&mut *sa.inner.w.r)`
/// （E0499）；R14–R17 全部拒保持；B7-R3 容器整体借用保持。
/// 保守 FP（→R19+）：本轮未发现新 FP；R7–R17 其余边界保留。
#[test]
fn nested_sibling_field_deep_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P109 {\n    a: i64,\n    b: i64\n}\nimpl P109 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P109) i64 {\n        self.a += o.a\n        return self.a\n    }\n}\nstruct W109 {\n    r: &mut P109,\n    s: &mut P109\n}\nstruct Inner109 {\n    arr: [W109; 2],\n    arr2: [W109; 2],\n    w: W109\n}\nstruct SA109 {\n    inner: Inner109,\n    inner2: Inner109\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P109 = P109(1i64, 2i64)\n    let mut q: P109 = P109(3i64, 4i64)\n    let mut r: P109 = P109(5i64, 6i64)\n    let mut s: P109 = P109(7i64, 8i64)\n    let mut p3: P109 = P109(11i64, 12i64)\n    let mut q3: P109 = P109(13i64, 14i64)\n    let mut p4: P109 = P109(21i64, 22i64)\n    let mut q4: P109 = P109(23i64, 24i64)\n    let mut p5: P109 = P109(31i64, 32i64)\n    let mut q5: P109 = P109(33i64, 34i64)\n    let mut p6: P109 = P109(41i64, 42i64)\n    let mut q6: P109 = P109(43i64, 44i64)\n    let mut r6: P109 = P109(51i64, 52i64)\n    let mut s6: P109 = P109(53i64, 54i64)\n    let mut p7: P109 = P109(61i64, 62i64)\n    let mut q7: P109 = P109(63i64, 64i64)\n    let mut p8: P109 = P109(71i64, 72i64)\n    let mut q8: P109 = P109(73i64, 74i64)\n    let mut p9: P109 = P109(81i64, 82i64)\n    let mut q9: P109 = P109(83i64, 84i64)\n    let sa: SA109 = SA109(Inner109([W109(&mut p, &mut q), W109(&mut r, &mut s)], [W109(&mut p4, &mut q4), W109(&mut p5, &mut q5)], W109(&mut p3, &mut q3)), Inner109([W109(&mut p6, &mut q6), W109(&mut r6, &mut s6)], [W109(&mut p7, &mut q7), W109(&mut p8, &mut q8)], W109(&mut p9, &mut q9)))\n{body}}}\n")
    };
    // 允：嵌套兄弟 arr↔w（读/&mut/反向）、arr↔arr2、inner↔inner2（既有）
    acc(
        "b9r18_deep_read_allowed",
        &mk("    let z: i64 = sa.inner.arr[0].r.bump(sa.inner.w.r.b)\n    return z\n"),
    );
    acc(
        "b9r18_deep_read_s_allowed",
        &mk("    let z: i64 = sa.inner.arr[0].r.bump(sa.inner.w.s.b)\n    return z\n"),
    );
    acc(
        "b9r18_deep_mut_allowed",
        &mk("    let z: i64 = sa.inner.arr[0].r.add_mut(&mut *sa.inner.w.r)\n    return z\n"),
    );
    acc(
        "b9r18_deep_mut_rev_allowed",
        &mk("    let z: i64 = sa.inner.w.r.add_mut(&mut *sa.inner.arr[0].r)\n    return z\n"),
    );
    acc(
        "b9r18_deep_mut_arr2_allowed",
        &mk("    let z: i64 = sa.inner.arr[0].r.add_mut(&mut *sa.inner.arr2[0].r)\n    return z\n"),
    );
    acc(
        "b9r18_inner2_read_allowed",
        &mk("    let z: i64 = sa.inner.arr[0].r.bump(sa.inner2.w.r.b)\n    return z\n"),
    );
    acc(
        "b9r18_inner2_mut_allowed",
        &mk("    let z: i64 = sa.inner.arr[0].r.add_mut(&mut *sa.inner2.w.r)\n    return z\n"),
    );
    // 拒：借根 p；同元素/跨索引 arr；w 根 p3；w 同字段自 &mut
    rej(
        "b9r18_deep_borrowed_rejected",
        &mk("    let z: i64 = sa.inner.arr[0].r.bump(p.b)\n    return z\n"),
    );
    rej(
        "b9r18_deep_self_mut_rejected",
        &mk("    let z: i64 = sa.inner.arr[0].r.add_mut(&mut *sa.inner.arr[0].r)\n    return z\n"),
    );
    rej(
        "b9r18_deep_other_mut_rejected",
        &mk("    let z: i64 = sa.inner.arr[0].r.add_mut(&mut *sa.inner.arr[1].r)\n    return z\n"),
    );
    rej(
        "b9r18_deep_w_root_rejected",
        &mk("    let z: i64 = sa.inner.w.r.bump(p3.b)\n    return z\n"),
    );
    rej(
        "b9r18_deep_w_self_mut_rejected",
        &mk("    let z: i64 = sa.inner.w.r.add_mut(&mut *sa.inner.w.r)\n    return z\n"),
    );
}

// ---------------------------------------------------------------- B9-R19：下标后嵌套兄弟字段 `&mut`——`arr[0].inner.r` vs `arr[0].inner.s` 等放行；同叶/跨索引同叶/借根仍拒
/// B9-R19（B9 第十九轮；基线 B9-R18 `a4a37ea`；rustc 1.100.1 对照；**P34=B9 R11–R20**）：
/// R14–R18 对同元素 `&mut` 只比较**下标后首个字段**；嵌套 `arr[0].inner.r` 与 `arr[0].inner.s`
/// 下标后首字段同为 `inner` → 误判同字段拒（Rust 允：`inner.r` 与 `inner.s` 不同叶字段；跨下标
/// 不同叶字段 `arr[0].inner.r` vs `arr[1].inner.s` 亦允）。读路径已放行（FP 仅 `&mut`）。
/// 修（`crates/l-mir/src/lower.rs` R21）：RefMut 同元素分支改为比较**完整下标后字段序列**：
/// 首个不同字段 → 不同兄弟叶字段放行；序列相等（同字段）或一方为前缀（整体 vs 子字段）→ 拒。
/// 允（rustc 允）：`sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].inner.s)` 与反向、
/// `sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].r)`、`sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].inner.s)`、
/// `sa.arr[0].r.add_mut(&mut *sa.arr[1].s)`、`sa.arr[0].r.add_mut(&mut *sa.arr[0].s)`；
/// `sa.arr[0].inner.r.bump(sa.arr[0].inner.s.b)`（读）保持；R14–R18 全部允许保持。
/// 拒（rustc 拒）：`sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].inner.r)`（E0499 同叶）、
/// `sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].inner.r)`（E0499 跨索引同叶）、`sa.arr[0].inner.r.bump(p.b)`
/// （E0503）、`sa.arr[0].inner.r.add_mut(&mut p)`（E0499）、`sa.arr[0].r.add_mut(&mut *sa.arr[1].r)`（E0499）；
/// R14–R18 全部拒保持；B7-R3 容器整体借用保持。
/// 保守 FP（→R20+）：本轮未发现新 FP；R7–R18 其余边界保留。
#[test]
fn post_index_nested_sibling_mut_allowed() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P110 {\n    a: i64,\n    b: i64\n}\nimpl P110 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P110) i64 {\n        self.a += o.a\n        return self.a\n    }\n}\nstruct Wn110 {\n    r: &mut P110,\n    s: &mut P110\n}\nstruct W2110 {\n    inner: Wn110,\n    r: &mut P110,\n    s: &mut P110\n}\nstruct SA110 {\n    arr: [W2110; 2],\n    w: W2110\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P110 = P110(1i64, 2i64)\n    let mut q: P110 = P110(3i64, 4i64)\n    let mut r: P110 = P110(5i64, 6i64)\n    let mut s: P110 = P110(7i64, 8i64)\n    let mut p3: P110 = P110(11i64, 12i64)\n    let mut q3: P110 = P110(13i64, 14i64)\n    let mut p4: P110 = P110(21i64, 22i64)\n    let mut q4: P110 = P110(23i64, 24i64)\n    let mut p5: P110 = P110(31i64, 32i64)\n    let mut q5: P110 = P110(33i64, 34i64)\n    let mut p6: P110 = P110(41i64, 42i64)\n    let mut q6: P110 = P110(43i64, 44i64)\n    let sa: SA110 = SA110([W2110(Wn110(&mut p, &mut q), &mut r, &mut s), W2110(Wn110(&mut p4, &mut q4), &mut p5, &mut q5)], W2110(Wn110(&mut p3, &mut q3), &mut p6, &mut q6))\n{body}}}\n")
    };
    // 允：同元素/跨下标不同叶字段；首字段不同；既有跨索引不同字段
    acc(
        "b9r19_inner_mut_allowed",
        &mk("    let z: i64 = sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].inner.s)\n    return z\n"),
    );
    acc(
        "b9r19_inner_mut_rev_allowed",
        &mk("    let z: i64 = sa.arr[0].inner.s.add_mut(&mut *sa.arr[0].inner.r)\n    return z\n"),
    );
    acc(
        "b9r19_inner_mut_outer_allowed",
        &mk("    let z: i64 = sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].r)\n    return z\n"),
    );
    acc(
        "b9r19_cross_index_inner_mut_allowed",
        &mk("    let z: i64 = sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].inner.s)\n    return z\n"),
    );
    acc(
        "b9r19_cross_index_diff_field_allowed",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr[1].s)\n    return z\n"),
    );
    acc(
        "b9r19_same_index_diff_field_allowed",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr[0].s)\n    return z\n"),
    );
    acc(
        "b9r19_inner_read_allowed",
        &mk("    let z: i64 = sa.arr[0].inner.r.bump(sa.arr[0].inner.s.b)\n    return z\n"),
    );
    // 拒：同叶/跨下标同叶/借根/根 &mut/跨下标同字段
    rej(
        "b9r19_inner_same_mut_rejected",
        &mk("    let z: i64 = sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].inner.r)\n    return z\n"),
    );
    rej(
        "b9r19_cross_index_same_inner_rejected",
        &mk("    let z: i64 = sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].inner.r)\n    return z\n"),
    );
    rej(
        "b9r19_borrowed_root_rejected",
        &mk("    let z: i64 = sa.arr[0].inner.r.bump(p.b)\n    return z\n"),
    );
    rej(
        "b9r19_root_mut_rejected",
        &mk("    let z: i64 = sa.arr[0].inner.r.add_mut(&mut p)\n    return z\n"),
    );
    rej(
        "b9r19_cross_index_same_field_rejected",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr[1].r)\n    return z\n"),
    );
}

// ---------------------------------------------------------------- B9-R20：深层兄弟字段探针库（读/自读/跨元素/跨数组/w×arr、写兄弟区）——读/写兄弟放行；写同叶/跨元素同叶仍拒
/// B9-R20（B9 第二十轮；基线 B9-R19 `3686ad55`；rustc 1.100.1 对照；**P34=B9 R11–R20 末轮**）：
/// R14–R19 把兄弟区从「根后首段」升级到「逐段/完整下标后字段序列」；R20 对**深层读/自读/跨元素/
/// 跨数组/w×arr** 及 **写兄弟区** 做边界矩阵锁定（无代码改动；rustc 对照全部一致）：
/// 允（rustc 允）：`sa.arr[0].inner.r.bump(sa.arr[0].inner.r.b)`（自读）、`sa.arr[0].inner.r.bump(sa.arr[1].inner.r.b)`
/// （跨元素同叶读）、`sa.w.inner.r.bump(sa.arr[0].inner.s.b)`、`sa.w.inner.r.add_mut(&mut *sa.arr[0].inner.s)`、
/// `sa.arr[0].inner.r.bump(sa.arr2[1].inner.s.b)` / `add_mut(&mut *sa.arr2[1].inner.s)`、
/// `sa.arr[0].r.add_mut(&mut *sa.arr[1].inner.r)` / `sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].r)`、
/// `sa.w.r.add_mut(&mut *sa.w.inner.r)` / `sa.w.inner.r.add_mut(&mut *sa.w.r)`；
/// 写兄弟区（rustc 允）：`let x=&mut *sa.arr[0].inner.r; sa.arr[0].inner.s.a = 5; x.a`（同元素兄弟写）、
/// `sa.arr[0].r.a = 5`（外层字段写）、`sa.arr[1].inner.s.a = 5`（跨元素兄弟写）、`sa.arr2[0].inner.s.a = 5`（跨数组写）、
/// `sa.w.inner.s.a = 5`（w 写）、写后自读 `sa.arr[0].inner.s.a = 5; sa.arr[0].inner.r.bump(1)`、写后读兄弟 `sa.arr[0].inner.r.a = 5; sa.arr[0].inner.s.bump(1)`。
/// 拒（rustc 拒 E0506）：`let x=&mut *sa.arr[0].inner.r; sa.arr[0].inner.r.a = 5; x.a`（同叶写）、
/// `let x=&mut *sa.arr[0].inner.r; sa.arr[1].inner.r.a = 5; x.a`（跨元素同叶写；Rust 视根分歧/借用根为冲突）。
/// 保守 FP（→R21+）：本轮未发现新 FP；R7–R19 其余边界保留。
#[test]
fn nested_sibling_probe_bank_r20() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P111 {\n    a: i64,\n    b: i64\n}\nimpl P111 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n    fn add_mut(&mut self, o: &mut P111) i64 {\n        self.a += o.a\n        return self.a\n    }\n}\nstruct Wn111 {\n    r: &mut P111,\n    s: &mut P111\n}\nstruct W2111 {\n    inner: Wn111,\n    r: &mut P111,\n    s: &mut P111\n}\nstruct SA111 {\n    arr: [W2111; 2],\n    arr2: [W2111; 2],\n    w: W2111\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P111 = P111(1i64, 2i64)\n    let mut q: P111 = P111(3i64, 4i64)\n    let mut p4: P111 = P111(21i64, 22i64)\n    let mut q4: P111 = P111(23i64, 24i64)\n    let mut p5: P111 = P111(31i64, 32i64)\n    let mut q5: P111 = P111(33i64, 34i64)\n    let mut p6: P111 = P111(41i64, 42i64)\n    let mut q6: P111 = P111(43i64, 44i64)\n    let mut r7: P111 = P111(51i64, 52i64)\n    let mut s7: P111 = P111(53i64, 54i64)\n    let mut p3: P111 = P111(11i64, 12i64)\n    let mut q3: P111 = P111(13i64, 14i64)\n    let mut p8: P111 = P111(61i64, 62i64)\n    let mut q8: P111 = P111(63i64, 64i64)\n    let mut p9: P111 = P111(71i64, 72i64)\n    let mut q9: P111 = P111(73i64, 74i64)\n    let mut p10: P111 = P111(81i64, 82i64)\n    let mut q10: P111 = P111(83i64, 84i64)\n    let mut p11: P111 = P111(91i64, 92i64)\n    let mut q11: P111 = P111(93i64, 94i64)\n    let sa: SA111 = SA111([W2111(Wn111(&mut p, &mut q), &mut r7, &mut s7), W2111(Wn111(&mut p4, &mut q4), &mut p5, &mut q5)], [W2111(Wn111(&mut p6, &mut q6), &mut p3, &mut q3), W2111(Wn111(&mut p8, &mut q8), &mut p9, &mut q9)], W2111(Wn111(&mut p10, &mut q10), &mut p11, &mut q11))\n{body}}}\n")
    };
    // 深层读/自读/跨元素/跨数组/w×arr（允）
    acc(
        "b9r20_self_deep_read_allowed",
        &mk("    let z: i64 = sa.arr[0].inner.r.bump(sa.arr[0].inner.r.b)\n    return z\n"),
    );
    acc(
        "b9r20_cross_elem_deep_read_allowed",
        &mk("    let z: i64 = sa.arr[0].inner.r.bump(sa.arr[1].inner.r.b)\n    return z\n"),
    );
    acc(
        "b9r20_w_cross_deep_read_allowed",
        &mk("    let z: i64 = sa.w.inner.r.bump(sa.arr[0].inner.s.b)\n    return z\n"),
    );
    acc(
        "b9r20_w_cross_deep_mut_allowed",
        &mk("    let z: i64 = sa.w.inner.r.add_mut(&mut *sa.arr[0].inner.s)\n    return z\n"),
    );
    acc(
        "b9r20_arr2_cross_read_allowed",
        &mk("    let z: i64 = sa.arr[0].inner.r.bump(sa.arr2[1].inner.s.b)\n    return z\n"),
    );
    acc(
        "b9r20_arr2_cross_mut_allowed",
        &mk("    let z: i64 = sa.arr[0].inner.r.add_mut(&mut *sa.arr2[1].inner.s)\n    return z\n"),
    );
    acc(
        "b9r20_r_vs_inner_r_other_elem_allowed",
        &mk("    let z: i64 = sa.arr[0].r.add_mut(&mut *sa.arr[1].inner.r)\n    return z\n"),
    );
    acc(
        "b9r20_inner_r_vs_r_other_elem_allowed",
        &mk("    let z: i64 = sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].r)\n    return z\n"),
    );
    acc(
        "b9r20_w_r_vs_inner_r_allowed",
        &mk("    let z: i64 = sa.w.r.add_mut(&mut *sa.w.inner.r)\n    return z\n"),
    );
    acc(
        "b9r20_w_inner_r_vs_r_allowed",
        &mk("    let z: i64 = sa.w.inner.r.add_mut(&mut *sa.w.r)\n    return z\n"),
    );
    // 写兄弟区（允）
    acc("b9r20_write_sibling_allowed", &mk("    let x: &mut P111 = &mut *sa.arr[0].inner.r\n    sa.arr[0].inner.s.a = 5i64\n    let y: i64 = x.a\n    return y\n"));
    acc("b9r20_write_outer_r_allowed", &mk("    let x: &mut P111 = &mut *sa.arr[0].inner.r\n    sa.arr[0].r.a = 5i64\n    let y: i64 = x.a\n    return y\n"));
    acc("b9r20_write_other_elem_sibling_allowed", &mk("    let x: &mut P111 = &mut *sa.arr[0].inner.r\n    sa.arr[1].inner.s.a = 5i64\n    let y: i64 = x.a\n    return y\n"));
    acc("b9r20_write_arr2_sibling_allowed", &mk("    let x: &mut P111 = &mut *sa.arr[0].inner.r\n    sa.arr2[0].inner.s.a = 5i64\n    let y: i64 = x.a\n    return y\n"));
    acc("b9r20_write_w_sibling_allowed", &mk("    let x: &mut P111 = &mut *sa.arr[0].inner.r\n    sa.w.inner.s.a = 5i64\n    let y: i64 = x.a\n    return y\n"));
    acc("b9r20_write_then_self_read_allowed", &mk("    sa.arr[0].inner.s.a = 5i64\n    let z: i64 = sa.arr[0].inner.r.bump(1i64)\n    return z\n"));
    acc("b9r20_write_then_sibling_read_allowed", &mk("    sa.arr[0].inner.r.a = 5i64\n    let z: i64 = sa.arr[0].inner.s.bump(1i64)\n    return z\n"));
    // 拒：写同叶 / 跨元素同叶（E0506）
    rej("b9r20_write_same_leaf_rejected", &mk("    let x: &mut P111 = &mut *sa.arr[0].inner.r\n    sa.arr[0].inner.r.a = 5i64\n    let y: i64 = x.a\n    return y\n"));
    rej("b9r20_write_other_elem_same_leaf_rejected", &mk("    let x: &mut P111 = &mut *sa.arr[0].inner.r\n    sa.arr[1].inner.r.a = 5i64\n    let y: i64 = x.a\n    return y\n"));
}

// ---------------------------------------------------------------- B9-R21：含 `&mut` 的嵌套聚合按值复制出地点（元素/字段/元组）→ 拒（新 FN 收口；残留裸局部复制为候选）
/// B9-R21（B9 第二十一轮；基线 B9-R20 `76c4cb33`；rustc 1.100.1 对照；**P35=B9 R21–R30 首轮**）：
/// **新 FN 收口（P0 候选；待 Lead 登记/评审；本报告不自行关闭）**：含 `&mut` 的**嵌套聚合**（`Wn`/`W2`）
/// 从地点按值复制（`let h: Wn = sa.arr[0].inner`、`let h: W2 = sa.w`、`let h = w2.inner`、`let h = t.0`、
/// `let h = a[0]`、`g(a[0])`）旧 exit 0：复制后源与副本都可用 → 两个独占别名（rustc E0507/E0382）。
/// 旧 `check_mut_ref_copy_out` 只查裸 `&mut` / 直接字段，未递归含 `&mut` 的嵌套聚合。
/// 修（`crates/l-borrow/src/check.rs`）：新 `ty_agg_contains_mut_ref`（只沿结构/元组/数组/枚举递归，跳过
/// Vec/Box/HashMap/闭包）；① 实参/聚合字段：投影来源且类型含 `&mut` → 拒；② 目标为具名局部的含 `&mut` 聚合
/// ← 投影来源（字段/下标/元组）→ 拒。闭包 env/闭包值、裸局部移动链、字段到字段移动保持既有语义。
/// 拒（rustc 拒）：`let h: Wn = sa.arr[0].inner`；`let h: W2 = sa.arr[0]`；`let h = a[0]`；`take_val(sa.arr[0].inner)`（元素来源/实参投影来源）。
/// **R25 更新**：`let h = sa.w.inner`、`let h: W2 = sa.w`、`let h = w2.inner`、`let h = t.0`（字段/元组部分移动，源此后不用）**改为允**（rustc 允；原 R21 4 保守 FP）；源再用由字段路径跟踪拒。本测试现 **8 允 + 5 拒**。
/// 允（保持）：`&sa.arr[0].inner`（共享）、`&mut sa.arr[0].inner`（重借用）、`take_wn(&mut sa.arr[0].inner)`
/// 连续两次（显式重借用）、`O(w)` 裸局部聚合移入（既有重挂）；闭包捕获/值复制保持（既有测试）。
/// **残留 FN（→R22+，新 P0 候选边界）**：裸局部同型聚合整体复制 `let h: W2 = w2` / `O(w2)` 移动语义仍是
/// 「复制且源可用」（rustc move 后源不可用）；本轮未改（避免破坏既有移动链/重挂测试），记候选待 Lead 评审。
/// **保守 FP（→R22+）**：合法局部字段/元组/数组移动（源此后不用）如 `let h = sa.w.inner`、`let h = t.0`、
/// `take_val(sa.w)` 转拒（rustc 允：move）；裸局部 `let h: Wn = w` 旧已拒。
#[test]
fn aggregate_mut_copy_out_of_place_rejected_r21() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P112 {\n    a: i64,\n    b: i64\n}\nimpl P112 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n}\nstruct Wn112 {\n    r: &mut P112,\n    s: &mut P112\n}\nstruct W2112 {\n    inner: Wn112,\n    r: &mut P112,\n    s: &mut P112\n}\nstruct SA112 {\n    arr: [W2112; 2],\n    w: W2112\n}\nstruct O112 {\n    w: Wn112\n}\nfn take_wn(x: &mut Wn112) i64 {\n    return x.r.bump(1i64)\n}\nfn take_val(x: Wn112) i64 {\n    return x.r.a\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P112 = P112(1i64, 2i64)\n    let mut q: P112 = P112(3i64, 4i64)\n    let mut p4: P112 = P112(21i64, 22i64)\n    let mut q4: P112 = P112(23i64, 24i64)\n    let mut p5: P112 = P112(31i64, 32i64)\n    let mut q5: P112 = P112(33i64, 34i64)\n    let mut p6: P112 = P112(41i64, 42i64)\n    let mut q6: P112 = P112(43i64, 44i64)\n    let mut r7: P112 = P112(51i64, 52i64)\n    let mut s7: P112 = P112(53i64, 54i64)\n    let mut p3: P112 = P112(11i64, 12i64)\n    let mut q3: P112 = P112(13i64, 14i64)\n    let mut p8: P112 = P112(61i64, 62i64)\n    let mut q8: P112 = P112(63i64, 64i64)\n    let mut p9: P112 = P112(71i64, 72i64)\n    let mut q9: P112 = P112(73i64, 74i64)\n    let mut p10: P112 = P112(81i64, 82i64)\n    let mut q10: P112 = P112(83i64, 84i64)\n    let mut p11: P112 = P112(91i64, 92i64)\n    let mut q11: P112 = P112(93i64, 94i64)\n    let mut sa: SA112 = SA112([W2112(Wn112(&mut p, &mut q), &mut r7, &mut s7), W2112(Wn112(&mut p4, &mut q4), &mut p5, &mut q5)], W2112(Wn112(&mut p6, &mut q6), &mut p3, &mut q3))\n{body}}}\n")
    };
    // 拒：元素来源/本地数组/实参 复制含 &mut 的嵌套聚合（字段/元组部分移动 R25 起允；见下）
    rej(
        "b9r21_copy_wn_from_elem_rejected",
        &mk("    let h: Wn112 = sa.arr[0].inner\n    let z: i64 = h.r.bump(1i64)\n    return z\n"),
    );
    rej("b9r21_copy_wn_elem_alias_rejected", &mk("    let h: Wn112 = sa.arr[0].inner\n    let z: i64 = h.r.bump(1i64)\n    let w: i64 = sa.arr[0].inner.r.bump(1i64)\n    return z + w\n"));
    rej(
        "b9r21_copy_w2_from_elem_rejected",
        &mk("    let h: W2112 = sa.arr[0]\n    let z: i64 = h.inner.r.bump(1i64)\n    return z\n"),
    );
    // R25：字段/元组部分移动（源此后不用）转允（原 R21 4 保守 FP；源再用由 `check_aggregate_move_uses` 字段路径拒）
    acc(
        "b9r21_copy_wn_from_field_allowed",
        &mk("    let h: Wn112 = sa.w.inner\n    let z: i64 = h.r.bump(1i64)\n    return z\n"),
    );
    acc(
        "b9r21_copy_w2_from_field_allowed",
        &mk("    let h: W2112 = sa.w\n    let z: i64 = h.inner.r.bump(1i64)\n    return z\n"),
    );
    acc("b9r21_copy_wn_tuple_field_allowed", &mk("    let t: (Wn112, i64) = (Wn112(&mut p, &mut q), 5i64)\n    let h: Wn112 = t.0\n    let z: i64 = h.r.bump(1i64)\n    return z\n"));
    acc("b9r21_copy_wn_local_field_allowed", &mk("    let w2: W2112 = W2112(Wn112(&mut p4, &mut q4), &mut p5, &mut q5)\n    let h: Wn112 = w2.inner\n    let z: i64 = h.r.bump(1i64)\n    return z\n"));
    rej("b9r21_copy_wn_local_array_elem_rejected", &mk("    let a: [Wn112; 1] = [Wn112(&mut p, &mut q)]\n    let h: Wn112 = a[0]\n    let z: i64 = h.r.bump(1i64)\n    return z\n"));
    rej(
        "b9r21_call_arg_aggregate_copy_rejected",
        &mk("    let z: i64 = take_val(sa.arr[0].inner)\n    return z\n"),
    );
    // 允（保持）：共享/&mut 重借用/显式重借用多次/O(w) 裸局部移入
    acc(
        "b9r21_shr_whole_elem_allowed",
        &mk("    let x: &Wn112 = &sa.arr[0].inner\n    let z: i64 = x.r.a\n    return z\n"),
    );
    acc("b9r21_mut_whole_elem_allowed", &mk("    let x: &mut Wn112 = &mut sa.arr[0].inner\n    let z: i64 = x.r.bump(1i64)\n    return z\n"));
    acc("b9r21_reborrow_twice_allowed", &mk("    let z: i64 = take_wn(&mut sa.arr[0].inner)\n    let z2: i64 = take_wn(&mut sa.arr[0].inner)\n    return z + z2\n"));
    acc("b9r21_aggregate_move_bare_local_allowed", &mk("    let w: Wn112 = Wn112(&mut p, &mut q)\n    let o: O112 = O112(w)\n    let z: i64 = o.w.r.a\n    return z\n"));
}

// ---------------------------------------------------------------- B9-R22：IR-83 残留——裸局部含 `&mut` 聚合移出后源再用 → 拒；合法移动/移动链/闭包保持
/// B9-R22（B9 第二十二轮；基线 B9-R21 `968b7b7c`；rustc 1.100.1 对照；**P35=B9 R21–R30**）：
/// **IR-83 残留收口（IR-83 保持 OPEN，不关闭）**：`let h: W2 = w2`、`O2(w2)`、`(w2, 1)` 把具名局部含 `&mut`
/// 的聚合按值移出后，源局部旧仍可再用 → 与副本形成两个独占别名（rustc E0382）。R21 只拦投影来源复制；
/// 本轮（`crates/l-borrow/src/check.rs` + `l-mir verify::rvalue_used_locals`）：新增 `check_aggregate_move_uses`
/// 顺序扫描——裸局部含 `&mut` 聚合被 `Use`/聚合字段移出时记「已移动」；其后使用源（字段读/写/借用/传参/return）
/// → 拒「不能使用已移动的聚合」；再移出 → 拒「再次移动」；目标裸局部重初始化 → 重新存活。
/// 拒（rustc E0382）：`let h: W2 = w2; h…; w2.inner.r.bump(1)`；`let o = O2(w2); …; w2…`；读/写已移动字段；
/// `(w2,1)` 后复用 w2；移动链 `a=b` 后再用 b；`let h=w2; let o=O2(w2)`（再次移动）。
/// 允（rustc 允）：合法移动后只用新持有者（`let h = w2; h…`、`let o = O2(w2); o.w…`）、移动链
/// `a=b; c=a; *c.a=..`（目标重初始化→存活）；闭包 env 捕获保持（既有闭包规则；`borrow_soundness` 全绿）。
/// 边界（→R23+）：数组/字段移动到字段目标（`sa.x = w2`）与经函数实参的裸局部移动未纳入本扫描；
/// R21 的投影来源拒（元素/字段/元组复制）与保守 FP 保持；`let h: Wn = w` 旧已拒。
#[test]
fn aggregate_move_use_after_move_rejected_r22() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P113 {\n    a: i64,\n    b: i64\n}\nimpl P113 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n}\nstruct Wn113 {\n    r: &mut P113,\n    s: &mut P113\n}\nstruct W2113 {\n    inner: Wn113,\n    r: &mut P113,\n    s: &mut P113\n}\nstruct O113 {\n    w: W2113\n}\nstruct SP113 {\n    a: &mut i64,\n    b: &mut i64\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p: P113 = P113(1i64, 2i64)\n    let mut q: P113 = P113(3i64, 4i64)\n    let mut p4: P113 = P113(21i64, 22i64)\n    let mut q4: P113 = P113(23i64, 24i64)\n    let mut p5: P113 = P113(31i64, 32i64)\n    let mut q5: P113 = P113(33i64, 34i64)\n    let mut p6: P113 = P113(41i64, 42i64)\n    let mut q6: P113 = P113(43i64, 44i64)\n    let mut za: i64 = 1i64\n    let mut wb: i64 = 2i64\n    let mut xc: i64 = 3i64\n    let mut yd: i64 = 4i64\n    let mut ze: i64 = 5i64\n    let mut wf: i64 = 6i64\n{body}}}\n")
    };
    // 允：合法移动（let / 聚合）、移动链
    acc("b9r22_legal_let_move_allowed", &mk("    let w2: W2113 = W2113(Wn113(&mut p4, &mut q4), &mut p5, &mut q5)\n    let h: W2113 = w2\n    let z: i64 = h.inner.r.bump(1i64)\n    return z\n"));
    acc("b9r22_legal_agg_move_allowed", &mk("    let w2: W2113 = W2113(Wn113(&mut p4, &mut q4), &mut p5, &mut q5)\n    let o: O113 = O113(w2)\n    let z: i64 = o.w.inner.r.bump(1i64)\n    return z\n"));
    acc("b9r22_move_chain_allowed", &mk("    let mut a: SP113 = SP113(&mut za, &mut wb)\n    let mut b: SP113 = SP113(&mut xc, &mut yd)\n    a = b\n    let mut c: SP113 = SP113(&mut ze, &mut wf)\n    c = a\n    *c.a = 9i64\n    return *c.b\n"));
    // 拒：移出后使用源 / 再次移动 / 移动链后用源
    rej("b9r22_use_after_let_move_rejected", &mk("    let w2: W2113 = W2113(Wn113(&mut p4, &mut q4), &mut p5, &mut q5)\n    let h: W2113 = w2\n    let z: i64 = h.inner.r.bump(1i64)\n    let y: i64 = w2.inner.r.bump(1i64)\n    return z + y\n"));
    rej("b9r22_use_after_agg_move_rejected", &mk("    let w2: W2113 = W2113(Wn113(&mut p4, &mut q4), &mut p5, &mut q5)\n    let o: O113 = O113(w2)\n    let z: i64 = o.w.inner.r.bump(1i64)\n    let y: i64 = w2.inner.r.bump(1i64)\n    return z + y\n"));
    rej("b9r22_read_moved_field_rejected", &mk("    let w2: W2113 = W2113(Wn113(&mut p4, &mut q4), &mut p5, &mut q5)\n    let h: W2113 = w2\n    let y: i64 = w2.inner.r.a\n    return y\n"));
    rej("b9r22_write_moved_field_rejected", &mk("    let w2: W2113 = W2113(Wn113(&mut p4, &mut q4), &mut p5, &mut q5)\n    let h: W2113 = w2\n    w2.inner.r.a = 9i64\n    return h.inner.r.a\n"));
    rej("b9r22_tuple_move_reuse_rejected", &mk("    let w2: W2113 = W2113(Wn113(&mut p4, &mut q4), &mut p5, &mut q5)\n    let t: (W2113, i64) = (w2, 5i64)\n    let z: i64 = t.0.inner.r.a\n    let y: i64 = w2.inner.r.a\n    return z + y\n"));
    rej("b9r22_move_chain_use_source_rejected", &mk("    let mut a: SP113 = SP113(&mut za, &mut wb)\n    let mut b: SP113 = SP113(&mut xc, &mut yd)\n    a = b\n    *b.a = 9i64\n    return 0i64\n"));
    rej("b9r22_double_move_rejected", &mk("    let w2: W2113 = W2113(Wn113(&mut p4, &mut q4), &mut p5, &mut q5)\n    let h: W2113 = w2\n    let o: O113 = O113(w2)\n    let z: i64 = h.inner.r.a + o.w.inner.r.a\n    return z\n"));
}

// ---------------------------------------------------------------- B9-R23：IR-83 残留 ①③（元素来源→字段/元素目标/return）+ P35b A/B（调用实参移动、条件/循环重初始化）
/// B9-R23（B9 第二十三轮；基线 B9-R22 `57d4ac22`；rustc 1.100.1 对照；**P35=B9 R21–R30**）：
/// **IR-83 残留收口 5/5（IR-83 保持 OPEN，不关闭）**（allow 5 + reject 8）：
/// - ①③（P35b 残留）：**元素来源 → 字段/元素目标/return**——`o.w = sa.arr[0]`、`ow.w = sa.arr[0].inner`、
///   `aw[0] = sa.arr[0].inner`、`a[0] = sa.arr[0]`、`return sa.arr[0]` 旧 exit 0（FN；rustc E0508/E0507）；
///   修：`check_aggregate_move_uses` 对 `Use` 源含 `Index` 投影且目标为投影（字段/元素）→ 拒「不能从元素按值移出
///   含 `&mut` 的聚合…」；`Return` 终结符同样拒。
/// - P35b A：**调用实参移动未跟踪**——`take_w2(w2); w2.inner.r.bump(1)`、`let z=take_w2(w2); w2.inner.r.a`
///   旧 exit 0（rustc E0382）；修：`Rvalue::Call` 实参为裸局部值聚合（结构/元组/数组/枚举含 `&mut`）→ 记 moved；
///   裸 `&mut` 引用实参是隐式重借用，不移动（既有 `g(q); g(q)` 保持）。
/// - P35b B：**条件/循环重初始化清 moved 过宽**——`let h=w2; if c==1 { w2=W2(..) } w2.inner.r.bump(1)`、
///   `while c==1 { w2=W2(..); c=0 } w2…` 旧 exit 0（rustc E0382）；修：仅**入口块**（直线代码）裸局部重初始化
///   才清除 moved；条件/循环块中的重初始化可能不执行 → 不清除。
///
/// 允（rustc 允）：合法调用实参移动（`let z=take_w2(w2); return z`）、入口块直线重初始化、经 `&mut Vec<i64>` 的下标读写（`sort_heap` 真实负载；来源地点 i64 非聚合）
/// （`let h=w2; w2=W2(..); w2.inner.r.bump(1)`）、字段到字段移动 `o.w=sa.w`、字段目标裸局部移动 `o.w=w2`。
/// 边界（→R24+）：分支/循环路径不敏感 FP（互斥路径移出/使用；`if c { let h=w2 }` 中移出后 join 使用按保守拒）；元素来源拒绝按**来源地点类型**判定（`v[i]` 读标量不误伤；真实负载 `sort_heap` 门首跑暴露后已修）；
/// R21 4 保守 FP 保持；字段来源 `sa.w=w2.inner`/`ow.w=w2.inner` 部分移动保持允；R22 报告残留②更正（已收口）。
#[test]
fn aggregate_move_call_arg_and_reinit_rejected_r23() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P115 {\n    a: i64,\n    b: i64\n}\nimpl P115 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n}\nstruct Wn115 {\n    r: &mut P115,\n    s: &mut P115\n}\nstruct W2115 {\n    inner: Wn115,\n    r: &mut P115,\n    s: &mut P115\n}\nstruct OW115 {\n    w: Wn115\n}\nstruct O2115 {\n    w: W2115\n}\nstruct SA115 {\n    arr: [W2115; 2],\n    w: W2115\n}\nfn take_w2(x: W2115) i64 {\n    return x.inner.r.a\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p1: P115 = P115(1i64, 2i64)\n    let mut q1: P115 = P115(3i64, 4i64)\n    let mut p2: P115 = P115(5i64, 6i64)\n    let mut q2: P115 = P115(7i64, 8i64)\n    let mut p3: P115 = P115(11i64, 12i64)\n    let mut q3: P115 = P115(13i64, 14i64)\n    let mut p4: P115 = P115(15i64, 16i64)\n    let mut q4: P115 = P115(17i64, 18i64)\n    let mut p5: P115 = P115(21i64, 22i64)\n    let mut q5: P115 = P115(23i64, 24i64)\n    let mut p6: P115 = P115(25i64, 26i64)\n    let mut q6: P115 = P115(27i64, 28i64)\n    let mut p7: P115 = P115(31i64, 32i64)\n    let mut q7: P115 = P115(33i64, 34i64)\n    let mut p8: P115 = P115(35i64, 36i64)\n    let mut q8: P115 = P115(37i64, 38i64)\n    let mut p9: P115 = P115(41i64, 42i64)\n    let mut q9: P115 = P115(43i64, 44i64)\n    let mut p10: P115 = P115(45i64, 46i64)\n    let mut q10: P115 = P115(47i64, 48i64)\n    let mut c: i64 = 1i64\n    let mut sa: SA115 = SA115([W2115(Wn115(&mut p5, &mut q5), &mut p6, &mut q6), W2115(Wn115(&mut p7, &mut q7), &mut p8, &mut q8)], W2115(Wn115(&mut p9, &mut q9), &mut p10, &mut q10))\n{body}}}\n")
    };
    // 允：合法调用实参移动、入口块重初始化、字段到字段移动、字段目标裸局部移动
    acc("b9r23_call_arg_move_legal", &mk("    let w2: W2115 = W2115(Wn115(&mut p3, &mut q3), &mut p4, &mut q4)\n    let z: i64 = take_w2(w2)\n    return z\n"));
    acc("b9r23_entry_reinit_allowed", &mk("    let mut w2: W2115 = W2115(Wn115(&mut p3, &mut q3), &mut p4, &mut q4)\n    let h: W2115 = w2\n    w2 = W2115(Wn115(&mut p1, &mut q1), &mut p2, &mut q2)\n    let z: i64 = w2.inner.r.bump(1i64)\n    return z\n"));
    acc("b9r23_field_to_field_allowed", &mk("    let mut o: O2115 = O2115(W2115(Wn115(&mut p1, &mut q1), &mut p2, &mut q2))\n    o.w = sa.w\n    let z: i64 = o.w.inner.r.bump(1i64)\n    return z\n"));
    acc("b9r23_field_bare_move_allowed", &mk("    let mut o: O2115 = O2115(W2115(Wn115(&mut p1, &mut q1), &mut p2, &mut q2))\n    let w2: W2115 = W2115(Wn115(&mut p3, &mut q3), &mut p4, &mut q4)\n    o.w = w2\n    let z: i64 = o.w.inner.r.bump(1i64)\n    return z\n"));
    // 允：经 &mut Vec<i64> 的下标读/写（sort_heap 等真实负载；来源地点类型 i64 非聚合，不误伤）
    acc("b9r23_vec_i64_index_allowed", &mk("    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    vec_push(v, 2i64)\n    let zz: i64 = v[0]\n    v[0] = v[1]\n    return zz + v[0]\n"));
    // 拒：调用实参移动后源再用/再移动；条件/循环重初始化后源再用；元素来源→字段/元素目标
    rej("b9r23_call_arg_move_reuse_rejected", &mk("    let w2: W2115 = W2115(Wn115(&mut p3, &mut q3), &mut p4, &mut q4)\n    let z: i64 = take_w2(w2)\n    let y: i64 = w2.inner.r.bump(1i64)\n    return z + y\n"));
    rej("b9r23_call_arg_then_move_rejected", &mk("    let w2: W2115 = W2115(Wn115(&mut p3, &mut q3), &mut p4, &mut q4)\n    let z: i64 = take_w2(w2)\n    let h: W2115 = w2\n    return z + h.inner.r.a\n"));
    rej("b9r23_if_reinit_not_revived_rejected", &mk("    let mut w2: W2115 = W2115(Wn115(&mut p3, &mut q3), &mut p4, &mut q4)\n    let h: W2115 = w2\n    if c == 1i64 {\n        w2 = W2115(Wn115(&mut p1, &mut q1), &mut p2, &mut q2)\n    }\n    return w2.inner.r.bump(1i64)\n"));
    rej("b9r23_while_reinit_not_revived_rejected", &mk("    let mut w2: W2115 = W2115(Wn115(&mut p3, &mut q3), &mut p4, &mut q4)\n    let h: W2115 = w2\n    while c == 1i64 {\n        w2 = W2115(Wn115(&mut p1, &mut q1), &mut p2, &mut q2)\n        c = 0i64\n    }\n    return w2.inner.r.bump(1i64)\n"));
    rej("b9r23_field_elem_src_rejected", &mk("    let mut o: O2115 = O2115(W2115(Wn115(&mut p1, &mut q1), &mut p2, &mut q2))\n    o.w = sa.arr[0]\n    let z: i64 = o.w.inner.r.a\n    return z\n"));
    rej("b9r23_field_wn_elem_src_rejected", &mk("    let mut ow: OW115 = OW115(Wn115(&mut p1, &mut q1))\n    ow.w = sa.arr[0].inner\n    let z: i64 = ow.w.r.bump(1i64)\n    return z\n"));
    rej("b9r23_elem_wn_elem_src_rejected", &mk("    let mut aw: [Wn115; 1] = [Wn115(&mut p1, &mut q1)]\n    aw[0] = sa.arr[0].inner\n    let z: i64 = aw[0].r.bump(1i64)\n    return z\n"));
    rej("b9r23_elem_w2_elem_src_rejected", &mk("    let mut a: [W2115; 1] = [W2115(Wn115(&mut p1, &mut q1), &mut p2, &mut q2)]\n    a[0] = sa.arr[0]\n    let z: i64 = a[0].inner.r.a\n    return z\n"));
}

// ---------------------------------------------------------------- B9-R24：CFG 路径敏感 may-moved（分支/循环/重初始化 FP 收窄）+ 字段来源→元素目标（P35c C）
/// B9-R24（B9 第二十四轮；基线 B9-R23 `622dd121`；rustc 1.100.1 对照；**P35=B9 R21–R30**）：
/// **IR-83 残留 C 收口 + 路径 FP 收窄（IR-83 保持 OPEN，不关闭）**：
/// - **CFG 路径敏感 may-moved**（`check_aggregate_move_uses` 重写）：块内按语句转移；join 取前驱并集（任一
///   路径已移动即 may-moved）；`if`/循环内重初始化只在对应路径清除。修：分支互斥移出/使用（`if c { let h=w2;
///   … } else { w2… }`）、两分支都重初始化、join 后重初始化、`loop { w2=..; break }` 重初始化 → 旧 R23 保守拒
///   （FP）现**允**（rustc 允）；`if c { let h=w2; … }` 后 join 使用 → 拒（rustc E0382）。
/// - **P35c C：元素目标 ← 字段来源（同局部，源再用）**：`sa.arr[0] = sa.w; …; sa.w.inner.r.bump(1)` 旧 exit 0
///   （FN；rustc E0382）；修：新 `agg_place_key`/`agg_collect_place_paths` 字段路径跟踪——`Use(字段链)→投影目标`
///   记录 `(root, field_path)`；后续按路径前缀查使用（Ref/Use/Call/Aggregate/Binary/Unary/Cast/EnumPayload/
///   EnumTag；解引用不改前缀、Index 跳过）→ 源字段/整根使用拒「不能使用已移动的字段/聚合（`sa.w`）」；
///   目标字段/元素（如 `sa.arr[0]`）与兄弟字段（`sa.w2`）不误拒；`o.w = sa.w` 后使用 `o.w`/`sa.arr[0]` 允、
///   使用 `sa.w` 拒；写入恰为已移动字段本身 = 重初始化允许，写其子字段 = 使用拒绝。
///
/// 允（rustc 允）：分支互斥移出/使用（两种方向）、两分支重初始化、join 后重初始化、`loop { w2=..; break }` 后使用、
/// `sa.arr[0]=sa.w` 后使用目标 `sa.arr[0]`、`o.w=sa.w` 后使用 `o.w`/`sa.arr[0]`。
/// 拒（rustc 拒）：分支移出后 join 使用；`sa.arr[0]=sa.w` 后使用 `sa.w`（读/写）；`o.w=sa.w` 后使用 `sa.w`。
/// 边界（→R25+）：R21 4 保守 FP（`sa.w.inner`/`sa.w`/`w2.inner`/`let h=t.0`）；`return t.0`/`return w` 既存小 FP；
/// 容器 API（`VecPush`/`VecSet`/`HashMapInsert` 等）移动未跟踪；字段跟踪为块序线性（循环回边/异常块序近似）；
/// 路径收集未覆盖的 Rvalue 变体保守忽略。
#[test]
fn aggregate_move_path_sensitive_and_field_source_rejected_r24() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P116 {\n    a: i64,\n    b: i64\n}\nimpl P116 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n}\nstruct Wn116 {\n    r: &mut P116,\n    s: &mut P116\n}\nstruct W2116 {\n    inner: Wn116,\n    r: &mut P116,\n    s: &mut P116\n}\nstruct O2116 {\n    w: W2116\n}\nstruct SA116 {\n    arr: [W2116; 2],\n    w: W2116\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p1: P116 = P116(1i64, 2i64)\n    let mut q1: P116 = P116(3i64, 4i64)\n    let mut p2: P116 = P116(5i64, 6i64)\n    let mut q2: P116 = P116(7i64, 8i64)\n    let mut p3: P116 = P116(11i64, 12i64)\n    let mut q3: P116 = P116(13i64, 14i64)\n    let mut p4: P116 = P116(15i64, 16i64)\n    let mut q4: P116 = P116(17i64, 18i64)\n    let mut p5: P116 = P116(21i64, 22i64)\n    let mut q5: P116 = P116(23i64, 24i64)\n    let mut p6: P116 = P116(25i64, 26i64)\n    let mut q6: P116 = P116(27i64, 28i64)\n    let mut p7: P116 = P116(31i64, 32i64)\n    let mut q7: P116 = P116(33i64, 34i64)\n    let mut p8: P116 = P116(35i64, 36i64)\n    let mut q8: P116 = P116(37i64, 38i64)\n    let mut p9: P116 = P116(41i64, 42i64)\n    let mut q9: P116 = P116(43i64, 44i64)\n    let mut p10: P116 = P116(45i64, 46i64)\n    let mut q10: P116 = P116(47i64, 48i64)\n    let mut c: i64 = 1i64\n    let mut zz: i64 = 0i64\n    let mut sa: SA116 = SA116([W2116(Wn116(&mut p5, &mut q5), &mut p6, &mut q6), W2116(Wn116(&mut p7, &mut q7), &mut p8, &mut q8)], W2116(Wn116(&mut p9, &mut q9), &mut p10, &mut q10))\n    let mut o: O2116 = O2116(W2116(Wn116(&mut p1, &mut q1), &mut p2, &mut q2))\n{body}}}\n")
    };
    // 允：CFG 路径敏感（互斥分支/两分支重初始化/join 重初始化/loop 重初始化）
    acc("b9r24_branch_exclusive_then_move_allowed", &mk("    let w2: W2116 = W2116(Wn116(&mut p3, &mut q3), &mut p4, &mut q4)\n    if c == 1i64 {\n        let h: W2116 = w2\n        zz = h.inner.r.a\n    } else {\n        zz = w2.inner.r.bump(1i64)\n    }\n    return zz\n"));
    acc("b9r24_branch_exclusive_else_move_allowed", &mk("    let w2: W2116 = W2116(Wn116(&mut p3, &mut q3), &mut p4, &mut q4)\n    if c == 1i64 {\n        zz = w2.inner.r.a\n    } else {\n        let h: W2116 = w2\n        zz = h.inner.r.a\n    }\n    return zz\n"));
    acc("b9r24_both_branches_reinit_allowed", &mk("    let mut w2: W2116 = W2116(Wn116(&mut p3, &mut q3), &mut p4, &mut q4)\n    let h: W2116 = w2\n    if c == 1i64 {\n        w2 = W2116(Wn116(&mut p1, &mut q1), &mut p2, &mut q2)\n    } else {\n        w2 = W2116(Wn116(&mut p5, &mut q5), &mut p6, &mut q6)\n    }\n    return w2.inner.r.bump(1i64)\n"));
    acc("b9r24_join_reinit_allowed", &mk("    let mut w2: W2116 = W2116(Wn116(&mut p3, &mut q3), &mut p4, &mut q4)\n    let h: W2116 = w2\n    if c == 1i64 {\n        zz = zz + 1i64\n    }\n    w2 = W2116(Wn116(&mut p1, &mut q1), &mut p2, &mut q2)\n    return w2.inner.r.bump(1i64)\n"));
    acc("b9r24_loop_reinit_allowed", &mk("    let mut w2: W2116 = W2116(Wn116(&mut p3, &mut q3), &mut p4, &mut q4)\n    let h: W2116 = w2\n    loop {\n        w2 = W2116(Wn116(&mut p1, &mut q1), &mut p2, &mut q2)\n        break\n    }\n    return w2.inner.r.bump(1i64)\n"));
    // 允：P35c C——目标字段/元素与兄弟字段不误拒
    acc(
        "b9r24_elem_from_field_target_use_allowed",
        &mk("    sa.arr[0] = sa.w\n    let z: i64 = sa.arr[0].inner.r.bump(1i64)\n    return z\n"),
    );
    acc("b9r24_field_from_field_target_and_sibling_allowed", &mk("    o.w = sa.w\n    let z: i64 = o.w.inner.r.a\n    let y: i64 = sa.arr[0].inner.r.bump(1i64)\n    return z + y\n"));
    // 拒：分支移出后 join 使用；P35c C 源字段再用（同局部/跨局部）
    rej("b9r24_move_in_branch_use_after_join_rejected", &mk("    let w2: W2116 = W2116(Wn116(&mut p3, &mut q3), &mut p4, &mut q4)\n    if c == 1i64 {\n        let h: W2116 = w2\n        zz = h.inner.r.a\n    }\n    zz = zz + w2.inner.r.a\n    return zz\n"));
    rej(
        "b9r24_field_source_reuse_rejected",
        &mk("    sa.arr[0] = sa.w\n    let z: i64 = sa.w.inner.r.bump(1i64)\n    return z\n"),
    );
    rej(
        "b9r24_field_source_read_rejected",
        &mk("    sa.arr[0] = sa.w\n    let z: i64 = sa.w.inner.r.a\n    return z\n"),
    );
    rej("b9r24_field_source_reuse_after_target_use_rejected", &mk("    sa.arr[0] = sa.w\n    let z: i64 = sa.arr[0].inner.r.a\n    let y: i64 = sa.w.inner.r.bump(1i64)\n    return z + y\n"));
    rej(
        "b9r24_cross_field_source_reuse_rejected",
        &mk("    o.w = sa.w\n    let z: i64 = sa.w.inner.r.a\n    return z\n"),
    );
}

// ---------------------------------------------------------------- B9-R25：字段/元组部分移动 FP 修复（R21 4 FP）+ 容器 API 移动（P35d）+ 解引用移出拒
/// B9-R25（B9 第二十五轮；基线 B9-R24 `7948b14d`；rustc 1.100.1 对照；**P35=B9 R21–R30**）：
/// **R21 4 保守 FP 修复 + P35d 容器 API FN + P35d a/b/c 字段路径 FP 收口（IR-83 仍 OPEN，不关闭）**：
/// - **R21 4 FP（→允）**：字段/元组**部分移动**（源此后不用）——`let h: Wn = sa.w.inner`、`let h: W2 = sa.w`、
///   `let h = w2.inner`、`let h = t.0` 旧 R21 一律拒（rustc 允）；修：移除 R21 ②「具名局部←投影来源」一律拒，
///   改由 `check_aggregate_move_uses` 字段路径跟踪：移出后源字段再用拒（`sa.w.inner`/`sa.w`/`w2.inner`/`t.0`），
///   目标/兄弟字段（`w2.r`、`t.1`、`sa.arr`）允；元素来源/经解引用移出/实参投影来源仍拒（E0508/E0507）。
/// - **P35d 容器 API 移动 FN**：`vec_push(vv, w2); w2.inner.r.bump(1)`、`vec_set(vv, 0, w2); w2…` 旧允（FN；
///   rustc E0382，元素聚合按值移入容器）；修：`VecPush`/`VecSet`/`VecInsert`/`HashMapInsert`/`HashMapGetOrInsert`
///   默认值为裸局部值聚合（含 `&mut`）→ 记 moved；合法 `vec_push` 后不再用源 → 允；裸 `&mut` 引用入 Vec 仍由
///   既有规则拒（`q` 源再用拒）。
/// - **经解引用移出**：`let h: W2 = *r`（r: `&mut W2`）→ 拒（rustc E0507）；元素来源 `let h = sa.arr[0].inner`、
///   `let h = sa.arr[0]`、`let h = a[0]` → 拒（E0508；R23 规则扩展到具名局部目标）。
///
/// 允（rustc 允）：`let h = sa.w.inner; h…`、`let h: W2 = sa.w; h…`、`let h = w2.inner; w2.r…`（兄弟字段）、
/// `let h = t.0; t.1…`、`let h: Wn = w`（裸局部移动）、合法 `vec_push(vv, w2)` / `vec_set`（源不再用）；
/// **P35d a/b/c 修复**：字段移出在分支/另一分支使用、两分支各移一次、字段重初始化后使用（CFG 路径敏感字段跟踪）。
/// 拒（rustc 拒）：部分移动后源字段再用（`sa.w.inner`/`sa.w`/`w2.inner`/`t.0`）；`vec_push(vv,w2); w2…`、
/// `vec_set(vv,0,w2); w2…`；`let h = *r`；元素来源局部移动。
/// 边界（→R26+）：字段跟踪改为 CFG 路径敏感（分支/join/重初始化）；`agg_collect_place_paths` 未覆盖的 Rvalue 变体
/// （Format/VecGet 等）保守忽略；经 `HashMapInsert` 等值聚合之外的多值容器（`vec_extend`）未跟踪；
/// `fn f(w: W2) W2 { return w }`/`fn f(t: (W2,i64)) W2 { return t.0 }` 等**返回含引用聚合**函数由
///「函数不能返回引用（v1 无生命周期）」拒（GAP/语言限制，非本轮 FN；GAP-03 边界）；R21 ①实参投影来源（字段/元组）仍保守拒。
#[test]
fn aggregate_move_field_partial_and_container_api_r25() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P117 {\n    a: i64,\n    b: i64\n}\nimpl P117 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n}\nstruct Wn117 {\n    r: &mut P117,\n    s: &mut P117\n}\nstruct W2117 {\n    inner: Wn117,\n    r: &mut P117,\n    s: &mut P117\n}\nstruct SA117 {\n    arr: [W2117; 2],\n    w: W2117\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p1: P117 = P117(1i64, 2i64)\n    let mut q1: P117 = P117(3i64, 4i64)\n    let mut p2: P117 = P117(5i64, 6i64)\n    let mut q2: P117 = P117(7i64, 8i64)\n    let mut p3: P117 = P117(11i64, 12i64)\n    let mut q3: P117 = P117(13i64, 14i64)\n    let mut p4: P117 = P117(15i64, 16i64)\n    let mut q4: P117 = P117(17i64, 18i64)\n    let mut p5: P117 = P117(21i64, 22i64)\n    let mut q5: P117 = P117(23i64, 24i64)\n    let mut p6: P117 = P117(25i64, 26i64)\n    let mut q6: P117 = P117(27i64, 28i64)\n    let mut p7: P117 = P117(31i64, 32i64)\n    let mut q7: P117 = P117(33i64, 34i64)\n    let mut p8: P117 = P117(35i64, 36i64)\n    let mut q8: P117 = P117(37i64, 38i64)\n    let mut p9: P117 = P117(41i64, 42i64)\n    let mut q9: P117 = P117(43i64, 44i64)\n    let mut p10: P117 = P117(45i64, 46i64)\n    let mut q10: P117 = P117(47i64, 48i64)\n    let mut c: i64 = 1i64\n    let mut sa: SA117 = SA117([W2117(Wn117(&mut p5, &mut q5), &mut p6, &mut q6), W2117(Wn117(&mut p7, &mut q7), &mut p8, &mut q8)], W2117(Wn117(&mut p9, &mut q9), &mut p10, &mut q10))\n{body}}}\n")
    };
    // 允：字段/元组部分移动（R21 4 FP 修复）；兄弟字段/其余元组元素；裸局部移动
    acc(
        "b9r25_field_partial_move_allowed",
        &mk("    let h: Wn117 = sa.w.inner\n    let z: i64 = h.r.bump(1i64)\n    return z\n"),
    );
    acc(
        "b9r25_field_w2_move_allowed",
        &mk("    let h: W2117 = sa.w\n    let z: i64 = h.inner.r.bump(1i64)\n    return z\n"),
    );
    acc("b9r25_local_field_partial_sibling_allowed", &mk("    let w2: W2117 = W2117(Wn117(&mut p1, &mut q1), &mut p2, &mut q2)\n    let h: Wn117 = w2.inner\n    let z: i64 = w2.r.bump(1i64)\n    let y: i64 = h.r.a\n    return z + y\n"));
    acc("b9r25_tuple_partial_sibling_allowed", &mk("    let t: (Wn117, i64) = (Wn117(&mut p1, &mut q1), 5i64)\n    let h: Wn117 = t.0\n    let z: i64 = t.1\n    let y: i64 = h.r.a\n    return z + y\n"));
    acc("b9r25_bare_wn_move_allowed", &mk("    let w: Wn117 = Wn117(&mut p1, &mut q1)\n    let h: Wn117 = w\n    let z: i64 = h.r.bump(1i64)\n    return z\n"));
    acc("b9r25_vec_push_legal_allowed", &mk("    let mut vv: Vec<W2117> = vec_new()\n    let w2: W2117 = W2117(Wn117(&mut p1, &mut q1), &mut p2, &mut q2)\n    vec_push(vv, w2)\n    return 0i64\n"));
    acc("b9r25_vec_set_legal_allowed", &mk("    let mut vv: Vec<W2117> = vec_new()\n    let w1: W2117 = W2117(Wn117(&mut p1, &mut q1), &mut p2, &mut q2)\n    vec_push(vv, w1)\n    let w2: W2117 = W2117(Wn117(&mut p3, &mut q3), &mut p4, &mut q4)\n    vec_set(vv, 0usize, w2)\n    return 0i64\n"));
    // 允（P35d a/b/c 修复）：字段移出在分支/另一分支使用；两分支各移一次；字段重初始化后使用
    acc("b9r25_field_branch_exclusive_allowed", &mk("    if c == 1i64 {\n        sa.arr[0] = sa.w\n    } else {\n        let z: i64 = sa.w.inner.r.bump(1i64)\n    }\n    return 0i64\n"));
    acc("b9r25_field_both_branches_move_allowed", &mk("    if c == 1i64 {\n        sa.arr[0] = sa.w\n    } else {\n        sa.arr[0] = sa.w\n    }\n    return 0i64\n"));
    acc("b9r25_field_reinit_then_use_allowed", &mk("    sa.arr[0] = sa.w\n    sa.w = W2117(Wn117(&mut p1, &mut q1), &mut p2, &mut q2)\n    let z: i64 = sa.w.inner.r.bump(1i64)\n    return z\n"));
    // 拒：部分移动后源字段再用；容器 API 移动后源再用；解引用移出；元素来源局部移动；分支移出后 join 使用/写子字段
    rej("b9r25_field_branch_move_join_use_rejected", &mk("    if c == 1i64 {\n        sa.arr[0] = sa.w\n    }\n    let z: i64 = sa.w.inner.r.bump(1i64)\n    return z\n"));
    rej(
        "b9r25_field_subfield_write_rejected",
        &mk("    sa.arr[0] = sa.w\n    sa.w.inner.r.a = 9i64\n    return 0i64\n"),
    );
    rej("b9r25_field_partial_source_reuse_rejected", &mk("    let h: Wn117 = sa.w.inner\n    let z: i64 = h.r.a\n    let y: i64 = sa.w.inner.r.bump(1i64)\n    return z + y\n"));
    rej("b9r25_field_w2_source_reuse_rejected", &mk("    let h: W2117 = sa.w\n    let z: i64 = h.inner.r.a\n    let y: i64 = sa.w.inner.r.bump(1i64)\n    return z + y\n"));
    rej("b9r25_local_field_source_reuse_rejected", &mk("    let w2: W2117 = W2117(Wn117(&mut p1, &mut q1), &mut p2, &mut q2)\n    let h: Wn117 = w2.inner\n    let z: i64 = h.r.a\n    let y: i64 = w2.inner.r.bump(1i64)\n    return z + y\n"));
    rej("b9r25_tuple_partial_source_reuse_rejected", &mk("    let t: (Wn117, i64) = (Wn117(&mut p1, &mut q1), 5i64)\n    let h: Wn117 = t.0\n    let z: i64 = t.0.r.bump(1i64)\n    let y: i64 = h.r.a\n    return z + y\n"));
    rej("b9r25_vec_push_source_reuse_rejected", &mk("    let mut vv: Vec<W2117> = vec_new()\n    let w2: W2117 = W2117(Wn117(&mut p1, &mut q1), &mut p2, &mut q2)\n    vec_push(vv, w2)\n    let z: i64 = w2.inner.r.bump(1i64)\n    return z\n"));
    rej("b9r25_vec_set_source_reuse_rejected", &mk("    let mut vv: Vec<W2117> = vec_new()\n    let w1: W2117 = W2117(Wn117(&mut p1, &mut q1), &mut p2, &mut q2)\n    vec_push(vv, w1)\n    let w2: W2117 = W2117(Wn117(&mut p3, &mut q3), &mut p4, &mut q4)\n    vec_set(vv, 0usize, w2)\n    let z: i64 = w2.inner.r.a\n    return z\n"));
    rej("b9r25_deref_move_rejected", &mk("    let mut w2: W2117 = W2117(Wn117(&mut p1, &mut q1), &mut p2, &mut q2)\n    let r: &mut W2117 = &mut w2\n    let h: W2117 = *r\n    let z: i64 = h.inner.r.a\n    return z\n"));
    rej(
        "b9r25_elem_local_move_rejected",
        &mk("    let h: Wn117 = sa.arr[0].inner\n    let z: i64 = h.r.a\n    return z\n"),
    );
}

// ---------------------------------------------------------------- B9-R26：R21 ① 实参/聚合字段部分移动 FP 修复（字段/元组来源进实参/聚合字段/容器值；源再用拒）
/// B9-R26（B9 第二十六轮；基线 B9-R25 `c91b5f27`；rustc 1.100.1 对照；**P35=B9 R21–R30**）：
/// **R21 ① 实参/聚合字段投影来源 FP 收口 + 容器字段来源移动（IR-83 仍 OPEN，不关闭）**：
/// - **R21 ① 实参/聚合字段投影来源 FP**：`take_val(sa.w.inner)`、`O2(sa.w)`、`take_w2(t.0)` 等字段/元组
///   部分移动（源此后不用）旧 R21 ① 一律拒（rustc 允：移动）；修：R21 ① 仅拒**元素/解引用**来源
///   （`take_val(sa.arr[0].inner)`、`O2(sa.arr[0])`、`take_w2(*r)` → E0508/E0507）；字段/元组来源改由
///   `check_aggregate_move_uses` 字段路径跟踪：`Use`/`Call` 实参/`Aggregate` 字段/容器 API value 的
///   **字段链来源**记 moved（移出后源字段/整根再用拒；目标/兄弟字段允；同语句重复移动拒「再次移动」）。
/// - **容器字段来源**：`vec_push(vv, sa.w)`、`vec_set(vv,0,sa.w)` 等把字段聚合移入容器后 `sa.w` 不可再用
///   （旧允 FN；rustc E0382）。
/// - **局部字段进实参**：`take_val(w2.inner)`（源不用）允；`w2.inner` 再用拒。
///
/// 允（rustc 允）：`take_val(sa.w.inner)`、`O2(sa.w)` 后只用 `o.w`、`take_w2(t.0)` 后 `t.1`、局部字段
/// `take_val(w2.inner)`、`vec_push(vv, sa.w)`（源不再用）、`(sa.w, 5i64)` 聚合字段移动、移出后兄弟字段
/// （`sa.arr[0]`）可用。
/// 拒（rustc 拒）：实参/聚合字段移动后源字段再用（`sa.w.inner`/`sa.w`/`w2.inner`）；同语句重复移动
/// （`take_two(sa.w, sa.w)`、`(sa.w, sa.w)`）；容器字段来源移动后源再用；元素/解引用来源进实参。
/// 边界（→R27+）：R21 ① 元素/解引用来源仍保守拒（元素为 E0508/E0507 正确；闭包 env 构造保持）；字段跟踪
/// 未覆盖的 Rvalue 变体（Format/VecGet 等）；`VecExtend` 等；`fn f(w: W2) W2 { return w }` 等返回含引用聚合
/// 函数由「函数不能返回引用（v1 无生命周期）」拒（GAP-03 边界；非本族 FN）。
#[test]
fn aggregate_move_arg_and_aggregate_field_partial_r26() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P118 {\n    a: i64,\n    b: i64\n}\nimpl P118 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n}\nstruct Wn118 {\n    r: &mut P118,\n    s: &mut P118\n}\nstruct W2118 {\n    inner: Wn118,\n    r: &mut P118,\n    s: &mut P118\n}\nstruct O2118 {\n    w: W2118\n}\nstruct SA118 {\n    arr: [W2118; 2],\n    w: W2118\n}\nfn take_wn118(x: Wn118) i64 {\n    return x.r.a\n}\nfn take_w2118(x: W2118) i64 {\n    return x.inner.r.a\n}\nfn take_two118(a: W2118, b: W2118) i64 {\n    return a.inner.r.a + b.inner.r.a\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p1: P118 = P118(1i64, 2i64)\n    let mut q1: P118 = P118(3i64, 4i64)\n    let mut p2: P118 = P118(5i64, 6i64)\n    let mut q2: P118 = P118(7i64, 8i64)\n    let mut p3: P118 = P118(11i64, 12i64)\n    let mut q3: P118 = P118(13i64, 14i64)\n    let mut p4: P118 = P118(15i64, 16i64)\n    let mut q4: P118 = P118(17i64, 18i64)\n    let mut p5: P118 = P118(21i64, 22i64)\n    let mut q5: P118 = P118(23i64, 24i64)\n    let mut p6: P118 = P118(25i64, 26i64)\n    let mut q6: P118 = P118(27i64, 28i64)\n    let mut p7: P118 = P118(31i64, 32i64)\n    let mut q7: P118 = P118(33i64, 34i64)\n    let mut p8: P118 = P118(35i64, 36i64)\n    let mut q8: P118 = P118(37i64, 38i64)\n    let mut p9: P118 = P118(41i64, 42i64)\n    let mut q9: P118 = P118(43i64, 44i64)\n    let mut p10: P118 = P118(45i64, 46i64)\n    let mut q10: P118 = P118(47i64, 48i64)\n    let mut sa: SA118 = SA118([W2118(Wn118(&mut p5, &mut q5), &mut p6, &mut q6), W2118(Wn118(&mut p7, &mut q7), &mut p8, &mut q8)], W2118(Wn118(&mut p9, &mut q9), &mut p10, &mut q10))\n{body}}}\n")
    };
    // 允：R21 ① 字段/元组部分移动进实参/聚合字段；合法容器字段来源；兄弟字段
    acc(
        "b9r26_arg_field_partial_allowed",
        &mk("    let z: i64 = take_wn118(sa.w.inner)\n    return z\n"),
    );
    acc(
        "b9r26_agg_field_move_allowed",
        &mk("    let o: O2118 = O2118(sa.w)\n    let z: i64 = o.w.inner.r.a\n    return z\n"),
    );
    acc("b9r26_tuple_arg_partial_allowed", &mk("    let t: (W2118, i64) = (W2118(Wn118(&mut p1, &mut q1), &mut p2, &mut q2), 5i64)\n    let z: i64 = take_w2118(t.0)\n    return z + t.1\n"));
    acc("b9r26_sibling_after_arg_allowed", &mk("    let z: i64 = take_wn118(sa.w.inner)\n    let y: i64 = sa.arr[0].inner.r.bump(1i64)\n    return z + y\n"));
    acc("b9r26_local_field_arg_allowed", &mk("    let w2: W2118 = W2118(Wn118(&mut p1, &mut q1), &mut p2, &mut q2)\n    let z: i64 = take_wn118(w2.inner)\n    return z\n"));
    acc(
        "b9r26_container_field_move_allowed",
        &mk("    let mut vv: Vec<W2118> = vec_new()\n    vec_push(vv, sa.w)\n    return 0i64\n"),
    );
    acc("b9r26_tuple_agg_field_move_allowed", &mk("    let tt: (W2118, i64) = (sa.w, 5i64)\n    let z: i64 = tt.0.inner.r.a\n    return z + tt.1\n"));
    acc("b9r26_container_field_inner_allowed", &mk("    let mut vv: Vec<Wn118> = vec_new()\n    vec_push(vv, sa.w.inner)\n    return 0i64\n"));
    // 拒：实参/聚合字段移动后源再用；同语句重复移动；容器字段源再用；元素/解引用来源进实参
    rej("b9r26_arg_field_reuse_rejected", &mk("    let z: i64 = take_wn118(sa.w.inner)\n    let y: i64 = sa.w.inner.r.bump(1i64)\n    return z + y\n"));
    rej(
        "b9r26_agg_field_reuse_rejected",
        &mk("    let o: O2118 = O2118(sa.w)\n    let z: i64 = sa.w.inner.r.a\n    return z\n"),
    );
    rej("b9r26_local_field_arg_reuse_rejected", &mk("    let w2: W2118 = W2118(Wn118(&mut p1, &mut q1), &mut p2, &mut q2)\n    let z: i64 = take_wn118(w2.inner)\n    let y: i64 = w2.inner.r.a\n    return z + y\n"));
    rej(
        "b9r26_dup_arg_rejected",
        &mk("    let z: i64 = take_two118(sa.w, sa.w)\n    return z\n"),
    );
    rej("b9r26_dup_tuple_agg_rejected", &mk("    let tt: (W2118, W2118) = (sa.w, sa.w)\n    let z: i64 = tt.0.inner.r.a\n    return z\n"));
    rej("b9r26_container_field_reuse_rejected", &mk("    let mut vv: Vec<W2118> = vec_new()\n    vec_push(vv, sa.w)\n    let z: i64 = sa.w.inner.r.a\n    return z\n"));
    rej(
        "b9r26_elem_arg_rejected",
        &mk("    let z: i64 = take_wn118(sa.arr[0].inner)\n    return z\n"),
    );
    rej(
        "b9r26_deref_arg_rejected",
        &mk("    let r: &mut W2118 = &mut sa.w\n    let z: i64 = take_w2118(*r)\n    return z\n"),
    );
    rej(
        "b9r26_container_field_inner_reuse_rejected",
        &mk("    let mut vv: Vec<Wn118> = vec_new()\n    vec_push(vv, sa.w.inner)\n    let z: i64 = sa.w.inner.r.a\n    return z\n"),
    );
    rej(
        "b9r26_container_elem_rejected",
        &mk("    let mut vv: Vec<W2118> = vec_new()\n    vec_push(vv, sa.arr[0])\n    return 0i64\n"),
    );
    rej(
        "b9r26_container_elem_inner_rejected",
        &mk("    let mut vv: Vec<Wn118> = vec_new()\n    vec_push(vv, sa.arr[0].inner)\n    return 0i64\n"),
    );
    rej(
        "b9r26_container_deref_rejected",
        &mk("    let mut vv: Vec<W2118> = vec_new()\n    let r: &mut W2118 = &mut sa.w\n    vec_push(vv, *r)\n    return 0i64\n"),
    );
}

// ---------------------------------------------------------------- B9-R27：容器 `vec_get` 聚合元素复制出（E0507）+ `@` 格式读取已移动字段（E0382）
/// B9-R27（B9 第二十七轮；基线 B9-R26 `58bb550b`；rustc 1.100.1 对照；**P35=B9 R21–R30**）：
/// **VecGet 聚合元素复制出（E0507）+ Format/Print 字段读取跟踪（E0382）（IR-83 仍 OPEN，不关闭）**：
/// - **`vec_get` 聚合元素**：`let w: W2 = vec_get(vv, 0usize)`（`vv: Vec<W2>`）旧允（FN；rustc E0507：
///   不能从容器下标移出非 Copy 值；复制 `&mut` 出容器→别名）；R27 拒「不能按值从容器元素取出含 `&mut`
///   的聚合（`vec_get`）…（rustc E0507）」；`vec_remove`/`vec_pop` 移出元素（所有权转出）保持允；
///   标量 `Vec<i64>` 的 `vec_get` 保持允。
/// - **Format/Print/Kprint/FormatInto 字段读取**：`print("@{sa.w.inner.r.a}")` 旧未纳入字段使用；
///   `sa.arr[0] = sa.w; print("@{sa.w.inner.r.a}")` 旧允（FN；rustc E0382）；R27 将格式实参纳入
///   `agg_collect_place_paths` → 源字段再用拒；目标字段读取（`print("@{sa.arr[0].inner.r.a}")`）与
///   移出后兄弟字段读取保持允。
///
/// 边界（→R28+）：`return t.0`/`return w` 等返回含引用聚合函数由「函数不能返回引用（v1 无生命周期）」拒
/// （GAP-03 边界，非本族 FN）；`VecExtend`/`VecGet` 之外的容器路径/复杂重初始化/闭包 env 字段捕获保持既有；
/// 格式实参仅 `Int`/`Float`/`Bool`/`Str` 操作数纳入（`Lit` 无操作数）；`Vec<&mut i64>` 的
/// `&mut *vec_get(v,i)` 重借用语义保持允（B7-R19/R25 既有规则）。
///
/// 允（rustc 允）：格式读取未移动/目标/兄弟字段；标量 `vec_get`；`vec_remove`/`vec_pop` 聚合移出。
/// 拒（rustc 拒）：`vec_get` 取含 `&mut` 聚合元素（使用/忽略均拒；E0507）；字段移出后经格式读取源字段（E0382）。
#[test]
fn aggregate_vec_get_and_format_field_use_r27() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P119 {\n    a: i64,\n    b: i64\n}\nimpl P119 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n}\nstruct Wn119 {\n    r: &mut P119,\n    s: &mut P119\n}\nstruct W2119 {\n    inner: Wn119,\n    r: &mut P119,\n    s: &mut P119\n}\nstruct SA119 {\n    arr: [W2119; 2],\n    w: W2119\n}\nfn take_wn119(x: Wn119) i64 {\n    return x.r.a\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p1: P119 = P119(1i64, 2i64)\n    let mut q1: P119 = P119(3i64, 4i64)\n    let mut p2: P119 = P119(5i64, 6i64)\n    let mut q2: P119 = P119(7i64, 8i64)\n    let mut p3: P119 = P119(11i64, 12i64)\n    let mut q3: P119 = P119(13i64, 14i64)\n    let mut p4: P119 = P119(15i64, 16i64)\n    let mut q4: P119 = P119(17i64, 18i64)\n    let mut p5: P119 = P119(21i64, 22i64)\n    let mut q5: P119 = P119(23i64, 24i64)\n    let mut p6: P119 = P119(25i64, 26i64)\n    let mut q6: P119 = P119(27i64, 28i64)\n    let mut p7: P119 = P119(31i64, 32i64)\n    let mut q7: P119 = P119(33i64, 34i64)\n    let mut p8: P119 = P119(35i64, 36i64)\n    let mut q8: P119 = P119(37i64, 38i64)\n    let mut p9: P119 = P119(41i64, 42i64)\n    let mut q9: P119 = P119(43i64, 44i64)\n    let mut p10: P119 = P119(45i64, 46i64)\n    let mut q10: P119 = P119(47i64, 48i64)\n    let mut sa: SA119 = SA119([W2119(Wn119(&mut p5, &mut q5), &mut p6, &mut q6), W2119(Wn119(&mut p7, &mut q7), &mut p8, &mut q8)], W2119(Wn119(&mut p9, &mut q9), &mut p10, &mut q10))\n{body}}}\n")
    };
    // 允：格式读取未移动/目标/兄弟字段；标量 vec_get；vec_remove/vec_pop 聚合移出
    acc(
        "b9r27_format_normal_allowed",
        &mk("    print(\"@{sa.w.inner.r.a}\")\n    return 0i64\n"),
    );
    acc(
        "b9r27_format_target_after_move_allowed",
        &mk("    sa.arr[0] = sa.w\n    print(\"@{sa.arr[0].inner.r.a}\")\n    return 0i64\n"),
    );
    acc(
        "b9r27_format_sibling_after_move_allowed",
        &mk("    sa.arr[0] = sa.w\n    print(\"@{sa.arr[1].inner.r.a}\")\n    return 0i64\n"),
    );
    acc("b9r27_vec_get_i64_allowed", &mk("    let mut vv: Vec<i64> = vec_new()\n    vec_push(vv, 1i64)\n    let x: i64 = vec_get(vv, 0usize)\n    return x\n"));
    acc("b9r27_vec_remove_agg_allowed", &mk("    let mut vv: Vec<W2119> = vec_new()\n    let w1: W2119 = W2119(Wn119(&mut p1, &mut q1), &mut p2, &mut q2)\n    vec_push(vv, w1)\n    let w: W2119 = vec_remove(vv, 0usize)\n    let z: i64 = w.inner.r.a\n    return z\n"));
    acc("b9r27_vec_pop_agg_allowed", &mk("    let mut vv: Vec<W2119> = vec_new()\n    let w1: W2119 = W2119(Wn119(&mut p1, &mut q1), &mut p2, &mut q2)\n    vec_push(vv, w1)\n    let w: W2119 = vec_pop(vv)\n    let z: i64 = w.inner.r.a\n    return z\n"));
    // 拒：vec_get 聚合元素（使用/忽略；Vec<W2>/Vec<Wn>）；格式读取已移动字段
    rej("b9r27_vec_get_agg_used_rejected", &mk("    let mut vv: Vec<W2119> = vec_new()\n    let w1: W2119 = W2119(Wn119(&mut p1, &mut q1), &mut p2, &mut q2)\n    vec_push(vv, w1)\n    let w: W2119 = vec_get(vv, 0usize)\n    let z: i64 = w.inner.r.a\n    return z\n"));
    rej("b9r27_vec_get_agg_ignored_rejected", &mk("    let mut vv: Vec<W2119> = vec_new()\n    let w1: W2119 = W2119(Wn119(&mut p1, &mut q1), &mut p2, &mut q2)\n    vec_push(vv, w1)\n    let w: W2119 = vec_get(vv, 0usize)\n    return 0i64\n"));
    rej("b9r27_vec_get_wn_rejected", &mk("    let mut vv: Vec<Wn119> = vec_new()\n    let h1: Wn119 = Wn119(&mut p1, &mut q1)\n    vec_push(vv, h1)\n    let h: Wn119 = vec_get(vv, 0usize)\n    let z: i64 = h.r.a\n    return z\n"));
    rej(
        "b9r27_format_after_move_rejected",
        &mk("    sa.arr[0] = sa.w\n    print(\"@{sa.w.inner.r.a}\")\n    return 0i64\n"),
    );
    rej("b9r27_format_after_arg_move_rejected", &mk("    let z: i64 = take_wn119(sa.w.inner)\n    print(\"@{sa.w.inner.r.a}\")\n    return z\n"));
}

// ---------------------------------------------------------------- B9-R28：`vec_extend` 聚合切片复制出（E0507/E0508）+ 闭包字段读取边界
/// B9-R28（B9 第二十八轮；基线 B9-R27 `5037e4ca`；rustc 1.100.1 对照；**P35=B9 R21–R30**）：
/// **`vec_extend` 聚合切片复制出收口 + 闭包 env 字段读取边界（IR-83 仍 OPEN，不关闭）**：
/// - **`vec_extend` 聚合切片（E0507/E0508）**：`let mut v1: Vec<W2> = vec_new(); vec_extend(v1, &sa.arr)`
///   旧允（FN；rustc E0507/E0508：切片元素不可按值移出；复制 `&mut` 进容器→与源切片元素别名）；
///   R28 拒「不能按值把含 `&mut` 的聚合从切片复制进容器（`vec_extend`）…（rustc E0507/E0508）」；
///   标量 `Vec<i64>` 的 `vec_extend(v, &[i64;2])`/字段切片保持允；`Vec<&mut i64>` 的 `vec_extend`
///   仍由既有规则拒（`不能用 vec_extend 复制 &mut 引用元素`）。
/// - **闭包字段读取边界（既有规则；本轮探针确认）**：闭包正常读字段（`|| -> i64 { return sa.w.inner.r.a }`）
///   保持允；字段移出后闭包读源字段 → 拒（字段路径）；闭包先捕获后移出 → 拒（既有闭包 env 规则）。
///   **FP 边界**：Man 闭包 env 复制**整根**聚合（既有设计）；`sa.arr[0]=sa.w` 后闭包读目标
///   `sa.arr[0].inner.r.a`（Rust 2021 不相交捕获允）→ Man 因整根拷贝判「已移动字段」拒（保守 FP→R29+）。
///
/// 允（rustc 允）：标量 `vec_extend`（本地数组/字段切片）；闭包正常读字段；R7–R27 全部。
/// 拒（rustc 拒）：`vec_extend` 聚合切片（`&sa.arr`、本地 `[W2;2]`/`[Wn;2]`）；闭包读已移动字段；
/// 闭包先捕获后移出。
/// 边界（→R29+）：`return t.0`/`return w`（v1 无生命周期 GAP，非本族 FN）；闭包整根 env 捕获的
/// 部分移动后目标读取 FP；更细部分重初始化/循环内重初始化；其余未覆盖 Rvalue 变体。
#[test]
fn aggregate_vec_extend_slice_and_closure_r28() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P120 {\n    a: i64,\n    b: i64\n}\nimpl P120 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n}\nstruct Wn120 {\n    r: &mut P120,\n    s: &mut P120\n}\nstruct W2120 {\n    inner: Wn120,\n    r: &mut P120,\n    s: &mut P120\n}\nstruct SA120 {\n    arr: [W2120; 2],\n    w: W2120\n}\nstruct SI120 {\n    a: [i64; 2]\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p1: P120 = P120(1i64, 2i64)\n    let mut q1: P120 = P120(3i64, 4i64)\n    let mut p2: P120 = P120(5i64, 6i64)\n    let mut q2: P120 = P120(7i64, 8i64)\n    let mut p3: P120 = P120(11i64, 12i64)\n    let mut q3: P120 = P120(13i64, 14i64)\n    let mut p4: P120 = P120(15i64, 16i64)\n    let mut q4: P120 = P120(17i64, 18i64)\n    let mut p5: P120 = P120(21i64, 22i64)\n    let mut q5: P120 = P120(23i64, 24i64)\n    let mut p6: P120 = P120(25i64, 26i64)\n    let mut q6: P120 = P120(27i64, 28i64)\n    let mut p7: P120 = P120(31i64, 32i64)\n    let mut q7: P120 = P120(33i64, 34i64)\n    let mut p8: P120 = P120(35i64, 36i64)\n    let mut q8: P120 = P120(37i64, 38i64)\n    let mut p9: P120 = P120(41i64, 42i64)\n    let mut q9: P120 = P120(43i64, 44i64)\n    let mut p10: P120 = P120(45i64, 46i64)\n    let mut q10: P120 = P120(47i64, 48i64)\n    let mut sa: SA120 = SA120([W2120(Wn120(&mut p5, &mut q5), &mut p6, &mut q6), W2120(Wn120(&mut p7, &mut q7), &mut p8, &mut q8)], W2120(Wn120(&mut p9, &mut q9), &mut p10, &mut q10))\n    let si: SI120 = SI120([1i64, 2i64])\n{body}}}\n")
    };
    // 允：标量 vec_extend（本地数组/字段切片）；闭包正常读字段
    acc("b9r28_vec_extend_i64_local_allowed", &mk("    let mut v1: Vec<i64> = vec_new()\n    let a: [i64; 2] = [1i64, 2i64]\n    vec_extend(v1, &a)\n    let z: i64 = vec_get(v1, 1usize)\n    return z\n"));
    acc("b9r28_vec_extend_i64_field_allowed", &mk("    let mut v1: Vec<i64> = vec_new()\n    vec_extend(v1, &si.a)\n    let z: i64 = vec_get(v1, 1usize)\n    return z\n"));
    acc(
        "b9r28_closure_read_normal_allowed",
        &mk(
            "    let f = || -> i64 { return sa.w.inner.r.a }\n    let z: i64 = f()\n    return z\n",
        ),
    );
    acc("b9r28_vec_push_get_scalar_allowed", &mk("    let mut v1: Vec<i64> = vec_new()\n    vec_push(v1, 3i64)\n    let z: i64 = vec_get(v1, 0usize)\n    return z\n"));
    // 拒：vec_extend 聚合切片（sa.arr/本地数组；使用/忽略）；闭包读已移动字段；闭包先捕获后移出
    rej("b9r28_vec_extend_agg_ignored_rejected", &mk("    let mut v1: Vec<W2120> = vec_new()\n    vec_extend(v1, &sa.arr)\n    return 0i64\n"));
    rej("b9r28_vec_extend_agg_used_rejected", &mk("    let mut v1: Vec<W2120> = vec_new()\n    vec_extend(v1, &sa.arr)\n    let z: i64 = sa.arr[0].inner.r.a\n    return z\n"));
    rej("b9r28_vec_extend_local_w2_rejected", &mk("    let mut v1: Vec<W2120> = vec_new()\n    let a: [W2120; 1] = [W2120(Wn120(&mut p1, &mut q1), &mut p2, &mut q2)]\n    vec_extend(v1, &a)\n    return 0i64\n"));
    rej("b9r28_vec_extend_local_wn_rejected", &mk("    let mut v1: Vec<Wn120> = vec_new()\n    let a: [Wn120; 1] = [Wn120(&mut p1, &mut q1)]\n    vec_extend(v1, &a)\n    return 0i64\n"));
    rej("b9r28_closure_after_field_move_rejected", &mk("    sa.arr[0] = sa.w\n    let f = || -> i64 { return sa.w.inner.r.a }\n    let z: i64 = f()\n    return z\n"));
    rej("b9r28_closure_capture_then_move_rejected", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    sa.arr[0] = sa.w\n    let z: i64 = f()\n    return z\n"));
}

// ---------------------------------------------------------------- B9-R29：`vec_get` 值聚合的只读链（`vec_get(vv,0).inner.r.a` 读；P35g FP）
/// B9-R29（B9 第二十九轮；基线 B9-R28 `f0c8a803`；rustc 1.100.1 对照；**P35=B9 R21–R30**）：
/// **`vec_get` 值聚合的共享标量读链收口（P35g FP）+ 可变/整体使用保持拒（IR-83 仍 OPEN，不关闭）**：
/// - **P35g FP**：`vec_get(vv, 0usize).inner.r.a`（字段读）、`print("@{vec_get(vv,0).inner.r.a}")` 旧拒
///   （R27 对值聚合 `VecGet` 一律拒；rustc 允：`vv[0].inner.r.a` 只读）；修：`vec_get_reads_only`——
///   MIR 读嵌套字段会先把中间值聚合/`&mut` 字段复制进内部临时（`_u = copy _t.inner`、`_v = copy _u.r`），
///   以 `safe` 追踪只读链（内部临时 ← safe 字段链）；仅当 safe 根上全部使用为**标量读/共享标量借用**
///   且至少一次读时允许；B7-R17「内部临时 ← 投影 `&mut`」对**内部临时源**放行（用户可见复制仍拒）。
/// - **仍拒**：绑定/整体移动（`let w: W2 = vec_get(..)`、`let h: Wn = vec_get(..).inner`）、按值传参
///   （`take_wn(vec_get(..).inner)`）、可变借用/方法（`vec_get(..).inner.r.bump(1)`）、无使用（`let w = vec_get..`）、
///   索引读等（E0507 族；复制 `&mut` 走可变借用会别名）。
///
/// 允（rustc 允）：`vec_get(vv,0).inner.r.a` 读、格式化读、`+ 1`、`&vec_get(..).inner.r.a` 共享标量引用、标量 `vec_get`。
/// 拒（rustc 拒）：绑定/传参整体或值聚合字段、可变借用/方法、无使用（E0507 族）。
/// 边界（→R30+）：闭包整根 env 捕获部分移动后目标/兄弟读 FP；`return t.0`/`return w`（v1 无生命周期 GAP，
/// 非本族 FN）；`vec_get(vv,0).arr[0]`（含 Index）保守拒；Vec-of-agg/`HashMapGet`、复杂重初始化；
/// `VecGet` 读链含 `&mut` 字段时可变借用仍拒（正确；只读链放行）。
#[test]
fn aggregate_vec_get_read_through_r29() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P121 {\n    a: i64,\n    b: i64\n}\nimpl P121 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n}\nstruct Wn121 {\n    r: &mut P121,\n    s: &mut P121\n}\nstruct W2121 {\n    inner: Wn121,\n    r: &mut P121,\n    s: &mut P121\n}\nfn take_wn121(x: Wn121) i64 {\n    return x.r.a\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p1: P121 = P121(1i64, 2i64)\n    let mut q1: P121 = P121(3i64, 4i64)\n    let mut p2: P121 = P121(5i64, 6i64)\n    let mut q2: P121 = P121(7i64, 8i64)\n    let mut vv: Vec<W2121> = vec_new()\n    let w1: W2121 = W2121(Wn121(&mut p1, &mut q1), &mut p2, &mut q2)\n    vec_push(vv, w1)\n{body}}}\n")
    };
    // 允：P35g FP 修复——vec_get 值聚合的标量字段读/格式化读/共享标量引用
    acc(
        "b9r29_vec_get_field_read_allowed",
        &mk("    let z: i64 = vec_get(vv, 0usize).inner.r.a\n    return z\n"),
    );
    acc(
        "b9r29_vec_get_format_read_allowed",
        &mk("    print(\"@{vec_get(vv, 0usize).inner.r.a}\")\n    return 0i64\n"),
    );
    acc(
        "b9r29_vec_get_field_add_allowed",
        &mk("    let z: i64 = vec_get(vv, 0usize).inner.r.a + 1i64\n    return z\n"),
    );
    acc(
        "b9r29_vec_get_shared_ref_scalar_allowed",
        &mk(
            "    let q: &i64 = &vec_get(vv, 0usize).inner.r.a\n    let z: i64 = *q\n    return z\n",
        ),
    );
    acc("b9r29_vec_get_i64_allowed", &mk("    let mut vs: Vec<i64> = vec_new()\n    vec_push(vs, 5i64)\n    let z: i64 = vec_get(vs, 0usize)\n    return z\n"));
    // 拒：绑定/整体/值聚合字段/传参/可变借用/无使用（E0507 族）
    rej(
        "b9r29_vec_get_bind_whole_rejected",
        &mk("    let w: W2121 = vec_get(vv, 0usize)\n    let z: i64 = w.inner.r.a\n    return z\n"),
    );
    rej(
        "b9r29_vec_get_bind_wn_rejected",
        &mk("    let h: Wn121 = vec_get(vv, 0usize).inner\n    let z: i64 = h.r.a\n    return z\n"),
    );
    rej(
        "b9r29_vec_get_pass_wn_rejected",
        &mk("    let z: i64 = take_wn121(vec_get(vv, 0usize).inner)\n    return z\n"),
    );
    rej(
        "b9r29_vec_get_mut_bump_rejected",
        &mk("    let z: i64 = vec_get(vv, 0usize).inner.r.bump(1i64)\n    return z\n"),
    );
    rej(
        "b9r29_vec_get_unused_bind_rejected",
        &mk("    let w: W2121 = vec_get(vv, 0usize)\n    return 0i64\n"),
    );
}

// ---------------------------------------------------------------- B9-R30：`vec_get` 只读链的 Index 读（`vec_get(vv,0).arr[0].inner.r.a`；R29 §4 FP）
/// B9-R30（B9 第三十轮；基线 B9-R29 `9f29ef6b`；rustc 1.100.1 对照；**P35=B9 R21–R30**）：
/// **`vec_get` 只读链支持 Index 字段元素读（R29 残留 FP）+ 写/绑定/传参/可变借用保持拒（IR-83 仍 OPEN，不关闭）**：
/// - **R29 §4 FP**：`vec_get(vv, 0usize).arr[0].inner.r.a`、`print("@{vec_get(vv,0).arr[0].inner.r.a}")`
///   （`SA2 { arr: [W2;2], w: W2, ix: [i64;2] }`）R29 拒（`vec_get_reads_only` 的 `scalar_read` 与只读链
///   拒绝 Index 投影）；rustc 允：`vv[0].arr[0].inner.r.a` 只读；修：`scalar_read` 允许 Index；
///   只读链 `safe` 边允许 Field|Index（`_u = copy _t.arr`、`_v = copy _u[0]` 等中间复制仍只读追踪）。
/// - **仍拒**：绑定元素聚合/整体（`let w: W2 = vec_get(..).arr[0]`、`let w: W2 = vec_get(..)`、
///   `let h: Wn = vec_get(..).w.inner`）、按值传参（`take_w2(vec_get(..).arr[0])`）、可变借用/方法
///   （`vec_get(..).arr[0].inner.r.bump(1)`）、写（`vec_get(..).arr[0].. = ..` 非地点/拒）等（E0507 族）。
///
/// 允（rustc 允）：`vec_get(vv,0).arr[0].inner.r.a` 读/格式化读/`+1`；`vec_get(vv,0).ix[1]` 标量数组读；
/// `vec_get(vv,0).w.inner.r.a` 字段读；R7–R29 全部。
/// 拒（rustc 拒）：绑定元素聚合/整体/值聚合字段；按值传参；可变借用/方法；无使用绑定等（E0507 族）。
/// 边界（→R31+）：闭包整根 env 捕获部分移动后目标/兄弟读 FP；`return t.0`/`return w`（v1 无生命周期 GAP，
/// 非本族 FN）；Vec-of-agg 嵌套/`HashMapGet`；复杂重初始化；其余未覆盖 Rvalue 变体。
#[test]
fn aggregate_vec_get_index_read_through_r30() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P122 {\n    a: i64,\n    b: i64\n}\nimpl P122 {\n    fn bump(&mut self, k: i64) i64 {\n        self.a += k\n        return self.a\n    }\n}\nstruct Wn122 {\n    r: &mut P122,\n    s: &mut P122\n}\nstruct W2122 {\n    inner: Wn122,\n    r: &mut P122,\n    s: &mut P122\n}\nstruct SA122 {\n    arr: [W2122; 2],\n    w: W2122,\n    ix: [i64; 2]\n}\nfn take_w2122(x: W2122) i64 {\n    return x.inner.r.a\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p1: P122 = P122(1i64, 2i64)\n    let mut q1: P122 = P122(3i64, 4i64)\n    let mut p2: P122 = P122(5i64, 6i64)\n    let mut q2: P122 = P122(7i64, 8i64)\n    let mut p3: P122 = P122(11i64, 12i64)\n    let mut q3: P122 = P122(13i64, 14i64)\n    let mut p4: P122 = P122(15i64, 16i64)\n    let mut q4: P122 = P122(17i64, 18i64)\n    let mut p5: P122 = P122(21i64, 22i64)\n    let mut q5: P122 = P122(23i64, 24i64)\n    let mut p6: P122 = P122(25i64, 26i64)\n    let mut q6: P122 = P122(27i64, 28i64)\n    let mut vv: Vec<SA122> = vec_new()\n    let s1: SA122 = SA122([W2122(Wn122(&mut p1, &mut q1), &mut p2, &mut q2), W2122(Wn122(&mut p3, &mut q3), &mut p4, &mut q4)], W2122(Wn122(&mut p5, &mut q5), &mut p6, &mut q6), [7i64, 8i64])\n    vec_push(vv, s1)\n{body}}}\n")
    };
    // 允：R29 §4 FP 修复——Index 只读链（数组元素聚合字段读/格式化读/标量数组读/字段读/算术）
    acc(
        "b9r30_arr_elem_field_read_allowed",
        &mk("    let z: i64 = vec_get(vv, 0usize).arr[0].inner.r.a\n    return z\n"),
    );
    acc(
        "b9r30_arr_elem_format_allowed",
        &mk("    print(\"@{vec_get(vv, 0usize).arr[0].inner.r.a}\")\n    return 0i64\n"),
    );
    acc(
        "b9r30_scalar_array_read_allowed",
        &mk("    let z: i64 = vec_get(vv, 0usize).ix[1]\n    return z\n"),
    );
    acc(
        "b9r30_w_field_read_allowed",
        &mk("    let z: i64 = vec_get(vv, 0usize).w.inner.r.a\n    return z\n"),
    );
    acc(
        "b9r30_arr_elem_add_allowed",
        &mk("    let z: i64 = vec_get(vv, 0usize).arr[0].inner.r.a + 1i64\n    return z\n"),
    );
    // 拒：绑定元素聚合/整体/值聚合字段；按值传参；可变借用/方法
    rej("b9r30_bind_elem_agg_rejected", &mk("    let w: W2122 = vec_get(vv, 0usize).arr[0]\n    let z: i64 = w.inner.r.a\n    return z\n"));
    rej("b9r30_bind_whole_rejected", &mk("    let w: SA122 = vec_get(vv, 0usize)\n    let z: i64 = w.w.inner.r.a\n    return z\n"));
    rej("b9r30_bind_field_agg_rejected", &mk("    let h: Wn122 = vec_get(vv, 0usize).w.inner\n    let z: i64 = h.r.a\n    return z\n"));
    rej(
        "b9r30_pass_elem_agg_rejected",
        &mk("    let z: i64 = take_w2122(vec_get(vv, 0usize).arr[0])\n    return z\n"),
    );
    rej(
        "b9r30_elem_mut_bump_rejected",
        &mk("    let z: i64 = vec_get(vv, 0usize).arr[0].inner.r.bump(1i64)\n    return z\n"),
    );
}

// ---------------------------------------------------------------- B9-R31：闭包 env 精确捕获（不相交字段读；P35h/P35j FP）
/// B9-R31（B9 第三十一轮；P36 首轮；基线 B9-R30 `2a3996de`；rustc 1.100.1 对照）：
/// **闭包 env 整根捕获改为按闭包体实际访问字段路径检查（Rust 2021 不相交捕获）——P35h/P35j FP 收口；源字段读/捕获后移出保持拒（IR-83 仍 OPEN，不关闭）**：
/// - **FP（R28–R30 观察）**：`sa.arr[0] = sa.w; let f = || -> i64 { return sa.arr[0].inner.r.a }; f()`
///   （Man 闭包 env 复制整根 `sa`；`sa.arr[0]=sa.w` 后 env 整根捕获被「已移动字段 sa.w」命中 → 拒；
///   rustc 2021 不相交捕获只捕获 `sa.arr` → 允）。
/// - **修（`crates/l-borrow/src/check.rs` R31）**：`check_aggregate_move_uses` 接收 `fns`；
///   `closure_capture_paths` 扫描闭包体（`_0.*.capK` 载入 → 临时 → 字段前缀，直到首个 Index/Deref；
///   整根使用→空前缀；未见读取→整根保守）；env 定义语句用「被闭包体用到的字段路径」替代整根
///   `(root, [])` 参与 `field_hit`：`(sa,["arr"])` 不被 `(sa,["w"])` 命中→允；`(sa,["w"])` 命中→拒。
/// - **仍拒**：闭包读已移出源字段（`sa.w`）；闭包同时读目标与已移出源字段；闭包捕获后移出
///   （`check_closure_mut_capture`）；闭包内绑定元素聚合（`let x: W2 = sa.arr[0]`；E0508）。
///
/// 允（rustc 允）：移出 `sa.w` 后闭包只读目标 `sa.arr[0]`/`sa.arr[1]`（含格式化读）；闭包正常读字段。
/// 拒（rustc 拒）：移出后闭包读源 `sa.w`；同时读目标+源；捕获后移出（源/目标）；闭包内绑定元素聚合。
/// 边界（→R32+）：`return t.0`/`return w`（v1 无生命周期 GAP，非本族 FN）；Vec-of-agg 嵌套/`HashMapGet`；
/// 复杂重初始化；其余未覆盖 Rvalue 变体；闭包体经函数调用间接读 env 字段（未见字段→整根保守）。
#[test]
fn closure_disjoint_capture_after_move_r31() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P123 {\n    a: i64,\n    b: i64\n}\nstruct Wn123 {\n    r: &mut P123,\n    s: &mut P123\n}\nstruct W2123 {\n    inner: Wn123,\n    r: &mut P123,\n    s: &mut P123\n}\nstruct SA123 {\n    arr: [W2123; 2],\n    w: W2123\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p1: P123 = P123(1i64, 2i64)\n    let mut q1: P123 = P123(3i64, 4i64)\n    let mut p2: P123 = P123(5i64, 6i64)\n    let mut q2: P123 = P123(7i64, 8i64)\n    let mut p3: P123 = P123(11i64, 12i64)\n    let mut q3: P123 = P123(13i64, 14i64)\n    let mut p4: P123 = P123(15i64, 16i64)\n    let mut q4: P123 = P123(17i64, 18i64)\n    let mut p5: P123 = P123(21i64, 22i64)\n    let mut q5: P123 = P123(23i64, 24i64)\n    let mut p6: P123 = P123(25i64, 26i64)\n    let mut q6: P123 = P123(27i64, 28i64)\n    let mut sa: SA123 = SA123([W2123(Wn123(&mut p1, &mut q1), &mut p2, &mut q2), W2123(Wn123(&mut p3, &mut q3), &mut p4, &mut q4)], W2123(Wn123(&mut p5, &mut q5), &mut p6, &mut q6))\n{body}}}\n")
    };
    // 允：P35h/P35j FP——移出 `sa.w` 后闭包只读不相交目标字段（arr[0]/arr[1]/格式化读）
    acc("b9r31_closure_after_move_target_allowed", &mk("    sa.arr[0] = sa.w\n    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    let z: i64 = f()\n    return z\n"));
    acc("b9r31_closure_after_move_target_arr1_allowed", &mk("    sa.arr[0] = sa.w\n    let f = || -> i64 { return sa.arr[1].inner.r.a }\n    let z: i64 = f()\n    return z\n"));
    acc("b9r31_closure_after_move_target_format_allowed", &mk("    sa.arr[0] = sa.w\n    let f = || -> i64 { print(\"@{sa.arr[0].inner.r.a}\")\n        return 0i64 }\n    let z: i64 = f()\n    return z\n"));
    acc("b9r31_closure_read_normal_allowed", &mk("    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    let z: i64 = f()\n    return z\n"));
    // 拒：移出后闭包读源字段；同时读目标+源；捕获后移出；闭包内绑定元素聚合
    rej("b9r31_closure_after_move_source_rejected", &mk("    sa.arr[0] = sa.w\n    let f = || -> i64 { return sa.w.inner.r.a }\n    let z: i64 = f()\n    return z\n"));
    rej("b9r31_closure_after_move_target_and_source_rejected", &mk("    sa.arr[0] = sa.w\n    let f = || -> i64 { let a: i64 = sa.arr[0].inner.r.a\n        let b: i64 = sa.w.inner.r.a\n        return a + b }\n    let z: i64 = f()\n    return z\n"));
    rej("b9r31_closure_capture_then_move_source_rejected", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    sa.arr[0] = sa.w\n    let z: i64 = f()\n    return z\n"));
    rej("b9r31_closure_capture_then_move_target_rejected", &mk("    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    sa.arr[0] = sa.w\n    let z: i64 = f()\n    return z\n"));
    rej("b9r31_closure_bind_elem_agg_rejected", &mk("    sa.arr[0] = sa.w\n    let f = || -> i64 { let x: W2123 = sa.arr[0]\n        return x.inner.r.a }\n    let z: i64 = f()\n    return z\n"));
}

// ---------------------------------------------------------------- B9-R32：捕获后使用按捕获路径重叠判定（移出不相交字段允；D318 FP）
/// B9-R32（B9 第三十二轮；P36；基线 B9-R31 `4bd0e45c`；rustc 1.100.1 对照）：
/// **闭包捕获后使用按「捕获路径重叠」判定（Rust 2021 不相交捕获）——D318 捕获后移出不相交字段 FP 收口；捕获字段移动/写保持拒（IR-83 仍 OPEN，不关闭）**：
/// - **D318 FP**：`let f = || -> i64 { return sa.arr[0].inner.r.a }; let g: W2 = sa.w; f()`
///   （闭包只捕获 `sa.arr`；之后移动不相交 `sa.w` 到局部；Rust 允；Man `check_closure_mut_capture`
///   按整根 `sa` 捕获一律拒）→ R31 后拒；R32 修。
/// - **修（`crates/l-borrow/src/check.rs` R32）**：`check_closure_mut_capture(f, fns, types, diags)`；
///   为每个闭包聚合建 `closure_paths`（env 字段 → (捕获源根, 闭包体字段前缀)）；捕获源为**含 `&mut` 聚合**
///   （`sa`）时，捕获后使用按 `stmt_paths_for_root` + `paths_overlap` 判定：仅当使用路径与闭包体捕获路径
///   重叠（空=整根、互为前缀）才拒；裸 `&mut` 引用局部（`r`）保持整根拒绝；未覆盖 Rvalue 变体按整根保守。
/// - **仍拒**：闭包读 `sa.arr` 后写 `sa.arr[..]`（E0506）；闭包读 `sa.w` 后移动 `sa.w`（E0505）；
///   同时读目标+源后移源；整根捕获（`take_sa(sa)`）后移 `sa.w`；R28 捕获后移出（源/目标）。
///
/// 允（rustc 允）：闭包读 `sa.arr[0]`/`arr[1]`/格式化读后，移动不相交 `sa.w` 到局部并调用闭包；
/// 闭包正常读。
/// 拒（rustc 拒）：写被捕获的 `sa.arr`；移动被捕获的 `sa.w`；整根捕获后动 `sa.w`；R28 捕获后移出。
/// 边界（→R33+）：闭包捕获后**共享读**同一字段（`sa.arr[0]`）仍保守拒（Rust 共享+共享允；仅路径重叠不区分读/写）；
/// 闭包捕获后经根 `&mut`（`p1` 等）写仍拒（保守）；嵌套闭包/FnMut；闭包间接 env；`return t.0`/`return w`（v1 无生命周期 GAP）；Vec-of-agg/`HashMapGet`。
#[test]
fn closure_capture_path_precise_after_capture_r32() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P124 {\n    a: i64,\n    b: i64\n}\nstruct Wn124 {\n    r: &mut P124,\n    s: &mut P124\n}\nstruct W2124 {\n    inner: Wn124,\n    r: &mut P124,\n    s: &mut P124\n}\nstruct SA124 {\n    arr: [W2124; 2],\n    w: W2124\n}\nfn take_sa124(x: SA124) i64 {\n    return x.arr[0].inner.r.a\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p1: P124 = P124(1i64, 2i64)\n    let mut q1: P124 = P124(3i64, 4i64)\n    let mut p2: P124 = P124(5i64, 6i64)\n    let mut q2: P124 = P124(7i64, 8i64)\n    let mut p3: P124 = P124(11i64, 12i64)\n    let mut q3: P124 = P124(13i64, 14i64)\n    let mut p4: P124 = P124(15i64, 16i64)\n    let mut q4: P124 = P124(17i64, 18i64)\n    let mut p5: P124 = P124(21i64, 22i64)\n    let mut q5: P124 = P124(23i64, 24i64)\n    let mut p6: P124 = P124(25i64, 26i64)\n    let mut q6: P124 = P124(27i64, 28i64)\n    let mut sa: SA124 = SA124([W2124(Wn124(&mut p1, &mut q1), &mut p2, &mut q2), W2124(Wn124(&mut p3, &mut q3), &mut p4, &mut q4)], W2124(Wn124(&mut p5, &mut q5), &mut p6, &mut q6))\n{body}}}\n")
    };
    // 允：捕获后移动不相交字段（闭包只捕获 sa.arr；移出 sa.w）——D318 FP
    acc("b9r32_capture_then_move_disjoint_allowed", &mk("    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    let g: W2124 = sa.w\n    let z: i64 = f()\n    let t: i64 = g.inner.r.a\n    return z + t\n"));
    acc("b9r32_capture_then_move_disjoint_arr1_allowed", &mk("    let f = || -> i64 { return sa.arr[1].inner.r.a }\n    let g: W2124 = sa.w\n    let z: i64 = f()\n    let t: i64 = g.inner.r.a\n    return z + t\n"));
    acc("b9r32_capture_format_then_move_disjoint_allowed", &mk("    let f = || -> i64 { print(\"@{sa.arr[0].inner.r.a}\")\n        return 0i64 }\n    let g: W2124 = sa.w\n    let z: i64 = f()\n    let t: i64 = g.inner.r.a\n    return z + t\n"));
    acc("b9r32_capture_no_move_allowed", &mk("    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    let z: i64 = f()\n    return z\n"));
    // 拒：写被捕获 arr；移动被捕获 w；整根捕获后动 w；同时读目标+源后移源
    rej("b9r32_capture_then_write_arr_rejected", &mk("    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    sa.arr[1] = sa.w\n    let z: i64 = f()\n    return z\n"));
    rej("b9r32_capture_then_move_to_arr_rejected", &mk("    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    let g: W2124 = sa.w\n    sa.arr[1] = g\n    let z: i64 = f()\n    return z\n"));
    rej("b9r32_capture_then_move_captured_w_rejected", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let g: W2124 = sa.w\n    let z: i64 = f()\n    let t: i64 = g.inner.r.a\n    return z + t\n"));
    rej("b9r32_capture_both_then_move_w_rejected", &mk("    let f = || -> i64 { let a: i64 = sa.arr[0].inner.r.a\n        let b: i64 = sa.w.inner.r.a\n        return a + b }\n    let g: W2124 = sa.w\n    let z: i64 = f()\n    return z\n"));
    rej("b9r32_capture_whole_then_move_w_rejected", &mk("    let f = || -> i64 { return take_sa124(sa) }\n    let g: W2124 = sa.w\n    let z: i64 = f()\n    let t: i64 = g.inner.r.a\n    return z + t\n"));
}

// ---------------------------------------------------------------- B9-R34：循环/分支重初始化 + 多 cap/间接闭包（P36b 差分验证）
/// B9-R34（B9 第三十四轮；P36b；基线 B9-R33 `bf79a639`；rustc 1.100.1 对照）：
/// **循环/分支重初始化组合（C12/E1 抽验）+ 多 cap/经函数间接读 env 闭包（A17 抽验）——对齐 14 例；新发现 1 例 FN-DIFF（循环字段重借用，Rust 保守拒绝；运行时安全；待 Lead 决定）**：
/// - **对齐（14 例）**：`while` 重初始化（fresh 根）/循环内移出/移出+重初始化/`if` 移出+else 重初始化/双分支重初始化/`loop` 重初始化+break/`loop` 移出+break/`loop` 无条件 break 移出/双分支移出 → 与 rustc 一致（E0499/E0382/允）。
/// - **多 cap/间接**：`sa.arr[0]=sa.w` 后闭包读 `sa.arr`+`sb.arr`（两 cap）允；闭包只读 `sb.w` 允；闭包经 `rd_sa(&sa)`/`rd_w(&sa.w)` 后移 `sa.w` 拒（Rust E0505）；闭包经 `rd_w(&sa.arr[0])` 后移 `sa.w` 允（不相交）；移出目标后闭包经 `rd_w(&sa.arr[0])` 读允。
/// - **新发现 FN-DIFF（R34；非 P0；运行时安全；待 Lead 决定修/接受）**：`while i<2 { sa.w = W2(fresh13); let g: W2 = sa.w; sa.w = W2(fresh15); i+=1 }; sa.w.inner.r.a` —— Rust 报 E0499（循环内字段重借用的保守分析；旧值在循环出口可能仍持借），Man 允；逐次执行无别名（g 每轮末 drop，重赋前旧值已移出/覆盖）→ 非 unsoundness；矩阵新增 C23（FN-DIFF）并上报 Lead。
///
/// 允（rustc 允）：双分支重初始化；两分支各移出；`loop { let g=sa.w; break }`；多 cap/间接不相交读；移出目标后间接读。
/// 拒（rustc 拒）：循环内重初始化同根（E0499）；循环内每轮移出（E0382）；`if` 移出+else 重初始化后使用（E0382）；`loop` 移出+条件 break（E0382）；闭包经函数借整 `sa`/`sa.w` 后移 `sa.w`（E0505）。
/// 边界（→R35+）：C23 FN-DIFF 待 Lead；复杂/循环重初始化其余组合、fn 内间接 env 其他形态；`return t.0`/`return w`=GAP-03；IR-83 保持 OPEN。
#[test]
fn loop_reinit_and_multi_cap_closure_r34() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P125 {\n    a: i64,\n    b: i64\n}\nstruct Wn125 {\n    r: &mut P125,\n    s: &mut P125\n}\nstruct W2125 {\n    inner: Wn125,\n    r: &mut P125,\n    s: &mut P125\n}\nstruct SA125 {\n    arr: [W2125; 2],\n    w: W2125\n}\nstruct SB125 {\n    arr: [W2125; 2],\n    w: W2125\n}\nfn rd_sa125(x: &SA125) i64 {\n    return x.arr[0].inner.r.a\n}\nfn rd_w125(x: &W2125) i64 {\n    return x.inner.r.a\n}\n";
    let setp = |body: &str| {
        format!("    let mut sa: SA125 = SA125([W2125(Wn125(&mut p1, &mut q1), &mut p2, &mut q2), W2125(Wn125(&mut p3, &mut q3), &mut p4, &mut q4)], W2125(Wn125(&mut p5, &mut q5), &mut p6, &mut q6))\n    let mut sb: SB125 = SB125([W2125(Wn125(&mut p7, &mut q7), &mut p8, &mut q8), W2125(Wn125(&mut p9, &mut q9), &mut p10, &mut q10)], W2125(Wn125(&mut p11, &mut q11), &mut p12, &mut q12))\n{body}")
    };
    let mk = |body: &str| {
        format!(
            "{st}fn main() i64 {{\n    let mut p1: P125 = P125(1i64, 2i64)\n    let mut q1: P125 = P125(3i64, 4i64)\n    let mut p2: P125 = P125(5i64, 6i64)\n    let mut q2: P125 = P125(7i64, 8i64)\n    let mut p3: P125 = P125(11i64, 12i64)\n    let mut q3: P125 = P125(13i64, 14i64)\n    let mut p4: P125 = P125(15i64, 16i64)\n    let mut q4: P125 = P125(17i64, 18i64)\n    let mut p5: P125 = P125(21i64, 22i64)\n    let mut q5: P125 = P125(23i64, 24i64)\n    let mut p6: P125 = P125(25i64, 26i64)\n    let mut q6: P125 = P125(27i64, 28i64)\n    let mut p7: P125 = P125(31i64, 32i64)\n    let mut q7: P125 = P125(33i64, 34i64)\n    let mut p8: P125 = P125(35i64, 36i64)\n    let mut q8: P125 = P125(37i64, 38i64)\n    let mut p9: P125 = P125(41i64, 42i64)\n    let mut q9: P125 = P125(43i64, 44i64)\n    let mut p10: P125 = P125(45i64, 46i64)\n    let mut q10: P125 = P125(47i64, 48i64)\n    let mut p11: P125 = P125(51i64, 52i64)\n    let mut q11: P125 = P125(53i64, 54i64)\n    let mut p12: P125 = P125(55i64, 56i64)\n    let mut q12: P125 = P125(57i64, 58i64)\n    let mut p13: P125 = P125(61i64, 62i64)\n    let mut q13: P125 = P125(63i64, 64i64)\n    let mut p14: P125 = P125(65i64, 66i64)\n    let mut q14: P125 = P125(67i64, 68i64)\n    let mut p15: P125 = P125(71i64, 72i64)\n    let mut q15: P125 = P125(73i64, 74i64)\n    let mut p16: P125 = P125(75i64, 76i64)\n    let mut q16: P125 = P125(77i64, 78i64)\n{}\n}}\n",
            setp(body)
        )
    };
    // 允（rustc 允）：双分支重初始化/双分支移出；loop 无条件 break 移出；多 cap/间接不相交读；移出目标后间接读
    acc("b9r34_if_both_reinit_allowed", &mk("    let c: bool = true\n    if c {\n        sa.w = W2125(Wn125(&mut p13, &mut q13), &mut p14, &mut q14)\n    } else {\n        sa.w = W2125(Wn125(&mut p15, &mut q15), &mut p16, &mut q16)\n    }\n    let z: i64 = sa.w.inner.r.a\n    return z\n"));
    acc("b9r34_if_move_both_allowed", &mk("    let c: bool = true\n    if c {\n        let g: W2125 = sa.w\n    } else {\n        let h: W2125 = sa.w\n    }\n    return 0i64\n"));
    acc(
        "b9r34_loop_move_once_break_allowed",
        &mk("    loop {\n        let g: W2125 = sa.w\n        break\n    }\n    return 0i64\n"),
    );
    acc("b9r34_two_caps_move_disjoint_allowed", &mk("    sa.arr[0] = sa.w\n    let f = || -> i64 { return sa.arr[0].inner.r.a + sb.arr[0].inner.r.a }\n    let z: i64 = f()\n    return z\n"));
    acc("b9r34_two_caps_sb_only_allowed", &mk("    sa.arr[0] = sa.w\n    let f = || -> i64 { return sb.w.inner.r.a }\n    let z: i64 = f()\n    return z\n"));
    acc("b9r34_indirect_rd_arr_then_move_w_allowed", &mk("    let f = || -> i64 { return rd_w125(&sa.arr[0]) }\n    let g: W2125 = sa.w\n    let z: i64 = f()\n    let t: i64 = g.inner.r.a\n    return z + t\n"));
    acc("b9r34_indirect_rd_target_after_move_allowed", &mk("    sa.arr[0] = sa.w\n    let f = || -> i64 { return rd_w125(&sa.arr[0]) }\n    let z: i64 = f()\n    return z\n"));
    // 拒（rustc 拒）：循环/分支重初始化组合；闭包经函数借整 sa/sa.w 后移 sa.w
    rej("b9r34_while_reinit_then_use_rejected", &mk("    let mut i: i64 = 0\n    while i < 2 {\n        sa.w = W2125(Wn125(&mut p13, &mut q13), &mut p14, &mut q14)\n        i += 1\n    }\n    let z: i64 = sa.w.inner.r.a\n    return z\n"));
    rej("b9r34_while_move_each_iter_rejected", &mk("    let mut i: i64 = 0\n    while i < 2 {\n        let g: W2125 = sa.w\n        i += 1\n    }\n    return 0i64\n"));
    rej("b9r34_while_move_reinit_rejected", &mk("    let mut i: i64 = 0\n    while i < 2 {\n        let g: W2125 = sa.w\n        sa.w = W2125(Wn125(&mut p13, &mut q13), &mut p14, &mut q14)\n        i += 1\n    }\n    let z: i64 = sa.w.inner.r.a\n    return z\n"));
    rej("b9r34_if_move_else_reinit_rejected", &mk("    let c: bool = true\n    if c {\n        let g: W2125 = sa.w\n    } else {\n        sa.w = W2125(Wn125(&mut p13, &mut q13), &mut p14, &mut q14)\n    }\n    let z: i64 = sa.w.inner.r.a\n    return z\n"));
    rej("b9r34_loop_reinit_break_rejected", &mk("    let c: bool = true\n    loop {\n        sa.w = W2125(Wn125(&mut p13, &mut q13), &mut p14, &mut q14)\n        if c { break }\n    }\n    let z: i64 = sa.w.inner.r.a\n    return z\n"));
    rej("b9r34_loop_move_break_rejected", &mk("    let c: bool = true\n    loop {\n        let g: W2125 = sa.w\n        if c { break }\n    }\n    return 0i64\n"));
    rej("b9r34_indirect_rd_sa_then_move_rejected", &mk("    let f = || -> i64 { return rd_sa125(&sa) }\n    let g: W2125 = sa.w\n    let z: i64 = f()\n    let t: i64 = g.inner.r.a\n    return z + t\n"));
    rej("b9r34_indirect_rd_w_then_move_rejected", &mk("    let f = || -> i64 { return rd_w125(&sa.w) }\n    let g: W2125 = sa.w\n    let z: i64 = f()\n    let t: i64 = g.inner.r.a\n    return z + t\n"));
}

// ---------------------------------------------------------------- B9-R34：D325 FN 修复——闭包体元素来源按值复制/移出（E0507/E0508）
/// B9-R34（P36b；D325 必修 FN；IR-83 同族；非新 P0/新 IR）：**闭包体元素来源按值复制/移出收口**：
/// - **FN（R24–R32 预存；R32 实测；非 R31/R32 回归）**：闭包体内元素来源按值复制/移出未被拒（Man 允/Rust E0507/E0508）：
///   `|| -> i64 { return take_wn(sa.arr[0].inner) }`、`|| take_w2(sa.arr[0])`、`if take_wn(sa.arr[0].inner)>0`、
///   `print("@{take_wn(sa.arr[0].inner)}")`、`take_o2(O2(sa.arr[0]))`、`(sa.arr[0].inner,1i64)`、嵌套闭包、
///   捕获后移出后 `take_w2(sa.arr[0])`；闭包外同一写法已正确拒（R21 ①）。
/// - **根因**：闭包体 `__closure_N` 无 `Ref` 事实/无引用局部 → 命中 `facts.is_empty()` 早退（R4302），
///   绕过主循环的 `check_mut_ref_copy_out`；闭包体 `_1 = _0.*.cap0` 后 `take_wn(_1.arr[idx].inner)` 未检。
/// - **修（`crates/l-borrow/src/check.rs` R34）**：`closure_body = f.name.starts_with("__closure")`；
///   `facts.is_empty()` 早退加 `&& !closure_body`（闭包体小，走完整语句循环）；元素来源由 R21 ① 拒绝
///   （`cap.arr[…]`/`cap.arr[…].inner`）。
/// - **仍拒**：闭包读已移出源（E0382）；捕获后移出（E0505）；闭包内绑定元素聚合（E0508；R31/R32）。
/// - **保持允**：闭包标量读 `sa.arr[0].inner.r.a`；闭包移出字段来源 `take_wn(sa.w.inner)`（Rust 允：闭包按值捕获字段）。
///
/// 允（rustc 允）：闭包标量读；闭包按值取字段来源 `take_wn(sa.w.inner)`。
/// 拒（rustc 拒）：闭包体元素来源按值复制/移出（调用实参/`if`/`print`/聚合/元组/嵌套闭包/捕获后移出）；闭包内绑定元素聚合。
/// 边界（→R35+）：`return sa.arr[0]`/`return sa.arr[0].inner` 在闭包内先被 E-BORROW-ESCAPE（v1 无生命周期 GAP）拒；
/// 与 Rust E0507/E0508 同为拒绝但诊断族不同（记录，不写成已验证）；IR-83 保持 OPEN；C23 待 Lead；其余见矩阵。
#[test]
fn closure_body_element_source_rejected_r34() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P126 {\n    a: i64,\n    b: i64\n}\nstruct Wn126 {\n    r: &mut P126,\n    s: &mut P126\n}\nstruct W2126 {\n    inner: Wn126,\n    r: &mut P126,\n    s: &mut P126\n}\nstruct SA126 {\n    arr: [W2126; 2],\n    w: W2126\n}\nstruct O2126 {\n    w: W2126\n}\nfn take_wn126(x: Wn126) i64 {\n    return x.r.a\n}\nfn take_w2126(x: W2126) i64 {\n    return x.inner.r.a\n}\nfn take_o2126(x: O2126) i64 {\n    return x.w.inner.r.a\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p1: P126 = P126(1i64, 2i64)\n    let mut q1: P126 = P126(3i64, 4i64)\n    let mut p2: P126 = P126(5i64, 6i64)\n    let mut q2: P126 = P126(7i64, 8i64)\n    let mut p3: P126 = P126(11i64, 12i64)\n    let mut q3: P126 = P126(13i64, 14i64)\n    let mut p4: P126 = P126(15i64, 16i64)\n    let mut q4: P126 = P126(17i64, 18i64)\n    let mut p5: P126 = P126(21i64, 22i64)\n    let mut q5: P126 = P126(23i64, 24i64)\n    let mut p6: P126 = P126(25i64, 26i64)\n    let mut q6: P126 = P126(27i64, 28i64)\n    let mut sa: SA126 = SA126([W2126(Wn126(&mut p1, &mut q1), &mut p2, &mut q2), W2126(Wn126(&mut p3, &mut q3), &mut p4, &mut q4)], W2126(Wn126(&mut p5, &mut q5), &mut p6, &mut q6))\n{body}}}\n")
    };
    // 允：闭包标量读；闭包按值取字段来源（Rust 允）
    acc("b9r34_closure_scalar_read_allowed", &mk("    let f = || -> i64 { return sa.arr[0].inner.r.a }\n    let z: i64 = f()\n    return z\n"));
    acc("b9r34_closure_field_source_move_allowed", &mk("    let f = || -> i64 { return take_wn126(sa.w.inner) }\n    let z: i64 = f()\n    return z\n"));
    // 拒：D325 全部形态（闭包体元素来源按值复制/移出）
    rej("b9r34_closure_take_wn_inner_el_rejected", &mk("    let f = || -> i64 { return take_wn126(sa.arr[0].inner) }\n    let z: i64 = f()\n    return z\n"));
    rej("b9r34_closure_take_w2_el_rejected", &mk("    let f = || -> i64 { return take_w2126(sa.arr[0]) }\n    let z: i64 = f()\n    return z\n"));
    rej("b9r34_closure_if_take_el_rejected", &mk("    let f = || -> i64 { if take_wn126(sa.arr[0].inner) > 0 { return 1i64 }\n        return 0i64 }\n    let z: i64 = f()\n    return z\n"));
    rej("b9r34_closure_print_take_el_rejected", &mk("    let f = || -> i64 { print(\"@{take_wn126(sa.arr[0].inner)}\")\n        return 0i64 }\n    let z: i64 = f()\n    return z\n"));
    rej("b9r34_closure_take_o2_el_rejected", &mk("    let f = || -> i64 { return take_o2126(O2126(sa.arr[0])) }\n    let z: i64 = f()\n    return z\n"));
    rej("b9r34_closure_tuple_el_rejected", &mk("    let f = || -> i64 { let t: (Wn126, i64) = (sa.arr[0].inner, 1i64)\n        return t.1 }\n    let z: i64 = f()\n    return z\n"));
    rej("b9r34_closure_nested_take_el_rejected", &mk("    let f = || -> i64 { let g = || -> i64 { return take_w2126(sa.arr[0]) }\n        return g() }\n    let z: i64 = f()\n    return z\n"));
    rej("b9r34_closure_capture_then_move_take_el_rejected", &mk("    let f = || -> i64 { return take_w2126(sa.arr[0]) }\n    sa.arr[0] = sa.w\n    let z: i64 = f()\n    return z\n"));
}

// ---------------------------------------------------------------- B9-R35：闭包体按值移出字段 → 外层源字段移出（D325 同族 FN）
/// B9-R35（P36b；D325 同族 FN；IR-83 同族；非新 P0/新 IR）：**闭包体按值移入 env 的捕获字段 → 外层源字段视为已移出**
/// - **FN（G1/G2；R34 后仍允）**：闭包体 `|| take_wn(sa.w.inner)` / `|| take_w2(sa.w)` 把字段按值移进闭包 env；
///   闭包最后使用后外层再用 `sa.w.inner.r.a` → Man 允/Rust **E0382**（闭包 env 与源字段两份 `&mut` 副本 → 别名风险）；R29–R34 预存（F12 只测了闭包单独使用，未测外层再用）。
/// - **修（`crates/l-borrow/src/check.rs` R35）**：`closure_capture_moves(body, types)` 收集闭包体按值移入 env 的字段路径
///   （Call 实参/Aggregate 字段/Use 聚合/容器值/Return；仅叶为含 `&mut` 聚合；标量读/借用/可变写不算移动）；
///   `env_cap_moves` 在 env 聚合语句处并入 `state`（`check_aggregate_move_uses` 与 CFG `transfer_fields` 均如此）→ 外层再用命中「已移动字段」。
/// - **仍拒**：闭包读源字段（标量）后再读 → 允；闭包移出字段后闭包仍存活期间外层再用 → 拒（闭包捕获规则）；同时移出/重赋值 → 拒。
/// - **RN-DIFF（rustc 保守；非 P0；接受文档化，D329 先例）**：闭包移出字段并调用后，外层**重初始化** `sa.w = W2(..)` / `sa.w.inner = Wn(..)`
///   → Rust E0499（闭包 env 类型仍含 `&mut` 旧根；NLL 保守），Man 允；逐次执行无别名（FnOnce env 已移出；旧 `&mut` 已 drop）→ 运行时安全；
///   H7/H8 记矩阵 C24/C25。
///
/// 允（rustc 允）：闭包读源字段后外层再读；闭包移出字段后外层用兄弟字段（`sa.w.r`）/不相交 `sa.arr`；闭包字段来源单独使用（F12）。
/// 拒（rustc 拒）：闭包移出字段后外层再用被移出字段（E0382）；闭包移出后捕获/再移出（E0505）；闭包移出后重赋值（E0382/E0505）。
/// 边界（→R36+）：H7/H8 重初始化 FN-DIFF（rustc 保守）；`return t.0`/`return w`=GAP-03；其他未覆盖 Rvalue 变体；IR-83 保持 OPEN。
#[test]
fn closure_field_move_then_use_r35() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P127 {\n    a: i64,\n    b: i64\n}\nstruct Wn127 {\n    r: &mut P127,\n    s: &mut P127\n}\nstruct W2127 {\n    inner: Wn127,\n    r: &mut P127,\n    s: &mut P127\n}\nstruct SA127 {\n    arr: [W2127; 2],\n    w: W2127\n}\nfn take_wn127(x: Wn127) i64 {\n    return x.r.a\n}\nfn take_w2127(x: W2127) i64 {\n    return x.inner.r.a\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p1: P127 = P127(1i64, 2i64)\n    let mut q1: P127 = P127(3i64, 4i64)\n    let mut p2: P127 = P127(5i64, 6i64)\n    let mut q2: P127 = P127(7i64, 8i64)\n    let mut p3: P127 = P127(11i64, 12i64)\n    let mut q3: P127 = P127(13i64, 14i64)\n    let mut p4: P127 = P127(15i64, 16i64)\n    let mut q4: P127 = P127(17i64, 18i64)\n    let mut p5: P127 = P127(21i64, 22i64)\n    let mut q5: P127 = P127(23i64, 24i64)\n    let mut p6: P127 = P127(25i64, 26i64)\n    let mut q6: P127 = P127(27i64, 28i64)\n    let mut sa: SA127 = SA127([W2127(Wn127(&mut p1, &mut q1), &mut p2, &mut q2), W2127(Wn127(&mut p3, &mut q3), &mut p4, &mut q4)], W2127(Wn127(&mut p5, &mut q5), &mut p6, &mut q6))\n{body}}}\n")
    };
    // 允：兄弟字段/不相交 arr/读后读（rustc 允）
    acc("b9r35_move_wn_then_use_sibling_r_allowed", &mk("    let f = || -> i64 { return take_wn127(sa.w.inner) }\n    let z: i64 = f()\n    let t: i64 = sa.w.r.a\n    return z + t\n"));
    acc("b9r35_move_w_then_use_arr_allowed", &mk("    let f = || -> i64 { return take_w2127(sa.w) }\n    let z: i64 = f()\n    let t: i64 = sa.arr[0].inner.r.a\n    return z + t\n"));
    acc("b9r35_move_wn_then_use_arr_allowed", &mk("    let f = || -> i64 { return take_wn127(sa.w.inner) }\n    let z: i64 = f()\n    let t: i64 = sa.arr[0].inner.r.a\n    return z + t\n"));
    acc("b9r35_move_wn_then_use_sibling_before_call_allowed", &mk("    let f = || -> i64 { return take_wn127(sa.w.inner) }\n    let t: i64 = sa.w.r.a\n    let z: i64 = f()\n    return z + t\n"));
    acc("b9r35_read_wn_then_read_allowed", &mk("    let f = || -> i64 { let a: i64 = sa.w.inner.r.a\n        return a }\n    let z: i64 = f()\n    let t: i64 = sa.w.inner.r.a\n    return z + t\n"));
    // 拒：闭包移出字段后外层再用被移出字段（E0382）；闭包存活期间再用/再移出（E0505）
    rej("b9r35_move_wn_then_use_rejected", &mk("    let f = || -> i64 { return take_wn127(sa.w.inner) }\n    let z: i64 = f()\n    let t: i64 = sa.w.inner.r.a\n    return z + t\n"));
    rej("b9r35_move_w_then_use_rejected", &mk("    let f = || -> i64 { return take_w2127(sa.w) }\n    let z: i64 = f()\n    let t: i64 = sa.w.inner.r.a\n    return z + t\n"));
    rej("b9r35_move_w_then_move_w_rejected", &mk("    let f = || -> i64 { return take_w2127(sa.w) }\n    let g: W2127 = sa.w\n    let z: i64 = f()\n    let t: i64 = g.inner.r.a\n    return z + t\n"));
    rej("b9r35_move_wn_then_reassign_w_alive_rejected", &mk("    let f = || -> i64 { return take_wn127(sa.w.inner) }\n    sa.w = W2127(Wn127(&mut p1, &mut q1), &mut p2, &mut q2)\n    let z: i64 = f()\n    return z\n"));
    rej("b9r35_move_wn_then_move_wn_alive_rejected", &mk("    let f = || -> i64 { return take_wn127(sa.w.inner) }\n    let h: Wn127 = sa.w.inner\n    let z: i64 = f()\n    let t: i64 = h.r.a\n    return z + t\n"));
    rej("b9r35_move_wn_then_use_before_call_rejected", &mk("    let f = || -> i64 { return take_wn127(sa.w.inner) }\n    let t: i64 = sa.w.inner.r.a\n    let z: i64 = f()\n    return z + t\n"));
}

// ---------------------------------------------------------------- B9-R37：D332/D333 FN-2 修复——FnOnce 闭包重复调用/复制（真实运行时别名）
/// B9-R37（P36c 首轮；**D332/D333 FN-2 必修**；IR-83 同族；P0 级；非新 IR/P0 族）：
/// **FnOnce 闭包只能消费一次**——闭包体按值移出捕获的含 `&mut` 聚合字段（`closure_capture_moves` 非空）时，
/// 调用消费闭包、`let g=f` 是移动；重复调用/复制后调用/循环调用 → env 每次拷贝含 `&mut` 字段 → 重复移出同一 `&mut` 聚合
/// → 两个独占别名（R35 `--run` 实测 `a0=33 a1=33 b1=99`；Rust E0382）。
/// - **修（`crates/l-borrow/src/check.rs` R37）**：`check_closure_consumption(f, fns, types, diags)`：
///   收集可消费闭包（closure 聚合体按值移出捕获字段）；`let g=f`（`_g = copy _f`）别名传递；统计闭包局部在
///   函数内的使用（RHS/终结符；赋值目标不算）；**使用 >1 次或出现在循环块 → 拒**（E-BORROW-CONFLICT）。
/// - **允**：只读闭包两次/复制后两次（`|| sa.w.inner.r.a`）；单次调用；`let g=f; g()`；`if c { f() }` 单分支一次；未使用闭包。
/// - **拒**：`f(); f()`；`|| take_wn(sa.w.inner); f(); f()`；`let g=f; f()`；`let g=f; f(); g()`；`let g=f; g(); g()`；
///   循环内调用；`vec_push(vv, sa.w)` 闭包两次；两闭包移同字段（闭包捕获规则）。
/// - **保守 FP（非 FN；记录）**：`if c { f() } else { f() }`（各分支一次，Rust 允）也按 2 次拒；`if c { f() }` 后不再用闭包允；形参闭包/嵌套未覆盖（→R38+）。
/// - **边界**：只读闭包（体无按值移出）不受限；IR-83 保持 OPEN；R37 未 clean（CI 账单阻塞 D321）。
///
/// 允（rustc 允）：只读闭包两次/复制两次；单次调用；`let g=f; g()`；`if` 单分支一次；未使用闭包；单次 vec_push 闭包。
/// 拒（rustc 拒）：FnOnce 闭包重复调用/复制后调用/循环调用（E0382）；两闭包移同字段（E0382/闭包捕获）。
/// 边界（→R38+）：`if/else` 各一次（保守 FP）；形参闭包/嵌套闭包/跨函数；其他未覆盖 Rvalue；IR-83 OPEN。
#[test]
fn fn_once_closure_consumed_r37() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P128 {\n    a: i64,\n    b: i64\n}\nstruct Wn128 {\n    r: &mut P128,\n    s: &mut P128\n}\nstruct W2128 {\n    inner: Wn128,\n    r: &mut P128,\n    s: &mut P128\n}\nstruct SA128 {\n    arr: [W2128; 2],\n    w: W2128\n}\nfn take_w2128(x: W2128) i64 {\n    return x.inner.r.a\n}\nfn take_wn128(x: Wn128) i64 {\n    return x.r.a\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p1: P128 = P128(1i64, 2i64)\n    let mut q1: P128 = P128(3i64, 4i64)\n    let mut p2: P128 = P128(5i64, 6i64)\n    let mut q2: P128 = P128(7i64, 8i64)\n    let mut p3: P128 = P128(11i64, 12i64)\n    let mut q3: P128 = P128(13i64, 14i64)\n    let mut p4: P128 = P128(15i64, 16i64)\n    let mut q4: P128 = P128(17i64, 18i64)\n    let mut p5: P128 = P128(21i64, 22i64)\n    let mut q5: P128 = P128(23i64, 24i64)\n    let mut p6: P128 = P128(25i64, 26i64)\n    let mut q6: P128 = P128(27i64, 28i64)\n    let mut sa: SA128 = SA128([W2128(Wn128(&mut p1, &mut q1), &mut p2, &mut q2), W2128(Wn128(&mut p3, &mut q3), &mut p4, &mut q4)], W2128(Wn128(&mut p5, &mut q5), &mut p6, &mut q6))\n{body}}}\n")
    };
    // 允：只读两次/复制两次；单次调用；let g=f; g()；if 单分支一次；未使用闭包；单次 vec_push
    acc("b9r37_readonly_twice_allowed", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let a: i64 = f()\n    let b: i64 = f()\n    return a + b\n"));
    acc("b9r37_readonly_copy_twice_allowed", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let g = f\n    let a: i64 = f()\n    let b: i64 = g()\n    return a + b\n"));
    acc("b9r37_take_once_allowed", &mk("    let f = || -> i64 { return take_w2128(sa.w) }\n    let a: i64 = f()\n    return a\n"));
    acc("b9r37_let_g_call_g_allowed", &mk("    let f = || -> i64 { return take_w2128(sa.w) }\n    let g = f\n    let a: i64 = g()\n    return a\n"));
    acc("b9r37_if_single_call_allowed", &mk("    let c: bool = true\n    let f = || -> i64 { return take_w2128(sa.w) }\n    let mut a: i64 = 0\n    if c { a = f() }\n    return a\n"));
    acc(
        "b9r37_unused_closure_allowed",
        &mk("    let f = || -> i64 { return take_w2128(sa.w) }\n    return 0i64\n"),
    );
    acc("b9r37_vecpush_once_allowed", &mk("    let mut vv: Vec<W2128> = vec_new()\n    let f = || -> i64 { vec_push(vv, sa.w)\n        return 0i64 }\n    let a: i64 = f()\n    let n: u64 = vec_len(vv)\n    return a\n"));
    // 拒：重复调用/复制后调用/循环/vec_push 两次/两闭包同字段
    rej("b9r37_take_twice_rejected", &mk("    let f = || -> i64 { return take_w2128(sa.w) }\n    let a: i64 = f()\n    let b: i64 = f()\n    return a + b\n"));
    rej("b9r37_take_wn_twice_rejected", &mk("    let f = || -> i64 { return take_wn128(sa.w.inner) }\n    let a: i64 = f()\n    let b: i64 = f()\n    return a + b\n"));
    rej("b9r37_let_g_then_f_rejected", &mk("    let f = || -> i64 { return take_w2128(sa.w) }\n    let g = f\n    let a: i64 = f()\n    return a\n"));
    rej("b9r37_let_g_f_then_g_rejected", &mk("    let f = || -> i64 { return take_w2128(sa.w) }\n    let g = f\n    let a: i64 = f()\n    let b: i64 = g()\n    return a + b\n"));
    rej("b9r37_g_twice_rejected", &mk("    let f = || -> i64 { return take_w2128(sa.w) }\n    let g = f\n    let a: i64 = g()\n    let b: i64 = g()\n    return a + b\n"));
    rej("b9r37_loop_call_rejected", &mk("    let f = || -> i64 { return take_w2128(sa.w) }\n    let mut i: i64 = 0\n    let mut s: i64 = 0\n    while i < 2 {\n        s = s + f()\n        i += 1\n    }\n    return s\n"));
    rej("b9r37_vecpush_twice_rejected", &mk("    let mut vv: Vec<W2128> = vec_new()\n    let f = || -> i64 { vec_push(vv, sa.w)\n        return 0i64 }\n    let a: i64 = f()\n    let b: i64 = f()\n    let n: u64 = vec_len(vv)\n    return a + b\n"));
    rej("b9r37_two_closures_same_field_rejected", &mk("    let f = || -> i64 { return take_w2128(sa.w) }\n    let g = || -> i64 { return take_w2128(sa.w) }\n    let a: i64 = f()\n    let b: i64 = g()\n    return a + b\n"));
}

// ---------------------------------------------------------------- B9-R38：FN-2 嵌套传递——捕获并调用/移出可消费闭包的闭包也可消费
/// B9-R38（P36c；D332/D333 FN-2 同族；IR-83 同族；P0 级；非新 IR/P0 族）：**嵌套闭包消费传递**——
/// `let f=|| take_w2(sa.w); let g=|| f();`：g 捕获并调用可消费闭包 f → g 本身也是 FnOnce；
/// `g(); g()` / `let h=g; g(); h()` → 重复消费 → 同一 `&mut` 聚合重复移出（Man R37 允/Rust E0382；真实运行时别名）。
/// - **修（`crates/l-borrow/src/check.rs` R38）**：`closure_body_uses_caps(body)` 收集闭包体使用的 cap 索引；
///   `check_closure_consumption` 不动点：体使用 cap i 且 env 字段 i 源为已可消费闭包 ⇒ 外层闭包也可消费；
///   外层闭包使用计数 >1/循环 → 拒；`let g=|| f(); f()` 由外层 f 使用计数拒（f 在 g 创建时已移入）。
/// - **允**：`g()` 一次；`let h=g; h()`；只读闭包嵌套两次（`f=|| sa.w.inner.r.a; g=|| f(); g(); g()`）；`g()` 后不再用 f。
/// - **拒**：`g(); g()`；`let h=g; g(); h()`；`f(); g()`；`g(); f()`；三层嵌套 h 两次；`let x=f; x()` 包裹版本；`g()` 后 f。
/// - **边界**：`if/else` 各一次仍按 2 次拒（A40 保守 FP）；形参闭包/跨函数未覆盖；IR-83 OPEN；R38 未 clean（CI 账单阻塞 D321）。
///
/// 允（rustc 允）：嵌套可消费闭包单次调用/移动后单次调用；只读闭包嵌套两次；`g()` 后不再用 f。
/// 拒（rustc 拒）：嵌套可消费闭包重复调用/复制后调用/与外层 f 混用（E0382）。
/// 边界（→R39+）：`if/else` 各一次（A40 保守 FP）；形参闭包/跨函数；其他未覆盖 Rvalue；IR-83 OPEN。
#[test]
fn nested_fn_once_closure_consumed_r38() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P129 {\n    a: i64,\n    b: i64\n}\nstruct Wn129 {\n    r: &mut P129,\n    s: &mut P129\n}\nstruct W2129 {\n    inner: Wn129,\n    r: &mut P129,\n    s: &mut P129\n}\nstruct SA129 {\n    arr: [W2129; 2],\n    w: W2129\n}\nfn take_w2129(x: W2129) i64 {\n    return x.inner.r.a\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p1: P129 = P129(1i64, 2i64)\n    let mut q1: P129 = P129(3i64, 4i64)\n    let mut p2: P129 = P129(5i64, 6i64)\n    let mut q2: P129 = P129(7i64, 8i64)\n    let mut p3: P129 = P129(11i64, 12i64)\n    let mut q3: P129 = P129(13i64, 14i64)\n    let mut p4: P129 = P129(15i64, 16i64)\n    let mut q4: P129 = P129(17i64, 18i64)\n    let mut p5: P129 = P129(21i64, 22i64)\n    let mut q5: P129 = P129(23i64, 24i64)\n    let mut p6: P129 = P129(25i64, 26i64)\n    let mut q6: P129 = P129(27i64, 28i64)\n    let mut sa: SA129 = SA129([W2129(Wn129(&mut p1, &mut q1), &mut p2, &mut q2), W2129(Wn129(&mut p3, &mut q3), &mut p4, &mut q4)], W2129(Wn129(&mut p5, &mut q5), &mut p6, &mut q6))\n{body}}}\n")
    };
    // 允
    acc("b9r38_nested_g_once_allowed", &mk("    let f = || -> i64 { return take_w2129(sa.w) }\n    let g = || -> i64 { return f() }\n    let a: i64 = g()\n    return a\n"));
    acc("b9r38_nested_h_once_allowed", &mk("    let f = || -> i64 { return take_w2129(sa.w) }\n    let g = || -> i64 { return f() }\n    let h = g\n    let a: i64 = h()\n    return a\n"));
    acc("b9r38_nested_readonly_twice_allowed", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let g = || -> i64 { return f() }\n    let a: i64 = g()\n    let b: i64 = g()\n    return a + b\n"));
    acc("b9r38_nested_f_then_g_allowed_one_move", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let g = || -> i64 { return f() }\n    let a: i64 = g()\n    let b: i64 = f()\n    return a + b\n"));
    // 拒
    rej("b9r38_nested_g_twice_rejected", &mk("    let f = || -> i64 { return take_w2129(sa.w) }\n    let g = || -> i64 { return f() }\n    let a: i64 = g()\n    let b: i64 = g()\n    return a + b\n"));
    rej("b9r38_nested_h_and_g_rejected", &mk("    let f = || -> i64 { return take_w2129(sa.w) }\n    let g = || -> i64 { return f() }\n    let h = g\n    let a: i64 = g()\n    let b: i64 = h()\n    return a + b\n"));
    rej("b9r38_nested_f_then_g_rejected", &mk("    let f = || -> i64 { return take_w2129(sa.w) }\n    let g = || -> i64 { return f() }\n    let a: i64 = f()\n    let b: i64 = g()\n    return a + b\n"));
    rej("b9r38_nested_g_then_f_rejected", &mk("    let f = || -> i64 { return take_w2129(sa.w) }\n    let g = || -> i64 { return f() }\n    let a: i64 = g()\n    let b: i64 = f()\n    return a + b\n"));
    rej("b9r38_deep_nested_h_twice_rejected", &mk("    let f = || -> i64 { return take_w2129(sa.w) }\n    let g = || -> i64 { return f() }\n    let h = || -> i64 { return g() }\n    let a: i64 = h()\n    let b: i64 = h()\n    return a + b\n"));
    rej("b9r38_nested_move_x_twice_rejected", &mk("    let f = || -> i64 { return take_w2129(sa.w) }\n    let g = || -> i64 { let x = f\n        return x() }\n    let a: i64 = g()\n    let b: i64 = g()\n    return a + b\n"));
    rej("b9r38_nested_g_then_f_after_rejected", &mk("    let f = || -> i64 { return take_w2129(sa.w) }\n    let g = || -> i64 { return f() }\n    let a: i64 = g()\n    let b: i64 = f()\n    return a + b\n"));
}

// ---------------------------------------------------------------- B9-R39：D344 残留 FN 修复——闭包体内可消费内层闭包使用计数 + 别名链/嵌套不动点合并
/// B9-R39（P36c；**D344/D345 残留 FN（A43 同族；IR-83 同族；真实运行时别名）必修**）：
/// - **FnA**：外层闭包内调用同一可消费内层闭包两次——`let f=|| take_w2(sa.w); let g=|| { let a=f(); let b=f(); a+b }; g()`
///   （`vec_push` 版同）；R38 允/Rust E0382；`--run` 实测 `a0=33 a1=33 b1=99`。
/// - **FnB**：闭包别名链后嵌套——`let f=|| take_w2(sa.w); let g=|| f(); let x=g; let h=|| x(); h(); h()`；
///   三层别名链同；`h(); x()`（x 已移入 h 后调用）Rust E0382。
/// - **根因**：R38 `closure_body_uses_caps` 只标记 cap 用到、未对**闭包体内**可消费 cap 使用计数；R38 不动点未把“别名 x + 后续嵌套 h”传播为可消费。
/// - **修（`crates/l-borrow/src/check.rs` R39）**：① 闭包体 `__closure_*` 内 env cap 载入的 Closure 局部（及 `let x=f` 别名）→ 可消费候选，使用 >1/循环 → 拒；
///   ② 别名传播与嵌套不动点**合并迭代**（`let x=g` 的 g 可能本轮才可消费）→ `x` 可消费 → `h=||x()` 可消费 → h 两次拒。
/// - **允**：`chain2_once`（h 一次）；`chain3_once`；内层 f 单次（P3）；`while i<1 { return f() }`（P4；循环块含 return 不可回边→非循环块）；只读内层单次+外层两次（P8）；`let x=f; x()` 一次（P9）。
/// - **拒**：FnA/FnB/三层别名链/h 两次/`h(); x()`；内层 f 循环（P1）；内层 f 两次（P2）；外层 h 内 g 两次（P5）；`let x=f; x(); x()`（P6）。
/// - **保守 FP（A47；非 FN；记录）**：`let f=|| sa.w.inner.r.a; let g=|| { let a=f(); let b=f(); a+b }; g()` → 只读内层闭包两次（Rust 允）被拒；与 A40 族同类冻结候选。
/// - **边界**：形参闭包/闭包作字段/跨函数未覆盖；IR-83 保持 OPEN；R39 未 clean（CI 账单阻塞 D321）。
///
/// 允（rustc 允）：chain2_once/chain3_once；内层单次（P3/P9）；循环内 return 单次（P4）；只读内层单次+外层两次（P8）。
/// 拒（rustc 拒）：FnA/FnB/别名链重复（E0382）；内层循环/两次（P1/P2/P6）；外层 h 内 g 两次（P5）；h();x()。
/// 边界（→R40+）：A47 只读内层两次 = 保守 FP；形参/跨函数；其他未覆盖 Rvalue；IR-83 OPEN。
#[test]
fn fn_once_nested_inner_and_alias_chain_r39() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P130 {\n    a: i64,\n    b: i64\n}\nstruct Wn130 {\n    r: &mut P130,\n    s: &mut P130\n}\nstruct W2130 {\n    inner: Wn130,\n    r: &mut P130,\n    s: &mut P130\n}\nstruct SA130 {\n    arr: [W2130; 2],\n    w: W2130\n}\nfn take_w2130(x: W2130) i64 {\n    return x.inner.r.a\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p1: P130 = P130(1i64, 2i64)\n    let mut q1: P130 = P130(3i64, 4i64)\n    let mut p2: P130 = P130(5i64, 6i64)\n    let mut q2: P130 = P130(7i64, 8i64)\n    let mut p3: P130 = P130(11i64, 12i64)\n    let mut q3: P130 = P130(13i64, 14i64)\n    let mut p4: P130 = P130(15i64, 16i64)\n    let mut q4: P130 = P130(17i64, 18i64)\n    let mut p5: P130 = P130(21i64, 22i64)\n    let mut q5: P130 = P130(23i64, 24i64)\n    let mut p6: P130 = P130(25i64, 26i64)\n    let mut q6: P130 = P130(27i64, 28i64)\n    let mut sa: SA130 = SA130([W2130(Wn130(&mut p1, &mut q1), &mut p2, &mut q2), W2130(Wn130(&mut p3, &mut q3), &mut p4, &mut q4)], W2130(Wn130(&mut p5, &mut q5), &mut p6, &mut q6))\n{body}}}\n")
    };
    // 允
    acc("b9r39_chain2_once_allowed", &mk("    let f = || -> i64 { return take_w2130(sa.w) }\n    let g = || -> i64 { return f() }\n    let x = g\n    let h = || -> i64 { return x() }\n    let a: i64 = h()\n    return a\n"));
    acc("b9r39_chain3_once_allowed", &mk("    let f = || -> i64 { return take_w2130(sa.w) }\n    let g = || -> i64 { return f() }\n    let x = g\n    let y = x\n    let h = || -> i64 { return y() }\n    let a: i64 = h()\n    return a\n"));
    acc("b9r39_inner_f_once_allowed", &mk("    let f = || -> i64 { return take_w2130(sa.w) }\n    let g = || -> i64 { let a: i64 = f()\n        return a }\n    let z: i64 = g()\n    return z\n"));
    acc("b9r39_inner_f_loop_return_once_allowed", &mk("    let f = || -> i64 { return take_w2130(sa.w) }\n    let g = || -> i64 { let mut i: i64 = 0\n        while i < 1 {\n            return f()\n        }\n        return 0i64 }\n    let z: i64 = g()\n    return z\n"));
    acc("b9r39_readonly_inner_once_outer_twice_allowed", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let g = || -> i64 { return f() }\n    let a: i64 = g()\n    let b: i64 = g()\n    return a + b\n"));
    acc("b9r39_inner_x_once_allowed", &mk("    let f = || -> i64 { return take_w2130(sa.w) }\n    let g = || -> i64 { let x = f\n        let a: i64 = x()\n        return a }\n    let z: i64 = g()\n    return z\n"));
    // 拒：FnA / FnB / 别名链 / 内层两次/循环 / h();x()
    rej("b9r39_fna_inner_twice_rejected", &mk("    let f = || -> i64 { return take_w2130(sa.w) }\n    let g = || -> i64 { let a: i64 = f()\n        let b: i64 = f()\n        return a + b }\n    let z: i64 = g()\n    return z\n"));
    rej("b9r39_fnb_alias_chain_twice_rejected", &mk("    let f = || -> i64 { return take_w2130(sa.w) }\n    let g = || -> i64 { return f() }\n    let x = g\n    let h = || -> i64 { return x() }\n    let a: i64 = h()\n    let b: i64 = h()\n    return a + b\n"));
    rej("b9r39_fnb_three_alias_twice_rejected", &mk("    let f = || -> i64 { return take_w2130(sa.w) }\n    let g = || -> i64 { return f() }\n    let x = g\n    let y = x\n    let h = || -> i64 { return y() }\n    let a: i64 = h()\n    let b: i64 = h()\n    return a + b\n"));
    rej("b9r39_fnb_h_then_x_rejected", &mk("    let f = || -> i64 { return take_w2130(sa.w) }\n    let g = || -> i64 { return f() }\n    let x = g\n    let h = || -> i64 { return x() }\n    let a: i64 = h()\n    let b: i64 = x()\n    return a + b\n"));
    rej("b9r39_inner_f_loop_rejected", &mk("    let f = || -> i64 { return take_w2130(sa.w) }\n    let g = || -> i64 { let mut i: i64 = 0\n        let mut s: i64 = 0\n        while i < 2 {\n            s = s + f()\n            i += 1\n        }\n        return s }\n    let z: i64 = g()\n    return z\n"));
    rej("b9r39_inner_x_twice_rejected", &mk("    let f = || -> i64 { return take_w2130(sa.w) }\n    let g = || -> i64 { let x = f\n        let a: i64 = x()\n        let b: i64 = x()\n        return a + b }\n    let z: i64 = g()\n    return z\n"));
    rej("b9r39_inner_g_twice_in_h_rejected", &mk("    let f = || -> i64 { return take_w2130(sa.w) }\n    let g = || -> i64 { return f() }\n    let h = || -> i64 { let a: i64 = g()\n        let b: i64 = g()\n        return a + b }\n    let z: i64 = h()\n    return z\n"));
    rej("b9r39_fna_vecpush_inner_twice_rejected", &mk("    let mut vv: Vec<W2130> = vec_new()\n    let f = || -> i64 { vec_push(vv, sa.w)\n        return 1i64 }\n    let g = || -> i64 { let a: i64 = f()\n        let b: i64 = f()\n        return a + b }\n    let z: i64 = g()\n    let n: u64 = vec_len(vv)\n    return z\n"));
}

// ---------------------------------------------------------------- B10-R1（R41+ FP 收窄）：FnOnce 闭包消费的路径敏感计数（A40 族 FP 修复）
/// B10-R1（P41/B10 首轮；**IR-83 同族保守 FP 收窄；非 FN/P0 族修复**）：
/// 旧 R37–R39：`check_closure_consumption` 按“出现次数”扁平计数 → `if c { f() } else { f() }`（各分支一次）、
/// `if c { return f() } f()`、分支 alias 各一次 → 计 2 次 → 拒（**A40 族保守 FP；D340 冻结；Rust 允**）。
/// 新（B10-R1）：按 CFG 前向传播「到达各块时最大已用次数」（cap 2）；仅当某路径总使用 ≥2 或使用位于
/// 可回边循环块才拒。分支互斥各一次 → join=max(1,1)=1 → 允；顺序/join 后用/同分支两次/循环 → 仍拒。
/// - **允（Rust 允）**：if/else 各一次（C1）；提前返回守卫（C2）；if/else 各 return（C7）；分支 alias 各一次（C3）。
/// - **拒（Rust E0382）**：顺序两次（C4）；分支后 join 再用（C5）；先用后分支再用（C6）；循环内调用（C8）；
///   alias 分支各一次后再用（C9）；同分支两次（C11）；分支内 alias 两次（C12）。
/// - **不变**：R37/R38/R39 全部 FN-2 例（FnA/FnB/嵌套/别名链/内层两次/循环）保持拒（见 r37/r38/r39 探针回归）；
///   只读闭包多次（N4/N7/L5/K9/P8）保持允；P7 只读内层两次（A47）仍保守拒（→B10+）。
/// - 边界：may-count 不做“路径是否已移动”的精确状态；`f(); if c { f() }`、`if c { f() } f()` 仍拒（保守）。
///   不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9（B9 40/40/P36 状态不变）；不预判 v57。
#[test]
fn fn_once_path_sensitive_consumption_b10r1() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P140 {\n    a: i64,\n    b: i64\n}\nstruct Wn140 {\n    r: &mut P140,\n    s: &mut P140\n}\nstruct W2140 {\n    inner: Wn140,\n    r: &mut P140,\n    s: &mut P140\n}\nstruct SA140 {\n    arr: [W2140; 2],\n    w: W2140\n}\nfn take_w2140(x: W2140) i64 {\n    return x.inner.r.a\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p1: P140 = P140(1i64, 2i64)\n    let mut q1: P140 = P140(3i64, 4i64)\n    let mut p2: P140 = P140(5i64, 6i64)\n    let mut q2: P140 = P140(7i64, 8i64)\n    let mut p3: P140 = P140(11i64, 12i64)\n    let mut q3: P140 = P140(13i64, 14i64)\n    let mut p4: P140 = P140(15i64, 16i64)\n    let mut q4: P140 = P140(17i64, 18i64)\n    let mut p5: P140 = P140(21i64, 22i64)\n    let mut q5: P140 = P140(23i64, 24i64)\n    let mut p6: P140 = P140(25i64, 26i64)\n    let mut q6: P140 = P140(27i64, 28i64)\n    let mut sa: SA140 = SA140([W2140(Wn140(&mut p1, &mut q1), &mut p2, &mut q2), W2140(Wn140(&mut p3, &mut q3), &mut p4, &mut q4)], W2140(Wn140(&mut p5, &mut q5), &mut p6, &mut q6))\n{body}}}\n")
    };
    // 允（Rust 允；A40 族 4 形状）
    acc("b10r1_if_else_each_once_allowed", &mk("    let c: bool = true\n    let f = || -> i64 { return take_w2140(sa.w) }\n    let mut r: i64 = 0\n    if c { r = f() } else { r = f() }\n    return r\n"));
    acc("b10r1_early_return_guard_allowed", &mk("    let c: bool = true\n    let f = || -> i64 { return take_w2140(sa.w) }\n    if c { return f() }\n    return f()\n"));
    acc("b10r1_if_else_both_return_allowed", &mk("    let c: bool = true\n    let f = || -> i64 { return take_w2140(sa.w) }\n    if c { return f() } else { return f() }\n    return 0i64\n"));
    acc("b10r1_alias_each_branch_allowed", &mk("    let c: bool = true\n    let f = || -> i64 { return take_w2140(sa.w) }\n    let mut r: i64 = 0\n    if c { let g = f\n        r = g() } else { let g = f\n        r = g() }\n    return r\n"));
    // 拒（Rust E0382）
    rej("b10r1_sequential_twice_rejected", &mk("    let f = || -> i64 { return take_w2140(sa.w) }\n    let a: i64 = f()\n    let b: i64 = f()\n    return a + b\n"));
    rej("b10r1_join_use_rejected", &mk("    let c: bool = true\n    let f = || -> i64 { return take_w2140(sa.w) }\n    if c { let a: i64 = f() }\n    return f()\n"));
    rej("b10r1_branch_then_use_rejected", &mk("    let c: bool = true\n    let f = || -> i64 { return take_w2140(sa.w) }\n    let a: i64 = f()\n    if c { let b: i64 = f() }\n    return a\n"));
    rej("b10r1_loop_call_rejected", &mk("    let mut i: i64 = 0\n    let f = || -> i64 { return take_w2140(sa.w) }\n    while i < 2 { let a: i64 = f()\n        i += 1 }\n    return i\n"));
    rej("b10r1_alias_each_then_reuse_rejected", &mk("    let c: bool = true\n    let f = || -> i64 { return take_w2140(sa.w) }\n    let g = f\n    let mut r: i64 = 0\n    if c { r = g() } else { r = g() }\n    return g()\n"));
    rej("b10r1_same_branch_twice_rejected", &mk("    let c: bool = true\n    let f = || -> i64 { return take_w2140(sa.w) }\n    if c { let a: i64 = f()\n        let b: i64 = f() }\n    return 0i64\n"));
    rej("b10r1_branch_alias_twice_rejected", &mk("    let c: bool = true\n    let f = || -> i64 { return take_w2140(sa.w) }\n    let mut r: i64 = 0\n    if c { let g = f\n        r = g() + g() } else { r = 1i64 }\n    return r\n"));
}

// ---------------------------------------------------------------- B10-R2（R41+ FP 收窄）：只读捕获闭包在内层闭包体中两次（A47 修复）
/// B10-R2（P42/B10 第二轮；**IR-83 同族保守 FP 收窄；非 FN/P0 族修复**）：
/// R39 起把闭包体 cap 载入的 Closure 局部一律当可消费候选 → `f=|| sa.w.inner.r.a; g=|| { f(); f() }; g()`
/// （只读内层闭包两次；Rust 允）被保守拒（A47）。B10-R2 改为**全局继承上下文**：只有外层捕获的闭包本身
/// 是可消费闭包时，其 cap 才在内层体里算可消费候选（`closure_consumption_inherited` 不动点）；只读捕获闭包
/// 不再被当可消费 → 体内两次/多嵌套不再误报。
/// - **允（Rust 允）**：A47 只读内层两次（P7）；只读内层两次 + 外层两次（P8 扩展）；只读别名后两次；只读嵌套链两次。
/// - **拒（Rust E0382）保持**：可消费内层两次（FnA/P2）；内层循环（P1）；内层 alias 两次（P6）；外层 h 内 g 两次（P5）；
///   FnB 别名链重复；可消费闭包一次（K3/P3/P4/P9/chain2/chain3）保持允。
/// - 边界：只读/可消费判定按“体是否按值移出含 &mut 捕获字段”；经函数传参/返回/字段存闭包的间接消费仍保守/未覆盖；
///   不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn readonly_nested_closure_twice_b10r2() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let st = "struct P150 {\n    a: i64,\n    b: i64\n}\nstruct Wn150 {\n    r: &mut P150,\n    s: &mut P150\n}\nstruct W2150 {\n    inner: Wn150,\n    r: &mut P150,\n    s: &mut P150\n}\nstruct SA150 {\n    arr: [W2150; 2],\n    w: W2150\n}\nfn take_w2150(x: W2150) i64 {\n    return x.inner.r.a\n}\n";
    let mk = |body: &str| {
        format!("{st}fn main() i64 {{\n    let mut p1: P150 = P150(1i64, 2i64)\n    let mut q1: P150 = P150(3i64, 4i64)\n    let mut p2: P150 = P150(5i64, 6i64)\n    let mut q2: P150 = P150(7i64, 8i64)\n    let mut p3: P150 = P150(11i64, 12i64)\n    let mut q3: P150 = P150(13i64, 14i64)\n    let mut p4: P150 = P150(15i64, 16i64)\n    let mut q4: P150 = P150(17i64, 18i64)\n    let mut p5: P150 = P150(21i64, 22i64)\n    let mut q5: P150 = P150(23i64, 24i64)\n    let mut p6: P150 = P150(25i64, 26i64)\n    let mut q6: P150 = P150(27i64, 28i64)\n    let mut sa: SA150 = SA150([W2150(Wn150(&mut p1, &mut q1), &mut p2, &mut q2), W2150(Wn150(&mut p3, &mut q3), &mut p4, &mut q4)], W2150(Wn150(&mut p5, &mut q5), &mut p6, &mut q6))\n{body}}}\n")
    };
    // 允：只读内层闭包在体内多次/嵌套多次（Rust 允）
    acc("b10r2_readonly_inner_twice_allowed", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let g = || -> i64 { let a: i64 = f()\n        let b: i64 = f()\n        return a + b }\n    let z: i64 = g()\n    return z\n"));
    acc("b10r2_readonly_inner_twice_outer_twice_allowed", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let g = || -> i64 { let a: i64 = f()\n        let b: i64 = f()\n        return a + b }\n    let z: i64 = g() + g()\n    return z\n"));
    acc("b10r2_readonly_alias_twice_allowed", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let g = || -> i64 { let x = f\n        let a: i64 = x()\n        let b: i64 = x()\n        return a + b }\n    let z: i64 = g()\n    return z\n"));
    acc("b10r2_readonly_nested_chain_twice_allowed", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let g = || -> i64 { return f() }\n    let h = || -> i64 { return g() + g() }\n    let z: i64 = h()\n    return z\n"));
    // 拒：可消费内层仍不得多次/循环
    rej("b10r2_consuming_inner_twice_rejected", &mk("    let f = || -> i64 { return take_w2150(sa.w) }\n    let g = || -> i64 { let a: i64 = f()\n        let b: i64 = f()\n        return a + b }\n    let z: i64 = g()\n    return z\n"));
    rej("b10r2_consuming_inner_loop_rejected", &mk("    let f = || -> i64 { return take_w2150(sa.w) }\n    let g = || -> i64 { let mut i: i64 = 0\n        let mut s: i64 = 0\n        while i < 2 {\n            s = s + f()\n            i += 1\n        }\n        return s }\n    let z: i64 = g()\n    return z\n"));
    rej("b10r2_consuming_alias_twice_rejected", &mk("    let f = || -> i64 { return take_w2150(sa.w) }\n    let g = || -> i64 { let x = f\n        let a: i64 = x()\n        let b: i64 = x()\n        return a + b }\n    let z: i64 = g()\n    return z\n"));
    rej("b10r2_consuming_inner_via_h_rejected", &mk("    let f = || -> i64 { return take_w2150(sa.w) }\n    let g = || -> i64 { return f() }\n    let h = || -> i64 { let a: i64 = g()\n        let b: i64 = g()\n        return a + b }\n    let z: i64 = h()\n    return z\n"));
    rej("b10r2_consuming_alias_chain_twice_rejected", &mk("    let f = || -> i64 { return take_w2150(sa.w) }\n    let g = || -> i64 { return f() }\n    let x = g\n    let h = || -> i64 { return x() }\n    let a: i64 = h()\n    let b: i64 = h()\n    return a + b\n"));
    rej("b10r2_consuming_inner_once_outer_twice_rejected", &mk("    let f = || -> i64 { return take_w2150(sa.w) }\n    let g = || -> i64 { return f() }\n    let a: i64 = g()\n    let b: i64 = g()\n    return a + b\n"));
}

// ---------------------------------------------------------------- B10-R3（R41+ FP 收窄）：`&mut` 字段隐式重借用（A16/D10 修复）
/// B10-R3（P43/B10 第三轮；**IR-83 同族保守 FP 收窄；非 FN/P0 族修复**）：
/// `let g: &mut Pair = sa.w.r`（目标具名 `&mut` 局部 ← 字段/元组/下标投影 `&mut` 场所）在 Rust 中是
/// **隐式重借用**（`&mut *sa.w.r`），不是复制；旧 R7-R7 一律按“复制 &mut”拒（A16/D10 保守 FP）。
/// B10-R3：`check_mut_ref_copy_out` 放行具名 `&mut` 目标 ← 投影 `&mut` 来源；事实层为它合成等价重借事实
/// （root=来源局部、path=投影+Deref、持有者=目标），别名/NLL 与显式 `&mut *place` 一致。
/// - **允（Rust 允）**：`let g: &mut Pair = sa.w.r`（A1）；嵌套 `sa.w.inner.r`（A2）；`sa.arr[0].r`（A6，重借用）；
///   元组字段 `t.0`（A7）；先读源/兄弟后再用 g（A3/A4）；写 g/兄弟（G3/G5）；闭包内隐式重借（G6/G7）。
/// - **拒（Rust 拒）**：源读取在 g 存活期间（G1：E0505）；写 p6 在 g 存活期间（G4：E0506）；重初始化 sa.w（A10）；
///   同一处两次可变借用（A5/A9 探针基数：sa 已持 &mut p1/p5）；
/// - **仍保守（既有/→B10+；非本轮回归）**：隐式重借后再 `&mut *g` 链（G2；显式 H1 同样保守拒，既有 FP）；
///   调用实参/字段赋值隐式重借（G8 `take(sa.w.r)` 仍按“复制 &mut”拒；未合成调用期事实）。
/// - 不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn implicit_reborrow_and_mut_field_b10r3() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let mk = |body: &str| {
        format!("struct P160 {{\n    a: i64,\n    b: i64\n}}\nstruct Wn160 {{\n    r: &mut P160,\n    s: &mut P160\n}}\nstruct W2160 {{\n    inner: Wn160,\n    r: &mut P160,\n    s: &mut P160\n}}\nstruct SA160 {{\n    arr: [W2160; 2],\n    w: W2160\n}}\nfn main() i64 {{\n    let mut p1: P160 = P160(1i64, 2i64)\n    let mut q1: P160 = P160(3i64, 4i64)\n    let mut p2: P160 = P160(5i64, 6i64)\n    let mut q2: P160 = P160(7i64, 8i64)\n    let mut p3: P160 = P160(11i64, 12i64)\n    let mut q3: P160 = P160(13i64, 14i64)\n    let mut p4: P160 = P160(15i64, 16i64)\n    let mut q4: P160 = P160(17i64, 18i64)\n    let mut p5: P160 = P160(21i64, 22i64)\n    let mut q5: P160 = P160(23i64, 24i64)\n    let mut p6: P160 = P160(25i64, 26i64)\n    let mut q6: P160 = P160(27i64, 28i64)\n    let mut sa: SA160 = SA160([W2160(Wn160(&mut p1, &mut q1), &mut p2, &mut q2), W2160(Wn160(&mut p3, &mut q3), &mut p4, &mut q4)], W2160(Wn160(&mut p5, &mut q5), &mut p6, &mut q6))\n{body}}}\n")
    };
    // 允（Rust 允）
    acc(
        "b10r3_field_move_a1",
        &mk("    let g: &mut P160 = sa.w.r\n    g.a = 7i64\n    let z: i64 = g.a\n    return z\n"),
    );
    acc("b10r3_nested_field_a2", &mk("    let g: &mut P160 = sa.w.inner.r\n    g.a = 7i64\n    let z: i64 = g.a\n    return z\n"));
    acc(
        "b10r3_arr_elem_a6",
        &mk("    let g: &mut P160 = sa.arr[0].r\n    let z: i64 = g.a\n    return z\n"),
    );
    acc("b10r3_tuple_field_a7", &mk("    let mut t: (&mut P160, i64) = (&mut p1, 1i64)\n    let g: &mut P160 = t.0\n    g.a = 7i64\n    let z: i64 = g.a\n    return z\n"));
    acc("b10r3_source_then_use_a3", &mk("    let g: &mut P160 = sa.w.r\n    let z: i64 = g.a\n    let t: i64 = sa.w.r.a\n    return z + t\n"));
    acc("b10r3_sibling_use_a4", &mk("    let g: &mut P160 = sa.w.r\n    let t: i64 = sa.w.inner.r.a\n    let z: i64 = g.a\n    return z + t\n"));
    acc("b10r3_chain_then_source_g3", &mk("    let g: &mut P160 = sa.w.r\n    let q = &mut *g\n    q.a = 7i64\n    let t: i64 = sa.w.r.a\n    return t\n"));
    acc("b10r3_sibling_use_g5", &mk("    let g: &mut P160 = sa.w.r\n    g.a = 7i64\n    let t: i64 = sa.w.inner.r.a\n    let z: i64 = g.a\n    return z + t\n"));
    acc("b10r3_closure_implicit_g6", &mk("    let f = || -> i64 { let g: &mut P160 = sa.w.r\n        g.a = 7i64\n        return g.a }\n    let z: i64 = f()\n    return z\n"));
    acc("b10r3_closure_then_source_g7", &mk("    let f = || -> i64 { let g: &mut P160 = sa.w.r\n        g.a = 7i64\n        return g.a }\n    let z: i64 = f()\n    let t: i64 = sa.w.inner.r.a\n    return z + t\n"));
    // 拒（Rust 拒 / 同一处多借）
    rej("b10r3_source_read_while_live_g1", &mk("    let g: &mut P160 = sa.w.r\n    let t: i64 = sa.w.r.a\n    let z: i64 = g.a\n    return z + t\n"));
    rej(
        "b10r3_write_root_while_live_g4",
        &mk("    let g: &mut P160 = sa.w.r\n    p6.a = 9i64\n    let z: i64 = g.a\n    return z\n"),
    );
    rej("b10r3_reinit_source_a10", &mk("    let g: &mut P160 = sa.w.r\n    sa.w = W2160(Wn160(&mut p5, &mut q5), &mut p6, &mut q6)\n    let z: i64 = g.a\n    return z\n"));
    rej(
        "b10r3_two_mut_borrows_a5",
        &mk("    let g: &mut P160 = sa.w.r\n    p5.a = 9i64\n    let z: i64 = g.a\n    return z\n"),
    );
}

// ---------------------------------------------------------------- B10-R4（R41+ FP 收窄）：捕获后共享读同被捕获路径（A13 修复）
/// B10-R4（P44/B10 第四轮；**IR-83 同族保守 FP 收窄；非 FN/P0 族修复**）：
/// `let f = || sa.w.inner.r.a; let t = sa.w.inner.r.a; f()`——只读闭包捕获后、闭包存活期间**共享读同被捕获路径**
/// （Rust 允：共享借用兼容）旧被 R32 捕获窗口规则拒（A13 保守 FP）。
/// B10-R4：闭包体**纯只读**（无投影赋值/移出/调用/可变借用；`closure_body_is_pure_read`）且闭包外语句是
/// **只读场所读**（`stmt_is_readonly_root_use`：`let t = q.path...`）→ 放行；闭包外写/移出/可变借用仍拒；
/// 闭包体有写（FnMut/方法调用）时仍拒。
/// - **允（Rust 允）**：K3 共享读同路径；L3 调用后读；L4 兄弟路径读；L5 多次调用前读。
/// - **拒（Rust 拒）**：L1 只读闭包存活期间写同路径（E0506）；L2 FnMut 闭包存活期间外部读（E0502）；
///   L6 读根 p5（sa 已持 &mut p5；E0506）。
/// - **仍保守（→B10+）**：闭包体含调用（如 `string_len(*s)`）时外部共享读仍拒（非纯只读体）；
///   闭包外经调用传参读/可变借用仍拒。
/// - 不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn shared_read_after_closure_capture_b10r4() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let mk = |body: &str| {
        format!("struct P170 {{\n    a: i64,\n    b: i64\n}}\nstruct Wn170 {{\n    r: &mut P170,\n    s: &mut P170\n}}\nstruct W2170 {{\n    inner: Wn170,\n    r: &mut P170,\n    s: &mut P170\n}}\nstruct SA170 {{\n    arr: [W2170; 2],\n    w: W2170\n}}\nfn main() i64 {{\n    let mut p1: P170 = P170(1i64, 2i64)\n    let mut q1: P170 = P170(3i64, 4i64)\n    let mut p2: P170 = P170(5i64, 6i64)\n    let mut q2: P170 = P170(7i64, 8i64)\n    let mut p3: P170 = P170(11i64, 12i64)\n    let mut q3: P170 = P170(13i64, 14i64)\n    let mut p4: P170 = P170(15i64, 16i64)\n    let mut q4: P170 = P170(17i64, 18i64)\n    let mut p5: P170 = P170(21i64, 22i64)\n    let mut q5: P170 = P170(23i64, 24i64)\n    let mut p6: P170 = P170(25i64, 26i64)\n    let mut q6: P170 = P170(27i64, 28i64)\n    let mut sa: SA170 = SA170([W2170(Wn170(&mut p1, &mut q1), &mut p2, &mut q2), W2170(Wn170(&mut p3, &mut q3), &mut p4, &mut q4)], W2170(Wn170(&mut p5, &mut q5), &mut p6, &mut q6))\n{body}}}\n")
    };
    // 允（Rust 允）
    acc("b10r4_shared_read_k3", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let t: i64 = sa.w.inner.r.a\n    let z: i64 = f()\n    return z + t\n"));
    acc("b10r4_read_after_call_l3", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let z: i64 = f()\n    let t: i64 = sa.w.inner.r.a\n    return z + t\n"));
    acc("b10r4_sibling_read_l4", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let t: i64 = sa.w.inner.s.a\n    let z: i64 = f()\n    return z + t\n"));
    acc("b10r4_read_before_calls_l5", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let t: i64 = sa.w.inner.r.a\n    let z: i64 = f() + f()\n    return z + t\n"));
    // 拒（Rust 拒）
    rej("b10r4_write_outside_l1", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    sa.w.inner.r.a = 9i64\n    let z: i64 = f()\n    return z\n"));
    rej("b10r4_fmut_read_outside_l2", &mk("    let mut f = || -> i64 { sa.w.inner.r.a = 9i64\n        return sa.w.inner.r.a }\n    let t: i64 = sa.w.inner.r.a\n    let z: i64 = f()\n    return z + t\n"));
    rej("b10r4_read_root_l6", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let t: i64 = p5.a\n    let z: i64 = f()\n    return z + t\n"));
}

// ---------------------------------------------------------------- B10-R8（GAP-03 FP 收窄）：嵌套只读闭包深捕获路径（A14 修复）
/// B10-R8（P48/B10 第八轮；**IR-83 同族保守 FP 收窄；非 FN/P0 族修复**）：
/// `let f = || { let g = || sa.arr[0]...; g() };`——嵌套闭包时外层 env 复制整根 `sa`（lowering 拷贝整聚合），
/// 旧 `closure_capture_paths`/`closure_capture_moves` 只看到「把 cap 复制进 g 的 env」→ 捕获路径=[]、被记为移出整根
/// → 捕获后移动不相交 `sa.w` / 读 `sa.w` 被误拒（A14 保守 FP；Rust 2021 不相交捕获允）。
/// B10-R8：`closure_capture_paths_deep` 递归内层闭包捕获路径并经外层 cap 前缀拼接；`closure_capture_moves_deep`
/// 把「喂内层 env 的复制」替换为内层真正移出（内层只读 → 不记 moved）；写入捕获路径也计入路径（FnMut 写 `sa.w...`
/// → 外部移出/使用 `sa.w` 仍拒）。
/// - **允（Rust 允）**：N1 嵌套只读闭包 + 移出不相交 `sa.w`；N2 调用后读 `sa.w`；N3 调用前读 `sa.w`；
///   R2 嵌套 FnMut 写 `sa.arr[0]` + 移出 `sa.w`；R4 只读嵌套 + 移出 `sa.w`。
/// - **拒（Rust 拒）**：Q1 嵌套闭包存活期写捕获路径 `sa.arr[0]`（E0503/E0506）；Q2 移出捕获 `sa.arr[1]`（E0505）；
///   R1 嵌套 FnMut 写 `sa.w` + 外部移出 `sa.w`（E0505）；R3 FnMut 写 `sa.arr[0]` + 外部读 `sa.arr[1]`（E0503）；
///   Q3 直接闭包捕获后移出被捕获 `sa.w`（R32 回归保持）。
/// - 仍保守（→B10+）：嵌套闭包含调用/间接等非纯只读且路径不可见时整根保守；Index 处路径截断（前缀重叠）。
/// - 不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn nested_readonly_closure_capture_b10r8() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let mk = |body: &str| {
        format!("struct P190 {{\n    a: i64,\n    b: i64\n}}\nstruct Wn190 {{\n    r: &mut P190,\n    s: &mut P190\n}}\nstruct W2190 {{\n    inner: Wn190,\n    r: &mut P190,\n    s: &mut P190\n}}\nstruct SA190 {{\n    arr: [W2190; 2],\n    w: W2190\n}}\nfn main() i64 {{\n    let mut p1: P190 = P190(1i64, 2i64)\n    let mut q1: P190 = P190(3i64, 4i64)\n    let mut p2: P190 = P190(5i64, 6i64)\n    let mut q2: P190 = P190(7i64, 8i64)\n    let mut p3: P190 = P190(11i64, 12i64)\n    let mut q3: P190 = P190(13i64, 14i64)\n    let mut p4: P190 = P190(15i64, 16i64)\n    let mut q4: P190 = P190(17i64, 18i64)\n    let mut p5: P190 = P190(21i64, 22i64)\n    let mut q5: P190 = P190(23i64, 24i64)\n    let mut p6: P190 = P190(25i64, 26i64)\n    let mut q6: P190 = P190(27i64, 28i64)\n    let mut sa: SA190 = SA190([W2190(Wn190(&mut p1, &mut q1), &mut p2, &mut q2), W2190(Wn190(&mut p3, &mut q3), &mut p4, &mut q4)], W2190(Wn190(&mut p5, &mut q5), &mut p6, &mut q6))\n{body}}}\n")
    };
    let nested = "    let f = || -> i64 { let g = || -> i64 { return sa.arr[0].inner.r.a }\n        return g() + 1i64 }\n";
    // 允（Rust 允）
    acc(
        "b10r8_nested_move_w_n1",
        &mk(&format!(
            "{nested}    let w: W2190 = sa.w\n    let z: i64 = f()\n    return z + w.inner.r.a\n"
        )),
    );
    acc(
        "b10r8_nested_read_after_n2",
        &mk(&format!(
            "{nested}    let z: i64 = f()\n    let t: i64 = sa.w.inner.r.a\n    return z + t\n"
        )),
    );
    acc(
        "b10r8_nested_read_while_n3",
        &mk(&format!(
            "{nested}    let t: i64 = sa.w.inner.r.a\n    let z: i64 = f()\n    return z + t\n"
        )),
    );
    acc("b10r8_nested_fmut_arr_move_w_r2", &mk("    let mut f = || -> i64 { let mut g = || -> i64 { sa.arr[0].inner.r.a = 9i64\n            return sa.arr[0].inner.r.a }\n        return g() }\n    let w: W2190 = sa.w\n    let z: i64 = f()\n    return z + w.inner.r.a\n"));
    acc(
        "b10r8_nested_readonly_move_w_r4",
        &mk(&format!(
            "{nested}    let w: W2190 = sa.w\n    let z: i64 = f()\n    return z + w.inner.r.a\n"
        )),
    );
    // 拒（Rust 拒）
    rej(
        "b10r8_nested_write_same_q1",
        &mk(&format!(
            "{nested}    sa.arr[0].inner.r.a = 9i64\n    let z: i64 = f()\n    return z\n"
        )),
    );
    rej("b10r8_nested_move_captured_q2", &mk(&format!("{nested}    let w: W2190 = sa.arr[1]\n    let z: i64 = f()\n    return z + w.inner.r.a\n")));
    rej("b10r8_nested_fmut_w_move_w_r1", &mk("    let mut f = || -> i64 { let mut g = || -> i64 { sa.w.inner.r.a = 9i64\n            return sa.w.inner.r.a }\n        return g() }\n    let w: W2190 = sa.w\n    let z: i64 = f()\n    return z + w.inner.r.a\n"));
    rej("b10r8_nested_fmut_arr_read_r3", &mk("    let mut f = || -> i64 { let mut g = || -> i64 { sa.arr[0].inner.r.a = 9i64\n            return sa.arr[1].inner.r.a }\n        return g() }\n    let t: i64 = sa.arr[1].inner.r.a\n    let z: i64 = f()\n    return z + t\n"));
    rej("b10r8_direct_capture_move_w_q3", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let w: W2190 = sa.w\n    let z: i64 = f()\n    return z\n"));
}

// ---------------------------------------------------------------- B10-R9（GAP-03 矩阵复核）：A15 FnMut 闭包写 env 字段——当前实测已允（矩阵状态更正 + 回归锁）
/// B10-R9（P49/B10 第九轮；**GAP-03 矩阵状态复核/回归锁；非新修复**）：
/// 独立矩阵 A15「闭包写 env 字段/FnMut（`sa.arr[0].inner.r.a=9`）拒/FP」为 **R31 时点状态**；B9 后期/B10 轮次后
/// 当前实测**已允**（A15_1/2/3/4；R7 探针 K1/K2/N4 首次观测；本测试锁定并更正矩阵为 CLOSED；非 B10-R9 新修）。
/// - **允（Rust 允）**：A15_1 写 `sa.arr[0].inner.r.a` 并读（→9）；A15_2 写 `sa.w...`（→9）；A15_3 两次调用递增
///   （→5）；A15_4 闭包最后使用后外部读同路径（→18）。
/// - **拒（Rust 拒）**：A15_5 闭包存活期间外部读同路径（E0502/E0503；`无法读取 … 正被 &mut sa 借用`）。
/// - **A55（R49 保守 → R62/B10-R22 收窄；Rust 2021 不相交捕获允）**：闭包存活期间访问**不相交**字段 `sa.w`
///   （移出/读/写）→ 现 **允**（写 `sa.arr…` 时移出/读/写 `sa.w`；写 `sa.w` 时读 `sa.arr…`；Rust 实测允）；
///   同路径访问仍拒（A15_5；rustc E0503/E0506）；`&mut` 根访问（`&mut p5`/`p5.a` 写）仍拒（根规则）。
///
/// 不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn fmut_env_write_b10r9() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let mk = |body: &str| {
        format!("struct P210 {{\n    a: i64,\n    b: i64\n}}\nstruct Wn210 {{\n    r: &mut P210,\n    s: &mut P210\n}}\nstruct W2210 {{\n    inner: Wn210,\n    r: &mut P210,\n    s: &mut P210\n}}\nstruct SA210 {{\n    arr: [W2210; 2],\n    w: W2210\n}}\nfn main() i64 {{\n    let mut p1: P210 = P210(1i64, 2i64)\n    let mut q1: P210 = P210(3i64, 4i64)\n    let mut p2: P210 = P210(5i64, 6i64)\n    let mut q2: P210 = P210(7i64, 8i64)\n    let mut p3: P210 = P210(11i64, 12i64)\n    let mut q3: P210 = P210(13i64, 14i64)\n    let mut p4: P210 = P210(15i64, 16i64)\n    let mut q4: P210 = P210(17i64, 18i64)\n    let mut p5: P210 = P210(21i64, 22i64)\n    let mut q5: P210 = P210(23i64, 24i64)\n    let mut p6: P210 = P210(25i64, 26i64)\n    let mut q6: P210 = P210(27i64, 28i64)\n    let mut sa: SA210 = SA210([W2210(Wn210(&mut p1, &mut q1), &mut p2, &mut q2), W2210(Wn210(&mut p3, &mut q3), &mut p4, &mut q4)], W2210(Wn210(&mut p5, &mut q5), &mut p6, &mut q6))\n{body}}}\n")
    };
    // 允（Rust 允；A15 主形状）
    acc("b10r9_fmut_arr_write", &mk("    let mut f = || -> i64 { sa.arr[0].inner.r.a = 9i64\n        return sa.arr[0].inner.r.a }\n    let z: i64 = f()\n    return z\n"));
    acc("b10r9_fmut_w_write", &mk("    let mut f = || -> i64 { sa.w.inner.r.a = 9i64\n        return sa.w.inner.r.a }\n    let z: i64 = f()\n    return z\n"));
    acc("b10r9_fmut_twice", &mk("    let mut f = || -> i64 { sa.arr[0].inner.r.a = sa.arr[0].inner.r.a + 1i64\n        return sa.arr[0].inner.r.a }\n    let a: i64 = f()\n    let b: i64 = f()\n    return a + b\n"));
    acc("b10r9_fmut_then_read_after", &mk("    let mut f = || -> i64 { sa.arr[0].inner.r.a = 9i64\n        return sa.arr[0].inner.r.a }\n    let z: i64 = f()\n    let t: i64 = sa.arr[0].inner.r.a\n    return z + t\n"));
    // 允（Rust 2021 不相交捕获允；A55 → B10-R22 收窄）：闭包写 arr，外部移出/读/写不相交 `sa.w`
    acc("b10r22_a55_move_w", &mk("    let mut f = || -> i64 { sa.arr[0].inner.r.a = 9i64\n        return sa.arr[0].inner.r.a }\n    let w: W2210 = sa.w\n    let z: i64 = f()\n    return z + w.inner.r.a\n"));
    acc("b10r22_a55_read_w", &mk("    let mut f = || -> i64 { sa.arr[0].inner.r.a = 9i64\n        return sa.arr[0].inner.r.a }\n    let t: i64 = sa.w.inner.r.a\n    let z: i64 = f()\n    return z + t\n"));
    acc("b10r22_a55_write_w", &mk("    let mut f = || -> i64 { sa.arr[0].inner.r.a = 9i64\n        return sa.arr[0].inner.r.a }\n    sa.w.inner.r.a = 7i64\n    let z: i64 = f()\n    return z + p5.a\n"));
    acc("b10r22_a55_fmut_w_read_arr", &mk("    let mut f = || -> i64 { sa.w.inner.r.a = 9i64\n        return sa.w.inner.r.a }\n    let t: i64 = sa.arr[0].inner.r.a\n    let z: i64 = f()\n    return z + t\n"));
    // 拒（Rust 拒；闭包存活期间读同路径）
    rej("b10r9_fmut_read_while", &mk("    let mut f = || -> i64 { sa.arr[0].inner.r.a = 9i64\n        return sa.arr[0].inner.r.a }\n    let t: i64 = sa.arr[0].inner.r.a\n    let z: i64 = f()\n    return z + t\n"));
}

// ---------------------------------------------------------------- B10-R10（GAP-03 矩阵复核）：B7 `vec_extend(vv, &[i64])` 当前实测已允（矩阵状态更正 + 回归锁）
/// B10-R10（P50/B10 第十轮；**GAP-03 矩阵状态复核/回归锁；非新修复**）：
/// 矩阵 B7「`vec_extend(vv, &[inner])`（Vec<i64> 元素）拒/FP」为 **R27/R32 时点**状态；当前实测**已允**
/// （`&[i64; N]` 变量/字面量/`&Vec<i64>`/单元素 → 均允；Rust `extend_from_slice` Clone 允）→ 更正矩阵为
/// **CLOSED B10-R10**（非 B10-R10 新修；归因未逐轮溯源）。
/// - **允（Rust 允）**：B7a `&s`（`[i64;2]` 变量）；B7b `&[1i64,2i64,3i64]` 字面量；B7c `&src`（`&Vec<i64>`）；
///   B7d `&[x]` 单元素。
/// - **拒（保持；Rust 拒/保守）**：B6 `vec_extend(v1, v2)` 值传递 `Vec<P>` → `E-TYPE-MISMATCH`
///   （Rust `extend(v2)` 移动允 → **仍 FP**，→B10+）；B8 `vec_extend(vw, &[iw])`（`W2` 含 `&mut` 非 Clone；
///   Rust E0599）→ `E-BORROW-CONFLICT`（保守对齐，保持）。
///
/// 不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn vec_extend_i64_slice_b10r10() {
    let rej = |name: &str, src: &str, needle: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
        assert!(err.contains(needle), "[{name}] 应含 {needle}：{err}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    // 允（Rust extend_from_slice 允）
    acc("b10r10_b7a_array_var", "fn main() i64 {\n    let mut vv: Vec<i64> = vec_new()\n    let s: [i64; 2] = [1i64, 2i64]\n    vec_extend(vv, &s)\n    return vec_len(vv) as i64\n}\n");
    acc("b10r10_b7b_lit_array", "fn main() i64 {\n    let mut vv: Vec<i64> = vec_new()\n    vec_extend(vv, &[1i64, 2i64, 3i64])\n    return vec_len(vv) as i64\n}\n");
    acc("b10r10_b7c_slice_of_vec", "fn main() i64 {\n    let mut vv: Vec<i64> = vec_new()\n    let mut src: Vec<i64> = vec_new()\n    vec_push(src, 5i64)\n    vec_extend(vv, &src)\n    return vec_len(vv) as i64\n}\n");
    acc("b10r10_b7d_single", "fn main() i64 {\n    let mut vv: Vec<i64> = vec_new()\n    let x: i64 = 7i64\n    vec_extend(vv, &[x])\n    return vec_len(vv) as i64\n}\n");
    // 拒（保持）
    rej(
        "b10r10_b6_value_vec_still_fp",
        "struct Pz1 {\n    a: i64,\n    b: i64\n}\nfn main() i64 {\n    let mut v1: Vec<Pz1> = vec_new()\n    let mut v2: Vec<Pz1> = vec_new()\n    vec_push(v1, Pz1(1i64, 2i64))\n    vec_push(v2, Pz1(3i64, 4i64))\n    vec_extend(v1, v2)\n    return vec_len(v1) as i64\n}\n",
        "E-TYPE-MISMATCH",
    );
    rej(
        "b10r10_b8_w2_slice_rejected",
        "struct Pz1 {\n    a: i64,\n    b: i64\n}\nstruct Wnz1 {\n    r: &mut Pz1,\n    s: &mut Pz1\n}\nstruct W2z1 {\n    inner: Wnz1,\n    r: &mut Pz1,\n    s: &mut Pz1\n}\nfn main() i64 {\n    let mut p1: Pz1 = Pz1(1i64, 2i64)\n    let mut q1: Pz1 = Pz1(3i64, 4i64)\n    let mut p2: Pz1 = Pz1(5i64, 6i64)\n    let mut q2: Pz1 = Pz1(7i64, 8i64)\n    let mut vw: Vec<W2z1> = vec_new()\n    let iw: W2z1 = W2z1(Wnz1(&mut p1, &mut q1), &mut p2, &mut q2)\n    vec_extend(vw, &[iw])\n    return vec_len(vw) as i64\n}\n",
        "E-BORROW-CONFLICT",
    );
}

// ---------------------------------------------------------------- B10-R11（GAP-03 FP 收窄）：A17 闭包经共享引用调用（间接读 env）——纯只读体扩展
/// B10-R11（P51/B10 第十一轮；**IR-83 同族保守 FP 收窄；非 FN/P0 族修复**）：
/// `let f = || rd_sa(&sa);`（闭包体只把捕获聚合取**共享引用**传给函数；未见字段路径 → 旧捕获路径整根保守）
/// → 闭包存活期间外部读 `sa.arr[0].inner.r.a` / `sa.w.inner.r.a` 被误拒（A17 保守 FP；Rust 允）。
/// B10-R11：`closure_body_is_pure_read` 扩展——允许对捕获值取共享引用并把它/只读派生值传给函数
/// （`ro` 只读派生局部集：env cap 载入/只读派生/共享引用/调用结果；仍拒可变引用、聚合构造、投影赋值、移出）；
/// 纯只读闭包 + 外部标量只读读 → 放行（A13 守卫复用）；外部写/移出仍拒。
/// - **允（Rust 允）**：A17a `rd_sa(&sa)` + 外部读 `sa.arr[0].inner.r.a`；A17d 调用后读；A17e 外部读 `sa.w.inner.r.a`。
/// - **拒（Rust 拒）**：A17b 闭包存活期外部写 `sa.arr[0].inner.r.a`（Rust E0506）；A17c 闭包存活期移出 `sa.w`
///   （Rust E0505）。
/// - **仍保守（→B10+）**：闭包体经函数**改**捕获值（&mut 参数/可变方法）不视为纯只读；闭包体经函数读
///   **非标量/聚合**路径外部使用仍拒；嵌套闭包+调用组合（A14/A17 混合）待评估。
/// - 不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn indirect_env_shared_ref_b10r11() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let mk = |body: &str| {
        format!("fn rd_sa(x: &SA220) i64 {{\n    return x.w.inner.r.a\n}}\nstruct P220 {{\n    a: i64,\n    b: i64\n}}\nstruct Wn220 {{\n    r: &mut P220,\n    s: &mut P220\n}}\nstruct W2220 {{\n    inner: Wn220,\n    r: &mut P220,\n    s: &mut P220\n}}\nstruct SA220 {{\n    arr: [W2220; 2],\n    w: W2220\n}}\nfn main() i64 {{\n    let mut p1: P220 = P220(1i64, 2i64)\n    let mut q1: P220 = P220(3i64, 4i64)\n    let mut p2: P220 = P220(5i64, 6i64)\n    let mut q2: P220 = P220(7i64, 8i64)\n    let mut p3: P220 = P220(11i64, 12i64)\n    let mut q3: P220 = P220(13i64, 14i64)\n    let mut p4: P220 = P220(15i64, 16i64)\n    let mut q4: P220 = P220(17i64, 18i64)\n    let mut p5: P220 = P220(21i64, 22i64)\n    let mut q5: P220 = P220(23i64, 24i64)\n    let mut p6: P220 = P220(25i64, 26i64)\n    let mut q6: P220 = P220(27i64, 28i64)\n    let mut sa: SA220 = SA220([W2220(Wn220(&mut p1, &mut q1), &mut p2, &mut q2), W2220(Wn220(&mut p3, &mut q3), &mut p4, &mut q4)], W2220(Wn220(&mut p5, &mut q5), &mut p6, &mut q6))\n{body}}}\n")
    };
    // 允（Rust 允）
    acc("b10r11_a17a_read_outside", &mk("    let f = || -> i64 { return rd_sa(&sa) }\n    let t: i64 = sa.arr[0].inner.r.a\n    let z: i64 = f()\n    return z + t\n"));
    acc("b10r11_a17d_after_call", &mk("    let f = || -> i64 { return rd_sa(&sa) }\n    let z: i64 = f()\n    let t: i64 = sa.arr[0].inner.r.a\n    return z + t\n"));
    acc("b10r11_a17e_read_w", &mk("    let f = || -> i64 { return rd_sa(&sa) }\n    let t: i64 = sa.w.inner.r.a\n    let z: i64 = f()\n    return z + t\n"));
    // 拒（Rust 拒）
    rej("b10r11_a17b_write_outside", &mk("    let f = || -> i64 { return rd_sa(&sa) }\n    sa.arr[0].inner.r.a = 9i64\n    let z: i64 = f()\n    return z\n"));
    rej("b10r11_a17c_move_w_outside", &mk("    let f = || -> i64 { return rd_sa(&sa) }\n    let w: W2220 = sa.w\n    let z: i64 = f()\n    return z + w.inner.r.a\n"));
}

// ---------------------------------------------------------------- B10-R12（GAP-03 矩阵复核）：A18 捕获后经根 `&mut` 写——只读闭包/死亡后对齐；FnMut 存活期写根为 FN-DIFF 候选（报 Lead）
/// B10-R12（P52/B10 第十二轮；**GAP-03 矩阵状态复核/边界发现；非新修复**）：
/// 矩阵 A18「捕获后经根 `&mut`（p1 等）写 → 拒 / FP（保守；冻结候选）；Rust 视别名」经本轮实测细化：
/// - **对齐（Rust 拒；Man 拒）**：A18a 只读闭包存活期写根 `p5.a`（Rust E0506）；A18c 写被捕获路径 `sa.w.inner.r.a`
///   （E0506）；A18e 捕获前已持有 `sa.w.inner.r` 的根 `p5` 写（E0506）。
/// - **对齐（Rust 允；Man 允）**：A18b 闭包最后使用后写 `p5.a`（Rust OK）；A18j 调用后写 `p5.a`（Rust OK）；
///   A18f 调用后读 `p5.a`（Rust OK）。
/// - **A57（R52 发现；R54/B10-R14 修复；IR-83 同族）**：A18d `let mut f = || { sa.arr[0]... = 9 }; p5.a = 7; f()`
///   与 A18h `let mut f = || { sa.w... = 9 }; p5.a = 7; f()` → R52 时 **Man 允 / Rust E0506**（闭包 env 持
///   `&mut p5` 副本 + 外部写根）；B10-R14 收紧（env 捕获的临时 `&mut` 引用解析回具名聚合；根规则覆盖聚合内
///   `&mut` 字段根 p1..p6）→ 现 **拒**（Rust E0506 对齐）；A18b/A18j/A18f（死后写/读）仍允；R2/A15/A13/A14 不回归。
///
/// 不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn root_write_after_capture_b10r12() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let mk = |body: &str| {
        format!("struct P230 {{\n    a: i64,\n    b: i64\n}}\nstruct Wn230 {{\n    r: &mut P230,\n    s: &mut P230\n}}\nstruct W2230 {{\n    inner: Wn230,\n    r: &mut P230,\n    s: &mut P230\n}}\nstruct SA230 {{\n    arr: [W2230; 2],\n    w: W2230\n}}\nfn main() i64 {{\n    let mut p1: P230 = P230(1i64, 2i64)\n    let mut q1: P230 = P230(3i64, 4i64)\n    let mut p2: P230 = P230(5i64, 6i64)\n    let mut q2: P230 = P230(7i64, 8i64)\n    let mut p3: P230 = P230(11i64, 12i64)\n    let mut q3: P230 = P230(13i64, 14i64)\n    let mut p4: P230 = P230(15i64, 16i64)\n    let mut q4: P230 = P230(17i64, 18i64)\n    let mut p5: P230 = P230(21i64, 22i64)\n    let mut q5: P230 = P230(23i64, 24i64)\n    let mut p6: P230 = P230(25i64, 26i64)\n    let mut q6: P230 = P230(27i64, 28i64)\n    let mut sa: SA230 = SA230([W2230(Wn230(&mut p1, &mut q1), &mut p2, &mut q2), W2230(Wn230(&mut p3, &mut q3), &mut p4, &mut q4)], W2230(Wn230(&mut p5, &mut q5), &mut p6, &mut q6))\n{body}}}\n")
    };
    // 对齐：拒（Rust E0506）
    rej("b10r12_a18a_readonly_write_p5_while", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    p5.a = 9i64\n    let z: i64 = f()\n    return z\n"));
    rej("b10r12_a18c_readonly_write_captured_same", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    sa.w.inner.r.a = 9i64\n    let z: i64 = f()\n    return z\n"));
    rej("b10r12_a18e_write_p5_before_capture", &mk("    p5.a = 9i64\n    let f = || -> i64 { return sa.w.inner.r.a }\n    let z: i64 = f()\n    return z\n"));
    // A57（B10-R14 修复）：FnMut 闭包存活期外部写根 → 拒（Rust E0506 对齐）
    rej("b10r12_a18d_fmut_root_write", &mk("    let mut f = || -> i64 { sa.arr[0].inner.r.a = 9i64\n        return sa.arr[0].inner.r.a }\n    p5.a = 7i64\n    let z: i64 = f()\n    return z\n"));
    rej("b10r12_a18h_fmut_w_root_write", &mk("    let mut f = || -> i64 { sa.w.inner.r.a = 9i64\n        return sa.w.inner.r.a }\n    p5.a = 7i64\n    let z: i64 = f()\n    return z + p5.a\n"));
    // 对齐：允（Rust OK）
    acc("b10r12_a18b_write_after_dead", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let z: i64 = f()\n    p5.a = 9i64\n    return z\n"));
    acc("b10r12_a18j_write_after_call", &mk("    let mut f = || -> i64 { sa.w.inner.r.a = 9i64\n        return sa.w.inner.r.a }\n    let z: i64 = f()\n    p5.a = 7i64\n    return z + p5.a\n"));
    acc("b10r12_a18f_read_p5_after_dead", &mk("    let f = || -> i64 { return sa.w.inner.r.a }\n    let z: i64 = f()\n    let t: i64 = p5.a\n    return z + t\n"));
}

// ---------------------------------------------------------------- B10-R15（GAP-03 FP 收窄）：A17 嵌套间接闭包（`f=|| { let g=|| rd_sa(&sa); g() }`）——纯只读体递归
/// B10-R15（P55/B10 第十五轮；**IR-83 同族保守 FP 收窄；非 FN/P0 族修复**）：
/// 嵌套 + 间接：`let f = || { let g = || rd_sa(&sa); g() + 1 };`——R52–R54 时 f 体内层闭包构造/调用不被视为纯只读
/// → 捕获路径整根 → 闭包存活期外部读 `sa.arr[0].inner.r.a` 被拒（A17 嵌套 FP；Rust 允）。
/// B10-R15：`closure_body_is_pure_read` 递归扩展——允许内层闭包构造/只读 env 复制（内层体纯只读且字段为
/// 常量/只读派生）；`Statement::Panic`（检查失败中止）视为纯只读；用 `closure_capture_moves_deep` 判移出
/// （喂内层 env 的复制不计）→ 嵌套只读闭包归类纯只读 → 外部标量读放行（A13 守卫复用）；外部写/移出仍拒。
/// - **允（Rust 允）**：C1 嵌套间接 + 外部读 `sa.arr[0].inner.r.a`（→23）；C4 直接 `rd_sa(&sa)` + 外部读 `sa.w.inner.r.a`（→42）。
/// - **拒（Rust 拒）**：C2 闭包存活期外部写 `sa.arr[0].inner.r.a`（Rust E0506）；C3 闭包存活期移出 `sa.w`（E0505）。
/// - **仍保守（→B10+）**：闭包体经函数**改**捕获值（&mut 参数/可变方法）不视为纯只读；A18d/A18h 等已由 B10-R14 拒（对齐 Rust）。
///
/// 不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn nested_indirect_env_b10r15() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let mk = |body: &str| {
        format!("fn rd_sa(x: &SA240) i64 {{\n    return x.w.inner.r.a\n}}\nstruct P240 {{\n    a: i64,\n    b: i64\n}}\nstruct Wn240 {{\n    r: &mut P240,\n    s: &mut P240\n}}\nstruct W2240 {{\n    inner: Wn240,\n    r: &mut P240,\n    s: &mut P240\n}}\nstruct SA240 {{\n    arr: [W2240; 2],\n    w: W2240\n}}\nfn main() i64 {{\n    let mut p1: P240 = P240(1i64, 2i64)\n    let mut q1: P240 = P240(3i64, 4i64)\n    let mut p2: P240 = P240(5i64, 6i64)\n    let mut q2: P240 = P240(7i64, 8i64)\n    let mut p3: P240 = P240(11i64, 12i64)\n    let mut q3: P240 = P240(13i64, 14i64)\n    let mut p4: P240 = P240(15i64, 16i64)\n    let mut q4: P240 = P240(17i64, 18i64)\n    let mut p5: P240 = P240(21i64, 22i64)\n    let mut q5: P240 = P240(23i64, 24i64)\n    let mut p6: P240 = P240(25i64, 26i64)\n    let mut q6: P240 = P240(27i64, 28i64)\n    let mut sa: SA240 = SA240([W2240(Wn240(&mut p1, &mut q1), &mut p2, &mut q2), W2240(Wn240(&mut p3, &mut q3), &mut p4, &mut q4)], W2240(Wn240(&mut p5, &mut q5), &mut p6, &mut q6))\n{body}}}\n")
    };
    let nested = "    let f = || -> i64 { let g = || -> i64 { return rd_sa(&sa) }\n        return g() + 1i64 }\n";
    // 允（Rust 允）
    acc("b10r15_c1_nested_indirect_read", &mk(&format!("{nested}    let t: i64 = sa.arr[0].inner.r.a\n    let z: i64 = f()\n    return z + t\n")));
    acc("b10r15_c4_direct_read", &mk("    let f = || -> i64 { return rd_sa(&sa) }\n    let t: i64 = sa.w.inner.r.a\n    let z: i64 = f()\n    return z + t\n"));
    // 拒（Rust 拒）
    rej(
        "b10r15_c2_nested_indirect_write",
        &mk(&format!(
            "{nested}    sa.arr[0].inner.r.a = 9i64\n    let z: i64 = f()\n    return z\n"
        )),
    );
    rej(
        "b10r15_c3_nested_indirect_move_w",
        &mk(&format!(
            "{nested}    let w: W2240 = sa.w\n    let z: i64 = f()\n    return z + w.inner.r.a\n"
        )),
    );
}

// ---------------------------------------------------------------- B10-R22（A55 收窄）：FnMut 闭包存活期外部访问不相交 `sa.w` / `sa.arr` → 允（对齐 Rust 2021 不相交捕获）；同路径与根访问仍拒
/// B10-R22（P62/B10 第二十二轮；**IR-83 同族保守 FP 收窄：A55；非 FN/P0 族修复**）：
/// R49 起 FnMut 闭包存活期间访问不相交字段（移出/读/写 `sa.w` 当闭包只写 `sa.arr…`）被保守拒（A55；Rust 2021
/// 不相交捕获允）。B10-R22：① `closure_capture_paths`/`_deep` 记录 FnMut 对 cap 子字段的**写路径**（`_1.*.arr…`
/// 跳过 Deref 取字段前缀；Index 处截断）；② 捕获窗口按 `closure_paths` 中「映射到具名聚合 q 的临时 `&mut` 条目」判定；
/// ③ 跳过「闭包 env 捕获的 `&mut` 聚合临时引用」的整根 `&mut sa` 事实（由路径窗口 + 根规则 p1..p6 覆盖）。
/// - **允（Rust 允）**：A55a 移出 `sa.w`（→30）；A55b 读 `sa.w`（→30）；A55c 写 `sa.w` 时读 `sa.arr`（→30）；
///   A15_6/A15_7/B2/B6 同族（→30/30/16/16）。
/// - **拒（Rust 拒）**：A55d 闭包写 `sa.arr` + 外部读 `sa.arr`（E0503）；A55e 闭包写 `sa.w` + 外部写 `sa.w`
///   （E0506）；A18d/A18h 外部写根 `p5.a`；B1/B3/B4/B5 根借用/读/写根（根规则）。
///
/// 不新开 IR/P0 族；IR-83 保持 OPEN；B10 非 B9；不预判 v57。
#[test]
fn fmut_disjoint_capture_a55_b10r22() {
    let rej = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(!ok, "[{name}] 应被拒绝：{err}\n{s}");
    };
    let acc = |name: &str, src: &str| {
        let s = format!("{HEADER}\n{src}");
        let (ok, err) = check(name, &s);
        assert!(ok, "[{name}] 不应被拒绝：{err}\n{s}");
    };
    let mk = |body: &str| {
        format!("struct P220 {{\n    a: i64,\n    b: i64\n}}\nstruct Wn220 {{\n    r: &mut P220,\n    s: &mut P220\n}}\nstruct W2220 {{\n    inner: Wn220,\n    r: &mut P220,\n    s: &mut P220\n}}\nstruct SA220 {{\n    arr: [W2220; 2],\n    w: W2220\n}}\nfn main() i64 {{\n    let mut p1: P220 = P220(1i64, 2i64)\n    let mut q1: P220 = P220(3i64, 4i64)\n    let mut p2: P220 = P220(5i64, 6i64)\n    let mut q2: P220 = P220(7i64, 8i64)\n    let mut p3: P220 = P220(11i64, 12i64)\n    let mut q3: P220 = P220(13i64, 14i64)\n    let mut p4: P220 = P220(15i64, 16i64)\n    let mut q4: P220 = P220(17i64, 18i64)\n    let mut p5: P220 = P220(21i64, 22i64)\n    let mut q5: P220 = P220(23i64, 24i64)\n    let mut p6: P220 = P220(25i64, 26i64)\n    let mut q6: P220 = P220(27i64, 28i64)\n    let mut sa: SA220 = SA220([W2220(Wn220(&mut p1, &mut q1), &mut p2, &mut q2), W2220(Wn220(&mut p3, &mut q3), &mut p4, &mut q4)], W2220(Wn220(&mut p5, &mut q5), &mut p6, &mut q6))\n{body}}}\n")
    };
    // 允（Rust 2021 不相交捕获允）
    acc("b10r22_a55a_move_w", &mk("    let mut f = || -> i64 { sa.arr[0].inner.r.a = 9i64\n        return sa.arr[0].inner.r.a }\n    let w: W2220 = sa.w\n    let z: i64 = f()\n    return z + w.inner.r.a\n"));
    acc("b10r22_a55b_read_w", &mk("    let mut f = || -> i64 { sa.arr[0].inner.r.a = 9i64\n        return sa.arr[0].inner.r.a }\n    let t: i64 = sa.w.inner.r.a\n    let z: i64 = f()\n    return z + t\n"));
    acc("b10r22_a55c_fmut_w_read_arr", &mk("    let mut f = || -> i64 { sa.w.inner.r.a = 9i64\n        return sa.w.inner.r.a }\n    let t: i64 = sa.arr[0].inner.r.a\n    let z: i64 = f()\n    return z + t\n"));
    // 拒（Rust 拒；同路径）
    rej("b10r22_a55d_same_path_read", &mk("    let mut f = || -> i64 { sa.arr[0].inner.r.a = 9i64\n        return sa.arr[0].inner.r.a }\n    let t: i64 = sa.arr[0].inner.r.a\n    let z: i64 = f()\n    return z + t\n"));
    rej("b10r22_a55e_same_path_write", &mk("    let mut f = || -> i64 { sa.w.inner.r.a = 9i64\n        return sa.w.inner.r.a }\n    sa.w.inner.r.a = 7i64\n    let z: i64 = f()\n    return z + sa.w.inner.r.a\n"));
}
