# 待修专项第 347 轮：`stepOut` 返回地址恰有用户断点的可达场景端到端（`dap` 97→98）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 347 轮 = 项目 **205/240**（窗口 6/40）。
> 来源：待修 §3.2「`lanc dap` 当前剩余边界」——「`stepOut` 返回地址已有用户断点时未加 `!breakpoints.contains_key(&ret)` 守护（与 `next` 不一致；现有代码生成下未复现危害）」。本轮构造**可达场景**验证：`let _ = touch(a)`（丢弃返回值；Man 禁止裸丢弃返回值 `E-UNUSED-RESULT`）→ 调用返回地址恰为下一行 `let b = 3i64` 的起点，**在下一行设用户断点** → `stepOut` 是否同址双停/假停。
> 范围：`crates/lanc/tests/dap.rs`（+1 端到端；不改产品代码）；提交 `9716411`（基于 `2d30d69`）。

## 1. 新增端到端（`dap` 97→**98**）

`dap_step_out_to_return_addr_with_user_breakpoint_stops_once`：
- 程序：`fn touch(x) { return x + 1i64 }`；`main`: `let a = 5i64` / `let _ = touch(a)` / `let b = 3i64` / `return b`；
- bp 在 call 行 `let _ = touch(a)` **与**下一行 `let b = 3i64`；停 call 行 → `stepOut`；
- 结果：**只停一次**：`stopped reason=breakpoint` 停在下一行 `let b = 3i64`（不是 step、不是同址再停）；随后 `continue` **直接 `exited exitCode=3`**（无同址双停）。
- 实测当前代码 **PASS（1.01s）** → 本轮**纯补覆盖、无产品代码改动、不声称 FAILED**；把该边界从「未加守护、未复现危害」变为**可达场景实测通过**（与 328 同址双停修复一致：用户断点分支正确清 temp_break / 恢复原字节 / 不重复停）。

## 2. 验证（快照 `C:\tmp\man-origin-347` = `2d30d69` + 1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 探针过程：初版用裸语句 `touch(a)` → 编译失败 `E-UNUSED-RESULT`（Man 禁止丢弃返回值；顺带记录）；改 `let _ = touch(a)` 后 stepOut 停 `reason=breakpoint` 于下一行、continue 直接退出 3（`STEPOUT_STOP`/`AFTER_CONTINUE` 实测输出见本轮记录）。
- 全量 `cargo test -p lanc --test dap` → **97→98（18.44s）**；`bin` 63/63；fmt/clippy 0；无 `sr` 残留与 `man-dap-*` 目录。
- 落盘 `9716411`（`tests/dap.rs` +104；仅 own 1 文件；base=`2d30d69`）。

## 3. 主线 / CI / 发布（08:51 认证查询）

- **主线 R2 进行中**：mainline 08:37:41 取锁（至今 ≥14min，未释放）；WIP 含 `l-borrow`/`l-codegen-llvm`/`l-hir`/`l-mir`/`lanc/src/audit.rs`/`KNOWN_PITFALLS.md` 等（**未触碰**）；无新主线提交。
- **dev-latest 一致**（updated `00:46:11Z`：5/5+3/3 全 OK）= **`1b6694b`（R1 收口）release `50560013442` success**（updated 00:46:17；linux 00:41:18；windows 00:46:07；构建含 R1 enum_drop + 342 dap 能力位；测试基线 1523）。
- 343 `e3ca80b` release cancelled；344 `98bee1c` release cancelled；346 `0e41072` release `50561102694` in_progress；347 `9716411` release `50561605133` pending；345 `6b1af90`/`0e41072`/`2d30d69` CI in_progress（windows runner 慢）→ 下轮核。
- `docs/l7/acceptance-18.8.md` §0.4 追加「08:51 复核」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 4. 计数 / 边界 / 下一步

- **计数**：**当前 1523**（主线 R1 官方门）；R1 门后 +343/344/345/346/347 各 `dap` +1 → **下一门预期 1528**（=1523+5；主线 R2 另计）；`dap` **98**、`cli` 23、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2。
- 边界：`stepOut` 返回地址已有用户断点：347 已可达场景端到端（只停一次）；仍未加显式 `!breakpoints.contains_key(&ret)` 守护（行为已验证正确，保留为防御性建议）；`stepIn` 进入外部/运行时函数仍停 `0x...`；多线程/CFI/内联/行表回跳等长期边界；§18.8 外部开放项不变。
- 下一步（348）：核 CI/release 与 dev-latest；**补回填待修 345+346+347**（345 起因主线 R2 持锁顺延；锁释放后合并补填，不丢不重）；继续待修；观察主线 R2 提交/新待修项。
