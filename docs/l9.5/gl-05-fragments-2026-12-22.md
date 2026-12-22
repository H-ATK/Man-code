# GL-05 教程代码块清点 + 顶层片段逐例检查（模板口径）— 2026-12-22

> 角色：并行 AI-1 `docs-delivery`（task-11/13，六/七期）｜**状态：🟡 清点/不变量 PASS；33 片段按模板逐例 `--check`：22 自包含通过 + 1 上下文模板通过 + 1 反例通过 + 9 非代码；0 失败；发现 F9/F10 已修教程**；**GL-05 未关闭**。
> 证据：`gl-05-fragments-2026-12-22.{json,md}`（清点/不变量）、`gl-05-fragments-check-2026-12-22.json`（逐例结果）、`docs/manual/fragments-templates.json`（模板/分类清单）。
> 脚本：`scripts/manual-fragments-check.ps1`（清点+不变量）、`scripts/manual-fragments-verify.ps1`（模板补全后逐例 `--check`）、`scripts/manual-tutorial-check.ps1`（19 完整 `fn main` 块）、`scripts/manual-qemu-verify.ps1`（QEMU 8/8）。
> 关联：`docs/manual/00-零基础教程.md`、`docs/l9.5/gl-05-qemu-verify-2026-12-22.md`、`docs/l9.5/parallel-docs-requests-2026-12-22.md` R-05。

## 0. 结论（七期，模板口径）

- **口径（Lead 2026-12-22）**：自包含片段应可 `--check`；缺上下文的片段标“需上下文/模板”，不冒充逐例验证；结果分**已验 / 未验 / 需上下文（模板） / 非代码**。
- 教程 00 章 **66 个围栏代码块**（132 fence 标记，偶数）：**19 完整 `fn main`**（`manual-tutorial-check` 19/19）、**2 entry/QEMU**（`manual-qemu-verify` 8/8 另证）、**7 命令**、**5 规划/标记（⬜/❌）**、**33 片段**。
- **33 片段逐例**（`manual-fragments-verify.ps1` + `fragments-templates.json`；模板只在 `%TEMP%` 补 `#[panic_handler]`/`fn main` 或上下文，**不改片段正文**）：
  - **已验（自包含/模板包装）22**：13 语句片段（wrap-main）+ 8 顶层声明/函数片段（top-level）+ 1 panic-only；
  - **已验（模板/需上下文）1**：#64（`a`/`b` 来自前一段 #63；按 `a=3,b=2` 上下文模板验；**不算自包含**）；
  - **已验（反例）1**：#12 `let x: i64 = "不是数字"` → 预期 `E-TYPE-MISMATCH`（通过）；
  - **非代码/输出 9**（流程图/编译管线图/预期输出/诊断输出/关键字清单/签名清单；不适用 `--check`）；
  - **未验/失败 0**。
- **片段检查发现 2 个文档/边界问题（均已修教程；不改核心）**：
  - **F9（文档/类型）**：§6.5 `Result<i64,i64>` 示例 `Result::Err(1)` 中整数未后缀→默认 i32 → `E-TYPE-MISMATCH`；已改 **`Result::Err(1i64)`** 并加说明（payload 整数需后缀/可推断类型）；改后 `--check` 通过（#42）。**GAP-33 注“F9 教程已修”**。
  - **F10（语言边界/文档）**：§10.1 旧文称“当前 `mod` 只支持 inline”，实际 **`mod` 整体未实现**（07 章 §3.2/OQ-25；`lanc --check` 报 `E-PARSE-ITEM`）；已把该片段标 ⬜ 规划、改说明为“inline/`mod foo;` 均被拒，等主线实现”（与 07 章一致）；该块转为 planned（片段数 34→33，planned 4→5）。**F10 已由 Lead 纳入 GAP-33（`4ae932a4`；22 L74；→GL-04f）**。
- **未验/需上下文**：当前无“需上下文但未做模板”的片段（仅 #64 用文档化上下文模板）；9 非代码块不适用；**不把清点/模板通过当“运行时验证”**（仅 `--check`；运行时/QEMU 另证）。

## 1. 清点/不变量（`manual-fragments-check.ps1`）

| 分类 | 数量 | 说明 |
|---|---:|---|
| `complete-main` | 19 | `fn main` 完整块；`manual-tutorial-check.ps1` 19/19（证据 `gl-05-tutorial-blocks-2026-12-22.json`） |
| `entry-qemu` | 2 | `#[entry]` 裸机块；QEMU 8/8 另证 |
| `command` | 7 | shell/QEMU 命令块（`#` 为 shell 注释，合法） |
| `planned-fragment` | 5 | 标 ⬜/❌ 的规划块（含 F10 修正后的 `mod` 块）；不计为可运行 |
| `fragment-fn` | 8 | 顶层函数/结构体等片段（逐例见 §2） |
| `fragment-other` | 25 | 语句/输出/说明性片段（逐例见 §2） |
| **合计** | **66** | fence 132（偶数） |

**不变量 6/6 OK**：fence 配对；complete-main=19=tutorial JSON 19/19 且全过；无旧 `print "..."`；非命令块无 `#` 注释；无 planned-main 误计。

## 2. 逐例结果（`gl-05-fragments-check-2026-12-22.json`，`git_head=3879f705`）

| 类别 | 数量 | 片段（#index，模板） |
|---|---:|---|
| 已验（自包含） | 22 | wrap-main 13：#1、#14、#16、#20、#22、#28、#29、#30、#31、#32、#33、#51、#63；top-level 8：#21、#35、#36、#41、#42、#52、#53、#56；panic-only 1：#37 |
| 已验（模板/需上下文） | 1 | #64（context：`a=3,b=2`，来自 #63） |
| 已验（反例） | 1 | #12（期望 `E-TYPE-MISMATCH`） |
| 非代码/输出 | 9 | #2、#6、#10、#13、#23、#25、#27、#65、#66 |
| 未验/失败 | 0 | — |
| **合计** | **33** | 与清点片段数一致（33） |

- 模板：`wrap-main`（panic_handler + `fn main` 包语句）、`top-level`（panic_handler + 顶层声明 + `main`）、`panic-only`（仅补 `main`）、`context`（wrap-main + 文档化上下文）、`non-code`（跳过）、`negative`（期望错误码）。**模板不修改片段正文**；唯一正文修改是 F9（`1→1i64`）与 F10（`mod` 块标 ⬜ + 说明，与 07 章一致）。
- 通过但带 warning（不算失败）：#20 `z` 未读、#51 `y` 未读（`W-UNUSED-VARIABLE`）；如实记录。
- 未做：运行时/`--run`（片段不可执行；QEMU 示例另证）；QEMU 中断/驱动/整程序见 `gl-05-qemu-verify-2026-12-22.md`；干净 Windows VM/Linux/真机仍 ENV_BLOCKED。

## 3. 复现

```powershell
# 清点+不变量
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-fragments-check.ps1 -JsonOut docs\l9.5\gl-05-fragments-2026-12-22.json
# 逐例（模板；需已构建 lanc）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-fragments-verify.ps1 -OutJson docs\l9.5\gl-05-fragments-check-2026-12-22.json
# 完整 fn main 块
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-tutorial-check.ps1 -JsonOut docs\l9.5\gl-05-tutorial-blocks-2026-12-22.json
# QEMU（仅目标机）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-qemu-verify.ps1 -OutDir docs\l9.5 -Label gl-05-qemu-verify-2026-12-22
```

## 4. 发现与请求

- **F9/F10 已修教程**（`docs/manual/00` §6.5、§10.1；不改核心；不宣称 `mod` 已实现）；**F10 已登记 GAP-33**（Lead `4ae932a4`；22 L74；→GL-04f）；F9 教程已修（GAP-33 注）；见 requests R-10 / 路由文档。
- **F9/F10 状态（八期）**：**F10 已登记 GAP-33**（Lead `4ae932a4`；22 L74；→GL-04f；`mod` 整体未实现）；**F9 教程已修**（GAP-33 注“F9 教程已修”）；本线不改 22/核心。
- **需 Lead/主线**：① F9 如需单列/待修登记由 Lead 定（现 GAP-33 注）；② 主线实现 `mod` 后把 §10.1 的 ⬜ 去掉并重跑片段检查；③ 模板口径如需扩展到“必须自包含（不接受补 main）”，则 13 语句片段/8 顶层/1 panic-only 将变成“需上下文/模板”；当前按“模板补全后 `--check`”口径报告，并明确标注模板类型。
- **不宣称**：GL-05 关闭、所有代码块可运行、QEMU=真机/干净 VM、IR-13 增量已关闭、Gate-L 通过、1.0 完成。
