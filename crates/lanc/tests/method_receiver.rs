//! B3-R13（2026-12-22，GAP-03 P0 修复）：**方法调用接收者调整**——`&mut T` 地点上调 `&self` 方法必须
//! 重借用被指对象（`&*r`），按值 `self` 方法经引用接收者必须取 `*r`（Copy 拷贝 / owned 报 `E-MOVE-OUT-OF-REF`）。
//!
//! 背景（旧行为 = 静默错值）：`lower.rs` 方法调用 Static 分支在「接收者类型 ≠ 目标接收者类型」时：
//! - `r.get()`（`r: &mut C`，`get(&self)`）→ `Rvalue::Ref { place: r }` 生成 `&r`（`&(&mut C)`）传给 `&C` 形参 →
//!   把引用变量自身的字节当 `C` 读 → 垃圾值（实测 d4 `let a = r.get()` 得 216/56 等随机值；`(&mut c).get()`、
//!   `r.byval()`、`self.get()` inside `&mut self` 均中招）；
//! - `r.byval()`（`r: &mut C`，按值 `self`）→ 直接传 `r`（`&mut C` 指针）当 `C` 值 → 垃圾值 / 若 owned 还会双 free。
//!
//! R13 修复（`crates/l-mir/src/lower.rs`）：接收者本身是 `&T`/`&mut T` 且 `recv.ty != 目标接收者类型` 时——
//! - Ref/RefMut：接收者地点后加 `Projection::Deref` 再 `Rvalue::Ref`（`&*r` / `&mut *r`）；MIR `_5 = ref _2.*`；
//! - Value：取 `*r` 作实参（`Operand::Copy(place + Deref)`）——Copy 纯数据按值拷贝；owned（needs_drop）由
//!   move_check 报 `E-MOVE-OUT-OF-REF`。
//!
//! 未改：`&T` 调 `&mut self`（仍 `E-TYPE-MISMATCH`）。
//!
//! **B5-R3（GAP-03 P0）**：**`&mut T` 实参 → `&T` 形参共享重借用**（旧 m5 边界「不隐式强转」补齐；Rust 式）——
//! check 把实参改写为 `&*arg`（HIR `Unary{Ref, Unary{Deref, arg}}`；lowering `ref _n.*`，与 `r.get()` 重借用同形，
//! 零运行时变化）；覆盖函数/方法/关联函数/闭包间接调用/构造器实参；`&T`→`&mut T` 仍 `E-TYPE-MISMATCH`；
//! `let`/赋值/数组元素位置：**B5-R4 起也走同一共享重借用**（见下）；返回位置不适用（GAP-01：v1 函数不能返回引用）。
//! 见 `mut_ref_arg_reborrows_as_shared`、`mut_ref_reborrows_at_let_and_assign` 与边界 m5/m6。
//!
//! **B5-R4（GAP-03 P0）**：`coerce_mut_ref_to_shared` 扩到 **`let` 初值**（`let q: &T = r`）、**赋值**（`q = r`/
//! 字段赋值）与**数组字面量元素**（`[r, r]` → `[&T; 2]`）；`&T`→`&mut T` 仍 `E-TYPE-MISMATCH`（m6 改
//! `let m: &mut C = q`）；`let` 后 `r` 仍可 `r.bump()`（q 的共享借用随最后使用结束，NLL 边界现状）。
//!
//! **B5-R2（GAP-03 P0）**：**任意层 `Ref`/`Box` 接收者链自动解引用**——旧「一层 `Ref` + `Box` 链」→ 嵌套
//! `&mut &mut T` / `& &T` / `&mut &mut Box<T>` 曾 `E-METHOD-NOT-FOUND`；现 check/lowering 逐层剥到最内层 impl
//! （与显式 `(**r).m()` 同形；MIR 连续 `Deref` 投影 `ref mut _n.*.*`）。`&mut self` 的共享层检查沿链逐层：
//! 链上有 `&T`（如 `&mut &T`、`&mut &mut &T`）→ `E-TYPE-MISMATCH`「不能通过 `&T` 调用」；`&mut &T` 调 `&self` 允许。
//! 见 `nested_ref_methods_auto_deref` 与边界测试（旧 m4/b4 负例改为共享内层负例/不存在方法）。
//!
//! **B3-R20（GAP-03 P0 第二刀）**：按值 `self` 方法在 **owned 值** 上的 move 语义已补齐——`s.take()` 把接收者
//! 整体搬进被调函数（callee `self` 是 owned 参数、函数末 drop 一次），lowering 按地点路径标 moved（含字段/
//! 数组元素/条件分支 flag 清），调用方不再二次 Drop（旧：`E-DOUBLE-DROP`）。引用接收者（`r.byval()`，`r: &S/&mut S`）
//! 仍拒绝 owned（`E-MOVE-OUT-OF-REF`）；`Box<S>` 上方法调用整体未做（`E-METHOD-NOT-FOUND`，GAP-03 余项）；
//! `Vec<S>`（非 Copy 元素）下标仍不支持（`E-UNSUPPORTED`）。见 `by_value_self_*` 两测试。
//!
//! **B3-R21（GAP-03/GL-11c）**：**`Box` 自动解引用方法调用**——`b.m()`（`b: Box<T>`/`Box<Box<T>>`）、
//! `(&b).m()`、`(&mut b).m()` 与显式 `(*b).m()`/`(**b).m()` 同形（MIR `ref b.*`/`copy b.*`）：
//! check 按「任意层 `Ref`/`Box`」找最内层 `T` 的方法（B5-R2 起含嵌套 `&mut &mut T`/`& &T`/`&mut &mut Box<T>`）；
//! lowering 按 `Ref`/`Box` 解引用链取 `&`/`&mut` 或按 `*b` 取值；`Box` 上按值 `self` 的 owned 值
//! （`b.take()`）等价 `(*b).take()`——内容搬进 callee（callee drop 一次），调用方标 moved → Box 释放
//! 只 `free` 外壳；`r.take()`（`r: &mut Box<S>`/`&Box<S>`）仍 `E-MOVE-OUT-OF-REF`；
//! `place_mutability` 支持 `Box` 链递归（`(**b).bump()`/`b.bump()` 需 `let mut b`）。见 `box_receiver_*` 两测试。
//! 配套（同轮）：`resolve.rs` 闭包内 `&mut self` 方法调用自动判写（见 `closure_owned_capture.rs`）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir(tag: &str) -> PathBuf {
    std::env::temp_dir()
        .join(format!("lanc-method-recv-{}", std::process::id()))
        .join(tag)
}

fn prepare(tag: &str) {
    let d = dir(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = dir(tag);
    let f = d.join(name);
    std::fs::write(&f, text).expect("写源文件");
    f
}

fn target_home(tag: &str) -> PathBuf {
    let h = dir(tag).join("home");
    let _ = std::fs::remove_dir_all(&h);
    std::fs::create_dir_all(&h).expect("建 home");
    h
}

fn run_in(home: &std::path::Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(lanc())
        .args(args)
        .current_dir(home)
        .env("HOME", home)
        .output()
        .expect("运行 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

/// R13 正例：`&mut T` 上调用 `&self` 方法（`r.get()`/`(&mut c).get()`/`(&mut w.c).get()`/`&mut self` 方法内
/// `self.get()`/`r.inc(); r.get()`、参数 `&mut C`）与 `&mut` 上按值方法（纯数据 `C` 拷贝）都得到正确值；
/// `--check`/`--run` 0 + MIR 应出现重借用 `ref _2.*`（而非错的 `ref _2`）。
#[test]
fn method_calls_reborrow_mut_ref_receivers() {
    prepare("mpos");
    let home = target_home("mpos");
    let text = format!(
        r#"{HDR}
struct C {{
    n: i64
}}
impl C {{
    fn inc(&mut self) {{
        self.n = self.n + 1i64
    }}
    fn get(&self) i64 {{
        return self.n
    }}
    fn inc_get(&mut self) i64 {{
        self.inc()
        return self.get()
    }}
    fn byval(self) i64 {{
        return self.n
    }}
}}
struct W {{
    c: C
}}
fn bump(r: &mut C) i64 {{
    r.inc()
    return r.get()
}}
fn main() i64 {{
    let mut a = C(5i64)
    let r: &mut C = &mut a
    r.inc()
    if r.get() != 6i64 {{ return 1i64 }}
    let x: i64 = r.get()
    if x != 6i64 {{ return 2i64 }}
    if a.n != 6i64 {{ return 3i64 }}
    let mut b = C(7i64)
    if (&mut b).get() != 7i64 {{ return 4i64 }}
    let mut w = W(C(3i64))
    let rw: &mut C = &mut w.c
    rw.inc()
    if rw.get() != 4i64 {{ return 5i64 }}
    if (&mut w.c).get() != 4i64 {{ return 6i64 }}
    let mut d = C(0i64)
    if d.inc_get() != 1i64 {{ return 7i64 }}
    if d.inc_get() != 2i64 {{ return 8i64 }}
    if d.n != 2i64 {{ return 9i64 }}
    let mut e = C(9i64)
    let re: &mut C = &mut e
    if re.byval() != 9i64 {{ return 10i64 }}
    if bump(&mut a) != 7i64 {{ return 11i64 }}
    if a.n != 7i64 {{ return 12i64 }}
    let mut f = C(0i64)
    let rf: &mut C = &mut f
    rf.inc()
    rf.inc()
    if rf.get() != 2i64 {{ return 13i64 }}
    return 0i64
}}
"#,
        HDR = HDR
    );
    let src = source("mpos", "method_recv_pos.man", &text);
    let (c, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--check 应通过：{out}{err}");
    let (c, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--run 应 exit 0：{out}{err}");
    let (c, mir, err) = run_in(&home, &["--emit-mir", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--emit-mir 应通过：{err}");
    assert!(
        mir.contains("= ref _2.*"),
        "`r.get()`（`r: &mut C` 调 `&self`）应重借用 `&*r`（MIR `ref _2.*`），不能是 `ref _2`：\n{mir}"
    );
    assert!(
        !mir.contains("= ref _2\n"),
        "不能再把参考变量本身取地址（`ref _2` 当 `&C`）——静默错值回归：\n{mir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// R13 边界/负例：① `&T` 调 `&mut self` → `E-TYPE-MISMATCH`「不能通过 `&T` 调用」；
/// ② owned 值（含 String）经 `&mut`/`&` 调按值 `self` 方法 → `E-MOVE-OUT-OF-REF`（`*r` 不拥有值）；
/// ③ 嵌套 `&mut &C` 调 `&mut self` → `E-TYPE-MISMATCH`「不能通过 `&T` 调用」（B5-R2：共享层在引用链内也拒绝）；
/// ④ `mutate(q)`（`&C` 实参给 `&mut C` 形参）→ `E-TYPE-MISMATCH`（反向不隐式；B5-R3 起 `&mut T`→`&T` 实参允许）；
/// ⑤ `let m: &mut C = q`（`&C` 初始化 `&mut C`）→ `E-TYPE-MISMATCH`（反向不隐式；B5-R4 起 `let` 位置允许 `&mut T`→`&T`）。
#[test]
#[allow(clippy::vec_init_then_push)]
fn method_receiver_boundaries() {
    prepare("mneg");
    let home = target_home("mneg");
    let hdr = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let mut cases: Vec<(&str, String, &str, &str)> = Vec::new();
    cases.push((
        "m1_shared_to_mut.man",
        "struct C {\n    n: i64\n}\nimpl C {\n    fn inc(&mut self) {\n        self.n = self.n + 1i64\n    }\n}\nfn main() i64 {\n    let mut c = C(0i64)\n    let r: &C = &c\n    r.inc()\n    return 0i64\n}\n".to_string(),
        "E-TYPE-MISMATCH",
        "不能通过 `&T` 调用 `&mut self` 方法 `inc`",
    ));
    cases.push((
        "m2_owned_byval_mutref.man",
        "struct S {\n    s: String\n}\nimpl S {\n    fn byval(self) usize {\n        return string_len(self.s)\n    }\n}\nfn main() i64 {\n    let mut a = S(string_from(\"abc\"))\n    let r: &mut S = &mut a\n    let n: usize = r.byval()\n    return n as i64\n}\n".to_string(),
        "E-MOVE-OUT-OF-REF",
        "不能通过引用/解引用移出 owned 值",
    ));
    cases.push((
        "m3_owned_byval_ref.man",
        "struct S {\n    s: String\n}\nimpl S {\n    fn byval(self) usize {\n        return string_len(self.s)\n    }\n}\nfn main() i64 {\n    let a = S(string_from(\"abc\"))\n    let r: &S = &a\n    let n: usize = r.byval()\n    return n as i64\n}\n".to_string(),
        "E-MOVE-OUT-OF-REF",
        "不能通过引用/解引用移出 owned 值",
    ));
    cases.push((
        "m4_nested_shared_inner.man",
        "struct C {\n    n: i64\n}\nimpl C {\n    fn inc(&mut self) {\n        self.n = self.n + 1i64\n    }\n}\nfn main() i64 {\n    let mut c = C(5i64)\n    let mut q: &C = &c\n    let rq: &mut &C = &mut q\n    rq.inc()\n    return 0i64\n}\n".to_string(),
        "E-TYPE-MISMATCH",
        "不能通过 `&T` 调用 `&mut self` 方法 `inc`",
    ));
    cases.push((
        "m5_shared_arg_to_mut.man",
        "struct C {\n    n: i64\n}\nfn mutate(p: &mut C) {\n    p.n = p.n + 1i64\n}\nfn main() i64 {\n    let c = C(5i64)\n    let q: &C = &c\n    mutate(q)\n    return 0i64\n}\n".to_string(),
        "E-TYPE-MISMATCH",
        "实参需要 `&mut C`，却得到 `&C`",
    ));
    cases.push((
        "m6_shared_to_mut_let.man",
        "struct C {\n    n: i64\n}\nfn main() i64 {\n    let c = C(5i64)\n    let q: &C = &c\n    let m: &mut C = q\n    return 0i64\n}\n".to_string(),
        "E-TYPE-MISMATCH",
        "`m` 的初始值需要 `&mut C`，却得到 `&C`",
    ));
    for (name, body, code, needle) in cases {
        let src = source("mneg", name, &format!("{hdr}{body}"));
        let (c, _o, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含 `{code}`：{err}");
        assert!(err.contains(needle), "[{name}] 应含 `{needle}`：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B3-R20（GAP-03 P0 修复）：**按值 `self` 方法在 owned 值上的 move 语义**——`s.take()` 把接收者整体搬进被调
/// 函数（callee `self` 是 owned 参数、函数末 drop 一次）；调用方 lowering 标 moved → 不再二次 Drop（旧
/// `E-DOUBLE-DROP`）。覆盖：直接 owned 局部、`drop(self)` 方法体、owned 字段 `h.inner.take()`（之后 `h.k` 可读）、
/// 返回 owned 字段 `into_s(self) String`、`if c { r = s.take() }` 条件移动（flag：then 分支消费、else 分支
/// 作用域末 drop 一次）、数组元素 `a[0].take()`（动态/静态元素 flag）、Copy 结构体按值 `self` 可重复调用。
/// 断言：`--check` 0、`--run` exit 0（真跑：双 free 会崩）、MIR 里 callee `take` 仍 `drop(_0)`。
#[test]
fn by_value_self_moves_owned_receiver() {
    let home = target_home("byvalpos");
    std::fs::create_dir_all(dir("byvalpos")).expect("建目录");
    let src = source(
        "byvalpos",
        "byval_pos.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\nstruct S {\n    s: String\n}\nimpl S {\n    fn take(self) i64 {\n        return string_len(self.s) as i64\n    }\n    fn consume(self) i64 {\n        drop(self)\n        return 7i64\n    }\n    fn into_s(self) String {\n        return self.s\n    }\n}\nstruct H {\n    inner: S,\n    k: i64,\n}\nstruct C {\n    x: i64,\n}\nimpl C {\n    fn get(self) i64 {\n        return self.x\n    }\n}\nfn f(c: bool) i64 {\n    let s = S(string_from(\"ab\"))\n    if c {\n        return s.take()\n    }\n    return string_len(s.s) as i64\n}\nfn main() i64 {\n    let s = S(string_from(\"ab\"))\n    if s.take() != 2i64 {\n        return 1i64\n    }\n    let s2 = S(string_from(\"abc\"))\n    if s2.consume() != 7i64 {\n        return 2i64\n    }\n    let h = H(S(string_from(\"ab\")), 1i64)\n    if h.inner.take() != 2i64 {\n        return 3i64\n    }\n    if h.k != 1i64 {\n        return 4i64\n    }\n    let s3 = S(string_from(\"abcd\"))\n    let t: String = s3.into_s()\n    if string_len(t) != 4usize {\n        return 5i64\n    }\n    let mut a: [S; 2] = [S(string_from(\"ab\")), S(string_from(\"cd\"))]\n    if a[0].take() != 2i64 {\n        return 6i64\n    }\n    if string_len(a[1].s) != 2usize {\n        return 7i64\n    }\n    let c = C(5i64)\n    if c.get() + c.get() != 10i64 {\n        return 8i64\n    }\n    if f(true) != 2i64 {\n        return 9i64\n    }\n    if f(false) != 2i64 {\n        return 10i64\n    }\n    return 0i64\n}\n",
    );
    let (c, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--check 应通过：{out}{err}");
    let (c, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "--run 应 exit 0（按值 self 不得二次 drop/崩）：{out}{err}"
    );
    let (c, mir, err) = run_in(&home, &["--emit-mir", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--emit-mir 应通过：{err}");
    // callee `take` 的 owned `self` 参数在函数末 drop 一次（`drop(_0)`）——调用方不再 drop。
    // 方法在 MIR 里是 `fn inherent_S_take(...)`（impl 方法符号名）。
    let take_block = mir
        .split("fn inherent_S_take(")
        .nth(1)
        .unwrap_or_else(|| panic!("MIR 应有 `fn inherent_S_take(`：\n{mir}"));
    let take_end = take_block.find("\nfn ").unwrap_or(take_block.len());
    assert!(
        take_block[..take_end].contains("drop(_0)"),
        "callee `take(self)` 应在函数末 drop owned 参数 `_0`：\n{}",
        &take_block[..take_end]
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B3-R20（GAP-03 P0 修复）负例/边界：按值 `self` 的 move 规则——① 第二次 `s.take()` → `E-USE-AFTER-MOVE`；
/// ② `drop(s)` 后 `s.take()` → `E-USE-AFTER-MOVE`；③ `let r = &s; s.take()` → `E-BORROW-CONFLICT`（移动即写）；
/// ④ `(&s).take()`（共享引用上按值 self）→ `E-MOVE-OUT-OF-REF`；⑤ 未初始化 `let s: S; s.take()` → `E-UNINIT-USE`。
#[test]
fn by_value_self_move_rules() {
    prepare("byvalneg");
    let home = target_home("byvalneg");
    let hdr = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let base = "struct S {\n    s: String\n}\nimpl S {\n    fn take(self) i64 {\n        return string_len(self.s) as i64\n    }\n}\n";
    let cases: Vec<(&str, String, &str, &str)> = vec![
        (
            "n1_twice.man",
            format!("{hdr}{base}fn main() i64 {{\n    let s = S(string_from(\"ab\"))\n    let n: i64 = s.take()\n    let m: i64 = s.take()\n    return n + m\n}}\n"),
            "E-USE-AFTER-MOVE",
            "`s` 已 move/drop",
        ),
        (
            "n2_after_drop.man",
            format!("{hdr}{base}fn main() i64 {{\n    let s = S(string_from(\"ab\"))\n    drop(s)\n    return s.take()\n}}\n"),
            "E-USE-AFTER-MOVE",
            "`s` 已 move/drop",
        ),
        (
            "n3_borrow_conflict.man",
            format!("{hdr}{base}fn main() i64 {{\n    let s = S(string_from(\"ab\"))\n    let r = &s\n    let n: i64 = s.take()\n    return n + string_len(r.s) as i64\n}}\n"),
            "E-BORROW-CONFLICT",
            "无法移动 `s`",
        ),
        (
            "n4_shared_ref.man",
            format!("{hdr}{base}fn main() i64 {{\n    let s = S(string_from(\"ab\"))\n    return (&s).take()\n}}\n"),
            "E-MOVE-OUT-OF-REF",
            "不能通过引用/解引用移出 owned 值",
        ),
        (
            "n5_uninit.man",
            format!("{hdr}{base}fn main() i64 {{\n    let s: S\n    return s.take()\n}}\n"),
            "E-UNINIT-USE",
            "读取未初始化的局部 `s`",
        ),
    ];
    for (name, body, code, needle) in cases {
        let src = source("byvalneg", name, &body);
        let (c, _o, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含 `{code}`：{err}");
        assert!(err.contains(needle), "[{name}] 应含 `{needle}`：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B3-R21（GAP-03/GL-11c）：**`Box` 自动解引用方法调用**——`b.len2()`/`b.bump()`/`b.take()`（`b: Box<S>`）、
/// `Box<Box<S>>` 链同形、`(&b).len2()`、`(&mut b).bump()`、`Box<C>`（Copy）按值 `self`、trait impl 方法经
/// `Box<S>` 调用。断言：`--check` 0、`--run` 真跑 exit 0（内容搬出 + Box 外壳 free 不发生双 free/崩）；
/// MIR 出现 `= ref _N.*`（`&self`/`&mut self` 经 Box 解引用重借用）与嵌套 `.*.*`（Box 链）。
#[test]
fn box_receiver_method_calls() {
    let home = target_home("boxrecvpos");
    std::fs::create_dir_all(dir("boxrecvpos")).expect("建目录");
    let src = source(
        "boxrecvpos",
        "box_recv_pos.man",
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\ntrait Show {\n    fn show(&self) i64\n}\nstruct S {\n    s: String\n}\nimpl S {\n    fn len2(&self) i64 {\n        return string_len(self.s) as i64\n    }\n    fn bump(&mut self) {\n        self.s = string_from(\"xyz\")\n    }\n    fn take(self) i64 {\n        return string_len(self.s) as i64\n    }\n}\nimpl Show for S {\n    fn show(&self) i64 {\n        return string_len(self.s) as i64 + 100i64\n    }\n}\nstruct C {\n    x: i64\n}\nimpl C {\n    fn get(self) i64 {\n        return self.x\n    }\n}\nfn main() i64 {\n    let b: Box<S> = box_new(S(string_from(\"ab\")))\n    if b.len2() != 2i64 {\n        return 1i64\n    }\n    if b.show() != 102i64 {\n        return 2i64\n    }\n    let mut m: Box<S> = box_new(S(string_from(\"ab\")))\n    m.bump()\n    if m.len2() != 3i64 {\n        return 3i64\n    }\n    let t: Box<S> = box_new(S(string_from(\"abcd\")))\n    if t.take() != 4i64 {\n        return 4i64\n    }\n    let bb: Box<Box<S>> = box_new(box_new(S(string_from(\"abc\"))))\n    if bb.len2() != 3i64 {\n        return 5i64\n    }\n    let mut mb: Box<Box<S>> = box_new(box_new(S(string_from(\"ab\"))))\n    mb.bump()\n    if mb.len2() != 3i64 {\n        return 6i64\n    }\n    let tb: Box<Box<S>> = box_new(box_new(S(string_from(\"abcde\"))))\n    if tb.take() != 5i64 {\n        return 7i64\n    }\n    let rb: Box<S> = box_new(S(string_from(\"ab\")))\n    let r: &Box<S> = &rb\n    if r.len2() != 2i64 {\n        return 8i64\n    }\n    let mut qb: Box<S> = box_new(S(string_from(\"ab\")))\n    let rm: &mut Box<S> = &mut qb\n    rm.bump()\n    if rm.len2() != 3i64 {\n        return 9i64\n    }\n    let bx: Box<C> = box_new(C(5i64))\n    if bx.get() != 5i64 {\n        return 10i64\n    }\n    return 0i64\n}\n",
    );
    let (c, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--check 应通过：{out}{err}");
    let (c, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "--run 应 exit 0（Box 内容搬出/重借用不得双 free/垃圾值）：{out}{err}"
    );
    let (c, mir, err) = run_in(&home, &["--emit-mir", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "--emit-mir 应通过：{err}");
    assert!(
        mir.lines()
            .any(|l| l.contains("= ref ") && l.contains(".*")),
        "经 Box 的 `&self`/`&mut self` 调用应取 `ref _N.*`（解引用后重借用）：\n{mir}"
    );
    assert!(
        mir.contains(".*.*"),
        "`Box<Box<S>>` 链应出现两层解引用 `.*.*`：\n{mir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B3-R21（GAP-03/GL-11c）`Box` 自动解引用方法调用的规则/边界：
/// ① `b.bump()`（`&mut self`）但 `b` 非 `let mut` → `E-TYPE-MISMATCH`「要求接收者可写」；
/// ② `&Box<S>` 上调 `&mut self` → `E-TYPE-MISMATCH`「不能通过 `&T` 调用」；
/// ③ `r.take()`（`r: &mut Box<S>`，按值 owned）→ `E-MOVE-OUT-OF-REF`（不能搬出引用里的 Box 内容）；
/// ④ 嵌套 `&mut &mut C` 调不存在的方法 → `E-METHOD-NOT-FOUND`（B5-R2：嵌套链会逐层剥；正例见 `nested_ref_methods_auto_deref`）；
/// ⑤ `b.nope()` → `E-METHOD-NOT-FOUND`；⑥ `let r=&b; b.bump()` → `E-BORROW-CONFLICT`；
/// ⑦ 未初始化 `Box` 调方法 → `E-UNINIT-USE`；⑧ `b.take()` 后再 `b.len2()` → `E-USE-AFTER-MOVE`。
#[test]
fn box_receiver_method_boundaries() {
    prepare("boxrecvneg");
    let home = target_home("boxrecvneg");
    let hdr = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let head = "struct S {\n    s: String\n}\nimpl S {\n    fn len2(&self) i64 {\n        return string_len(self.s) as i64\n    }\n    fn bump(&mut self) {\n        self.s = string_from(\"xyz\")\n    }\n    fn take(self) i64 {\n        return string_len(self.s) as i64\n    }\n}\n";
    let cases: Vec<(&str, String, &str, &str)> = vec![
        (
            "b1_nonmut.man",
            format!("{hdr}{head}fn main() i64 {{\n    let b: Box<S> = box_new(S(string_from(\"ab\")))\n    b.bump()\n    return b.len2()\n}}\n"),
            "E-TYPE-MISMATCH",
            "要求接收者可写（`let mut`）",
        ),
        (
            "b2_shared_ref_bump.man",
            format!("{hdr}{head}fn main() i64 {{\n    let mut b: Box<S> = box_new(S(string_from(\"ab\")))\n    let r: &Box<S> = &b\n    r.bump()\n    return r.len2()\n}}\n"),
            "E-TYPE-MISMATCH",
            "不能通过 `&T` 调用 `&mut self` 方法 `bump`",
        ),
        (
            "b3_mutref_take.man",
            format!("{hdr}{head}fn main() i64 {{\n    let mut b: Box<S> = box_new(S(string_from(\"ab\")))\n    let r: &mut Box<S> = &mut b\n    return r.take()\n}}\n"),
            "E-MOVE-OUT-OF-REF",
            "不能通过引用/解引用移出 owned 值",
        ),
        (
            "b4_nested_mutref_nope.man",
            format!("{hdr}struct C {{\n    n: i64\n}}\nimpl C {{\n    fn get(&self) i64 {{\n        return self.n\n    }}\n}}\nfn main() i64 {{\n    let mut a = C(1i64)\n    let mut r: &mut C = &mut a\n    let rr: &mut &mut C = &mut r\n    return rr.nope()\n}}\n"),
            "E-METHOD-NOT-FOUND",
            "没有方法 `nope`",
        ),
        (
            "b5_no_method.man",
            format!("{hdr}{head}fn main() i64 {{\n    let b: Box<S> = box_new(S(string_from(\"ab\")))\n    return b.nope()\n}}\n"),
            "E-METHOD-NOT-FOUND",
            "没有方法 `nope`",
        ),
        (
            "b6_borrow_conflict.man",
            format!("{hdr}{head}fn main() i64 {{\n    let mut b: Box<S> = box_new(S(string_from(\"ab\")))\n    let r: &Box<S> = &b\n    b.bump()\n    return b.len2() + r.len2()\n}}\n"),
            "E-BORROW-CONFLICT",
            "冲突",
        ),
        (
            "b7_uninit.man",
            format!("{hdr}{head}fn main() i64 {{\n    let b: Box<S>\n    return b.len2()\n}}\n"),
            "E-UNINIT-USE",
            "不能调用未初始化的局部 `b` 的方法",
        ),
        (
            "b8_use_after_move.man",
            format!("{hdr}{head}fn main() i64 {{\n    let b: Box<S> = box_new(S(string_from(\"ab\")))\n    let n: i64 = b.take()\n    return n + b.len2()\n}}\n"),
            "E-USE-AFTER-MOVE",
            "`b` 已 move/drop",
        ),
    ];
    for (name, body, code, needle) in cases {
        let src = source("boxrecvneg", name, &body);
        let (c, _o, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含 `{code}`：{err}");
        assert!(err.contains(needle), "[{name}] 应含 `{needle}`：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B5-R2（GAP-03 P0）：**任意层 `Ref`/`Box` 接收者链自动解引用**——
/// ① `rr: &mut &mut C` 调 `&mut self`（`rr.bump()`；MIR 连续 Deref：`ref mut _n.*.*`）与 `&self`（`rr.get()`）；
/// ② `& &C` 调 `&self`；③ `&mut &mut Box<C>` 调 `&mut self` 再经 `rb.get()`；④ `&mut &C` 调 `&self` 允许
/// （`&mut &C` 调 `&mut self` → 边界测试拒绝）。
/// `--run` 期望 21 = nested_mut 7 + nested_shared 7 + nested_mut_box 3 + nested_mut_shared_get 4。
#[test]
fn nested_ref_methods_auto_deref() {
    prepare("mnested");
    let home = target_home("mnested");
    let text = format!(
        r#"{HDR}
struct C {{
    n: i64
}}
impl C {{
    fn get(&self) i64 {{
        return self.n
    }}
    fn bump(&mut self) {{
        self.n = self.n + 1i64
    }}
}}
fn nested_mut() i64 {{
    let mut c = C(5i64)
    let mut r: &mut C = &mut c
    let rr: &mut &mut C = &mut r
    rr.bump()
    rr.bump()
    return rr.get()
}}
fn nested_shared() i64 {{
    let c = C(7i64)
    let q: &C = &c
    let qq: & &C = &q
    return qq.get()
}}
fn nested_mut_box() i64 {{
    let mut b: Box<C> = box_new(C(2i64))
    let mut rb: &mut Box<C> = &mut b
    let rbb: &mut &mut Box<C> = &mut rb
    rbb.bump()
    return rb.get()
}}
fn nested_mut_shared_get() i64 {{
    let c = C(4i64)
    let mut q: &C = &c
    let rq: &mut &C = &mut q
    return rq.get()
}}
fn main() i64 {{
    return nested_mut() + nested_shared() + nested_mut_box() + nested_mut_shared_get()
}}
"#
    );
    let src = source("mnested", "nested_ref_methods.man", &text);
    let (c, o, e) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(21),
        "嵌套引用方法自动解引用应返回 21（7+7+3+4）：out={o} err={e}"
    );
    let (mc, mir, me) = run_in(&home, &["--emit-mir", src.to_str().expect("utf8")]);
    assert_eq!(mc, Some(0), "emit-mir 应成功：{me}");
    assert!(
        mir.contains(".*.*"),
        "嵌套 `&mut &mut C` 调 `bump()` 应经连续 Deref（`ref mut _n.*.*`）：\n{mir}"
    );
    assert!(
        mir.contains("ref mut "),
        "`rr.bump()` 应发 `ref mut`（重借用最内层 `&mut C`）：\n{mir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B5-R3（GAP-03 P0）：**`&mut T` 实参 → `&T` 形参共享重借用**（Rust 式；m5 旧边界补齐）——
/// ① 普通函数实参 `read(r)`、多实参 `read2(r, 1, r)`；② 方法实参 `C(2).take_shared(r)`；③ 关联函数实参
/// `C::sum(r, r)`；④ 闭包间接调用实参 `g(r)`；⑤ 临时 `&mut` 实参 `read(&mut c)`；⑥ 调用后 `r` 仍可用
/// （`r.bump(); r.get()`）；MIR 应出现共享重借用 `ref _n.*`（与 `r.get()` 同形）。`--run` 期望 51。
#[test]
fn mut_ref_arg_reborrows_as_shared() {
    prepare("mreborrow");
    let home = target_home("mreborrow");
    let text = format!(
        r#"{HDR}
struct C {{
    n: i64
}}
impl C {{
    fn get(&self) i64 {{
        return self.n
    }}
    fn take_shared(&self, p: &C) i64 {{
        return self.n + p.n
    }}
    fn bump(&mut self) {{
        self.n = self.n + 1i64
    }}
    fn sum(a: &C, b: &C) i64 {{
        return a.n + b.n
    }}
}}
fn read(p: &C) i64 {{
    return p.n
}}
fn read2(p: &C, k: i64, q: &C) i64 {{
    return p.n + k + q.n
}}
fn temp_case() i64 {{
    let mut c = C(4i64)
    return read(&mut c)
}}
fn read_closure() i64 {{
    let mut c = C(3i64)
    let mut r: &mut C = &mut c
    let g = |p: &C| -> i64 {{ return p.n + 1i64 }}
    let a = g(r)
    r.bump()
    return a + r.get()
}}
fn main() i64 {{
    let mut c = C(5i64)
    let mut r: &mut C = &mut c
    let a = read(r)
    let b = read2(r, 1i64, r)
    let d = C(2i64).take_shared(r)
    let f = C::sum(r, r)
    r.bump()
    let e = r.get()
    return a + b + d + f + e + temp_case() + read_closure()
}}
"#
    );
    let src = source("mreborrow", "mut_ref_arg.man", &text);
    let (c, o, e) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(51),
        "&mut 实参共享重借用应返回 51（5+11+7+10+6+4+8）：out={o} err={e}"
    );
    let (mc, mir, me) = run_in(&home, &["--emit-mir", src.to_str().expect("utf8")]);
    assert_eq!(mc, Some(0), "emit-mir 应成功：{me}");
    assert!(
        mir.contains("ref _") && mir.contains(".*"),
        "`&mut T` 实参→`&T` 应发共享重借用 `ref _n.*`（不能直接传 `&mut` 指针）：\n{mir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B5-R4（GAP-03 P0）：**`&mut T` → `&T` 共享重借用到 `let`/赋值/数组元素**——
/// ① `let q: &C = r`（`r: &mut C`），`read(q)` 后 `r.bump()` 仍可用（q 的共享借用随最后使用结束）；
/// ② 赋值 `q = r`（`q: &C`、`r: &mut C`）；③ 数组字面量 `[r, r]` → `[&C; 2]`；MIR 应出现 `ref _n.*`。
/// `--run` 期望 39 = let_case 13（6+7）+ assign_case 8 + array_case 18（9+9）。
#[test]
fn mut_ref_reborrows_at_let_and_assign() {
    prepare("mletassign");
    let home = target_home("mletassign");
    let text = format!(
        r#"{HDR}
struct C {{
    n: i64
}}
impl C {{
    fn get(&self) i64 {{
        return self.n
    }}
    fn bump(&mut self) {{
        self.n = self.n + 1i64
    }}
}}
fn read(p: &C) i64 {{
    return p.n
}}
fn let_case() i64 {{
    let mut c = C(6i64)
    let mut r: &mut C = &mut c
    let q: &C = r
    let a = read(q)
    r.bump()
    return a + r.get()
}}
fn assign_case() i64 {{
    let mut c1 = C(2i64)
    let mut c2 = C(8i64)
    let mut q: &C = &c1
    let mut r: &mut C = &mut c2
    q = r
    return read(q)
}}
fn array_case() i64 {{
    let mut c = C(9i64)
    let mut r: &mut C = &mut c
    let arr: [&C; 2] = [r, r]
    return read(arr[0]) + read(arr[1])
}}
fn main() i64 {{
    return let_case() + assign_case() + array_case()
}}
"#
    );
    let src = source("mletassign", "mut_ref_let_assign.man", &text);
    let (c, o, e) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(39),
        "let/赋值/数组元素共享重借用应返回 39（13+8+18）：out={o} err={e}"
    );
    let (mc, mir, me) = run_in(&home, &["--emit-mir", src.to_str().expect("utf8")]);
    assert_eq!(mc, Some(0), "emit-mir 应成功：{me}");
    assert!(
        mir.contains("ref _") && mir.contains(".*"),
        "`let q: &C = r`/`q = r`/`[r, r]` 应发共享重借用 `ref _n.*`：\n{mir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}
