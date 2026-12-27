# GL-04a / GL-11i Drop・RAII 收尾评估（B13-R11；docs/research；不改实现）——已落（字段/临时/Box/deref 显式 drop、部分移动、重初始化、mem_replace/swap、drop 标志）vs 未落（用户自定义 `Drop` trait、泛型 move、panic=abort 清理规则、C12 未验证、E5/E6 生命周期）；**GL-04a 未完成、不关闭**——2026-12-27

> **状态（B13-R11，2026-12-27 23:0x）**：B13 第十一轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）**；**本轮 docs/research only（无代码/测试改动；docs/state-only → `[skip ci]`，D363）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）**；**GL-04c 🟡 未完成（M1 spec v2 `eefb0cbb`；task-147 待排期）**；**GL-04a 未完成（本评估不改变状态、不关闭、不新开 IR/P0 族）**；**D363/D365**：单次推送；**D366/D367**：public 免费、无计费动作；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 0. 一句话结论
**GL-04a（Drop/移动/部分移动/初始化/RAII）语言层的「显式 drop + 部分移动/重初始化 + drop 标志 + replace/swap」主体已落并有多轮验证（A53/A62/A63/A64/A68 FIXED；C1–C22/E1–E4/E7 CLOSED），但 GL-11i 明列的「用户自定义 `Drop` trait、泛型 move、panic=abort 清理规则」未实现，C12 复杂循环重初始化未验证，E5/E6 返回引用受 v1 无生命周期限制（GAP-03）；→ GL-04a 未完成、不关闭。** 本轮只交付评估与证据索引（零实现改动、零新 IR/P0）。

## 1. 已落（证据：矩阵 `docs/l9.5/p36-rust-diff-matrix-2026-12-27.json`、探针 `p36-rust-diff-probes/`、`docs/l9.5/b1*-r*.md`）
| 项 | 状态 | 证据（测试/行） |
|---|---|---|
| 显式 `drop` 整根/字段（`drop(s)`、`drop(p.s)`、`drop(o.p.s)`、`drop(v.v)`、条件 drop） | CLOSED B10-R6 | A53 CLOSED；`drop_frontend`、`field_moves`、`init_flow`；4 O 级 `b13_r2_drop_field_opt_levels`（R77） |
| 临时自有聚合/字段 `drop`（`drop(P(..).s)`、`drop(P(..))`、`drop(string_from(..))`） | FIXED B11-R2（R70） | A62 FIXED；`drop_temporary_owned_values_b11r2`；4 O 级 `b11_r5_gl04a_drop_opt_levels` |
| 经 Box 字段 `drop`（`drop(p.b.s)`、`drop(b.s)`、`drop(o.p.b.s)`） | FIXED B11-R3（R71） | A63 FIXED；`drop_box_field_b11r3`；b11r2 更新 |
| Box 解引用移动 `drop(*b)`（= drop(Box)：free+析构+标记 moved）；嵌套 Box/Box 元组字段 | FIXED B11-R4（R72） | A64 FIXED；`drop_box_deref_b11r4`；`b11_r6_nested_box_drop`（4 O 级 + MIR free） |
| 嵌套字段链 / Box 根字段链 drop（`o.p.b`、`o.p.b.s`、`*o.p.b`、`p: Box<P>`） | 验证（GAP-25 批 15/17） | `b13_r1_drop_nested_chain_opt_levels`、`b13_r3_boxroot_chain_drop_opt_levels`（4 O 级） |
| `mem_replace`/`mem_swap` 目标形状（局部/字段/`*r`/`arr[i]`/Box 字段/`*b`）+ 自别名拒 | 验证（GAP-25 批 14） | `b12_r1_mem_replace_swap_opt_levels`（8 允×4 O 级 + M9 拒） |
| 赋值/替换旧值析构、`*r` replace/swap、引用值 replace/swap | CLOSED（R7/R10/B3-R2） | `replace_drop.rs`、`replace_swap.rs`；矩阵 C1–C11 等 |
| 部分移动/字段跟踪/重初始化/分支循环/闭包 env 部分移出 | CLOSED（C1–C22、E1–E4、E7） | 矩阵行 C1–C22（C12 除外）、E1–E4/E7；`field_moves`、`init_flow`、`partial_init`、`closure_owned_capture` |
| 初始化分析（跨分支/循环 may-init、字段级、条件 return 恢复） | CLOSED（R8/R9/B2-R4/B3） | `init_flow` 11/11；drop 标志 `<drop-flag:#根:名>`（B2-R4） |
| owned enum `match` 绑定/drop（R31/R39） | CLOSED/FIXED | `enum_drop.rs`、`borrow_soundness` |
| Never 相关 drop/条件（`drop(dive())`、`if`/`while` 条件 Never、元组元素 Never、`match` 对象 Never） | FIXED B13-R5/R6/R8/R9 | A65/A66/A67/A68；`b13_r5`–`b13_r8` 测试（4 O 级 emit-ir） |
| 显式拒绝（与 Rust 一致，非缺口）：下标字段 E0508、经 `&mut`/`&` 字段 E0507、`drop(*r)`（&mut）/`drop(*rb)`（&Box）、部分移出后整根/整 Box 再用（E-USE-AFTER-MOVE）、`drop` Copy/unit（E-DROP-COPY，Man 策略） | 保持 | `drop_frontend` 13/13；`b13r7` D4–D6；`b13r6` K4/K5（literal Never 保守） |

## 2. 未落/差距（GL-11i / GL-04a 目标对照）
| 缺口 | 现状 | 需要的层面 |
|---|---|---|
| **用户自定义 `Drop` trait（`impl Drop for T`）** | **未实现**：GL-11i 明列目标；代码中无 Man 级 trait/impl Drop（`Drop` 仅出现在 checklist；Rust 侧 `impl Drop` 是测试 harness）；`needs_drop` 内建递归仅覆盖 String/Vec/Box/聚合/枚举 | 语法/trait 系统 + 析构 glue 生成 + 约束设计（不能 drop 中 panic/分配等）→ **需 Lead 设计草案**（多 crate） |
| **泛型 move** | **未做**（依赖 GL-04b 用户泛型：单态化/mangling 未做） | GL-04b 泛型（P1；多 crate） |
| **panic=abort 清理规则** | **未实现/未验证**：GL-11i 目标；无 `panic=abort` 模式/清理规则文档与测试（当前 panic 路径 = trap/`Panic` 块，无 unwind 清理） | 运行时/ABI 设计（与 panic 策略联动）→ Lead |
| **pattern binding**（广义） | 部分：owned enum `match` 绑定/drop 已落（R31/R39）；惯用 `match` 绑定/穷尽/guard 的广义规则未系统收口（R39 后仍有 A47 类保守） | 与 GL-04b/模式系统一起收 → Lead |
| **C12 复杂/循环内重初始化组合** | **UNVERIFIED/保守**（矩阵 C12；冻结→R41+ 或抽验） | 可作 core 单轮抽验（新增探针/差分） |
| **E5/E6：返回 `&mut`/含引用聚合/共享引用** | **GAP-03**（v1 无生命周期；非 FN；不写成已实现） | GL-11b NLL/GAP-29（生命周期）；非 core 单轮 |
| **B6/B13/B14 冻结 FP** | 保守（Vec/place 结构改造；需 Lead 授权） | Lead 授权 + 结构改造 |
| **C23/C23b/A32 FN-DIFF** | rustc 保守差异；运行时安全；Lead D329/D330 接受文档化不修 | 不修（记录） |
| **literal 模式对 Never** | 保守拒（Rust 允但 unreachable 警告；R83 K4/K5） | 低价值；另记 |
| **`drop` Copy 值** | Man 策略 E-DROP-COPY（Rust 允）；`drop(dive())` 已按 Never 特例放开（A68） | 政策保持（不改成 Rust 全允） |

## 3. 分级与建议（供 Lead；非承诺）
- **可作 core 单轮（无需新设计）**：C12 抽验（复杂/循环内重初始化差分探针）；GL-11j/GAP-25 后续批（错编译检测）；GL-04a 已验证形状的增量边界（Rust 允而 Man 保守的剩余小项，若有）。
- **需 Lead 设计/立项（B13 core 不自行开）**：**用户自定义 `Drop` trait**（语法/语义/约束/与 needs_drop 关系）；**panic=abort 清理规则**；泛型 move（GL-04b）；pattern binding 广义规则。
- **需 GL-11b（NLL/生命周期）**：E5/E6 返回引用类。
- **建议**：GL-04a 状态保持「部分（未完成、不关闭）」；如 Lead 决定推进收尾，先立 `Drop` trait / `panic=abort` 设计草案（同 GL-04c M1 方式：spec v2 + spikes），实现待排期；在此之前 B13 主线继续 GL-11j/GAP-25 与可抽验项。

## 4. 边界与验证
- **docs/research only**：无代码/测试改动；tests **1939** 不变（1943/6/1937/1939）；矩阵 **129 行不变**（`CLOSED 91 / FIXED 27 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`）；`summary.r86`；探针无新增；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）。
- **CI**：本轮 docs-only → commit 带 **`[skip ci]`**（D363；不触发 4-job）。CI 回填（本轮前查询）：B13-R8 `ff669477`、B13-R9 `5cb876a2`、B13-R10 `a1219a36` 均 in_progress；B13-R6 `aea72f2a` 4/4；c7bdeca7 4/4；R28/B11-R1..R6/B12-R1/B13-R1/R2/R4/R5 4/4；`241cd7dd` failure 如实；Lead 并行 `86c22712` in_progress。
- **不**关闭 GL-04a/GL-11i/GL-04c/IR-83；不新开 IR/P0 族；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；不预判 v57。
- **后续（B13-R12+）**：C12 抽验或 GL-11j 批 18；GL-04a 设计项（Drop trait/panic=abort）待 Lead 裁定；全量门锁窗口；CI 回填 B13-R8/R9/R10。
