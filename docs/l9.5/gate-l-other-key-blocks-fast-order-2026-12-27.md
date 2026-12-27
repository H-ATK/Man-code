# Gate-L 其他关键块——最快顺序与分工（D355；2026-12-27；用户选 C）

> 用户 2026-12-27 选 C：“继续按最快顺序转 Gate-L 其他关键块”。B9 已 40/40 收口；B10 主线 40 轮进行中（B10-R1 `d1ba3023`；B10 1/40；**B10 非 B9**）；Man-code 长期公开（D353）；CI 已恢复；**Gate-L NOT_PASSED；1.0 未完成；不发布；P0 不 waiver；L2；不预判 v57**。

## 1. 当前状态（先对齐）
- **B9**：40/40 收口；**clean 36/40**（R1–R32、R37–R40）；**R33–R36 不 clean**；**P36a clean、P36b 不 clean、P36c clean、P36 not clean**（independent `fded4637` + verify `cfebe195`；P36b：R36 树 FN-2 OPEN，R37 修复不追溯）；R32/R36/R40 CI 4/4 success；**B9 clean 40/40 不成立（不追溯改 P36b）**。
- **IR-83 [P0]**：FN-OPEN 0；A26/A29 R34/R35、A34/A35/A39 R37、A43 R38、A45/A46 R39 已修+verify；A40 族 B10-R1 修（非 B9）；A47 FP；C23/C23b/A32 FN-DIFF；GAP-03 残；**Lead 决定：IR-83 保持 OPEN**（技术前提满足但 B9 clean 36/40、P36b 不 clean、Gate-L 未过；关闭留到 Gate-L/GAP-03 收口阶段，须列明残留；不 waiver、不写成已验证、不自行关；不预判 v57）。v56 保持（83/OPEN 8；P0 4：IR-01/02/03/83）。
- **B10**：1/40；R1=A40 族 FIXED（FnOnce 闭包消费路径敏感计数；A47 仍 FP；borrow 169/测试 1901/矩阵 110 行）；**B10 非 B9、不入 B9 clean**；主线另一 AI 正在跑。
- **Gate-L 现状**（以 `规划清单/Man三环Gate清单.md` + `status/manifest.json` 为准）：**NOT_PASSED**——GL-04a 部分/GL-04b–f 未做；GL-08 仅 G8-0/G8-3；GL-09 未过；GL-10 未过；GL-11 a–k 未完成；GL-05/06/07、GL-01、COMMON-01 未完成；spec_gaps 31/3；P0 GAP-03/07/25 未关闭；GAP-28–31（P1 必过）待做。
- **CI/仓库**：Man-code 公开（D353，不转私有）；公开标准 runner 免费；CI 绿（R32/R36/R40；B10 新 CI 进行中）；Gitee 私有不变；无 Release/tag。

## 2. 最快顺序（依赖优先，不写工期）
1. **P0 与语言核心（最高优先）**：GAP-03/07/25 收口 + **GL-04c（23 章并发）→ GL-04d（Cap 撤销/UserPtr）→ GL-04a/b/e/f → GL-08（24 章 host std）**。
2. **GL-11（当前 1.0，D88）**：GL-11a 编译期/静态/位域/const 泛型（GAP-28）→ GL-11b NLL（GAP-29）→ GL-11c 系统服务 std/async（GAP-30）→ GL-11d 真机/性能/独立验证（GAP-31）→ GL-11e 调试/测试/工具链；并收 GL-11f/g/h/i/j/k 与 GL-04a..f/GL-08/09/10。
3. **并行交付/证据**：GL-05 参考手册 + GL-06 dogfood + GL-07 契约生成/单一源；GL-01 安装/CI/Linux；COMMON-01 开源门；GL-09 稳定性/GL-10 稳定性/GL-11d 真实硬件/性能独立验证。
4. **Gate-L 验收** → Gate-E（编辑器/UI）→ Gate-S；下游不提前；Gate-L 未过不写编辑器/UI/驱动/Pure 实现。

## 3. 分工（Lead 统一调度；不抢写）
| 角色 | 范围 | 任务/交付 |
|---|---|---|
| **主线/B10**（另一 AI；core writer） | GL-04c/04d/04a/b/e/f、GL-08、GL-11a–k、GAP-03/07/25、GAP-28–31 的可验证增量；B10 R2+ | **建议 B10 R2+ 优先 P0/GAP-03/07/25 + GL-04c/04d + GL-11 关键缺口**（按独立审计/清单调整）；每轮门/CI/回填；B10 40 轮；B10 非 B9；不混入 B9 clean；B10-R1 A40 已修；A47 FP 后续 |
| **independent-review** | 只读审计；`independent-review-*` | **task-114**：Gate-L 其他关键块 readiness/evidence matrix（GL-04/08/09/10/11/05/06/07/GL-01/COMMON-01/GAP）；B10-R1 独立复核；指出最优先下一批；不实现/不代签/不关 IR |
| **verify-release** | GL-09/10/11d + GL-01/CI/Linux + B10 CI 跟踪；verify-* | **task-115**：GL-09/10/11d 证据/缺口矩阵；可执行项先做；不可做如实 ENV_BLOCKED/需用户；公开 CI/安装/干净 VM/真实硬件；B10 CI 跟踪 |
| **docs-delivery** | GL-05/06/07 + 手册/交付；docs 范围 | **task-113**：先修正 B9 clean 36/40/P36b/P36a/P36c/P36 不 clean + B10 1/40 + D355；**task-116**（task-113 后）：GL-05/06/07 下一批；教程冻结；不写 R41+ 结果 |
| **repair** | 安装/更新（GAP-35/D180）；task-62 | 继续 GAP-35/安装器；GL-01 安装证据配合 verify；不碰核心/WIP |
| **Lead** | 计划/评审/验收/状态/文档索引 | 本计划；clean/IR 裁定；B10/Gate-L 协调；验收；不写 Man 代码；不发布/P0 不 waiver/L2 |

## 4. 下一批（立即）
1. `task-113` docs：B9 clean 36/40 修正（P36b 不 clean/P36a/P36c clean/P36 not clean；B9 40/40 收口）；B10 1/40；≤3 文件。
2. `task-114` independent：Gate-L 其他关键块 readiness/evidence matrix + B10-R1 复核；给出最优先下一批（P0/GL-04/GL-11 vs GL-09/10 证据）。
3. `task-115` verify：GL-09/GL-10/GL-11d 证据/缺口 + GL-01/CI/Linux + B10 CI；可执行先做，ENV_BLOCKED 如实。
4. `task-116` docs（task-113 后）：GL-05/06/07 下一批。
5. **B10 R2+**（主线）：按 Lead 计划优先 **P0/GAP-03/07/25 + GL-04c/04d**；独立/verify 按批；CI 每轮；B10 非 B9。
6. 每 2–3 轮/批次：D 记录；AGENTS/HANDOFF/manifest 当前字段；docs 小批；不预判 v57。
7. **IR-83 关闭**：留到 Gate-L/GAP-03 收口阶段；须有 scope/caveats/独立+verify 证据；不 waiver、不写成已验证；P0 不 waiver。
8. **Gate-L 验收**：全部 GL 项证据齐 + P0 关闭/合法处置 + 独立/verify + 门/CI/证据；未齐不得宣称通过；不发布；1.0 未完成。

## 5. 红线（不变）
- P0 不 waiver；L2；独立复核/verify 不可省；不把 GAP/FP 写成已验证；不宣称 Gate-L/1.0 完成；不发布/无 Release/tag；`release.yml` 保持 disabled；C+4 冻结/C+5=A/GAP-35 OPEN；B10 非 B9；B9 clean 36/40 不改为 40/40；不删失败记录；不改其他仓库可见性；Gitee 不变。
