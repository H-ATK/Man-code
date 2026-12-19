# 待修专项第 327 轮：DAP 步进边角端到端 2 条——`next` 同行多调用/间接调用 + `stepOut` 穿间接调用链（`dap` 79→81）（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 327 轮 = 项目 **185/200**（窗口 28/40）。
> 来源：待修 §3.2「`lanc dap` 当前剩余边界」——步进边角补覆盖：① `next` 的 273 同返回行继续单步逻辑在**同一行多个调用**下（`inc(1) + dbl(2)`）从未端到端；② `call_return` 对**间接调用**（`f(10i64)` 经 fn 指针）的越过调用未与 DAP 端到端；③ `stepOut` 的 PE 展开对**经 fn 指针的调用链**（main→apply→`f(x)`）未验证。
> 范围：`crates/lanc/tests/dap.rs`（+2 测试；不改产品代码）；提交 `c366899`（基于 `9d89d99`）。

## 1. 新增端到端（`dap` 79→**81**）

**① `dap_next_over_same_line_calls_and_indirect_call`**：`let a = inc(1i64) + dbl(2i64)`（同行两调用）→ `let b = a & 255i64` → `let f: fn(i64) -> i64 = inc` → `let c = f(10i64)`（fn 指针间接调用）→ `let d = (b + c) & 255i64`；bp 在首行；
- 连续 4 次 `next`：l1→l2→l3→l4→l5，每步 `reason=step`、`stackTrace` **1 帧 main**（不进入 callee）；`continue` → `exitCode = (6 + 11) & 255 = 17`。
- 覆盖：同行返回地址（`temp_break` 命中后同源码行继续单步 → 第二个 `call` 再设临时断点）、`call_return` 的 `FF /2` 间接调用识别。

**② `dap_step_out_through_indirect_call_chain`**：`main` → `apply(inc, 41)` → `let r = f(x)`（间接调用）；bp 在 `inc` 首行；
- 断点处 `stackTrace` **3 帧**（inc←apply←main）→ `stepOut` → 回 apply 的 `let r = f(x)`（2 帧）→ 再 `stepOut` → 回 main 的 `let a = apply(inc, 41i64)`（1 帧 main）→ `continue` → `exitCode = 42`。
- 覆盖：PE `.pdata` 展开求调用者返回地址对**间接调用帧**同样成立；连续两次 stepOut 的临时断点/栈帧切换。

## 2. 结果（诚实口径）

- **两条在旧代码（当前 HEAD 产品代码）上均通过**：`dap_next_over_same_line_calls_and_indirect_call` 1.56s、`dap_step_out_through_indirect_call_chain` 0.68s → **本轮纯补覆盖、无产品代码改动，不声称「旧代码 FAILED」**（与 322 同类）。
- 验证（快照 `C:\tmp\man-origin-327` = `9d89d99` + 1 文件）：全量 `dap` **79→81（10.29s）**；`bin` 63/63；fmt/clippy 0；无 `nc`/`soi` 残留进程与 `man-dap-*` 目录。
- 落盘 `c366899`（`tests/dap.rs` +253；仅 own 1 文件；base=`9d89d99`）。

## 3. CI / 发布（01:58 认证查询）

- **dev-latest 一致**（updated `17:56:39Z`）：`SHA256SUMS` 5/5 **OK**、`SHA256SUMS-linux` 3/3 **OK**；= **324 `b2571cd` release success**（deb 172,603,332 B @17:51:50Z；linux sums @17:51:53Z；windows full 153,196,695 B @17:56:35Z；`SHA256SUMS` @17:56:39Z）。
- 325 `faf98f7` release cancelled（并发）；326 `3c63efe` release `50520010440` in_progress；`675df38`/`92d1542`/`faf98f7`/`3c63efe`/`66a4126`/`9d89d99` CI 仍在 windows runner 排队；327 `c366899` CI 触发 → 下轮（328）核 326 release 最终 dev-latest。
- `docs/l7/acceptance-18.8.md` §0.4 追加「01:58 最终核对」；§1 结论/开放项不变（326/327 为 DAP 支线修复/覆盖）。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 4. 计数 / 主线 / 边界

- **计数**：当前 1497（R40 稳定树门）；317–320 各 `dap` +1、321/322 各 `test_cmd` +1、325 `checks`/`cli` 各 +1、326 `dap` +1、327 `dap` +2 → **下一门预期 1508**（=1497+11；主线新轮另计）；`dap` **81**、`cli` 22、`test_cmd` 24、`checks` 364/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 收口；`e96c0b6` 回填；当前无新主线轮/无锁。
- 边界：`stepOut` 返回地址已有用户断点时的 `!breakpoints.contains_key(&ret)` 守护仍未加（现有代码生成下返回地址映射调用行，未复现危害）；多线程/CFI/内联/行表回跳/间接返回行 `stepIn`、`pause` 长调用竞态等不变；§18.8 开放项不变。
