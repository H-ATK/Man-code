# 主线 B13 台账（2026-12-27 起；新批 40 轮 B13 R1–R40；用户“继续。然后重开40轮。每轮结束后自动下一轮。”；新 goal `goal-822e53f0-6505-4d69-8b26-fbc6a62b790b` roundsStarted 0）

> **B13 新批**：用户 2026-12-27 23:0x 指令重开 40 轮；旧 B12 goal 已清除（无当前 goal；无待发送轮次；scheduled tasks 空；无运行中 job）；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留；不续；不混入）**；B13 非 B12/B11/B10/B9；B9 40/40 收口、clean 36/40（D355）不变；IR-83 [P0] OPEN；GL-07 已 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）；D363/D365 每轮单次推送；D366/D367 不欠 $300（net $0）/public 免费/可能计费先报用户；无发布；P0 不 waiver；L2；不预判 v57；不宣称 Gate-L/1.0 完成。**B13-R1 基线**：borrow 179；测试 1932→1933；矩阵 125 行（CLOSED 91 / FIXED 23 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3）；miscompile 25→26/26；binary sha `F06F183293A64A27`。

| 轮 | 日期 | 内容 | 验证/计数 | 门/CI | 备注/路径 |
|---|---|---|---|---|---|
| B13-R1 | 2026-12-27 | **GAP-25/GL-11j 批 15（嵌套字段链 drop 4 O 级）**：新 `miscompile_probes::b13_r1_drop_nested_chain_opt_levels`——O1 `drop(o.p.b); o.k`→**3**；O2 `drop(o.p.b.s); o.p.k + o.k`→**5**；O3 `drop(*o.p.b); o.k`→**3**（3 允许×4 O 级、stderr 空）；拒：O5 `drop(o.p.b.s); drop(o.p.b)` / O6 `drop(o.p.b.s); drop(o)` → E-USE-AFTER-MOVE（Rust E0382 同）；O7 `drop(*r)`（r: &mut Box<Q>；E0507）→ E-DROP-REF；边界 O4 `**o.p.b` → E-TYPE-MISMATCH（写法错误：`o.p.b` 仅一层 Box）；`miscompile_probes` 25→**26/26**；总测试 1932→**1933**；R-12 11/11（sha `F06F183293A64A27`）；示例 19 正确；clippy 0；evidence OK（129/1937/6/1931/1933）；矩阵 125 行不变；探针 `b13r1/`；**CI：R28/B11-R1/R2/R3 4/4 success；B11-R4/R5/R6、B12-R1 in_progress**；**D363/D365 单次推送** | miscompile_probes 26/26；R-12 11/11；示例 19 正确；clippy 0；evidence OK（129/1937/6/1931/1933）；**CI：R28/B11-R1/R2/R3 4/4；B11-R4/R5/R6、B12-R1 in_progress；B13-R1 待** | 全量门待锁窗口 | 报告 `b13-r1-nested-chain-drop-2026-12-27.md`；探针 `b13r1/`；提交哈希见 git log |
| B13-R2 | 2026-12-27 | **GAP-25/GL-11j 批 16（R46/B10-R6 `drop(p.s)` 字段析构 4 O 级运行值）**：新 `miscompile_probes::b13_r2_drop_field_opt_levels`——F1 `drop(p.s); p.k`→**1**；F2 `drop(o.p.s); len(o.z)`→**2**；F3 `if c { drop(p.s) }; p.k`（c=true）→**7**；F4 `vec_push(v.v, 1); drop(v.v); v.k`→**7**（4 形状×4 O 级、stderr 空）；`miscompile_probes` 26→**27/27**；总测试 1933→**1934**；R-12 11/11（sha `F06F183293A64A27`）；示例 19 正确；clippy 0；evidence OK（129/1938/6/1932/1934）；矩阵 125 行不变；探针 `b13r2/`；**CI：R28/B11-R1/R2/R3 4/4 success；B11-R4/R5/R6、B12-R1、B13-R1 in_progress**；**D363/D365 单次推送** | miscompile_probes 27/27；R-12 11/11；示例 19 正确；clippy 0；evidence OK（129/1938/6/1932/1934）；**CI：R28/B11-R1/R2/R3 4/4；B11-R4/R5/R6、B12-R1、B13-R1 in_progress；B13-R2 待** | 全量门待锁窗口 | 报告 `b13-r2-drop-field-opt-levels-2026-12-27.md`；探针 `b13r2/`；提交哈希见 git log |
| B13-R3 | 2026-12-27 | **GL-04c 语言层评估（docs/research only；不改实现；不关闭 GL-04c）**：报告 `docs/l9.5/gl-04c-language-layer-assessment-2026-12-27.md`——已落（证据索引）：原子/内存序校验（atomics.rs 6）、ISR-1..9+E-ISR-INDIRECT/E-ISR-EXTERN、`CriticalSection` 令牌/RAII/E-CS-EFFECT、`Shared<T>` 令牌门控（含纯数据枚举）、`Send`/`Sync` 类型级（send_sync.rs 10）+ 不可变 static 强制；未落：`SpinLock`/`Mutex`/`Once`、线程 API/跨上下文 `Send` 强制、`Cell`/`RefCell`、SMP（`-smp 2` 仍 0）/litmus、happens-before 接入借用检查、ARM QEMU 验；分级：core 单轮（GL-04a/GL-11j/GAP-25/GAP-03）vs 需 Lead 设计 vs 需硬件/QEMU；无代码/测试改动（tests 1934 不变、miscompile 27/27、borrow 179、矩阵 125 行不变）；**docs/state-only → `[skip ci]`（D363）**；CI 回填：R28/B11-R1/R2/R3 4/4；B11-R4..R6、B12-R1、B13-R1/R2 in_progress | 无代码改动；报告/证据索引完成；CI 回填同上 | 全量门待锁窗口；本轮 docs-only 不触发 CI | 报告 `gl-04c-language-layer-assessment-2026-12-27.md`；矩阵 `summary.r78`；提交哈希见 git log |
| B13-R4 | 2026-12-27 | **GAP-25/GL-11j 批 17（Box 根上的字段链 drop 4 O 级）**：新 `miscompile_probes::b13_r3_boxroot_chain_drop_opt_levels`——G1 `drop(p.b); p.k`→**2**；G2 `drop(p.b.s); p.k + 1`→**3**；G3 `drop(*p.b); p.k`→**2**；G4 `drop(p)`→**5**（4 允许×4 O 级、stderr 空）；G5 `drop(p.b); p.b.n` → E-USE-AFTER-MOVE；`miscompile_probes` 27→**28/28**；总测试 1934→**1935**；R-12 11/11（sha `F06F183293A64A27`）；示例 19 正确；clippy 0；evidence OK（129/1939/6/1933/1935）；矩阵 125 行不变；探针 `b13r3/`；**CI：B11-R4/R5/R6 4/4 success；B12-R1、B13-R1/R2 in_progress**；**D363/D365 单次推送** | miscompile_probes 28/28；R-12 11/11；示例 19 正确；clippy 0；evidence OK（129/1939/6/1933/1935）；**CI：B11-R4/R5/R6 4/4；B12-R1、B13-R1/R2 in_progress；B13-R4 待** | 全量门待锁窗口 | 报告 `b13-r4-boxroot-chain-drop-2026-12-27.md`；探针 `b13r3/`；提交哈希见 git log |

## B13-R1（2026-12-27，B13 新批第一轮；GAP-25/GL-11j 批 15；嵌套字段链 drop 4 O 级）
- 新 `b13_r1_drop_nested_chain_opt_levels`：O1=3/O2=5/O3=3（3 允许×4 O 级、stderr 空）；O5/O6→E-USE-AFTER-MOVE；O7→E-DROP-REF；O4 `**o.p.b` → E-TYPE-MISMATCH（写法错误，非缺陷）；`miscompile_probes` 25→**26/26**。
- 探针 `p36-rust-diff-probes/b13r1/`（O1–O7 + README）。
- 测试/计数：总测试 1932→**1933**；borrow 179 不变；R-12 11/11（sha `F06F183293A64A27`）；示例 19 正确；clippy 0；evidence OK（129/1937/6/1931/1933）。
- CI：R1–R19、R21 4/4；R20 docs-only [skip ci]；R22–R27 4/4 success；**R28 4/4；B11-R1 4/4；B11-R2 4/4；B11-R3 4/4**；B11-R4 `b580d0c9`、B11-R5 `7603e24f`、B11-R6 `24824720`、B12-R1 `2e43089e` in_progress；B13-R1 待；`241cd7dd`（非主线）failure 如实。
- 状态：**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）**；**B13 1/40**；非 B9；B9 clean 36/40（D355）不变；IR-83 OPEN；GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。
- 全量门：ai-write.lock 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify。
- 后续（B13-R2+）：GAP-25 批 16 / GL-04a 收尾 → GAP-03 → GAP-07/GL-04d → GL-04c → GL-11j；全量门锁窗口；每轮单次推送+CI。

## B13-R2（2026-12-27，B13 第二轮；GAP-25/GL-11j 批 16；R46 drop 字段 4 O 级运行值）
- 新 `b13_r2_drop_field_opt_levels`：F1 `drop(p.s); p.k`→**1**；F2 `drop(o.p.s); len(o.z)`→**2**；F3 `if c { drop(p.s) }; p.k`（c=true）→**7**；F4 `vec_push(v.v, 1); drop(v.v); v.k`→**7**（4 形状×4 O 级、stderr 空）；`miscompile_probes` 26→**27/27**。
- 测试/计数：总测试 1933→**1934**；borrow 179 不变；R-12 11/11（sha `F06F183293A64A27`）；示例 19 正确；clippy 0；evidence OK（129/1938/6/1932/1934）。
- 矩阵：125 行不变（`CLOSED 91 / FIXED 23 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`）；`summary.r77`；探针 `b13r2/`（F1–F4 + README）。
- CI 回填：R1–R19、R21 4/4；R20 docs-only [skip ci]；R22–R27 4/4 success；**R28 4/4；B11-R1 4/4；B11-R2 4/4；B11-R3 4/4**；B11-R4 `b580d0c9`、B11-R5 `7603e24f`、B11-R6 `24824720`、B12-R1 `2e43089e`、B13-R1 `34efe10e` in_progress；B13-R2 待；`241cd7dd`（非主线）failure 如实。
- 全量门：ai-write.lock 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify。
- 状态：**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）**；**B13 2/40**；非 B9；B9 clean 36/40（D355）不变；IR-83 [P0] OPEN；GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## B13-R3（2026-12-27，B13 第三轮；GL-04c 语言层评估；docs/research only；不关闭 GL-04c）
- 报告：`docs/l9.5/gl-04c-language-layer-assessment-2026-12-27.md`（已落/未落/可行性分级/证据索引）。
- 结论：GL-04c 未完成；`SpinLock`/`Mutex`/`Once`、线程 API/跨上下文 `Send`、`Cell`/`RefCell`、SMP/litmus、happens-before 接入借用检查、ARM QEMU 验均未落（需 Lead 设计或硬件/QEMU 波次）；B13 core 后续优先 GL-04a 收尾/GL-11j/GAP-25/GAP-03。
- 无代码/测试改动：tests 1934 不变；miscompile 27/27、borrow 179 不变；R-12 11/11（沿用）；矩阵 125 行不变（`summary.r78`）。
- **docs/state-only → commit `[skip ci]`（D363）**；CI 回填：R1–R19、R21 4/4；R20 docs-only [skip ci]；R22–R27 4/4 success；**R28 4/4；B11-R1/R2/R3 4/4**；B11-R4 `b580d0c9`、B11-R5 `7603e24f`、B11-R6 `24824720`、B12-R1 `2e43089e`、B13-R1 `34efe10e`、B13-R2 `8653e167` in_progress；B13-R3 docs-only skip；`241cd7dd`（非主线）failure 如实。
- 全量门：ai-write.lock 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；GL-04c/B13 clean 待全量门+CI+verify。
- 状态：**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）**；**B13 3/40**；非 B9；B9 clean 36/40（D355）不变；IR-83 [P0] OPEN；**GL-04c 🟡 未完成（不关闭）**；GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## B13-R4（2026-12-27，B13 第四轮；GAP-25/GL-11j 批 17；Box 根字段链 drop 4 O 级）
- 新 `b13_r3_boxroot_chain_drop_opt_levels`：G1 `drop(p.b); p.k`→**2**；G2 `drop(p.b.s); p.k + 1`→**3**；G3 `drop(*p.b); p.k`→**2**；G4 `drop(p)`→**5**（4 允许×4 O 级、stderr 空）；G5 `drop(p.b); p.b.n` → E-USE-AFTER-MOVE；`miscompile_probes` 27→**28/28**。
- 测试/计数：总测试 1934→**1935**；borrow 179 不变；R-12 11/11（sha `F06F183293A64A27`）；示例 19 正确；clippy 0；evidence OK（129/1939/6/1933/1935）。
- 矩阵：125 行不变（`CLOSED 91 / FIXED 23 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`）；`summary.r79`；探针 `b13r3/`（G1–G5 + README）。
- CI 回填：R1–R19、R21 4/4；R20 docs-only [skip ci]；R22–R27 4/4 success；**R28 4/4；B11-R1/R2/R3 4/4；B11-R4 `b580d0c9`、B11-R5 `7603e24f`、B11-R6 `24824720` 4/4 success**；B12-R1 `2e43089e`、B13-R1 `34efe10e`、B13-R2 `8653e167` in_progress；B13-R3 docs-only skip；B13-R4 待；`241cd7dd`（非主线）failure 如实。
- 全量门：ai-write.lock 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify。
- 状态：**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不混入）**；**B13 4/40**；非 B9；B9 clean 36/40（D355）不变；IR-83 [P0] OPEN；GL-04c 🟡 未完成（不关闭）；GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。
