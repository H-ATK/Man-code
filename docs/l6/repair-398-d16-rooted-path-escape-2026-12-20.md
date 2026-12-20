# 待修专项第 398 轮：D16 拒绝 rooted 路径条目（`/tmp/...` 读包外文件校验通过）（`checks` 373→374）（2026-12-20）

> 修复 AI 新窗口（383–422）第 16 轮；项目 **256/280**；goal 轮次头 15/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/cli.rs`（+7）、`crates/lanc/tests/checks.rs`（+1 端到端，+81）；提交 `e51843e`（基于 `17f96c6`）。

## 1. 真 bug ⑳：D16 rooted 路径逃逸（Windows `/...` 读包外文件且 `[ok]`）
旧实测（`pkg/bin/lanc.exe` + 包外 `dir/outside.txt` = `hello`；manifest 条目 `path = "/tmp/probe398/outside.txt"`、`bytes:5`、sha 正确）：
- Windows 上无盘符前缀的 rooted 路径：`Path::new("/tmp/…").is_absolute()` = **false** → 360 加的 `is_absolute()` 检查放行；
- `root.join("/tmp/…")` 跳到当前盘根 → 实际读 `C:\tmp\probe398\outside.txt`（**包外**）；
- D16 **exit 0**、`[ok]「便携包完整（校验 1 个文件）」`——与 360 的「`../` 路径能读到包外文件并校验通过」同类，只是绕法换成 rooted。
（对照：带盘符绝对路径 `C:/…/outside.txt` 旧代码已拒 exit 1 ✓。）

## 2. 修（`cli.rs` `check_portable`）

条目合法性条件补：`rel.starts_with('/') || rel.starts_with('\\') || std::path::Path::new(rel).has_root()`（与 `..`、`is_absolute()` 一并）→ 报「`{rel}`（条目非法：路径越界/绝对，或 sha256 不是 64 位十六进制）」；Linux/Windows 双口径（Linux 上 `/…` 本就 absolute，Windows 上 covered by `has_root`）。

## 3. 新增端到端（`checks` 373→**374** passed；总 375 含 1 ignored）

`doctor_d16_rejects_rooted_path_entries`：
1. 基线（README 相对路径）→ `[ok]` exit 0；
2. rooted `/…/outside.txt`（sha/bytes 都对、包外）→ **exit 1** + `E-DOCTOR-MANIFEST` +「条目非法」+ 点名 `outside.txt`，不报便携包完整（旧代码读包外并 `[ok]`）；
3. 带盘符绝对路径仍拒；
4. 恢复相对清单 → `[ok]` exit 0（不误伤）。

## 4. 验证（快照 `C:\tmp\man-origin-398` = `17f96c6` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧 rooted 条目读包外并 `[ok]`（1.32s；touch mtime 重编）→ 新代码 PASS。
- `checks doctor` **6/6**（含 396 额外文件/重复、376 bytes、2031 篡改、360/361 兼容）；全量 `cli` 50/50（5.26s）；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清 `lanc-portable-*`。
- 落盘 `e51843e`（`cli.rs` +7、`tests/checks.rs` +81；仅 own 2 文件；base=`17f96c6`）。
- **过程教训**：`git commit -m '…'` 的消息里含 `'/'`（单引号）→ PowerShell 单引号字符串提前截断，commit 未执行且报 `fatal: Invalid path '/)'`；改用 `git commit -F msg.txt`（消息写入文件）成功。**含单引号的提交信息一律用 `-F`**。

## 5. 主线 / 发布 / 计数（12:02）

- **主线**：R4–R8 已落/收口（R8 门 1585/最终 1589；诊断码 102）；**R9 WIP 进行中**：`crates/l-mir/src/lower.rs` 有未提交改动（未触碰；无锁；预检/门动向见下轮）。
- **dev-latest 仍中间态**（最近查询 `03:57:12Z`：linux 已更新；`SHA256SUMS`/win `03:50:03/00`）；`0362c45` release in_progress、`d8bc7e0` pending、`125ec66`/`c1758f6` cancelled（release 队列积压）→ 下轮核终态。
- **计数**：当前 **1589**（R8 最终）；396 `checks` +1、397 `cli` +1、398 `checks` +1 → **下一门预期 1592**；`checks` **374/1 ignored**（375 总）、`cli` 50、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_drop` 2、`init_flow` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（398=256/280；计数 1592；本轮 398 说明）；保持 ~42 KB。
- 下一步（399）：核 **R9 收口**与 dev-latest/CI 终态；继续发现型修复/待修（避开 R9 WIP）；修完即删。
