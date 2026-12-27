# GL-07 B4：R-11/BI-30 最小对齐 + 9 source-missing 归类 + contract 证据归档（task-118；D357；2026-12-27；未关闭 GL-07）

> 角色：并行 AI-1 `docs-delivery`（task-118；只写 docs 范围 + Lead 批准的 03/18 最小改）。触发：Lead **D357**（task-116 验收 `9b1ecbb0`）决策：①**R-11 批准**——18 §7 补 `hashmap_entries`（03/源码已实现；names 84→85；仅最小改，不改 18 其他）；②**BI-30 批准**——03 表补缺的 1 格状态（不改语义；行数 32）；③**9 source-missing**：按源码证据分 planned/未实现/内部提取缺口，不写成已支持；只有真实实现且用户可见才补 BI；④B4 批准（本文件+JSON/报告）；⑤B5 HTML 重建暂不授权；B6 待 B2/B3/B4。
> **边界**：不改核心/CI/教程/HTML；**不宣称 GL-07/GL-05 关闭、Gate-L 通过、1.0**；不代签/不预判 v57；P0 不 waiver；L2；无发布；R41+/B10 R2+ 不写。

## 1. 最小改动（仅 Lead 批准项）

| 项 | 文件 | 改动 | 结果 |
|---|---|---|---|
| **R-11** | `设计文档/18-附录：诊断码、属性、关键字、CLI总表.md` §7 计数注 | 补 `hashmap_entries` 到 §7 索引（BI-30；03/源码已实现：GL-11c B5-R15 `dfb05d06`；仅此最小改，不改 18 其他） | 18 §7 names **84→85**；`contract-bi` names_only_in_03 WARN 消除 |
| **BI-30** | `设计文档/03-关键词、属性、内建名与语法总表.md` §5 BI-30 行 | 补第 5 格「状态」：`✅ GL-11c R36（2026-12-19）起已实现（第一刀 HashMap<i64,i64>；B2-R2/B5-R15 增补；R-11（2026-12-27）仅补 18 §7 索引、不改语义）` | 行仍 32；BI-30 5 格；语义不变；`contract-bi` BI-30 4-cells INFO 消除 |

**未改**：18/03 其他行、04–25 规范、核心源码、CI、脚本、教程/HTML。（`git diff --stat` 可复核：18 仅 §7 注 1 行；03 仅 BI-30 行尾 1 处。）

## 2. 本轮 contract 结果（2026-12-27；只读；JSON/MD 已归档）

- `powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-all.ps1 -OutDir docs\l9.5 -Label gl-07-contract-all-2026-12-27`
  - `diagnostics: PASS (102 codes, 28 extras, 0 missing)`；`attrs: PASS`；`keywords: PASS`；`cli: PASS`；**`TOTAL: fail=0 warn=1 info=5 -> PASS`**（exit 0）。
  - 归档：`docs/l9.5/gl-07-contract-all-2026-12-27.json/.md`。
- `powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-bi.ps1 -OutDir docs\l9.5 -Label gl-07-bi-contract-2026-12-27`
  - **改前（task-116 只读）**：`03 names 85 | 18 §7 names 84`；`0 fail, 1 warn, 3 info`（WARN `hashmap_entries` 仅 03；INFO BI-30 4 格；INFO source-missing 9；INFO source_only）。
  - **改后**：`03 rows=32 ids=1..32 names=85 | 18 §7 ids=32 names=85 | source funcs=126 types=31 forms=3`；`03 names covered by source: 76/85`；**`RESULT: 0 fail, 0 warn, 2 info -> PASS`**（exit 0）；仅余 INFO：9 source-missing、`source_only_functions`（BI 为 32 项概念索引，非完整函数清单）。
  - 归档：`docs/l9.5/gl-07-bi-contract-2026-12-27.json/.md`。
- **GL-07 未关闭**；本轮只使 R-11/BI-30 两项最小对齐；生成式对照/单一源人工维护/关闭证据矩阵仍待（B4 仅证据刷新；B5 HTML 暂不授权）。

## 3. 9 source-missing 归类（按源码/设计证据；**均不写成已支持**）

`source-missing: [Arc, Cell, CStr, c-str, fmt::write, log, MaybeUninit, Rc, RefCell]`（03 BI 表/18 §7 名称在 contract-bi 的源码解析集中未找到）。

| 名称 | 归类 | 证据 | 处理 |
|---|---|---|---|
| `Arc` | **planned / 未实现** | 03 BI-11：`Box/Rc/Arc/MaybeUninit/Cell/RefCell/CStr` 未实现；crates 中 `Arc` 命中为编译器内部 Rust 类型/子串（如 `Arch`/`arc`），非 Man 实现 | 不补 BI；不写成已支持；维持 BI-11 planned 注 |
| `Rc` | **planned / 未实现** | 03 BI-11 未实现；crates 仅见 Rust 内部/拒绝测试（`Rc<u32>` 测试为不支持类型路径），非 Man 库类型 | 同上 |
| `RefCell` | **planned / 未实现** | 03 BI-11 未实现；crates 0 命中 | 同上 |
| `Cell` | **planned / 未实现** | 03 BI-11 未实现；crates 0 命中 | 同上 |
| `MaybeUninit` | **planned / 未实现** | 03 BI-11 未实现；crates 0 命中 | 同上 |
| `CStr` | **planned / 未实现** | 03 BI-11 未实现；crates 0 命中 | 同上 |
| `c-str`（对应 `c"..."` BI-19） | **planned / 未实现** | 03 BI-19 状态 ⬜；crates 无 C 字符串字面量实现（`c-str` 命中为 `vec-str` 等子串） | 不补 BI；不写成已支持 |
| `fmt::write`（BI-18） | **planned / 未实现** | 03 BI-18 状态 ⬜ L8（trait 统一，阶段 E）；crates 0 命中 | 同上 |
| `log`（BI-16） | **planned / 未实现** | 03 BI-16：`print`/`kprint` 已落地，**`log` 未实现**；crates 中 `log` 非 Man 内建实现 | 同上 |

**结论**：9 项均为 **planned / 未实现**（设计条目/后续阶段），**未发现“真实已实现且用户可见”的项**→**不新增 BI**；亦未发现需单列的“内部提取缺口”（`hashmap_entries` 属 R-11 索引缺口，已补；`source_only_functions` 是 BI 概念索引 vs 全函数清单的口径差异，非缺实现）。**不写成已支持/已验证**。

## 4. 归档与下一步

- 已归档：`gl-07-contract-all-2026-12-27.{json,md}`、`gl-07-bi-contract-2026-12-27.{json,md}`（本轮，2026-12-27）；历史 `gl-07-*-2026-12-24-c4/p21b.*` 保留。
- `parallel-docs-requests-2026-12-22.md` 更新：R-11/BI-30 已处理（Lead D357）；9 source-missing 归类结论（planned/未实现，不补 BI）；B4 已交；GL-07 未关闭。
- **待 Lead/后续**：GL-07 关闭证据矩阵（B6，待 B2/B3/B4 后）；生成式对照/单一源人工维护是否升级（不改核心/CI）；`source_only_functions` 口径说明（保留 INFO；不扩 BI）；B5 HTML 重建**暂不授权**；B3（task-119）空窗刷新 GL-06。
- **不宣称**：GL-05/06/07 关闭；Gate-L 通过；1.0；clean 40/40；P36 clean；IR-83 关闭；R41+/B10 R2+ 结果；发布/P0 waiver。
