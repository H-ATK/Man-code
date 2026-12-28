# B15 主线台账（2026-12-29 起；B14 40/40 收口后 D413 连续制接批）——每轮：可验证增量 + 测试/证据/文档/状态/单次提交推送/CI 回填；不因 40 轮/批次结束停

> 角色：mainline（core writer）；Lead 外部（计划/评审/验收/文档/状态）；**不自行 complete goal**；**不关闭 GL-04c**；**IR-83 OPEN**；**不称 clean/M1 完成/安全/多核**；L2；P0 不 waiver；不发布；无付费；不预判 v57。
> 基线（B14 终）：tests **1992**；const_static 23（17 M1）；miscompile **68/68**；矩阵 **129 行**（summary r117–r123）；borrow 179；R-12 11/11；evidence OK（129/1996/6/1990/1992）；BI sha `58cd568f…`；**B14 clean 0/40**（锁句柄被占）；CI：R1–R4/R8/R9/R15–R26/R28/R31 success、R10–R14 failure 保留、R27/R29–R30/R32–R36/R38–R39 in_progress。

| 轮 | 日期 | 主题 | 结果 | 测试/证据 | CI/门 | 报告/探针 |
|---|---|---|---|---|---|---|
| B15-R1 | 2026-12-29 | **GL-04c M1 OC-5 探测（init panic → fail-stop/挂起；非 UB；探测证据非 cargo 测试）**：`b15-r1-gl04c-m1-oc5-probe-2026-12-29.md`——`docs/l9.5/gl-04c-m1-oc5-probe-2026-12-29/`（P0_control / P1_init_divzero_panic / README）；`init` 除零 → panic → `on_panic loop {}` → `call_once` 永不返回（`lanc -O0 --run`；Popen+poll；>6s timeout → kill 本进程；无孤儿）；对照 P0 control exit 0；state 留 1（InProgress）与 R29 状态机一致（对手自旋=推得，未观测）；**未做多核对手观测**；无源码改动；tests 1992 不变；miscompile 68/68；矩阵 129；evidence 129/1996/6/1990/1992；**CI 新 success：R31 `9801f676`**；其余 in_progress；锁 busy 全量门未跑；B15 不称 clean；不关闭 GL-04c；B15 1/40 | 探测（Popen timeout）非 cargo；tests 1992 不变；miscompile 68/68；矩阵 129 | **CI：R1–R4/R8/R9/R15–R26/R28/R31 success；R10–R14 failure 保留；R27/R29–R30/R32–R36/R38–R39 in_progress；R37/R40 skip**；全量门未跑（锁 busy） | `b15-r1-gl04c-m1-oc5-probe-2026-12-29.md`；`gl-04c-m1-oc5-probe-2026-12-29/` |

## B15-R1（2026-12-29，B15 第一轮；GL-04c M1 OC-5 探测：init panic → fail-stop / 挂起；探测证据，非 cargo 测试）
- 报告 `b15-r1-gl04c-m1-oc5-probe-2026-12-29.md`；探针 `docs/l9.5/gl-04c-m1-oc5-probe-2026-12-29/`（`P0_control.man`、`P1_init_divzero_panic.man`、README）。
- 结果：P0 `init()->7` → exit 0；P1 `init` 除零 → panic → `on_panic loop {}` → `call_once` 永不返回（`lanc -O0 --run`；Popen+poll；超 6s → 判挂起并 kill 本进程；无孤儿）。**OC-5**：init panic → fail-stop/挂起（无重试/无恢复；不 UB）；state 留 1（InProgress）；对手自旋=依 R29 状态机推得（未观测多核）。**未做多核/多线程对手观测**；**探测证据不入 cargo tests**。
- 计数：无源码改动；tests **1992** 不变；miscompile 68/68；矩阵 129；evidence OK（129/1996/6/1990/1992）；borrow 179；R-12 11/11；BI sha `58cd568f…`。
- CI：**新 success R31 `9801f676`**；R1–R4/R8/R9/R15–R26/R28 success；R10–R14 failure 保留；R27/R29–R30/R32–R36/R38–R39 in_progress；R37/R40 skip；B14 未全绿。
- 门：`ai-write.lock` 1B/旧 mtime 但打不开（句柄被占）；无 cargo/lanc/qemu 进程 → 不回收；全量门未跑；**B15 不称 clean**（B14 终 clean 0/40）。
- 状态：**B15 1/40**（D413 连续制）；B13 40/40 自停（clean 0/40）；B9 clean 36/40 不变；IR-83 OPEN；GL-04a/GL-04c 🟡；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B15-R2+）：回填 B14/B15 CI；**多核/QEMU 真竞争实测**（如可行）；**SL-2 一般 borrow**（P-384；待 Lead）；GL-11j 批 53+；锁窗口全量门；交 Lead/task-147 独立 verify；D398 等用户项。
| B15-R2 | 2026-12-29 | **GAP-25/GL-11j 批 53：嵌套容器 4 O 级**：`b15-r2-nested-containers-opt-levels-2026-12-29.md`——新探针 `b15r2/`（9 `.man` + README）+ 新 `miscompile_probes::b15_r2_nested_container_opt_levels`：N2 `Vec<Option<i64>>` for+match→7；N3 `Vec<Pt>` for→14；N4 `[Vec<i64>;2]`→5；N5 `Vec<(i64,i64)>` for→14；N8 `Vec<Option<Pt>>`→14；N9 `Option<Vec<i64>>`→5；N11 `Vec<Pt>` vec_get→7；N12 `[Option<i64>;3]` for→7；N13 `Vec<Option<i64>>` while+vec_get→7（9 形×4 O 级、stderr 空）；不支持：`Vec<Vec<i64>>` vec_get / for 遇 `Vec<Vec<…>>` / `HashMap<i64,Vec<i64>>`；**异常观察（未定性）**：首跑 N2 -Os 一次返回 1（未捕获 stderr）；复跑 24×-Os+8×其他+2 轮全批均 7、stderr 空 → 不能定性 miscompile、不登记 FN、待观察；矩阵 JSON `summary.r124` + MD 批 53；**行数 129 不变**；`miscompile_probes` 68→**69/69**；tests 1992→**1993**；evidence OK（129/1997/6/1991/1993）；clippy 0；contract-bi PASS；本轮 `--only` 含全部 9 `.man`+README；**CI 新 success：R30 `7508f62e`、R32 `92b7e41c`**；R27/R29/R33–R36/R38–R39 in_progress；锁 busy 全量门未跑；B15 2/40 | miscompile_probes 69/69；clippy 0；tests 1993；evidence OK（129/1997/6/1991/1993）；borrow 179；矩阵 129 行不变；R-12 11/11 | **CI：R1–R4/R8/R9/R15–R26/R28/R30–R32 success；R10–R14 failure 保留；R27/R29/R33–R36/R38–R39 in_progress；R37/R40/B15-R1 skip**；全量门未跑（锁 busy） | `b15-r2-nested-containers-opt-levels-2026-12-29.md`；`b15r2/` |

## B15-R2（2026-12-29，B15 第二轮；GAP-25/GL-11j 批 53：嵌套容器 4 O 级）
- 报告 `b15-r2-nested-containers-opt-levels-2026-12-29.md`；探针 `b15r2/`（9 `.man` + README）；新 `miscompile_probes::b15_r2_nested_container_opt_levels`（9 形：7/14/5/14/14/5/7/7/7；4 O 级 stderr 空）。
- 不支持：`Vec<Vec<i64>>` vec_get、for 遇 `Vec<Vec<…>>`、`HashMap<i64,Vec<i64>>`。
- **异常观察（未定性）**：首跑 N2 -Os 一次返回 1（未捕获 stderr）；复跑 24×-Os+8×其他+2 轮全批均 7、stderr 空 → 不能定性 miscompile、不登记 FN、待观察。
- 矩阵 JSON r124 + MD 批53；行数 129 不变；`miscompile_probes` 68→**69/69**；tests 1992→**1993**；evidence OK（129/1997/6/1991/1993）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- 本轮 `--only` 含全部 9 `.man`+README（git show --stat 核）。
- CI：**新 success R30 `7508f62e`、R32 `92b7e41c`**；R1–R4/R8/R9/R15–R26/R28/R30–R32 success；R10–R14 failure 保留；R27/R29/R33–R36/R38–R39 in_progress；R37/R40/B15-R1 skip；门：锁 busy → 全量门未跑；不称 clean；B14 0/40、B15 0/2。
- 状态：**B15 2/40**（D413 连续制）；B13 40/40 自停（clean 0/40）；B9 clean 36/40 不变；IR-83 OPEN；GL-04a/GL-04c 🟡；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B15-R3+）：回填 CI；多核/QEMU 真竞争实测；SL-2 一般 borrow（P-384；待 Lead）；GL-11j 批 54+；锁窗口全量门；交 Lead/task-147 独立 verify；D398 等用户项。
| B15-R3 | 2026-12-29 | **GAP-25/GL-11j 批 54：Result 路径与嵌套组合 4 O 级**：`b15-r3-result-paths-opt-levels-2026-12-29.md`——新探针 `b15r3/`（9 `.man` + README）+ 新 `miscompile_probes::b15_r3_result_opt_levels`：R1 Ok(3)→3；R2 Err(9)→9；R3 f(4)→Ok(5)→5；R4 f(-1)→Err(100)→100；R5 `Option<Result<i64,i64>>` Some(Ok(7))→7；R6 `Result<Option<i64>,i64>` Ok(Some(6))→6；R7 `Result<Result<i64,i64>,i64>` Ok(Err(8))→8；R8 `R(Result::Ok(5))`→5；R9 f(2)→Ok(3)→*2→6（9 形×4 O 级、stderr 空）；记录：嵌套泛型需内层类型注解（E-INFER-AMBIGUOUS）；未测 owned 载荷；矩阵 JSON `summary.r125` + MD 批 54；**行数 129 不变**；`miscompile_probes` 69→**70/70**；tests 1993→**1994**；evidence OK（129/1998/6/1992/1994）；clippy 0；contract-bi PASS；本轮 `--only` 含全部 9 `.man`+README；**CI：R15–R26/R28/R30–R32 success；R10–R14 failure 保留；R27/R29/R33–R36/R38–R39/B15-R2 in_progress**；锁 busy 全量门未跑；B15 3/40 | miscompile_probes 70/70；clippy 0；tests 1994；evidence OK（129/1998/6/1992/1994）；borrow 179；矩阵 129 行不变；R-12 11/11 | **CI：R1–R4/R8/R9/R15–R26/R28/R30–R32 success；R10–R14 failure 保留；R27/R29/R33–R36/R38–R39/B15-R2 in_progress；R37/R40/B15-R1 skip**；全量门未跑（锁 busy） | `b15-r3-result-paths-opt-levels-2026-12-29.md`；`b15r3/` |

## B15-R3（2026-12-29，B15 第三轮；GAP-25/GL-11j 批 54：Result 路径与嵌套组合 4 O 级）
- 报告 `b15-r3-result-paths-opt-levels-2026-12-29.md`；探针 `b15r3/`（9 `.man` + README）；新 `miscompile_probes::b15_r3_result_opt_levels`（9 形：3/9/5/100/7/6/8/5/6；4 O 级 stderr 空）。
- 记录：嵌套泛型需内层类型注解（E-INFER-AMBIGUOUS）；owned 载荷未测。
- 矩阵 JSON r125 + MD 批54；行数 129 不变；`miscompile_probes` 69→**70/70**；tests 1993→**1994**；evidence OK（129/1998/6/1992/1994）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：R1–R4/R8/R9/R15–R26/R28/R30–R32 success；R10–R14 failure 保留；R27/R29/R33–R36/R38–R39/B15-R2 in_progress；R37/R40/B15-R1 skip；门：锁 busy → 全量门未跑；不称 clean；B14 0/40、B15 0/3。
- 状态：**B15 3/40**（D413 连续制）；B13 40/40 自停（clean 0/40）；B9 clean 36/40 不变；IR-83 OPEN；GL-04a/GL-04c 🟡；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B15-R4+）：回填 CI；多核/QEMU 真竞争实测；SL-2 一般 borrow（P-384；待 Lead）；GL-11j 批 55+；锁窗口全量门；交 Lead/task-147 独立 verify；D398 等用户项。
| B15-R4 | 2026-12-29 | **GAP-25/GL-11j 批 55：Box 组合 4 O 级**：`b15-r4-box-combinations-opt-levels-2026-12-29.md`——新探针 `b15r4/`（8 `.man` + README）+ 新 `miscompile_probes::b15_r4_box_combinations_opt_levels`：H1 `Box<Option<i64>>`→3；H2 `Option<Box<i64>>`→4；H3 `Box<Result<i64,i64>>`→5；H4 `Vec<Box<i64>>` vec_pop→7；H6 `Box<Pt>`→5；H8 `Box<[i64;3]>`→4；H9 `Box<(i64,i64)>`→5；H10 `Vec<i64>` for 对照→5（8 形×4 O 级、stderr 空）；记录：vec_pop 返回元素值（非 Option）；Vec<Box<i64>> vec_get 不支持；Box<Box<Option<i64>>> 移出非 Copy 不支持；矩阵 JSON `summary.r126` + MD 批 55；**行数 129 不变**；`miscompile_probes` 70→**71/71**；tests 1994→**1995**；evidence OK（129/1999/6/1993/1995）；clippy 0；contract-bi PASS；本轮 `--only` 含全部 8 `.man`+README；**CI：R34 新 success；R15–R26/R28/R30–R32/R34 success；R10–R14 failure 保留；R27/R29/R33/R35/R36/R38/R39/B15-R2/R3 in_progress**；锁 busy 全量门未跑；B15 4/40 | miscompile_probes 71/71；clippy 0；tests 1995；evidence OK（129/1999/6/1993/1995）；borrow 179；矩阵 129 行不变；R-12 11/11 | **CI：R1–R4/R8/R9/R15–R26/R28/R30–R32/R34 success；R10–R14 failure 保留；R27/R29/R33/R35/R36/R38/R39/B15-R2/R3 in_progress；R37/R40/B15-R1 skip**；全量门未跑（锁 busy） | `b15-r4-box-combinations-opt-levels-2026-12-29.md`；`b15r4/` |

## B15-R4（2026-12-29，B15 第四轮；GAP-25/GL-11j 批 55：Box 组合 4 O 级）
- 报告 `b15-r4-box-combinations-opt-levels-2026-12-29.md`；探针 `b15r4/`（8 `.man` + README）；新 `miscompile_probes::b15_r4_box_combinations_opt_levels`（8 形：3/4/5/7/5/4/5/5；4 O 级 stderr 空）。
- 记录：vec_pop 返回元素值（非 Option）；Vec<Box<i64>> vec_get 不支持；Box<Box<Option<i64>>> 移出非 Copy 不支持。
- 矩阵 JSON r126 + MD 批55；行数 129 不变；`miscompile_probes` 70→**71/71**；tests 1994→**1995**；evidence OK（129/1999/6/1993/1995）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：R34 新 success；R1–R4/R8/R9/R15–R26/R28/R30–R32/R34 success；R10–R14 failure 保留；R27/R29/R33/R35/R36/R38/R39/B15-R2/R3 in_progress；R37/R40/B15-R1 skip；门：锁 busy → 全量门未跑；不称 clean；B14 0/40、B15 0/4。
- 状态：**B15 4/40**（D413 连续制）；B13 40/40 自停（clean 0/40）；B9 clean 36/40 不变；IR-83 OPEN；GL-04a/GL-04c 🟡；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B15-R5+）：回填 CI；多核/QEMU 真竞争实测；SL-2 一般 borrow（P-384；待 Lead）；GL-11j 批 56+；锁窗口全量门；交 Lead/task-147 独立 verify；D398 等用户项。


## CI 更正/补记（B15-R4 轮内查询）——**B14-R35 主提交 CI failure（探针缺失）；已由补提交 `19b3afc2` 修复（CI 待回填）**
- 新确认 success：**R33 `cc310a54`、R34 `a4687450`**；**R35 主提交 `1336f02f` → failure（linux-full + windows；arm/ubuntu success）**：`b14_r35_bitwise_shift_opt_levels` panic「归档探针缺失 … b14r35/B1_and_or_xor.man」——因 R35 主提交漏 9 个探针 `.man`（P-401）；**非代码缺陷、非 BI**。
- R35 补提交 **`19b3afc2`**（9 个 `.man`，HEAD 已核 `b14r35/` 10 文件齐）CI **in_progress**（run 52279894954）；**failure 保留不追溯、不重跑**；待补提交 CI 回填（预期绿）。教训：`--only` 列表须含全部新文件（R36/R38/R39/B15-R2/R3/R4 已核 `git ls-tree`）。
