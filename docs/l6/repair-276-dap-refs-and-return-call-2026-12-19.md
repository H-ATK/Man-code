# 待修专项第 276 轮：`&closure`/`&&dyn` 引用验证 + `next` 在 return/行内多调用语义回归（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 276 轮 = 项目 **134/160**（续期窗口 4/30）。
> 待修来源：§3.2 DAP 条“`&closure`/`&&dyn Fn` 等局部未写入 DWARF 变量（待查）”“`*const &dyn` 同族指针未单独测”“`next` 不越过尾调用/`jmp` 链；行内多调用逐个停在该行”。
> **范围**：本轮**无生产代码改动**（`dap.rs`/`emit.rs` 未改）；核对第 275 轮遗留边界并补充回归测试 + 修正待修表述（此前两条表述不准确）。不碰主线 R10 WIP（`l-hir/resolve.rs`、`docs` 等）。

## 1. `&closure` / `&&dyn Fn` / `*const &dyn`（第 275 轮“未入 DWARF”结论更正）

**实测**：第 275 轮探测里 `let rg = &g; let _ = &rg` 后 `rg` 不在 DWARF —— **不是类型发射缺陷**：`let _ = &rg` 不构成真实使用，MIR 不产生对 `rg` 的赋值/读取（`first_assign_line` 无赋值 → 按死变量省略，与普通未用变量一致）。

**实际使用**（`let x = *rg` / `let h2 = *rgh` / `let h3 = *ph`）后全部进入 DWARF 并可调试：

| 变量 | DWARF/DAP 类型 | DAP 结果 |
|---|---|---|
| `rg = &g` | `closure fn(i64) -> i64 *` | `0x…` 地址；`*rg` = `closure fn(i64) -> i64 { code: 0x…, env: (i64) { 0: 7 } }`；`rg.code`/`rg.env` 自动解一层可读 |
| `rgh = &h`（`&&dyn Fn`） | `&dyn Fn(i64) -> i64 *` | `0x…`；`*rgh` = `&dyn Fn(i64) -> i64 { data: 0x…, vtable: 0x… }`；`rgh.data` 可读 |
| `ph: *const &dyn Fn(i64) -> i64` | `&dyn Fn(i64) -> i64 *` | `0x…`；`*ph` 胖指针摘要；`ph.data`/`(*ph).data` 可读 |
| `x = *rg` / `h2 = *rgh` / `h3 = *ph` | `closure fn(i64) -> i64` / `&dyn Fn(i64) -> i64` | 闭包/胖指针摘要 |

→ 待修“&closure/&&dyn 局部未入 DWARF、*const &dyn 未测”已更正为：**已验证**（需实际使用；死变量省略属正常）。

## 2. `next` 在 `return` 行 / 行内多调用 / 尾调（语义回归）

程序：`fn inc(x) { let y = x+1i64; return y }`、`fn wrap(x) { return inc(x) }`、`main { let x = inc(1i64)+inc(2i64); let a = wrap(5i64); let b = x+a; return b }`；bp 行 7（`return y`）与行 13（`let x = …`）。实测序列（`next` 逐次）：

| 起点 | `next` 落点 | 说明 |
|---|---|---|
| 13（`let x = inc(1)+inc(2)`） | 7（breakpoint） | 越过 `inc(1)` 时进入 inc 命中 bp |
| 7（`return y` in inc） | 13（step） | **return 后停在调用者的调用行**（返回地址行） |
| 13 | 7（breakpoint） | 越过 `inc(2)` 命中 bp |
| 7 | 13（step） | return → 调用者调用行 |
| 13 | **14**（step） | 同一行两个调用全部完成 → 一次 `next` 直接到下一行（**不逐个停在该行**——更正第 273 轮表述） |
| 14（`let a = wrap(5)`） | 7（breakpoint） | wrap→inc 命中 bp |
| 7 | **10**（step） | inc return → `wrap` 的调用行（`return inc(x)`） |
| 10（`return inc(x)`） | **14**（step） | wrap return → `main` 的调用行 |
| 14 | **15**（step） | 调用者下一行（`let b = x+a`）；evaluate `x`=5、`a`=6 |

- **尾调用**：`-g`（-O0）下 `return f(x)` 生成 `call`+`ret`（反汇编确认 `wrap`: `callq l.id; …; retq`），**没有尾调 `jmp`**；`next` 走 `call` 越过 + `ret` 返回，行为如上表。
- **边界**：`jmp` 链/优化构建的尾调不识别（DAP 只用 `-g` -O0）；`next` 在 `return` 行停在调用者**调用行**（不是调用者下一行；再 `next` 才到下一行）——按此语义写进待修/测试，不做额外“回跳补偿”。

## 3. 回归（dap 45→**47**；bin 单测 61 不变；全仓 1394→**1396** 预期）

- 新端到端 `crates/lanc/tests/dap.rs::dap_closure_refs_and_dyn_ptr`：`&closure`/`&&dyn Fn`/`*const &dyn` 三类引用 + `*rg`/`rg.code`/`rg.env`/`*rgh`/`rgh.data`/`*ph`/`ph.data`/`(*ph).data`/`x`/`h2`/`h3`（15 组求值）+ Locals 6 项类型 + 运行期 exit 62；
- 新端到端 `dap_next_at_return_and_multicall`：上表 9 次 `next` 的 (行, reason) 序列 + 调用内参数 `x`=1、main 处 `x`=5/`a`=6 + 运行期 exit 11；
- `cargo test -p lanc --test dap` **47/47**；`--bin lanc` 61/61；`fmt --check` 0；`cargo clippy -p lanc --all-targets -- -D warnings` 0。

## 4. 验证 / 提交 / 协作纪律

- 改动文件：`crates/lanc/tests/dap.rs`、本证据、待修清单+镜像（**无生产代码改动**）；未碰主线 R10 WIP；
- 未并发跑全量 `scripts\check.cmd`（协作规则；CI 全量覆盖）；
- 提交/CI：见收口报告（`060b2d6` 之后新提交）。

## 5. 仍待修（下一轮起，待修清单 §3.2）

- DAP：CFI/多帧回溯、运行中 `pause`、跨平台/裸机、词法块结束隐藏；`*p.f()`/函数调用（观察用不执行）；`&dyn Trait` 具体 trait 名（需 HIR 提供）；payload 不可表示（罕见）；已知调试信息限制（第 273 轮行表回跳，LLVM 常量物化）；`jmp` 链/优化尾调不识别（`-g` -O0 不触发）；
- `lanc test`：`String`/聚合断言设计门（OQ-22）；断言宏/参数化/跨文件 fixture（非 v1/设计门）；
- rpm、CI arm64/Linux 全量、§18.8、UEFI、性能 GAP-13、签名（D48 1.0 不做）；Vec/String/str 小缺口；
- 主线 GL-11a §6.2/GL-11b、P0 GAP-03/07/25。
- **Gate-L 未过、无发布**。
