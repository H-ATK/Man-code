# IR-46 [P0] 独立复核（verify；task-64）：R26 基线 FN 5 类 → R27 `a45b1880` 5/5 拒；R23–R26 回归/R-12 11/11/Rust E0506；M1c/q-live 保守；P25 → **CLOSED_BY_REVIEW（v34）** — 2026-12-24 21:0x（D181）

> 触发：Lead task-64——R27 `a45b1880` 修复新 P0 **IR-46 [P0] OPEN**（引用局部重赋值直写/条件写后 `&mut *r` 重借用 → FN；M0/M1/M1b/M2/M3；D181 `d62f911c`；v33 46/OPEN 8，P0 4 含 IR-46）；独立复现 R26 `f646277b` 基线 FN / R27 修复；核 R27 门/CI `51585696897`/回填 `7b9f5275`/范围；**C+4 不含 R23–R27、仍冻结/deferred；C+5=A（D178）**；不碰 R27 遗留 Gate/17/21 未提交 WIP 非代码；不抢门/锁；不代签/不关闭 IR-46（P25 独立复核后由 independent/Lead 关闭）；不发布/P0 不 waiver/L2。
> 独立 P25（`4147f146`；20:5x；v34）与 verify 独立结论一致：**R26 基线 FN 5 类（M0 写 x、M1 写 x、M1b 写 y、M2 写 x、M3 写旧 z）→ R27 全拒；Rust 1.100.1 M0/M1/M1b/M2/M3 E0506；M1c/q-live 保守；R27 测试实际 6 拒+5 允（11 例；R27 doc §4 “9 拒+4 允”偏高）；IR-46 → CLOSED_BY_REVIEW（P0）**；v34：46 发现/CLOSED 30/OPEN 7（P0 3：IR-01/02/03；P2 4）。

## 1. 构建/环境（临时独立构建；不用 target/debug；不碰 R27 WIP/R28 WIP/锁）

- **R27 rebuild**：`git archive a45b1880` → `C:\tmp\ir46-r27-src`；独立 target `C:\tmp\ir46-r27-target`；`cargo build --offline -p lanc`（16.91s）；二进制 `C:\tmp\ir46-r27-target\debug\lanc.exe`，7,918,592B，sha256 **`85f8db52450580249af7fe261be1805a9ecc5df3a4491a907694a554955f89b4`**，20:48:50；`lanc 0.1.0 (commit unknown); LLVM 23.1.7`。
- **R26 baseline rebuild**：`git archive f646277b` → `C:\tmp\ir46-r26-src`；独立 target `C:\tmp\ir46-r26-target`；二进制 7,901,696B，sha256 **`081a71f0d3e5a629f6c46a6c04febd47920dd2b051309423a7ea25b88f1055f4`**，20:49:33。
- **未用 `target/debug/lanc.exe`**（R27 门构建 `962F2574…` 仅参考；R28 WIP 正在写；未触碰）；P25 独立构建 `6C9D8336…`/`D9660A48…` 仅对照。
- 环境：Windows 11；rustc 1.100.1；cargo offline；临时目录/独立 target；只读源；不抢门/锁。
- 证据：raw `Man大文件\ir46-verify-2026-12-24\`（R27/R26 rebuild、cases 12、rust-cases 11、rust-results、R12 r27/r26、IR-43/R24–R26 回归、R27 tests/build logs、SHA256SUMS）；docs `verify-ir46-repro-2026-12-24.{md,json}`、`verify-ir46-r12-{r27,r26}.json`、`verify-ir46-r23-ir43-regression.json`、`verify-ir46-r24-r26-regression.json`、`verify-ir46-rust-results.json`；脚本 `scripts/verify-ir46-repro.ps1`、`scripts/verify-ir46-cases/`（12）、`scripts/verify-ir46-rust-cases/`（11）。

## 2. R27 vs R26（M 探针；`scripts/verify-ir46-repro.ps1`）

| 用例 | 场景 | R26 baseline | **R27 rebuild** | Rust 1.100.1 | 判定 |
|---|---|---|---|---|---|
| **M0** | 直写 `r=&mut x`；写 x | exit 0（FN） | **exit 1 拒**（E-BORROW-CONFLICT `x`） | E0506 | R26 FN；R27 修 |
| **M1** | 两分支 `r=&mut x/y`；写 x | exit 0（FN） | **exit 1 拒**（`x`） | E0506 | R26 FN；R27 修 |
| **M1b** | 两分支；写 y | exit 0（FN） | **exit 1 拒**（`y`） | E0506 | R26 FN；R27 修 |
| **M2** | 单分支 `if flag { r=&mut x }`；写 x | exit 0（FN） | **exit 1 拒**（`x`） | E0506 | R26 FN；R27 修 |
| **M3** | 单分支；写旧 z | exit 0（FN） | **exit 1 拒**（`z`） | E0506 | R26 FN；R27 修 |
| M0b | 直写；写旧 z | exit 0 | **exit 0 允** | rc=0 | AS_EXPECTED |
| M0 q 死后 | `*q` 后写 x | exit 0 | **exit 0 允** | rc=0 | AS_EXPECTED |
| M1 仅 `*q` | 仅 `*q` | exit 0 | **exit 0 允** | rc=0 | AS_EXPECTED |
| M1 q 死后 | `*q` 后写 x/y/z | exit 0 | **exit 0 允** | rc=0 | AS_EXPECTED |
| M1 无关 w | 写无关 w | exit 0 | **exit 0 允** | rc=0 | AS_EXPECTED |
| **M1c** | 两分支均覆盖旧值；q 活跃写旧 z | exit 0 允 | **exit 1 拒** | rc=0（Rust 允） | **保守 FP（文档承认；安全方向）** |
| **q-live 重赋 r** | q 活跃；`r=&mut w` | exit 0 允 | **exit 1 拒** | rc=0（Rust 允） | **保守拒**（R27 doc §3 称“rustc 亦拒”不准确；P25 记 q-live 保守） |

- 汇总：**R26 基线 FN = 5/5**（M0/M1/M1b/M2/M3 exit0）；**R27 5/5 拒（E-BORROW-CONFLICT）**；allow5 5/5 允；**R26 基线 M1c 允、R27 拒**；**`ir46_reproduced=true`；`r27_fix_verified=true`**。
- **R27 tests**：`cargo test --offline -p lanc --test borrow_soundness`：**69 passed / 0 failed / 0 ignored（10.48s）**；测试函数 `ref_local_reassignment_candidates` 实际 **6 拒+5 允（11 例）**（P25/v34 更正；R27 doc §4 “9 拒+4 允”计数偏高；M1c 不在测试内）；verify 探针覆盖 5 FN + q-live + M1c + allow5。
- Rust 对照：M0/M1/M1b/M2/M3 **E0506**；M0b/仅*q/q 死后/无关 **rc=0**；M1c **rc=0**；q-live **rc=0**（保守差异见上）。

## 3. 回归（R23–R26 / R-12）

- **R-12 11/11**：R27 rebuild `correct=11/11 mismatch=0 fp=0 fn=0`（sha `85F8DB52…`）；R26 baseline 亦 11/11（`081A71F0…`）。
- **R23（IR-43）回归**：`verify-ir43-repro.ps1` on R27：**C1/C2/C3/L1 均 rc=1（AS_EXPECTED；R23 修复保持）**；A1–A4/B1 对照符合；`ir43_reproduced=false`（无 FN）→ 通过（`verify-ir46-r23-ir43-regression.json`）。
- **R24/R25/R26 回归**：`verify-ir45-repro.ps1 -N5Mode fixed` on R27：**R25 9/9 拒；13/13 对照允；R24 回归 old 允/new 拒；N5 4/4 拒（`n5_fixed_ok=true`）**（`verify-ir46-r24-r26-regression.json`）。
- R27 `borrow_soundness` 69/69（含 R24/R25/R26/R27 测试）；R26 baseline tests 68（前轮；verify 本轮跑 M 探针 + R12；未重跑 R26 全测试）。

## 4. R27 门 / CI / 回填 / 范围（核）

- **范围**：`git diff f646277b a45b1880 -- crates/` **仅 `crates/l-borrow/src/check.rs`（+157 changed）与 `crates/lanc/tests/borrow_soundness.rs`（+87）**（2 文件 +197/-47）；无其它 crates/Cargo/CI；commit 12 文件 +297/-62（docs/status/evidence 另列）；R27 遗留 `Gate/17/21` 等未提交 WIP 非代码——verify 未触碰/未提交/未 stage。
- **门**（R27 doc §5 + manifest；verify 未重跑/不抢锁）：**20:16:46–20:31:52（905.9s ≈15.1min）；1801 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；QUALITY GATE PASSED；EVIDENCE COUNTS OK**；evidence-counts tests 1805/ignored 6/cargo_passed 1799/gate_expected 1801；`manifest.tests=1801`、borrow 69。
- **CI `51585696897`**：**completed/success**（API 实查）；**4/4 job 绿**（linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest）；head `a45b1880`；**仅 `ci`；release 未触发**（`releases=[]`）；**回填 `7b9f5275` docs-only**（4 文件 +11/-10：HANDOFF/ir-46 r27 doc/B6 log/manifest）；**仅 ci**。
- **C+4**：`7539ff37` 为 `a45b1880` 祖先；`a45b1880` 非 `7539ff37` 祖先 → **C+4 不含 R23–R27**；C+4 冻结留档/不验收/不重打/不发布/final DEFERRED（D178；**C+5=A：暂不做 C+5**；下一候选 B6 40/40 或 Gate-L 里程碑）；C+3 冻结/C+2 只读；R20 HOLD；R28 WIP 未触碰。

## 5. P25 / IR-46 / 状态

- **independent P25 `4147f146`（20:5x）**：**IR-46 → CLOSED_BY_REVIEW（P0；fix=R27 `a45b1880`；CI `51585696897`；回填 `7b9f5275`）**；R26 基线 FN 5 类 → R27 全拒；Rust 1.100.1 E0506；M1c/q-live 保守；R27 测试 6 拒+5 允更正；**v34：46 发现 / CLOSED_BY_REVIEW 30 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**。
- **verify 口径**：verify 独立复核与 P25 一致（R26 FN 5/5 → R27 5/5 拒；allow5；M1c/q-live 保守；R23–R26/R-12 回归；Rust；R27 69 测试）；**verify 不代签/不关闭**——IR-46 关闭由 independent P25/Lead（v34）；本报告记录并对齐。
- **状态**：IR-46 **CLOSED_BY_REVIEW（P0；P25 `4147f146` / v34）**；D181 `d62f911c` 登记/v33；**Lead v34 全量同步待/按 Lead**（verify 提交时 HEAD `4147f146`；manifest 20:55 仍 v33/IR-46 OPEN，待 Lead 同步）；C+4 冻结/D178；R28 WIP；不发布/P0 不 waiver/L2；verify 不改共享状态。
- **限制**：R27/R26 临时 debug 构建；R27 门未由 verify 重跑；M 探针由 committed R27 测试/探针构建（M1c/q-live 为 doc/P25 额外探针）；Rust 等价翻译；单次/非全量 fuzz；非物理；R27 遗留 Gate/17/21 WIP 与 R28 WIP 未触碰。
- **待**：Lead v34 同步；R28 起主线（非 task-64）；C+4 冻结留档（D178）；GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD；不代签/不发布/P0 不 waiver/L2。
---

## 6. D182 同步（`2eefe56a`；21:0x）

- **Lead D182 `2eefe56a`**：IR-46 → CLOSED_BY_REVIEW（P25 `4147f146`；R27 `a45b1880`）；R27 测试更正 6 拒+5 允；M1c/q-live 保守；**v34：46 发现 / CLOSED_BY_REVIEW 30 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）**；R28 WIP；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2。manifest `open_ir` v34 / tests 1801；verify 记录与 P25/D182 对齐；`verify-ir46-repro-2026-12-24.*` 已入库（commit `9c0c12e6`；D182 后补记）。