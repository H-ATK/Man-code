# R25 新 P0 族扩展（IR-45 候选）：条件分支聚合 RHS 的字段投影/嵌套（B6-R26，2026-12-24 傍晚）

> **状态**：实现/测试完成；全量门/CI 见 §5；**属 IR-45（P0；Lead D177 登记）族**：P23 判 R25 部分修复、**IR-45 保持 OPEN**（R24 基线 FN 7 类 + N5/N5a/N5b/N5c 残项）；R26 修 N5/N5a/N5b/N5c 残项，**IR-45 仍 OPEN，待 independent P24 复核后由 Lead/independent 决定关闭（不自行关闭；P0 不 waiver）**；GAP-03 仍 OPEN；GL-11c 仍 OPEN；**D178：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED）；暂不做 C+5；R23–R26 不进 C+4**；L2。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`（+1 测试）；无诊断码/语法/其它 crates；测试 **1799→1800**；`borrow_soundness` 67→**68**；`checks` 406 不变。

## 1. 缺陷（R25 族扩展；R25 代码仍 exit 0 的 FN；rustc 1.100.1 拒）
R25 已修“条件分支移动（字段/Vec/聚合局部）”的 last-wins；但 RHS 为**聚合构造且字段操作数带字段投影/嵌套聚合**时，R25 候选收集跳过非空投影操作数/源临时按字段键保存的候选 → 候选空：
| 用例 | 场景 | R25 | R26 |
|---|---|---|---|
| N5 | `if flag { o.i = Inner(sb.v) } else { o.i = Inner(sc.v) }`；写分支值 `b3` | exit 0（FN） | **拒** |
| N5a | 单分支 `if flag { o.i = Inner(sb.v) }`；写 `b3` | exit 0（FN） | **拒** |
| N5b | `if flag { s = SV2(sb.v) } else { s = SV2(sc.v) }`；写 `b3` | exit 0（FN） | **拒** |
| N5c | `if flag { o = Outer(Inner(sb.v)) } else {...}`；写 `b3` | exit 0（FN） | **拒** |
根因：① `Aggregate` 操作数 `sb.v` 非空投影被跳过；② 嵌套聚合先建临时 `_t = Inner(sb.v)`（非必经块）→ 候选按 `(_t,[v,#0])` 保存，而后续 `o.i = _t` / `o = Outer(_t)` 只查 `(src,[])` → 丢失。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. **Aggregate 字段操作数支持字段投影**：`p.projections` 非空且全字段 → 从源字段前缀收集 `field_base`/`field_list`/`vec_candidates` 的基，映射到目标字段键 `[seg]+尾部`（聚合局部）或扁平目标前缀（字段目标）。
2. **空局部操作数收集全部候选**：聚合局部 Aggregate 操作数空局部 → 收集 `vec_candidates` 下该局部**全部键**（`[seg]+k`），不再只看 `(src,[])`；字段目标 RHS Aggregate 空局部同样收集全部候选（扁平）。
3. **字段目标 RHS（Use 局部/临时）**：除 `(src,[])` 外，把源临时按字段/元素键保存的全部候选扁平并入目标前缀（`o.i = _t`，`_t=Inner(sb.v)`）。
4. 候选仍走 R25 的“旧目标基 ∪ RHS 基”累积 + 清精确映射 → R23/R14 多基；`*q`/q 死后/无关值允。
**不改**：R25 的 `mandatory_blocks`/三类移动主逻辑、R23 vec_push、R14、R21、R20。

## 3. 行为（实测；rustc 1.100.1 对照）
- N5/N5a/N5b/N5c：写分支值 `b3` 拒（`无法写入 b3：被 &mut b3`）。
- 允许：两分支字段聚合仅 `*q`；q 死后写 `b3/c3`；聚合字段投影仅 `*q`/q 死后；嵌套 Outer 仅 `*q`。
- 回归：R25 族 A/B/G1–G5 仍拒；R24 回归通过；R-12 **11/11**（`r12-r26.json`；binary sha `47F03102…`）；示例 19 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`）；N1b/N2/N3/N4/N6/N7 仍拒。

## 4. 测试
- 新增 `borrow_soundness` 测试 `conditional_aggregate_rhs_field_projection`（4 拒 + 4 允）：N5/N5a/N5b/N5c 写 b3 拒；仅 `*q`、q 死后、聚合字段投影 q 后、嵌套仅 `*q` 允。
- `borrow_soundness` 67→**68**；总测试 1799→**1800**（1804 tests / 6 ignored / 1798 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 68/68；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`checks vec_` 38 全过；`clippy -p l-borrow --all-targets -- -D warnings` 通过。
- `evidence -Update` → 129/1804/6/1798/1800；`-CheckOnly` OK（B2 `borrow_soundness` 68、`checks` 406 同步）；`manifest.tests=1800`。

## 5. 全量门/CI（回填）
- 全量门：**通过：`19:34:01–19:47:50`（829.1s ≈13.8min；exit 0；1800 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `05f35914`（含 Lead/其他线更新；未触碰本线文件）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`（其余 crates/Cargo/check.ps1/ci.yml 零改动）；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R26 只跑 CI。
- CI：**`f646277b` CI run 51578632026 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**。无发布；P0 不 waiver；L2。
- **IR-45（P0）**：D177 登记；P23 判 R25 部分修复、保持 OPEN（R24 基线 FN 7 类；N5/N5a/N5b/N5c 仍 FN）；**R26 修 N5/N5a/N5b/N5c 残项**（独立复跑待 P24）；**IR-45 仍 OPEN，待 independent P24 复核后 closes 由 Lead/independent 决定（不自行关闭）**；P0 不 waiver。
- **C+4（D178）**：用户选 A——**暂不做 C+5**；C+4 冻结留档（pinned `7539ff37`；含旧 IR-43/IR-45；**不验收/不重打/不发布/非 release-ready/final DEFERRED**）；**R23–R26 不进 C+4**；下一内部候选等 B6 40/40 或 Gate-L 里程碑再定；C+3/C+2 未动；R20 HOLD；无发布；L2。

## 6. 边界（诚实）
- 覆盖：条件分支（1–2 分支）字段聚合 RHS（`Inner(sb.v)`）、聚合局部 `SV2(sb.v)`、嵌套 `Outer(Inner(sb.v))` 的写分支值拒；仅 `*q`/q 死后允；N1b/N2/N3/N4/N6/N7 拒。
- 保守 FP 同 R25（两分支均覆盖旧值时旧值写也拒；带早返回分支的 join 可能判非必经）；字段目标 Aggregate 的候选为扁平前缀（更粗粒度代理，可能更保守）。
- 未穷举：3+ 层嵌套聚合、聚合内含条件 push/移动组合、`o.i = Inner(...)` 后经运行时下标、数组/枚举 RHS 嵌套、循环内多次移动；R1 静态回退其它非直线块仍可能 FP。
- **GAP-03 仍 OPEN**（FnOnce、自定义迭代器、线程/锁/SMP 等）；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B6；无发布；P0 不 waiver；L2。
