# 待修专项第 282 轮：核对 R14 GAP-03 字段级/部分 move 的 DAP 表现 + move 状态边界（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 282 轮 = 项目 **140/160**（续期窗口 10/30）。
> 待修来源：第 281 轮收口“核对 R14 GAP-03 字段/部分 move 的 DAP 表现”；待修“DAP 剩余边界”。
> **范围**：核对/回归 + 边界文档（`tests/dap.rs` 新增端到端、证据、待修清单+镜像）；**不改编译器/生产代码**。R14 修复 = 主线 `8555a55`（P0 GAP-03 第一刀：字段级/部分 move；`l-mir` 剩余 Drop + `l-borrow` 路径感知）。

## 1. 核对方式

- 快照：`git archive HEAD` → `C:\tmp\man-origin-282`（当时 HEAD=`ddd33e7`，含 R14 `8555a55` 与收口；不含 R15 WIP）并 `cargo build -p lanc`（8.56s）；
- 探针 `C:\tmp\probe282.man`：
  - `struct Holder { s: String, n: i64 }`：`let h = Holder(string_from("hi"), 7i64); let s = h.s; let n = h.n`（部分 move + Copy 字段读）；
  - `struct Pair { x: i64, y: String }`：`let p = Pair(3i64, string_from("yo")); let q = p.x; let t = p.y`；
  - `struct Outer { inner: Holder, z: i64 }`：`let o = Outer(Holder(string_from("ab"), 5i64), 9i64); let s2 = o.inner.s; let n2 = o.inner.n; let z = o.z`（嵌套部分 move）；
  - 运行期 `2+7+3+2+2+5+9 = 30` → **exit 30**。

## 2. 实测（DAP）

bp 在 `return r` 行；`evaluate`/Locals/子 ref：

| 表达式 | 结果 | 类型 |
|---|---|---|
| `h` | `Holder { s: "hi", n: 7 }` | `Holder` |
| `h.s` / `s` | `"hi"` / `"hi"` | `String` |
| `h.n` / `n` | `7` / `7` | `i64` |
| `p` | `Pair { x: 3, y: "yo" }` | `Pair` |
| `p.x` / `q` | `3` / `3` | `i64` |
| `p.y` / `t` | `"yo"` / `"yo"` | `String` |
| `o` | `Outer { inner: Holder { s: "ab", n: 5 }, z: 9 }` | `Outer` |
| `o.inner` / `o.inner.s` / `o.inner.n` / `z` | `Holder { s: "ab", n: 5 }` / `"ab"` / `5` / `9` | `Holder`/`String`/`i64`/`i64` |
| `s2` / `n2` / `r` | `"ab"` / `5` / `30` | `String`/`i64`/`i64` |

- Locals：`h`/`p`/`o` 带子 ref；展开 `h→s="hi",n=7`、`p→x=3,y="yo"`、`o→inner=Holder { s: "ab", n: 5 }`；运行期 exit 30（剩余字段/嵌套部分 move 后运行正确）。
- **边界（如实）**：**DAP 不跟踪 move/部分 move 状态**——已移走字段仍按内存显示（与目标同值：`h.s` 与 `s` 均 `"hi"`；`h` 仍显示 `s: "hi"`），**不伪造 `<moved>`/清空**；属于“观察用内存视图”的诚实边界（DWARF 无 move 状态；清空/隐藏会伪造）。使用已移走字段由**编译期**拒绝（见 §3）。

## 3. 编译器侧边界实测（R14 快照；与 R14 `field_moves.rs` 一致）

| 片段 | 结果 |
|---|---|
| `let s = h.s; let t = h.s`（二次用已移走字段） | ❌ `E-USE-AFTER-MOVE`：`h` 已 move/drop，不能再用 |
| `let s = h.s; let h2 = h`（部分 move 后整体 move） | ❌ `E-USE-AFTER-MOVE` |
| `let s = h.s; drop(h.s)` | ❌ `E-DROP-REF`：`drop(v)` 实参必须是直接局部变量 |
| `let s = h.s; ...; h.s = string_from("ok")`（重初始化） | ✅ 通过（`h.s` 重初始化可用） |
| `let s = h.s; let n = h.n`（剩余字段读） | ✅ 通过 |

→ 运行期正确性/拒绝由 R14 的 `field_moves.rs`（3 项/7 边界）覆盖；本轮补 DAP 显示层回归。

## 4. 回归（dap 50→**51**；bin 单测 62 不变；全仓 1413→**1414** 预期）

- 新端到端 `crates/lanc/tests/dap.rs::dap_field_partial_move_display`：
  - 18 组 `evaluate`（h/h.s/h.n/s/n/p/p.x/p.y/q/t/o/o.inner/o.inner.s/o.inner.n/z/s2/n2/r）+ Locals 7 项类型 + 子 ref 展开（h/p/o）+ 运行期 `2+7+3+2+2+5+9=30`；
  - 测试注释记录边界：DAP 不伪造 `<moved>`；编译器侧 `E-USE-AFTER-MOVE`/`E-DROP-REF`/重初始化语义（本轮实测）。
- 既有 DAP 50 测试全过 → **51**；`--bin lanc` 62/62；fmt 0；
- 未并发跑全量 `scripts\check.cmd`（协作规则；R15 门由主线跑）。

## 5. 待修清单更新

- DAP 条：`dap` 50→**51**；已补段落加 282；新增边界“**move 状态边界**：DAP 不跟踪 move/部分 move（移走字段按内存显示、不伪造 `<moved>`/清空；编译期 `E-USE-AFTER-MOVE`/`E-DROP-REF` 拒绝；R14 `field_moves.rs` 覆盖运行期/MIR）”；
- 轮次：第 282 轮 = 项目 **140/160**（续期窗口 10/30）；待修专项 ㉑；最近更新 19。

## 6. 验证 / 提交 / 协作纪律

- 改动文件：`crates/lanc/tests/dap.rs`（+1 端到端）、本证据、待修清单+镜像；**未碰**生产代码/主线 R14 收口文件/R15 WIP；
- 核对基线用干净快照（`git archive HEAD` @ `ddd33e7`）；仓库内 `cargo test -p lanc --test dap` 51/51；
- 无锁时写待修（写前抢锁）；只 `git add` 自己文件；无长驻进程/孤儿；
- 提交/CI：见收口报告（`08c5659` 之后新提交）；**Gate-L 未过、无发布**。

## 7. 仍待修（下一轮起，待修清单 §3.2）

- DAP：CFI/多帧回溯、运行中 `pause`、跨平台/裸机、词法块结束隐藏；payload 不可表示（仅不可命名的闭包值）；move 状态不显示（观察用边界，不伪造）；已知调试信息限制（第 273 轮行表回跳，LLVM 常量物化）；`jmp` 链/优化尾调不识别；
- 明确不做（观察用求值边界）：`*p.f()`/函数调用求值；`&dyn Fn` 字段/Vec 元素直接调用（先 `let cb = hh.cb`）；
- 发布/打包（交主线/后续）：Windows full 进 `release.yml` + `dist/package-full.ps1`；Inno/deb 默认 full（D53）或 waiver；full `--version` 带 commit；`SHA256SUMS` 覆盖 full/deb/Inno；
- §18.8 剩余：干净 Windows VM、Debian/Ubuntu `dpkg -i`、rpm、Windows arm64、网络隔离、Android（可选）、target 包 §18.4b、干净 Linux full 端到端；
- `lanc test`：`String`/聚合断言设计门（OQ-22）；断言宏/参数化/跨文件 fixture（非 v1/设计门）；
- 性能 GAP-13、签名（D48 1.0 不做）；Vec/String/str 小缺口；
- 主线 GL-11a §6.2/GL-11b、P0 GAP-03（R15 第二刀）/07/25、§18.4b 交叉 target 包。
