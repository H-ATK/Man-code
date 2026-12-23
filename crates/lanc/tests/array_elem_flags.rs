//! B2-R11（GAP-03 字段级混合路径扩展）：**常量下标数组元素**的字段级运行时 drop 标志——
//! `if c { let x = p.arr[0] }` / `if c { let x = a[1] }` / 嵌套 `p.qs[0].s` 在 c=false 路径不再泄漏元素
//! （作用域末/覆盖旧值按 `<fflag:#根:名.#i>` 守卫析构该元素；c=true 由 x 接管、守卫跳过不双 free）；
//! 覆盖 `p.arr[0] = new` / `a[1] = new`、整数组 `p.arr`/`a` 条件 move、条件 move 后读**兄弟元素**（R12 元素级跟踪）均验证；
//! B2-R16 起：**根数组动态下标** `a[i]`（`i` 非字面量）也装元素级 `<fflag>`（`a: [T; N]` 根局部/参数）——
//! 动态 move 运行时清实际元素 flag、覆盖 `a[i] = new` 按 flag 守卫旧值并只置实际元素 flag；释放按元素守卫
//! （c=false 不再泄漏整数组、不双 free）；动态 move 后数组元素读/再次动态 move/整根 move 仍保守 `E-USE-AFTER-MOVE`。
//! B2-R17 起：**结构体字段数组** `p.a[i]`/`p.q.a[i]`（纯字段链）同样装元素级 `<fflag>`——动态 move/覆盖后
//! **兄弟字段**（`p.k`/`q.z`/`q.p.k`）仍可用；动态 move 后该数组元素读/整根 move/再次动态 move 仍 `E-USE-AFTER-MOVE`。
//! B2-R18 起：**Box 内数组** `p.arr[i]`（`arr: Box<[T;N]>`，基路径含 `*` 段：`["arr","*"]`）、Box 根数组 `b[i]`、
//! Box 根结构体字段 `b.a[i]`、`Box<Inner>` 字段数组 `p.inner.a[i]`、`Box<Box<[T;N]>>` 也装元素级 `<fflag>`——
//! 释放按元素守卫 + Box `Free`；兄弟字段/字段仍可用。
//! B2-R20 起：**静态常量下标链/嵌套数组（外层维静态）**动态下标 `p.qs[0].a[i]`（`["qs","#0","a"]`）、
//! `p.m[0][j]`/`a[0][j]`（`["m","#0"]`/`["#0"]`）、`p.arr[0][j]`（`["arr","*","#0"]`）也装元素级 `<fflag>`——
//! 动态 move 后**兄弟行/兄弟字段**（`p.qs[1].a[0]`/`p.qs[0].k`/`p.k`）仍可用；同元素/同子树读保守拒绝。
//! B2-R21 起：**动态外层/行/子数组/2D 动态单元**——`m[i]`/`p.qs[i]`/`p.qs[i].a`/`p.arr[i]`/`m[i][j]`/`p.qs[i].a[j]`/
//! `p.arr[i][j]` 也装叶子 `<fflag>`（形状：静态前缀 + 动态维 +（1D：尾静态/2D：间静态+第二动态维））——动态 move
//! 运行时清实际行/单元叶子；释放按叶子守卫（嵌套两维）；`m[i][j]=new`/`m[i]=row`/`p.qs[i]=A`/`p.qs[i].a=[..]`
//! 按 flag 守卫旧叶子并只置实际叶子；动态 move 后读任一行/列/单元/整数组保守 `E-USE-AFTER-MOVE`；兄弟字段
//! `p.k`/`p.qs[r].k` 仍可用。
//! B2-R23 起：**任意 ≥1 动态维 + 动态间/尾静态段**（`DynShape` 推广为 `prefix + (Dyn + mids[i])*`）——
//! 3D 动态单元 `m[i][j][k]`、2D 动态单元 + 尾字段 `p.a[i][j].s`、2D 动态单元整值 `p.a[i][j]`/`m[i][j]`、
//! 整行/整面 `p.a[i]`/`m[i]`、Box 3D `p.arr[i][j][k]`：动态 move 清实际命中的叶子、静态通配
//! `prefix + (#* + mids[i])*`（3D → `#* #* #*`；2D+尾字段 → `#* #* s`；整单元 → `#* #*`）；兄弟字段
//! `p.k`/`p.a[1][0].n` 允许；`m[i][j][k]` 后读任一行/面/单元保守 E-USE；动态单元整值 move 后读同单元字段
//! `p.a[1][0].n` 保守 E-USE。边界：显式 `*r` 基、动态维处非数组/Ref 值、值内含 Box/Ref（`owned_leaf_paths` 拒绝）、
//! 未初始化根、循环内动态 move、自赋值/互赋、同一动态地点二次动态 move（通配覆盖 → 保守 E-USE）。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-array-elem-flags-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-array-elem-flags-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-array-elem-flags-home-{tag}"));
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

fn prog(parts: &[&str], main_body: &str) -> String {
    format!(
        "{HDR}{}\nfn main() i64 {{\n{main_body}\n}}\n",
        parts.join("\n")
    )
}

/// 正例：结构体数组字段 `p.arr[0]`、根数组 `a[1]`、互斥两元素、嵌套 `p.qs[0].s`、第二元素、整数组字段/根条件 move、
/// 条件 move 后读兄弟元素；两路 `--run` exit 0 + MIR 元素守卫形状。
#[test]
fn const_index_conditional_element_move_uses_drop_flags() {
    prepare("pos");
    let home = target_home("pos");
    let text = prog(
        &[r#"struct P {
    arr: [String; 2],
    n: i64
}
struct Q {
    s: String,
    n: i64
}
struct W {
    qs: [Q; 2],
    k: String
}
fn field(c: bool) i64 {
    let p: P = P([string_from("aa"), string_from("bb")], 1i64)
    if c {
        let x: String = p.arr[0]
        if string_len(x) != 2usize { return 1i64 }
    }
    return p.n
}
fn root(c: bool) i64 {
    let a: [String; 3] = [string_from("aa"), string_from("bb"), string_from("cc")]
    if c {
        let x: String = a[1]
        if string_len(x) != 2usize { return 1i64 }
    }
    return 0i64
}
fn two(c: bool) i64 {
    let a: [String; 2] = [string_from("aa"), string_from("bb")]
    let mut k: i64 = 0i64
    if c {
        let x: String = a[0]
        k = string_len(x) as i64
    } else {
        let y: String = a[1]
        k = string_len(y) as i64
    }
    return k
}
fn nested(c: bool) i64 {
    let w: W = W([Q(string_from("aa"), 1i64), Q(string_from("bb"), 2i64)], string_from("cc"))
    if c {
        let x: String = w.qs[0].s
        if string_len(x) != 2usize { return 1i64 }
    }
    return w.qs[1].n
}
fn second(c: bool) i64 {
    let p: P = P([string_from("aa"), string_from("bb")], 1i64)
    if c {
        let x: String = p.arr[1]
        if string_len(x) != 2usize { return 1i64 }
    }
    return p.n
}
fn whole_field(c: bool) i64 {
    let p: P = P([string_from("aa"), string_from("bb")], 1i64)
    if c {
        let x: [String; 2] = p.arr
        if string_len(x[0]) != 2usize { return 1i64 }
    }
    return p.n
}
fn whole_root(c: bool) i64 {
    let a: [String; 2] = [string_from("aa"), string_from("bb")]
    if c {
        let x: [String; 2] = a
        if string_len(x[0]) != 2usize { return 1i64 }
    }
    return 0i64
}
fn sibling(c: bool) i64 {
    let a: [String; 2] = [string_from("aa"), string_from("bb")]
    if c {
        let x: String = a[0]
        if string_len(x) != 2usize { return 1i64 }
    }
    return string_len(a[1]) as i64
}
"#],
        r#"    if field(false) != 1i64 { return 1i64 }
    if field(true) != 1i64 { return 2i64 }
    if root(false) != 0i64 { return 3i64 }
    if root(true) != 0i64 { return 4i64 }
    if two(false) != 2i64 { return 5i64 }
    if two(true) != 2i64 { return 6i64 }
    if nested(false) != 2i64 { return 7i64 }
    if nested(true) != 2i64 { return 8i64 }
    if second(false) != 1i64 { return 9i64 }
    if second(true) != 1i64 { return 10i64 }
    if whole_field(false) != 1i64 { return 11i64 }
    if whole_field(true) != 1i64 { return 12i64 }
    if whole_root(false) != 0i64 { return 13i64 }
    if whole_root(true) != 0i64 { return 14i64 }
    if sibling(false) != 2i64 { return 15i64 }
    if sibling(true) != 2i64 { return 16i64 }
    return 0i64"#,
    );
    let src = source("pos", "array_elem_flags.man", &text);
    let (c, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        c,
        Some(0),
        "常量下标元素条件 move 应两路 exit 0：{out}{err}"
    );
    let (c2, mir, e2) = run_in(&home, &["--emit-mir", src.to_str().expect("utf8")]);
    assert_eq!(c2, Some(0), "应能 --emit-mir：{e2}");
    assert!(
        mir.matches(".arr[").count() >= 2 && mir.matches(".qs[").count() >= 1,
        "应有数组元素守卫/静态 drop（.arr[ / .qs[）：{mir}"
    );
    assert!(
        mir.matches("switch copy _").count() >= 12,
        "应有多个元素/整根守卫 switch：{mir}"
    );
    assert!(
        mir.matches("= const false").count() >= 4,
        "元素 move 应清对应 flag（= const false）：{mir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 续：覆盖 `p.arr[0] = new` / `a[1] = new` / 嵌套 `p.qs[0] = Q(..)` 按 flag 守卫旧元素（防双 free，随后置 true）；
/// 负例：条件 move 后读同元素 / 整数组移出后读元素 / 条件 move 后动态下标读 → `E-USE-AFTER-MOVE`；
/// 动态下标 move `a[i]`（R16 起走元素级 flag）两路 run 0、不双 free（泄漏已修，见下方 R16 测试）。
#[test]
fn const_index_conditional_move_overwrite_and_boundaries() {
    prepare("neg");
    let home = target_home("neg");
    let text = prog(
        &[r#"struct P {
    arr: [String; 2],
    n: i64
}
struct Q {
    s: String,
    n: i64
}
struct W {
    qs: [Q; 2],
    k: String
}
fn overwrite_field(c: bool) i64 {
    let mut p: P = P([string_from("aa"), string_from("bb")], 1i64)
    if c {
        let x: String = p.arr[0]
        if string_len(x) != 2usize { return 1i64 }
    }
    p.arr[0] = string_from("zzz")
    if string_len(p.arr[0]) != 3usize { return 2i64 }
    return string_len(p.arr[1]) as i64
}
fn overwrite_root(c: bool) i64 {
    let mut a: [String; 2] = [string_from("aa"), string_from("bb")]
    if c {
        let x: String = a[1]
        if string_len(x) != 2usize { return 1i64 }
    }
    a[1] = string_from("zzz")
    if string_len(a[1]) != 3usize { return 2i64 }
    return string_len(a[0]) as i64
}
fn nested_assign(c: bool) i64 {
    let mut w: W = W([Q(string_from("aa"), 1i64), Q(string_from("bb"), 2i64)], string_from("cc"))
    if c {
        let x: String = w.qs[0].s
        if string_len(x) != 2usize { return 1i64 }
    }
    w.qs[0] = Q(string_from("zzz"), 9i64)
    if string_len(w.qs[0].s) != 3usize { return 2i64 }
    return w.qs[1].n
}
"#],
        r#"    if overwrite_field(false) != 2i64 { return 1i64 }
    if overwrite_field(true) != 2i64 { return 2i64 }
    if overwrite_root(false) != 2i64 { return 3i64 }
    if overwrite_root(true) != 2i64 { return 4i64 }
    if nested_assign(false) != 2i64 { return 5i64 }
    if nested_assign(true) != 2i64 { return 6i64 }
    return 0i64"#,
    );
    let src = source("neg", "array_elem_overwrite.man", &text);
    let (c, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "元素覆盖旧值应两路 exit 0：{out}{err}");

    let cases = [
        (
            "use_same.man",
            r#"struct P { arr: [String; 2], n: i64 }
fn main() i64 {
    let p: P = P([string_from("aa"), string_from("bb")], 1i64)
    let c: bool = false
    if c { let x: String = p.arr[0] }
    return string_len(p.arr[0]) as i64
}
"#,
            "E-USE-AFTER-MOVE",
        ),
        (
            "use_whole.man",
            r#"fn main() i64 {
    let a: [String; 2] = [string_from("aa"), string_from("bb")]
    let c: bool = false
    if c { let x: [String; 2] = a }
    return string_len(a[1]) as i64
}
"#,
            "E-USE-AFTER-MOVE",
        ),
        (
            "use_dynamic.man",
            r#"fn main() i64 {
    let a: [String; 2] = [string_from("aa"), string_from("bb")]
    let c: bool = false
    if c { let x: String = a[0] }
    let i: usize = 1usize
    return string_len(a[i]) as i64
}
"#,
            "E-USE-AFTER-MOVE",
        ),
    ];
    for (name, body, code) in cases {
        let s = source("neg", name, body);
        let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含诊断码 `{code}`：{err}");
    }

    // B2-R16：动态下标 move（`a[i]`，i 非字面量）改为元素级运行时 flag——两路 run 0、不双 free（c=false 不再
    // 泄漏整数组：作用域末按元素 flag 守卫析构）。详细 MIR/边界见下方 dynamic_index_* 测试。
    let dyn_prog = format!(
        "{HDR}fn run_dyn(c: bool, i: usize) i64 {{\n    let a: [String; 3] = [string_from(\"aa\"), string_from(\"bb\"), string_from(\"cc\")]\n    if c {{\n        let x: String = a[i]\n        if string_len(x) != 2usize {{ return 1i64 }}\n    }}\n    return 0i64\n}}\nfn main() i64 {{\n    if run_dyn(false, 0usize) != 0i64 {{ return 1i64 }}\n    if run_dyn(true, 1usize) != 0i64 {{ return 2i64 }}\n    return 0i64\n}}\n"
    );
    let dsrc = source("neg", "dynamic_boundary.man", &dyn_prog);
    let (dc, dout, derr) = run_in(&home, &["--run", dsrc.to_str().expect("utf8")]);
    assert_eq!(
        dc,
        Some(0),
        "动态下标 move 边界应两路 run 0（旧保守路径；不双 free）：{dout}{derr}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

fn run_ok(home: &std::path::Path, tag: &str, name: &str, text: &str) {
    let src = source(tag, name, text);
    let (c, out, err) = run_in(home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "[{name}] --run 应 exit 0：{out}{err}");
}

fn emit_mir(home: &std::path::Path, tag: &str, name: &str, text: &str) -> String {
    let src = source(tag, name, text);
    let (c, mir, err) = run_in(home, &["--emit-mir", src.to_str().expect("utf8")]);
    assert_eq!(c, Some(0), "[{name}] --emit-mir 应成功：{err}");
    mir
}

/// B2-R16（GAP-03 动态下标元素级）：**根数组**（`a: [T; N]`，T owned、N>0、已初始化）动态下标 `a[i]`——
/// 装全部元素 `<fflag:#root:name.#k>`（初值 true）；动态 move 运行时清实际元素 flag、静态记通配 `["#*"]`；
/// 释放按元素 flag 守卫（c=false 不泄漏整数组、c=true 由 x 接管、不双 free）；覆盖 `a[i]=new` 按 flag 守卫旧值
/// 并只置实际元素；`return a[i]`/用户函数实参 `take(a[i])`/参数数组动态 move；只读 `string_len(a[i])` 与
/// Copy 数组（`[i64;3]`）不受影响；动态读后 const move 仍正常。
#[test]
fn dynamic_index_element_moves_use_runtime_element_flags() {
    prepare("dyn");
    let home = target_home("dyn");
    let text = prog(
        &[r#"fn take(s: String) usize {
    return string_len(s)
}
fn pick(a: [String; 2], i: usize) String {
    return a[i]
}
fn first(a: [String; 2], i: usize) usize {
    let x: String = a[i]
    return string_len(x)
}
fn straight(i: usize) usize {
    let a: [String; 3] = [string_from("aa"), string_from("bb"), string_from("cc")]
    let x: String = a[i]
    return string_len(x)
}
fn cond(c: bool, i: usize) usize {
    let a: [String; 3] = [string_from("aa"), string_from("bb"), string_from("cc")]
    if c {
        let x: String = a[i]
        return string_len(x)
    }
    return 0usize
}
fn call_arg(i: usize) usize {
    let a: [String; 3] = [string_from("aa"), string_from("bb"), string_from("cc")]
    return take(a[i])
}
fn read_only(i: usize) usize {
    let a: [String; 2] = [string_from("aa"), string_from("bb")]
    return string_len(a[i])
}
fn read_then_const_move(i: usize) usize {
    let a: [String; 2] = [string_from("aa"), string_from("bb")]
    let n: usize = string_len(a[i])
    let x: String = a[0]
    if string_len(x) != 2usize { return 99usize }
    return n
}
fn copy_dyn(i: usize) i64 {
    let a: [i64; 3] = [11i64, 22i64, 33i64]
    let x: i64 = a[i]
    return x - 11i64
}
fn dyn_read_in_loop(i: usize) usize {
    let a: [String; 2] = [string_from("aa"), string_from("bb")]
    let mut n: usize = 0usize
    for k in 0..2 {
        n += string_len(a[i])
    }
    return n
}
"#],
        r#"    if straight(0usize) != 2usize { return 1i64 }
    if straight(1usize) != 2usize { return 2i64 }
    if straight(2usize) != 2usize { return 3i64 }
    if cond(false, 0usize) != 0usize { return 4i64 }
    if cond(true, 1usize) != 2usize { return 5i64 }
    if cond(true, 2usize) != 2usize { return 6i64 }
    let a2: [String; 2] = [string_from("aa"), string_from("bb")]
    let p: String = pick(a2, 1usize)
    if string_len(p) != 2usize { return 7i64 }
    let a3: [String; 2] = [string_from("aa"), string_from("bb")]
    if first(a3, 0usize) != 2usize { return 8i64 }
    if call_arg(1usize) != 2usize { return 9i64 }
    if read_only(0usize) != 2usize { return 10i64 }
    if read_only(1usize) != 2usize { return 11i64 }
    if read_then_const_move(1usize) != 2usize { return 12i64 }
    if copy_dyn(0usize) != 0i64 { return 13i64 }
    if copy_dyn(2usize) != 22i64 { return 14i64 }
    if dyn_read_in_loop(1usize) != 4usize { return 15i64 }
    return 0i64"#,
    );
    run_ok(&home, "dyn", "dyn_move_drop_flags.man", &text);
    let mir = emit_mir(&home, "dyn", "dyn_move_drop_flags.man", &text);
    assert!(
        mir.matches("= const false").count() >= 8,
        "动态 move 应运行时清实际元素 flag（= const false ≥8）：{mir}"
    );
    assert!(
        mir.matches("switch copy _").count() >= 30,
        "元素 flag 守卫/索引比较应有多处 switch：{mir}"
    );
    assert!(
        mir.matches("drop(_").count() >= 10,
        "应有元素守卫析构/局部 drop：{mir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R16 续：动态下标覆盖与边界——`a[i] = new`（含连续两次/条件内/动态 move 之后/同下标）按元素 flag 守卫
/// 旧值并只置实际元素 flag（两路 run 0、不双 free）；负例：动态 move 后读元素/再次动态 move/整根 move/循环内
/// 动态 move/自赋值 `a[i]=a[i]`/互赋 `a[j]=a[i]` → `E-USE-AFTER-MOVE`（保守）；字段数组 `p.a[i]` 自 R17 起支持
/// （见下方 field_array_* 测试；R16 时此处为整根保守负例，已转正）。
#[test]
fn dynamic_index_overwrite_and_boundaries() {
    prepare("dyn_neg");
    let home = target_home("dyn_neg");
    let text = prog(
        &[r#"fn dyn_assign(i: usize) usize {
    let mut a: [String; 2] = [string_from("aa"), string_from("bb")]
    a[i] = string_from("zzz")
    return string_len(a[0]) + string_len(a[1])
}
fn overwrite_twice(i: usize) usize {
    let mut a: [String; 2] = [string_from("aa"), string_from("bb")]
    a[i] = string_from("ccc")
    a[i] = string_from("dddd")
    return string_len(a[0]) + string_len(a[1])
}
fn assign_after_move(i: usize, j: usize) usize {
    let mut a: [String; 3] = [string_from("aa"), string_from("bb"), string_from("cc")]
    let x: String = a[i]
    a[j] = string_from("zzz")
    if string_len(x) != 2usize { return 99usize }
    return 0usize
}
fn cond_dyn_assign(c: bool, i: usize) usize {
    let mut a: [String; 2] = [string_from("aa"), string_from("bb")]
    if c {
        a[i] = string_from("zzz")
        if string_len(a[0]) + string_len(a[1]) != 5usize { return 99usize }
    }
    return 0usize
}
"#],
        r#"    if dyn_assign(0usize) != 5usize { return 1i64 }
    if dyn_assign(1usize) != 5usize { return 2i64 }
    if overwrite_twice(0usize) != 6usize { return 3i64 }
    if overwrite_twice(1usize) != 6usize { return 4i64 }
    if assign_after_move(0usize, 1usize) != 0usize { return 5i64 }
    if assign_after_move(1usize, 0usize) != 0usize { return 6i64 }
    if assign_after_move(2usize, 2usize) != 0usize { return 7i64 }
    if assign_after_move(0usize, 0usize) != 0usize { return 8i64 }
    if cond_dyn_assign(false, 0usize) != 0usize { return 9i64 }
    if cond_dyn_assign(true, 1usize) != 0usize { return 10i64 }
    return 0i64"#,
    );
    run_ok(&home, "dyn_neg", "dyn_overwrite.man", &text);
    let mir = emit_mir(&home, "dyn_neg", "dyn_overwrite.man", &text);
    assert!(
        mir.matches("= const true").count() >= 8,
        "动态赋值应运行时置实际元素 flag=true（= const true ≥8）：{mir}"
    );

    let hdr = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let cases = [
        (
            "n1_read_after_move.man",
            "fn main() i64 {\n    let a: [String; 2] = [string_from(\"aa\"), string_from(\"bb\")]\n    let i: usize = 0usize\n    let x: String = a[i]\n    let n: usize = string_len(a[0])\n    return 0i64\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n2_second_move.man",
            "fn main() i64 {\n    let a: [String; 3] = [string_from(\"aa\"), string_from(\"bb\"), string_from(\"cc\")]\n    let i: usize = 0usize\n    let j: usize = 1usize\n    let x: String = a[i]\n    let y: String = a[j]\n    return 0i64\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n3_whole_move.man",
            "fn main() i64 {\n    let a: [String; 2] = [string_from(\"aa\"), string_from(\"bb\")]\n    let i: usize = 0usize\n    let x: String = a[i]\n    let y: [String; 2] = a\n    return 0i64\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n4_loop_move.man",
            "fn main() i64 {\n    let a: [String; 3] = [string_from(\"aa\"), string_from(\"bb\"), string_from(\"cc\")]\n    let i: usize = 1usize\n    for k in 0..2 {\n        let x: String = a[i]\n    }\n    return 0i64\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n5_self_assign.man",
            "fn main() i64 {\n    let mut a: [String; 2] = [string_from(\"aa\"), string_from(\"bb\")]\n    let i: usize = 0usize\n    a[i] = a[i]\n    let n: usize = string_len(a[i])\n    return 0i64\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n6_cross_assign.man",
            "fn main() i64 {\n    let mut a: [String; 3] = [string_from(\"aa\"), string_from(\"bb\"), string_from(\"cc\")]\n    let i: usize = 0usize\n    let j: usize = 1usize\n    a[j] = a[i]\n    let n: usize = string_len(a[0])\n    return 0i64\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        // （R16 时「字段数组 `p.a[i]` → E-USE-AFTER-MOVE」的负例在 R17 转正：`p.k` 兄弟字段现可用，见 field_array_* 测试。）
    ];
    for (name, body, code) in cases {
        let s = source("dyn_neg", name, &format!("{hdr}{body}"));
        let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含诊断码 `{code}`：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R17（GAP-03 动态下标元素级扩展）：**结构体字段数组** `p.a[i]` / 嵌套 `q.p.a[i]` / 参数根 `p: P` 的字段数组——
/// 动态 move 运行时清 `["a","#k"]` 元素 flag + 静态通配 `["a","#*"]`；释放按元素守卫（其余元素照常析构）；
/// **兄弟字段 `p.k`/`q.z`/`q.p.k` 在动态 move 后仍可用**；`p.a[i] = new` 按 flag 守卫旧值并只置实际元素；整数组
/// `let y = p.a` 整根移走仍正常（兄弟字段可用）；两路 run 0；MIR 有元素 flag 链/守卫。
#[test]
fn field_array_dynamic_index_and_siblings() {
    prepare("field_dyn");
    let home = target_home("field_dyn");
    let text = prog(
        &[r#"struct P {
    a: [String; 2],
    k: i64
}
struct P3 {
    a: [String; 3],
    k: i64
}
struct Q {
    p: P,
    z: i64
}
fn move_sibling(p: P, i: usize) i64 {
    let x: String = p.a[i]
    if string_len(x) != 2usize { return 1i64 }
    return p.k
}
fn cond_sibling(c: bool, i: usize) i64 {
    let p: P = P([string_from("aa"), string_from("bb")], 9i64)
    if c {
        let x: String = p.a[i]
        if string_len(x) != 2usize { return 1i64 }
    }
    return p.k
}
fn assign_field(i: usize) i64 {
    let mut p: P = P([string_from("aa"), string_from("bb")], 9i64)
    p.a[i] = string_from("zzz")
    let n: usize = string_len(p.a[0]) + string_len(p.a[1])
    return n as i64 + p.k
}
fn assign_after_move(i: usize, j: usize) i64 {
    let mut p: P3 = P3([string_from("aa"), string_from("bb"), string_from("cc")], 9i64)
    let x: String = p.a[i]
    p.a[j] = string_from("zzz")
    if string_len(x) != 2usize { return 1i64 }
    return p.k
}
fn nested(i: usize) i64 {
    let q: Q = Q(P([string_from("aa"), string_from("bb")], 9i64), 4i64)
    let x: String = q.p.a[i]
    if string_len(x) != 2usize { return 1i64 }
    return q.z + q.p.k
}
fn whole_field_then_sibling() i64 {
    let p: P = P([string_from("aa"), string_from("bb")], 9i64)
    let y: [String; 2] = p.a
    if string_len(y[0]) != 2usize { return 1i64 }
    return p.k
}
"#],
        r#"    let p0: P = P([string_from("aa"), string_from("bb")], 9i64)
    if move_sibling(p0, 0usize) != 9i64 { return 1i64 }
    let p1: P = P([string_from("aa"), string_from("bb")], 9i64)
    if move_sibling(p1, 1usize) != 9i64 { return 2i64 }
    if cond_sibling(false, 0usize) != 9i64 { return 3i64 }
    if cond_sibling(true, 1usize) != 9i64 { return 4i64 }
    if cond_sibling(true, 0usize) != 9i64 { return 5i64 }
    if assign_field(0usize) != 14i64 { return 6i64 }
    if assign_field(1usize) != 14i64 { return 7i64 }
    if assign_after_move(0usize, 1usize) != 9i64 { return 8i64 }
    if assign_after_move(1usize, 0usize) != 9i64 { return 9i64 }
    if assign_after_move(2usize, 2usize) != 9i64 { return 10i64 }
    if assign_after_move(0usize, 0usize) != 9i64 { return 11i64 }
    if nested(0usize) != 13i64 { return 12i64 }
    if nested(1usize) != 13i64 { return 13i64 }
    if whole_field_then_sibling() != 9i64 { return 14i64 }
    return 0i64"#,
    );
    run_ok(&home, "field_dyn", "field_dyn_pos.man", &text);
    let mir = emit_mir(&home, "field_dyn", "field_dyn_pos.man", &text);
    assert!(
        mir.matches("= const false").count() >= 4,
        "字段数组动态 move 应运行时清实际元素 flag（= const false ≥4）：{mir}"
    );
    assert!(
        mir.matches("switch copy _").count() >= 20,
        "字段数组元素 flag 守卫/索引比较应有多处 switch：{mir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R17 续（边界/负例）：字段数组动态 move 后读同数组元素 / 整数组移出后读元素 / 整根 `p` 移出 / 再次动态 move /
/// 自赋值 `p.a[i]=p.a[i]` / 互赋 `p.a[j]=p.a[i]` 后读 → `E-USE-AFTER-MOVE`（保守；与根数组规则一致）。
/// 参数根 `fn first(p: P, i)` 的字段数组动态 move 亦覆盖（正例见上 `move_sibling`/`first` 类）。
#[test]
fn field_array_dynamic_index_boundaries() {
    prepare("field_dyn_neg");
    let home = target_home("field_dyn_neg");
    let hdr = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let cases = [
        (
            "n1_read_after_move.man",
            "struct P { a: [String; 2], k: i64 }\nfn main() i64 {\n    let p: P = P([string_from(\"aa\"), string_from(\"bb\")], 9i64)\n    let i: usize = 0usize\n    let x: String = p.a[i]\n    let n: usize = string_len(p.a[0])\n    return p.k\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n2_whole_field_after.man",
            "struct P { a: [String; 2], k: i64 }\nfn main() i64 {\n    let p: P = P([string_from(\"aa\"), string_from(\"bb\")], 9i64)\n    let i: usize = 0usize\n    let x: String = p.a[i]\n    let y: [String; 2] = p.a\n    return p.k\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n3_whole_root_after.man",
            "struct P { a: [String; 2], k: i64 }\nfn main() i64 {\n    let p: P = P([string_from(\"aa\"), string_from(\"bb\")], 9i64)\n    let i: usize = 0usize\n    let x: String = p.a[i]\n    let y: P = p\n    return 0i64\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n4_second_move.man",
            "struct P { a: [String; 3], k: i64 }\nfn main() i64 {\n    let p: P = P([string_from(\"aa\"), string_from(\"bb\"), string_from(\"cc\")], 9i64)\n    let i: usize = 0usize\n    let j: usize = 1usize\n    let x: String = p.a[i]\n    let y: String = p.a[j]\n    return p.k\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n5_self_assign.man",
            "struct P { a: [String; 2], k: i64 }\nfn main() i64 {\n    let mut p: P = P([string_from(\"aa\"), string_from(\"bb\")], 9i64)\n    let i: usize = 0usize\n    p.a[i] = p.a[i]\n    let n: usize = string_len(p.a[0])\n    return p.k\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n6_cross_assign.man",
            "struct P { a: [String; 3], k: i64 }\nfn main() i64 {\n    let mut p: P = P([string_from(\"aa\"), string_from(\"bb\"), string_from(\"cc\")], 9i64)\n    let i: usize = 0usize\n    let j: usize = 1usize\n    p.a[j] = p.a[i]\n    let n: usize = string_len(p.a[0])\n    return p.k\n}\n",
            "E-USE-AFTER-MOVE",
        ),
    ];
    for (name, body, code) in cases {
        let s = source("field_dyn_neg", name, &format!("{hdr}{body}"));
        let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含诊断码 `{code}`：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R18（GAP-03 动态下标元素级扩展）：**Box 内数组**动态下标——`p.arr[i]`（`arr: Box<[String;N]>`，基路径
/// `["arr","*"]`）、`Box<Box<[String;2]>>`（`["arr","*","*"]`）、Box 根数组 `b[i]`（`["*"]`）、Box 根结构体字段
/// `b.a[i]`（`["*","a"]`）、`Box<Inner>` 字段数组 `p.inner.a[i]`（`["inner","*","a"]`）：动态 move 运行时清
/// `["arr","*","#k"]` 元素 flag + 静态通配 `["arr","*","#*"]`；释放按元素守卫 + Box `Free`（不泄漏、不双 free）；
/// **兄弟字段/字段 `p.k`/`b.k`/`p.inner.z` 动态 move 后仍可用**；`p.arr[i] = new` 按 flag 守卫旧值并只置实际元素。
#[test]
fn box_array_dynamic_index_and_siblings() {
    prepare("box_dyn");
    let home = target_home("box_dyn");
    let text = prog(
        &[r#"struct P {
    arr: Box<[String; 2]>,
    k: i64
}
struct P3 {
    arr: Box<[String; 3]>,
    k: i64
}
struct P2 {
    arr: Box<Box<[String; 2]>>,
    k: i64
}
struct R {
    a: [String; 2],
    k: i64
}
struct Inner {
    a: [String; 2],
    z: i64
}
struct W {
    inner: Box<Inner>,
    k: i64
}
fn move_sibling(p: P, i: usize) i64 {
    let x: String = p.arr[i]
    if string_len(x) != 2usize { return 1i64 }
    return p.k
}
fn cond_sibling(c: bool, i: usize) i64 {
    let p: P = P(box_new([string_from("aa"), string_from("bb")]), 9i64)
    if c {
        let x: String = p.arr[i]
        if string_len(x) != 2usize { return 1i64 }
    }
    return p.k
}
fn assign_field(i: usize) i64 {
    let mut p: P = P(box_new([string_from("aa"), string_from("bb")]), 9i64)
    p.arr[i] = string_from("zzz")
    let n: usize = string_len(p.arr[0]) + string_len(p.arr[1])
    return n as i64 + p.k
}
fn assign_after_move(i: usize, j: usize) i64 {
    let mut p: P3 = P3(box_new([string_from("aa"), string_from("bb"), string_from("cc")]), 9i64)
    let x: String = p.arr[i]
    p.arr[j] = string_from("zzz")
    if string_len(x) != 2usize { return 1i64 }
    return p.k
}
fn deep(i: usize) i64 {
    let p: P2 = P2(box_new(box_new([string_from("aa"), string_from("bb")])), 9i64)
    let x: String = p.arr[i]
    if string_len(x) != 2usize { return 1i64 }
    return p.k
}
fn root_array(i: usize) i64 {
    let b: Box<[String; 2]> = box_new([string_from("aa"), string_from("bb")])
    let x: String = b[i]
    return string_len(x) as i64
}
fn root_struct(i: usize) i64 {
    let b: Box<R> = box_new(R([string_from("aa"), string_from("bb")], 9i64))
    let x: String = b.a[i]
    if string_len(x) != 2usize { return 1i64 }
    return b.k
}
fn inner_field(i: usize) i64 {
    let p: W = W(box_new(Inner([string_from("aa"), string_from("bb")], 4i64)), 9i64)
    let x: String = p.inner.a[i]
    if string_len(x) != 2usize { return 1i64 }
    return p.k + p.inner.z
}
"#],
        r#"    let p0: P = P(box_new([string_from("aa"), string_from("bb")]), 9i64)
    if move_sibling(p0, 0usize) != 9i64 { return 1i64 }
    let p1: P = P(box_new([string_from("aa"), string_from("bb")]), 9i64)
    if move_sibling(p1, 1usize) != 9i64 { return 2i64 }
    if cond_sibling(false, 0usize) != 9i64 { return 3i64 }
    if cond_sibling(true, 1usize) != 9i64 { return 4i64 }
    if cond_sibling(true, 0usize) != 9i64 { return 5i64 }
    if assign_field(0usize) != 14i64 { return 6i64 }
    if assign_field(1usize) != 14i64 { return 7i64 }
    if assign_after_move(0usize, 1usize) != 9i64 { return 8i64 }
    if assign_after_move(1usize, 0usize) != 9i64 { return 9i64 }
    if assign_after_move(2usize, 2usize) != 9i64 { return 10i64 }
    if assign_after_move(0usize, 0usize) != 9i64 { return 11i64 }
    if deep(0usize) != 9i64 { return 12i64 }
    if deep(1usize) != 9i64 { return 13i64 }
    if root_array(0usize) != 2i64 { return 14i64 }
    if root_array(1usize) != 2i64 { return 15i64 }
    if root_struct(0usize) != 9i64 { return 16i64 }
    if root_struct(1usize) != 9i64 { return 17i64 }
    if inner_field(0usize) != 13i64 { return 18i64 }
    if inner_field(1usize) != 13i64 { return 19i64 }
    return 0i64"#,
    );
    run_ok(&home, "box_dyn", "box_dyn_pos.man", &text);
    let mir = emit_mir(&home, "box_dyn", "box_dyn_pos.man", &text);
    assert!(
        mir.matches("= const false").count() >= 6,
        "Box 内数组动态 move 应运行时清实际元素 flag（= const false ≥6）：{mir}"
    );
    assert!(
        mir.matches("free(").count() >= 4,
        "Box 元素守卫析构后应有 Box Free（free( ≥4）：{mir}"
    );
    assert!(
        mir.matches("switch copy _").count() >= 30,
        "Box 元素 flag 守卫/索引比较应有多处 switch：{mir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R18 续（边界/负例）：Box 内数组动态 move 后读同数组元素 / 整数组 `let y = p.arr` / 整根 `let y = p` /
/// 再次 `p.arr[j]` 动态 move / 自赋值 `p.arr[i]=p.arr[i]` / 互赋 `p.arr[j]=p.arr[i]` 后读 → `E-USE-AFTER-MOVE`（保守）。
#[test]
fn box_array_dynamic_index_boundaries() {
    prepare("box_dyn_neg");
    let home = target_home("box_dyn_neg");
    let hdr = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let cases = [
        (
            "n1_read_after_move.man",
            "struct P { arr: Box<[String; 2]>, k: i64 }\nfn main() i64 {\n    let p: P = P(box_new([string_from(\"aa\"), string_from(\"bb\")]), 9i64)\n    let i: usize = 0usize\n    let x: String = p.arr[i]\n    let n: usize = string_len(p.arr[0])\n    return p.k\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n2_whole_field_after.man",
            "struct P { arr: Box<[String; 2]>, k: i64 }\nfn main() i64 {\n    let p: P = P(box_new([string_from(\"aa\"), string_from(\"bb\")]), 9i64)\n    let i: usize = 0usize\n    let x: String = p.arr[i]\n    let y: Box<[String; 2]> = p.arr\n    return p.k\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n3_whole_root_after.man",
            "struct P { arr: Box<[String; 2]>, k: i64 }\nfn main() i64 {\n    let p: P = P(box_new([string_from(\"aa\"), string_from(\"bb\")]), 9i64)\n    let i: usize = 0usize\n    let x: String = p.arr[i]\n    let y: P = p\n    return 0i64\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n4_second_move.man",
            "struct P { arr: Box<[String; 3]>, k: i64 }\nfn main() i64 {\n    let p: P = P(box_new([string_from(\"aa\"), string_from(\"bb\"), string_from(\"cc\")]), 9i64)\n    let i: usize = 0usize\n    let j: usize = 1usize\n    let x: String = p.arr[i]\n    let y: String = p.arr[j]\n    return p.k\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n5_self_assign.man",
            "struct P { arr: Box<[String; 2]>, k: i64 }\nfn main() i64 {\n    let mut p: P = P(box_new([string_from(\"aa\"), string_from(\"bb\")]), 9i64)\n    let i: usize = 0usize\n    p.arr[i] = p.arr[i]\n    let n: usize = string_len(p.arr[0])\n    return p.k\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n6_cross_assign.man",
            "struct P { arr: Box<[String; 3]>, k: i64 }\nfn main() i64 {\n    let mut p: P = P(box_new([string_from(\"aa\"), string_from(\"bb\"), string_from(\"cc\")]), 9i64)\n    let i: usize = 0usize\n    let j: usize = 1usize\n    p.arr[j] = p.arr[i]\n    let n: usize = string_len(p.arr[0])\n    return p.k\n}\n",
            "E-USE-AFTER-MOVE",
        ),
    ];
    for (name, body, code) in cases {
        let s = source("box_dyn_neg", name, &format!("{hdr}{body}"));
        let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含诊断码 `{code}`：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R20（GAP-03 动态下标元素级扩展）：**静态常量下标链/嵌套数组（外层维静态）**动态下标——
/// `p.qs[0].a[i]`（`["qs","#0","a"]`）、`p.qs[1].a[i]`、`p.m[0][j]`/`m[0][j]`（`["m","#0"]`/`["#0"]`）、
/// `p.arr[0][j]`（Box 内嵌套数组 `["arr","*","#0"]`）：动态 move 运行时清实际元素 flag + 静态通配
/// `["qs","#0","a","#*"]`/`["m","#0","#*"]`/`["#0","#*"]`；释放按元素守卫（其余元素照常析构；嵌套数组两维守卫）；
/// **兄弟行/兄弟字段**（`p.qs[1].a[0]`/`p.qs[0].k`/`p.k`）动态 move 后仍可用；`p.qs[0].a[i] = new` 按 flag 守卫旧值并只置实际元素。
#[test]
fn const_chain_and_nested_array_dynamic_index() {
    prepare("c20");
    let home = target_home("c20");
    let text = prog(
        &[r#"struct A {
    a: [String; 2],
    k: i64
}
struct P {
    qs: [A; 2],
    k: i64
}
struct A3 {
    a: [String; 3],
    k: i64
}
struct P3 {
    qs: [A3; 2],
    k: i64
}
struct M {
    m: [[String; 2]; 2],
    k: i64
}
struct B {
    arr: Box<[[String; 2]; 2]>,
    k: i64
}
fn chain_move(p: P, i: usize) i64 {
    let x: String = p.qs[0].a[i]
    if string_len(x) != 2usize { return 1i64 }
    return p.k + p.qs[0].k + p.qs[1].k
}
fn chain_cond(c: bool, i: usize) i64 {
    let p: P = P([A([string_from("aa"), string_from("bb")], 7i64), A([string_from("cc"), string_from("dd")], 8i64)], 9i64)
    if c {
        let x: String = p.qs[1].a[i]
        if string_len(x) != 2usize { return 1i64 }
    }
    return p.k + p.qs[0].k + p.qs[1].k
}
fn chain_assign(i: usize) i64 {
    let mut p: P = P([A([string_from("aa"), string_from("bb")], 7i64), A([string_from("cc"), string_from("dd")], 8i64)], 9i64)
    p.qs[0].a[i] = string_from("zzz")
    let n: usize = string_len(p.qs[0].a[0]) + string_len(p.qs[0].a[1])
    return n as i64 + p.qs[0].k
}
fn chain_assign_after_move(i: usize, j: usize) i64 {
    let mut p: P3 = P3([A3([string_from("aa"), string_from("bb"), string_from("cc")], 7i64), A3([string_from("dd"), string_from("ee"), string_from("ff")], 8i64)], 9i64)
    let x: String = p.qs[0].a[i]
    p.qs[0].a[j] = string_from("zzz")
    if string_len(x) != 2usize { return 1i64 }
    return p.qs[1].k
}
fn nested_root(j: usize) i64 {
    let m: [[String; 2]; 2] = [[string_from("aa"), string_from("bb")], [string_from("cc"), string_from("dd")]]
    let x: String = m[0][j]
    if string_len(x) != 2usize { return 1i64 }
    return 0i64
}
fn nested_field(j: usize) i64 {
    let p: M = M([[string_from("aa"), string_from("bb")], [string_from("cc"), string_from("dd")]], 9i64)
    let x: String = p.m[0][j]
    if string_len(x) != 2usize { return 1i64 }
    let y: String = p.m[1][0]
    if string_len(y) != 2usize { return 2i64 }
    return p.k
}
fn nested_assign(j: usize) i64 {
    let mut m: [[String; 2]; 2] = [[string_from("aa"), string_from("bb")], [string_from("cc"), string_from("dd")]]
    m[1][j] = string_from("zzz")
    let n: usize = string_len(m[1][0]) + string_len(m[1][1])
    return n as i64
}
fn box_nested(j: usize) i64 {
    let p: B = B(box_new([[string_from("aa"), string_from("bb")], [string_from("cc"), string_from("dd")]]), 9i64)
    let x: String = p.arr[0][j]
    if string_len(x) != 2usize { return 1i64 }
    return p.k
}
fn sibling_row(i: usize) i64 {
    let p: P = P([A([string_from("aa"), string_from("bb")], 7i64), A([string_from("cc"), string_from("dd")], 8i64)], 9i64)
    let x: String = p.qs[0].a[i]
    let y: String = p.qs[1].a[0]
    if string_len(x) + string_len(y) != 4usize { return 1i64 }
    return p.k
}
"#],
        r#"    let p0: P = P([A([string_from("aa"), string_from("bb")], 7i64), A([string_from("cc"), string_from("dd")], 8i64)], 9i64)
    if chain_move(p0, 0usize) != 24i64 { return 1i64 }
    let p1: P = P([A([string_from("aa"), string_from("bb")], 7i64), A([string_from("cc"), string_from("dd")], 8i64)], 9i64)
    if chain_move(p1, 1usize) != 24i64 { return 2i64 }
    if chain_cond(false, 0usize) != 24i64 { return 3i64 }
    if chain_cond(true, 1usize) != 24i64 { return 4i64 }
    if chain_assign(0usize) != 12i64 { return 5i64 }
    if chain_assign(1usize) != 12i64 { return 6i64 }
    if chain_assign_after_move(0usize, 1usize) != 8i64 { return 7i64 }
    if chain_assign_after_move(2usize, 2usize) != 8i64 { return 8i64 }
    if nested_root(0usize) != 0i64 { return 9i64 }
    if nested_root(1usize) != 0i64 { return 10i64 }
    if nested_field(0usize) != 9i64 { return 11i64 }
    if nested_field(1usize) != 9i64 { return 12i64 }
    if nested_assign(0usize) != 5i64 { return 13i64 }
    if nested_assign(1usize) != 5i64 { return 14i64 }
    if box_nested(0usize) != 9i64 { return 15i64 }
    if box_nested(1usize) != 9i64 { return 16i64 }
    if sibling_row(0usize) != 9i64 { return 17i64 }
    if sibling_row(1usize) != 9i64 { return 18i64 }
    return 0i64"#,
    );
    run_ok(&home, "c20", "const_chain_pos.man", &text);
    let mir = emit_mir(&home, "c20", "const_chain_pos.man", &text);
    assert!(
        mir.matches("= const false").count() >= 8,
        "常量下标链/嵌套数组动态 move 应运行时清实际元素 flag（= const false ≥8）：{mir}"
    );
    assert!(
        mir.matches("switch copy _").count() >= 40,
        "元素 flag 守卫/索引比较应有多处 switch：{mir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R20 续（边界/负例）：常量下标链/嵌套数组动态 move 后读同元素 / 整数组 `p.qs[0].a` / 整行 `p.qs` /
/// 同嵌套子数组元素 `m[0][0]` / 外层动态 `m[i][j]`（未进 flags，整根保守）→ `E-USE-AFTER-MOVE`（保守）。
#[test]
fn const_chain_and_nested_array_boundaries() {
    prepare("c20_neg");
    let home = target_home("c20_neg");
    let hdr = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let cases = [
        (
            "n1_read_same.man",
            "struct A { a: [String; 2], k: i64 }\nstruct P { qs: [A; 2], k: i64 }\nfn main() i64 {\n    let p: P = P([A([string_from(\"aa\"), string_from(\"bb\")], 7i64), A([string_from(\"cc\"), string_from(\"dd\")], 8i64)], 9i64)\n    let i: usize = 0usize\n    let x: String = p.qs[0].a[i]\n    let n: usize = string_len(p.qs[0].a[0])\n    return p.k\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n2_whole_a.man",
            "struct A { a: [String; 2], k: i64 }\nstruct P { qs: [A; 2], k: i64 }\nfn main() i64 {\n    let p: P = P([A([string_from(\"aa\"), string_from(\"bb\")], 7i64), A([string_from(\"cc\"), string_from(\"dd\")], 8i64)], 9i64)\n    let i: usize = 0usize\n    let x: String = p.qs[0].a[i]\n    let y: [String; 2] = p.qs[0].a\n    return p.k\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n3_whole_qs.man",
            "struct A { a: [String; 2], k: i64 }\nstruct P { qs: [A; 2], k: i64 }\nfn main() i64 {\n    let p: P = P([A([string_from(\"aa\"), string_from(\"bb\")], 7i64), A([string_from(\"cc\"), string_from(\"dd\")], 8i64)], 9i64)\n    let i: usize = 0usize\n    let x: String = p.qs[0].a[i]\n    let y: [A; 2] = p.qs\n    return p.k\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n4_nested_same_row.man",
            "fn main() i64 {\n    let m: [[String; 2]; 2] = [[string_from(\"aa\"), string_from(\"bb\")], [string_from(\"cc\"), string_from(\"dd\")]]\n    let j: usize = 0usize\n    let x: String = m[0][j]\n    let y: String = m[0][0]\n    return 0i64\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n5_nested_dyn_outer.man",
            "fn main() i64 {\n    let m: [[String; 2]; 2] = [[string_from(\"aa\"), string_from(\"bb\")], [string_from(\"cc\"), string_from(\"dd\")]]\n    let i: usize = 0usize\n    let j: usize = 1usize\n    let x: String = m[i][j]\n    let y: String = m[1][0]\n    return 0i64\n}\n",
            "E-USE-AFTER-MOVE",
        ),
    ];
    for (name, body, code) in cases {
        let s = source("c20_neg", name, &format!("{hdr}{body}"));
        let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含诊断码 `{code}`：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R21（GAP-03 动态下标元素级扩展）：**动态外层/行/子数组/2D 动态单元**——`m[i]`（行）、`p.qs[i]`（结构体行）、
/// `p.qs[i].a`（行内子数组）、`p.arr[i]`（Box 行）、`m[i][j]`（2D 动态单元）、`p.qs[i].a[j]`（行内字段数组动态单元）、
/// `m[i] = row`/`p.qs[i] = A(..)`/`p.qs[i].a = [..]`/`m[i][j] = new`/两次覆盖。动态 move 运行时清实际行/单元叶子
/// flag；释放按叶子守卫（嵌套两维）；兄弟字段/行内 `k` 可用（`p.k`/`p.qs[0].k`/`p.qs[1].k`）；两路 run 0。
#[test]
fn dynamic_row_subarray_and_2d_cells() {
    prepare("d21");
    let home = target_home("d21");
    let text = prog(
        &[r#"struct A {
    a: [String; 2],
    k: i64
}
struct P {
    qs: [A; 2],
    k: i64
}
struct B {
    arr: Box<[[String; 2]; 2]>,
    k: i64
}
fn row_nested(i: usize) i64 {
    let m: [[String; 2]; 2] = [[string_from("aa"), string_from("bb")], [string_from("cc"), string_from("dd")]]
    let x: [String; 2] = m[i]
    if string_len(x[0]) != 2usize { return 1i64 }
    return 0i64
}
fn row_struct(i: usize) i64 {
    let p: P = P([A([string_from("aa"), string_from("bb")], 7i64), A([string_from("cc"), string_from("dd")], 8i64)], 9i64)
    let x: A = p.qs[i]
    return x.k + p.k
}
fn row_subarr(i: usize) i64 {
    let p: P = P([A([string_from("aa"), string_from("bb")], 7i64), A([string_from("cc"), string_from("dd")], 8i64)], 9i64)
    let x: [String; 2] = p.qs[i].a
    if string_len(x[0]) != 2usize { return 1i64 }
    return p.k + p.qs[0].k + p.qs[1].k
}
fn row_box(i: usize) i64 {
    let p: B = B(box_new([[string_from("aa"), string_from("bb")], [string_from("cc"), string_from("dd")]]), 9i64)
    let x: [String; 2] = p.arr[i]
    if string_len(x[0]) != 2usize { return 1i64 }
    return p.k
}
fn cell_2d(i: usize, j: usize) i64 {
    let m: [[String; 2]; 2] = [[string_from("aa"), string_from("bb")], [string_from("cc"), string_from("dd")]]
    let x: String = m[i][j]
    return string_len(x) as i64 - 2i64
}
fn cell_struct(i: usize, j: usize) i64 {
    let p: P = P([A([string_from("aa"), string_from("bb")], 7i64), A([string_from("cc"), string_from("dd")], 8i64)], 9i64)
    let x: String = p.qs[i].a[j]
    if string_len(x) != 2usize { return 1i64 }
    return p.k
}
fn cell_assign(i: usize, j: usize) i64 {
    let mut m: [[String; 2]; 2] = [[string_from("aa"), string_from("bb")], [string_from("cc"), string_from("dd")]]
    m[i][j] = string_from("zzz")
    let n: usize = string_len(m[0][0]) + string_len(m[0][1]) + string_len(m[1][0]) + string_len(m[1][1])
    return n as i64
}
fn cell_assign_twice(i: usize, j: usize) i64 {
    let mut m: [[String; 2]; 2] = [[string_from("aa"), string_from("bb")], [string_from("cc"), string_from("dd")]]
    m[i][j] = string_from("zzz")
    m[i][j] = string_from("yyyy")
    let n: usize = string_len(m[0][0]) + string_len(m[0][1]) + string_len(m[1][0]) + string_len(m[1][1])
    return n as i64
}
fn row_assign_nested(i: usize) i64 {
    let mut m: [[String; 2]; 2] = [[string_from("aa"), string_from("bb")], [string_from("cc"), string_from("dd")]]
    m[i] = [string_from("zzz"), string_from("yyy")]
    let n: usize = string_len(m[0][0]) + string_len(m[1][0])
    return n as i64
}
fn row_assign_struct(i: usize) i64 {
    let mut p: P = P([A([string_from("aa"), string_from("bb")], 7i64), A([string_from("cc"), string_from("dd")], 8i64)], 9i64)
    p.qs[i] = A([string_from("zz"), string_from("yy")], 5i64)
    let n: usize = string_len(p.qs[0].a[0]) + string_len(p.qs[1].a[0])
    return n as i64 + p.qs[i].k + p.k
}
fn subarr_assign(i: usize) i64 {
    let mut p: P = P([A([string_from("aa"), string_from("bb")], 7i64), A([string_from("cc"), string_from("dd")], 8i64)], 9i64)
    p.qs[i].a = [string_from("zzz"), string_from("yyy")]
    let n: usize = string_len(p.qs[0].a[0]) + string_len(p.qs[1].a[0])
    return n as i64 + p.k
}
"#],
        r#"    if row_nested(0usize) != 0i64 { return 1i64 }
    if row_nested(1usize) != 0i64 { return 2i64 }
    if row_struct(0usize) != 16i64 { return 3i64 }
    if row_struct(1usize) != 17i64 { return 4i64 }
    if row_subarr(0usize) != 24i64 { return 5i64 }
    if row_subarr(1usize) != 24i64 { return 6i64 }
    if row_box(0usize) != 9i64 { return 7i64 }
    if row_box(1usize) != 9i64 { return 8i64 }
    if cell_2d(0usize, 1usize) != 0i64 { return 9i64 }
    if cell_2d(1usize, 0usize) != 0i64 { return 10i64 }
    if cell_struct(0usize, 1usize) != 9i64 { return 11i64 }
    if cell_struct(1usize, 0usize) != 9i64 { return 12i64 }
    if cell_assign(0usize, 1usize) != 9i64 { return 13i64 }
    if cell_assign(1usize, 0usize) != 9i64 { return 14i64 }
    if cell_assign_twice(0usize, 1usize) != 10i64 { return 15i64 }
    if cell_assign_twice(1usize, 0usize) != 10i64 { return 16i64 }
    if row_assign_nested(0usize) != 5i64 { return 17i64 }
    if row_assign_nested(1usize) != 5i64 { return 18i64 }
    if row_assign_struct(0usize) != 18i64 { return 19i64 }
    if row_assign_struct(1usize) != 18i64 { return 20i64 }
    if subarr_assign(0usize) != 14i64 { return 21i64 }
    if subarr_assign(1usize) != 14i64 { return 22i64 }
    return 0i64"#,
    );
    run_ok(&home, "d21", "dyn_row_2d_pos.man", &text);
    let mir = emit_mir(&home, "d21", "dyn_row_2d_pos.man", &text);
    assert!(
        mir.matches("= const false").count() >= 12,
        "动态行/子数组/2D 单元 move 应运行时清实际叶子 flag（= const false ≥12）：{mir}"
    );
    assert!(
        mir.matches("switch copy _").count() >= 60,
        "叶子 flag 守卫/索引比较应有多处 switch：{mir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R21 续（边界/负例）：动态行/子数组/2D 单元 move 后读任一可能被移走的行/列/单元/整数组 → `E-USE-AFTER-MOVE`
/// （通配 overlap；保守）；兄弟字段 `p.k`/`p.qs[r].k` 仍允许（正例见上）。含：`m[i]` 后读 `m[1][0]`；`p.qs[i]` 后读
/// `p.qs[1].k`/`p.qs[i].k`；`p.qs[i].a` 后读 `p.qs[1].a[0]`/整行 `p.qs[i]`；`m[i][j]` 后读 `m[1][0]`/`m[0][0]`；
/// `p.qs[i].a[j]` 后读 `p.qs[0].a[0]`。
#[test]
fn dynamic_row_subarray_and_2d_boundaries() {
    prepare("d21_neg");
    let home = target_home("d21_neg");
    let hdr = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let cases = [
        (
            "n1_row_nested.man",
            "fn main() i64 {\n    let m: [[String; 2]; 2] = [[string_from(\"aa\"), string_from(\"bb\")], [string_from(\"cc\"), string_from(\"dd\")]]\n    let i: usize = 0usize\n    let x: [String; 2] = m[i]\n    let y: String = m[1][0]\n    return 0i64\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n2_row_struct_sibling.man",
            "struct A { a: [String; 2], k: i64 }\nstruct P { qs: [A; 2], k: i64 }\nfn main() i64 {\n    let p: P = P([A([string_from(\"aa\"), string_from(\"bb\")], 7i64), A([string_from(\"cc\"), string_from(\"dd\")], 8i64)], 9i64)\n    let i: usize = 0usize\n    let x: A = p.qs[i]\n    return p.qs[1].k\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n3_row_struct_same.man",
            "struct A { a: [String; 2], k: i64 }\nstruct P { qs: [A; 2], k: i64 }\nfn main() i64 {\n    let p: P = P([A([string_from(\"aa\"), string_from(\"bb\")], 7i64), A([string_from(\"cc\"), string_from(\"dd\")], 8i64)], 9i64)\n    let i: usize = 0usize\n    let x: A = p.qs[i]\n    return p.qs[i].k\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n4_subarr_sibling.man",
            "struct A { a: [String; 2], k: i64 }\nstruct P { qs: [A; 2], k: i64 }\nfn main() i64 {\n    let p: P = P([A([string_from(\"aa\"), string_from(\"bb\")], 7i64), A([string_from(\"cc\"), string_from(\"dd\")], 8i64)], 9i64)\n    let i: usize = 0usize\n    let x: [String; 2] = p.qs[i].a\n    let y: String = p.qs[1].a[0]\n    return p.k\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n5_subarr_row.man",
            "struct A { a: [String; 2], k: i64 }\nstruct P { qs: [A; 2], k: i64 }\nfn main() i64 {\n    let p: P = P([A([string_from(\"aa\"), string_from(\"bb\")], 7i64), A([string_from(\"cc\"), string_from(\"dd\")], 8i64)], 9i64)\n    let i: usize = 0usize\n    let x: [String; 2] = p.qs[i].a\n    let y: A = p.qs[i]\n    return p.k\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n6_cell_other_row.man",
            "fn main() i64 {\n    let m: [[String; 2]; 2] = [[string_from(\"aa\"), string_from(\"bb\")], [string_from(\"cc\"), string_from(\"dd\")]]\n    let i: usize = 0usize\n    let j: usize = 0usize\n    let x: String = m[i][j]\n    let y: String = m[1][0]\n    return 0i64\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n7_cell_same_row.man",
            "fn main() i64 {\n    let m: [[String; 2]; 2] = [[string_from(\"aa\"), string_from(\"bb\")], [string_from(\"cc\"), string_from(\"dd\")]]\n    let i: usize = 0usize\n    let j: usize = 0usize\n    let x: String = m[i][j]\n    let y: String = m[0][0]\n    return 0i64\n}\n",
            "E-USE-AFTER-MOVE",
        ),
        (
            "n8_struct_cell.man",
            "struct A { a: [String; 2], k: i64 }\nstruct P { qs: [A; 2], k: i64 }\nfn main() i64 {\n    let p: P = P([A([string_from(\"aa\"), string_from(\"bb\")], 7i64), A([string_from(\"cc\"), string_from(\"dd\")], 8i64)], 9i64)\n    let i: usize = 0usize\n    let j: usize = 0usize\n    let x: String = p.qs[i].a[j]\n    let y: String = p.qs[0].a[0]\n    return p.k\n}\n",
            "E-USE-AFTER-MOVE",
        ),
    ];
    for (name, body, code) in cases {
        let s = source("d21_neg", name, &format!("{hdr}{body}"));
        let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含诊断码 `{code}`：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R23（GAP-03 动态下标形状推广）：**任意动态维 + 动态间/尾静态段**——3D 动态单元 `m[i][j][k]` 移出/覆盖、
/// 2D 动态单元 + 尾字段 `p.a[i][j].s`（兄弟字段 `p.a[1][0].n` 可读）、2D 动态单元整值 `p.a[i][j]`、
/// 整行 `p.a[i]`、整面 `m[i]`、内行 `m[i][j]`、Box 3D `p.arr[i][j][k]`；动态 move 清实际命中的叶子、
/// 静态通配 `prefix + (#* + mids[i])*`；释放按叶子守卫（嵌套多级）；两路 `--run` exit 0 + MIR 形状。
#[test]
fn deep_dynamic_dims_and_tail_fields() {
    prepare("d23");
    let home = target_home("d23");
    let text = prog(
        &[r#"struct C {
    s: String,
    n: i64
}
struct P {
    a: [[C; 2]; 2],
    k: i64
}
struct B {
    arr: Box<[[[String; 2]; 2]; 2]>,
    k: i64
}
fn three_dim_move(i: usize, j: usize, k: usize) i64 {
    let m: [[[String; 2]; 2]; 2] = [[[string_from("aa"), string_from("bb")], [string_from("cc"), string_from("dd")]], [[string_from("ee"), string_from("ff")], [string_from("gg"), string_from("hh")]]]
    let x: String = m[i][j][k]
    return string_len(x) as i64
}
fn three_dim_assign(i: usize, j: usize, k: usize) i64 {
    let mut m: [[[String; 2]; 2]; 2] = [[[string_from("aa"), string_from("bb")], [string_from("cc"), string_from("dd")]], [[string_from("ee"), string_from("ff")], [string_from("gg"), string_from("hh")]]]
    m[i][j][k] = string_from("zzz")
    let mut n: i64 = 0i64
    for a in 0..2 {
        for b in 0..2 {
            for c in 0..2 {
                n = n + string_len(m[a][b][c]) as i64
            }
        }
    }
    return n
}
fn cell_tail_field(i: usize, j: usize) i64 {
    let p: P = P([[C(string_from("aa"), 10i64), C(string_from("bb"), 20i64)], [C(string_from("cc"), 30i64), C(string_from("dd"), 40i64)]], 9i64)
    let x: String = p.a[i][j].s
    return string_len(x) as i64 + p.a[1][0].n + p.k
}
fn cell_whole(i: usize, j: usize) i64 {
    let p: P = P([[C(string_from("aa"), 10i64), C(string_from("bb"), 20i64)], [C(string_from("cc"), 30i64), C(string_from("dd"), 40i64)]], 9i64)
    let c: C = p.a[i][j]
    return c.n + p.k
}
fn row_whole(i: usize) i64 {
    let p: P = P([[C(string_from("aa"), 10i64), C(string_from("bb"), 20i64)], [C(string_from("cc"), 30i64), C(string_from("dd"), 40i64)]], 9i64)
    let r: [C; 2] = p.a[i]
    return r[0].n + p.k
}
fn plane_whole(i: usize) i64 {
    let m: [[[String; 2]; 2]; 2] = [[[string_from("aa"), string_from("bb")], [string_from("cc"), string_from("dd")]], [[string_from("ee"), string_from("ff")], [string_from("gg"), string_from("hh")]]]
    let pl: [[String; 2]; 2] = m[i]
    return string_len(pl[1][0]) as i64
}
fn inner_row_whole(i: usize, j: usize) i64 {
    let m: [[[String; 2]; 2]; 2] = [[[string_from("aa"), string_from("bb")], [string_from("cc"), string_from("dd")]], [[string_from("ee"), string_from("ff")], [string_from("gg"), string_from("hh")]]]
    let r: [String; 2] = m[i][j]
    return string_len(r[0]) as i64
}
fn box_three_dim(i: usize, j: usize, k: usize) i64 {
    let p: B = B(box_new([[[string_from("aa"), string_from("bb")], [string_from("cc"), string_from("dd")]], [[string_from("ee"), string_from("ff")], [string_from("gg"), string_from("hh")]]]), 9i64)
    let x: String = p.arr[i][j][k]
    return string_len(x) as i64 + p.k
}
"#],
        r#"    if three_dim_move(0usize, 0usize, 0usize) != 2i64 { return 1i64 }
    if three_dim_move(1usize, 1usize, 1usize) != 2i64 { return 2i64 }
    if three_dim_move(0usize, 1usize, 0usize) != 2i64 { return 3i64 }
    if three_dim_assign(0usize, 0usize, 0usize) != 17i64 { return 4i64 }
    if three_dim_assign(1usize, 1usize, 1usize) != 17i64 { return 5i64 }
    if cell_tail_field(0usize, 0usize) != 41i64 { return 6i64 }
    if cell_tail_field(1usize, 1usize) != 41i64 { return 7i64 }
    if cell_tail_field(0usize, 1usize) != 41i64 { return 8i64 }
    if cell_whole(0usize, 0usize) != 19i64 { return 9i64 }
    if cell_whole(1usize, 1usize) != 49i64 { return 10i64 }
    if row_whole(0usize) != 19i64 { return 11i64 }
    if row_whole(1usize) != 39i64 { return 12i64 }
    if plane_whole(0usize) != 2i64 { return 13i64 }
    if plane_whole(1usize) != 2i64 { return 14i64 }
    if inner_row_whole(0usize, 1usize) != 2i64 { return 15i64 }
    if inner_row_whole(1usize, 0usize) != 2i64 { return 16i64 }
    if box_three_dim(0usize, 0usize, 0usize) != 11i64 { return 17i64 }
    if box_three_dim(1usize, 1usize, 1usize) != 11i64 { return 18i64 }
    return 0i64"#,
    );
    run_ok(&home, "d23", "dyn_deep_pos.man", &text);
    let mir = emit_mir(&home, "d23", "dyn_deep_pos.man", &text);
    assert!(
        mir.matches("= const false").count() >= 30,
        "3D/2D+尾字段/整单元/整行/整面 move 应运行时清实际叶子 flag（= const false ≥30）：{mir}"
    );
    assert!(
        mir.matches("switch copy _").count() >= 120,
        "多级索引比较/flag 守卫应有多处 switch（≥120）：{mir}"
    );
    assert!(
        mir.matches("drop(").count() >= 40,
        "多级叶子守卫析构应有多处 drop（≥40）：{mir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R23 续（边界/负例）：3D 动态单元 move 后读任一份/行/面/单元 → `E-USE-AFTER-MOVE`（通配 `#* #* #*`）；
/// 同一动态地点二次动态 move（通配覆盖 → 保守拒绝）；2D+尾字段 `p.a[i][j].s` move 后读同字段/整单元 → 拒绝
/// （兄弟字段 `p.a[1][0].n` 允许，见正例）；整单元 `p.a[i][j]` move 后读任单元字段 → 拒绝（通配 `a #* #*`）。
#[test]
fn deep_dynamic_dims_and_tail_boundaries() {
    prepare("d23_neg");
    let home = target_home("d23_neg");
    let hdr = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let m3 = "    let m: [[[String; 2]; 2]; 2] = [[[string_from(\"aa\"), string_from(\"bb\")], [string_from(\"cc\"), string_from(\"dd\")]], [[string_from(\"ee\"), string_from(\"ff\")], [string_from(\"gg\"), string_from(\"hh\")]]]\n    let i: usize = 0usize\n    let j: usize = 0usize\n    let k: usize = 0usize\n    let x: String = m[i][j][k]\n";
    let p2 = "    let p: P = P([[C(string_from(\"aa\"), 10i64), C(string_from(\"bb\"), 20i64)], [C(string_from(\"cc\"), 30i64), C(string_from(\"dd\"), 40i64)]], 9i64)\n    let i: usize = 0usize\n    let j: usize = 0usize\n";
    let pre = "struct C { s: String, n: i64 }\nstruct P { a: [[C; 2]; 2], k: i64 }\n";
    let cases: Vec<(&str, String, &str)> = vec![
        ("n1_3d_cell.man", format!("fn main() i64 {{\n{m3}    let y: String = m[1][1][1]\n    return 0i64\n}}\n"), "E-USE-AFTER-MOVE"),
        ("n2_3d_row.man", format!("fn main() i64 {{\n{m3}    let r: [String; 2] = m[1][1]\n    return 0i64\n}}\n"), "E-USE-AFTER-MOVE"),
        ("n3_3d_plane.man", format!("fn main() i64 {{\n{m3}    let pl: [[String; 2]; 2] = m[1]\n    return 0i64\n}}\n"), "E-USE-AFTER-MOVE"),
        ("n4_3d_twice.man", format!("fn main() i64 {{\n{m3}    let y: String = m[i][j][1usize - k]\n    return 0i64\n}}\n"), "E-USE-AFTER-MOVE"),
        ("n5_3d_inner_row.man", format!("fn main() i64 {{\n{m3}    let r: [String; 2] = m[0][0]\n    return 0i64\n}}\n"), "E-USE-AFTER-MOVE"),
        ("n6_tail_sibling.man", format!("{pre}fn main() i64 {{\n{p2}    let x: String = p.a[i][j].s\n    let y: String = p.a[1][0].s\n    return p.k\n}}\n"), "E-USE-AFTER-MOVE"),
        ("n7_tail_whole_cell.man", format!("{pre}fn main() i64 {{\n{p2}    let x: String = p.a[i][j].s\n    let c: C = p.a[1][0]\n    return c.n\n}}\n"), "E-USE-AFTER-MOVE"),
        ("n8_cell_whole_field.man", format!("{pre}fn main() i64 {{\n{p2}    let c: C = p.a[i][j]\n    let z: i64 = p.a[1][0].n\n    return c.n + z\n}}\n"), "E-USE-AFTER-MOVE"),
    ];
    for (name, body, code) in cases {
        let s = source("d23_neg", name, &format!("{hdr}{body}"));
        let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含诊断码 `{code}`：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}
