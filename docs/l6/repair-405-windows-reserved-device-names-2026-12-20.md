# 待修专项第 405 轮：Windows 保留设备名（CON/PRN/AUX/NUL/COM1–9/LPT1–9）不能当项目名/包名/triple（`cli` 54→55）（2026-12-20）

> 修复 AI 新窗口（383–422）第 23 轮；项目 **263/280**；goal 轮次头 22/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/pkg.rs`（+26）、`crates/lanc/src/cli.rs`（+9）、`crates/lanc/src/targets.rs`（+13）、`crates/lanc/tests/cli.rs`（+1 端到端，+100）；提交 `e383965`（基于 `55782ab`）。

## 1. 真 bug ㉖：Windows 保留设备名当名字用
旧实测：
- `lanc new con` → **exit 1**「错误：建目录失败：参数错误。 (os error 87)」；`new NUL`/`Aux`/`prn`/`com1`/`lpt9` 同样各自 OS 错误（os error 3/267/2…）——纯 OS 错误，看不出是名字问题；
- 更糟：手写 `mans.toml` `name = "con"` → `lanc build` **exit 0**「已构建 `con` → `target\con.exe`」；`target\con.exe` 在 `Get-ChildItem` 里可见（111KB），但 Windows Explorer/cmd 打不开、删不掉（设备名）；`lanc run` 居然也 exit 0（`CreateProcess` 走设备名路径怪行为）；`new console`/`com0`/`com10`/`con1` 正常（非保留）。
根因：Win32 保留设备名（CON/PRN/AUX/NUL/COM1–9/LPT1–9，大小写不敏感）不能作目录/文件名；`new`/`parse_manifest`/`target add` 都没检查。

## 2. 修

- `pkg.rs`：新 `pub(crate) fn is_windows_reserved_device_name(name)`（取 `.` 前基准名 lower：`con|prn|aux|nul` 或 `com[1-9]|lpt[1-9]`；`com0`/`com10`/`con1`/`console` 不保留）；
- `cli.rs` `new_project`：保留名 → 「`{name}` 是 Windows 保留设备名（CON/PRN/AUX/NUL/COM1–9/LPT1–9），不能用作项目名/目录名；换一个名字」**exit 2**、不建目录；
- `pkg.rs` `parse_manifest`：包名保留名 → `E-PKG-TOML`「包名 `{name}` 是 Windows 保留设备名…产物 `target/{name}.exe` 在 Windows 上不可用」→ `pkg lock` exit 1、`build`/`run` exit 2、不建 `target/`；
- `targets.rs` `add` 与 `add_from_file`：triple 保留名 → exit 2「不能用作目录名」/「拒绝安装」；
- 跨平台一致拒绝（这些名字在 Windows 上不可移植）。

## 3. 新增端到端（`cli` 54→**55**）

`lanc_reserved_windows_device_names_rejected`：
1. `new con`/`NUL`/`Aux`/`prn`/`COM1`/`lpt9` → exit 2 +「保留设备名」+ 常量说明 +「不能用作项目名/目录名」+ **不落到「建目录失败」** + 不建目录（旧代码 exit 1 OS 错 → FAILED）；
2. `new console`/`com0`/`com10`/`con1` → exit 0 且建项目（不误伤）；
3. 包名 `con`：`pkg lock` exit 1 + `E-PKG-TOML` +「保留设备名」；`build` exit 2 报保留设备名、不建 `target/`；换 `console` → build exit 0 产 `console.exe`；
4. `target add con` → exit 2 + 保留设备名 + 不建 `targets/con`。

## 4. 验证（快照 `C:\tmp\man-origin-405` = `55782ab` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧 `new con` exit 1「建目录失败：参数错误。(os error 87)」（2.80s；touch mtime 重编）→ 新代码 PASS。
- 全量 `cli` **54→55（7.08s）**；`checks target` 14/14；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `e383965`（`pkg.rs` +26、`cli.rs` +9、`targets.rs` +13、`tests/cli.rs` +100；仅 own 4 文件；base=`55782ab`）。

## 5. 主线 / 发布 / 计数（12:30）

- **主线**：R4–R8 已落/收口（R8 门 1585/最终 1589；诊断码 102）；**R9 WIP 收口准备中**：`crates/l-mir/src/lower.rs`、`crates/lanc/tests/replace_drop.rs`、新 `crates/lanc/tests/partial_init.rs`、新 `docs/l9.5/gap-03-partial-init-2026-12-20.md`、`gap-03-replace-drop`、`KNOWN_PITFALLS.md`/三环/设计文档 10/17/21/22（未提交；**未触碰**；无锁/无 R9 commit）。
- **发布**：`f0f8713` release **in_progress**（含 396 回归，预计 Inno 验收同样失败）；`fc7d530` **pending**（验证轮）；dev-latest 中间态（`04:19:34Z`：linux 已更新；`SHA256SUMS`/win 仍 `04:02:30/26`）→ 下轮核。
- **计数**：当前 **1589**（R8 最终）；396–405 累计 +10（`cli` +5、`checks` +5）→ **下一门预期 1599**；`cli` **55**、`checks` 376/1 ignored、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_drop` 2、`init_flow` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（405=263/280；计数 1599；本轮 405 说明）；保持 ~43 KB。
- 下一步（406）：核 **`fc7d530`/`e383965` release**（Inno 转绿？）与 **R9 收口/门**；继续发现型修复/待修；修完即删。
