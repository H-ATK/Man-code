//! GL-04f（GAP-19 条件 ⑤）：《语法糖清单与去糖规则》的**去糖对照**测试。
//!
//! 每个糖与它对应的显式形态各写一份程序，运行结果（退出码）必须一致且等于期望值：
//! - `if let` ↔ `match` 表达式；
//! - `while let` ↔ `loop` + `let ... else { break }`；
//! - `let ... else` ↔ `match` 表达式；
//! - `for i in a..b` ↔ `while` + 下标自增；
//! - `for (a, b) in arr` 元组解构遍历 ↔ `while` + 下标 + 元组字段 `.0/.1`。
use std::path::{Path, PathBuf};
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-sugar-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-sugar-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

const HDR: &str = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";

fn run_prog(tag: &str, body: &str) -> (Option<i32>, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = target_home(tag);
    let out = Command::new(lanc())
        .args(["--run", p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc");
    (
        out.status.code(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// 一对（糖版, 显式版）程序运行结果一致且等于 `expected`。
fn pair(tag: &str, sugar: &str, manual: &str, expected: i32) {
    let (cs, os) = run_prog(&format!("{tag}_sugar"), sugar);
    let (cm, om) = run_prog(&format!("{tag}_manual"), manual);
    assert_eq!(
        cs,
        Some(expected),
        "[{tag}] 糖版退出码应为 {expected}：{os}"
    );
    assert_eq!(
        cm,
        Some(expected),
        "[{tag}] 显式版退出码应为 {expected}：{om}"
    );
    assert_eq!(cs, cm, "[{tag}] 去糖前后结果应一致");
}

/// `if let` ↔ `match` 表达式（Some 命中 / None 走 else）。
#[test]
fn if_let_matches_equivalent_match_expression() {
    let sugar_some = "fn main() i64 {\n    let o: Option<i64> = Option::Some(40i64)\n    if let Option::Some(x) = o {\n        return x + 2i64\n    } else {\n        return 0i64\n    }\n}\n";
    let manual_some = "fn main() i64 {\n    let o: Option<i64> = Option::Some(40i64)\n    let r: i64 = match o {\n        Option::Some(x) => x + 2i64,\n        Option::None => 0i64,\n    }\n    return r\n}\n";
    pair("iflet_some", sugar_some, manual_some, 42);

    let sugar_none = "fn main() i64 {\n    let o: Option<i64> = Option::None\n    if let Option::Some(x) = o {\n        return x\n    } else {\n        return 7i64\n    }\n}\n";
    let manual_none = "fn main() i64 {\n    let o: Option<i64> = Option::None\n    let r: i64 = match o {\n        Option::Some(x) => x,\n        Option::None => 7i64,\n    }\n    return r\n}\n";
    pair("iflet_none", sugar_none, manual_none, 7);
}

/// `let ... else` ↔ `match` 表达式。
#[test]
fn let_else_matches_equivalent_match_expression() {
    let sugar_some = "fn main() i64 {\n    let o: Option<i64> = Option::Some(40i64)\n    let Option::Some(x) = o else {\n        return 0i64\n    }\n    return x + 2i64\n}\n";
    let manual_some = "fn main() i64 {\n    let o: Option<i64> = Option::Some(40i64)\n    let r: i64 = match o {\n        Option::Some(x) => x + 2i64,\n        Option::None => 0i64,\n    }\n    return r\n}\n";
    pair("letelse_some", sugar_some, manual_some, 42);

    let sugar_none = "fn main() i64 {\n    let o: Option<i64> = Option::None\n    let Option::Some(x) = o else {\n        return 7i64\n    }\n    return x + 2i64\n}\n";
    let manual_none = "fn main() i64 {\n    let o: Option<i64> = Option::None\n    let r: i64 = match o {\n        Option::Some(x) => x + 2i64,\n        Option::None => 7i64,\n    }\n    return r\n}\n";
    pair("letelse_none", sugar_none, manual_none, 7);
}

/// `while let` ↔ `loop` + `let ... else { break }`（3+2+1+0=6）。
#[test]
fn while_let_matches_loop_with_let_else_break() {
    let sugar = "fn main() i64 {\n    let mut x: Option<i64> = Option::Some(3i64)\n    let mut sum: i64 = 0i64\n    while let Option::Some(v) = x {\n        sum = sum + v\n        if v > 0i64 {\n            x = Option::Some(v - 1i64)\n        } else {\n            x = Option::None\n        }\n    }\n    return sum\n}\n";
    let manual = "fn main() i64 {\n    let mut x: Option<i64> = Option::Some(3i64)\n    let mut sum: i64 = 0i64\n    loop {\n        let Option::Some(v) = x else { break }\n        sum = sum + v\n        if v > 0i64 {\n            x = Option::Some(v - 1i64)\n        } else {\n            x = Option::None\n        }\n    }\n    return sum\n}\n";
    pair("whilelet", sugar, manual, 6);
}

/// `for i in a..b` ↔ `while` + 下标自增（0..10 求和 = 45）。
#[test]
fn for_range_matches_while_index_loop() {
    let sugar = "fn main() i64 {\n    let mut s: i64 = 0i64\n    for i in 0i64..10i64 {\n        s = s + i\n    }\n    return s\n}\n";
    let manual = "fn main() i64 {\n    let mut s: i64 = 0i64\n    let mut i: i64 = 0i64\n    while i < 10i64 {\n        s = s + i\n        i = i + 1i64\n    }\n    return s\n}\n";
    pair("forrange", sugar, manual, 45);
}

/// `for (a, b) in arr` 元组解构遍历 ↔ `while` + 下标 + `.0/.1`（(1+2)+(3+4)+(5+6)=21）。
#[test]
fn for_tuple_destructuring_matches_index_loop() {
    let sugar = "fn main() i64 {\n    let arr: [(i64, i64); 3] = [(1i64, 2i64), (3i64, 4i64), (5i64, 6i64)]\n    let mut s: i64 = 0i64\n    for (a, b) in arr {\n        s += a + b\n    }\n    return s\n}\n";
    let manual = "fn main() i64 {\n    let arr: [(i64, i64); 3] = [(1i64, 2i64), (3i64, 4i64), (5i64, 6i64)]\n    let mut s: i64 = 0i64\n    let mut i: usize = 0usize\n    while i < 3usize {\n        let t: (i64, i64) = arr[i]\n        s += t.0 + t.1\n        i = i + 1usize\n    }\n    return s\n}\n";
    pair("fortuple", sugar, manual, 21);
}

/// 逐糖 **MIR/IR 级对照**（GAP-19 条件 ⑤ 验收的 IR 侧证据；5 对糖版/显式版）：
/// - 两版 `--emit-ir` 的 `main` 均**无隐藏函数调用/分配**（唯一允许：溢出检查内建 `@llvm.*with.overflow`
///   与 panic 陷阱 `@l.panic`）；
/// - `--emit-mir` 的 `main` 运行时操作计数（算术/位运算/溢出标志/tag/payload/panic）**糖版 == 显式版**；
/// - 比较/分支计数（`switch`/`eq`/`ne`/`lt`/`le`/`gt`/`ge`）**糖版 ≤ 显式版**（去糖不会引入更多比较/分支）；
/// - 糖版 MIR 直接是去糖后的原语（`tag`/`payload`/`switch`/`lt` 等），无糖节点残留。
/// 注：不比较 `storage_live/storage_dead/goto/ret/return/unreachable`（局部临时与返回块形状随写法不同）。
#[test]
fn desugar_ir_profile_has_no_hidden_calls_or_allocs() {
    let iflet_s = "fn main() i64 {\n    let o: Option<i64> = Option::Some(40i64)\n    if let Option::Some(x) = o {\n        return x + 2i64\n    } else {\n        return 0i64\n    }\n}\n";
    let iflet_m = "fn main() i64 {\n    let o: Option<i64> = Option::Some(40i64)\n    let r: i64 = match o {\n        Option::Some(x) => x + 2i64,\n        Option::None => 0i64,\n    }\n    return r\n}\n";
    let letelse_s = "fn main() i64 {\n    let o: Option<i64> = Option::Some(40i64)\n    let Option::Some(x) = o else {\n        return 0i64\n    }\n    return x + 2i64\n}\n";
    let letelse_m = "fn main() i64 {\n    let o: Option<i64> = Option::Some(40i64)\n    let r: i64 = match o {\n        Option::Some(x) => x + 2i64,\n        Option::None => 0i64,\n    }\n    return r\n}\n";
    let whilelet_s = "fn main() i64 {\n    let mut x: Option<i64> = Option::Some(3i64)\n    let mut sum: i64 = 0i64\n    while let Option::Some(v) = x {\n        sum = sum + v\n        if v > 0i64 {\n            x = Option::Some(v - 1i64)\n        } else {\n            x = Option::None\n        }\n    }\n    return sum\n}\n";
    let whilelet_m = "fn main() i64 {\n    let mut x: Option<i64> = Option::Some(3i64)\n    let mut sum: i64 = 0i64\n    loop {\n        let Option::Some(v) = x else { break }\n        sum = sum + v\n        if v > 0i64 {\n            x = Option::Some(v - 1i64)\n        } else {\n            x = Option::None\n        }\n    }\n    return sum\n}\n";
    let forrange_s = "fn main() i64 {\n    let mut s: i64 = 0i64\n    for i in 0i64..10i64 {\n        s = s + i\n    }\n    return s\n}\n";
    let forrange_m = "fn main() i64 {\n    let mut s: i64 = 0i64\n    let mut i: i64 = 0i64\n    while i < 10i64 {\n        s = s + i\n        i = i + 1i64\n    }\n    return s\n}\n";
    let fortuple_s = "fn main() i64 {\n    let arr: [(i64, i64); 3] = [(1i64, 2i64), (3i64, 4i64), (5i64, 6i64)]\n    let mut s: i64 = 0i64\n    for (a, b) in arr {\n        s += a + b\n    }\n    return s\n}\n";
    let fortuple_m = "fn main() i64 {\n    let arr: [(i64, i64); 3] = [(1i64, 2i64), (3i64, 4i64), (5i64, 6i64)]\n    let mut s: i64 = 0i64\n    let mut i: usize = 0usize\n    while i < 3usize {\n        let t: (i64, i64) = arr[i]\n        s += t.0 + t.1\n        i = i + 1usize\n    }\n    return s\n}\n";
    let pairs: &[(&str, &str, &str)] = &[
        ("ir_iflet", iflet_s, iflet_m),
        ("ir_letelse", letelse_s, letelse_m),
        ("ir_whilelet", whilelet_s, whilelet_m),
        ("ir_forrange", forrange_s, forrange_m),
        ("ir_fortuple", fortuple_s, fortuple_m),
    ];
    // 运行时操作：糖版必须与显式版完全一致（零额外算术/溢出检查/分支原语）。
    let work = [
        "add",
        "sub",
        "mul",
        "div",
        "rem",
        "and",
        "or",
        "xor",
        "shl",
        "shr",
        "not",
        "overflow_flag",
        "tag",
        "payload",
        "panic",
    ];
    // 比较/分支：糖版不得多于显式版（for 遍历把条件与边界检查合并时更少）。
    let cmp_branch = ["switch", "eq", "ne", "lt", "le", "gt", "ge"];
    for (tag, sugar, manual) in pairs {
        let sm = emit_text(&format!("{tag}_sm"), sugar, "--emit-mir");
        let mm = emit_text(&format!("{tag}_mm"), manual, "--emit-mir");
        let si = emit_text(&format!("{tag}_si"), sugar, "--emit-ir");
        let mi = emit_text(&format!("{tag}_mi"), manual, "--emit-ir");
        let sp = mir_ops(&main_mir_body(&sm));
        let mp = mir_ops(&main_mir_body(&mm));
        for op in work {
            let a = sp.get(op).copied().unwrap_or(0);
            let b = mp.get(op).copied().unwrap_or(0);
            assert_eq!(
                a, b,
                "[{tag}] 运行时操作 `{op}`：糖版应等于显式版（sugar={sp:?} manual={mp:?}）"
            );
        }
        for op in cmp_branch {
            let a = sp.get(op).copied().unwrap_or(0);
            let b = mp.get(op).copied().unwrap_or(0);
            assert!(
                a <= b,
                "[{tag}] 比较/分支 `{op}`：糖版不应多于显式版（sugar={sp:?} manual={mp:?}）"
            );
        }
        // 糖版 MIR 直接由去糖原语组成（无糖节点残留）。
        assert!(
            sp.get("switch").copied().unwrap_or(0) >= 1,
            "[{tag}] 糖版 MIR 应含去糖后的 switch 分支：{sp:?}"
        );
        for (label, ir) in [("sugar", &si), ("manual", &mi)] {
            let hidden = ir_hidden_calls(ir);
            assert!(
                hidden.is_empty(),
                "[{tag}] {label} 的 main 不应有隐藏函数调用/分配（仅允许 overflow 内建与 @l.panic）：{hidden:?}"
            );
        }
    }
    // 糖版 IR 的 main 中不得出现分配器/隐藏 helper 调用。
    for (tag, sugar, _) in pairs {
        let si = emit_text(&format!("{tag}_chk"), sugar, "--emit-ir");
        let body = ir_main_body(&si);
        for bad in [
            "@malloc",
            "@free",
            "@__man_alloc",
            "@__man_string_from",
            "@__man_vec_",
            "@__man_hashmap_",
        ] {
            assert!(
                !body.contains(bad),
                "[{tag}] 糖版 main 不应调用分配/隐藏 helper `{bad}`"
            );
        }
    }
}

fn emit_text(tag: &str, body: &str, flag: &str) -> String {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = target_home(tag);
    let out = Command::new(lanc())
        .args([flag, p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc");
    assert!(
        out.status.success(),
        "[{tag}] {flag} 失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).to_string()
}

fn main_mir_body(mir: &str) -> String {
    let start = mir.find("fn main() -> i64 {").expect("MIR 缺 main");
    let rest = &mir[start..];
    let end = rest.find("\n}\n").expect("MIR main 未闭合");
    rest[..end].to_string()
}

/// MIR main 的操作码计数（`name(` 形式 + 行首控制流关键字）。
fn mir_ops(body: &str) -> std::collections::BTreeMap<String, usize> {
    let mut m: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for line in body.lines() {
        let l = line.trim();
        if l.starts_with("let ") || l.starts_with("bb") {
            continue;
        }
        let b = l.as_bytes();
        let mut i = 0;
        while i < b.len() {
            if b[i] == b'(' {
                let mut j = i;
                while j > 0 && (b[j - 1].is_ascii_alphanumeric() || b[j - 1] == b'_') {
                    j -= 1;
                }
                if j < i && b[j].is_ascii_alphabetic() {
                    *m.entry(l[j..i].to_string()).or_insert(0) += 1;
                }
            }
            i += 1;
        }
        for kw in ["switch", "goto", "ret", "return", "unreachable"] {
            if l.starts_with(kw) {
                *m.entry(kw.to_string()).or_insert(0) += 1;
            }
        }
    }
    m
}

fn ir_main_body(ir: &str) -> String {
    let start = ir.find("define i64 @main() {").expect("IR 缺 main");
    let rest = &ir[start..];
    let end = rest.find("\n}\n").expect("IR main 未闭合");
    rest[..end].to_string()
}

/// IR main 中除溢出内建与 panic 陷阱之外的调用（应为空 = 无隐藏调用/分配）。
fn ir_hidden_calls(ir: &str) -> Vec<String> {
    ir_main_body(ir)
        .lines()
        .map(|l| l.trim())
        .filter(|l| l.starts_with("call "))
        .filter(|l| !l.contains("@llvm.") && !l.contains("@l.panic"))
        .map(|l| l.to_string())
        .collect()
}
