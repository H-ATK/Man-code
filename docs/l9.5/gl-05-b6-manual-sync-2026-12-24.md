# GL-05 手册/教程/HTML 同步 B6-R9–R15（2026-12-24；十一期）＋ GL-06/GL-07 收口核对

> 角色：并行 AI-1 `docs-delivery`（task-26；D142 并行）｜**状态：🟡 文档同步完成；GL-05 未关闭；GL-06 未完成；GL-07 0 fail/有 warn；不发布**。
> 触发：用户 2026-12-24 07:2x“能并行的直接并行”；主线 B6-R15 完成、R16 在途；H3/D140–D146 已收（E02 EXECUTED / IR-24 CLOSED / 29FI 23/6/0/0 / 40 发现 v18 OPEN 8）。
> 范围：只改 docs 范围（`docs/manual/**`、`docs/l7/dogfood-*`、`docs/l9.5/gl-05/06/07-*`、`parallel-docs-*`、`gl-05-06-07-common-01-plan`）与 `docs/manual/examples/**`；未改核心/测试/CI/状态/HANDOFF/19/AGENTS/主线 WIP；未跑 cargo/check.cmd/QEMU/VM；只用现有 `target/debug/lanc.exe`（mtime 2026-12-24 07:19:09）跑手册示例/教程/契约与 dogfood 只读核对；未抢全量门。
> 证据：`gl-05-manual-verify-2026-12-24.json`、`gl-05-tutorial-blocks-2026-12-24.json`、`gl-05-fragments-2026-12-24.json`、`gl-05-fragments-check-2026-12-24.json`、`gl-06-dogfood-d0-2026-12-24.json`、`gl-07-contract-diff-2026-12-24.{md,json}`、`gl-07-bi-contract-2026-12-24.{md,json}`；HTML 见 §4。

## 1. 本轮写入手册/教程的内容（只写 B6-R9–R15 已实现/已验证；不写未实现）

| 主线 | 已实现（证据） | 手册/教程/示例改动 |
|---|---|---|
| **R9** | `vec_sort(Vec<bool>)`：`false < true`；`vec_binary_search`/`vec_position` 配套（`gl-11c-vec-sort-bool-2026-12-24.md`） | 教程 §6.6 `vec_sort` 段加 `bool`；示例 `18-vec-sort-search.man`（bool 排序+二分+首个位置） |
| **R10** | `vec_sort(Vec<String>)`：按内容字节序稳定排序；`for x in &v` 读（`gl-11c-vec-sort-string-2026-12-24.md`） | 教程 §6.6 加 `String`（内容序；`v[i]`/`for x in v` 仍不支持）；示例 18（String 排序） |
| **R11** | `vec_contains`/`vec_position`/`vec_binary_search` 支持 `String` 元素（查找值 `&str`/`&String`）（`gl-11c-vec-search-string-2026-12-24.md`） | 教程 §6.6 查找段加 `String` 与 bsearch；示例 18（`true,false 3,0 bs=1,3,-1`） |
| **R12** | `vec_sort(Vec<f64>/Vec<f32>)`：**NaN 最大（排最后、彼此稳定）；-0.0 与 +0.0 相等；其余数值升序**；Man 自定义总序（`gl-11c-vec-sort-float-2026-12-24.md`） | 教程 §6.6 加浮点/NaN 语义；示例 18（`f64=-1 2 3.5 NaN NaN`、`f32=-3 0.5 2.25`） |
| **R13** | 浮点 `vec_contains`/`vec_position`（IEEE `oeq`：NaN 不等→false/-1；-0/+0 相等）与 `vec_binary_search`（同 R12 总序；NaN 键返回某个 NaN 下标、不保证首个；不校验有序）（`gl-11c-vec-search-float-2026-12-24.md`） | 教程 §6.6 查找段补两套 NaN 语义差异；示例 18（`f64s=true,false 2,-1 bs=2,-1,4`）；15 章 §15.3 记录 GL-11c 边界 |
| **R14** | GAP-03 运行时下标 + 多基聚合保守化：`arr[i]`/`*v[i]`（参数/计算值）→ 整聚合代理+逐元素基；q 活跃时写/读根、`arr[0]`、`*arr[i]`、`vec_push`/`vec_len` 拒；`*q`、q 末次使用后、兄弟字段 `s.x` 允；常量下标仍精确（`gap-03-runtime-index-multi-base-2026-12-24.md`） | 教程 §7.2 新增 GAP-03 边界块；15 章 §15.3 更新；负例 `negative/neg-borrow-runtime-index.man`（`E-BORROW-CONFLICT`） |
| **R15** | GAP-03 聚合/字段/Vec 重赋值：清旧映射、结束旧贷款、保留新贷款；`v=vec_new()`/`s.v=vec_new()`/`s=S(vec_new())`；`s=P(&mut x,&mut y)`；s 未用→NLL 结束（`gap-03-reassign-stale-element-loans-2026-12-24.md`） | 教程 §7.2；15 章 §15.3；负例 `negative/neg-borrow-reassign.man`（`E-BORROW-CONFLICT`） |
| R1–R8 | 嵌套聚合/字段、数组·Vec 常量下标、枚举 payload、字段内 Vec、嵌套枚举、常量局部下标等重借用链（历史轮次） | 教程 §7.2 只作**边界摘要**；不逐条展开；完整以 `docs/l9.5/gap-03-*` 为准 |
| **R16（在途）** | 移动/字段移动重挂：实现/测试完成（`688ca501`；门尝试1 通过 750.2s/1790/0/6/146+QEMU 8/8；**CI 待回填；R17 待续**） | **未写入本页/教程保证**；§7.2 明示“在途，以 19/AGENTS 为准”；待 R16 收口后再同步 |

**未写（未实现/未验证）**：`Vec<Box<i64>>`/结构体/枚举排序或查找、`vec_sort_by`/降序、`&Vec` 首参、`alloc_usage`、`Vec<String>` 的 `v[i]`/`vec_get`/`vec_set`/`for x in v`；HashMap 非 i64 键/Entry、`vec_iter`/`drain` 等 GL-11c 余项；GAP-03 余项（FnOnce、`*r` 引用 T、自定义迭代器、线程/锁/SMP、Drop trait 等）；R16 及以后。教程/示例不写“GL-05 关闭/只读文档能写代码/发布”。

## 2. 示例与教程验证（2026-12-24 07:37–07:38 实测；现有 lanc 07:19:09）

- **示例集**：`scripts/manual-verify.ps1` → **29 passed / 0 failed（PASS）**：**18 个 ✅ 正例 + 11 个负例**（原 17+9；新增 `18-vec-sort-search.man`、`negative/neg-borrow-runtime-index.man`、`negative/neg-borrow-reassign.man` 均 PASS，全量也 PASS）；证据 `docs/l9.5/gl-05-manual-verify-2026-12-24.json`。
  - 18 预期 stdout 5 行：`bool=false false true true bs=1,2 pos=0` / `str=true,false 3,0 bs=1,3,-1` / `f64=-1 2 3.5 NaN NaN` / `f64s=true,false 2,-1 bs=2,-1,4` / `f32=-3 0.5 2.25 contains=true bs=2`。
  - 负例期望 `E-BORROW-CONFLICT`（非零退出 + 错误码）；R14/R15 行为与主线 `borrow_soundness` 57/58 测试口径一致（本线不重复跑 cargo）。
- **教程完整块**：`scripts/manual-tutorial-check.ps1` → **19/19 PASS**（未新增 `fn main() i64` 块；仅改 §6.6/§7.2 文字/说明）；证据 `gl-05-tutorial-blocks-2026-12-24.json`。
- **顶层片段**：`scripts/manual-fragments-check.ps1` → **66 块 / 19 完整 / 2 entry / 7 命令 / 5 规划 / 33 片段；不变量 6/6 PASS**；`scripts/manual-fragments-verify.ps1` → **33/33 PASS（22 自包含 + 1 模板 + 1 反例 + 9 非代码；0 失败）**；新证据 `gl-05-fragments-2026-12-24.json`、`gl-05-fragments-check-2026-12-24.json`（旧 `2026-12-22` 保留）。
- **QEMU**：R16 门尝试1（`07:22–07:35`；`688ca501`）QEMU **8/8**；`gl-05-qemu-verify-2026-12-22.json` 由门更新（generated 07:34:35；git_head `d8a9e610`）；QEMU 目标机 ≠ 真机/干净 VM/Linux/arm64；本线未跑 QEMU。
- **未做**：未在干净 Windows VM/Linux 跑教程/示例（GL-05 验收项仍缺，R-05）；真机/arm64/物理仍 ENV_BLOCKED；`lanc` 未重建（R16 源码 07:20:27 新于 lanc 07:19:09 → 见 §3 binary_stale；示例/教程只用 R14/R15 及之前已编译能力）。

## 3. GL-07 契约（2026-12-24 07:38 复跑；只读，不改 18/核心）

**`scripts/contract-all.ps1 -CheckOnly` → 0 fail / 2 warn / 5 info（PASS；exit 0）**；证据 `gl-07-contract-diff-2026-12-24.{md,json}`（areas：diagnostics PASS 102 codes/28 extras/0 missing；attrs PASS；keywords PASS；cli PASS）。

| 级别 | 项 | 说明/归属 |
|---|---|---|
| **warn** | `cli`: `shipped_not_in_help_termcheck` | `termcheck` 出厂但不在 `--help`（18 §8.1 已标“未写 usage”）→ **R-03**（主线/Lead：补 help 或明确不进契约） |
| **warn** | `cli`: `binary_stale` | 本次运行 `lanc`（07:19:09）早于最新 crate 源（07:20:27，R16 在途）；**非契约漂移/非文档偏差**；R16 重建/CI 后应自动消失（本线未重建） |
| info | 28 extras / `no_std` 规划 / `packed`/`align`/`repr` 特殊构成 / `termcheck`+`test` 不在 `subcommand_help` 表 / 28 extras 已分诊 | 与 2026-12-22 一致，非 fail |

**`scripts/contract-bi.ps1 -CheckOnly` → 0 fail / 1 warn / 3 info（PASS；exit 0）**；证据 `gl-07-bi-contract-2026-12-24.{md,json}`。
- 规模：03 rows=32 names=85；18 §7 ids=32 names=84；source funcs=126 / types=31 / forms=3；03↔18 计数口径一致（32/32；18 §1=32）。
- **warn**：`names_only_in_03`：**`hashmap_entries`** 在 03 BI 表但不在 18 §7（2026-12-22 曾 0 warn；后 03 增 `hashmap_entries` 未同步 18 §7）→ **新请求 R-11**（Lead/设计 owner：18 §7 补一行或 03 调整；本线不改 18/03）。
- info：`BI-30` 行 4 格（缺 1 格）；9 个 03 名未在解析源码集（`Arc,Cell,CStr,c-str,fmt::write,log,MaybeUninit,Rc,RefCell`：规划/未实现/提取口径）；source-only 78 个函数（BI 为 32 项概念索引，非全函数表）。
- 历史：2026-12-22 记录 contract-all 0 fail/1 warn、bi 0 fail/0 warn；**当前实际以本次 2 warn / 1 warn 为准**（14 章旧“0 fail/0 warn”已改）。

## 4. 桌面 HTML（`C:\Users\20823\Desktop\Man语言-零基础教程.html`）

- **重建**：2026-12-24 07:37:40（`python docs/manual/build_html.py`；仅含 00 教程；不含 14/15/16/17 章）。
- **大小/SHA256**：**312,043 B**；**`0d46e05d603468b6d253c4a0f219e38bd570423253e48dfecdfe2cb91314e8c4`**（全）；对应 md **134,926 B**（2026-12-24 07:37:12；`docs/manual/00-零基础教程.md`）。
- 旧：2026-12-22 18:59:01 / 307,605 B / `c32f8156…`（IR-13 CLOSED_BY_REVIEW 覆盖旧 HTML；本次为**新一期增量**，本线不自行关闭/不宣称通过；待 independent/Lead 复评；HTML 含 B6-R9–R15 教程文字；不读取桌面 md 作为源）。
- 未改：QEMU 示例/教程完整块/片段代码块数量（19 完整/33 片段/66 块不变）。

## 5. GL-06 dogfood（只读核对；**未新增模块/测试，不堆行**）

- **现状**：`dogfood/editor-core/` **18 模块 / 91 `#[test]` / 5,355 行**（测试 2,667 / 代码+注释 ≈2,359 / 空行 329）；`dogfood/editor-core/verify.ps1` 复跑 → **PASS**（`lanc test dogfood\editor-core\src`，91 tests；证据 `gl-06-dogfood-d0-2026-12-24.json`）；与 `docs/l7/dogfood-report.md` 一致。
- **未新增**：按报告“不再为行数加模块”（D0.8 已过 5k 但未完成；D0.9 仅在有真正新能力时考虑）；GL-08 G8-1/G8-2 未落，纯内存再加模块不推进 GL-06 判定 → 本轮只做只读核对与文档同步，**未改 dogfood 代码/测试**。
- **GL-06 未完成（阻塞项不变）**：D1 文件打开/保存（GL-08 G8-1）；D4 LSP stdio 客户端/诊断闭环（G8-2/3）；真实 10k 行性能/内存/输入延迟；Windows+Linux 双端；DAP 行断点/`fmt`/`pkg`/`lsp` 工具链；真实编辑/保存/交互 smoke；D5 最终报告。**不写 GL-06 完成/通过**。
- 当前总状态同步：H3 双复核（E02 EXECUTED / IR-24 CLOSED / 29FI 23/6/0/0）不改变 GL-06（dogfood 不依赖 H3）；B6-R15 完成、R16 在途（不属 GL-06 判定）；C+3 内部冻结（dogfood 不在候选包）。

## 6. 当前状态同步（2026-12-24 07:4x；以 19/AGENTS/HANDOFF 为准）

- **H3/D140–D141**：SOAK PASSED（5639/5639/0；28803.08s）；verify `1d880b94` + independent P15 `904c38c7`/P16 `712f0d79`；**E02 → EXECUTED_VERIFY；IR-24 → CLOSED_BY_REVIEW；29FI 23 EXECUTED / 6 PARTIAL / 0 / 0（非 29/29；余 B01/B02/B03/B04/D01/E03）；readiness c3 4/24/0/4/1/0**；H3 限制保留（单次 8h / C+2 E2 基线 / 并发非静默 / 200-deep 预期 / 启动失败）。
- **IR/计数**：**40 发现 v18：CLOSED_BY_REVIEW 23 / CLOSED_WITH_LIMITATIONS 1 / FIXED 4 / PARTIAL 4 / OPEN 8（P0 3：IR-01/02/03；P2 5：IR-28/29/35/38/39）**；IR-40（状态滞后）已由 P18c `adb4a4a3`/D146 **CLOSED**；IR-39（dev-latest R27 仍公开、非 C+3、待用户删/决定）仍 OPEN；IR-35/38 OPEN；F-03/F-02 OPEN；F-04 CLOSED_WITH_LIMITATIONS；P0 不 waiver；L2。
- **主线**：**B6-R15 已完成**（`83e45f74`；1789 tests；门尝试2 741.2s/1789/0/6/146+QEMU 8/8；CI success）；**B6-R16** 实现/测试完成（`688ca501`；1790；门尝试1 通过 750.2s/1790/0/6/146+QEMU 8/8；**CI 待回填；R17 待续**）——本页只覆盖到 R15，R16 不写入保证。
- **发布/C+3**：D121–D126 发布/上传冻结（`release.yml` 已停 `56b9f52b`；不向 GitHub Release/dev-latest/pre-release/Assets 上传；内部包仅本地；其他 GitHub 正常）；**C+3 仅内部冻结候选（E4 `9b504a93`；非 release-ready/未发布）**；**IR-39：dev-latest R27 仍存在（未删；不写已删）**；无发布。
- **GL-05/06/07 状态**：GL-05 **未关闭**（干净 VM 教程实跑缺、01–13 章骨架、D112/D113 设计稿未实现、真机/arm64 物理 ENV_BLOCKED）；GL-06 **未完成**（见 §5）；GL-07 **0 fail；warn 2+1（R-03/R-11 + binary_stale 瞬态）**；均不宣称 Gate-L/1.0 完成。

## 7. 剩余请求 / 需 Lead/用户

| 项 | 归属 | 说明 |
|---|---|---|
| **R-03** `termcheck` 进 `--help` 或明确“内部探针不进契约” | 主线/Lead | contract-all warn；本线不改核心/18 |
| **R-11（新）** `hashmap_entries` 03↔18 §7 不一致 | Lead/设计 owner | contract-bi warn；18 §7 补一行或 03 调整；本线不改 18/03 |
| **binary_stale** | 主线（重建后自消） | contract-all warn；R16 重建 lanc 后应消失；非文档偏差 |
| **R-05** 干净 Win VM + Linux 教程/示例实跑 | verify/Lead/用户 | GL-05 验收仍缺；F-04 clean VM 为安装/FI，不可替代 |
| **R-09** GL-08 G8-1/G8-2 → D1/D4 → GL-06 最终版 | 主线 | GL-06 未完成根因；不新增纯内存模块堆行 |
| **HTML 增量** 312,043 B/`0d46e05d…` | independent/Lead | 新一期增量复评；本线不自行关闭 IR-13 |
| **IR-39** dev-latest R27 删除/保留决定 | 用户/Lead | 未删前按历史存在、不新增、不宣传；不得写已删 |
| **C+3** 冻结/发布口径 | 用户/Lead | 内部冻结候选；非 release-ready/未发布；发布冻结不变 |

## 8. 本轮文件清单（只 docs 范围）

- 改：`docs/manual/00-零基础教程.md`（§6.6 Vec 排序/查找/NaN；§7.2 GAP-03 R1–R15 边界；§6.6 内建表加 `vec_binary_search`）、`docs/manual/14-可运行示例集.md`（18+11/29、表格/负例/证据/HTML/契约/R-11）、`docs/manual/15-不变量清单.md`（§15.3 GAP-03/GL-11c；§15.4 证据）、`docs/manual/README.md`（v0.2.5；§5/§8）、`docs/manual/examples/examples.json`（+3 例；updated 2026-12-24）、`docs/manual/examples/18-vec-sort-search.man`（新）、`docs/manual/examples/negative/neg-borrow-runtime-index.man`（新）、`docs/manual/examples/negative/neg-borrow-reassign.man`（新）。
- 改/新证据与索引：本文件；`gl-05-manual-verify-2026-12-24.json`、`gl-05-tutorial-blocks-2026-12-24.json`、`gl-05-fragments-2026-12-24.json`、`gl-05-fragments-check-2026-12-24.json`、`gl-06-dogfood-d0-2026-12-24.json`、`gl-07-contract-diff-2026-12-24.{md,json}`、`gl-07-bi-contract-2026-12-24.{md,json}`；`gl-07-contract-review-2026-12-22.md`（追加 2026-12-24 复核）、`gl-06-dogfood-d0-2026-12-22.md`、`docs/l7/dogfood-report.md`、`gl-05-qemu-verify-2026-12-22.md`、`parallel-docs-requests-2026-12-22.md`、`gl-05-06-07-common-01-plan-2026-12-22.md`。
- 未改：`crates/**`、`.github/**`、`scripts/check.ps1`、`status/**`、`AGENTS.md`、`HANDOFF.md`、`设计文档/**`、`规划清单/**`、`docs/l6/**`、`docs/l9.5/mainline-*`/`gap-*`/`independent-review-*`/`verify-*`（其他线）、候选归档。
