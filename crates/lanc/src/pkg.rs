//! L6b：包管理（`mans.toml` / `mans.lock`）。
//!
//! 设计见 `docs/l6/tooling-design.md` §2。三条硬约束：
//!
//! 1. **不引入 serde**——手写 TOML 子集。只认 `[package]` / `[dependencies]`，
//!    未知表名/未知键一律报错（宁可啰嗦，也不许静默忽略）。
//! 2. **确定性**——lock 条目按 `name` 排序，路径存相对路径；
//!    同一棵树 + 同一份 manifest → 逐字节相同的 lock。
//! 3. **v1 只支持 `path` 依赖**，不做注册表、不做版本求解。

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// 解析出来的 manifest。依赖按名字排序存放（`BTreeMap` 自带）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub name: String,
    pub version: String,
    /// language edition；1.0 只支持 `"1"`，缺省视为 `"1"`。
    /// edition 2 尚未发布，见到就报错（不静默按 1 处理）。
    pub edition: String,
    /// 依赖名 → 相对路径（相对 manifest 所在目录）
    pub deps: BTreeMap<String, String>,
}

/// lock 里的一条。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockEntry {
    pub name: String,
    pub version: String,
    pub path: String,
}

/// 包管理出错。`code` 对齐诊断码风格。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PkgError {
    pub code: &'static str,
    pub message: String,
}

impl PkgError {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for PkgError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "error[{}]: {}", self.code, self.message)
    }
}

/// 极简 TOML 子集解析。
///
/// 支持：
/// - `[table]` 表头
/// - `key = "string"` / `key = 123`
/// - `key = { k = "v", k2 = "v2" }` 单行内联表（依赖用）
/// - `#` 注释、空行
///
/// 不支持（遇到就报错）：数组、多行字符串、嵌套表、日期。
pub fn parse_manifest(text: &str) -> Result<Manifest, PkgError> {
    // 第 372 轮：**容忍 UTF-8 BOM**——Windows 记事本 / PowerShell 5 `Set-Content -Encoding UTF8` 保存的
    // `mans.toml` 常带 BOM（EF BB BF）；旧解析把 BOM 当首行字符 →「第 1 行：键值对必须写在某个表里」
    // （实测 build 失败、pkg lock E-PKG-TOML）。这里统一剥掉行首 BOM（只剥开头一次）。
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut name = None::<String>;
    let mut version = None::<String>;
    let mut edition = None::<String>;
    let mut deps: BTreeMap<String, String> = BTreeMap::new();
    let mut table: Option<String> = None;
    // 第 401 轮：**重复键/重复表**此前静默「后者赢」（`name` 写两遍取后者；`libx` 依赖写两遍取后者 →
    // 误写/粘贴重复会悄悄用错路径）；TOML 本身不允许重复键/重复表 → 明确 E-PKG-TOML。
    let mut seen_package = false;
    let mut seen_deps = false;

    for (lineno, raw) in text.lines().enumerate() {
        let no = lineno + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            if !line.ends_with(']') {
                return Err(PkgError::new(
                    "E-PKG-TOML",
                    format!("第 {no} 行：表头要以 `]` 结尾"),
                ));
            }
            let t = &line[1..line.len() - 1];
            match t {
                "package" => {
                    if seen_package {
                        return Err(PkgError::new(
                            "E-PKG-TOML",
                            format!("第 {no} 行：`[package]` 段重复出现（TOML 不允许重复表）"),
                        ));
                    }
                    seen_package = true;
                    table = Some(t.to_string());
                }
                "dependencies" => {
                    if seen_deps {
                        return Err(PkgError::new(
                            "E-PKG-TOML",
                            format!("第 {no} 行：`[dependencies]` 段重复出现（TOML 不允许重复表）"),
                        ));
                    }
                    seen_deps = true;
                    table = Some(t.to_string());
                }
                other => {
                    return Err(PkgError::new(
                        "E-PKG-TOML",
                        format!(
                            "第 {no} 行：未知的表 `[{other}]`（只支持 package / dependencies）"
                        ),
                    ))
                }
            }
            continue;
        }

        let Some(table) = table.as_deref() else {
            return Err(PkgError::new(
                "E-PKG-TOML",
                format!("第 {no} 行：键值对必须写在某个表里"),
            ));
        };

        let (key, rest) = line
            .split_once('=')
            .ok_or_else(|| PkgError::new("E-PKG-TOML", format!("第 {no} 行：缺少 `=`")))?;
        let key = key.trim();
        let rest = rest.trim();

        match table {
            "package" => {
                let v = parse_string(rest).ok_or_else(|| {
                    PkgError::new("E-PKG-TOML", format!("第 {no} 行：`{key}` 需要字符串值"))
                })?;
                let dup = match key {
                    "name" => name.is_some(),
                    "version" => version.is_some(),
                    "edition" => edition.is_some(),
                    _ => false,
                };
                if dup {
                    return Err(PkgError::new(
                        "E-PKG-TOML",
                        format!("第 {no} 行：`[package]` 里 `{key}` 重复出现（TOML 不允许重复键）"),
                    ));
                }
                match key {
                    "name" => name = Some(v),
                    "version" => version = Some(v),
                    "edition" => edition = Some(v),
                    other => {
                        return Err(PkgError::new(
                            "E-PKG-TOML",
                            format!("第 {no} 行：`[package]` 不认识 `{other}`"),
                        ))
                    }
                }
            }
            "dependencies" => {
                // `dep = { path = "../x" }`
                let inner = rest
                    .strip_prefix('{')
                    .and_then(|s| s.strip_suffix('}'))
                    .ok_or_else(|| {
                        PkgError::new(
                            "E-PKG-TOML",
                            format!("第 {no} 行：依赖要写成 `{key} = {{ path = \"...\" }}`"),
                        )
                    })?;
                let mut path = None::<String>;
                let mut seen_version = false;
                for kv in inner.split(',') {
                    let kv = kv.trim();
                    if kv.is_empty() {
                        continue;
                    }
                    let (k, v) = kv.split_once('=').ok_or_else(|| {
                        PkgError::new("E-PKG-TOML", format!("第 {no} 行：内联表里缺少 `=`"))
                    })?;
                    let k = k.trim();
                    let v = parse_string(v.trim()).ok_or_else(|| {
                        PkgError::new("E-PKG-TOML", format!("第 {no} 行：`{k}` 需要字符串值"))
                    })?;
                    match k {
                        "path" => {
                            if path.is_some() {
                                return Err(PkgError::new(
                                    "E-PKG-TOML",
                                    format!("第 {no} 行：依赖 `{key}` 的内联表里 `path` 重复出现"),
                                ));
                            }
                            path = Some(v);
                        }
                        "version" => {
                            if seen_version {
                                return Err(PkgError::new(
                                    "E-PKG-TOML",
                                    format!(
                                        "第 {no} 行：依赖 `{key}` 的内联表里 `version` 重复出现"
                                    ),
                                ));
                            }
                            seen_version = true;
                        }
                        other => {
                            return Err(PkgError::new(
                                "E-PKG-TOML",
                                format!("第 {no} 行：依赖里不认识 `{other}`"),
                            ))
                        }
                    }
                }
                let path = path.ok_or_else(|| {
                    PkgError::new(
                        "E-PKG-TOML",
                        format!("第 {no} 行：依赖 `{key}` 缺 `path`（v1 只支持路径依赖）"),
                    )
                })?;
                if deps.contains_key(key) {
                    return Err(PkgError::new(
                        "E-PKG-TOML",
                        format!("第 {no} 行：依赖 `{key}` 重复出现（TOML 不允许重复键）"),
                    ));
                }
                deps.insert(key.to_string(), path);
            }
            _ => unreachable!("table 已收窄"),
        }
    }

    let edition = match edition {
        None => "1".to_string(),
        Some(v) if v == "1" => v,
        Some(v) => {
            return Err(PkgError::new(
                "E-PKG-TOML",
                format!(
                    "`[package] edition` 只支持 \"1\"（见到 \"{v}\"）；\
                     edition 2 尚未发布，不能静默按 1 处理"
                ),
            ))
        }
    };

    let name = name.ok_or_else(|| PkgError::new("E-PKG-TOML", "`[package]` 缺 `name`"))?;
    // 第 391 轮：**手写 `mans.toml` 的包名此前完全不校验**——实测 `name = "../evil"` 时 `lanc build` 把产物写到
    // `target/../evil.exe`（项目根、`target/` 之外）；`name = "a/b"`、绝对路径 / `..` 同理（`Path::join` 遇绝对路径
    // 直接覆盖前缀，能写出仓库外）；`lanc run`/`doc` 默认输出同源。`lanc new` 本就有名字规则（字母/数字/`_`/`-`，
    // 不以 `-` 开头），但手写/外来 manifest 绕过了它。这里在解析入口统一校验（build/run/pkg/doc 全部经此）。
    if name.is_empty()
        || name.starts_with('-')
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(PkgError::new(
            "E-PKG-TOML",
            format!(
                "包名 `{name}` 非法：只能包含字母、数字、`_`、`-`（不能有路径分隔符、`..`、绝对路径或前导 `-`）"
            ),
        ));
    }
    // 第 405 轮：Windows 保留设备名（`con`/`nul`/`com1`…）不能当包名——否则产物 `target/con.exe` 在 Windows 上
    // 是打不开/删不掉的设备名文件（实测 `build` 还会「成功」）。
    if is_windows_reserved_device_name(&name) {
        return Err(PkgError::new(
            "E-PKG-TOML",
            format!(
                "包名 `{name}` 是 Windows 保留设备名（CON/PRN/AUX/NUL/COM1–9/LPT1–9）；产物 `target/{name}.exe` 在 Windows 上不可用，换一个名字"
            ),
        ));
    }
    Ok(Manifest {
        name,
        version: version.ok_or_else(|| PkgError::new("E-PKG-TOML", "`[package]` 缺 `version`"))?,
        edition,
        deps,
    })
}

/// 第 405 轮：**Windows 保留设备名**（CON/PRN/AUX/NUL/COM1–9/LPT1–9，大小写不敏感；`name.ext` 形式同样保留）——
/// 用作目录/文件名时 Win32 会解析成设备：`lanc new con` 旧报「建目录失败：参数错误。(os error 87)」（纯 OS 错误），
/// 包名 `con` 甚至能「构建成功」出 `target/con.exe`（Explorer/cmd 里删不掉、打不开的怪异文件）。统一在入口拒绝
/// （跨平台也拒：这些名字在 Windows 上不可移植）。
pub(crate) fn is_windows_reserved_device_name(name: &str) -> bool {
    // 取第一个 `.` 之前的部分（`con.txt` 在 Windows 上同样保留；本项目允许的字符集里没有 `.`，仍按 Win32 规则取）。
    // 第 412 轮：Win32 还会裁掉结尾空格（`con ` → `con`、`con .` → `con`）——基准名先 trim 空白再判。
    let base = name
        .split('.')
        .next()
        .unwrap_or(name)
        .trim()
        .to_ascii_lowercase();
    if matches!(base.as_str(), "con" | "prn" | "aux" | "nul") {
        return true;
    }
    // COM1–COM9 / LPT1–LPT9（COM0/LPT0 与 COM10+ 不保留）。
    base.len() == 4
        && (base.starts_with("com") || base.starts_with("lpt"))
        && matches!(base.as_bytes()[3], b'1'..=b'9')
}

/// `"..."` → 内容；其它 → None。
fn parse_string(s: &str) -> Option<String> {
    let s = s.trim();
    let inner = s.strip_prefix('"')?.strip_suffix('"')?;
    if inner.contains('"') {
        return None;
    }
    Some(inner.to_string())
}

/// 从 `root` 目录读 `mans.toml`。
pub fn load_manifest(root: &Path) -> Result<Manifest, PkgError> {
    let path = root.join("mans.toml");
    let text = std::fs::read_to_string(&path)
        .map_err(|e| PkgError::new("E-PKG-MANIFEST", format!("读不到 {}：{e}", path.display())))?;
    parse_manifest(&text)
}

/// 递归解析路径依赖，产出**已排序**的 lock 条目。
///
/// 环 → `E-PKG-CYCLE`。同一路径被多个包引用只出一份（按规范化路径去重）。
pub fn resolve(root: &Path) -> Result<Vec<LockEntry>, PkgError> {
    let mut out: BTreeMap<String, LockEntry> = BTreeMap::new();
    let mut stack: Vec<PathBuf> = Vec::new();
    walk(root, &mut out, &mut stack)?;
    Ok(out.into_values().collect())
}

/// GL-04e：与 [`resolve`] **同一套依赖遍历**（同样的环/名称/manifest 校验），但返回每个依赖包的
/// **名字 + 目录**（按依赖名排序；同一规范化路径去重），供编译器加载依赖包 `.mans` 库并做
/// 跨包 `#[internal]` 检查。`lanc pkg` 的 lock 格式/行为完全复用 `resolve`，不改变。
pub fn resolve_package_dirs(root: &Path) -> Result<Vec<(String, PathBuf)>, PkgError> {
    let mut out: BTreeMap<String, PathBuf> = BTreeMap::new();
    let mut stack: Vec<PathBuf> = Vec::new();
    walk_dirs(root, &mut out, &mut stack)?;
    Ok(out.into_iter().collect())
}

fn walk_dirs(
    dir: &Path,
    out: &mut BTreeMap<String, PathBuf>,
    stack: &mut Vec<PathBuf>,
) -> Result<(), PkgError> {
    let canon = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    if stack.contains(&canon) {
        let names: Vec<String> = stack
            .iter()
            .map(|p| {
                p.file_name()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default()
            })
            .collect();
        let last = canon
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        return Err(PkgError::new(
            "E-PKG-CYCLE",
            format!("依赖成环：{} → {last}", names.join(" → ")),
        ));
    }
    stack.push(canon.clone());
    let m = load_manifest(dir)?;
    for (dep_name, rel) in &m.deps {
        let dep_dir = dir.join(rel);
        let dep_manifest = load_manifest(&dep_dir)?;
        if &dep_manifest.name != dep_name {
            return Err(PkgError::new(
                "E-PKG-NAME",
                format!(
                    "依赖名 `{dep_name}` 与 {} 里的 `{}` 不一致",
                    dep_dir.display(),
                    dep_manifest.name
                ),
            ));
        }
        walk_dirs(&dep_dir, out, stack)?;
        out.insert(dep_name.clone(), dep_dir);
    }
    stack.pop();
    Ok(())
}

fn walk(
    dir: &Path,
    out: &mut BTreeMap<String, LockEntry>,
    stack: &mut Vec<PathBuf>,
) -> Result<(), PkgError> {
    let canon = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    if stack.contains(&canon) {
        let names: Vec<String> = stack
            .iter()
            .map(|p| {
                p.file_name()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default()
            })
            .collect();
        // 只在链上名字里找闭环，不要把 `\\?\C:\...` 这种规范化全路径塞进错误消息
        let last = canon
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        return Err(PkgError::new(
            "E-PKG-CYCLE",
            format!("依赖成环：{} → {last}", names.join(" → ")),
        ));
    }
    stack.push(canon.clone());
    let m = load_manifest(dir)?;
    for (dep_name, rel) in &m.deps {
        let dep_dir = dir.join(rel);
        let dep_manifest = load_manifest(&dep_dir)?;
        if &dep_manifest.name != dep_name {
            return Err(PkgError::new(
                "E-PKG-NAME",
                format!(
                    "依赖名 `{dep_name}` 与 {} 里的 `{}` 不一致",
                    dep_dir.display(),
                    dep_manifest.name
                ),
            ));
        }
        walk(&dep_dir, out, stack)?;
        out.insert(
            dep_name.clone(),
            LockEntry {
                name: dep_name.clone(),
                version: dep_manifest.version,
                // 存**相对**路径：换个检出目录 lock 也不变
                path: rel.clone(),
            },
        );
    }
    stack.pop();
    Ok(())
}

/// 序列化成 `mans.lock` 文本。**确定性**：条目按 name 排序（BTreeMap 已保证）。
pub fn render_lock(entries: &[LockEntry]) -> String {
    let mut s = String::new();
    s.push_str("# 由 `lanc pkg lock` 生成，机器可读，请勿手改\n");
    s.push_str("# 复现性契约：同一棵源码树 + 同一份 mans.toml → 逐字节相同\n");
    for e in entries {
        s.push_str("\n[[package]]\n");
        let _ = writeln!(s, "name = \"{}\"", e.name);
        let _ = writeln!(s, "version = \"{}\"", e.version);
        let _ = writeln!(s, "source = \"path+{}\"", e.path);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_minimal_manifest() {
        let m = parse_manifest(
            r#"
# 注释
[package]
name = "uart-driver"
version = "0.1.0"

[dependencies]
core = { path = "../core" }
"#,
        )
        .expect("应当解析成功");
        assert_eq!(m.name, "uart-driver");
        assert_eq!(m.version, "0.1.0");
        assert_eq!(m.deps.get("core"), Some(&"../core".to_string()));
    }

    #[test]
    fn edition_defaults_to_one_and_rejects_unknown() {
        let m = parse_manifest("[package]\nname = \"a\"\nversion = \"0.1.0\"\n").unwrap();
        assert_eq!(m.edition, "1", "缺省 edition 视为 1");
        let m = parse_manifest("[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"1\"\n")
            .unwrap();
        assert_eq!(m.edition, "1");
        let e = parse_manifest("[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2\"\n")
            .unwrap_err();
        assert_eq!(e.code, "E-PKG-TOML");
        assert!(e.message.contains("edition"), "{}", e.message);
        assert!(e.message.contains('2'), "{}", e.message);
    }

    #[test]
    fn rejects_unknown_table() {
        let e = parse_manifest("[workspace]\nname = \"x\"\n").unwrap_err();
        assert_eq!(e.code, "E-PKG-TOML");
        assert!(e.message.contains("未知的表"));
    }

    #[test]
    fn rejects_dependency_without_path() {
        let e = parse_manifest("[package]\nname = \"a\"\nversion = \"0.1.0\"\n\n[dependencies]\nx = { version = \"1\" }\n")
            .unwrap_err();
        assert_eq!(e.code, "E-PKG-TOML");
        assert!(e.message.contains("缺 `path`"));
    }

    #[test]
    fn lock_is_deterministic_and_sorted() {
        let entries = vec![
            LockEntry {
                name: "zeta".into(),
                version: "0.1.0".into(),
                path: "../zeta".into(),
            },
            LockEntry {
                name: "alpha".into(),
                version: "0.2.0".into(),
                path: "../alpha".into(),
            },
        ];
        let mut sorted = entries.clone();
        sorted.sort_by(|a, b| a.name.cmp(&b.name));
        let text = render_lock(&sorted);
        // 排序后 alpha 必须在 zeta 前面
        let ai = text.find("name = \"alpha\"").expect("有 alpha");
        let zi = text.find("name = \"zeta\"").expect("有 zeta");
        assert!(ai < zi, "条目必须按 name 排序：{text}");
    }

    #[test]
    fn detects_cycle() {
        let dir = std::env::temp_dir().join("man_pkg_cycle_test");
        let a = dir.join("a");
        let b = dir.join("b");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(
            a.join("mans.toml"),
            "[package]\nname = \"a\"\nversion = \"0.1.0\"\n\n[dependencies]\nb = { path = \"../b\" }\n",
        )
        .unwrap();
        std::fs::write(
            b.join("mans.toml"),
            "[package]\nname = \"b\"\nversion = \"0.1.0\"\n\n[dependencies]\na = { path = \"../a\" }\n",
        )
        .unwrap();
        let e = resolve(&a).unwrap_err();
        assert_eq!(e.code, "E-PKG-CYCLE");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
