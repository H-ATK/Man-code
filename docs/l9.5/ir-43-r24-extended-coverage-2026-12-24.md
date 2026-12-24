# IR-43 扩展覆盖：条件多候选 `vec_push` 的泛化回归（B6-R24，2026-12-24 傍晚）

> **状态**：测试/证据完成；全量门/CI 见 §4；**IR-43 仍 OPEN（修复待 independent 复核；本线不自行关闭；P0 不 waiver）**；GAP-03 仍 OPEN；GL-11c 仍 OPEN；C+4 仍含 IR-43（不验收/不重打/不发布）；R23/R24 不进 C+4；L2。**范围**：`crates/lanc/tests/borrow_soundness.rs`（+1 测试 `conditional_multi_candidate_vec_push_extended_coverage`）；**未改核心代码**（R24 为 R23 修复的泛化回归/证据）；测试 **1797→1798**；`borrow_soundness` 65→**66**；`checks` 406 不变。

## 1. 目的
R23（`304ff0ab`）修复条件分支多候选 `vec_push` + 重借用的 FN：`vec_candidates` 候选基记录/传播 + 创建期复用 R14 `dyn_whole`/`dyn_elem_bases` 多基。R24 用扩展探针验证该机制在**泛化场景**下成立，并落库回归：
1. **3 候选**：`if f1 { push a3 } else if f2 { push b3 } else { push c3 }`；
2. **嵌套字段**：`o.i.v` 条件 push；
3. **条件 push 后 R18 覆盖**：`if flag { push sa.v a3 }; sa.v = sb.v`（旧候选清、新映射保留）；
4. **条件 push 作为 R18 源**：`sb.v` 条件候选 → `sa.v=sb.v`、嵌套 `o.i.v=sb.v`；
5. **运行时下标**：`&mut *sv.v[idx]` + 条件多候选；
6. **循环内 if 多候选**：保守拒（rustc 亦拒 loop push）。

## 2. 结果（R23 `304ff0ab` 构建；`target/debug/lanc.exe` 17:33:58；rustc 1.100.1 对照）
| 用例 | 期望 | 实测 |
|---|---|---|
| 3 候选写 `b3` / 写 `c3` | 拒 | **拒**（`无法写入 b3/c3：被 &mut b3/c3`） |
| 3 候选仅 `*q` + q 死后写 a3/b3/c3 | 允 | **允** |
| 嵌套 `o.i.v` 条件 push 写 `b3` | 拒 | **拒** |
| 条件 push 后 `sa.v=sb.v`：写旧 `a3` / 写新 `b3` | 允 / 拒 | **允 / 拒** |
| 条件 push 源 `sb.v` → `sa.v=sb.v` 写 `b3` | 拒 | **拒** |
| 嵌套 `o.i.v=sb.v`（条件源）写 `b3` | 拒 | **拒** |
| 运行时下标 `&mut *sv.v[idx]` 条件多候选写 `b3` / 仅 `*q` | 拒 / 允 | **拒 / 允** |
| 循环内 if 多候选写 `b3` | 拒（保守；rustc 亦拒） | **拒**（`&mut a3 与 &mut a3 冲突`，loop push 保守） |

- 结论：R23 的候选基记录/传播 + 多基事实在 3 候选、嵌套字段、R18 覆盖与条件源、嵌套 R18、运行时下标场景均成立；未发现新 FN/FP；无需追加核心改动。
- 证据：探针源/输出见本报告 §2；`scripts/verify-r12-ir42-repro.ps1` 11 用例在 R23 构建 **11/11**（R23 证据）；示例 19 输出正确（R23 证据）。

## 3. 测试
- `borrow_soundness` 65→**66**（+1 测试 `conditional_multi_candidate_vec_push_extended_coverage`：7 拒 + 3 允——3 候选写 b3/c3、嵌套字段、R18 覆盖新 b3、R18 条件源、嵌套 R18 条件源、运行时下标、循环内 if；允：3 候选 q 后写、条件覆盖旧 a3、运行时下标仅 q）。
- 回归：`borrow_soundness` 66/66；全部回归套件 + `checks vec_` 38 全过；`clippy -p l-borrow --all-targets -- -D warnings` 通过；总测试 1797→**1798**（1802 tests / 6 ignored / 1796 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- `evidence -Update` → 129/1802/6/1796/1798；`-CheckOnly` OK（B2 `borrow_soundness` 66、`checks` 406 同步）；`manifest.tests=1798`。

## 4. 全量门/CI（回填）
- 全量门：**通过：`18:14:41–18:28:20`（818.1s ≈13.6min；exit 0；1798 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `7086ab0e`（含 Lead/其他线更新；未触碰本线文件）；committed 仅 `tests/borrow_soundness.rs`（核心/其余 crates/Cargo/check.ps1/ci.yml 零改动）；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R24 只跑 CI。
- CI：**`eb2fd0d2` CI run 51565756908 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**。无发布；P0 不 waiver；L2。
- **IR-43**：修复（R23 `304ff0ab`）待 independent 复核；R24 为扩展回归/证据，不替代独立复核；**不自行关闭**；P0 不 waiver。
- **C+4**：pinned `7539ff37` 仍含 IR-43 → 不可验收/不重打/不发布/非 release-ready；**R23/R24 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2。

## 5. 边界（诚实）
- 覆盖：2–3 候选条件 push、嵌套字段、R18 覆盖/条件源（含嵌套）、运行时下标、循环内 if 保守拒；均 i64 / `Vec<&mut i64>`。
- 未穷举：4+ 候选、更深嵌套、条件 push + 数组/聚合混合、动态下标 + 嵌套字段组合、R1 静态回退其它非直线块 FP；`straight_blocks` lowering 块序约定不变。
- **GAP-03 仍 OPEN**（FnOnce、自定义迭代器、线程/锁/SMP 等）；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B6；无发布；P0 不 waiver；L2。
