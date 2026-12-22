# GL-05 教程代码块清点与不变量（顶层片段）— 2026-12-22

> 角色：并行 AI-1 `docs-delivery`（task-11，六期）｜**状态：🟡 清点+不变量 PASS；逐片段类型检查未做（仍开放）**；**GL-05 未关闭**。
> 脚本：`scripts/manual-fragments-check.ps1`；证据：`docs/l9.5/gl-05-fragments-2026-12-22.json`；文档：`docs/manual/00-零基础教程.md`。
> 关联：`scripts/manual-tutorial-check.ps1`（19 个完整 `fn main` 块 `--check`）、`scripts/manual-qemu-verify.ps1`（QEMU 示例 8/8）、`docs/l9.5/gl-05-qemu-verify-2026-12-22.md`、`docs/l9.5/parallel-docs-requests-2026-12-22.md` R-05。

## 0. 结论

- 教程 00 章共 **66 个围栏代码块**（132 个 fence 标记；偶数配对）；分类：**19 完整 `fn main`**、**2 entry/QEMU（`#[entry]`）**、**7 命令块**（`lanc`/`qemu-system`/`cd`/`python` 等）、**4 规划/标记块**（⬜/❌）、**34 片段**（25 `fragment-other` + 9 `fragment-fn`）。
- 不变量 **6/6 OK**：fence 配对；complete-main 数=19 且与 `gl-05-tutorial-blocks` 19/19 一致且全过；无旧 `print "..."`；非命令块无 `#` 注释；无“规划-main”被误计为完整块。
- **仍未做（如实）**：34 个顶层片段**逐片段 `--check`**（缺上下文/模板：多为半截语句、未定义类型/变量、或与示例集重复；逐块合成上下文容易造成“伪验证”）；**不把清点当逐例验证**。需要的话可下一阶段按“自包含片段清单 + 模板”逐块做（需明确规则/投入）。
- 这补上了 GL-05 “顶层片段”从**零记录**到**清点+不变量+清单**的一步；不宣称 GL-05 关闭/“只读文档能写代码”达标。

## 1. 分类与不变量（当次，`git_head` 见 JSON）

| 分类 | 数量 | 说明 |
|---|---:|---|
| `complete-main` | 19 | 含 `fn main(...)` 且未标 ⬜/❌；由 `manual-tutorial-check.ps1` 逐块 `--check`（19/19；证据 `gl-05-tutorial-blocks-2026-12-22.json`） |
| `entry-qemu` | 2 | `#[entry]` 裸机块（教程 §11；QEMU 另由 `examples/qemu/` + `manual-qemu-verify.ps1` 实测 8/8） |
| `command` | 7 | shell/QEMU 命令块（`lanc`/`qemu-system`/`cd`/`python` 等；`#` 为 shell 注释，合法） |
| `planned-fragment` | 4 | 标 ⬜/❌ 的规划/非当前块（不计为可运行） |
| `fragment-fn` | 9 | 顶层函数/结构体等片段（无 `fn main`；未逐块 `--check`） |
| `fragment-other` | 25 | 语句/表达式/输出/说明性片段（未逐块 `--check`） |
| **合计** | **66** | fence 132（偶数） |

**不变量（脚本退出码 0 = 全过）**

| id | 结果 | 详情 |
|---|---|---|
| `fences_even` | ✅ | markers=132；未闭合=0 |
| `complete_main_count_equals_tutorial_json` | ✅ | complete-main=19；tutorial JSON blocks=19/passed=19 |
| `tutorial_json_all_passed` | ✅ | failed=0 |
| `no_old_print_in_fences` | ✅ | 旧式 `print "..."` = 0 |
| `no_hash_comments_in_code_fences` | ✅ | 非命令块 `#` 注释 = 0（命令块 shell `#` 允许） |
| `planned_main_not_counted` | ✅ | planned-main = 0 |

## 2. 逐片段 `--check` 为什么未做（限制）

- 34 个片段不是完整程序：半截语句（`let x: i64 = ...` 无 `fn`）、依赖前文类型/示例、或输出/注释；单独放进临时 `.man` 会报缺 `main`/未定义类型/未定义函数，无法区分“片段本意”与“错误”；
- 合成上下文（自动包 `fn main`/struct 定义）会改变片段语义、可能制造“通过”的假象；对教程教学片段不合适；
- 已做的是：**完整 `fn main` 块（19）逐块 `--check`** + **QEMU 块（5 示例 + new_flow）QEMU 实测** + **清点/分类/不变量**；其余 34 片段明确列为未逐例验证。

## 3. 复现

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-fragments-check.ps1 -JsonOut docs\l9.5\gl-05-fragments-2026-12-22.json
# 完整块逐块 --check
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-tutorial-check.ps1 -JsonOut docs\l9.5\gl-05-tutorial-blocks-2026-12-22.json
# QEMU 示例（仅目标机）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-qemu-verify.ps1 -OutDir docs\l9.5 -Label gl-05-qemu-verify-2026-12-22
```

## 4. 边界 / 请求

- 脚本只读（不跑 lanc/cargo/QEMU/网络；不写教程）；JSON 记录全部 66 块的起止行/语言/分类/首行/标记；
- **不宣称** GL-05 关闭、片段已逐例验证、真机/干净 VM/Linux 已跑（仍 ENV_BLOCKED/R-05）；
- 若 Lead 要求“片段逐例”，请明确允许“自包含片段清单 + 合成模板”的口径（否则维持 19 完整块 + QEMU 8/8 + 清点）；或把 34 片段中的自包含项（`fragment-fn` 9 个）按教程上下文单独建清单逐块做（下一阶段）。

## 5. 不宣称

- 清点/不变量 PASS ≠ 所有代码块都能编译；34 片段未逐例 `--check`；QEMU 8/8 仅 x86_64 目标机；GL-05 未关闭、Gate-L 未过、1.0 未完成。
