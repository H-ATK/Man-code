# 独立评审 D353 clean 判定复核：CI 恢复后的 **P36a / P36b / P36c / P36 / B9** 与 **IR-83 关闭时机**（2026-12-27；D320–D354）

> 角色：独立评审 AI `independent-review`（L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：**D353/D354**——用户决定 Man-code 保持公开（B 临时→长期）；CI 恢复：R32 `e22917c6` run `52073235904` att3 **success 4/4**、R36 `7c731280` run `52080147547` att2 **success 4/4**、R40 `545d8bff` run `52083678580` att2 **success 4/4**；R32/R36/R40 门均 PASS；R37–R40 verify 齐。**B10-R1**（`d1ba3023`/回填 `72248415`；D350/D354）：A40 族 FIXED（FnOnce 闭包消费路径敏感计数）；A47 仍 FP；B10 1/40；borrow 169/测试 1901/矩阵 110 行；**B10 非 B9、不混入 B9 clean**（B9 clean 仍按 R1–R40 判）。Lead 要求：独立复核 clean 判定并明确裁定 ①P36a ②P36b（FN-2 在 R36 OPEN、R37 才修）③P36c ④P36/B9 clean 40/40 是否成立 ⑤IR-83 关闭时机 ⑥无新 P0/IR；不预判 v57；不发布。
> **独立复核结论（先给答案）**：
> - **① P36a（R31–R32）= CLEAN（2/2）**：R31 clean（D322；verify `50571964`）；R32 门 853.4s/1894 PASS + CI `52073235904` att3 4/4 + verify 技术核 `fcb84d8b`（23 探针 46/46；无新 FN；D318 FP 修复；2 保守 FP 冻结；回归 0 diff）+ 回填 `16d47e11`（docs-only）→ **R32 clean**。
> - **② P36b（R33–R36）= 不 CLEAN（仍不 clean）**：R36 门 758s PASS（R35 树）、CI `7c731280` run `52080147547` att2 4/4、verify R35/R36 `498e5196` 均绿，但 **FN-2 在 R36 仍 OPEN**（R35 树；FnOnce 重复调用/复制→真实运行时别名；R35 `--run` `a0=33 a1=33 b1=99`；D332/D333）；**R36 无代码、树=R35；FN-2 在 R37 才修（属 P36c）**。D320“FN/P0 必修；修好+CI 前不 clean”→ **R36 CI 转绿不消除 R36 树中的 FN-2 缺陷**；P36b 收口条件③（无新 FN/P0/未验证必修）未满足 → **P36b 不 clean；R33–R36 未 clean**。（R37 修复不追溯改写 P36b 收口时点的 clean 状态。）
> - **③ P36c（R37–R40）= CLEAN（4/4）**：R37 FN-2（A34/A35/A39）→ R38 A43 嵌套 → R39 FnA/FnB（A45/A46）；**FN-OPEN 0**（verify R37 `014574e8`、R38/R39 `27c82fc2`、R40 `d2f5814e` + 独立探针）；**R40 门 765s PASS**（`16:47:44–17:00:29`；R39 树 `da7e29f5`；evidence 129/1904/6/1898/1900；QEMU 8/8；TOTAL 34；contract-all warn=2）；**R40 CI `545d8bff` run `52083678580` att2 4/4**；R40 回填 `51cf74d2`/`5ab25f26`（docs-only；其 run `52085193216`/`52085217237` 仍账单失败，**不影响代码树**）；R37–R39 单轮 CI 仍为账单失败（D321）→ 依 D320 波次制以**波末 R40 head CI 4/4** 覆盖 R39 树；无新 FN/P0/未验证必修（冻结 FP/GAP 见 §4）→ **P36c clean**。
> - **④ P36 / B9**：**P36 不 clean**（P36a clean + P36b 不 clean + P36c clean = **6/10 clean**：R31–R32、R37–R40；R33–R36 不 clean）。**B9 40/40 轮次收口成立；clean 36/40（R1–R31 + R32 + R37–R40）；clean 40/40 不成立**（R33–R36 4 轮未 clean，因 R36 树 FN-2 OPEN；R37 修复归 P36c）。**B9 clean 更新：31/40 → 36/40**；B8 归档 29/40；B7 归档 29/40 不变。
> - **⑤ IR-83 [P0]**：**FN-OPEN 0**（IR-83 同族全部已知 FN：A26 R34、A29 R35、A34/A35/A39 R37、A43 R38、A45/A46 R39；均经独立/verify 核）；B9/P36 时点冻结 FP（A40 族后由 B10-R1 修复；A47 仍 FP）与 FN-DIFF/GAP/未验证（非 waiver、不写成已验证）；**P0 不 waiver**。**独立意见：FN 证据上已满足关闭条件**（P36a/P36c clean、FN-OPEN 0、无新 P0/IR、冻结清单明确）；**关闭时机与决定权在 Lead/verify**（须记录 P36b 不 clean/B9 36/40 clean 事实与冻结清单；若政策要求“clean 40/40 才关”，则不满足、暂不关）；**独立评审不自行关闭、不代签**。
> - **⑥** 无新 P0 族/新 IR；不预判 v57；不发布；P0 不 waiver；L2；v56 保持；Gate-L NOT PASSED；1.0 未完成。

## 1. CI / 门 / verify 独立核验证据（D353/D354）

- **仓库可见性**：GitHub API 实查 `H-ATK/Man-code`：`private=false`、`visibility=public`（D353 用户决定长期公开）；其他仓库/Gitee 不变（D353）；CI 运行/Job 经 API 只读查询（未打印令牌）。
- **CI runs（API 实查）**：
  - R31 `4bd0e45c` run `52069690900` attempt1 **success 4/4**（pre-billing；D322 clean）。
  - R32 `e22917c6` run `52073235904` **attempt3 success 4/4**（windows/ubuntu/ubuntu-24.04-arm/linux-full 全 success；17:24）。
  - R36 `7c731280` run `52080147547` **attempt2 success 4/4**（17:26）。
  - R40 `545d8bff` run `52083678580` **attempt2 success 4/4**（17:27）。
  - R40 回填 `51cf74d2` run `52085193216`、`5ab25f26` run `52085217237`：failure（账单；docs-only）。
  - R37–R39 单轮 CI（`1fa3347d`/`701adcfa`/`da7e29f5`）为 D321 账单失败（未单独转绿）；依 D320 波次制，P36c 以波末 R40 head CI（覆盖 R39 树）为准。
  - 失败记录保留：R32 att1/att2、R36 att1、R40 att1 与 R37–R39、R40 回填 runs 均账单失败；**不删除/不伪造**。
- **全量门**：R32 门 853.4s/1894 PASS（16:10 段；R32 报告）；R36 波末门 758s PASS（R35 树，`7c731280` 树=R35）；R40 final 门 **765s PASS**（`16:47:44–17:00:29`；R39 树 `da7e29f5`；`TOTAL fail=0 warn=2 info=5`；evidence OK 129/1904/6/1898/1900；QEMU 8/8；TOTAL 34；borrow 168/168；诊断码 102；R-12 11/11；clippy；`real_bench`/`sort_heap`）。均与主线路/verify 记录一致（我未重跑全量门；复用门日志/报告 + 独立探针）。
- **verify**：R31 `50571964`；R32 技术核 `fcb84d8b`（未 clean 时点；23 探针 46/46；Rust 23=7+16；D318 FP 修复 3；合法 11；保持拒 7；2 保守 FP 冻结；回归 0 diff）；R34 FN `b365ac13`/`344e6b95`；R35/R36 `498e5196`（R35 40/40；FN-2 复现；R36 门/CI 记录）；R37 `014574e8`（28/28；FN-2 修复；旧别名关闭；合法 6/6）；R38/R39 `27c82fc2`（A43 5/5；FnA/FnB 残留复现与 R39 修复 5/5；16/16；回归 0 diff 2134 runs；A47 FP）；R40 final `d2f5814e`（R40 门/CI/终稿核对；FN-OPEN 0；P36c 不 clean 时点记录）。
- **独立评审证据链**：P36 矩阵 `8b4d800a`；2A `6f867300`；2B `434974e9`；2C `32cf8fa2`；2D `bcd84427`（FN-2 发现）；2E `907f0b9e`；2F `814ea1de`（FnA/FnB 发现）；2G `c5209e3d`（R39 复核）；P36b 复核 `dd83f02f`；P36 终稿 `9b03b5a3`；本报告。独立探针/运行：`%TEMP%\ir-p36b-r35rt`（FN-2 `--run` a0=33 a1=33 b1=99）；`ir-p36c-r38fn*`（FnA/FnB）；`ir-p36c-r39*`（R39 边界）；R34/R35/R37/R38/R39 构建与 Rust 对照。

## 2. clean 判定逐项（①–④）

### ① P36a = R31–R32：**CLEAN（2/2）**
- R31：clean D322；verify `50571964`；门 954.0s/1893；CI `52069690900` 4/4；回填 `5e65507f`。
- R32：门 853.4s/1894 PASS；**CI `52073235904` att3 4/4**（`e22917c6`）；verify 技术核 `fcb84d8b`（无新 FN；D318 FP 修复；保守 FP 2 例冻结）；回填 `16d47e11`（docs-only）；R32 未发现新 FN；FN-2 为后续（R35）发现的 R24–R35 预存缺陷（R32 收口时点未知），按 clean 时点原则不追溯改写已收口轮次（与 R24–R31 先例一致；FN-2 由 R37 修复并 verify）→ **P36a clean**。

### ② P36b = R33–R36：**不 CLEAN（仍不 clean）**
- **有利证据**：R36 头 `7c731280` CI `52080147547` att2 4/4；R36 波末门 758s PASS（R35 树）；R33 无代码（矩阵/HashMap N/A）；R34 A26（16/16）；R35 A29（40/40）；R35/R36 verify `498e5196`；回填 `2cf26403`。
- **决定性反证**：**FN-2 在 R36 仍 OPEN**——R36 无代码、树=R35；R35 构建 `--run` `rt_dc_push`/`rt_dc_copy` 输出 **`a0=33 a1=33 b1=99`**（两份 W2 共享同一 `&mut Pair`；真实运行时别名）；Rust E0382；D332 确认、D344 复核；**FN-2 在 R37 `1fa3347d` 才修**（属 P36c），R37 独立 verify `014574e8` 28/28 关闭旧别名。
- **裁定**：D320 明确“FN/P0/未验证必修；修好+CI 前不 clean”；P36b 收口条件③（独立复核/verify 无新 FN/P0/未验证必修）在 R36 时点不满足；**CI 转绿只满足条件②，不消除 R36 树中 FN-2 缺陷**；R37 修复不能追溯把 P36b 改为 clean（否则等于用 P36c 代码为 P36b 背书）→ **P36b 不 clean；R33–R36 未 clean**。这是对 Lead ②问的明确裁定。

### ③ P36c = R37–R40：**CLEAN（4/4）**
- R37 FN-2（A34/A35/A39 + 4 线性化缺口）→ R38 A43（K1/K2/K5/K8/K10）→ R39 FnA/FnB（A45/A46；真实别名修复；A47 只读内层两次 FP）→ R40 final（无代码；R39 树）。
- **FN-OPEN 0**：R37–R39 verify（`014574e8`、`27c82fc2`）+ 我的独立探针（FnA/FnB 12 例 0→1；边界 aligned）；A40/A47 为保守 FP（安全；冻结候选；非 FN）；C23/C23b/A32 为 Rust 保守 FN-DIFF（接受；非 Man FN/P0）。
- **门/CI/verify/回填**：R40 门 765s PASS（R39 树）；**R40 CI `52083678580` att2 4/4**（`545d8bff`，含 R39 代码）；verify R37–R40 齐；回填 `51cf74d2`/`5ab25f26`（docs-only；其 run 账单失败不影响代码树；R40 门/CI 已在 `545d8bff` 完成）→ **P36c clean**（波次级；R37–R39 单轮 CI 账单阻塞、以波末 R40 head CI 覆盖，符合 D320 每波一次门/CI）。

### ④ P36 / B9
- **P36 = R31–R40（P36a+P36b+P36c）**：P36a clean（2/2）+ P36b 不 clean（0/4）+ P36c clean（4/4）= **6/10 clean**；R31–R32、R37–R40 clean；R33–R36 不 clean → **P36 不 clean**。
- **B9 = 40 轮收口**：P33 R1–R10（10/10 clean 归档）+ P34 R11–R20（10/10 clean；`c2c632e2`）+ P35 R21–R30（10/10 clean；`e5dcab73`）+ P36 R31–R32（2 clean）+ R37–R40（4 clean）+ R33–R36（4 不 clean）= **clean 36/40；未 clean 4/40（R33–R36）**；**clean 40/40 不成立**。B9 40/40 收口仍成立（轮次跑完/收口）；B8 归档 29/40；B7 归档 29/40；**B9 clean 由 31/40 更新为 36/40**。
- 备注：R40 回填 `51cf74d2`/`5ab25f26` CI runs 为账单 failure（docs-only；D321 记录保留）；R36 回填 `2cf26403`、R32 回填 `16d47e11` 同 docs-only；clean 以成功 CI 的代码 head + docs-only 回填为准（R31 先例）。B10（D350/D354；B10-R1 `d1ba3023` 收口：A40 族 FIXED、A47 FP；B10 1/40）不属 B9、不入 B9 clean；本报告按 B9 R1–R40 clean 判定，B10-R1 不改变 B9 clean 36/40。

## 3. ⑤ IR-83 [P0] 关闭时机（独立意见；不自行关闭）

- **证据**：IR-83 同族全部已知 FN 已修并核：A26 R34（16/16）、A29 R35（40/40）、A34/A35/A39 R37（28/28）、A43 R38（5/5）、A45/A46 R39（5/5+我 12 例）；**FN-OPEN 0**；R37–R39 verify 齐；无新 P0 族/新 IR。
- **残留（非 waiver；不写成已验证）**：B9/P36 时点冻结 FP（A13/A14/A15/A16-D10/A17/A18/A40/A47/B6/B7/B13/B14；复杂重初始化未穷尽）；**B10-R1 已修 A40 族（`d1ba3023`；非 B9；A47 仍 FP）**；FN-DIFF C23/C23b/A32（Rust 保守；运行时安全；接受文档化）；GAP-03（return-ref 生命周期）；未验证/未覆盖：HashMap 聚合值（B18/B19=N/A；仅 i64/i64）、Vec-of-agg/VecExtend/VecGet 残余、部分 Rvalue、形参闭包/跨函数/更复杂嵌套（R41+）。
- **独立意见**：**就 FN/别名安全证据，IR-83 已满足关闭前提**——所有已知 FN 已修+独立/verify 核、FN-OPEN 0、无新 P0/IR、P36a/P36c clean；B10-R1（非 B9）进一步收窄 A40 族 FP；**但关闭时机/决定权在 Lead/verify**，须在关闭记录中如实列明：**P36b 不 clean、B9 clean 36/40（非 40/40）**、冻结 FP/FN-DIFF/GAP/未验证清单（不属于 P0 waiver、不宣称已验证）；若政策要求“clean 40/40 才关闭”，则当前不满足、暂不关闭，待 P36b 处置/Lead 决定；**独立评审不自行关 IR、不代签、不新开 IR/P0 族**。
- 建议 Lead/verify 关闭时点：在 P36a/P36c clean 判定落档（本报告/verify 更新）后，由 Lead 在台账/19 记录关闭依据与残留清单；P36b 不 clean 不构成未修 FN（FN-2 已在 R37 修复并 verify），但须作为 B9 clean 36/40 的事实保留。

## 4. ⑥ 边界/状态

- 无新 P0 族/新 IR；P0 不 waiver；不预判 v57；不发布；L2；v56 保持（83 发现；OPEN 8：P0 4 IR-01/02/03/83；P2 4；closed 67；P0 45/41）；IR-83 OPEN（待 Lead/verify 关闭决定）；B8 归档 29/40；B7 归档 29/40。
- **B9 状态更新**：40/40 收口；**clean 36/40（R1–R32、R37–R40）**；未 clean 4/40（R33–R36；R36 树 FN-2 OPEN；R37 修复）；P36a clean、P36b 不 clean、P36c clean、P36 不 clean；R40 门 765s PASS；R32/R36/R40 CI att 4/4；R40 回填 docs-only CI 账单失败记录保留；R37–R39 单轮 CI 账单失败记录保留。
- **后续**：IR-83 关闭决定（Lead/verify）；R41+/post-B9：**B10 1/40（R1：A40 族 FIXED `d1ba3023`；A47 FP；非 B9、不混入 B9 clean）**、冻结 FP/FN-DIFF/GAP/未验证、CI 长期公开（D353）与账单记录、Gate-L 其他关键块（GL-04/08/09/10/11c 等）独立评审待 Lead 分配；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；C+4 冻结/D178；C+5=A；D193–D354；教程 v0.3.2；verify task-100/101；docs task-105/108 完成/task-109；R20 HOLD。
- **限制**：我未重跑全量门/CI（复用门日志/报告 + GitHub API 只读查询 + 独立探针/构建/Rust 对照）；R37–R39 单轮 CI 未逐轮转绿（波次制）；R40 回填后 runs 账单失败（docs-only）；clean 判定依据上述证据与 D320/D322/D346 先例（clean 时点 + 成功 CI 代码 head + docs-only 回填 + verify）；不声称 B9 clean 40/40/P36 clean/Gate-L/1.0/Rust 全等价。
- 本报告为独立评审 L2 只读（D353 clean 复核）：不代签/不关 IR/不发布/不改被审/WIP/锁；仅写 `docs/l9.5/independent-review-*`；提交/推送后由 Lead/verify 复核采纳。
