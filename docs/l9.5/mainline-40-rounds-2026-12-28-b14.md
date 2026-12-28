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
