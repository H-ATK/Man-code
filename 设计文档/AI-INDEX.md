# AI-INDEX — 省 token 入口（D508；≤4KB）

> **当前口径（2027-01-01；D505/D507/D508）**：Gate-L **NOT_PASSED**；Gate-E BLOCKED_BY_GATE_L；Gate-S（Pure 最后阶段、当前搁置）未开始；1.0 未完成；不发布；P0 不 waiver；L2；GL-05/06/07=1/3（仅 GL-07 CLOSED F1）。**当前值只认 `status/manifest.json` + `HANDOFF.md`**。决策先读 `19-当前有效决策速查.md`，全文按 D 编号 grep `19-风险登记册与决策记录.md`。
> **许可（D505）**：除 Pure 外全部 **MITNC-1.0**（可商用+公开源码；反 Anthropic/Claude；source-available，非 OSI/FSF）；Pure 恢复时源码公开但禁止商用（计划 **PolyForm Noncommercial 1.0.0 + 反 Anthropic/Claude 附加条款**；文本恢复前定稿；当前不改 LICENSE）；Man-App 许可 MITNC-1.0、仍暂搁置。
> **公开/私有（D507）**：公开——语言、编辑器、三 UI、四驱动共 9 仓；私有——**Pure、Man-App**。
> **路线（D503/D505）**：语言（Gate-L）→ 编辑器（Gate-E）→ 四驱动库 → Man 嵌入式通用内核（K0–K3，非 Gate）→ Pure（最后阶段、当前搁置）；Man-App 暂搁置；BOMB-01 在 Pure 后；不新增 Gate；不改 Gate-L/1.0 语言清单。

## 默认读集（≤5 个文件）

1. `AGENTS.md`
2. `HANDOFF.md`
3. `status/manifest.json`
4. 当前任务直接相关的 **1–2 个规范章节**（见下表）
5. 本页（按需）+ `19-当前有效决策速查.md`（按需）

> 不默认读 README 全文、17/19/21、KNOWN_PITFALLS、Gate 清单、archive。需要时只 grep/读摘要。

## 按任务查章

| 任务 | 先读 | 再查（按需） |
|---|---|---|
| 词法/语法/parser | 03 → 04 → 05 | 07（名字/模块）、18（诊断码） |
| 类型/HIR/语义 | 06 → 08 → 09 | 07、11（失败语义） |
| 借用/能力/并发/ISR | 10 → 23 → 09 | 11、13（运行时/原子） |
| 代码生成/ABI/引导 | 12 → 02 | 24（平台/FFI）、09（MIR） |
| 运行时/core/std | 13 → 24 | 23、12 |
| 工具链/CLI/安装 | 14 → 18 | 15（门）、07（包） |
| 测试/质量门/性能 | 15 → 22 | 17 §3.6.2（1.0 门）、21（历史证据） |
| GAP/冻结/对外承诺 | 22 | 19、17 §3.7.2 |
| 决策/历史/证据 | `19-当前有效决策速查.md` | 19 全本按 D grep → 21/archive |
| 诊断码/属性/关键字/CLI | 18 | 03 |
| 编辑器/Pure 前置 | 17 §3.4.3/§3.7.2 | 23 → 24 → 22（GAP-05/06/20/21/22） |
| 嵌入式内核（K0–K3） | 17 §3.4.2 | 24、25、22（GAP-20/23） |

## 禁止整读（只 grep / 读摘要）

- **17 章**（约 1.7MB，含历史轮次）、**19 全本**（约 0.9MB；先读速查）、**21 章**（约 3.3MB）、`KNOWN_PITFALLS.md`、`规划清单/Man三环Gate清单.md`、`docs/l9.5/archive/**`。
- **archive 默认不读**；要查实现/测试/历史证据时按章文件名 grep：`docs/l9.5/archive/token-slim-2027-01-01/`。
- **已归档为指针/精简**：16、20（正文为指针）；22（精简，原文在 archive）；各章头/尾指针；README 已≤12KB。

## 当前关键入口

- **Gate-L 唯一清单**：17 §3.7.2；**1.0 门**：17 §3.6.2；**GAP 关闭条件**：22 §3；**当前门况**：`status/manifest.json`+`HANDOFF.md`。
- **写作/改稿规则**：README §7；**文件清单**：README §3；**token 规则**：README §2。
- **D508 备份**：`Man大文件\token-slim-2027-01-01\`；**archive**：`docs/l9.5/archive/token-slim-2027-01-01/`（不删证据、不降质量、不 P0 waiver）。
