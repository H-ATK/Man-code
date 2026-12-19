# 待修专项第 305 轮：`next` 在 `return g()`（调用在返回行）——顶层 main 不再假停 CRT、非 main 回调用者（2026-12-19）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339）。
> 轮次：第 305 轮 = 项目 **163/200**（窗口 6/40）。
> 来源：待修 §3.2 `lanc dap` 边界——`next` 越过调用后的返回落点（`return g()` 这类「调用在返回行」此前无端到端；探针发现顶层 main 会停在 CRT 原始地址）。
> 范围：`crates/lanc/src/dap.rs`（`on_single_step` 的非 Man 返回处理 + 文档头）、`crates/lanc/tests/dap.rs`（+2 端到端）；提交 `c5684d4`（基于 `7471eab`；R32 GAP-25 WIP 未触碰）。

## 1. 问题（修复前实测探针）

程序：`fn g() i64 { return 7 }` / `fn main() i64 { let a = 1i64; return g() }`；断点在 `return g()`（line 11）。
- 修复前发 `next` 后：
  - 停在 `reason=step`、`line=11`（同一行），`stackTrace` 帧名为 **`0x7ff78e101354`**（CRT/非 Man 原始地址）、`line=11`；
  - 目标实际停在 CRT 返回点（未退出）；不 `continue` 就等不到 `exited`（新测试在未修代码上因等 `exited` 超时 FAILED，21.74s）。
- 根因：`next` 越过 `g` 后在 `ret` 处被临时断点命中；因返回地址仍映射到同一行（`from_line == line`），临时断点分支继续 TF；单步执行 `ret` 后 RIP 进入 CRT（`function_at` 返回 `None`），`on_single_step` 以 `new_fn != from_fn` 判停 → 在 CRT 地址上以 `0x...` 假停并报旧行号。

## 2. 修复（`dap.rs::on_single_step`）

- `let step = *self.step.as_ref().unwrap();`（`StepState` 为 Copy，避免借用冲突）；
- 在停在 Man 帧判断前加：
  ```rust
  if !step.step_in && new_fn.is_none() {
      self.set_tf(tid, false)?;
      self.step = None;
      self.continue_event(DBG_CONTINUE)?;
      return Ok(None);
  }
  ```
  即：**`next` 一旦「返回」到非 Man 区（顶层 main → CRT）就不再停**，关 TF/清 StepState 后继续跑到退出（与 293 顶层 `stepOut` 一致）。`stepIn` 进入外部/运行时函数仍按原样停（边界，保留）；非 main 调用者的 `next` 返回落在 Man 调用者帧内（`new_fn = Some(main)`）→ 仍正常停（不触发该分支）。
- 模块文档头补 305。

## 3. 新增端到端（`crates/lanc/tests/dap.rs`，`dap` 69→**71**）

1. **`dap_next_at_return_with_call_returns_to_caller`**：`g`/`outer`（`return g()`）/`main`（`let r = outer()`）；断点 `outer` 的 `return g()` → `next` → `reason=step`、回到 main 调用行附近、`stackTrace` **1 帧 main** → `continue` → `exited` `exitCode=8`（7+1）。
2. **`dap_next_at_return_in_main_runs_to_exit`**：`g`/`main`（`return g()`）；断点 `return g()` → `next` → 读到 `exited` 为止**不得出现 `stopped`**（不再假停 CRT）→ `exitCode=7`。

**验证**（快照 `C:\tmp\man-origin-305` = `7471eab` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）：
- **修复前**（touch 强制重建）：`dap_next_at_return_in_main_runs_to_exit` **FAILED（21.74s）**——停在 CRT 后等不到 `exited`（探针实录 frame `0x7ff78e101354`、line 11）；
- **修复后**：新测试 2/2 通过；全量 `dap` **71 passed / 0 failed（10.39s）**；`cargo fmt --all --check` 0；`cargo clippy -p lanc --tests -- -D warnings` 0。
- 落盘 `c5684d4`（`dap.rs` +16/−?、`tests/dap.rs` +212；+227/−1）；提交前两文件在 repo clean；base=HEAD=`7471eab`；只 `git add` 自己的 2 文件；R32 的 GAP-25 WIP 未触碰。

## 4. 计数 / CI / 发布

- **计数**：`dap` 69→**71**；`cli` 15、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2；下一门预期 **1478**（1467 + 299 dap 1 + 300 cli 4 + 302 dap 2 + 303 dap 1 + 304 dap 1 + 305 dap 2；301 不增）。
- **CI/发布（22:11）**：303 `27dd2f1` release `50496300434` **in_progress**，dev-latest 处于发布中间态（linux/`SHA256SUMS-linux` 14:09:19 已更新；windows/`SHA256SUMS` 仍 14:02:35；预期，等 release 完成再核对）；301/302/304 release **cancelled**（被后续发布取代，改动已含后续构建）；`ee709f46`/`606a862`/`f7f5034` CI success；`7471eab`/`f91a1f2`/`c0ab0e6`/`27dd2f1` CI 仍排队/进行中（windows runner 积压）；305 `c5684d4` CI queued / release pending。下轮按最终 run 核对 dev-latest 5/5、3/3。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 边界 / 仍未做

- `stepIn` 进入外部/运行时函数（非 Man 区）仍按原样停在 `0x...` 原始地址（既有边界；本轮只处理 `next` 返回非 Man 区）。
- `next` 在**间接调用**返回行（`return f()` fn 指针/`dyn`/闭包）：`call_return` 支持间接 call，`next` 越过；返回落点为 Man 调用者/CRT 时走同一逻辑（未单独测试该组合）。
- 其余 DAP 边界不变：`stepIn` 进入长调用期间 `pause` 竞态、`disconnect(false)` 运行中/源码启动保留 `lanc-dap` 目录、多线程目标暂不可测（无线程原语）、`pending_reinsert` 竞态、CFI/内联帧、跨平台/裸机、行表回跳、`jmp`/尾调、词法块启发式、`evaluate` 调用限制、CRT 帧。
