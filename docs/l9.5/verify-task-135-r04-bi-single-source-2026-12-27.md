# task-135：R-04 BI 单一源/生成化独立复核（task-132 `fae1046c`）— 真实树 + 临时 git 仓库漂移负向测试；**BI 子缺口 verified；GL-07 仍未关闭** — 2026-12-27 19:5x

> 角色：verify-release（task-135）。**不关 GL-07/Gate-L/1.0；不代签；不预判 v57；无付费（公开仓/本地）**；B10 非 B9；IR-83 OPEN；**暂停令 D379**：仅完成本 task，随后暂停；未开新轮/新 CI/新 VM/新构建；**未强杀 B10 R22 门**（验证期间 cargo/checks/QEMU 正在跑，本线仅只读/临时 git/轻量脚本）。
> **结论**：R-04 实现与防漂移机制**独立复核 PASS**——权威源=03 §5（未改）；`-Sync` 幂等（两次 Sync 无 diff、18/JSON 哈希不变）；`-CheckOnly` **0 fail/0 warn/2 info PASS**（32 行/85 名/**9 planned**；block sha `f79ac4e1…`）；`-VerifyDrift` `git diff --exit-code`=0；**负向**：改 18 生成块 → `1 fail bi_single_source_block_drift` exit1；改 JSON → `1 fail bi_single_source_json_drift` exit1；仅末尾换行（检查仍 PASS）→ `-VerifyDrift` 因 git diff exit1 拦截；均已恢复。改动仅 4 文件；03/核心/CI/check.ps1/教程/HTML/18 其他未改（18 仅 §7 单 hunk）。**R-04 足以关闭“BI 单一源/生成化”子缺口，但不足以单独关闭 GL-07**（属性/CLI/诊断码/关键字仍只读；9 planned；CI 尚未在 R-04 后全量实跑；文档/独立/Lead 决定待）。

## 1. 目标与结构核对（`fae1046c`）

- 4 文件（+877/−18）：`scripts/contract-bi.ps1`（+223 行；`-Sync`/`-VerifyDrift`/漂移 fail）、`18-附录…md`（**仅 §7 单 hunk `@@ -381,7 +381,43 @@`**；当前 §7 L377–424、§8 L425；`BI-INDEX:BEGIN/END` L383/L423）、`docs/l9.5/gl-07-bi-index-2026-12-27.json`（+579；25,249 B）、`docs/l9.5/gl-07-r04-bi-single-source-2026-12-27.md`（+43）。
- **未改**（`git diff --name-only fae1046c^ fae1046c -- …` 为空）：`设计文档/03…`、`crates/`、`.github/`、`scripts/check.ps1`、`docs/manual/`、`dist/`；18 仅 §7；教程/HTML 未动。
- 哈希：18=`0e2d006a…`、JSON=`a797f3c2…`、生成块=`f79ac4e1…`；验证期间 HEAD `bf0ea4f2`→`8114de25`（B10 R22），三目标文件 diff 为空。

## 2. 真实工作树（只读）

| 检查 | 结果 |
|---|---|
| `contract-bi -CheckOnly` | **rc0；0 fail/0 warn/2 info PASS**；`03 rows=32 ids=1..32 names=85 \| 18 §7 ids=32 names=85 \| source funcs=126 types=31 forms=3`；`claims: 03=32 \| 18 §7=32 条/BI-01..32 \| 18 §1=内建名索引(32)`；`source-missing: [Arc, Cell, CStr, c-str, fmt::write, log, MaybeUninit, Rc, RefCell]`；`single-source: PASS (block_sha256=f79ac4e1…; planned=9)` |
| `contract-bi -VerifyDrift` | **rc0**；`RESULT: 0 fail, 0 warn, 2 info -> PASS`；`DRIFT: git diff --exit-code -- 18 + index JSON -> exit=0` |
| 目标文件状态 | `git status --short -- 18/JSON/contract-bi.ps1` = 空（无残留编辑） |

- 9 planned 未写成支持：18 生成块（L398–L421）标 **planned/未实现（source-missing）**，明言“保持 9 名、不补 BI、不写成已支持”；JSON `source_missing.classification='planned/not implemented (source-missing); not supported; not added to BI'`；`counts={bi_ids:32,bi_names:85,source_covered:76,source_missing:9,planned_source_missing:9,source_only_functions:83}`。

## 3. 临时 git 仓库：Sync 幂等 + 负向漂移（不触碰真实工作树）

- 设置：`git archive HEAD(bf0ea4f2)` → `C:\tmp\t135-repo`；`git init`+commit；目标文件与真实树一致；base：CheckOnly 0/0/2、VerifyDrift rc0。
- **`-Sync` 幂等**：连跑两次均 rc0；18 哈希 `0e2d006a…`、JSON 哈希 `a797f3c2…` **不变**；`git status` 空（生成结果 == 已提交内容；18 BOM/EOL 保留）。
- **负向 1（改 18 块）**：块内 `> 生成索引（**单一源**` → `> 生成索引X（**单一源**` → **`1 fail bi_single_source_block_drift`（current sha `58c7528f…` vs expected `f79ac4e1…`），rc1 → DRIFT**；恢复后 0/0/2 PASS。
- **负向 2（改 JSON）**：`man-bi-index/1` → `man-bi-index/X` → **`1 fail bi_single_source_json_drift`，rc1 → DRIFT**；恢复后 0/0/2 PASS。
- **负向 3（`-VerifyDrift` 的 git diff 独立拦截）**：JSON 末尾加一个换行（`TrimEnd` 使检查仍 0 fail/0 warn/2 info PASS）→ `-VerifyDrift` 仍 **rc1**（`git diff --exit-code -> exit=1`）；恢复后 rc0。证明 `-CheckOnly`（内容漂移）与 `-VerifyDrift`（工树 diff）两层都生效。
- 结束：`git status` 空；VerifyDrift rc0；临时仓库仅本地，未改真实树。

## 4. R-04 是否足以关闭 GL-07 缺口？（④）

- **已覆盖（BI 子缺口）**：BI 权威源=03 §5；18 §7 生成块 + 索引 JSON 由 `-Sync` 生成；`-CheckOnly` 对 block/JSON 漂移/缺失 **fail**（CI task-124 步骤已调用）；`-VerifyDrift` 追加 `git diff --exit-code`；9 planned 如实保留；03 未改。
- **仍不足（GL-07 未关闭）**：①**属性 / CLI / 诊断码 / 关键字**仍为只读对照（`contract-all`；无生成/自动回写；18 为 Lead-owned）；②**9 source-missing** 维持 planned/未实现（不阻塞但未支持）；③BI 是 32 项概念索引，83 个 source-only 内建函数名不在 BI（INFO，按设计）；④**CI 实跑**：R-04 提交 docs-only `[skip ci]`，`-CheckOnly` 单一源漂移校验**尚未在全量 CI 中实跑**（下次代码推送触发；`-VerifyDrift` 非 CI 步骤，本地/排期）；⑤**状态文档待更新**：`gl-05-06-07-closure-readiness-matrix` 仍写“BI 单一源人工”（R-04 前）、GL-07 结论/18 §10 历史注待 docs/Lead 同步；p36 矩阵 A57 行 task-134 待主线；⑥独立/Lead 对 R-04 与 GL-07 关闭的最终决定待定。
- **建议**：**接受 task-132/R-04 为 verify PASS（BI 子缺口）**；**GL-07 保持 OPEN**；更新矩阵/GL-07 报告；规划剩余只读契约面（属性/CLI/诊断码）是否生成化或明确接受；9 planned 如实；下一次全量 CI 实跑确认 `-CheckOnly` 单一源步骤；由 Lead/independent 决定 GL-07 关闭。上下文：R-03 verified（task-127；fresh contract-all **0/0/5** 已归档）、A57/R14 verified（task-133；D377 接受；不写成安全）、`contract-all` 不读 §7（本次未重跑；task-127 fresh 仍最新正式）；p36 A57 行由主线 task-134 同步（verify 未改主线文件）。

## 5. 暂停 / 边界

- 按 **D379 暂停令**：仅完成当前 task-135；未开新任务/新轮/新 CI/新 VM/新构建；**未强杀 B10 R22 门**（验证期间 cargo/checks/QEMU 运行，本线仅只读/临时 git/轻量脚本）；无付费（公开仓/本地）；暂停后等用户/Lead 恢复指令。
- 未关 GL-07/Gate-L/1.0；不代签；不预判 v57；IR-83 OPEN；B10 非 B9；B9 clean 36/40（D355）不变。

## 6. 证据

- 本报告 + `verify-task-135-r04-bi-single-source-2026-12-27.json`。
- 归档 `Man大文件\task-135-r04-bi-single-source-2026-12-27\`：`real-worktree-checkonly.txt`、`real-worktree-verifydrift.txt`、`temp-repo-tests-base-sync.txt`、`temp-repo-tests-all.txt`、`commit-fae1046c.stat.txt`、`18-diff-hunks.txt`、`json-summary.txt`、`SHA256SUMS`。
- 关联：`docs/l9.5/gl-07-r04-bi-single-source-2026-12-27.md`；`gl-07-bi-index-2026-12-27.json`；`gl-05-06-07-closure-readiness-matrix-2026-12-27.md`；`verify-task-127-r03-fresh-contract-all-2026-12-27.*`；`verify-task-133-a57-b10r14-2026-12-27.*`。
