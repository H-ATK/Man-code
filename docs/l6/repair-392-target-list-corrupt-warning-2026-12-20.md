# 待修专项第 392 轮：`lanc target list` 不再静默吞掉损坏的已装 target（`cli` 45→46）（2026-12-20）

> 修复 AI 新窗口（383–422）第 10 轮；项目 **250/280**；goal 轮次头 9/40（按运行时）。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/targets.rs`（+26/−3）、`crates/lanc/tests/cli.rs`（+1 端到端，+90）；提交 `268f833`（基于 `dc7145f`）。

## 1. 真 bug ⑭：损坏的已装 target 被静默跳过
旧实测（`MAN_HOME/targets/broken/target.toml` = `garbage`、`targets/empty/` 空目录）：
- `lanc target list` → **exit 0**，只列 host，并打印「（除 host 外没有装其它 target…）」——**像没装过**；
- 但 `lanc target remove broken` / `target remove empty` → **exit 0「已移除 target …」**（目录确实在）；
- `doctor --target broken` 还会把 `broken` 当目标给出 D8 警告（「按 64 位编；不是 host」）——三处口径不一致。
根因：`list()` 里 `if let Some(m) = load(name)` 对 `load` 失败（target.toml 缺失/读不了/语法错）直接跳过，无声无息。

## 2. 修（`targets.rs` `list()`）

- 扫描时区分：合法 manifest → 入 `installed`；目录存在但 target.toml 缺失/读不了/`parse` 错 → 入 `broken`（带原因）；非目录条目忽略；`broken` 按名排序。
- 表后逐条 **stderr** 告警：`警告：已装 target \`{name}\` 的 target.toml 缺失或损坏（{why}）——未列入上表；\`lanc target remove {name}\` 清理，或重新安装`。
- 仅当 `installed.is_empty() && broken.is_empty()` 才输出「（除 host 外没有装其它 target…）」；**exit 仍 0**（告警不失败，表照常可用）。

## 3. 新增端到端（`cli` 45→**46**）

`lanc_target_list_warns_on_corrupt_installed_target`：
1. `good`（合法 `demo-target`）+ `broken`（垃圾）+ `empty`（缺 target.toml）：`good` 列出为 `installed`；`broken`/`empty` 各告警点名与原因；`good` 不告警；**不出现**「没有装其它 target」；
2. 仅损坏项：host 仍列出；两个损坏项都告警；不出现「没有装其它 target」；
3. `remove broken`/`remove empty` 后：无告警、恢复「没有装其它 target」。

## 4. 验证（快照 `C:\tmp\man-origin-392` = `dc7145f` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧 `target list` 无告警（1.55s；touch mtime 重编）→ 新代码 PASS。
- 全量 `cli` **45→46（6.97s）**；`checks target` 13/13（含 370/371/377 路径安全/直装）；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `268f833`（`targets.rs` +26/−3、`tests/cli.rs` +90；仅 own 2 文件；base=`dc7145f`）。

## 5. 主线 / 发布 / 计数（11:43）

- **主线**：R4/R5/R6/R7 已落/收口（R7 门 1572/最终 1577；诊断码 102）；**R8 WIP 收口准备/预检中**：`crates/l-mir/src/lower.rs`、新 `crates/lanc/tests/init_flow.rs`、新 `docs/l9.5/gap-03-init-flow-2026-12-20.md`，以及 `KNOWN_PITFALLS.md`/`mainline-40-rounds`/三环/设计文档 10/17/21/22（未提交/无锁；**未触碰**）。
- **dev-latest 中间态**（`03:39:40Z`：`SHA256SUMS` 03:39:40、win 03:39:36 已更新；linux 仍 `03:35:04`）；`3552f24` release **in_progress**（03:39:53）、`85bda92` cancelled、`268f833` 将触发 → 下轮核终态。
- **计数**：当前 **1577**（R7 最终）；387 `cli`+2、388 `cli`+1、389 `lsp`+1、390 `dap`+1、391 `cli`+1、392 `cli`+1 → **下一门预期 1584**；`cli` **46**、`dap` 103、`lsp` 8、`fmt` 7、`checks` 372（373 含 1 ignored）、`test_cmd` 25、`replace_drop` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（392=250/280；计数 1584；本轮 392 说明）；保持 ~42 KB。
- 下一步（393）：核 dev-latest 终态与 **R8 收口/门**（新码/计数/新待修项）；继续发现型修复/待修（避开 R8 WIP）；修完即删。
