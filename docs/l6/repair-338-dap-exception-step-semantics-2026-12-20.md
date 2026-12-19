# 待修专项第 338 轮：异常停住后的步进语义端到端（`next` → 第二次机会 → `stepOut` 结束）（`dap` 90→91）（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 338 轮 = 项目 **196/200**（窗口 39/40）。
> 来源：待修 §3.2「`lanc dap` 当前剩余边界」——334 补了异常停住（`reason=exception`）与 `exceptionInfo`，但**异常停住后的步进**（`next`/`stepIn`/`stepOut`）无端到端：客户端在异常停住时点「单步跳过/步出」的路径未验证。
> 范围：`crates/lanc/tests/dap.rs`（+1 端到端；不改产品代码）；提交 `7cc48d8`（基于 `143f07a`）。

## 1. 新增端到端（`dap` 90→**91**）

`dap_exception_next_then_step_out_ends_process`：`unsafe` 空指针解引用（访问冲突 0xC0000005）→
1. `stopped` 第一次机会：`reason=exception`、`异常 0xc0000005`、**不含**「第二次机会」；
2. `next`（`resume` 以 `DBG_EXCEPTION_NOT_HANDLED` 交回程序）→ 未处理 → **第二次机会** `stopped`：`reason=exception`、`异常 0xc0000005`、含「第二次机会」；
3. `stepOut`（顶层 `main` 无 Man 调用者 → 交回/结束）→ `exited exitCode=3221225477`（0xC0000005）。

## 2. 验证（快照 `C:\tmp\man-origin-338` = `143f07a` + 1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码（334 前 `3d63dfd` 的 `dap.rs`）实测 FAILED**：`next 后应第二次机会再停`（旧 stopped 仅 `异常 0xc0000005`，无「第二次机会」，2.15s）→ 新代码 **PASS（3.38s）**。
- 旧代码步进本身不挂死（能到第二次机会停），差异在**第二次机会标注**（334 引入）；本轮**纯补覆盖、无产品代码改动**，不声称新 bug 修复。
- 全量 `cargo test -p lanc --test dap` → **90→91（15.35s）**；`bin` 63/63；fmt/clippy 0；无 `es` 残留与 `man-dap-*` 目录。
- 落盘 `7cc48d8`（`tests/dap.rs` +87；仅 own 1 文件；base=`143f07a`）。

## 3. CI / 发布（02:39 认证查询）

- dev-latest 仍 `18:33:54Z` 一致（5/5+3/3；= 333 `a79991f` release）；336 `16aa6c2` release in_progress；337 `201dd47` release pending。
- **CI 再次命中同一 doctor 竞态**：`50523592396`（`16aa6c2`，336 帮助提交）windows failure 仍为 `doctor_concurrent_runs_use_isolated_temp_dirs`（cli.rs:438；与 336 帮助改动无关）→ 印证 337 `201dd47` 修复的必要性。
- `335` CI `50523395488` success；`fde9464`/`8f8ef0f`/`a570de5` CI success；`201dd47` CI `50524449830` 仍 in_progress；338 `7cc48d8` CI 触发 → **下轮（339）核 `201dd47` CI 绿色与 336/337 release 最终 dev-latest**。
- `docs/l7/acceptance-18.8.md` §0.4 追加「02:39 复核」；§1 结论/开放项不变（338 为测试覆盖）。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 4. 计数 / 主线 / 边界

- **计数**：当前 1497（R40 稳定树门）；317–320 各 `dap` +1、321/322 各 `test_cmd` +1、325 `checks`/`cli` 各 +1、326 `dap` +1、327 `dap` +2、328 `dap` +2、329 `dap` +2、330 `checks` +1、331 `dap` +1、332 `dap` +1、333 `dap` +1、334 `dap` +1、335 `dap` +1、337 `cli` +1、338 `dap` +1 → **下一门预期 1520**（=1497+23；主线新轮另计）；`dap` **91**、`cli` 23、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 收口；`e96c0b6` 回填；当前无新主线轮/无锁。
- 边界：异常停住后 `stepIn` 未单测（与 `next` 共用 NOT_HANDLED/TF 路径；`next` 已端到端）；`stepOut` 返回地址已有用户断点守护仍未加（未复现危害）；多线程/CFI/内联/行表回跳/间接返回行 `stepIn` 等不变；§18.8 开放项不变。
