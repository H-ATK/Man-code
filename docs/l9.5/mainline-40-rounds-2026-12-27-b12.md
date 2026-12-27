# 主线 B12 台账（2026-12-27 起；新批 40 轮 B12 R1–R40；用户“继续。先清除后台待发送目标轮次。然后重开40轮。每轮结束后自动下一轮。”）

> **B12 新批**：用户 2026-12-27 22:4x 指令重开 40 轮；旧 B11 goal 已 paused/disarmed、旧待发送轮次已清（scheduled tasks 空；无运行中 job）；**B11 停在 6/40（保留；不续 R7+；不混入）**；**B10 停在 28/40（保留；不混入）**；B12 非 B11/B10/B9；B9 40/40 收口、clean 36/40（D355）不变；IR-83 [P0] OPEN；GL-07 已 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）；D363/D365 每轮单次推送；D366/D367 不欠 $300（net $0）/public 免费/可能计费先报用户；无发布；P0 不 waiver；L2；不预判 v57；不宣称 Gate-L/1.0 完成。**B12-R1 基线**：borrow 179；测试 1931→1932；矩阵 125 行（CLOSED 91 / FIXED 23 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3）；miscompile 24→25/25；binary sha `F06F183293A64A27`。

| 轮 | 日期 | 内容 | 验证/计数 | 门/CI | 备注/路径 |
|---|---|---|---|---|---|
| B12-R1 | 2026-12-27 | **GAP-25/GL-11j 批 14（mem_replace/mem_swap 目标形状 4 O 级运行值）**：新 `miscompile_probes::b12_r1_mem_replace_swap_opt_levels`——M1 局部→**6**；M2 字段→**6**；M3 `*r`→**7**；M4 `arr[i]`→**6**；M5 Box 字段→**8**；M6 `mem_swap` Box 两字段→**8**；M7 `mem_swap` 两字段→**4**；M8 `mem_replace(&mut *b, Q(..))`（Box 解引用）→**8**（8 允许×4 O 级、stderr 空）；M9 `mem_replace(&mut h.s, h.s)` 自别名 → exit 1 + E-BORROW-CONFLICT；`miscompile_probes` 24→**25/25**；总测试 1931→**1932**；R-12 11/11（sha `F06F183293A64A27`）；示例 19 正确；clippy 0；evidence OK（129/1936/6/1930/1932）；矩阵 125 行不变；探针 `b12r1/`；**CI：R28/B11-R1/R2/R3 4/4 success；B11-R4/R5/R6 in_progress**；**D363/D365 单次推送** | miscompile_probes 25/25；R-12 11/11；示例 19 正确；clippy 0；evidence OK（129/1936/6/1930/1932）；**CI：R28/B11-R1/R2/R3 4/4；B11-R4/R5/R6 in_progress；B12-R1 待** | 全量门待锁窗口 | 报告 `b12-r1-mem-replace-swap-opt-levels-2026-12-27.md`；探针 `b12r1/`；提交哈希见 git log |

## B12-R1（2026-12-27，B12 新批第一轮；GAP-25/GL-11j 批 14；mem_replace/mem_swap 4 O 级）
- 新 `b12_r1_mem_replace_swap_opt_levels`：8 允许形状 ×4 O 级（M1=6/M2=6/M3=7/M4=6/M5=8/M6=8/M7=4/M8=8；stderr 空）+ M9 自别名拒（E-BORROW-CONFLICT）；`miscompile_probes` 24→**25/25**。
- 探针 `p36-rust-diff-probes/b12r1/`（M1–M9 + README）。
- 测试/计数：总测试 1931→**1932**；borrow 179 不变；R-12 11/11（sha `F06F183293A64A27`）；示例 19 正确；clippy 0；evidence OK（129/1936/6/1930/1932）。
- CI：R1–R19、R21 4/4；R20 docs-only [skip ci]；R22–R27 4/4 success；**R28 4/4；B11-R1 4/4；B11-R2 4/4；B11-R3 4/4**；B11-R4 `b580d0c9`、B11-R5 `7603e24f`、B11-R6 `24824720` in_progress；B12-R1 待；`241cd7dd`（非主线）failure 如实。
- 状态：**B11 停 6/40、B10 停 28/40（保留、不混入）**；**B12 1/40**；非 B9；B9 clean 36/40（D355）不变；IR-83 OPEN；GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。
- 全量门：ai-write.lock 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B12/B11 clean 待全量门+CI+verify。
- 后续（B12-R2+）：GAP-25 批 15 / GL-04a 剩余边界 → GAP-03 → GAP-07/GL-04d → GL-04c → GL-11j；全量门锁窗口；每轮单次推送+CI。
