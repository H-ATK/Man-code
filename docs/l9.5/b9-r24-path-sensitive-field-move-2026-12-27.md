# B9-R24（IR-83 残留 C——元素目标←字段来源（源再用）收口 + CFG 路径敏感 may-moved：分支/循环/重初始化 FP 收窄；P35=B9 R21–R30）——2026-12-27

> **状态**：实现/测试完成；门/CI 回填 §6；**D288：docs task-105 验收 `4338af84`（16 docs-only；R20/P34 批次；未写 R21+/IR-83/v56）；task-108 建（P35 docs）；R23 未 clean；R24 WIP；v56 不变**；**D287：B9-R23 收口 23/40（`650a1863`→门尝试1 失败 `sort_heap`→`622dd121` 修→门尝试2 905.1s/1885 PASS；CI 尝试1 `52035541707` 失败→`52037024022` success 4/4；回填 `6c0454e1`；borrow 153；测试 1885；R23 未 clean）；P35c 新残留 C→R24+；FP 入口块重初始化/路径/容器 API→R24+；IR-83 保持 OPEN**；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）**；**B9 23/40；B9-R24 WIP→本报告收口**；**P35=B9 R21–R30（R21/R22 clean；R23 完成；R24 本轮；R25–R30 待）**；**B9-R24 未 clean/未独立复核**；**P35c 报告/verify R23 待**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks）**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；D179/D180；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs`（`check_aggregate_move_uses` 重写为 CFG 数据流 + 字段路径跟踪 + `agg_block_succs`/`agg_place_key`/`agg_push_op`/`agg_collect_place_paths`） + `crates/lanc/tests/borrow_soundness.rs`；测试 **1885→1886**；`borrow_soundness` 153→**154**；`checks` 406 不变；诊断码 102。

## 1. 背景（B9-R24；基线 B9-R23 `622dd121`；P35c 复核）
- **P35c 新残留 C（IR-83 同族；R23 仍允；Rust E0382）**：**元素目标 ← 字段来源（同局部，源再用）**——`sa.arr[0] = sa.w; …; sa.w.inner.r.bump(1)` R22/R23 均 0；Rust E0382（borrow of moved value `sa.w`）。归因：R23 ① 只拒 Index 来源→投影目标；R22/R23 move 跟踪只覆盖裸局部 `Use`/`Aggregate`/`Call` 实参；`Use(字段来源)→元素目标` 未跟踪。源不用 `sa.arr[0] = sa.w` Man 0（Rust 允）=OK。
- **P35c 路径/重初始化 FP（R23 线性块序 + 仅入口块重初始化）**：`let h=w2; if c { w2=W2(..) } else { w2=W2(..) } w2…`（两分支都重初始化）、join 重初始化、`loop { w2=W2(..); break } w2…`、`{ w2=W2(..) } w2…` → R23 拒/Rust 允；`if c { let h=w2; … } else { w2… }`、`if c { take_w2(w2) } else { w2… }` → R23 拒/Rust 允。→R24 收窄。
- **其余 FP（→R25+）**：R21 4 保守 FP（`sa.w.inner`/`sa.w`/`w2.inner`/`let h=t.0`）；`return t.0`/`return w` 既存小 FP；容器 API（`VecPush`/`VecSet`/`HashMapInsert` 等）移动未跟踪。

## 2. 修（`crates/l-borrow/src/check.rs` R24）
- **CFG 路径敏感 may-moved 数据流**（`check_aggregate_move_uses` 重写）：
  - 块内按语句转移（裸局部重初始化→清除；移动源→插入）；`join` 取前驱 out 的**并集**（任一前驱已移动即 may-moved）；`if`/循环内重初始化只在对应路径清除；两分支都重初始化 / join 后重初始化 / `loop { w2=..; break }` 才会清除；`SwitchInt`/`Goto` 后继（`agg_block_succs`）；不动点迭代（单调，`guard` 上限）。
  - 诊断遍历每块从不动点 in 集出发（不再跨块线性携带）；`if c { let h=w2 }` 后 join 使用 → 拒（E0382）；互斥分支各自移出/使用 → 允。
  - 移除 R23「仅入口块重初始化」启发式（`bi==0`）；R22/R23 的裸局部移动、调用实参移动、字段/元素目标裸局部源保持。
- **P35c C：字段路径跟踪**：
  - 新 `agg_place_key`（仅 Field 链 + Deref 不改前缀；Index 返回 None）/`agg_push_op`/`agg_collect_place_paths`（Ref/Use/Aggregate/Call/Binary/Unary/Cast/EnumPayload/EnumTag；其他变体保守忽略）。
  - 块序扫描记录 `Use(字段链)→投影目标`（`!place.projections.is_empty()`、源为 Field 链、源地点类型 `is_agg_val`）为 `(root, field_path)`；后续语句/终结符按**路径前缀**查使用：源字段/整根使用（`sa.w`/`sa`）→ 拒「不能使用已移动的字段/聚合（`sa.w`）》；目标字段/元素（`sa.arr[0]`）与兄弟字段（`sa.w2`）不误拒；写入恰为已移动字段本身 = 重初始化允许；写其子字段 = 使用拒绝；`o.w = sa.w` 后使用 `o.w`/`sa.arr[0]` 允、使用 `sa.w` 拒。
  - 元素来源→投影目标/return 仍按 R23（来源地点类型 `place_ty_of` is_agg_val；`v[i]` 标量不误伤）。
- 保持：R21 规则/4 FP；R22/R23 全部；闭包 env/值；`O12(w)`；`sort_heap`/`real_bench`；IR-83 不关闭；不新开 IR；诊断码 102；`checks` 406。

## 3. 行为（实测；rustc 1.100.1）
| 用例 | R24 前 | R24 后 | rustc |
|---|---|---|---|
| `sa.arr[0] = sa.w; …; sa.w.inner.r.bump(1)`（同局部字段源再用）；`o.w = sa.w; …; sa.w…` | 允（FN） | **拒**（使用已移动字段） | E0382 |
| `sa.arr[0] = sa.w; sa.arr[0].inner.r…`（目标使用）；`o.w = sa.w; o.w…` + `sa.arr[0]…`（目标/兄弟字段） | 允 | **保持允** | 允 |
| `if c { let h=w2; … } else { w2… }` / 反向；两分支重初始化；join 重初始化；`loop { w2=..; break }` 后使用 | 拒（FP） | **允** | 允 |
| `if c { let h=w2; … }` 后 join 使用 `w2`（任一分支移出） | 拒（线性） | **拒** | E0382 |
| R23：`if c { w2=.. } w2…`（w2 已移出，仅一分支重初始化）、`while`、调用实参移动后源再用、元素来源→字段/元素目标/return | 拒 | **保持拒** | E0382/E0508 |
| `&mut Vec<i64>` 下标读写（`sort_heap`）；R7–R23 全部；`O12(w)`；闭包 | 允/一致 | 保持 | 允 |

## 4. 边界（诚实）
- **R24 收口**：P35c C（元素目标←字段来源，同/跨局部，源再用）→ 拒；CFG 路径敏感 may-moved 收窄分支/循环/join/`loop` 重初始化 FP；`if c { take_w2(w2) } else { w2… }` 等互斥分支 FP 收窄。
- **仍为保守 FP（→R25+）**：R21 4 FP（`sa.w.inner`/`sa.w`/`w2.inner`/`let h=t.0`）；`fn f(t:(W2,i64)) W2 { return t.0 }`、`fn f(w: W2) W2 { return w }` 既存小 FP；容器 API（`VecPush`/`VecSet`/`HashMapInsert` 等）移动未跟踪；字段路径跟踪为**块序线性**（循环回边/异常块序近似；复杂路径可能漏/误）；`agg_collect_place_paths` 未覆盖的 Rvalue 变体（如 Format/VecGet 等）保守忽略；部分重初始化（写已移动字段子字段以外的复杂重初始化）未建模。
- 无其它新 FP/FN；R7–R23 全部保持；`borrow_soundness` 154/154；`checks` 406；`real_bench`/`sort_heap` 通过；17 套件全绿；R-12 11/11；示例 19 正确。

## 5. 测试
- 新增 `aggregate_move_path_sensitive_and_field_source_rejected_r24`（**7 允 + 5 拒**）：允分支互斥移出/使用（两方向）、两分支重初始化、join 后重初始化、`loop` 重初始化、C 目标使用、`o.w=sa.w` 后目标/兄弟字段；拒分支移出后 join 使用、C 源字段再用（bump/读/目标使用后复用）、跨局部字段源再用。
- R7–R23 测试保持；新增仅本测试。
- `borrow_soundness` 153→**154**；总测试 1885→**1886**（1890/6/1884/1886）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 154/154；`l-borrow` 6/6；`nll` 2/2；`l-mir` 53/0；`checks` 406/0/1；`l-hir` 0/0；17 套件全绿；`real_bench` 通过；R-12 11/11；示例 19 正确；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 154/checks 406）。
- 探针：`%TEMP%\b9r24-probe`（A24/R24 系列：branch_exclusive、both_reinit、join_reinit、loop_reinit、else_move、move_branch_use_after、C_elem_from_field_reuse、C_elem_from_field_target_use）；rustc 对照（P35c：`sa.arr[0]=sa.w; sa.w…` E0382；`if c { let h=w2 } else { w2… }` 允）。

## 6. 全量门/CI（回填）
- 全量门：**通过：尝试1 `09:44:54–09:59:29`（871.4s ≈14.5min；exit 0；1886 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；contract-all warn=2（0 fail；诊断码 102/属性/关键字/CLI PASS；docs/格式 Step PASS）；孤儿 0）**；开跑 HEAD `7948b14d`；门期间 Lead docs-only 提交 2 个（`e09e62d7` P35c 2A、`aacb3a7c` D289；未触代码）；门/CI 针对 `7948b14d`。
- CI：**`7948b14d` CI run `52039860571` = completed/success（4/4：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；仅 `ci`；attempt1）**；release 未触发；**B9-R24 CI/回填完成**；后续 `aacb3a7c`（D289 docs-only）CI `52039911692` success；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`）；无发布；P0 不 waiver；L2。
- **IR-83 [P0] OPEN（D282/D287；v56 83/OPEN 8：P0 4 IR-01/02/03/83；P2 4；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67；P0 45/41 闭；不变；不关闭、不新开 IR）**；**IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW（不重开）**；**P33=B9 R1–R10 收口归档 10/10 PASS**；**P34=B9 R11–R20 收口 10/10（终稿 `c2c632e2`；verify 354 checks；R20 clean）**；**P35=B9 R21–R30（R21/R22 clean；R23 完成；R24 本轮；R25–R30 待；P35c/verify R23 待）**；**array X3/X4 已收口（R7）；动态下标 RB4 已收口（R8）；字段读下标无关根放行（R9）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；结构兄弟字段 R14 已修；同字段名跨数组字段 R15 已修；Vec 死亡可变持有者 R16 已修；字段引用链兄弟区 `&mut` R17 已修；嵌套兄弟字段 R18 已修；下标后嵌套兄弟字段 `&mut` R19 已修；深层兄弟/写兄弟矩阵锁定 R20；含 `&mut` 嵌套聚合复制出地点 R21 保守部分收口（IR-83 OPEN）；裸局部聚合移出后源再用 R22 收口；元素来源→字段/元素目标 + 调用实参移动 + 条件/循环重初始化 R23 收口；元素目标←字段来源 + 路径敏感 may-moved R24 收口（IR-83 残留 C；仍 OPEN）**；**B8/P32 归档（R22–R29；R30–R31 未跑）**；B8 归档 29/40；B7 归档 29/40；**B9 24/40**；D178 C+4 冻结/暂不做 C+5；C+3/C+2 未动；R20 HOLD；无发布；L2。

## 7. 边界（诚实）
- **P35d 补记（D290/D292；R25 收口）**：R24 字段跟踪为块序线性 → 新 FP (a) 分支互斥字段移出/使用、(b) 两分支各移一次、(c) 重写已移动字段自身后使用；另 R21 4 FP（字段/元组部分移动）与容器 API FN（`vec_push(vv,w2); w2…`）→ R25 以字段路径 CFG 敏感 + 容器 API 移动 + 移除 R21 ② 收口（详见 `b9-r25-field-partial-and-container-move-2026-12-27.md`）。
- **R24 性质**：IR-83 残留 C 收口 + CFG 路径敏感（FP 收窄）；**IR-83 保持 OPEN（未关闭；Lead/verify 决定关闭）**；R21 4 FP、`return t.0`/`return w`、容器 API 移动、字段跟踪线性近似 → R25+；不自行关闭 IR、不新开 IR、不宣称 v57；不重开 verify/P34；不代签。
- R7–R23 全部保持；`borrow_soundness` 154/154；`checks` 406；`real_bench` 通过；R-12 11/11；示例 19 正确；clippy 通过；evidence OK（B2 154/checks 406）。
- IR-78/IR-79/IR-80/IR-81/IR-82 保持 CLOSED_BY_REVIEW（不重开）；S7 保持允；R25–R29 保持；GAP-03 余项仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B9；无发布；P0 不 waiver；L2；**B9-R24 未 clean/未独立复核**（`7948b14d` 门 871.4s/1886/CI `52039860571` success/回填）；**IR-83 保持 OPEN（D282/D287/D289；未关闭）**；**P35=B9 R21–R30（R21/R22/R23 clean；R24 完成；R25–R30 待；P35d/verify R24 待）**；**B9-R25–R40 待**。
