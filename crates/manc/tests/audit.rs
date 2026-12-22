//! 健壮性审计：
//! - 随机输入不 panic（自举前必须证明编译器不会崩）
//! - 生成的 IR 能被 `llvm-as` 接受（比 clang 报错更早暴露非法 IR）
//! - 文件系统边界给出友好退出码

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

fn manc() -> Command {
    Command::new(env!("CARGO_BIN_EXE_manc"))
}

fn examples(name: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name)
        .to_string_lossy()
        .into_owned()
}

fn tool_exists(tool: &str) -> bool {
    Command::new(tool)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// 第 264 轮（P-18，待修专项）：运行编译产物。CI 上曾偶发“编译成功但运行产物 stdout 为空/
/// 进程瞬时失败”（旧 `manc` 测试；疑似 Defender 扫描或进程启动瞬时问题），导致误红。
/// 对“stdout 与 stderr 都为空”的静默结果做有限重试（最多 5 次、间隔 200ms）；其余结果原样返回，
/// 不掩盖真正的输出错误。启动失败也重试后带 exe 路径报错。
fn run_built(exe: &Path) -> Output {
    let mut last: Option<String> = None;
    for attempt in 0..5 {
        match Command::new(exe).output() {
            Ok(out) => {
                if !out.stdout.is_empty() || !out.stderr.is_empty() {
                    return out;
                }
                last = Some(format!("静默退出（退出码 {:?}）", out.status.code()));
                if attempt == 4 {
                    return out;
                }
            }
            Err(e) => {
                last = Some(format!("无法启动产物：{e}"));
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    panic!(
        "运行产物失败（已重试 5 次）：{}；exe={}",
        last.unwrap_or_default(),
        exe.display()
    );
}

fn xorshift(state: &mut u64) -> u64 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

// ---------------------------------------------------------------- 随机输入

#[test]
fn random_bytes_never_panic() {
    // 覆盖词法、语法、语义、代码生成四层
    let alphabet: Vec<char> = "ab xy_@#\"\\{}()[]+-*/%=<>,.:;!?&|^~\n\r\t 0123456789中文😀"
        .chars()
        .collect();

    let mut state = 0x2545_F491_4F6C_DD1Du64;

    for _ in 0..2000 {
        let len = (xorshift(&mut state) % 64) as usize;
        let text: String = (0..len)
            .map(|_| alphabet[(xorshift(&mut state) as usize) % alphabet.len()])
            .collect();

        let (program, _) = man_frontend::parse_program(&text);
        let _ = man_sema::analyze(&program);
        let _ = man_codegen_llvm::generate(&program, "fuzz.man");
    }
}

#[test]
fn pathological_but_valid_sources_do_not_panic() {
    // 深括号
    let deep = format!("print {}1{}\n", "(".repeat(200), ")".repeat(200));
    let (program, diags) = man_frontend::parse_program(&deep);
    assert!(diags.is_empty(), "{diags:#?}");
    let _ = man_sema::analyze(&program);

    // 长标识符
    let long = format!("let {}a = 1\nprint {}a\n", "x".repeat(500), "x".repeat(500));
    let (program, diags) = man_frontend::parse_program(&long);
    assert!(diags.is_empty(), "{diags:#?}");
    let _ = man_sema::analyze(&program);

    // 超长字符串（含非 ASCII）
    let big = format!("print \"{}\"\n", "中".repeat(2000));
    let (program, diags) = man_frontend::parse_program(&big);
    assert!(diags.is_empty(), "{diags:#?}");
    let _ = man_sema::analyze(&program);
    let _ = man_codegen_llvm::generate(&program, "big.man");
}

// ---------------------------------------------------------------- IR 合法性

#[test]
fn generated_ir_passes_llvm_as() {
    if !tool_exists("llvm-as") {
        eprintln!("跳过：这台机器上没有 llvm-as");
        return;
    }

    let dir = std::env::temp_dir().join(format!("manc-llvm-as-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    for name in [
        "hello.man",
        "interp.man",
        "fn.man",
        "loop.man",
        "budget.man",
    ] {
        let out = manc()
            .args(["--emit=ir", &examples(name)])
            .output()
            .expect("启动 manc 失败");
        assert_eq!(
            out.status.code(),
            Some(0),
            "{name} 生成 IR 失败: {}",
            String::from_utf8_lossy(&out.stderr)
        );

        let ir_path = dir.join(format!("{name}.ll"));
        std::fs::write(&ir_path, &out.stdout).unwrap();

        let checked = Command::new("llvm-as")
            .arg(&ir_path)
            .arg("-o")
            .arg(dir.join(format!("{name}.bc")))
            .output()
            .expect("启动 llvm-as 失败");

        assert!(
            checked.status.success(),
            "{name} 的 IR 不合法:\n{}",
            String::from_utf8_lossy(&checked.stderr)
        );
    }
}

// ---------------------------------------------------------------- stdout 纯净

#[test]
fn check_mode_writes_nothing_to_stdout() {
    // stdout 是产物与 JSON 的专用通道；诊断一律走 stderr
    for name in [
        "hello.man",
        "interp.man",
        "fn.man",
        "loop.man",
        "budget.man",
    ] {
        let out = manc()
            .args(["--check", &examples(name)])
            .output()
            .expect("启动 manc 失败");

        assert!(
            out.stdout.is_empty(),
            "{name} 的 stdout 不干净：{:?}",
            String::from_utf8_lossy(&out.stdout)
        );
    }
}

#[test]
fn emit_ir_writes_only_the_ir_to_stdout() {
    let out = manc()
        .args(["--emit=ir", &examples("hello.man")])
        .output()
        .expect("启动 manc 失败");

    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("define i32 @main()"));
    assert!(
        !stdout.contains("function  frame"),
        "内存报告不该混进 stdout"
    );
}

#[test]
fn generated_ir_for_tricky_programs_passes_llvm_as() {
    if !tool_exists("llvm-as") {
        eprintln!("跳过：这台机器上没有 llvm-as");
        return;
    }

    // 新特性都要过这一关：IR 合法是最低要求
    let programs: &[(&str, &str)] = &[
        (
            "streq",
            "let a = \"abc\"\nlet b = \"abc\"\nif a == b {\n    print 1\n}\nif a != b {\n    print 2\n}\nif \"\" == \"\" {\n    print 3\n}\n",
        ),
        (
            "structs",
            "struct Point {\n    x: i64,\n    y: i64,\n}\nlet mut p = Point(1, 2)\np.x = 9\np.y += 40\nprint p.x\nprint p.y\n",
        ),
        (
            "struct-ptr",
            "struct Point {\n    x: i64,\n    y: i64,\n}\nlet mut p = Point(1, 2)\nlet q = &p\nunsafe {\n    print (*q).x\n    (*q).y = 77\n}\nprint p.y\n",
        ),
        (
            "struct-param",
            "struct Point {\n    x: i64,\n    y: i64,\n}\nfn sum_point p: Point -> i64 {\n    return p.x + p.y\n}\nlet a = Point(1, 2)\nprint sum_point(a)\nprint sum_point(Point(10, 20))\n",
        ),
        (
            "index",
            "struct Pair {\n    a: i64,\n    b: i64,\n}\nlet mut pair = Pair(1, 2)\nlet p = &pair\nunsafe {\n    let q = p as *i64\n    q[0] = 7\n    q[1] = 9\n}\nprint pair.a\nprint pair.b\n",
        ),
        (
            "type-query",
            "struct Pair {\n    a: i64,\n    b: i64,\n}\nstruct Mixed {\n    x: u8,\n    y: i64,\n}\nprint size_of(Pair)\nprint offset_of(Pair, b)\nprint size_of(Mixed)\nprint offset_of(Mixed, y)\n",
        ),
        (
            "reinterpret",
            "struct Header {\n    magic: i64,\n    length: i64,\n}\nfn parse buf: *i64 -> i64 {\n    unsafe {\n        let header = buf as *Header\n        if (*header).magic != 1234 {\n            return -1\n        }\n        return (*header).length\n    }\n}\nlet mut h = Header(1234, 512)\nlet p = &h\nunsafe {\n    print parse(p as *i64)\n    let slots = p as *i64\n    slots[1] = 999\n}\nprint h.length\n",
        ),
        (
            "short-circuit",
            "let p: *i64 = null\nunsafe {\n    if p != null && *p == 1 {\n        print 1\n    }\n    if p == null || *p == 1 {\n        print 2\n    }\n}\nprint 3\n",
        ),
        (
            "unsigned",
            "struct Flags {\n    v: u64,\n}\nlet f = Flags(0 - 1)\nif f.v > 1 {\n    print 1\n}\nif f.v / 2 > 1 {\n    print 2\n}\nif f.v >> 63 == 1 {\n    print 3\n}\n",
        ),
        (
            "struct-return",
            "struct P {\n    x: i64,\n    y: i64,\n}\nfn make a: i64, b: i64 -> P {\n    return P(a, b)\n}\nlet p = make(3, 4)\nprint p.x\nprint p.y\n",
        ),
        (
            "volatile",
            "let mut dead = 0\nlet p = &dead\nunsafe {\n    *p = 5\n}\nlet mut hw = 0\nlet q = &hw\nunsafe {\n    volatile {\n        *q = 9\n    }\n}\nprint dead\nprint hw\n",
        ),
        (
            "arith",
            "let a = 5\nlet b = 2\nprint a + b\nprint a - b\nprint a * b\nprint a / b\nprint a % b\nprint a << 1\nprint a & b\nprint -a\n",
        ),
        (
            "nested",
            "for i in 0..3 {\n    if i == 1 {\n        continue\n    }\n    while i < 2 {\n        break\n    }\n}\n",
        ),
        (
            "pointers",
            "fn probe p: *i64 -> i64 {\n    return 7\n}\nlet x = 42\nlet p = &x\nprint probe(p)\n",
        ),
        (
            "nulls",
            "let p: *i64 = null\nif p == null {\n    print 1\n}\nlet x = 5\nlet q = &x\nif q != null {\n    print 2\n}\n",
        ),
        (
            "unsafe",
            "unsafe {\n    let inner = 1\n    print inner\n    unsafe {\n        print 2\n    }\n}\nprint 3\n",
        ),
        (
            "deref",
            "let x = 42\nlet p = &x\nunsafe {\n    print *p\n    if *p == 42 {\n        print 1\n    }\n}\n",
        ),
        (
            "write",
            "let mut x = 1\nlet p = &x\nunsafe {\n    *p = 99\n}\nprint x\nunsafe {\n    *p += 1\n}\nprint x\n",
        ),
        (
            "casts",
            "let mut x = 1\nunsafe {\n    let addr = &x as i64\n    let q = addr as *i64\n    *q = 77\n}\nprint x\n",
        ),
        (
            "structs",
            "struct Point {\n    x: i64,\n    y: i64,\n}\nlet mut p = Point(1, 2)\np.x = 9\np.y += 40\nprint p.x\nprint p.y\n",
        ),
        (
            "struct-ptr",
            "struct Point {\n    x: i64,\n    y: i64,\n}\nlet mut p = Point(1, 2)\nlet q = &p\nunsafe {\n    print (*q).x\n    (*q).y = 77\n}\nprint p.y\n",
        ),
        (
            "struct-param",
            "struct Point {\n    x: i64,\n    y: i64,\n}\nfn sum_point p: Point -> i64 {\n    return p.x + p.y\n}\nlet a = Point(1, 2)\nprint sum_point(a)\nprint sum_point(Point(10, 20))\n",
        ),
        (
            "index",
            "struct Pair {\n    a: i64,\n    b: i64,\n}\nlet mut pair = Pair(1, 2)\nlet p = &pair\nunsafe {\n    let q = p as *i64\n    q[0] = 7\n    q[1] = 9\n}\nprint pair.a\nprint pair.b\n",
        ),
        (
            "type-query",
            "struct Pair {\n    a: i64,\n    b: i64,\n}\nstruct Mixed {\n    x: u8,\n    y: i64,\n}\nprint size_of(Pair)\nprint offset_of(Pair, b)\nprint size_of(Mixed)\nprint offset_of(Mixed, y)\n",
        ),
        (
            "reinterpret",
            "struct Header {\n    magic: i64,\n    length: i64,\n}\nfn parse buf: *i64 -> i64 {\n    unsafe {\n        let header = buf as *Header\n        if (*header).magic != 1234 {\n            return -1\n        }\n        return (*header).length\n    }\n}\nlet mut h = Header(1234, 512)\nlet p = &h\nunsafe {\n    print parse(p as *i64)\n    let slots = p as *i64\n    slots[1] = 999\n}\nprint h.length\n",
        ),
        (
            "short-circuit",
            "let p: *i64 = null\nunsafe {\n    if p != null && *p == 1 {\n        print 1\n    }\n    if p == null || *p == 1 {\n        print 2\n    }\n}\nprint 3\n",
        ),
        (
            "unsigned",
            "struct Flags {\n    v: u64,\n}\nlet f = Flags(0 - 1)\nif f.v > 1 {\n    print 1\n}\nif f.v / 2 > 1 {\n    print 2\n}\nif f.v >> 63 == 1 {\n    print 3\n}\n",
        ),
        (
            "struct-return",
            "struct P {\n    x: i64,\n    y: i64,\n}\nfn make a: i64, b: i64 -> P {\n    return P(a, b)\n}\nlet p = make(3, 4)\nprint p.x\nprint p.y\n",
        ),
        (
            "volatile",
            "let mut dead = 0\nlet p = &dead\nunsafe {\n    *p = 5\n}\nlet mut hw = 0\nlet q = &hw\nunsafe {\n    volatile {\n        *q = 9\n    }\n}\nprint dead\nprint hw\n",
        ),
        (
            "arith",
            "let x = 10\nlet p = &x\nunsafe {\n    let base = p as i64\n    let q = p + 1\n    if q as i64 == base + 8 {\n        print 1\n    }\n    let back = q - 1\n    if back as i64 == base {\n        print 2\n    }\n    let b = p as *u8\n    if (b + 3) as i64 == (b as i64) + 3 {\n        print 3\n    }\n}\n",
        ),
        (
            "strings",
            "let s = \"hi\"\nlet t = \"yo\"\nprint s\nprint \"x = @s, y = @t\"\n",
        ),
    ];

    let dir = std::env::temp_dir().join(format!("manc-llvm-as-tricky-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    for (tag, source) in programs {
        let file = temp_source(tag, source);
        let out = manc()
            .args(["--emit=ir", file.to_str().unwrap()])
            .output()
            .expect("启动 manc 失败");
        assert_eq!(
            out.status.code(),
            Some(0),
            "{tag} 生成 IR 失败: {}",
            String::from_utf8_lossy(&out.stderr)
        );

        let ir_path = dir.join(format!("{tag}.ll"));
        std::fs::write(&ir_path, &out.stdout).unwrap();

        let checked = Command::new("llvm-as")
            .arg(&ir_path)
            .arg("-o")
            .arg(dir.join(format!("{tag}.bc")))
            .output()
            .expect("启动 llvm-as 失败");

        assert!(
            checked.status.success(),
            "{tag} 的 IR 不合法:\n{}",
            String::from_utf8_lossy(&checked.stderr)
        );
    }
}

// ---------------------------------------------------------------- 运行时检查

fn temp_source(tag: &str, content: &str) -> PathBuf {
    // 测试是并行跑在同一个进程里的，只用 tag 命名会撞车
    // （两个测试用同一个 tag 就会互相覆盖源文件，表现为随机失败）
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);

    let mut path = std::env::temp_dir();
    path.push(format!("manc-audit-{}-{tag}-{n}.man", std::process::id()));
    std::fs::write(&path, content).unwrap();
    path
}

#[test]
fn overflow_stops_the_program_with_a_message() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_source(
        "overflow",
        "let big = 9223372036854775807\nlet one = 1\nprint \"before\"\nprint big + one\nprint \"after\"\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-ovf-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("overflow.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout);

    // 溢出前的输出要看得到（说明 stdio 被刷新了）
    assert!(stdout.contains("before"), "实际输出:\n{stdout}");
    assert!(stdout.contains("整数加法溢出"), "实际输出:\n{stdout}");
    // 溢出之后的语句不该执行
    assert!(!stdout.contains("after"), "溢出后还继续执行了:\n{stdout}");
    assert_ne!(program.status.code(), Some(0));
}

#[test]
fn string_equality_handles_prefix_and_empty() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_source(
        "streq",
        "let a = \"abc\"\nlet b = \"abc\"\nlet c = \"abd\"\n\
         if a == b {\n    print 1\n}\n\
         if a == c {\n    print 2\n}\n\
         if a != c {\n    print 3\n}\n\
         if \"\" == \"\" {\n    print 4\n}\n\
         if \"ab\" == \"abc\" {\n    print 5\n}\n\
         if \"ab\" != \"abc\" {\n    print 6\n}\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-streq-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("streq.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout).replace("\r\n", "\n");

    // 相等、不等、空串相等、"ab" 是 "abc" 的前缀所以不相等
    assert_eq!(stdout.trim_end(), "1\n3\n4\n6", "实际输出:\n{stdout}");
}

#[test]
fn pointers_can_be_taken_stored_and_passed() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_source(
        "pointers",
        "fn probe p: *i64 -> i64 {\n    return 7\n}\nlet x = 42\nlet p = &x\nprint probe(p)\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-ptr-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("pointers.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    assert_eq!(String::from_utf8_lossy(&program.stdout).trim(), "7");
}

#[test]
fn null_comparison_works_at_runtime() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_source(
        "nulls",
        "let p: *i64 = null\nif p == null {\n    print 1\n}\nif p != null {\n    print 2\n}\nlet x = 5\nlet q = &x\nif q != null {\n    print 3\n}\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-null-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("nulls.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout).replace("\r\n", "\n");
    assert_eq!(stdout.trim_end(), "1\n3", "实际输出:\n{stdout}");
}

#[test]
fn unsafe_blocks_run_and_keep_their_scope() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_source(
        "unsafe",
        "unsafe {\n    let inner = 1\n    print inner\n    unsafe {\n        print 2\n    }\n}\nprint 3\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-unsafe-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("unsafe.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout).replace("\r\n", "\n");
    assert_eq!(stdout.trim_end(), "1\n2\n3", "实际输出:\n{stdout}");
}

#[test]
fn deref_reads_the_value_behind_the_pointer() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_source(
        "deref",
        "let x = 42\nlet p = &x\nunsafe {\n    print *p\n}\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-deref-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("deref.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    assert_eq!(String::from_utf8_lossy(&program.stdout).trim(), "42");
}

#[test]
fn null_deref_stops_before_touching_memory() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_source(
        "nullderef",
        "let p: *i64 = null\nunsafe {\n    print \"before\"\n    print *p\n    print \"after\"\n}\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-nullderef-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("nullderef.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(out.status.code(), Some(0));

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout);

    assert!(stdout.contains("before"), "实际输出:\n{stdout}");
    assert!(stdout.contains("空指针解引用"), "实际输出:\n{stdout}");
    // 空指针那次读之后的语句不该执行
    assert!(!stdout.contains("after"), "陷阱之后还继续执行了:\n{stdout}");
    assert_ne!(program.status.code(), Some(0));
}

#[test]
fn writing_through_a_pointer_changes_the_variable() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_source(
        "write",
        "let mut x = 1\nlet p = &x\nunsafe {\n    *p = 99\n}\nprint x\nunsafe {\n    *p += 1\n}\nprint x\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-write-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("write.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout).replace("\r\n", "\n");
    assert_eq!(stdout.trim_end(), "99\n100", "实际输出:\n{stdout}");
}

#[test]
fn writing_through_null_is_caught_before_the_store() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_source(
        "nullwrite",
        "let p: *i64 = null\nunsafe {\n    print \"before\"\n    *p = 7\n    print \"after\"\n}\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-nullwrite-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("nullwrite.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(out.status.code(), Some(0));

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout);

    assert!(stdout.contains("before"), "实际输出:\n{stdout}");
    assert!(stdout.contains("空指针解引用"), "实际输出:\n{stdout}");
    assert!(!stdout.contains("after"), "陷阱之后还继续执行了:\n{stdout}");
    assert_ne!(program.status.code(), Some(0));
}

#[test]
fn misaligned_pointer_is_caught_before_the_load() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    // 地址 9 是错位的；x86 上直接 load 可能崩也可能读到垃圾，
    // 我们要求它在读之前就被拦下
    let file = temp_source(
        "aligned",
        "unsafe {\n    let bad = 9 as *i64\n    print \"before\"\n    print *bad\n    print \"after\"\n}\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-align-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("aligned.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout);

    assert!(stdout.contains("before"), "实际输出:\n{stdout}");
    assert!(stdout.contains("对齐错误"), "实际输出:\n{stdout}");
    assert!(!stdout.contains("after"), "陷阱之后还继续执行了:\n{stdout}");
    assert_ne!(program.status.code(), Some(0));
}

#[test]
fn address_round_trip_can_modify_the_variable() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_source(
        "casts",
        "let mut x = 1\nunsafe {\n    let addr = &x as i64\n    let q = addr as *i64\n    *q = 77\n}\nprint x\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-casts-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("casts.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    assert_eq!(String::from_utf8_lossy(&program.stdout).trim(), "77");
}

#[test]
fn pointer_arithmetic_scales_by_element_size() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    // *i64 走一步是 8 字节；*u8 走一步是 1 字节
    let file = temp_source(
        "arith",
        "let x = 10\nlet p = &x\nunsafe {\n    let base = p as i64\n    let q = p + 1\n    if q as i64 == base + 8 {\n        print 1\n    }\n    let back = q - 1\n    if back as i64 == base {\n        print 2\n    }\n    let b = p as *u8\n    if (b + 3) as i64 == (b as i64) + 3 {\n        print 3\n    }\n}\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-arith-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("arith.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout).replace("\r\n", "\n");
    assert_eq!(stdout.trim_end(), "1\n2\n3", "实际输出:\n{stdout}");
}

#[test]
fn struct_fields_read_back_in_declaration_order() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_source(
        "structs-read",
        "struct Point {\n    x: i64,\n    y: i64,\n}\nlet p = Point(1, 2)\nprint p.x\nprint p.y\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-struct-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("structs.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout).replace("\r\n", "\n");
    // 字段顺序错一位的话，这里会变成 2 / 1
    assert_eq!(stdout.trim_end(), "1\n2", "实际输出:\n{stdout}");
}

#[test]
fn struct_pointer_reads_and_writes_the_same_memory() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_source(
        "struct-ptr",
        "struct Point {\n    x: i64,\n    y: i64,\n}\nlet mut p = Point(1, 2)\nlet q = &p\nunsafe {\n    print (*q).x\n    (*q).y = 77\n}\nprint p.y\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-sptr-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("struct_ptr.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout).replace("\r\n", "\n");
    // 通过指针读到 1，写进去的 77 也能被原变量看到
    assert_eq!(stdout.trim_end(), "1\n77", "实际输出:\n{stdout}");
}

#[test]
fn struct_parameters_arrive_intact() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_source(
        "struct-param",
        "struct Point {\n    x: i64,\n    y: i64,\n}\nfn sum_point p: Point -> i64 {\n    return p.x + p.y\n}\nlet a = Point(1, 2)\nprint sum_point(a)\nprint sum_point(Point(10, 20))\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-sparam-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("struct_param.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout).replace("\r\n", "\n");
    assert_eq!(stdout.trim_end(), "3\n30", "实际输出:\n{stdout}");
}

#[test]
fn indexing_reaches_the_underlying_fields() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_source(
        "index",
        "struct Pair {\n    a: i64,\n    b: i64,\n}\nlet mut pair = Pair(1, 2)\nlet p = &pair\nunsafe {\n    let q = p as *i64\n    q[0] = 7\n    q[1] = 9\n}\nprint pair.a\nprint pair.b\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-index-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("index.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout).replace("\r\n", "\n");
    // q[0]/q[1] 写的就是 pair.a / pair.b：结构体字段是连续的 i64
    assert_eq!(stdout.trim_end(), "7\n9", "实际输出:\n{stdout}");
}

#[test]
fn layout_matches_c_rules() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_source(
        "type-query",
        "struct Pair {\n    a: i64,\n    b: i64,\n}\nstruct Mixed {\n    x: u8,\n    y: i64,\n}\nprint size_of(Pair)\nprint offset_of(Pair, b)\nprint size_of(Mixed)\nprint offset_of(Mixed, y)\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-layout-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("layout.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout).replace("\r\n", "\n");
    // Mixed: u8 后面有 7 字节填充，y 在偏移 8，整体 16——与 C 一致
    assert_eq!(stdout.trim_end(), "16\n8\n16\n8", "实际输出:\n{stdout}");
}

#[test]
fn memory_can_be_reinterpreted_as_a_struct() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_source(
        "reinterpret",
        "struct Header {\n    magic: i64,\n    length: i64,\n}\nfn parse buf: *i64 -> i64 {\n    unsafe {\n        let header = buf as *Header\n        if (*header).magic != 1234 {\n            return -1\n        }\n        return (*header).length\n    }\n}\nlet mut h = Header(1234, 512)\nlet p = &h\nunsafe {\n    print parse(p as *i64)\n    let slots = p as *i64\n    slots[1] = 999\n}\nprint h.length\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-reint-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("reinterpret.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout).replace("\r\n", "\n");
    // 512 是从 *i64 视图读出的 length；999 是通过下标写回、被原结构体看到的
    assert_eq!(stdout.trim_end(), "512\n999", "实际输出:\n{stdout}");
}

/// 内存报告里的结构体大小，必须与 LLVM 算出来的一致。
///
/// 这是交叉验证：`--mem-report` 走我们自己实现的布局算法，
/// 程序里的 `size_of` 走 LLVM。两边不一致 = 内存预算会算错。
#[test]
fn our_struct_layout_matches_llvm() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    // (类型名, 字段声明, 构造实参)
    let shapes = [
        ("One", "a: i64", "1"),
        ("Two", "a: i64,\n    b: i64", "1, 2"),
        ("Mixed", "x: u8,\n    y: i64", "1, 2"),
        ("TailPad", "x: i64,\n    y: u8", "1, 2"),
        ("TwoBytes", "a: u8,\n    b: u8", "1, 2"),
        ("Three", "a: i64,\n    b: i64,\n    c: i64", "1, 2, 3"),
    ];

    for (name, fields, args) in shapes {
        let source = format!(
            "struct {name} {{\n    {fields},\n}}\nlet mut v = {name}({args})\nprint size_of({name})\n"
        );
        let file = temp_source(&format!("layout-{name}"), &source);

        // 1) LLVM 的数字：编译并运行程序
        let dir = std::env::temp_dir().join(format!("manc-layout-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("layout.exe");

        let built = manc()
            .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
            .output()
            .expect("启动 manc 失败");
        assert_eq!(
            built.status.code(),
            Some(0),
            "{name} 编译失败: {}",
            String::from_utf8_lossy(&built.stderr)
        );

        let run = run_built(&exe);
        let llvm_says: u64 = String::from_utf8_lossy(&run.stdout)
            .trim()
            .parse()
            .expect("size_of 应该输出一个数字");

        // 2) 我们的数字：--mem-report 里的帧大小（程序里只有一个结构体变量）
        let report = manc()
            .args(["--mem-report", file.to_str().unwrap()])
            .output()
            .expect("启动 manc 失败");
        let text = String::from_utf8_lossy(&report.stdout).to_string();
        let ours = text
            .lines()
            .find(|line| line.starts_with("main"))
            .and_then(|line| line.split_whitespace().nth(1))
            .and_then(|cell| cell.trim_end_matches('B').parse::<u64>().ok())
            .unwrap_or_else(|| panic!("{name}: 解析 mem-report 失败:\n{text}"));

        // 栈帧按 8 字节对齐，所以比的是「向上取整到 8」之后的数。
        // 布局真错（比如 u8 后面忘了填充）会让两边差至少 8 字节，这里就能抓到。
        let expected = llvm_says.div_ceil(8) * 8;
        assert_eq!(
            ours, expected,
            "{name}: 我们的帧 {ours} 字节，LLVM 的 size_of = {llvm_says}（对齐后应为 {expected}）"
        );
    }
}

#[test]
fn null_guard_idiom_does_not_trap() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    // `p != null && *p == 1` 是所有人都会写的判空惯用法。
    // 如果 && 不短路，p 为空时会踩空指针陷阱——这里必须什么都不发生。
    let file = temp_source(
        "short-circuit",
        "let p: *i64 = null\nunsafe {\n    if p != null && *p == 1 {\n        print 1\n    }\n    if p == null || *p == 1 {\n        print 2\n    }\n}\nprint 3\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-short-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("short.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout).replace("\r\n", "\n");
    // 打印 2（or 短路成立）和 3；1 不该出现，也不该有陷阱
    assert_eq!(program.status.code(), Some(0), "不该崩: {stdout}");
    assert_eq!(stdout.trim_end(), "2\n3", "实际输出:\n{stdout}");
}

#[test]
fn u64_values_are_compared_as_unsigned() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    // 0 - 1 存进 u64 字段就是 2^64-1；按有符号比会被当成 -1，三条全错
    let file = temp_source(
        "unsigned",
        "struct Flags {\n    v: u64,\n}\nlet f = Flags(0 - 1)\nif f.v > 1 {\n    print 1\n}\nif f.v / 2 > 1 {\n    print 2\n}\nif f.v >> 63 == 1 {\n    print 3\n}\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-unsigned-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("unsigned.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout).replace("\r\n", "\n");
    assert_eq!(stdout.trim_end(), "1\n2\n3", "实际输出:\n{stdout}");
}

#[test]
fn byte_deref_reads_single_bytes() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    // 258 = 0x0102：低字节 2，高字节 1
    let file = temp_source(
        "bytes",
        "struct Box {\n    x: i64,\n    y: i64,\n}\nlet b = Box(258, 0)\nunsafe {\n    let bytes = &b as *u8\n    print *bytes\n    print *(bytes + 1)\n}\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-bytes-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("bytes.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout).replace("\r\n", "\n");
    assert_eq!(stdout.trim_end(), "2\n1", "实际输出:\n{stdout}");
}

#[test]
fn functions_can_return_structs() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_source(
        "struct-return",
        "struct P {\n    x: i64,\n    y: i64,\n}\nfn make a: i64, b: i64 -> P {\n    return P(a, b)\n}\nlet p = make(3, 4)\nprint p.x\nprint p.y\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-sret-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("sret.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout).replace("\r\n", "\n");
    assert_eq!(stdout.trim_end(), "3\n4", "实际输出:\n{stdout}");
}

/// `volatile` 的唯一有意义的证明：**优化之后它还在**。
///
/// 对照组同样重要：不加 volatile 的写必须被优化器删掉。
/// 两条一起，才说明我们真的改变了优化器的行为。
#[test]
fn volatile_store_survives_o2_but_plain_store_does_not() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_source(
        "volatile-o2",
        "let mut dead = 0\nlet p = &dead\nunsafe {\n    *p = 5\n}\nlet mut hw = 0\nlet q = &hw\nunsafe {\n    volatile {\n        *q = 9\n    }\n}\nprint dead\nprint hw\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-vol-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    let emitted = manc()
        .args(["--emit=ir", file.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(emitted.status.code(), Some(0));

    let ll = dir.join("vol.ll");
    std::fs::write(&ll, &emitted.stdout).unwrap();

    let optimized = dir.join("vol-opt.ll");
    let outcome = Command::new("clang")
        .args(["-O2", "-S", "-emit-llvm"])
        .arg(&ll)
        .arg("-o")
        .arg(&optimized)
        .output()
        .expect("启动 clang 失败");
    assert!(
        outcome.status.success(),
        "clang 优化失败: {}",
        String::from_utf8_lossy(&outcome.stderr)
    );

    let text = std::fs::read_to_string(&optimized).expect("读不到优化后的 IR");

    // 1) volatile 的写必须幸存
    assert!(
        text.contains("store volatile"),
        "volatile store 被优化掉了:\n{text}"
    );

    // 2) 非 volatile 的写必须被删掉（否则对照组没有意义）
    assert!(
        !text.contains("store i64 5"),
        "对照组也被保留了，这个测试证明不了任何事:\n{text}"
    );
}

#[test]
fn narrow_scalar_parameters_and_returns_work() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_source(
        "narrow",
        "struct Header {\n    magic: u32,\n    length: u64,\n}\nfn build magic: u32, length: u64 -> Header {\n    return Header(magic, length)\n}\nfn mask v: u8 -> u8 {\n    return v\n}\nlet h = build(1234, 512)\nprint h.magic\nprint h.length\nprint mask(200)\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-narrow-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("narrow.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout).replace("\r\n", "\n");
    assert_eq!(stdout.trim_end(), "1234\n512\n200", "实际输出:\n{stdout}");
}

#[test]
fn narrow_field_write_does_not_clobber_neighbours() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    // 写 u32 字段必须只写 4 字节：硬写 8 字节会把后面的 status 踩掉
    let file = temp_source(
        "field-width",
        "struct R {\n    control: u32,\n    status: u32,\n}\nlet mut r = R(0, 42)\nr.control = 7\nprint r.control\nprint r.status\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-fwidth-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("fwidth.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(out.status.code(), Some(0));

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout).replace("\r\n", "\n");
    assert_eq!(stdout.trim_end(), "7\n42", "邻居字段被踩了:\n{stdout}");
}

#[test]
fn void_functions_can_act_as_statements() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    // MMIO 写寄存器天然无返回值：`poke(p, 7)` 必须能直接写
    let file = temp_source(
        "void-call",
        "struct Registers {\n    control: u32,\n    status: u32,\n}\nfn poke base: *Registers, value: u32 {\n    unsafe {\n        volatile {\n            (*base).control = value\n        }\n    }\n}\nfn peek base: *Registers -> u32 {\n    unsafe {\n        volatile {\n            return (*base).status\n        }\n    }\n}\nlet mut regs = Registers(0, 42)\nlet p = &regs\npoke(p, 7)\nprint regs.control\nprint peek(p)\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-void-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("void.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(
        out.status.code(),
        Some(0),
        "编译失败: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout).replace("\r\n", "\n");
    assert_eq!(stdout.trim_end(), "7\n42", "实际输出:\n{stdout}");
}

#[test]
fn division_by_zero_stops_the_program() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    let file = temp_source(
        "divzero",
        "let zero = 0\nprint \"before\"\nprint 10 / zero\n",
    );
    let dir = std::env::temp_dir().join(format!("manc-div-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("divzero.exe");

    let out = manc()
        .args([file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");
    assert_eq!(out.status.code(), Some(0));

    let program = run_built(&exe);
    let stdout = String::from_utf8_lossy(&program.stdout);
    assert!(stdout.contains("除数为零"), "实际输出:\n{stdout}");
    assert_ne!(program.status.code(), Some(0));
}

// ---------------------------------------------------------------- 文件系统边界

#[test]
fn directory_as_input_is_handled() {
    let dir = std::env::temp_dir().join(format!("manc-dir-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    let out = manc()
        .args(["--check", dir.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");

    assert_eq!(out.status.code(), Some(2), "应该按用法错误退出");
    assert!(!String::from_utf8_lossy(&out.stderr).is_empty());
}

#[test]
fn unwritable_output_path_fails_cleanly() {
    if !tool_exists("clang") {
        eprintln!("跳过：这台机器上没有 clang");
        return;
    }

    // Linux full（B4-R6）：旧测试硬编码 Windows 不存在的盘符 `Z:\...`；Linux 上它只是当前目录下一个合法文件名
    // （`Z:\no-such-drive\out.exe` 可写）→ manc 成功 exit 0，断言失败。按平台取「必然写不进去的路径」。
    let bogus = if cfg!(windows) {
        Path::new("Z:\\no-such-drive\\out.exe")
    } else {
        // 父目录不存在 → 链接器写输出失败（与 Windows 的 Z: 盘同语义：不是静默成功）。
        Path::new("/no-such-drive-manc/out")
    };
    let out = manc()
        .args([&examples("hello.man"), "-o", bogus.to_str().unwrap()])
        .output()
        .expect("启动 manc 失败");

    // 链接器会失败；重点是：不 panic、有可读的错误信息
    assert_ne!(out.status.code(), Some(0));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!stderr.trim().is_empty(), "失败时必须给出原因");
}
