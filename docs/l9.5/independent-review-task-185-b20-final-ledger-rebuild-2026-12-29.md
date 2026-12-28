# 独立评审 task-185：B20 40/40 终稿审计 + 台账重建审查（ledger.json 丢失；R40 重建 R1–R40）+ B20→B21 交接边界（只读；无付费；不写 B21；2026-12-29 07:5x–08:4x）

> 角色：独立评审 AI `independent-review`（task-185；L2 只读；只写 `docs/l9.5/independent-review-*`）。**不代签/不关闭/不发布/P0 不 waiver/L2/不预判 clean/v57；无付费（$0）**；不抢门；未触发 CI。**B21 由 `b21-mainline` 负责；B21 WIP/R1+ 不写/不审**。
> **快照**：HEAD `372ae9a9`（D453）；B20 终稿 `c933bed3`/`76fa6e45`（D452；40/40；停手）；B21 `b21-mainline` 已启动（0/40；无 B21 提交；不写）；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口 `cfc68bc3`（37/37 全绿；clean 0/40；P-462 FIXED 限定 D434；IR-83 OPEN）；B13/B14/B15 40/40；B16 6/40 停；B9 clean 36/40；GL-07 CLOSED 1/3；GL-05/06 0/2；GL-04a/GL-04c 未完成；**M1 未达退出**；Gate-L NOT_PASSED；1.0 未完成；D398 待用户。
> **结论（要点）**：
> 1. **B20 40/40 终稿成立；计数/探针/矩阵/CI 实测一致；0 正向过度声明**。tests **2148→2187**；`miscompile_probes` 222→**261/261**（终稿树 `#[test]`=261 实测）；探针 **39 入套件目录/351 `.man`/39 README**（B18+B19+B20 117 目录/1053 `.man`）；矩阵 **129 行**不变（`r315`/批 244）；borrow 179；R-12 11/11；evidence（终稿树）**2191/6/2185/2187**（commit `5b79f623`/R38 → 记录滞后）；**clean 0/40**（全量门未跑：锁旧句柄）；R10/R20/R30/R40 全量 checkpoint **232/242/252/261 passed、0 failed**（R40 868.89s）；**B20 R1–R39 test-only**（`910f778f..c933bed3` 非测试源码 diff 空；无编译器改动、无新 FN/P0/新 IR）。
> 2. **台账重建审查 = 有条件通过（结构/映射/计数通过；证据 8/40 不实；原始 ledger.json 不可得）**：重建台账 `mainline-40-rounds-2026-12-29-b20.md` 现 **40 表行 + 40 详细节，R1–R40 无缺轮/无重复**；R1–R39 逐一对应 `test(gap-25): B20-Rn/40` 提交、报告（`b20-rn-*`）、探针（`b20rn/` 9 `.man`+README）、`#[test]`=222+n、矩阵 `r(276+n)`、tests=2148+n——**映射/计数 0 错配**；R40 终稿行/节存在；`#[test]`=261、39/351、117/1053、r315、evidence 2191/6/2185/2187 实测吻合。**但**：**R15–R19（5 轮）与 R27–R29（3 轮）共 8 轮**，重建台账+当轮报告写 “evidence OK（131/2167/6/2161/2163 …）”等，而**当轮提交的 `evidence-counts.json` 仍是上一检查点旧值**（R15–R19 均为 2166/6/2160/2162＝R14 值；R27–R29 实际均为 2178/6/2172/2174＝R26 值；R20 直接跳 2172/2166/2168、R30 跳 2182/2176/2178）；**这 8 轮的中间 evidence 快照不存在于 git**，重建台账中的对应数值**无已提交证据支撑（疑为按期望推导）**。**原 `ledger.json` 从未入库（git 历史无此对象）→ 无法比对原文件**；且 R1–R39 每轮 MD 台账实际仅有当轮 17 行/1 节（非累计），**完整 R1–R40 台账是 R40 `76fa6e45` 一次性新增 391 行重建的派生件**（parent 13 行）。**不得把该重建台账当“原始台账已核”；需标注/更正 8 轮 evidence 或重算；B21 必须双写/核验。**
> 3. **CI**：终稿时点 29 success/1 failure(R37 att1)/9 in_progress；**我 08:2x 实查：34 success/5 in_progress（R32、R35、R37 att2、R38、R39 in_progress）**；R4 att1 DAP 2 测试 failure 保留→att2 success；**R37 att1 DAP 时序旧 flake failure 保留**（`dap_pause_during_step_in_into_long_call_then_continue`；dap.rs:16067；106 passed/1 failed；其余 3 job 绿）→D452 授权免费 att2（task-184；当前 in_progress）；R30–R33/R36 已 success；R40 docs skip。**B20 CI 未全绿 → 不满足 CI 4/4；clean 0/40；不称 clean**（即使全 success，全量门未跑仍 0 clean）。
> 4. **limits 记录一致/非错编译**：R16 分支内 return 后需尾 return（E-MISSING-RETURN）；R19 只写不读局部 W-UNUSED-VARIABLE；R25 `->` 返回类型 E-PARSE-TOKEN、字符串长 13 误写数组 12 → 越界 panic/trap、`@` 字面量占位 E-RESOLVE-UNDEFINED；R31 `&mut [i64]` 游标；R34 32 位 CRC/FNV 用 i64 掩码模拟；均行为/类型边界，非错编译、未登记 IR/P0；**我复跑 R16/R19/R25/R27/R31/R34 54/54 rc0**。
> 5. **交接/边界**：B20 在 `c933bed3`（+`76fa6e45`）停手；其后仅 D452/D453 docs；B21 `b21-mainline` 0/40 启动（无 B21 提交；crates clean）；**无双写**；**B21 WIP 不写/不审**。P-462 = **FIXED（限定；D434；不关 P-462/IR-83；未 waiver）**；**M1 §9-7 未完成→M1 未达退出；GL-04c 未关；GL-11j/GAP-25 仍开**；SL-2 P-384 待 Lead；GAP-07/GL-04d、GAP-03、GL-04a 未动；D398 待用户；Gate-L NOT_PASSED；1.0 未完成。

## 1. B20 终稿计数/证据实测

| 项 | 终稿声明 | 独立核对 | 判定 |
|---|---|---|---|
| 轮次 | 40/40（R1–R39 批 206–244；R40 终稿） | git log；R40 `76fa6e45`/`c933bed3` docs；停手 | ✓ |
| tests | 2187 | evidence（终稿树）2191/6/2185/2187；gate_expected 2187 | ✓ |
| miscompile | 261/261 | `git show c933bed3:...miscompile_probes.rs` `#[test]`=**261**；R10/R20/R30/R40 232/242/252/261 passed（0 failed；R40 868.89s） | ✓ |
| 探针 | 39 目录/351 `.man` | 实测 b20r* 39 目录、351 `.man`、39 README；B18–B20 117/1053 | ✓ |
| 矩阵 | 129 行；r315/批 244 | `c933bed3` 树 rows=129；summary.r315 存在 | ✓ |
| borrow / R-12 | 179；11/11 | 终稿/台账记录；未本地重跑 | ✓（记录） |
| evidence | 2191/6/2185/2187 | 同；commit=`5b79f623`（R38）非 R40 → 记录滞后（R40 docs-only） | ✓/O5 |
| CI | 29 success；R37 att1 failure；9 in_progress | 终稿时点；08:2x 实查 **34 success/5 in_progress**（R32/R35/R37-att2/R38/R39；R4 att2 success；R37 att1 保留） | ✓/O6 |
| clean | 0/40 | 全量门未跑（锁旧句柄）；B14–B20 clean 0；不称 clean | ✓ |
| 非测试改动 | B20 test-only | `910f778f..c933bed3 -- crates ':!crates/lanc/tests'` 空 | ✓ |

- **R40 checkpoint**：261 passed/0 failed（868.89s）；R30 252/0（841.18s）、R20 242/0（817.08s）、R10 232/0（753.40s）；终稿/台账记录；我未重跑 261（本地抽样 54 探针，6 目录）。
- **R4/R37 DAP flake**：R4 att1 windows 2 旧 DAP 时序测试失败（dap.rs:192；其余 3 job 绿）→ att2 success；att1 保留。R37 att1 windows 1 旧 DAP 时序测试（dap.rs:16067；106 passed/1 failed；其余 3 job 绿）→ D452 授权免费 att2（task-184；当前 in_progress）；att1 保留；不写已确认 flaky/根因已修；非 lanc 探针。
- **B17/B18/B19**：B17 37/37 全绿；B18 35 success（R1–R4 Format failure 保留）；B19 39 success（R7 att2/att1 保留；R40 skip）；B17/B18/B19 clean 均 0/40；P-462 FIXED 限定（D434；IR-83 OPEN）。

## 2. 台账重建审查（核心；ledger.json 丢失 / R40 重建 R1–R40）

- **事实链**：D452“B20 自报原 `ledger.json` 丢失，R40 已从 git 历史重建 R1–R40；须 verify/independent 核一致性；B21 每轮双写/核验”。实测：**`ledger.json` 从未出现在 git 历史**（`git rev-list --objects --all` 无此对象；仓库无该文件）；R1–R39 每轮 MD 台账 `mainline-…-b20.md` 只有 **17 行/1 heading/2 rows（当轮单行+单节，非累计）**；**R40 `76fa6e45` 一次性新增 391 行**（parent 13 行→重建全量；`c933bed3` 再微调）；现 408 行、**40 heading（R1–R40）＋40 表行**，无缺轮、无重复、无 TBD/待补；**重建台账是 R40 的派生件，不是原始累计台账**；原 `ledger.json` 不可恢复/不可比对。
- **结构/映射/计数核验（0 错配）**：R1–R39 每轮：`test(gap-25): B20-Rn/40` 提交存在；`b20-rn-*.md` 恰 1 个；`b20rn/` 9 `.man`+README；`#[test]`=222+n；矩阵 `r(276+n)` 存在；commit 主题含 B20-Rn/40；report/row/section 的 tests=2148+n、miscompile=222+n/n、r(276+n)、report 名、probe 名一致；**40/40 全通过**。R40 终稿行/节、261/261、2187、r315、evidence 2191/6/2185/2187 一致。**无缺轮/错配/计数不符**。
- **⚠ 证据不符（8 轮；重要）**：**R15–R19、R27–R29** 重建台账（及当轮报告）写 `evidence OK（131/2167/6/2161/2163）`…`（2171/2165/2167）` / `（2179/2173/2175）`…`（2181/2175/2177）`，但**当轮提交的 `evidence-counts.json` 实际为旧检查点值**：
  - R15–R19 实际均为 **2166/6/2160/2162**（=R14 值）；R20 才跳到 **2172/6/2166/2168**；
  - R27–R29 实际均为 **2178/6/2172/2174**（=R26 值）；R30 才跳到 **2182/6/2176/2178**；
  - 这 8 轮的中间 evidence 快照**从未提交**；重建台账/报告中的对应数值**在 git 中无证据**（疑似按期望/测试数推导补齐）；`R15–R19`/`R27–R29` 的 “evidence OK” 在当时不成立。
  - **影响**：**不影响** tests 2187、miscompile 261/261、探针 39/351、矩阵 129/r315、最终 evidence 2191/6/2185/2187（这些实测/终稿值正确）；**不影响** R20/R30/R40 检查点；**不影响** 代码/测试/clean（本就 0/40）；**但台账重建的“每轮 evidence 字段”不能全部视为已核**；原 ledger.json 不可得 → 无法判断是原台账已有错误还是重建时补齐期望值；**必须标注/更正 8 轮或按已提交证据重算**；**不得称“台账重建已完全验证”**；B21 双写/核验必须落。
- **重建结论**：**有条件通过**——结构/映射/计数/探针/矩阵 40/40 完整无误；**证据 8/40 不实且原 ledger.json 不可得**；建议：①在 B20 终稿/台账/19 追加 8 轮 evidence 更正说明（保留错误记录，不删）；②将重建台账标为“R40 派生重建（非原始台账）”；③B21 每轮台账+evidence 双写并在 R40 自检；④verify task-184 交叉核对。
- **R40 交付/记录**：重建台账 408 行 126,617B；R40 final §6 指向该台账；B20 终稿未提“重建/8 轮 evidence 不符”（D452 才提“重建风险”）→ **B20 终稿缺少重建声明**（O4）；不删旧记录。

## 3. limits 记录核（R16/R19/R25/R27/R31/R34；非错编译）
- **R16**：`mm` 在 if/else 分支内 return 后仍需尾 `return`（E-MISSING-RETURN）；手写 `[i64;N]` 长常量数组须数个数；**语法/控制流边界，非错编译**。
- **R19**：只写不读局部 → W-UNUSED-VARIABLE（4 O 一致）；**警告，非错编译**。
- **R25**：`fn f(...) -> i64` → E-PARSE-TOKEN（Man 返回类型无 `->`）；字符串长 13 误写数组 12 → 越界 panic/trap（探针 20s 超时发现并修正）；**语法/越界定义失败，非错编译**。
- **R27**：字符串字面量 `@` 被当格式占位 → E-RESOLVE-UNDEFINED（改 NAME/AGE）；`string_replace` 需 `&str`；**格式/类型边界，非错编译**。
- **R31**：`&mut [i64]` 游标 `p[0]` 递归下降可用；`else if` 链可用；**记录，非错编译**。
- **R34**：i64 模拟 32 位（`& 4294967295`）CRC32/FNV-1a 可用；未测 64 位/查表/流式；**限制，非错编译**。
- **样本复测**：R16（B1–B9）、R19（S1–S9）、R25（W1–W9）、R27（S1–S9）、R31（P1–P9）、R34（K1–K9）**54/54 rc0**；不新开 IR/P0；不称安全；负例/越界未入套件；矩阵 129/FP/FN-DIFF 不变。

## 4. B20→B21 交接 / 边界
- **B20 停手**：`76fa6e45`（R40 终稿）+`c933bed3`（CI 快照更新）；其后仅 D452/D453 docs（`ee9dad38`/`372ae9a9`）；无 B20 再提交；crates clean；**clean 0/40**。
- **B21 启动**：D453（07:53）派 DSH subagent `b21-mainline`（唯一 core writer；非 B20 会话；无付费）开 B21 R1–R40（GL-11j/GAP-25 批 245+）；B21 **0/40**（快照无 B21 提交；**不写/不审 B21 WIP**）；40/40 后停手报 Lead、不自行开 B22；B21 brief `b21-handoff-brief-2026-12-29.md`（含“台账重建风险/B21 每轮双写”）；**无双写**（B20 停手；B21 唯一 writer）。
- **交接链**：`cfc68bc3`(B17)→`4e70c0ec`(B18)→`910f778f`(B19)→`c933bed3`(B20)→B21（`b21-mainline`）；均经 Lead；历史证据保留不改。
- **P-462**：B17-R35 `c2f4d960`；D434 task-175 verify + task-176 independent = **FIXED（限定）**；**不关 P-462/IR-83、不 waiver**；B17 37/37 全绿；B17 clean 0/40（不追溯）。
- **M1/GL-04c/GL-11j**：**§9-7 未完成 → M1 未达退出**；GL-04c 未关；SL-2 P-384 待 Lead；GL-11j/GAP-25 仍开（39 批探针不关闭）；GAP-07/GL-04d、GAP-03、GL-04a 未动；Gate-L NOT_PASSED；1.0 未完成；D398 待用户；IR-83 OPEN。

## 5. 过度声明核（0 正向；记录缺陷）
- **0 正向过度声明**：B20 终稿/D452/D453 均明示“B20 clean 0/40；CI 未全绿（R37 failure、9 in_progress）；不称 clean；不称安全/多核/M1 完成；不关 IR/P0；GL-11j/GAP-25 仍开”；R16/R19/R25/R27/R31/R34 limits 非错编译；未写“已验证/已关闭/安全/全绿”。计数 2187/261/39/351/129/r315/117/1053 与实测一致；R4/R37 att1 保留、att2 如实。
- **记录缺陷（非 clean 过度声明，但须更正）**：**8 轮（R15–R19、R27–R29）evidence OK 声明 vs 实际 committed evidence 不符**（§2）；**重建台账缺“派生”标识**；**B20 终稿未声明台账重建/8 轮不符**（D452 才记风险）；evidence commit `5b79f623`（R38）vs R40 滞后；CI 时点 29/1/9→34/0/5 读数；R37 att2 未定；R4/R37 旧 DAP flake 保留；R1–R4（B18）Format failure 保留。
- 无新 FN/P0/IR；B20 test-only（无编译器改动）；IR-83 OPEN；GL-04c 未关；Gate-L NOT_PASSED；1.0 未完成。

## 6. 残余/风险（O1–O8）
- **O1（高；台账证据 8 轮）**：R15–R19、R27–R29 重建台账/报告 “evidence OK” 数值与 committed evidence 不符（当时为 R14/R26 旧值）；中间快照缺失；原 `ledger.json` 不可得；重建台账为 R40 派生件（391 行一次新增；此前每轮仅当轮 17 行）；**不可称“台账已完全验证/原始台账已核”**；需标注/更正/重算；B21 双写；verify 交叉核。
- **O2（高；clean/CI）**：B20 clean **0/40**（全量门未跑；锁旧句柄）；CI 34 success/5 in_progress（R32/R35/R37-att2/R38/R39；终稿 29/9+R37 failure）；R37 att1 保留→att2 in_progress；即使全绿，全量门未跑仍 0 clean；**不称 clean/不预判**；B17 37/37、B18 35、B19 39 均 clean 0/40（不追溯）。
- **O3（中；limits）**：R16/R19/R25/R27/R31/R34 均为行为/语法/类型/越界定义失败边界，**非错编译**；负例未入套件；不新开 IR/P0；不称安全；R25 越界 panic 属定义失败；样本非穷尽。
- **O4（中；记录/终稿）**：B20 终稿未提台账重建/8 轮 evidence 不符；重建台账未标“派生重建”；evidence commit R38 滞后；建议 B20/B21 追加更正说明（保留旧记录，不删）；不称 clean。
- **O5（中；交接）**：B20 停手、B21 `b21-mainline` 0/40；**B21 不写/不审**；无双写；B21 40/40 后停手报 Lead；B21 台账/evidence 须双写（D452）；快照后 B21 结果不在本报告。
- **O6（中；M1/P-462/GL）**：P-462 FIXED 限定（D434；不关 IR-83/P-462）；M1 §9-7 未完成→未达退出；GL-04c 未关；SL-2 P-384 待 Lead；GL-11j/GAP-25 仍开；GAP-07/GL-04d/GAP-03/GL-04a 未动；Gate-L NOT_PASSED；1.0 未完成；D398 待用户。
- **O7（低；CI 读数）**：终稿 29 success/1 failure(R37)/9 in_progress；08:2x 34 success/5 in_progress（R32/R35/R37-att2/R38/R39；R4 att2 success；R37 att1 保留）；R37 att2 未定；R4 att1/R37 att1 旧 DAP flake；不写已确认 flaky/根因已修；不预判。
- **O8（低；覆盖/费用）**：39 批 9 形×4 O 为样本非穷尽；我复跑 6 目录 54 探针，非全 261；未本地重跑 borrow/R-12/全量门；无付费（$0）；未抢门；B20 非 B9；不发布/P0 不 waiver/L2；不预判 clean/v57。

## 7. 状态/限制
- **状态**：B20 40/40 终稿 `c933bed3`；tests 2187；miscompile 261/261；39 目录/351 例；矩阵 129/r315；clean **0/40**；CI 34 success/5 in_progress（08:2x）；**台账重建=有条件通过（证据 8/40 不符）**；P-462 FIXED 限定（D434；IR-83 OPEN）；M1 未达退出；GL-04c 未关；GL-11j/GAP-25 仍开；B21 `b21-mainline` 0/40（不写/不审）；B19 40/40 收口；B18 40/40 收口；B17 40/40 37/37 绿；B13/B14/B15 40/40；B16 6/40 停；B9 clean 36/40；GL-07 1/3；GL-05/06 0/2；GL-04a/GL-04c 未完成；Gate-L NOT_PASSED；1.0 未完成；D398 待用户；无付费；不代签/不关闭/不发布/P0 不 waiver/L2；不预判 clean/v57。
- **证据**：B20 终稿 `b20-final-2026-12-29.md`；重建台账 `mainline-40-rounds-2026-12-29-b20.md`（408 行；40 行/40 节）；D452/D453；B20 报告（R16/R19/R25/R27/R31/R34）；`c933bed3`/`76fa6e45`；`910f778f`；`evidence-counts.json` 各轮（R15–R19/R27–R29 旧值）；git 历史；CI API；我的 6 目录 54 探针复跑。
- **限制**：只读复核/抽样；未跑全量门/完整 261/borrow；B21 不写/不审；原 ledger.json 不可得；不预判 clean/v57。
