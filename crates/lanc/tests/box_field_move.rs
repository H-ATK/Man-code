//! GAP-03 新一批 R18（2026-12-20）：`Box<T>` 非 Copy 字段访问与**部分移动**——
//! 读/借用（`string_len(b.s)`/`&b.s`）、移出（`let s = b.s`，字段级 move）、覆盖（`b.s = new` 先析构旧值）；
//! 部分移出后作用域末**只析构剩余字段 + 释放外壳**（`Rvalue::Free{ptr: copy b}`）；`*b = H(..)` 部分移出后
//! 只析构剩余字段再整体覆盖；整体使用/二次移动/显式 `drop(b)`/`box_take(b)` 由 move_check 拒绝；
//! 借用与移动/写入的冲突（`&b.s` 借用期间移出或覆盖 `b.s`、`&*b` 借用期间移出字段）按 `E-BORROW-CONFLICT` 拒绝。
//!
//! R18 前（R26）：`Box` 字段访问只允许可复制纯数据字段（`E-UNSUPPORTED`）；非 Copy 字段只能 `box_take(b)` 整体取回
//! 或 `&*b` 借用；`b.s` 读/移出/赋值全部拒绝。
//!
//! 实现要点（P-75）：lower `move_key`/`place_key` 认 Box 自有解引用为 `*` 段（`b.s` → `["*","s"]`）；
//! `derefs_borrowed_place` 只把 &/&mut/裸指针当“借用”，Box 解引用不算；`emit_field_drops` 加 Box 分支
//! （剥 `*` 递归指向值 + `Free` 外壳）；`drop_old_for_assign` 对“子树部分移出”的目标只析构剩余字段；
//! borrow check 对 Box 根 Deref 的移动/写入用 place 路径对照借用（读仍沿用旧跳过，避免破坏 `&mut *b` 后
//! 读 `*b` 的既有 NLL 用例）；move_check 对编译器生成的 Box 外壳 `Free` 只查整根/整 `*` 已移走。
//!
//! 边界（如实）：整 `*b` 的**非 Copy 值移出**自 2027-01-01 起支持（消费 b、load 元素、free 外壳，等价 `box_take(b)`；再用 b → `E-USE-AFTER-MOVE`、与活跃借用冲突 → `E-BORROW-CONFLICT`）；`Box` 字段级移动后
//! `for` 遍历/嵌套借用别名等更广场景未测；`#[no_alloc]` 里 Box 参数/部分移出仍按分配器使用拒绝（与 Box 析构一致）；
//! `Box<dyn Trait>`/`Box<&T>` 等元素限制不变；诊断码仍 102（无新码）、内建名仍 32 行。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) {
    let d = std::env::temp_dir()
        .join(format!("lanc-box-field-move-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
}

fn source(tag: &str, name: &str, text: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-box-field-move-{}", std::process::id()))
        .join(tag);
    std::fs::create_dir_all(&d).expect("建临时目录");
    let p = d.join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-box-field-move-home-{tag}"));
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

const POS_SRC: &str = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct H {
    s: String,
    t: String,
    k: i64
}

struct O {
    h: Box<H>,
    k: i64
}

struct VH {
    v: Vec<i64>,
    s: String
}

fn take_s(b: Box<H>) String {
    return b.s
}

fn main() i64 {
    // 1) 读非 Copy 字段（借用）+ Copy 字段；之后移出 s、剩余字段仍可读
    let b1: Box<H> = box_new(H(string_from("aa"), string_from("bb"), 7i64))
    if string_len(b1.s) != 2usize { return 1i64 }
    if b1.k != 7i64 { return 2i64 }
    let s: String = b1.s
    if b1.k != 7i64 { return 3i64 }
    if string_len(s) != 2usize { return 4i64 }

    // 2) 移出全部字段（作用域末无字段可析构，只释放外壳）
    let b2: Box<H> = box_new(H(string_from("cc"), string_from("dd"), 8i64))
    let s2: String = b2.s
    let t2: String = b2.t
    if (string_len(s2) + string_len(t2)) as i64 != 4i64 { return 5i64 }

    // 3) 移出后重新赋值（旧值已移走不析构；新值接管）
    let mut b3: Box<H> = box_new(H(string_from("ee"), string_from("ff"), 9i64))
    let s3: String = b3.s
    b3.s = string_from("new")
    if string_len(b3.s) != 3usize || string_len(s3) != 2usize { return 6i64 }

    // 4) 部分移出后 `*b = H(..)`：只析构剩余字段（t）再整体覆盖；之后 b.s/b.t 是新值
    let mut b4: Box<H> = box_new(H(string_from("gg"), string_from("hh"), 10i64))
    let s4: String = b4.s
    *b4 = H(string_from("x"), string_from("y"), 11i64)
    if string_len(b4.s) != 1usize || string_len(b4.t) != 1usize || b4.k != 11i64 { return 7i64 }
    if string_len(s4) != 2usize { return 8i64 }

    // 5) 结构体里的 Box 字段：`o.h.s` 移出；`o.h.k`/`o.k` 仍可读；作用域末 o.h 外壳释放 + o.h.t 析构
    let o: O = O(box_new(H(string_from("ii"), string_from("jj"), 12i64)), 3i64)
    let s6: String = o.h.s
    if o.h.k != 12i64 || o.k != 3i64 || string_len(s6) != 2usize { return 9i64 }

    // 6) 数组元素 Box：`arr[0].s` 移出；arr[0] 外壳释放 + arr[1] 整盒析构
    let arr: [Box<H>; 2] = [box_new(H(string_from("kk"), string_from("ll"), 13i64)), box_new(H(string_from("mm"), string_from("nn"), 14i64))]
    let s7: String = arr[0].s
    if string_len(s7) != 2usize { return 10i64 }

    // 7) Box 里再 Box：`bo.h` 整盒移出（非 Copy 字段），再移出 `h.s`
    let bo: Box<O> = box_new(O(box_new(H(string_from("oo"), string_from("pp"), 15i64)), 4i64))
    let h: Box<H> = bo.h
    let s8: String = h.s
    if bo.k != 4i64 || string_len(s8) != 2usize { return 11i64 }

    // 8) Vec 字段移出；其余字段可读
    let mut v0: Vec<i64> = vec_new()
    vec_push(v0, 1i64)
    vec_push(v0, 2i64)
    let bv: Box<VH> = box_new(VH(v0, string_from("qq")))
    let v: Vec<i64> = bv.v
    if vec_len(v) != 2usize || string_len(bv.s) != 2usize { return 12i64 }

    // 9) 函数参数 Box：`return b.s`（字段移出 + 剩余字段析构 + 外壳释放）
    let b10: Box<H> = box_new(H(string_from("rr"), string_from("ss"), 16i64))
    let s10: String = take_s(b10)
    if string_len(s10) != 2usize { return 13i64 }

    return 0i64
}
"#;

#[test]
fn box_noncopy_fields_read_move_overwrite_and_drop_rest() {
    prepare("pos");
    let src = source("pos", "box_field_move_pos.man", POS_SRC);
    let home = target_home("pos");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "Box 字段部分移动正例应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn box_partial_move_rejects_use_after_move_and_borrow_conflicts() {
    prepare("neg");
    let home = target_home("neg");
    let cases: Vec<(&str, &str, &str, &str)> = vec![
        (
            "reuse_moved_field.man",
            r#"struct H { s: String, t: String, k: i64 }

fn main() i64 {
    let b: Box<H> = box_new(H(string_from("aa"), string_from("bb"), 7i64))
    let s: String = b.s
    let u: String = b.s
    return (string_len(s) + string_len(u)) as i64
}
"#,
            "E-USE-AFTER-MOVE",
            "`b` 已 move/drop，不能再用",
        ),
        (
            "drop_after_partial.man",
            r#"struct H { s: String, t: String, k: i64 }

fn main() i64 {
    let b: Box<H> = box_new(H(string_from("aa"), string_from("bb"), 7i64))
    let s: String = b.s
    drop(b)
    return string_len(s) as i64
}
"#,
            "E-USE-AFTER-MOVE",
            "`b` 已 move/drop，不能再用",
        ),
        (
            "boxtake_after_partial.man",
            r#"struct H { s: String, t: String, k: i64 }

fn main() i64 {
    let b: Box<H> = box_new(H(string_from("aa"), string_from("bb"), 7i64))
    let s: String = b.s
    let h: H = box_take(b)
    return (string_len(s) + string_len(h.t)) as i64
}
"#,
            "E-USE-AFTER-MOVE",
            "`b` 已 move/drop，不能再用",
        ),
        (
            "move_while_field_borrowed.man",
            r#"struct H { s: String, t: String, k: i64 }

fn main() i64 {
    let b: Box<H> = box_new(H(string_from("aa"), string_from("bb"), 7i64))
    let r: &String = &b.s
    let s: String = b.s
    return (string_len(*r) + string_len(s)) as i64
}
"#,
            "E-BORROW-CONFLICT",
            "无法移动 `b.*.s`：它正被 `&b.*.s` 借用",
        ),
        (
            "move_while_box_borrowed.man",
            r#"struct H { s: String, t: String, k: i64 }

fn main() i64 {
    let b: Box<H> = box_new(H(string_from("aa"), string_from("bb"), 7i64))
    let r: &H = &*b
    let s: String = b.s
    if r.k == 7i64 { return string_len(s) as i64 }
    return 1i64
}
"#,
            "E-BORROW-CONFLICT",
            "无法移动 `b.*.s`：它正被 `&b.*` 借用",
        ),
        (
            "write_while_field_borrowed.man",
            r#"struct H { s: String, t: String, k: i64 }

fn main() i64 {
    let mut b: Box<H> = box_new(H(string_from("aa"), string_from("bb"), 7i64))
    let r: &String = &b.s
    b.s = string_from("new")
    return string_len(*r) as i64
}
"#,
            "E-BORROW-CONFLICT",
            "无法写入 `b.*.s`：它正被 `&b.*.s` 借用",
        ),
        // 2027-01-01：整 `*b` 非 Copy 移出已支持（等价 `box_take(b)`）；移出后再用 b → E-USE-AFTER-MOVE。
        (
            "whole_move_then_use_rejected.man",
            r#"struct H { s: String, t: String, k: i64 }

fn main() i64 {
    let b: Box<H> = box_new(H(string_from("aa"), string_from("bb"), 7i64))
    let h: H = *b
    let c = b
    return string_len(h.s) as i64
}
"#,
            "E-USE-AFTER-MOVE",
            "已 move/drop",
        ),
    ];
    for (name, body, code, needle) in cases {
        let src = source("neg", name, body);
        let (exit, _out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
        assert_eq!(exit, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含诊断码 `{code}`：{err}");
        assert!(err.contains(needle), "[{name}] 应含「{needle}」：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R10（GAP-03 字段级混合路径扩展）：**Box `*` 路径的字段级运行时 drop 标志**——`if c { let x = p.b.s }`
/// 在 c=false 路径按 flag 守卫析构 `p.b.s`（Box 内层字段）并在内层剩余字段析构后 `free` 外壳；c=true 由 x 接管、
/// 守卫跳过（不双 free）。覆盖：`p.b.s`（Box 字段内层）、Box 根 `b.s`、`p.b.s` 与 `p.k` 互斥分支、整 `p.b`
/// 条件 move、嵌套 `w.p.b.s`、Box 内第二 owned 字段（`p.b.t` 未移走照常析构）；两路 `--run` exit 0 + MIR 守卫/free 形状。
#[test]
fn box_path_conditional_field_move_uses_drop_flags() {
    prepare("flags1");
    let home = target_home("flags1");
    let text = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Q {
    s: String,
    t: String,
    n: i64
}
struct P {
    b: Box<Q>,
    k: String
}
struct W {
    p: P,
    z: i64
}
fn field(c: bool) i64 {
    let p: P = P(box_new(Q(string_from("aa"), string_from("bb"), 1i64)), string_from("cc"))
    if c {
        let x: String = p.b.s
        if string_len(x) != 2usize { return 1i64 }
    }
    return p.b.n + string_len(p.k) as i64
}
fn root(c: bool) i64 {
    let b: Box<Q> = box_new(Q(string_from("aa"), string_from("bb"), 2i64))
    if c {
        let x: String = b.s
        if string_len(x) != 2usize { return 1i64 }
    }
    return b.n
}
fn two(c: bool) i64 {
    let p: P = P(box_new(Q(string_from("aa"), string_from("bb"), 1i64)), string_from("cc"))
    if c {
        let x: String = p.b.s
        if string_len(x) != 2usize { return 1i64 }
    } else {
        let y: String = p.k
        if string_len(y) != 2usize { return 2i64 }
    }
    return p.b.n
}
fn whole(c: bool) i64 {
    let p: P = P(box_new(Q(string_from("aa"), string_from("bb"), 1i64)), string_from("cc"))
    if c {
        let x: Box<Q> = p.b
        if x.n != 1i64 { return 1i64 }
    }
    return string_len(p.k) as i64
}
fn nested(c: bool) i64 {
    let w: W = W(P(box_new(Q(string_from("aa"), string_from("bb"), 1i64)), string_from("cc")), 9i64)
    if c {
        let x: String = w.p.b.s
        if string_len(x) != 2usize { return 1i64 }
    }
    return w.z + w.p.b.n
}
fn tfield(c: bool) i64 {
    let p: P = P(box_new(Q(string_from("aa"), string_from("bb"), 1i64)), string_from("cc"))
    if c {
        let x: String = p.b.t
        if string_len(x) != 2usize { return 1i64 }
    }
    return p.b.n
}
fn main() i64 {
    if field(false) != 3i64 { return 1i64 }
    if field(true) != 3i64 { return 2i64 }
    if root(false) != 2i64 { return 3i64 }
    if root(true) != 2i64 { return 4i64 }
    if two(false) != 1i64 { return 5i64 }
    if two(true) != 1i64 { return 6i64 }
    if whole(false) != 2i64 { return 7i64 }
    if whole(true) != 2i64 { return 8i64 }
    if nested(false) != 10i64 { return 9i64 }
    if nested(true) != 10i64 { return 10i64 }
    if tfield(false) != 1i64 { return 11i64 }
    if tfield(true) != 1i64 { return 12i64 }
    return 0i64
}
"#;
    let src = source("flags1", "box_field_flags.man", text);
    let (exit, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        exit,
        Some(0),
        "Box 路径条件字段 move 应两路 exit 0：{out}{err}"
    );
    let (c2, mir, e2) = run_in(&home, &["--emit-mir", src.to_str().expect("utf8")]);
    assert_eq!(c2, Some(0), "应能 --emit-mir：{e2}");
    assert!(
        mir.matches(".b.*.s)").count() >= 2 && mir.matches(".b.*.t)").count() >= 1,
        "Box 内层字段应有守卫/静态 drop（.b.*.s/.b.*.t）：{mir}"
    );
    assert!(
        mir.matches("free(copy _").count() >= 3,
        "Box 部分移出后应 `free(copy _…)` 释放外壳：{mir}"
    );
    assert!(
        mir.matches("switch copy _").count() >= 10 && mir.matches("= const false").count() >= 4,
        "应有多个字段/整根守卫 switch 与 move 清 flag：{mir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R10 续：Box 路径条件 move 后的**覆盖**（内层 `p.b.s = new`、整 Box `p.b = box_new(..)`、Box 根 `b = box_new(..)`）
/// 旧值按 flag 守卫（不双 free；随后置 true）+ 边界负例：条件 move 后读/整 Box 移出后读/`drop` → E-USE-AFTER-MOVE；
/// B10-R6（GL-04a）起 `drop(p.b)`（P 的自有字段）允许；**B11-R3（R71）起经 Box 的字段** `drop(p.b.s)` 允许（Rust 允；见 drop_frontend::drop_box_field_b11r3）；`drop(*b)` 现允许（B11-R4；经 `&Box`/`&mut` 解引用仍拒）。
#[test]
fn box_path_conditional_move_overwrite_and_boundaries() {
    prepare("flags2");
    let home = target_home("flags2");
    let text = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}
struct Q {
    s: String,
    t: String,
    n: i64
}
struct P {
    b: Box<Q>,
    k: String
}
fn overwrite_inner(c: bool) i64 {
    let mut p: P = P(box_new(Q(string_from("aa"), string_from("bb"), 1i64)), string_from("cc"))
    if c {
        let x: String = p.b.s
        if string_len(x) != 2usize { return 1i64 }
    }
    p.b.s = string_from("zzz")
    if string_len(p.b.s) != 3usize { return 2i64 }
    return p.b.n
}
fn overwrite_box(c: bool) i64 {
    let mut p: P = P(box_new(Q(string_from("aa"), string_from("bb"), 1i64)), string_from("cc"))
    if c {
        let x: String = p.b.s
        if string_len(x) != 2usize { return 1i64 }
    }
    p.b = box_new(Q(string_from("yy"), string_from("ww"), 5i64))
    if string_len(p.b.s) != 2usize { return 2i64 }
    return p.b.n
}
fn overwrite_root(c: bool) i64 {
    let mut b: Box<Q> = box_new(Q(string_from("aa"), string_from("bb"), 1i64))
    if c {
        let x: String = b.s
        if string_len(x) != 2usize { return 1i64 }
    }
    b = box_new(Q(string_from("bbb"), string_from("ccc"), 3i64))
    if string_len(b.s) != 3usize { return 2i64 }
    return b.n
}
fn main() i64 {
    if overwrite_inner(false) != 1i64 { return 1i64 }
    if overwrite_inner(true) != 1i64 { return 2i64 }
    if overwrite_box(false) != 5i64 { return 3i64 }
    if overwrite_box(true) != 5i64 { return 4i64 }
    if overwrite_root(false) != 3i64 { return 5i64 }
    if overwrite_root(true) != 3i64 { return 6i64 }
    return 0i64
}
"#;
    let src = source("flags2", "box_field_flags_overwrite.man", text);
    let (exit, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "Box 路径覆盖旧值应两路 exit 0：{out}{err}");

    let cases = [
        (
            "use_field.man",
            r#"struct Q { s: String, t: String, n: i64 }
struct P { b: Box<Q>, k: String }
fn main() i64 {
    let p: P = P(box_new(Q(string_from("aa"), string_from("bb"), 1i64)), string_from("cc"))
    let c: bool = false
    if c { let x: String = p.b.s }
    return string_len(p.b.s) as i64
}
"#,
            "E-USE-AFTER-MOVE",
        ),
        (
            "use_root.man",
            r#"struct Q { s: String, t: String, n: i64 }
fn main() i64 {
    let b: Box<Q> = box_new(Q(string_from("aa"), string_from("bb"), 1i64))
    let c: bool = false
    if c { let x: String = b.s }
    return string_len(b.s) as i64
}
"#,
            "E-USE-AFTER-MOVE",
        ),
        (
            "whole_box_use.man",
            r#"struct Q { s: String, t: String, n: i64 }
struct P { b: Box<Q>, k: String }
fn main() i64 {
    let p: P = P(box_new(Q(string_from("aa"), string_from("bb"), 1i64)), string_from("cc"))
    let c: bool = false
    if c { let x: Box<Q> = p.b }
    return p.b.n
}
"#,
            "E-USE-AFTER-MOVE",
        ),
        (
            "drop_root.man",
            r#"struct Q { s: String, t: String, n: i64 }
fn main() i64 {
    let b: Box<Q> = box_new(Q(string_from("aa"), string_from("bb"), 1i64))
    let c: bool = false
    if c { let x: String = b.s }
    drop(b)
    return 0i64
}
"#,
            "E-USE-AFTER-MOVE",
        ),
        (
            // B11-R3（R71）：`drop(p.b.s)` 经 Box 字段现允许；B11-R4（R72）起 `drop(*b)`（Box 解引用移动；Rust 允）
            // 也允许（见 drop_frontend::drop_box_deref_b11r4）。经**共享引用 Box** 的解引用仍拒（Rust E0507）。
            "drop_deref_shared_box_ref_conservative.man",
            r#"struct Q { s: String, t: String, n: i64 }
fn main() i64 {
    let b: Box<Q> = box_new(Q(string_from("aa"), string_from("bb"), 1i64))
    let rb: &Box<Q> = &b
    drop(*rb)
    return 0i64
}
"#,
            "E-DROP-REF",
        ),
    ];
    for (name, body, code) in cases {
        let s = source("flags2", name, body);
        let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含诊断码 `{code}`：{err}");
    }
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R14（GL-11c/GAP-03 深路径）：**多级 `Box` 自动解引用 + `Box` 内数组/元组字段**——
/// `Box<Box<Q>>` 字段读/条件 move/覆盖/整根移动（`free(copy p.b.*)` 内层 + `free(copy p.b)` 外层）、
/// `Box<Box<(String,i64)>>.0`、`Box<[String;2]>` 常量下标条件 move/覆盖/兄弟读/整根移动（`drop(_2.arr.*[..])` + `free(copy _2.arr)`）、
/// `&Box<Q>` 字段读；`struct P { b: Box<Box<Q>>, k: i64 }` 结构体字段嵌套泛型 `>>,` 解析。
/// 两路 `--run` exit 0 + MIR 形状（双层 `free`、`.b.*.*.s)`、`.arr.*[`、flag 守卫）。
#[test]
fn nested_box_and_box_container_paths() {
    prepare("deep");
    let home = target_home("deep");
    let text = format!(
        r#"{HDR}
struct Q {{
    s: String,
    n: i64
}}
struct P {{
    b: Box<Box<Q>>,
    k: i64
}}
struct T {{
    t: Box<Box<(String, i64)>>,
    k: i64
}}
struct A {{
    arr: Box<[String; 2]>,
    k: i64
}}
fn box_box_field(c: bool) i64 {{
    let p: P = P(box_new(box_new(Q(string_from("aa"), 1i64))), 9i64)
    if c {{
        let x: String = p.b.s
        if string_len(x) != 2usize {{ return 1i64 }}
    }}
    return p.k
}}
fn box_box_overwrite(c: bool) i64 {{
    let mut p: P = P(box_new(box_new(Q(string_from("aa"), 1i64))), 9i64)
    if c {{
        let x: String = p.b.s
        if string_len(x) != 2usize {{ return 1i64 }}
    }}
    p.b.s = string_from("zzz")
    if string_len(p.b.s) != 3usize {{ return 2i64 }}
    return p.k
}}
fn box_box_root(c: bool) i64 {{
    let b: Box<Box<Q>> = box_new(box_new(Q(string_from("aa"), 1i64)))
    if c {{
        let x: String = b.s
        if string_len(x) != 2usize {{ return 1i64 }}
    }}
    return 0i64
}}
fn box_whole_move(c: bool) i64 {{
    let p: P = P(box_new(box_new(Q(string_from("aa"), 1i64))), 9i64)
    if c {{
        let x: Box<Box<Q>> = p.b
        if x.n != 1i64 {{ return 1i64 }}
    }}
    return p.k
}}
fn box_tuple_multi(c: bool) i64 {{
    let p: T = T(box_new(box_new((string_from("aa"), 1i64))), 9i64)
    if c {{
        let x: String = p.t.0
        if string_len(x) != 2usize {{ return 1i64 }}
    }}
    return p.k
}}
fn box_arr_elem(c: bool) i64 {{
    let p: A = A(box_new([string_from("aa"), string_from("bb")]), 9i64)
    if c {{
        let x: String = p.arr[0]
        if string_len(x) != 2usize {{ return 1i64 }}
    }}
    return p.k
}}
fn box_arr_overwrite(c: bool) i64 {{
    let mut p: A = A(box_new([string_from("aa"), string_from("bb")]), 9i64)
    if c {{
        let x: String = p.arr[0]
        if string_len(x) != 2usize {{ return 1i64 }}
    }}
    p.arr[0] = string_from("zzz")
    if string_len(p.arr[0]) != 3usize {{ return 2i64 }}
    if string_len(p.arr[1]) != 2usize {{ return 3i64 }}
    return p.k
}}
fn box_arr_sibling(c: bool) i64 {{
    let p: A = A(box_new([string_from("aa"), string_from("bb")]), 9i64)
    if c {{
        let x: String = p.arr[0]
        if string_len(x) != 2usize {{ return 1i64 }}
    }}
    return string_len(p.arr[1]) as i64 + p.k
}}
fn box_arr_whole(c: bool) i64 {{
    let p: A = A(box_new([string_from("aa"), string_from("bb")]), 9i64)
    if c {{
        let x: Box<[String; 2]> = p.arr
        if string_len(x[0]) != 2usize {{ return 1i64 }}
    }}
    return p.k
}}
fn box_ref_box() i64 {{
    let p: P = P(box_new(box_new(Q(string_from("aa"), 1i64))), 9i64)
    let r: &Box<Box<Q>> = &p.b
    if string_len(r.s) != 2usize {{ return 1i64 }}
    return p.k
}}
fn main() i64 {{
    if box_box_field(false) != 9i64 {{ return 1i64 }}
    if box_box_field(true) != 9i64 {{ return 2i64 }}
    if box_box_overwrite(false) != 9i64 {{ return 3i64 }}
    if box_box_overwrite(true) != 9i64 {{ return 4i64 }}
    if box_box_root(false) != 0i64 {{ return 5i64 }}
    if box_box_root(true) != 0i64 {{ return 6i64 }}
    if box_whole_move(false) != 9i64 {{ return 7i64 }}
    if box_whole_move(true) != 9i64 {{ return 8i64 }}
    if box_tuple_multi(false) != 9i64 {{ return 9i64 }}
    if box_tuple_multi(true) != 9i64 {{ return 10i64 }}
    if box_arr_elem(false) != 9i64 {{ return 11i64 }}
    if box_arr_elem(true) != 9i64 {{ return 12i64 }}
    if box_arr_overwrite(false) != 9i64 {{ return 13i64 }}
    if box_arr_overwrite(true) != 9i64 {{ return 14i64 }}
    if box_arr_sibling(false) != 11i64 {{ return 15i64 }}
    if box_arr_sibling(true) != 11i64 {{ return 16i64 }}
    if box_arr_whole(false) != 9i64 {{ return 17i64 }}
    if box_arr_whole(true) != 9i64 {{ return 18i64 }}
    if box_ref_box() != 9i64 {{ return 19i64 }}
    return 0i64
}}
"#,
        HDR = "#[panic_handler]\nfn on_panic() ! { loop { } }\n"
    );
    let src = source("deep", "deep_paths.man", &text);
    let ps = src.to_str().expect("utf8");
    let (c, out, err) = run_in(&home, &["--run", ps]);
    assert_eq!(c, Some(0), "多级 Box/Box 容器路径应两路 exit 0：{out}{err}");
    let (c2, mir, e2) = run_in(&home, &["--emit-mir", ps]);
    assert_eq!(c2, Some(0), "应能 --emit-mir：{e2}");
    assert!(
        mir.matches("free(copy _").count() >= 4,
        "多级 Box 应逐层 free 外壳（free(copy _…) ≥4）：{mir}"
    );
    assert!(
        mir.matches(".b.*.*.s)").count() >= 2,
        "`Box<Box<Q>>` 字段路径应为 `.b.*.*.s`：{mir}"
    );
    assert!(
        mir.matches(".arr.*[").count() >= 2,
        "`Box<[String;2]>` 元素路径应为 `.arr.*[`：{mir}"
    );
    assert!(
        mir.matches("switch copy _").count() >= 16,
        "应有元素/字段 flag 守卫 switch：{mir}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// B2-R14 续：多级 Box/Box 容器诊断与边界——`Box<Box<Q>>` 未知字段 → `E-FIELD-UNKNOWN`（`Box` 文案）；
/// `&Q` 未知字段 → `E-FIELD-UNKNOWN`（引用文案）；`Box<[String;2]>` 常量越界 → `E-INDEX-OOB`；
/// 条件字段 move 后读同字段 → `E-USE-AFTER-MOVE`（`p` 已 move/drop）；
/// 边界：`Box<[T;N]>` **动态下标** move 仍保守标整根（之后用 `p` 报 `E-USE-AFTER-MOVE`；不再用 `p` 时两路 run 0、不双 free）。
#[test]
fn nested_box_and_box_container_diagnostics() {
    prepare("deep_neg");
    let home = target_home("deep_neg");
    let hdr = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let cases = [
        (
            "unknown_box.man",
            format!("{hdr}struct Q {{ s: String }}\nstruct P {{ b: Box<Box<Q>>, k: i64 }}\nfn main() i64 {{\n    let p: P = P(box_new(box_new(Q(string_from(\"aa\")))), 9i64)\n    let x: i64 = p.b.nope\n    return x\n}}\n"),
            "E-FIELD-UNKNOWN",
            "`Box` 指向的类型没有字段",
        ),
        (
            "unknown_ref.man",
            format!("{hdr}struct Q {{ s: String }}\nfn main() i64 {{\n    let q: Q = Q(string_from(\"aa\"))\n    let r: &Q = &q\n    let x: i64 = r.nope\n    return x\n}}\n"),
            "E-FIELD-UNKNOWN",
            "引用指向的类型没有字段",
        ),
        (
            "oob_const.man",
            format!("{hdr}struct P {{ arr: Box<[String; 2]>, k: i64 }}\nfn main() i64 {{\n    let p: P = P(box_new([string_from(\"aa\"), string_from(\"bb\")]), 9i64)\n    let x: String = p.arr[2]\n    return 0i64\n}}\n"),
            "E-INDEX-OOB",
            "下标 2 越界",
        ),
        (
            "use_after.man",
            format!("{hdr}struct Q {{ s: String, n: i64 }}\nstruct P {{ b: Box<Box<Q>>, k: i64 }}\nfn main() i64 {{\n    let p: P = P(box_new(box_new(Q(string_from(\"aa\"), 1i64))), 9i64)\n    let c: bool = false\n    if c {{ let x: String = p.b.s }}\n    return string_len(p.b.s) as i64\n}}\n"),
            "E-USE-AFTER-MOVE",
            "`p` 已 move/drop",
        ),
    ];
    for (name, body, code, needle) in cases {
        let s = source("deep_neg", name, &body);
        let (c, _o, err) = run_in(&home, &["--check", s.to_str().expect("utf8")]);
        assert_eq!(c, Some(1), "[{name}] 应报错 exit 1：{err}");
        assert!(err.contains(code), "[{name}] 应含诊断码 `{code}`：{err}");
        assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
    }
    // B2-R18 起：动态下标 move 经 `Box<[T;N]>` 也走元素级 flag（`["arr","*","#k"]`）——两路 run 0、不双 free、
    // 其余元素守卫析构、兄弟 `p.k` 可用（见 array_elem_flags.rs::box_array_* 测试）；此处保留原用例做回归。
    let dyn_src = format!(
        "{hdr}struct P {{ arr: Box<[String; 2]>, k: i64 }}\nfn run(c: bool, i: usize) i64 {{\n    let p: P = P(box_new([string_from(\"aa\"), string_from(\"bb\")]), 9i64)\n    if c {{\n        let x: String = p.arr[i]\n        if string_len(x) != 2usize {{ return 1i64 }}\n    }}\n    return 0i64\n}}\nfn main() i64 {{\n    if run(false, 0usize) != 0i64 {{ return 1i64 }}\n    if run(true, 1usize) != 0i64 {{ return 2i64 }}\n    return 0i64\n}}\n"
    );
    let ds = source("deep_neg", "dyn_boundary.man", &dyn_src);
    let (dc, dout, derr) = run_in(&home, &["--run", ds.to_str().expect("utf8")]);
    assert_eq!(
        dc,
        Some(0),
        "动态下标 Box 数组（R18 元素 flag）应两路 run 0、不双 free：{dout}{derr}"
    );
    let _ = std::fs::remove_dir_all(&home);
}
