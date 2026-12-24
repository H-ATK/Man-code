# IR-47 [P0] 独立复核（verify；task-69）：R27 基线 FN 10 例（必需 8 + 额外 2）；R1b 旧 z（带 q）R27 拒（=Rust 带 q、非 FP）→ R28 `110b9d2b` 必需 8/8 + 额外 2/2 拒、R1b 旧 z 允；R1 旧 z 与 Rust 差异/P26 对齐；R23–R27 回归/R-12 11/11/Rust E0506；P26 → **CLOSED_BY_REVIEW（v36）**；R28 clean — 2026-12-24 21:4x（D187/D188）

> 触发：Lead task-69——R28 `110b9d2b` 修复新 P0 **IR-47 [P0] OPEN**（元素/引用槽赋值 + 条件引用字段直接 `&mut`；R27 基线 `a45b1880`；D187 `5fccdcb0`；v35 47/OPEN 8，P0 4 含 IR-47）；独立复现 R27 基线 FN → R28 修复；核对 R1b 旧 z（带 q）保守/语义差异；核 R28 门/CI `51592276033`/回填 `2876e8a7`/范围；**C+4 不含 R23–R28、仍冻结/deferred；C+5=A；D185/D186 白帽可选组件仅记录**；不碰 R28/B7 R1 WIP/C+4/C+3/C+2/归档；不抢门/锁；不代签/不关闭 IR-47；不发布/P0 不 waiver/L2。
> 独立 P26（`80d14220`；21:3x；v36）与 verify 独立结论一致：**IR-47 → CLOSED_BY_REVIEW（P0；fix=R28 `110b9d2b`；CI `51592276033`；回填 `2876e8a7`）**；R27 基线 FN 8 例（R1 写 x；Q4b 写 x、写 else y；R2b 写 x；R3b 写 else y；R5b/R6 写 x；Q5b 写 else y）→ R28 全拒；Rust E0506；**R1 旧 z（带 q）：R27 拒 / R28 允 / Rust 带 q 拒（无 q 三者允）**；**Q4b/Q5b 条件旧 z 三者均拒**；**Q4b else y 独立 0→1**；R28 测试 7 拒+3 允；**v36：47 发现 / CLOSED_BY_REVIEW 31 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；P2 4）；R28 clean；B6 中止 R28/40 → B7 R1–R40（B7 R1 WIP 未审）**。

## 1. 构建/环境（临时独立构建；不用 target/debug；不碰 R28/B7 WIP/锁）

- **R28 rebuild**：`git archive 110b9d2b` → `C:\tmp\ir47-r28-src`；独立 target `C:\tmp\ir47-r28-target`；`cargo build --offline -p lanc`（50s）；二进制 `lanc.exe` 7,951,360B，sha256 **`ce4b03b86979ddd7adc7dee6b3193bb8e0f592afc1f0a6472ff50e7ab5472b7e`**，21:27:13；`lanc 0.1.0; LLVM 23.1.7`。
- **R27 baseline rebuild**：`git archive a45b1880` → 独立 target；二进制 7,918,592B，sha256 **`badbd8dd6ba4d061d25ab9c509393124dd9051ccb67ef6fcb5fe0074dc73ac4b`**，21:27:51。
- **未用 `target/debug/lanc.exe`**（主线/B7 WIP 构建；未触碰）；R28 门构建/R-12 报告 sha `F1A44A1D…` 仅参考；P26 独立构建 `73A21E14…`/`6C9D8336…` 仅对照。
- 环境：Windows 11；rustc 1.100.1；cargo offline；临时目录/独立 target；只读源；不抢门/锁。
- 证据：raw `Man大文件\ir47-verify-2026-12-24\`（R28/R27 rebuild、cases 17、rust-cases 17、rust-results、R12 r28/r27、R23/R24–R26/R27 回归、R28 tests/build logs、SHA256SUMS）；docs `verify-ir47-repro-2026-12-24.{md,json}`、`verify-ir47-r12-{r28,r27}.json`、`verify-ir47-r23-ir43-regression.json`、`verify-ir47-r24-r26-regression.json`、`verify-ir47-r27-regression.json`、`verify-ir47-rust-results.json`；脚本 `scripts/verify-ir47-repro.ps1`、`scripts/verify-ir47-cases/`（17）、`scripts/verify-ir47-rust-cases/`（17）。

## 2. R28 vs R27（IR-47 探针；`scripts/verify-ir47-repro.ps1`）

| 探针 | 场景 | R27 baseline | **R28 rebuild** | Rust 1.100.1 | 判定 |
|---|---|---|---|---|---|
| **R1** | 直写 Vec 槽 `sv.v[0]=&mut x`；写新 x | exit 0（FN） | **exit 1 拒**（x） | E0506 | R27 FN；R28 修 |
| **R1b** | 直写 Vec 槽；写旧 z（q 活跃） | exit 1 拒（=Rust 带 q；非 FP） | **exit 0 允** | **E0506（带 q 拒）** | R27 与 Rust 带 q 一致；R28 允（语义安全；宽松方向，不与 Rust 带 q 对齐；P26 保守/语义差异、不新开 IR；无 q 三者允） |
| **Q4b x** | 条件 Vec 槽（x/y）；写 x | exit 0（FN） | **exit 1 拒**（x） | E0506 | R27 FN；R28 修 |
| **Q4b y（else）** | 条件 Vec 槽；写 else y（P26 独立补测） | **exit 0** | **exit 1 拒**（y） | E0506 | 0→1；P26 对齐 |
| Q4b 仅 `*q` / q 死后 | 对照 | exit 0 | **exit 0 允** | rc=0 | AS_EXPECTED |
| Q4b 旧 z（q 活跃） | 条件元素旧值 | exit 1 拒 | **exit 1 拒** | E0506 | **三者均拒**（P26 对齐） |
| **R3b y（else）** | 条件数组槽（x/y）；写 else y | exit 0（FN） | **exit 1 拒**（y） | E0506 | R27 FN；R28 修 |
| R3b x（额外分支） | 条件数组槽；写 x | exit 0（FN） | **exit 1 拒**（x） | E0506 | 额外覆盖；R28 修 |
| **R2b** | 直写数组槽 `sc.a[0]=&mut x`；写 x | exit 0（FN） | **exit 1 拒**（x） | E0506 | R27 FN；R28 修 |
| **R5b** | 条件元素槽 `= r`（引用局部）；写 x | exit 0（FN） | **exit 1 拒**（x） | E0506 | R27 FN；R28 修 |
| **R6** | 直写元素槽 `= r`；写 x | exit 0（FN） | **exit 1 拒**（x） | E0506 | R27 FN；R28 修 |
| **Q5b y（else）** | 条件引用字段直接 `&mut`；写 else y | exit 0（FN） | **exit 1 拒**（y） | E0506 | R27 FN；R28 修 |
| Q5b x（额外分支） | 条件引用字段；写 x | exit 0（FN） | **exit 1 拒**（x） | E0506 | 额外覆盖；R28 修 |
| Q5b 仅 `*q` / q 死后 | 对照 | exit 0 | **exit 0 允** | rc=0 | AS_EXPECTED |
| Q5b 旧 z（q 活跃） | 条件引用字段旧值 | exit 1 拒 | **exit 1 拒** | E0506 | **三者均拒**（P26 对齐） |

- 汇总：**R27 基线 FN = 必需 8 例**（R1 x、Q4b x、Q4b else y、R3b else y、R2b x、R5b x、R6 x、Q5b else y）+ **额外 2 例**（R3b x、Q5b x）= **10 例 exit0**；**R27 旧 z 拒（=Rust 带 q；非 FP）**；R28 **必需 8/8 拒 + 额外 2/2 拒**（E-BORROW-CONFLICT 对应 x/y/x/z）；**R1b 旧 z 允**（语义安全；宽松方向；P26 记录）；**Q4b/Q5b 旧 z 2/2 拒**；**Q4b/Q5b 仅*q/q 死后 4/4 允**；`ir47_reproduced=true`；`r28_fix_verified=true`。
- R28 测试：`borrow_soundness` **70/70 passed**（8.99s；`element_ref_slot_and_ref_field_conditional` 实际 **7 拒+3 允**，R28 doc/P26；verify 探针额外覆盖 Q4b else y、R3b x、Q5b x、Q4b/Q5b 旧 z）。

## 3. 回归（R23–R27 / R-12）

- **R-12 11/11**：R28 rebuild 11/11（sha `CE4B03B8…`）；R27 baseline 11/11（`BADBD8DD…`）。
- **R23（IR-43）回归**：`verify-ir43-repro.ps1` on R28：C1/C2/C3/L1 均拒、A/B 对照符合、`ir43_reproduced=false`（无 FN）→ 通过（`verify-ir47-r23-ir43-regression.json`）。
- **R24/R25/R26 回归**：`verify-ir45-repro.ps1 -N5Mode fixed` on R28：R25 9/9 拒、13/13 对照允、R24 回归 old 允/new 拒、N5 4/4 拒（`verify-ir47-r24-r26-regression.json`）。
- **R27 回归**：`verify-ir46-repro.ps1` on R28：M0/M1/M1b/M2/M3 5/5 拒、allow5 5/5 允、M1c 保守 FP、q-live 保守拒（`verify-ir47-r27-regression.json`）。
- R28 `borrow_soundness` **70/70**（含 R24/R25/R26/R27/R28 测试）；总测试 1802、borrow 70（R28 doc/manifest）；evidence 1806/6/1800/1802。

## 4. Rust 对照（rustc 1.100.1；17 例：13 E0506 + 4 rc=0）

- **E0506（13）**：R1 x、Q4b x / else y、R3b else y / x、R2b x、R5b x、R6 x、Q5b else y / x、**R1b 旧 z（带 q）**、**Q4b 旧 z**、**Q5b 旧 z**。
- **rc=0（4）**：Q4b 仅*q、Q4b q 死后、Q5b 仅*q、Q5b q 死后。
- **对齐 P26**：**R1b 旧 z 带 q：Rust E0506 拒**（P26：R27 拒/R28 允/Rust 带 q 拒；**无 q 三者均允**）——R27 与 rustc 带 q 一致（**不称 R27 为 rustc FP**）；R28 允许旧 z 语义安全（槽替换结束旧借用），但**不与 rustc 带 q 对齐**（宽松方向）；P26 已作为**保守/语义差异**记录、不新开 IR；非阻断。**Q4b/Q5b 旧 z：Rust E0506，R27/R28/Rust 三者均拒**。
- 结果文件 `verify-ir47-rust-results.json`（17 例）。

## 5. R28 门 / CI / 回填 / 范围（核）

- **范围**：`git diff a45b1880 110b9d2b -- crates/` **仅 `crates/l-borrow/src/check.rs`（+182 changed）与 `crates/lanc/tests/borrow_soundness.rs`（+82）**（2 文件 +263/-1）；无其它 crates/Cargo/CI；commit 12 文件 +373/-19（docs/status/evidence 另列）。
- **门**（R28 doc §5 + manifest；verify 未重跑/不抢锁）：**20:58:35–21:12:30（834.9s ≈13.9min）；1802 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；QUALITY GATE PASSED；EVIDENCE COUNTS OK**；evidence tests 1806/ignored 6/cargo_passed 1800/gate_expected 1802；`manifest.tests=1802`、borrow 70。
- **CI `51592276033`**：**completed/success**（API 实查：4/4 job 绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest）；head `110b9d2b`；**仅 `ci`；release 未触发**（`releases=[]`）；**回填 `2876e8a7` docs-only**（5 文件 +10/-10：ir-47 r28 doc/B6 log/Gate/17/21）；**仅 ci**。
- **C+4**：`7539ff37` 为 `110b9d2b` 祖先；`110b9d2b` 非 `7539ff37` 祖先 → **C+4 不含 R23–R28**；C+4 冻结留档/不验收/不重打/不发布/final DEFERRED（D178；**C+5=A：暂不做 C+5**）；C+3 冻结/C+2 只读；R20 HOLD。

## 6. P26 / D188 / 状态（与 P26 对齐；不代签/不关闭）

- **independent P26 `80d14220`（21:3x）**：**IR-47 → CLOSED_BY_REVIEW（P0；fix=R28 `110b9d2b`；CI `51592276033`；回填 `2876e8a7`）**；R27 基线 FN 8 例 → R28 全拒；Rust E0506；R1 旧 z 带 q 保守/语义差异（R27/Rust 带 q 拒、R28 允；非 FP）；Q5b/条件元素旧 z 三者拒；Q4b else y 0→1；R28 测试 7+3；**v36：47 发现 / CLOSED_BY_REVIEW 31 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**。
- **D188 `1b8e9306`**：IR-47 CLOSED/v36；**R28 clean**（CI `51592276033` + 回填 `2876e8a7`）；**B6 中止 R28/40 → B7 R1–R40 active/armed**；**B7 R1 WIP 未审**；docs task-67 同步 `554820c5`（HTML 327,970/b5242d15；归档 15）；task-70 进行中。
- **verify 口径**：verify 独立复核与 P26 一致（R27 FN 8+2 例 → R28 全拒；R1b 旧 z R27 拒→R28 允、Rust 带 q 拒；Q4b/Q5b 旧 z 三者拒；Q4b else y 0→1；R-12 11/11；R23–R27 回归；R28 70/70；Rust E0506）；**verify 不代签/不关闭**——IR-47 关闭依据=P26/D188（v36）。
- **状态/边界**：IR-47 **CLOSED_BY_REVIEW（P0；P26/D188/v36）**；R28 clean；B6 中止 R28/40；**B7 R1–R40；B7 R1 WIP 未审、不属 task-69（verify 未触碰/未构建）**；D185/D186 白帽可选组件仅记录（不列入 1.0/BOMB、不阻塞、未设计/未实施）；C+4 冻结/D178；C+3/C+2 不动；R20 HOLD；不发布/P0 不 waiver/L2；verify 不改共享状态。
- **限制**：R28/R27 临时 debug 构建（sha 与门构建不同）；R28 门未由 verify 重跑；探针依据 R28 测试/IR-47 doc/P26（Q4b else y、R3b x、Q5b x、旧 z 为额外）；Rust 等价翻译；单次/非全量 fuzz；非物理；**B7 R1 WIP/R28 WIP 未触碰**。
- **待**：B7 R1 起主线（非 task-69）；C+4 冻结留档；GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD；不代签/不发布/P0 不 waiver/L2。

---

## 7. 措辞对齐 P26（independent-review 21:4x 反馈；仅措辞，数据/结论不变）

- **R1b 旧 z（带 q）**：R27 拒 = **Rust 带 q 一致**（**不称 R27 为“rustc FP”**）；R28 允 = 语义安全（槽替换结束旧借用）但**宽松方向、不与 Rust 带 q 对齐**；无 q 时 Rust/R27/R28 三者均允。P26 已作为“保守/语义差异”记录、不新开 IR、非阻断。
- **Q4b/Q5b 旧 z**：R27/R28/Rust 三者均拒（P26 对齐）；**Q4b else y 0→1**（P26 独立补测）；R28 测试 7 拒+3 允；数据与 P26/v36 一致。
- verify 不代签/不关闭；IR-47 关闭依据=P26 `80d14220`/D188 `1b8e9306`/v36；C+4 不含 R23–R28、冻结/deferred；C+5=A；B7 R1 WIP 未触碰；不发布/P0 不 waiver/L2。
