# 待修专项第 403 轮：死进程临时目录清扫补 `lanc dap` / `lanc doctor` 两个口（`cli` 53→54）（2026-12-20）

> 修复 AI 新窗口（383–422）第 21 轮；项目 **261/280**；goal 轮次头 20/40。
> 来源：新窗口自查 / 待修 §3.2 第 2 项「临时目录卫生」（发现型真 bug——实测残留不被清；按「修复即删」不进清单，仅证据+验收；§3.2 该项按现状原地改写）。
> 范围：`crates/lanc/src/cli.rs`（+23）、`crates/lanc/src/dap.rs`（+33）、`crates/lanc/src/lsp.rs`（8 行，`pid_alive` 可见性）、`crates/lanc/tests/cli.rs`（+1 端到端，+135）；提交 `f0f8713`（基于 `09adf88`）。

## 1. 真 bug ㉕：强杀 `lanc dap` / `lanc doctor` 的临时目录永不回收
既有：`lanc lsp` 第 311 轮起启动时清扫死进程 `man_lsp-<pid>`；`man-dap-*` 只有 **dap 测试** 在首次建 TempDir 时清 >10min 的（368）。
旧实测：
- 放 stale `%TEMP%\man-dap-99991`（死 PID）→ 跑 `lanc dap`（initialize→disconnect）→ **目录仍在**；
- 放 stale `%TEMP%\lanc-dap-<dead>`、`lanc-doctor-smoke-<dead>` → `lanc doctor` **不清**；`lanc dap` **不清**；
- `lanc dap` 的 `lanc-dap-<pid>`（`.man` 源码启动编译目录，299）与 `lanc doctor` 的 `lanc-doctor-smoke-<pid>`（304/308）被强杀后只能靠人手动清。

## 2. 修

- `lsp.rs`：`pid_alive` 改 `pub(crate)`（Windows OpenProcess / Linux `/proc/<pid>` / 其它 Unix 保守 true）——三处复用同一判定，**只删已死 PID、非自己**；
- `dap.rs`：新 `sweep_dead_dap_dirs(my_pid)`，在 `serve_windows()` 启动时执行：清 `lanc-dap-<pid>`（严格前缀+数字）与 `man-dap-*-<pid>`（取最后一段数字），活 PID / 非数字 / 其它目录不碰；
- `cli.rs`：新 `sweep_dead_doctor_smoke_dirs(my_pid)`，在 D11 冒烟建目录前执行：清 `lanc-doctor-smoke-<pid>`；
- 注意：`Child` 句柄未关时 Windows 仍能 `OpenProcess` 到已退出 PID（保守判活）——真实强杀无句柄→可清；测试用「块内 drop 的子进程 PID」当死进程。

## 3. 新增端到端（`cli` 53→**54**）

`lanc_dap_and_doctor_sweep_dead_temp_dirs`（自定义 `TEMP`/`TMP`/`TMPDIR` + 死/活/无关目录矩阵）：
1. `doctor`（新项目）：清死 `lanc-doctor-smoke-<dead>`；**不动** `lanc-dap-*`、`man-dap-*`、活 PID 目录、无关目录；自身 smoke 目录用后即删；doctor exit 0；
2. `dap`（initialize→disconnect，exit 0）：清死 `lanc-dap-<dead>` 与 `man-dap-tag-<dead>`；**不动**活 PID 目录与无关目录。

## 4. 验证（快照 `C:\tmp\man-origin-403` = `09adf88` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧 doctor 不清 stale `lanc-doctor-smoke-<dead>`（2.53s；touch mtime 重编）→ 新代码 PASS。
- 全量 `cli` **53→54（6.42s）**；`dap` **103/103（21.72s）**；`lsp` 8/8；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清 `lanc-sweep-*`。
- 落盘 `f0f8713`（`cli.rs` +23、`dap.rs` +33、`lsp.rs` 8 行、`tests/cli.rs` +135；仅 own 4 文件；base=`09adf88`）。
- 过程小坑：① 插入 `dap.rs` 时把 `serve_windows` 的 `#[cfg(windows)]` 属性顶到了新 helper 上 → 非 Windows 编译 `serve_windows` 报 `read_message/parse_json` 未定义（musl check 抓到）；已移回。② 测试断言 `dead_smoke.exists() == false` → clippy `bool_comparison`（-D warnings）→ 改 `!dead_smoke.exists()`。③ 死 PID 取法：`Child` 未 drop 时 `OpenProcess` 仍成功 → 判活不删；测试改为块内 drop + 150ms。

## 5. 主线 / 发布 / 计数（12:23）

- **主线**：R4–R8 已落/收口（R8 门 1585/最终 1589；诊断码 102）；**R9 WIP 收口准备中**：`crates/l-mir/src/lower.rs`、`crates/lanc/tests/replace_drop.rs`、新 `crates/lanc/tests/partial_init.rs`、新 `docs/l9.5/gap-03-partial-init-2026-12-20.md`、`gap-03-replace-drop`、`KNOWN_PITFALLS.md`/三环/设计文档 10/17/21/22（未提交；**未触碰**；无锁/无 R9 commit）。
- **dev-latest 仍中间态**（`04:09:19Z`：linux 已更新；`SHA256SUMS`/win 仍 `04:02:30/26`）；`e51843e` release in_progress（>15 分钟）、`9398316`/`993f38d` pending/cancelled（release 队列积压）→ 下轮核终态。
- **计数**：当前 **1589**（R8 最终）；396–403 累计 +8（`cli` +4、`checks` +4）→ **下一门预期 1597**；`cli` **54**、`checks` 375/1 ignored（376 总）、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_drop` 2、`init_flow` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（403=261/280；计数 1597；本轮 403 说明）+ §3.2 临时目录卫生项按现状改写（dap/doctor 死 PID 清扫已补；剩余：非 Win/Linux 保守不删、长期不再跑 dap/doctor 的残留仍可留）；保持 ~43 KB。
- 下一步（404）：核 **R9 收口/门**（新码/计数/新待修项）与 dev-latest/CI 终态；继续发现型修复/待修；修完即删。
