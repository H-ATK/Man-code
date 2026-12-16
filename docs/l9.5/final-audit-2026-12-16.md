# Man 语言开发 · 额度收口审计（2026-12-16）

> 目标第 10/10 轮 = **收口审计**（不新增项目开发轮次；项目仍为第 182 轮 = **40/40**）。
> 当前状态源：`HANDOFF.md` + `status/manifest.json`。本文件只记录核对结果，当前数字以 status 为准。

## 1. 基线（2026-12-16 收口）

| 项 | 值 |
|---|---|
| 项目轮次 | 第 182 轮 = 40/40（项目额度用尽） |
| 目标轮次 | 第 10/10 轮（收口审计；自动轮次停止） |
| 代码提交 | `c276832`（DAP `Vec<T>` 元素值） |
| 文档提交 | `b79a8fa`（第 182 轮收口） / docs_commit 指向 `b79a8fa` |
| 收口 HEAD | `75575bd`（docs_commit 更新；`HEAD == origin/main`） |
| 测试 | **1237**（`scripts\check.cmd` exit 0，92 result 行；诊断码 **99**） |
| 最近门 | 546.3s（9 分 6 秒；08:40:51–08:49:57）；conformance 13 / 94.20s；探针 8 / 3.35s；grammar 4 / 0.13s |
| 最近报告 | conformance 13 / 93.38s / groups 211/211 / ELF equal + smoke true / 探针 8 / grammar 4 / wall 99.18s |
| 孤儿 | 第 182 轮门后 3 个 `a.out`（32132/27784/26892，父 28356/12548/4824 已退出）已按 PID 清理；收口时 0 |
| 工作树/镜像 | 干净；`scripts\sync-workspace.ps1 -Check` 通过 |

## 2. 本轮额度内（第 178–182 轮）实际完成的待修项

均是 **DAP / GAP-24 部分**，不是完整调试器，也不关闭 GAP-24：

- 第 178 轮：结构体局部变量摘要（`DICompositeType` + `DW_TAG_member`；`Point { x: 1, y: 2 }`）。
- 第 179 轮：结构体子字段展开（Locals `variablesReference` ≥1000 → 字段 `x`/`y`；嵌套结构体递归）。
- 第 180 轮：`String`/`Vec` 元数据聚合（`ptr`/`len`/`cap`；字段可展开；当时不读内容/元素）。
- 第 181 轮：`String`/`str`/`&str` 内容显示（读 `ptr`+`len`，≤4096 字节，UTF-8 lossy + 转义；失败退回元数据）。
- 第 182 轮：`Vec<T>` 元素值（类型名带元素类型如 `Vec<i64>`；前 8 个标量/指针元素 `elems: [1, 2]`；聚合元素只元数据）。
- 更早：第 162 轮标量局部变量；第 174/176 轮 `evaluate` 标量字面量/表达式；第 175 轮 `stopOnEntry` RSP 边界；第 177 轮指针局部变量地址。
- 回归：`dap.rs` 单元测试 + `dap.rs` 端到端 6 个；`checks.rs::debug_info_emits_scalar_and_string_locals`；测试数 1201→1237 的过程中包含上述及其他轮次增量。

## 3. 没有做的事（诚实边界）

- **Gate-L 未过**；**没有任何已发布版本**；语言尚未对外公布。
- **剩余 P0：GAP-03 / GAP-07 / GAP-25**；GAP-01/02/18 已关闭。
- **GAP-24 未关闭**：DAP 仍缺 Vec 聚合元素、枚举/数组/切片变量、结构体字段里的数组/枚举/切片等、指针解引用、函数调用/浮点/char/寄存器求值、CFI/多帧、运行中 `pause`、词法块隐藏、跨平台/裸机、`next` 间接调用识别；`evaluate` 仅整数/bool。
- **GL-04a..f、GL-08、GL-09、GL-10、GL-11 未完成**；`lanc test` 仍不存在；CI 未在 GitHub 实跑；Linux 宿主原生全量构建/测试、真机、独立验证未做；GAP-25 的 parser 完整等价性/证据进 CI 未做。
- 第 182 轮 `Vec<T>` 只读前 8 个标量/指针元素；`Vec` 聚合元素不读；`String` 内容 >4096 字节退回元数据；`&str` 内容路径未单独端到端测试。
- 第 180 轮曾出现一次门失败（旧测试断言 String 不进 DWARF）→ 改测试后重跑通过；第 181 轮发现并修复 manifest 未转义引号（`b6e213b`）；均已记录，不掩盖。

## 4. 继续方式（需用户续期/新目标）

1. 用户明确“续期/继续”并给出新额度后，从**第 183 轮**开始（若延续项目编号）。
2. 开工先读 `HANDOFF.md` → `status/manifest.json` → `AGENTS.md` → 待修清单/三环 Gate。
3. 跑 `scripts\check.cmd`（当前基线 1237 绿；如并行改动先核对）。
4. 优先待修清单：P0 GAP-03/07/25、GAP-25 收尾、GAP-24 剩余、GL-11、CI/Linux 全量、`lanc test`；不要宣称 Gate-L 已过或已发布。
