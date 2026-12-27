# 独立评审 P35 终稿：B9 R21–R30（10/10）**复核通过（保守部分收口）**——**IR-83 [P0] 保持 OPEN（不关闭；P35 内无新 P0 族/无新 IR）**；**B9 30/40**；verify R21–R30 **10/10**；R21–R30 clean（D284/D286/D289/D292/D301/D307/D313/D316）；**P35 终稿 = P35a–P35j + 2A**；R31–R40 属 P36（task-110；R31 WIP 未碰）；v56（不预判 v57）（2026-12-27；D282–D316）

> 角色：独立评审 AI `independent-review`（task-106 → P36 task-110；L2 只读；只写 `docs/l9.5/independent-review-*`）。**触发**：Lead **D316（`f050a959`）——R30 clean 由 Lead 记；B9 30/40 clean；P35=R21–R30 verify 10/10、终稿待**；P36 task-110 已分配（R31–R40；每 2 轮批次；R31 WIP 未碰）；不预判 v57；不发布/P0 不 waiver/L2。
> **终稿结论（P35）**：
> - **B9 R21–R30（P35）10/10 轮全部收口并独立复核/verify**：**R21–R30 clean**（D284 R21、D286 R22、D289 R23、D292 R24、D301 R25/R26、D307 R27、D313 R28/R29、D316 R30）；**verify R21–R30 10/10**（`8532d40b` R21、`9b5dc63a` R22、`18a2c67c` R23、`3135f624` R24、`7fecac60` R25–R26、`da260a35` R27、`16839a90` R28–R29、`ba776101` R30）；**P35a–P35j + 各 2A 齐**；**P35 = 保守部分收口通过（10/10）**。
> - **IR-83 [P0] 保持 OPEN（未关闭；不新开 IR；无新 P0 族）**：P35 起点（R21）发现含 `&mut` 嵌套聚合按值复制出地点→双独占别名（Rust E0508/E0507/E0382）；R21 保守部分收口；R22–R30 逐轮收口**已确认 FN/FP**（见 §3）；**P35 结束遗留**：**无已确认 FN**（R26 后未再发现；`HashMapInsert`/`HashMapGetOrInsert` 字段来源、Vec-of-agg 嵌套、部分 Rvalue 变体**未独立验证/未覆盖**，不写成已验证）；**保守 FP/GAP 清单**（§4）→ R31+/P36；`return t.0`/`return w` 为返回引用 GAP（v1 无生命周期，非 FN）；`vec_get` 写=E-NOT-A-PLACE 结构规则（R30 ack）。
> - **B9 30/40**（R1–R30 收口；R21–R30 clean；R31–R40 属 P36/task-110）；**R31 WIP 未碰**；不预判 v57；C+4 冻结/D178；C+5=A；D193–D316 仅记录；教程 v0.3.2；verify task-100/101（R21–R30 已核；P35 终稿已出）；docs task-105/108 完成/task-109；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-106（P35）终稿；**P36 task-110 待接**。

## 1. P35 逐轮总表（R21–R30）

| 轮 | fix / 回填 | 门 | CI | borrow/测试 | 关键收口 | 独立评审 | verify |
|---|---|---|---|---|---|---|---|
| R21 | `968b7b7c`/`70a53ce5` | 905.3s/1883 PASS | `52029651798` 4/4 | 151 / 1883 | IR-83 起点；投影复制出拒；6 真 FN；4 FP→R22 | P35a `9e5fe4c9`/2A `35facf16` | `8532d40b` 54/54 |
| R22 | `57d4ac22`/`9bc74c9f` | 850.7s/1884 PASS | `52032601148` 4/4 | 152 / 1884 | 裸局部移动跟踪；`sa.w=w`/`sa.arr[0]=w`/`sa.w.inner=w` 修；新 FN A/B→R23 | P35b `ebe12520`/2A `f771757f` | `9b5dc63a` 58/58 |
| R23 | `650a1863`→`622dd121`/`6c0454e1` | **尝试1 失败 `sort_heap`**→尝试2 905.1s/1885 PASS | 尝试1 `52035541707` 失败→`52037024022` 4/4 | 153 / 1885 | 元素来源→字段/元素目标、调用实参移动、条件/循环重初始化；①③+A/B 收口；新残留 C→R24 | P35c `107cb6fc`/2A `e09e62d7` | `18a2c67c` 56/56 |
| R24 | `7948b14d`/`425bf856` | 871.4s/1886 PASS | `52039860571` 4/4 | 154 / 1886 | 元素目标←字段来源（C）；CFG 路径敏感 may-moved；P35d 3 字段路径 FP→R25 | P35d `7e682e8f`/2A `adc0b61f` | `3135f624` 58/58 |
| R25 | `c91b5f27`/`5325e630` | 820.3s/1887 PASS | `52043234024` 4/4 | 155 / 1887 | R21 4 FP（字段/元组部分移动）+ P35d 裸局部容器 + a/b/c 字段路径 CFG；移除 R21 ②；**新残留 FN A–E→R26** | P35e `91a797bd` | `7fecac60`（R25–R26） |
| R26 | `58bb550b`/`0dbc5d5b` | 796.1s/1888 PASS | `52045956329` 4/4 | 156 / 1888 | P35e A–E（容器字段/元素/解引用来源）+ R21 ① 实参/聚合字段部分移动；同语句重复移动拒；无新 FN | P35f `5c4ea5c7`/2A `407eac1a` | `7fecac60` 60/60 |
| R27 | `5037e4ca`/`e91b498e` | 895.4s/1889 PASS | `52048421279` 4/4 | 157 / 1889 | `vec_get` 值聚合元素（E0507）+ Format/Print 字段读取（E0382）；无新 FN | P35g `24efdd55`/2A `6a740377` | `da260a35` 56/56 |
| R28 | `f0c8a803`/`5ffd80d2` | 929.2s/1890 PASS | 磁盘满→清盘 `2f97fb82`→`41b8d0ff` `52055687562` 4/4 | 158 / 1890 | `vec_extend` 聚合切片（E0507/E0508）+ 闭包边界；FP 闭包整根 env；no new FN | P35h `1a0c1830`/2A `41b8d0ff`、`c1318172` | `16839a90`（R28–R29）50/50 |
| R29 | `9f29ef6b`/`7cad988a` | 928.6s/1891 PASS | 尝试1 windows DAP 偶发→attempt2 `52059086531` 4/4；`f1c06c70` `52060732333` 4/4 | 159 / 1891 | `vec_get` 值聚合共享标量读链（P35g FP）；无新 FN | P35i `9911e336`/2A `89376923` | `16839a90` 48/48 |
| R30 | `2a3996de`/`2b6f35ea` | 967.2s/1892 PASS | 尝试1 windows DAP 偶发→attempt2 `52064220697` 4/4；`0d5d9356`/`89376923` 4/4 | 160 / 1892 | `vec_get` 只读链 Index 读（P35i FP）；无新 FN | P35j `d82aa4ba`/2A `f4b4f19a`、`1c013655` | `ba776101` 46/46 |

- **合计**：10 轮门 10/10 PASS（**失败记录保留**：R23 尝试1 `sort_heap`、R28 CI linux-full 磁盘满 D306、R29/R30 尝试1 windows DAP 偶发、R22/R13 等历史偶发）；CI 10/10 轮有成功 run（R28 经清盘修复后 head `41b8d0ff`；R29/R30 经 attempt2；`f1c06c70`/`0d5d9356`/`89376923` 后续 head 亦绿）；**borrow 151→160**；**测试 1883→1892**（当前 1896/6/1890/1892）；`checks` 406；诊断码 102；**R-12 11/11 ×10**；`real_bench`/`sort_heap` 各轮通过；bins 129；无新 IR/新 P0 族；IR-83 OPEN；v56 不变。
- **verify 覆盖**：R21（54/54）、R22（58/58）、R23（56/56）、R24（58/58）、R25（60/60）、R26（60/60）、R27（56/56）、R28（50/50）、R29（48/48）、R30（46/46）——**verify 逐轮覆盖 P35 R21–R30 全部 10/10**；R21–R30 回归 0 diff（除预期 FP 修复 diff）；R-12/borrow/real_bench 独立复跑；无新 P0/新 IR。

## 2. P35 交付物（独立评审）

- 报告：`independent-review-p35a-b9-r21-2026-12-27.md`（`9e5fe4c9`/2A `35facf16`）、`p35b`（`ebe12520`/`f771757f`）、`p35c`（`107cb6fc`/`e09e62d7`）、`p35d`（`7e682e8f`/`adc0b61f`）、`p35e`（`91a797bd`）、`p35f`（`5c4ea5c7`/`407eac1a`）、`p35g`（`24efdd55`/`6a740377`）、`p35h`（`1a0c1830`/2A `41b8d0ff`/`c1318172`）、`p35i`（`9911e336`/`89376923`）、`p35j`（`d82aa4ba`/`f4b4f19a`/`1c013655`）、**`p35-final`（本文件）**；4 状态文件（status v56/matrix/candidate/rereview）。
- **报告更正/核实**：R21 `sa.w=t.0` 非 FP（D284 更正）；R22 残留②已修；R23 元素目标/字段来源类型（P35c 2A）；R27 `A27_vec_get_ref_ok` 探针无效（正确重借形式允）；R30 写=E-NOT-A-PLACE 结构规则（verify ad-hoc；→R31+ ack）。

## 3. P35 新发现/收口（IR-83 同族；无新 P0 族）

- **P35 内新确认 FN（均已在后续轮收口）**：P35e A–E（容器 API 字段/元素来源：`vec_push(vv,sa.w)` 后源再用、`Vec<Wn>` 字段复用、`vec_push(vv,sa.arr[0])`、`vec_set`/`vec_insert` 字段源复用；R26 修）；R22 新 FN A/B（调用实参移动/条件重初始化；R23 修）；R23 残留 C（元素目标←字段来源；R24 修）；R21 裸局部/元素来源（R22/R23 修）。
- **P35 内收口的 FP**：R21 4 FP（字段/元组部分移动；R25）；R21 ① 实参/聚合字段部分移动（R26）；P35d a/b/c 字段路径线性（R25）；P35g `vec_get` 字段读/格式化读（R29）；R29 字段后 Index 读（R30）；R28 闭包源/捕获拒保持；`vec_extend` 值传递保守保持。
- **P35 内新增的保守 FP/边界（→P36）**：见 §4。
- **未验证/未覆盖（不写成已验证；→P36）**：`HashMapInsert`/`HashMapGetOrInsert` 字段来源（R26 报告称已跟踪，P35f 与 verify 均未独立构造）；Vec-of-agg 嵌套 `Vec<Vec<W2>>`；`VecExtend`/`VecGet` 部分容器路径；`HashMapGet`；部分 Rvalue 变体（Format/VecGet/VecSet 剩余）；复杂/循环内重初始化组合；闭包 env 字段捕获细分。

## 4. 遗留 FP/GAP 清单（P35 结束；→R31+/P36；非已确认 FN）

| 项 | 性质 | R29/R30/verify 证据 | 方向 |
|---|---|---|---|
| 闭包整根 env 捕获（字段部分移出后闭包读目标/兄弟/arg-move 后读） | 保守 FP（Man env 复制整根；Rust 2021 不相交捕获允） | R28/P35h/verify R28–R29/R30 | 需闭包细分捕获（跨 lowering）；R31+ |
| `vec_get` 可变借用/方法（`vec_get(...).arr[0].inner.r.bump(1)`、`&mut *vec_get`） | 保守 FP（复制 `&mut` 进临时后可变借用会别名；Rust 允） | R29/R30/verify R30 | R31+ |
| 写 `vec_get(...).arr[0].inner.r.a = 9` | Man **E-NOT-A-PLACE** 结构规则（非 FN/非普通 FP；Rust 允） | verify R30 ad-hoc（R29/R30 同） | 结构性地点规则；R31+ ack |
| `vec_extend(v1, v2)` 值传递（Vec<W2>） | 保守拒（Man 复制语义；Rust `extend` 移动允；R27 已有） | R28/verify R28–R29 | 保守边界；R31+ |
| `return t.0`/`return w`（返回含引用聚合） | GAP（v1 无生命周期；返回引用设计） | 各轮/verify | GAP-03 边界（非本族 FN）；R31+ |
| Vec-of-agg 嵌套 `Vec<Vec<W2>>`/`HashMapGet`/`VecExtend` 其余路径 | 未跟踪/未覆盖 | 报告 §4/verify ack | R31+ |
| 复杂/循环内重初始化、闭包 env 其余、部分 Rvalue 变体 | 未覆盖/保守 | 报告 §4 | R31+ |
| `HashMapInsert`/`HashMapGetOrInsert` 字段来源 | **未独立验证**（报告称已跟踪；不写成已验证） | P35f/verify ack | P36 验证 |
| `Vec<&mut i64>` 重借用/标量 `vec_get`/`vec_remove`/`vec_pop` | 保持既有语义（正确） | 各轮/verify | 保持 |

## 5. 状态 / 边界 / 签署

- **P35 终稿判定**：**B9 R21–R30（10/10）复核通过（保守部分收口）**；**IR-83 [P0] 保持 OPEN（不关闭；P35 无新 P0 族/新 IR）**；**B9 30/40**；R21–R30 clean（D284/D286/D289/D292/D301/D307/D313/D316）；verify R21–R30 10/10；P35a–P35j 齐；遗留 FP/GAP→R31+/P36；未验证项不写成已验证；**R31–R40 属 P36 task-110（R31 WIP 未碰）**；不预判 v57；C+4 冻结/D178；C+5=A；D193–D316 仅记录；教程 v0.3.2；verify task-100/101；docs task-105/108 完成/task-109；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **v56 保持**：83 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 4：IR-01/02/03/83；P2 4：IR-28/29/35/38；P1 0）；closed 67；P0 45/41 闭；B8 归档 29/40；B7 归档 29/40；不预判 v57。
- **P36（task-110）**：R31–R40；每 2 轮批次独立复核/verify；同族 IR-83 直记；新 P0 族/新 IR 报 Lead；R40 后 P36 终稿 + B9 40/40 复核汇总；R31 WIP 未碰。
- 本终稿为独立评审 L2 只读汇总（P35；task-106）：汇总 P35a–P35j + 2A + verify R21–R30；**不代签 C+4 验收/发布或关闭 IR-01/02/03/83/28/29/35/38**；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+3/C+2/C+4/B9 WIP/docs WIP；未抢锁；未跑全量门/QEMU/VM（复用门/CI 记录 + 独立复跑，临时 worktree/`%TEMP%`；CI 经本机已存凭据只读查询、未打印令牌）；R31 WIP/锁未触碰；不代签/不发布/P0 不 waiver/L2。
