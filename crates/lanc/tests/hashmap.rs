//! GL-11c 主线 R36（2026-12-19）：`HashMap<i64, i64>` 第一刀。
//!
//! 交付：`HashMap<K, V>` 内建类型（`{ptr, len, cap}`，不可 Copy、拥有堆表、自动 Drop）；
//! 第一刀**仅 `HashMap<i64, i64>`**（检查器对非 i64 键/值报 `E-UNSUPPORTED`，不静默放宽）；
//! 内建：`hashmap_new` / `hashmap_insert`（覆盖已有键；可能增长/分配）/ `hashmap_get`
//! （缺键 = 有定义失败/panic）/ `hashmap_contains` / `hashmap_remove`（存在才删，返回 bool）/
//! `hashmap_len` / `hashmap_clear`（清空、保留表缓冲）。开放寻址线性探测（表项 24B：
//! key@0/value@8/state@16；负载 ≤3/4 时倍增；墓碑 + 首个墓碑复用）；`insert`/`remove`/`clear`
//! 要求接收者为可变地点（`let mut`）；`get`/`contains`/`len` 只读；`insert` 可能 malloc →
//! `#[no_alloc]`/ISR 视为分配（Drop 也 free → 同样拦截）；`get` 缺键走 `@l.panic`。
//!
//! **边界（如实）**：仅 i64 键/值；无迭代（keys/values/for）、无 Entry API、无 String 键、无
//! owned 值、无容量预分配/`with_capacity`、无 `HashMap` 字面量/常量；`vec_get` 对
//! `Vec<HashMap<..>>` 仍按「非 Copy 元素复制」拒绝（owned 元素取回用 `vec_pop` 等后续轮）；
//! 哈希/相等语义只对 i64；无 DoS 抗性承诺（固定混合函数，非加密）；不保证迭代顺序（本刀无迭代）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir(tag: &str) -> PathBuf {
    std::env::temp_dir()
        .join(format!("lanc-hashmap-{}", std::process::id()))
        .join(tag)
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
    let home = std::env::temp_dir().join(format!("lanc-hashmap-home-{tag}"));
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

const POS_HEADER: &str = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
"#;

const FAIL_HEADER: &str = r#"#[panic_handler]
fn on_panic() ! {
    exit(9i32)
    loop { }
}
extern "C" fn exit(code: i32)
"#;

/// 正向：空表 → insert/覆盖/contains/get/len/remove（缺失返回 false）/负数与大键/增长（200 键）/
/// clear/复插；结构体字段里的 HashMap；返回/按值传参/自动 Drop；共享借用期间只读。
#[test]
fn hashmap_operations_run_and_ir_evidence() {
    prepare("pos");
    let home = target_home("pos");
    let src = format!(
        "{POS_HEADER}
struct Holder {{
    m: HashMap<i64, i64>
}}

fn make() HashMap<i64, i64> {{
    let mut m: HashMap<i64, i64> = hashmap_new()
    hashmap_insert(m, 7i64, 70i64)
    return m
}}

fn take(m: HashMap<i64, i64>) i64 {{
    return hashmap_get(m, 7i64)
}}

fn main() i64 {{
    let mut m: HashMap<i64, i64> = hashmap_new()
    if hashmap_len(m) != 0usize {{ return 1i64 }}
    hashmap_insert(m, 1i64, 10i64)
    hashmap_insert(m, 2i64, 20i64)
    hashmap_insert(m, 1i64, 11i64)
    if hashmap_len(m) != 2usize {{ return 2i64 }}
    if !hashmap_contains(m, 1i64) {{ return 3i64 }}
    if hashmap_contains(m, 3i64) {{ return 4i64 }}
    if hashmap_get(m, 1i64) != 11i64 {{ return 5i64 }}
    if hashmap_get(m, 2i64) != 20i64 {{ return 6i64 }}
    if !hashmap_remove(m, 1i64) {{ return 7i64 }}
    if hashmap_remove(m, 1i64) {{ return 8i64 }}
    if hashmap_len(m) != 1usize {{ return 9i64 }}
    hashmap_insert(m, -5i64, -50i64)
    if hashmap_get(m, -5i64) != -50i64 {{ return 10i64 }}
    hashmap_insert(m, 1099511627776i64, 7i64)
    if hashmap_get(m, 1099511627776i64) != 7i64 {{ return 11i64 }}
    if hashmap_remove(m, -5i64) {{ }} else {{ return 23i64 }}
    if hashmap_remove(m, 1099511627776i64) {{ }} else {{ return 24i64 }}
    let mut i = 0i64
    while i < 200i64 {{
        hashmap_insert(m, i, i * 3i64 + 1i64)
        i = i + 1i64
    }}
    if hashmap_len(m) != 200usize {{ return 12i64 }}
    if hashmap_get(m, 0i64) != 1i64 {{ return 13i64 }}
    if hashmap_get(m, 2i64) != 7i64 {{ return 14i64 }}
    if hashmap_get(m, 199i64) != 598i64 {{ return 15i64 }}
    if hashmap_contains(m, 200i64) {{ return 16i64 }}
    hashmap_clear(m)
    if hashmap_len(m) != 0usize {{ return 17i64 }}
    if hashmap_contains(m, 0i64) {{ return 18i64 }}
    hashmap_insert(m, 5i64, 55i64)
    if hashmap_get(m, 5i64) != 55i64 {{ return 19i64 }}
    let mut h = Holder(hashmap_new())
    hashmap_insert(h.m, 9i64, 99i64)
    if hashmap_get(h.m, 9i64) != 99i64 {{ return 20i64 }}
    let m2 = make()
    if hashmap_get(m2, 7i64) != 70i64 {{ return 21i64 }}
    let m3 = make()
    if take(m3) != 70i64 {{ return 22i64 }}
    return 0i64
}}
"
    );
    let p = source("pos", "hashmap_ops.man", &src);
    let ps = p.to_str().expect("utf8");
    let (c, out, err) = run_in(&home, &["--check", ps]);
    assert_eq!(c, Some(0), "HashMap 正向应通过检查：{out}{err}");
    let (c, out, err) = run_in(&home, &["--run", ps]);
    assert_eq!(c, Some(0), "HashMap 正向应运行返回 0：{out}{err}");

    // IR 证据：hash 表 helper + malloc/free + 缺键 get panic 路径 + 自动 Drop（free 表）
    let (c, ir, err) = run_in(&home, &["--emit-ir", ps]);
    assert_eq!(c, Some(0), "emit-ir 应成功：{err}");
    for needle in [
        "@__man_hashmap_hash",
        "@__man_hashmap_find",
        "@__man_hashmap_grow",
        "@__man_hashmap_insert",
        "@__man_hashmap_get",
        "@__man_hashmap_contains",
        "@__man_hashmap_remove",
        "@__man_hashmap_len",
        "@__man_hashmap_clear",
        "call ptr @malloc",
        "call void @free",
        "call void @l.panic() noreturn",
        "call void @__man_hashmap_insert(ptr",
        "call void @__man_hashmap_clear(ptr",
    ] {
        assert!(
            ir.contains(needle),
            "IR 应含 `{needle}`（HashMap 运行时/分配/Drop 证据）"
        );
    }
    // MIR 证据：内建在 MIR 中可见（可审计/可读）
    let (c, mir, err) = run_in(&home, &["--emit-mir", ps]);
    assert_eq!(c, Some(0), "emit-mir 应成功：{err}");
    for needle in [
        "hashmap_new()",
        "hashmap_insert(",
        "hashmap_get(",
        "hashmap_contains(",
        "hashmap_remove(",
        "hashmap_len(",
        "hashmap_clear(",
    ] {
        assert!(mir.contains(needle), "MIR 应显示 `{needle}`：{mir}");
    }

    // 共享借用 `&m` 活跃期只读（len/contains）允许；显式 `drop(m)` 允许且不双 free
    let shared = format!(
        "{POS_HEADER}
fn main() i64 {{
    let mut m: HashMap<i64, i64> = hashmap_new()
    hashmap_insert(m, 1i64, 10i64)
    let r = &m
    let n = hashmap_len(m)
    let ok = hashmap_contains(m, 1i64)
    let b = r as *const HashMap<i64, i64> as usize
    if b == 0usize {{ return 1i64 }}
    if n != 1usize {{ return 2i64 }}
    if !ok {{ return 3i64 }}
    return 0i64
}}
"
    );
    let p = source("pos", "hashmap_shared_read.man", &shared);
    let (c, out, err) = run_in(&home, &["--run", p.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "共享借用期只读应允许：{out}{err}");

    let dropped = format!(
        "{POS_HEADER}
fn main() i64 {{
    let mut m: HashMap<i64, i64> = hashmap_new()
    hashmap_insert(m, 1i64, 10i64)
    drop(m)
    return 0i64
}}
"
    );
    let p = source("pos", "hashmap_drop.man", &dropped);
    let (c, out, err) = run_in(&home, &["--run", p.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "显式 drop(m) 应允许且不双 free：{out}{err}");

    let _ = std::fs::remove_dir_all(&home);
}

/// 有定义失败 + no_alloc：缺键 `hashmap_get`（含空表）→ panic handler exit 9；
/// `#[no_alloc]` 里 HashMap（insert 可能 malloc；Drop 会 free）→ `E-UNSUPPORTED`。
#[test]
fn hashmap_defined_failure_and_no_alloc() {
    prepare("fail");
    let home = target_home("fail");

    // 1. 缺键 get → panic（有定义失败）；2. 空表 get → panic
    let missing = format!(
        "{FAIL_HEADER}
fn main() i64 {{
    let mut m: HashMap<i64, i64> = hashmap_new()
    hashmap_insert(m, 1i64, 10i64)
    let v = hashmap_get(m, 2i64)
    return v
}}
"
    );
    let p = source("fail", "hashmap_get_missing.man", &missing);
    let (c, out, err) = run_in(&home, &["--run", p.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(9),
        "缺键 hashmap_get 应有定义失败（panic exit 9）：{out}{err}"
    );

    let empty = format!(
        "{FAIL_HEADER}
fn main() i64 {{
    let m: HashMap<i64, i64> = hashmap_new()
    return hashmap_get(m, 42i64)
}}
"
    );
    let p = source("fail", "hashmap_get_empty.man", &empty);
    let (c, out, err) = run_in(&home, &["--run", p.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(9),
        "空表 hashmap_get 应有定义失败（panic exit 9）：{out}{err}"
    );

    // 3. no_alloc：insert（可能 malloc）被拦截
    let na_insert = format!(
        "{POS_HEADER}#[no_alloc]
fn f() usize {{
    let mut m: HashMap<i64, i64> = hashmap_new()
    hashmap_insert(m, 1i64, 2i64)
    return hashmap_len(m)
}}
fn main() i64 {{
    let n = f()
    if n == 1usize {{ return 0i64 }}
    return 1i64
}}
"
    );
    let p = source("fail", "hashmap_no_alloc_insert.man", &na_insert);
    let (c, out, err) = run_in(&home, &["--check", p.to_str().expect("utf8")]);
    assert_eq!(c, Some(1), "no_alloc 里 hashmap_insert 应被拒：{out}{err}");
    assert!(
        err.contains("E-UNSUPPORTED") && err.contains("no_alloc"),
        "应为 no_alloc 分配拦截（E-UNSUPPORTED）：{err}"
    );

    // 4. no_alloc：仅 new + len 也不允许（HashMap 析构会 free 表 → 分配效果）
    let na_drop = format!(
        "{POS_HEADER}#[no_alloc]
fn f() usize {{
    let mut m: HashMap<i64, i64> = hashmap_new()
    return hashmap_len(m)
}}
fn main() i64 {{
    let n = f()
    if n == 0usize {{ return 0i64 }}
    return 1i64
}}
"
    );
    let p = source("fail", "hashmap_no_alloc_drop.man", &na_drop);
    let (c, out, err) = run_in(&home, &["--check", p.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(1),
        "no_alloc 里持有 HashMap（Drop free）应被拒：{out}{err}"
    );
    assert!(
        err.contains("E-UNSUPPORTED") && err.contains("no_alloc"),
        "应为 no_alloc 分配拦截（E-UNSUPPORTED）：{err}"
    );

    let _ = std::fs::remove_dir_all(&home);
}

/// 静态规则：可变地点要求（insert/remove/clear）、类型（仅 `HashMap<i64, i64>` / 键值 i64 /
/// 结果类型）、借用冲突、move（不可 Copy）、下标拒绝、无上下文推断；及 `&mut` 之外的只读正例。
#[test]
fn hashmap_static_rules_borrow_and_moves() {
    prepare("static");
    let home = target_home("static");
    let d = dir("static");
    let prelude = format!(
        "{POS_HEADER}fn main() i64 {{
    let mut m: HashMap<i64, i64> = hashmap_new()
"
    );
    let cases: Vec<(&str, String, &str, &str)> = vec![
        (
            "insert_nonmut.man",
            format!(
                "{POS_HEADER}fn main() i64 {{
    let m: HashMap<i64, i64> = hashmap_new()
    hashmap_insert(m, 1i64, 2i64)
    return 0i64
}}
"
            ),
            "E-TYPE-MISMATCH",
            "`hashmap_insert` 要修改 HashMap，第一参必须是可变地点",
        ),
        (
            "remove_nonmut.man",
            format!(
                "{POS_HEADER}fn main() i64 {{
    let m: HashMap<i64, i64> = hashmap_new()
    if hashmap_remove(m, 1i64) {{ }}
    return 0i64
}}
"
            ),
            "E-TYPE-MISMATCH",
            "`hashmap_remove` 要修改 HashMap",
        ),
        (
            "clear_nonmut.man",
            format!(
                "{POS_HEADER}fn main() i64 {{
    let m: HashMap<i64, i64> = hashmap_new()
    hashmap_clear(m)
    return 0i64
}}
"
            ),
            "E-TYPE-MISMATCH",
            "`hashmap_clear` 要修改 HashMap",
        ),
        (
            "string_key.man",
            format!(
                "{POS_HEADER}fn main() i64 {{
    let mut m: HashMap<String, i64> = hashmap_new()
    hashmap_insert(m, \"a\", 1i64)
    return 0i64
}}
"
            ),
            "E-UNSUPPORTED",
            "HashMap 第一刀只支持 `HashMap<i64, i64>`",
        ),
        (
            "string_value.man",
            format!(
                "{POS_HEADER}fn main() i64 {{
    let mut m: HashMap<i64, String> = hashmap_new()
    return 0i64
}}
"
            ),
            "E-UNSUPPORTED",
            "HashMap 第一刀只支持 `HashMap<i64, i64>`",
        ),
        (
            "no_context.man",
            format!(
                "{POS_HEADER}fn main() i64 {{
    let m = hashmap_new()
    return 0i64
}}
"
            ),
            "E-INFER-AMBIGUOUS",
            "无法推断 `HashMap` 的键/值类型",
        ),
        (
            "key_type.man",
            format!("{prelude}    hashmap_insert(m, 1i32, 2i64)\n    return 0i64\n}}\n"),
            "E-TYPE-MISMATCH",
            "hashmap_insert 的键需要 `i64`",
        ),
        (
            "value_type.man",
            format!("{prelude}    hashmap_insert(m, 1i64, 2i32)\n    return 0i64\n}}\n"),
            "E-TYPE-MISMATCH",
            "hashmap_insert 的值需要 `i64`",
        ),
        (
            "arity.man",
            format!("{prelude}    hashmap_insert(m, 1i64)\n    return 0i64\n}}\n"),
            "E-CALL-ARITY",
            "`hashmap_insert` 需要 3 个参数",
        ),
        (
            "type_arity.man",
            format!(
                "{POS_HEADER}fn main() i64 {{
    let mut m: HashMap<i64> = hashmap_new()
    return 0i64
}}
"
            ),
            "E-TYPE-MISMATCH",
            "`HashMap` 需要 2 个类型实参",
        ),
        (
            "get_result_type.man",
            format!(
                "{prelude}    let v: bool = hashmap_get(m, 1i64)\n    if v {{ return 1i64 }}\n    return 0i64\n}}\n"
            ),
            "E-TYPE-MISMATCH",
            "`hashmap_get` 的结果需要 `bool`",
        ),
        (
            "contains_result_type.man",
            format!(
                "{prelude}    let b: i64 = hashmap_contains(m, 1i64)\n    return b\n}}\n"
            ),
            "E-TYPE-MISMATCH",
            "`hashmap_contains` 的结果需要 `i64`",
        ),
        (
            "borrow_conflict.man",
            format!(
                "{prelude}    let r = &m\n    hashmap_insert(m, 1i64, 2i64)\n    let b = r as *const HashMap<i64, i64> as usize\n    if b != 0usize {{ }}\n    return 0i64\n}}\n"
            ),
            "E-BORROW-CONFLICT",
            "无法写入 `m`：它正被 `&m` 借用",
        ),
        (
            "use_after_move.man",
            format!(
                "{prelude}    let b = m\n    let n = hashmap_len(m)\n    if n != 0usize {{ }}\n    return 0i64\n}}\n"
            ),
            "E-USE-AFTER-MOVE",
            "`m` 已 move/drop，不能再用",
        ),
        (
            "array_move_twice.man",
            format!(
                "{prelude}    let arr = [m, m]\n    if hashmap_len(m) != 0usize {{ }}\n    return 0i64\n}}\n"
            ),
            "E-USE-AFTER-MOVE",
            "`m` 已 move/drop，不能再用",
        ),
        (
            "index_rejected.man",
            format!("{prelude}    if m[0] != 0i64 {{ }}\n    return 0i64\n}}\n"),
            "E-TYPE-MISMATCH",
            "只有数组、切片和 `Vec` 能下标访问",
        ),
    ];
    for (name, src, code, needle) in &cases {
        let p = source("static", name, src);
        let (c, out, err) = run_in(&home, &["--check", p.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(err.contains(code), "[{name}] 应为 {code}：{err}");
        assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
    }
    // 正例：只读操作不要求 let mut；shared 借用不冲突
    let readonly = format!(
        "{POS_HEADER}fn main() i64 {{
    let mut m: HashMap<i64, i64> = hashmap_new()
    hashmap_insert(m, 1i64, 2i64)
    let n = hashmap_len(m)
    if n != 1usize {{ return 1i64 }}
    if !hashmap_contains(m, 1i64) {{ return 2i64 }}
    if hashmap_get(m, 1i64) != 2i64 {{ return 3i64 }}
    return 0i64
}}
"
    );
    let p = d.join("readonly_ok.man");
    std::fs::write(&p, readonly).expect("写源码");
    let (c, out, err) = run_in(&home, &["--run", p.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "只读操作应可用：{out}{err}");

    let _ = std::fs::remove_dir_all(&home);
}

/// GL-11c 主线 R38（2026-12-19）：`HashMap` 第二刀——容量 API（`hashmap_with_capacity`/`hashmap_capacity`/
/// `hashmap_reserve`）+ 迭代式消费（`hashmap_keys`/`hashmap_values` → `Vec<i64>` 快照）。
/// 预分配/预留/快照可能 malloc（`#[no_alloc]`/ISR/CS 拦截）；`capacity` 只读不分配（no_alloc 可用）；
/// 快照返回 owned `Vec<i64>`（绑定 `let` 自动 Drop）；顺序未定义（查询序）；`reserve` 写接收者。
#[test]
fn hashmap_capacity_reserve_and_snapshots() {
    prepare("cap");
    let home = target_home("cap");
    let src = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}

#[no_alloc]
fn cap_noalloc(m: &HashMap<i64, i64>) usize {
    return hashmap_capacity(*m)
}

fn main() i64 {
    let mut m: HashMap<i64, i64> = hashmap_with_capacity(10usize)
    if hashmap_len(m) != 0usize { return 1i64 }
    if hashmap_capacity(m) < 10usize { return 2i64 }
    let mut i = 0i64
    while i < 10i64 {
        hashmap_insert(m, i, i * 2i64 + 1i64)
        i = i + 1i64
    }
    if hashmap_len(m) != 10usize { return 3i64 }
    hashmap_reserve(m, 100usize)
    if hashmap_capacity(m) < 110usize { return 4i64 }
    if hashmap_len(m) != 10usize { return 5i64 }
    i = 10i64
    while i < 110i64 {
        hashmap_insert(m, i, i * 2i64 + 1i64)
        i = i + 1i64
    }
    if hashmap_len(m) != 110usize { return 6i64 }
    let mut ks: Vec<i64> = hashmap_keys(m)
    let mut vs: Vec<i64> = hashmap_values(m)
    if vec_len(ks) != 110usize { return 7i64 }
    if vec_len(vs) != 110usize { return 8i64 }
    vec_sort(ks)
    vec_sort(vs)
    i = 0i64
    while i < 110i64 {
        let idx = i as usize
        if vec_get(ks, idx) != i { return 9i64 }
        if vec_get(vs, idx) != i * 2i64 + 1i64 { return 10i64 }
        i = i + 1i64
    }
    if hashmap_get(m, 0i64) != 1i64 { return 11i64 }
    if hashmap_len(m) != 110usize { return 12i64 }
    let mut e: HashMap<i64, i64> = hashmap_new()
    let ek: Vec<i64> = hashmap_keys(e)
    let ev: Vec<i64> = hashmap_values(e)
    if vec_len(ek) != 0usize || vec_len(ev) != 0usize { return 13i64 }
    if hashmap_capacity(e) != 0usize { return 14i64 }
    let mut z: HashMap<i64, i64> = hashmap_with_capacity(0usize)
    if hashmap_capacity(z) != 0usize { return 15i64 }
    if hashmap_len(z) != 0usize { return 16i64 }
    hashmap_clear(m)
    if hashmap_len(m) != 0usize { return 17i64 }
    if hashmap_capacity(m) < 110usize { return 18i64 }
    let ks2: Vec<i64> = hashmap_keys(m)
    if vec_len(ks2) != 0usize { return 19i64 }
    hashmap_insert(m, 7i64, 77i64)
    let vs2: Vec<i64> = hashmap_values(m)
    if vec_len(vs2) != 1usize { return 20i64 }
    if vec_get(vs2, 0usize) != 77i64 { return 21i64 }
    if cap_noalloc(&m) < 1usize { return 22i64 }
    return 0i64
}
"#;
    let p = source("cap", "hashmap_capacity.man", src);
    let ps = p.to_str().expect("utf8");
    let (c, out, err) = run_in(&home, &["--check", ps]);
    assert_eq!(c, Some(0), "HashMap 容量/快照正向应通过检查：{out}{err}");
    let (c, out, err) = run_in(&home, &["--run", ps]);
    assert_eq!(c, Some(0), "HashMap 容量/快照正向应运行返回 0：{out}{err}");

    let (c, ir, err) = run_in(&home, &["--emit-ir", ps]);
    assert_eq!(c, Some(0), "emit-ir 应成功：{err}");
    for needle in [
        "@__man_hashmap_with_capacity",
        "@__man_hashmap_reserve",
        "@__man_hashmap_capacity",
        "@__man_hashmap_snapshot",
        "call { ptr, i64, i64 } @__man_hashmap_with_capacity",
        "call { ptr, i64, i64 } @__man_hashmap_snapshot",
        "call void @__man_hashmap_reserve",
        "call i64 @__man_hashmap_capacity",
        "call ptr @malloc",
        "call void @free",
    ] {
        assert!(
            ir.contains(needle),
            "IR 应含 `{needle}`（R38 容量/快照证据）"
        );
    }
    let (c, mir, err) = run_in(&home, &["--emit-mir", ps]);
    assert_eq!(c, Some(0), "emit-mir 应成功：{err}");
    for needle in [
        "hashmap_with_capacity(",
        "hashmap_capacity(",
        "hashmap_reserve(",
        "hashmap_keys(",
        "hashmap_values(",
    ] {
        assert!(mir.contains(needle), "MIR 应显示 `{needle}`：{mir}");
    }

    // 负例：上下文/结果类型/参数类型/可变地点/借用冲突/接收者/结果类型/丢弃/no_alloc
    let header = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let cases: Vec<(&str, &str, &str, &str)> = vec![
        (
            "cap_with_capacity_no_ctx.man",
            "fn f() {\n    let m = hashmap_with_capacity(4usize)\n}\n",
            "E-INFER-AMBIGUOUS",
            "无法推断 `HashMap` 的键/值类型",
        ),
        (
            "cap_with_capacity_ret_ty.man",
            "fn f() {\n    let m: i64 = hashmap_with_capacity(4usize)\n}\n",
            "E-TYPE-MISMATCH",
            "`hashmap_with_capacity` 的结果必须是 `HashMap<i64, i64>`",
        ),
        (
            "cap_with_capacity_arg_ty.man",
            "fn f() {\n    let mut m: HashMap<i64, i64> = hashmap_with_capacity(4i32)\n    let n = hashmap_len(m)\n    if n != 0usize { }\n}\n",
            "E-TYPE-MISMATCH",
            "hashmap_with_capacity 的容量需要 `u64`",
        ),
        (
            "cap_reserve_nonmut.man",
            "fn f() {\n    let m: HashMap<i64, i64> = hashmap_with_capacity(4usize)\n    hashmap_reserve(m, 4usize)\n}\n",
            "E-TYPE-MISMATCH",
            "`hashmap_reserve` 要修改 HashMap，第一参必须是可变地点",
        ),
        (
            "cap_reserve_borrow.man",
            "fn f() {\n    let mut m: HashMap<i64, i64> = hashmap_with_capacity(4usize)\n    let r = &m\n    hashmap_reserve(m, 4usize)\n    let b = r as *const HashMap<i64, i64> as usize\n    if b != 0usize { }\n}\n",
            "E-BORROW-CONFLICT",
            "无法写入 `m`：它正被 `&m` 借用",
        ),
        (
            "cap_keys_recv.man",
            "fn f() {\n    let ks: Vec<i64> = hashmap_keys(1i64)\n}\n",
            "E-TYPE-MISMATCH",
            "`hashmap_keys` 的第一个参数必须是 `HashMap<i64, i64>`",
        ),
        (
            "cap_keys_ret_ty.man",
            "fn f() {\n    let mut m: HashMap<i64, i64> = hashmap_with_capacity(4usize)\n    let x: i64 = hashmap_keys(m)\n}\n",
            "E-TYPE-MISMATCH",
            "`hashmap_keys` 的结果需要 `i64`",
        ),
        (
            "cap_keys_discard.man",
            "fn f() {\n    let mut m: HashMap<i64, i64> = hashmap_with_capacity(4usize)\n    hashmap_keys(m)\n    let x = 1i64\n    if x == 1i64 { }\n}\n",
            "E-UNUSED-RESULT",
            "结果被丢弃",
        ),
        (
            "cap_reserve_arity.man",
            "fn f() {\n    let mut m: HashMap<i64, i64> = hashmap_with_capacity(4usize)\n    hashmap_reserve(m)\n}\n",
            "E-CALL-ARITY",
            "`hashmap_reserve` 需要 2 个参数",
        ),
        (
            "cap_noalloc_keys.man",
            "#[no_alloc]\nfn f(m: &HashMap<i64, i64>) usize {\n    let ks: Vec<i64> = hashmap_keys(*m)\n    return vec_len(ks)\n}\n",
            "E-UNSUPPORTED",
            "no_alloc",
        ),
        (
            "cap_noalloc_reserve.man",
            "#[no_alloc]\nfn f(m: &mut HashMap<i64, i64>) usize {\n    hashmap_reserve(*m, 4usize)\n    return hashmap_capacity(*m)\n}\n",
            "E-UNSUPPORTED",
            "no_alloc",
        ),
    ];
    for (name, body, code, needle) in &cases {
        let p = source("cap", name, &format!("{header}{body}"));
        let (c, out, err) = run_in(&home, &["--check", p.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应被拒绝：{out}{err}");
        assert!(err.contains(code), "[{name}] 应为 {code}：{err}");
        assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
    }

    // 正例：共享借用 `&m` 活跃期 capacity/keys/values 只读；`#[no_alloc]` 里 capacity 允许（不分配）
    let shared = format!(
        "{POS_HEADER}
fn main() i64 {{
    let mut m: HashMap<i64, i64> = hashmap_with_capacity(4usize)
    hashmap_insert(m, 1i64, 2i64)
    let r = &m
    let ks: Vec<i64> = hashmap_keys(m)
    let vs: Vec<i64> = hashmap_values(m)
    let c = hashmap_capacity(m)
    let b = r as *const HashMap<i64, i64> as usize
    if b == 0usize {{ return 1i64 }}
    if vec_len(ks) != 1usize {{ return 2i64 }}
    if vec_len(vs) != 1usize {{ return 3i64 }}
    if c < 1usize {{ return 4i64 }}
    return 0i64
}}
"
    );
    let p = source("cap", "hashmap_shared_read.man", &shared);
    let (c, out, err) = run_in(&home, &["--run", p.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "共享借用期 capacity/keys/values 只读应允许：{out}{err}"
    );

    let na_cap = format!(
        "{POS_HEADER}#[no_alloc]
fn f(m: &HashMap<i64, i64>) usize {{
    return hashmap_capacity(*m)
}}
fn main() i64 {{
    let mut m: HashMap<i64, i64> = hashmap_with_capacity(4usize)
    let c = f(&m)
    if c >= 4usize {{ return 0i64 }}
    return 1i64
}}
"
    );
    let p = source("cap", "hashmap_noalloc_capacity.man", &na_cap);
    let (c, out, err) = run_in(&home, &["--run", p.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "no_alloc 里 hashmap_capacity 应允许（不分配）：{out}{err}"
    );

    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R2（GL-11c 第三刀）：`hashmap_get_or_insert`（Entry-lite）+ `hashmap_shrink_to_fit` +
/// `hashmap_try_reserve`——运行期语义（存在不覆盖/缺键插入；缩表后数据/遍历完整、空表缩到 cap=0；
/// try_reserve 正常 true 且容量到位、过大 false 不 panic 且表不变）与静态规则（`get_or_insert` 须 `let mut`；
/// `#[no_alloc]` 内 shrink/try_reserve 被拒）。
#[test]
fn hashmap_entry_lite_shrink_and_try_reserve() {
    prepare("third");
    let home = target_home("third");

    let ok_src = format!(
        "{POS_HEADER}fn main() i64 {{
    // 1) get_or_insert：缺键插入并返回 default；已存在返回旧值且不覆盖
    let mut m: HashMap<i64, i64> = hashmap_new()
    let a = hashmap_get_or_insert(m, 5i64, 50i64)
    if a != 50i64 {{ return 1i64 }}
    if hashmap_len(m) != 1usize {{ return 2i64 }}
    if hashmap_get(m, 5i64) != 50i64 {{ return 3i64 }}
    let b = hashmap_get_or_insert(m, 5i64, 999i64)
    if b != 50i64 {{ return 4i64 }}
    if hashmap_get(m, 5i64) != 50i64 {{ return 5i64 }}
    if hashmap_len(m) != 1usize {{ return 6i64 }}
    let c = hashmap_get_or_insert(m, 7i64, 70i64)
    if c != 70i64 {{ return 7i64 }}
    if hashmap_len(m) != 2usize {{ return 8i64 }}
    // 2) try_reserve：正常返回 true 且容量 >= len+additional；随后插入不丢数据
    let ok = hashmap_try_reserve(m, 100usize)
    if !ok {{ return 9i64 }}
    if hashmap_capacity(m) < 102usize {{ return 10i64 }}
    let mut i: i64 = 0i64
    while i < 100i64 {{
        hashmap_insert(m, i, i * 3i64 + 1i64)
        i = i + 1i64
    }}
    if hashmap_len(m) != 100usize {{ return 11i64 }}
    if hashmap_get(m, 5i64) != 16i64 {{ return 12i64 }}
    if hashmap_get(m, 7i64) != 22i64 {{ return 13i64 }}
    // try_reserve 过大：返回 false、不 panic、容量/长度/数据不变
    let cap_before = hashmap_capacity(m)
    let big = hashmap_try_reserve(m, 1152921504606846977usize)
    if big {{ return 14i64 }}
    if hashmap_capacity(m) != cap_before {{ return 15i64 }}
    if hashmap_len(m) != 100usize {{ return 16i64 }}
    if hashmap_get(m, 5i64) != 16i64 {{ return 17i64 }}
    // 3) shrink_to_fit：200 键删到 10 键 → 缩表（cap 明显变小、≥ 负载因子要求），数据完整；缩后还能再长
    let mut m2: HashMap<i64, i64> = hashmap_new()
    i = 0i64
    while i < 200i64 {{
        hashmap_insert(m2, i, i * 2i64)
        i = i + 1i64
    }}
    i = 0i64
    while i < 190i64 {{
        let rm = hashmap_remove(m2, i)
        if !rm {{ return 18i64 }}
        i = i + 1i64
    }}
    if hashmap_len(m2) != 10usize {{ return 19i64 }}
    let cap_big = hashmap_capacity(m2)
    hashmap_shrink_to_fit(m2)
    let cap_small = hashmap_capacity(m2)
    if cap_big <= cap_small {{ return 20i64 }}
    if cap_small < 10usize {{ return 21i64 }}
    if cap_small != 16usize {{ return 22i64 }}
    if hashmap_len(m2) != 10usize {{ return 23i64 }}
    i = 190i64
    while i < 200i64 {{
        if hashmap_get(m2, i) != i * 2i64 {{ return 24i64 }}
        i = i + 1i64
    }}
    i = 0i64
    while i < 100i64 {{
        hashmap_insert(m2, 1000i64 + i, i)
        i = i + 1i64
    }}
    if hashmap_len(m2) != 110usize {{ return 25i64 }}
    if hashmap_get(m2, 1099i64) != 99i64 {{ return 26i64 }}
    // 4) 空表 shrink：释放表 → cap=0、len=0；再插入正常
    let mut m3: HashMap<i64, i64> = hashmap_new()
    hashmap_insert(m3, 1i64, 10i64)
    hashmap_insert(m3, 2i64, 20i64)
    let r1 = hashmap_remove(m3, 1i64)
    let r2 = hashmap_remove(m3, 2i64)
    if !r1 || !r2 {{ return 27i64 }}
    if hashmap_capacity(m3) == 0usize {{ return 28i64 }}
    hashmap_shrink_to_fit(m3)
    if hashmap_capacity(m3) != 0usize {{ return 29i64 }}
    if hashmap_len(m3) != 0usize {{ return 30i64 }}
    hashmap_insert(m3, 9i64, 90i64)
    if hashmap_get(m3, 9i64) != 90i64 {{ return 31i64 }}
    if hashmap_len(m3) != 1usize {{ return 32i64 }}
    return 0i64
}}
"
    );
    let p = source("third", "hashmap_third.man", &ok_src);
    let (c, out, err) = run_in(&home, &["--run", p.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "get_or_insert/shrink_to_fit/try_reserve 运行期应全过：{out}{err}"
    );

    // 静态 1：`get_or_insert` 要修改 HashMap → 非 `let mut` 地点被拒（E-TYPE-MISMATCH）
    let immut = format!(
        "{POS_HEADER}fn main() i64 {{
    let m: HashMap<i64, i64> = hashmap_new()
    let v = hashmap_get_or_insert(m, 1i64, 2i64)
    return v
}}
"
    );
    let p = source("third", "hashmap_third_immut.man", &immut);
    let (c, out, err) = run_in(&home, &["--check", p.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(1),
        "非 let mut 的 hashmap_get_or_insert 应被拒：{out}{err}"
    );
    assert!(
        err.contains("E-TYPE-MISMATCH") && err.contains("要修改 HashMap"),
        "应为可变地点诊断（E-TYPE-MISMATCH）：{err}"
    );

    // 静态 2：`#[no_alloc]` 里 shrink_to_fit / try_reserve（可能分配）被拒（E-UNSUPPORTED + no_alloc）
    let na = format!(
        "{POS_HEADER}#[no_alloc]
fn f(m: &mut HashMap<i64, i64>) bool {{
    hashmap_shrink_to_fit(*m)
    return hashmap_try_reserve(*m, 1usize)
}}
fn main() i64 {{
    let mut m: HashMap<i64, i64> = hashmap_new()
    let b = f(&mut m)
    if b {{ return 0i64 }}
    return 1i64
}}
"
    );
    let p = source("third", "hashmap_third_noalloc.man", &na);
    let (c, out, err) = run_in(&home, &["--check", p.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(1),
        "no_alloc 里 shrink_to_fit/try_reserve 应被拒：{out}{err}"
    );
    assert!(
        err.contains("no_alloc") && err.contains("E-UNSUPPORTED"),
        "应为 no_alloc 分配拦截（E-UNSUPPORTED）：{err}"
    );

    let _ = std::fs::remove_dir_all(&home);
}
