//! GAP-07 新一批 R22（2026-12-20）：**32 位目标固定表示布局一致性**——`String`/`Vec`/`HashMap` = 24B/8 对齐
//! `{ ptr, i64 len, i64 cap }`，`str`/`&str`/`&[T]`/`UserSlice` = 16B/8 对齐 `{ ptr, i64 len }`，`Cap` = 8B（i64 句柄），
//! 与 codegen 的 LLVM 类型（`{ i8*, i64, i64 }` / `{ i8*, i64 }` / `i64`）**一致**；32 位上不再缩成 12B/8B/4B
//! （旧布局 → 含这些字段的结构体/数组字段偏移错位、typed load/store 越界；R15/R16 已修切片临时槽，本轮修布局本身）。
//!
//! 范围（如实）：
//! - **riscv32 QEMU 运行期**（5 档 `-O0/-O1/-O2/-O3/-Os`）：`size_of`/`offset_of` 固定值；**含 `&str`/`&[i64]` 胖字段的
//!   结构体**读写与切片索引；`UserSlice`/`Cap` size。**不含** `String`/`Vec`/`HashMap` 的 32 位运行期（freestanding
//!   kernel-only 镜像无 `malloc/free/realloc`，链接 `undefined symbol: malloc`）→ 它们的 32 位正确性由 **IR 类型/槽位**
//!   证据 + 64 位宿主运行期覆盖；32 位堆分配器/宿主运行属后续（GAP-07/GL-08）。
//! - **riscv32 IR**：String/Vec/HashMap 局部与聚合槽为 `{ i8*, i64, i64 }` / `{ ptr, i64, i64 }`（24B），
//!   `struct P { s: String, v: Vec<i64>, k: i64 }` 聚合槽 56B、字段偏移 0/24/48。
//! - **宿主 64 位运行期**：`size_of`/`offset_of` 与 `P`/`F` 容器字段运算 + String/Vec/HashMap 操作。
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn workdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir()
        .join(format!("lanc-target32-layout-{}", std::process::id()))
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

/// riscv32 freestanding（无堆）：size_of/offset_of 固定布局 + 含 `&str`/`&[i64]` 胖字段结构体读写；
/// 全过串口 'A'，失败 'F'+码；panic handler 串口 'P'。
const R32_SRC: &str = r#"#[panic_handler]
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

struct F {
    r: &str,
    n: i64,
    sl: &[i64]
}

#[entry]
fn _start() ! {
    let mut code: u32 = 0u32
    if size_of::<String>() != 24usize { code = 1u32 }
    if size_of::<Vec<i64>>() != 24usize { code = 2u32 }
    if size_of::<HashMap<i64, i64>>() != 24usize { code = 3u32 }
    if size_of::<&str>() != 16usize { code = 4u32 }
    if size_of::<&[i64]>() != 16usize { code = 5u32 }
    if size_of::<UserSlice<u8>>() != 16usize { code = 6u32 }
    if size_of::<Cap<Mmio<u8>>>() != 8usize { code = 7u32 }
    if offset_of(F, n) != 16usize { code = 8u32 }
    if offset_of(F, sl) != 24usize { code = 9u32 }
    if code == 0u32 {
        let arr: [i64; 3] = [10i64, 20i64, 30i64]
        let f: F = F("xy", 5i64, &arr)
        if !str_eq(f.r, "xy") { code = 10u32 }
        if f.n != 5i64 { code = 11u32 }
        if f.sl[2usize] != 30i64 { code = 12u32 }
        if f.sl[0usize] != 10i64 { code = 13u32 }
        let r2: &[i64] = f.sl
        if r2[1usize] != 20i64 { code = 14u32 }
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

/// 宿主 64 位运行期：固定布局 sizes/offsets + `P`（String/Vec/i64）与 `F`（&str/&[i64]）字段运算 +
/// HashMap 操作；任一不符返回非 0 码。
const HOST_SRC: &str = r#"#[panic_handler]
fn on_panic() ! {
    loop { }
}

struct P {
    s: String,
    v: Vec<i64>,
    k: i64
}

struct F {
    r: &str,
    n: i64,
    sl: &[i64]
}

fn main() i64 {
    if size_of::<String>() != 24usize { return 1i64 }
    if size_of::<Vec<i64>>() != 24usize { return 2i64 }
    if size_of::<HashMap<i64, i64>>() != 24usize { return 3i64 }
    if size_of::<&str>() != 16usize { return 4i64 }
    if size_of::<&[i64]>() != 16usize { return 5i64 }
    if size_of::<UserSlice<u8>>() != 16usize { return 6i64 }
    if size_of::<Cap<Mmio<u8>>>() != 8usize { return 7i64 }
    if offset_of(P, v) != 24usize { return 8i64 }
    if offset_of(P, k) != 48usize { return 9i64 }
    if offset_of(F, n) != 16usize { return 10i64 }
    if offset_of(F, sl) != 24usize { return 11i64 }
    let mut p: P = P(string_from("ab"), vec_new(), 7i64)
    string_push_str(p.s, "cd")
    vec_push(p.v, 3i64)
    vec_push(p.v, 4i64)
    if string_len(p.s) != 4usize { return 12i64 }
    if vec_len(p.v) != 2usize { return 13i64 }
    if p.v[1usize] != 4i64 { return 14i64 }
    if p.k != 7i64 { return 15i64 }
    let mut m: HashMap<i64, i64> = hashmap_new()
    hashmap_insert(m, 3i64, 30i64)
    hashmap_insert(m, 5i64, 50i64)
    if hashmap_len(m) != 2usize { return 16i64 }
    if hashmap_get(m, 5i64) != 50i64 { return 17i64 }
    let arr: [i64; 3] = [10i64, 20i64, 30i64]
    let f: F = F("xy", 5i64, &arr)
    if !str_eq(f.r, "xy") { return 18i64 }
    if f.n != 5i64 { return 19i64 }
    if f.sl[2usize] != 30i64 { return 20i64 }
    return 0i64
}
"#;

/// riscv32 IR 源码：String/Vec/HashMap 局部 + `P` 聚合（字段偏移 0/24/48）。
const IR_SRC: &str = r#"// 2027-01-01 GL-08 G8-5b：freestanding 分配 API 需注入分配器（v1 注入形态：源码定义
// `#[no_mangle] extern "C" fn malloc/free`）；本探针只 `--emit-ir` 检查布局，注入最小桩即可。
#[no_mangle]
extern "C" fn malloc(n: usize) *mut u8 {
    return 0usize as *mut u8
}

#[no_mangle]
extern "C" fn free(p: *mut u8) {
}

struct P {
    s: String,
    v: Vec<i64>,
    k: i64
}

fn main() i64 {
    let mut p: P = P(string_from("ab"), vec_new(), 7i64)
    string_push_str(p.s, "cd")
    vec_push(p.v, 3i64)
    let mut m: HashMap<i64, i64> = hashmap_new()
    hashmap_insert(m, 1i64, 2i64)
    if string_len(p.s) != 4usize { return 1i64 }
    if vec_len(p.v) != 1usize { return 2i64 }
    if hashmap_len(m) != 1usize { return 3i64 }
    return 0i64
}
"#;

/// **riscv32 QEMU（五档）**：`size_of`/`offset_of` 为固定表示（String/Vec/HashMap 24、&str/&[i64]/UserSlice 16、
/// Cap 8；F 字段偏移 16/24）；含 `&str`/`&[i64]` 字段的结构体读写与切片索引全过（串口 `"AOK"`；失败 `F+码`；
/// panic `"P!"`；B5-R21 起 UART 写走 `Volatile<u32>`/`volatile_write`，多字符标记在 `-O2/-O3/-Os` 下可靠）。
#[test]
fn riscv32_qemu_fat_fields_and_fixed_sizes_are_consistent() {
    let Some(qemu) = find_qemu("qemu-system-riscv32") else {
        eprintln!("跳过 riscv32 QEMU 用例（没有 qemu-system-riscv32）");
        return;
    };
    let d = workdir("riscv32");
    let src = d.join("layout32.man");
    std::fs::write(&src, R32_SRC).expect("写 riscv32 源码");
    let mut ran = 0usize;
    for opt in ["-O0", "-O1", "-O2", "-O3", "-Os"] {
        let tag = &opt[1..];
        let elf = d.join(format!("layout32-{tag}.elf"));
        let serial = d.join(format!("layout32-{tag}.serial"));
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
        // B5-R21：等**完整**多字符标记（成功 "AOK" / panic "P!" / 失败 "F"+码 2 字节）——旧实现见到首字节
        // 'A'/'F'/'P' 就 break，可能截断失败码（只剩 'F'）；配合 volatile UART 在 -O2 下可靠。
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
            "riscv32 {opt} 固定布局/胖字段结构体应全过（串口 \"AOK\"；失败 F+码={fail_code:?}），实际串口：{out:?}"
        );
        assert!(
            !out.contains('F'),
            "riscv32 {opt} 固定布局/胖字段检查失败（串口 F+码={fail_code:?}）：{out:?}"
        );
        assert!(
            !out.contains("P!"),
            "riscv32 {opt} 触发 panic（串口 \"P!\"）：{out:?}"
        );
        ran += 1;
    }
    let _ = std::fs::remove_file(&src);
    assert_eq!(ran, 5, "应跑五档 -O0/-O1/-O2/-O3/-Os");
}

/// **riscv32 IR**：String 局部 `alloca { i8*, i64, i64 }, align 8`；Vec/HashMap 局部 `alloca { ptr, i64, i64 }, align 8`；
/// `P` 聚合槽 56B（24+24+8）；字段 GEP 偏移 24/48；String/Vec 以 24B typed 值 store（不再 12B 布局）。
#[test]
fn riscv32_ir_container_and_fat_slots_have_fixed_repr() {
    let d = workdir("ir");
    let src = d.join("layout_ir.man");
    std::fs::write(&src, IR_SRC).expect("写 IR 源码");
    let out = Command::new(lanc())
        .args([
            "--target",
            "riscv32-unknown-none-elf",
            "--freestanding",
            "-O0",
            "--emit-ir",
        ])
        .arg(&src)
        .output()
        .expect("跑 lanc riscv32 --emit-ir");
    assert!(
        out.status.success(),
        "riscv32 --emit-ir 应成功：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ir = String::from_utf8_lossy(&out.stdout).to_string();
    for needle in [
        "alloca { i8*, i64, i64 }, align 8", // String 局部：24B（旧 12B 布局 → 与 LLVM 不符）
        "alloca { ptr, i64, i64 }, align 8", // Vec / HashMap 局部：24B
        "alloca i8, i64 56, align 8",        // P 聚合槽：String 24 + Vec 24 + i64 8
        "getelementptr i8, ptr %t",          // 字段偏移 GEP（下面断 24/48）
        "store { i8*, i64, i64 }",           // String 24B typed store
        "store { ptr, i64, i64 }",           // Vec 24B typed store
    ] {
        assert!(ir.contains(needle), "riscv32 IR 应含 `{needle}`：\n{ir}");
    }
    assert!(
        ir.contains("i64 24") && ir.contains("i64 48"),
        "P 字段偏移应为 24（Vec）/48（k）：\n{ir}"
    );
    assert!(
        !ir.contains("alloca i8, i64 12, align 4") && !ir.contains("alloca i8, i64 36, align 4"),
        "不应再出现旧的 12B String/Vec/HashMap 布局槽：\n{ir}"
    );
}

/// **宿主 64 位运行期**：同一组固定 sizes/offsets 与 `P`（String/Vec/i64）、`F`（&str/&[i64]）、HashMap 操作全过。
#[test]
fn host_fixed_layout_sizes_offsets_and_container_fields_run() {
    let d = workdir("host");
    let src = d.join("layout_host.man");
    std::fs::write(&src, HOST_SRC).expect("写宿主源码");
    let out = Command::new(lanc())
        .args(["--run"])
        .arg(&src)
        .output()
        .expect("跑 lanc --run");
    assert!(
        out.status.success(),
        "宿主固定布局/容器字段程序应 exit 0：{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
