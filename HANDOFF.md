# HANDOFF — 当前状态 / 下一步 / 待用户决定（2026-12-27 10:2x；D293）

> 当前值只认 `status/manifest.json` + 本文件；历史在 19/台账/`docs/l9.5`/git。瘦身前副本：`C:\Users\20823\Desktop\Man大文件\token-slim-2026-12-27\`。

## 当前状态
- **✅ R36 收口（P36b 波末；未 clean）**：全量门 `scripts\check.cmd`（R35 树 `d07cb22b`；16:01:20–16:13:58 = **758s**）`TOTAL: fail=0 warn=1 info=5 -> PASS`；evidence OK（129/1901/6/1895/1897）；diagnostics PASS（102 codes）；R36 push CI run `52078613675` failure（4 jobs 0 steps；账单 annotation）；**P36b 不 clean（CI D321 + FN-2 OPEN + R35/R36 verify 待）**；矩阵 R36 版 99 行（`CLOSED 76 / FN-DIFF 3 / FIXED 2 / FN-OPEN 2 / ...`；A34/A35=FN-2 OPEN；A36–A38=保持允）；探针 N1–N6；**FN-2 必修 R37（P36c 首轮；D332/D333）**；R36 无代码改动；IR-83 OPEN。
- **D333（矩阵 2D `bcd84427`）**：R35 A29 修复独立复核零回归；**FN-2 运行时别名确认**；**R36 波末全量门在 R35 树运行（16:01:20 起，不含 FN-2 修）→ P36b 不 clean**；**R36 收口（波末；未 clean；门 758s PASS/CI run 52078613675 failure/FN-2 OPEN；矩阵 99 行）**；**FN-2 必修移至 P36c 首轮 R37**；修好+CI 4/4 前 B9/P36b/P36c 不 clean；R32/P36a 仍阻塞；CI 账单；IR-83 OPEN。
- **🚨 D332 新确认 FN-2 + 真实运行时别名（IR-83 同族；P0 级；必修）**：FnOnce 闭包可重复调用/可复制（`let g=f`）→ 同一 `&mut` 聚合被重复移出→两独占别名；R35 构建 `--run` 实测 `a0=33 a1=33 b1=99`（vv[0]/vv[1] 同指一 `&mut Pair`）；Rust E0382；预存 R24–R35；非 R35 回归；**同族 IR-83，不新开 IR/P0 族；IR-83 OPEN；P0 不 waiver；必修（优先 R36，否则 P36c）**；修好+CI 前 R35/R36/P36b 不 clean；R34 起“FN=0”更正为 FN=2 族（D325 已修，FnOnce 未修）；R35 收口未 clean；R36 波末门运行中；CI 账单；R32/P36a 阻塞。
- **✅ D325 同族 FN 修复（R35；IR-83 同族；必修；非新 P0/新 IR）**：闭包体按值移入 env 的字段（`|| take_wn(sa.w.inner)`/`|| take_w2(sa.w)`）→ 闭包最后使用后外层再用被允（G1/G2；R29–R34 预存；Rust E0382）；**R35 修**：`closure_capture_moves` + `env_cap_moves` 并入 state（diag + CFG `transfer_fields`）；G1/G2 拒「已移动字段」；G3/G5/G6/H9 拒（闭包捕获）；G4/H1/H2/H3/H5 允；回归 `closure_field_move_then_use_r35`（5 允+6 拒）；**H7/H8 重初始化 = FN-DIFF（rustc E0499 保守；运行时安全；非 P0；D329 先例接受文档化；矩阵 A32）**；borrow 165；测试 1897；**待 verify 独立复核**；R35 未 clean（P36b 波内）；IR-83 OPEN。
- **D330（矩阵 2C `32cf8fa2`）**：R34 FN 修复独立复核 **16/16、零回归**，R34 起 FN=0（待 P36b verify）；**C12 循环/while 重初始化、多 cap 移出更正为“对齐、非 FP”并移出冻结清单**（2B 误列/探针基数错误）；冻结 FP 剩余 A13/A14/A15/A16/D10/A17/A18/B6/B7/B13/B14+剩余复杂重初始化；C23/C23b 为 Rust 保守差异（非 Man FN/P0，接受不修）；**R35 收口（D325 同族 A29 修复；H7/H8 保守差异；borrow 165/测试 1897）**；R35 未 clean；CI 账单；IR-83 OPEN。
- **D329（R34 FN 修复 + C23 判定）**：D325 FN 已修并经 verify `b365ac13` 独立确认（R32 10/10 复现 allow；R34 WIP 10/10 转拒；4 允+5 拒；Rust 20=16+4）；**R34 收口 34/40、未 clean**（P36b 波次门/CI 待 R36；CI 账单）；**C23（循环内字段重借用；Rust E0499 保守/Man 允/运行时安全/非 P0）判为 Rust 保守差异，非 Man FN/P0，接受文档化、不修**；R35 WIP；P36a 仍待 R32 CI；IR-83 OPEN。
- **✅ D325 FN 已修（R34；IR-83 同族；必修；非新 P0 族/新 IR）**：闭包体元素来源（`|| take_w2(sa.arr[0])`/`|| take_wn(sa.arr[0].inner)` 等；R24–R32 预存；非 R31/R32 回归）由 `check.rs` `closure_body = f.name.starts_with("__closure")` + `facts.is_empty()` 早退加 `&& !closure_body` 修复 → R21 ① 生效；F1–F8 全拒（`cap.arr[…]`/`cap.arr[…].inner`）；F9/F10 返回元素拒（E-BORROW-ESCAPE 先触发）；F11/F12 允；回归 `closure_body_element_source_rejected_r34`（2 允+8 拒）；**待 verify 独立复核；修好+CI 前不 clean/P36b 不收口**；**C23 新 FN-DIFF（循环内字段重借用；Rust E0499 保守；Man 允；运行时安全；非 P0）待 Lead 决定**。
- **D326/D327（用户编辑器决定 + 矩阵 2B）**：编辑器首期只做**嵌入式/驱动/库**（+项目中心），**ISO/应用暂缓**（设计保留、不删除、不标可选）；**语言 Gate-L 全量不变；现在不写编辑器**；函数定位条草案 `docs/l9.5/editor-scope-and-function-locator-bar-2026-12-27.md`（未实现/未冻结；**D331+D334 定稿**：高度按行数 min/max；顺序扫描 a,c,b；只做行背景不高亮代码；右键固定/窗口化、只读上下滚、失焦不消失、始终置顶、实时刷新、右键他块先关旧再开新；左键居中只滚+行背景；普通悬停 0.5s；3 小项待确认）。矩阵 2B `434974e9`：FN §9.1（闭包体元素来源）必修 R34–R36；C12 等 FP 冻结；R34 WIP 已改 check.rs；修好+CI 前不 clean；IR-83 OPEN。
- **✅ D325 FN 已修（R34；IR-83 同族；必修；非新 P0 族/新 IR）**：闭包体内“元素来源”按值复制/移出曾被允（Man 允/Rust E0507/E0508；R24–R32 预存；非 R31/R32 回归）；**R34 修**：`check.rs` `closure_body` 早退绕过（R21 ① 元素来源拒）；F1–F8 全拒；F9/F10 返回元素拒（E-BORROW-ESCAPE 先触发）；F11/F12 允；回归 `closure_body_element_source_rejected_r34`（2 允+8 拒）；**待 verify 独立复核**；修好+CI 前不 clean/P36b 不收口；IR-83 OPEN；不新开/不关闭；冻结 FP 不含 FN；P0 不 waiver；**C23 新 FN-DIFF（循环内字段重借用；Rust E0499 保守；Man 允；运行时安全；非 P0）待 Lead 决定**。
- **用户“继续”（D324）**：未选 CI A/B/C；CI 账单仍阻塞（`1f14a9ef` run `52075560023` 仍 failure；最后成功 R31）；按 **P36b R33–R36 离线推进**（R34 WIP；门/CI/verify 待 CI 恢复）；**R32 未 clean/P36a 待 CI**；R33 未 clean；不跳 CI/不 waiver/不伪造；CI 方案仍可随时选 A/B/C（B 需明确授权）。
- **D323**：矩阵 2A `6f867300`（H33：HashMap 第一刀仅 `i64,i64`；聚合值 E-UNSUPPORTED→B18/B19 N/A，非 FN/非已验证）；**R33 收口 33/40（无代码；未 clean；P36b 波次门/CI 待 R36）**；**R34 WIP**；R32 未 clean（CI 账单）；P36a 阻塞；verify R32 报告已现待核；CI 方案 A/B/C 仍待用户决定。
- **D322 进展**：Rust 差分矩阵 `8b4d800a` 已交并验收（FN 截至 R32 无已确认；必修/未验证清单 + 冻结 FP 清单已定）；**R31 clean**（D322；verify `50571964`）；**R32 未 clean（CI 账单）**；P36a 阻塞；**R33 已收口（P36 差分矩阵+H33 HashMap N/A；无代码）**；R34 WIP（P36b）；用户 CI 决定（A 修账单/B 临时公开/C 替代）待。
- **⚠️ CI 账单阻塞（D321）**：GitHub Actions 自 `f17cad11` 起全部 job 未启动——`recent account payments have failed or your spending limit needs to be increased`（`e22917c6` run `52073235904` 等）；**非 R32 代码/D306 磁盘**；R31 CI `52069690900` 之前已绿；**R32 未 clean；P36a 阻塞；R33 未起**；independent 继续 Rust 差分矩阵。**需用户决定**：① 修 GitHub 账单/提高 Actions spending limit（推荐，保持私有）；② 临时公开 `Man-code`（公开仓 Actions 免费；隐私权衡）；③ 替代 CI；不跳 CI/不 waiver。
- **P36 加速波次（D320，用户批准）**：`docs/l9.5/p36-accelerated-waves-fast-order-2026-12-27.md`——**P36a=R31–R32**（完成既有收口）；**P36b=R33–R36**（4轮合1波；先交 Rust 差分矩阵；FN/P0/未验证必修+高价值 FP；接受 FP 冻结；一次门/CI/复核/verify）；**P36c/final=R37–R40**（最终门/CI/verify/P36 终稿/B9 40/40）；每波全量门/CI/verify 保留；接受 FP 文档化→R41+/post-Gate-L；IR-83 OPEN；不重写；**全项目顺序：B9 → Gate-L 其他关键块（GL-11 其余/GL-04/GL-08/09/10；并行 GL-01/05/06/07/COMMON-01）→ Gate-L → Gate-E → Gate-S**；下游不提前；P0 不 waiver/L2。
- **命名决定（D310）**：终端应用 **`ManTerm`**（`manterm`；可选短别名 `mterm`；中文“Man 终端”）；Shell **`ManShell`**（`mansh`）；**`CLI` 仅通用术语**（Command-Line Interface），不作产品/可执行名；**未实现/未冻结**（Pure/Gate-S、编辑器 Gate-E 未过，不写实现）；不新增 Gate/不改 1.0/BOMB。
- **CI 清盘修复已验证（D308）**：`2f97fb82` 清盘后 CI run `52055687562`（`41b8d0ff`）**success 4/4**（linux-full 绿；对照 `b8b8ea4f` 未清盘仍失败）；保持全部私有；**R30 clean（D316；P35 终稿 `e5dcab73` 验收 D317）；R31 已回填（CI 4/4；待 P36a/verify）；R32 已回填（门 PASS；CI 基础设施阻塞）；R33 WIP（P36b 先交矩阵）**；CI API 需认证。
- **GitHub 可见性（D302）**：`H-ATK` 13 仓中 **11 个非 fork 已转私有**（Man-code/editor/Pure/驱动/UI/dsh-memory-store）；`dsh-usage` 按用户要求保持公开；**fork `awesome-dsh-plugin` 仍公开**（GitHub 422“Public forks can't be made private”）；fork `awesome-dsh-plugin` 按用户决定保留公开（D303）；无 Pages、无删除；Gitee 镜像不变。
- **B9 36/40**：R1–R36 已收口（R21–R30 clean（D301/D307/D313/D316；P35 终稿 `e5dcab73` 验收 D317；verify 10/10）；R25–R30 见台账；R31 `4bd0e45c`/回填 `5e65507f`（**clean D322；verify `50571964`**）；R32 `e22917c6`/回填 `16d47e11`（门 853.4s/1894 PASS；**CI 账单阻塞 D321 未 clean**）；R33 `bf79a639`/回填 `2750cf3c`（矩阵+H33 HashMap N/A；无代码）；R34 `5319ccc9`/回填 `9ef46b62`（D325 A26 修复；borrow 164/测试 1896）；R35 `d07cb22b`/回填 `7e347e36`（D325 同族 A29 修复；H7/H8 保守差异；borrow 165/测试 1897）；**R36 已收口** `7c731280`（P36b 波末门 758s PASS/CI 阻塞/FN-2 登记；矩阵 99 行；不 clean）；P36a 阻塞（R32 CI）；**P36b 不 clean**（CI + FN-2 + verify 待）；P36c=R37–R40（R37 FN-2 必修；最后 4 轮））。
- **P35=B9 R21–R30 完成/clean 10/10**（D316/D317；verify 10/10；**P35 终稿 `e5dcab73` 验收**）；**P36=B9 R31–R40（D320 三波；R31 clean D322（verify `50571964`）；R32 待 CI（D321）；R33 矩阵/HashMap N/A；P36b=R33–R36 进行中；P36c=R37–R40；tasks 110–112）**。
- **IR-83 [P0] OPEN**（v56 不变：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）；R24 收口 C + CFG 路径敏感；**R25 已修 R21 4 FP + 容器 API 裸局部移动 + P35d a/b/c 字段路径 CFG 敏感**；**R26 已修 P35e A–E 容器字段/元素来源 + R21 ① 实参/聚合字段部分移动**（R26 clean D301）；**R27 已修 `vec_get` 值聚合元素复制出（E0507）+ Format/Print 字段读取（E0382）**（R27 clean D307；verify `da260a35`）；**R28 已修 `vec_extend` 聚合切片复制出（E0507/E0508）+ 闭包 env 字段读取边界**（门 929.2s/1890；CI 4/4；待复核/verify）；**R29 已修 `vec_get` 值聚合共享标量读链（P35g FP）**（clean D313；verify R28–R29 `16839a90`）；**R30 已修 `vec_get` 只读链 Index 读（R29 §4 FP）**（clean D316；verify R30 `ba776101`）；**R31 已修闭包 env 精确捕获（Rust 2021 不相交捕获）**（门 954.0s/1893；CI 4/4）；**R32 已修闭包捕获后使用按路径重叠判定（捕获后移出不相交字段允——D318 FP）**（门 853.4s/1894 PASS；**CI 基础设施阻塞** 4 job 瞬失败无步骤；待核）；残留→R33+（P36b 先交 Rust 差分矩阵）：共享读同字段/嵌套闭包/FnMut/间接 env（接受并冻结）、`return t.0`/`return w`（v1 无生命周期 GAP）、Vec-of-agg/`HashMapGet`、复杂重初始化；不新开 IR、不关闭。
- **Gate-L NOT_PASSED**（GL-11 未完成；GL-04a 部分/GL-04b–f 未做；GL-08 仅 G8-0/G8-3；GL-09/GL-10 未过；GL-05/06/07、GL-01、COMMON-01 未完成；spec_gaps 31/3）；Gate-E `BLOCKED_BY_GATE_L`；Gate-S `BLOCKED_BY_GATE_E`；**1.0 未完成**；无发布。
- **P34** 终稿 `c2c632e2`；verify R11–R20 10/10（354 checks）；P33+P34 10/10 归档；verify R24 完成。
- **Gitee 镜像**：`CopperCoin/man-lang`（显示名 `Man语言`；私有；默认 main；SHA-1 转换；HEAD `33ee2db7`；2765 commits；快照本地 `7e682e8f`；仅 main；无 tag/Release/candidate/WIP；origin GitHub 不变；镜像目录 `Man大文件\gitee-sha1-mirror`；后续同步需重跑转换）。**Gitee PAT 已撤销/删除**（仅建仓用；未落盘；后续仅 SSH）；**`dsh-usage` 公开镜像已完成**：`https://gitee.com/CopperCoin/dsh-usage`（公开；main `ebb28a0`+6 tags+**6 releases/11 assets**；HTTPS 200；11/11 附件校验匹配；**临时 PAT 已由用户撤销/删除**；origin GitHub 不变；D297/D298/D299）。

## 活跃线 / 任务
- **mainline**：R36 已收口（P36b 波末门 758s PASS/CI 阻塞/FN-2 登记；`7c731280`；未 clean）→ **R37 WIP（P36c 首轮；FN-2 必修）**；新加速规则：门前定向预检（`real_bench`/`sort_heap`、`borrow_soundness`、l-borrow/l-mir/l-hir、clippy）+ 定向通过后先 push 使 CI 与全量门并行；两者都成功才算 clean；每轮全量门/CI/回填/L2 不变；同族 IR-83 残留/FP 直接入 IR-83/台账并带下一轮（不关 IR）；新 P0 族/新 IR 报 Lead。
- **independent task-106（P35）**：R21–R24 已核；**R25–R26 批次**；P0/新 FP 即时报；同族 IR-83 可直记；不碰 WIP/锁/门；不自行关 IR。
- **verify task-107（P35）**：R24 已核；**R25 待**；批次每 2 轮；独立探针/Rust/回归/borrow/R-12；不代签。
- **docs task-108**：**完成/验收** `3c170f08`（3 文件 docs-only；R21–R26/P35a–P35f/verify R21–R26；残余 0；不含 R27+；教程/HTML/Gitee/GitHub 不在本批）；**task-109 建**（R27–R30 批次；等 verify/clean；减小批次）。
- **repair**：待命；GAP-35 OPEN；task-62 待窗口。
- task-105 完成（`4338af84`）；task-99/100 完成；P35 task-106/107；docs task-108 pending。

## 下一步
1. 待 CI 账单恢复（用户/Lead 决策）→ 重跑 R32 CI → P36a（R31–R32）收口 → P36b 波末（R36）全量门/CI/复核/verify → R37–R40（P36c）→ P36 终稿；R35 D325 同族 A29 修复待 verify。
2. R28 观察重点：`return t.0`/`return w`（v1 无生命周期 GAP）、未覆盖 Rvalue 变体、`VecExtend`/Vec-of-agg/`HashMapGet`、复杂重初始化、闭包 env 字段捕获；新 P0 族才登记。
3. docs task-108 按 R21–R25 批次（等 R25 clean/verify R25；减少文件数）。
4. Gitee 镜像更新：在下一批次后重跑 SHA-256→SHA-1 转换（含 D290–D293）；当前快照 `7e682e8f`。
5. 新节奏（D293）：D 记录每 2–3 轮/批一条（≤10 行）；AGENTS/HANDOFF 每 5 轮/里程碑；manifest 仅当前字段；Lead 事件驱动（约 15 分钟/消息）；Agent 报告 ≤12 行；docs 每 5–10 轮、减小批次。

## 待用户决定（未明确同意前不做）
- Gitee 后续同步节奏/是否公开。
- C+4/C+5/下一候选、正式发布、编辑器提前、白帽启动、Pure 范围调整、任何 waiver/范围变更。
- 无用户明确同意：不发布/不 waiver/不改 1.0/BOMB 全清单。

## 红线 / 口径
- P0 不 waiver；L2；全量门/CI/独立复核/verify 不可省；不删证据；不宣称 Gate-L/1.0 完成；发布冻结 D121–D125；C+4 冻结/C+5=A；GAP-35 OPEN。
- 当前 B9 收口 36/40（R21–R30 clean；R31 clean；R32 待 CI；R33 矩阵/N/A；R34 A26；R35 A29；R36 波末门 758s PASS/CI 阻塞/FN-2 登记）；**CI 账单阻塞（D321；最后成功 R31）——待用户/Lead 决策**；R37 WIP（P36c 首轮；FN-2 必修；最后 4 轮）；Goal active/armed。
