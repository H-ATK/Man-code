//! GAP-07 新一批 R22/R23（2026-12-20）：**32 位 `malloc` ABI + 32 位堆容器运行期**。
//!
//! B2-R2 探针发现两个 32 位堆路径问题，B2-R3 修复并在此钉住：
//! 1. **`malloc` 大小参数 ABI 不一致**：32 位 C ABI 的 `size_t` 是 i32（riscv32），而 helper 用 i64 算尺寸 →
//!    旧 IR `declare ptr @malloc(i64)` + `call ptr @malloc(i64)` 与真实 32 位分配器（`ptr @malloc(i32)`）不符；
//!    用户写 `#[no_mangle] extern "C" fn malloc(n: usize) *mut u8` 时 clang 还会报 `invalid redefinition`。
//!    修（`emit.rs`）：32 位下 `declare ptr @malloc(i32)`；所有 `@malloc(i64 X)` 调用改经 `@__man_alloc_bytes(i64 X)`
//!    （`X > 4GiB-1` → panic，不静默截断；否则 `trunc i64 to i32` 再 `malloc(i32)`）；64 位保持 `@malloc(i64)` 不变；
//!    用户自带 `#[no_mangle] extern "C" fn malloc/free` 时**不再发 declare**（clang 对 `.ll` 的 declare+define 同名 libc
//!    函数报 invalid redefinition；C→IR 无 declare 则允许）。
//! 2. **`v[i]` 32 位越界误 panic**：`lower.rs` 的 Vec 下标读/写把 len 偏移写成 `pointer_bytes`（32 位=4），而 R22 固定
//!    表示 Vec = `{ ptr, i64 len@8, i64 cap@16 }`（24B）→ 读 offset 4 的填充/垃圾当过 len → `v[0]`/`v[299]` 全 panic。
//!    修：Vec len 偏移固定 **8**（Slice/`&[T]`/`&str` 仍是 16B 胖指针、len@8，`size/2` 一致）。
//! 3. **`String::from` / `alloc` helper 排在 `_start` 前**：freestanding 链接脚本断言 `_start` 等于镜像基址（`.text`
//!    顺序=IR 定义顺序）；旧代码把 `@__man_string_from`/`@__man_alloc_checked` 发在 `out` 开头 → 只要 freestanding
//!    程序用 `String::from`/`alloc` 就报「入口必须等于镜像基址」。修：收进 `late_helpers`，用户函数之后追加。
//!
//! 测试覆盖（如实）：
//! - **riscv32 QEMU 五档** `-O0/-O1/-O2/-O3/-Os`：测试源码自带 C ABI bump 分配器（`malloc/free/memcpy/memset`，
//!   `static mut HEAP: [u8; 262144]`，游标存堆首 16B——`static mut` 标量读写本版报 `E-TYPE-MISMATCH`），
//!   跑 `String`（40 次 push→82 字节）/`Vec<i64>`（300 元素，realloc 增长+下标读写）/`HashMap<i64,i64>`
//!   （60 键插入/查/删）/含 String+Vec 字段的 struct/作用域隐式 Drop（free 为 no-op 但析构路径执行）→ 串口 `'A'`。
//!   **只验证 64 位宿主之外的第一条 32 位运行期栈**：分配器是测试内 bump（不是 32 位 libc/内核堆）；不验证 OOM 路径。
//! - **IR ABI 证据**：riscv32 `declare ptr @malloc(i32)` + `@__man_alloc_bytes`（`trunc i64 to i32`、`call ptr @malloc(i32`），
//!   无 `declare ptr @malloc(i64)`；宿主 x86_64 仍 `declare ptr @malloc(i64)`、无 `__man_alloc_bytes`；用户定义
//!   `malloc/free` 的 riscv32 模块无 `declare ptr @malloc`/`declare void @free` 且有 `define ptr @malloc(i32`。
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn workdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-target32-heap-{}", std::process::id()))
        .join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn find_qemu(name: &str) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(path) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path) {
            candidates.push(dir.join(format!("{name}.exe")));
            candidates.push(dir.join(name));
        }
    }
    candidates.push(PathBuf::from(format!(r"C:\Program Files\qemu\{name}.exe")));
    candidates.into_iter().find(|p| p.is_file())
}

/// 测试内 C ABI bump 分配器 + 32 位堆容器运行期程序（freestanding riscv32；无 libc）。
const HEAP32_SRC: &str = r#"#[panic_handler]
fn on_panic() ! {
    uart_put(80u32)
    uart_put(33u32)
    loop { }
}

// B5-R21（GAP-07）：MMIO 写必须 volatile——`Volatile<u32>` + `volatile_write` 发 `store volatile`；
// 普通 `*mut u32` 写是普通 store，`-O2` 下连续 UART 写会被 DSE（只剩末字节）→ 多字符标记不可靠。
fn uart_put(ch: u32) {
    let u: usize = 268435456usize
    let p: *mut Volatile<u32> = u as *mut Volatile<u32>
    unsafe { volatile_write(*p, ch) }
}

// 测试内 bump 分配器：HEAP 首 16B 存游标（`static mut` 标量本版不可读写）；每块前置 16B 头存原大小（供 realloc 用）。
// 签名与 C ABI 一致：malloc(usize) -> *mut u8（riscv32: ptr @malloc(i32)）、free(*mut u8)。
static mut HEAP: [u8; 262144] = [0u8; 262144]

#[no_mangle]
extern "C" fn malloc(n: usize) *mut u8 {
    unsafe {
        let base: *mut u8 = HEAP as *mut u8
        let hp: *mut usize = base as *mut usize
        let cur: usize = *hp
        let mut need: usize = n + 16usize
        need = (need + 15usize) & 4294967280usize
        if cur + need > 262128usize {
            return 0usize as *mut u8
        }
        *hp = cur + need
        let hdr: *mut u8 = base + 16usize + cur
        let szp: *mut usize = hdr as *mut usize
        *szp = n
        return (hdr as usize + 16usize) as *mut u8
    }
}

#[no_mangle]
extern "C" fn free(p: *mut u8) {
    let _x: usize = p as usize
}

#[no_mangle]
extern "C" fn memcpy(dst: *mut u8, src: *mut u8, n: usize) *mut u8 {
    unsafe {
        let mut i: usize = 0usize
        while i < n {
            let s: *mut u8 = src + i
            let d: *mut u8 = dst + i
            *d = *s
            i = i + 1usize
        }
        return dst
    }
}

#[no_mangle]
extern "C" fn memset(dst: *mut u8, val: u32, n: usize) *mut u8 {
    unsafe {
        let mut i: usize = 0usize
        let b: u8 = val as u8
        while i < n {
            let d: *mut u8 = dst + i
            *d = b
            i = i + 1usize
        }
        return dst
    }
}

struct P {
    s: String,
    v: Vec<i64>,
    k: i64
}

#[entry]
fn _start() ! {
    let mut code: u32 = 0u32
    // String：40 次 push_str 触发多次 realloc（2→...→128 容量）
    let mut s: String = string_from("ab")
    let mut i: i64 = 0i64
    while i < 40i64 {
        string_push_str(s, "xy")
        i = i + 1i64
    }
    if string_len(s) != 82usize { code = 1u32 }
    // Vec<i64>：300 元素（倍增 realloc）、下标读/写
    let mut v: Vec<i64> = vec_new()
    let mut j: i64 = 0i64
    let mut sum: i64 = 0i64
    while j < 300i64 {
        vec_push(v, j)
        sum = sum + j
        j = j + 1i64
    }
    if vec_len(v) != 300usize { code = 2u32 }
    if v[299usize] != 299i64 { code = 3u32 }
    v[150usize] = 9999i64
    if v[150usize] != 9999i64 { code = 4u32 }
    if sum != 44850i64 { code = 5u32 }
    // HashMap<i64,i64>：60 键插入/查/删（开放寻址 + grow）
    let mut m: HashMap<i64, i64> = hashmap_new()
    let mut k: i64 = 0i64
    while k < 60i64 {
        hashmap_insert(m, k, k * 10i64)
        k = k + 1i64
    }
    if hashmap_len(m) != 60usize { code = 6u32 }
    if hashmap_get(m, 37i64) != 370i64 { code = 7u32 }
    let rm: bool = hashmap_remove(m, 37i64)
    if !rm { code = 8u32 }
    if hashmap_len(m) != 59usize { code = 9u32 }
    if hashmap_contains(m, 37i64) { code = 10u32 }
    // 含 String/Vec 字段的 struct + 字段运算
    let mut p: P = P(string_from("ab"), vec_new(), 7i64)
    string_push_str(p.s, "cd")
    vec_push(p.v, 3i64)
    vec_push(p.v, 4i64)
    if string_len(p.s) != 4usize { code = 11u32 }
    if vec_len(p.v) != 2usize { code = 12u32 }
    if p.v[1usize] != 4i64 { code = 13u32 }
    if p.k != 7i64 { code = 14u32 }
    // 作用域结束隐式 Drop（String/Vec/HashMap/P；free 为 no-op，但析构路径仍执行）
    unsafe {
        let mut s2: String = string_from("q")
        string_push_str(s2, "rst")
        let mut v2: Vec<i64> = vec_new()
        vec_push(v2, 11i64)
        vec_push(v2, 22i64)
        let mut m2: HashMap<i64, i64> = hashmap_new()
        hashmap_insert(m2, 1i64, 2i64)
        let mut p2: P = P(string_from("z"), vec_new(), 5i64)
        vec_push(p2.v, 8i64)
        if string_len(s2) != 4usize { code = 15u32 }
        if v2[1usize] != 22i64 { code = 16u32 }
        if hashmap_get(m2, 1i64) != 2i64 { code = 17u32 }
        if vec_len(p2.v) != 1usize { code = 18u32 }
    }
    if code != 0u32 {
        uart_put(70u32)
        uart_put(48u32 + code)
        loop { }
    }
    uart_put(65u32)
    uart_put(79u32)
    uart_put(75u32)
    loop { }
}
"#;

/// IR 探针源（宿主可编译）：String/Vec/HashMap 都用到 `malloc`。
const ALLOC_USER_SRC: &str = r#"fn main() i64 {
    let mut s: String = string_from("ab")
    string_push_str(s, "cd")
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 1i64)
    let mut m: HashMap<i64, i64> = hashmap_new()
    hashmap_insert(m, 1i64, 2i64)
    if string_len(s) != 4usize { return 1i64 }
    if vec_len(v) != 1usize { return 2i64 }
    if hashmap_len(m) != 1usize { return 3i64 }
    return 0i64
}
"#;

/// GL-08 G8-5b：freestanding 分配 API 必须注入分配器。v1 注入形态是源码顶层定义
/// `#[no_mangle] extern "C" fn malloc/free`；32 位 IR 探针只 `--emit-ir`，用最小桩即可。
const ALLOC_STUB: &str = r#"#[no_mangle]
extern "C" fn malloc(n: usize) *mut u8 {
    return 0usize as *mut u8
}

#[no_mangle]
extern "C" fn free(p: *mut u8) {
}
"#;

fn emit_ir(args: &[&str], src: &std::path::Path, tag: &str) -> String {
    let out = Command::new(lanc())
        .args(args)
        .arg("--emit-ir")
        .arg(src)
        .output()
        .expect("跑 lanc --emit-ir");
    assert!(
        out.status.success(),
        "{tag} --emit-ir 应成功：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).to_string()
}

/// **riscv32 QEMU 五档**：测试内 C ABI bump 分配器下，`String`/`Vec`/`HashMap`/含 String+Vec 字段 struct/隐式 Drop
/// 全过（串口 `"AOK"`；失败 `F+码`；panic `"P!"`；B5-R21 起 UART 写走 `Volatile<u32>`/`volatile_write`，
/// 多字符标记在 `-O2/-O3/-Os` 下可靠）。五档 `-O0/-O1/-O2/-O3/-Os` 各跑一次。
#[test]
fn riscv32_qemu_string_vec_hashmap_run_with_c_abi_allocator() {
    let Some(qemu) = find_qemu("qemu-system-riscv32") else {
        eprintln!("跳过 riscv32 QEMU 用例（没有 qemu-system-riscv32）");
        return;
    };
    let d = workdir("qemu");
    let src = d.join("heap32.man");
    std::fs::write(&src, HEAP32_SRC).expect("写 riscv32 堆程序");
    let mut ran = 0usize;
    for opt in ["-O0", "-O1", "-O2", "-O3", "-Os"] {
        let tag = &opt[1..];
        let elf = d.join(format!("heap32-{tag}.elf"));
        let serial = d.join(format!("heap32-{tag}.serial"));
        let _ = std::fs::remove_file(&serial);
        let build = Command::new(lanc())
            .args([
                "--target",
                "riscv32-unknown-none-elf",
                "--freestanding",
                "--kernel-only",
                "--image-base",
                "0x80000000",
                opt,
                "-o",
            ])
            .arg(&elf)
            .arg(&src)
            .output()
            .expect("跑 lanc riscv32 交叉构建");
        assert!(
            build.status.success(),
            "riscv32 {opt} 构建失败：{}",
            String::from_utf8_lossy(&build.stderr)
        );
        let mut child = Command::new(&qemu)
            .args([
                "-machine",
                "virt",
                "-bios",
                "none",
                "-nographic",
                "-monitor",
                "none",
            ])
            .args(["-serial"])
            .arg(format!("file:{}", serial.display()))
            .args(["-kernel"])
            .arg(&elf)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("启动 QEMU riscv32");
        let deadline = Instant::now() + Duration::from_secs(20);
        let mut out = String::new();
        // B5-R21：等完整多字符标记（成功 "AOK" / panic "P!" / 失败 "F"+码 2 字节），避免截断失败码。
        let ready = |s: &str| {
            s.contains("AOK") || s.contains("P!") || s.find('F').is_some_and(|i| s.len() >= i + 2)
        };
        while Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(200));
            out = String::from_utf8_lossy(&std::fs::read(&serial).unwrap_or_default()).to_string();
            if ready(&out) {
                break;
            }
        }
        let _ = child.kill();
        let _ = child.wait();
        let _ = std::fs::remove_file(&serial);
        let _ = std::fs::remove_file(&elf);
        let fail_code = out
            .find('F')
            .map(|i| out[i..out.len().min(i + 2)].to_string());
        assert!(
            out.contains("AOK"),
            "riscv32 {opt} 堆容器运行期应全过（串口 \"AOK\"；失败 F+码={fail_code:?}），实际串口：{out:?}"
        );
        assert!(
            !out.contains('F') && !out.contains("P!"),
            "riscv32 {opt} 不应失败/panic（串口 F+码={fail_code:?} / \"P!\"）：{out:?}"
        );
        ran += 1;
    }
    let _ = std::fs::remove_file(&src);
    assert_eq!(ran, 5, "应跑五档 -O0/-O1/-O2/-O3/-Os");
}

/// **IR ABI 证据**：
/// - riscv32（v1 注入形态：源码定义 `malloc/free`）：调用全经 `@__man_alloc_bytes`
///   （`trunc i64 to i32` + `call ptr @malloc(i32`），有 `define ptr @malloc(i32`（与 C ABI/clang 内建一致），
///   无 `declare ptr @malloc`/`declare void @free`、无 `define ptr @malloc(i64`。
///   2027-01-01 GL-08 G8-5b 起，freestanding 未注入的分配模块在编译期被 `E-PLATFORM-NO-ALLOC` 拒绝
///   （`lanc/tests/platform.rs`），因此 32 位探针不再有"无注入 + declare"的合法形态。
/// - 宿主 x86_64：仍 `declare ptr @malloc(i64)`、`call ptr @malloc(i64`，无 `@__man_alloc_bytes`（64 位行为不变）。
#[test]
fn malloc_abi_follows_target_pointer_width() {
    let d = workdir("ir");
    let src = d.join("alloc_user.man");
    std::fs::write(&src, ALLOC_USER_SRC).expect("写 IR 探针源");

    // riscv32（注入 malloc/free）：32 位 ABI + 包装器
    let inj_src = d.join("alloc_user_injected.man");
    std::fs::write(&inj_src, format!("{ALLOC_STUB}{ALLOC_USER_SRC}")).expect("写注入 IR 探针源");
    let r32 = emit_ir(
        &[
            "--target",
            "riscv32-unknown-none-elf",
            "--freestanding",
            "-O0",
        ],
        &inj_src,
        "riscv32",
    );
    for needle in [
        "define ptr @malloc(i32",
        "define void @free(ptr",
        "call ptr @__man_alloc_bytes(i64 ",
        "define internal ptr @__man_alloc_bytes(i64 %n)",
        "%n32 = trunc i64 %n to i32",
        "call ptr @malloc(i32 %n32)",
    ] {
        assert!(r32.contains(needle), "riscv32 IR 应含 `{needle}`");
    }
    assert!(
        !r32.contains("declare ptr @malloc")
            && !r32.contains("call ptr @malloc(i64 ")
            && !r32.contains("define ptr @malloc(i64"),
        "riscv32 注入模块不应有 `declare ptr @malloc`/`@malloc(i64)`（32 位 size_t=i32）"
    );

    // 宿主 x86_64：64 位不变
    let host = emit_ir(&["-O0"], &src, "host");
    assert!(
        host.contains("declare ptr @malloc(i64)"),
        "宿主 IR 应保持 `declare ptr @malloc(i64)`"
    );
    assert!(
        host.contains("call ptr @malloc(i64 "),
        "宿主 IR 应保持直接 `call ptr @malloc(i64 ...)`"
    );
    assert!(
        !host.contains("@__man_alloc_bytes"),
        "宿主 IR 不应有 32 位包装器"
    );

    // riscv32 + 用户自带 malloc/free（HEAP32_SRC）：omit declare；define 与 C ABI 一致
    let heap_src = d.join("heap32_ir.man");
    std::fs::write(&heap_src, HEAP32_SRC).expect("写堆 IR 源");
    let user = emit_ir(
        &[
            "--target",
            "riscv32-unknown-none-elf",
            "--freestanding",
            "-O0",
        ],
        &heap_src,
        "user-alloc",
    );
    assert!(
        user.contains("define ptr @malloc(i32"),
        "用户 `extern \"C\" fn malloc(n: usize) *mut u8` 应发 `define ptr @malloc(i32 ...)`"
    );
    assert!(
        user.contains("define void @free(ptr"),
        "用户 `free` 应发 `define void @free(ptr ...)`"
    );
    assert!(
        !user.contains("declare ptr @malloc") && !user.contains("declare void @free"),
        "用户自带 malloc/free 时不得再发 declare（clang 对 .ll declare+define 同名 libc 函数报 invalid redefinition）"
    );

    let _ = std::fs::remove_dir_all(&d);
}

/// **riscv32 QEMU（-O2/-O3）：volatile UART 多字符标记在优化下可靠**（GAP-07；B5-R21）。
/// 三态程序：成功写 `"AOK"`（3 次 MMIO 写）；失败码 `"F7"`（2 次写，`code` 来自 `volatile_read` 防常量折叠）；
/// panic 写 `"P!"`（2 次写，触发：空 `Vec` 上 `vec_get` 越界 → `on_panic`）。普通 `*mut u32` 写在 `-O2` 下连续
/// MMIO 写会被 DSE（对照实测只剩末字节 `'K'`，见 `docs/l9.5/gap-07-32bit-uart-volatile-2026-12-23.md`）。
#[test]
fn riscv32_qemu_uart_volatile_multichar_survives_o2() {
    let Some(qemu) = find_qemu("qemu-system-riscv32") else {
        eprintln!("跳过 riscv32 QEMU 用例（没有 qemu-system-riscv32）");
        return;
    };
    const HEAD: &str = r#"#[panic_handler]
fn on_panic() ! {
    uart_put(80u32)
    uart_put(33u32)
    loop { }
}

fn uart_put(ch: u32) {
    let u: usize = 268435456usize
    let p: *mut Volatile<u32> = u as *mut Volatile<u32>
    unsafe { volatile_write(*p, ch) }
}

"#;
    const SUCCESS_TAIL: &str = r#"#[entry]
fn _start() ! {
    uart_put(65u32)
    uart_put(79u32)
    uart_put(75u32)
    loop { }
}
"#;
    const FAIL_TAIL: &str = r#"#[entry]
fn _start() ! {
    let vv: Volatile<u32> = volatile_new(7u32)
    let mut code: u32 = 0u32
    unsafe {
        if volatile_read(vv) == 7u32 { code = 7u32 }
    }
    if code != 0u32 {
        uart_put(70u32)
        uart_put(48u32 + code)
        loop { }
    }
    uart_put(65u32)
    uart_put(79u32)
    uart_put(75u32)
    loop { }
}
"#;
    const PANIC_TAIL: &str = r#"#[entry]
fn _start() ! {
    let v: Vec<i64> = vec_new()
    let _x: i64 = vec_get(v, 0usize)
    loop { }
}
"#;
    let d = workdir("uart-volatile");
    let mut ran = 0usize;
    let modes: [(&str, &str, &str); 3] = [
        ("ok", SUCCESS_TAIL, "AOK"),
        ("fail7", FAIL_TAIL, "F7"),
        ("panic", PANIC_TAIL, "P!"),
    ];
    for opt in ["-O2", "-O3"] {
        for (mode, tail, want) in modes {
            let src = d.join(format!("uart-{mode}-{}.man", &opt[1..]));
            let elf = d.join(format!("uart-{mode}-{}.elf", &opt[1..]));
            let serial = d.join(format!("uart-{mode}-{}.serial", &opt[1..]));
            let _ = std::fs::remove_file(&serial);
            std::fs::write(&src, format!("{HEAD}{tail}")).expect("写 volatile UART 源码");
            let build = Command::new(lanc())
                .args([
                    "--target",
                    "riscv32-unknown-none-elf",
                    "--freestanding",
                    "--kernel-only",
                    "--image-base",
                    "0x80000000",
                    opt,
                    "-o",
                ])
                .arg(&elf)
                .arg(&src)
                .output()
                .expect("跑 lanc riscv32 交叉构建");
            assert!(
                build.status.success(),
                "riscv32 {opt} {mode} 构建失败：{}",
                String::from_utf8_lossy(&build.stderr)
            );
            let mut child = Command::new(&qemu)
                .args([
                    "-machine",
                    "virt",
                    "-bios",
                    "none",
                    "-nographic",
                    "-monitor",
                    "none",
                ])
                .args(["-serial"])
                .arg(format!("file:{}", serial.display()))
                .args(["-kernel"])
                .arg(&elf)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .expect("启动 QEMU riscv32");
            let deadline = Instant::now() + Duration::from_secs(20);
            let mut out = String::new();
            while Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(200));
                out = String::from_utf8_lossy(&std::fs::read(&serial).unwrap_or_default())
                    .to_string();
                if out.contains(want) {
                    break;
                }
            }
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_file(&serial);
            let _ = std::fs::remove_file(&elf);
            let _ = std::fs::remove_file(&src);
            assert!(
                out.contains(want),
                "riscv32 {opt} {mode}：volatile UART 应输出多字符标记 {want:?}（-O2/-O3 下连续 MMIO 写不被 DSE），实际串口：{out:?}"
            );
            ran += 1;
        }
    }
    assert_eq!(ran, 6, "应跑 3 态 × -O2/-O3");
}
