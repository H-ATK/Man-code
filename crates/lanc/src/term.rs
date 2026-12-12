//! L6d 终端壳：把 stdin 切到 raw-mode、打开 ANSI/VT 输出。
//!
//! **只有这一层碰 Win32**，且只在真交互时用。逻辑（按键解析、渲染）在
//! `screen.rs`，可脱离终端测试。
//!
//! 用 FFI 直接调 `kernel32`，不引 crate——和项目其余部分一致。

#[cfg(windows)]
mod imp {
    use std::os::windows::io::AsRawHandle;

    /// `STD_INPUT_HANDLE` / `STD_OUTPUT_HANDLE`
    const STD_INPUT: u32 = -10i32 as u32;
    const STD_OUTPUT: u32 = -11i32 as u32;

    const ENABLE_PROCESSED_INPUT: u32 = 0x0001;
    const ENABLE_LINE_INPUT: u32 = 0x0002;
    const ENABLE_ECHO_INPUT: u32 = 0x0004;
    const ENABLE_VIRTUAL_TERMINAL_INPUT: u32 = 0x0200;
    const ENABLE_PROCESSED_OUTPUT: u32 = 0x0001;
    const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetStdHandle(which: u32) -> isize;
        fn GetConsoleMode(handle: isize, mode: *mut u32) -> i32;
        fn SetConsoleMode(handle: isize, mode: u32) -> i32;
    }

    /// raw-mode 守卫：Drop 时恢复原模式（panic 也能恢复）。
    pub struct RawMode {
        hin: isize,
        hout: isize,
        in_mode: u32,
        out_mode: u32,
        ok: bool,
        /// 是否真的拿到了 VT 输入（方向键会变成 ESC 序列）
        vt_input: bool,
    }

    impl RawMode {
        /// 尝试进入 raw-mode。**stdin/stdout 不是控制台时返回 ok=false**
        /// （比如被管道重定向），调用方应据此给出明确提示而不是假装成功。
        ///
        /// 输入模式**分两级降级**：
        /// 1. 关行缓冲/回显 + 开 VT 输入（方向键是 `ESC [ X`）
        /// 2. 只关行缓冲/回显（方向键拿不到，但单键立即可读）
        ///
        /// 第 1 步在某些 conhost 上会被**整体拒绝**：把不支持的标志位塞进一次调用，
        /// 整个 `SetConsoleMode` 失败。不检查返回值就会静默停在行缓冲模式，
        /// 表现为「打字没反应，要按回车才动」。
        pub fn enable() -> Self {
            unsafe {
                let hin = GetStdHandle(STD_INPUT);
                let hout = GetStdHandle(STD_OUTPUT);
                let mut in_mode = 0u32;
                let mut out_mode = 0u32;
                let ok = GetConsoleMode(hin, &mut in_mode) != 0
                    && GetConsoleMode(hout, &mut out_mode) != 0;
                if !ok {
                    return Self {
                        hin,
                        hout,
                        in_mode,
                        out_mode,
                        ok: false,
                        vt_input: false,
                    };
                }
                let base_in =
                    in_mode & !(ENABLE_LINE_INPUT | ENABLE_ECHO_INPUT | ENABLE_PROCESSED_INPUT);
                let with_vt = base_in | ENABLE_VIRTUAL_TERMINAL_INPUT;
                let mut vt_input = true;
                if SetConsoleMode(hin, with_vt) == 0 {
                    vt_input = false;
                    SetConsoleMode(hin, base_in);
                }
                let raw_out =
                    out_mode | ENABLE_PROCESSED_OUTPUT | ENABLE_VIRTUAL_TERMINAL_PROCESSING;
                SetConsoleMode(hout, raw_out);
                Self {
                    hin,
                    hout,
                    in_mode,
                    out_mode,
                    ok: true,
                    vt_input,
                }
            }
        }

        pub fn is_raw(&self) -> bool {
            self.ok
        }

        /// 方向键能不能被识别成 `ESC [ X`。为假时方向键不可用（打字仍正常）。
        pub fn vt_input(&self) -> bool {
            self.vt_input
        }
    }

    impl Drop for RawMode {
        fn drop(&mut self) {
            if self.ok {
                unsafe {
                    SetConsoleMode(self.hin, self.in_mode);
                    SetConsoleMode(self.hout, self.out_mode);
                }
            }
        }
    }

    /// 终端尺寸 `(cols, rows)`；拿不到时给 80×24。
    pub fn size() -> (usize, usize) {
        // 用环境变量兜底：COLUMNS/LINES 在多数终端里可用
        let cols = std::env::var("COLUMNS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(80usize);
        let rows = std::env::var("LINES")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(24usize);
        (cols, rows)
    }

    /// 这个句柄是不是控制台。
    pub fn stdin_is_console() -> bool {
        use std::io::IsTerminal;
        std::io::stdin().is_terminal()
    }

    /// 终端能力探针：把每一步的成败都打出来。
    ///
    /// 存在的理由：raw-mode 失败时表现是「打字没反应」，光看现象分不清是
    /// 行缓冲没关、VT 输入被拒、还是根本没拿到控制台。跑一次就知道。
    pub fn probe() -> String {
        use std::io::IsTerminal;
        let mut s = String::new();
        s.push_str(&format!(
            "stdin 是终端: {}\nstdout 是终端: {}\n",
            std::io::stdin().is_terminal(),
            std::io::stdout().is_terminal()
        ));
        unsafe {
            let hin = GetStdHandle(STD_INPUT);
            let hout = GetStdHandle(STD_OUTPUT);
            let mut in_mode = 0u32;
            let mut out_mode = 0u32;
            let gin = GetConsoleMode(hin, &mut in_mode);
            let gout = GetConsoleMode(hout, &mut out_mode);
            s.push_str(&format!(
                "GetConsoleMode(stdin)  = {gin}  mode={in_mode:#010x}\n\
                 GetConsoleMode(stdout) = {gout} mode={out_mode:#010x}\n"
            ));
            if gin == 0 || gout == 0 {
                s.push_str("→ 拿不到控制台模式：stdin/stdout 被重定向了。\n");
                return s;
            }
            let base_in =
                in_mode & !(ENABLE_LINE_INPUT | ENABLE_ECHO_INPUT | ENABLE_PROCESSED_INPUT);
            let with_vt = base_in | ENABLE_VIRTUAL_TERMINAL_INPUT;
            let a = SetConsoleMode(hin, base_in);
            let b = SetConsoleMode(hin, with_vt);
            let c = SetConsoleMode(
                hout,
                out_mode | ENABLE_PROCESSED_OUTPUT | ENABLE_VIRTUAL_TERMINAL_PROCESSING,
            );
            // 探针不该留下痕迹：恢复原模式
            SetConsoleMode(hin, in_mode);
            SetConsoleMode(hout, out_mode);
            s.push_str(&format!(
                "SetConsoleMode(输入, 关行缓冲)      = {a}  {}\n\
                 SetConsoleMode(输入, +VT 输入)     = {b}  {}\n\
                 SetConsoleMode(输出, +VT 处理)     = {c}  {}\n",
                if a != 0 { "OK" } else { "FAILED" },
                if b != 0 {
                    "OK"
                } else {
                    "FAILED（方向键不可用）"
                },
                if c != 0 {
                    "OK"
                } else {
                    "FAILED（ANSI 不生效）"
                },
            ));
            if a == 0 {
                s.push_str("→ 连行缓冲都关不掉：打字会一直等到回车。\n");
            } else if b == 0 {
                s.push_str("→ 只能降级：打字正常，方向键不可用（会看到 ^[[A 之类）。\n");
            } else {
                s.push_str("→ 全部可用。\n");
            }
        }
        s
    }

    #[allow(dead_code)]
    fn _assert_trait_used() {
        // 保持 `AsRawHandle` 导入不被优化掉（将来可能改用句柄取尺寸）
        let _ = std::io::stdout().as_raw_handle();
    }
}

#[cfg(not(windows))]
mod imp {
    pub struct RawMode {
        ok: bool,
    }

    impl RawMode {
        pub fn enable() -> Self {
            Self { ok: false }
        }
        pub fn is_raw(&self) -> bool {
            self.ok
        }
        pub fn vt_input(&self) -> bool {
            false
        }
    }

    // 非 Windows 没有实现 raw-mode（`lanc edit` 的 TUI 只在 Windows 上可用）。
    // 保留一个 Drop 是让调用点 `drop(raw)` 的"退出前恢复终端"语义跨平台成立，
    // 也让 Linux 构建的 clippy 不再报 `drop_non_drop`。
    impl Drop for RawMode {
        fn drop(&mut self) {}
    }

    pub fn size() -> (usize, usize) {
        (
            std::env::var("COLUMNS")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(80),
            std::env::var("LINES")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(24),
        )
    }

    pub fn stdin_is_console() -> bool {
        use std::io::IsTerminal;
        std::io::stdin().is_terminal()
    }

    pub fn probe() -> String {
        "非 Windows 平台：raw-mode 未实现".to_string()
    }
}

pub use imp::{probe, size, stdin_is_console, RawMode};
