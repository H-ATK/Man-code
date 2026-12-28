# 独立评审发现响应矩阵（IR-01..IR-17；2026-12-22 P3 恢复后更新）

> **P3 更新（task-15；18:50 重启后恢复）**：本文件在 task-9 快照（17:20–18:00）基础上新增 **IR-15/16/17** 与 P3 状态；**首期 13 项仍仅 IR-13（P2）关闭，IR-14（P2）关闭；P0/P1 0 项关闭**；IR-05 Linux full 四跑（2–4 跑 exit 101）；IR-06 VM 部分 vs 真机 ENV_BLOCKED；F-01 待 F-03；F-02 两片/F-05/F-06/F-07/DAP 已落；详见 `independent-review-p3-delta-2026-12-22.md` 与 `independent-review-candidate-c-readiness-2026-12-22.md`。下方 task-9 表格保留作历史快照。

> 角色：独立评审 AI `independent-review`（`task-9`；L-02/L2 只读；用户 2026-12-22 17:20 恢复）。
> 依据：首期报告 `docs/l9.5/independent-review-report-2026-12-22.md`（`bf31096b`；结论 **Gate-L NOT PASSED / 1.0 NOT COMPLETE / NOT READY TO RELEASE**）与 `independent-review-findings-2026-12-22.json`；本矩阵**不改首期结论**，只跟踪发现状态与关闭条件。
> 快照：2026-12-22 17:20–17:3x（Asia/Shanghai）；HEAD `d965d547`（恢复文档）；其后 `33489e7d`（docs 四期停点）、`c66d3ec9`（verify 三期 spike）、`fd97a71b`/`66f84b78`/`e7249d7e`/`45c11e59`（18/BI、R-06、B4-R3）已落盘；**B4-R4 已恢复**（写此矩阵时 cargo/lanc 在跑、`crates/lanc/tests/{checks,cli}.rs` 与 `ci.yml`（linux-full 观察期 job）为未提交 WIP；`target/debug/lanc` mtime 13:12:11 已旧于 WIP 源 17:22:11）。
> 独立性/边界：本矩阵不替代被评方响应；**不替任何线宣布“已修/已关闭”**；`已修待复评` 仅表示有落盘变更待独立核验；**未验证不写通过**；**P0（GAP-03/07/25、P0 损失/故障注入）不得 waiver**；无 gh/token 不写 live CI 通过；本次未跑 cargo/check/QEMU/VM/构建；只读复核细节见 `independent-review-recheck-2026-12-22.md`，复评步骤见 `independent-review-rereview-plan-2026-12-22.md`。

## 0. 状态词与总览

| 状态 | 含义 |
|---|---|
| `OPEN` | 未修/未提供新证据，或环境仍阻塞；验收条件未满足 |
| `PARTIAL` | 有落盘进展或部分子项处理；仍不满足关闭条件 |
| `FIXED_AWAITING_REVIEW` | 有修复提交/声明与本地证据，**待独立复评**；不得称已关闭 |
| `CLOSED_BY_REVIEW` | 独立复评确认关闭（**本次 0 项**） |
| `ENV_BLOCKED` | 需真机/干净 VM/Fedora/Linux 宿主/离线/arm64 等环境，未跑 |
| `WAIVED` / `ACCEPTED_RISK` | **P0 与 P0 损失不允许**；P1 仅 Lead/用户书面 waiver + 影响面/补救才可记，不能由评审员代记 |

**总览（17:20–18:0x 复核；提交前最终状态）**：**首期 13 项中 1 项 `CLOSED_BY_REVIEW`（IR-13，P2）**；**P0（IR-01/02/03）全部 `OPEN`**；**P1 无关闭**：IR-04 `PARTIAL`、IR-05 `OPEN`（Linux full 首跑 `51025163299` 失败在 Preflight、未进测试；`d78d3c94` 修复后新 run 待回填）、IR-06 `OPEN`（ENV_BLOCKED）、**IR-07 `FIXED_AWAITING_REVIEW`**（F-01 `0ad68c9d` 已提交并独立复核：sbom/rpm/夹具/stage MITNC、stage LICENSE=仓库 LICENSE、stage SBOM MITNC、MIT findings 清零；残余 file-hash LICENSE/sbom + commit-mismatch = F-03/IR-08；**未关闭**，待候选资产与 Lead/用户接受）、IR-08 `OPEN`、IR-09 `PARTIAL`；P2：IR-10 `PARTIAL`、IR-11 `PARTIAL`（18/BI 已落盘；R-06 已落；R4 CI 首跑 Windows/ubuntu/arm 记录绿、linux-full 失败 preflight，未独立核验；CI 回填待续）、IR-12 `PARTIAL`、**IR-13 `CLOSED_BY_REVIEW`（P2；docs `604a927f`；committed-md 重建 303,194/`fa3dd66f…` = 桌面 HTML；证据 26/26、19/19；QEMU 3/3）**；新增 **IR-14 [P2] HANDOFF 重副本**：`a98a3839` 去重 → `d78d3c94` 又追加 4 份（5 份/265 行）→ Lead `60742ee8` + `cd285e26` 再次去重 **57 行/4,490 字符/1 个 H1**，17:57 只读复核 → **`CLOSED_BY_REVIEW`（P2）**（F-01 状态行为 17:56 前快照，建议刷新；再追加旧副本即重开）。**P0/P1 0 项关闭；Gate-L NOT PASSED 不变**。
**结论不变**：Gate-L 未过/1.0 未完成/不满足发布/无正式发布；P0 不得 waiver。

### P3 状态表（2026-12-22 18:50 恢复后 → 19:0x 快照；HEAD `3879f705` + 在途；详证见 `independent-review-p3-delta-2026-12-22.md`）

| ID | 严重度 | P3 状态 | P3 要点（只读复核） |
|---|---|---|---|
| IR-01 | P0 | **OPEN** | P5 审计（in-flight，参考）1/17/4/6/1/2、ready=false；P0 三 GAP 未关；无 Gate-L 通过变化 |
| IR-02 | P0 | **OPEN** | 22 GAP-03/07/25 仍 PARTIAL，无关闭证据；B4-R5 仅 Linux CI 迭代；P0 不 waiver |
| IR-03 | P0 | **OPEN** | 29/29 executed=0；F-02 两片仅本机夹具局部 FI/升级回滚；P0 损失无隔离/clean-VM 验证 |
| IR-04 | P1 | **PARTIAL** | P4/P5（P5 in-flight）：stale 12/ok 0/missing 2/drift 8；conformance `4dd21e9`；realbench/linux-audit `30c05ef6`；elf `cde047e`；候选 C 未冻结；原始门日志未归档 |
| IR-05 | P1 | **OPEN** | Linux 4 跑（见 §P3-Linux）；2–4 跑 preflight 通过、cargo test exit 101；TAIL 未出现；日志 403/401；未绿；观察期；WSL 未装/glibc VM 待镜像；新 IR-15 |
| IR-06 | P1 | **OPEN（VM 部分 vs 真机 ENV_BLOCKED）** | Hyper-V/WHPX/WSL 功能 Enabled；Alpine TCG 探针 PASS（58.9s）；WHPX 探针成功（37.9s，in-flight）；WSL 未装；clean VM/glibc/Fedora/RHEL/离线/回滚未跑；真机/物理 ENV_BLOCKED；新 IR-16 |
| IR-07 | P1 | **FIXED_AWAITING_REVIEW** | F-01 `0ad68c9d` 已核；**F-03 未做**（dist/out 8 findings、stage 3）；F-05 hook 未做；默认等 F-03+Strict；**未关闭** |
| IR-08 | P1 | **OPEN** | F-03 未做（dist/out 旧/Inno unlisted/SHA 12-19）；F-02 余项；F-05 hook；F-04 未回填；F-06/F-07 done；F-01 等 F-03 |
| IR-09 | P1 | **PARTIAL** | 本 P3 交付；仍 L2 只读、无候选 C 复评/响应闭环/L3；R-09/GAP-31 未签核；GL-09/10/11 未关 |
| IR-10 | P2 | **PARTIAL** | R-06 已落；R4 门 912.6s 记录；R4 run `51025163299` matrix 绿（含 R-06 step）为主线程记录、无 gh 未独立核验；R5 四跑仅 linux-full 记录；日志 403/401；原始门日志未归档；F-05 hook 未做 |
| IR-11 | P2 | **PARTIAL** | 18/BI/R-06 已落；`contract-bi` 0 fail/0 warn（task-9 独立）；R-06 CI 实跑/日志待回填；R-03/BI 单一源未决；注解链失效（IR-15） |
| IR-12 | P2 | **PARTIAL** | F-07 release notes 已重写但回滚/VM 陈述滞后；manifest 更新（B4-R5/runs/commit 027fb10f）；仍陈旧：`gate_l` 2530 字、`open_p0`/`open_p1`（22）、22 GAP-07/GAP-31、17 §3.6.2 #3/#6、AGENTS/env、HANDOFF 行 41/42 重复；历史标签 |
| IR-13 | P2 | **CLOSED_BY_REVIEW**（六期增量已核） | 六期 `2b11e209`：committed-md 重建 306,698/`10f743b9…` = 桌面 HTML → MATCH；五期增量随六期 md 覆盖；docs 七期 WIP（tutorial md 18:52:28 未重建）→ 待复评增量，不重开 |
| IR-14 | P2 | **CLOSED_BY_REVIEW** | HANDOFF 64 行/7,041 字符/1 H1；无旧副本；F-02/F-05/F-07 行已更新；行 41/42 重复/IR-05/增量滞后 → IR-12/IR-16；再追加旧副本即重开 |
| **IR-15** | **P1（新）** | **OPEN** | Linux full exit 101 未定位；日志不可读/TAIL 未生效；静态根因候选：GHA `shell: bash` 默认 `-e` 使 `set -uo pipefail` 脚本在 cargo test 101 处直接退出、注解不可达；详见 delta §3 |
| **IR-16** | **P2（新）** | **OPEN** | VM/ENV 证据/口径混合：VM 可用（探针/WHPX）vs AGENTS/env §1–2/release notes/readiness 仍写干净 VM/Fedora/RHEL/离线 ENV_BLOCKED；探针≠clean full/真机；probe JSON 解析 ANSI 失真；详见 delta §3 |
| **IR-17** | **P2（新）** | **OPEN** | D0.7 F8（`s[i..]` 不支持，E-PARSE-EXPR）待 Lead 路由；F1/F2/F4/F8 未登记 22/GAP（F1–F7 暂不改 22）；已知限制与权威 GAP 表一致性风险；详见 delta §3 |

**P3 计数**：`CLOSED_BY_REVIEW` 2 项（IR-13、IR-14，均 P2）；**首期 13 项仅 IR-13 关闭；P0/P1 0 项关闭**；其余 15 项未关闭；**结论不变：Gate-L NOT PASSED / 1.0 未完成 / 不满足发布 / 无正式发布 / P0 不得 waiver**。

**P3-Linux full 四跑**：① `51025163299`/`afd2f32f` preflight 失败（缺 riscv qemu）；② `51027014642`/`d78d3c94` preflight 通过、cargo test exit 101（≈7min）；③ `51030744259`/`23a6f005` preflight 通过、exit 101（≈6.7min）；④ `51033858287`/`6aa0b1c5` preflight 通过、exit 101、TAIL 注解未出现（仅 exit 101）；均非绿；不计 GAP-25/L-01/1.0；日志 403/401；B4-R5 暂停收口、B4-R6 恢复后先定位首因。详见 delta §4。

### P4 状态表（2026-12-22 19:40 后；task-17 targeted；HEAD `a7ae78bf`；详证 `independent-review-p4-recheck-2026-12-22.md`）

> **D107（Lead 19:45，`42c45a33`）+ dev-latest 部分更新/Linux 3 下载完成（`56cf527a`）+ 余 3 Linux 修复（`a7ae78bf`）+ F-02 471（`7b038ba0`）+ verify P8（`4d3d0af0`）已并入 P4**：候选 C 必须是一致 CI/dev-latest 发布集（同 C Windows full/portable/Inno + Linux tar/deb/rpm + 两 sums + `release-provenance.json`）；本地 Windows 重建+stage 仅 **pre-audit**、不得与 CI Linux 混用；**dev-latest 19:43/19:48 已部分更新**（Linux 3 新 digest + Windows full `17c79c2a…`/Inno `b1f9177e…` 新 hash），但 **portable 仍 12-12 旧、无 provenance → 仍非一致集**；**Linux 3 已下载 `Man大文件\f03-linux-0c7224aa`**（与当前 sums 一致；旧预期过时；verify pre-audit 待）；F-04 用一致集待做；**F-01 保持 `FIXED_AWAITING_REVIEW`**。`a7ae78bf`、`7b038ba0`、Linux 下载/pre-audit 均**未独立审**。
> **提交后 `d8dcdd98`（verify P10，19:59，未独立审）**：**F-03 Linux 3 资产预审完成——但快照是 `8a7c77e5`，不是 C=`0c7224aa`**（dev-latest 19:43/19:48 由 release run `51047261667`/head `8a7c77e5` 更新；tar/deb manifest=`8a7c77e5`；旧预期 `e00d…`/`1e25…`/`c3d0…`/旧 sums `40c0a7c2` 作废）；预审 `install-verify-artifacts -ExpectCommit 8a7c77e5 -Strict` → exit 0/OK/findings 0；provenance assets=4/sums_ok/commit=8a7c77e5；rpm 仅魔数/sums/API；Linux 内部 SBOM 未本地审计；**pre-audit only**。**Lead 20:0x 最新收口**：`f32dc2ca` release run `51049235290` success → **dev-latest 已更新为 `a7ae78bf` 资产**（Windows full/Inno + Linux 新；**portable 仍 12-12、无 provenance → 仍非一致集**）；`8a7c77e5` Linux 预审仅 pre-audit（快照已过期）；**三快照：本地 Windows `0c7224aa` / dev-latest `a7ae78bf` / portable 12-12**；候选 C 须 >`a7ae78bf` 且含 `f32dc2ca`；**F-05/CI release.yml portable+provenance 为头号卡点**；F-01 保持 OPEN；F-04 待；待 F-05/候选 C 冻结再复评；readiness p9 同计数（1/21/2/4/1/2）。
> **提交后 `f32dc2ca`（20:03，未独立审；本评审 `88df7975` 之后）**：B4-R6 收口——**Linux full 第 7 跑 `51049235501`（a7ae78bf）全绿（首绿）**；ci 四 job + release `51049235290` success；本机门 935s（1749/0/6/146；记录值）；加 Skip/count audit notice；**观察期未退出**（需连续第 2 绿 + skip 核对（仅 expected）+ 日志归档 + Lead/独立核）；manifest runs=7（第 5=`51041842451`/35110f54、**第 6=`51047261782`/8a7c77e5 failure**、第 7=`51049235501`/a7ae78bf success；旧称“第 6 跑 51041842451”按 manifest 实为第 5）；**IR-05/IR-15 仍 OPEN**；候选 C 须 >a7ae78bf 且含 f32dc2ca；D107 一致集/F-05/portable+provenance 仍未成；R6 release 后 dev-latest 是否再变待 Lead/verify 确认。

| ID | 严重度 | P4 状态 | P4 要点 |
|---|---|---|---|
| IR-01/02/03 | P0 | **OPEN** | p7 open_p0 3、ready=false；29/29 executed=0；F-02 局部（`e6456fa6`；快照后 `7b038ba0` 事务化 471 未独立审）；无 P0 关闭；P0 不 waiver |
| IR-04 | P1 | **PARTIAL** | EV p7：stale 11/ok 1（EV-ARTIFACTS）/missing 2（EV-H3-OVERNIGHT、EV-SBOM-LICENSE）/drift 8；M-01 未做；原日志未归档 |
| IR-05 | P1 | **OPEN**（第 7 跑首绿；观察期未退出） | 第 5 跑 51041842451（35110f54）exit 101；8a7c77e5 修 2 测试；第 6 跑 51047261782（8a7c77e5）failure；a7ae78bf 修余 3；**第 7 跑 51049235501（a7ae78bf）全绿（首绿，f32dc2ca；未独立核）**；观察期未退出（需第 2 绿+skip 审计+日志+独立核）；skip 审计未做 |
| IR-06 | P1 | **OPEN** | WHPX 37.0s postWSL；WSL Ubuntu 26.04 工具链未成；clean VM/Fedora/离线/回滚未跑；readiness ENV 4；真机/物理 ENV_BLOCKED |
| IR-07 | P1 | **FIXED_AWAITING_REVIEW** | F-01 `0ad68c9d` + F-03 本地 Windows 4 资产+stage Strict 独立复核 OK；Linux 3 资产/dev-latest/F-04 待；**最小关闭条件见 P4 文件 §3**；未关闭、不代签 |
| IR-08 | P1 | **OPEN**（F-03 Windows 子集通过） | Linux 3 资产未本地 Strict；dev-latest portable 旧 12-12；provenance 未上传；F-04/F-05/F-02 余项；IR-18/IR-19 |
| IR-09 | P1 | **PARTIAL** | P4 targeted；L2；无候选 C 复评/L3；R-09/GAP-31 未签 |
| IR-10 | P2 | **PARTIAL** | F-03 本地审计补齐；R-06 CI/原始门日志/失败 artifact 仍待；dev-latest 未验（无 gh）；F-05 hook |
| IR-11 | P2 | **PARTIAL** | 18/BI/R-06 落盘；R-06 CI 实跑回填待；R-03/BI 单一源；第 6 跑注解生效（主线程记录，未读日志） |
| IR-12 | P2 | **PARTIAL** | 17 #3/L807/RN L33 已清；仍陈旧：manifest 027fb10f/runs 1–4/gate_l 2530/open_p1 22、22 GAP-07（无 R13/32 位）、GAP-31 ⬜、17 L277、RN L69、历史标签；HANDOFF 单份 |
| IR-13 | P2 | **CLOSED_BY_REVIEW** | P7 HTML 307,605/`c32f8156…` = committed-md（71e69cb9）重建 → MATCH；P8 未改；GL-05/06 未完成 |
| IR-14 | P2 | **CLOSED_BY_REVIEW** | HANDOFF 37 行/4,243 字符/1 H1；无旧副本 |
| **IR-15** | P1 | **OPEN**（根因确认/注解修复/余 3 修；第 7 跑首绿；skip 审计/观察期待） | 35110f54 修 `-e`；第 5 跑注解生效；8a7c77e5 仅 `#[cfg(test)]` 2 测试；a7ae78bf 修余 3（-lm/manc audit/checks/FAILNAMES）；**第 7 跑 51049235501 全绿 + Skip/count audit notice（f32dc2ca）**；观察期未退出/skip 审计结果待/日志归档待；未独立核；不计通过 |
| **IR-16** | P2 | **FIXED_AWAITING_REVIEW** | 文案对齐（AGENTS/env §6/17/RN/HANDOFF）；残余：probe JSON 仍 ANSI/空 net（postwsl）、readiness ENV 未分层、17 L277、RN L69 |
| **IR-17** | P2 | **CLOSED_BY_REVIEW** | GAP-33 F1/F2/F4/F8/F10 已登记（22 L74）；F9 修；路由更新；非 Gate-L；不改行为 |
| **IR-18** | P2（新） | **OPEN** | F-03 余项/发布面不一致（D107）：**Linux 3 预审完成但快照=`8a7c77e5`（非 C=`0c7224aa`；仅 pre-audit/快照已过期）**：`-ExpectCommit 8a7c77e5 -Strict` OK/findings 0；provenance OK；**dev-latest 已更新为 `a7ae78bf` 资产（full/Inno+Linux 新），但 portable 仍 12-12、无 provenance → 仍非一致集**；**F-05/CI release.yml portable+provenance 为头号卡点**；三快照：本地 Windows `0c7224aa` / dev-latest `a7ae78bf` / portable 12-12；F-04 用一致集；F-02 471 未审 |
| **IR-19** | P2（新） | **OPEN** | 候选 C/资产版本漂移：C=`0c7224aa` 后 4+ 输入文件变更（8a7c77e5/e6456fa6/7b038ba0/a7ae78bf/ci）；**三快照**（本地 Windows `0c7224aa` / dev-latest `a7ae78bf` / portable 12-12）；**C 须 >a7ae78bf 且含 f32dc2ca**；`release-candidate-assets` L12 “无差异 vs c8f525e5” 过期；最终一致集须重发/重建；待 F-05/候选 C 冻结再复评 |

**P4 计数**：`CLOSED_BY_REVIEW` 3 项（IR-13、IR-14、IR-17，均 P2）；**首期 13 项仅 IR-13 关闭；P0/P1 0 项关闭**；未关闭 16 项；**结论不变：Gate-L NOT PASSED / 1.0 未完成 / NOT READY TO RELEASE / P0 不 waiver / 候选 C 未就绪**。

### P5 状态表（2026-12-22 20:3x；task-18 targeted；HEAD `88c78972`/`34ce4f98`；详证 `independent-review-p5-recheck-2026-12-22.md`）

> **P5 事实**：① **F-03 本地 Windows 候选集被 F-02 Inno smoke 夹具污染**——真 Inno 85.56MB/`788f5538…` 缺失；`dist/out` 被 2.01MB 夹具 `0.1.0`（2,104,303B/`eb2f7d9b…`）/`0.1.1`（2,104,309B/`bf70cc40…`）替换；SHA256SUMS 旧；Man大文件副本污染；**stage 已恢复 448/0（独立 Strict OK）**；full/portable OK；旧 smoke 写真实 dist/out/移动 stage 为根因；475 改 TEMP/守卫；修复 476 WIP（仅 CI 请求+仿真+临时卫生）；**本地 pre-audit 失效、F-01 保持 OPEN**（IR-20）。② **Linux 3 连绿 + blocking + 观察期退出 + skip 审计**（本评审匿名 GitHub API 独立核对 run 7/8/9、jobs、check-run 注解、artifacts、dev-latest）：7=51049235501/a7ae78bf；8=51052629058/f32dc2ca；**9=51055034344/404c0fe9 blocking 首跑全绿**（audit notice=1636/0/6/144/0/0）；artifact `linux-full-logs` 29,860B/`76e008c5…` 存在但匿名下载 401；skip 对账 111/113 无异常；**IR-05/IR-15 → FIXED_AWAITING_REVIEW**。③ **F-05 未挂接**（release.yml 无 portable/provenance）；dev-latest 独立 API：full/Inno/Linux 已更新至 `7f994150`（release 508 success），portable 仍 12-12、`SHA256SUMS` 514B、**无 provenance**；release 509 `81cdbc9a` in_progress → **仍非一致集/移动中**（IR-21）。④ B4-R8 M-01 在途（conformance=34ce4f98@20:29、realbench/h3/counts 未提交；EV 未重生成；readiness p12=1/19/4/4/1/2 污染态；p10 曾 1/21/2/4/1/2）。⑤ F-02 473/474/475 已落；余项 rpm/硬断电/磁盘不足/离线/clean VM；29 例 FI executed=0；F-02 未全关。

| ID | 严重度 | P5 状态 | P5 要点 |
|---|---|---|---|
| IR-01/02/03 | P0 | **OPEN** | P0 三 GAP 未关；29/29 executed=0；F-02 局部；readiness open_p0 3/ready=false；不 waiver |
| IR-04 | P1 | **PARTIAL**（M-01 9f5383d7 + H2 nightly 0e955da6；EV 未重生成） | M-01：conformance 15/0/226、realbench checksum、H3、elf、counts 1753/6/1747/1749、drift 消除；H2 nightly 0e955da6（单批 30 例；H1 2000 2/2；650s；非多晚）；EV 仍 p7（11/1/2/8）；证据绑 34ce4f98（非 C）；p13/p14 1/21/2/4/1/2；原日志未归档 |
| IR-05 | P1 | **FIXED_AWAITING_REVIEW**（未关闭/RESOLVED） | 7/8/9 连绿+blocking+观察期退出+skip 审计（API 独立核对）；**Lead 20:49：维持 FIXED_AWAITING_REVIEW、不写 CLOSED；接受 3 绿/blocking+audit notice+skip 对账+源码级+匿名 API 为技术证据；artifact 401/无 token 记录；最终关闭待 C 绑定+原始日志归档（有 token）/限制接受+独立签核；GAP-25 整体不关** |
| IR-06 | P1 | **OPEN** | readiness ENV 4；VM/GHA；F-04 待；真机/物理 ENV_BLOCKED |
| IR-07 | P1 | **FIXED_AWAITING_REVIEW**（F-01 保持 OPEN） | 本地 pre-audit 失效（IR-20）；D107 走 C 一致集；最小条件 P5 §3；不代签 |
| IR-08 | P1 | **OPEN**（本地 pre-audit 失效；stage OK） | 真 Inno 缺失/夹具/SHA 旧；Linux 8a7c77e5 预审仅 pre-audit；dev-latest 非一致/移动；F-04/F-05/F-02 余项；IR-20/21 |
| IR-09 | P1 | **PARTIAL** | P5 targeted；L2；无候选 C 复评/L3；R-09/GAP-31 未签 |
| IR-10 | P2 | **PARTIAL**（CI 7/8/9 API 已核；日志待） | run 7/8/9 success + jobs/annotations/artifacts 列表独立 API 核；artifact zip 401；原日志未归档；dev-latest API 核；R-06/F-05 |
| IR-11 | P2 | **PARTIAL**（R-06 CI 实跑已核） | run 9 windows job：Tests/Conformance/Docs contracts/Portable/Smoke 全 success（API）→ R-06 docs step CI 通过；R-03/BI 单一源/contract-all 重跑待 |
| IR-12 | P2 | **PARTIAL** | manifest 更新（404c0fe9/B4-R8/runs 9/blocking/first_green）；仍：gate_l 2530 旧、open_p1=22、22 GAP-07 旧、GAP-31 ⬜、历史标签；HANDOFF 44 行/1 H1；17/RN 部分已清 |
| IR-13 | P2 | **CLOSED_BY_REVIEW** | HTML 307,605/`c32f8156…` 未变；P8 未改；GL-05/06 未完成 |
| IR-14 | P2 | **CLOSED_BY_REVIEW** | HANDOFF 44 行/6,902 字符/1 H1；无旧副本 |
| IR-15 | P1 | **FIXED_AWAITING_REVIEW** | 根因修；注解/audit notice API 独立核对生效；3 连绿+skip 审计；待原日志归档、C 绑定、Lead/独立签核 |
| IR-16 | P2 | **FIXED_AWAITING_REVIEW** | 残余：probe JSON ANSI/空 net、readiness ENV 分级、17 L277、RN L69 |
| IR-17 | P2 | **CLOSED_BY_REVIEW** | GAP-33（含 F10）；F9 修；路由更新；非 Gate-L |
| IR-18 | P2 | **OPEN** | 本地 pre-audit 污染失效；Linux 预审 8a7c77e5 仅 pre-audit；dev-latest 非一致/移动（7f994150/509）；F-05/F-04；IR-20/21 |
| IR-19 | P2 | **OPEN** | C 须 **>a7ae78bf 且含 f32dc2ca+404c0fe9/34ce4f98+9f5383d7+0e955da6（B4-R8 证据）**（+ F-05 hook 提交）；dev-latest 多快照（7f994150/509）；本地恢复但标废；最终 C 重建/重审 |
| **IR-20** | **P1（新）** | **CLOSED_BY_REVIEW**（P1 证据完整性事件；本地 pre-audit 仍非 F-01/F-03 依据） | 20:46 恢复：真 Inno 89,712,234B/`788f5538…`（字节一致）、SHA256SUMS 恢复、0.1.1 清除、Man大文件副本恢复；本评审独立 Strict OK；stage OK；**verify 复审 OK（`c6641c86`；p13/p14=1/21/2/4/1/2）**；`52ec9af5` status 确认；476 含恢复+审计/provenance+CI 请求；475 守卫；p11/p12 作污染记录；**Lead 20:49：本地 pre-audit 标废 invalid、不作 F-01/F-03 依据；F-01/F-03 以 C 一致集为准**；再污染/不可复现即重开 |
| **IR-21** | **P2（新）** | **OPEN** | F-05 未挂接 + dev-latest 多快照/移动中（508/7f994150→509/81cdbc9a；portable 旧；无 provenance） |

**P5 计数**：`CLOSED_BY_REVIEW` **4**（IR-13/14/17 P2 + **IR-20 P1 证据完整性事件**）；**P0 0 项关闭；P1 1 项关闭（IR-20；非 Gate-L/P0/产品缺陷）**；`FIXED_AWAITING_REVIEW` 4（IR-05/07/15/16）；未关闭：IR-01..04、06、08..12、18、19、21 + 上述 FIXED 未关闭项；**新发现 IR-20 [P1]（已关闭）、IR-21 [P2]（OPEN）**；**结论不变：Gate-L NOT PASSED / 1.0 未完成 / NOT READY TO RELEASE / P0 不 waiver / 候选 C 未就绪**。

> **P5 写稿中更新（20:46–21:00；已独立核）**：① **IR-20 恢复+复审**：真 Inno 从 stage 重建回 **89,712,234B/`788f5538…`（字节一致）@20:46:12**；SHA256SUMS 20:46:16；0.1.1 清除；Man大文件副本恢复；本评审独立 `dist/out` Strict OK；stage OK；**verify 复审 OK（`c6641c86`；p13/p14=1/21/2/4/1/2）**；`52ec9af5` status 确认；修复 476 含恢复+审计/provenance+CI 请求+临时卫生；p11/p12 污染记录；**Lead 20:49：本地 pre-audit 标废 invalid、不作 F-01/F-03 依据；F-01/F-03 以 C 一致集为准** → **IR-20 `CLOSED_BY_REVIEW`（P1 证据完整性事件）**。② **M-01 已提交 `9f5383d7`**（conformance 15/0/226、realbench checksum、H3、elf、counts 1753/6/1747/1749；drift 消除；绑 34ce4f98）+ **H2 nightly `0e955da6`**（单批 30 例；H1 2000 2/2；650s）；EV 计划仍 p7（11/1/2/8）→ IR-04 PARTIAL；manifest 34ce4f98、round=B4-R9/40（B4-R9 perf 在途）。③ **候选 C**：须 **>a7ae78bf 且含 f32dc2ca+404c0fe9/34ce4f98+9f5383d7+0e955da6（B4-R8 证据）**（+ F-05 hook 提交）；本地恢复但标废；F-01/F-03 以 C 为准；dev-latest 仍非一致（7f994150/509 移动中）；IR-21 OPEN。

### P6 候选 C 冻结复评（2026-12-22 22:3x；task-19；**C=`b1d569b8`**；HEAD `05538915`；详证 `independent-review-candidate-c-rereview-2026-12-22.md`）

> **C 固定/一致（独立核对）**：C=`b1d569b8`（祖先含 a7ae78bf/f32dc2ca/404c0fe9/34ce4f98/9f5383d7/0e955da6/3b28db3e/a2443e97）；post-C（`b1d569b8..HEAD`）仅 ci.yml/check.ps1/verify 脚本/docs/status/17/21 等，**无 crates/dist/release.yml** → 不混入 C；**C CI run `51068716438` success**（4 jobs；linux-full blocking 全步 success；check-run 注解 `LINUX-FULL AUDIT: passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0`）；**release run `51068716346` success**（2 jobs；windows-full 含 portable→re-stage→Inno→FULL Inno acceptance→clean-PATH→upload→**audit+provenance** 全 success；linux-full build/deb/rpm sanity/upload success）；**dev-latest 9 资产=C**（独立 API：full `71f1f384…`/153,457,027B；portable 新 `cb3280e8…`/1,839,485B；Inno `94a8c480…`/89,787,847B；tar `802addbf…`；deb `9eeb81ae…`；rpm `e4415cf1…`；`SHA256SUMS` `15f87f0d…` 5 行含 portable 不含 provenance；`SHA256SUMS-linux` `15cb9514…`；provenance `3ed9c0e0…`/6,205B；updated 13:39:53Z；512 后无新 release run）；**本评审独立 Strict OK**（9 项；仅 note provenance 未列 sums）；portable 7 entries manifest=C/MITNC/SBOM。**F-04 未做；EV p8 9 stale/3 ok/2 missing/drift 6（candidate=987310eb 非 C）；readiness p16 2/20/2/4/1/2（REL-01/02 EVIDENCE；missing REL-04/07；DEFECT GL11D-06/REL-06；open_p0 3；ready=false）；post-C B5-R1 QEMU CI Stage2 blocking（8e24c6b7）不入 C（IR-23）。**

| ID | 严重度 | **P6 状态** | P6 要点 |
|---|---|---|---|
| IR-01/02/03 | P0 | **OPEN** | Gate-L NOT PASSED；gate_l NOT_PASSED；GAP-03/07/25 PARTIAL；29/29 FI executed=0；P0 不 waiver |
| IR-04 | P1 | **PARTIAL** | EV p8 9 stale/3 ok/2 missing/drift 6；candidate=987310eb（非 C）；证据绑 34ce4f98 等；EV-SBOM-LICENSE、EV-H3-OVERNIGHT missing；readiness 未在 C；R-06/原日志归档待 |
| IR-05 | P1 | **CLOSED_BY_REVIEW** | C 绑定（C CI run success，linux-full blocking+audit notice 1636/0/6/144）；3+ 绿/观察期退出；skip 对账无异常；Lead 20:49 接受 401 限制+notice/API/源码级；GAP-25 整体不关 |
| IR-06 | P1 | **OPEN** | F-04 未做；clean VM/Fedora/离线/升级回滚/Inno 完整待；ENV 4；真机/物理 ENV_BLOCKED；VM/WSL 部分证据标虚拟 |
| IR-07 | P1 | **FIXED_AWAITING_REVIEW**（F-01 保持 OPEN） | C 固定/一致/审计+F-03 候选集 OK；**F-04 未做、F-02 余项、F-03 限制（IR-22）、签核未做**；不代签 |
| IR-08 | P1 | **FIXED_AWAITING_REVIEW** | F-03 候选集在 C：Strict OK/9 资产/portable/full/tar/deb manifest=C；余：F-04、Linux SBOM/rpm/Inno 内部（IR-22）、F-02 余项、独立/Lead 复核 |
| IR-09 | P1 | **PARTIAL** | 候选 C 复评已做；L2；R-09/GAP-31 未签；L3 未定；C 通过≠Gate-L/1.0；F-01 未关 |
| IR-10 | P2 | **PARTIAL** | F-05/IR-21 关闭；C CI/release runs API 核；artifact/logs 401（Linux 按 Lead 接受）；原始 GHA 日志未归档；R-06 回填 |
| IR-11 | P2 | **PARTIAL** | R-06 CI 实跑（C CI windows docs/Conformance/Portable/Smoke）已核；R-03/BI 单一源、contract-all 重跑待 |
| IR-12 | P2 | **PARTIAL** | manifest 34ce4f98/B5-R2、gate_l/open_p1、22 GAP-07/GAP-31、17 L277、RN L69、candidate-assets 旧节、历史标签；HANDOFF 单份；HTML 未变 |
| IR-13/14/17 | P2 | **CLOSED_BY_REVIEW** | HTML 307,605 未变；HANDOFF 57 行/1 H1；GAP-33 |
| IR-15 | P1 | **CLOSED_BY_REVIEW** | 根因修+注解/audit notice 在 C run 独立核；3+ 绿/blocking/观察期退出/skip 对账；401 限制接受；GAP-25 整体不关 |
| IR-16 | P2 | **FIXED_AWAITING_REVIEW** | 17 L277、RN L69、22 GAP-07、ENV 分级、probe JSON 旧/空 net、candidate-assets 旧节 |
| IR-18 | P2 | **CLOSED_BY_REVIEW** | D107 一致集在 C 成立；F-03 Linux 在 C（tar/deb manifest=C；rpm CI 断言；SBOM 限制 IR-22）；本地 pre-audit 标废/IR-20 关；F-04 另计 IR-06 |
| IR-19 | P2 | **CLOSED_BY_REVIEW** | C 冻结 b1d569b8（>a7ae78bf；含全部要求+F-05 hook+477）；post-C 不混入；dev-latest=C；C+1 另定（IR-23） |
| IR-20 | P1 | **CLOSED_BY_REVIEW** | 污染→恢复字节一致→独立 Strict+verify 复审 OK→守卫；本地 pre-audit 标废；再污染即重开 |
| IR-21 | P2 | **CLOSED_BY_REVIEW** | F-05 端到端：run 512 success；dev-latest 9 项=C；portable 新+provenance；Strict OK；限制：self-consistency、rpm/Inno/Linux 内部（IR-22）、F-04、非签名/非发布、rolling |
| **IR-22** | **P2（新）** | **OPEN** | F-03/F-06 审计深度/自洽限制：Linux 内部 SBOM/许可未本地审计；rpm/Inno 内部未本地读；不 vouch clean VM/F-04 |
| **IR-23** | **P2（新）** | **OPEN** | post-C B5-R1 QEMU CI Stage2 blocking（8e24c6b7）不入 C；若要求 blocking → C+1；不得记入 C 证据 |

**P6 计数**：`CLOSED_BY_REVIEW` **9**（IR-05/15/20 P1；IR-13/14/17/18/19/21 P2）；**P0 0 关闭；P1 3 关闭；P2 6 关闭**；`FIXED_AWAITING_REVIEW` 3（IR-07、IR-08、IR-16）；`PARTIAL` 5（IR-04、IR-09、IR-10、IR-11、IR-12）；`OPEN` 6（IR-01/02/03 P0；IR-06 P1；IR-22/23 P2）；**新发现 IR-22/IR-23**；**Gate-L NOT PASSED / 1.0 未完成 / NOT READY TO RELEASE / P0 不 waiver / 候选 C 已冻结（发布面一致）但未通过 Gate-L / 不宣告发布**。

### P7 / task-21 最终收口复核（2026-12-23 11:2x–12:0x；**C+1=E `6881e9a3`/源 F `1f0e715c`/base C `b1d569b8`**；HEAD `a4c12ae1`；详证 `independent-review-task-21-final-review-2026-12-23.md`）

> **C+1 独立核对**：C+1 = C + F（dist/linux 10 文件，repair 481）+ E（3 文件：candidate-c1-gate/counts/manifest）；`F` parent=C；`E=F+3`；crates/Cargo.toml/Cargo.lock 在 C/F/E tree hash 相同；**无 crates/CI/check.ps1/B5**（`C..F` 仅 F；`F..E` 3 文件）；候选 C 归档 `candidate-C-b1d569b8` 未改；**dev-latest 已被 post-C+1 release 覆盖**（updated 01:30:27Z，资产 `d1642553…` 等 ≠ C+1）→ 以归档 `Man大文件\candidate-c1-6881e9a3` + 审计/provenance 为 C+1 载体。**release `51212950776` success**（API：candidate-c1@E；2 jobs；00:54:15Z–01:17:24Z）；**CI `51203987608` success**（四 job；linux audit 1636/0/6/144）；**9 项**：deb `69a60e1f…`/rpm `c72a9f2d…`/tar `05971f24…`/full `cc9a3e62…`/portable `aebc2a56…`/Inno `37c8137e…`/`SHA256SUMS` `a04457ee…`/`SHA256SUMS-linux` `0a276475…`/provenance `50182398…`（6,213B）。**审计**：Strict `-AuditLinuxInternals` OK/0；audit-packages 0（tar/deb SBOM 9,762B/14 文件；LICENSE 5,165B；rpm WSL 6.0.1 23 PASS/30 路径/%{LICENSE}=MITNC/payload E+LLVM 23.1.7/doctor 0/0）；Windows full/portable SBOM MITNC；Inno 内部未读。**counts 实测 C+1**：1749/0/6（tests 1753/6/1747/1749/2；未单列 QEMU 8/8）；manifest@E commit=F/tests 1749；counts@E commit=F。**EV p13**：ok9/stale4/missing1/drift4；**readiness c1**：EVIDENCE 4（REL-01/02/06/GL11D-07）/PARTIAL 21/MISSING 1（REL-07）/ENV 4/BLOCKED 1/**DEFECT 0**；ready=false；Gate-L NOT_PASSED。**F-04**：C clean Linux VM 41P/12F（环境 1+工具 11、**0 产品缺陷**）；Windows 交互（Win11 已装/Lead 验收中）、C+1 clean VM/Fedora/arm64/物理待 → OPEN。**tree-equiv**：逐项（crates/Cargo 同；C→F 仅 dist/linux 打包；34ce4f98/f4b61818..C 51 文件 crates/Cargo/dist-linux 0）→ 本评审接受 CONFORMANCE/REALBENCH×2/ELF（附 ELF 打包变更/未重跑限制）；COUNTS 实测；MANIFEST 源 F；REL-06 接受；GL11D-06 维持 PARTIAL。**新发现 IR-24（H3-overnight missing）、IR-25（verify md provenance 6,205 vs 实际 6,213 笔误）**。

| ID | 严重度 | **P7 状态** | P7 要点 |
|---|---|---|---|
| IR-01/02/03 | P0 | **OPEN** | Gate-L NOT_PASSED；GAP-03/07/25；29/29 FI=0；GAP-25 整体；不 waiver |
| IR-04 | P1 | **FIXED_AWAITING_REVIEW** | EV p13 9 ok/4 tree-equiv/1 missing/4 drift；REL-06/counts/manifest 接受；余 H3-overnight（IR-24）、tree-equiv 未重生成、F-04、IR-22 |
| IR-05 | P1 | **CLOSED_BY_REVIEW** | C+1 CI 51203987608（linux-full blocking 1636/0/6/144）；C 绑定保留；401 限制接受；GAP-25 整体不关 |
| IR-06 | P1 | **OPEN** | F-04：clean Linux VM 41P/12F（环境 1+工具 11、0 产品缺陷）；C+1 clean VM/Fedora/Windows 交互/arm64/物理待；VM 标 VM；真机 ENV_BLOCKED |
| IR-07 | P1 | **CLOSED_BY_REVIEW（Lead 签核 2026-12-23；F-01 已关）** | C+1 真实包 Windows+Linux SBOM/LICENSE（rpm %{LICENSE}=MITNC）；发布说明 MITNC/SBOM；限制入册：C 历史无 SBOM 不回填、Inno 内部未读、审计 self-consistency；F-04 非元数据必要；**F-03/F-04/F-02/H3 仍 OPEN** |
| IR-08 | P1 | **FIXED_AWAITING_REVIEW** | C+1 候选集审计就绪（9 项/Strict/audit-packages/rpm WSL/SBOM）；余 F-04、IR-22 余限、F-02、H3、EV tree-equiv/签核；不写"F-03 全关" |
| IR-09 | P1 | **PARTIAL** | task-21 已做；L2；R-09/GAP-31 未签；L3 未定；C+1 未冻结发布；F-01 关闭待签核 |
| IR-10 | P2 | **PARTIAL** | C+1 release/CI API 核；归档/审计/provenance；GHA 原始日志 401（Linux 按 Lead 接受）；R-06 回填；H3 |
| IR-11 | P2 | **PARTIAL** | R-06 CI 实跑（C+1 CI windows docs/Conformance/Portable/Smoke）；R-03/BI 单一源、contract-all 重跑待 |
| IR-12 | P2 | **PARTIAL** | main manifest 仍 34ce4f98/1769/candidate_c=C（C+1 在分支；待冻结对齐）；gate_l/open_p1、22 GAP-07/GAP-31、17 L277、RN L69、candidate-assets 旧节；HANDOFF 205 行/1 H1；HTML 未变；C+1 manifest/counts@E 已对齐 |
| IR-13/14/17 | P2 | **CLOSED_BY_REVIEW** | HTML 307,605；HANDOFF 205 行/1 H1 单份；GAP-33 |
| IR-15 | P1 | **CLOSED_BY_REVIEW** | C+1 CI 51203987608（linux-full blocking+audit notice）；C 绑定保留；401 限制接受；GAP-25 整体不关 |
| IR-16 | P2 | **FIXED_AWAITING_REVIEW** | 17 L277、RN L69、22 GAP-07、ENV 分级（c1 open_p0 空字段）、probe JSON、candidate-assets 旧节 |
| IR-18 | P2 | **CLOSED_BY_REVIEW** | D107 一致集在 C+1 成立（9 项/Strict/provenance/审计/归档）；F-03 Linux 在 C+1 含 SBOM；F-04 另计 |
| IR-19 | P2 | **CLOSED_BY_REVIEW** | C+1=E=6881e9a3（源 F=1f0e715c）>C=b1d569b8；scope diff 核对；C 归档保留；B5 不入 |
| IR-20 | P1 | **CLOSED_BY_REVIEW** | 污染→恢复→verify 复审；C 归档/证据保留；再污染即重开 |
| IR-21 | P2 | **CLOSED_BY_REVIEW** | C+1 F-05：release 51212950776 success；9 项一致；portable 新+provenance；Strict/audit 0；归档；限制（self-consistency/Inno/Linux 内部/rpm WSL/rolling dev-latest） |
| IR-22 | P2 | **FIXED_AWAITING_REVIEW** | C+1 Linux tar/deb/rpm SBOM+LICENSE 落位（audit-packages 0；rpm WSL 23 PASS）；C 历史无 SBOM 保留；余 Inno 内部未读、self-consistency、rpm WSL 非 clean；F-06 或接受限制 |
| IR-23 | P2 | **CLOSED_BY_REVIEW** | C+1=C+dist/linux 10+3；无 B5-R1–R22；B5 在 main 分离；B5 证据不入 C+1；若纳入需 C+2/Lead 另定 |
| **IR-24** | **P2（新）** | **OPEN** | H3-overnight/多晚 soak 缺（EV-H3-OVERNIGHT missing；-Hours 8 未跑；H3 5×/3×、H2 单批 30 例已有）；不伪造 8h |
| **IR-25** | **P2（新）** | **OPEN** | verify C+1 full-audit md §2 表 provenance 6,205B（C 值）vs 实际 6,213B/`50182398…`（JSON/archive/integrity 正确）；文档笔误；建议更正；非阻断 |

**P7 计数**：`CLOSED_BY_REVIEW` **11**（P1 4：IR-05/15/20/**IR-07（Lead 签核 F-01 关闭）**；P2 7：IR-13/14/17/18/19/21/23）；**P0 0 关闭**；`FIXED_AWAITING_REVIEW` 4（IR-04、IR-08、IR-16、IR-22）；`PARTIAL` 4（IR-09、IR-10、IR-11、IR-12）；`OPEN` 6（IR-01/02/03 P0；IR-06 P1；IR-24、IR-25 P2）；共 **25 发现**；**Gate-L NOT PASSED / 1.0 未完成 / NOT READY TO RELEASE / P0 不 waiver / L2 / 候选 C+1 未宣告通过/未发布**。

> **Lead 签核（2026-12-23，P7 后收尾）**：① **F-01 关闭（IR-07 `CLOSED_BY_REVIEW`）**，带已记录限制：C 历史无 SBOM 不回填、Inno 内部未读、审计 self-consistency；F-04 非 F-01 元数据必要；**F-03/F-04/F-02/H3/29 FI/P0 仍 OPEN**。② **候选 C+1 冻结：E=`6881e9a3`（源 F=`1f0e715c`，base C=`b1d569b8`）**；C 归档保留；C+1 载体=`Man大文件\candidate-c1-6881e9a3`；dev-latest 不再作 C+1/C 载体；**B5-R1–R22 不入 C+1**。③ tree-equiv 逐项接受、REL-06 关闭、GL11D-06 维持 PARTIAL。④ F-04 Windows 用户已装 Win11、Lead 正在跑 full/Inno/portable/离线验收；Fedora/C+1 clean VM verify 恢复；**F-04 证据到位后再复核 F-03/F-04 关闭意见**；不宣告 Gate-L/1.0/发布；P0 不 waiver；L2。

### P8 增量记录：F-04 clean Win11 发现 C/C+1 缺 `uuid.lib`（IR-26 [P1]、IR-27 [P2]；2026-12-23 11:3x）

> 详证：`independent-review-f04-windows-uuidlib-2026-12-23.md`。**性质：P7 后新增阻断记录（非完整 P8 复评；P8 收口待修复/C+2/审计后由 Lead 触发）。**

- **Lead 实测/证据**：clean Win11 LTSC 26100（Hyper-V Gen1 `Man-F04-Win11-BIOS`，离线）；C+1 E=6881e9a3 资产 hash 一致；full/Inno `--version`=E+LLVM 23.1.7、`doctor` 0/0、`new`/`--check`、Inno 静默安装/卸载 exit0/零残留 **PASS**；**`lanc build hello` FAIL（full+Inno）：`lld-link: error: could not open 'uuid.lib': no such file or directory`**；portable slim 无系统 LLVM 属预期限制。证据 `docs/l9.5/f04-windows-clean-vm-lead-2026-12-23.md` + `f04-win-tests.log`。
- **本评审独立核对**：C+1 full zip（`cc9a3e62…`/153,457,026B）449 entries，**`uuid`=0、`d.lib`=0**，`lib/man/msvc/lib/x64/` 436 .lib（um 426+ucrt 6+其他 4）；**C full zip（`71f1f384…`）同样 uuid=0** → C 与 C+1 同受影响；`dist/package.ps1` 过滤 `-notmatch 'd\.lib$'`（E 树=当前树，未修）；本机 SDK `Uuid.Lib` 存在（8,969,608B），`um\x64` 中 `d.lib$` 结尾 release lib 共 **28 个**（Uuid.Lib、dxguid.lib、dsound.lib、ADSIid.Lib、amstrmid.lib、mfuuid.lib、wbemuuid.lib、taskschd.lib、winscard.lib、hid.lib 等 + debug 库）→ 过滤误排 `Uuid.Lib` 及 27 个 release lib。
- **判定**：**F-04 Windows 未通过**；**IR-26 [P1] OPEN**（C/C+1 Windows full/Inno 缺 `uuid.lib`；clean Win11 `build hello` 失败；C+1 不可作 release-ready；C 同受影响历史候选）；**IR-27 [P2] OPEN**（F-03 审计/CI clean-PATH 未检出：GHA runner 系统 SDK 掩盖；需 clean-SDK link smoke/断言 SDK release libs 齐全/把 F-04 clean-VM build 作为必要证据）。**F-03/F-04 保持 OPEN（IR-06 OPEN；IR-08 由 FIXED→重开 OPEN）**；**F-01 保持 Lead 签核关闭（元数据不受影响）**；IR-18/19/21/22/23 的 C+1 一致性/身份/F-05/Linux SBOM/B5 排除结论保留；**C+1 冻结 E 保留但非 release-ready；新候选 C+2 待 Lead 定**（C+2=C+1+`package.ps1` 修复；无 B5/crates/CI）→ 重打/9 项/审计/clean Win11 复测/verify/independent 复评。
- **计数（P8 增量）**：27 发现；关闭 11（P1 4：IR-05/15/20/07；P2 7）；**P0 0**；`FIXED_AWAITING_REVIEW` 3（IR-04、IR-16、IR-22）；`PARTIAL` 4（IR-09/10/11/12）；`OPEN` 9（IR-01/02/03 P0；IR-06、IR-08 P1；IR-24/25/26/27）；**Gate-L NOT PASSED / 1.0 未完成 / NOT READY TO RELEASE / P0 不 waiver / L2 / 不宣告 F-04 通过或候选发布**。

### P8 收口：候选 C+2（E2=`be292d70` / 源 F2b=`dee27428` / base C+1 E=`6881e9a3`；2026-12-23 13:0x–13:4x）

> 详证：`independent-review-c2-p8-final-review-2026-12-23.md`。**C+2 修复 IR-26/IR-27；clean Win11 复测 PASS；IR-25 已更正；新增 IR-28（gate attempt1 flake）；F-01 保持关闭；F-03/F-04/F-02/H3/29 FI/P0 仍 OPEN；Gate-L NOT PASSED/1.0 未完成/无发布；P0 不 waiver；L2。**

- **C+2 独立核对**：F2=`849fe8df`（repair 482：`dist/package.ps1`+`clean-sdk-link-smoke.ps1`+docs）→ F2b=`dee27428`（repair 483：-RequireAll28+docs）→ E2=`be292d70`（gate/counts/manifest 3）；base E=`6881e9a3`/C=`b1d569b8`；**E1→E2 仅 6 文件（dist/package.ps1、clean-sdk-link-smoke.ps1、docs、gate/counts/manifest）；无 crates/Cargo/CI/check.ps1/dist-linux/B5**；crates tree=C/F2b/E2=`09c077b0…`；C/C+1 归档未动；B5 祖先全 false。
- **产物/审计**：release `51250121568`（verify 快照；API 本轮 403 限流未直核；provenance commit E2/run 51250121568/sums_ok/is_signed=false/is_release=false）；归档 `candidate-c2-be292d70` 9 项（full `2bf9c95a…`/157,188,490B、portable `a40e4a18…`、Inno `faef1cec…`/91,259,524B、tar `b5d58f0d…`、deb `a1bf8ec8…`、rpm `d57859f5…`、sums 5/3、provenance `9dd0bf98…`/6,213B）；**本评审独立 Strict OK/exit 0**；**full 477 entries、uuid 9 leafs（含 Uuid.Lib）、28/28 release libs 全在、um 454/ucrt 6/msvc 3/clang 1、无 debug 混入**；verify：Strict/audit-packages 0、WSL rpm 23 PASS、clean-SDK inventory `-RequireAll28`+hello PASS、repair-smoke PASS、C+1 对照 FAIL；CI F2 `51244156779` success、F2b `51247221910` success、**E2 `51249876607` in_progress（待回填）**。
- **clean Win11 C+2**：Lead 实测（`f04-windows-clean-vm-c2`+raw；同 clean Win11 LTSC 26100；清 C+1 残留/无 Man 安装/无 checkpoint（VM 限制））；**full/Inno `--version`=E2+LLVM 23.1.7、`doctor` 0/0、`new`/`--check`、`build` exit0+hello.exe 运行 exit0、Inno 静默安装/卸载 exit0 零残留、离线** → **IR-26 的 Windows 复测项满足**；portable slim 无系统 LLVM 属预期；**未做**：Windows 升级/回滚/持久/Inno 内部。
- **本地门**：attempt1 FAIL（12:19:41–12:27:28；唯一 `no_alloc_rejects_indirect_calls`；单跑 0.83s 通过；并行负载疑似）→ attempt2 **1749/0/6**（12:28:45–12:45:04；tests 1753/ignored 6/passed 1747/reruns 2；QEMU boot smoke；未单列 8/8）；**新增 IR-28 [P2]**（flake 根因未定位/CI 观察）。
- **验收/关闭**：**IR-26 → CLOSED_BY_REVIEW（P1）**；**IR-27 → CLOSED_BY_REVIEW（P2）**（clean-SDK smoke/-RequireAll28 + requiredLibs 构建守卫 + verify inventory/smoke；建议 CI 增跑）；**IR-25 → CLOSED_BY_REVIEW**（verify md 已更正 6,213/`50182398…`）；**IR-08 → FIXED_AWAITING_REVIEW（F-03 仍 OPEN）**；**F-01 保持 CLOSED_BY_REVIEW**；**IR-06 OPEN（F-04 余项）**；IR-04/IR-16/IR-22 FIXED；IR-09/10/11/12 PARTIAL；IR-24/28 OPEN；IR-01/02/03 P0 OPEN。
- **F-03/F-04 意见**：**F-04 仍 OPEN，不建议此时关闭**（余：C+2 clean Linux VM（verify 进行中）、Windows 升级/回滚/持久/Inno 内部、RHEL/Rocky、arm64、物理 ENV_BLOCKED；C+1 clean VM 59/0/2 NOTE、Fedora C 28/0 已补；C+2 clean Win11 关键阻塞已清）；若 Lead/用户以"已记录 ENV_BLOCKED/环境限制"关闭，须逐项书面接受（不代签）。**F-03 仍 OPEN**（IR-08 FIXED_AWAITING_REVIEW；依赖 F-04+F-02 余项+H3+IR-22 限制/C+2 EV/签核；不写"F-03 全关"）。
- **C+2 冻结/采用**：待 Lead/用户；C+2 载体=归档 `candidate-c2-be292d70`；main manifest 仍 C/34ce4f98/1770/B5-R23（待对齐）；C/C+1 归档保留为缺陷证据。
- **计数（P8 收口）**：28 发现；**关闭 14**（P1 5：IR-05/07/15/20/26；P2 9：IR-13/14/17/18/19/21/23/25/27）；**P0 0**；`FIXED_AWAITING_REVIEW` 4（IR-04、IR-08、IR-16、IR-22）；`PARTIAL` 4（IR-09/10/11/12）；`OPEN` 6（IR-01/02/03 P0；IR-06 P1；IR-24、IR-28 P2）；**Gate-L NOT PASSED / 1.0 未完成 / NOT READY TO RELEASE / P0 不 waiver / L2 / 不宣告 C+2 release-ready 或候选通过**。

### P9：F-04 带限制关闭最终复核 + F-03 状态 + IR-29/30（2026-12-23 16:1x–16:5x；D109 `c6286a3f`）

> 详证：`independent-review-p9-f04-f03-closure-2026-12-23.md`。**F-04 用户签核"带限制关闭"；本评审确认记录/证据/限制逐项一致（非全过/非全关；非独立全过签核）→ IR-06 `CLOSED_WITH_LIMITATIONS (user signoff)`；F-03 保持 OPEN（IR-08 `FIXED_AWAITING_REVIEW`）；新增 IR-29 [P2]（D16/F-02 口径）、IR-30 [P2]（RHEL/Rocky 9/glibc 2.39 用户文档）；IR-24/IR-28/IR-01/02/03（P0）OPEN；F-02 余项、29 FI（0/29）、P0 未完成；F-01 保持 closed；C+2 冻结 E2 非 release-ready/未发布；Gate-L NOT PASSED/1.0 未完成/无发布；P0 不 waiver；L2。**

- **F-04 带限制关闭核对**：`f04-closure-with-limitations-2026-12-23.md`（`c6286a3f`；用户 16:1x「全按建议来」签核）：记录明示"带限制关闭、不写全过/全关"；限制 7 项逐项=物理/真机/物理 air-gap ENV_BLOCKED、arm64 clean VM 未做、Inno 内部未直接读、硬断电/磁盘满（F-02）、clean Win11 同一 VM/无 checkpoint、RHEL/Rocky 9 不支持（glibc 2.34；lanc 需 GLIBC_2.39；bundled LLVM/libstdc++ 需 2.38/2.36；RHEL/Rocky 10+ 支持，Rocky 10.3 33/0/1）、C 历史无 SBOM/审计 self-consistency/F-01 closed；与 Lead/verify/HANDOFF 记录一致；**未发现全过/全关夸大**；§3 仍 OPEN=F-03/F-02/H3/29 FI/P0 等。**本评审确认该带限制关闭（用户签核）**；不代签"全过"；IR-06 → `CLOSED_WITH_LIMITATIONS (user signoff)`。
- **证据（抽查一致）**：C+2 clean Win11 正式/持久重启/真实包升级回滚（fix-482 E↔C+2 E2；同版本 0.1.0；`807e1c08`）；C+2 clean Linux VM 59/0/2（`24cfcc93`；run1 48/11 脚本 bug 留证；Ubuntu 24.04 cloud/TCG/离线；tar/deb 升级回滚 C+1→C+2→C+1、双 SBOM、零残留）；Rocky 10.3 33/0/1（原生 rpm/tar、`rpm -ivh`/`-V`、MITNC、SBOM 双路径、零残留；RHEL 10 等效）；Rocky 9.9 不支持（GLIBC_2.39/2.38/2.36 弱符号/静态 ELF 双证）；Fedora 43 C 28/0；C+2 release `51250121568`/9 项/Strict/audit/WSL rpm 23/clean-SDK/repair smoke/clean Win11 复核；E2 CI `51249876607` success；verify `33c65cbb` EV p14（ok9/stale4/missing1/drift4）/readiness c2（4/21/1/4/1/0）；C+2 冻结 `8a3d4a39` E2=be292d70；C/C+1 归档保留；B5 不入 C+2。
- **F-03 保持 OPEN（IR-08 FIXED_AWAITING_REVIEW）**：F-02 余项（硬断电/磁盘满/离线物理/clean Windows 升级回滚/arm64/Inno 完整）；H3-overnight（IR-24；今晚 22:00 C+2 worktree 8h；未启动）；29 FI（0/29；verify 执行计划/可执行项；不可执行项交用户签核，不默认 waiver）；P0（IR-01/02/03；GAP-03/07/25；GAP-25 整体/GL-11）；IR-22/F-06；IR-29/IR-30；独立/Lead 签核；**不写"F-03 全关"**。
- **新增**：**IR-29 [P2]**（D16 E-DOCTOR-MANIFEST vs F-02 Inno smoke `{app}` 用户文件保留口径；非构建缺陷；docs/smoke 对齐或接受；不阻断）；**IR-30 [P2]**（RHEL/Rocky 9/最低 glibc 2.39 用户文档：closure/HANDOFF/verify 已有，release notes/§18.8/README 未检出；建议补充；非阻断）。
- **D108/D109（用户决策，非我判定）**：服务器线路删除；Xtensa Tier 3 规划（不入 Gate-L/1.0 must、语言零改动）；Pure 安全双档/OQ-SEC；嵌入式 32 位优先；1.0 仍不完整；Gate-L 不变；IR-01/02/03 不因 D108/D109 改变。
- **计数（P9）**：**30 发现**；`CLOSED_BY_REVIEW` 14（P1 5/P2 9）；`CLOSED_WITH_LIMITATIONS (user signoff)` 1（IR-06 F-04）；**P0 0 关闭**；`FIXED_AWAITING_REVIEW` 4（IR-04、IR-08、IR-16、IR-22）；`PARTIAL` 4（IR-09/10/11/12）；`OPEN` 7（IR-01/02/03 P0；IR-24、IR-28、IR-29、IR-30 P2）；**F-03/F-02/H3/29 FI/P0 OPEN；F-01 closed；C+2 冻结非 release-ready/未发布；Gate-L NOT PASSED / 1.0 未完成 / NOT READY TO RELEASE / P0 不 waiver / L2**。

### P10 定稿：29 FI 结果、FI-FIND-01/02 定级、F-04/F-03 口径、C+2/C+3 与 P11 待命（2026-12-23 16:47–18:00；17:35 清单冻结/HOLD 解除后定稿）

> 详证：`independent-review-p10-fi-findings-2026-12-23.md`；候选 C §13；复评计划 §18；状态 v10。**P10 定稿：FI-FIND-01 P0/IR-31 OPEN；FI-FIND-02 P1/IR-32 OPEN；IR-30 → CLOSED_BY_REVIEW；IR-33 收窄（readiness DEFECT 0 未反映 2 gaps + F-04 L27/L44 残余）；F-04 CLOSED_WITH_LIMITATIONS 不变（非全过）；F-03/F-02 OPEN；F-01 closed；29 FI 15/11/2/1（非 29/29）；H3 今晚 22:00 已重排（未启动）；C+2 含 install.sh 缺陷 → 不可 release-ready/发布阻断；C+3 待定；D112/D113 冻结（不改 FI/F-04/F-03/C+2）；P11 待 repair+verify clean VM+C+3；不宣告 29/29/F-04 全过/Gate-L/1.0/发布；P0 不 waiver；L2。**

- **29 FI**：EXECUTED 15/PARTIAL 11/NEEDS_MAINLINE 2（E01/E02 P0）/NEEDS_DRILL 1（C03）；A 7/7；Linux clean VM 子集 49 PASS fix（首轮 4 FAIL 脚本 bug 留证）；B07 Rocky10 dnf PASS（SELinux Enforcing/AVC=0）；非 29/29；E01/E02 P0 待主线/H3（今晚 22:00）；C03 待窗口；Windows/物理/arm64/真实断电待 Lead/用户；不默认 waiver。
- **FI-FIND-01（D01）P0**（阻断；P0-loss/fault-injection 族；D01 P0 标记；不 waiver）：`install.sh` 升级/回滚不校验 payload；0 字节 `bin/lanc` 以 `--force` rc0 照装；`lanc --version`/doctor 无输出 rc0 → 静默损坏安装；有效包恢复；tar 级损坏已捕获；触发需 tar 有效但成员截断/篡改（无数据丢失）；关闭=P11（payload 校验 fail-closed + clean VM FI-D01 复测 + runner/FI 回归 + C+3 + verify/independent）。
- **FI-FIND-02（B08）P1**（F-02；不 waiver；非 P0）：Linux fresh ENOSPC 留半装（无 manifest）；`--uninstall`/`--force` 拒绝；手工 rm -rf；关闭=P11（失败清理/事务化或安全卸载/force + clean VM 复测 + C+3）。
- **F-04**：CLOSED_WITH_LIMITATIONS 不变（用户 16:1x 签核；P9 确认；非全过/非全关；限制 7 项）；§1.4/§3/§5 已更新；L27/L44 残余（H3「HOLD 取消/待重排」；P10「初步/未定稿/HOLD」）→ IR-33；F-03 不随之关闭。
- **F-03/F-02**：F-03 OPEN（IR-08 FIXED_AWAITING_REVIEW）；F-02 余项 OPEN；条件=F-02 余项/FI 修复复测/H3/29 FI/P0/GAP-25/GL-11/IR-22/F-06/IR-29/33/签核；不写"F-03 全关"。
- **IR 计数（定稿）**：33 发现；CLOSED_BY_REVIEW 15（P1 5：IR-05/07/15/20/26；P2 10：IR-13/14/17/18/19/21/23/25/27/30）；CLOSED_WITH_LIMITATIONS 1（IR-06）；P0 0 关闭；FIXED 4（IR-04/08/16/22）；PARTIAL 4（IR-09/10/11/12）；OPEN 9（P0 4：IR-01/02/03/31；P1 1：IR-32；P2 4：IR-24/28/29/33）。
- **readiness c2**：4/22/0/4/1/0；REL-07 PARTIAL；DEFECT 0 未反映 2 gaps → IR-33；release_gate_ready=false；C+2 非 release-ready。
- **H3/IR-24**：今晚 22:00 已重排（C+2 worktree 8h；manifest `h3` queued 17:3x；ends ~06:00；未启动）；E01/E02 P0 依赖；不伪造。
- **C+2/C+3**：C+2 冻结 E2=`be292d70`（源 F2b=`dee27428`；base C+1 E=`6881e9a3`）含 install.sh 缺陷 → 不可 release-ready/发布阻断；C+3 待 Lead/用户；C/C+1/C+2 归档保留；B5 不入；不静默改。
- **D112/D113**：17:1x/17:3x 定案并冻结（BOMB-APP6..8/BOMB-UI6/7 新 Must；设计稿未实现）；不改 FI/F-04/F-03/C+2；1.0 仍不完整。
- **P11 待命**：repair FI-FIND-01/02 → verify clean VM 复测 → C+3 → verify+independent P11；不代签、不写全过/发布；P0 不 waiver；L2。



| ID | 严重度 | 首期结论（摘要） | 当前状态 | 本轮复核要点（2026-12-22 17:2x） | Owner | 关闭条件（摘要） |
|---|---|---|---|---|---|---|
| IR-01 | P0 | Gate-L/1.0 不具备通过条件 | **OPEN** | readiness 31 项仍 `0/17/5/2/6/1`；open P0 三项；Gate-L `NOT_PASSED`；`release_gate_ready=false`；B4-R2/R3 仅增量 | 主线+Lead；用户定发布 | §7.1 全部满足 + 候选 C 复评 |
| IR-02 | P0 | GAP-03/07/25 仍 PARTIAL，证据不足，不得 waiver | **OPEN** | `22`/readiness 仍 `PARTIAL`；无新关闭证据；GAP-07 余项清单仍陈旧；B4-R4 WIP 未关闭 | 主线+Lead | 按 `22` 逐项关闭 + 候选 C 证据 |
| IR-03 | P0 | 29 例故障注入未执行；P0 损失无安装级证据 | **OPEN** | `verify-fault-injection-cases -NoWrite`：29 例/18 破坏性/11 只读、**executed=0**、覆盖桶不变；F-02 未交 | 修复/发布+Lead/用户（E-13/L-10） | 隔离环境执行 + P0 损失四类证据 + 回填 |
| IR-04 | P1 | 证据过期/未绑定候选 C；manifest 漂移；门日志未归档 | **PARTIAL** | M-02 已刷（manifest 66f84b78：69/95/226、conformance 块标 stale）；`regen -NoWrite`：14 项 **stale 12/ok 0/missing 2/drift 8**；conformance 仍 `4dd21e9`（65/77）；real-bench 仍 `30c05ef6`；elf `cde047e`；B4-R3 门 996.5s 仅记录、原始日志未归档；候选 C 未冻结 | 主线（M-01/M-07）+Lead（C/E-14）+verify | C 冻结 + 重生成（report commit==C；drift=0；stale=0）+ 原始日志/哈希归档 |
| IR-05 | P1 | Linux 宿主原生全量未跑；CI Windows-only；需 spike | **OPEN**（spike 静态已交；R4 首跑失败在 Preflight；新 run 待回填） | `afd2f32f` 提交 `linux-full` job（观察期 `continue-on-error: true`；LLVM 23.1.7/QEMU/OVMF/preflight/`cargo test --workspace`/skip 审计）+ A-02/A-03/A-04/A-06；**首跑 run `51025163299`（afd2f32f）：`linux-full` 失败在 Preflight——缺 `qemu-system-riscv64/32`（新版 Ubuntu/QEMU 拆包）；未进测试阶段（cargo test/ignored/上传 skipped），非绿**；`d78d3c94` 已修 apt 追加 `qemu-system-riscv` 并推送新 run（待回填）；B4-R5 继续；spike `c66d3ec9` 静态（76/924 + 45/657）；**无 Linux full 成功运行/测试结果** | 主线（新 run/剩余 A-*）+Lead/CI | Linux full job 在候选 C 实际跑绿（看 job 自身 conclusion + 无 FAILED/panicked + 跳过审计 + 工具版本 + 日志 artifact/run id）；观察期结束并复评；**preflight 失败/观察期 job 均不计通过** |
| IR-06 | P1 | 真机/干净 VM/Fedora/RHEL/离线/arm64 ENV_BLOCKED；GL-11d/GAP-31 OPEN | **OPEN / ENV_BLOCKED** | 环境未变（无板卡/干净 VM/Linux VM/离线/arm64）；readiness `GL11D-01/02/03/07/08`、`REL-05` ENV_BLOCKED；`GL11D-04` BLOCKED；GAP-31 OPEN；QEMU WIP 3/3 仅目标机 | 用户/Lead（环境/口径）+修复（干净 VM） | 实跑证据或明确记录 Gate-L 未过+后续环依赖；**不得写通过/真机** |
| IR-07 | P1 | F-01 SBOM/许可元数据仍 MIT（应 MITNC） | **FIXED_AWAITING_REVIEW**（F-01 `0ad68c9d` 已提交并独立复核；候选资产/Lead 接受待续；**未关闭**） | `0ad68c9d`：`sbom.ps1`→`LicenseRef-MITNC-1.0`（三处）；`make-rpm.py`→`License: LicenseRef-MITNC-1.0`；夹具→`MITNC-1.0 fixture`；`dist/stage/LICENSE` 复制仓库 LICENSE（hash `9D9CA130…` 相同）；stage SBOM concluded/declared=`LicenseRef-MITNC-1.0`。**独立复核**：`install-verify-artifacts -PackageDir dist/stage -NoWrite` → FINDINGS(3)：`file-hash-mismatch` LICENSE/sbom.spdx.json + `commit-mismatch`（manifest 9ccf705≠HEAD）；**无 license/sbom-license mismatch → F-01 MIT findings 清零**；残余属 F-03/IR-08。verify postf01（参考，非结论）：readiness `EVIDENCE_PRESENT=1`、DEFECT 5→4（REL-01 清除）、`license_sbom.mismatch=False`。**候选资产未重建、旧 dist/out 仍旧；未关闭** | 修复 AI（F-01 已交）+Lead/发布+verify | **候选资产重建/审计（F-03/IR-08）后**或 Lead/用户明确接受“F-01 以脚本+本地 stage 交付”后关闭；本评审不替其接受；`-Strict` 对候选资产无 mismatch；独立复评 |
| IR-08 | P1 | F-03 `dist/out` 与 `SHA256SUMS` 不一致/过期 | **OPEN** | `dist/out` 仍 12-12/13 旧文件；`SHA256SUMS` 12-19 3 行；无重建/新候选资产；上一轮独立哈希结论仍适用（deb 匹配、full/portable 不符、Inno 未列） | 修复/发布（F-03/F-05）+Lead | 候选 C 重建资产 + sums/provenance + `-ExpectCommit C -Strict` OK |
| IR-09 | P1 | 独立评审未闭环；本次 L2 受限只读；R-09/GAP-31 | **PARTIAL** | 本任务交付响应矩阵+复评计划+recheck（L2 只读）；仍无候选 C 复评、无各 owner 正式响应、无 L3；`GAP-31=OPEN`、`GL09-11 PARTIAL`/`GL11D-06 DEFECT` | Lead/用户（定级/接受）+评审员；各线响应 | Lead/用户接受 L2 范围；响应矩阵→候选 C 复评；发布级声明前补执行级 L2/L3 |
| IR-10 | P2 | 当前候选 CI/Release/门运行不可独立核验 | **PARTIAL** | R-06 已落盘（`66f84b78`/`e7249d7e`）；B4-R4 门 912.6s/1749/0/6/146 记录；**R4 CI run `51025163299`（afd2f32f）**：`linux-full` 失败 Preflight；`mainline` 文档记 Windows/ubuntu/arm matrix 首跑绿（含 R-06 docs step）——**未独立核验（无 gh/token）**；新 run 待回填；原始门日志未归档；F-05 provenance 未做 | Lead/主线（回填/归档）+用户（E-11） | 候选 C 的 CI/release run id/commit/结论 + 原始日志/工件归档 + 独立核对；Linux full 自身 conclusion 绿才算 |
| IR-11 | P2 | 18 §1 BI 25 vs 32；R-06/termcheck/CI 未收 | **PARTIAL**（18/BI/R-06 已落盘，待复评） | `18 §1` 已修（`fd97a71b`）；18 §7 补 6 `user_*`（`33489e7d`）；独立复跑 `contract-bi` **0 fail/0 warn/3 info PASS**；R-06 已落 `check.ps1`/`ci.yml`（`66f84b78`）；`contract-all -CheckOnly` **fail=0/warn=2/info=5**（warn=`termcheck` + `binary_stale`，后者因 B4-R4 WIP 源 17:22 新于 lanc 13:12；已提交 HEAD 下为 warn=1）；BI 单一源仍只读对照；R-03 未决；R-06 CI 实跑未回填 | Lead（18/BI 决策）+主线（CI/termcheck） | 18/BI 一致保持；R-06 CI 实跑通过并回填；`contract-all` 复跑；R-03/BI 单一源决策；复评 |
| IR-12 | P2/P3 | 22 GAP-07 余项、manifest gate 文本、release notes、历史标签口径滞后 | **PARTIAL** | **F-07 已修**：`3a46d68e` 重写 `release-notes-1.0.md` 为 2026-12-22 草案（MITNC/D48/Gate-L 未过/无发布/1.0 未完成/观察期未绿/ENV_BLOCKED/L2 NOT PASSED/F-03/回滚未演练/不写已发布可用；删待修 F-07）；`manifest` 已随 `d78d3c94`/`72b245ad` 更新 round B4-R5、stage、`linux_full_ci` 块；**仍陈旧**：`gates.gate_l`（2530 字，仍含“第 157 轮…撤销/派生/UserPtr…⬜”“仍缺机器可读文法…”）、`open_p0` 长文本（GAP-07 仍写缺 UserPtr 等）/`open_p1`=22、`22` GAP-07 余项（仍含 `user_slice_addr`/32 位/重叠检测；无 R13–R16）、`22` GAP-31 ⬜、历史 v0.x/dev-latest 标签未在发布说明说明 | Lead（22/17/manifest/口径）+主线（22/manifest） | 刷新 22 GAP-07/GAP-31、manifest `gate_l`/`open_*`；历史标签说明；复评 diff |
| IR-13 | P2 | 桌面 HTML 落后于提交后教程（重建 292,758 vs 桌面 292,608） | **CLOSED_BY_REVIEW**（P2；docs `604a927f`） | docs `604a927f` 已提交：教程/`14`/README、HTML 记录、`gl-05-manual-verify` 26/26、`gl-05-tutorial-blocks` 19/19、QEMU 3/3、D0.5（8 模块/42 tests/2,287 行）。**独立复评（17:57）**：从 `604a927f` 取出教程 md 临时重建 → **303,194 B / `fa3dd66fc5689719…`**；桌面 HTML **303,194 B / `fa3dd66f…` @17:26:28** → **MATCH**；docs 记录写 303,194/`fa3dd66f…`。证据生成于 17:26（git_head `d965d547`，早于 docs 提交）但内容与提交 md 一致；候选 C 建议重跑绑定 commit | docs-delivery（已交）+Lead 复核 | **已满足**（hash/记录/提交复评通过；P2 文档项）；GL-05/06 仍未完成（≠关闭 GL-05/06）；候选 C 重跑证据绑定 commit 为佳 |
| IR-14（新增） | P2 | **HANDOFF 出现 8 份重复副本**；`a98a3839` 去重后又于 `d78d3c94` **二次复现**（5 份/265 行） | **CLOSED_BY_REVIEW**（P2；二次复核 17:57） | `d78d3c94` 追加 4 份旧副本后：265 行/5 H1/19,821 字符（已报 Lead）；Lead `60742ee8` 再次去重 + `cd285e26` AGENTS 规则（禁止追加旧副本）；现 **57 行/4,490 字符/1 个 H1**，含 R4 收口/Linux 首跑/IR-05/07/13/14；F-01 状态行为 17:56 前快照（“正在修/持锁”；`0ad68c9d` 已提交）→ 建议 Lead 刷新；17:57 只读复核通过 | Lead（已修）+主线遵守规则 | 已满足结构/去重/当前轮一致；**再追加旧副本即重开 IR-14** |

## 1. 逐条明细（结论/证据/关闭条件/复评方式/依赖）

### IR-01 [P0] Gate-L/1.0 不具备通过条件 — `OPEN`
- **首期结论**：17 §3.6.2 #4 未满足；#1/#3/#5/#6/#7/#8/#9 部分/未验；Gate-L 组成（GL-04b/e/f、GL-08、GL-09/10/11、GL-05/06/07、COMMON-01、§18.8、独立评审）未全过；结论 **NOT PASSED / NOT COMPLETE / NOT READY**。
- **复核**：`verify-release-readiness -NoWrite`（17:22）head=`d965d547`：`open P0: GAP-25, GAP-07, GAP-03`；`GAP-31: OPEN`；checks `total=31 EVIDENCE_PRESENT=0 PARTIAL=17 MISSING=2 ENV_BLOCKED=6 BLOCKED=1 NOT_RUN=0 DEFECT=5`；`release_gate_ready=false`；`17 §3.6.2 #4` 仍“P0 未关闭”；`manifest.gates.gate_l=NOT_PASSED`。B4-R2（`a76930d7`+`008a7da8`；1749/0/6/146/913.2s）与 B4-R3（`66f84b78`+`e7249d7e`+`45c11e59`；含新步骤 996.5s；crates 零改动）是增量/非 P0 轮，**不改变 P0/Gate-L 结论**。
- **关闭条件**：`independent-review-report-2026-12-22.md` §7.1 全部满足；候选 C 上 17 §3.6.2 九条全过；P0 关闭；GL 组成逐项证据；复评确认。**P0 不得 waiver**。
- **复评方式**：候选 C 冻结后全量复核（see `independent-review-rereview-plan-2026-12-22.md`）；不因 B4 轮次推进/文档刷新关闭。
- **依赖**：主线、修复、docs、verify、Lead、用户（环境/定级/发布）。

### IR-02 [P0] P0 GAP-03/07/25 仍 PARTIAL；关闭证据不足 — `OPEN`
- **复核**：`verify-release-readiness` 仍 `GAP-25/07/03 = PARTIAL`、`open_p0=[GAP-25,GAP-07,GAP-03]`；`22` L43/L47/L65 仍“🟡 部分”；`22` GAP-07 余项仍含已完成项（`user_slice_addr`/32 位/重叠检测；未反映 R13–R16）；GAP-31 仍 ⬜；B4-R4 WIP 未形成关闭证据；**未发现把 PARTIAL 写成已关闭**。
- **关闭条件**：按 `22` 各 GAP 关闭条件逐项（GAP-03 并发/ISR/SMP/litmus 等；GAP-07 页表/CR3/validate/EFAULT/DMA/解映射/任务重启等；GAP-25 Linux 全量/parser 等价/真机/独立评审/H2、H3 长跑）提供候选 C 上代码/测试/证据；`22` 状态更新为关闭并复核。**P0 不得 waiver**。
- **复评方式**：逐 GAP 关闭证据矩阵 + 抽样复跑（独立环境/窗口）+ 审计；候选 C。
- **依赖**：主线、Lead、用户（环境/排期，不含 waiver）。

### IR-03 [P0] P0 损失未验证；29 例故障注入未执行 — `OPEN`
- **复核**：`verify-fault-injection-cases -NoWrite`（17:22）：`cases=29 destructive=18 read_only=11 executed=0`；覆盖桶同首期（`NONE=9`、`MANUAL_PLAYBOOK_ONLY=5`、`PARTIAL_D61_SMOKE_ONLY=1`、`PARTIAL_SCRIPT=4`、`PARTIAL=2`、`PARTIAL_TEST_SUITE=2`、`READONLY_AUDIT_AVAILABLE=6`）；F-02 未交；无 clean VM/回滚/离线/升级证据。
- **关闭条件**：隔离 VM/快照（E-13/L-10）执行故障注入（至少 P0 损失四类：数据损坏/静默错值/无法启动/无法回滚）；证据（环境/资产/命令/输出/结论）归档；失败即阻断；未执行不写通过；P0 损失不得 waiver。
- **复评方式**：核对执行记录/日志/资产 commit；独立抽检；候选 C。
- **依赖**：修复/发布线、Lead/用户（窗口/环境）、verify（复核）。

### IR-04 [P1] 证据过期/未绑定候选 C；manifest 漂移；门日志未归档 — `PARTIAL`
- **进展（已落盘）**：`66f84b78`/`e7249d7e` M-02 刷新：manifest commit `66f84b78`、tests 1749、grammar 69/17/11/5/95（85+10）、groups 226、新增 conformance 块（108+118=226；标注 stale/M-01 待重生成）、`evidence_reports` 标 stale；`r06` 文档记录全量门（含新步骤）996.5s/1749/0/6/146/EVIDENCE OK。
- **复核（17:22 `-NoWrite`）**：`verify-evidence-regen-plan`：items=14、**stale=12、ok=0、missing=2**（EV-H3-OVERNIGHT/EV-SBOM-LICENSE）、**drift=8**：manifest grammar 69 vs conformance 65；samples 95 vs 77；conformance commit `4dd21e9`；real-bench/release `30c05ef6`；linux-host-audit `30c05ef6`；elf `cde047e`；manifest.commit `66f84b78` vs candidate `d965d547`。**证据仍全部早于当前树；候选 C 未冻结；原始门日志仍未归档（仅台账/commit/文档记录）；未重跑门**。
- **关闭条件**：Lead/主线冻结候选 C；重生成 conformance/real-bench/H2/H3/elf-repro/linux-audit/evidence-counts 等（报告 `commit/git_head==C`；drift=0；stale=0；missing 清零）；manifest 与报告一致；门/CI 原始日志归档（路径/哈希）；M-07 脚本绑定；复评核对。
- **复评方式**：核对 C、文件 commit/时间/字段；抽样重跑（独立环境/窗口）；`verify-evidence-regen-plan -CandidateCommit C -NoWrite`；`readiness` 复跑。
- **依赖**：主线（M-01/M-07）、Lead（C/E-14）、verify（复核）、修复（F-01/F-03 资产）。

### IR-05 [P1] Linux 宿主原生全量未执行 — `OPEN`（spike 静态已交）
- **进展**：verify 三期 `c66d3ec9`：`linux-test-portability-spike-2026-12-22.md` + scan JSON（76 lanc 测试文件/924 tests + 45 其他/657 tests + 单元；A-01..A-14 适配清单；Linux full v1 最小定义）——**静态、未执行**；B4-R4 WIP：`ci.yml` 新增 `linux-full`（ubuntu、Rust 1.100.1、LLVM 23.1.7、QEMU/OVMF、preflight、`cargo test --workspace`；**观察期 `continue-on-error: true`；未提交/未跑；注释自述“不计入 GAP-25/L-01/1.0”**）；`crates/lanc/tests/{checks,cli}.rs` 小适配（A-02/A-03）WIP。
- **复核**：无任何 Linux 宿主原生全量运行/日志/run id；`readiness` `GL11D-07` ENV_BLOCKED、`REL-03` PARTIAL、`linux_full_suite=false`；本地 QEMU/Alpine/cross-build ≠ Linux full。
- **关闭条件**：Linux full job 在候选 C 上实际运行并绿（或等价独立 Linux 环境）；A-02..A-06 等适配提交；**显式 skip/跳过计数审计**；日志/工具版本/commit/run id 归档；观察期结束并复评；GAP-25 余项一并关闭。**不得用观察期/continue-on-error 或静态扫描充“通过”**。
- **复评方式**：核对 CI run/日志/跳过审计；独立环境抽样；候选 C。
- **依赖**：主线（适配/首跑）、Lead/CI、verify。

### IR-06 [P1] 真机/干净 VM/Fedora/RHEL/离线/arm64 未验；GL-11d/GAP-31 OPEN — `OPEN`（ENV_BLOCKED）
- **复核**：环境未变（`env-audit`：无 WSL/Docker/Linux VM/板卡/干净 VM/离线/arm64；QEMU 在 `C:\Program Files\qemu`）；`readiness`：`GL11D-01/02/03/07/08`、`REL-05` ENV_BLOCKED，`GL11D-04` BLOCKED；`GAP-31=OPEN`；`22` L71 仍 ⬜；QEMU 示例验证（WIP 3/3，目标机）不改变此边界。
- **关闭条件**：环境实跑（x86_64 真机+UEFI、Cortex-M/SBC、SMP/DMA/IOMMU、干净 Windows VM、Fedora/RHEL、干净 Linux、离线、arm64、多机）证据；或用户/Lead **明确记录** Gate-L 未过 + 后续环依赖（不写“真机全验/环境通过”）；QEMU/UEFI 仿真仅补充，**不得称真机**。
- **复评方式**：核对环境实跑记录/日志；或核对 Lead/用户书面口径；**P0 不 waiver、未验不写通过**。
- **依赖**：用户/Lead（环境/口径）、修复/发布（干净 VM）、主线（仅 QEMU 补充）、verify（审计）。

### IR-07 [P1] F-01 SBOM/许可元数据仍 MIT — `FIXED_AWAITING_REVIEW`（F-01 `0ad68c9d`；未关闭）
- **修复**：`0ad68c9d`（修复 AI 463）：`dist/sbom.ps1` 三处 → `LicenseRef-MITNC-1.0`；`make-rpm.py:67` → `License: LicenseRef-MITNC-1.0`；`install-smoke.ps1:57` → `MITNC-1.0 fixture`；`dist/stage/LICENSE` 复制仓库 LICENSE（SHA256 `9D9CA130…` 相同）；stage SBOM concluded/declared=`LicenseRef-MITNC-1.0`；删 `待修` F-01；证据 `docs/l6/repair-463-*`、`acceptance-18.8` §0.4。
- **独立复核（17:56–17:57，只读）**：直读上述文件均已 MITNC；stage LICENSE hash = 仓库 LICENSE；stage SBOM = MITNC；`scripts/install-verify-artifacts.ps1 -PackageDir dist/stage -NoWrite` → **FINDINGS(3)：`file-hash-mismatch` LICENSE/sbom.spdx.json + `commit-mismatch`（stage manifest 9ccf705≠HEAD）；无 `license-mismatch`/`sbom-license-mismatch` → F-01 MIT findings 清零**；残余 hash/commit = 旧 stage/未重建 → F-03/IR-08。参考（verify 非结论）：`verify-release-readiness-postf01.json` `EVIDENCE_PRESENT=1`、DEFECT 5→4（REL-01 清除）、`license_sbom.mismatch=False`。
- **未关闭原因**：候选资产未重建（旧 `dist/out` 仍旧 MIT/旧 commit）；`-Strict` 对候选资产未跑；Lead 指示“未由你复评前仍按已修待复评、不要直接关”；F-01 元数据核心已修，是否以“脚本+本地 stage”范围接受关闭由 Lead/用户决定（本评审不代签）。
- **关闭条件**：F-03/IR-08 候选资产重建与 `-Strict` 审计后（或 Lead/用户明确接受 F-01 范围）；独立复评；候选 C。
- **复评方式**：直读 dist/解包候选资产 + `install-verify-artifacts -Strict` + readiness 复跑。
- **依赖**：修复 AI（已交）、Lead/发布（候选资产）、verify。

### IR-08 [P1] F-03 `dist/out` 与 `SHA256SUMS` 不一致/过期 — `OPEN`
- **复核**：`dist/out` 文件仍 12-12/12-13；`SHA256SUMS` 12-19（3 行/324 B）；无候选资产重建/新 sums；上一轮独立哈希（deb 匹配；full `8dfcfb91…` vs `ac758e5f…`；portable `f0f7f60f…` vs `baee3aba…`；Inno 未列）对象未变，结论仍适用；`REL-02` DEFECT。
- **关闭条件**：候选 C 重建 full/portable/deb/rpm/Inno/tar 与 `SHA256SUMS*` 一致；`install-verify-artifacts -ExpectCommit C -Strict` OK；provenance（F-05）/审计步骤（F-06）；清理/归档旧 `dist/out`；复评。
- **复评方式**：独立复算哈希 + 审计脚本 + 解包/禁用内容检查；候选 C。
- **依赖**：修复/发布（F-03/F-05/F-06）、Lead（C）、verify。

### IR-09 [P1] 独立评审未闭环；R-09/GAP-31 — `PARTIAL`
- **进展**：本任务（task-9）交付：响应矩阵（本文件）、复评计划、recheck（L2 只读独立核验）；首期报告 `bf31096b` 已提交；verify 事实索引 `c66d3ec9` 提供（非结论）。
- **复核**：仍无候选 C；无各 owner 正式响应（本矩阵尚未由被评方填写）；无复评；无外部 L3；`GAP-31=OPEN`、`GL09-11 PARTIAL`、`GL11D-06 DEFECT`；L2 局限未变（本评审未跑 cargo/QEMU/VM/构建；无独立环境构建/全量复现；非第三方）。
- **关闭条件**：Lead/用户明确接受本次 L2-read-only 范围（或不接受→补执行级 L2/L3）；各 owner 填响应矩阵；候选 C 冻结后复评；发布级/对外“独立验证完成”声明前建议 L3 或执行级 L2；`GAP-31`/R-09 由 Lead/用户签核。
- **复评方式**：按 `independent-review-rereview-plan-2026-12-22.md` 执行；复评报告注明级别/限制/未覆盖；**不得把 L2 受限写成审计级完成**。
- **依赖**：Lead/用户（定级/接受）、各线（响应）、评审员。

### IR-10 [P2] 当前候选 CI/Release/门运行不可独立核验 — `PARTIAL`
- **进展**：R-06 已落盘（`66f84b78`/`e7249d7e`）：`check.ps1` blocking Step + `ci.yml` Windows step；`r06` 文档/commit 记录全量门 996.5s/1749/0/6/146/EVIDENCE OK；B4-R3 状态/21/台账回填。
- **复核**：**CI 实跑未回填**（`r06` 自述“CI 实跑未回填前不宣称 CI 已绿”；HANDOFF：B4-R1/R2/R3 等推送后 CI 待回填；无 gh/token）；B4-R4 门在跑（cargo/lanc/QEMU；快照时未出）；B4-R1/R2/R3 原始门日志未归档；`release.yml`/`ci.yml` 当前候选未核验；F-05 provenance 未做。
- **关闭条件**：候选 C 的 CI run id/commit/结果（Windows 全量 + 新 docs step；Linux full 观察期另计）与 release run/dev-latest digest 记录；门/CI 原始日志归档；E-11（gh/token）或 Lead 提供等价核验；复评。
- **复评方式**：核对 run 记录/日志/哈希；无 gh 时不写“live CI 通过”。
- **依赖**：Lead/主线（回填/归档）、用户（E-11）。

### IR-11 [P2] 18/BI/R-06/termcheck 收口 — `PARTIAL`（18/BI/R-06 已落盘，待复评）
- **已落盘**：`fd97a71b` 修 18 §1 25→32；`33489e7d` 18 §7 补 6 `user_*`；独立复跑 `contract-bi -CheckOnly` = **0 fail/0 warn/3 info PASS**（17:22，2.4s）；`66f84b78` R-06 最小 CI 接入（`check.ps1` blocking Step：contract-all -CheckOnly + manual-verify + manual-tutorial-check；`ci.yml` Windows step）；全量门含新步骤 996.5s（记录值）；`33489e7d` D0/QEMU 未提交 WIP（D0 8 文件/2,287 行/42 tests 为 WIP 静态计数；QEMU 3/3 为 WIP 未提交；均未复评/未验证）。
- **复核**：独立复跑 `contract-all -CheckOnly`：**fail=0 / warn=2 / info=5**（17:22，9s）——warn=`shipped_not_in_help_termcheck`（R-03 开放）+ `binary_stale`（`target/debug/lanc` 13:12:11 旧于 B4-R4 WIP `crates` 源 17:22:11；已提交 HEAD `d965d547` 下为 warn=1）；`contract-cli`：15 子命令/34 长选项一致，`termcheck` 仍不在 help；R-04 BI 单一源仍“只读对照 + 人工维护 03/18”（未生成化）；R-06 **CI 实跑待回填**；`contract-ci.ps1` 聚合/`-StrictBi` 未接入。
- **关闭条件**：保持 18/BI 一致（`contract-bi` 0 fail/0 warn 保持；`contract-all` 复跑记录）；R-06 CI 实跑通过并回填（含新 step）；R-03（termcheck help 或白名单+文档）/R-04（BI 单一源方案）由 Lead/主线决策落地；候选 C 复评。
- **复评方式**：只读复跑 contract-all/contract-bi；核对 CI run/日志；核对 18/BI 一致性；候选 C。
- **依赖**：Lead（18/BI/R-03 决策）、主线（CI/termcheck）、docs（脚本/证据）。

### IR-12 [P2/P3] 状态/文档滞后与历史记录口径 — `PARTIAL`
- **复核（17:2x）**：`manifest.gates.gate_l`（2530 字）仍含“第 157 轮…撤销/派生/UserPtr…⬜”“仍缺机器可读文法/判定规则/失败最小化归档/目标机运行/CI 实跑/Linux/ELF 宿主产物哈希…”等陈旧/自相矛盾表述；`open_p0` 长文本仍写 GAP-07“仍缺撤销/派生、UserPtr/UserSlice…”（R27/R34 等已落）与 GAP-25 旧余项；`open_p1`=22；`stage=B4-R3/40`（未随恢复更新 B4-R4）；`22` GAP-07“仍缺”列表仍含已完成项（`user_slice_addr`/32 位/重叠检测；无 R13–R16）；`22` GAP-31 仍“⬜”；`release-notes-1.0.md` 仍 2026-12-12 草案；历史 tags `v0.1.0`–`v0.5.0`/`dev-latest` 未在发布说明区分。
- **新增**：IR-14（HANDOFF 8 重副本）见下。
- **关闭条件**：Lead/主线按当前事实刷新 22 GAP-07 余项/GAP-31、manifest `gate_l`/`open_*`/stage、release notes（F-07）、历史标签口径；复评 diff/一致性。
- **复评方式**：只读 diff/字段核对；候选 C 收口时复核。
- **依赖**：Lead、主线、docs（F-07 发布说明）。

### IR-13 [P2] GL-05 桌面 HTML 落后于提交后教程 — `CLOSED_BY_REVIEW`（P2；docs `604a927f`）
- **修复**：docs `604a927f`（17:56 前）：教程 §9.2/§9.4/§11/§12 + `14`/README 更新；桌面 HTML 重建 **303,194 B/`fa3dd66fc5689719…` @17:26:28**；`gl-05-manual-verify` 26/26、`gl-05-tutorial-blocks` 19/19、QEMU 3/3（`BLM`/`BLASM`/`BLBV`，目标机）、GL-06 D0.5（8 模块/42 tests/2,287 行）同提交；docs 记录写 303,194/`fa3dd66f…`。
- **独立复评（17:57）**：从提交 `604a927f` 取出 `docs/manual/00-零基础教程.md`（内容 md）临时重建 → **303,194 B / `fa3dd66fc5689719…`**；桌面 HTML → **303,194 B / `fa3dd66f…`** → **MATCH=True**；核对 docs 记录/证据/提交。**证据生成于 17:26（`git_head=d965d547`，早于 docs 提交）但内容与提交 md 一致**；建议候选 C 重跑绑定 commit（不阻断 IR-13 关闭）。
- **判定**：**关闭（P2 文档项）**；不代表 GL-05/06 完成（仍缺干净环境/≥5k/生成式等；GL-05/06 未关闭）。**不改变 Gate-L/P0**。
- **Owner**：docs-delivery（已交）、Lead 复核。**复评方式**：committed-md 重建 hash 比对（已做）；候选 C 复核。

### IR-14（新增，task-9 复核）[P2] HANDOFF 重复副本 — 两次复现、两次去重后 `CLOSED_BY_REVIEW`（P2）
- **第一次（17:2x）**：`HANDOFF.md` 472 行/81,318 字符/8 个 H1；副本含 “B4-R2 进行中/B4-R3 进行中/暂停中”等旧状态。Lead `a98a3839` 去重 → 52 行/1 H1（17:35 复核通过）。
- **第二次（17:52 `d78d3c94`）**：主线 B4-R4 收口又追加 4 份 17:31 旧副本 → **265 行/5 H1/19,821 字符**（第 1 份含 R4 收口/Linux 首跑，后 4 份仍写“B4-R4 恢复/WIP”“截至 17:31 未见修复提交”）；已报 Lead（17:56）。Lead `60742ee8` 再次去重 + `cd285e26` 在 AGENTS 加“禁止追加/复制旧副本、整份替换”规则；`72b245ad` 后仍单份。
- **复核（17:57–17:58；提交后 18:00 再核）**：`HANDOFF.md` **57 行 / 4,795 字符 / 1 个 H1**；含 17:20 恢复、R4 收口/Linux 首跑/新 run 待回填、IR-05/07/13/14、L2、维护约定；**F-01 行已由 `72b245ad` 刷新为“F-01 已提交 `0ad68c9d` … 待 verify/independent 复评”**（`60742ee8` 版曾为“正在修/持锁”快照）；旧副本仅 git 历史；**只读复核通过**。
- **判定**：**`CLOSED_BY_REVIEW`（仅 P2 文档项）**；**再追加旧副本即重开**；不代表 P0/P1/Gate-L 进展。
- **Owner**：Lead（已两次去重）+ 主线（须遵守 AGENTS 规则）。**复评方式**：只读行数/H1/状态一致性核对（已做）。

## 2. 不做/不能做（边界）

- **不 waiver**：P0 GAP-03/07/25、P0 损失/故障注入**不得 waiver**；本矩阵不记录任何 P0 waiver/接受风险。
- **不替被评线宣布**：`FIXED_AWAITING_REVIEW`/`PARTIAL` 不等于关闭；本矩阵 **2 项** `CLOSED_BY_REVIEW`：**IR-13（P2，桌面 HTML 同步）、IR-14（P2，HANDOFF 去重）**；**首期 13 项中仅 IR-13（P2）关闭；全部 P0/P1 与其余首期项均未关闭**（IR-07 F-01 为 `FIXED_AWAITING_REVIEW`，未关闭）。
- **不写未验证**：未跑环境（Linux full/真机/干净 VM/Fedora/RHEL/离线/arm64/故障注入）保持未验/ENV_BLOCKED；无 gh/token 不写 live CI 通过；QEMU/观察期 job 不写成 Linux full/真机。
- **不改被审对象**：本矩阵为独立评审文件；未修改 HANDOFF/manifest/22/18/dist/docs/manual/dogfood/ci/check 等。
- **级别**：本矩阵/recheck 为 L2 只读后续；非执行级 L2、非 L3；不由本评审关闭 GAP-31/R-09。

## 3. 待被评方响应（供填写；复评前必须）

| 发现 | Owner | 响应（修复 commit/证据/边界/拒绝理由） | 状态 | 复评结论 |
|---|---|---|---|---|
| IR-01..IR-14 | 主线/修复/docs/verify/Lead | 待填 | 本矩阵状态 | 待候选 C 复评 |

> 建议 Lead 在下一轮/窗口把本矩阵分发给各 owner 逐条响应；响应需带 commit/证据/命令；拒绝需写理由与影响面。P0/P1 未闭环前不得签核 R-09/Gate-L。

## 4. 需 Lead/用户决策（与首期 §9 一致 + 本轮新增）

1. **L2/L3 定级**：接受本次独立评审为 **L2 只读**（含本矩阵/复评计划/recheck）并记录限制，还是补执行级 L2/外部 L3（对外发布前建议 L3 或执行级 L2）？R-09/GAP-31 如何签核？
2. **P0 不 waiver**：GAP-03/07/25、P0 损失/故障注入保持不得 waiver；是否同意复评前不签核任何“Gate-L 通过/1.0 完成/可发布”？
3. **F-01 优先**：修复 AI 已恢复；F-01 何时交？F-02/F-03/F-05..F-07 顺序；F-04/故障注入需 L-10/E-13 环境。
4. **Linux full/CI**：B4-R4 的 linux-full 观察期 job 何时首跑？观察期转门禁条件（连续绿/跳过审计/日志）；R-06 CI 实跑回填；gh/token（E-11）。
5. **候选 C 冻结 + 证据重生成窗口（E-14）** + 复评触发（见复评计划）。
6. **文档卫生**：Lead 是否去重 HANDOFF（IR-14）并在候选收口刷新 22/manifest/release notes（IR-12）；docs 重建 HTML（IR-13）。
7. **环境**：真机/干净 VM/Fedora/RHEL/离线/arm64/多机（用户提供或记录 Gate-L 未过+后续环依赖）；**不得写通过**。
8. **BI 单一源/R-03 termcheck**：接受“只读对照+人工维护”还是做生成式/白名单；BI 是否纳入 `-StrictBi`/CI。

## 5. 关联

`independent-review-recheck-2026-12-22.md`（只读复核记录）、`independent-review-rereview-plan-2026-12-22.md`（候选 C 复评计划）、`independent-review-response-status-2026-12-22.json`（机读状态）、首期 `independent-review-report-2026-12-22.md`/`independent-review-findings-2026-12-22.json`/`independent-review-plan-2026-12-22.md`；verify 事实索引 `docs/l9.5/verify-evidence-package-index-2026-12-22.md`（事实/路径；结论以本评审为准）。

---

## P11 复核：C+3/E4 本地重打交付、10 项审计与 FI-FIND-01/02 闭合意见（2026-12-23 19:58–20:35）

> 详证：`independent-review-p11-c3-e4-2026-12-23.md`；状态 v11；候选 C §14；复评计划 §19。结论：**P11 复核通过（限于 C+3/E4 交付面 10 项/clean VM/FI-FIND-01/02 闭合意见）**；**不代签/不写全过/发布；P0 不 waiver；L2**。

### P11 状态表（37 发现；v11）

| 状态 | 计数 | 发现 |
|---|---|---|
| CLOSED_BY_REVIEW | **19** | P0 1：IR-31；P1 6：IR-05/07/15/20/26/32；P2 12：IR-13/14/17/18/19/21/23/25/27/30/33/34 |
| CLOSED_WITH_LIMITATIONS (user signoff) | 1 | IR-06（F-04；非全过） |
| FIXED_AWAITING_REVIEW | 4 | IR-04/08/16/22 |
| PARTIAL | 4 | IR-09/10/11/12 |
| **OPEN** | **9** | **P0 3**：IR-01/02/03；**P1 1**：IR-36；**P2 5**：IR-24/28/29/35/37 |

### P11 关键判定

| 项 | 判定 |
|---|---|
| E4 身份/范围 | `9b504a93`；E3 `f989ef49` 作废；E2→E4 17 文件；E3→E4 仅 `crates/lanc/tests/checks.rs` test-only（+82/−11）；install.sh=`38645def…`；无 B5 产品/其他 crates/CI；B5 非祖先 |
| E4 CI | run `51314533415` = completed/success（event=push；branch=candidate-c3；head=9b504a93）——**P11 API 200 独立确认**；E3 CI 红作废 |
| 归档/10 项 | `Man大文件\candidate-c3-9b504a93`：10 项=6 包+install.sh+SHA256SUMS(6)+SHA256SUMS-linux(4)+local provenance；P11 独立复算 ARCHIVE 10/10、sums 6/4、tar commit=E4/无 installer、full 477/464/454/uuid9；Strict 归档/audit OK；**非 GHA、run_id=local、未上 dev-latest** |
| clean VM | **19/19 PASS**（E4 tar `dc6e629c` + 交付 install.sh `38645def`；离线 Ubuntu 24.04.5；F1/F2 主链；D4 user-keep 闭环；ENOSPC/clean-partial/升级回滚/零残留） |
| readiness | c3 33 checks **4/24/0/4/1/0**（DEFECT 0；REL-08/09 PARTIAL→P11 闭合意见；C+2 保留 DEFECT 2）；gate_l NOT_PASSED；C+3 非 release-ready |
| **FI-FIND-01（P0/IR-31）** | **CLOSED_BY_REVIEW**（修复+交付 hash+E4 CI+clean VM 19/19+审计+独立核；残余限制逐项；非全过/非 waiver） |
| **FI-FIND-02（P1/IR-32）** | **CLOSED_BY_REVIEW**（真 220MB ENOSPC 自动清理、D4 user-keep、clean-partial、零残留；残余限制） |
| IR-33 / IR-34 | CLOSED_BY_REVIEW（F-04/readiness 同步；E4 覆盖证据齐全；不新增 E5；不冒充 GHA） |
| **IR-35 [P2] OPEN** | 本地重打边界：非 GHA/同机构建；Linux musl 交叉+C+2 LLVM；Windows 资产新 hash 未 clean Win11；C+3 Rocky/RHEL/Fedora 未复测；clean-SDK env 代理 |
| **IR-36 [P1] OPEN** | **C+2 归档+audit `SHA256SUMS` 18:23:25 被改为 6 行（含 install.sh；C+2 无 install.sh）；ARCHIVE-SHA256 bad=1（原 88ff6f05/514）；provenance 旧哈希；“C+2 归档未动”不实**；原 5 行 CRLF 514B 可还原；其他 C+2 文件/C+1/C 未变 |
| **IR-37 [P2] OPEN** | verify E3 期元数据残留（clean-vm JSON candidate/trigger `E4=f989ef49`；readiness c3_progress；runbook 未标作废；md/审计实际为 E4） |
| IR-28 | E4 本地 checks run1 flake（`no_alloc_rejects_indirect_calls`）→ run2 干净；E4 CI 绿；保持 OPEN |
| F-04/F-03/F-02 | F-04 CLOSED_WITH_LIMITATIONS 不变；**F-03/F-02 仍 OPEN**；F-01 closed |
| 29 FI / H3 | 17/12/0/0（E01 EXECUTED/E02 PARTIAL）；H3 今晚 22:00 未启动；非 29/29；P0 不 waiver |
| C+2 / C+1 / C | C+2 保留缺陷候选（**IR-36 还原前完整性存疑**）；C+1 9/9 完好；C 未变 |
| 总判定 | **Gate-L NOT PASSED；1.0 未完成；C+3 未冻结/未 release-ready/未发布；无发布；P0 不 waiver；L2** |

---

## P12：IR-36 还原/闭环复核、IR-37 更正、IR-35 边界与 C+3 冻结建议（2026-12-23 20:08–20:45）

> 详证：`independent-review-p12-ir36-ir37-ir35-2026-12-23.md`；状态 v12；候选 C §15；复评计划 §20。**不代签/不写 C+3 release-ready/发布/全过；P0 不 waiver；L2**。

### P12 状态表（37 发现；v12）

| 状态 | 计数 | 发现 |
|---|---|---|
| CLOSED_BY_REVIEW | **21** | P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/**36**；P2 13：IR-13/14/17/18/19/21/23/25/27/30/33/34/**37** |
| CLOSED_WITH_LIMITATIONS (user signoff) | 1 | IR-06（F-04；非全过） |
| FIXED_AWAITING_REVIEW | 4 | IR-04/08/16/22 |
| PARTIAL | 4 | IR-09/10/11/12 |
| **OPEN** | **7** | **P0 3**：IR-01/02/03；**P2 4**：IR-24/28/29/**35**；P1 0 |

### P12 关键判定

| 项 | 判定 |
|---|---|
| **IR-36 [P1]** | **→ CLOSED_BY_REVIEW**：4 live `SHA256SUMS`（C+2 归档/audit、fi a01/a02）=514B/5 行/`88ff6f05…`/mtime 20:07:36；`fsutil` 各仅自身（硬链断）；`c3sim2`/`c3sim-archive` 已删；592B 证据存 `ir36-incident-2026-12-23`；C+2 `ARCHIVE-SHA256` 9/9 bad=0、provenance `sums_ok`、sums 5/5、linux 3/3、Strict OK/0；C+2 其他/C+1/C 未变；fixtures a01/a02 恢复+副本复跑检测成立（a01 篡改 rpm、a02 截断 deb/tar 8MB）；来源=NTFS 硬链 + repair-487 干跑 18:23:25（verify temp 副本非源）；声明更正（verify recheck §4/D118/Lead/docs）；防再发（D118/runbook 只读+副本）；**C+2 完整性恢复并复核，保留缺陷候选 DEFECT 2** |
| **IR-37 [P2]** | **→ CLOSED_BY_REVIEW**：clean-vm JSON candidate/trigger → E4 `9b504a93` + `metadata_correction_IR37`（原值保留）；readiness c3/c2 `c3_progress` → E4/local；runbook 现行 E4/E3 作废/历史保留；result/verdict/tar/installer 未改；gate/full-audit/P5/29FI 已注 |
| **IR-35 [P2]** | **保持 OPEN**：本地重打非 GHA/同机构建；Linux musl 交叉+C+2 LLVM；C+3 Windows 新 hash 未 clean Win11；C+3 Rocky/RHEL/Fedora 未复测；clean-SDK env 代理；Windows FI 批次 Lead/用户 |
| P11 FI 闭合 | **不变**：C+3 ARCHIVE 10/10 bad=0、sums 6/4、tar `dc6e629c`、clean VM 19/19；`verify-ir36-c3-unaffected` 10-consistency **PASS**；**IR-31/IR-32 保持 CLOSED_BY_REVIEW**；F-02/F-03 OPEN；F-04 不变 |
| **C+3 冻结建议** | P12 **建议 Lead/用户可冻结 C+3 为候选**（候选冻结，**非 release-ready/非发布**；发布由用户）；冻结携带 IR-35/本地重打边界与残余限制；**IR-36/37 已闭环**；C+3 仍非 release-ready（F-03/F-02/P0/29FI/H3/Windows FI/IR-35 等 OPEN） |
| C+2 / C+1 / C | C+2 完整性恢复（DEFECT 2 保留；非 release-ready；归档/fixtures 只读）；C+1 9/9；C 未变 |
| 证据/commit | verify `bfae16b8`（IR-36/37 复核/更正已提交）；D118 `273f1498`；P11 `b831db43`；E4 `9b504a93` |
| 总判定 | **Gate-L NOT PASSED；1.0 未完成；无发布；C+3 未冻结/非 release-ready/未发布；P0 不 waiver；L2** |

---

## P13：C+3 候选冻结（D119）复核、Windows clean Win11 FI 审阅与 IR-38（2026-12-23 20:23–20:55）

> 详证：`independent-review-p13-c3-freeze-winfi-2026-12-23.md`；状态 v13；候选 C §16；复评计划 §21。**不代签/不写 C+3 release-ready/发布/全过；P0 不 waiver；L2**。

### P13 状态表（38 发现；v13）

| 状态 | 计数 | 发现 |
|---|---|---|
| CLOSED_BY_REVIEW | **21** | P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 13：IR-13/14/17/18/19/21/23/25/27/30/33/34/37 |
| CLOSED_WITH_LIMITATIONS (user signoff) | 1 | IR-06（F-04；非全过） |
| FIXED_AWAITING_REVIEW | 4 | IR-04/08/16/22 |
| PARTIAL | 4 | IR-09/10/11/12 |
| **OPEN** | **8** | **P0 3**：IR-01/02/03；**P2 5**：IR-24/28/29/35/**38**；P1 0 |

### P13 关键判定

| 项 | 判定 |
|---|---|
| **C+3 候选冻结（D119）** | **核实成立**：E4 `9b504a93`；归档 `candidate-c3-9b504a93`（P13 复算 **10/10 bad=0**；C+2 9/9 bad=0）；D116 本地重打/`run_id=local`/非 GHA/未上 dev-latest/无签名；**非 release-ready、未发布；发布由用户；当前不建议发布**；C+2 保留（DEFECT 2；只读）；B5 不入；携带 IR-35/F-03/F-02/F-04/H3/29FI/P0；**建议补 IR-38** |
| **Windows clean Win11 FI** | C+3 full/portable/Inno PASS；C+2↔C+3 同版本载荷升级/回滚 PASS（E2↔E4）；B05 PASS、B08/B09/D04 PASS（限定）、D03 安全卸载 PASS+观察；B01/B02/B03/E03 PARTIAL；D01/B04 未跑；同 VM/非全新快照/在线未抓包；B10 未复跑；**P11 FI 闭合与 C+3 冻结不变**；verify 归并 29FI/readiness 待做 |
| **IR-38 [P2] OPEN（新）** | D03 观察：损坏已装 `install-manifest.json` 后 `--version`/`doctor` 均 rc0、无告警（doctor 0 errors/0 warnings；D16 仍 ok 476 文件）；Inno 卸载安全（exit0/零残留/PATH/菜单/注册项恢复）；Linux install.sh fail-closed；**诊断/完整性检出缺口**（非数据丢失、非 P0/P1）；需 verify Linux/C+3 确认+期望（告警/错误或文档化限制）+测试；**不阻断 C+3 冻结/FI 闭合；列入冻结携带项** |
| **IR-35 [P2] OPEN** | Windows FI 补 C+3 Windows 新 hash 证据（full/portable/Inno、升级/回滚、B05/D03/B08/B09/D04、部分 B01/B02/B03/E03）；仍缺 C+3 Rocky/RHEL/Fedora、musl/C+2 LLVM、clean-SDK env、0.1.0↔0.1.1 夹具、B04、D01 回滚失败、E03 DLL/CRT/入口、B01 UAC、全新快照/离线抓包；F-04/F-03 不因此关闭 |
| P11 FI 闭合 | **不变**：IR-31/IR-32 保持 CLOSED_BY_REVIEW；C+3 归档 10/10、C+2 9/9；F-03/F-02 OPEN；F-04 不变 |
| 状态/待办 | H3 22:00（20:2x 未启动；queued 17:36）；29FI 17/12/0/0（Windows FI 待 verify 归并；非 29/29）；F-03/F-02 OPEN；F-04 不变；P0 不 waiver；L2；housekeeping（manifest c3.status/next、verify_commit、F-04 L44、HANDOFF、freeze dev-latest R26→R27） |
| 总判定 | **Gate-L NOT PASSED；1.0 未完成；C+3 已冻结为候选但非 release-ready、未发布；无发布；P0 不 waiver；L2** |

---

## P14：29FI 22/7/0/0 归并、IR-38 跨平台复现、发布冻结与 IR-39（2026-12-23 20:39–21:05）

> 详证：`independent-review-p14-29fi22-ir38-releasefreeze-2026-12-23.md`；状态 v14；候选 C §17；复评计划 §22。**不代签/不写 C+3 release-ready/发布/全过；P0 不 waiver；L2**。

### P14 状态表（39 发现；v14）

| 状态 | 计数 | 发现 |
|---|---|---|
| CLOSED_BY_REVIEW | **21** | P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 13：IR-13/14/17/18/19/21/23/25/27/30/33/34/37 |
| CLOSED_WITH_LIMITATIONS (user signoff) | 1 | IR-06（F-04；非全过） |
| FIXED_AWAITING_REVIEW | 4 | IR-04/08/16/22 |
| PARTIAL | 4 | IR-09/10/11/12 |
| **OPEN** | **9** | **P0 3**：IR-01/02/03；**P2 6**：IR-24/28/29/35/**38/39**；P1 0 |

### P14 关键判定

| 项 | 判定 |
|---|---|
| **29 FI** | **22 EXECUTED / 7 PARTIAL / 0 / 0**（Windows WinFi 归并：B05/B08/B09/D03/D04→EXECUTED；B01/B02/B03/B04/D01/E03/E02 PARTIAL）；E01 EXECUTED、C03 限定 PASS、A 7/7；**非 29/29**；H3 22:00；verify WinFi 复核 raw 一致 |
| **IR-38 [P2]** | **保持 OPEN（跨平台确认）**：Linux/C+3 损坏已装 manifest → `--version` rc0、`doctor` rc0/0/0 不告警；plain/`--force`/升级/重装 fail-closed rc1（无静默删/半删；需手工清理/恢复 manifest）；Windows Inno 卸载安全；诊断+恢复 UX 缺口；非 P0/P1；不阻断 C+3 冻结/FI/发布冻结 |
| **IR-35 [P2]** | 保持 OPEN：Windows FI 已归并；仍缺 C+3 Rocky/RHEL/Fedora、musl/C+2 LLVM、clean-SDK env、0.1.0↔0.1.1 夹具、B04、D01、E03 注入、B01 UAC、全新快照/离线抓包；F-04/F-03 不关闭 |
| **发布冻结 D121–D126** | `release.yml` 停用 `56b9f52b`（20:31:46；无 push/仅 workflow_dispatch 自检/3 上传 if:false/contents read）核实；R27 上传 20:14–20:20（停用前）；无 C+3 上传；无停用后新发布；其他 GitHub 正常；正式发布待 1.0 全清单+全部门+全测试/验收+用户明确同意 |
| **IR-39 [P2] OPEN（新）** | GitHub API：**dev-latest prerelease 仍公开存在**（id 479127198；R27 9 资产；updated 20:20:59；tag `dev-latest`→`ad1369bb`；非 C+3），而 **D126/AGENTS 称“用户删已上传 Releases”**（D124 称未删/未私有化）→ 不一致；请用户/Lead 确认删除（Release+tag）或保留历史+更正措辞；非产品缺陷；不阻断 C+3/FI |
| P11 FI 闭合/C+3 | 不变：IR-31/IR-32 CLOSED_BY_REVIEW；C+3=E4 `9b504a93` 内部冻结候选（D119/D120）；C+3 10/10、C+2 9/9；C+2 保留（DEFECT 2；只读）；B5 不入；无 release-ready/发布 |
| 状态/证据 | H3 22:00 未启动（20:4x）；manifest updated 20:55（verify_commit 1b3074a7；c3.status frozen_candidate_p13_verified；ir38 OPEN；release_policy D121–D126）；verify 1b3074a7/8c28ac27；F-04 不变；P0 不 waiver；L2 |
| 总判定 | **Gate-L NOT PASSED；1.0 未完成；C+3 内部冻结候选；非 release-ready、未发布；发布冻结（仅停 GitHub Release）；无发布；P0 不 waiver；L2** |

---

## P15：H3 8h overnight 独立复核（task-23；E02 / IR-24 / 29FI / 39 发现）（2026-12-24 06:03–06:35）

> 详证：`independent-review-p15-h3-overnight-2026-12-24.md`；状态 v15；候选 C §18；复评计划 §23。**不代签/不写 29/29/全过/发布；P0 不 waiver；L2**。

### P15 状态表（39 发现；v15）

| 状态 | 计数 | 发现 |
|---|---|---|
| CLOSED_BY_REVIEW | **22** | P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 14：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/**24** |
| CLOSED_WITH_LIMITATIONS (user signoff) | 1 | IR-06（F-04；非全过） |
| FIXED_AWAITING_REVIEW | 4 | IR-04/08/16/22 |
| PARTIAL | 4 | IR-09/10/11/12 |
| **OPEN** | **8** | **P0 3**：IR-01/02/03；**P2 5**：IR-28/29/35/**38/39**；P1 0 |

### P15 关键判定

| 项 | 判定 |
|---|---|
| **H3 8h** | **独立核通过**：5639/5639/0；28803.08s（8h+3.08s）；H3_EXIT=0；H3 SOAK PASSED；JSON 8d71f211/19,905,568B、log.txt 30aa0fcb/606,149B、UTF-16 536e0f4f、失败日志 15baf21b/09f4dfd6 均匹配 SHA256SUMS；schema man-h3-soak/1；iter 1..5639 全 ok/exit0；5 指标/轮 |
| 200-deep-nesting exit=1 | **预期负例**：`stress_h3.rs` 仅允许 Some(0)/Some(1)（禁 101/超时）；历史 H3 报告“200-deep exit1；H3 STRESS PASSED”；5639 轮该指标 exit=1，其余 4 指标 exit=0；soak ok=cargo test 0+STRESS PASSED |
| 启动失败/重启 | 22:00 execpolicy、22:01 pwsh-notfound（无迭代；日志归档）；22:02:06 `powershell.exe -ExecutionPolicy Bypass` 重启成功（D136）；未改机器策略 |
| 并发/非静默 | 夜间主线 B6-R2 22:10→B6-R14 06:01（29 提交）+门/CI；H3 在 C+2 独立 worktree @be292d70（跑后 clean）；elapsed/RSS 带噪声；**非静默基线/非性能基准**；稳定性看 exit/PASSED/失败数 |
| **E02** | **→ EXECUTED_VERIFY**（cargo 1747/0/6、H1 120、H2 30、fuzz smoke、H3 8h）；E01/E02 P0 用例已执行；**P0 整体未关**（IR-01/02/03；6 PARTIAL；物理/arm64）；P0 不 waiver |
| **IR-24** | **→ CLOSED_BY_REVIEW**（EV-H3 证据完整并独立核；限制随证据：单次 8h/并发非静默/22:00-22:01 启动失败/200-deep 预期负例/非 clean VM/非性能基准；H3 不关 IR-29；F-03/F-02/F-04 不变） |
| **29FI** | **23 EXECUTED / 6 PARTIAL / 0 / 0**（剩余 PARTIAL：B01/B02/B03/B04/D01/E03；**非 29/29**）；verify task-22/Lead 合并回填 |
| IR-39/38/35 | IR-39 OPEN（P15 API 仍见 dev-latest R27 公开；待用户删除/决定）；IR-38 OPEN；IR-35 OPEN；均非阻断/C+3 未上传 |
| 状态 | H3 不改 C+2/C+3（C+2 9/9、C+3 10/10；worktree clean）；C+3 内部冻结候选；发布冻结 D121–D126；F-04 不变；F-03/F-02 OPEN；**Gate-L NOT PASSED；1.0 未完成；无发布；P0 不 waiver；L2** |

---

## P16：H3 复核合并（verify `1d880b94`）与日志编码/证据口径更正（2026-12-24 06:35–06:45）

> 详证：`independent-review-p16-h3-verify-merge-2026-12-24.md`；状态 v16；候选 C §19；复评 §24。**不代签/不写 29/29/全过/发布；P0 不 waiver；L2**。

| 项 | P16 判定 |
|---|---|
| verify task-22 | `1d880b94` 与 P15 `904c38c7` 一致（哈希/5639-5639-0/28803.08s/200-deep 预期负例/启动失败/并发/29FI 23-6-0-0/readiness 4-24-0-4-1-0） |
| **P15 更正** | `h3-overnight-c2.log.txt` 为**混合编码**（BOM+ASCII 头+UTF-16LE 段+ASCII 尾；297,228 NUL），非纯 UTF-8；**SHA `30aa0fcb…`/606,149B 不变**；verify 去 NUL 归一化：5639 ok、0 fail、0 OVER-BUDGET、0 panicked、H3 SOAK PASSED ×1、H3_EXIT=0；P15 结论不变；建议 Lead 摘要更正“UTF-8”标注（非阻断/非新 IR） |
| H3 证据限制 | H3 在 **C+2 E2** `be292d70`（非 C+3/E4）；`stress_h3` 不受 repair-485 install.sh/checks.rs test-only 影响；记录限制（C+3 内部冻结/发布冻结/F-03/F-04 未关）；不改变 E02/IR-24/29FI |
| IR-24 | **维持 `CLOSED_BY_REVIEW`**（verify 建议 CLOSED_BY_REVIEW 或 CLOSED_WITH_LIMITATIONS；P16 取 CLOSED_BY_REVIEW：限制为证据/环境口径，无需用户 waiver；CLOSED_WITH_LIMITATIONS 保留给用户签核 IR-06） |
| 计数/状态 | 39 发现：CLOSED_BY_REVIEW 22 + CLOSED_WITH_LIMITATIONS 1 + FIXED 4 + PARTIAL 4 + OPEN 8（P0 3：IR-01/02/03；P2 5：IR-28/29/35/38/39）；29FI 23/6/0/0；readiness 24 版 4/24/0/4/1/0；E02 EXECUTED；H3 不关 IR-29；IR-39 dev-latest R27 仍公开待用户；C+3 内部冻结；发布冻结；F-03/F-02/F-04 不变；P0 不 waiver；L2 |

---

## P17（task-25）：H3 收口后状态一致性审计 + B6-R15 抽样（2026-12-24 07:28–08:05）

> 详证：`independent-review-p17-post-h3-state-2026-12-24.md`；状态 v17；候选 C §20；复评 §25。**不代签/不写 29/29/全过/发布；P0 不 waiver；L2**。

### P17 状态表（40 发现；v17）

| 状态 | 计数 | 发现 |
|---|---|---|
| CLOSED_BY_REVIEW | **22** | P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 14：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24 |
| CLOSED_WITH_LIMITATIONS (user signoff) | 1 | IR-06（F-04；非全过） |
| FIXED_AWAITING_REVIEW | 4 | IR-04/08/16/22 |
| PARTIAL | 4 | IR-09/10/11/12 |
| **OPEN** | **9** | **P0 3**：IR-01/02/03；**P2 6**：IR-28/29/35/**38/39/40**；P1 0 |

### P17 关键判定

| 项 | 判定 |
|---|---|
| H3 核心一致性 | 19 D139–D142、verify 29FI 24（23/6）、readiness 24（4/24/0/4/1/0）、verify-h3、summary（混合编码/`log_encoding_correction`）、HANDOFF 晨间/并行块、manifest `h3`/`ir24`/`fi29`/`open_ir` 一致（E02 EXECUTED；IR-24 CLOSED；39 发现 v16 OPEN 8；H3 限制；P16 更正） |
| **IR-40 [P2] OPEN（新）** | 状态面滞后：**manifest `stage` 仍 B5-R28/40（22/7；H3 待收口）、`verify_commit=1b3074a7`、mainline/b6 旧**；**AGENTS 正文 L5/L25/L78/L88**（H3 22:00/H3 open；B5-R24/B5-R25+ HOLD；C+3 待定；HOLD/C+2）；**HANDOFF L7 v15/L76/旧 B5 段**；**F-04 记录 L27/L44**（H3 未启动/29FI 16/11/2/0/E01/E02 待 H3/IR-31–33/P11 待）；非产品/非阻断；Lead/docs 同步 + P18 复核 |
| 6 PARTIAL | **B01/B02/B03/B04/D01/E03 仍 PARTIAL**（task-24 在途；P17 无新证据）；B01 交互 UAC；B02/B03 0.1.0↔0.1.1 夹具；B04 Windows 中断；D01 Windows 回滚失败；E03 DLL/CRT/入口注入；Linux 有限覆盖不替代；**不得写通过**；非 29/29 |
| F-03/F-02/F-04 | F-03/F-02 OPEN（H3 完成减少 F-03 前置但未关闭）；F-04 CLOSED_WITH_LIMITATIONS 不变（记录 L27/L44 更新属 IR-40）；IR-29 OPEN（H3 不关） |
| IR-39 | **OPEN**：API 仍见 dev-latest R27 公开（id 479127198；updated 20:20:59+08；非 C+3）；用户未删/未决；不写已删；C+3 未上传；release.yml 停用；R15 仅 ci |
| IR-35/38/28 | 均 OPEN（余项/D03 诊断/flake）；非阻断 |
| B6-R15/R16 | R15 `83e45f74`：attempt1 536.7s exit1（dyn_storage，已修）→ **attempt2 741.2s/1789/0/6/146+QEMU 8/8**；**仅 ci、release 未触发、dev-latest R27 未新增**；GAP-03 OPEN/P0 不 waiver；H3 非性能基准；**R16 WIP 未提交（l-borrow；1790/borrow 58 为 WIP 声明；无门/CI）不计证据**；唯一 core writer |
| 状态 | D142：主线唯一 core writer（B6-R16）；verify task-24；independent task-25；docs task-26；repair 待命；Gate-E/S/编辑器/Pure/UI/驱动/Man-App 未开；C+3 内部冻结；发布冻结；**Gate-L NOT PASSED；1.0 未完成；无发布；P0 不 waiver；L2** |

---

## P18（task-27）：IR-40 修复 targeted 复核（D143 `d8a9e610`）——**未关闭：残留 R1–R5**（2026-12-24 07:32–08:00）

> 详证：`independent-review-p18-ir40-verify-2026-12-24.md`；状态 v18；候选 C §21；复评 §26。**不代签/不写 29/29/全过/发布；P0 不 waiver；L2**。

### 四类核对（P18）

| 类别 | 判定 | 残留 |
|---|---|---|
| manifest 核心 | ✓ `stage=B6-R16/40`、`verify_commit=1d880b94`、`independent=2413164a`、`mainline_round=B6-R16/40`、`mainline_40_rounds` B5 历史/当前 B6、`b6_batch` R1–R15+R16、`open_ir` v17/40/OPEN 9+IR-40、`ir40` OPEN、`ir39/35/38`、`readiness_c3` 4/24、`f04` CWL/`f03` OPEN、`c3` 冻结 | **R5**：`gates.install`/顶层 `install` “C+3 待定”；`gates.ci` “HOLD”；顶层 `ci` “R28…29FI 22/7/0/0”；`candidate_c2.note` “C+3 待 Lead/用户定” |
| AGENTS | ✓ 横幅/当前阶段/主线与修复 AI/并行/环境（L5/L25/L79/L83/L89）；正文无 H3 22:00/HOLD/B5-R25+ 当前态残留 | **R4**：L5 “39 发现 v17：40 发现/OPEN 9”（应为 40 发现 v17） |
| HANDOFF | 部分 ✓：L44 v17、L77 修正、L12 历史说明、L32 标历史 | **R1** L7 仍 39 发现 v15/OPEN 8；**R2** L3 顶层“当前 17:35/B5-R25+”（在 L12 历史说明之前）、L49/L81 旧 17:35/HOLD；**R3** L46 “C+3 待 Lead/用户定” |
| **F-04** | **✓ 通过**：L1–L2 状态/签核/P9 不变；L25 当前补丁（F-04 CWL 不变；H3/E02/IR-24/29FI；F-03/F-02 OPEN；限制不变；历史快照说明）；L17 F-03 当前；L41 §5 历史快照；结论/限制未改 | 无 |

- **非残留**：`p14` 快照 `fi29 22/7`；`ir38.verify 1b3074a7`；HANDOFF B5 历史段（L12 已说明）；F-04 §5 历史快照；AGENTS D140 历史条目。
- **程序性（关闭时同步）**：`open_ir` v18/`ir40` CLOSED；AGENTS“IR-40 待 P18”→CLOSED；HANDOFF L44/L77；19 D143+；manifest `ir40.status`→CLOSED。
- **计数（P18，未关）**：40 发现；CLOSED_BY_REVIEW 22 + CWL 1 + FIXED 4 + PARTIAL 4 + OPEN 9（P0 3：IR-01/02/03；P2 6：IR-28/29/35/38/39/**40**；P1 0）。**修后预期**：CLOSED 23；OPEN 8（P0 3；P2 5：IR-28/29/35/38/39）。
- **范围**：只做 IR-40+状态面；verify task-24/docs task-26/R16 门/CI 在途（P19）；29FI 23/6/0/0；readiness 4/24/0/4/1/0；F-03/F-02 OPEN；F-04 CWL；IR-39 OPEN（dev-latest R27 仍公开）；C+3 冻结；发布冻结；Gate-L NOT PASSED；1.0 未完成；无发布；P0 不 waiver；L2。

---

## P18b（task-28）：IR-40 残留 R1–R5 快速复核（D144 `7aad3a99`）——**R2–R5 已修；R1 未修 + R6/R7；IR-40 仍 OPEN**（2026-12-24 07:36–08:20）

> 详证：`independent-review-p18b-ir40-recheck-2026-12-24.md`；状态 v18（P18b 追加）；候选 C §22；复评 §27。

| # | 项 | P18b 判定 |
|---|---|---|
| R1 | HANDOFF L7 晨间 | **未修**：仍“39 发现 v15…OPEN 8（P2 5：IR-28/29/35/38/39）”；`git show 7aad3a99 -- HANDOFF.md` 未改 L7；19 D144 L1157 称已改不实 → **IR-40 不关闭** |
| R2 | HANDOFF L3/L49/L81 | ✓ 已标历史（L3 历史 17:35/B5；L49 历史 AI 状态；L81 历史 HOLD） |
| R3 | HANDOFF L46 | ✓ C+3 已冻结候选（D119/D120；非 release-ready/未发布） |
| R4 | AGENTS L5 | ✓ “40 发现 v17（独立评审）：OPEN 9（…P2 6 含 IR-40；IR-40 待 P18b）” |
| R5 | manifest gates.install/ci、顶层 install/ci、candidate_c2.note | ✓ C+3 冻结候选；gates.ci 去 HOLD；顶层 ci B6 R1–R15 仅 ci/29FI 23/6/C+3 冻结/dev-latest R27；candidate_c2 去“C+3 待定” |
| R6 | manifest `public_status` L265 | **未修**：仍“HOLD”；建议去 HOLD/写 C+3 冻结候选 |
| R7 | HANDOFF L44/L77、`open_ir.ir40` L812、19 L1157、关闭同步 | 程序性（P18→P18b/P18c；D143→D144；关闭时 open_ir v18/ir40 CLOSED/CLOSED 23/OPEN 8） |

- **新状态（P19）**：HEAD `688ca501`（R16 提交；门尝试1 通过 750.2s/1790/0/6/146+QEMU 8/8；CI 待回填）；manifest stage/mainline_round 已更新；P18b 不审 R16。
- **计数（P18b）**：40 发现；CLOSED 22 + CWL 1 + FIXED 4 + PARTIAL 4 + OPEN 9（P0 3：IR-01/02/03；P2 6：IR-28/29/35/38/39/40）。**修 R1（+R6/R7）后 P18c**：CLOSED 23；OPEN 8（P0 3；P2 5：IR-28/29/35/38/39）。
- **不变**：29FI 23/6/0/0；readiness 4/24/0/4/1/0；F-03/F-02 OPEN；F-04 CWL；IR-39 OPEN（dev-latest R27 仍公开）；C+3 冻结/未发布；发布冻结；Gate-L NOT PASSED；1.0 未完成；无发布；P0 不 waiver；L2。

---

## P18c（task-29）：IR-40 R1/R6/R7 快速复核（D145 `52ca5668`）——**通过；IR-40 → CLOSED_BY_REVIEW；v18 最终**（2026-12-24 07:37–08:45）

> 详证：`independent-review-p18c-ir40-close-2026-12-24.md`；状态 v18 最终；候选 C §23；复评 §28。**不代签/不写 29/29/全过/发布；P0 不 waiver；L2**。

| # | 项 | P18c 判定 |
|---|---|---|
| R1 | HANDOFF L7 晨间 | ✓ 已改“**40 发现 v17**：CLOSED 22/CWL 1/FIXED 4/PARTIAL 4/**OPEN 9**（P0 3：IR-01/02/03；P2 6：IR-28/29/35/38/39/40；P1 0；IR-40 待 P18c）”；当前无 39/v15/OPEN 8；`git show 52ca5668` 确认 |
| R6 | manifest `public_status` | ✓ 去 HOLD；C+3 内部冻结候选（D119/D120；非 release-ready/未发布）；F-04 带限制关闭；无发布 |
| R7 | HANDOFF L44/L77、`open_ir.ir40`、`ir40`、19 D144/D145、AGENTS | ✓ L44/L77 待 P18c；`open_ir.ir40` D143/D144/D145 pending P18c；`ir40` fix/pending；19 D144 R1 更正（实际未生效；D145 已改）+ D145 §4.68；AGENTS R16 688ca501/D144 更正/D145 |
| 新矛盾 | — | **无**（AGENTS/HANDOFF/F-04/verify 24/readiness/19 一致；F-04 未动 07:32；R16 `688ca501` 门尝试1 通过 750.2s/1790/0/6/146+QEMU 8/8/CI 待回填 → P19；docs gl-05 JSON 已落库 → P19） |
| **IR-40** | P2 状态/记录滞后 | **→ CLOSED_BY_REVIEW**（D143→D144→D145 + P18/P18b/P18c 闭环；非产品/非证据/F-04 结论不变） |

### P18c 最终状态表（40 发现；v18 最终）

| 状态 | 计数 | 发现 |
|---|---|---|
| CLOSED_BY_REVIEW | **23** | P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 **15**：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/**40** |
| CLOSED_WITH_LIMITATIONS (user signoff) | 1 | IR-06（F-04；非全过） |
| FIXED_AWAITING_REVIEW | 4 | IR-04/08/16/22 |
| PARTIAL | 4 | IR-09/10/11/12 |
| **OPEN** | **8** | **P0 3**：IR-01/02/03；**P2 5**：IR-28/29/35/38/39；P1 0 |

- **Lead 程序性同步（关闭后）**：manifest `open_ir` v17→**v18**（`ir40` **CLOSED**；`CLOSED_BY_REVIEW 23`；`OPEN 8`；`open_p2` 去 IR-40；`open_ir.independent_commit`→P18c commit；`ir40.status=CLOSED_BY_REVIEW`；`independent_commit` 同步）；AGENTS L5（v18/OPEN 8/P18c done/P19）；HANDOFF L44/L77（closed）；19 **D146**；F-04 不动；P19 触发（verify task-24/docs task-26/R16）。
- **不变**：29FI 23/6/0/0；readiness 4/24/0/4/1/0；F-03/F-02 OPEN；F-04 CWL；IR-39 OPEN（dev-latest R27 仍公开；待用户删/决定）；IR-28/29/35/38 OPEN；C+3 内部冻结/未发布；发布冻结；**Gate-L NOT PASSED；1.0 未完成；无发布；P0 不 waiver；L2**；R16 `688ca501` 门尝试1 通过/CI 待回填（P19）。

---

## P19（task-30）：并行线复核（R16 `688ca501` + docs task-26 + verify task-24 + IR/状态；v19）（2026-12-24 07:39–08:25）

> 详证：`independent-review-p19-parallel-r16-docs-verify-2026-12-24.md`；状态 v19；候选 C §24；复评 §29。**不新增 IR；不代签/不写 29/29/全过/发布；P0 不 waiver；L2**。

| 项 | P19 判定 |
|---|---|
| **R16 `688ca501`** | **通过（CI 待回填 pending）**：GAP-03 移动/字段移动；borrow_soundness 58；测试 1790；门尝试1 750.2s/1790/0/6/146+QEMU 8/8；**GAP-03/GL-11c OPEN、P0 不 waiver、H3 非性能基准、B6 不入 C+3、仅 core writer**；R16 CI 待回填（P19b 核仅 ci/release 未触发/dev-latest 未新增）；R17+；R16 提交含门生成 `gl-05-qemu-verify` 更新（QEMU 8/8） |
| **docs task-26** | **未 commit → pending**（内容审阅通过）：GL-05 未关闭/GL-06 未完成/GL-07 0 fail+2/1 warn/不发布；示例 29/29（18+11；lanc 07:19:09）、教程块 19/19（--check）、片段 66/不变量 6/6；GL-06 D0 only 18 模块 5355 行/91 tests（非 GL-06 完成）；GL-07 contract 0 fail/2 warn/5 info、BI 0 fail/1 warn/3 info；无 overclaim；P19b 以 commit 版本复核 |
| **verify task-24** | **未 commit → pending**（内容审阅通过）：F-03/F-02 OPEN；29FI 23/6/0/0（非 29/29）；6 PARTIAL 仍 B01/B02/B03/B04/D01/E03；round2 runbook/夹具（0.1.1 verify-only `9856abc1…`）/脚本已备，**需 Lead/用户 Windows 窗口约 3–6 分钟**；C03/E03-Linux 执行中（结果 pending）；不写 29/29/不关；P19b |
| **IR-39/35/38/28** | IR-39 OPEN（API R27 仍公开；用户未删/未决；不写已删）；IR-35/38/28 OPEN；非阻断 |
| **C+3/发布/状态** | C+2 9/9（88ff6f05）、C+3 10/10（98d3fd81）；C+3 内部冻结/未发布；发布冻结；dev-latest R27 无新增；v18 状态一致（open_ir v18/ir40 CLOSED/AGENTS/HANDOFF/19 D146）；F-04 未动；**未新增 IR** |
| **计数（v19）** | **40 发现；CLOSED_BY_REVIEW 23 + CWL 1 + FIXED 4 + PARTIAL 4 + OPEN 8（P0 3：IR-01/02/03；P2 5：IR-28/29/35/38/39；P1 0）**；29FI 23/6；readiness 4/24/0/4/1/0 |
| **P19b 待办** | docs task-26 commit；verify task-24 commit + C03/E03-Linux 结果；Windows round2（用户窗口）；R16 CI 回填；R17+；IR-39 用户；清理 `.bak`/`__pycache__` |

---

## P19b（task-31）：IR-39 删除独立复核（→ CLOSED_BY_REVIEW）+ docs `94303964` + v20（2026-12-24 07:45–08:45）

> 详证：`independent-review-p19b-ir39-closed-docs-2026-12-24.md`；状态 v20；候选 C §25；复评 §30。**不新增 IR；不代签/不写 29/29/全过/发布；P0 不 waiver；L2**。

### P19b 状态表（40 发现；v20）

| 状态 | 计数 | 发现 |
|---|---|---|
| CLOSED_BY_REVIEW | **24** | P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 **16**：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/40/**39** |
| CLOSED_WITH_LIMITATIONS (user signoff) | 1 | IR-06（F-04；非全过） |
| FIXED_AWAITING_REVIEW | 4 | IR-04/08/16/22 |
| PARTIAL | 4 | IR-09/10/11/12 |
| **OPEN** | **7** | **P0 3**：IR-01/02/03；**P2 4**：IR-28/29/35/38；P1 0 |

### P19b 关键判定

| 项 | 判定 |
|---|---|
| **IR-39** | **→ CLOSED_BY_REVIEW**：独立 API `releases?per_page=10`→`[]`（HTTP 200）、`tags?per_page=10`→`[]`（HTTP 200）；`git ls-remote --tags origin` 空；`release.yml` 停用（仅 workflow_dispatch/contents read/3 上传 if:false；`56b9f52b`）；C+3 未上传（无 Release/tag/assets；C+3 10/10、C+2 9/9）；dev-latest 不再公开；用户删除已生效；**可写“已删（独立 API 复核）”**；发布冻结/不发布不变 |
| **docs `94303964`** | 通过（docs 范围 24 文件；无核心/CI/status；如实：GL-05 未关闭/GL-06 未完成/GL-07 0 fail+2/1 warn；示例 29/29、教程 19/19、片段 6/6；GL-06 D0 only 5355 行；HTML 312,043 B/`0d46e05d…` 独立匹配；overclaim 0；旧证据保留；新一期 HTML 增量复评通过；不代签关闭；R-11/R-03/R-05/R-09 待） |
| **R16 CI / R17+** | 688ca501 已提交；**R16 CI 待回填 pending**（manifest）；R17+ 未起；release 未触发；P19c 核 |
| **verify/Windows** | C03/E03-Linux 新 md/json 未 commit；runbook/夹具/脚本未 commit；Windows round2 运行中；→ **P19c**（不审/不代签） |
| **状态/Lead 同步** | v19→v20：manifest `ir39`/`open_ir` v20（CLOSED 24/OPEN 7；`open_p2` 去 IR-39）/`independent_commit`；AGENTS/HANDOFF/19 **D148**；D126/D128/D137 口径“已删（独立 API 复核）”；docs 下轮同步；F-04 不动；P19c |
| 总判定 | **Gate-L NOT PASSED；1.0 未完成；C+3 内部冻结候选；发布冻结；无发布；P0 不 waiver；L2**；29FI 23/6；readiness 4/24；F-03/F-02 OPEN；F-04 CWL |

---

## P19c（task-32）：Windows round2 / 29FI 27/2 + B04 缺陷候选独立审（v21；新 IR-41 + 建议 FI-FIND-05）（2026-12-24 08:35–09:35）

> 详证：`independent-review-p19c-winfi-b04-29fi-2026-12-24.md`；状态 v21；候选 C §26；复评 §31。**不代签/不发布/P0 不 waiver/L2**。

### P19c 状态表（41 发现；v21）

| 状态 | 计数 | 发现 |
|---|---|---|
| CLOSED_BY_REVIEW | **24** | P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 16：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/40/39 |
| CLOSED_WITH_LIMITATIONS (user signoff) | 1 | IR-06（F-04；非全过） |
| FIXED_AWAITING_REVIEW | 4 | IR-04/08/16/22 |
| PARTIAL | 4 | IR-09/10/11/12 |
| **OPEN** | **8** | **P0 3**：IR-01/02/03；**P2 5**：IR-28/29/35/38/**41**；P1 0 |

### P19c 关键判定

| 项 | 判定 |
|---|---|
| **B04（重点）** | **真实状态异常成立；但“用户路径卸载失败”未成立**：v2 raw——中断留部分 `unins000.exe`（manifest false/LLVM 缺/doctor 4 errors）→重装 rc0 完整但**注册表 `UninstallString`=`unins001.exe`**、陈旧 unins000 未清→**verify 脚本硬编码运行 unins000** → exit1/90s/残留全在；`D01_clean` 同（非 fresh）；fresh B02/B03/D01/E03 用 unins000 → exit0/1s/全清；**注册表 unins001/开始菜单真实用户路径 v2 与 repro 均未测**；verify“产品卸载失败/重装未修复”归因**过强/需更正**。**不建议 P1/P0**：建议 **FI-FIND-05 + IR-41 [P2] OPEN 候选**；真实路径失败/残留→**P1**；**P0 不成立**（重装后应用可用/无数据丢失/安全/启动阻断）；B04 保持 PARTIAL+候选；repro 需补测（枚举 unins*、registry UninstallString、开始菜单快捷方式）→ P19d |
| **29FI/readiness** | **29FI 27/2/0/0 可采纳（限定）**（B01 手工非管理员无 UAC 用户观察；B02/B03 同 payload 版本号；D01 损坏/缺失/合法回滚/再升级；B04 候选、E03 PARTIAL；非 29/29）；**readiness 4/24/0/4/1/0 暂采纳**（REL-07/09 PARTIAL；B04/IR-41 note；DEFECT 计数不变）；**F-03/F-02 OPEN**；P0 不 waiver（B04/E03 P0 路径仍 PARTIAL）；C+3 冻结/不发布 |
| **C03/E03** | C03 v2 限定 PASS（IPv4+IPv6 LOG+DROP+正控；235 OS DNS/NTP 被拦；无产品尝试；post-arm 无单播；**不写绝对零外连**；v1 LOG 顺序错已更正）；E03-Linux baseline 构建受 clean VM 缺 crt/gcc 环境限制（rc1）→E03 PARTIAL；E03-Windows baseline rc0/入口/缺 clang/lld-link/libvcruntime 可行动；ucrt 未触发/ld.lld N/A/DLL N/A→E03 PARTIAL |
| **R16/R17/R18** | R16 CI 回填 `8e0cb7e4`（仅 ci；release 未触发）；R17 `08ff3d6b`+`15999906`（门 764.5s/1791/0/6/146+QEMU 8/8；仅 ci；release 未触发；**TOTAL 29/29=docs 例**）；**R18 WIP 不计**（B6-R18 字段到字段 Vec；borrow 60/tests 1792；未提交/无门/CI）；GAP-03 OPEN/P0 不 waiver/B6 不入 C+3/仅 core writer |
| **IR/状态** | IR-39/40 CLOSED；open_ir v20；release API []/[]（P19b）；C+3/C+2 归档完整；**新增 IR-41 [P2] OPEN 候选**（B04；P1-if-confirmed；FI-FIND-05 建议）；Lead 同步：manifest `fi29` 23/6→27/2、`ir41`/`open_ir` v21、readiness notes、AGENTS/HANDOFF、19 D149/D150；verify 更正/补测；P19d |
| 计数（v21） | 41 发现；CLOSED 24 + CWL 1 + FIXED 4 + PARTIAL 4 + OPEN 8（P0 3；P2 5：IR-28/29/35/38/41）；29FI 27/2；readiness 4/24 |
| 总判定 | **Gate-L NOT PASSED；1.0 未完成；C+3 内部冻结候选；发布冻结；dev-latest 已删/无 Release；无发布；P0 不 waiver；L2** |

---

## P19d/P20（task-34）：R18/R19/R20 + B04 A 路径（P1 建议）+ D153 图标 + v22（2026-12-24 12:13–12:55）

> 详证：`independent-review-p19d-p20-r18-r19-b04-icon-2026-12-24.md`；状态 v22；候选 C §27；复评 §32。**不代签/不发布/P0 不 waiver/L2**。

### P19d/P20 状态表（41 发现；v22；IR-41 P2→P1）

| 状态 | 计数 | 发现 |
|---|---|---|
| CLOSED_BY_REVIEW | **24** | P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 16：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/40/39 |
| CLOSED_WITH_LIMITATIONS (user signoff) | 1 | IR-06（F-04；非全过） |
| FIXED_AWAITING_REVIEW | 4 | IR-04/08/16/22 |
| PARTIAL | 4 | IR-09/10/11/12 |
| **OPEN** | **8** | **P0 3**：IR-01/02/03；**P1 1**：**IR-41**；**P2 4**：IR-28/29/35/38 |

### P19d/P20 关键判定

| 项 | 判定 |
|---|---|
| **B04（重点）** | **A 真实注册表路径成立 → 建议 P1**：v2 partial（`unins-A-registry.log` SHA `225b1826…`；`b04-repro-v2.log` `b9d21cbd…`）——`unins001.exe` 卸载 **exit=0**（Inno `Uninstallation process succeeded`/`Removed all? Yes`），但 `Failed to delete directory (145)` ×2、`prefix=True`、残留陈旧 `unins000.exe/.dat`；A-stale unins000 exit1/15s 全残留；fresh exit0/1s/全清；**B（Start Menu）未执行**（v2 hash 锁崩；v3.1 09:05–09:11 fresh 后挂起，D152）→ 违反零残留 D61；**FI-FIND-05/IR-41 由 P2 升 P1（IR-41 P1 OPEN；不关闭；B/v3.1/fix/复测→P19e）；B04 保持 PARTIAL；P0 不成立** |
| **R18/R19** | R18 `681d8c10`（borrow 60/1792；门 1134.3s/1792/0/6/146+QEMU 8/8；CI `6a657255` 仅 ci）；R19 `94fd5592`（borrow 61/1793；门 927.9s/1793/0/6/146+QEMU 8/8；CI `70f38784` 仅 ci）；通过（限定）；GAP-03 OPEN；B6 不入 C+3；release 未触发；dev-latest 已删 |
| **R20** | 已提交 `ff6bc1b3`（P19d 窗口内）；门通过 976.5s/1794/0/6/146+QEMU 8/8；**CI/回填待**（不计已核收口）；R21 待续；P19e |
| **D153/D154** | 图标=彼岸花种子资产定稿（ICO 7 尺寸/70,332B/`7b72b228…`；PNG/白底/preview/make_icon/旧 D129 归档）；C+3/C+2 归档未变；未接入 C+3/安装器/exe/快捷方式/编辑器/Pure；D151/D152→D154 恢复；AGENTS 12:1x 已记；HANDOFF/manifest 待 R20 同步；无新 IR |
| **状态** | IR-39/40 CLOSED；IR-28/29/35/38 OPEN；F-03/F-02 OPEN；F-04 CWL；29FI 27/2；readiness 4/24；C+3 冻结；发布冻结；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成 |
| 计数（v22） | 41 发现；CLOSED 24 + CWL 1 + FIXED 4 + PARTIAL 4 + OPEN 8（P0 3；P1 1：IR-41；P2 4：IR-28/29/35/38）；无新 IR |
| 总判定 | **Gate-L NOT PASSED；1.0 未完成；C+3 内部冻结候选；发布冻结；dev-latest 已删/无 Release；无发布；P0 不 waiver；L2** |

---

## P19e（v23）：B04 v4 A/B 独立复核（P1 确证）+ R20 门/提交/CI + 状态复核（2026-12-24 12:15–12:35）

> 详证：`independent-review-p19e-b04-v4-r20-2026-12-24.md`；状态 v23；候选 C §28；复评 §33。verify `5e6fece9`（B04 v4 review §7/raw 归档）与 P19e 一致。**不代签/不发布/P0 不 waiver/L2**。

### P19e 状态表（41 发现；v23；无新 IR；IR-41 P1 OPEN）

| 状态 | 计数 | 发现 |
|---|---|---|
| CLOSED_BY_REVIEW | **24** | P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 16：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/40/39 |
| CLOSED_WITH_LIMITATIONS (user signoff) | 1 | IR-06（F-04；非全过） |
| FIXED_AWAITING_REVIEW | 4 | IR-04/08/16/22 |
| PARTIAL | 4 | IR-09/10/11/12 |
| **OPEN** | **8** | **P0 3**：IR-01/02/03；**P1 1**：**IR-41**；**P2 4**：IR-28/29/35/38 |

### P19e 关键判定

| 项 | 判定 |
|---|---|
| **B04 v4 A/B** | **P1 确证**：A（33s）中断 `unins000.dat`(0B)+`unins000.exe`(4,452,610B)→重装 exit0（unins000+unins001；注册表 unins001）→陈旧 unins000 对照 exit1/8s/全残留→**注册表 unins001 exit0**、reg/menu/PATH 清、**prefix=true、残留 unins000.dat(0B)+unins000.exe**；B（25s）**Start Menu target=unins001**（silent；interactive_click=false）→**exit0**、同样残留；Inno `Failed to delete directory (145)`×3/`Removed all? Yes`；fresh clean（v3.1 partial）；A/B 均 P1 条件；**不写产品卸载失败/重装未修复**；**P0 不成立**；B04 PARTIAL；FI-FIND-05/IR-41 P1 OPEN 不关闭；repair task-36 修复后 A/B/fresh 零残留复测 |
| **R20** | `ff6bc1b3` 已提交；门 976.5s/1794/0/6/146+QEMU 8/8；**CI/回填待**（不计已核收口）；R21 待续；GAP-03 OPEN；B6 不入 C+3；H3 非性能；仅 core writer；release 未触发 |
| **verify 5e6fece9** | v4 A/B review §7；raw 归档 `Man大文件\winfi-round2-2026-12-24\b04-repro-v4\final\`+SHA256SUMS（与 P19e 独立哈希一致）；docs 副本；29FI 27/2、readiness 4/24；P1；B04 PARTIAL；P0 不成立 |
| **状态** | Lead `3313171d` 同步 v22/IR-41 P1/B04 v4/repair task-36；P19e 后 v23（总数/组合不变：41/CLOSED 24/OPEN 8；P0 3；P1 1；P2 4）；29FI 27/2；readiness 4/24；F-03/F-02 OPEN；F-04 CWL；C+3 冻结；发布冻结；dev-latest 已删/无 Release（API []/[]）；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成 |
| **WIP 不计** | repair task-36（dist 未提交）；task-35 图标接入（dist WIP）；docs task-33（R16–R19；manual/examples/gl-05 JSON 未提交）；R21 未起；P20 待 |
| 总判定 | **Gate-L NOT PASSED；1.0 未完成；C+3 内部冻结候选；发布冻结；无发布；P0 不 waiver；L2** |

---

## P20（v24）：docs `7a9103c8` + R-12 分诊（**新 IR-42 P0**）+ 图标接入 + R20/R21（2026-12-24 12:2x–12:3x）

> 详证：`independent-review-p20-docs-icon-r12-r20-2026-12-24.md`；状态 v24；候选 C §29；复评 §34。**不代签/不发布/P0 不 waiver/L2**。

### P20 状态表（42 发现；v24；+IR-42 P0）

| 状态 | 计数 | 发现 |
|---|---|---|
| CLOSED_BY_REVIEW | **24** | P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 16：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/40/39 |
| CLOSED_WITH_LIMITATIONS (user signoff) | 1 | IR-06（F-04；非全过） |
| FIXED_AWAITING_REVIEW | 4 | IR-04/08/16/22 |
| PARTIAL | 4 | IR-09/10/11/12 |
| **OPEN** | **9** | **P0 4**：IR-01/02/03/**42**；**P1 1**：IR-41；**P2 4**：IR-28/29/35/38 |

### P20 关键判定

| 项 | 判定 |
|---|---|
| **R-12（重点）** | **成立且含漏报（unsound）**：lanc 11:53（R20 门构建）独立复现——同函数先 Vec 元素借用 q（或 R16 `v=w`+q）再 R18：**旧 a3 写误报**（`无法写入 a3：它正被 &mut a3 借用`）+ **新 b3 写漏报**（R18 负例 `b3=5; *q3=6` 被接受 exit0）；R18 单独/官方负例/拆函数/标量/仅 push 拒；q3 错挂旧 a3；**R20 回归高置信**（docs 对照+R20 diff；P20 未构建 R19/R20 对照→主线重建/二分）；**建议 P0（至少 P1；不按 P2 轻放）；新 IR-42 [P0] OPEN；无新 FI**；**R20 CI/回填暂缓/带 IR-42 跟踪；R21 hotfix + FP/FN 回归测试 + 门/CI**；GAP-03 OPEN/P0 不 waiver；C+3 不含 R20 不受影响 |
| **docs `7a9103c8`** | 通过（限定）：26 文件全 docs；示例 34/34；教程 19/19；片段 33/33；HTML 314,704/`90db3fa1…` 独立匹配（md 137,136）；GL-06 18/91/5355 未完成；GL-07 0 fail/2 warn（R-03/binary_stale）+BI 0 fail/1 warn（R-11）；GL-05/06/07 未关闭；R20 不写入；overclaim 0；旧证据保留；**旧 HTML 未保留（哈希记录；建议归档）**；**R-12 记录需更新（FP+FN/P0）**；不代签关闭 |
| **图标接入 `f4668ab7`/`f128acfb`** | 通过（限定）：dist/package+inno+smokes、docs/l6/l7/assets README/requests；TEMP inno-smoke/upgrade ALL PASS；ico `7b72b228…`/bitmap `e5f0438c…`；D16 7 文件；**C+3/C+2 未变**；真实 full Inno/clean Win11/C+4 待；`lanc.exe` 无嵌入图标→主线请求；不宣称 C+3/C+4 就绪/发布 |
| **R20/R21/B04** | R20 `ff6bc1b3` 门 976.5s/1794/CI 待回填（R-12 → 暂缓/带缺陷跟踪）；R21 未起（hotfix 待）；B04 PARTIAL；IR-41/FI-FIND-05 P1 OPEN 不关闭；repair task-36 WIP；P20b A/B+fresh；P0 不成立；29FI 27/2；readiness 4/24；F-03/F-02 OPEN；F-04 CWL；C+3 冻结；发布冻结；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成 |
| 计数（v24） | 42 发现；CLOSED 24 + CWL 1 + FIXED 4 + PARTIAL 4 + OPEN 9（P0 4；P1 1；P2 4）；P0 5（1/4）；P1 12；P2 25 |

---

## P21（v25）：IR-42 归因更正（**非 R20 回归**）+ R21 修复 + B04 修复 P20b + docs/HTML（2026-12-24 12:5x–13:1x）

> 详证：`independent-review-p21-ir42-attribution-r21-b04-2026-12-24.md`；状态 v25；候选 C §30；复评 §35。**不代签/不发布/P0 不 waiver/L2**。

### P21 状态表（42 发现；v25；无新 IR；IR-42 仍 OPEN）

| 状态 | 计数 | 发现 |
|---|---|---|
| CLOSED_BY_REVIEW | **24** | P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 16：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/40/39 |
| CLOSED_WITH_LIMITATIONS (user signoff) | 1 | IR-06（F-04；非全过） |
| FIXED_AWAITING_REVIEW | 4 | IR-04/08/16/22 |
| PARTIAL | 4 | IR-09/10/11/12 |
| **OPEN** | **9** | **P0 4**：IR-01/02/03/**42**；**P1 1**：IR-41；**P2 4**：IR-28/29/35/38 |

### P21 关键判定

| 项 | 判定 |
|---|---|
| **归因（重点）** | **非 R20 回归**：R5 `c318feaa`（`bi!=0` 入口块 vec_push 映射）+ R1 `4eec1911`（holder_base 静态回退）既有（12-23）；R18 `681d8c10` 依赖触发；R19 继承；**R20 `ff6bc1b3` diff 不触及**；R21 修既有门控；**P20 “R20 回归高置信”撤回**；R18/R19 同复现待构建确认（二分方案）；R20 非引入者但受影响 → 保持 HOLD/不 backfill/不 clean；docs R-12 归因需更正 |
| **R21 修复** | `4c6c80c2`：straight_blocks+vec_push 门控；borrow 63/1795；新测试 2 允+2 拒；门 805.9s/1795/0/6/146+QEMU 8/8；**P21 24/24（R21 门构建 12:29 sha `5538864A…`）；verify 11/11（R21-4c6c80c2）**；FP 0/FN 0/对照 0 误；残留风险：直线块顺序假设、循环/条件 vec_push 保守 FP、R1 其它回退；GAP-03 OPEN |
| **IR-42** | **仍 OPEN**（未达关闭）：R21 CI in_progress（51512273795）+ backfill 待；docs R-12 仍写“R20 回归”；R18/R19 确认待；关闭路径：CI success+backfill + docs 更正 + R18/R19 确认（或 Lead/verify 接受代码链）→ independent/Lead 关；P0 不 waiver |
| **B04** | `89e7dfbe`/`4c014919`：`[InstallDelete]`+`[UninstallDelete]` `unins???`；31 ALL PASS；full TEMP `feb2fe1d…`（91,348,943B）A/B/fresh：**单一 unins000、target=unins000、卸载 exit0、零残留**；F2P 基线 C3 残留；C+3/C+2 未变；**P20b 判据 TEMP 满足**；full-fix JSON 未提交/docs 待补；非 clean Win11/C+4；并发未测；**B04 保持 PARTIAL；IR-41/FI-FIND-05 P1 不关闭**（P21b） |
| **docs/HTML** | `6abc3b72`：HTML 316,467/`c3b87491…` 匹配（md 138,533）；旧 HTML 归档 5 份+SHA256SUMS 全匹配；34/34、19/19、33/33（R21 WIP 临时）；GL-06 18/91/5355；GL-07 0 fail/2 warn+BI 1 warn；GL-05/06/07 未关；无 overclaim；**R-12 归因需 docs 更正为非 R20**；HTML 增量复评通过（限定） |
| **R20/R21/状态** | R20 CI 51507322840 success 但 HOLD/不 backfill/不 clean；R21 CI in_progress/backfill 待；R22 待续；v25 42/CLOSED 24/OPEN 9（P0 4：IR-01/02/03/42；P1 1：IR-41；P2 4）；29FI 27/2；readiness 4/24；F-03/F-02 OPEN；F-04 CWL；IR-39/40 CLOSED；dev-latest 已删/无 Release；C+3 冻结；发布冻结；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成 |

---

## P21b（v26）：IR-42/IR-41 关闭 + B04 P20b + docs/HTML + R22 WIP（2026-12-24 13:0x–13:3x）

> 详证：`independent-review-p21b-closures-b04-p20b-2026-12-24.md`；状态 v26；候选 C §31；复评 §36。**不代签/不发布/P0 不 waiver/L2**。

### P21b 状态表（42 发现；v26；IR-42/IR-41 CLOSED）

| 状态 | 计数 | 发现 |
|---|---|---|
| CLOSED_BY_REVIEW | **26** | P0 2：IR-31、**IR-42**；P1 8：IR-05/07/15/20/26/32/36、**IR-41**；P2 16：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/40/39 |
| CLOSED_WITH_LIMITATIONS (user signoff) | 1 | IR-06（F-04；非全过） |
| FIXED_AWAITING_REVIEW | 4 | IR-04/08/16/22 |
| PARTIAL | 4 | IR-09/10/11/12 |
| **OPEN** | **7** | **P0 3**：IR-01/02/03；**P2 4**：IR-28/29/35/38；**P1 0** |

### P21b 关键判定

| 项 | 判定 |
|---|---|
| **IR-42** | **→ CLOSED_BY_REVIEW（P0）**：R21 `4c6c80c2` 修复（gate 805.9s/1795；verify 11/11；P21 24/24）；**R21 CI run 51512273795 completed/success + 回填 `dd410ec0`**（仅 ci；release 未触发；dev-latest 无新增）；docs R-12 更正 `d83dba06`（非 R20）；**R18/R19/R20/R21 二分**：R18/R19/R20 各 5/11（4 FN+2 FP）、R21 11/11（P21b 独立复跑一致）；R20 HOLD/不 backfill/不 clean；GAP-03/GL-11c OPEN/P0 不 waiver；R22 WIP 复现证据待正式提交（不计） |
| **IR-41/FI-FIND-05/B04** | **IR-41 → CLOSED_BY_REVIEW（P1）；FI-FIND-05 关闭**：P20b clean Win11 VM **Fresh/A/B/L 全 PASS**（单一 unins000、target=unins000、卸载 exit0 零残留、fresh clean、L 旧 C3→fixed 新装单一 000）；归档 28/28 SHA 匹配；verify `8aeed473` PASS 4/4；repair full-fix docs `297df6c0`；F2P；C+3/C+2 未变；**B04 修复后构建 EXECUTED_VERIFY（限定；非 C+3）；C+3/E4 旧构建仍 B04 PARTIAL**；**29FI 建议 28/1**（B04 fixed-build PASS；E03 PARTIAL；非 29/29；严格 C+3 口径 27/2 + 另记）；**readiness c3 4/24 不变**；C+3 冻结/C+4 未定 |
| **docs `d83dba06`** | 通过（限定）：HTML 318,122/`254477a1…` 独立匹配（md 142,025）；旧 HTML 归档 7 份 6/6 SHA 匹配；34/34、19/19、33/33（-p21）；GL-05/06/07 未关；R-12 更正非 R20；无 overclaim；docs 下轮同步 IR-42/IR-41 CLOSED/B04/29FI/C+4 |
| **R22** | **已提交 `a62031e6`**（B6-R22/40；P21b 期间落库）：R18/R19/R20/R21 二分（R18/R19/R20 5/11 4FN+2FP；R21 11/11）+ R20 边界 `direct_deref_of_borrowed_ref_local`（borrow 64/1796；未改核心）；4 份 repro JSON+矩阵文档已 tracked；**门 910.1s/1796/0/6/146+QEMU 8/8**；R22 CI run 51517506048 排队/待回填；P21c 复核 |
| **状态** | R20 HOLD；R21 CI/回填完成；R22 待续；29FI 28/1（建议）；readiness 4/24；F-03/F-02 OPEN；F-04 CWL；IR-39/40 CLOSED；dev-latest 已删/无 Release；C+3 冻结；发布冻结；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成 |
| 计数（v26） | 42 发现；CLOSED 26 + CWL 1 + FIXED 4 + PARTIAL 4 + OPEN 7（P0 3；P2 4；P1 0）；P0 5（2/3）；P1 12（8/2/1/1/0）；P2 25（16/2/3/4） |

---

## P21c（v27）：R22 clean 收口 + C+4 内部候选（pinned `7539ff37`/archive/clean Win11 P20b 4/4/audit）+ 用户暂停（2026-12-24 13:3x–14:0x）

> 详证：`independent-review-p21c-c4-r22-2026-12-24.md`；状态 v27；候选 C §32；复评 §37。**不代签/不发布/P0 不 waiver/L2**。

### P21c 状态表（42 发现；v27；无新 IR；IR-42/IR-41 CLOSED 不变）

| 状态 | 计数 | 发现 |
|---|---|---|
| CLOSED_BY_REVIEW | **26** | P0 2：IR-31、IR-42；P1 8：IR-05/07/15/20/26/32/36、IR-41；P2 16：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/40/39 |
| CLOSED_WITH_LIMITATIONS | 1 | IR-06（F-04） |
| FIXED_AWAITING_REVIEW | 4 | IR-04/08/16/22 |
| PARTIAL | 4 | IR-09/10/11/12 |
| **OPEN** | **7** | **P0 3**：IR-01/02/03；**P2 4**：IR-28/29/35/38；**P1 0** |

### P21c 关键判定

| 项 | 判定 |
|---|---|
| **R22 clean 收口** | **通过**：`a62031e6` 门 910.1s/1796/0/6/146+QEMU 8/8；CI `51517506048` completed/success（4 job；仅 ci；release 未触发）；回填 `fee5bfc9` docs-only（crates diff 空）；R20 HOLD/不 backfill/不 clean；R23–R40 暂停 |
| **C+4 pinned/范围** | **通过**：pinned `7539ff37`（=R22+图标+B04+P21b/D167 docs；crates diff R22..pin 空；R22/R21/B04/icon/D163 祖先；无 R23；无 R20 回填；C+3 10/10 `98d3fd81` 冻结；C+2 9/9 `88ff6f05` 未动；非 release-ready） |
| **C+4 构建/归档/audit** | **通过**：archive `candidate-c4-7539ff37` 35 文件/724,215,396B；10 items=9 assets+provenance；SHA 6/6+4/4；installer `9fd24720…`；tar `3482de67…`/deb `230d823e…`/rpm `ca14c317…`；manifests commit=7539ff37；icon/B04 证据；provenance local/非发布；post-pin note；verify audit **PASS 24/24** findings=[]；C+3/C+2 未动 |
| **C+4 Windows clean VM** | **raw 复核 PASS 4/4**（Fresh/A/B/L；checks 13/15/15/15 全 true；单一 unins000/target/图标断言/卸载 exit0/零残留；L 旧 C3→C+4 单一 000）；verify 复核 PASS；raw 归档 27 文件+SHA；限制：单次/VM/B silent/图标 bitmap 断言/lanc.exe PE 图标限制 |
| **C+4 未完成验收** | **内部候选/未完成验收/非 release-ready**：verify task-48 已提交 `b5adbbad`（Windows P20b+图标 PASS 4/4；audit 24/24；Linux clean VM PENDING：phase1 staged、phase2 未跑，暂停不启 VM；C+4 29FI 28/1；readiness 4/24；C+4 非 release-ready）；最终验收/P22、docs C+4 同步、Lead v27/D169 待；**用户 13:53/13:5x 暂停 → 不启动新轮/任务/R23；恢复需用户明确指令** |
| **docs/verify** | docs `11fb1112`：HTML 317,442/`3e1ec92a…` 匹配；归档 7/7；34/34、19/19、33/33；GL-05/06/07 未关；R-12/IR-42/IR-41 CLOSED；B04 fixed-build；29FI 28/1；v26；无 overclaim；verify `197b3a70` addenda/JSON 同步；**verify 顶部摘要待清理**（非阻断）；docs 下轮 C+4 同步 |
| **计数（v27）** | 42 发现；CLOSED 26 + CWL 1 + FIXED 4 + PARTIAL 4 + OPEN 7（P0 3；P2 4；P1 0）；29FI 28/1；readiness c3 4/24；C+4 readiness 4/24 独立；R20 HOLD；C+3/C+2 不动；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成 |

---

## P22（v28）：IR-43 [P0] 条件多候选 vec_push FN + IR-44 [P2] 文档一致性 + C+4/D171/D174/D175 审计（2026-12-24 17:17–17:5x）

> 详证：`independent-review-p22-c4-audit-d171-d174-2026-12-24.md`；状态 v28；候选 C §33；复评 §38。**不代签/不发布/P0 不 waiver/L2**。

### P22 状态表（44 发现；v28；新 IR-43 P0、IR-44 P2）

| 状态 | 计数 | 发现 |
|---|---|---|
| CLOSED_BY_REVIEW | **26** | P0 2：IR-31、IR-42；P1 8：IR-05/07/15/20/26/32/36、IR-41；P2 16：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/40/39 |
| CLOSED_WITH_LIMITATIONS | 1 | IR-06（F-04） |
| FIXED_AWAITING_REVIEW | 4 | IR-04/08/16/22 |
| PARTIAL | 4 | IR-09/10/11/12 |
| **OPEN** | **9** | **P0 4**：IR-01/02/03/**IR-43**；**P2 5**：IR-28/29/35/38/**IR-44**；**P1 0** |

### P22 关键判定

| 项 | 判定 |
|---|---|
| **IR-43 [P0]（新）** | **条件分支多候选 `vec_push` + 重借用 → unsound FN**：C1/C2/C3 Man R22-code exit0 接受写被借 a3/b3；rustc 1.100.1 E0506 拒；L1 循环单候选双方拒；独立 P22 复跑；mainline 审计 `3f0c90e2` 同步发现；未修；**C+4 pinned `7539ff37` 含 R22 代码 → 受影响/不可验收**；GAP-03 P0 OPEN/P0 不 waiver；**R23 优先修复**（保守多基映射 + C1–C3/L1/R-12 测试）；更早构建未测、C+3 未测/冻结；R20 HOLD |
| **IR-44 [P2]（新；非产品/非阻断）** | Gate L61/L253/L260 仍写 P5/W2/完整 U5/长尾“发射后” vs D171 A；D175 恢复后 README/BOMB/Gate/计划总览/待修/design-review 横幅仍“全体 AI 暂停”；README GAP-01..31；design-review F-05/§4 GAP-01..34；BOMB §6 旧；修复后复评 |
| **C+4 当前** | **内部候选/未完成验收/非 release-ready/受 IR-43 影响/不代签不关闭**：pinned `7539ff37`；archive `candidate-c4-7539ff37`（10 items；verify audit 24/24）；Windows P20b+图标 4/4（raw/verify `b5adbbad`）；29FI 28/1；readiness 4/24；C+3 10/10 `98d3fd81` 冻结/C+2 9/9 `88ff6f05`；**Linux clean VM/final/docs pending**（verify/docs WIP）；无 Release/dev-latest |
| **D171 A** | 主体通过：BOMB-FULL1 §3.13/CORE-8/P1–P5/UI5/APP5/§2/§5；Gate L17/20/21/29；OQ-SCOPE-01 A；例外一致；D170 历史保留；**残留 Gate L61/L253/L260 + 横幅/README → IR-44**；F-15/25 章审计 pending |
| **D174** | 撤销通过：当前设计清单/规范无 ZRG-01/GAP-34/STAB7/BOMB-L6；22 GAP-01..33（32a/b/33；27 删除；34 撤销不复用）；17 §3.6.4 审计顺序保留；D170 审计/D173 0-risk 保留；优化停止（无优化提交；task-49 终止；ZRG 仅本地 untracked 不入清单/状态）；默认/兼容性不变；C+4 默认构建 |
| **D175 恢复** | 顺序通过：主线审计 `3f0c90e2`（R1–R22 证据一致；过期 IR-42 文档修复；新 C1–C3 FN 记录；未改核心；**R23 未启动**）；verify C+4 WIP/pending；docs C+4 同步 WIP；repair 待命；C+3/C+2 不动；R20 HOLD；无发布；P0/L2；D174 优化不恢复 |
| **计数（v28）** | 44 发现；CLOSED 26 + CWL 1 + FIXED 4 + PARTIAL 4 + OPEN 9（P0 4：IR-01/02/03/43；P2 5：IR-28/29/35/38/44；P1 0）；P0 6（2/4）；P1 12；P2 26（16/2/3/5）；29FI 28/1；readiness 4/24；C+4 独立 4/24；R23 未启；R20 HOLD；C+3/C+2 不变；F-03/F-02 OPEN；F-04 CWL；IR-39/40 CLOSED；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成 |
### P22-D176 更新（Lead 17:2x 采纳；P22/v28 写入）
- **IR-43 [P0]/IR-44 [P2] 接受**；v28 **44/OPEN 9（P0 4：IR-01/02/03/43；P2 5：IR-28/29/35/38/44；P1 0）**。
- **C+4 含 IR-43 → 不可验收/release-ready/关闭**；D176：**C+4 内部候选冻结、不重打、不发布；Linux clean VM/final 证据可继续（verify），C+4 final 验收 deferred 到 R23 修复/用户决定是否新候选（C+5）**；C+3/C+2 不动。
- **R23 由 D176 授权 B6-R23/40 = IR-43 修复轮**（C1–C3 拒、L1/R-12 对照、门/CI；不改无关/C+4/C+3/C+2；不恢复优化；R20 HOLD）；R23 收口后 independent 复核 IR-43（勿只看声明）；task-51 继续。
- **IR-44** Lead 修复中（Gate L61/253/260、D175 横幅、README GAP 01..33、review F-05/§4、BOMB §6）；修后 independent 复检/关闭意见（不代签）。
- **docs C+4 `37f511ff`**：HTML 318,127/`11eaa764…` 独立匹配（md 142,012；归档 8/8；34/34、19/19、33/33（-c4）；Linux/final PENDING；R23 未启动；IR-43/D176 下轮同步）；不写已验收/release-ready/发布。
### P22b 更新（IR-44 复检关闭；D176；v29）
- **IR-44 → CLOSED_BY_REVIEW（P2；非产品）**：D176 `629920c1` 修复核验通过——Gate L61/L253/L260→D171 A；D175 横幅→D176 当前/工作中；README GAP-01..33；design-review F-05/§4 历史澄清；BOMB §6 当前指针；残留非阻断（design-review L5 旧 D169 头；Gate L333/L351 旧 P1–P5 余项措辞）建议 Lead/docs 顺手清理。
- **v29**：**44 发现；CLOSED 27；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 4：IR-01/02/03/43；P2 4：IR-28/29/35/38；P1 0）**；27+1+4+4+8=44。
- **C+4**：D176 冻结/不重打/不发布/不可验收；final 验收 deferred 到 R23 修复/用户决定 C+5；Linux/final 证据可继续（verify WIP）；C+3/C+2 不动。
- **R23**：D176 授权 B6-R23/40 IR-43 修复；17:26 尚未提交（无 crates 改动/R23 文件）；independent 在 R23 收口后复核 IR-43（C1–C3/L1/R-12/门/CI/范围；勿只看声明）；task-51 继续。
- **docs C+4 `37f511ff`**：HTML 318,127/`11eaa764…`；md 142,012；归档 8/8；34/34、19/19、33/33（-c4）；Linux/final PENDING；R23 未启动；IR-43/D176 下轮同步；无 overclaim。
### P22c 更新（IR-43 关闭；R23 复核；verify/docs/C+4 final；v30）
- **IR-43 → CLOSED_BY_REVIEW（P0）**：R23 `304ff0ab` 修复独立复核通过——C1/C2/C3 exit1、L1 exit1、A/B 对照、R-12 11/11、rustc E0506/E0499；borrow 65/总 1797；门 912.5s/1797/0/6/146+QEMU 8/8+TOTAL 34/0；CI `51559858554` success 4 job；回填 `dfe2f010`；范围仅 `check.rs`+`borrow_soundness.rs`；不碰 C+4/C+3/C+2/优化；GAP-03/GL-11c OPEN；R20 HOLD。
- **C+4 final**：证据齐（verify `f84899ee`：Windows 4/4/audit 24/24/Linux clean VM **43/0/1**/IR-43 复现）但 pinned `7539ff37` 仍含旧 IR-43（R22）→ **冻结/不重打/不发布/不可验收/非 release-ready/final DEFERRED**；R23 不进 C+4；C+5 由 Lead/用户；不代签。
- **verify `f84899ee`**：Linux 43/0/1 PASS（run1/2 41/2 为测试脚本 bug 已修；rpm/E03 NOTE；raw SHA 4/4）；IR-43 在 C+4 pinned 独立复现（C1–C3 rc0 FN；L1 rc1 正确拒）；无 overclaim。
- **docs task-54 `c6950106`**：HTML 319,419/`24f1d91e…`；md 143,189；归档 9/9；34/34、19/19、33/33（-d176）；无 overclaim；**L1 误标 FP → docs task-55 待修（非阻断；不新开 IR）**。
- **v30**：**44 发现；CLOSED 28；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；28+1+4+4+7=44；P0 6（3/3）；P1 12；P2 26（17/2/3/4）；29FI 28/1；readiness 4/24；C+4 独立 4/24；R23 clean 收口；R20 HOLD；C+3/C+2 不变；F-03/F-02 OPEN；F-04 CWL；IR-39/40/41/42/44 CLOSED；无发布/P0 不 waiver/L2。
### P23 更新（IR-45 保持 OPEN；R25 部分修复；N5 residual；v31）
- **IR-45 保持 OPEN [P0]**（不关闭；R25 仅部分修复）：R25 `57e69437` 修复 A/B/G1–G5（R24 基线 **FN 7 类**：A b3、B b3、G1 d3、G2 y1、G3 x、G4 z、G5 z；A c3/G3 g 在 R24 已拒；R25 9/9 拒；Rust 9/9 E0506；R24 回归/R-12 11/11；R25 测试 **8 拒+4 允**；原“9 类/9+5”文案历史保留并更正 P23/D177；不新开 IR）；**但 R26 WIP 报告发现 N5/N5a/N5b/N5c（条件分支聚合 RHS 字段投影/嵌套）R25 仍 exit0 FN**（独立 R25 临时构建 `C03B8B12…` 确认；Rust E0506 拒；R26 WIP 修；R26 未提交/无门/CI/回填；当前 WIP 构建 N5 拒仅预览非验收）；**IR-45 关闭仅在 R26 提交/门/CI/回填后独立复核（P23b/P24）→ 届时 v32（45/CLOSED 29/OPEN 7）**。
- **v31**：**45 发现；CLOSED 28；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 4：IR-01/02/03/**45**；P2 4：IR-28/29/35/38；P1 0）**；P0 7（3 闭：IR-31/42/43；4 开）；P1 12；P2 26（17/2/3/4）；28+1+4+4+8=45。
- **R25 轮/证据**：仅 `check.rs`+326/`borrow_soundness.rs`+90；门 848.2s/1799/0/6/146+QEMU 8/8+TOTAL 34/0；CI `51573236079` success 4 job；回填 `1eac7c22`；borrow 67/总 1799；R24 回归/R-12 11/11；GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD。
- **C+4**：pinned `7539ff37` 含旧 IR-43/IR-45、不含 R23–R26 → 冻结/deferred/不可验收/不重打/不发布；R23–R26 不进 C+4；C+5 用户/Lead；不代签。
- **D177/v31**：Lead D177/v31 登记 IR-45 OPEN + R24 基线更正（不关闭；关闭待 R26）；D177 `05f35914` 已落 v30/L1 修正（不含 R25/IR-45）；verify task-58 复现中（对齐；不代签）；docs task-55 不含 R25/IR-45，下轮另同步；R26 WIP；task-57 继续。
### P24 更新（IR-45 关闭；R26 复核；C+4 D178；v32）
- **IR-45 → CLOSED_BY_REVIEW（P0）**：fix=R25 `57e69437`（部分：A/B/G1–G5；R24 FN 7；R25 9/9；测试 8 拒+4 允；原 9 类/9+5 文案更正 P23/D177）+ **R26 `f646277b`**（N5/N5a/N5b/N5c；R26 测试 4 拒+4 允；borrow 68/总 1800）；门 829.1s/1800/0/6/146+QEMU 8/8+TOTAL 34/0；CI `51578632026` success 4 job；回填 `d8a5bb22`；独立复核 N5 族 R25 exit0→R26 拒、N1/N1b/N2/N3/N4/N6/N7 拒、K8–K12 允、R25 A/B/G 9/9、R24 回归、R-12 11/11、Rust N5 4/4 E0506+A/B/G 9/9 E0506；范围仅 `check.rs`+`borrow_soundness.rs`；不碰 C+4/C+3/C+2/优化；GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD；不宣称全部条件聚合/GAP-03 关闭。
- **C+4（D178 `5f4b0ded`）**：用户选 A——**暂不做 C+5；C+4 冻结留档（不验收/不重打/不发布/final DEFERRED）**；R23–R26 不进 C+4；下一内部候选等 B6 40/40 或 Gate-L 里程碑；C+3/C+2 不动；无 Release/dev-latest；不代签。
- **v32**：**45 发现；CLOSED 29；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；P0 7（4 闭：IR-31/42/43/45；3 开）；P1 12；P2 26（17/2/3/4）；29+1+4+4+7=45。
- **D177/v31 + D178**：Lead D177/v31 登记 IR-45 OPEN+R24 基线更正；P24 关闭 → v32；Lead 随后同步 open_ir v32（45/CLOSED 29/OPEN 7；P0 3；P2 4；ir45 CLOSED；independent_commit=P24；R26 clean/CI/回填 d8a5bb22；C+4 冻结/D178；R26–R40）；verify task-58（R25 residual `bf59af98` + R26 repro：n5_fixed/r25_fix_verified/r26_n5_fix_verified；对齐；不代签）；docs 下轮同步 R25/R26/IR-45/C+4/D178；R26 clean 收口；R27+；task-57 收尾。
### P25 更新（IR-46 关闭；R27 复核；v34）
- **IR-46 → CLOSED_BY_REVIEW（P0）**：fix=R27 `a45b1880`；CI `51585696897` success 4 条；回填 `7b9f5275`；R26 基线 FN 5 类（M0 写 x、M1 写 x、M1b 写 y、M2 写 x、M3 旧 z）→ R27 全拒；Rust 1.100.1 M0/M1/M1b/M2/M3 E0506；M0b/q-only/q-dead/unrelated 允；M3 拒（Rust 亦拒）；M1c R26/Rust 允→R27 保守拒；q 活跃重赋 r R26/R27 拒、Rust 允（保守拒；报告 rustc-claim 不准确）；R23–R26 回归/R-12 11/11；R27 范围仅 `check.rs`+`borrow_soundness.rs`；borrow 69/总 1801；门 905.9s/1801/0/6/146+QEMU 8/8；不碰 C+4/C+3/C+2/优化。
- **更正**：R27 测试实际 **6 拒+5 允（11 例）**，非 9+4；M1c 不在测试；历史保留，P25/D181/docs 更正；不新开 IR；IR-46 仍 P0、修复有效。
- **C+4（D178）**：冻结留档/暂不做 C+5/不验收/不重打/不发布/final DEFERRED；含旧 IR-43/IR-45/IR-46；R23–R27 不进 C+4；下一内部候选等 B6 40/40 或 Gate-L；C+3/C+2 不动；无 Release/dev-latest；不代签。
- **D179/D180/GAP-35**：仅记录（范围=语言+编辑器/Pure 暂缓；更新=先卸载再安装；GAP-35 OPEN；未实现/未验收）；不代签。
- **v34**：**46 发现；CLOSED 30；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；P0 8（5 闭：IR-31/42/43/45/46；3 开）；P1 12；P2 26（17/2/3/4）；30+1+4+4+7=46。
- **D181/v33→v34**：D181 `d62f911c` 登记 IR-46 OPEN（v33 46/OPEN 8）；P25 关闭 → v34；Lead 同步 open_ir v34（46/CLOSED 30/OPEN 7；P0 3；P2 4；ir46 CLOSED；independent_commit=P25；R27 clean/CI/回填 `7b9f5275`；D179/D180/GAP-35；C+4 冻结/D178；R27–R40）；verify task-64 对齐；docs 下轮同步；R27 遗留 Gate/17/21 WIP 未触碰；R28 WIP；task-63 收尾。
### P26 更新（IR-47 关闭；R28 clean；暂停；v36）
- **IR-47 → CLOSED_BY_REVIEW（P0）**：fix=R28 `110b9d2b`；CI `51592276033` success 4 条；回填 `2876e8a7`；R27 基线 FN 8 例（R1 写 x、Q4b 写 x/else y、R2b、R3b、R5b/R6、Q5b else y）→ R28 全拒；Rust 8/8 E0506；Q4b q only/q 死后允；R23–R27 回归/R-12 11/11 保留；R28 范围仅 `check.rs`+`borrow_soundness.rs`；borrow 70/总 1802；门 834.9s/1802/0/6/146+QEMU 8/8；不碰 C+4/C+3/C+2/优化；R28 clean 收口。
- **更正**：R1 旧 z 带 q：R27 拒/R28 允/Rust 带 q 拒（无 q 允）→ 语义安全但非 rustc 对齐；R27 旧 z 拒与 rustc 一致，不能断言 FP；Q5b/条件元素旧 z：R27/R28/Rust 均拒（对齐）；Q4b else y 为补测（R27=0→R28=1）；R28 测试 7 拒+3 允准确；历史保留，P26/D187/docs 更正；不新开 IR。
- **C+4（D178）**：冻结留档/暂不做 C+5/不验收/不重打/不发布/final DEFERRED；含旧 IR-43/IR-45/IR-46/IR-47；R23–R28 不进 C+4；下一内部候选等 B6 40/40 或 Gate-L；C+3/C+2 不动；无 Release/dev-latest；不代签。
- **D185/D186**：白帽可选组件不列入 1.0/BOMB、不阻塞（用户选 A）；BOMB/1.0 不变；待 Pure 系统开发再写；当前未设计/未实施；仅记录不代签。**D179/D180/GAP-35**：仅记录；未实现/未验收。
- **v36**：**47 发现；CLOSED 31；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；P0 9（6 闭：IR-31/42/43/45/46/47；3 开）；P1 12；P2 26（17/2/3/4）；31+1+4+4+7=47。
- **暂停/待办**：`87bd1e6b` 用户暂停；**B6-R28 clean 收口后暂停；R29–R40 未启动（B6 28/40；余 12 轮）；恢复需用户明确指令**；D187/v35 → Lead 落 v36；docs task-67 待；repair task-62 待；verify task-69 对齐；R20 HOLD；task-68 收尾。
- **B7 更新（21:29–21:30）**：用户「清除待发送目标→重新开 40 轮从 R1 跑」；**B6 中止于 R28/40**（`87bd1e6b` 暂停历史保留；R29–R40(B6) 未启动）；**B7 R1–R40 新批启动**（`4ce4a39e`/`fa5919db`；新 goal active/armed；roundsStarted=0；maxGoalRounds=40 → B7-R1=1/40；goal rounds 29–68；台账 `mainline-40-rounds-2026-12-24-b7.md`）；B7 R1+ 未审/未触碰；本 P26 结论不变（IR-47 CLOSED/v36；R28 clean；B6 28/40）；不代签/不发布/P0 不 waiver/L2。
### P27 更新（B7 R1–R18 / IR-48..62 关闭；R5/R6/R9 精度；v38）
- **IR-48..62 → CLOSED_BY_REVIEW（P0；15/15；无逐项保留）**：R28 `110b9d2b` 基线 vs B7 R18 `9cc3add2`：152 B7 探针 **73 FN→拒** + **R1 旧 10 sibling-allow 10/10 R28=0→R18=1**（rustc E0506；旧 allow 过宽 FN；更正接受）；Rust 每候选真实拒例（R8 KD E0506；R15 CL3b E0506/CL3c E0524；R16 UA E0506；其余）；保守拒项（R8 HB/HA/IA；R15 CL3/TA；R16 UB/UC/TB）安全方向并记录/更正；R5 1+R6 2+R9 3 FP→允（精度；Rust 允；无新 P0）；R-12 11/11；R23–R28 回归；R18 同族 R1–R4；18 门/18 CI/18 回填/范围；B7 18/40=45%；B7 R19 WIP 未触碰。
- **v38**：**62 发现；CLOSED 46；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；P0 24（21 闭：IR-31/42/43/45/46/47 + IR-48..62；3 开）；P1 12；P2 26（17/2/3/4）；46+1+4+4+7=62。
- **C+4/D189/待办**：C+4 冻结留档/不验收/不重打/不发布/final DEFERRED；含旧 IR-43/45/46/47；**不含 R23–R28/B7 R1–R18**；C+5=A；C+3/C+2 不动；D185/D186/D179/D180/GAP-35 仅记录；D189/v37 → Lead 落 v38；verify task-72 对齐（`verify-b7-rust-results.json`；最终报告待；不代签）；docs task-73 待；B7 R19+ 另派 P28；R20 HOLD；无发布/P0/L2。
### P28 更新（B7 R19/IR-63 保持 OPEN；YD 残留 FN；v39 保持）
- **IR-63 保持 OPEN [P0]；不给 v40**：R19 `aa2cdc55` 部分修复——YA/YB/YC 3/3 拒（Rust E0506/E0499/E0506）；YL/YM/YN 允；R18 常量 XA/XB/XAshared/XN 保持；R-12 11/11；R23–R28 回归；门 1144.4s/1821/0/6/146+QEMU 8/8；CI `51700005618` success 4 job；回填 `6ae72c4c` docs-only；borrow 89/总 1821；测试 3 拒+3 允（YD 不在测试）。**残留 YD**：`idx` 条件恒 0（非直线块）→ `q=&mut *vec_get(sv.v,idx); z2=6; *q=7`：R18=0/R19=0 允；Rust E0506 z2；R1 K4 同形 R18/R19 拒；R19 YC（idx=1）拒；R19 报告“安全顺序写”不成立；verify YD Rust E0506；YD 应拒未拒→FN（IR-63 族）。
- **v39 保持**：**63 发现；CLOSED 46；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 4：IR-01/02/03/63；P2 4：IR-28/29/35/38；P1 0）**；P0 25（21 闭：IR-31/42/43/45/46/47 + IR-48..62；4 开）；P1 12；P2 26（17/2/3/4）；46+1+4+4+8=63。
- **C+4/D193–D197/待办**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R19）；C+5=A；C+3/C+2 不动；D193–D197 仅记录；设计 26/27 不在本任务；verify task-75 数据对齐（`allow4` 反映 R19 行为非 Rust 安全；不代签）；docs task-76 待；R20 WIP 未触碰；**R20 补 YD 或 Lead 明确 YD 口径**；P29（R20–R24）待派；R20 HOLD；无发布/P0/L2。
### P29 更新（B7 R19–R23 收口；IR-63/64/65/66/67 CLOSED；v43）
- **IR-63/64/65/66/67 → CLOSED_BY_REVIEW [P0]**：R19 YD 复检（R18→R19→R20；YD×3；R19 残留 YD；R1 K4/YC；Rust E0506）+ R20/IR-64（F1/F3/F4/G4/G6/G7/G8；G5 回归；G7 补测；测试 10+5；borrow 90/1822；门 991.7s；CI `51723172241` success；回填 `cfa85843`）+ R21/IR-65（N3/M1/M4/M3；N6/N7；测试 4+4；borrow 91/1823；门 902.3s；CI `51727863991` success；回填 `78ec2668`）+ R22/IR-66（Q2g/Q2k；Q2b/Q2o 回归；Q2j 解析；Q2o E0506；测试 4+4；borrow 92/1824；门 1088.0s；CI attempt1 P-18 偶发 → 重跑 `78ec2668`/`51736958315` success 4/4；回填 `97328c74`）+ R23/IR-67（R1f/R2c/R2d；R2b 回归；R9/R10 保守；测试 4+4；borrow 93/1825；门 969.2s；CI `51768314744` success；回填 `1866879a`）；R-12 11/11；探针 0 diff；回归保持；R24 WIP 未审（不属 P29）。
- **v43**：**67 发现；CLOSED_BY_REVIEW 51；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；closed 52（51+1）；P0 29（26 闭：IR-31/42/43/45/46/47 + IR-48..62 + IR-63..67；3 开）；P1 12；P2 26（17/2/3/4）；51+1+4+4+7=67；B7 23/40=57.5%；R24–R28 → P30；不预判 v44。
- **C+4/D193–D212/待办**：C+4 冻结/D178（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R23）；C+5=A；C+3/C+2 不动；D193–D212 仅记录；设计 26/27 不在本任务；verify task-78 对齐（R24 待；不代签）；docs R23 批 `fa028816`（v42 快照）；R24 批更新 v43；R24 WIP 未触碰；P30（R24–R28）；R20 HOLD；无发布/P0/L2。
### P30 更新（B7 R24–R29/IR-68..72 候选复核通过；IR-68..72 待 Lead 登记/收口；v43 不变；D216 暂停）
- **P30 复核通过（未关闭）**：R24 `b5a4e039`/IR-68（S6/S6c/S6d/S3b 4 新 FN；residual S2b→R25；4+4；borrow 94/1826；门 982.7s；CI `51773760666` success 4/4）；R25 `d8245cf9`/IR-69（Q1/Q2/Q7 3 新 FN；修 S2b；Q11 保持+额外诊断；4+4；95/1827；819.1s；CI `51778422827`；回填 `599c05a4`）；R26 `f2c2bc48`/IR-70（C1/C3 2 新 FN；4+4；96/1828；865.8s；CI `51782728167`；`7a6c7436`）；R27 `3ac30fc1`/IR-71（G1/G3/G5/G6/G7/G8 4 新 FN；4+4；97/1829；974.5s；CI `51788558705`；`ca367533`）；R28 `16162997`/IR-72（N1/N2/N14/N17/N18 4 新 FN；4+4；98/1830；939.2s；CI `51794124338`；`5e81e9d2`）；R29 `8275d8d7`（R27 近似 FP：P1/P3/P9/P13/P15 R28=1→R29=0 4 FP 修；P2/P4/P5/P11/P14 保持；4+4；99/1831；906.3s；CI `51799130362`；`2acacf4b`；残余 R1/P16→B8-R1/IR-73，不属 P30）。
- **独立证据**：R23 `2f5aae87` 基线 + R24–R29 临时构建；48 探针逐轮；R1–R23+old10 216 探针 R23→R24..R29 逐轮 0 diff；R23–R28 回归保持；R-12 全部 11/11；Rust 对照；CI API 4/4 各轮；范围仅 check.rs+borrow_soundness；回填 docs-only；B8 WIP 未触碰。
- **不关闭/不 v44（D216）**：IR-68..72 未登记/未计入；**v43 保持 67/CLOSED_BY_REVIEW 51/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3：IR-01/02/03；P2 4；P1 0）**；closed 52；P0 29/26 闭；B7 归档 29/40；B8 20/40（R1–R20；R21 WIP 未触碰）；B8 IR-73..77 不属 P30；R30–R40 未跑；不预判 v44；待 Lead 登记 IR-68..72 → 关闭/按实际 v44+；C+4 冻结/D178（不含 R23–R28/B7 R1–R29）；C+5=A；D193–D216 仅记录；教程 v0.3.0；verify task-83/docs task-84 WIP；R20 HOLD；无发布/P0/L2；按 D216 暂停。
### P31 更新（B8 R1–R21/IR-73..77 复核通过；IR-73..77 待 Lead 登记/收口；v44 不变；不预判 v45）
- **P31 复核通过（未关闭）**：IR-73（R1 `d8227738`：R1/P16 拒；T1 sh2 FP 修；4+4；borrow 100/1832；门 937.3s；CI `51802269662`；回填 `99f4a573`）；IR-74（R2 `b190f221`：4 新 FN；4+4；101/1833；802.1s；CI `51867036438`；回填 `0b27470f`）；IR-75（R3 `ef06a329`：F1/J2/J4 Rust E0506；4 新 FN；4+4；102/1834；794.0s；CI `51869639375`）；IR-76（R4 `b46e6ca6`：4 新 FN；4+4；103/1835；893.7s；CI `51872227585`）；IR-77（R5 `7688170a`：4 新 FN；4+4；104/1836；931.7s；CI `51874835028`；回填 `55d09fa8`）；R6–R21 边界修复（FP/FN；无新 IR；R8 attempt1 P-18→重跑 `e3850291` success；R19 含 nll.rs；R20/R21 lower.rs；R21 S6 已知 FP→R22 `0b2b508c`，不属 P31）。
- **独立证据**：R0=B7-R29 + R1–R21 临时构建；172 B8 探针逐轮；B7 255 探针 R0→R21 仅 6 处 FP 缓解（R15/R16 旧保守闭包；无 FN 回归）；R23–R28 回归保持；**R-12 全部 21 轮 11/11**；Rust 对照；CI API 21 轮成功；范围仅 check/lower+borrow（R19 +nll.rs）；回填 docs-only；R22 WIP 未触碰。
- **不关闭/不 v45（待 Lead 登记）**：IR-73..77 有效 P0 候选，未登记/未计入；**v44 保持 72/CLOSED_BY_REVIEW 56/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3：IR-01/02/03；P2 4；P1 0）**；closed 57；P0 34/31 闭；B7 归档 29/40；B8 21/40（R22 `0b2b508c` 不入 P31/未审）；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R21）；C+5=A；D193–D220 仅记录；教程 v0.3.2；verify task-86/docs task-84 WIP；R20 HOLD；无发布/P0/L2；task-85 待 Lead 登记/收口。
### P32a 更新（B8 R22 单元复核通过；残余 C1–C3→R23+；R23–R31 待；v45 不变；不预判 v46）
- **R22 复核通过（P32a）**：`0b2b508c`/回填 `0cc293a6`；R21 残留 S6/R11 边界 FP；**仅 S6/S6d R21→R22 FP 修复**；S6b/S6e R21 已允（报告行更正）；S6g/S6h/R1/R2 保持拒；**残余 C1/C2/C3（Rust 允）→ 候选 R23+**；测试 4+4；borrow 121/1853；R-12 11/11；B8 R1–R21 探针 2 diff；B7 255 探针 0 diff；范围仅 check.rs+borrow；回填 docs-only；CI `51927171521` success；门尝试1 并发 flake→尝试2 1086.1s/1853+QEMU 8/8；R23 WIP 未触碰；R24–R31 待。
- **不关闭/不 v46**：R22 无新 IR；v45 保持 77/CLOSED_BY_REVIEW 61/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 62；P0 39/36 闭；B8 22/40；B7 归档 29/40；R23–R31 → P32 批次；R32–R40 下一批；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R22）；C+5=A；D193–D222 仅记录；教程 v0.3.2；verify task-86 完成；verify task-89 repair zip（不属 P32；GAP-35 OPEN）；docs task-84 WIP；R20 HOLD；无发布/P0/L2；task-90 待 R23–R31。
### P32b 更新（B8 R23 单元复核通过；R24–R31 待；v45 不变；不预判 v46）
- **R23 复核通过（P32b）**：`57fa1a0d`/回填 `14d14073`；R22 残留 C1–C3 收口 / R8/R12 边界 FP；R22→R23 探针 **4 处 FP 修复**（C1/C2/C3/C6）；C8/C9/C11/C12/M1 保持拒；**C10 R22 已允（报告行更正）**；**C7 不在探针/测试（独立未覆盖；记录）**；测试 5+5；borrow 122/1854；R-12 11/11；B8 R1–R22 探针 4 diff；B7 255 探针 0 diff；Rust C1/C2/C3/C6/C7/C10 0、C8/C9/M1 E0503；范围仅 check.rs+borrow；回填 docs-only；CI `51931952350` success；门尝试1 884.0s/1854+QEMU 8/8；R24 WIP 未碰；R25–R31 待。
- **不关闭/不 v46**：R23 无新 IR；v45 保持 77/CLOSED 61/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4）；closed 62；P0 39/36；B8 23/40；B7 归档 29/40；R24–R31 → P32 批次；R32–R40 下一批；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R23）；C+5=A；D193–D223 仅记录；教程 v0.3.2；verify task-91（P32/R22；R23–R31 待）；verify task-89（repair zip；不属 P32）；docs WIP；R20 HOLD；无发布/P0/L2；task-90 待 R24–R31。
### P32c 更新（R24–R25 复核通过；IR-78 → CLOSED_BY_REVIEW；v47 78/CLOSED 62/OPEN 7；R26–R31 待；不预判 v48）
- **R24 复核通过（含 IR-78 候选）**：`61d953a9`/回填 `d66a1d90`；V1/V2/V6/V7/V18/Y1 R23 拒→R24 允（6 FP）；V4/V8/V10/V12/Y6 保持；IR-78 X1–X7 R21–R24 允 vs Rust 拒；X8 拒；**W1/W2/B4/D5 非 FP（D226：Rust E0503；R24 §4 更正；R25 不改允）**；测试 6+5；borrow 123/1855；R-12 11/11；B8 R1–R23 探针 6 diff；B7 0 diff；CI `51935210961` success；门 975.6s/1855；R24 无其它新 IR。
- **R25 复核通过（IR-78 保守收口；D226 更正）**：`bfcb0c29`/回填 `78a162c4`；X1–X7/Z11 改拒；X8/Z6 保持；**Z3/Z4 新保守 FP（Rust 0；候选 R26+）**；W1/W2/B4/D5 保持拒（Rust E0503；D5 E0503）；测试 7+12；borrow 124/1856；R-12 11/11；B8 R1–R24 gate 探针 0 diff；B7 0 diff；CI `51937899340` success；门 1059.0s/1856；范围 lower.rs+borrow；backfill docs-only。
- **IR-78 → CLOSED_BY_REVIEW [P0]**（D224 登记；R25 修；P32c 复核；D226 更正；P31 覆盖缺口记录）；R24–R25 无其它新 IR；R25 残余 Z3/Z4 保守 FP → R26+；**v47：78/CLOSED_BY_REVIEW 62/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 63；P0 40/37**；B8 25/40；B7 归档 29/40；R26 WIP；R27–R31 待；不预判 v48；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R25）；C+5=A；D193–D227；教程 v0.3.2；verify task-91（R25/关闭待补）；verify task-89（repair zip；不属 P32）；docs WIP；R20 HOLD；无发布/P0/L2；task-90 待 R26–R31。
### P32d 更新（B8 R26 复核通过；IR-79 → CLOSED_BY_REVIEW；v49 79/CLOSED 63/OPEN 7；R27–R31 待；不预判 v50）
- **R26 复核通过**：`31282152`/回填 `1976aece`；数组元素字段引用读 FP（A1–A4 + 普通字段 A10 R25 拒→R26 允；5 gate 探针）；A8/A9/A11 保持拒（Rust E0503）；**IR-79 候选** X1/X2/X5/X6/X7 R25 允→R26 拒（Rust E0503/E0499）；**X3/X4/Z3/Z4 保守 FP（Rust 允、R26 拒）**；Z1/Z2 允；结构体保持；测试 1858（9+3 + 3+10）；borrow 126；R-12 11/11；B8 R1–R25 gate 探针 0 diff；B7 255 探针 0 diff；范围 check.rs+lower.rs+borrow；回填 docs-only；CI `51941099709` success；门 1010.6s/1858+QEMU 8/8；R26 无其它新 P0。
- **IR-79 → CLOSED_BY_REVIEW [P0]**（D228 登记；R26 保守收口；P32d 复核）；**R26 残余 X3/X4/Z3/Z4 保守 FP→R27+**；IR-78 保持 CLOSED；**v49：79/CLOSED_BY_REVIEW 63/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 64；P0 41/38**；B8 26/40；B7 归档 29/40；R27 WIP；R28–R31 待；不预判 v50；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R26）；C+5=A；D193–D229；教程 v0.3.2；verify task-91（R26/IR-79 关闭待补）；verify task-89（repair zip；不属 P32）；docs WIP；R20 HOLD；无发布/P0/L2；task-90 待 R27–R31。
### P32e 更新（B8 R27 复核通过；无新 IR；X3/X4/Z3/Z4→R28+；v49 不变；R28–R31 待；不预判 v50）
- **R27 复核通过**：`eae13d3c`/回填 `cccdeabd`；结构体/元组字段 Vec 元素字段引用读 FP（P1–P4/P6/P8/P9 R26 拒→R27 允；7 探针）；P5/P7 保持拒（Rust E0503）；O5–O9 保持拒；A10 更正对照（R25/R26 均允）；**X3/X4/Z3/Z4 仍保守 FP→R28+**；无新 P0/IR；测试 7+2；borrow 127/1859；R-12 11/11；B8 R1–R26 gate 探针 0 diff；B7 255 探针 0 diff；范围仅 check.rs+borrow；回填 docs-only；CI `51944234368` success；门 1110.5s/1859+QEMU 8/8。
- **v49 保持**：79/CLOSED_BY_REVIEW 63/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 64；P0 41/38；B8 27/40；B7 归档 29/40；R28 WIP；R29–R31 待；不预判 v50；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R27）；C+5=A；D193–D230；教程 v0.3.2；verify task-91（R27 待补）；verify task-89（repair zip；不属 P32）；docs WIP；R20 HOLD；无发布/P0/L2；task-90 待 R28–R31。
### P32f 更新（B8 R28 复核通过；无新 IR；array X3/X4→R29+；v49 不变；R29–R31 待；不预判 v50）
- **R28 复核通过**：`298aac98`/回填 `ba536795`；元素接收者 + 纯标量/字面量实参（Z3/Z4 保守 FP 收口；VZ1–VZ7/AZ1–AZ3 R27 拒→R28 允；10 gate 探针）；X1/X2/X5/X6/X7 保持拒；**Vec X3/X4 非 FP（D231；Rust 拒一致）**；**array X3/X4 保守 FP（Rust 允）→R29+**；零实参/结构体保持；无新 P0/IR；测试 10+11；borrow 128/1860；R-12 11/11；B8 R1–R27 gate 探针仅 R25/R26 Z3/Z4 4 项；范围 lower.rs+borrow；回填 docs-only；CI `51947287062` success；门 941.6s/1860+QEMU 8/8。
- **v49 保持**：79/CLOSED_BY_REVIEW 63/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 64；P0 41/38；B8 28/40；B7 归档 29/40；R29 WIP；R30–R31 待；不预判 v50；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R28）；C+5=A；D193–D231；教程 v0.3.2；verify task-91（R28 待补）；verify task-89（repair zip；不属 P32）；docs WIP；R20 HOLD；无发布/P0/L2；task-90 待 R29–R31。
### P32g 更新（B8 R29 复核通过；无新 IR；Q7 更正；array X3/X4→R30+；v49 不变；R30–R31 待；不预判 v50）
- **R29 复核通过**：`78d71113`/回填 `00fd1cdf`；重借用局部 `r=&mut *w.r` 祖先事实剥离 FP（R1/R5/R6 R28 拒→R29 允；3 gate 探针）；R2/R3/R4/R7 保持拒（Rust E0503）；**Q7 R28 已允（探针 0→0；报告行过宽，更正）**；Z3/Z4 保持允；**array X3/X4 保守 FP→R30+**；Vec X3/X4 非 FP；无新 P0/IR；测试 4+4；borrow 129/1861；R-12 11/11；B8 R1–R28 gate 探针 0 diff；B7 255 探针 0 diff；范围仅 check.rs+borrow；回填 docs-only；CI `51950369896` success；门 928.0s/1861+QEMU 8/8。
- **v49 保持**：79/CLOSED_BY_REVIEW 63/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 64；P0 41/38；B8 29/40；B7 归档 29/40；R30 WIP；R31 待；不预判 v50；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29）；C+5=A；D193–D232；教程 v0.3.2；verify task-91（R29 待补）；verify task-89（repair zip；不属 P32）；docs WIP；R20 HOLD；无发布/P0/L2；task-90 待 R30–R31。
### P32 暂停注记（D233；R22–R29 已复核；R30–R31 未开始；P32 终稿待恢复；v49 不变；不预判 v50）
- **用户 2026-12-26 21:0x「本轮结束后先暂停」「先暂停」（D233）**：**B8 在 R29 收口后暂停，R30–R40 未开始；恢复需用户明确指令**；P32 已复核 R22–R29（P32a–P32g；`3fc06e4c`）；R30–R31 待恢复；P32 终稿待齐。
- **已完成（P32a–P32g）**：R22（S6/S6d FP）；R23（C1/C2/C3/C6 FP；C10 更正；C7 未覆盖）；R24（V FP；IR-78 候选）；R25（IR-78 保守收口；Z3/Z4 FP；D5 E0503）；R26（数组读 FP；IR-79 候选；A10 更正）；R27（结构体/元组字段 Vec 读 FP）；R28（Z3/Z4 标量实参 FP；Vec X3/X4 非 FP；array X3/X4 FP）；R29（重借用局部祖先 FP；Q7 更正；array X3/X4 FP）。**IR-78/IR-79 → CLOSED_BY_REVIEW [P0]**；R22–R29 无其它新 IR；剩余已知 FP：array X3/X4→R30+。
- **状态**：**v49 保持 79/CLOSED_BY_REVIEW 63/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 64；P0 41/38**；**B8 29/40=72.5%（R1–R29 收口；R30–R40 未开始）**；B7 归档 29/40；**task-90 保持 in_progress**；不预判 v50；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29）；C+5=A；D193–D233；教程 v0.3.2；verify task-91（R29 待补；R30–R31 待）；verify task-89（repair zip；不属 P32）；docs WIP；R20 HOLD；无发布/P0/L2；**恢复后：R30–R31 到齐 → P32 终稿**。注记：`independent-review-p32-pause-2026-12-26.md`。
### P32 终稿/归档更新（B8 归档 29/40；P32 R22–R29 通过；R30–R31 未跑；IR-78/IR-79 CLOSED；R29 verify 待补；v49 不变；不预判 v50；task-90 完成）
- **P32 归档范围复核通过（B8 R22–R29；8 轮；P32a–P32g + 终稿）**：R22 S6/S6d FP；R23 C1/C2/C3/C6 FP（C10 更正；C7 未覆盖）；R24 V FP + IR-78 候选（W/D5 非 FP D226）；R25 IR-78 保守收口（Z3/Z4 FP；D5 E0503）；R26 数组读 FP + IR-79 候选（A10 更正）；R27 结构体/元组字段 Vec 读 FP；R28 Z3/Z4 标量实参 FP（Vec X3/X4 非 FP；array X3/X4 FP）；R29 重借用局部祖先 FP（Q7 更正；array X3/X4 FP）。
- **IR-78/IR-79 → CLOSED_BY_REVIEW [P0]**（D227/D230；P32c/P32d 复核；D226/A10 更正；P31 覆盖缺口记录）；R22–R29 无其它新 P0/IR；归档时剩余已知 FP：array X3/X4、S7 嵌套重借用（→B9-R2+）。
- **归档/未跑**：**B8 归档 29/40（R1–R29 收口；R30–R40 未跑）**；**R30–R31 未跑**（不属 P32 归档）；**R29 verify 待补**（verify task-93；独立 P32g 已复核；不代签）；B9 1/40（R1 `f2b1c0c0`/回填 `ed41b771`；门 943.3s/1862；CI `51953235872` success；borrow 130；R2 WIP）；**v49 保持 79/CLOSED_BY_REVIEW 63/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 64；P0 41/38**；不预判 v50；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29）；C+5=A；D193–D235；教程 v0.3.2；verify task-91/93/task-89；docs task-94；R20 HOLD；无发布/P0/L2；**task-90 完成；P33（task-92）启动**。
### P33a 更新（B9-R1 复核通过；无新 IR；S7/array X3/X4→B9-R2+；B9 1/40；R2 WIP；v49 不变；不预判 v50）
- **B9-R1 复核通过**：`f2b1c0c0`/回填 `ed41b771`；重借用局部跨根祖先事实 FP（S4/S5/S6 B8-R29 拒→B9-R1 允；3 探针）；T1/T2/T4/T5 保持拒（Rust E0503）；T3 根在前保持；S1/S2/S3/S8/S9 保持允；**S7 嵌套重借用仍拒（Rust 0；FP）→B9-R2+**；**array X3/X4 仍拒（Rust 0；保守 FP）→B9-R2+**；Vec X3/X4 非 FP；Z3/Z4 允；无新 P0/IR；测试 5+5；borrow 130/1862；R-12 11/11；B8 R1–R29 gate 探针 0 diff；B7 255 探针 0 diff；范围仅 check.rs+borrow；回填 docs-only；CI `51953235872` success；门 943.3s/1862+QEMU 8/8。
- **状态**：**v49 保持 79/CLOSED_BY_REVIEW 63/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 64；P0 41/38**；**B9 1/40**；**B8 归档 29/40（R30–R40 未跑；P32 归档终稿 `91d2d834`；task-90 完成）**；B7 归档 29/40；R2 WIP；R3–R10 待；不预判 v50；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1）；C+5=A；D193–D235；教程 v0.3.2；verify task-91/93（B8 R29 待补；B9 待）；verify task-89（repair zip；不属 P33）；docs task-94 WIP；R20 HOLD；无发布/P0/L2；task-92 待 R2–R10。
### P32/P33 verify 对齐补记（R29 verify 完成；P32 归档 verify 完成；B9-R1 verify 完成；B9-R2 WIP）
- **verify `f1df908c`**：P32 终稿归档（B8 R22–R29；R30–R31 未跑；task-91 完成）——R29 36/36；Q7 已允确认；**P32 最终范围 R22–R29 已独立 verify**；R30–R31 未运行/未验证；R29 verify 由“待补”更新为完成。
- **verify `680605c7`**：P33/B9-R1（44/44；P33a 对齐）——S7 嵌套重借用 + array X3/X4 FP→B9-R2+；B9-R1 无新 IR；B9 1/40；B8 归档 29/40；R2–R10 待。
- v49 不变（79/OPEN 7；P0 3；P2 4；closed 64；P0 41/38）；B9-R2 WIP；不预判 v50；C+4 冻结/D178；C+5=A；D193–D235；教程 v0.3.2；R20 HOLD；无发布/P0/L2；task-90 完成；task-92 in_progress。
### P33b 更新（B9-R2 复核通过；无新 IR；S7e/S7f 更正；array X3/X4→B9-R3+；B9 2/40；R3 WIP；v49 不变；不预判 v50）
- **B9-R2 复核通过**：`7fa90759`/回填 `e958ce17`；嵌套重借用 `r2=&mut *r`（B7-R3 同字段续借豁免 `[Field f, Deref]`；B9-R1 边界 FP）；S7/S7b/S7c R1 拒→R2 允（3 探针；Rust 0）；S7d/S7g 保持拒（Rust E0503）；B7-R3 容器整体借用保持；**S7e/S7f 数组嵌套 R1 已允（探针 0→0；报告行过宽，更正）**；**array X3/X4 仍拒（保守 FP）→B9-R3+**；Vec X3/X4 非 FP；无新 P0/IR；测试 5+2；borrow 131/1863；R-12 11/11；B8/B9 gate 探针 0 diff；范围仅 check.rs+borrow；回填 docs-only；CI `51961728155` success；门 827.5s/1863+QEMU 8/8。
- **状态**：**v49 保持 79/CLOSED_BY_REVIEW 63/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 64；P0 41/38**；**B9 2/40**；B8 归档 29/40（P32 归档 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R3 WIP；R4–R10 待；不预判 v50；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R2）；C+5=A；D193–D236；教程 v0.3.2；verify task-91/93（B8 R29 完成；B9-R1 完成；B9 R2–R10 待）；verify task-89（repair zip；不属 P33）；docs task-94 WIP；R20 HOLD；无发布/P0/L2；task-92 待 R3–R10。
### P33c 更新（B9-R3 复核通过；IR-80 候选确认 [P0 OPEN D238]；array X3/X4→B9-R4+；B9 3/40；R4 WIP；v50；不预判 v51）
- **B9-R3 复核通过**：`b127669d`/回填 `1c54e2e1`；**IR-80 循环回边字段引用读+根 FN**：M4/N4/N8/P1/P2/P3/P4 B9-R2 允（FN）→R3 拒（Rust E0503）；保持允 M3/N2/N7/N9/P5/M1（Rust 0）；保持拒 N3/N5/N6；`loop_uses_any` 可达表保守收口；**IR-80 → D238 OPEN [P0]（v50 80/OPEN 8：P0 4=IR-01/02/03/80；P2 4；closed 64；P0 42/38）**；建议 Lead 收口 IR-80→CLOSED_BY_REVIEW [P0]；**array X3/X4 仍拒（保守 FP）→B9-R4+**；Vec X3/X4 非 FP；S7/Z3/Z4 保持；R3 无其它新 P0/IR；测试 8+6；borrow 132/1864；R-12 11/11；B8/B9 gate 探针 0 diff；范围仅 check.rs+borrow；回填 docs-only；CI `51964280244` success；门 862.9s/1864+QEMU 8/8。
- **状态**：**v50 80/CLOSED_BY_REVIEW 63/CWL 1/FIXED 4/PARTIAL 4/OPEN 8（P0 4；P2 4；P1 0）；closed 64；P0 42/38**；IR-78/IR-79 CLOSED；IR-80 OPEN（建议收口）；**B9 3/40**；B8 归档 29/40（P32 归档 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R4 WIP；R5–R10 待；不预判 v51；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R3）；C+5=A；D193–D238；教程 v0.3.2；verify task-91/93（B8 R29 完成；B9-R1 完成；B9 R2–R10 待）；verify task-89（repair zip；不属 P33）；docs task-94 WIP；R20 HOLD；无发布/P0/L2；task-92 待 R4–R10。
### P33c 补记（D239：IR-80 → CLOSED_BY_REVIEW [P0]；v51；B9-R4 WIP）
- **D239 `02071689`**：IR-80 → CLOSED_BY_REVIEW [P0]（R3 保守收口；verify `6c31c0c9`；P33c `b1ff8601`）；**v51 80/CLOSED_BY_REVIEW 64/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3：IR-01/02/03；P2 4；P1 0）；closed 65；P0 42/39 闭**；B9 3/40；B9-R4 WIP；array X3/X4 FP→B9-R4+；R5–R40 待；不预判 v52；C+4 冻结/D178；C+5=A；D193–D239；教程 v0.3.2；R20 HOLD；无发布/P0/L2；task-90 完成；task-92 in_progress。
### P33d 更新（B9-R4 复核通过；R21 S4 更正；无新 IR；array X3/X4→B9-R5+；B9 4/40；R5 WIP；v51 不变；不预判 v52）
- **B9-R4 复核通过**：`22bf0702`/回填 `14d14947`；范围 `l-hir/src/check.rs`+borrow；经 `&mut` 引用字段赋值不再要求 `let mut w`（A1/A2/A3/A4/B5 R3 拒→R4 允；6 gate 探针；Rust 0）；保持拒 B1（E0594）/B2/C2/C1（E0596）；R21 S4 更正确认（R21 报告与实现不符；B9-R4 修复）；**array X3/X4 仍拒（保守 FP）→B9-R5+**；Vec X3/X4 非 FP；S7/Z3/Z4 保持；无新 P0/IR；测试 9+3；borrow 133/1865；R-12 11/11；R4 gate 探针 12+`%TEMP%` 31+Rust；全量 B8/B9 探针重扫在负载下未完成（不作 0 diff 声明）；回填 docs-only；CI `51967012510` success；门 825.4s/1865+QEMU 8/8。
- **状态**：**v51 保持 80/CLOSED_BY_REVIEW 64/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 65；P0 42/39**；IR-78/IR-79/IR-80 CLOSED；**B9 4/40**；B8 归档 29/40（P32 归档 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R5 WIP；R6–R10 待；不预判 v52；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R4）；C+5=A；D193–D240；教程 v0.3.2；verify task-91/93（B8 R29 完成；B9-R1 完成；B9 R2–R10 待）；verify task-89（repair zip；不属 P33）；docs task-95/96 WIP；R20 HOLD；无发布/P0/L2；task-92 待 R5–R10。
### P33e 更新（B9-R5 复核通过；IR-81 候选确认 [P0 OPEN D242]；array X3/X4→B9-R6+；B9 5/40；R6 WIP；v52；不预判 v53）
- **B9-R5 复核通过**：`8275f102`/回填 `33bed442`（范围 `l-hir/src/check.rs`+borrow）；**IR-81 经共享引用调 `&mut self`/写 `&mut` 字段 FN**：D1/E1/E3b/F1/F6/E2/E3 B9-R4 允（FN）→R5 拒（Rust E0596/E0594）；保持允 D2–D4/E4–E8（Rust 0）；保持拒 B1/B2/C2/E11；`behind_shared_ref`/`type_behind_shared`/`vec_index_immutable` 保守收口；**IR-81 → D242 OPEN [P0]（v52 81/OPEN 8：P0 4=IR-01/02/03/81；P2 4；closed 65；P0 43/39）**；建议 Lead 收口 IR-81→CLOSED_BY_REVIEW [P0]；**array X3/X4 仍拒（保守 FP）→B9-R6+**；Vec X3/X4 非 FP；S7/Z3/Z4 保持；R5 无其它新 P0/IR；测试 8+6；borrow 134/1866；R-12 11/11；R5 gate 14 探针（6 变化）+`%TEMP%` D/E/F+Rust；全量 B8/B9 探针重扫未完成（不作 0 diff 声明）；回填 docs-only；CI `51969817624` success；门 791.0s/1866+QEMU 8/8。
- **状态**：**v52 81/CLOSED_BY_REVIEW 64/CWL 1/FIXED 4/PARTIAL 4/OPEN 8（P0 4；P2 4；P1 0）；closed 65；P0 43/39**；IR-78/IR-79/IR-80 CLOSED；IR-81 OPEN（建议收口）；**B9 5/40**；B8 归档 29/40（P32 归档 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R6 WIP；R7–R10 待；不预判 v53；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R5）；C+5=A；D193–D242；教程 v0.3.2；verify task-91/93（B8 R29 完成；B9-R1 完成；B9 R2–R10 待）；verify task-89（repair zip；不属 P33）；docs task-96 WIP；R20 HOLD；无发布/P0/L2；task-92 待 R6–R10。
### P33e 补记（D243：IR-81 → CLOSED_BY_REVIEW [P0]；v53；B9-R6 WIP）
- **D243 `9e0658da`/补 `c3daa658`**：IR-81 → CLOSED_BY_REVIEW [P0]（R5 保守收口；verify `33b3cd11`；P33e `a9aada7b`）；**v53 81/CLOSED_BY_REVIEW 65/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3：IR-01/02/03；P2 4；P1 0）；closed 66；P0 43/40 闭**；B9 5/40；B9-R6 WIP；array X3/X4 FP→B9-R6+；R7–R40 待；不预判 v54；C+4 冻结/D178；C+5=A；D193–D243；教程 v0.3.2；verify task-91/93；verify task-89；docs task-96；R20 HOLD；无发布/P0/L2；task-90 完成；task-92 in_progress。
### P33f 更新（B9-R6 复核通过；IR-82 候选确认 [P0 OPEN D244]；I2 更正；array X3/X4→B9-R7+；B9 6/40；R7 WIP；v54；不预判 v55）
- **B9-R6 复核通过**：`0ca19b69`/回填 `25e428a3`（范围 `l-hir/src/check.rs`+borrow）；**IR-82 经共享引用字段显式 `&mut *s.r`/`*s.r = …` FN**：H1/H2/H3/H5/H11/I6（+G1/G4）B9-R5 允（FN）→R6 拒（Rust E0596/E0594）；保持允 H6–H10/I1/I3/I5；**I2 R5 已拒（探针 1→1；报告更正；非 R6 修）**；`deref_behind_shared`/`vec_index_immutable` 保守收口；**IR-82 → D244 OPEN [P0]（v54 82/OPEN 8：P0 4=IR-01/02/03/82；P2 4；closed 66；P0 44/40）**；建议 Lead 收口 IR-82→CLOSED_BY_REVIEW [P0]；**array X3/X4 仍拒（保守 FP）→B9-R7+**；Vec X3/X4 非 FP；S7/Z3/Z4 保持；R6 无其它新 P0/IR；测试 8+7；borrow 135/1867；R-12 11/11；R6 gate 15 探针（6 变化）+`%TEMP%` G/H/I+Rust；全量 B8/B9 探针重扫未完成（不作 0 diff 声明；verify `bdf438a5` 48/48、0 diff、B7 66 reject→reject 诊断变化分类不变）；回填 docs-only；CI `51972248274` success；门 810.9s/1867+QEMU 8/8。
- **状态**：**v54 82/CLOSED_BY_REVIEW 65/CWL 1/FIXED 4/PARTIAL 4/OPEN 8（P0 4；P2 4；P1 0）；closed 66；P0 44/40**；IR-78/IR-79/IR-80/IR-81 CLOSED；IR-82 OPEN（建议收口）；**B9 6/40**；B8 归档 29/40（P32 归档 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R7 WIP；R8–R10 待；不预判 v55；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R6）；C+5=A；D193–D244；教程 v0.3.2；verify task-91/93（B8 R29 完成；B9-R1 完成；B9 R2–R10 待）；verify task-89（repair zip；不属 P33）；docs task-96 WIP；R20 HOLD；无发布/P0/L2；task-92 待 R7–R10。
### P33f 补记（D246：IR-82 → CLOSED_BY_REVIEW [P0]；v55；B9-R7 WIP）
- **D246 `45943429`**：IR-82 → CLOSED_BY_REVIEW [P0]（R6 保守收口；verify `bdf438a5`；P33f `9376e426`）；**v55 82/CLOSED_BY_REVIEW 66/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3：IR-01/02/03；P2 4；P1 0）；closed 67；P0 44/41 闭**；B9 6/40；B9-R7 WIP；array X3/X4 FP→B9-R7+；B7 66 诊断变化分类不变；R8–R40 待；不预判 v56；C+4 冻结/D178；C+5=A；D193–D246；教程 v0.3.2；verify task-91/93；verify task-89；docs task-96；R20 HOLD；无发布/P0/L2；task-90 完成；task-92 in_progress。
### P33g 更新（B9-R7 复核通过；array X3/X4 FP 收口；无新 IR；RB4 动态下标→B9-R8+；B9 7/40；R8 WIP；v55 不变；不预判 v56）
- **B9-R7 复核通过**：`91b62647`/回填 `4f240ea0`（范围 `l-mir/src/lower.rs`+borrow）；**array X3/X4 同元素/同字段实参 FP 收口**：X3/X4/AR4/AR5/AR9/AR10/AR16 R6 拒→R7 允（11 gate 探针；Rust 0）；保持拒 X1/X2/X5/X6/X7、AR3/AR15（E0499）、RB1/RB2、AR17、Vec X3/X4（E0502/E0499）；**RB4 动态下标 `a[i].r.b` 仍拒（Rust 0；保守 FP→B9-R8+）**；array Z3/Z4/零实参保持允；无新 P0/IR；测试 7+6；borrow 136/1868；R-12 11/11；R7 gate 17 探针（11 变化）+`%TEMP%` AR/RB/K/X+Rust；全量 B8/B9 探针重扫未完成（不作 0 diff 声明）；回填 docs-only；CI `51975097287` success；门 786.4s/1868+QEMU 8/8。
- **状态**：**v55 保持 82/CLOSED_BY_REVIEW 66/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 67；P0 44/41**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 7/40**；B8 归档 29/40（P32 归档 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R8 WIP；R9–R10 待；不预判 v56；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R7）；C+5=A；D193–D247；教程 v0.3.2；verify task-91/93（B8 R29 完成；B9-R1 完成；B9 R2–R10 待）；verify task-89（repair zip；不属 P33）；docs task-96/97 WIP；R20 HOLD；无发布/P0/L2；task-92 待 R8–R10。
### P33h 更新（B9-R8 复核通过；RB4 动态下标 FP 收口；无新 IR；D13 字段下标→B9-R9+；B9 8/40；R9 WIP；v55 不变；不预判 v56）
- **B9-R8 复核通过**：`7910c7d4`/回填 `e14aa219`（范围 `l-mir/src/lower.rs`+borrow）；**RB4 动态下标 FP 收口**：D1/D2/D3/D4/D6/D8/D9/D12 R7 拒→R8 允（8 gate 探针；Rust 0）；保持拒 D5/D10（E0499）、D11（E0503）、**D13 `a[p.a]` 字段读下标（保守 FP→B9-R9+）**、X1/X2/X5/X6/X7、Vec X3/X4；R7 array X3/X4 等保持允；无新 P0/IR；测试 8+4；borrow 137/1869；R-12 11/11；R8 gate 12 探针（8 变化）+`%TEMP%` D1–D13+Rust；全量 B8/B9 探针重扫未完成（不作 0 diff 声明）；回填 docs-only；CI `51977521469` success；门 773.0s/1869+QEMU 8/8。
- **状态**：**v55 保持 82/CLOSED_BY_REVIEW 66/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 67；P0 44/41**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 8/40**；B8 归档 29/40（P32 归档 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R9 WIP；R10 待；不预判 v56；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R8）；C+5=A；D193–D248；教程 v0.3.2；verify task-91/93（B8 R29 完成；B9-R1 完成；B9 R2–R10 待）；verify task-89（repair zip；不属 P33）；docs task-96/97 WIP；R20 HOLD；无发布/P0/L2；task-92 待 R9–R10。
### P33i 更新（B9-R9 复核通过；字段读下标无关根放行；D13 更正非 FP；无新 IR；无关根实参→B9-R10+；B9 9/40；R10 WIP；v55 不变；不预判 v56）
- **B9-R9 复核通过**：`034556fa`/回填 `9c3a72df`（范围 `l-mir/src/lower.rs`+borrow）；**字段读下标（无关根）放行**：G2/G3/G6 R8 拒→R9 允（3 gate 探针；Rust 0）；**G7 R8 已允（更正；非 R9 变化）**；**D13 与 Rust E0503 对齐→非 FP（R8/D249 分类更正）**；X1/X2/X5/X6/X7、Vec X1–X7、AR3/AR15 等保持拒（R9 放宽实参→新 FN 已回退）；**无关根实参 G1/G4/G5/G8b/G9b 仍拒（保守 FP→B9-R10+）**；无新 P0/IR；测试 4+9；borrow 138/1870；R-12 11/11；R9 gate 14 探针（3 变化）+`%TEMP%` G/X/AR/R_VX+Rust；全量 B8/B9 探针重扫未完成（不作 0 diff 声明）；回填 docs-only；CI `51981052868` success；门 781.0s/1870+QEMU 8/8。
- **状态**：**v55 保持 82/CLOSED_BY_REVIEW 66/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 67；P0 44/41**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 9/40**；B8 归档 29/40（P32 归档 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R10 WIP；不预判 v56；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R9）；C+5=A；D193–D250；教程 v0.3.2；verify task-91/93（B8 R29 完成；B9-R1 完成；B9 R2–R10 待）；verify task-89（repair zip；不属 P33）；docs task-96/97 WIP；R20 HOLD；无发布/P0/L2；**P33 终稿待 R10**。
### P33 终稿（B9 R1–R10：10/10 通过；IR-80/81/82 CLOSED；array X3/X4/RB4/字段读下标/无关根实参收口；残留 NLL 死亡根→B9-R11+；B9 10/40；v55；不预判 v56）
- **B9 R1–R10 10/10 通过**（P33a–P33j + 终稿；verify 终稿 `6a0d9dcd` 10/10 PASS）：R1 `f2b1c0c0`/`ed41b771`（943.3s/1862；CI `51953235872`；verify `680605c7`）；R2 `7fa90759`/`e958ce17`（827.5s/1863；`51961728155`；`6c31c0c9`）；R3 `b127669d`/`1c54e2e1`（862.9s/1864；`51964280244`；`6c31c0c9`；**IR-80**）；R4 `22bf0702`/`14d14947`（825.4s/1865；`51967012510`；`67f53b0e`）；R5 `8275f102`/`33bed442`（791.0s/1866；`51969817624`；`33b3cd11`；**IR-81**）；R6 `0ca19b69`/`25e428a3`（810.9s/1867；`51972248274`；`bdf438a5`；**IR-82**）；R7 `91b62647`/`4f240ea0`（786.4s/1868；`51975097287`；`44316d4b`；array X3/X4）；R8 `7910c7d4`/`e14aa219`（773.0s/1869；`51977521469`；`1711b54c`；RB4）；R9 `034556fa`/`9c3a72df`（781.0s/1870；`51981052868`；`85e8d379`；字段读下标）；R10 `9131995e`/`50c6e1aa`（799.3s/1872；`51984219172`；`6a0d9dcd`；无关根实参）。
- **IR**：IR-80/IR-81/IR-82 均 CLOSED_BY_REVIEW [P0]（D239/D243/D246；无 P0 waiver）；IR-78/79 CLOSED；**无 B9 遗留 OPEN P0**；IR-01/02/03 OPEN [P0]（GAP-03/07/25）；P2 4（IR-28/29/35/38）；P1 0；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 44/41；**v55 82/CLOSED 66/OPEN 7**。
- **FP/FN**：array X3/X4（R7）、RB4（R8）、G2/G3/G6（R9）、G1/G4/G5/G8b/G9b/G10–G13/FN5/FN6（R10）收口；**残留 NLL 死亡借用根 FP→B9-R11+**；Vec X3/X4 非 FP；X1/X2/X5/X6/X7/AR3/AR15/D13 保持拒；R10 无新 FN/IR；更正（R2 S7e/f、R4 B3/B6、R21 S4、R6 I2、R7 RB4 探针、R8 D13 非 FP、R9 G7 R8 已允、R9 放宽实参新 FN 回退 P-261、B7 66 诊断变化分类不变）保留。
- **验证/边界**：门 10/10 尝试1（QEMU 8/8；1862→1872）；CI 10/10 success 4/4；borrow 130→140；回填 docs-only；范围 l-borrow R1–R3/l-hir R4–R6/l-mir R7–R10+borrow；R-12 逐轮 11/11；verify 逐轮（R1–R10）；**independent 全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明；0 diff=verify 逐轮：R7 R1–R6 各 2 diff 预期、R8 0、R9 0、R10 R9 5 项预期 + R8..R1/B8/B7 0）**；B7 66 诊断变化分类不变。
- **状态**：**v55 82/CLOSED_BY_REVIEW 66/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 67；P0 44/41**；**B9 10/40**；B8 归档 29/40（P32 归档 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90/91 完成）；B7 归档 29/40；R11–R40 不在 P33（R11 WIP 未碰）；不预判 v56；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R10）；C+5=A；D193–D252；教程 v0.3.2；verify task-91/93（B9 R2–R10 完成 `6a0d9dcd`）；verify task-89（repair zip；不属 P33）；docs task-96/97/98；R20 HOLD；无发布/P0/L2；Gate-L NOT PASSED；1.0 未完成；**P33（task-92）R1–R10 收尾**。
### P34a 更新（B9-R11 复核通过；死亡持有者借用 FP 收口；活跃共享借用→B9-R12+；无新 IR；B9 11/40；R12 WIP；v55 不变；不预判 v56）
- **B9-R11 复核通过**：`25d6e991`/回填 `59f09965`（范围 `l-mir/src/lower.rs`+borrow）；**NLL 近似持有者活跃性**：F_FN2/F_FN3/dead shared/dead method R10 拒→R11 允（4 gate 探针；Rust 0）；保持拒 owner alive（E0503）/for borrowed（E0503）/`p.b+o.i`/X1/X2/X5/X6/X7/D13/Vec/AR3/AR15；无关根实参保持允；**活跃共享借用仍拒（保守 FP→B9-R12+）**；Vec 分支回退 R10 上界（`mr`/Z11 漏计已修）；无新 FN/IR；测试 5+4；borrow 141/1873；R-12 11/11；R11 gate 9 探针（4 变化）+`%TEMP%` b9r11b-probe+Rust；verify `930e2388` 38/38、R10 2 项预期 diff、R9..R1/B8/B7 0 diff；全量 B8/B9 探针重扫未完成（不作 0 diff 声明）；回填 docs-only；CI `51987157446` success；门约 807s/1873+QEMU 8/8。
- **状态**：**v55 保持 82/CLOSED_BY_REVIEW 66/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 67；P0 44/41**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 11/40**；B8 归档 29/40（P32 归档 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R12 WIP；R13–R20 待；不预判 v56；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R11）；C+5=A；D193–D253；教程 v0.3.2；verify task-100/101（R11 verify `930e2388`）；docs task-101；R20 HOLD；无发布/P0/L2；task-99 待 R12–R20。
### P34b 更新（B9-R12 复核通过；活跃共享借用+只读放行；Vec 共享+读/循环持有者→B9-R13+；无新 IR；B9 12/40；R13 WIP；v55 不变；不预判 v56）
- **B9-R12 复核通过**：`f0b5d74c`/回填 `05202acf`（范围 `l-mir/src/lower.rs`+borrow）；**借用种类区分**：活跃共享借用+只读访问 R11 拒→R12 允（4 gate 探针；Rust 0）；保持拒活跃可变+读（E0503）、共享+`&mut`（E0502）、共享无关+读被 a 借用根（E0503）、owner alive、X1/X2/X5/X6/X7、Vec X1–X7、AR3/AR15、`p.b+o.i`、D13；**Vec 共享+读/循环持有者仍拒（保守 FP→B9-R13+）**；无新 FN/IR；测试 1874；borrow 142/1874；R-12 11/11；R12 gate 8 探针（4 变化）+`%TEMP%` b9r12-probe+Rust；verify `ded1f5f6` 40/40、R11 1 项预期 diff、R10..R1/B8/B7 0 diff；全量 B8/B9 探针重扫未完成（不作 0 diff 声明）；回填 docs-only；CI `51991914221` success；门 825.2s/1874+QEMU 8/8。
- **状态**：**v55 保持 82/CLOSED_BY_REVIEW 66/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 67；P0 44/41**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 12/40**；B8 归档 29/40（P32 归档 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R13 WIP；R14–R20 待；不预判 v56；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R12）；C+5=A；D193–D255；教程 v0.3.2；verify task-100/101（R12 verify `ded1f5f6`）；docs task-101；R20 HOLD；无发布/P0/L2；task-99 待 R13–R20。
### P34c 更新（B9-R13 行为通过；Vec 共享+读放行；Vec 死亡/循环可变持有者→B9-R14+；CI 重跑待/R13 未 clean；无新 IR；B9 13/40；R14 WIP；v55 不变；不预判 v56）
- **B9-R13 行为通过**：`af95bbff`/回填 `7e1d62b9`（范围 `l-mir/src/lower.rs`+borrow）；**Vec 分支只读看可变借用**：Vec 共享+只读 R12 拒→R13 允（5 gate 探针；Rust 0）；保持拒 Vec 共享+`&mut`（E0502）、活跃可变+读（E0503）、`o` 活跃、Vec X1/X2/X5/X6/X7、VX3/VX4、AR3/AR15、数组全部；**Vec 死亡/循环可变持有者仍拒（保守 FP→B9-R14+）**；无新 FN/IR；测试 1875（7+10）；borrow 143/1875；R-12 11/11；R13 gate 17 探针（5 变化）+`%TEMP%` b9r13-probe+Rust；verify `9b46b21c` 行为 44/44、R12 1 项预期 diff、R11..R1/B8/B7 0 diff；全量 B8/B9 探针重扫未完成（不作 0 diff 声明）；门 808.3s/1875 PASSED；**CI attempt1 `51994532518` failure=仅 windows-latest DAP 偶发（linux/arm success；本地 dap 107/107；非 R13 回归）→重跑 run `51996376635` 进行中；未 success 不写 clean**。
- **状态**：**v55 保持 82/CLOSED_BY_REVIEW 66/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 67；P0 44/41**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 13/40（按 Lead 记录；R13 未 clean）**；B8 归档 29/40（P32 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R14 WIP；R15–R20 待；不预判 v56；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R13）；C+5=A；D193–D259；教程 v0.3.2；verify task-100/101（R13 verify `9b46b21c`）；docs task-102；R20 HOLD；无发布/P0/L2；task-99 待 R14–R20。
### P34c 1A 补记（2026-12-27 03:3x；R13 CI 重跑 success 4/4；R13 仍未 clean；B9 13/40；R14 WIP；v55 不变）
- **R13 CI attempt1 `51994532518` failure=仅 windows-latest DAP 偶发；重跑 run `51996376635` success 4/4（head `7e1d62b9`；11m22s；回填 `e512e303`/台账 `b0ab2876`）**；**R13 仍未 clean（按 Lead 记录/流程）**；P34c/verify 行为通过（44/44；R12 1 项预期 diff；R11..R1/B8/B7 0 diff）；B9 13/40；R14 WIP；v55 82/OPEN 7（P0 3；P2 4）；不预判 v56；全量 B8/B9 重扫未完成（0 diff=verify）。
### P34d 更新（B9-R14 复核通过；结构兄弟字段放行；w→arr/arr→arr2 &mut、Vec 死亡/循环可变持有者→B9-R15+；无新 IR；B9 14/40；R15 WIP；v55 不变；不预判 v56）
- **B9-R14 复核通过**：`6d6c3e4a`/回填 `e8efee58`（范围 `l-mir/src/lower.rs`+borrow）；**结构字段兄弟区**（`place_segments`/`recv_first`/`sibling`）：`sa.arr[0].r.bump(sa.w.r.b)`、`sa.w.s.b`、`sa.w.r.b+1`、`sa.arr[1].r.bump(sa.w.r.b)`、`add_mut(&mut *sa.w.r)`、`&mut *sa.w.s` R13 拒→R14 允（6 gate 探针；Rust 0）；保持允自读/跨索引/跨 arr2/`sa.w.r` 自读；保持拒借根 p/q/p3/q3（E0503/E0499）、同元素同字段/跨索引 `&mut`（E0499）、`sa.w.r.bump(p3.b)`（E0503）、数组跨索引 `&mut`；**w→arr `&mut`、arr→arr2 `&mut`、Vec 死亡/循环可变持有者仍拒（保守 FP→B9-R15+）**；无新 FN/IR；测试 1876（11+9+2）；borrow 144/1876；R-12 11/11；R14 gate 22 探针（6 变化）+`%TEMP%` b9r14-probe+Rust；verify `5aac0be2` 48/48、R13 22/R12..R1、B8 171、B7 old55/54/66 0 diff；Rust 24=7 拒+17 允；全量 B8/B9 探针重扫未完成（不作 0 diff 声明）；回填 docs-only；CI `51999215688` success 4/4 attempt1；门 828.0s/1876+QEMU 8/8。
- **状态**：**v55 保持 82/CLOSED_BY_REVIEW 66/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 67；P0 44/41**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 14/40**；B8 归档 29/40（P32 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R15 WIP；R16–R20 待；不预判 v56；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R14）；C+5=A；D193–D261；教程 v0.3.2；verify task-100/101（R14 verify `5aac0be2`）；docs task-102；R20 HOLD；无发布/P0/L2；task-99 待 R15–R20。
### P34e 更新（B9-R15 复核通过；同字段名跨数组字段放行；w→arr &mut、Vec 死亡/循环可变持有者→B9-R16+；无新 IR；B9 15/40；R16 WIP；v55 不变；不预判 v56）
- **B9-R15 复核通过**：`f2757418`/回填 `fce62e43`（范围 `l-mir/src/lower.rs`+borrow）；`recv_prefix`/`same_place` 前缀匹配：`sa.arr[0].r.add_mut(&mut *sa.arr2[0].r)`、`sa.arr2[1].r`、`sa.arr2[0].s`、`sa.arr[1].r.add_mut(&mut *sa.arr2[0].r)`、`sa.arr2[0].r.add_mut(&mut *sa.arr[0].r)` R14 拒→R15 允（4 gate 探针；Rust 0）；保持允跨数组读/R14 兄弟/`w`/自读/跨索引；保持拒同元素同字段/跨索引同字段 `&mut`（E0499）、借根 p/q/p3/q3（E0503/E0499）、`sa.w.r.bump(p3.b)`（E0503）；**w→arr `&mut`、Vec 死亡/循环可变持有者仍拒（保守 FP→B9-R16+）**；无新 FN/IR；测试 1877（9+7+1）；borrow 145/1877；R-12 11/11；R15 gate 17 探针（4 变化）+`%TEMP%` b9r15-probe+Rust；verify 待；全量 B8/B9 探针重扫未完成（不作 0 diff 声明）；回填 docs-only；CI `52001846488` success 4/4 attempt1；门 809.0s/1877+QEMU 8/8。
- **状态**：**v55 保持 82/CLOSED_BY_REVIEW 66/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 67；P0 44/41**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 15/40**；B8 归档 29/40（P32 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R16 WIP；R17–R20 待；不预判 v56；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R15）；C+5=A；D193–D263；教程 v0.3.2；verify task-100/101（R15 verify 待）；docs task-102；R20 HOLD；无发布/P0/L2；task-99 待 R16–R20。
### P34e 2A 补记（verify `2f67a01a` 44/44；R15 clean D264；R14 1 项预期 diff；探针更正；B9 15/40；R16 WIP）
- verify `2f67a01a` 44/44（R14 1 项预期 diff=F_arr_mut_arr2_fp_kept 拒→允；R13..R1/B8/B7 0 diff；Rust 22=7 拒+15 允；**探针更正：arr→arr2[0].s R14 已允**）；R15 clean（D264）；B9 15/40；R16 WIP；v55 不变；不预判 v56；全量 B8/B9 重扫未完成（0 diff=verify）。
### P34f 更新（B9-R16 复核通过；Vec 死亡可变持有者放行；w→arr &mut FP→B9-R17+；无新 IR；B9 16/40；R17 WIP；v55 不变；不预判 v56）
- **B9-R16 复核通过**：`8abe93ea`/回填 `d7e364e7`（范围 `l-mir/src/lower.rs`+borrow）；`escaped` 集合+数组/Vec 统一 `plain_ok` 持有者活跃性：**Vec 死亡可变持有者 R15 拒→R16 允**（`o=W(&mut p,&mut q)` 未用后 `v[0].r.bump(p.b)`、`p.b+q.b`、`add_mut(&mut p)`、调用前读 `o.s.a`、循环内且 `o` 未用；5 gate 探针；Rust 0）；保持拒移动 `vec_push(v,o)`、借出 `let x=&o;`、调用后读/循环后读、`mr=&mut v`、容器借入根、自读；**`sa.w.r.add_mut(&mut *sa.arr[0].r)` 仍拒（保守 FP→B9-R17+）**；无新 FN/IR；测试 1878（5+7）；borrow 146/1878；R-12 11/11；R16 gate 12 探针（5 变化）+`%TEMP%` b9r16-probe+Rust；verify 待；全量 B8/B9 探针重扫未完成（不作 0 diff 声明）；回填 docs-only；CI `52004571143` success 4/4 attempt1；门 779.8s/1878+QEMU 8/8。
- **状态**：**v55 保持 82/CLOSED_BY_REVIEW 66/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 67；P0 44/41**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 16/40**；B8 归档 29/40（P32 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R17 WIP；R18–R20 待；不预判 v56；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R16）；C+5=A；D193–D266；教程 v0.3.2；verify task-100/101（R16 verify 待）；docs task-102；R20 HOLD；无发布/P0/L2；task-99 待 R17–R20。
### P34g 更新（B9-R17 复核通过；字段引用链兄弟区 &mut 放行；同字段/同元素/跨索引/借根仍拒；B7-R3 容器保持；无新 IR；B9 17/40；R18 WIP；v55 不变；不预判 v56）
- **B9-R17 复核通过**：`7b9c9458`/回填 `525485c7`（范围 `l-borrow/src/{lib.rs,check.rs}`+borrow）；`Borrow.origin`+B7-R3 `origin_disjoint`：`sa.w.r.add_mut(&mut *sa.arr[0].r)`、`&mut *sa.arr[0].s`、`sa.arr[0].r.add_mut(&mut *sa.w.r)`、`&mut *sa.w.s`、`sa.w.r.add_mut(&mut *sa.w.s)`、`sa.arr[0].r.add_mut(&mut *sa.arr[0].s)` R16 拒→R17 允（2 gate 探针；Rust 0）；保持拒同字段/同元素/跨索引/借根/w 根读（E0499/E0503）；B7-R3 容器整体借用保持；**本轮未发现新 FP**；无新 FN/IR；测试 1879（9+6）；borrow 147/1879；R-12 11/11；R17 gate 15 探针（2 变化）+`%TEMP%` b9r17-probe+Rust；verify 待；全量 B8/B9 探针重扫未完成（不作 0 diff 声明）；回填 docs-only；CI `52007057496` success 4/4 attempt1；门 771.4s/1879+QEMU 8/8。
- **状态**：**v55 保持 82/CLOSED_BY_REVIEW 66/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 67；P0 44/41**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 17/40**；B8 归档 29/40（P32 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R18 WIP；R19–R20 待；不预判 v56；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R17）；C+5=A；D193–D267；教程 v0.3.2；verify task-100/101（R17 verify 待）；docs task-102；R20 HOLD；无发布/P0/L2；task-99 待 R18–R20。
### P34h 更新（B9-R18 复核通过；嵌套兄弟字段放行；本轮未发现新 FP；无新 IR；B9 18/40；R19 WIP；v55 不变；不预判 v56）
- **B9-R18 复核通过**：`a4a37aea`/回填 `ae57ff22`（范围 `l-mir/src/lower.rs`+`l-borrow/src/check.rs`+borrow；`recv_segs` 完整段序列+逐段 `sibling`；B7-R3 `origin_disjoint` 逐段）：**嵌套 `inner.arr` vs `inner.w`（读/`&mut` 双向）、`inner.arr` vs `inner.arr2` R17 拒→R18 允**（`sa.inner.arr[0].r.bump(sa.inner.w.r.b)`/`w.s`；`add_mut(&mut *sa.inner.w.r)` 与反向；`add_mut(&mut *sa.inner.arr2[0].r)`；5 gate 探针；Rust 0）；保持允 `inner` vs `inner2`；保持拒同表单字段/同元素/跨索引/借根/w 根读/`w` 自 `&mut`；B7-R3 容器整体借用保持；**本轮未发现新 FP**；无新 FN/IR；测试 1880（7+5）；borrow 148/1880；R-12 11/11；R18 gate 12 探针（5 变化）+`%TEMP%` b9r18-probe+Rust（我方初版 Rust 对照复用 p3 对致全 E0499，已更正为独立字段引用）；verify 待；全量 B8/B9 探针重扫未完成（不作 0 diff 声明）；回填 docs-only；CI `52009625686` success 4/4 attempt1；门 800.9s/1880+QEMU 8/8。
- **状态**：**v55 保持 82/CLOSED_BY_REVIEW 66/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 67；P0 44/41**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 18/40**；B8 归档 29/40（P32 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R19 WIP；R20 待；不预判 v56；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R18）；C+5=A；D193–D269；教程 v0.3.2；verify task-100/101（R18 verify 待）；docs task-102/103；R20 HOLD；无发布/P0/L2；task-99 待 R19–R20。
### P34i 更新（B9-R19 复核通过；下标后嵌套兄弟字段 &mut 放行；本轮未发现新 FP；无新 IR；B9 19/40；R20 WIP；v55 不变；不预判 v56）
- **B9-R19 复核通过**：`3686ad55`/回填 `838578dc`（范围 `l-mir/src/lower.rs`+borrow；`recv_post` 完整下标后字段序列+逐段比较）：**下标后嵌套兄弟字段 `&mut` R18 拒→R19 允**（`sa.arr[0].inner.r.add_mut(&mut *sa.arr[0].inner.s)` 与反向、`sa.arr[0].inner.r.add_mut(&mut *sa.arr[1].inner.s)`；3 gate 探针；Rust 0）；保持允 `inner.r` vs 外层 `r`、`arr[0].r` vs `arr[1].s`/`arr[0].s`、读；保持拒同叶/跨索引同叶/跨索引同字段/借根/`bump(p.b)`（E0499/E0503）；B7-R3 容器整体借用保持；**本轮未发现新 FP**；无新 FN/IR；测试 1881（7+5）；borrow 149/1881；R-12 11/11；R19 gate 12 探针（3 变化）+`%TEMP%` b9r19-probe+Rust（初版 `p` 未借→`bump(p.b)`/`add_mut(&mut p)` 0；补 `o=W(&mut p)` 后 E0503/E0499 与拒一致）；verify 待；全量 B8/B9 探针重扫未完成（不作 0 diff 声明）；回填 docs-only；CI `52012068123` success 4/4 attempt1；门 789.4s/1881+QEMU 8/8。
- **状态**：**v55 保持 82/CLOSED_BY_REVIEW 66/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 67；P0 44/41**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED；**B9 19/40**；B8 归档 29/40（P32 `91d2d834`/verify `f1df908c`；R30–R31 未跑；task-90 完成）；B7 归档 29/40；R20 WIP；不预判 v56；C+4 冻结/D178（不含 R23–R28/B7 R1–R29/B8 R1–R29/B9 R1–R19）；C+5=A；D193–D269；教程 v0.3.2；verify task-100/101（R19 verify 待）；docs task-102/103/104；R20 HOLD；无发布/P0/L2；task-99 待 R20。
### P34i/D271 补记（R20 停顿核查：R20 未收口；B9 保持 19/40；verify 先做 R16–R19；P34 终稿待 R20+verify；v55 不变）
- **D271 核查**：R20 自 05:53:43 后无 fix/报告/回填/门产物；lock 05:51:37 无进程；crates 仅 `lanc/tests/borrow_soundness.rs` M；**R20 未收口；B9 保持 19/40**；verify 先做 R16–R19 批次；docs task-105 hold；P34i `ba16b2ed`；P34 终稿待 R20+verify（或 Lead 决定）；v55 保持 82/OPEN 7（P0 3；P2 4；closed 67；P0 44/41）；不预判 v56；C+4 冻结/D178；C+5=A；无发布/P0/L2；task-99 in_progress。
### P34 中期汇总（D272；**非终稿/非收口**）：R11–R19（9/10）；R20 未收口/未复核；verify R16–R19 待；P34 终稿等 R20+verify
- 已交 `independent-review-p34-interim-r11-r19-2026-12-27.md`（**interim，9/10，非终稿**）：R11–R19 逐轮复核通过；无新 IR；R20 未收口/未复核（D271；06:2x 见 cargo/rustc 活动但无报告/commit，不写结果）；verify R16–R19 待；P34 终稿 10/10 等 R20+verify；v55 保持 82/OPEN 7（P0 3；P2 4；closed 67；P0 44/41）；B9 19/40；不预判 v56；C+4 冻结/D178；C+5=A；无发布/P0/L2；task-99 in_progress。
### P34 interim 2A（verify R16–R19 批次 `3bb9b12a` 完成；R16–R19 复核通过；R17 文档过宽更正；R20 仍未收口；P34 终稿待 R20）
- **verify R16–R19 批次（`3bb9b12a`）**：R16 26/26（Rust 13=6+7；borrow 146；R15/R14/R13 各 2 预期 diff）；R17 26/26（13=5+8；borrow 147；R16/R15/R14 各 1 预期 diff）；R18 26/26（13=5+8；borrow 148；R17 0 diff）；R19 24/24（12=5+7；borrow 149；R18 0 diff）；R-12 11/11；R12..R1/B8 171/B7 55/54/66 0 diff；R16–R19 无新 IR/FN。
- **R17 过宽更正**：R17 报告/D268 将 `arr→w`/`w→w.s`/`arr→arr.s` 列为 R16 拒→R17 允**过宽**；R16 实测已允；**R16→R17 实际仅 `w→arr`/`w→arr.s`**（R17 初跑 22/26，4 violations 改标 allow 后 26/26）；P34g 表格沿用 R17 报告过宽已更正（我方 R17 gate 探针 0→0 佐证）；R17 实质修复有效；R18/R19 Rust 探针更正一致。
- **R20 仍待定**：未收口/未复核（D271；verify 未写 R20）；P34 终稿（10/10）待 R20；interim 9/10 非终稿；v55 保持 82/OPEN 7（P0 3；P2 4；closed 67；P0 44/41）；B9 19/40；不预判 v56；无发布/P0/L2；task-99 in_progress。
### P34j 更新（B9-R20 复核通过；测试/矩阵锁定；17 允+2 拒；无新 FP/FN/IR；B9 20/40；P34 R11–R20 全 20 轮收口；R21 WIP；verify R20 待；P34 终稿待 verify R20；v55）
- **B9-R20 复核通过**：`76c4cb33`/回填 `ee41d1e5`（AGENTS fix `0d66d3e2`；**仅 `lanc/tests/borrow_soundness.rs` +85 行测试；无代码改动**）：`nested_sibling_probe_bank_r20` **17 允+2 拒**（深层读/自读/跨元素/跨数组/w×arr 10 允；写兄弟区 5 + 写后自读/兄弟读 2 允；写同叶/跨元素同叶 2 拒 E0506）；R20 gate 19 探针 17+2；R19→R20 0 diff（R19 12 探针）；Rust 17 允/2 E0506 一致；R-12 11/11；测试 1882；borrow 150；门 814.9s/1882+QEMU 8/8；CI `52026559901` success 4/4 attempt1；回填 docs-only；R20 曾停顿 05:53:43–07:41 后恢复；R21 WIP 未碰。
- **状态**：v55 保持 82/CLOSED_BY_REVIEW 66/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；P1 0）；closed 67；P0 44/41；**B9 20/40**（P34 R11–R20 全 20 轮收口）；R21 WIP；R22–R40 待；B8 归档 29/40；B7 归档 29/40；不预判 v56；C+4 冻结/D178；C+5=A；D193–D280；教程 v0.3.2；verify task-100/101（R16–R19 已核；R20 待）；docs task-105；R20 HOLD；无发布/P0/L2；**P34 终稿待 R20 verify**；task-99 in_progress。
### P34 终稿（10/10）：B9 R11–R20 全 20 轮复核通过 + verify R11–R20 全 10/10 已核；R20 未 clean（Lead 记录）；B9 20/40；R21 WIP；v55（不预判 v56）
- **P34 终稿**：`docs/l9.5/independent-review-p34-final-b9-r11-r20-2026-12-27.md`——B9 R11–R20 逐轮通过（P34a–P34j）；verify R11–R20 全 10/10 已核（R11 38/38、R12 40/40、R13 44/44、R14 48/48、R15 44/44；R16–R19 `3bb9b12a` 26/26、26/26、26/26、24/24；R20 `28b211a5` 19 探针×R19 构建 38/38；Rust 17 允+2 E0506；R19..R1/B8/B7 全 0 diff；borrow 150/150；仅测试/无产品代码改动；合计 354 checks）；无新 IR/FN；R17–R20 未发现新 FP；R17 过宽更正保持（D274；P34g 2A `686afbcb`）；R20 曾停顿后恢复。
- **状态**：**B9 20/40**（P33 10/10 + P34 10/10）；**R20 未 clean（Lead 记录；不代签）**；R21 WIP 未碰；R22–R40 待；v55 保持 82/CLOSED_BY_REVIEW 66/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67；P0 44/41；B8 归档 29/40；B7 归档 29/40；不预判 v56；C+4 冻结/D178；C+5=A；D193–D280；教程 v0.3.2；verify task-100/101（R11–R20 已核）；docs task-105；R20 HOLD；无发布/P0/L2；P34 收口由 Lead；task-99。
### P35 启动（D281）：P34 收口（B9 R11–R20 10/10；R20 clean 由 Lead 记）；P35=B9 R21–R30（task-106 已 claim）；R21 WIP 未碰；B9 20/40；v55
- **P34 收口**：Lead D281；P34 终稿 `c2c632e2`；verify R11–R20 10/10（354 checks）；R20 clean 由 Lead 记（门 814.9s/1882；CI `52026559901` success 4/4；回填 `ee41d1e5`；P34j `04cba34e`；verify R20 `28b211a5`）；B9 20/40（P33 10/10 + P34 10/10）。
- **P35**：B9 R21–R30 独立复核（task-106 已 claim）；R21 WIP（`l-borrow/src/check.rs`；lock 07:57:25；未提交；不写 R21 结果）；R22–R40 待；v55 保持 82/OPEN 7（P0 3；P2 4；closed 67；P0 44/41）；不预判 v56；C+4 冻结/D178；C+5=A；无发布/P0/L2；task-99/100 完成；task-106 in_progress。
### v56 / IR-83（D282）：新 P0 登记（含 `&mut` 嵌套聚合按值复制出地点→双独占别名）；R21 WIP 保守部分收口；IR-83 不关闭；B9 20/40（R21 WIP）；P35
- **IR-83 [P0] OPEN（D282；Lead 登记）**：B9-R21 候选——含 `&mut` 嵌套聚合按值复制/移动出地点→两个独占别名（Rust E0508/E0507/E0382）；元素/字段/元组/本地数组/实参投影旧 Man exit0；**残留**裸局部整对象 `let h: W2 = w2; ...` 仍允（FN→R22+）；**保守 FP**（合法本地部分移动源不再用转拒→R22+）；R21 WIP（`l-borrow/src/check.rs`+`borrow_soundness.rs`；未提交/未 clean/未复核）；**IR-83 不关闭**；P35a 待 R21 收口后独立复核。
- **v56**：83 发现；OPEN 8（P0 4：IR-01/02/03/83；P2 4：IR-28/29/35/38；P1 0）；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 45/41 闭；B9 20/40（R21 WIP）；P35=R21–R30（task-106 已 claim）；R22–R40 待；不预判 v57；C+4 冻结/D178；C+5=A；D193–D282；教程 v0.3.2；verify task-100/101（R11–R20 已核；P35 待）；docs task-105；R20 HOLD；无发布/P0/L2；task-106 in_progress。
### P35a 更新（B9-R21 保守部分收口通过；IR-83 [P0] 仍 OPEN（不关闭）；追加残留 A/B/C；R21 未 clean/verify 待；B9 21/40；R22 WIP；v56）
- **B9-R21 复核**：`968b7b7c`/回填 `70a53ce5`（AGENTS fix `2c9c3317`；`l-borrow/src/check.rs`+99 + `lanc/tests/borrow_soundness.rs`+69；门 905.3s/1883+QEMU 8/8；CI `52029651798` success 4/4 attempt1；borrow 151；测试 1883；R-12 11/11；R21 gate 13=9 拒+4 允；R20 19/R19 12 探针 0 diff）：元素/字段/元组/本地数组/实参投影 FN 收口（Rust E0508/E0507/E0382）；合法局部部分移动转保守 FP；**IR-83 不关闭**。
- **P35a 追加残留（IR-83 同族；报告未列；R20/R21 同行为）**：元素来源→字段/元素目标（`sa.w=sa.arr[0]`、`sa.arr[0]=sa.arr[1]`、跨局部）Man 允 vs Rust E0508；裸局部→字段/元素目标（`sa.w=w`、`sa.arr[0]=w`、`sa.w.inner=w` 源再用）Man 允 vs Rust E0382；独立根裸 Wn 复制（报告 C1/C2 为构造冲突）；`sa.w=t.0` 保守 FP；`let h: W2 = w2` 残留。
- **状态**：v56 保持 83/OPEN 8（P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）；B9 21/40；R21 未 clean/verify 待；R22 WIP 未碰；R23–R40 待；不预判 v57；C+4 冻结/D178；C+5=A；D193–D283；教程 v0.3.2；verify task-100/101（R21 待）；docs task-105；R20 HOLD；无发布/P0/L2；task-106 in_progress。
### P35a 2A / verify R21（`8532d40b`）：R21 复核跨核；**更正 `sa.w=t.0` 非 FP**；残留并集→IR-83 OPEN（R22+）；R21 未 clean；v56
- **verify R21 `8532d40b`**：21 探针×R20/R21=42/42；Rust 21=11 拒+10 允；6 真 FN 收口；4 保守 FP（`let h=sa.w.inner`/`let h: W2=sa.w`/`let h=w2.inner`/`let h=t.0`）；5 残留 FN（裸局部 W2/Wn 源再用；`o.w=sa.arr[0].inner`；`o.w=w`；`a[0]=sa.arr[0].inner`）；回归 0 diff；R-12 11/11；borrow 151/151；R21 未 clean；R22 WIP。
- **P35a 更正**：`sa.w = t.0`（源不用）R21 允+Rust 允=**非 FP**（P35a 初稿误记；实际 FP 为 4 例局部部分移动）；Lead D283 写入 IR-83/19/Gate 的「FP `sa.w=t.0`」需更正。
- **残留并集**：裸局部 W2/Wn（源再用）+ 元素来源→字段/元素目标（整对象/`.inner`；E0508/E0507）+ 裸局部→字段/元素目标（E0382）+ `O(w2)`/`let h: W2=w2`；**IR-83 OPEN；不新开 IR；R22+**；v56 83/OPEN 8（P0 4；P2 4；closed 67；P0 45/41）；B9 21/40；不预判 v57；无发布/P0/L2；task-106 in_progress。
### P35b 更新（B9-R22 保守部分收口通过；IR-83 [P0] 仍 OPEN；②实际已修；P35b 新 FN A/B；R22 未 clean/verify 待；B9 22/40；R23 WIP；v56）
- **B9-R22 复核**：`57d4ac22`/回填 `9bc74c9f`（AGENTS fix `f6ce4a83`；`check.rs`+146 + `l-mir/verify.rs`/`lib.rs` + `borrow_soundness.rs`+43；门 850.7s/1884；CI `52032601148` success 4/4 attempt1；borrow 152；测试 1884；R-12 11/11；R22 gate 10=7 拒+3 允；b9r22-probe 12:9 变化；R21 13/R20 19/R19 12 0 diff）：裸局部 W2/Wn 移出后源再用收口（Rust E0382）；合法移动/链/闭包保持；**R22 实际亦修裸局部→字段/元素目标（`sa.w=w`/`sa.arr[0]=w`/`sa.w.inner=w` 源再用）R21 0→R22 1——报告残留②过保守/需更正**；**IR-83 不关闭**。
- **仍残留**：元素来源→字段/元素目标（`sa.w=sa.arr[0]`、`sa.arr[0]=sa.arr[1]`、跨局部；Rust E0508）R20/R21/R22 0；R21 4 FP。
- **P35b 新 FN（IR-83 同族；R22 允；Rust 拒）**：A 调用实参移动未跟踪（`take_w2(w2); w2…`；E0382）；B 条件/循环重初始化清 moved 过宽（`if c { w2=… } w2…`、`while c { w2=… } w2…`；E0382）；FP：分支移出/else 使用（R22 1 vs Rust 0；报告已列）；→R23+；不新开 IR。
- **状态**：v56 保持 83/OPEN 8（P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）；B9 22/40；R22 未 clean/verify 待；R23 WIP 未碰；R24–R40 待；不预判 v57；C+4 冻结/D178；C+5=A；D193–D285；教程 v0.3.2；verify task-100/101（R22 待）；docs task-105；R20 HOLD；无发布/P0/L2；task-106 in_progress。
### P35b 2A / verify R22（`9b5dc63a`）：P35b 与 verify 一致；②实际已修确认；残留 ①③、A/B、路径 FP→R23+；R22 未 clean；v56
- **verify R22 `9b5dc63a`**：29 探针 58/58；11 收口/更正（含 `sa.w=w`/`sa.arr[0]=w`/`sa.w.inner=w`）；6 合法移动；残留 ①③ 4 例（`sa.w=sa.arr[0]`、`sa.arr[0]=sa.arr[1]`、`o.w=sa.arr[0].inner`、`a[0]=sa.arr[0].inner`）；P35b 新 FN A 3 例、B 2 例；路径 FP+R21 4 FP；回归 R21 3 diff 预期；R20..R1/B8/B7 0 diff；borrow 152；R-12 11/11；IR-83 OPEN；R23 WIP。
- **状态**：v56 83/OPEN 8（P0 4；P2 4；closed 67；P0 45/41）；B9 22/40；R22 未 clean；R23 WIP 未碰；不预判 v57；无发布/P0/L2；task-106 in_progress。
### P35c 更新（B9-R23 保守部分收口通过；IR-83 [P0] 仍 OPEN；①③+A/B 收口；门尝试1 `sort_heap` 误伤→来源地点类型修；**新残留 FN C 元素目标←字段来源**；入口块外重初始化/路径 FP；R23 未 clean/verify 待；B9 23/40；R24 WIP；v56）
- **B9-R23 复核**：`650a1863`→门尝试1 失败（`real_bench` `sort_heap` `v[i]` 误伤）→`622dd121` 修（来源地点类型 `place_ty_of`/`is_agg_val`；allow `b9r23_vec_i64_index_allowed`）→门尝试2 905.1s/1885 PASS；CI 尝试1 `52035541707` failure→`52037024022` success 4/4；回填 `6c0454e1`；AGENTS fix `7766f340`；borrow 153；测试 1885；R-12 11/11；R23 gate 13=5 允+8 拒；b9r23-probe 6 变化；R22 10/R21 13/R20 19/R19 12 0 diff。
- **收口**：①③ 元素来源→字段/元素目标（5 例 0→1；Rust E0508）；P35b A 调用实参移动（3 例 0→1；E0382）；P35b B if/while 重初始化（3 例 0→1；E0382）；`sort_heap --check` 0、`real_bench` 定向通过；合法移动/入口重初始化保持。
- **新残留 FN C（IR-83 同族；R23 未列）**：`sa.arr[0]=sa.w; …; sa.w.inner.r.bump(1)` R22/R23 0 vs Rust E0382（元素目标←字段来源同局部源再用）；源不用 OK；`.inner`/跨局部已拒。
- **FP**：入口块外重初始化（双分支/join/loop-break/block）R23 拒/Rust 允；分支/路径（含 call 移动）R23 拒/Rust 允；R21 4 FP；`return t.0`、`return w`（参数 W2）既存小 FP；容器 API ack→R24+。
- **状态**：**IR-83 保持 OPEN；不新开 IR；C→R24+**；v56 83/OPEN 8（P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）；B9 23/40；R23 未 clean/verify 待；R24 WIP 未碰；R25–R40 待；不预判 v57；C+4 冻结/D178；C+5=A；D193–D287；教程 v0.3.2；verify task-100/101（R23 待）；docs task-105；R20 HOLD；无发布/P0/L2；task-106 in_progress。
### P35c 2A / verify R23（`18a2c67c`）：P35c 与 verify 一致；C 确认；容器 API FN 确认；FP 类确认；残留 6/6；R23 未 clean；R24 WIP；v56
- **verify R23 `18a2c67c`**：28 探针 56/56；Rust 28=13 拒+15 允；①③ 6 例+A+B 收口；8 合法保持；残留 C 确认；容器 API FN 确认（`vec_push(vv,w2); w2…`；合法 `vec_push` 允）；FP 入口块外重初始化 3 例/路径/`return w`/`t.0`/R21 4 FP；对齐拒（跨局部源再用、`return sa.arr[0]`）；回归 R22 9 diff、R21 2 diff 预期；R20..R1/B8/B7 0 diff；borrow 153；R-12 11/11；`real_bench` 通过；R23 未 clean。
- **P35c 更正**：`sa.arr[0]=sa.w.inner` 类型错配（干净 `aw[0]=sa.w.inner` 允=非 FP）；跨局部源不用允/源再用拒；C 仅同局部；容器 API 残留确认（P35c `Vec<W2>` 探针问题已更正）。
- **状态**：v56 83/OPEN 8（P0 4；P2 4；closed 67；P0 45/41）；B9 23/40；R23 未 clean；R24 WIP 未碰；不预判 v57；无发布/P0/L2；task-106 in_progress。
### P35d 更新（B9-R24 保守部分收口通过；IR-83 [P0] 仍 OPEN；C 收口；CFG 路径敏感 FP 收窄；**新 FP 字段路径块序线性**；无新 FN；R24 未 clean/verify 待；B9 24/40；R25 WIP；v56）
- **B9-R24 复核**：`7948b14d`/回填 `425bf856`（AGENTS fix `3521584d`；`check_aggregate_move_uses` 重写 CFG 路径敏感 may-moved + 字段路径跟踪；门 871.4s/1886 PASS；CI `52039860571` success 4/4；borrow 154；R-12 11/11；`real_bench` 定向通过；R24 gate 12=7+5；b9r24-probe 5 变化；R23 13/R22 10/R21 13/R20 19/R19 12 0 diff）。
- **收口**：C `sa.arr[0]=sa.w; …; sa.w…` R23 0→R24 1（Rust E0382）；目标/兄弟允；CFG 路径敏感 FP：双分支/join/loop 重初始化、分支互斥移出/使用（含 call）、`if c { return 1 } else { reinit } w2…` R23 拒→R24 允；无新 FN（while/loop/join/单分支重初始化等拒=Rust E0382；loop_move_once_break 等允）。
- **P35d 新 FP（字段路径块序线性；→R25+）**：(a) `if c { sa.arr[0]=sa.w } else { sa.w… }`；(b) `if c { sa.arr[0]=sa.w } else { sa.arr[0]=sa.w }`；(c) `sa.arr[0]=sa.w; sa.w=W2(…); sa.w…`（重写字段本身允许但后续使用仍拒）；R21 4 FP、`return t.0`/`return w`、容器 API FN→R25+。
- **状态**：v56 83/OPEN 8（P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）；B9 24/40；R24 未 clean/verify 待；R25 WIP 未碰；R26–R40 待；不预判 v57；C+4 冻结/D178；C+5=A；D193–D290；教程 v0.3.2；verify task-100/101（R24 待）；docs task-105 完成/task-108；R20 HOLD；无发布/P0/L2；task-106 in_progress。
### P35d 2A / verify R24（`3135f624`）：P35d 与 verify 一致；C 5 收口；CFG FP 6 收窄；容器 API FN 确认；R24 未 clean；R25 WIP；v56
- **verify R24 `3135f624`**：29 探针 58/58；Rust 29=11 拒+18 允；C 5 例；CFG FP 收窄 6；保持拒 6；合法 9；**残留 FN `vec_push(vv,w2); w2` 再用**（容器 API→R25+）；R21 FP 抽检 2；回归 R23 5 diff、R22 1 diff 预期；R21..R1/B8/B7 0 diff；borrow 154；R-12 11/11；`real_bench` 通过；R24 未 clean；R25 WIP 未碰。
- **状态**：v56 83/OPEN 8（P0 4；P2 4；closed 67；P0 45/41）；B9 24/40；R24 未 clean；R25 WIP 未碰；不预判 v57；无发布/P0/L2；task-106 in_progress。
### P35e 更新（B9-R25 里程碑保守部分通过；IR-83 [P0] 仍 OPEN；R21 4 FP + P35d a/b/c + 容器裸局部收口；**新残留 FN A–E 容器字段/元素来源**；R25 未 clean/verify 待；B9 25/40；R26 WIP；v56）
- **B9-R25 复核**：`c91b5f27`/回填 `5325e630`（AGENTS fix `2f3bc8f6`；`check.rs` +338/-145；`borrow_soundness.rs` +96；门 820.3s/1887 PASS；CI `52043234024` success 4/4；borrow 155；R-12 11/11；R24 12/R23 13/R22 10/R20 19/R19 12 0 diff；R21 13 仅 4 变化=4 FP；b9r25-probe 20:8 变化）。
- **收口**：R21 4 保守 FP（`sa.w.inner`/`sa.w`/`w2.inner`/`t.0` 部分移动允；源再用/祖先/根/二次拒）；P35d a/b/c（分支互斥/两分支各移/字段重初始化后使用允；join/单分支重初始化拒）；容器裸局部 `vec_push`/`vec_set`/`vec_insert` 源再用拒；`*r`/元素来源局部目标拒；字段/元组部分移动与 Rust 一致；无新 FN。
- **新残留 FN A–E（IR-83 同族；R25 报告未列；→R26+）**：容器 API 字段/元素来源实参：`vec_push(vv,sa.w)` 后源再用（E0382）；`vec_push(vv,sa.w.inner)` 后源再用（E0382）；`vec_push(vv,sa.arr[0])`（E0508；源不用也拒）；`vec_set(vv,0,sa.w)` 后源再用（E0382）；`vec_insert(vv,0,sa.w)` 后源再用（E0382）。
- **FP**：R21 ① `take_wn(sa.w.inner)`/`(sa.w.inner,5)` 仍拒；`return t.0`/`return w`=返回引用 GAP；VecExtend/VecGet/复杂重初始化按报告 §4。
- **状态**：v56 83/OPEN 8（P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）；B9 25/40；R25 未 clean/verify 待；R26 WIP 未碰；R27–R40 待；不预判 v57；C+4 冻结/D178；C+5=A；D193–D294；教程 v0.3.2；verify task-100/101（R25 待）；docs task-105 完成/task-108；R20 HOLD；无发布/P0/L2；task-106 in_progress。
### P35f 更新（B9-R26 保守部分收口通过；IR-83 [P0] 仍 OPEN；P35e A–E + R21 ① 收口；无新残留 FN；R26 未 clean/verify 待；B9 26/40；R27 WIP；v56）
- **B9-R26 复核**：`58bb550b`/回填 `0dbc5d5b`（AGENTS fix `33d57227`；`check.rs` +119/-36；`borrow_soundness.rs` +93；门 796.1s/1888 PASS；CI `52045956329` success 4/4；borrow 156；R-12 11/11；R25 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 0 diff；b9r26-probe 5 变化）。
- **收口**：P35e A–E（容器字段/元素/解引用来源；`vec_push/vec_set/vec_insert` 字段源复用；`Vec<Wn>` 字段复用）；R21 ① 实参/聚合字段部分移动（`take_wn(sa.w.inner)`、`(sa.w.inner,5)`、`O2(sa.w)`、`take_w2(t.0)` 允；源再用/祖先/根/同语句重复拒）；元素/解引用进实参/容器保持拒；字段/容器 CFG 重初始化与 Rust 一致；33 例探针无新 FN。
- **残留 ack（→R27+）**：`return t.0`/`return w` 返回引用 GAP；`VecExtend`/`VecGet`/`HashMapGet`；复杂/循环重初始化；闭包 env 字段；`HashMapInsert`/`HashMapGetOrInsert` 字段来源未独立验证。
- **状态**：v56 83/OPEN 8（P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）；B9 26/40；R26 未 clean/verify R25–R26 待；R27 WIP 未碰；R28–R40 待；不预判 v57；C+4 冻结/D178；C+5=A；D193–D299；教程 v0.3.2；verify task-100/101（R25/R26 待）；docs task-105 完成/task-108；R20 HOLD；无发布/P0/L2；task-106 in_progress。
### P35e/P35f 2A / verify R25–R26 批次：R25 60/60、R26 60/60；无新残留 FN；HashMap 字段来源未验证；P35e/P35f 一致；R25/R26 未 clean；R27 WIP；v56
- **verify R25–R26**：R25 30 探针 60/60（Rust 30=12+18）；R26 30 探针 60/60（Rust 30=13+17）；R21 4 FP+容器裸局部+P35d a/b/c 收口；A–E+R21 ① 收口；保持拒/合法一致；回归 R24 3/R23 3/R22 2/R21 4 diff、R25 1 diff 预期；R20..R1/B8/B7 0 diff；R-12 11/11；`real_bench` 通过；无新残留 FN；`HashMapInsert`/`HashMapGetOrInsert` 字段来源 verify 亦未独立验证；残留 ack→R27+；R25/R26 未 clean。
- **状态**：v56 83/OPEN 8（P0 4；P2 4；closed 67；P0 45/41）；B9 26/40；R25/R26 未 clean；R27 WIP 未碰；不预判 v57；无发布/P0/L2；task-106 in_progress。
### P35g 更新（B9-R27 保守部分收口通过；IR-83 [P0] 仍 OPEN；`vec_get` 值聚合 + Format 字段读收口；无新 FN；保守 FP `vec_get` 字段读；R27 未 clean/verify 待；B9 27/40；R28 WIP；v56）
- **B9-R27 复核**：`5037e4ca`/回填 `e91b498e`（`check.rs`：`VecGet` 值聚合 `is_agg_val` 拒 + `Format`/`Print`/`Kprint`/`FormatInto` 路径；门 895.4s/1889 PASS；CI `52048421279` success 4/4；borrow 157；R-12 11/11；R26 gate 20/R25 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 0 diff；R27 gate 11=6+5；b9r27-probe 3 变化）。
- **收口**：`vec_get` 值聚合（W2/Wn/元组；使用/忽略/实参/格式化）拒（E0507）；Format 字段读（移出后）拒（E0382）；目标/兄弟/重初始化/分支互斥/纯调用移出允；`&mut *vec_get` 重借用允；29 例与 Rust 一致；无新 FN。
- **保守 FP（→R28+）**：`vec_get(vv,0).inner.r.a` 读/格式化读拒（Rust 允；R26 已有，R27 有意保守）；`return t.0`/`return w` GAP；VecExtend/嵌套/`HashMapGet`/复杂重初始化/闭包 env ack。
- **状态**：v56 83/OPEN 8（P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）；B9 27/40；R27 未 clean/verify 待；R28 WIP 未碰；R29–R40 待；不预判 v57；C+4 冻结/D178；C+5=A；D193–D303；教程 v0.3.2；verify task-100/101（R27 待）；docs task-105 完成/task-108；R20 HOLD；无发布/P0/L2；task-106 in_progress。
### P35h 更新（B9-R28 WIP 保守部分收口通过；IR-83 [P0] 仍 OPEN；`vec_extend` 聚合切片收口；闭包整根 env FP（目标+兄弟+arg-move）；`vec_extend` 值传递保守拒；无新 FN；**R28 未 clean/CI/回填待**；B9 27/40；R29 未起；v56）
- **B9-R28 复核（截至 12:13）**：`f0c8a803` WIP（`check.rs`：`VecExtend` 值聚合拒；测试 1890；borrow 158；门已完；报告 §6/CI/回填 ⏳）；R27 gate 11/R26 20/R25 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 0 diff；R28 gate 10=4+6；b9r28-probe 2 变化；27+ 例与 Rust 一致。
- **收口**：`vec_extend` 聚合切片（字段/local/Vec 引用）拒；标量/临时标量允；`Vec<&mut i64>` 既有拒；闭包源/捕获/arg-move 后读拒；无新 FN。
- **FP/边界（→R29+）**：闭包整根 env——目标+兄弟+arg-move 后读拒（Rust 2021 允）；`vec_extend(v1,v2)` 值传递保守拒；`return t.0`/`return w` GAP；Vec-of-agg/`HashMapGet`/复杂重初始化/闭包 env ack。
- **状态**：v56 83/OPEN 8（P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）；B9 27/40；**R28 未 clean（CI/回填待）**；verify R27/R28 待；R29 未起；R30–R40 待；不预判 v57；C+4 冻结/D178；C+5=A；D193–D305；教程 v0.3.2；verify task-100/101（R27/R28 待）；docs task-105/108 完成/task-109；R20 HOLD；无发布/P0/L2；task-106 in_progress。
### P35h 2A / D306：R28 未 clean 根因=CI `linux-full` runner 磁盘满（非 R28 回归）；R28 门已完；R29 未起；B9 27/40；R27 verify 可先做；R28 verify 待 CI 修复；v56
- **D306（`b8b8ea4f`）**：CI `linux-full` 自 `90c43bc0`（D302 私仓后首次 CI，11:08）起 `No space left on device`（runner 写盘失败）；`caches=0`；Windows/ubuntu-latest/arm 绿；run `52055348136` 仍跑；**非 R28 代码回归**；R28 未 clean；R29 未起；B9 27/40。
- **R27 verify 可先做**（门 895.4s/1889、CI `52048421279`、回填 `e91b498e`、P35g `24efdd55` 齐）；R28 verify 待 CI 修复；不跳过 CI/不伪造通过；建议保持私有+mainline 加清盘步骤重跑；待用户决定。
- P35h 结论不变；v56 83/OPEN 8；IR-83 OPEN；不预判 v57；无发布/P0/L2；task-106 in_progress。
### P35g 2A / verify R27：28 探针 56/56；Rust 10+18；vec_get+Format 收口；合法 8；FP vec_get 字段读；回归全 0 diff；R27 未 clean；R28 未 clean（CI 磁盘满；fix `2f97fb82`；重跑中）；R29 未起；v56
- verify R27（`da260a35`）：与 P35g 一致；28 探针 56/56；vec_get 4+Format 2 收口；合法 8；FP vec_get(vv,0).inner.r.a；保持拒 4；R21–R26 9；回归全 0 diff；R-12 11/11；borrow 157；real_bench 通过。
- R27 未 clean；R28 未 clean（D306 CI linux-full 磁盘满；清盘修复 `2f97fb82`；CI 重跑 in_progress）；verify R28 待 CI；R29 未起；不伪造通过；v56 83/OPEN 8；不预判 v57；无发布/P0/L2；task-106 in_progress。
### P35h 2A / R28 §6+D308：门 929.2s/1890 PASS；CI 清盘修复 `41b8d0ff` run `52055687562` success 4/4；`f0c8a803` 失败记录保留；R28 回填/verify 待；R29 未起（12:35）；v56
- **R28 §6**：门尝试1 929.2s/1890 PASS（11:31:44–11:47:17；QEMU 8/8；contract-all warn=1；HEAD `f0c8a803`）；CI 清盘修复后 head `41b8d0ff` run `52055687562` success 4/4；`f0c8a803` run `52051057658` attempt1/2/3 失败保留（windows DAP 偶发 + linux-full 磁盘满/LLVM；`No space left on device`；D306）；`2f97fb82` 清盘修复解除（D308；保持私有）。
- **状态**：R28 回填/verify 待；R29 12:35 未起；B9 27/40（回填后 28/40）；verify R28 待；不伪造通过；v56 83/OPEN 8（P0 4；P2 4；closed 67；P0 45/41）；不预判 v57；无发布/P0/L2；task-106 in_progress。
### P35i 更新（B9-R29 保守部分收口通过；IR-83 [P0] 仍 OPEN；`vec_get` 值聚合共享标量读链收口〔P35g FP〕；可变/整体/传参/绑定保持拒；保守 FP 字段后 Index/可变·写/闭包整根 env/返回引用 GAP；无新 FN；R29 待 clean/verify 待；B9 29/40；R30 WIP；v56）
- **B9-R29 复核**：`9f29ef6b`/回填 `7cad988a`（`check.rs`：`vec_get_reads_only` 只读链 + B7-R17 内部临时源放行；`borrow_soundness.rs`；门 928.6s/1891 PASS；CI attempt1 windows DAP 偶发→attempt2 `52059086531` 4/4；`f1c06c70` `52060732333` 4/4；borrow 159；R-12 11/11；R28 gate 10/R27 11/R26 20/R25 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 0 diff；R29 gate 10=5+5；b9r29-probe 16）。
- **收口**：`vec_get(vv,0).inner.r.a` 读/格式化/`+1`/共享标量引用/实参/return/if/两次读/tuple/读后 remove·push/`Vec<Wn>` 读 R28 1→R29 0（Rust 允）；绑定整体/字段、`take_wn`/`take_w2`、`vec_get(...).inner.r.bump`、`&mut *vec_get`、写标量、无使用、复制 `&mut`、format 整体保持拒；37 例与 Rust 一致；无新 FN。
- **保守 FP（→R30+）**：`vec_get(vs,0).arr[0].inner.r.a`（字段后 Index）拒（Rust 允）；`vec_get` 可变/写拒（Rust 允；复制 &mut 保守）；闭包整根 env；`return t.0`/`return w` GAP；Vec-of-agg/`HashMapGet`/`VecExtend`/复杂重初始化/闭包 env ack。
- **状态**：v56 83/OPEN 8（P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）；B9 29/40；R29 待 clean 复核；verify R28/R29 待；R30 WIP 未碰；R31–R40 待；不预判 v57；C+4 冻结/D178；C+5=A；D193–D311；教程 v0.3.2；verify task-100/101（R28/R29 待）；docs task-105/108 完成/task-109；R20 HOLD；无发布/P0/L2；task-106 in_progress。
### P35h/P35i 2A / verify R28–R29：R28 50/50、R29 48/48；无新 FN；R28/R29 clean（D313）；R30 WIP（P35 最后一轮）；B9 29/40；v56
- verify R28–R29（`16839a90`）：R28 25 探针 50/50（vec_extend 聚合切片 4 例收口；合法 9；FP 闭包目标/兄弟；回归 0 diff）；R29 24 探针 48/48（vec_get 读链 5 例收口；保持拒 4；FP 可变 bump/字段后 Index/闭包目标+兄弟；合法 10；R28 1 diff/R27 1 diff 预期；其余 0 diff）；R-12 11/11；borrow 158/159；real_bench 通过；无新残留 FN。
- **R28/R29 clean 由 Lead 记（D313）**；R30 WIP 未碰；B9 29/40；v56 83/OPEN 8（P0 4；P2 4；closed 67；P0 45/41）；不预判 v57；无发布/P0/L2；task-106 in_progress。
### P35j 更新（B9-R30 = P35 最后一轮代码层；保守部分收口通过；IR-83 [P0] 仍 OPEN；`vec_get` 只读链 Index 读收口〔P35i FP〕；绑定/传参/可变/写/整体保持拒；保守 FP 可变·写/闭包整根 env/`vec_extend` 值传递/返回引用 GAP→R31+/P36；无新 FN；R30 未 clean/回填·verify 待；B9 29/40；R31 未起；v56）
- **B9-R30 复核（P35j；非终稿）**：`2a3996de` WIP（`check.rs`：`vec_get_reads_only` scalar_read 允许 Index、safe 边 `Field|Index`；`borrow_soundness.rs`；测试 1892；borrow 160；门已完 13:56:40；§6 回填待；CI 实查 `0d5d9356` run `52065047575` 4/4、`89376923` run `52065010855` 4/4 含 R30 代码；`2a3996de` attempt2 in_progress；`7e0dbbee` failure）；R29 gate 10/R28 10/R27 11/R26 20/R25 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 0 diff；R30 gate 10=5+5；b9r30-probe 8（2 变化）；P35i FP 探针 1→0；30 例与 Rust 一致。
- **收口**：`vec_get(vv,0).arr[0].inner.r.a` 读/格式化/`+1`/共享标量引用/实参/return/第二元素/直接 `.r.a`/动态下标/两次读/读后 remove R29 1→R30 0（Rust 允）；`ix[1]`/`w.inner.r.a` 保持允；绑定元素/整体/字段聚合、传参、bump、`&mut *vec_get`、写元素/标量数组、无使用、`arr`/`ix` 整体、format 整体、复制 `&mut`、读后整体绑定保持拒；无新 FN。
- **FP/ack（→R31+/P36）**：`vec_get` 可变/写（Rust 允；复制 &mut 保守）；闭包整根 env；`vec_extend(v1,v2)` 值传递保守；`return t.0`/`return w` 返回引用 GAP；Vec-of-agg/`HashMapGet`/`VecExtend`/复杂重初始化/闭包 env 其余；HashMap 字段来源未验证。
- **状态**：v56 83/OPEN 8（P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）；B9 29/40；R30 未 clean；verify R30 待；R31 未起；不预判 v57；C+4 冻结/D178；C+5=A；D193–D313；教程 v0.3.2；verify task-100/101（R30 待）；docs task-105/108 完成/task-109；R20 HOLD；无发布/P0/L2；task-106 in_progress；**P35 终稿待 R30+verify R30+Lead 记 clean**。
### P35j 2A / R30 §6+D314：门 967.2s/1892 PASS；CI `2a3996de` attempt1 windows DAP 偶发→attempt2 `52064220697` 4/4；回填 `2b6f35ea`；B9 30/40；P35=B9 R21–R30 完成（终稿待）；R31–R40 属 P36；v56
- **R30 §6**：门尝试1 967.2s/1892 PASS（13:41:51–13:58:02；QEMU 8/8；contract-all warn=2；HEAD `2a3996de`）；CI attempt1 windows DAP 偶发→attempt2 run `52064220697` 4/4；`0d5d9356`/`89376923` 4/4 含 R30 代码；回填 `2b6f35ea`（AGENTS fix `aca2be32`）；B9 30/40；P35=R21–R30 完成（终稿待）；R31–R40 属 P36（14:22 未起）；verify R30 待；R30 待 clean 复核；不伪造通过。
- **状态**：v56 83/OPEN 8（P0 4；P2 4；closed 67；P0 45/41）；B9 30/40；P35 终稿待 verify R30+Lead 记 clean；不预判 v57；无发布/P0/L2；task-106 in_progress。
### P35j 2A / verify R30：23 探针 46/46；P35i FP 3 例收口；无新 FN；写=E-NOT-A-PLACE 结构规则；verify 已覆盖 P35 10/10；R30 未 clean（待 Lead）；P35 终稿待 R30 clean；R31 WIP 属 P36；v56
- verify R30（`ba776101`）：23 探针 × R29/R30=46/46（Rust 23=5 拒+18 允）；P35i FP 3 例收口；合法 11；保持拒 5；FP 可变 bump/闭包目标+兄弟；写 ad-hoc E-NOT-A-PLACE（非 FN/非普通 FP；→R31+ ack）；回归 R29 1 diff 预期、其余 0 diff；borrow 160；R-12 11/11；real_bench 20.22s；无新 FN；P35j 一致；verify 覆盖 P35 R21–R30 10/10；R30 未 clean（待 Lead）；R31–R40 属 P36（R31 WIP 未碰）。
- **状态**：v56 83/OPEN 8（P0 4；P2 4；closed 67；P0 45/41）；B9 30/40；P35 终稿待 R30 clean；不预判 v57；无发布/P0/L2；task-106 in_progress。
### P35 终稿（B9 R21–R30 10/10 复核通过；IR-83 [P0] 保持 OPEN；B9 30/40；P36 task-110 待接）
- **P35 终稿**：`independent-review-p35-final-2026-12-27.md`——B9 R21–R30（10/10）；**R21–R30 clean**（D284/D286/D289/D292/D301/D307/D313/D316）；**verify R21–R30 10/10**（R21 54/54、R22 58/58、R23 56/56、R24 58/58、R25–R26 60/60+60/60、R27 56/56、R28–R29 50/50+48/48、R30 46/46）；P35a–P35j + 2A 齐；门 10/10 PASS（失败记录保留：R23 尝试1 `sort_heap`、R28 CI 磁盘满 D306→清盘修复 `2f97fb82`→`41b8d0ff`、R29/R30 windows DAP 偶发→attempt2）；borrow 151→160；测试 1883→1892；R-12 11/11 ×10；无新 P0 族/新 IR；**无已确认残留 FN**（A–E 等均后续轮收口；R26 后无新 FN）；**未验证/未覆盖不写成已验证**（HashMap 字段来源、Vec-of-agg 嵌套、HashMapGet、VecExtend/VecGet 部分路径、部分 Rvalue、复杂/循环重初始化、闭包 env 细分）；**遗留 FP/GAP→R31+/P36**（闭包整根 env；`vec_get` 可变/写〔E-NOT-A-PLACE 结构规则〕；`vec_extend(v1,v2)` 值传递保守；`return t.0`/`return w` GAP；Vec-of-agg/HashMapGet/VecExtend；复杂重初始化；闭包 env 其余）。
- **状态**：v56 83/OPEN 8（P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）；B9 30/40；P35 完成；P36 task-110（R31–R40；R31 WIP 未碰）；不预判 v57；C+4 冻结/D178；C+5=A；D193–D316；教程 v0.3.2；verify task-100/101；docs task-105/108 完成/task-109；R20 HOLD；无发布/P0/L2；task-106 终稿；task-110 待接。
### P36 更新（Rust 差分矩阵已交〔P36b 前置〕；R31/R32 代码层通过、无新 FN；R32 门 853.4s/1894 PASS；**R32 CI 账单阻塞 D321→未 clean；P36a 阻塞**；R33 未起；v56）
- **Rust 差分矩阵（D320）**：`independent-review-p36-rust-differential-matrix-2026-12-27.md`——闭包/容器/部分移动/索引/解引用/分支循环/return-ref；**FN 截至 R32 无已确认**；必修/未验证：HashMapInsert/HashMapGetOrInsert 字段来源、HashMapGet、VecExtend/VecGet 残余、部分 Rvalue、复杂/循环重初始化、闭包间接/多 cap、`&mut` 字段移出评估；低价值 FP 冻结候选；GAP 返回引用；未验证不写成已验证；IR-83 OPEN。
- **R31**：`4bd0e45c`/回填 `5e65507f`（门 954.0s/1893；CI `52069690900` 4/4；borrow 161；闭包 env 精确捕获；无新 FN）；R31 待 verify/clean。
- **R32**：`e22917c6`（门 853.4s/1894 PASS；borrow 162；捕获后按路径重叠判定；D318 FP 修复；无新 FN）；**CI 账单阻塞 D321**（run `52073235904` attempt1/2 4 job 瞬失败无步骤；最后成功=R31）；**R32 未 clean；P36a 阻塞；verify R31 先、R32 待 CI；R33 未起**；不跳 CI/不伪造通过。
- **状态**：v56 83/OPEN 8（P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）；B9 32/40；P36a 待 R32 CI+verify；R33–R40 待；不预判 v57；无发布/P0/L2；task-110 in_progress。
### P36 矩阵 2A / R33（HashMap B18/B19=N/A；R33 无运行时；R34 WIP；R32 未 clean/P36a 阻塞；v56）
- **R33 复核**：`b9-r33-p36-rust-diff-matrix-hashmap-na-2026-12-27.md`（无运行时改动；主线矩阵 69 行：CLOSED 53/FP 9/FP+UNVERIFIED 1/FP-STRUCT 1/N/A 2/UNVERIFIED 1/GAP-03 2）；我独立复跑 `H33_*`（R32 构建）：`HashMap<i64,i64>` 允；`HashMap<i64,W2>`/`<i64,Wn>` → **E-UNSUPPORTED**（HashMap 第一刀仅 `i64,i64`）→ **B18/B19=N/A（非 FN；非已验证；未来 HashMap 聚合值 GAP；R26 防御性）**；剩余必修：VecExtend/VecGet 残余、部分 Rvalue、复杂/循环重初始化、闭包 indirect/多 cap、`&mut` 字段移出评估；GAP return-ref；冻结 FP 按 D322。
- **状态**：v56 83/OPEN 8（P0 4；P2 4；closed 67；P0 45/41）；B9 33/40；R31 clean（D322）；**R32 未 clean（CI 账单 D321）；P36a 阻塞；R33 未 clean（P36b 波次）；R34 WIP**；verify R32 进行中；不跳 CI/不伪造通过；不预判 v57；无发布/P0/L2；task-110 in_progress。
### P36 矩阵 2B（**新确认 FN：闭包体元素来源**〔IR-83 同族；预存 ≥R24–R32；必修 R34–R36〕；FP-frozen 循环重初始化/多 cap/`&mut` 字段直移；R34 WIP；R32 未 clean；v56）
- **FN（新确认；IR-83 同族；非新 P0 族/新 IR；必修）**：闭包体内元素来源按值复制/移出未拒——`take_wn(sa.arr[0].inner)`、`take_w2(sa.arr[0])`、`O2(sa.arr[0])`、`(sa.arr[0].inner,1)`、format/条件/本地数组 `la[0]`/嵌套闭包/`arr[0]` 覆写后：**Man 允 / Rust E0507/E0508**；闭包外同写法正确拒；闭包内绑定/vec_push/`*r`/赋值正确拒；R24–R32 构建均 0（预存）；根因疑似闭包体 Index 拆 temp + R21 ① 未覆盖；**D320 FN 必修→R34–R36**；矩阵“FN 无已确认”已更正；主线矩阵“FN 0”需同步更正。
- **FP-frozen 新增**：循环内重初始化（loop/while reinit 后使用 Man 拒/Rust 允）；多 cap 闭包不相交移出（Man 拒/Rust 允）；直接移出 `&mut` 字段（替代 `&mut *`/方法允）；嵌套闭包。
- **对齐**：`vec_get` on `Vec<[W2;2]>` 拒/E0507；条件/二元/while/一元字段移出后复用拒/E0382；`return take_wn(sa.w.inner)` 允。
- **状态**：v56 83/OPEN 8（P0 4；P2 4；closed 67；P0 45/41）；B9 33/40；R31 clean；R32 未 clean/P36a 阻塞（CI 账单）；R33 收口；**R34 WIP（仅 borrow_soundness.rs；15:35）**；R34–R36 修 FN；P36b 复核待 R36；不预判 v57；无发布/P0/L2；task-110 in_progress。
### P36 矩阵 2C / R34 修复复核（**D325 FN 已修：16/16 独立复测；零回归；R34 起 FN=0 待 P36b verify**；**2C 更正：循环/while 重初始化=对齐〔非 FP〕、clean 多 cap=对齐〔非 FP〕**；**C23/C23b Rust 保守差异→Lead D329 接受文档化不修；无真实别名**；R34 未 clean；R35 WIP；v56）
- **FN/R34**：D325 FN（闭包体元素来源）R34 `5319ccc9` 修（`closure_body` 不复用 `facts.is_empty()` 早退→R21 ①）；我独立复测 **16/16 例 R32=0→R34=1**；闭包外/绑定/vec_push/`*r`/赋值保持拒；**零回归**（R21–R32 gate、旧探针、闭包 FP 允许例全 0 diff）；R34 borrow 164/测试 1896；verify R34 FN 报告已现；R34 起已确认 FN=0（待 P36b verify）；IR-83 OPEN。
- **2C 更正**：循环/while 重初始化后使用：Rust E0499→Man 拒**对齐（非 FP；C12 原冻结更正）**；多 cap 闭包移出不相交：clean 探针 Man 允/Rust 允**对齐**（原 FP 系 `w2` 先移入 vv 的探针基数错误）；A16/D10 直接移出 `&mut` 字段=FP（`&mut *`/方法替代允）；A13/A14/A15/A17/A18/B6/B7/B13/B14 冻结不变。
- **C23 独立复核**：distinct-pair loop Man 允/Rust E0499；same-pair+使用/循环 Man 拒/Rust E0499 对齐；nonloop same-pair g 未用 Man 允/Rust E0499（C23b）；g 使用后 Man 拒；逐次无重叠/g 每轮 drop→**无真实别名/运行时问题**；Lead D329 接受文档化不修；非 FN/P0。
- **状态**：v56 83/OPEN 8（P0 4；P2 4；closed 67；P0 45/41）；B9 34/40；R34 未 clean（波次）；R35 WIP；R32 未 clean/P36a 阻塞（CI 账单）；R33 收口；R31 clean；不预判 v57；无发布/P0/L2；task-110 in_progress。
### P36 矩阵 2D / R35 复核 / **FN-2 真实运行时别名（FnOnce 闭包重复调用/复制；IR-83 同族；D332；必修 R36/P36c；预存 R24–R35）**；R34 起 FN=0 更正为 FN=2 族；R36 波末门运行中；v56
- **FN-2（新确认；真实运行时别名；IR-83 同族；不新开 IR/P0 族；必修）**：`let f=|| { vec_push(vv,sa.w); 0i64 }; f(); f()` 与 `let g=f; f(); g()`：Man `--check` 0、`--run` **`a0=33 a1=33 b1=99`**（vv[0]/vv[1] 共享同一 `&mut Pair`）；Rust E0382；单次调用正常；R24–R35 预存；根因=调用不消费闭包+`let g=f` 复制闭包/env+env 字段重复移出；修建议=闭包线性化（调用消费/赋值移动/已移或已消费拒）；FN=2 族（FN-1 已修 R34）；IR-83 OPEN；不写成已验证。
- **R35 复核**：A29 修复独立确认（G1/G2 + 8 变体 R34=0→R35=1）；零回归；对齐/保守差异如 2D。
- **状态**：v56 83/OPEN 8（P0 4；P2 4；closed 67；P0 45/41）；B9 35/40；R35 未 clean；**R36 波末初稿 `92fdbcb6`；门 16:01:20 在 R35 树运行**；FN-2 不在 R36 代码内→P36b 不 clean；CI 账单阻塞；R32 未 clean/P36a 阻塞；R33/R34/R35 收口；R31 clean；不预判 v57；无发布/P0/L2；task-110 in_progress。
### P36b 复核（R33–R36；**技术核通过；P36b 不 clean**：CI 账单 + FN-2 OPEN 必修 R37 + R35/R36 verify 待；B9 36/40 收口、31/40 clean；R31 clean；R32/P36a 阻塞；R37–R40=P36c；v56）
- 报告：`independent-review-p36b-b9-r33-r36-2026-12-27.md`——R33 矩阵/HashMap N/A 复核；R34 A26 修复 16/16、零回归；R35 A29 修复 G1/G2+8 变体、零回归；R36 波末门 758s PASS（R35 树；QEMU 8/8；TOTAL 34；contract-all warn=1）；CI 账单阻塞（`52078613675` 等；最后成功 R31）；FN-2 OPEN（A34/A35；`--run` 真实别名；必修 R37）；矩阵 R36 版 99 行；FN=2 族；FN-DIFF C23/C23b/H7/H8 接受；无新 P0/新 IR；IR-83 OPEN。
- 状态：v56 83/OPEN 8（P0 4；P2 4；closed 67；P0 45/41）；B9 36/40；R31 clean；R32–R36 未 clean；P36a 阻塞；**P36c=R37–R40（R37 FN-2 必修；R40 P36 终稿+B9 40/40 汇总）**；不预判 v57；无发布/P0/L2；task-110 in_progress。
### P36 矩阵 2E / R37 复核（**FN-2 修复独立确认：旧 FN-2 例 R35→R37 全 0→1；零回归；单次/只读 `--run` 正常；R37 起 FN=0 待 verify**；**A40 族 FP 扩展：if/else 各一次、提前返回守卫等（Rust 允/Man 拒；安全；冻结候选/R38 可选）**；R38 WIP；R37 未 clean；v56）
- **R37 `1fa3347d`**：`check_closure_consumption`（FnOnce 消费/线性化）；我独立复测旧 FN-2 全拒（`rt_dc_push`/`rt_dc_copy`、`dc_*_twice`、copy/alias 变体、D337 L1–L4、N1/N2/N6/N8/N12/N14/N9）；`rt_dc_*` `--check`/`--run` 拒；单次 push/只读循环 `--run` 正常；闭包体 Let 绑定移动覆盖；零回归；允许例对齐（single/read-only/loop-break/while-cond/if-cond/short-circuit/alias chain/format·tuple once）。
- **A40 族 FP 扩展**：`if c { f() } else { f() }`、提前返回守卫 `if c { let q=f(); return q } let y=f(); return y`、`if c { return f() } return f()`、`if/else` 各 return、分支 alias 各一次 → Man 拒/Rust 允（静态计数未路径敏感；安全；非 FN）；冻结候选→R41+ 或 R38/R39 收；不写成已验证。
- **状态**：v56 83/OPEN 8（P0 4；P2 4；closed 67；P0 45/41）；B9 37/40 收口、31/40 clean；R37 未 clean；**R38 WIP**；R38–R39 矩阵/verify；R40 final；P36b 不 clean；P36a 阻塞；不预判 v57；无发布/P0/L2；task-110 in_progress。
### P36 矩阵 2F / R38 复核（**A43 嵌套修复确认；仍残留 FN FnA/FnB：真实运行时别名 `a0=33 a1=33 b1=99`；IR-83 同族；预存 R37–R38；R39/R40 必修；R38“FN-OPEN 0”更正**；R39 WIP；R38 未 clean；v56）
- **FnA**：`f=||{vec_push(vv,sa.w);1}; g=||{let a=f(); let b=f(); a+b}; g()` → Man 允、`--run` **a0=33 a1=33 b1=99**；Rust E0382；根因=闭包体内 cap 使用未计数。
- **FnB**：`f=...; g=||f(); x=g; h=||x(); h(); h()` → Man 允、`--run` **a0=33 a1=33 b1=99**；Rust E0382；根因=可消费别名+嵌套不动点缺口；`h(); x()` 亦允/Rust E0382。
- **对齐**：K1/K2/K5/K8/K10 已拒；K3/K4/K9/K11 允；chain2_once/chain3_once/alias_then_nest 允；h();g() 拒；R37/R38 预存（非 R38 回归）。
- **状态**：v56 83/OPEN 8（P0 4；P2 4；closed 67；P0 45/41）；B9 38/40、31/40 clean；R38 未 clean；**R39 WIP**；R40 final；P36b 不 clean；P36a 阻塞；不预判 v57；无发布/P0/L2；task-110 in_progress。
### P36 矩阵 2G / R39 复核（**FnA/FnB 修复独立确认：R38→R39 0→1、不再输出别名；零回归；R39 起 FN=0 待 R40 verify**；**A47 FP（只读内层两次；Rust 允/Man 拒；安全；A40 族冻结候选）**；**R40 final 初稿：B9 40/40 收口、clean 31/40（R1–R31）、R32–R40 未 clean 全因 CI 账单；P36 终稿初稿；R40 门 16:47:44 运行中**；v56）
- **R39 `da7e29f5`**：FnA（内层两次/单外调用）、FnB（别名链后嵌套）、`h();x()`、P1/P2/P5/P6/P7 R38→R39 0→1；`--check` 拒；自建边界 aligned（chain4/alias/h_uses_inner/outer_alias 拒；chain2/3/4_once、alias_then_nest、readonly inner once、loop-break、two_roots_once 允）；**A47** FP（readonly_inner_twice_outer_once；Rust 允）；A40 族；零回归；R39 borrow 168/测试 1900。
- **R40 final 初稿**：B9 40/40 收口；clean 31/40（R1–R31）；R32–R40 未 clean（D321 CI 账单）；P36a/b/c 不 clean；R40 全量门 16:47:44 启动（R39 树）；CI 账单；回填 TBD；FN=2 族均已修；FN-OPEN 0 待 R38/R39/R40 verify；矩阵 109 行；IR-83 OPEN。
- **状态**：v56 83/OPEN 8（P0 4；P2 4；closed 67；P0 45/41）；B9 40/40 收口、31/40 clean；R40 门/CI/verify 收尾；P36 终稿独立汇总待；不预判 v57；无发布/P0/L2；task-110 in_progress。
### P36 终稿 + B9 40/40 复核汇总（独立评审；**技术核通过；B9 40/40 收口；clean 31/40（R1–R31）；R32–R40 未 clean 全因 D321 CI 账单；P36a 阻塞、P36b/P36c 不 clean；FN-OPEN 0 待 R40 verify；IR-83 OPEN；v56**）
- 报告：`independent-review-p36-final-2026-12-27.md`——P36c（R37–R40）+ R40 final 门 765s PASS（R39 树；evidence 129/1904/6/1898/1900；QEMU 8/8；TOTAL 34；warn=2）；CI run `52083678580` failure billing；FN=2 族（R34/R35/R37/R38/R39）全部修复；R38/R39 verify `27c82fc2`；R37 `014574e8`；矩阵 109 行；FN-DIFF/FP/GAP/未验证清单；B9 40/40 总账（P33/P34/P35/P36）；独立矩阵 2A–2G 与 P36b 复核；R40 final verify 待。
- 状态：v56 83/OPEN 8（P0 4；P2 4；closed 67；P0 45/41）；B9 40/40 收口、31/40 clean；R40 未 clean；P36a 阻塞；P36b/P36c 不 clean；CI 方案待用户；R41+/post-B9 待 Lead/用户；IR-83 OPEN；不预判 v57；无发布/P0/L2；task-110 终稿待 Lead 验收。
### D346 验收（`83b7cfe3`）：P36 终稿 `9b03b5a3` + verify R40 `d2f5814e` 验收；**B9 40/40 收口、clean 31/40**；**P36 不 clean**（P36a 阻塞；P36b/P36c 不 clean；R32–R40 未 clean 全因 CI 账单 D321）；**task-110 终稿已验收**；FN-OPEN 0；A40/A47 FP 冻结；**IR-83 保持 OPEN、暂不关闭**；待用户 CI 方案 A/B/C/D；之后 Gate-L 其他关键块；v56
- B9 结束；CI 恢复后 R32/P36a、R33–R36/P36b、R37–R40/P36c 重跑再判 clean；IR-83 关闭时机待 CI/P36 clean 后独立/verify 复核；R41+/post-B9 冻结 FP/GAP/未验证；不预判 v57；无发布/P0/L2。
### D353/D354 clean 判定复核（**P36a CLEAN；P36b 不 CLEAN；P36c CLEAN；P36 不 clean；B9 clean 36/40（非 40/40）；IR-83 OPEN、关闭时机 Lead/verify 定；R32/R36/R40 CI 4/4；B10 1/40 非 B9**）
- 报告：`independent-review-d353-clean-r32-r36-r40-2026-12-27.md`——GitHub API 实查：Man-code public；R32 `52073235904` att3 4/4、R36 `52080147547` att2 4/4、R40 `52083678580` att2 4/4；R40 回填 runs 账单 failure（docs-only 记录保留）；R37–R39 单轮 CI 账单失败（波次制）。
- **P36b 不 clean 依据**：R36 树=R35，FN-2 在 R36 OPEN（`--run` a0=33 a1=33 b1=99；Rust E0382；D332/D333）；R37 才修（P36c）；CI 绿不消除 R36 树缺陷。
- **B9**：40/40 收口；clean 36/40（R1–R32 + R37–R40）；R33–R36 不 clean；B8 归档 29/40；B7 归档 29/40；IR-83 OPEN（FN-OPEN 0；FN 证据支持关闭；Lead/verify 决定；不自行关）；v56 83/OPEN 8；B10 1/40（A40 FIXED；A47 FP；非 B9）；不预判 v57；无发布/P0/L2；task-110 accepted。
### task-114（D355/D357）：Gate-L 其他关键块 readiness/evidence 矩阵 + B10-R1 复核 + 最优先下一批（**B10-R1 A40 族 FIXED 确认；A47 FP；零回归；未 clean 待 CI/verify；B10 1/40 非 B9**；**Gate-L NOT_PASSED；0 项可签核；P0 GAP-03/07/25 OPEN；GL-06 最长筹备项；GL-11d/11f ENV/用户；GL-10 发布/回滚需用户；COMMON-01 实际使用需外部用户**；**下一批：P0/GL-04/GL-11 核心优先 + GL-09/10 证据并行**；IR-83 OPEN；v56）
- 报告：`independent-review-gate-l-other-key-blocks-readiness-2026-12-27.md`、`independent-review-b10-r1-2026-12-27.md`；与 verify task-115 一致（核心优先；GL-09/10 PARTIAL/GAP；真机/UEFI/干净 VM/性能/外部审计 ENV/NEEDS_USER；B10 CI in_progress）；与 docs task-116 一致（GL-05/06/07 未完成；B2/B3/B4 批、B5 未授权；D357）。
- B9 40/40 收口、clean 36/40（P36a clean/P36b 不 clean/P36c clean/P36 不 clean）；B10 1/40 非 B9；IR-83 OPEN；不预判 v57；无发布/P0/L2；task-114 交付。
### task-121（D361/D362）：外部人类审计材料包/索引（**Gate-L 清单状态+证据位置+开放 P0 GAP-03/07/25+FP/FN-DIFF/GAP+IR-83 OPEN 与关闭前提+B9 clean 36/40/P36b 不 clean/B10 2/40 非 B9+ENV/NEEDS/BLOCKED；明确 AI L2/L3 ≠ 外部人类审计；审计员由用户安排、未开始**；发布事实：GitHub releases=0/远端 tags=0，本地旧 tag 未推；不代签/不关 IR/不发布/P0 不 waiver；v56）
- 交付：`independent-review-external-human-audit-package-gate-l-2026-12-27.md` + `independent-review-external-human-audit-index-2026-12-27.json`（52 证据条目+SHA-256；0 缺失；基线 `0d59e191`）；D362 task-118 验收（R-11/BI-30、contract-bi 0 fail/0 warn/2 info、GL-07 未关闭、B5 未授权）；B10 2/40（R1 A40 FIXED；R2 A47 claimed FIXED、CI `52090083299`/`52090107261` 进行中、verify 待、未独立复核）；task-120 clean VM Linux 进行中；task-122 EFI stub 待；无外部审计通过声明；不预判 v57；无发布/P0/L2。
### task-130（D374）：GL-05/06/07 关闭就绪与证据一致性审计（**0/3 可签核；未关闭；Gate-L NOT_PASSED；1.0 未完成**；B5 实查 v0.3.3/263,565/归档 28/28；R-03 独立确认 0/0/5、task-127 verify 待、归档旧 0/1/5；contract-bi CI 4/4；A57 R14 拒确认、task-129 待、不写成安全；R-04 缺口；**O1–O7 一致性缺口**；B10 20/40 已提交/R21 收口中非 B9；IR-83 OPEN；v56）
- 报告：`independent-review-task-130-gl-05-06-07-closure-readiness-2026-12-27.md`；实测教程 113,419B/HTML 263,565/`ae773781`/归档 28/28 SHA MATCH/34·11·28；contract-all 0/0/5（R13 构建）；A57 R13 允→R14 拒、Rust E0506。
- O1 矩阵 A57 "FIXED" 偏强；O2 矩阵 §6 旧 v0.3.2/27/27；O3 B10 计数；O4 0-warn 未归档；O5 R-04；O6 verify 待；O7 GL-06 D0 时点。
- 0/3；GL-07 最早 → GL-05 → GL-06（GL-08 硬阻塞）；B10 R21+ GAP-03→GAP-07/GL-04d→GL-04c→GL-11j；无付费/$0；不代签/不关 IR/不发布/P0 不 waiver/L2；task-130 交付。
### task-136（D378；暂停令下交付）：GL-07 关闭就绪复审（**可进入 Lead/verify 关闭签核（有条件/范围限定）；非自行关闭；当前仍 0/3、未关闭；Gate-L NOT_PASSED；1.0 未完成**；**R-04（BI）独立闭环**——03 §5→18 §7 生成块 SHA f79ac4e1…+JSON；CheckOnly 0/0/2、VerifyDrift 0、Sync 幂等、负向 block/JSON 漂移 fail；生成化仅 BI（attrs/CLI/diag/keywords 只读）=F1 待 Lead 口径；task-127 R-03 PASS/fresh 0/0/5；task-133 A57 PASS（行为 FIXED 限定、非通用安全）；O1-matrix 待 task-134；task-135/ post-R-04 CI 待；9 planned/source_only；外部审计待；GL-05/06 0/3；IR-83 OPEN；v56；无付费；**交付后暂停**）
- 报告：`independent-review-task-136-gl-07-closure-readiness-2026-12-27.md`；F1–F8；待续：task-135、task-134、post-R-04 CI、Lead 关闭口径/签核、外部审计、GL-05/06、B10 R22+（暂停后恢复）。
- 不代签/不关闭/不发布/P0 不 waiver/L2；不预判 v57；暂停等用户/Lead 恢复。
### task-139（D384）：GL-07 关闭前最终独立复核——**GL-07 可进入 Lead 关闭签核（F1 限定口径；前置均满足；无新增阻塞；非自行关闭）**；当前仍 0/3、未关闭；Gate-L NOT_PASSED；1.0 未完成；task-137 closure+task-141 §4；task-134 A57 行同步；post-R-04 CI `52104731344` 4/4；fresh 0/0/5、BI 0/0/2、VerifyDrift 0、contract-cli 0/0/1；过度声明 0 正向；残余：外部审计待（Gate-L）、仅 BI 生成化、9 planned/83 source-only、VerifyDrift 非 CI、A57 限定/IR-83 OPEN、GL-05/06 0/3、B10 24/40 R25 store void 非 B9；O-a/O-b；IR-83 OPEN；v56；无付费
- 报告：`independent-review-task-139-gl-07-preclosure-final-2026-12-27.md`；Lead/verify 签核待（若签：GL-07→1/3；GL-05/06 0/2；Gate-L 仍 NOT_PASSED）；不代签/不关闭/不发布/P0 不 waiver/L2；不预判 v57。
### task-145（D388/D390；夜间）：B10 R25–R28 / B11 R1–R6 / B12 R1 / B13 R1–R2 一致性 + A59–A64 审计——**13 轮一致、独立探针 0 mismatch、A59–A64 0 正向过度声明（FIXED 待 verify；不写成安全/通用安全；IR-83 OPEN；非 B9）；13 轮 CI 全 4/4 success；`241cd7dd` Windows DAP failure 保留；R1 A61/A62–A64 裁定记录缺；R2 evidence 元数据陈旧；R3 CI 回填滞后；R5 无全量门/无 clean；R6 无 verify；R7 A64 Copy 保守 + 旧 R3 漂移；B13 4/40（R3 docs；R4 范围外）；B10 28/B11 6/B12 1 停；GL-07 CLOSED 1/3；GL-05/06 0/2；Gate-L NOT_PASSED；1.0 未完成；v56；无付费**
- 报告：`independent-review-task-145-b10r25-b13r2-evidence-2026-12-27.md`；可 verify 清单 13 轮（P1 A59/A60/A61；P2 A62–A64+R5/R6；P3 B11-R1/B12-R1/B13-R1/R2）；不代签/不关 IR/不发布/P0 不 waiver/L2；不预判 v57。
；**交付时 B13 5/40（R4/R5 范围外未审计；R4 CI in_progress；矩阵 126/FIXED 24/miscompile 29/tests 1936）**
### task-150（D390/D391）：B13 R3–R5 续审 + task-146 GL-04c M1 设计 + D390 Q1–Q9 + A61–A65/D391 + R7——**R3–R5 一致（R4 CI success；R5 CI in_progress）、A65 独立复测吻合、0 过度声明；D391 补全 A61–A65 裁定（GAP-03/GL-04a FP 收窄；非新 IR/P0；不写成安全；verify pending）；R7 D391 接受保守 FP（b11r4 文档待补 O8）；D390 Q1–Q9 自洽但需回写 v2（O1 once_is_done/try_lock→M2；O2 SL-6 强制；O3 guard 纯 helper 口径；O4 纯数据白名单）；M1 有条件可进实现（O5 无竞争路径/验收；O6 spikes；O7 退出清单）；GL-04c 未关闭；B13 5/40；GL-07 CLOSED 1/3；GL-05/06 0/2；Gate-L NOT_PASSED；1.0 未完成；IR-83 OPEN；v56；无付费；R6+ 不写**
- 报告：`independent-review-task-150-b13r3-r5-gl04c-design-2026-12-27.md`；O1–O10；不代签/不关闭/不发布/P0 不 waiver/L2；不预判 v57。
### task-155（D392–D395）：B13 R6–R8 + task-148/149 + task-152 v2 + task-143——**R6–R8 一致、A66/A67 独立复测吻合、0 过度声明；A59 无专用 probe（O1 verify 缺口）；A67 verify pending；DAP att1 fail→att2 success、历史 flaky 候选/根因未证；task-152 v2 O1–O4/O7/O8/O10 规格闭环，O5/O6/O9 前置/记录（基线 R5 过时）；task-143 Fedora 62/0/3 缺口明/EFI 仅可行性；A59–A67 记录链齐全；R5/R6 CI success、R8 in_progress；B13 8/40 范围（交付 9/40，R9 不写）；GL-07 1/3；GL-05/06 0/2；Gate-L NOT_PASSED；IR-83 OPEN；v56；无付费**
- 报告：`independent-review-task-155-b13r6-r8-task148-149-152-143-2026-12-27.md`；O1–O8；不代签/不关闭/不发布/P0 不 waiver/L2；不预判 v57。
### task-160（D396–D399）：B13 R9–R20 + task-153/DAP + task-154/D398/task-158 + readelf/ELF——**R9–R20 一致、A68/C12/批18–24 独立复测吻合、0 过度声明；R20 自审非 verify、B13 0 clean；readelf：lanc static-pie 无 glibc；完整工具链最低 2.38（捆绑 libstdc++ 2.38/2.36、libgcc 2.35）；旧 lanc≥2.39 不成立；D398 仅完整工具链/待用户；Rocky10 当前未复测 vs 旧 F-04；task-158 两处措辞需修；R9 att1 P-18 fail→att2 success；R19 CI in_progress；A68/C12/R20/A67 verify 待；B13 20/40 范围（交付 22/40，R21+ 不写）；GL-07 1/3；GL-05/06 0/2；Gate-L NOT_PASSED；IR-83 OPEN；v56；无付费**
- 报告：`independent-review-task-160-b13r9-r20-task154-glibc-elf-2026-12-27.md`；O1–O11；不代签/不关闭/不发布/P0 不 waiver/L2；不预判 v57。
### task-164（D400–D404）：B13 R21–R27 收尾审计——**R21–R27 一致、独立 R27 42 探针复测吻合、0 过度声明；无新 FN/P0；新矩阵无行（129）；R23–R27 CI in_progress、verify 待 task-163；R20 自审非 verify；B13 0 clean；收尾风险 O1–O8（verify/clean 缺口、13 轮+GL-11j/GAP-07/GL-04c M1 task-147 排期、残余 GAP/FP/FN-DIFF 未关、evidence 滞后、D398 待用户）；R9 att1 P-18 候选/att2 success；B13 27/40 范围（交付 28/40，R28 不写）；GL-07 1/3；GL-05/06 0/2；Gate-L NOT_PASSED；IR-83 OPEN；v56；无付费**
- 报告：`independent-review-task-164-b13r21-r27-tail-risk-2026-12-27.md`；不代签/不关闭/不发布/P0 不 waiver/L2；不预判 v57。
### task-165（D407）：B13 40/40 终稿最终只读审计——**终稿/计数/矩阵/探针一致、独立 R28–R36 54/54（+R21–R27 42/42=84/84）吻合、0 过度声明；无新 FN/P0；B13 clean 0/40 保留；R37–R40 自审非 verify；R28–R33 success、R34/R36 in_progress、R35 att1 QEMU404 infra 保留/att2 in_progress（task-166）、R9 att1 P-18 候选；task-163 final `a42244a1` verify 54/54（84/84）；D407 终稿门一次不追溯 clean；AGENTS/HANDOFF/manifest 已裁；B14 不自动；R41+ 不写；GL-07 1/3；GL-05/06 0/2；Gate-L NOT_PASSED；IR-83 OPEN；v56；无付费**
- 报告：`independent-review-task-165-b13-final-audit-2026-12-28.md`；O1–O8；不代签/不关闭/不发布/P0 不 waiver/L2；不预判 v57。
### task-167（D407–D410）：B13 最终收口审计——**task-166 终稿门 PASS 核实（GATE_EXIT=0/901s；跑点 265f0e83；crates/tests diff 空；log 27,984B/SHA 8/8；diag 0 fail/1 warn binary_stale/5；contract-bi 0/0/2；manual-qemu 8/8；H1 1/1）；R34/R36 att1 success、R35 att2 success（att1 Windows QEMU 404 infra 保留）；R9 att1 P-18 候选；R1–R36 产品轮 32/32 最终 success；B13 clean 仍 0/40（终稿门仅终稿证据、不追溯）；task-151 evidence 对齐（5697b1ba/00:12:40/1967/6/1961/1963）；D407/D410 无过度声明；残余：contract-all 1 warn binary_stale、gl-05-qemu-verify M、GL-04c M1 task-147 未开始、GAP/FP/FN-DIFF/IR-83 未关、D398/B14 待用户；审计时锁 task-168（新锁，非残留）；体量合格；B14 不自动；R41+ 不写；GL-07 1/3；GL-05/06 0/2；Gate-L NOT_PASSED；v56；无付费**
- 报告：`independent-review-task-167-b13-closeout-gate-2026-12-28.md`；O1–O8；不代签/不关闭/不发布/P0 不 waiver/L2；不预判 v57。
### task-172（D416；用户 11:54 恢复）：D398 glibc 证据包复核与决策建议——**lanc musl static-pie 无 glibc；完整工具链≥2.38；Ubuntu deb 32/0/2（非 strict air-gap；task-170 待）；Fedora strict 62/0/3；Rocky 10.3 当前 bundle 62/0/3（task-168；--run ENV；deb 未测；glibc 未打印）；Rocky 9.9 52/10/3 整体不通过（RHEL9 未单测）；旧 F-04 33/0/1 历史；D407/D410/D412 无过度声明（D412 三处措辞收紧）；建议 Option A 精确边界（不代签），Option B 仅 RHEL9/Rocky9 硬需求→spike（旧 sysroot LLVM/静态 libstdc++；高成本高风险）；D398 仍待用户；GL-01/GL-10 未关；task-170/171 进行中；task-171 docs 未提交；B14 不写；B13 clean 0/40；v56；无付费**
- 报告：`independent-review-task-172-d398-glibc-decision-2026-12-28.md`；不代签/不关闭/不发布/L2；不预判 clean/v57。
### task-174（D420）：B14 R1–R8 + M1 就绪边界——**B14 8/40；R1–R4 HashMap 57→60/60、tests 1964→1967、CI R1–R4 4/4（R4 已 success）；R5–R7 spikes S1–S3 只读/条件通过；R8 原子内建 61/61、tests 1968、evidence 129/1972/6/1966/1968；独立 34/34 探针吻合；无编译器改动/无新 FN/P0/IR；0 过度声明；“S1–S3 前置完成→M1 实现可进入”=可启动实现（非证明/非验收/非安全；SpinLock/Once 未实现；M1 仅非竞争；S1/S2/S3 条件+限度；M2）；B14 clean 0/8 未证（无全量门；task-173 verify 待）；R8 CI in_progress；evidence R7/R8 commit 滞后；D398 待用户；R9+ 不写；B13 clean 0/40；v56；无付费**
- 报告：`independent-review-task-174-b14-r1-r8-m1-readiness-2026-12-28.md`；O1–O8；不代签/不关闭/不发布/P0 不 waiver/L2；不预判 clean/v57。
### task-176（D429–D433）：B17 40/40 终稿 + P-462 独立复核——**B17 40/40（tests 2070；miscompile 144/144；39 探针目录/349 例；矩阵 129；clean 0/40；CI 32 success/5 in_progress）；P-462 独立复核 = FIXED（限定；不代签/不关 IR）：R34 修前 V1–V7 7/7 clang invalid IR；终稿 V1–V7 4 O 28/28；缺陷 V1/V4 修前→修后 20；`b17_r35` 1 passed；本地全跑 miscompile 144/144、l-mir 54 passed/0 failed；R35→终稿非测试 diff 空；未发现回归（已查范围）；未跑全量门/CI 4/4/borrow；不关 IR-83；M1 未达退出/GL-04c 未关/GL-11j 仍开；记录不一致：终稿 CI skip 列表错（R2/R4 无 run；R36/R39 in_progress）/R-12 sha 陈旧（D433 A663）/evidence commit R38；B18 1/40 不写、无双写；0 过度声明；B13/B14/B15 40/40；B16 6/40 停；B9 clean 36/40；GL-07 1/3；GL-05/06 0/2；Gate-L NOT_PASSED；1.0 未完成；D398 待用户；v56；无付费**
- 报告：`independent-review-task-176-b17-final-p462-2026-12-29.md`；O1–O8；不代签/不关闭/不发布/P0 不 waiver/L2；不预判 clean/v57。
### task-179（D440/D441）：B18 40/40 终稿 + 交接审计——**B18 40/40 `4e70c0ec`；tests 2109；miscompile 183/183；39 目录/351 例；矩阵 129/r237 批 166；clean 0/40（全量门未跑）；CI 终稿 26/9、03:3x 实查 28 success/7 in_progress/4 failure（R1–R4 Format failure 保留；R24/R27 att2 success；R33–R39 in_progress）→ CI 非全绿/不称 clean；limits 一致/非错编译（R20 usize trap、R26 hashmap_get panic、R37 E-RESOLVE-NOT-CALLABLE、R38 E-INFER-AMBIGUOUS；样本 45/45 rc0）；B18 test-only/无新 FN/P0/IR；B18 停手、B19 `b19-mainline` 0/40 启动、无双写、B19 不写/不审；B17 37/37 全绿（clean 0/40）、P-462 FIXED 限定 D434/IR-83 OPEN；M1 未达退出/GL-04c 未关/GL-11j 仍开；evidence commit R38 滞后；0 过度声明；B13/B14/B15 40/40；B16 6/40 停；B9 clean 36/40；GL-07 1/3；GL-05/06 0/2；Gate-L NOT_PASSED；1.0 未完成；D398 待用户；v56；无付费**
- 报告：`independent-review-task-179-b18-final-2026-12-29.md`；O1–O8；不代签/不关闭/不发布/P0 不 waiver/L2；不预判 clean/v57。
### task-182（D446/D447）：B19 40/40 终稿 + 交接审计——**B19 40/40 `910f778f`；tests 2148；miscompile 222/222；39 目录/351 例；矩阵 129/r276 批 205；clean 0/40（全量门未跑）；CI 终稿 29/8/2、05:3x 实查 33 success/6 in_progress（R7 att2 success/att1 保留；R30–R33 success；R34–R39 in_progress）→ CI 非全绿/不称 clean；limits 一致/非错编译（R23/R24/R27/R34/R35/R38；样本 54/54 rc0）；B19 test-only/无新 FN/P0/IR；B19 停手、B20 `b20-mainline` 0/40 启动、无双写、B20 不写/不审；B17 37/37 全绿（clean 0/40）、P-462 FIXED 限定 D434/IR-83 OPEN；B18 35 success/R1–R4 Format failure 保留（clean 0/40）；M1 未达退出/GL-04c 未关/GL-11j 仍开；evidence commit R39 滞后；0 过度声明；B13/B14/B15 40/40；B16 6/40 停；B9 clean 36/40；GL-07 1/3；GL-05/06 0/2；Gate-L NOT_PASSED；1.0 未完成；D398 待用户；v56；无付费**
- 报告：`independent-review-task-182-b19-final-2026-12-29.md`；O1–O8；不代签/不关闭/不发布/P0 不 waiver/L2；不预判 clean/v57。
### task-185（D452/D453）：B20 40/40 终稿 + 台账重建审计——**B20 40/40 `c933bed3`；tests 2187；miscompile 261/261；39 目录/351 例；矩阵 129/r315；clean 0/40；CI 终稿 29/1/9 → 08:2x 34 success/5 in_progress（R37 att1 DAP 旧 flake 保留/att2 in_progress；R4 att2 success）；台账重建=有条件通过：结构/映射/计数 40/40 完整无缺轮，但 R15–R19、R27–R29 共 8 轮 evidence OK 声明 vs committed evidence 不符（旧 R14/R26 值；中间快照缺失；原 ledger.json 从未入 git；R40 `76fa6e45` 一次性新增 391 行派生重建）→ 需标注/更正/重算；不影响终稿 2187/261/39/351/r315/final evidence 2191/6/2185/2187；limits 一致/非错编译（R16/R19/R25/R27/R31/R34；样本 54/54）；B20 停手、B21 `b21-mainline` 0/40 启动、无双写、B21 不写/不审；P-462 FIXED 限定 D434/IR-83 OPEN；M1 未达退出/GL-04c 未关/GL-11j 仍开；evidence commit R38 滞后；0 正向过度声明；B18/B19 收口；B17 37/37 绿；B13/B14/B15 40/40；B16 6/40 停；B9 clean 36/40；GL-07 1/3；GL-05/06 0/2；Gate-L NOT_PASSED；1.0 未完成；D398 待用户；v56；无付费**
- 报告：`independent-review-task-185-b20-final-ledger-rebuild-2026-12-29.md`；O1–O8（O1 高：台账 8 轮 evidence 不符）；不代签/不关闭/不发布/P0 不 waiver/L2；不预判 clean/v57。
