# 独立评审 task-176：B17 40/40 终稿 + P-462（D429 P1 codegen bug；R35 `c2f4d960` 修复）独立复核（只读；不代签/不关 IR；2026-12-29 00:3x–00:5x）

> 角色：独立评审 AI `independent-review`（task-176；L2 只读；只写 `docs/l9.5/independent-review-*`）。**不代签/不关闭 P-462/IR-83/GL-04c/GAP/GL-11j/不发布/P0 不 waiver/L2/不预判 clean/v57；无付费（$0）**；不抢门；未触发 CI。**B18 由 `b18-mainline` 负责，R1+ 不写/不审；本报告只审 B17 终稿与 P-462 修复**（快照后 HEAD 后移为 B18 工作，不在范围）。
> **快照**：B17 终稿 `cfc68bc3`（D430；40/40；停手）；D433/task-175 verify `2bebf2a0`（P-462 FIXED 限定、待独立复核）；D429（P-462=P1 codegen bug）；D431（B18 `b18-mainline` 已启动）；B18 1/40（不写/不审）；B13/B14/B15 40/40 收口、B16 6/40 停；B9 clean 36/40；GL-07 CLOSED 1/3；GL-05/06 0/2；GL-04a/GL-04c 未完成；**M1 未达退出**；Gate-L NOT_PASSED；1.0 未完成；IR-83 OPEN；D398 待用户。
> **结论（要点）**：
> 1. **B17 40/40 终稿成立；计数/探针/矩阵实测一致；0 正向过度声明**。tests **2031→2070**；`miscompile_probes` 105→**144/144**（R8 树 `#[test]`=144 实测）；探针 **39 入套件目录/349 `.man`/39 README**（+归档 `b17r9-defect/` 2 `.man` 保留）；矩阵 **129 行**不变；borrow 179；evidence（终稿树）**131/2074/6/2068/2070**（commit `26bbf7df`/R38，R40 未更新 → 记录滞后）；CLI/BI `58cd568f…`；B17 38 批测轮+1 修复轮（R35）+1 终稿（R40）；**clean 0/40**（全量门未跑）；**CI 未全绿**：终稿时 28 success/9 in_progress；**我 00:41 实查：32 success/5 in_progress（R35–R39 in_progress；R30/R32/R33/R34 已 success）；att1 R11/R12/R22 保留、att2 success；R2/R4 无独立 run；R40 docs skip**。
> 2. **P-462 独立复核结论：FIXED（限定；独立复现；不代签/不关 IR）**。**修前 `2e1356b9`（R34）重建**：V1–V7 `--check` 全 0，`--run` **7/7 clang invalid IR（rc1）**（V1 `icmp ult %struct.0 %t5, %t6` → `%t6` i64 vs `%struct.0`；V2 元组 `icmp ult { i64, i64 }`；归档 V1/V4 缺陷 rc1）；**修后终稿 `cfc68bc3` 重建**：V1–V7 **4 O 级 28/28 通过**（20/20/20/20/99/30/20）；归档 V1/V4 均 20；`b17_r35_p462_field_index_regression` 1 passed；**`miscompile_probes` 144/144（370s；我本地全跑）**；**`l-mir` 全过（1+21+6+26=54 passed，0 failed）**；`c2f4d960..cfc68bc3` 非测试源码 diff 空；R35→终稿无编译器再改；**未在已查范围发现回归**。**限度**：未跑完整 workspace/全量门/CI 4/4（R35–R39 CI in_progress；R35 修复 CI `52333617145` in_progress）；B17 clean **0/40**；未本地重跑 borrow 179/全部 2070；P-462 不关闭/IR-83 OPEN/不 waiver；最终签核归 Lead/verify。
> 3. **修复机理**：`crates/l-mir/src/lower.rs` 两处（`lower_expr` 读路径、`try_place` 写路径）`lower_place(index)`→`lower_array_index(index)`，边界 `Lt` lhs 与 `Projection::Index.index` 改用物化后的 `idx_local`（+14/−8）；V1–V7 覆盖 `v[s.n]`/`v[tt.0]`/`v[s.i.n]`/`v[a[1]]`/写/循环/元素字段；阵列路径早已 `lower_array_index`；全文件无遗留 `idx_place` 旧用法（仅注释）；无 checker/类型改动；未新开 IR/P0。
> 4. **限定/残余 O1–O8**：B17 clean 0/40/全量门未跑；R35–R39 CI in_progress；**终稿 CI “skip 列表”有误**——终稿写“R1/R6/R10/R22/R36/R39/R40 skip”，但实查 **R1/R6/R10/R22 均 success（R22 att2）、R36/R39 in_progress、R40 skip；实际无独立 run 为 R2/R4**（28+9+R2+R4+R40=40；不改变 28 成功计数）；R-12 sha：终稿写 `AADCC60594F1B8FA`，**D433/task-175 verify 已重跑当前 `A663570B97F1AF14`（11/11，fp=0 fn=0）→ 终稿 AADCC 为旧值，应更正**；evidence commit `26bbf7df`（R38）而 totals 2070（R40）→ 滞后；M1 §9-7 未完成→**M1 未达退出/GL-04c 未关**；**GL-11j/GAP-25 仍开**（38 批探针不关闭）；SL-2 一般 borrow P-384 待 Lead；GAP-07/GL-04d/GAP-03/GL-04a 未动；D398 待用户；B18 交接无双写（B17 停手；B18 b18-mainline；不写/不审）。

## 1. B17 终稿计数/证据核对（实测）

| 项 | 终稿声明 | 独立核对 | 判定 |
|---|---|---|---|
| 轮次 | 40/40（38 批测+1 修+1 终稿） | git log R1–R40；R40 `cfc68bc3` docs-only；停手 | ✓ |
| tests | 2070 | evidence（`cfc68bc3` 树）131/2074/6/2068/2070；R39 2070 | ✓ |
| miscompile | 144/144 | `git show cfc68bc3:...miscompile_probes.rs` `#[test]`=**144**；我本地跑 144 passed/0 failed（370s） | ✓ |
| 探针 | 39 目录/349 `.man` | 实测 39 目录、349 `.man`、39 README；另 `b17r9-defect/` 2 `.man` 归档保留、不入套件 | ✓ |
| 矩阵 | 129 行不变 | `git show cfc68bc3:...matrix.json` rows=129 | ✓ |
| borrow / R-12 | 179；11/11 | D433：R-12 11/11 重跑（当前 `A663570B…`；fp=0/fn=0）；终稿 AADCC 为旧值（O4）；borrow 未本地重跑 | ✓/O4 |
| evidence | 131/2074/6/2068/2070 | 同；commit=`26bbf7df`（R38），非 R40 → 记录滞后 | ✓/O4 |
| CI | 28 success/9 in_progress | 终稿时点 28/9；00:41 实查 **32 success/5 in_progress**（R35–R39 in_progress）；R11/R12/R22 att1 保留+att2；R2/R4 无 run；R40 skip | ✓/O5 |
| clean | 0/40 | 全量门未跑（锁 busy）；B14/B15/B16/B17 clean 0；不称 clean | ✓ |

- **CI 明细（实查）**：R30 `52329373808`、R31 `52329864755`、R32 `52330426802`、R33 `52331057272`、R34 `52331586934` **success**；**R35 `52333617145`、R36 `52334072503`、R37 `52334621999`、R38 `52335188213`、R39 `52335845231` in_progress**；R1 `52308622972`、R6 `52315010638`、R10 `52317532798` success；R22 `52324908979` att2 success；R2 `838c725a`/R4 `7ba9dc54` 无 run；R40 docs skip。
- **终稿 skip 列表错误（O5）**：终稿写“R1/R6/R10/R22/R36/R39/R40 skip”；实查 R1/R6/R10/R22 success、R36/R39 in_progress、R40 skip；实际无独立 run 为 **R2/R4**。**不影响 28 success 计数**；建议终稿/台账/CI 回填更正；不称 clean。

## 2. P-462 独立复核（修前→修后；V1–V7；回归）

- **修前 `2e1356b9`（R34）重建**（temp worktree；未改仓库）：`--check` V1–V7 全 0；`--run` **7/7 rc1 clang invalid IR**；V1 stderr：`out.ll:47:33: error: '%t6' defined with type 'i64' but expected '%struct.0'` / `%t7 = icmp ult %struct.0 %t5, %t6`；V2：`icmp ult { i64, i64 }`；归档 `b17r9-defect/J1,V4` rc1。
- **修后终稿 `cfc68bc3` 重建**：V1 `5`?—实际 V1=20、V2=20、V3=20、V4=20、V5=99、V6=30、V7=20，**4 O 级 28/28 全过**；归档缺陷 V1/V4 现 20；`b17_r35_p462_field_index_regression` 1 passed（16.43s）；`miscompile_probes` **144 passed/0 failed**（370.47s）；`l-mir` **54 passed/0 failed**（1+21+6+26）；`c2f4d960..cfc68bc3 -- crates ':!crates/lanc/tests'` 空（R36–R39 仅 tests/docs；修复后无编译器再改）。
- **修复范围/残留风险**：仅 `l-mir/src/lower.rs` 读/写两处 Index 降级，改用 `lower_array_index`；全文件 `idx_place`/`lower_place(index)` 旧用法已无（仅注释）；数组/切片路径原本正确；未改 checker/类型/IR；V1–V7 覆盖字段链/元组/数组元素/写/循环/元素字段；**未发现遗漏的同类旧路径**（源码级检查）；**未做**完整 `cargo test --workspace`/全量门/CI 4/4/borrow 179 本地重跑/R-12 本地重跑（D433 已重跑 R-12 11/11）。
- **结论**：**P-462 修复 = FIXED（独立复现；限定）**；**不代签/不关闭 P-462/IR-83**；**Lead/verify 最终签核**；**未发现回归（已查范围）**；**不得据此称 clean/M1 完成/安全**。
- **性质**：GAP-25/GL-11j P1 codegen bug（D429；非新 IR/P0）；合法程序 clang invalid IR（编译失败，**非静默错编译/非安全绕过**）；原缺陷探针保留、不入套件；修复带入 V1–V7 回归入套件；IR-83 保持 OPEN。

## 3. M1 / GL-04c / GL-11j / 交接边界

- **M1 未达退出**：B17 终稿明示 **GL-04c M1 §9-7 未完成 → M1 未达退出标准**；GL-04c **未关闭**；§9-6 Lead 文档同步、SL-2 一般 borrow（P-384）待 Lead；M1 非竞争/单线程/x86_64 边界不变；不称 M1 完成/安全/多核。
- **GL-11j / GAP-25 仍开**：B17 38 批探针仅覆盖/证据，不关闭 GL-11j/GAP-25；GAP-07/GL-04d、GAP-03、GL-04a 未动；Gate-L NOT_PASSED；1.0 未完成；IR-83 OPEN；D398 待用户。
- **B18 交接无双写**：B17 在 `cfc68bc3` 停手；之后为 D430/D431 docs 与 B18 工作；B17 无再提交；B18 由 `b18-mainline` 唯一负责；本报告不写/不审 B18 R1+（含其 WIP）；未发现 B17/B18 双写。
- **D430/D433**：D430 B17 终稿验收（40/40；clean 0/40；P-462 待独立复核；M1 未达退出）；D433 task-175 verify（P-462 FIXED 限定；V1–V7 28/28；R-12 11/11 当前 `A663570B`；CI 31/6 快照）；本报告为独立复核，不替代 Lead 签核。

## 4. 过度声明核（0 正向；列 3 个记录不一致）
- **0 正向过度声明**：B17 终稿/P-462 报告/D429/D430/D433 均明示“FIXED-待独立复核/不关 IR-83/不 waiver/不称 clean/不称安全/多核/M1 未达退出/CI 未全绿/clean 0/40”；未写“已验证/已关闭/clean/安全”；“39 目录/349/tests 2070/144/matrix 129”实测一致。
- **记录不一致（非过度声明，建议更正）**：①终稿 CI skip 列表错误（见 §1 O5）；②终稿 R-12 sha `AADCC…` 为旧值（D433 当前 `A663570B…`；R-12 11/11 仍真）；③evidence commit `26bbf7df`（R38）而 totals 2070（R40）→ 滞后（R40 docs-only 未更新 evidence commit）；④B17 final 说“CI 28 success/9 in_progress”是终稿时点；现 32/5；不矛盾，按读数时间。
- **R-12/二进制 sha**：不同构建目录/时间戳会改变二进制 sha（我 temp 构建 sha 与当前 target 不同）→ 不应把 sha 作为跨构建等同性证明；**R-12 11/11 是行为结果**；D433 当前 sha 记 `A663570B`；终稿 AADCC 应历史化。

## 5. 残余/风险（O1–O8）
- **O1（高；clean/CI）**：B17 **clean 0/40**；全量门未跑（锁 busy）；**R35–R39 CI in_progress**（含 R35 修复 run `52333617145`）；CI 未全绿→不称 clean；不预判；B17 停手后 clean 不追溯（D430/历史口径）。
- **O2（中；P-462 限度）**：FIXED 独立复现（V1–V7 28/28；144/144；l-mir 54/54；修前 7/7 fail）；**未跑完整 workspace/全量门/CI 4/4/borrow 179 本地重跑**；R-12 依赖 D433；不关 IR-83/不 waiver/P1 非 P0；最终签核待 Lead/verify；R35 CI 仍 in_progress。
- **O3（中；M1/GL-04c/GL-11j）**：M1 §9-7 未完成→未达退出；GL-04c 未关；SL-2 P-384 待 Lead；GL-11j/GAP-25 未关；GAP-07/GL-04d、GAP-03、GL-04a 未动；Gate-L NOT_PASSED；1.0 未完成；IR-83 OPEN；D398 待用户。
- **O4（低；记录）**：终稿 R-12 sha 旧值；evidence commit 滞后（R38 vs R40）；CI skip 列表错误（R2/R4 无 run；R36/R39 in_progress；R40 skip）；建议 B17 台账/终稿/CI 回填更正；不影响 28 success/0 clean/0 新 FN/P0。
- **O5（低；B18）**：B18 已由 `b18-mainline` 接手；B17 停手；本报告不写/不审 B18 R1+；交接无双写；B18 状态另报（不预判）。
- **O6（低；B17 探针边界）**：38 批 9 形×4 O 级为样本，非穷尽；GL-11j/GAP-25 仍开；B17 记录行为限制（enum 关联函数、`static` 须 `*X`、嵌套模式、Vec<Vec>/HashMap<String> 等 E-UNSUPPORTED、`for` 非 Copy 等）属 v1 边界/观测，不新开 IR/P0。
- **O7（低；环境/费用）**：无付费（$0；本地构建/探针/测试 + API 只读；未触发 CI/全量门/锁）；未抢门；B17 非 B9；不发布/P0 不 waiver/L2；不预判 clean/v57。
- **O8（低；verify/identity）**：task-175 verify `2bebf2a0` 已 FIXED 限定；task-176 独立复现；仍待 Lead 最终签核/其他 verify；D433/task-175 为 verify，非 independent；本报告为独立审计（非签核/非关闭）。

## 6. 状态/限制
- **状态**：B17 40/40 终稿 `cfc68bc3`；clean **0/40**；tests 2070；miscompile 144/144；39 目录/349 例；矩阵 129；borrow 179；P-462 **FIXED（独立复核；待 Lead/verify 签核）**；IR-83 OPEN；GL-04c 未关/M1 未达退出；GL-11j/GAP-25 仍开；B18 `b18-mainline` 1/40（不写/不审）；B13/B14/B15 40/40、B16 6/40 停；B9 clean 36/40；GL-07 1/3；GL-05/06 0/2；GL-04a/GL-04c 未完成；Gate-L NOT_PASSED；1.0 未完成；D398 待用户；无付费；不代签/不关闭/不发布/P0 不 waiver/L2；不预判 clean/v57。
- **证据**：B17 终稿 `b17-final-2026-12-29.md`；P-462 `b17-r35-p462-fix-2026-12-29.md`、R9 缺陷报告；`b17r35-p462/`、`b17r9-defect/`；`b17r1–r39`；D429/D430/D433/D431；task-175 verify；我的 R34/R35/final temp 构建、V1–V7、缺陷探针、144 miscompile、l-mir 测试；CI API；`cfc68bc3` 树 evidence/matrix/test 计数。
- **限制**：只读复核/本地临时构建；未跑完整 workspace/全量门/CI 4/4/borrow 179；B18 不写；R-12 sha 不用于跨构建等同；不预判 clean/v57。
