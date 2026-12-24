# GL-05 更正：R-12 → IR-42 [P0]（FP+FN；**非 R20**；R5+R1 既有、R18 依赖、R18/R19/R20 受影响；R21 修复已验证；**IR-42 仍 OPEN**）＋ 旧 HTML 归档

> 角色：并行 AI-1 `docs-delivery`（task-40→task-42）｜**状态：🟡 文档更正完成；IR-42 [P0] 仍 OPEN（不关闭）；GL-05 未关闭；不发布**。
> 触发：independent P20 `a78dbcee`（升级 IR-42）→ independent P21 `60cdf009`（归因更正：**非 R20 回归**；P20 撤回）；Lead task-40/task-42。只改 docs 范围；未改核心/测试/CI/状态/HANDOFF/19/AGENTS/主线 WIP；未跑 cargo/check.cmd/QEMU/VM；未发布；P0 不 waiver；L2。

## 1. 归因定论（P21 `60cdf009`）：**非 R20 回归**；P20 的“R20 回归高置信”已撤回

独立代码链核验（`docs/l9.5/independent-review-p21-ir42-attribution-r21-b04-2026-12-24.md`）：
- **R5 `c318feaa`**（B6-R5）：`vec_push` 仅**入口块**（`bi != 0`）登记元素映射；非入口块只标歧义 → 自 2026-12-23 晚既有。
- **R1 `4eec1911`**（B6-R1）：创建期缺映射时回退**静态 `holder_base`**（旧 a3）→ 自 B6-R1 既有。
- **R18 `681d8c10`**（B6-R18）：字段到字段 Vec 传播（`vec_next/vec_ambig/field_base/field_list/holder_base`）**依赖 `vec_push` 映射** → 触发条件首次可被 R18 组合命中（“同函数先 Vec 元素借用再做 R18”）。
- **R19 `94fd5592`** 继承；**R20 `ff6bc1b3`** diff 仅 ref_bases/collect_refs/map_read_place/直接重借用/祖先别名，**不触及 `vec_push`/`bi`/`holder_base`/静态回退** → **R20 非引入者**。
- **R16 `688ca501`** 无字段到字段 Vec 依赖 → 不触发（R16 自身测试通过）。
- **结论：非 R20 回归；R5+R1 既有；R18 引入依赖；R18/R19/R20 均受影响；R20 非引入者**。P20 的“R20 回归高置信”依据不足（对照集均未含 prior-q + R18 组合，R20 diff 邻近被误当因果），**已撤回/更正**。

**机理（P21）**：`q = &mut *v[0]` 越界检查 → `bb0 switch` 越界 → `bb1 panic` / `bb2` 直线延续（承载后续 R18 语句）；`bb2` 的 `vec_push(sa.v/sb.v)` 在 R5 门控下丢映射 → R18 映射传播缺失 → `q3` 回退 R1 静态 `holder_base[sa]`=旧 a3 → **旧 a3 悬空冲突（FP）** + **新 b3 无事实（FN/unsound）**。

## 2. IR-42 [P0] OPEN（**仍 OPEN；不写修复完成/不自行关闭**）

- **现象（P20；lanc 11:53:00）**：同函数先 Vec 元素借用（`q=&mut *pv[0]`，甚至未读；或 R16 `v=w`+q）再做 R18 `sa.v=sb.v; q3=&mut *sa.v[0]` → **FP** 写旧 a3 误报 `E-BORROW-CONFLICT`；**FN/unsound** 写新 b3 被接受（exit0）；对照（R18 单独/拆函数/官方负例/标量/仅 push/R19 后/R18 后 R16）正确。
- **R21 `4c6c80c2` 修复已验证**：直线块判定 + `vec_push` 门控；`borrow_soundness` 61→**63**（新测试 `same_fn_vec_borrow_then_field_vec_move` 2 允+2 拒）；测试 **1795**；门 **805.9s/1795/0/6/146+QEMU 8/8**；`checks` 406/诊断码 102 不变。**verify R21 构建（12:29:00；SHA `5538864A…`）11/11 正确**（`verify-r12-ir42-r21-2026-12-24.*`）；**P21 独立复跑 24/24：FP 0、FN 0、对照 0 误**。
- **仍 OPEN 的关闭条件（P21）**：① R21 CI run `51512273795` success + backfill（当前 **in_progress/待回填**）；② docs R-12 归因更正（本轮 task-42）；③ R18/R19 构建复现确认或 Lead/verify 接受代码链；④ P21b/independent/Lead 复核。**P0 不 waiver；GAP-03/GL-11c 仍 OPEN**；不写修复完成/不自行关闭 IR-42。
- **R20 处置**：R20 `ff6bc1b3` CI run `51507322840` 实测 **success**，但仍 **HOLD/不 backfill/不 clean 收口**（含既有 IR-42 缺陷；**非引入者**）；修复随 R21；R22 待续。
- **本线复核说明（不构成修复/关闭）**：P20 取证二进制为 11:53:00；R21 门构建为 **12:29:00**（SHA `5538864A83DC94B9084AC2F565FDB9D6BAF4FDBA81BEB7DAE0E31042635D733C`）。本线用 12:29:00 重跑手册示例/教程/片段：**34/34、19/19、33/33**（`-p21` 证据；新快照，仅按轮分函数示例通过）；**不证明 R18 同函数安全，不构成 IR-42 关闭**。

## 3. 手册/教程/文档更正（本轮）

- 教程 §7.2、15 章 §15.3、14 章、README §9/§10/§11、sync §9/§10、requests（R-12→IR-42 行 + 十二期 + 更正）、plan §19/§20、本文件、`gl-06`/`docs/l7/dogfood-report`/`gl-07` 注记：全部改为 **非 R20；R5 `c318feaa`+R1 `4eec1911` 既有；R18 引入依赖；R18/R19/R20 受影响、R20 非引入者；R21 修复已验证；IR-42 仍 OPEN**；删除“R20 回归高置信/嫌疑”作为当前结论（保留 P20→P21 更正历史）。
- **禁止**：写 R18 同函数保证；写修复完成/IR-42 已关闭；写 R20 clean 收口；写 GL-05/06/07 关闭；写 29/29/发布。示例 19 保持按轮分函数（不把跨轮组合写成 R18/R19 保证）；R21 12:29 构建重跑 34/34 仅新快照。

## 4. HTML 与归档（当前：**318,122 B / `254477a1…`**）

- **当前桌面 HTML**（IR-42 归因更正版）：**318,122 B**；SHA256 **`254477a16692670f9e6da7ced7f32d535b31044ea50015bbb0628c51296a6bc9`**；mtime **2026-12-24 13:02:51**；对应 md **142,025 B@13:02:51**；新一期增量待 P21b/Lead 复评；不改变 IR-13 旧覆盖；GL-05 未关闭。
- **归档**：`C:\Users\20823\Desktop\Man大文件\manual-html-archive-2026-12-24\`（大文件不入库；`README.md` + `SHA256SUMS.txt`，复算全部 MATCH）：
  - 306,698/`10f743b9…`（六期）、307,605/`c32f8156…`（七期）、312,043/`0d46e05d…`（十一期）、314,704/`90db3fa1…`（十二期）、316,467/`c3b87491…`（task-40）、**318,122/`254477a1…`（当前，task-42）**。
  - 旧桌面副本未保留；旧版本按 git 历史 md + `build_html.py` 确定性重建且 SHA 与历史记录一致；当前版本为实际重建输出并归档。
- 证据：`gl-05-html-archive-2026-12-24.md`。

## 5. 当前状态（v25；以 19/AGENTS 为准）

- **v25：42 发现 / CLOSED 24 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 9**（P0 4：IR-01/02/03/**IR-42**；P1 1：IR-41；P2 4：IR-28/29/35/38）；IR-42 仍 OPEN；IR-41 P1 OPEN；IR-39/40 CLOSED。
- **29FI 27/2/0/0**（B04、E03 PARTIAL；非 29/29）；**B04 PARTIAL+候选；FI-FIND-05/IR-41 P1 OPEN**（repair task-36 `89e7dfbe`/`4c014919`：`[InstallDelete]`+`[UninstallDelete]`；TEMP smoke 31 ALL PASS；full TEMP `feb2fe1d…` A/B/fresh 零残留；**P20b 干净 VM 待跑；full-fix docs 待；不关闭**）。
- **B6**：R19 `94fd5592`（1793；CI `70f38784`）；**R20 `ff6bc1b3`（1794；门 976.5s；CI run `51507322840` success 但 HOLD/不 backfill/不 clean；非引入者）**；**R21 `4c6c80c2`（1795；门 805.9s；borrow 63；CI run `51512273795` 待回填；R22 待续）**。
- **C+3 内部冻结/未发布；发布冻结；IR-39/40 CLOSED；dev-latest 已删/无 Release**；F-03/F-02 OPEN；F-04 CWL；readiness 4/24；D153 图标仅品牌资产（C+3/安装器/exe/未接入）；无发布；P0 不 waiver；L2。
- **GL-05/06/07 不关闭**：GL-06 未完成（18/91/5,355；D1/D4/10k/双端/DAP/最终报告；R-09）；GL-07 记录不变（contract-all 0 fail/2 warn/5 info：R-03/binary_stale；contract-bi 0 fail/1 warn/3 info：R-11；不改 18/03/核心）。

## 6. 本轮文件与证据

- 新证据：本文件；`gl-05-html-archive-2026-12-24.md`；重跑 `gl-05-manual-verify-2026-12-24-p21.json`（34/34）、`gl-05-tutorial-blocks-2026-12-24-p21.json`（19/19）、`gl-05-fragments-2026-12-24-p21.json`（66/19/33）、`gl-05-fragments-check-2026-12-24-p21.json`（33/33）；历史 `-ir42` 证据保留（12:26:41 R21 WIP；不作为验收）。独立证据：P20 `a78dbcee`、P21 `60cdf009`、verify `c6048f18`/`verify-r12-ir42-r21-*`（只读引用）。
- 改：`docs/manual/{00,14,15,README}.md`、`docs/l9.5/{gl-05-b6-manual-sync-r16-r19-2026-12-24.md,gl-05-r18-ir42-correction-2026-12-24.md,gl-05-html-archive-2026-12-24.md,gl-06-dogfood-d0-2026-12-22.md,gl-07-contract-review-2026-12-22.md,parallel-docs-requests-2026-12-22.md,gl-05-06-07-common-01-plan-2026-12-22.md}`、`docs/l7/dogfood-report.md`。
- 未改：`crates/**`、`.github/**`、`scripts/**`、`status/**`、`AGENTS.md`、`HANDOFF.md`、`设计文档/**`、`规划清单/**`、主线/verify/independent/repair 其他线文件、候选归档、图标资产；归档 HTML 在 `Man大文件`（未入库）。
