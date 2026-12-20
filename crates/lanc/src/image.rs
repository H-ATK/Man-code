//! `lanc --boot-image`：一条命令产**可启动**的 x86_64 镜像（M4）。
//!
//! 流水线就是 M3 手工验过的那条，现在收进编译器：
//!
//! ```text
//! Man 源码 → IR → kernel64.elf（链在 loader.ld 的基址上）
//!          → llvm-objcopy -O binary → kernel64.bin
//!          → 写 loader.s（`.incbin` 它）+ loader.ld → clang → ld.lld
//!          → 可启动 ELF32（multiboot 头 + 内嵌 64 位内核）
//! ```
//!
//! **为什么必须两步**：QEMU 的 multiboot 只接受 ELFCLASS32，
//! 64 位内核只能由 32 位代码切完长模式后跳进去。
//! 见 `docs/l5b/boot-x86_64-design.md`、`docs/l5b/boot-m3-handoff.md`。
//!
//! **加载器是嵌进编译器的**（`include_str!`），不是到磁盘上找 `boot/`：
//! 装完的 `lanc` 没有源码树，`--boot-image` 必须照样能用。

use std::path::{Path, PathBuf};
use std::process::Command;

/// 手写加载器（M1/M2 的产物）。`.incbin "kernel64.bin"` 要求 blob 与它同目录。
pub(crate) const LOADER_ASM: &str = include_str!("../../../boot/loader.s");
/// 加载器的链接脚本。**内核装载基址以它为准**——这是唯一来源。
pub(crate) const LOADER_LD: &str = include_str!("../../../boot/loader.ld");

/// 从 `loader.ld` 里读出内核装载基址。
///
/// 规则：`.kernel` 段那一行之前、**最近**的 `. = 0x...;`。
/// 加载器自己的基址（`0x100000`）排在更前面，所以取"最近的"正好跳过它。
///
/// 这样基址只在 `boot/loader.ld` 里写一次；编译器照着同一个数给内核写链接脚本，
/// 两边不会各写一份然后漂掉。
pub(crate) fn loader_base(ld: &str) -> Option<u64> {
    let mut base = None;
    for line in ld.lines() {
        let t = line.trim();
        if t.starts_with(".kernel") {
            return base;
        }
        if let Some(rest) = t.strip_prefix(". = ") {
            let v = rest.split(';').next()?.trim();
            let v = v.strip_prefix("0x").unwrap_or(v);
            base = u64::from_str_radix(v, 16).ok();
        }
    }
    None
}

/// `--boot-image` 的产物信息（给调用方打印）。
pub(crate) struct Built {
    pub path: PathBuf,
    pub base: u64,
    pub blob: u64,
}

/// 产镜像：Man 内核链在 `loader.ld` 的基址上，再和 32 位加载器拼成一个 ELF32。
pub(crate) fn build(ir: &str, triple: &str, opt: &str, out: &Path) -> Result<Built, String> {
    let base = loader_base(LOADER_LD)
        .ok_or("读不出 `boot/loader.ld` 里的内核基址：`.kernel` 段之前应有一行 `. = 0x...;`")?;

    // 第 406 轮：清扫死进程留下的 `lanc-boot-image-<pid>`（强杀时 TempDirGuard 走不到；中间目录无保留价值；
    // 只删已死 PID、非自己）。
    sweep_dead_boot_image_dirs(std::process::id());
    let dir = std::env::temp_dir().join(format!("lanc-boot-image-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| format!("建不了临时目录 {}：{e}", dir.display()))?;
    // 第 299 轮：`lanc-boot-image-<pid>` 只是构建中间目录（kernel.ll/.o/elf/bin、loader.*）；
    // 最终产物写到 `out`。用 Drop 守卫在成功/失败/提前返回时都回收，避免 `%TEMP%` 每构建一次
    // 就多一个目录（旧行为实测累积 5,000+ 个目录）。
    struct TempDirGuard(std::path::PathBuf);
    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _temp_dir = TempDirGuard(dir.clone());

    // `-o` 可能是相对路径，而加载器那一步要在临时目录里汇编；
    // 先做成绝对路径，否则产物会掉进临时目录。
    let out = std::path::absolute(out).map_err(|e| format!("解析输出路径失败：{e}"))?;

    let kll = dir.join("kernel.ll");
    let kobj = dir.join("kernel.o");
    let kelf = dir.join("kernel64.elf");
    let kbin = dir.join("kernel64.bin");
    std::fs::write(&kll, ir).map_err(|e| format!("写不了 IR：{e}"))?;

    // 1. IR → 64 位目标文件。关 SSE：裸机 CR4.OSFXSR=0，XMM 指令会 #UD（L4.5 的教训）。
    run(
        Command::new(crate::find_tool("clang"))
            .arg("-target")
            .arg(triple)
            .arg(opt)
            .args(["-mno-sse", "-mno-sse2", "-mno-mmx", "-mno-red-zone", "-c"])
            .arg(&kll)
            .arg("-o")
            .arg(&kobj),
        "clang（内核）",
    )?;

    // 2. 链到基址。脚本里的 `ASSERT(_start == base)` 在这里生效。
    let kld = dir.join("kernel.ld");
    std::fs::write(&kld, crate::linker_script(base)).map_err(|e| format!("写不了链接脚本：{e}"))?;
    run(
        Command::new(crate::find_tool("ld.lld"))
            .arg("-T")
            .arg(&kld)
            .arg("-e")
            .arg("_start")
            .arg("--build-id=none")
            .args(["-z", "noseparate-code"])
            .arg("-o")
            .arg(&kelf)
            .arg(&kobj),
        "ld.lld（内核）",
    )?;

    // 3. ELF64 → 平铺 blob。`.bss` 是 NOBITS 不进来；内核自己的 `_start` 桩
    //    会用 `rep stosb` 抹零，blob 不用背它。
    run(
        Command::new(crate::find_tool("llvm-objcopy"))
            .args(["-O", "binary"])
            .arg(&kelf)
            .arg(&kbin),
        "llvm-objcopy",
    )?;

    // 4. 加载器 + blob。`.incbin` 在**汇编时**按当前目录解析，
    //    所以三个文件都写进同一个目录、并以它为 cwd。
    std::fs::write(dir.join("loader.s"), LOADER_ASM)
        .map_err(|e| format!("写不了 loader.s：{e}"))?;
    std::fs::write(dir.join("loader.ld"), LOADER_LD)
        .map_err(|e| format!("写不了 loader.ld：{e}"))?;
    run(
        Command::new(crate::find_tool("clang"))
            .current_dir(&dir)
            .args(["-target", "i386-unknown-none", "-mno-sse", "-c"])
            .arg("loader.s")
            .arg("-o")
            .arg("loader.o"),
        "clang（加载器）",
    )?;
    run(
        Command::new(crate::find_tool("ld.lld"))
            .current_dir(&dir)
            .arg("-T")
            .arg("loader.ld")
            .arg("-o")
            .arg(&out)
            .arg("loader.o"),
        "ld.lld（镜像）",
    )?;

    let blob = std::fs::metadata(&kbin).map(|m| m.len()).unwrap_or(0);
    Ok(Built {
        path: out,
        base,
        blob,
    })
}

/// 跑一条命令；失败时把 stderr 原样带出来（诊断不能吞）。
fn run(cmd: &mut Command, what: &str) -> Result<(), String> {
    let out = cmd.output().map_err(|e| format!("跑不了 {what}：{e}"))?;
    if out.status.success() {
        return Ok(());
    }
    let mut msg = format!("{what} 失败");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let stderr = stderr.trim_end();
    if !stderr.is_empty() {
        msg.push_str("：\n");
        msg.push_str(stderr);
    }
    Err(msg)
}

/// 第 406 轮：清扫死进程留下的 `lanc-boot-image-<pid>` 临时构建目录（只删已死 PID、非自己）。
fn sweep_dead_boot_image_dirs(my_pid: u32) {
    let Ok(rd) = std::fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    for ent in rd.flatten() {
        let name = ent.file_name().to_string_lossy().to_string();
        let Some(rest) = name.strip_prefix("lanc-boot-image-") else {
            continue;
        };
        let Ok(pid) = rest.parse::<u32>() else {
            continue;
        };
        if pid == my_pid || crate::lsp::pid_alive(pid) {
            continue;
        }
        let _ = std::fs::remove_dir_all(ent.path());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loader_base_comes_from_the_shipped_loader_ld() {
        assert_eq!(loader_base(LOADER_LD), Some(0x200000));
    }

    #[test]
    fn loader_base_skips_the_loaders_own_base() {
        let ld = ". = 0x100000;\n.text : { *(.text) }\n. = 0x400000;\n.kernel : { *(.kernel) }\n";
        assert_eq!(loader_base(ld), Some(0x400000));
    }

    #[test]
    fn loader_base_is_none_without_a_placement() {
        assert_eq!(loader_base(". = 0x100000;\n.text : { *(.text) }\n"), None);
    }

    #[test]
    fn loader_asm_incbins_the_blob_by_relative_name() {
        // 文件名是编译器和 loader.s 之间的契约；改了这里，汇编就会失败。
        assert!(LOADER_ASM.contains(".incbin \"kernel64.bin\""));
    }

    #[test]
    fn kernel_script_asserts_entry_at_base() {
        // 这两条断言防的正是 M3 的静默跳飞（`.eh_frame` 孤儿段把入口挤离基址）。
        let script = crate::linker_script(0x200000);
        assert!(
            script.contains("ASSERT(ADDR(.text) == 0x200000"),
            "内核链接脚本必须要求 .text 从基址开始：\n{script}"
        );
        assert!(
            script.contains("ASSERT(!DEFINED(_start) || _start == 0x200000"),
            "内核链接脚本必须有「入口 == 基址」断言：\n{script}"
        );
    }
}
