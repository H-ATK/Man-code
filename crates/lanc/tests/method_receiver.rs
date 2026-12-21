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
//! 未改：`&T` 调 `&mut self`（仍 `E-TYPE-MISMATCH`）、单层自动解引用（嵌套 `&mut &mut T` 仍 `E-METHOD-NOT-FOUND`）、
//! `&mut T` 实参→`&T` 形参不隐式强转（仍 `E-TYPE-MISMATCH`）；按值 `self` 方法在 owned 值上的 move 语义未改
//! （含 drop 字段的 `a.byval()` 仍旧 `E-DOUBLE-DROP`，属 GAP-03 泛型 move 余项；纯数据 `C` 正常）。
//! 配套（同轮）：`resolve.rs` 闭包内 `&mut self` 方法调用自动判写（见 `closure_owned_capture.rs`）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir(tag: &str) -> PathBuf {
    std::env::temp_dir().join("lanc-method-recv").join(tag)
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
/// ③ 嵌套 `&mut &mut C` 方法查找 → `E-METHOD-NOT-FOUND`（单层自动解引用未做）；
/// ④ `read(r)`（`&mut C` 实参给 `&C` 形参）→ `E-TYPE-MISMATCH`（不隐式强转，边界未改）。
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
        "m4_nested_mutref.man",
        "struct C {\n    n: i64\n}\nimpl C {\n    fn get(&self) i64 {\n        return self.n\n    }\n}\nfn main() i64 {\n    let mut c = C(5i64)\n    let mut r: &mut C = &mut c\n    let rr: &mut &mut C = &mut r\n    return rr.get()\n}\n".to_string(),
        "E-METHOD-NOT-FOUND",
        "没有方法 `get`",
    ));
    cases.push((
        "m5_mutref_arg_coerce.man",
        "struct C {\n    n: i64\n}\nimpl C {\n    fn get(&self) i64 {\n        return self.n\n    }\n}\nfn read(p: &C) i64 {\n    return p.n\n}\nfn main() i64 {\n    let mut c = C(5i64)\n    let r: &mut C = &mut c\n    return read(r)\n}\n".to_string(),
        "E-TYPE-MISMATCH",
        "实参需要 `&C`，却得到 `&mut C`",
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
