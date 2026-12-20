# 待修专项第 411 轮：`--hover --at` 偏移处没有符号时不再「静默 exit 2」（`cli` 56→57）（2026-12-20）

> 修复 AI 新窗口（383–422）第 29 轮；项目 **269/280**；goal 轮次头 28/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/main.rs`（+10/−1）、`crates/lanc/src/cli.rs`（+1/−1 help）、`crates/lanc/tests/cli.rs`（+1 端到端，+59）；提交 `70895eb`（基于 `88034c5`）。

## 1. 真 bug ㉛：`--hover --at` 没落在符号上 → 静默 exit 2
旧实测（`h.man` = `fn main() i64 {\n    let x = 1i64\n    return x\n}\n`）：
- `lanc --hover --at 0 h.man`（`fn` 关键字上）/ `--at 2`（空白）/ `--at 999`（超界）→ **exit 2，stdout/stderr 全空**；
- 而用法错误（`--hover` 缺 `--at`、`--at` 非整数、`--at` 配别的模式）**也是 exit 2** → 用户/脚本无法区分「偏移没落在符号上」与「命令行写错」；
- `--at` 是**字节偏移**（不是行/列），本来就最容易给错；旧代码注释「按 LSP 惯例没有 hover」只对 LSP 层（返回 `null`）合理，CLI 层不该静默 2。
（对照：`--hover --at 3`（`main`）→ exit 0 打 `fn main() -> i64`；`--at 24`（`x`）→ `局部 x: i64`。）

## 2. 修（`main.rs` hover None 分支 + help）

- None → stderr：「偏移 {at} 处没有可悬停的符号（`--at` 是字节偏移，不是行列号；把偏移放在标识符/类型名上）」+ **exit 1**（查询无结果 ≠ 用法错误）；
- 有符号仍 exit 0 + 类型；`--hover` 缺 `--at` 仍 exit 2 + 用法；`--at` 非整数仍 exit 2；**LSP hover 不经 CLI，空处仍 `null`**（行为不变）；
- `cli.rs` help 的 `--hover --at` 行补「偏移处没有符号 → exit 1 + 说明」。

## 3. 新增端到端（`cli` 56→**57**）

`lanc_hover_miss_reports_exit_1`：
1. `--at 0`（`fn`）/ `2`（空白）/ `999`（超界）→ **exit 1** +「没有可悬停的符号」+「字节偏移」+ stdout 空 + 不含「用法」（旧代码静默 exit 2 → FAILED）；
2. `--at 3`（`main`）→ exit 0 + `fn main() -> i64`；`--at 24`（`x`）→ `局部 x: i64`；
3. `--hover` 缺 `--at` → 仍 exit 2 + 「用法：lanc --hover --at」。

## 4. 验证（快照 `C:\tmp\man-origin-411` = `88034c5` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧 `--hover --at 0` 静默 exit 2（1.31s；touch mtime 重编）→ 新代码 PASS。
- 全量 `cli` **56→57（7.83s）**；`checks hover` 1/1（LSP hover 回归：空处 `null` 不变）；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `70895eb`（`main.rs` +10/−1、`cli.rs` +1/−1、`tests/cli.rs` +59；仅 own 3 文件；base=`88034c5`）。

## 5. 主线 / 发布 / 计数（13:00）

- **主线**：R4–R8 已落/收口（R8 门 1585/最终 1589；诊断码 102）；**R9 WIP 收口准备中**（`lower.rs`、`dap.rs`、`replace_drop.rs`、新 `partial_init.rs`、新 `gap-03-partial-init` 证据、`gap-03-replace-drop`、`KNOWN_PITFALLS.md`/三环/`Man交接清单.md`/设计文档 10/17/21/22 未提交；**未触碰**；无锁/无 R9 commit）。
- **发布**：`e383965` success；`76a8706`（407）**success**（04:57:42）；`4622b00` cancelled（被 `d81735e` 取代）；**`d81735e`（410）release in_progress**（04:57:50 起）；dev-latest 一致于 `76a8706`（`04:57:37Z`：SHA256SUMS 04:57:37、win 04:57:34、linux 04:52:54）→ 下轮核 `d81735e` 终态。
- **计数**：当前 **1589**（R8 最终）；396–411 累计 +15（`cli` +7、`checks` +8）→ **下一门预期 1604**；`cli` **57**、`checks` 379/1 ignored（380 总）、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_drop` 2、`init_flow` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（411=269/280；计数 1604；本轮 411 说明）；保持 ~44 KB。
- 下一步（412）：核 **R9 收口/门** 与 release（`d81735e`/`70895eb`）；继续发现型修复/待修；修完即删。
