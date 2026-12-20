//! L7p：包级命令 `lanc build` / `lanc run`（读 `mans.toml`，14 章 §3.2.2）。
//!
//! **为什么 spawn 自己而不是复刻一遍编译流水线**：
//!
//! - 单文件编译的参数/阶段（`--check`/`-O`/`--target`/`--freestanding`）都在 `main()` 里，
//!   复刻等于把"第二套驱动"养起来，早晚和主路径漂移；
//! - 仓库里已有的同类做法就是 spawn 自己（`lsp` 的检查、`doctor` 的 D10/D11），
//!   进程隔离还顺带把 panic 挡在父子之间。
//!
//! 约定（v1 的包模型只有 `[package]` + `[dependencies]`，没有 `[build] entry`）：
//!
//! - 源文件固定 `src/main.man`；
//! - 产物 `target/<name><后缀>`（不污染源码目录）；后缀按**有效目标**：`--freestanding` 无 `--target` 时等同
//!   `x86_64-unknown-none` → `.elf`；`*-none*` → `.elf`，`*-windows-*` → `.exe`，host 默认走平台后缀（第 419 轮修：
//!   旧 `build --freestanding` 无 `--target` 时按 host 命名出 `target/p.exe`——实际是 9 KB 可启动 ELF 镜像）；
//! - 从当前目录**向上**找 `mans.toml`（像 cargo），找不到就报错，不猜。

use std::path::{Path, PathBuf};

/// 从 `start` 向上找含 `mans.toml` 的目录。
pub(crate) fn find_package_root(start: &Path) -> Option<PathBuf> {
    let mut dir = start.to_path_buf();
    loop {
        if dir.join("mans.toml").is_file() {
            return Some(dir);
        }
        if !dir.pop() {
            return None;
        }
    }
}

fn exe_suffix() -> &'static str {
    if cfg!(windows) {
        ".exe"
    } else {
        ""
    }
}

/// 包产物的扩展名：host 跟平台走，交叉目标不能冒充 `.exe`。
///
/// `aarch64-unknown-none` 产的是 ELF，叫 `.exe` 会让用户双击/上传到错误地方；
/// `*-windows-*` 才是 `.exe`，`*-none*` 用 `.elf`，其余 ELF/Linux 不加扩展名。
fn artifact_extension(target: Option<&str>) -> &'static str {
    match target {
        None => exe_suffix(),
        Some(t) if t.contains("windows") => ".exe",
        Some(t) if t.contains("none") => ".elf",
        Some(_) => "",
    }
}

/// 第 419 轮：**有效目标**——`--freestanding` 且没给 `--target` 时，子编译驱动按 `x86_64-unknown-none` 编，
/// 产物是裸机 ELF/可启动镜像；旧 `locate(opts.target)` 只传显式 target → None → 按 host 命名出 `.exe`
/// （实测 `lanc build --freestanding` 生成 `target/p.exe`，其实是 9 KB 可启动镜像，用户会当 Windows exe 双击）。
fn effective_target(target: Option<&str>, freestanding: bool) -> Option<&str> {
    match target {
        Some(t) => Some(t),
        None if freestanding => Some("x86_64-unknown-none"),
        None => None,
    }
}

/// 包的产物路径：`target/<name><ext>`。
fn artifact_path(root: &Path, name: &str, target: Option<&str>) -> PathBuf {
    root.join("target")
        .join(format!("{name}{}", artifact_extension(target)))
}

struct BuildArgs {
    /// `--target <triple>`
    target: Option<String>,
    /// `--freestanding`（裸机产物用）
    freestanding: bool,
    /// `-O0`…`-O3`（默认 `-O2`：包构建是发布口吻）
    opt: String,
    /// 额外原样透传给编译驱动的参数
    passthrough: Vec<String>,
}

/// 解析 `build`/`run` 共用的参数。
fn parse_build_args(args: &[String], for_run: bool) -> Result<BuildArgs, String> {
    let mut out = BuildArgs {
        target: None,
        freestanding: false,
        opt: "-O2".to_string(),
        passthrough: Vec::new(),
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--target" => {
                i += 1;
                // 第 399 轮：`--target` 值缺/空/以 `-` 开头（如 `build --target -O2`、`--target --check`）旧被当成 triple
                // 传给子 lanc → 子报「`--target` 需要一个目标三元组」但 build 返回 **exit 1**（用法错应 2）；`run
                // --target -O2` 更被当成交叉目标报「不能在本机执行」。现在在 build/run 解析层就拒绝 → exit 2。
                let v = args
                    .get(i)
                    .cloned()
                    .filter(|t| !t.is_empty() && !t.starts_with('-'))
                    .ok_or_else(|| {
                        "`--target` 需要一个 triple（如 `x86_64-unknown-none` / `aarch64-unknown-none`）"
                            .to_string()
                    })?;
                out.target = Some(v);
            }
            "--freestanding" => out.freestanding = true,
            // 第 387 轮：`build/run -O9`（或 `-O`）旧把任意 `-O*` 透传给子 `lanc` → 子进程报「不是合法优化级别」
            // 但 build 返回 **exit 1**（用法错误应 exit 2，和 `lanc -O9`/`build --bogus` 不一致）。
            "-O0" | "-O1" | "-O2" | "-O3" | "-Os" => out.opt = args[i].clone(),
            other if other.starts_with("-O") => {
                return Err(format!(
                    "`{other}` 不是合法优化级别（只支持 `-O0` / `-O1` / `-O2` / `-O3` / `-Os`）"
                ));
            }
            "--overflow-checks" => {
                i += 1;
                // 第 399 轮：非法值（`--overflow-checks bogus` / `=bogus`）旧透传子 lanc → 子报「只接受 on 或 off」
                // 但 build 返回 **exit 1**（用法错应 2，与 `lanc -O9`/`build -O9`（387 修）不一致）；现在解析层校验。
                let v = args
                    .get(i)
                    .cloned()
                    .ok_or_else(|| "`--overflow-checks` 需要 on/off".to_string())?;
                if !matches!(v.as_str(), "on" | "off" | "true" | "false" | "yes" | "no") {
                    return Err("`--overflow-checks` 只接受 `on` 或 `off`".to_string());
                }
                out.passthrough.push("--overflow-checks".to_string());
                out.passthrough.push(v);
            }
            other if other.starts_with("--overflow-checks=") => {
                let v = other.trim_start_matches("--overflow-checks=");
                if !matches!(v, "on" | "off" | "true" | "false" | "yes" | "no") {
                    return Err("`--overflow-checks` 只接受 `on` 或 `off`".to_string());
                }
                out.passthrough.push(other.to_string())
            }
            other => {
                let hint = if for_run {
                    "用法：lanc run [--target T] [-O0..-O3|-Os] [--freestanding] [--overflow-checks=on|off]"
                } else {
                    "用法：lanc build [--target T] [-O0..-O3|-Os] [--freestanding] [--overflow-checks=on|off]"
                };
                return Err(format!("不认识的参数 `{other}`\n{hint}"));
            }
        }
        i += 1;
    }
    Ok(out)
}

/// 解析出（包根, 包名, 源文件, 产物）四件套；失败时返回**可行动**的错误文本。
fn locate(target: Option<&str>) -> Result<(PathBuf, String, PathBuf, PathBuf), String> {
    let cwd = std::env::current_dir().map_err(|e| format!("拿不到当前目录：{e}"))?;
    let Some(root) = find_package_root(&cwd) else {
        return Err(format!(
            "当前目录往上都找不到 `mans.toml`（{}）\n\
             先 `lanc new <名字>` 建一个包，或 cd 到包目录",
            cwd.display()
        ));
    };
    let manifest = crate::pkg::load_manifest(&root).map_err(|e| e.message)?;
    let src = root.join("src").join("main.man");
    if !src.is_file() {
        return Err(format!(
            "包里没有 `src/main.man`（{}）\n\
             v1 的包约定源文件固定是 `src/main.man`",
            src.display()
        ));
    }
    let out = artifact_path(&root, &manifest.name, target);
    Ok((root, manifest.name, src, out))
}

/// 组出要 spawn 的编译命令参数。
fn compile_args(b: &BuildArgs, src: &Path, out: &Path) -> Vec<String> {
    let mut v: Vec<String> = vec![b.opt.clone(), "-o".to_string(), out.display().to_string()];
    if let Some(t) = &b.target {
        v.push("--target".to_string());
        v.push(t.clone());
    }
    if b.freestanding {
        v.push("--freestanding".to_string());
    }
    v.extend(b.passthrough.iter().cloned());
    v.push(src.display().to_string());
    v
}

fn self_exe() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|e| format!("拿不到自己的路径：{e}"))
}

/// `lanc build`：编包 → 产物落 `target/<name>`。
pub(crate) fn build(args: &[String]) -> i32 {
    let opts = match parse_build_args(args, false) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("错误：{e}");
            return 2;
        }
    };
    let (root, name, src, out) =
        match locate(effective_target(opts.target.as_deref(), opts.freestanding)) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("错误：{e}");
                return 2;
            }
        };
    // 产物目录要先建：编译驱动只写文件，不建目录
    if let Some(dir) = out.parent() {
        if let Err(e) = std::fs::create_dir_all(dir) {
            eprintln!("错误：建不了产物目录 `{}`：{e}", dir.display());
            return 1;
        }
    }
    let exe = match self_exe() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("错误：{e}");
            return 1;
        }
    };
    let argv = compile_args(&opts, &src, &out);
    let status = std::process::Command::new(&exe)
        .args(&argv)
        .current_dir(&root)
        .status();
    match status {
        Ok(s) if s.success() => {
            println!("已构建 `{name}` → {}", out.display());
            0
        }
        Ok(s) => {
            // 编译驱动自己已经把诊断打到 stderr，这里只补一句"是哪一步"
            eprintln!("构建失败（编译驱动退出码 {}）", s.code().unwrap_or(-1));
            1
        }
        Err(e) => {
            eprintln!("错误：跑不起来编译驱动：{e}");
            1
        }
    }
}

/// `lanc run`：先 build（同一套参数），再执行产物，**透传退出码**。
pub(crate) fn run(args: &[String]) -> i32 {
    let opts = match parse_build_args(args, true) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("错误：{e}");
            return 2;
        }
    };
    if let Some(t) = &opts.target {
        if t != crate::host_triple() {
            eprintln!(
                "错误：`lanc run --target {t}` 不能在本机执行（交叉产物要 QEMU/目标机）\n\
                 先 `lanc build --target {t}`，再在目标环境跑"
            );
            return 2;
        }
    }
    // 第 395 轮：`run --freestanding` 旧**先构建**（写出 `target/<name>.exe`、stdout 打印「启动镜像：…」）
    // 再报「裸机镜像宿主机跑不了」exit 2——非法组合仍产生构建副作用与输出；现在在 locate/构建之前就拒绝
    // （与 `run --target <交叉>` 一致；`build --freestanding` 不变）。
    if opts.freestanding {
        eprintln!(
            "错误：`lanc run --freestanding` 不能在本机跑裸机产物（`--freestanding` 产物要在 QEMU/目标机里跑）\n\
             要构建镜像请用 `lanc build --freestanding`，再按 QEMU/目标机方式运行；要本机运行请去掉 `--freestanding`"
        );
        return 2;
    }
    // 第 395 轮：run 的 freestanding 分支已前移（不再用 `name`），改名 `_name` 避免未使用告警。
    let (root, _name, src, out) =
        match locate(effective_target(opts.target.as_deref(), opts.freestanding)) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("错误：{e}");
                return 2;
            }
        };
    if let Some(dir) = out.parent() {
        if let Err(e) = std::fs::create_dir_all(dir) {
            eprintln!("错误：建不了产物目录 `{}`：{e}", dir.display());
            return 1;
        }
    }
    let exe = match self_exe() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("错误：{e}");
            return 1;
        }
    };
    let argv = compile_args(&opts, &src, &out);
    let compiled = std::process::Command::new(&exe)
        .args(&argv)
        .current_dir(&root)
        .status();
    match compiled {
        Ok(s) if s.success() => {}
        Ok(s) => {
            eprintln!("构建失败（编译驱动退出码 {}）", s.code().unwrap_or(-1));
            return 1;
        }
        Err(e) => {
            eprintln!("错误：跑不起来编译驱动：{e}");
            return 1;
        }
    }
    // （第 395 轮起 `--freestanding` 已在构建前拒绝，不会走到这里。）
    let run = std::process::Command::new(&out).current_dir(&root).status();
    match run {
        Ok(s) => s.code().unwrap_or(0) as u8 as i32,
        Err(e) => {
            eprintln!("错误：跑不起来产物 `{}`：{e}", out.display());
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 第 419 轮：`--freestanding` 无 `--target` 的有效目标是 `x86_64-unknown-none`（→ `.elf`）；显式 target 不被覆盖。
    #[test]
    fn effective_target_treats_freestanding_as_none_target() {
        assert_eq!(effective_target(None, false), None);
        assert_eq!(effective_target(None, true), Some("x86_64-unknown-none"));
        assert_eq!(
            effective_target(Some("aarch64-unknown-none"), true),
            Some("aarch64-unknown-none")
        );
        assert_eq!(
            effective_target(Some("x86_64-pc-windows-msvc"), false),
            Some("x86_64-pc-windows-msvc")
        );
    }

    #[test]
    fn artifact_extension_follows_target() {
        assert_eq!(artifact_extension(None), exe_suffix());
        assert_eq!(artifact_extension(Some("aarch64-unknown-none")), ".elf");
        assert_eq!(artifact_extension(Some("riscv64-unknown-none-elf")), ".elf");
        assert_eq!(artifact_extension(Some("x86_64-pc-windows-msvc")), ".exe");
        assert_eq!(artifact_extension(Some("x86_64-unknown-linux-gnu")), "");
    }
}
