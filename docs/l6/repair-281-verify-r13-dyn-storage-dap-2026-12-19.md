# 待修专项第 281 轮：核对 R13 修复（`&dyn Trait` 字段/枚举 payload + `Vec<&dyn Trait>` 元素方法）的 DAP 表现（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 281 轮 = 项目 **139/160**（续期窗口 9/30）。
> 待修来源：§3.2 “修复 AI 277 发现（主线 R13 `741970f` 已修 ①②；③为调用语法边界；待修复 AI 核对删除）”；与第 280 轮收口“核对并补 DAP 回归”。
> **范围**：核对/回归 + 清单收口（`crates/lanc/tests/dap.rs` 新增端到端、证据、待修清单+镜像）；**不改编译器/生产代码**。R13 修复在主线 `741970f`（`&dyn Trait` 字段/枚举 payload；`Vec<&dyn Trait>` 元素方法调用不再误报 `E-DOUBLE-DROP`）。

## 1. 核对方式（避免 R14 WIP 干扰）

- 主线 R14 WIP（GAP-03 字段 move：`l-borrow/src/move_check.rs`、`l-mir/lower.rs`、`tests/field_moves.rs` 等）在本轮进行中；
- 为核对 **R13 修复（已在 `origin/main`）**，用 `git archive origin/main` 导出干净快照到 `C:\tmp\man-origin-281` 并 `cargo build -p lanc`（11.1s；源 = `fcb42ce`，含 R13 `741970f`，不含 R14 WIP）；
- 用该 `lanc` 编译探针程序（`C:\tmp\probe281.man`）并跑 DAP 探针；端到端测试放进仓库 `tests/dap.rs`（CI/主线门用当前树构建，R14 WIP 也包含 R13 修复）。

## 2. 实测（origin/main `fcb42ce`，R13 修复后）

探针程序：`trait Op { fn run(&self, x: i64) i64 }` + `impl Op for Add`；`struct Holder { d: &dyn Op, cb: &dyn Fn(i64) -> i64 }`；`enum W { D(&dyn Op), F(&dyn Fn(i64) -> i64), O(Option<&dyn Op>), U }`；`let mut v: Vec<&dyn Op> = vec_new(); vec_push(v, d)`；运行期：`hh.d.run(1)`=4、`W::D.run(2)`=5、`W::F(3)`=10、`Option<&dyn Op>` payload `run(4)`=7、`v[0].run(5)`=8、`cb(6)`=13 → **exit 47**。

- **全部编译/运行通过**（277 轮 ①② 两处缺口已修：`Holder { d: &dyn Op }`、`W::D(&dyn Op)`、`W::O(Option<&dyn Op>)` 可声明；`v[0].run(5)` 不再误报 `E-DOUBLE-DROP`）；
- DAP 实测：
  - `hh` → `Holder { d: &dyn Op { data: 0x…, vtable: 0x… }, cb: &dyn Fn(i64) -> i64 { data: 0x…, vtable: 0x… } }`；`hh.d`/`hh.d.data`/`hh.d.vtable`/`hh.cb`；子 ref `hh→d`（`&dyn Op` 聚合）→ data/vtable、`hh→cb`；
  - `wd` → `W::D(&dyn Op { data: 0x…, vtable: 0x… })`；`wd.0`/`wd.0.data`；子 ref `wd→0` → data/vtable；
  - `wf` → `W::F(&dyn Fn(i64) -> i64 { data: 0x…, vtable: 0x… })`；`wf.0`；
  - `wo` → `W::O(Option<&dyn Op>::Some(&dyn Op { data: 0x…, vtable: 0x… }))`；`wo.0`/`wo.0.0`/`wo.0.0.data`；子 ref `wo→0`；
  - `v` → `Vec<&dyn Op> { ptr: 0x…, len: 1, cap: 4, elems: [&dyn Op { data: 0x…, vtable: 0x… }] }`；`v[0]`/`v[0].data`/`v[0].vtable`；子 ref `v→[0]` → data/vtable；
  - `cb` → `&dyn Fn(i64) -> i64 { data, vtable }`；
  - 局部/结果值：`a`=4、`b`=5、`c`=10、`e`=7、`f`=8、`q`=13；运行期 exit 47。
- 结论：**277 轮 ①② 已由 R13 修复，DAP 侧显示/路径/子 ref 正常**；③（`&dyn Fn` 字段/Vec 元素直接调用 `hh.cb(2)`/`vh[0](2)` → “只能调用函数名”）仍为调用语法边界（先 `let cb = hh.cb` 再调用；`&fn_ptr as &dyn Fn` 仍 `E-UNSUPPORTED` 设计如此）——已在待修保留一句说明，不当作缺陷。

## 3. 回归（dap 49→**50**；bin 单测 62 不变；全仓 1409→**1410** 预期）

- 新端到端 `crates/lanc/tests/dap.rs::dap_dyn_storage_and_vec_methods`：
  - 25 组求值（`a/b/c/e/f/q`、`hh`/`hh.d`/`hh.d.data`/`hh.d.vtable`/`hh.cb`、`wd`/`wd.0`/`wd.0.data`、`wf`/`wf.0`、`wo`/`wo.0`/`wo.0.0`/`wo.0.0.data`、`v`/`v[0]`/`v[0].data`/`v[0].vtable`、`cb`）；
  - Locals 6 项类型 + 子 ref 展开（`hh→d/cb`→data/vtable、`wd→0`→data/vtable、`wo→0`→`&dyn Op`、`v→[0]`→data/vtable）；
  - 运行期 `4+5+10+7+8+13=47`（`Vec<&dyn Trait>` 元素方法调用真实执行）。
- 既有 DAP 49 测试全过 → **50**；`--bin lanc` 62/62；fmt 0；
- clippy：主线 R14 WIP 可能带 lint；本轮改动仅 `tests/dap.rs`（有 `#[allow]`？无——按既有风格；若 clippy 被 WIP 挡住将如实记录）。

## 4. 待修清单收口

- 删除 `- [x] **修复 AI 277 发现…**`（主线已标 `[x]` 并注“待修复 AI 核对删除”；本轮核对通过：①② 已修并有 DAP 回归；③ 调用语法边界在 DAP 条保留一句）；
- DAP 条：`dap` 49→**50**；已补段落加 281；payload 边界更正为“只剩不可命名的闭包值（`&dyn Trait` 字段/payload 已由 R13 修复并核对）”；`&dyn Trait` 字段/payload 不再列“仍没做/交主线”；
- 轮次：第 281 轮 = 项目 **139/160**（续期窗口 9/30）；待修专项 ⑳；最近更新 18。

## 5. 验证 / 提交 / 协作纪律

- 改动文件：`crates/lanc/tests/dap.rs`（+1 端到端）、本证据、待修清单+镜像；**未碰**主线 R14 WIP（`l-borrow`/`l-mir`/`field_moves.rs`/`AGENTS.md`/`workspace` 等）与生产代码；
- 用干净快照 `C:\tmp\man-origin-281` 核对 R13 修复（不把 R14 WIP 当基线）；仓库内 `cargo test -p lanc --test dap` 50/50（当前树含 R14 WIP 也可过）；
- 未并发跑全量 `scripts\check.cmd`（协作规则；主线门运行中）；无长驻进程/孤儿（QEMU/checks 为主线门进程，未触碰）；
- 提交/CI：见收口报告（`7f62954` 之后新提交）；**Gate-L 未过、无发布**。

## 6. 仍待修（下一轮起，待修清单 §3.2）

- DAP：CFI/多帧回溯、运行中 `pause`、跨平台/裸机、词法块结束隐藏；payload 不可表示（仅不可命名的闭包值）；已知调试信息限制（第 273 轮行表回跳，LLVM 常量物化）；`jmp` 链/优化尾调不识别；
- 明确不做（观察用求值边界）：`*p.f()`/函数调用求值；`&dyn Fn` 字段/Vec 元素直接调用（调用语法边界：先拷贝到局部）；
- 发布/打包（交主线/后续）：Windows full 进 release.yml + `dist/package-full.ps1`；Inno/deb 默认 full（D53）或 waiver；full `--version` 带 commit；`SHA256SUMS` 覆盖 full/deb/Inno；
- §18.8 剩余：干净 Windows VM、Debian/Ubuntu `dpkg -i`、rpm、Windows arm64、网络隔离、Android（可选）、target 包 §18.4b、干净 Linux full 端到端；
- `lanc test`：`String`/聚合断言设计门（OQ-22）；断言宏/参数化/跨文件 fixture（非 v1/设计门）；
- 性能 GAP-13、签名（D48 1.0 不做）；Vec/String/str 小缺口；
- 主线 GL-11a §6.2/GL-11b、P0 GAP-03/07/25、§18.4b 交叉 target 包。
