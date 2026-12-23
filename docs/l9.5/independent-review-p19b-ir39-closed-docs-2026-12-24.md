# 独立评审 P19b：IR-39 删除独立复核（→ CLOSED_BY_REVIEW）+ docs task-26 `94303964` 复核 + v20（2026-12-24 07:4x–08:2x）

> 角色：独立评审 AI `independent-review`（task-6；本任务 task-31，L2 只读）。触发：Lead 07:4x “用户已删 dev-latest Release+tag；Lead 07:45 API 复核 releases=[]、tags=[]；请领取 task-31 做 P19b + IR-39 复核”。范围：**IR-39 独立 API 复核 + docs task-26 `94303964` 复核 + R16 CI 状态**；verify task-24/C03/E03-Linux/Windows round2 在途 → **P19c**；不扩大/不代签；不跑门/构建/VM。
> **结论（P19b；不代签/不写 29/29/全过/发布；P0 不 waiver；L2）**：
> - **IR-39 独立复核通过 → `CLOSED_BY_REVIEW`（P2）**：P19b 独立调用 GitHub API（只读）：`GET /repos/H-ATK/Man-code/releases?per_page=10` → **`[]`（HTTP 200）**；`GET /tags?per_page=10` → **`[]`（HTTP 200）**；`git ls-remote --tags origin` → **空**（无 `dev-latest`/无其他 tag）；`release.yml` 当前 HEAD：仅 `workflow_dispatch`（L55）、`contents: read`（L59）、3 处上传 `if: ${{ false }}`（L277/L447/L511）、无 `on.push`（停用 `56b9f52b`）；**C+3 未上传**（无 Release/tag/assets；C+3 归档本地 10/10 bad=0、sums `98d3fd81…`；C+2 9/9、`88ff6f05…`）；`dev-latest` 不再公开。**用户删除已生效；此前“未删/待删”口径可更新为“已删（独立 API 复核）”。** 发布冻结不变：不发布；正式发布仍待 1.0 全清单+全部门+全测试/验收+用户明确同意（D125）。
> - **v20 计数**：**40 发现；`CLOSED_BY_REVIEW` 24（P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 16：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/40/**39**）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4；`PARTIAL` 4；`OPEN` 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；29FI 23/6/0/0；readiness 4/24/0/4/1/0；F-03/F-02 OPEN；F-04 CWL；C+3 内部冻结/未发布；发布冻结；无发布；P0 不 waiver；L2。
> - **docs task-26 `94303964` 复核通过（docs 范围；不代签 GL-05/06/07 关闭）**：24 文件（+4504/−25）全在 docs/docs manual/docs l7 范围；**未改核心/测试/CI/status/HANDOFF/19/AGENTS**；状态如实“**GL-05 未关闭、GL-06 未完成、GL-07 0 fail/有 warn、不发布**”；示例 29/29（18 正+11 负）、教程 19/19（--check）、片段 66/33/不变量 6/6；GL-06 D0 only 18 模块/5355 行/91 tests（未新增/未完成）；GL-07 contract-all 0 fail/2 warn/5 info（R-03 `termcheck` 不在 --help；`binary_stale` 瞬态）、contract-bi 0 fail/1 warn/3 info（**新 R-11**：`hashmap_entries` 03↔18 §7；已登记请求，非 docs 缺陷）；**HTML 312,043 B / `0d46e05d603468b6d253c4a0f219e38bd570423253e48dfecdfe2cb91314e8c4` 独立复核匹配**（桌面 `C:\Users\20823\Desktop\Man语言-零基础教程.html`；内容 255,188 字符；overclaim 0；含“R16 在途，本页未计入保证”“GAP-03 仍 OPEN”；旧 HTML 307,605 B/`c32f8156…` 保留）；**HTML 新一期增量复评通过（不关闭 GL-05；IR-13 旧覆盖不变）**；旧 `gl-05-fragments-check-2026-12-22.json` 保留未覆盖；无 overclaim 实质命中。
> - **R16 CI 仍待回填（pending）**：`688ca501` 已提交；manifest `stage`/`mainline_round`/`b6_batch`/`auto_round_status` 仍“R16 CI 待回填”；无 R16 CI backfill 提交；R17+ 未起（无 R17 提交）；release 未触发（release.yml 停用；无 Release/tag；dev-latest 已删）；P19c 核。
> - **verify task-24 / Windows round2 在途 → P19c**：C03/E03-Linux 新 md/json 已落工作树（未 commit；07:45–07:46）、runbook/夹具/脚本未 commit；`C:\ManVM\winfi-round2-prep*`（07:44）与 Windows round2 运行中（powershell 活动）；**P19b 不审/不代签**；P19c 核 commit + C03/E03-Linux + round2 结果。
> - **发现/新增 IR**：无新真问题；**不新增 IR**（IR-39 关闭；R-11/R-03 为已登记请求/既有警告；docs sync 中“IR-39 未删/v18/状态”为提交时点快照，IR-39 删除后由 Lead/docs 下一轮同步，非缺陷）。
> - **需 Lead 同步**：manifest `ir39`→CLOSED；`open_ir`→v20（CLOSED 24/OPEN 7；`open_p2` 去 IR-39；`independent_commit`=P19b commit）；AGENTS/HANDOFF/19 D148；D126/D128/D137 口径“用户已删+独立 API 复核 releases=[]/tags=[]；C+3 未上传；release.yml 停用；dev-latest 不再公开”；docs 下一轮把 sync/requests 的 IR-39“未删”与 v18 状态更新为 v20 已删；F-04 不动；P19c 触发。

## 1. IR-39 独立复核（P19b；API + git + release.yml + C+3）

| 核项 | P19b 独立证据 | 判定 |
|---|---|---|
| Releases | `GET https://api.github.com/repos/H-ATK/Man-code/releases?per_page=10` → **`[]`**（HTTP 200） | 无 Release（dev-latest 已删） |
| Tags | `GET https://api.github.com/repos/H-ATK/Man-code/tags?per_page=10` → **`[]`**（HTTP 200）；`git ls-remote --tags origin` → 空 | 无 `dev-latest`/无其他 tag |
| dev-latest 公开态 | 不再在 releases/tags；此前 P19 仍公开（R27；9 资产；20:20:59+08） | 用户删除生效；**现可写“已删（独立复核）”** |
| C+3 未上传 | 无 Release/无 tag/无 assets；C+3 归档 `candidate-c3-9b504a93` 10/10 bad=0（sums `98d3fd81…`）；C+2 9/9（`88ff6f05…`）；C+3 仅本地内部冻结候选 | 未上传；未发布 |
| release.yml | HEAD：无 `on.push`；仅 `workflow_dispatch`（L55）；`contents: read`（L59）；上传 L277/L447/L511 `if: ${{ false }}`；最新提交 `56b9f52b`（停用） | 停用有效；无自动发布 |
| 发布冻结 | D121–D126；无新 Release；R15 仅 ci；R16 CI 待回填；正式发布待 1.0 全清单+全部门+全测试/验收+用户明确同意 | 保持 |
| 结论 | **IR-39 → `CLOSED_BY_REVIEW`（P2；用户删除 + 独立 API/tags/release.yml/C+3 复核）** | **通过** |

- 备注：`release.yml` 注释/历史仍提及 R27/dev-latest 历史（历史说明，非现状；无发布）；`docs` 提交 `94303964` 写“IR-39 未删”（提交时点正确；删除后由 Lead/docs 下一轮同步，非缺陷）；`dev-latest` 历史产物已不存在，不再新增/不宣传。
- **不代签**：关闭为独立复核结论；发布冻结/不发布不变；C+3 仍内部冻结候选/未发布。

## 2. docs task-26 `94303964` 复核（以 git 版本；P19b 通过、不代签关闭）

- **范围**：24 文件全部 `docs/`（`docs/manual/**`、`docs/l9.5/gl-05/06/07-*`、`parallel-docs-*`、`gl-05-06-07-common-01-plan`、`docs/l7/dogfood-report.md`）；**无核心/测试/CI/status/HANDOFF/19/AGENTS**；commit 信息如实；未发布/未改 C+3。
- **GL-05（未关闭）**：`gl-05-b6-manual-sync` 明示 GL-05 **未关闭**（干净 VM/Linux 教程实跑缺 R-05；01–13 章骨架；D112/D113 未实现；真机/arm64/物理 ENV_BLOCKED）；示例 **29/29**（18 正+11 负；`lanc` 07:19:09，R16 未重建、`binary_stale` 已声明）、教程 **19/19**（--check）、片段 66/33/6/6（逐片段类型检查未做）；R16 在途**不写入手册保证**；手册/示例只写已实现 R9–R15。
- **GL-06（未完成）**：D0 only 18 模块/**5355 行**/91 tests；**未新增模块/不堆行**；D1/D4/10k/双端/DAP/fmt/pkg/lsp/D5 未做；R-09；**不写完成/≥5k 达标**（P19 记录：5355 行=D0 规模，不等于 GL-06 验收）。
- **GL-07（0 fail；有 warn）**：contract-all **0 fail/2 warn/5 info**（R-03 `termcheck` 不在 --help；`binary_stale` 瞬态，R16 重建后应自消）；contract-bi **0 fail/1 warn/3 info**（**R-11 新请求**：`hashmap_entries` 仅 03 不在 18 §7；R-04 不再称清零）；只读、未改 18/03；**warn 如实**；R-11 已登记 `parallel-docs-requests`，非 docs 缺陷/非新 IR。
- **HTML 增量复评（P19b）**：`C:\Users\20823\Desktop\Man语言-零基础教程.html` **312,043 B**；SHA256 **`0d46e05d603468b6d253c4a0f219e38bd570423253e48dfecdfe2cb91314e8c4`**（独立复算与声明一致）；255,188 字符；overclaim 扫描 0；含“**R16（移动/字段移动重挂）在途，本页未计入保证，以 19/AGENTS 与台账为准**”；“**GAP-03 仍 OPEN**”；旧 HTML（307,605 B/`c32f8156…`）保留为历史；**新一期增量复评通过；不表示 GL-05 关闭/不关闭 IR-13（旧覆盖不变）**；不发布。
- **旧片段/证据归属**：旧 `gl-05-fragments-check-2026-12-22.json` 保留未覆盖（新 12-24 文件并存）；`gl-05-qemu-verify-2026-12-22.md`+1、`gl-06-dogfood-d0-2026-12-22.md`+1、`gl-07-contract-review-2026-12-22.md`+17 为历史注记；R16 门生成 `gl-05-qemu-verify-2026-12-22.json`（QEMU 8/8）属 R16 提交/门，不属 docs 手工 WIP（sync §2 已说明）。
- **提交时点快照（非缺陷；下轮同步）**：sync/requests 写“v18/IR-39 未删/R16 在途/40 发现 OPEN 8”；IR-39 删除 + P19b 后应更新为 v20（CLOSED 24/OPEN 7；IR-39 CLOSED/deleted）；R16 CI 回填后更新；`binary_stale` 待 R16 重建；`gl-05-manual-verify.git_head=52ca5668`（提交时点；重跑/R16 后更新）。
- **结论**：docs task-26 `94303964` **通过**（docs 范围/如实/无 overclaim/旧证据保留/HTML 复核匹配）；**不代签 GL-05/06/07 关闭；不写 29/29/发布**；R-11/R-03/R-05/R-09 仍待 Lead/主线。

## 3. R16 CI / R17+ / verify（pending → P19c）

- **R16**：`688ca501` 已提交（门尝试1 750.2s/1790/0/6/146+QEMU 8/8；borrow_soundness 58；1790）；**CI 待回填**（manifest `stage`/`mainline_round`/`b6_batch`/`auto_round_status` 仍“R16 CI 待回填”；无 R16 CI backfill 提交）；R17+ 未起（无 R17 提交）；release 未触发（release.yml 停用；无 Release/tag；dev-latest 已删）；GAP-03 OPEN/P0 不 waiver/H3 非性能基准/B6 不入 C+3 保持；P19c 核 CI（仅 ci/release 未触发/dev-latest 无新增）。
- **verify task-24 / Windows round2（在途；P19c）**：C03/E03-Linux 新 md/json 已落工作树（`verify-c03-c3-capture-2026-12-24.{json,md,raw,run.sh}`、`verify-e03-linux-entry-llvm-2026-12-24.{json,md,raw,run.sh}`；07:45–07:46；**未 commit**）；`verify-f02-f03-remaining`/`verify-winfi-round2-runbook`/`scripts/verify-winfi-round2.ps1` 未 commit；`C:\ManVM\winfi-round2-prep*`（07:44）、`winfi-round2-2026-12-24` 夹具、Windows round2 运行中（powershell 活动）；**P19b 不审/不代签**；P19c 核 commit + C03/E03-Linux 结果 + round2 结果（6 PARTIAL/F-03/F-02 仍 OPEN 至结果归并）。
- **无新 IR**：未发现产品/证据/文档新真问题；R-11/R-03 为已登记请求/既有警告。

## 4. 计数/状态（v20）

- **40 发现**：`CLOSED_BY_REVIEW` **24**（P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 **16**：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/40/**39**）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4（IR-04/08/16/22）；`PARTIAL` 4（IR-09/10/11/12）；**`OPEN` 7**（**P0 3**：IR-01/02/03；**P2 4**：IR-28/29/35/38；P1 0）。
- 校验：24+1+4+4+7=40；P0 4（1/3）；P1 11（7/2/1/1）；P2 25（16/2/3/4）。
- **总判定**：**Gate-L NOT PASSED；1.0 未完成；C+3 内部冻结候选（非 release-ready/未发布）；发布冻结（D121–D126）；无发布；P0 不 waiver；L2**；29FI 23/6/0/0；readiness 4/24/0/4/1/0；F-03/F-02 OPEN；F-04 CWL；IR-28/29/35/38 OPEN；R16 CI 待回填；R17+ 待续。

## 5. 已核/待核/需 Lead·用户·verify·docs

- **已核**：IR-39 独立 API/tags/release.yml/C+3（→ CLOSED）；docs `94303964` 24 文件/如实/HTML 312,043 B/`0d46e05d…` 复核匹配/旧证据保留/无 overclaim；R16 CI 待回填（pending）；v19 状态一致（manifest `open_ir` v19/23+8；AGENTS/HANDOFF/19 D147）。
- **待核（P19c）**：verify task-24 commit + C03/E03-Linux 结果 + Windows round2 结果（6 PARTIAL/F-03/F-02 归并；不写 29/29/不代签关闭）；R16 CI 回填（仅 ci/release 未触发/dev-latest 无新增）；R17+；IR-28/29/35/38；F-03/F-02；`.bak`/`__pycache__` 清理。
- **需 Lead 同步（IR-39 关闭 + v20）**：
  1. manifest：`ir39`→`CLOSED_BY_REVIEW`（已删+API 复核）；`open_ir`→**v20**（40/CLOSED 24/CWL 1/FIXED 4/PARTIAL 4/OPEN 7；`open_p0` 3；`open_p2`=IR-28/29/35/38；去 IR-39；`independent_commit`=P19b commit）；`open_ir.ir39` CLOSED；`ir39` 字段 close/证据；`updated_at`。
  2. AGENTS：L5 →“**40 发现 v20：CLOSED 24 / OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；IR-39 CLOSED（用户删除+独立 API 复核 releases=[]/tags=[]）**；P19b 完成；P19c 待”；当前阶段/并行（P19b/P19c）；D148。
  3. HANDOFF：L7/L44/L77 → v20/CLOSED 24/OPEN 7；IR-39 已删（API 复核）；发布冻结保持（不发布）；R16 CI 待回填。
  4. 19：**D148**（IR-39 关闭；P19b docs/HTML 复核；v20；R-11；P19c）。
  5. 发布口径（D126/D128/D137/AGENTS/HANDOFF/manifest `release_policy`/`ci`/`ir39`）：更新为“**用户已删除 dev-latest Release+tag；独立 API 复核 releases=[]/tags=[]；C+3 未上传；release.yml 停用 56b9f52b；dev-latest 不再公开；无发布；正式发布仍待 1.0 全清单+全部门+全测试/验收+用户明确同意**”；历史 R27 记录保留为历史；**不恢复 release.yml、不新建 Release**。
  6. docs（下一轮）：sync/requests IR-39“未删”→已删/CLOSED；v18→v20；R16 CI；`binary_stale`；`gl-05-manual-verify.git_head`；HTML 已复核（P19b）备注；R-11/R-03/R-05/R-09 仍待。
  7. **不动**：F-04 结论/限制/签核；H3/E02/IR-24/29FI/readiness；C+2/C+3/归档；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。

## 6. 证据

- **IR-39**：GitHub API `releases?per_page=10` → `[]`（HTTP 200）；`tags?per_page=10` → `[]`（HTTP 200）；`git ls-remote --tags origin` 空；`.github/workflows/release.yml`（L55 workflow_dispatch、L59 contents: read、L277/L447/L511 `if: ${{ false }}`；停用 `56b9f52b`）；C+2 ARCHIVE 9/9 bad=0（`88ff6f05…`）、C+3 10/10 bad=0（`98d3fd81…`）；无 Release/tag/assets。
- **docs**：`94303964` diff（24 文件 +4504/−25）；`gl-05-b6-manual-sync-2026-12-24.md`（§2–§6）；`gl-05-manual-verify/tutorial-blocks/fragments/fragments-check-2026-12-24.json`；`gl-06-dogfood-d0-2026-12-24.json`；`gl-07-*`；`docs/manual/{00,14,15,README}.md`、examples；HTML `C:\Users\20823\Desktop\Man语言-零基础教程.html`（312,043 B；SHA256 `0d46e05d…`；255,188 字符；overclaim 0）；旧 HTML `c32f8156…`/307,605 B；旧 `gl-05-fragments-check-2026-12-22.json` 保留；`parallel-docs-requests`（R-03/R-11/R-05/R-09/十一期）。
- **状态/R16/verify**：manifest `open_ir` v19/ir39 OPEN、stage/R16 CI 待回填；AGENTS L5/HANDOFF/19 D147；D147 `e078a94b`；`688ca501`；verify 工作树新 C03/E03-Linux md/json（未 commit）/runbook/script/raw；`C:\ManVM\winfi-round2-prep*`；锁 07:35:39（未抢/未释）；未跑门/构建/VM。
- **范围**：IR-39 + docs `94303964` + R16 CI 状态；verify/Windows→P19c；不扩大/不代签；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+2/C+3。

## 7. 签署与限制

- 本意见为独立评审 L2 只读复核（P19b；task-31）：**IR-39 → CLOSED_BY_REVIEW（P2；独立 API 复核 releases=[]/tags=[]；无 Release/无 tag；C+3 未上传；release.yml 停用）**；**v20：40 发现；CLOSED_BY_REVIEW 24；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；docs task-26 `94303964` 复核通过（HTML 312,043 B/`0d46e05d…` 匹配；GL-05 未关闭/GL-06 未完成/GL-07 0 fail+warn；不代签关闭）；R16 CI 待回填（pending）；verify/C03/E03-Linux/Windows round2 → P19c；**不新增 IR**；**不代签**发布/验收、不宣告 29/29/F-04 全过/F-03/F-02 关闭/C+3 release-ready/发布/Gate-L 通过/1.0 完成；P0 不 waiver；L2。
- 仅写 `docs/l9.5/independent-review-*`。
