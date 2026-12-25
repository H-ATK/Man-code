# B7 R19 / IR-63 [P0] 独立复核（verify；task-75）：**R19 部分修复**——YA/YB/YC + YD2 拒；**YD（const idx 0）仍 exit0 = 残留 FN**（Rust E0506；R1 K4/YC 拒）；IR-63 **保持 OPEN**；**不给 v40**；P28/D198 对齐 — 2026-12-25 12:0x（D191/D197/D198）

> 触发：Lead task-75（D197 恢复）——B7 R19 收口 `aa2cdc55`；门 1144.4s/1821/0/6/146+QEMU 8/8；CI `51700005618` success；回填 `6ae72c4c`；IR-63 OPEN/P0；v39 63/CLOSED 46/OPEN 8；R20 WIP 未审、不属本任务；R20+ 另批。独立复现（R18 `9cc3add2` 基线 + R19 `aa2cdc55` 临时构建；IR-63 探针；Rust 1.100.1；R-12 11/11；R23–R28 回归；门/CI/回填/范围）；**C+4 不含 R23–R28/B7 R1–R19、冻结/deferred；C+5=A；D193–D196/D197 仅记录**；不碰 R20 WIP/C+4/C+3/C+2/归档；不抢门/锁；不代签/不关闭；不发布/P0 不 waiver/L2。
> **P28 `92502d10` / D198 / Lead D191 / v39**：**IR-63 保持 OPEN [P0]**；**不给 v40**；R19 **部分修复**——YA/YB/YC 3/3 R18 允→R19 拒；YL/YM/YN 3/3 允保持；R18 常量 XA/XB/XAshared/XN 保持拒；R-12 11/11；R23–R28 保持；门/CI/回填/范围/测试核验通过；**但 YD 仍 exit0（残留 FN）**：R18/R19 允 vs Rust E0506 / R1 K4 同形 R18/R19 拒 / R19 YC(idx=1) 拒；R19 报告“YD 安全顺序写/Man push 后根写允许”**不成立**（YD 属 IR-63 族；不新开 IR）；R19 `allow4` 仅反映 R19 行为；**R20 必做 YD**（常量/动态/非直线块；与 R1 K4/Rust/YC 对齐）；**R20 WIP 未审、不属 task-75**；v39 63/CLOSED 46/OPEN 8（P0 4：IR-01/02/03/63；P2 4）。

## 1. 构建（临时独立；不用 target/debug；不碰 R20 WIP/锁）

- **R19 rebuild**：`git archive aa2cdc55` → `C:\tmp\ir63-R19-src` + 独立 target `C:\tmp\ir63-R19-target`；`lanc.exe` 8,105,472B，sha **`268898488857900b07712b3096e3eece384a5e61432208e840f05a3b99d675c3`**；11:48:28。
- **R18 baseline rebuild**：`git archive 9cc3add2` → 独立 target；`lanc.exe` 8,089,600B，sha **`c047f8e9ea7c3b2e8d1a3a6218a8795499ae3090c563004029ea8882ba4af543`**；11:49:10。
- **未用 `target/debug/lanc.exe`**（R20 WIP 构建中；未触碰）；P28 独立构建（R19 `E68F197D…`/R18 `038B853B…`）仅对照；R19 门构建/R-12 报告 sha（`2E0DC7C3…`）仅参照。
- 证据：raw `Man大文件\b7-r19-verify-2026-12-25\`（R19/R18 rebuilds、cases 9、rust-cases 9、JSONs、logs、SHA）；docs `verify-b7-r19-ir63-repro-2026-12-25.{md,json}`、`verify-b7-r19-rust-results.json`、`verify-b7-r19-r12-{r18,r19}.json`、`verify-b7-r19-{r23-ir43,r24-r26,r27,r28,r18}-regression.json`；脚本 `scripts/verify-b7-r19-*`。

## 2. IR-63 探针（9 cases × R18/R19）

| 用例 | 场景 | R18 | **R19** | Rust 1.100.1 | 判定 |
|---|---|---|---|---|---|
| **YA** | 动态 idx q；`sv.v=nv`（释放缓冲） | 允（FN） | **拒**（无法写入 `sv.v`） | E0506（sv.v） | R19 修 |
| **YB** | 动态 idx q；`vec_push(sv.v,&mut z3)` | 允（FN） | **拒**（`sv.v`） | E0499 | R19 修 |
| **YC** | 动态 idx（0/1）q；`z2=6` | 允（FN） | **拒**（`z2`） | E0506（z2） | R19 修 |
| **YD** | const idx 0 q；`z2=6` | **允** | **允（残留 FN）** | **E0506（z2）** | **未修；与 R1 K4/YC 不一致** |
| YD2（额外变体） | 条件赋值恒 0（非直线块）q；`z2=6` | 允（额外 FN） | **拒**（`z2`） | E0506（z2） | R19 已修该变体 |
| YL | 动态 q 正常读写 | 允 | 允 | rc0 | 符合 |
| YM | 变更其它 Vec | 允 | 允 | rc0 | 符合 |
| YN | q 不再用→直接 push（NLL） | 允 | 允 | rc0 | 符合 |
| **R1 K4 control** | 直接 `q=&mut *sv.v[0]`；写 `z2` | 拒 | **拒** | E0506（z2） | 既有拒；与 YD 对照 |

- 汇总：**R18 基线 FN 3（YA/YB/YC）+ 额外 YD2**；**R19 修 YA/YB/YC（3/3 拒）+ YD2**；**YD（const idx 0）R18/R19 均允 = 残留 FN**（Rust E0506；R1 K4 控 R18/R19 拒；YC 拒）；YL/YM/YN 3/3 允；R1 K4 控拒。→ **R19 部分修复；IR-63 保持 OPEN；R20 必做 YD**。
- **R19 报告/`allow4` 口径更正（P28/D198）**：R19 §3/§6“YD 按 Man push 后根写允许/安全顺序写”不成立；同形 R1 K4 R18/R19 拒、Rust E0506、YC 拒 → YD 为不一致残留（宽松方向→FN）；R19 测试实际 3 拒+3 允（不含 YD）；`allow4` 仅反映 R19 行为；YD 属 IR-63 族、不新开 IR。
- R19 测试：`borrow_soundness` **89/89 passed**（16.29s；`dynamic_vec_get_reborrow_container_mutation_rejected` 3 拒+3 允，不含 YD）；总测试 **1821**；evidence 1825/6/1819/1821。

## 3. Rust 对照（rustc 1.100.1；9 例：6 拒 rc=1 + 3 允 rc=0）

- **拒**：YA E0506（sv.v）、YB E0499、YC E0506（z2）、**YD E0506（z2）**、**YD2 E0506（z2）**、**R1 K4 E0506（z2）**。
- **允**：YL、YM、YN rc0。
- **关键**：**YD 的 Rust 等价 E0506 拒**（Man R18/R19 允）→ 残留 FN 的独立对照；R1 K4 同形 Rust E0506（与 R18/R19 拒一致）；YC Rust E0506（与 R19 拒一致）；故 YD 与 R1 K4/Rust/YC 不一致，R19 报告“YD 安全顺序写”不成立（P28/D198 对齐）。

## 4. 回归（R-12 / R23–R28 / R18 54 探针 / R19 测试）

- **R-12 11/11**：R18 rebuild 11/11；R19 rebuild 11/11（`verify-b7-r19-r12-{r18,r19}.json`）。
- **R23–R28 回归 on R19**：IR-43（C1–C3/L1 拒、A/B 对照、无 FN）；R24–R26（R25 9/9、13/13 对照、R24 回归、N5 4/4）；R27（5/5、allow5、M1c/q-live 保守）；R28（8/8+2/2、R1b 旧 z 允、4/4 对照、旧 z 条件 2/2 拒）。
- **B7 R1–R18 回归 on R19**：task-72 的 **54 探针全部与 R18 期望一致（54/54，0 mismatch）**（含 IR-62 XA/XB/XN；R1 K4 控另见 §2）；R18 常量下标 XA/XB/XAshared/XN 保持拒（R19 测试 89/89 含 XAshared）。
- **R19 `borrow_soundness` 89/89**；总 1821。

## 5. R19 门 / CI / 回填 / 范围

- **范围**：`git diff 9cc3add2 aa2cdc55 -- crates/` 仅 `crates/l-borrow/src/check.rs`（+70）与 `crates/lanc/tests/borrow_soundness.rs`（+68）（2 文件 +136/-2；+1 测试；borrow 88→89；总 1820→1821）；无其它 crates/Cargo/CI；commit 12 文件。
- **门**：**08:54:09–09:13:13；1144.4s ≈19.1min；exit 0；1821 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；QUALITY GATE PASSED；EVIDENCE COUNTS OK；docs Step PASS；孤儿 0**；尝试1 通过；**窗口含 Lead D190/token-slim/docs WIP（非静默记录；P28 注）**；verify 未重跑（不抢门/锁；R20 WIP 构建中）。
- **CI**：**`aa2cdc55` run `51700005618` = completed/success**（GitHub API 实查；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`；**release 未触发**；`releases=[]`）。
- **回填**：**`6ae72c4c` docs-only**（8 文件：HANDOFF/KNOWN_PITFALLS/ir-63 r19 doc/B7 ledger/manifest/Gate/17/21；无 crates/CI/scripts；含 IR-63 OPEN/v39 登记 + CI 回填 + R19 收口后暂停 D191 记录）。
- **C+4**：`7539ff37` 为 R19 祖先；R19 非其祖先 → **C+4 不含 R23–R28/B7 R1–R19**；冻结留档/不验收/不重打/不发布/final DEFERRED；**C+5=A**；C+3/C+2 不动；R20 HOLD。

## 6. P28 / D198 / D197 / 状态

- **P28 `92502d10` / D198**：**IR-63 保持 OPEN [P0]；不给 v40；v39 不变**；R19 部分修复；**YD 残留 FN**；R20 必做 YD；R19 报告/`allow4` 口径更正；R19 门/CI/回填/范围/测试核验通过；verify 独立结论与 P28 一致（YA/YB/YC 修；YD 残留；Rust E0506；R1 K4/YC 拒；YL/YM/YN 允）。
- **D197**：恢复全部工作（B7 R20–R40；verify/docs/P28/repair）；R19 收口；R20 WIP；D193–D196 仅记录（Pure 26/27 v0.1 未实现/未冻结，不属本任务）。
- **状态/边界**：**IR-63 OPEN [P0]**；**R20 必做 YD**（const/dynamic/non-straight-block；R1 K4/Rust/YC 对齐）；**R20 WIP（check.rs+borrow_soundness.rs；cargo/cargo-fmt 11:51）未审、不属 task-75（未触碰/未构建）**；**R20+ 另批；P29 R20–R24 待派**；D185/D186 白帽可选组件仅记录；D179/D180/GAP-35 OPEN；不发布/P0 不 waiver/L2；verify 不代签/不关闭；v39 63/CLOSED 46/OPEN 8（P0 4：IR-01/02/03/63；P2 4）；GAP-03/GL-11c/GAP-07/25 OPEN；Gate-L 未过；1.0 未完成。
- **限制**：R18/R19 临时 debug 构建（sha 与门构建不同）；R19 门未由 verify 重跑（不抢门/锁；R20 WIP 构建中）；representative probes 9（R19 报告 3+3 不含 YD；YD2 为 verify 额外变体；P28 YD 变体亦残留）；Rust 等价翻译；单次/非 fuzz/非物理；R20 WIP/IR-64 未审。
- **待**：R20 修 YD（mainline）；P29/R20+ 独立复核另批；IR-63 关闭待 R20 复核（independent/Lead）；C+4 冻结；D179/D180/GAP-35；repair task-62 待窗口；**不代签/不发布/P0 不 waiver/L2**。
