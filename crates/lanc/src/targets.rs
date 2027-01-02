//! L7p：`lanc target list/add/remove`（14 章 §3.8.5 / §18.4b）。
//!
//! ## v1 的边界（先定，避免"看着支持其实没用"）
//!
//! 真正的**交叉 target 包**（std 预编译 + sysroot + crt/ld 脚本）现在不存在：
//! Man 还没有 std（L8 才交付），也没有交叉版 clang/lld 打包。所以这里做的是
//! **target 登记**，而不是"装一个交叉工具链"：
//!
//! - `target add <triple>`：triple 只要编译器**能出码**就登记（记录指针宽度 /
//!   是否是 host），并**明说**"没有 std/sysroot"——不假装装好了；
//! - `target add --file <目录|.tar>`：把**本地目标包**（含 `target.toml`）拷进
//!   `MAN_HOME/targets/<triple>/`，离线可用；
//! - `.tar.zst` / `.tar.gz` 明确报错（仓库没有 zstd/gzip 依赖，不硬凑）；
//! - `target remove <triple>`：删目录；**host 拒绝删**（删了连自己都编不了）；
//! - `target list`：host 永远在（标 `builtin`），已装的标 `installed`。
//!
//! ## 目录布局
//!
//! ```text
//! MAN_HOME/targets/<triple>/target.toml     ← 元数据（手写 TOML 子集）
//! MAN_HOME/targets/<triple>/std/            ← 目标包里的 std（当前通常为空）
//! MAN_HOME/targets/<triple>/link.ld         ← 链接脚本（可选）
//! ```

use std::path::{Path, PathBuf};

/// `target.toml` 的内容（v1 的最小集）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TargetManifest {
    pub triple: String,
    pub pointer_bits: u32,
    /// 是否 host（host 是 builtin，不写进 targets/）
    pub host: bool,
    /// 目标包来源（`builtin` / `--file` 的路径）
    pub source: String,
    /// GL-08（2027-01-02）：目标包能力收窄声明（`has_os`…`has_time`，只能更窄；None = 沿用 triple）。
    pub claim: l_types::PlatformClaim,
}

fn targets_dir() -> PathBuf {
    crate::cli::man_home().join("targets")
}

fn manifest_path(triple: &str) -> PathBuf {
    targets_dir().join(triple).join("target.toml")
}

/// 序列化（**自己写**，不引入 toml 依赖；字段顺序固定，便于 diff）。
fn render(m: &TargetManifest) -> String {
    let mut s = format!(
        "[target]\ntriple = \"{}\"\npointer_bits = {}\nhost = {}\nsource = \"{}\"\n",
        m.triple, m.pointer_bits, m.host, m.source
    );
    let caps = [
        ("has_os", m.claim.has_os),
        ("has_threads", m.claim.has_threads),
        ("has_fs", m.claim.has_fs),
        ("has_alloc", m.claim.has_alloc),
        ("has_stdio", m.claim.has_stdio),
        ("has_time", m.claim.has_time),
    ];
    for (k, v) in caps {
        if let Some(b) = v {
            s.push_str(&format!("{k} = {b}\n"));
        }
    }
    s
}

/// 解析（只认我们自己写出来的形状；未知键报错，不静默忽略）。
fn parse(text: &str) -> Result<TargetManifest, String> {
    // 第 372 轮：容忍 UTF-8 BOM（记事本/PowerShell 保存的 target.toml 常带 BOM；旧「target.toml 第 1 行：
    // 不是 key = value」）。只剥开头一次。
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut triple = None;
    let mut pointer_bits = None;
    let mut host = None;
    let mut source = None;
    let mut claim = l_types::PlatformClaim::default();
    let parse_bool = |key: &str, v: &str, no: usize| -> Result<bool, String> {
        match v {
            "true" => Ok(true),
            "false" => Ok(false),
            other => Err(format!(
                "target.toml 第 {} 行：{key} 只能是 true/false，见到 `{other}`",
                no + 1
            )),
        }
    };
    for (no, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            let table = line.trim_matches(['[', ']']);
            if table != "target" {
                return Err(format!(
                    "target.toml 第 {} 行：未知的表 `[{table}]`（只支持 [target]）",
                    no + 1
                ));
            }
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            return Err(format!("target.toml 第 {} 行：不是 key = value", no + 1));
        };
        let k = k.trim();
        let v = v.trim().trim_matches('"');
        match k {
            "triple" => triple = Some(v.to_string()),
            "pointer_bits" => {
                pointer_bits =
                    Some(v.parse::<u32>().map_err(|_| {
                        format!("target.toml 第 {} 行：pointer_bits 不是整数", no + 1)
                    })?)
            }
            "host" => {
                host = Some(match v {
                    "true" => true,
                    "false" => false,
                    other => {
                        return Err(format!(
                            "target.toml 第 {} 行：host 只能是 true/false，见到 `{other}`",
                            no + 1
                        ))
                    }
                })
            }
            "source" => source = Some(v.to_string()),
            "has_os" => claim.has_os = Some(parse_bool("has_os", v, no)?),
            "has_threads" => claim.has_threads = Some(parse_bool("has_threads", v, no)?),
            "has_fs" => claim.has_fs = Some(parse_bool("has_fs", v, no)?),
            "has_alloc" => claim.has_alloc = Some(parse_bool("has_alloc", v, no)?),
            "has_stdio" => claim.has_stdio = Some(parse_bool("has_stdio", v, no)?),
            "has_time" => claim.has_time = Some(parse_bool("has_time", v, no)?),
            other => {
                return Err(format!(
                    "target.toml 第 {} 行：未知键 `{other}`（拼错会被静默忽略，所以这里报错）",
                    no + 1
                ))
            }
        }
    }
    Ok(TargetManifest {
        triple: triple.ok_or("target.toml 缺 `triple`")?,
        pointer_bits: pointer_bits.ok_or("target.toml 缺 `pointer_bits`")?,
        host: host.unwrap_or(false),
        source: source.unwrap_or_else(|| "unknown".to_string()),
        claim,
    })
}

/// 读一个已登记的 target（目录形态）。
fn load(triple: &str) -> Option<TargetManifest> {
    let text = std::fs::read_to_string(manifest_path(triple)).ok()?;
    parse(&text).ok()
}

/// GL-08（2027-01-02）：读已装 target 包的能力收窄声明（`MAN_HOME/targets/<triple>/target.toml`
/// 的 `has_*` 键）。无 target.toml / 解析失败/损坏 → 全 None（沿用 triple 基底；损坏项由
/// `lanc target list` 告警，不在这里静默改宽能力）。
pub(crate) fn platform_claim(triple: &str) -> l_types::PlatformClaim {
    load(triple).map(|m| m.claim).unwrap_or_default()
}

/// 编译器"能出码"的 triple → 指针宽度。与 `main::target_of` 同一口径。
fn pointer_bits_of(triple: &str) -> u32 {
    crate::target_of(triple).pointer_bits as u32
}

fn is_host(triple: &str) -> bool {
    triple == crate::host_triple()
}

// ---------------------------------------------------------------- list

/// `lanc target list`
pub(crate) fn list() -> i32 {
    let host = crate::host_triple();
    // 字面量先绑到变量：`println!` 里直接传字符串字面量会被 clippy 判
    // `literal with an empty format string`（建议内联进格式串）。
    let (h_triple, h_kind, h_ptr, h_src) = ("triple", "kind", "pointer", "source");
    println!("{:<32} {:<10} {:<9} {}", h_triple, h_kind, h_ptr, h_src);
    // host 永远在（builtin）——它是 `lanc` 自己跑的那个目标
    let builtin = "builtin";
    let self_note = "编译器自身";
    println!(
        "{:<32} {:<10} {:<9} {}",
        host,
        builtin,
        format!("{} 位", pointer_bits_of(host)),
        self_note
    );

    let mut installed: Vec<TargetManifest> = Vec::new();
    // 第 392 轮：**已装 target 目录损坏不再静默消失**——旧代码 `load(name)` 失败（target.toml 缺失/读不了/语法错）
    // 直接跳过：`targets/broken/target.toml` 是垃圾时 `target list` 输出「除 host 外没有装其它 target」，用户以为
    // 没装过（`target remove broken` 却又能删）。现在把损坏项收起来，表后逐条告警（stderr，exit 仍 0）。
    let mut broken: Vec<(String, String)> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(targets_dir()) {
        for entry in entries.flatten() {
            if let Some(name) = entry.file_name().to_str() {
                if !targets_dir().join(name).is_dir() {
                    continue;
                }
                match std::fs::read_to_string(manifest_path(name)) {
                    Ok(text) => match parse(&text) {
                        Ok(m) => installed.push(m),
                        Err(e) => broken.push((name.to_string(), e)),
                    },
                    Err(e) => {
                        broken.push((name.to_string(), format!("读不到 target.toml：{e}")));
                    }
                }
            }
        }
    }
    broken.sort_by(|a, b| a.0.cmp(&b.0));
    installed.sort_by(|a, b| a.triple.cmp(&b.triple));
    for m in &installed {
        println!(
            "{:<32} {:<10} {:<9} {}",
            m.triple,
            "installed",
            format!("{} 位", m.pointer_bits),
            m.source
        );
    }
    if installed.is_empty() && broken.is_empty() {
        println!();
        println!(
            "（除 host 外没有装其它 target；`lanc target add --file <目录|.tar>` 可离线安装）"
        );
    }
    for (name, why) in &broken {
        eprintln!(
            "警告：已装 target `{name}` 的 target.toml 缺失或损坏（{why}）——未列入上表；\
             `lanc target remove {name}` 清理，或重新安装"
        );
    }
    0
}

// ---------------------------------------------------------------- add

/// 取 `.tar` 里所有条目（**只支持普通 tar**，不认 zstd/gzip）。
///
/// 为什么不引依赖：仓库到现在的原则是"能用 std 就不加 crate"（TOML、JSON 都是手写的）。
/// 一个只读的 tar 解析器 40 行就够：512 字节头 + 名字 + 大小（八进制）。
fn read_tar(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    // 第 409 轮：**长路径 tar**——旧 `read_tar` 只读 header 前 100 字节 name：`tar.exe`/bsdtar 把长路径写进
    // ustar `prefix` 字段（345..500）→ 被截断/拼错；GNU tar 用 `././@LongLink`（type 'L'）伪条目带全名；PAX 用
    // type 'x' 扩展头的 `path=`。实测 `tar -cf deep.tar -C . pkg`（路径 130 字节）→ 旧「目标包缺 target.toml」/
    // 路径错乱。现在：ustar prefix 拼接、GNU LongLink（L/K）与 PAX（x/g，`path=`）都支持；`./` 前缀在拿到
    // 最终名字后再归一。
    let mut out = Vec::new();
    let mut pos = 0usize;
    let mut long_name: Option<String> = None;
    let mut pax_path: Option<String> = None;
    // 第 413 轮：**同名条目拒绝**——tar 里同一路径出现两次时旧代码两项都收：`target.toml` 用**第一条**解析 triple
    // （装到 `targets/<triple1>`），安装循环却把两条都写进去（**最后一条**覆盖磁盘上的 target.toml）→ 装出的目录名
    // 与 manifest 里 triple 不一致（`target list` 显示 triple2、`target remove triple1/triple2` 都别扭）。重复条目
    // 本身就是可疑包（tar 追加/拼包残留）→ 明确拒绝。
    let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    while pos + 512 <= bytes.len() {
        let header = &bytes[pos..pos + 512];
        // 全零块 = 结束
        if header.iter().all(|b| *b == 0) {
            break;
        }
        let cstr = |slice: &[u8]| -> String {
            let end = slice.iter().position(|b| *b == 0).unwrap_or(slice.len());
            String::from_utf8_lossy(&slice[..end]).to_string()
        };
        let raw_name = cstr(&header[..100]);
        let prefix = cstr(&header[345..500]);
        let typeflag = header[156];
        let size_field = String::from_utf8_lossy(&header[124..136])
            .trim_matches(['\0', ' '])
            .to_string();
        let size = usize::from_str_radix(size_field.trim(), 8)
            .map_err(|_| format!("tar 条目 `{raw_name}` 的大小字段不是八进制：`{size_field}`"))?;
        let data_start = pos + 512;
        let data_end = data_start
            .checked_add(size)
            .filter(|end| *end <= bytes.len())
            .ok_or_else(|| format!("tar 条目 `{raw_name}` 越界（声明 {size} 字节）"))?;
        let data = &bytes[data_start..data_end];
        let advance = data_start + size.div_ceil(512) * 512;

        // GNU LongLink：type 'L' 的条目数据 = 下一个条目的完整名字；type 'K' = 链接名（不用，跳过）。
        if typeflag == b'L' {
            long_name = Some(cstr(data));
            pos = advance;
            continue;
        }
        if typeflag == b'K' {
            pos = advance;
            continue;
        }
        // PAX 扩展头（'x' 下一个条目 / 'g' 全局）：解析 `len key=value\n` 里的 `path=`；其它键忽略。
        if typeflag == b'x' || typeflag == b'g' {
            if typeflag == b'x' {
                if let Some(p) = pax_path_from(data) {
                    pax_path = Some(p);
                }
            }
            pos = advance;
            continue;
        }

        // 组装最终名字：LongLink > PAX path > ustar prefix + 100 字节名。
        let mut name = if let Some(n) = long_name.take() {
            n
        } else if let Some(n) = pax_path.take() {
            n
        } else if prefix.is_empty() || raw_name.starts_with('/') {
            raw_name
        } else {
            format!("{prefix}/{raw_name}")
        };
        // `tar -C <dir> .` 存成 `./x`，统一去掉前缀（否则包里 `target.toml` 对不上）
        name = name.trim_start_matches("./").to_string();
        if !name.is_empty() && !name.ends_with('/') {
            if !seen.insert(name.clone()) {
                return Err(format!(
                    "tar 里同名条目 `{name}` 重复出现（会被后一条覆盖；装出来的包可能自相矛盾），拒绝安装"
                ));
            }
            out.push((name, data.to_vec()));
        }
        // 每块按 512 对齐
        pos = advance;
    }
    // 第 377 轮：**空/过短/纯目录的 `.tar` 不得落到「缺 target.toml」**——旧 `bad.tar`（如 14 字节垃圾）
    // 循环一次都不进 → 返回空表 → add_from_file 报「目标包缺 target.toml」（误导：用户以为 tar 有效只是没清单）。
    // 现在明确「不是有效 tar（没有可读条目）」；`add_from_file` 走「解析 tar 失败」exit 1。
    if out.is_empty() {
        return Err("不是有效 tar（没有可读条目）".to_string());
    }
    Ok(out)
}

/// 第 409 轮：从 PAX 扩展头数据（`len key=value\n` 记录）里取 `path=`（没有则 None）。
fn pax_path_from(data: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(data);
    for rec in text.split('\n') {
        let rec = rec.trim_end_matches('\r');
        let Some((_, kv)) = rec.split_once(' ') else {
            continue;
        };
        let Some((k, v)) = kv.split_once('=') else {
            continue;
        };
        if k == "path" {
            return Some(v.to_string());
        }
    }
    None
}

/// 第 412 轮：triple 不能含空白/控制字符，也不能以 `.` 结尾——Win32 会裁掉结尾空格/点（`"con "` → `con`、
/// `"trail."` → `trail`），名字与实际目录对不上：实测 `target add "con "` 建出 `targets/con`（保留设备名）后
/// 写 target.toml 报「系统找不到指定的路径」并留下**损坏空目录**；`target add "a b"` 还「成功」登记带空格的 triple。
fn triple_has_blank_or_trailing_dot(t: &str) -> bool {
    t.chars().any(|c| c.is_whitespace() || c.is_control()) || t.ends_with('.')
}

/// 第 371 轮：triple 必须是**单段名字**（不允许 `/`、`\`、`..`、`:`）——`add` 早已校验；`remove` 此前漏查：
/// `lanc target remove ../outside-victim` 会删 `MAN_HOME/targets/../outside-victim`（targets 之外任意目录）。
fn triple_has_path_chars(t: &str) -> bool {
    t.is_empty() || t.contains('/') || t.contains('\\') || t.contains("..") || t.contains(':')
}

/// `lanc target add <triple>` 或 `lanc target add --file <路径>`
pub(crate) fn add(args: &[String]) -> i32 {
    let mut file: Option<String> = None;
    let mut triple: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--file" => {
                // 第 358 轮：`--file a --file b` 旧「后者赢」静默覆盖（与 357 的「多 positional」同类吞参数）；
                // 现在重复 `--file` 明确报错（不尝试读文件、不登记）。
                if file.is_some() {
                    eprintln!("错误：`target add` 的 `--file` 只能给一次");
                    return 2;
                }
                i += 1;
                match args.get(i) {
                    Some(v) => file = Some(v.clone()),
                    None => {
                        eprintln!("错误：`--file` 需要目标包路径（目录或 .tar）");
                        return 2;
                    }
                }
            }
            other if other.starts_with('-') => {
                eprintln!("错误：`target add` 不认识参数 `{other}`");
                return 2;
            }
            other => {
                // 第 357 轮：多个 positional triple 此前「最后一个赢」（`target add x y` 静默登记 `y`，x 被丢）——
                // 拼错/多写给错目标不可接受。现在明确报错 exit 2，不登记。
                if triple.is_some() {
                    eprintln!("错误：`target add` 一次只登记一个 triple（多给了 `{other}`）");
                    return 2;
                }
                triple = Some(other.to_string());
            }
        }
        i += 1;
    }

    // 第 357 轮：`--file` 与 <triple> 互斥（此前 `--file a b` 静默忽略 b / 或 `--file` 优先）。
    if file.is_some() && triple.is_some() {
        eprintln!("错误：`target add` 的 `--file <路径>` 与 <triple> 只能给一个");
        return 2;
    }
    if let Some(path) = file {
        return add_from_file(&path);
    }
    let Some(triple) = triple else {
        eprintln!("用法：lanc target add <triple>            （登记编译器已支持的目标）");
        eprintln!("      lanc target add --file <目录|.tar>  （离线安装目标包）");
        return 2;
    };
    if triple_has_path_chars(&triple) {
        eprintln!("错误：triple 里有路径分隔符，拒绝（防止写到 targets/ 之外）");
        return 2;
    }
    // 第 412 轮：含空白/控制字符或以 `.` 结尾的 triple 拒绝（Win32 裁结尾空格/点 → 名字/目录对不上；见 helper 注释）。
    if triple_has_blank_or_trailing_dot(&triple) {
        eprintln!(
            "错误：triple `{triple}` 含空白/控制字符或以 `.` 结尾（Windows 会裁掉结尾空格/点，名字对不上），拒绝"
        );
        return 2;
    }
    // 第 405 轮：Windows 保留设备名（con/nul/com1…）不能当 `targets/<triple>` 目录名（Win32 会解析成设备）。
    if crate::pkg::is_windows_reserved_device_name(&triple) {
        eprintln!("错误：triple `{triple}` 是 Windows 保留设备名（CON/PRN/AUX/NUL/COM1–9/LPT1–9），不能用作目录名");
        return 2;
    }
    // 第 402 轮：**`target add <host>`** 旧会新建 `targets/<host>/`——host 本来就是 builtin，`target list` 从此出现两行
    // 同 triple（builtin + installed）；更糟的是 `target remove <host>` 又按「host 不能删」拒绝（还说「本来也不在
    // targets/ 里」）→ 那份已装副本永远删不掉。现在 host triple 直接幂等说明、不建目录。
    if is_host(&triple) {
        println!("`{triple}` 是宿主目标（builtin，`target list` 第一行），不用登记（什么都没做）");
        return 0;
    }
    if load(&triple).is_some() {
        println!("`{triple}` 已经装过了（幂等，什么都没做）");
        return 0;
    }
    let bits = pointer_bits_of(&triple);
    let dir = targets_dir().join(&triple);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        eprintln!("错误：建不了 `{}`：{e}", dir.display());
        return 1;
    }
    let m = TargetManifest {
        triple: triple.clone(),
        pointer_bits: bits,
        host: is_host(&triple),
        source: "builtin（编译器本身能出码）".to_string(),
        claim: l_types::PlatformClaim::default(),
    };
    if let Err(e) = std::fs::write(dir.join("target.toml"), render(&m)) {
        // 第 412 轮：**失败回滚**——旧代码先 create_dir_all 再写 target.toml，写失败时留下空目录
        // （`target add "con "` 实测留下 `targets/con`，之后 `target list` 报「target.toml 缺失或损坏」）。
        let _ = std::fs::remove_dir_all(&dir);
        eprintln!("错误：写 target.toml 失败：{e}");
        return 1;
    }
    println!("已登记 target `{triple}`（{bits} 位）");
    // **如实说清**缺什么：v1 没有 std / sysroot / 交叉 crt
    println!("  注意：v1 的目标包还**没有** std / sysroot / 交叉 crt（std 是 L8 才交付）");
    println!("        现在它只表示\"编译器能按 {bits} 位出码\"，不等于交叉工具链就绪");
    0
}

/// `target add --file <目录|.tar>`：离线装本地目标包（包里必须有 `target.toml`）。
fn add_from_file(path: &str) -> i32 {
    let src = Path::new(path);
    if !src.exists() {
        eprintln!("错误：`{path}` 不存在");
        return 2;
    }
    let lower = path.to_lowercase();
    if !src.exists() {
        eprintln!("错误：`{path}` 不存在");
        return 2;
    }
    if lower.ends_with(".tar.zst") || lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        eprintln!("错误：`{path}` 是压缩包，v1 不支持（仓库没有 zstd/gzip 依赖）");
        eprintln!("      先解压，再 `lanc target add --file <解压后的目录>`");
        return 2;
    }

    // 取出（name → bytes）：目录形态直接读文件，.tar 形态走解析器
    let mut files: Vec<(String, Vec<u8>)> = if src.is_dir() {
        let mut v = Vec::new();
        if let Err(e) = collect_dir(src, "", &mut v) {
            eprintln!("错误：读目标包目录失败：{e}");
            return 1;
        }
        v
    } else if lower.ends_with(".tar") {
        let bytes = match std::fs::read(src) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("错误：读不了 `{path}`：{e}");
                return 1;
            }
        };
        match read_tar(&bytes) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("错误：解析 tar 失败：{e}");
                return 1;
            }
        }
    } else {
        eprintln!("错误：`{path}` 既不是目录也不是 .tar");
        return 2;
    };

    // 第 370 轮：**条目路径校验（防 tar 路径穿越/绝对路径写出 targets 之外）**——`add_from_file` 此前直接
    // `dir.join(name)` 写每个条目：tar 里 `../escape.txt`、`..\\escape.txt`、`/abs`、`C:\\abs` 等会逃出
    // `MAN_HOME/targets/<triple>/`（可覆盖任意可写文件）。现在安装前逐条校验：空名、绝对路径、含 `..`/`.`/空
    // 组件、反斜杠或冒号（盘符/Windows 分隔符）一律拒绝（exit 2；不建目录、不安装任何文件）。
    if let Some((bad_name, _)) = files.iter().find(|(n, _)| target_entry_is_unsafe(n)) {
        eprintln!(
            "错误：目标包条目 `{bad_name}` 路径非法（不允许绝对路径、`..`、反斜杠/盘符），拒绝安装"
        );
        return 2;
    }

    // 第 407 轮：**单层顶层目录的 tar**（`tar -czf demo.tar mypkg/` 的常见形态）——旧 `mypkg/target.toml` 不是根
    // `target.toml` → 报「目标包缺 `target.toml`」。现在若所有条目共享同一顶层目录且该层有 `target.toml`，剥掉前缀
    // 再安装（等价于先解压再 `--file <解压目录>`）；根上有 `target.toml` 的包（含 `./` 前缀）行为不变。
    if !files.iter().any(|(n, _)| n == "target.toml") {
        if let Some(prefix) = common_top_dir(&files) {
            let stripped: Vec<(String, Vec<u8>)> = files
                .iter()
                .filter_map(|(n, b)| {
                    n.strip_prefix(&prefix)
                        .filter(|r| !r.is_empty())
                        .map(|r| (r.to_string(), b.clone()))
                })
                .collect();
            if stripped.iter().any(|(n, _)| n == "target.toml") {
                files = stripped;
            }
        }
    }

    // 包里的 target.toml 决定 triple
    let Some((_, manifest_bytes)) = files.iter().find(|(n, _)| n == "target.toml") else {
        eprintln!("错误：目标包缺 `target.toml`（必须含 [target] triple/pointer_bits）");
        return 2;
    };
    let manifest_text = String::from_utf8_lossy(manifest_bytes).to_string();
    let parsed = match parse(&manifest_text) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("错误：{e}");
            return 2;
        }
    };
    if triple_has_path_chars(&parsed.triple) {
        eprintln!("错误：target.toml 里的 triple 含路径分隔符，拒绝安装");
        return 2;
    }
    // 第 412 轮：目标包 triple 含空白/结尾点 → 拒绝（同 add；Win32 裁结尾空格/点会与目录名对不上）。
    if triple_has_blank_or_trailing_dot(&parsed.triple) {
        eprintln!(
            "错误：target.toml 里的 triple `{}` 含空白/控制字符或以 `.` 结尾，拒绝安装",
            parsed.triple
        );
        return 2;
    }
    // 第 405 轮：目标包 triple 是 Windows 保留设备名 → 拒绝（`targets/<triple>` 建不了）。
    if crate::pkg::is_windows_reserved_device_name(&parsed.triple) {
        eprintln!(
            "错误：target.toml 里的 triple `{}` 是 Windows 保留设备名（CON/PRN/AUX/NUL/COM1–9/LPT1–9），拒绝安装",
            parsed.triple
        );
        return 2;
    }
    // 第 402 轮：目标包的 triple == host 也拒绝（host 已 builtin；装进 targets/ 会重复列出且 remove 拒删）。
    if is_host(&parsed.triple) {
        eprintln!(
            "错误：目标包里的 `{}` 是宿主目标（builtin），不用安装",
            parsed.triple
        );
        return 2;
    }

    let dir = targets_dir().join(&parsed.triple);
    if dir.exists() {
        eprintln!(
            "错误：`{}` 已经装过了；要重装先 `lanc target remove {}`",
            parsed.triple, parsed.triple
        );
        return 1;
    }
    if let Err(e) = std::fs::create_dir_all(&dir) {
        eprintln!("错误：建不了 `{}`：{e}", dir.display());
        return 1;
    }
    for (name, bytes) in &files {
        let target = dir.join(name);
        if let Some(parent) = target.parent() {
            if let Err(e) = std::fs::create_dir_all(parent) {
                eprintln!("错误：建不了 `{}`：{e}", parent.display());
                return 1;
            }
        }
        if let Err(e) = std::fs::write(&target, bytes) {
            eprintln!("错误：写 `{}` 失败：{e}", target.display());
            return 1;
        }
    }
    println!(
        "已安装 target `{}`（{} 位，{} 个文件）→ {}",
        parsed.triple,
        parsed.pointer_bits,
        files.len(),
        dir.display()
    );
    0
}

/// 第 370 轮：目标包条目名是否不安全（绝对路径 / `..` / `.` / 空组件 / 反斜杠 / 冒号盘符）。
/// 目录形态由 `collect_dir` 从真实文件名拼出（天然不含分隔符/`..`）；tar 形态是外部输入，必须校验。
fn target_entry_is_unsafe(name: &str) -> bool {
    if name.is_empty() || name.contains('\\') || name.contains(':') {
        return true;
    }
    if Path::new(name).is_absolute() {
        return true;
    }
    name.split('/')
        .any(|c| c.is_empty() || c == "." || c == "..")
}

/// 递归收集目录里的文件（相对路径用 `/`，与 tar 里的名字一致）。
fn collect_dir(root: &Path, prefix: &str, out: &mut Vec<(String, Vec<u8>)>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        let rel = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        if path.is_dir() {
            collect_dir(&path, &rel, out)?;
        } else {
            let bytes = std::fs::read(&path)?;
            out.push((rel, bytes));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- remove

/// `lanc target remove <triple>`
pub(crate) fn remove(args: &[String]) -> i32 {
    let Some(triple) = args.first() else {
        eprintln!("用法：lanc target remove <triple>");
        return 2;
    };
    if args.len() > 1 {
        eprintln!("错误：`target remove` 一次只删一个");
        return 2;
    }
    // 第 371 轮：**remove 也要校验 triple**（与 add 同规则）——此前漏查导致 `target remove ../x` 删除
    // `targets/../x`（targets 之外）；现在路径分隔符/`..`/盘符一律 exit 2，不删任何东西。
    if triple_has_path_chars(triple) {
        eprintln!("错误：triple 里有路径分隔符，拒绝（防止删到 targets/ 之外）");
        return 2;
    }
    if is_host(triple) {
        // 第 402 轮：旧版本 `target add <host>` 会把 host 装进 `targets/`（已装副本）；那时 `remove <host>` 被这条
        // 拒绝、还声称「本来也不在 targets/ 里」→ 副本永远删不掉。现在：确有已装副本（旧 bug 残留）就删它并说明
        // builtin 仍在；没有副本才维持「host 不能删」。
        let host_copy = targets_dir().join(triple);
        if host_copy.is_dir() {
            if let Err(e) = std::fs::remove_dir_all(&host_copy) {
                eprintln!("错误：删不了 `{}`：{e}", host_copy.display());
                return 1;
            }
            println!("已移除 host `{triple}` 的已装副本（builtin 仍在，`target list` 第一行）");
            return 0;
        }
        eprintln!(
            "错误：`{triple}` 是 host，不能删——删了就编不出本机程序了（它是 builtin，本来也不在 targets/ 里）"
        );
        return 2;
    }
    let dir = targets_dir().join(triple);
    if !dir.exists() {
        eprintln!("错误：`{triple}` 没装过（`lanc target list` 看已装的）");
        return 2;
    }
    if let Err(e) = std::fs::remove_dir_all(&dir) {
        eprintln!("错误：删不了 `{}`：{e}", dir.display());
        return 1;
    }
    println!("已移除 target `{triple}`");
    0
}

// ---------------------------------------------------------------- 无参数

/// `lanc target` 无子命令时的用法。
pub(crate) fn usage() -> i32 {
    eprintln!("用法：lanc target list                 —— 看 host 与已装的目标");
    eprintln!("      lanc target add <triple>       —— 登记编译器能出码的目标");
    eprintln!("      lanc target add --file <目录|.tar> —— 离线装本地目标包");
    eprintln!("      lanc target remove <triple>    —— 删已装的目标（host 不能删）");
    2
}

/// 第 407 轮：若所有条目共享同一个顶层目录（如 `mypkg/...`），返回 `"mypkg/"`；有根级文件或顶层不唯一 → None。
fn common_top_dir(files: &[(String, Vec<u8>)]) -> Option<String> {
    let mut top: Option<&str> = None;
    for (n, _) in files {
        let (t, rest) = n.split_once('/')?;
        if t.is_empty() || rest.is_empty() {
            return None;
        }
        match top {
            None => top = Some(t),
            Some(p) if p == t => {}
            Some(_) => return None,
        }
    }
    top.map(|t| format!("{t}/"))
}
