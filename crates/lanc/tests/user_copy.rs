//! GAP-07 主线 R28（2026-12-19）：`user_copy_in` / `user_copy_out`——显式安全拷贝边界（内核缓冲 ↔ 用户内存）。
//!
//! 语义（第一刀，边界如实）：
//! - `user_copy_in(buf: &mut [T], s: UserSlice<T>) -> usize`：把 `min(s.len, buf.len)` 个**可复制纯数据**
//!   元素从用户内存拷进内核缓冲，返回拷贝的元素数；
//! - `user_copy_out(s: UserSlice<T>, src: &[T]) -> usize`：内核缓冲 → 用户内存，同样按 `min` 夹取；
//! - 两端都是 `{ ptr, len }` 切片；codegen 调 `@__man_user_copy(dst, src, ulen, klen, esz)`（逐字节、
//!   按元素布局 stride），**长度夹取在运行期**（用户给的 len 大于内核缓冲时只写/读缓冲长度；反之只拷用户长度）；
//! - 元素判据 `user_copy_elem_ok` = 可复制纯数据（标量/Unit/数组/元组/纯数据 struct·enum 递归）；
//!   **拒绝** `String`/`Vec`/`Box`/`UserPtr`/`UserSlice`/引用/指针/函数指针/切片/令牌/原子/共享单元
//!   ——不能把堆资源/能力/借用从用户内存“搬”进内核；
//! - **必须 `unsafe`**：当前没有页表/故障处理/地址范围校验（用户地址合法性未验证；坏地址会 UB）——
//!   这是显式边界；`validate`/页表隔离/Cap 撤销/派生 = GAP-07 后续轮；
//! - `#[no_alloc]`/ISR 下允许（纯拷贝，不分配；`dce` 视为有副作用不可删）。
//!
//! 宿主测试用本地数组模拟“用户内存”，通过 `(&arr[0] as *const T) as usize` 取地址构造 `UserSlice`；
//! 真实内核里该地址来自用户态，且需要页表/validate（尚未实现）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir(tag: &str) -> PathBuf {
    std::env::temp_dir().join("lanc-user-copy").join(tag)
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
    let home = std::env::temp_dir().join(format!("lanc-user-copy-home-{tag}"));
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

/// 正向：`user_copy_in`/`user_copy_out` 往返、`min` 夹取（用户短/缓冲短）、`i64`/`u8`/纯数据 `Pair`
/// 元素（stride 校验）、`&mut [T; N]` → `&mut [T]` 与 `&[T; N]` → `&[T]` 自动切片、`#[no_alloc]` 允许。
const USER_COPY_POSITIVE_SRC: &str = r#"
#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct Pair {
    a: i64,
    b: i64
}

#[no_alloc]
fn no_alloc_copy(a: usize) usize {
    let s: UserSlice<u8> = user_slice_from(a, 4usize)
    let mut b: [u8; 4] = [0u8; 4]
    let mut n: usize = 0usize
    unsafe { n = user_copy_in(&mut b, s) }
    return n
}

fn main() i64 {
    // 模拟用户内存：宿主测试里用本地数组
    let mut user: [i64; 4] = [11i64, 22i64, 33i64, 44i64]
    let base: usize = (&user[0] as *const i64) as usize
    let s: UserSlice<i64> = user_slice_from(base, 4usize)
    let mut kb: [i64; 4] = [0i64, 0i64, 0i64, 0i64]
    let mut n: usize = 0usize
    unsafe { n = user_copy_in(&mut kb, s) }
    if n != 4usize { return 1i64 }
    if kb[0] != 11i64 || kb[3] != 44i64 { return 2i64 }

    // 夹取到用户长度：用户 2 个元素，缓冲 4 个
    let mut kb2: [i64; 4] = [9i64, 9i64, 9i64, 9i64]
    let s2: UserSlice<i64> = user_slice_from(base, 2usize)
    let mut n2: usize = 0usize
    unsafe { n2 = user_copy_in(&mut kb2, s2) }
    if n2 != 2usize || kb2[0] != 11i64 || kb2[1] != 22i64 || kb2[2] != 9i64 { return 3i64 }

    // 内核 → 用户（夹取到用户长度 2）
    let mut ko: [i64; 3] = [7i64, 8i64, 9i64]
    let s3: UserSlice<i64> = user_slice_from(base, 2usize)
    let mut m: usize = 0usize
    unsafe { m = user_copy_out(s3, &ko) }
    if m != 2usize { return 4i64 }
    if user[0] != 7i64 || user[1] != 8i64 || user[2] != 33i64 { return 5i64 }

    // 纯数据 struct 元素（stride = 16）
    let mut up: [Pair; 2] = [Pair(1i64, 2i64), Pair(3i64, 4i64)]
    let pbase: usize = (&up[0] as *const Pair) as usize
    let ps: UserSlice<Pair> = user_slice_from(pbase, 2usize)
    let mut kp: [Pair; 2] = [Pair(0i64, 0i64), Pair(0i64, 0i64)]
    let mut np: usize = 0usize
    unsafe { np = user_copy_in(&mut kp, ps) }
    if np != 2usize || kp[0].a != 1i64 || kp[1].b != 4i64 { return 6i64 }
    let mut kp2: [Pair; 2] = [Pair(5i64, 6i64), Pair(7i64, 8i64)]
    let ps2: UserSlice<Pair> = user_slice_from(pbase, 2usize)
    let mut mp: usize = 0usize
    unsafe { mp = user_copy_out(ps2, &kp2) }
    if mp != 2usize || up[0].a != 5i64 || up[1].b != 8i64 { return 7i64 }

    // 夹取到内核缓冲长度：用户 5 个 u8，缓冲 4 个 → 4
    let mut ub: [u8; 5] = [1u8, 2u8, 3u8, 4u8, 5u8]
    let ubase: usize = (&ub[0] as *const u8) as usize
    let us: UserSlice<u8> = user_slice_from(ubase, 5usize)
    let mut kb8: [u8; 4] = [0u8; 4]
    let mut n8: usize = 0usize
    unsafe { n8 = user_copy_in(&mut kb8, us) }
    if n8 != 4usize || kb8[3] != 4u8 { return 8i64 }

    return 0i64
}
"#;

#[test]
fn user_copy_in_out_roundtrip_and_clamp() {
    prepare("pos");
    let src = source("pos", "user_copy_positive.man", USER_COPY_POSITIVE_SRC);
    let home = target_home("pos");
    let (exit, out, err) = run_in(&home, &["--check", src.to_str().expect("utf8")]);
    assert_eq!(exit, Some(0), "--check 应通过：stdout={out} stderr={err}");
    let (code, out, err) = run_in(&home, &["--run", src.to_str().expect("utf8")]);
    assert_eq!(
        code,
        Some(0),
        "user_copy 正向用例应运行返回 0：stdout={out} stderr={err}"
    );
    let _ = std::fs::remove_dir_all(&home);
}

/// 负向：必须 `unsafe`；两端类型（`&mut [T]` / `UserSlice<T>` / `&[T]`）与 arity；元素判据；
/// 结果类型（usize）；元素不一致。
#[test]
fn user_copy_requires_unsafe_and_type_rules() {
    let header = "#[panic_handler]\nfn on_panic() ! { loop { } }\n";
    let cases: Vec<(&str, &str, &str, &str)> = vec![
        (
            "user_copy_in_no_unsafe.man",
            "fn f(a: usize) {\n    let s: UserSlice<i64> = user_slice_from(a, 4usize)\n    let mut kb: [i64; 4] = [0i64, 0i64, 0i64, 0i64]\n    let mut n: usize = 0usize\n    n = user_copy_in(&mut kb, s)\n}\n",
            "E-UNSAFE-REQUIRED",
            "`user_copy_in` 必须在 `unsafe` 块内调用",
        ),
        (
            "user_copy_out_no_unsafe.man",
            "fn f(a: usize) {\n    let s: UserSlice<i64> = user_slice_from(a, 4usize)\n    let ko: [i64; 2] = [1i64, 2i64]\n    let mut n: usize = 0usize\n    n = user_copy_out(s, &ko)\n}\n",
            "E-UNSAFE-REQUIRED",
            "`user_copy_out` 必须在 `unsafe` 块内调用",
        ),
        (
            "user_copy_in_dst_value.man",
            "fn f(a: usize) {\n    let s: UserSlice<i64> = user_slice_from(a, 4usize)\n    let kb: [i64; 4] = [0i64, 0i64, 0i64, 0i64]\n    let mut n: usize = 0usize\n    unsafe { n = user_copy_in(kb, s) }\n}\n",
            "E-TYPE-MISMATCH",
            "`user_copy_in` 的缓冲区需要 `&mut [i64]`",
        ),
        (
            "user_copy_in_dst_immut.man",
            "fn f(a: usize) {\n    let s: UserSlice<i64> = user_slice_from(a, 4usize)\n    let kb: [i64; 4] = [0i64, 0i64, 0i64, 0i64]\n    let mut n: usize = 0usize\n    unsafe { n = user_copy_in(&kb, s) }\n}\n",
            "E-TYPE-MISMATCH",
            "`user_copy_in` 的缓冲区需要 `&mut [i64]`",
        ),
        (
            "user_copy_in_src_userptr.man",
            "fn f(a: usize) {\n    let p: UserPtr<i64> = user_ptr_from(a)\n    let mut kb: [i64; 4] = [0i64, 0i64, 0i64, 0i64]\n    let mut n: usize = 0usize\n    unsafe { n = user_copy_in(&mut kb, p) }\n}\n",
            "E-TYPE-MISMATCH",
            "`user_copy_in` 的第二个参数必须是 `UserSlice<T>`",
        ),
        (
            "user_copy_in_elem_mismatch.man",
            "fn f(a: usize) {\n    let s: UserSlice<u8> = user_slice_from(a, 4usize)\n    let mut kb: [i64; 4] = [0i64, 0i64, 0i64, 0i64]\n    let mut n: usize = 0usize\n    unsafe { n = user_copy_in(&mut kb, s) }\n}\n",
            "E-TYPE-MISMATCH",
            "`user_copy_in` 的缓冲区需要 `&mut [u8]`",
        ),
        (
            "user_copy_out_dst_userptr.man",
            "fn f(a: usize) {\n    let p: UserPtr<i64> = user_ptr_from(a)\n    let ko: [i64; 2] = [1i64, 2i64]\n    let mut n: usize = 0usize\n    unsafe { n = user_copy_out(p, &ko) }\n}\n",
            "E-TYPE-MISMATCH",
            "`user_copy_out` 的第一个参数必须是 `UserSlice<T>`",
        ),
        (
            "user_copy_out_src_value.man",
            "fn f(a: usize) {\n    let s: UserSlice<i64> = user_slice_from(a, 2usize)\n    let ko: [i64; 2] = [1i64, 2i64]\n    let mut n: usize = 0usize\n    unsafe { n = user_copy_out(s, ko) }\n}\n",
            "E-TYPE-MISMATCH",
            "`user_copy_out` 的源需要 `&[i64]`",
        ),
        (
            "user_copy_elem_userptr.man",
            "fn f(a: usize) {\n    let p: UserPtr<i64> = user_ptr_from(a)\n    let s: UserSlice<UserPtr<i64>> = user_slice_from(a, 1usize)\n    let mut kb: [UserPtr<i64>; 1] = [p]\n    let mut n: usize = 0usize\n    unsafe { n = user_copy_in(&mut kb, s) }\n}\n",
            "E-UNSUPPORTED",
            "元素只支持可复制纯数据",
        ),
        (
            "user_copy_elem_string.man",
            "fn f(a: usize) {\n    let s: UserSlice<String> = user_slice_from(a, 1usize)\n    let mut kb: [String; 1] = [string_from(\"x\")]\n    let mut n: usize = 0usize\n    unsafe { n = user_copy_in(&mut kb, s) }\n}\n",
            "E-UNSUPPORTED",
            "元素只支持可复制纯数据（不含 String/Vec/Box/UserPtr/引用/指针/函数指针/令牌）",
        ),
        (
            "user_copy_in_arity.man",
            "fn f(a: usize) {\n    let s: UserSlice<i64> = user_slice_from(a, 2usize)\n    let mut kb: [i64; 2] = [0i64, 0i64]\n    let mut n: usize = 0usize\n    unsafe { n = user_copy_in(&mut kb) }\n}\n",
            "E-CALL-ARITY",
            "`user_copy_in` 需要 2 个参数",
        ),
        (
            "user_copy_out_arity.man",
            "fn f(a: usize) {\n    let s: UserSlice<i64> = user_slice_from(a, 2usize)\n    let mut n: usize = 0usize\n    unsafe { n = user_copy_out(s) }\n}\n",
            "E-CALL-ARITY",
            "`user_copy_out` 需要 2 个参数",
        ),
        (
            "user_copy_ret_i64.man",
            "fn f(a: usize) {\n    let s: UserSlice<i64> = user_slice_from(a, 2usize)\n    let mut kb: [i64; 2] = [0i64, 0i64]\n    let mut n: i64 = 0i64\n    unsafe { n = user_copy_in(&mut kb, s) }\n}\n",
            "E-TYPE-MISMATCH",
            "`user_copy_in` 的结果需要 `i64`",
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
