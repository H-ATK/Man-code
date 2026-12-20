# 待修专项第 387 轮：`lanc edit` 的 `--script`/`--keys` 二选一与缺值 + `build/run` 非法优化级别 exit 2（`cli` 41→43）（2026-12-20）

> 修复 AI 新窗口（383–422）第 5 轮；项目 **245/280**；goal 轮次头 4/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/main.rs`（+24/−1）、`crates/lanc/src/build.rs`（+9/−1）、`crates/lanc/tests/cli.rs`（+2 端到端，+155）；提交 `7eec093`（基于 `0cbbe15`，即 **R7 收口后**）。

## 1. 真 bug ⑦：`edit --script` + `--keys` 同时给（旧两者都生效）
旧实测（`e.man` = `fn main() i64 {\n    return 0\n}\n`；脚本 `s.txt` = `i X`；按键 `k.txt` = End→`Z`→Ctrl-S）：
- `edit --script s.txt --keys k.txt e.man` → **exit 0**，输出渲染屏 `Xfn main() i64 {Z…` —— **先跑脚本、再喂按键，两者都生效**（反序同样脚本先跑）；用法却是 `[--script <命令文件> | --keys <按键文件>]`（二选一）。
**修**：`run_edit` 在读到文件前校验 `script.is_some() && keys.is_some()` →「错误：`--script` 和 `--keys` 不能一起用（二选一：脚本驱动 or 按键记录）」exit 2。

## 2. 真 bug ⑧：`edit f.man --script`/`--keys` 缺值被吞
旧：`edit e.man --script` / `edit e.man --keys` → `--script`/`--keys` 取不到值 → 当成交互模式 → 「错误：`lanc edit` 需要真终端；脚本驱动请用 `--script` 或 `--keys`」（误导；且 `--script ""` 同）。
**修**：缺值/空 →「错误：`--script` 需要一个命令文件路径」/「`--keys` 需要一个按键文件路径」exit 2。

## 3. 真 bug ⑨：`build -O9` / `run -O9` 用法错误 exit 1
旧：`lanc build -O9` 把任意 `-O*` 透传子 `lanc` → 子报「不是合法优化级别」但 build 返回 **exit 1**（`-O`/`-Ofast` 同；`lanc -O9` 与 `build --bogus` 均 exit 2，不一致）。
**修**：`parse_build_args` 只接受 `-O0..-O3|-Os`，其它 `-O*` →「`{other}` 不是合法优化级别（只支持 `-O0` / `-O1` / `-O2` / `-O3` / `-Os`）」→ build/run 返回 exit 2（`build.rs`）。

## 4. 新增端到端（`cli` 41→**43**）
- `lanc_edit_script_and_keys_conflicts_and_missing_values`：两种顺序冲突 → exit 2 +「`--script` 和 `--keys` 不能一起用」+「二选一」+ 无 stdout + **文件不变**；缺值 → exit 2 + 点名 + 不出现「需要真终端」+ 文件不变；单独 `--script` → exit 0 且 X 插到开头；单独 `--keys` → exit 0 且末尾有 Z、有渲染屏。
- `lanc_build_and_run_invalid_opt_level_exit_2`：`build`/`run` × `-O9`/`-O`/`-Ofast` → 均 **exit 2** + 点名 +「不是合法优化级别」；对照 `build -O2` exit 0 且产出 `target/optproj.exe`、`run -O2` 透传 0。

## 5. 验证（快照 `C:\tmp\man-origin-387` = `6d691e6` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 2/2 FAILED**：edit（旧 exit 0 且 `X…Z` 两输入都生效，1.49s）；buildopt（旧 `build -O9` exit 1，1.49s）→ 新代码 **2/2 PASS**。
- 全量 `cli` **41→43（6.35s）**；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `7eec093`（`main.rs` +24/−1、`build.rs` +9/−1、`tests/cli.rs` +155；仅 own 3 文件；base=`0cbbe15`）。
- 说明：`docs/l6/repair-index-383-422.md` 已在 `7eec093` 后补 387 行。

## 6. 主线 R7 已落/收口（`f7d416c` + `0cbbe15`；11:24 见闻）

- **R7 = `f7d416c`**：GAP-03 第五刀/GL-04a——赋值/替换旧值析构 + `*b=` 非 Copy 写回 + 未初始化使用拒绝；**新诊断码 `E-UNINIT-USE` = 102**（`E-*` 99 + `W-*` 3）；新 `crates/lanc/tests/replace_drop.rs` **2 测试**（551 行）；`box_heap`/`field_moves`/`KNOWN_PITFALLS`/18-附录/设计文档 10/17/21/22 同步；**P-64**（门尝试 1 失败：`field_moves` MIR 编号断言写死局部编号）。
- **收口 `0cbbe15`**：HANDOFF/manifest/21 §297/交接/`mainline-40-rounds`/三环/`gap-03-replace-drop` 证据回填；**precheck 207.2s**；**门尝试 1 失败**（11:02–11:10，field_moves MIR 编号）；**官方门尝试 2（11:11:16–11:20:25，开跑 HEAD `582dd30`）**：**exit 0 / 1572 passed / 0 failed / 6 ignored / 129 行 / 549.2s / QUALITY GATE PASSED / 门后孤儿 0**；**P-51 384–386**；**最终 1577**（门 1572 + 384 `cli` 2 + 385 `cli` 2 + 386 `cli` 1）。
- **当前（含 387）**：**1577**（R7 最终）→ 387 `cli` +2 → **下一门预期 1579**；组件：`dap` 102、`cli` **43**、`lsp` 7、`fmt` 7、`checks` 372（373 含 1 ignored）、`test_cmd` 25、`replace_drop` **2**、bin 63；**诊断码 102**（`E-*` 99 + `W-*` 3）；`Gate-L 未过、无发布`；D90 约 60–65%。
- **发布**：dev-latest 中间态（`03:23:13Z`：linux 已更新；`SHA256SUMS`/win 仍 `03:12:26/22`=`72bc00f`）；`d9bcd27` release in_progress、`0cbbe15` pending、`ecadc15`/`97f0853` cancelled → 下轮核终态。
- 下一步（388）：核 dev-latest/R7 后 release 终态；继续发现型修复；待修 §3.2 若无新项则保持（主线可随时加）；原地更新状态块。
