# B14 台账（B14 R1–R40；2026-12-28 起；连续制 D413）

> **B14**：用户 2026-12-28 11:53“继续。直接开40轮。每轮结束后自动下一轮。”→ 解除 D415 暂停；**B14 R1–R40**（新批；非 B13/B12/B11/B10/B9）；**连续制 D413**：不因 40 轮/批次结束停，B14 40/40 后自动接下一批/下一 Gate-L 关键块。
> 基线：B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）；B10 28/40、B11 6/40、B12 1/40 停；B9 40/40、clean 36/40（D355）不变；tests 1963；miscompile 56；矩阵 129；borrow 179；R-12 11/11；A65–A68 FIXED；C12 CLOSED；IR-83 OPEN；GL-07 CLOSED（F1）；GL-04a/GL-04c 未完成；Gate-L NOT_PASSED；1.0 未完成；L2；P0 不 waiver；不发布；无付费（D367）；不预判 v57。每轮单次推送；docs-only `[skip ci]`；code/test 不 skip；D363/D365/D367 成本纪律。
> 锁：`C:\Users\20823\Desktop\Man本地文件\ai-write.lock`（B13 全期 busy；B14-R1 时由 Lead 并行 task-170 verify 持有 → 全量门未跑）。

| 轮 | 日期 | 内容 | 测试/证据 | CI/门 | 报告/探针 |
|---|---|---|---|---|---|
| B14-R1 | 2026-12-28 | **GAP-25/GL-11j 批 41（`HashMap<i64,i64>` 基础操作 4 O 级）**：新 `miscompile_probes::b14_r1_hashmap_ops_opt_levels`——M1 insert/get/覆盖→**130**；M2 contains/len→**31**；M3 remove/len/get→**30**；M4 get_or_insert→**200**；M5 entries for 解构→**60**；M6 clear+复插→**170**（6 形×4 O 级、stderr 空）；记录：HashMap 仅 i64 键/值；get 缺键=有定义失败；remove 返回 bool；get_or_insert 不覆盖；entries 元组解构可用；`miscompile_probes` 56→**57/57**；clippy 0；tests 1963→**1964**；evidence OK（129/1968/6/1962/1964）；矩阵 129 行不变（`summary.r112`）；探针 `b14r1/`；**锁 busy（task-170 verify）→ 全量门未跑**；B14 1/40 | miscompile_probes 57/57；clippy 0；tests 1964；evidence OK（129/1968/6/1962/1964）；R-12 11/11（sha `AADCC60594F1B8FA`）；borrow 179 | **CI：B14-R1 push 待回填**；全量门未跑（锁 busy） | `b14-r1-hashmap-opt-levels-2026-12-28.md`；`b14r1/` |

## B14-R1（2026-12-28，B14 第一轮；GAP-25/GL-11j 批 41；HashMap<i64,i64> 基础操作 4 O 级）
- 新 `b14_r1_hashmap_ops_opt_levels`（归档 `b14r1/` M1–M6 + README）：M1→**130**；M2→**31**；M3→**30**；M4→**200**；M5→**60**；M6→**170**（6 形×4 O 级、stderr 空）；`miscompile_probes` 56→**57/57**；clippy 0。
- 记录：HashMap 仅 `i64` 键/值（非 i64 E-UNSUPPORTED；B18/B19 值聚合 N/A）；`hashmap_get` 缺键=有定义失败/panic（本批不取缺键）；`hashmap_remove` 存在才删返回 bool；`get_or_insert` 已存在返回旧值不覆盖；`for (k,v) in hashmap_entries(m)` 元组解构可用；`hashmap_keys/values` 亦可。
- 计数：tests 1963→**1964**；evidence OK（129/1968/6/1962/1964）；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）；矩阵 129 行不变（`summary.r112`）；borrow 179 不变。
- 门/CI：**锁 busy（Lead 并行 task-170 verify 占锁）→ 全量门未跑；B14-R1 clean 不宣称**；CI：本轮 push 触发（下轮回填）；B13 终稿 CI 产品轮 32/32 success（R9/R35 att2；R35 att1 infra failure 保留；R9 att1 P-18 候选保留）。
- 并行：Lead D416–D418：task-170 verify（Ubuntu strict air-gap/Debian，running）；task-171 docs `94959683` 验收；task-172 independent `43b05c4b` 验收（D398 证据/选项）；D398 仍待用户；不关 GL-01/GL-10。
- 状态：**B14 1/40**；非 B13/B12/B11/B10/B9；B13 40/40 自停（clean 0/40）；B9 clean 36/40 不变；IR-83 OPEN；GL-04a/GL-04c 🟡；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B14-R2+，连续制）：GL-11j 批 42（HashMap 进阶：keys/values 求和、增长/reserve、struct 持有 HashMap、HashMap 作为返回值等 4 O 级）→ GAP-07/GL-04d → GL-04c M1（task-147；3 spikes）→ GL-11j；GAP-03 余（E5/E6）；GL-04a；锁窗口全量门。
| B14-R2 | 2026-12-28 | **GAP-25/GL-11j 批 42（HashMap 进阶 4 O 级）**：新 `miscompile_probes::b14_r2_hashmap_advanced_opt_levels`——K1 keys/values 和→**66**；K2 struct 持有 HashMap→**75**；K3 返回/按值传参→**70**；K4 200 键增长→**200**；K5 try_reserve/reserve→**110**；K6 循环内自动 Drop→**30**；K7 负/大键→**62**（7 形×4 O 级、stderr 空）；记录：命名域字面量 `Holder { m: ... }` E-PARSE-EXPR；位置式 `Holder(hashmap_new())` 可；`miscompile_probes` 57→**58/58**；clippy 0；tests 1964→**1965**；evidence OK（129/1969/6/1963/1965）；矩阵 129 行不变（`summary.r113`）；探针 `b14r2/`；**锁 busy（task-170 verify）→ 全量门未跑**；**CI：B14-R1 ac5ed915 in_progress；B14-R2 本轮 push 待回填**；B14 2/40 | miscompile_probes 58/58；clippy 0；tests 1965；evidence OK（129/1969/6/1963/1965）；R-12 11/11（sha `AADCC60594F1B8FA`）；borrow 179 | **CI：B14-R1 in_progress；B14-R2 待回填**；全量门未跑（锁 busy） | `b14-r2-hashmap-advanced-opt-levels-2026-12-28.md`；`b14r2/` |

## B14-R2（2026-12-28，B14 第二轮；GAP-25/GL-11j 批 42；HashMap 进阶 4 O 级）
- 新 `b14_r2_hashmap_advanced_opt_levels`（归档 `b14r2/` K1–K7 + README）：K1→**66**；K2→**75**；K3→**70**；K4→**200**；K5→**110**；K6→**30**；K7→**62**（7 形×4 O 级、stderr 空）；`miscompile_probes` 57→**58/58**；clippy 0。
- 记录：结构体命名域字面量 `Holder { m: ... }` 表达式位 → E-PARSE-EXPR；位置式 `Holder(hashmap_new())` 可；`hashmap_keys`/`hashmap_values` 快照 for 可；HashMap 返回/按值传参/循环内自动 Drop/负键大键/try_reserve+reserve 可。
- 计数：tests 1964→**1965**；evidence OK（129/1969/6/1963/1965）；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）；矩阵 129 行不变（`summary.r113`）；borrow 179 不变。
- CI：B14-R1 `ac5ed915` run 52221082227 **in_progress att1**（本轮查询）；B14-R2 本轮 push 触发（下轮回填）；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- 门：**锁 busy（Lead 并行 task-170 verify 占锁）→ 全量门未跑；B14-R2 不称 clean**；Lead D419 `87dd7ec0` 确认 B14 启动 1/40；task-170 verify running；D398 待用户；不关 GL-01/GL-10。
- 状态：**B14 2/40**（连续制 D413）；非 B13/B12/B11/B10/B9；B13 40/40 自停（clean 0/40）；B9 clean 36/40 不变；IR-83 OPEN；GL-04a/GL-04c 🟡；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B14-R3+）：GL-11j 批 43（HashMap 综合/边界）→ 锁窗口全量门 → GAP-07/GL-04d → GL-04c M1（task-147；3 spikes）→ GL-11j；GAP-03 余；GL-04a。
| B14-R3 | 2026-12-28 | **GAP-25/GL-11j 批 43（HashMap 综合/边界 4 O 级）**：新 `miscompile_probes::b14_r3_hashmap_combined_opt_levels`——N1 entries 乘积和→**44**；N2 with_capacity/capacity→**4**；N3 remove 全部+复插→**90**；N4 覆盖 len 不变→**31**；N5 clear 保留容量→**7**；N6 entries==len→**44**；N7 get_or_insert after remove→**200**（7 形×4 O 级、stderr 空）；`miscompile_probes` 58→**59/59**；clippy 0；tests 1965→**1966**；evidence OK（129/1970/6/1964/1966）；矩阵 129 行不变（`summary.r114`）；探针 `b14r3/`；**锁 busy（task-170 verify）→ 全量门未跑**；**CI：B14-R1 ac5ed915 in_progress、B14-R2 bb44c460 in_progress；B14-R3 本轮 push 待回填**；B14 3/40 | miscompile_probes 59/59；clippy 0；tests 1966；evidence OK（129/1970/6/1964/1966）；R-12 11/11（sha `AADCC60594F1B8FA`）；borrow 179 | **CI：B14-R1/R2 in_progress；B14-R3 待回填**；全量门未跑（锁 busy） | `b14-r3-hashmap-combined-opt-levels-2026-12-28.md`；`b14r3/` |

## B14-R3（2026-12-28，B14 第三轮；GAP-25/GL-11j 批 43；HashMap 综合/边界 4 O 级）
- 新 `b14_r3_hashmap_combined_opt_levels`（归档 `b14r3/` N1–N7 + README）：N1→**44**；N2→**4**；N3→**90**；N4→**31**；N5→**7**；N6→**44**；N7→**200**（7 形×4 O 级、stderr 空）；`miscompile_probes` 58→**59/59**；clippy 0；tests 1965→**1966**；evidence OK（129/1970/6/1964/1966）；矩阵 129 行不变（`summary.r114`）；borrow 179。
- 记录：with_capacity(10) → capacity>=10；clear 保留容量（c1==c2）；remove 全部后 len 0 可复插；entries 长度==len；remove 后 get_or_insert 重新按 default 插入。
- CI：B14-R1 `ac5ed915` in_progress att1；B14-R2 `bb44c460` in_progress att1；B14-R3 本轮 push 待回填；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- 门：锁 busy（Lead 并行 task-170 verify 占锁）→ 全量门未跑；B14-R3 不称 clean；task-170 verify running；D398 待用户；不关 GL-01/GL-10。
- 状态：**B14 3/40**（连续制 D413）；非 B13/B12/B11/B10/B9；B13 40/40 自停（clean 0/40）；B9 clean 36/40 不变；IR-83 OPEN；GL-04a/GL-04c 🟡；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B14-R4+）：GL-11j 批 44（HashMap 收尾/边界）→ 锁窗口全量门 → GAP-07/GL-04d → GL-04c M1（task-147；3 spikes）→ GL-11j；GAP-03 余；GL-04a。
| B14-R4 | 2026-12-28 | **GAP-25/GL-11j 批 44（HashMap 收尾/边界 4 O 级）**：新 `miscompile_probes::b14_r4_hashmap_boundary_opt_levels`——P1 remove 部分后 entries→**160**；P2 增长后 remove（100→50）→**250**；P3 多表并置→**59**；P4 enum 载荷 HashMap→**10**；P6 循环 get_or_insert→**135**；P7 覆盖后 entries→**120**；P8 remove 后 keys/values→**44**（7 形×4 O 级、stderr 空）；记录：enum 载荷可含 HashMap；match 块臂仍 E-PARSE-EXPR（表达式臂可）；`k` 未用 W-UNUSED-VARIABLE；`miscompile_probes` 59→**60/60**；clippy 0；tests 1966→**1967**；evidence OK（129/1971/6/1965/1967）；矩阵 129 行不变（`summary.r115`）；探针 `b14r4/`；**锁 busy（task-170 verify）→ 全量门未跑**；**CI 回填：B14-R1 ac5ed915 4/4 success att1；B14-R2/R3 in_progress；R4 本轮 push 待回填**；B14 4/40 | miscompile_probes 60/60；clippy 0；tests 1967；evidence OK（129/1971/6/1965/1967）；R-12 11/11（sha `AADCC60594F1B8FA`）；borrow 179 | **CI：B14-R1 4/4 success；R2/R3 in_progress；R4 待回填**；全量门未跑（锁 busy） | `b14-r4-hashmap-boundary-opt-levels-2026-12-28.md`；`b14r4/` |

## B14-R4（2026-12-28，B14 第四轮；GAP-25/GL-11j 批 44；HashMap 收尾/边界 4 O 级）
- 新 `b14_r4_hashmap_boundary_opt_levels`（归档 `b14r4/` P1–P8 + README）：P1→**160**；P2→**250**；P3→**59**；P4→**10**；P6→**135**；P7→**120**；P8→**44**（7 形×4 O 级、stderr 空）；`miscompile_probes` 59→**60/60**；clippy 0；tests 1966→**1967**；evidence OK（129/1971/6/1965/1967）；矩阵 129 行不变（`summary.r115`）；borrow 179。
- 记录：enum 载荷可含 HashMap；match 块臂 `=> { ... }` 仍 E-PARSE-EXPR（表达式臂可）；`for (k,v)` 中 k 未用 W-UNUSED-VARIABLE。
- CI：**B14-R1 `ac5ed915` 4/4 success att1（新确认）**；B14-R2 `bb44c460` in_progress att1；B14-R3 `0388b557` in_progress att1；B14-R4 本轮 push 待回填；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- 门：锁 busy（Lead 并行 task-170 verify 占锁）→ 全量门未跑；B14-R4 不称 clean；task-170 verify running；D398 待用户；不关 GL-01/GL-10。
- 状态：**B14 4/40**（连续制 D413）；非 B13/B12/B11/B10/B9；B13 40/40 自停（clean 0/40）；B9 clean 36/40 不变；IR-83 OPEN；GL-04a/GL-04c 🟡；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B14-R5+）：HashMap 4 批（41–44，27 形状×4 O）已归档；转 GAP-07/GL-04d 评审/语言层可行项 或 GL-04c M1（task-147；3 spikes）→ GL-11j；GAP-03 余；GL-04a；锁窗口全量门；CI 回填 R2–R4。
| B14-R5 | 2026-12-28 | **GL-04c M1 spike S1（只读；docs-only）**：`gl-04c-m1-spike-s1-fn-item-2026-12-28.md`——`call_once(&ONCE, init)` 直接函数项 vs fn 指针/闭包/extern/间接的 HIR 可区分性：**S1 条件通过**——直接函数项实参 `HirExprKind::FnRef(FnId)`（hir.rs:400；resolve 3544/3977）；fn 指针 var/闭包 var=`Local`；闭包字面量=`Closure`；间接调用=`Callee::Indirect`（552）；**extern 也是 FnRef 但 `HirFn.is_decl==true`（190）→ 需按 is_decl 拒**；类型层/MIR 层不可区分（S1a/S1b MIR 同为间接调用）；探针 `gl-04c-m1-spike-s1/` S1a–S1g（run 4/4/5/5/1/1/5）；闭包需显式返回类型；无测试/无核心改动（tests 1967/miscompile 60/60/矩阵 129/borrow 179 不变）；S2/S3 未做；不关闭 GL-04c；不新开 IR/P0；B14 5/40 | 无测试新增；docs-only；tests 1967；miscompile 60/60；矩阵 129；borrow 179；evidence OK（129/1971/6/1965/1967）不变 | **CI：docs-only `[skip ci]`；B14-R2/R3/R4 待回填（下轮查）**；全量门未跑（锁 busy） | `gl-04c-m1-spike-s1-fn-item-2026-12-28.md`；`gl-04c-m1-spike-s1/` |

## B14-R5（2026-12-28，B14 第五轮；GL-04c M1 spike S1（只读）；docs-only）
- 报告 `docs/l9.5/gl-04c-m1-spike-s1-fn-item-2026-12-28.md`：S1 问 `call_once(&ONCE, init)` 的 init 直接函数项 vs fn 指针/闭包/extern/间接能否区分 → **条件通过**：HIR 实参表达式层可区分（`FnRef(FnId)` / `Local` / `Closure` / `Callee::Indirect`）；**类型层与 MIR 层不可区分**（S1a/S1b MIR 同为间接调用）；**extern 也是 FnRef，须按 `HirFn.is_decl==true` 拒**；建议规则：第 2 实参须 `FnRef(fid)` 且 `!is_decl`（`abi.is_none()`）；闭包需显式返回类型 `|x: i64| -> i64 { ... }`。
- 证据：源码位置（hir.rs 400/491-493/552/187-190；l-types lib.rs 204/215；resolve.rs 3544/3977）；探针 `gl-04c-m1-spike-s1/` S1a–S1g（`--check` OK；run 4/4/5/5/1/1/5）；归档 README。
- 无测试新增/无核心改动：tests 1967；miscompile 60/60；矩阵 129；borrow 179；evidence OK（129/1971/6/1965/1967）不变；docs-only `[skip ci]`；全量门未跑（锁 busy：task-170 verify）。
- 边界：**未实现 call_once**；未注册诊断；不关闭 GL-04c；不新开 IR/P0；不称安全/多核；S2/S3 未做；不预判 v57。
- 状态：**B14 5/40**（连续制 D413）；非 B13/B12/B11/B10/B9；B13 40/40 自停（clean 0/40）；B9 clean 36/40 不变；IR-83 OPEN；GL-04a/GL-04c 🟡；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2。
- 下一步（B14-R6+）：S2（static const eval + 隐藏布局）→ S3（LLVM CAS 序/payload 非投机读）→ M1 实现（task-147）；锁窗口全量门；CI 回填 B14-R2–R4。
