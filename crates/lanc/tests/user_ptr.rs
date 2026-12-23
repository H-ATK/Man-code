//! GAP-07 主线 R27（2026-12-19）：`UserPtr<T>` / `UserSlice<T>` 类型层第一刀——内核侧**用户地址句柄**。
//!
//! 语义（第一刀，边界如实）：
//! - `TyData::UserPtr(TyId)`：布局 `{ ptr }`（一个机器字）；`Copy`、无析构；同裸指针 **非 Send/非 Sync**；
//! - `TyData::UserSlice(TyId)`：布局 `{ ptr, len }`（胖指针，与切片同形）；`Copy`、无析构；非 Send/非 Sync；
//! - 构造/取地址：`user_ptr_from(addr)` / `user_ptr_addr(p)` / `user_slice_from(addr, len)`；
//!   `UserSlice` 只有内建 `.len` 字段；纯地址转换（`inttoptr`/`ptrtoint`/`insertvalue`），不校验；
//! - **不能直接解引用/索引/取字段/遍历**（`*p`、`p[i]`、`p.foo`、`for x in s` 全拒）——内核侧用户地址
//!   必须先 `copy_in`/`validate` 或建立页表映射；`copy_in/out` 与页表隔离、撤销/派生 = GAP-07 后续轮；
//! - `UserPtr`/`UserSlice` 不做隐式转换（不能 `as usize`、不能当 `*const T`、不能当 `usize` 用）——
//!   必须显式 `user_ptr_addr`；`Box<UserPtr<T>>` 拒绝（元素判据不允许用户地址藏进堆）；
//! - `#[no_alloc]`/ISR 下纯地址转换不涉及分配（正向用例覆盖）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir(tag: &str) -> PathBuf {
    std::env::temp_dir()
        .join(format!("lanc-user-ptr-{}", std::process::id()))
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
    let home = std::env::temp_dir().join(format!("lanc-user-ptr-home-{tag}"));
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

/// 正向：`UserPtr`/`UserSlice` 构造/取地址/`.len`/Copy/结构体字段/传参/返回；`#[no_alloc]` 纯地址转换；
/// 运行期地址往返（`user_ptr_from` → `user_ptr_addr`）与 `UserSlice.len` 值核对。
const USER_PTR_POSITIVE_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Req {
    buf: UserPtr<u8>,
    len: usize
}

fn id(p: UserPtr<u8>) UserPtr<u8> {
    return p
}

fn req_addr(r: Req) usize {
    return user_ptr_addr(r.buf) + r.len
}

#[no_alloc]
fn addr_roundtrip(a: usize) usize {
    let p: UserPtr<u8> = user_ptr_from(a)
    return user_ptr_addr(p)
}

fn main() i64 {
    let addr: usize = 4096usize
    let p: UserPtr<u8> = user_ptr_from(addr)
    if user_ptr_addr(p) != 4096usize { return 1i64 }
    // Copy：原句柄仍可用；传参/返回也按复制
    let q: UserPtr<u8> = p
    if user_ptr_addr(q) != addr || user_ptr_addr(p) != addr { return 2i64 }
    let r = id(p)
    if user_ptr_addr(r) != addr { return 3i64 }
    // UserSlice：{ptr,len}；`.len` 内建字段；Copy
    let s: UserSlice<u8> = user_slice_from(addr, 16usize)
    if s.len != 16usize { return 4i64 }
    let t: UserSlice<u8> = s
    if t.len != 16usize || s.len != 16usize { return 5i64 }
    // 空地址/零长度
    let z: usize = 0usize
    let np: UserPtr<u8> = user_ptr_from(z)
    if user_ptr_addr(np) != 0usize { return 6i64 }
    let es: UserSlice<u8> = user_slice_from(z, 0usize)
    if es.len != 0usize { return 7i64 }
    // 结构体字段 / 传参
    let rr = Req(p, 16usize)
    if req_addr(rr) != 4112usize { return 8i64 }
    // no_alloc 下纯地址转换不涉及分配
    if addr_roundtrip(addr) != addr { return 9i64 }
    return 0i64
}
"#;

#[test]
fn user_ptr_construct_addr_len_copy_and_roundtrip() {
    prepare("pos");
    let src = source("pos", "user_ptr_positive.man", USER_PTR_POSITIVE_SRC);
    let home = target_home("pos");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "UserPtr/UserSlice 正向用例应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 负向：不能直接解引用/索引/取字段/遍历/写 `.len`/`as`；构造与取地址的类型/arity；
/// 泛型元素无法推断；`Box<UserPtr>` 拒绝。
#[test]
fn user_ptr_deref_index_and_type_rules() {
    let header = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let cases: Vec<(&str, &str, &str, &str)> = vec![
        (
            "user_deref_ptr.man",
            "fn f(a: usize) {\n    let p: UserPtr<u8> = user_ptr_from(a)\n    let x = *p\n}\n",
            "E-UNSUPPORTED",
            "`UserPtr`/`UserSlice` 不能直接解引用",
        ),
        (
            "user_deref_write.man",
            "fn f(a: usize) {\n    let p: UserPtr<u8> = user_ptr_from(a)\n    *p = 1u8\n}\n",
            "E-UNSUPPORTED",
            "`UserPtr`/`UserSlice` 不能直接解引用",
        ),
        (
            "user_index_slice.man",
            "fn f(a: usize) {\n    let s: UserSlice<u8> = user_slice_from(a, 16usize)\n    let x = s[0]\n}\n",
            "E-TYPE-MISMATCH",
            "只有数组、切片和 `Vec` 能下标访问",
        ),
        (
            "user_index_ptr.man",
            "fn f(a: usize) {\n    let p: UserPtr<u8> = user_ptr_from(a)\n    let x = p[0]\n}\n",
            "E-TYPE-MISMATCH",
            "只有数组、切片和 `Vec` 能下标访问",
        ),
        (
            "user_ptr_field.man",
            "fn f(a: usize) {\n    let p: UserPtr<u8> = user_ptr_from(a)\n    let x = p.foo\n}\n",
            "E-UNSUPPORTED",
            "`UserPtr<T>` 没有字段",
        ),
        (
            "user_slice_field.man",
            "fn f(a: usize) {\n    let s: UserSlice<u8> = user_slice_from(a, 16usize)\n    let x = s.bar\n}\n",
            "E-UNSUPPORTED",
            "切片没有字段 `bar`",
        ),
        (
            "user_for_slice.man",
            "fn f(a: usize) {\n    let s: UserSlice<u8> = user_slice_from(a, 4usize)\n    for x in s {\n    }\n}\n",
            "E-UNSUPPORTED",
            "只能遍历切片、数组或 `Vec<T>`",
        ),
        (
            "user_mut_len.man",
            "fn f(a: usize) {\n    let mut s: UserSlice<u8> = user_slice_from(a, 4usize)\n    s.len = 8usize\n}\n",
            "E-NOT-A-PLACE",
            "左边不是可赋值的地点",
        ),
        (
            "user_ambiguous_ptr.man",
            "fn f(a: usize) {\n    let p = user_ptr_from(a)\n}\n",
            "E-INFER-AMBIGUOUS",
            "无法推断 `UserPtr<T>` 的元素类型",
        ),
        (
            "user_ambiguous_slice.man",
            "fn f(a: usize) {\n    let s = user_slice_from(a, 4usize)\n}\n",
            "E-INFER-AMBIGUOUS",
            "无法推断 `UserSlice<T>` 的元素类型",
        ),
        (
            "user_addr_nonptr.man",
            "fn f(a: usize) {\n    let x = user_ptr_addr(a)\n}\n",
            "E-TYPE-MISMATCH",
            "`user_ptr_addr` 的参数必须是 `UserPtr<T>`",
        ),
        (
            "user_addr_slice.man",
            "fn f(a: usize) {\n    let s: UserSlice<u8> = user_slice_from(a, 4usize)\n    let x = user_ptr_addr(s)\n}\n",
            "E-TYPE-MISMATCH",
            "`user_ptr_addr` 的参数必须是 `UserPtr<T>`",
        ),
        (
            "user_from_nonusize.man",
            "fn f(x: i64) {\n    let p: UserPtr<u8> = user_ptr_from(x)\n}\n",
            "E-TYPE-MISMATCH",
            "`user_ptr_from` 的地址需要",
        ),
        (
            "user_slice_arity.man",
            "fn f(a: usize) {\n    let s: UserSlice<u8> = user_slice_from(a)\n}\n",
            "E-CALL-ARITY",
            "`user_slice_from` 需要 2 个参数",
        ),
        (
            "user_cast_as_usize.man",
            "fn f(a: usize) {\n    let p: UserPtr<u8> = user_ptr_from(a)\n    let x = p as usize\n}\n",
            "E-CAST-INVALID",
            "不能 `as` 成",
        ),
        (
            "user_box_userptr.man",
            "fn f(a: usize) {\n    let p: UserPtr<u8> = user_ptr_from(a)\n    let b: Box<UserPtr<u8>> = box_new(p)\n}\n",
            "E-UNSUPPORTED",
            "`Box<T>` 暂不支持元素 `UserPtr<u8>`",
        ),
    ];
    prepare("rules");
    for (name, body, code, needle) in cases {
        let src = source("rules", name, &format!("{header}{body}"));
        let (exit, _out, err) = run_in(
            &target_home("rules"),
            &["--check", src.to_str().expect("utf8")],
        );
        assert_eq!(exit, Some(1), "[{name}] 应被拒绝：{err}");
        assert!(err.contains(code), "[{name}] 应为 {code}：{err}");
        assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
    }
}

/// 隔离：`UserPtr`/`UserSlice` 不做隐式转换——不能当 `*const T`/`usize`/元素类型不符；
/// 不能把 `usize` 直接当句柄；也不能把 `&[u8]` 当 `UserSlice<u8>`（显式 `user_slice_from` 才构造）。
#[test]
fn user_ptr_does_not_implicitly_convert() {
    let header = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let cases: Vec<(&str, &str, &str, &str)> = vec![
        (
            "user_ptr_to_raw.man",
            "fn take(p: *const u8) {\n}\nfn f(a: usize) {\n    let p: UserPtr<u8> = user_ptr_from(a)\n    take(p)\n}\n",
            "E-TYPE-MISMATCH",
            "实参需要 `*const u8`",
        ),
        (
            "user_ptr_as_usize_let.man",
            "fn f(a: usize) {\n    let p: UserPtr<u8> = user_ptr_from(a)\n    let x: usize = p\n}\n",
            "E-TYPE-MISMATCH",
            "初始值需要 `u64`",
        ),
        (
            "user_usize_as_ptr.man",
            "fn f(a: usize) {\n    let p: UserPtr<u8> = a\n}\n",
            "E-TYPE-MISMATCH",
            "初始值需要 `UserPtr<u8>`",
        ),
        (
            "user_ptr_elem_mismatch.man",
            "fn f(a: usize) {\n    let p: UserPtr<u8> = user_ptr_from(a)\n    let q: UserPtr<u16> = p\n}\n",
            "E-TYPE-MISMATCH",
            "初始值需要 `UserPtr<u16>`",
        ),
        (
            "user_slice_from_slice.man",
            "fn f(a: [u8; 4]) {\n    let s: UserSlice<u8> = a\n}\n",
            "E-TYPE-MISMATCH",
            "初始值需要 `UserSlice<u8>`",
        ),
    ];
    prepare("iso");
    for (name, body, code, needle) in cases {
        let src = source("iso", name, &format!("{header}{body}"));
        let (exit, _out, err) = run_in(
            &target_home("isolation"),
            &["--check", src.to_str().expect("utf8")],
        );
        assert_eq!(exit, Some(1), "[{name}] 应被拒绝：{err}");
        assert!(err.contains(code), "[{name}] 应为 {code}：{err}");
        assert!(err.contains(needle), "[{name}] 诊断应含「{needle}」：{err}");
    }
}
