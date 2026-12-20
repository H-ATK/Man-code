# 待修专项第 344 轮：`stepIn` 在间接调用返回行端到端（补 307/304 边界；`dap` 94→95）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 344 轮 = 项目 **202/240**（窗口 3/40）。
> 来源：待修 §3.2「`lanc dap` 当前剩余边界」明确列「`stepIn` 在间接返回行未单独测」（304 已测 `let y = cb(x)` 间接调用；307 已测直接 `return g()` 返回行）——本轮补齐。
> 范围：`crates/lanc/tests/dap.rs`（+1 端到端；不改产品代码）；提交 `98bee1c`（基于 `e1890e1`）。

## 1. 新增端到端（`dap` 94→**95**）

`dap_step_in_on_indirect_return_line_enters_callee`：
- 程序：`fn double(x) i64 { return x * 2i64 }`；`fn apply(cb: fn(i64) -> i64, x: i64) i64 { return cb(x) }`；`main`：`let f = double; return apply(f, 10i64)`；
- bp 在 `apply` 的 `return cb(x)` 行 → 停 `reason=breakpoint`（2 帧：`l.apply`←`l.main`）；
- `stepIn` → 进入间接调用目标 `double`：`reason=step`，**3 帧** `l.double`（停在 `fn double` 入口行，328 同语义）←`l.apply`←`l.main`；
- `continue` → `exited exitCode=20`（double(10)）。
- 实测当前代码 **PASS（0.88s）** → 本轮**纯补覆盖、无产品代码改动、不声称 FAILED**；补齐「间接返回行 `stepIn`」边界（直接返回行 307、间接调用点 304 已测）。

## 2. 验证（快照 `C:\tmp\man-origin-344` = `e1890e1` + 1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 全量 `cargo test -p lanc --test dap` → **94→95（20.56s）**；`bin` 63/63；fmt/clippy 0；无 `ir` 残留与 `man-dap-*` 目录。
- 落盘 `98bee1c`（`tests/dap.rs` +125；仅 own 1 文件；base=`e1890e1`）。

## 3. 主线 / CI / 发布（08:37 认证查询）

- 主线：无新提交（R1/40 已落 `f65c10a`+`1b6694b`；R1 官方门 1523）；**无锁**（mainline 未持锁，R2 尚未开始/未提交）。
- CI：343 `dcf800f` CI `50560027776` in_progress、release `50560027780` pending；`67119c9` CI `50560081147` in_progress；`e1890e1` CI `50560113732` in_progress；`1b6694b` CI/release in_progress（windows runner 慢）→ 下轮核。
- **dev-latest 仍 `00:31:45Z` 一致（5/5+3/3）= 342 release**（linux 00:26:36；windows 00:31:41）。
- `docs/l7/acceptance-18.8.md` §0.4 追加「08:37 复核」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 4. 计数 / 边界 / 下一步

- **计数**：**当前 1523**（主线 R1 官方门）；R1 门后 +343 `dap` 1 + 344 `dap` 1 → **下一门预期 1525**（=1523+2；主线新轮另计）；`dap` **95**、`cli` 23、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2。
- 边界：`stepOut` 返回地址已有用户断点守护仍未加（未复现危害）；`stepIn` 进入外部/运行时函数仍停 `0x...` 原始地址；多线程/CFI/内联/行表回跳等长期边界；§18.8 外部开放项不变。
- 下一步（345）：核 343/344 CI·release 与 dev-latest；待修回填 345（=203/240、窗口 4/40、最近更新 82）；继续待修（DAP 剩余/`lanc test`/文档/CLI/验收/清单清理）；观察主线 R2 动向。
