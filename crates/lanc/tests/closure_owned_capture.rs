//! GAP-03 新一批 R5（2026-12-20）：闭包捕获 owned 值——move 进闭包 env + 闭包体只读 `&T` + env 析构。
//!
//! 语义（如实边界）：
//! - 捕获项 `T` 可复制（Copy）→ **创建时快照拷贝**（旧语义不变：改原变量后闭包仍看旧值）。
//! - 捕获项为 owned 可移动值（String/Vec/Box/HashMap/由可复制或可移动值组成的数组·元组·纯数据 struct·enum，
//!   不含 `Cap`/`Shared`/`CriticalSection`/`Mmio`）→ **move 进闭包 env**：源变量被移走（再用 → `E-USE-AFTER-MOVE`/`E-DOUBLE-DROP`），
//!   闭包体只见 **`&T`**（Fn 只读借用）：可 `*s` 读 Copy、`string_len(*s)`/`vec_len(*v)`、字段读 `h.k`、`&f as &dyn Fn`，
//!   **不能**在体内移走/返回/修改捕获值（`let t = *s` → `E-MOVE-OUT-OF-REF`；`return s` → `E-TYPE-MISMATCH`；
//!   `string_push_str(*s, ...)` → 需要可变地点）。
//! - 闭包类型：env 含 owned → 非 Copy、`needs_drop` = env.needs_drop；作用域末 `drop` → `@__man_drop_<closure>`
//!   只析构 env（code 是函数指针），env tuple → String/Vec/Box 等递归析构（一处 free，不双 free）。
//! - 调用：非 Copy 闭包且 callee 是地点（`f`/`h.f`）→ **借用**其 code/env（Fn 语义，可重复调用；不移动闭包）；
//!   非地点临时 → 落 `closure_tmp`（作用域末 Drop env）。`let g = f` 移动闭包（f 不可再用）；`drop(f)` 后 `f()` → `E-USE-AFTER-MOVE`。
//! - 仍缺（GAP-03 🟡）：FnMut/FnOnce（体内改/移走捕获）、`Box` 字段部分移动、按 arm 结束 Drop、下标移出/部分 move、
//!   `*r` 显式 replace/swap、线程/锁/SMP/litmus；闭包仍非 Send/Sync（保守）；`&closure as &dyn Fn` 仍要求 env 对齐 ≤ 指针宽。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir(tag: &str) -> PathBuf {
    std::env::temp_dir().join("lanc-closure-owned").join(tag)
}

fn prepare(tag: &str) -> PathBuf {
    let d = dir(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = dir(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-closure-owned-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

fn run_in(home: &std::path::Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(lanc())
        .args(args)
        .env("MAN_HOME", home)
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

/// 正向：String/struct/Vec 捕获（move 进 env、体只读 `&T`）、重复调用（Fn）、`&dyn Fn`、嵌套闭包、
/// 循环内重复调用；IR 证据：闭包/env/String drop glue（`@__man_drop_*`）+ `free`；MIR 证据：`ref ... .env` 借用 + `call closure(` + `drop(`。
#[test]
fn owned_closure_capture_moves_into_env_and_drops() {
    prepare("pos");
    let home = target_home("pos");
    let src = r#"struct H {
    s: String,
    k: i64
}

fn main() i64 {
    // 1) String 捕获：move 进 env；体只读 &String；可重复调用（Fn）
    let s: String = string_from("abcdef")
    let f = || -> usize { return string_len(*s) }
    let a: usize = f()
    let b: usize = f()
    if a != 6usize || b != 6usize { return 1i64 }
    // 2) 结构体捕获：体内读 Copy 字段（经 &H 自动解引用）
    let h: H = H(string_from("abc"), 7i64)
    let g = || -> i64 { return h.k }
    if g() != 7i64 { return 2i64 }
    // 3) Vec 捕获：vec_len(*v) 只读
    let mut v: Vec<String> = vec_new()
    vec_push(v, string_from("xy"))
    let vf = || -> usize { return vec_len(*v) }
    if vf() != 1usize { return 3i64 }
    // 4) owned 捕获闭包 → &dyn Fn（env 对齐 ≤ 指针宽）
    let d: &dyn Fn() -> usize = &f as &dyn Fn() -> usize
    let c: usize = d()
    if c != 6usize { return 4i64 }
    // 5) 嵌套：内层捕获外层闭包的 `&String` 捕获（引用是 Copy）——外层 env 拥有 String
    let t: String = string_from("hello")
    let outer = || -> usize {
        let inner = || -> usize { return string_len(*t) }
        return inner() + 1usize
    }
    if outer() != 6usize || outer() != 6usize { return 5i64 }
    // 6) 循环内重复调用（Fn；不逐次移动 env）
    let mut sum: usize = 0usize
    for _i in 0..3 {
        sum = sum + f()
    }
    if sum != 18usize { return 6i64 }
    return 0i64
}
"#;
    let p = source("pos", "owned_closure_ok.man", &format!("{HDR}{src}"));
    let ps = p.to_str().expect("utf8");
    let (c, out, err) = run_in(&home, &["--check", ps]);
    assert_eq!(c, Some(0), "owned 捕获闭包正向应通过检查：{out}{err}");
    let (c, out, err) = run_in(&home, &["--run", ps]);
    assert_eq!(c, Some(0), "owned 捕获闭包正向应运行返回 0：{out}{err}");

    // IR 证据：闭包/env/String drop glue + free（env 只析构一次）
    let (c, ir, err) = run_in(&home, &["--emit-ir", ps]);
    assert_eq!(c, Some(0), "emit-ir 应成功：{err}");
    for needle in [
        "define void @__man_drop_",
        "call void @__man_drop_",
        "call void @free",
    ] {
        assert!(
            ir.contains(needle),
            "IR 应含 `{needle}`（闭包 env 析构证据）"
        );
    }
    // MIR 证据：调用借用 `f.env`（ref）而非把 f 移到临时；有 drop(f)
    let (c, mir, err) = run_in(&home, &["--emit-mir", ps]);
    assert_eq!(c, Some(0), "emit-mir 应成功：{err}");
    assert!(
        mir.contains(".env") && mir.contains("= ref "),
        "MIR 应显示借用闭包 env（Fn 调用，不移动闭包）：{mir}"
    );
    assert!(mir.contains("call closure("), "MIR 应显示闭包调用：{mir}");
    assert!(mir.contains("drop("), "MIR 应显示闭包/值析构：{mir}");

    let _ = std::fs::remove_dir_all(&home);
}

/// 规则：移动/析构后不可再用；捕获源被移走（显式 drop 双删）；体内不能移走/返回/修改捕获；
/// 独占句柄（Shared/CriticalSection/非 Copy 闭包）仍 `E-CAP-COPY`；Copy 捕获快照/只读引用不变。
#[test]
fn owned_closure_capture_rules() {
    prepare("rules");
    let home = target_home("rules");
    let cases: Vec<(&str, &str, &str, &str)> = vec![
        (
            "move_then_use.man",
            r#"fn main() i64 {
    let s: String = string_from("abc")
    let f = || -> usize { return string_len(*s) }
    let g = f
    let a: usize = g()
    let b: usize = f()
    if a != 3usize || b != 3usize { return 1i64 }
    return 0i64
}
"#,
            "E-USE-AFTER-MOVE",
            "`f` 已 move/drop，不能再用",
        ),
        (
            "drop_then_call.man",
            r#"fn main() i64 {
    let s: String = string_from("abc")
    let f = || -> usize { return string_len(*s) }
    drop(f)
    let a: usize = f()
    if a != 3usize { return 1i64 }
    return 0i64
}
"#,
            "E-USE-AFTER-MOVE",
            "`f` 已 move/drop，不能再用",
        ),
        (
            "double_drop_source.man",
            r#"fn main() i64 {
    let s: String = string_from("abc")
    let f = || -> usize { return string_len(*s) }
    drop(s)
    return 0i64
}
"#,
            "E-DOUBLE-DROP",
            "`s` 被重复 drop/free",
        ),
        (
            "move_out_in_body.man",
            r#"fn main() i64 {
    let s: String = string_from("abc")
    let f = || -> usize {
        let t: String = *s
        return string_len(t)
    }
    let a: usize = f()
    if a != 3usize { return 1i64 }
    return 0i64
}
"#,
            "E-MOVE-OUT-OF-REF",
            "不能通过引用/解引用移出 owned 值",
        ),
        (
            "return_capture.man",
            r#"fn main() i64 {
    let s: String = string_from("abc")
    let f = || -> String { return s }
    return 0i64
}
"#,
            "E-TYPE-MISMATCH",
            "返回值需要 `String`，却得到 `&String`",
        ),
        (
            "mutate_capture.man",
            r#"fn main() i64 {
    let s: String = string_from("abc")
    let f = || -> usize {
        string_push_str(*s, "x")
        return string_len(*s)
    }
    return 0i64
}
"#,
            "E-TYPE-MISMATCH",
            "`string_push_str` 要修改字符串，第一参必须是可变地点",
        ),
        (
            "capture_shared.man",
            r#"fn main() i64 {
    let sh: Shared<i64> = shared_new(7i64)
    let f = || -> i64 {
        let _x = sh
        return 1i64
    }
    return 0i64
}
"#,
            "E-CAP-COPY",
            "闭包捕获项必须可复制，或可移动的 owned 值",
        ),
        (
            "capture_cs.man",
            r#"fn main() i64 {
    let cs: CriticalSection = critical_section_enter()
    let f = || -> i64 {
        let _x = cs
        return 1i64
    }
    return 0i64
}
"#,
            "E-CAP-COPY",
            "闭包捕获项必须可复制，或可移动的 owned 值",
        ),
        (
            "capture_noncopy_closure.man",
            r#"fn main() i64 {
    let s: String = string_from("abc")
    let f = || -> usize { return string_len(*s) }
    let g = || -> usize { return f() }
    return 0i64
}
"#,
            "E-CAP-COPY",
            "闭包捕获项必须可复制，或可移动的 owned 值",
        ),
    ];
    for (name, body, code, needle) in cases {
        let src = source("rules", name, &format!("{HDR}{body}"));
        let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(err.contains(code), "[{name}] 应为 {code}：{err}");
        assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
    }

    // 正向：Copy 捕获仍是创建时快照（改原变量后闭包看旧值）；Copy 引用捕获可 `*r` 读
    let ok = r#"fn main() i64 {
    let mut n: i64 = 1i64
    let f = |x: i64| -> i64 { return x + n }
    n = 100i64
    if f(1i64) != 2i64 { return 1i64 }
    let k: i64 = 9i64
    let r: &i64 = &k
    let g = || -> i64 {
        let x: i64 = *r
        return x
    }
    if g() != 9i64 { return 2i64 }
    return 0i64
}
"#;
    let src = source("rules", "copy_snapshot_ok.man", &format!("{HDR}{ok}"));
    let (c, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "Copy 捕获快照/Copy 引用捕获应仍可用：{out}{err}"
    );

    let _ = std::fs::remove_dir_all(&home);
}

/// R5 第二半：胖指针 `&dyn Fn`/`&dyn Trait` 的 data 借用绑定到胖指针持有者（NLL：活到其最后一次使用）。
/// 修复：`let d = &x as &dyn Trait; drop(x); d.m()` / `let g = f; d()` 此前放行（悬垂 data 指针；
/// R5 owned env 闭包会是堆 UAF）。现在来源被 drop/move 且胖指针之后仍用 → `E-BORROW-CONFLICT`；
/// 胖指针最后一次使用之后 drop 来源仍允许（NLL）；临时调用/持有者先使用后 drop 仍允许。
#[test]
fn dyn_fat_pointer_keeps_source_borrowed() {
    prepare("dyn");
    let home = target_home("dyn");
    let trait_def = r#"trait Op {
    fn run(&self, x: i64) i64
}

struct S {
    s: String
}

impl Op for S {
    fn run(&self, x: i64) i64 {
        return string_len(self.s) as i64 + x
    }
}

"#;
    let cases: Vec<(&str, String, &str, &str)> = vec![
        (
            "dyn_fn_drop.man",
            r#"fn main() i64 {
    let s: String = string_from("abc")
    let f = || -> usize { return string_len(*s) }
    let d: &dyn Fn() -> usize = &f as &dyn Fn() -> usize
    drop(f)
    let a: usize = d()
    if a != 3usize { return 1i64 }
    return 0i64
}
"#
            .to_string(),
            "E-BORROW-CONFLICT",
            "无法析构 `f`：它正被 `&f` 借用",
        ),
        (
            "dyn_fn_move.man",
            r#"fn main() i64 {
    let s: String = string_from("abc")
    let f = || -> usize { return string_len(*s) }
    let d: &dyn Fn() -> usize = &f as &dyn Fn() -> usize
    let g = f
    let a: usize = d()
    if a != 3usize || g() != 3usize { return 1i64 }
    return 0i64
}
"#
            .to_string(),
            "E-BORROW-CONFLICT",
            "无法移动 `f`：它正被 `&f` 借用",
        ),
        (
            "dyn_trait_drop.man",
            format!(
                "{trait_def}fn main() i64 {{
    let c: S = S(string_from(\"abcd\"))
    let d: &dyn Op = &c as &dyn Op
    drop(c)
    if d.run(1) != 5i64 {{ return 1i64 }}
    return 0i64
}}
"
            ),
            "E-BORROW-CONFLICT",
            "无法析构 `c`：它正被 `&c` 借用",
        ),
        (
            "dyn_trait_move.man",
            format!(
                "{trait_def}fn main() i64 {{
    let c: S = S(string_from(\"abcd\"))
    let d: &dyn Op = &c as &dyn Op
    let g: S = c
    if d.run(1) != 5i64 {{ return 1i64 }}
    return 0i64
}}
"
            ),
            "E-BORROW-CONFLICT",
            "无法移动 `c`：它正被 `&c` 借用",
        ),
        (
            "dyn_holder_drop.man",
            format!(
                "{trait_def}struct Holder {{
    op: &dyn Op
}}

fn main() i64 {{
    let c: S = S(string_from(\"abcd\"))
    let h: Holder = Holder(&c as &dyn Op)
    drop(c)
    if h.op.run(5) != 9i64 {{ return 1i64 }}
    return 0i64
}}
"
            ),
            "E-BORROW-CONFLICT",
            "无法析构 `c`：它正被 `&c` 借用",
        ),
        (
            "dyn_enum_drop.man",
            format!(
                "{trait_def}enum E {{
    A(&dyn Op),
    B
}}

fn main() i64 {{
    let c: S = S(string_from(\"abcd\"))
    let e: E = E::A(&c as &dyn Op)
    drop(c)
    let r: i64 = match e {{
        E::A(op) => op.run(2),
        E::B => 0i64
    }}
    if r != 6i64 {{ return 1i64 }}
    return 0i64
}}
"
            ),
            "E-BORROW-CONFLICT",
            "无法析构 `c`：它正被 `&c` 借用",
        ),
        (
            "dyn_vec_drop.man",
            format!(
                "{trait_def}fn main() i64 {{
    let c: S = S(string_from(\"abcd\"))
    let mut v: Vec<&dyn Op> = vec_new()
    vec_push(v, &c as &dyn Op)
    drop(c)
    if v[0].run(1) != 5i64 {{ return 1i64 }}
    return 0i64
}}
"
            ),
            "E-BORROW-CONFLICT",
            "无法析构 `c`：它正被 `&c` 借用",
        ),
    ];
    for (name, body, code, needle) in cases {
        let src = source("dyn", name, &format!("{HDR}{body}"));
        let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(err.contains(code), "[{name}] 应为 {code}：{err}");
        assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
    }

    // 正向：NLL（胖指针最后一次使用之后 drop/move 来源）+ 临时调用 + Holder/Vec 先使用后 drop。
    let ok = format!(
        "{trait_def}struct Holder {{
    op: &dyn Op
}}

fn measure(x: &dyn Op) i64 {{
    return x.run(2)
}}

fn main() i64 {{
    let s: String = string_from(\"abc\")
    let f = || -> usize {{ return string_len(*s) }}
    let d: &dyn Fn() -> usize = &f as &dyn Fn() -> usize
    if d() != 3usize {{ return 1i64 }}
    drop(f)
    let c: S = S(string_from(\"abcd\"))
    let dc: &dyn Op = &c as &dyn Op
    if dc.run(1) != 5i64 {{ return 2i64 }}
    let h: Holder = Holder(&c as &dyn Op)
    if h.op.run(5) != 9i64 {{ return 3i64 }}
    let mut v: Vec<&dyn Op> = vec_new()
    vec_push(v, &c as &dyn Op)
    if v[0].run(1) != 5i64 {{ return 4i64 }}
    if measure(&c as &dyn Op) != 6i64 {{ return 5i64 }}
    drop(c)
    return 0i64
}}
"
    );
    let src = source("dyn", "dyn_nll_ok.man", &format!("{HDR}{ok}"));
    let (c, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "胖指针 NLL/临时调用/先使用后 drop 应允许：{out}{err}"
    );

    let _ = std::fs::remove_dir_all(&home);
}
