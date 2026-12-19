# 待修专项第 301 轮：DAP `scopes`/`variables` 越界 `frameId` 明确报错（与 295 `evaluate` 一致）（2026-12-19）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339）。
> 轮次：第 301 轮 = 项目 **159/200**（窗口 2/40）。
> 来源：待修 §3.2 `lanc dap` 仍未做——「`scopes`/`variables` 的 `frameId` 越界 Locals 为空」；295 轮把 `evaluate` 越界改为明确报错，本轮把 `scopes`/`variables` 对齐。
> 范围：`crates/lanc/src/dap.rs`（scopes/variables 校验 + 文档头）、`crates/lanc/tests/dap.rs`（多帧测试强化）；提交 `6d47254`（基于 `6cffdb1`；R32 GAP-25 WIP 未触碰）。

## 1. 语义（修复前后）

| 请求 | 修复前 | 修复后（301） |
|---|---|---|
| `scopes`，`frameId > 帧数`（停止时） | 静默 `scopes: []` | **`success=false`**：`scopes 的 frameId=N 越界（当前停点只有 M 帧）` |
| `variables`，`ref=100+N` 且 `N > 帧数` | 静默空 `variables: []` | **`success=false`**：`variables 的 variablesReference=100+N（frameId=N）越界（当前停点只有 M 帧）` |
| `variables`，`ref=100`（frame 0，非规范引用） | 静默空 | **`success=false`** 越界（frameId=0） |
| 未停止（无 debugger） | 空 | 空（既有行为不变） |
| `variables` `ref≥1000` 聚合子变量越界 | 空 | 空（既有边界不变） |
| `frameId=0` | 按 1 | 按 1（`.max(1)`，不变） |
| `evaluate` 越界/调用者 `$reg` | 295 起报错 | 不变 |

帧数口径 `frames.len().max(1)`（与 evaluate/多帧一致）；`ref=2`（当前帧 Locals）与有效 `ref=100+N`（N≤帧数）、`ref=1`（Registers）、聚合 ref 行为不变。消息含「越界」与「当前停点只有 M 帧」（与 295 `evaluate` 文案同构）。

## 2. 测试

- 强化既有（不新增计数）：`crates/lanc/tests/dap.rs::dap_stack_trace_frames_and_caller_locals`（3 帧 inner/outer/main）：
  - `scopes {"frameId":9}` 原断言 `scopes:[]` → 改为 **`success=false` + `越界` + `3 帧`**（注释同步：301 起报错）；
  - 新增 `variables` 越界：`ref=100`（无效 frame0）、`ref=104`（frame4>3）、`ref=109`（frame9>3）→ 均 **`success=false` + `越界` + `3 帧`**；
  - 原有 `scopes` frameId=1/2/3（ref 2/1、102、103）与 `variables` ref=2/102/103/1000、evaluate frameId 1/2/3/9 断言全部保留并通过。
- 验证（快照 `C:\tmp\man-origin-301` = `6cffdb1` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）：
  - `cargo test -p lanc --test dap dap_stack_trace_frames_and_caller_locals` → **1 passed（1.54s）**；
  - `cargo test -p lanc --test dap` → **65 passed / 0 failed（7.10s）**；
  - `cargo fmt --all --check` 0；`cargo clippy -p lanc --tests -- -D warnings` 0（修 `if let Some(dbg)` 未用告警 → `is_some()`）。
- 落盘 `6d47254`（`dap.rs` +39/−、`tests/dap.rs` +24/−；+54/−9）；提交前两文件在 repo clean；base=HEAD=`6cffdb1`；只 `git add` 自己的 2 文件；R32 的 GAP-25 WIP（`tests/conformance.rs`、`conformance-report.json`、`scripts/conformance-report.ps1`、`docs/l9.5/mainline-40-rounds-2026-12-19.md` 等）未触碰。

## 3. 计数 / CI / 发布（回填）

- **计数**：`dap` **65**（本轮只强化既有测试，不增计数）；`cli` 15、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2；下一门预期 **1472**（1467 + 299 dap 1 + 300 cli 4）。
- **R32 收口/发布**：`fb3ca46` CI **success**；R32 release `50493980819` 于 21:53:40 仍 in_progress，但 **dev-latest 最终态已一致**（updated 13:51:57Z）：`SHA256SUMS`（514 B/5 行）逐行 **5/5 OK**、`SHA256SUMS-linux`（291 B/3 行）**3/3 OK**（之前 21:47 的 mismatch 为发布中间态，已消解）。
- 其他：`a39c73c`(300) CI 进行中 / release pending；`6cffdb1` CI 进行中；`6d47254`(301) CI 触发；`e84e54c`(299) CI success、release 取消（已含后续构建）；`01c7182` CI 进行中；298 `4705db6` CI/release success。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）；R32 的 GAP-25 WIP 未提交，未触碰。

## 4. 边界 / 仍未做

- 未停止时 `scopes`/`variables` 仍返回空；`variables` 聚合子变量 `ref≥1000` 越界仍返回空（DAP 常见「无效引用→空」语义，保留）；`frameId=0` 按 1。
- **多线程目标**：本轮确认 Man **尚无线程原语**（`crates/` 无 `thread_spawn`/`Thread` 等内建；GL-11c 线程由主线推进）→ DAP 多线程 pause/`threads` 暂不可端到端测；待主线线程落地后再补。
- `stepIn` 进入长调用期间 `pause` 单测、`pending_reinsert` 竞态确定性测试、DWARF CFI/内联帧、跨平台/裸机 DAP、行表回跳、`jmp`/尾调、词法块启发式边界、`evaluate` 不执行调用/副作用等既有边界不变。
- 并行 dap 全量偶发失败（298 观察 1 次）本轮全量 65/65（7.10s）未复现；继续观察。
