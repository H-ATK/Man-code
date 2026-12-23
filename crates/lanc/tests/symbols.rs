//! GAP-18（部分）：freestanding 内核产物的**符号/动态依赖审计**。
//!
//! 关闭条件要求"启动状态契约 + 桩 + QEMU 回归"。本文件先把可自动化的部分钉死：
//! - `--freestanding --kernel-only` 的 ELF **没有未定义符号**（`llvm-nm -u` 为空）；
//! - **没有动态依赖**（`llvm-readelf -d` 无 NEEDED、无 `.dynamic` section）；
//! - `_start` 位于镜像基址（由 lanc 的链接脚本 ASSERT 保证，这里只复核入口符号存在）。
//!
//! 缺工具链就跳过并打印原因（不假装通过）。

use std::path::PathBuf;
use std::process::Command;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn dir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("lanc-symbols-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("建临时目录");
    d
}

fn find_tool(name: &str) -> Option<PathBuf> {
    let path = std::env::var("PATH").ok()?;
    for d in std::env::split_paths(&path) {
        for suffix in ["", ".exe"] {
            let p = d.join(format!("{name}{suffix}"));
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

fn source(name: &str, text: &str) -> PathBuf {
    let p = dir().join(name);
    std::fs::write(&p, text).expect("写源码");
    p
}

/// 编一个 `--freestanding --kernel-only` 内核 ELF。
fn build_kernel(name: &str, extra: &[&str]) -> PathBuf {
    let src = source(
        &format!("{name}.man"),
        "#[panic_handler]\nfn on_panic() ! {\n    loop { }\n}\n#[entry]\nfn _start() {\n    let mut acc: i64 = 0\n    let mut i: i64 = 0\n    while i < 3i64 {\n        acc = acc + i\n        i = i + 1i64\n    }\n    loop { }\n}\n",
    );
    let out = dir().join(format!("{name}.elf"));
    let mut cmd = Command::new(lanc());
    cmd.arg("--freestanding")
        .arg("--kernel-only")
        .arg("-o")
        .arg(&out);
    for a in extra {
        cmd.arg(a);
    }
    cmd.arg(&src);
    let o = cmd.output().expect("跑 lanc");
    assert!(
        o.status.success(),
        "构建失败：{}",
        String::from_utf8_lossy(&o.stderr)
    );
    out
}

fn nm_undefined(elf: &PathBuf) -> Option<String> {
    let nm = find_tool("llvm-nm")?;
    let out = Command::new(nm)
        .arg("-u")
        .arg(elf)
        .output()
        .expect("跑 llvm-nm");
    assert!(
        out.status.success(),
        "llvm-nm 失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Some(String::from_utf8_lossy(&out.stdout).to_string())
}

fn readelf_dynamic(elf: &PathBuf) -> Option<String> {
    let re = find_tool("llvm-readelf")?;
    let out = Command::new(re)
        .arg("-d")
        .arg(elf)
        .output()
        .expect("跑 llvm-readelf");
    assert!(
        out.status.success(),
        "llvm-readelf 失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Some(String::from_utf8_lossy(&out.stdout).to_string())
}

#[test]
fn kernel_elf_has_no_undefined_symbols() {
    let elf = build_kernel("sym_x64", &[]);
    let Some(undef) = nm_undefined(&elf) else {
        eprintln!("跳过：没有 llvm-nm");
        return;
    };
    assert!(
        undef.trim().is_empty(),
        "freestanding 内核不能有未定义符号：\n{undef}"
    );
}

#[test]
fn kernel_elf_has_no_dynamic_dependencies() {
    let elf = build_kernel("dyn_x64", &[]);
    let Some(dyninfo) = readelf_dynamic(&elf) else {
        eprintln!("跳过：没有 llvm-readelf");
        return;
    };
    assert!(
        !dyninfo.contains("NEEDED"),
        "freestanding 内核不能有动态依赖（NEEDED）：\n{dyninfo}"
    );
    assert!(
        !dyninfo.contains(".dynamic"),
        "freestanding 内核不应有 .dynamic：\n{dyninfo}"
    );
}

#[test]
fn kernel_elf_has_entry_symbol() {
    let elf = build_kernel("entry_x64", &[]);
    let nm = match find_tool("llvm-nm") {
        Some(nm) => nm,
        None => {
            eprintln!("跳过：没有 llvm-nm");
            return;
        }
    };
    let out = Command::new(nm).arg(&elf).output().expect("跑 llvm-nm");
    let symbols = String::from_utf8_lossy(&out.stdout);
    assert!(
        symbols.lines().any(|l| l.contains("_start")),
        "内核 ELF 里应存在 `_start` 符号：\n{symbols}"
    );
}

#[test]
fn i386_kernel_elf_has_no_undefined_symbols() {
    let elf = build_kernel("sym_i386", &["--target", "i386-unknown-none"]);
    let Some(undef) = nm_undefined(&elf) else {
        eprintln!("跳过：没有 llvm-nm");
        return;
    };
    assert!(
        undef.trim().is_empty(),
        "i386 freestanding 内核不能有未定义符号：\n{undef}"
    );
}
