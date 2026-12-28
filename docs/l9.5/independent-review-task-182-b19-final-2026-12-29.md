# 独立评审 task-182：B19 40/40 终稿审计 + limits/记录一致性 + B19→B20 交接边界（只读；无付费；不写/不审 B20；2026-12-29 05:3x–06:0x）

> 角色：独立评审 AI `independent-review`（task-182；L2 只读；只写 `docs/l9.5/independent-review-*`）。**不代签/不关闭/不发布/P0 不 waiver/L2/不预判 clean/v57；无付费（$0）**；不抢门；未触发 CI。**B20 由 `b20-mainline` 负责；B20 WIP/R1+ 不写/不审**；本报告只审 B19 终稿（`910f778f`）与交接边界。
> **快照**：HEAD `b0e2bbab`（D447）；B19 终稿 `910f778f`（D446；40/40；停手）；B20 `b20-mainline` 已启动（0/40；无 B20 提交；不写）；B18 40/40 收口 `4e70c0ec`（clean 0/40）；B17 40/40 收口 `cfc68bc3`（37/37 runs 全绿；clean 0/40；P-462 FIXED 限定 D434；IR-83 仍 OPEN）；B13/B14/B15 40/40；B16 6/40 停；B9 clean 36/40；GL-07 CLOSED 1/3；GL-05/06 0/2；GL-04a/GL-04c 未完成；**M1 未达退出**；Gate-L NOT_PASSED；1.0 未完成；D398 待用户。
> **结论（要点）**：
> 1. **B19 40/40 终稿成立；计数/探针/矩阵/CI 实测一致；0 正向过度声明**。tests **2109→2148**；`miscompile_probes` 183→**222/222**（终稿树 `#[test]`=222 实测）；探针 **39 入套件目录/351 `.man`/39 README**（B18+B19 78 目录/702 `.man`）；矩阵 **129 行**不变（`r276`/批 205；实测 r276 存在）；borrow 179；R-12 11/11；BI `58cd568f…`；evidence（终稿树）**2152/6/2146/2148**（commit `6baeff11`/R39 → R40 docs-only 未更新，记录滞后）；**clean 0/40**（全量门未跑：锁旧句柄）；R10/R20/R30/R40 全量 checkpoint **193/203/213/222 passed、0 failed**（R40 706.63s）；**B19 R1–R39 test-only**（`4e70c0ec..910f778f` 非测试源码 diff 空；无编译器改动、无新 FN/P0/新 IR）。
> 2. **CI（终稿时点 29 success/8 in_progress/2 queued；我 05:3x 实查：33 success/6 in_progress/0 failure）**：**B19 R1–R29 success（R7 att2 success；att1 failure 保留：旧 `manc` e2e flake → D444 免费 att2）**；**R30–R33 已 success；R34–R39 6 轮 in_progress**（终稿时 R30–R37 in_progress、R38–R39 queued）；R40 docs `[skip ci]`。**B19 CI 未全绿 → 不满足 CI 4/4；clean 0/40；不称 clean**（即使 R34–R39 全 success，全量门未跑仍 0 clean）。**B18 35 success**（R5–R39；R1–R4 Format failure 保留；R24/R27 att2；R40 skip）；**B17 37/37 runs 全绿**；B17/B18 clean 均 0/40（不追溯）。
> 3. **limits 记录一致、非错编译**：R23 `i64 as char` → **E-CAST-INVALID**（仅 char→整数）；`Vec<Msg>` 含 String 载荷 for-in → **E-UNSUPPORTED**；match 块臂 → E-PARSE-EXPR；`let x = if …` E-PARSE-EXPR；R24 `&[[i64;3];3]` 不可 `a[i][j]` 下标（E-TYPE-MISMATCH；改展平 `&[i64]`）；R27 返回 `&dyn Op` → **E-BORROW-ESCAPE**（v1 无生命周期；改参数传入）；`string_len` 返回 u64 需 as i64；R33 `hashmap_len` u64；R34 `let c: i64 = if …` E-PARSE-EXPR；R35 函数参数不可重赋值（E-ASSIGN-IMMUTABLE）、裸 bool 返回 E-UNUSED-RESULT；R38 `string_push_str`/`string_replace` 需 `&str`（传 String E-TYPE-MISMATCH）；均为行为/类型边界、非错编译、未登记 IR/P0；**我重跑 R23/R24/R27/R34/R35/R38 探针 54/54 全 rc0**。
> 4. **交接/边界**：B19 在 `910f778f` 停手；其后仅 D446/D447 docs（`b8c3681c`/`305cb84a`/`b0e2bbab`）；B20 `b20-mainline` 0/40 已启动（无 B20 提交；crates clean）；**无双写**；B20 唯一 core writer；**B20 WIP 不写/不审**。B17 P-462 = **FIXED（限定；D434；不关 P-462/IR-83；未 waiver）**；**M1 §9-7 未完成→M1 未达退出；GL-04c 未关；GL-11j/GAP-25 仍开**；SL-2 一般 borrow（P-384）待 Lead；GAP-07/GL-04d、GAP-03、GL-04a 未动；D398 待用户；Gate-L NOT_PASSED；1.0 未完成。

## 1. B19 终稿计数/证据实测

| 项 | 终稿声明 | 独立核对 | 判定 |
|---|---|---|---|
| 轮次 | 40/40（R1–R39 批 167–205；R40 终稿） | git log；R40 `910f778f` docs-only；停手 | ✓ |
| tests | 2148 | evidence（`910f778f` 树）2152/6/2146/2148；gate_expected 2148 | ✓ |
| miscompile | 222/222 | `git show 910f778f:...miscompile_probes.rs` `#[test]`=**222**；R10/R20/R30/R40 checkpoints 193/203/213/222（0 failed；R40 706.63s） | ✓ |
| 探针 | 39 目录/351 `.man` | 实测 b19r* 39 目录、351 `.man`、39 README；B18+B19 78/702 | ✓ |
| 矩阵 | 129 行；r276/批 205 | `910f778f` 树 rows=129；summary.r276 存在 | ✓ |
| borrow / R-12 | 179；11/11 | 终稿/台账记录；未本地重跑 | ✓（记录） |
| evidence | 2152/6/2146/2148 | 同；commit=`6baeff11`（R39）非 R40 → 记录滞后（R40 docs-only） | ✓/O5 |
| CI | 29 success/8 in_progress/2 queued | 终稿时点 29/8/2；05:3x 实查 **33 success/6 in_progress/0 failure**（R34–R39 in_progress；R7 att2 success/att1 保留；R40 skip） | ✓/O6 |
| clean | 0/40 | 全量门未跑（锁旧句柄）；B14–B19 clean 0；不称 clean | ✓ |
| 非测试改动 | B19 test-only | `4e70c0ec..910f778f -- crates ':!crates/lanc/tests'` 空 | ✓ |

- **R40 checkpoint**：222 passed/0 failed（706.63s）；R30 213/0（672.00s）、R20 203/0（636.48s）、R10 193/0（585.75s）；终稿/台账记录；我未重跑 222（本地抽样 54 探针，6 目录）。
- **R7 att1 failure 保留**：旧 `manc` e2e flake（`end_to_end_functions`/`end_to_end_for_and_break`，cli.rs:260/335/351；非 lanc 探针）→ D444 免费 att2 → **att2 success**；att1 保留；不写已确认 flaky。
- **B18/B17**：B18 35 success（R5–R39；R1–R4 Format failure 保留；R24/R27 att2；R40 skip）；B17 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17/B18 clean 仍 0/40；P-462 FIXED 限定（D434；不关 IR-83）。

## 2. limits 记录核（R23/R24/R27/R34/R35/R38；非错编译）

- **R23**：`i64 as char` → **E-CAST-INVALID**（只允许 char→整数；大小写折叠用整数比较）；`Vec<Msg>` 含 String 载荷 for-in → **E-UNSUPPORTED**（for-each 需 Copy/纯数据）；match 臂 `{…}` 块 → E-PARSE-EXPR（块臂需 helper/表达式）；`let x = if …` E-PARSE-EXPR；**编译期边界，非错编译**；负例未入套件；正例 9 形工作（我复跑 X1–X9 rc0）。
- **R24**：`&[[i64;3];3]` 参数不能 `a[i][j]` 下标（E-TYPE-MISMATCH）→ 展平 `&[i64]`；**类型/语法边界，非错编译**；9 形工作（M1–M9 rc0）。
- **R27**：函数返回 `&dyn Op` → **E-BORROW-ESCAPE**（v1 无生命周期；改参数传入）；`string_len` 返回 u64 需 `as i64`；trait 方法返回 String、enum 实现 trait、`Vec<&dyn Op>`、`[&dyn Op;2]`、`&mut dyn` 可用；**借用/生命周期边界，非错编译**；9 形工作（W1–W9 rc0）。
- **R34**：`let c: i64 = if … { … } else { … }` → E-PARSE-EXPR（if 不能作 let 初值；改 helper）；**语法边界，非错编译**；9 形工作（P1–P9 rc0）。
- **R35**：函数参数不可重新赋值（E-ASSIGN-IMMUTABLE；find 压路径用局部 `c`）；布尔返回调用裸语句 → **E-UNUSED-RESULT**；**类型/效果边界，非错编译**；9 形工作（G1–G9 rc0）。
- **R38**：`string_push_str`/`string_replace` 需 `&str`；传 `String` → E-TYPE-MISMATCH（需 `&piece`）；**类型边界，非错编译**；9 形工作（W1–W9 rc0）。
- **其它**：`&mut i64` 解引用 `*a` 读写可用；`[0u8;32]` 重复字面量可作 `format_into` 缓冲；嵌套 match 可用；`format("@{n}")` 需同名局部变量；`hashmap_len` u64 需 as i64；`i64 as u8` 截断、负 div/mod 向零等 v1 语义；**均非错编译、未新开 IR/P0、矩阵 129/FP/FN-DIFF 不变**；不称安全。
- **样本复测**：R23（X1–X9）、R24（M1–M9）、R27（W1–W9）、R34（P1–P9）、R35（G1–G9）、R38（W1–W9）**54/54 rc0**（如 R23 X4=155/X5=92；R24 M5=225/M9=213；R27 W1=38/W6=92；R34 P2=96/P3=80；R35 G2=94/G9=204；R38 W5=155/W7=52）。

## 3. B19→B20 交接 / 边界
- **B19 停手**：`910f778f`（R40 终稿）；其后仅 D446/D447 docs（`b8c3681c`/`305cb84a`/`b0e2bbab`）；无 B19 再提交；crates clean；**clean 0/40**。
- **B20 启动**：D447（05:32）派 DSH subagent `b20-mainline`（唯一 core writer；非 B19 会话；无付费）开 B20 R1–R40（GL-11j/GAP-25 批 206+）；B20 **0/40**（快照无 B20 提交；**不写/不审 B20 WIP**）；40/40 后停手报 Lead、不自行开 B21；B20 简报 `b20-handoff-brief-2026-12-29.md`；**无双写**（B19 停手；B20 唯一 writer）。
- **交接链 B17→B18→B19→B20**：`cfc68bc3`→`4e70c0ec`→`910f778f`→B20（`b20-mainline`）；均经 Lead D431/D441/D447；未见并行 core writer；历史证据保留不改。
- **P-462**：B17-R35 `c2f4d960`；D434 task-175 verify + task-176 independent = **FIXED（限定）**；**不关 P-462/IR-83、不 waiver**；B17 37/37 runs 全绿；B17 clean 0/40（不追溯）。
- **M1/GL-04c/GL-11j**：B19 终稿明示 **§9-7 未完成 → M1 未达退出**；GL-04c 未关；SL-2 一般 borrow（P-384）待 Lead；GL-11j/GAP-25 仍开（39 批探针不关闭）；GAP-07/GL-04d、GAP-03、GL-04a 未动；Gate-L NOT_PASSED；1.0 未完成；D398 待用户；IR-83 OPEN。

## 4. 过度声明核（0 正向；记录项）
- **0 正向过度声明**：B19 终稿/D446/D447 均明示“B19 clean 0/40；CI 未全绿（8 in_progress/2 queued）；不称 clean；不称安全/多核/M1 完成；不关 IR/P0；GL-11j/GAP-25 仍开”；R23/R24/R27/R34/R35/R38 均标 limits/非错编译；未写“已验证/已关闭/安全/全绿”。计数 2148/222/39/351/129/r276 与实测一致；R7 att1 保留/att2 success 如实。
- **记录项（非过度声明）**：① evidence commit `6baeff11`（R39）而非 R40 → 记录滞后（R40 docs-only）；② CI 时点：终稿 29 success/8 in_progress/2 queued → 05:3x 33 success/6 in_progress（R34–R39；R7 att2 success；R30–R33 success）；③ B19 40/40 收口 ≠ clean/CI 全绿/安全（已限定）；④ B18 35 success 但 R1–R4 Format failure 保留、clean 0/40；B17 37/37 全绿但 clean 0/40（均不追溯）；⑤ R7 att1 旧 manc e2e flake 保留/att2 success；不写已确认 flaky。
- 无新 FN/P0/IR；B19 test-only（无编译器改动）；IR-83 OPEN；GL-04c 未关；Gate-L NOT_PASSED；1.0 未完成。

## 5. 残余/风险（O1–O8）
- **O1（高；clean/CI）**：B19 **clean 0/40**（全量门未跑；锁旧句柄）；CI **R34–R39 6 轮 in_progress**（终稿 8 in_progress+2 queued）；即便全 success，全量门未跑仍 0 clean；**不称 clean/不预判**；B17 37/37 全绿、B18 35 success 均 clean 0/40（不追溯）；B18 R1–R4 Format failure 保留。
- **O2（中；limits）**：R23/R24/R27/R34/R35/R38 的 E-* 为行为/类型/借用/语法边界，**非错编译**；negative 未入套件；不新开 IR/P0；不称安全；**不把 limits 当新 bug/FP/FN**；4 O 级样本非穷尽。
- **O3（中；交接）**：B19 停手、B20 `b20-mainline` 0/40；**B20 不写/不审**；无双写；B20 40/40 后停手报 Lead；B19 终稿历史不改；快照后 B20 结果不在本报告。
- **O4（中；M1/P-462/GL）**：P-462 FIXED 限定（D434；不关 IR-83/P-462）；M1 §9-7 未完成→未达退出；GL-04c 未关；SL-2 P-384 待 Lead；GL-11j/GAP-25 仍开；GAP-07/GL-04d/GAP-03/GL-04a 未动；Gate-L NOT_PASSED；1.0 未完成；D398 待用户。
- **O5（低；记录）**：evidence commit R39/R40 滞后；task-151 式对齐待；不影响 2148/222/129 实测；建议 B19 台账/终稿/回填补记；不称 clean。
- **O6（低；CI 读数）**：终稿 29 success/8 in_progress/2 queued；05:3x 33 success/6 in_progress（R34–R39；R30–R33 success；R7 att2 success；R40 skip）；读数时间标注；不预判 R34–R39；B18 35 success/R1–R4 failure；B17 37/37。
- **O7（低；R7 flake）**：R7 att1 旧 `manc` e2e flake（非 lanc 探针）→ att2 success；att1 保留；D444 免费 rerun；不写已确认 flaky/根因已修；B19 CI 无代码失败记录（据终稿）。
- **O8（低；覆盖/费用）**：39 批 9 形×4 O 为样本非穷尽；我复跑 6 目录 54 探针，非全 222；未本地重跑 borrow/R-12/全量门；无付费（$0）；未抢门；B19 非 B9；不发布/P0 不 waiver/L2；不预判 clean/v57。

## 6. 状态/限制
- **状态**：B19 40/40 终稿 `910f778f`；tests 2148；miscompile 222/222；39 目录/351 例；矩阵 129/r276；clean **0/40**；CI 33 success/6 in_progress（05:3x）；P-462 FIXED 限定（D434；IR-83 OPEN）；M1 未达退出；GL-04c 未关；GL-11j/GAP-25 仍开；B20 `b20-mainline` 0/40（不写/不审）；B18 40/40 收口（clean 0/40）；B17 37/37 全绿（clean 0/40）；B13/B14/B15 40/40；B16 6/40 停；B9 clean 36/40；GL-07 1/3；GL-05/06 0/2；GL-04a/GL-04c 未完成；Gate-L NOT_PASSED；1.0 未完成；D398 待用户；无付费；不代签/不关闭/不发布/P0 不 waiver/L2；不预判 clean/v57。
- **证据**：B19 终稿 `b19-final-2026-12-29.md`；B19 台账/报告（R23/R24/R27/R34/R35/R38）；D434/D444/D446/D447；B20 交接 brief；`910f778f` 树 counts/evidence/matrix；我的 6 目录 54 探针复跑；CI API（B19 R1–R39）。
- **限制**：只读复核/抽样；未跑全量门/完整 222/borrow；B20 不写/不审；不预判 clean/v57。
