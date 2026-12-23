//! `.mans` 库的真实索引（P0-22 / D34）。
//!
//! 以前两条 resolve 路径都传 `NoLibraries`，而 `use` 只校验 `has_const`，
//! 于是 `use uart::put`（函数）永远报 `E-LIB-NOT-FOUND` —— 文档承诺的
//! "根目录 `.mans` 免导入/库调用"实际不可用。
//!
//! 现在：库名 = 文件名、导出 = 顶层 `fn`/`const`；`use` 两件都认；
//! 库项被拼进同一程序（符号 `l.put`），所以调用能真链接、真跑。

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

fn lanc() -> &'static str {
    env!("CARGO_BIN_EXE_lanc")
}

fn qemu() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(path) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path) {
            candidates.push(dir.join("qemu-system-x86_64.exe"));
            candidates.push(dir.join("qemu-system-x86_64"));
        }
    }
    candidates.push(PathBuf::from(
        r"C:\Program Files\qemu\qemu-system-x86_64.exe",
    ));
    candidates.into_iter().find(|p| p.is_file())
}

/// 建一个"库 + 主程序"的目录，返回主文件路径。
fn fixture(name: &str, lib: &str, main: &str) -> PathBuf {
    let dir = std::env::temp_dir()
        .join(format!("lanc-mans-{}", std::process::id()))
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(dir.join("uart.mans"), lib).expect("写库");
    let main_path = dir.join("main.man");
    std::fs::write(&main_path, main).expect("写主文件");
    main_path
}

const LIB: &str = r#"
const COM1: u16 = 0x3F8

unsafe fn put(ch: u8) {
    let port: u16 = 0x3F8
    asm!("outb $0, $1", in(reg) ch, in("dx") port)
}
"#;

const MAIN: &str = r#"
use uart::put
use uart::COM1

#[panic_handler]
fn on_panic() ! { loop { } }

#[entry]
fn _start() {
    unsafe { put(0x4B) }
    loop { }
}
"#;

/// `use uart::put`（函数）必须通过——这是 P0-22 的核心。
#[test]
fn use_of_a_library_function_resolves() {
    let src = fixture("ok", LIB, MAIN);
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    assert!(
        out.status.success(),
        "`use uart::put` 应该通过：{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// 库里没有的名字仍然要报 `E-LIB-NOT-FOUND`（索引不是"什么都放行"）。
#[test]
fn unknown_library_name_is_still_rejected() {
    let src = fixture("bad", LIB, &MAIN.replace("use uart::put", "use uart::nope"));
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "不存在的库函数必须报错：{err}");
    assert!(
        err.contains("E-LIB-NOT-FOUND"),
        "应报 E-LIB-NOT-FOUND：{err}"
    );
}

/// 库函数本身不该触发"遮蔽库函数要给 `#[override]`"——它**就是**库函数。
#[test]
fn library_item_does_not_shadow_itself() {
    let src = fixture("noshadow", LIB, MAIN);
    let out = Command::new(lanc())
        .arg("--check")
        .arg(&src)
        .output()
        .expect("跑 lanc");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        !err.contains("E-SHADOW-WITHOUT-OVERRIDE"),
        "库项不该和自己冲突：{err}"
    );
}

/// 端到端：库函数真的被调用（QEMU 串口打 `K`）。
#[test]
fn library_function_actually_runs() {
    let Some(qemu) = qemu() else {
        eprintln!("跳过：没有 qemu");
        return;
    };
    let src = fixture("run", LIB, MAIN);
    let elf = src.with_extension("elf");
    let build = Command::new(lanc())
        .args(["--freestanding", "-o"])
        .arg(&elf)
        .arg(&src)
        .output()
        .expect("跑 lanc");
    assert!(
        build.status.success(),
        "构建失败：{}",
        String::from_utf8_lossy(&build.stderr)
    );

    let serial = elf.with_extension("txt");
    let _ = std::fs::remove_file(&serial);
    let mut child = Command::new(qemu)
        .arg("-kernel")
        .arg(&elf)
        .arg("-m")
        .arg("128")
        .arg("-serial")
        .arg(format!("file:{}", serial.display()))
        .arg("-display")
        .arg("none")
        .arg("-no-reboot")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("启动 QEMU");
    std::thread::sleep(Duration::from_secs(3));
    let _ = child.kill();
    let _ = child.wait();

    let got = std::fs::read(&serial).unwrap_or_default();
    assert_eq!(
        got,
        b"BLK",
        "库里的 `put` 应该真的写出 'K'：{:?}",
        String::from_utf8_lossy(&got)
    );
    let _ = Path::new(&serial);
}
