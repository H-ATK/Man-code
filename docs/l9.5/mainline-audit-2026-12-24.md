# 主线审计：B6 R1–R22 已写完的主线实现/测试/证据/文档（D175 恢复后先审计；不推 R23；2026-12-24 17:1x–18:xx）

> **触发**：用户 2026-12-24 17:17「开工干活」→ D175 恢复工作；按 D170：**主线先审计已写完的，不推 R23–R40**；审计报告/修复经 Lead 确认后再推 R23。**范围**：B6 R1–R22 主线（`crates/l-borrow` GAP-03 + `crates/lanc/tests/borrow_soundness.rs` + R21/R22 证据/台账/21/17/三环/HANDOFF/P-186/已知边界）。**方法**：只读核对（git 历史/台账/证据/代码/测试清单）+ 当前构建探针 + `evidence -CheckOnly`；**未改核心代码/测试、未推 R23、未发布、未动 C+3/C+2/C+4**。**修复**：仅主线文档**过期状态**（IR-42 仍 OPEN → CLOSED_BY_REVIEW）与边界陈述更正（见 §2.5）；修复后 `evidence -CheckOnly` OK。**结论**：已写完的 R1–R22 主线增量与证据链**一致**（无数字/提交/门/CI 造假）；**发现 1 类新残留未安全行为**（条件分支多候选 `vec_push` → FN，见 §2.4；本轮仅记录、未修，建议 R23 优先）；**R20 HOLD 口径一致**；**GAP-03/GL-11c/GAP-07/25 仍 OPEN；Gate-L NOT PASSED；1.0 未完成**。

## 1. 结论摘要
| 项 | 审计结果 |
|---|---|
| R18–R22 提交/门/CI/回填 | 提交均存在且互相引用正确；R21 CI `51512273795` success + 回填 `dd410ec0`；R22 CI `51517506048` success + 回填 `fee5bfc9`；R20 CI `51507322840` success 但**无回填、HOLD**（与 D159/D160 一致）；R19 回填 `70f38784`/R18 CI `6a657255` 历史可达 |
| 测试/计数 | `borrow_soundness` **64**；`checks` 407 项（406 pass + 1 ignored）；workspace 清单 **1800**；`evidence -CheckOnly` **OK**（129 bins / 1800 tests / 6 ignored / 1794 cargo-passed / 门预期 1796）；manifest.tests=1796；与 R22 台账一致 |
| R16–R22 测试落库 | `r16_` 12、`r17_` 9、`r18_` 8、`r19_` 6、`r20_` 7、`r22_` 6、`r21_` 0（R21 测试名为 `same_fn_vec_borrow_then_field_vec_move`，非 r21_ 前缀——**非缺失**）；`double_ref_chain_resolves_base_and_aliases`、`direct_deref_of_borrowed_ref_local` 各 1 |
| 行为重验（当前构建） | R-12 11 用例 **11/11**（`ir-42-r12-current-audit-2026-12-24.json`）；示例 19 输出 `r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1` ✓（注：当前 `target/debug/lanc.exe` 12:29:00 为 R21 代码构建；R22 只加测试、无代码改动 → 行为=R22 源码；R22 门/CI 另证） |
| 文档状态 | **过期**：R21/R22 证据、台账 R21/R22、21 §421/§422、17/三环 R21/R22、HANDOFF R21、P-186 多处仍写「IR-42 仍 OPEN」；IR-42 已于 P21b `0693c4c3`/D165 **CLOSED_BY_REVIEW** → **已修**（§2.5） |
| 残留边界（新） | **条件分支多候选 `vec_push` + 重借用 → FN**（C1/C2/C3 exit0；§2.4）；循环单候选 `vec_push` → 保守 FP（L1 拒 a3）；未修（审计轮只读；建议 R23） |
| 范围/状态口径 | GAP-03/GL-11c/GAP-07/25 OPEN；Gate-L NOT PASSED；1.0 未完成；R20 HOLD；C+4 非 release-ready；C+3 冻结；发布冻结；P0 不 waiver；L2 —— 文档一致（除 §2.5 过期项） |

## 2. 审计明细
### 2.1 提交/门/CI/回填链
- R18 `681d8c10`（字段到字段 Vec）→ R19 `94fd5592`（数组/聚合）→ R20 `ff6bc1b3`（双/多重引用链；CI success 但 **HOLD/不回填**）→ R21 `4c6c80c2`（IR-42 hotfix；CI `51512273795` success + 回填 `dd410ec0`）→ R22 `a62031e6`（IR-42 归因矩阵 + `*r0` 边界测试；CI `51517506048` success + 回填 `fee5bfc9`）。均 `git cat-file -e` 可达；`origin/main` 与本地一致。
- R20 文档口径：`ff6bc1b3` 门 976.5s/1794，CI success，但按 D159/D160 **不 backfill、不 clean 收口**（IR-42 非 R20 引入但含既有缺陷；R21 已修）；台账 R20 行/section 均标 HOLD。**一致**。

### 2.2 测试/计数
- 见 §1 表。`evidence-counts.ps1 -CheckOnly` 输出：`bins=129 实际 tests=1800 ignored=6 cargo-passed=1794 门预期=1796（+2 显式 ignored 重跑）；已核对声明 31 处；EVIDENCE COUNTS OK`。
- 备注：R21 行无 `r21_` 前缀测试（测试名 `same_fn_vec_borrow_then_field_vec_move`）；不是缺口。

### 2.3 行为重验（当前 `lanc`，12:29:00 构建）
- `scripts/verify-r12-ir42-repro.ps1 -Lanc target\debug\lanc.exe`：`correct=11/11 mismatch=0 fp=0 fn=0`（summary/逐例见 `ir-42-r12-current-audit-2026-12-24.json`；sha256 `5538864A83DC94B9…` 与 P21 记录的 R21 门构建一致）。R22 只加测试未改代码 → 当前构建即 R22 源码行为。
- `lanc --run docs/manual/examples/19-gap03-move-rehome.man` → `r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`（exit 0）。

### 2.4 残留探针（新发现；未修，供 Lead 决定 R23 优先级）
**条件分支多候选 `vec_push` + 重借用**（`struct SV { v: Vec<&mut i64> }`）：
```man
let mut a3 = 1; let mut b3 = 2; let mut flag = true
let mut sv = SV(vec_new())
if flag { vec_push(sv.v, &mut a3) } else { vec_push(sv.v, &mut b3) }
let q: &mut i64 = &mut *sv.v[0]
a3 = 5 (或 b3 = 5); *q = 6
```
| 探针 | 场景 | 实际 | 语义判定 |
|---|---|---|---|
| C1 | `flag=false` 路径（sv 持 &mut b3）→ 写 `b3` | **exit 0（接受）** | **FN（unsound）**：q 活跃且指向 b3，写 b3 应拒 |
| C2 | `flag=true` 路径（sv 持 &mut a3）→ 写 `a3` | **exit 0（接受）** | **FN**：q 指向 a3，写 a3 应拒 |
| C3 | 同时写 `a3` 与 `b3` | **exit 0（接受）** | **FN**（两者都可能被 q 借） |
| L1 | `while i<1 { vec_push(sv.v, &mut a3) }` → 写 `a3` | **exit 1**（`无法写入 a3：被 &mut a3 借用`） | 保守拒绝（方向安全；若循环 0 次 q 本身 OOB/未定义） |

- **机理**：非直线块 `vec_push` 记 `vec_ambig` 且不登记 `field_base`；条件分支两个候选基（a3/b3）→ 事实 holder=sv 两基 → `holder_base[sv]` 歧义为 None；q 重借用映射缺失 → 回退聚合根 `sv` → q 事实 root=sv（非 a3/b3）→ 写 a3/b3 不与 q 冲突（FN）。循环单候选（只有 a3 事实）→ `holder_base[sv]={a3}` → q root=a3 → 写 a3 冲突（保守拒）。
- **与 R-12 区别**：R-12 是**直线块**内先 Vec 元素借用再 R18（已由 R21 修）；本项是**条件/循环块内** `vec_push` 的候选基歧义（P21/R21 已列为“残留风险”，此前标“未测试”，本轮实测确认其中**条件多候选为 FN**）。
- **建议（待 Lead 确认，R23 候选）**：对 `vec_ambig` 且有多候选基的 Vec 重借用，保守生成**多基事实**（a3 与 b3 各一条，或“整聚合代理 + 逐元素基”同 R14 数组做法），使写任一候选基在 q 活跃时被拒（消除 FN）；再评估循环/条件单候选 FP；`straight_blocks` 依赖 lowering 块序约定仍保留边界说明。

### 2.5 文档一致性修复（本审计轮，仅主线文档）
| 文件 | 旧（过期） | 新 |
|---|---|---|
| `ir-42-r12-straight-block-vecpush-2026-12-24.md` | 状态「IR-42 仍 OPEN」；边界「条件/循环…未测试」 | IR-42 → **CLOSED_BY_REVIEW（P21b `0693c4c3`）**；边界改为本轮实测（条件多候选 FN、循环单候选保守；见 §2.4） |
| `ir-42-repro-matrix-and-r20-boundary-tests-2026-12-24.md` | §5「条件/循环仍可能 FP/FN（后续轮）」 | 实测结果引用本审计 §2.4（条件多候选 FN；循环保守） |
| `gap-03-double-ref-chain-2026-12-24.md` | 状态「IR-42 OPEN」（R20 HOLD） | IR-42 **CLOSED_BY_REVIEW（P21b）**；R20 HOLD 保持 |
| B6 台账 | R21/R22 行与 section、R20 section「IR-42 仍 OPEN」 | 标注「（当时 OPEN；R22 后 P21b `0693c4c3` 关闭）」/ CLOSED_BY_REVIEW |
| `21-实测记录` §420–§422 | §421/§422 状态「IR-42 仍 OPEN」 | 同上（注明 P21b 关闭） |
| `17`/`三环` R21/R22 注 | 「IR-42 仍 OPEN 待 P21b/Lead」 | 「IR-42 → CLOSED_BY_REVIEW（P21b 0693c4c3）」 |
| `HANDOFF` R21/R22 行 | 「IR-42 仍 OPEN」 | 同上 |
| `KNOWN_PITFALLS` P-186 | 「IR-42 不自行关闭」 | 追加「（后 P21b `0693c4c3` 关闭）」 |

> 其他线/独立/verify 文档里的「IR-42 仍 OPEN」是其**当时快照**（如 P21、verify-r21 等），不属主线范围、未改；如需统一由各线/Lead 处理。

### 2.6 保留/未改
- **R20 HOLD**：`ff6bc1b3` 不回填/不 clean 收口（D159/D160/D165 维持）；本轮未动。
- **C+4**：pinned `7539ff37`；非 release-ready；Linux clean VM/final/docs pending（verify/docs 线）；本轮未动 C+3/C+2/C+4。
- **D171 A / D174**：BOMB-01=1.0 全清单（W2/P5/完整 U5/GAP-26/长尾等前置）；优化（ZRG-01/GAP-34）已删除/停止；审计未见主线文档与 D171/D174 冲突（D170 审查报告 `design-list-review-2026-12-24.md` 由 Lead 维护）。
- **范围现实**：R1–R22 仅覆盖 Gate-L 借用检查 GAP-03 的一部分与 GL-11c 余项；GAP-03/GL-11c/GAP-07/25 仍 OPEN；1.0 大量设计清单项未实现（与 `design-list-review` 一致）；不因 R1–R22 收口/IR 关闭而宣称 Gate-L/1.0 完成。

## 3. 建议（待 Lead 确认后再推 R23）
1. **R23（建议优先）**：条件分支多候选 `vec_push` 保守多基映射（修 C1/C2/C3 FN；测试 C1/C2/C3 拒 + 循环/单候选/对照）；可与 R14 动态多基 array 的代理/逐元素事实机制复用。
2. R24 候选：R1 静态 `holder_base` 回退 active-base 校验（非直线块残留 FP）；`straight_blocks` lowering 块序边界说明/测试；`&mut **r0` 组合补测；GAP-03 FnOnce/自定义迭代器/线程/SMP 等余项。
3. 文档：其他线历史快照中的 IR-42 OPEN 由各线/Lead 决定是否统一标注；R22 仍是 B6 最后一个 clean 收口轮（R23+ 待 Lead 确认审计后启动）。
4. 不发布、不重打/不动 C+3/C+2/C+4；不恢复优化；不新增 Gate/语法。

## 4. 审计边界（诚实）
- 本轮为**主线自审**（非 independent P22/审计；不替代独立验收）；只读 + 小探针；未跑全量门（未改代码/测试；R22 门/CI 仍为最新代码证据）；未重跑 C+4 clean VM/29FI 等（verify/docs 线范围）。
- 探针仅 `Vec<&mut i64>` + i64；条件/循环仅 C1–C3/L1；未做全量 fuzz；结论为「该模式存在 FN」而非全部条件/循环行为穷举。
- 当前 `lanc` 构建为 12:29:00（R21 代码；R22 仅测试）；R22 源码与 R21 代码相同（`crates/l-borrow` 未变），故行为证据等价；R22 门/CI 证据来自 R22 提交/CI run，不混用。
- 文档修复仅主线范围；未改其他线 WIP/未提交 ZRG 工作区文件；未提交任何构建产物/临时文件（审计探针在 `%TEMP%`，未入库）。
