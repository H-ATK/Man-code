//! GL-04f（GAP-33 F8 / GAP-19）：开区间切片 `s[i..]` / `s[..j]` / `s[..]`。
//!
//! 语义（2027-01-01）：
//! - 缺省 start 去糖为 `0`；缺省 end 由 base 的 len 取（不引入隐藏调用/分配）：
//!   `&str`/`String`/`&String` 按字节、`Vec<T>`/`&[T]` 按元素、`[T; N]` 取 N；
//! - 仍走既有切片 helper 的边界检查：`start <= end <= len` 且（str）UTF-8 字符边界，越界 panic；
//! - 覆盖 `&str`/`String`/`&String`/数组/Vec/`&[T]`/`&arr[..]`/`&mut m[..]`；空区间 `s[len..]`/`s[..0]` 合法；
//! - 下标仍须 `usize`；非切片基/类型错误/可变切片借用冲突保持原诊断。
use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn prepare(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-openslice-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn target_home(tag: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("lanc-openslice-home-{tag}"));
    let _ = std::fs::remove_dir_all(&home);
    home
}

/// 越界/逆序切片在 helper 里 panic → 调 `exit(7)` 观测（避免无限循环的 panic handler）。
const HDR: &str =
    "#[panic_handler]\nfn on_panic() ! { exit(7i32) loop { } }\nextern \"C\" fn exit(code: i32)\n";

fn run_args(tag: &str, body: &str, extra: &[&str]) -> (Option<i32>, String, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = target_home(tag);
    let mut args: Vec<&str> = extra.to_vec();
    args.push("--run");
    args.push(p.to_str().expect("utf8"));
    let out = Command::new(lanc())
        .args(&args)
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc --run");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn run(tag: &str, body: &str) -> (Option<i32>, String, String) {
    run_args(tag, body, &[])
}

fn run_opt(tag: &str, body: &str, opt: &str) -> (Option<i32>, String, String) {
    run_args(tag, body, &[opt])
}

fn check(tag: &str, body: &str) -> (Option<i32>, String) {
    let dir = prepare(tag);
    let p = dir.join("t.man");
    std::fs::write(&p, format!("{HDR}{body}")).expect("写源码");
    let home = target_home(tag);
    let out = Command::new(lanc())
        .args(["--check", p.to_str().expect("utf8")])
        .env("MAN_HOME", &home)
        .stdin(std::process::Stdio::null())
        .output()
        .expect("跑 lanc --check");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

/// `&str`/`String`/`&String`：三种开区间形式、空区间、直接 `@{s[2..4]}`，并与显式终点结果一致。
#[test]
fn open_slice_str_string_matches_explicit_forms() {
    let body = r#"
fn main() i64 {
    let s = "hello"
    let a = s[2..]
    let b = s[..3]
    let c = s[..]
    let d = s[1..]
    let e1 = s[5..]
    let e2 = s[..0]
    if a != s[2..5] { return 1i64 }
    if b != s[0..3] { return 2i64 }
    if c != s[0..5] { return 3i64 }
    if d != s[1..5] { return 4i64 }
    print("a=@{a} b=@{b} c=@{c} d=@{d} e1=[@{e1}] e2=[@{e2}] direct=@{s[2..4]}\n")
    let st: String = string_from("world")
    let u = st[2..]
    let v = st[..4]
    let w = st[..]
    let sr: &String = &st
    let sr2 = sr[1..]
    if u != st[2..5] { return 5i64 }
    if v != st[0..4] { return 6i64 }
    if w != st[..] { return 7i64 }
    print("u=@{u} v=@{v} w=@{w} sr=@{sr2}\n")
    return 0i64
}
"#;
    let (c, out, err) = run("str", body);
    assert_eq!(c, Some(0), "开区间 str/String 切片应成功：{out}{err}");
    assert!(
        out.contains("a=llo b=hel c=hello d=ello e1=[] e2=[] direct=ll"),
        "str 开区间输出不对：{out:?}"
    );
    assert!(
        out.contains("u=rld v=worl w=world sr=orld"),
        "String/&String 开区间输出不对：{out:?}"
    );
    let (c2, out2, err2) = run_opt("str_o2", body, "-O2");
    assert_eq!(c2, Some(0), "-O2 开区间 str 切片应成功：{out2}{err2}");
    assert!(
        out2.contains("a=llo b=hel c=hello d=ello e1=[] e2=[] direct=ll"),
        "-O2 str 开区间输出不对：{out2:?}"
    );
}

/// 数组/Vec/`&[T]`/`&arr[..]`/`&mut m[1..]`/`&mut m2[..]`：取 len 终点、可变切片写入与 NLL 读回。
#[test]
fn open_slice_array_vec_slice_and_mutation() {
    let body = r#"
fn main() i64 {
    let arr: [i64; 5] = [10i64, 20i64, 30i64, 40i64, 50i64]
    let x = arr[2..]
    let y = arr[..2]
    let z = arr[..]
    print("x0=@{x[0]} x2=@{x[2]} y1=@{y[1]} z4=@{z[4]}\n")
    let mut vv: Vec<i64> = vec_new()
    vec_push(vv, 1i64)
    vec_push(vv, 2i64)
    vec_push(vv, 3i64)
    let p = vv[1..]
    let q = vv[..2]
    let r = vv[..]
    print("p0=@{p[0]} p1=@{p[1]} q1=@{q[1]} r2=@{r[2]}\n")
    let sl: &[i64] = arr[..]
    let sl2 = sl[1..]
    let sl3 = sl[..2]
    let sl4 = sl[..]
    print("sl2=@{sl2[0]} sl3=@{sl3[1]} sl4=@{sl4[4]}\n")
    let ra = &arr[..]
    print("ra0=@{ra[0]} ra3=@{ra[3]}\n")
    let mut m: [i64; 4] = [1i64, 2i64, 3i64, 4i64]
    let ms: &mut [i64] = &mut m[1..]
    ms[0] = 99i64
    print("ms0=@{ms[0]} ms1=@{ms[1]}\n")
    print("m1=@{m[1]}\n")
    let mut m2: [i64; 4] = [1i64, 2i64, 3i64, 4i64]
    let ms2: &mut [i64] = &mut m2[..]
    ms2[3] = 77i64
    print("ms3=@{ms2[3]}\n")
    print("m3=@{m2[3]}\n")
    return 0i64
}
"#;
    let (c, out, err) = run("arr", body);
    assert_eq!(c, Some(0), "开区间数组/Vec 切片应成功：{out}{err}");
    assert!(
        out.contains("x0=30 x2=50 y1=20 z4=50"),
        "数组开区间输出不对：{out:?}"
    );
    assert!(
        out.contains("p0=2 p1=3 q1=2 r2=3"),
        "Vec 开区间输出不对：{out:?}"
    );
    assert!(
        out.contains("sl2=20 sl3=20 sl4=50"),
        "&[T] 开区间输出不对：{out:?}"
    );
    assert!(out.contains("ra0=10 ra3=40"), "&arr[..] 输出不对：{out:?}");
    assert!(
        out.contains("ms0=99 ms1=3") && out.contains("m1=99"),
        "&mut m[1..] 写入/读回不对：{out:?}"
    );
    assert!(
        out.contains("ms3=77") && out.contains("m3=77"),
        "&mut m2[..] 写入/读回不对：{out:?}"
    );
    let (c2, out2, err2) = run_opt("arr_o2", body, "-O2");
    assert_eq!(c2, Some(0), "-O2 开区间数组/Vec 切片应成功：{out2}{err2}");
    assert!(
        out2.contains("x0=30 x2=50 y1=20 z4=50") && out2.contains("ms3=77"),
        "-O2 输出不对：{out2:?}"
    );
}

/// 缺省 end 取 len 后仍走 helper 边界检查：start/end 越界在运行期 panic（exit 7），O0/O2 一致。
#[test]
fn open_slice_out_of_range_traps() {
    let cases = [
        (
            "str_start",
            "fn main() i64 {\n    let s = \"abc\"\n    let t = s[4..]\n    print(\"@{t}\")\n    return 0i64\n}\n",
        ),
        (
            "str_end",
            "fn main() i64 {\n    let s = \"abc\"\n    let t = s[..4]\n    print(\"@{t}\")\n    return 0i64\n}\n",
        ),
        (
            "str_boundary",
            "fn main() i64 {\n    let s = \"é\"\n    let t = s[1..]\n    print(\"@{t}\")\n    return 0i64\n}\n",
        ),
        (
            "arr_start",
            "fn main() i64 {\n    let a: [i64; 3] = [1i64, 2i64, 3i64]\n    let t = a[4..]\n    print(\"@{t[0]}\")\n    return 0i64\n}\n",
        ),
        (
            "arr_end",
            "fn main() i64 {\n    let a: [i64; 3] = [1i64, 2i64, 3i64]\n    let t = a[..4]\n    print(\"@{t[0]}\")\n    return 0i64\n}\n",
        ),
        (
            "vec_start",
            "fn main() i64 {\n    let mut v: Vec<i64> = vec_new()\n    vec_push(v, 1i64)\n    let t = v[2..]\n    print(\"@{t[0]}\")\n    return 0i64\n}\n",
        ),
    ];
    for (tag, body) in cases {
        let (c, out, err) = run(tag, body);
        assert_eq!(
            c,
            Some(7),
            "[{tag}] 越界开区间切片应 panic（exit 7）：out={out:?} err={err}"
        );
        assert!(out.is_empty(), "[{tag}] panic 前不应有输出：{out:?}");
    }
    for (tag, body) in &cases[..1] {
        let (c, out, err) = run_opt(&format!("{tag}_o2"), body, "-O2");
        assert_eq!(
            c,
            Some(7),
            "[{tag}] -O2 越界仍应 panic：out={out:?} err={err}"
        );
    }
}

/// 开区间边界仍按既有规则报错：下标须 `usize`、基须可切片、空 `[]` 语法错、可变切片借用冲突。
#[test]
fn open_slice_rejects_bad_bounds_and_borrow() {
    let cases = [
        (
            "start_i64",
            "fn f() {\n    let s = \"abc\"\n    let i: i64 = 1i64\n    let t = s[i..]\n}\n",
            "E-UNSUPPORTED",
        ),
        (
            "end_i32",
            "fn f() {\n    let s = \"abc\"\n    let j: i32 = 2i32\n    let t = s[..j]\n}\n",
            "E-UNSUPPORTED",
        ),
        (
            "bad_base",
            "fn f() {\n    let t = 5i64[..]\n}\n",
            "E-TYPE-MISMATCH",
        ),
        (
            "empty_index",
            "fn f() {\n    let s = \"abc\"\n    let t = s[]\n}\n",
            "E-PARSE-EXPR",
        ),
        (
            "mut_slice_borrow",
            "fn f() {\n    let mut a: [i64; 3] = [1i64, 2i64, 3i64]\n    let r: &mut [i64] = &mut a[1..]\n    let x = a[0]\n    let y = r[0]\n}\n",
            "E-BORROW-CONFLICT",
        ),
    ];
    for (tag, body, want) in cases {
        let (c, err) = check(tag, body);
        assert_eq!(c, Some(1), "[{tag}] 应报错：{err}");
        assert!(err.contains(want), "[{tag}] 应报 {want}，实际：{err}");
    }
}
