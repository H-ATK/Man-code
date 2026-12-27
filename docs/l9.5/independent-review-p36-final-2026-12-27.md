# 独立评审 P36 终稿 + B9 40/40 复核汇总：P36（R31–R40）**技术核通过（FN=2 族含嵌套/别名链全部修复；R40 门 765s PASS）**；**clean 31/40（R1–R31）**；**R32–R40 未 clean（全因 D321 CI 账单阻塞，非代码/门失败）**；**P36a 阻塞、P36b/P36c 不 clean**；**FN-OPEN 0（按 R37–R39 verify + 独立探针；R40 final verify 待）**；**IR-83 [P0] 保持 OPEN**；v56（不预判 v57）（2026-12-27；D320–D345）

> 角色：独立评审 AI `independent-review`（P36 task-110；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：D320 三波（P36a=R31–R32；P36b=R33–R36；P36c/final=R37–R40）；D345 R40 收口（`51cf74d2`；门 765s PASS；CI 账单；B9 40/40；P36 终稿）。
> **P36 终稿判定（独立评审）**：
> - **B9 40/40 轮次收口（P33→P36）**；**P36 = R31–R40**：P36a（R31–R32）、P36b（R33–R36）、P36c/final（R37–R40）跑完；**技术核通过**：FN=2 族（D325 闭包体元素来源/按值移出字段；FnOnce 闭包重复调用/复制；嵌套/别名链）**全部修复**（R34/R35/R37/R38/R39；独立复核 16/16、G1/G2+8 变体、R37 28/28、A43 5/5、FnA/FnB 5/5+我 12 例）；**R40 final 全量门 765s PASS**（`16:47:44–17:00:29`；R39 树 `da7e29f5`；evidence 129/1904/6/1898/1900；QEMU 8/8；TOTAL 34；contract-all warn=2）；矩阵 R40 版 109 行；**FN-OPEN 0**。
> - **clean 31/40（R1–R31）；未 clean 9/40（R32–R40）**——**全部因 D321 CI 账单阻塞（Actions job 未启动；最后成功 R31 `52069690900`）；非代码/门失败**（R32 门 853.4s/1894 PASS；R36 波末门 758s PASS；R40 final 门 765s PASS）；**P36a 阻塞（R32 CI）、P36b 不 clean、P36c 不 clean**（CI 账单 + verify 收尾）；**R40 final verify 待**；**不宣称 P36 clean / B9 clean 40/40**。
> - **IR-83 [P0] 保持 OPEN（不关闭；不新开 IR/P0 族；P0 不 waiver）**；v56（83 发现；OPEN 8：P0 4 IR-01/02/03/83；P2 4；closed 67；P0 45/41）；B8 归档 29/40；B7 归档 29/40；**Gate-L NOT PASSED；1.0 未完成；无发布；L2**；R41+/post-B9 处理冻结 FP/GAP/未验证项。

## 1. P36c（R37–R40）+ R40 final 总表

| 轮 | fix/回填 | 内容 | 门/CI | 计数 | verify/独立复核 | 状态 |
|---|---|---|---|---|---|---|
| R37 | `1fa3347d`/`5dc7f0ce` | **FN-2 修复**：FnOnce 闭包消费/线性化（`check_closure_consumption`；D337 4 缺口全拒；A40 族 FP） | 波内（R40 波末门） | 1898/166 | verify `014574e8` 28/28；我独立复核（旧例 R35→R37 全 0→1；零回归；单次/只读运行正常） | 收口（未 clean） |
| R38 | `701adcfa`/`2446faea` | **A43 嵌套传递修复**（`closure_body_uses_caps`+不动点；K1/K2/K5/K8/K10 拒） | 波内 | 1899/167 | verify `27c82fc2`（A43 5/5）；我独立复核 + **发现残留 FnA/FnB（真实别名）** | 收口（未 clean） |
| R39 | `da7e29f5`/`1b09172b` | **FnA/FnB 修复**（闭包体内可消费 cap 计数 + 别名/嵌套合并不动点；A47 只读内层两次 FP） | 波内 | 1900/168 | verify `27c82fc2`（FnA/FnB 5/5；16/16；0 diff 2134 runs）；我独立复核（12 例 0→1；零回归；边界 aligned） | 收口（未 clean） |
| R40 | `545d8bff`/`51cf74d2` | **P36c/final**：P36 终稿 + B9 40/40 摘要；R40 全量门 + CI 尝试 | **门 765s PASS**（R39 树；16:47:44–17:00:29）；**CI 账单阻塞**（run `52083678580` 4 jobs 0 steps） | 1900/168 | R40 final verify 待；我核门/CI/矩阵 | 收口（不 clean） |

- **R40 final 门**：`QUALITY GATE PASSED`；`TOTAL: fail=0 warn=2 info=5`；`TOTAL 34 passed`；evidence OK（bins 129/tests 1904/ignored 6/cargo-passed 1898/门预期 1900）；QEMU 8/8；`borrow_soundness` 168/168；诊断码 102；R-12 11/11；clippy；17 套件；`real_bench`/`sort_heap` 通过；孤儿 0。门在 R39 树 `da7e29f5`（含 R34/R35/R37/R38/R39 全部修复），R40 无代码改动。
- **CI**：R32–R40 全部 run 均 `completed/failure`、4 jobs 0 steps、billing annotation（D321）；最后成功 R31 `4bd0e45c` run `52069690900`（4/4）；**不跳 CI/不 waiver/不伪造**；待用户选 CI 方案（A 修账单保持私有 / B 临时公开 Man_code 需明确授权 / C 替代 CI）。
- **clean 计数**：**31/40 clean（R1–R31）**；未 clean 9/40（R32–R40，全部 CI 账单）；R33–R35/R37–R39 为波内轮（定向预检；无独立全量门，符合 D320 波次制）；R36 波末门 758s PASS、R40 final 门 765s PASS。

## 2. P36 终稿：FN/FP/GAP/未验证（独立复核）

- **FN=2 族（含嵌套/别名链）全部修复**：
  - D325 族：A26（闭包体元素来源）FIXED R34（我 16/16；verify `b365ac13`/`344e6b95`）；A29（闭包体按值移出字段→外层再用）FIXED R35（我 G1/G2+8 变体；verify `498e5196` 40/40）。
  - FN-2：A34/A35/A39（FnOnce 重复调用/复制/线性化）FIXED R37（我 16+ 例；verify `014574e8` 28/28）；A43（嵌套传递）FIXED R38（我 K 探针 + verify `27c82fc2` 5/5）；A45/A46（FnA 内层两次、FnB 别名链后嵌套；真实运行时别名 `a0=33 a1=33 b1=99`）FIXED R39（我 12 例 0→1；verify `27c82fc2` 5/5）；**FN-OPEN 0**（按 R37–R39 verify + 我的独立探针；R40 final verify 待）。
  - **修正记录**：R38 曾称“FN-OPEN 0”；我在 R38 复核发现 FnA/FnB 残留真实别名（矩阵 2F `814ea1de`）→ R39 修复；R37 独立确认/R38/R39 修复均已记；R40 终稿 `FN-OPEN 0` 以 R39 修复 + verify 为准。
- **FN-DIFF（Rust 保守；运行时安全；非 P0；接受文档化不修）**：C23/C23b（循环内字段重借用；Rust E0499）、A32（H7/H8 闭包移出字段后重初始化；Rust E0499）；我复核未见真实别名；不写成已验证。
- **FP 冻结（→R41+/post-B9；不写成已验证）**：A13 捕获后共享读被捕获路径；A14 嵌套闭包；A15 FnMut 写 env；**A16/D10** 直接移出 `&mut` 字段（`&mut *`/方法替代允；冻结待 Lead 确认）；A17 间接读 env（窄化）；A18 根 `&mut` 写；**A40 族**（if/else 各一次、提前返回守卫、if/else 各 return、分支 alias 各一次；Rust 允/Man 拒；D340 冻结）；**A47**（只读内层闭包两次；Rust 允/Man 拒；R39 新）；B6 `vec_extend(v1,v2)` 值传递；B7 `vec_extend` Vec<i64> 元素；B13 `vec_get` 可变/`&mut *vec_get`；B14 `vec_get` 写（E-NOT-A-PLACE 结构规则）；剩余复杂重初始化（未穷尽）。
- **GAP**：E5/E6（`return t.0`/`return w`/返回引用；v1 无生命周期）→ GAP-03；不宣称已支持。
- **未验证/未覆盖（不写成已验证）**：HashMap 聚合值（B18/B19=N/A；仅 `HashMap<i64,i64>`；E-UNSUPPORTED）；Vec-of-agg 嵌套/`VecExtend`/`VecGet` 残余；部分 Rvalue；复杂/循环重初始化；**形参闭包/跨函数/更复杂嵌套**（R40+ 保守）；`&mut` 字段直移冻结确认。
- **矩阵**：主线 R40 版 109 行：`CLOSED 80 / FP 11 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 8`；独立矩阵 `8b4d800a`/`434974e9`/`32cf8fa2`/`bcd84427`/`907f0b9e`/`814ea1de`/`c5209e3d` 与之一致（含 2C/2D/2E/2F/2G 更正）。

## 3. B9 40/40 复核汇总（独立评审）

| 区间 | 波次 | 结果 | 终稿/verify |
|---|---|---|---|
| R1–R10 | P33（B8 归档后新批） | 10/10 收口归档 PASS | 归档 10/10 PASS |
| R11–R20 | P34 | 10/10 收口 | 终稿 `c2c632e2`；verify 10/10、354 checks |
| R21–R30 | P35 | 10/10 收口/clean | 终稿 `e5dcab73`（D317 验收）；verify R21–R30 10/10 |
| R31 | P36a | **clean** | D322；verify `50571964` |
| R32 | P36a | 收口；门 853.4s/1894 PASS；**CI 账单未 clean** | 技术核 `fcb84d8b`（非 clean） |
| R33–R36 | P36b | 收口；R36 门 758s PASS；**CI 账单不 clean** | P36b 复核 `dd83f02f`（技术核通过；不 clean） |
| R37–R40 | P36c | 收口；R40 门 765s PASS；**CI 账单不 clean** | R37 `014574e8` 28/28；R38/R39 `27c82fc2`；R40 final verify 待；P36c 不 clean |

- **B9 = 40 轮收口**（P33 10 + P34 10 + P35 10 + P36 10）；**clean 31/40（R1–R31）**；未 clean 9/40（R32–R40；全因 D321 CI 账单）——**不是 40/40 全 clean**；B8 归档 29/40；B7 归档 29/40；**B9 结束/自停**（Lead 定）。
- **测试/证据终值**：`borrow_soundness` 168/168；总测试 **1900**（bins 129；ignored 6；passed 1898 + 2 显式 ignored 重跑）；`checks` 406；诊断码 102；R-12 11/11；示例 19；`real_bench`/`sort_heap`；17 套件；clippy；evidence OK（B2 168/checks 406）。
- **独立评审 P36 全程交付**：矩阵 `8b4d800a`（P36 前置；D322 验收）→ 2A `6f867300`（H33 HashMap N/A）→ 2B `434974e9`（D325 FN-1 确认）→ 2C `32cf8fa2`（R34 修复 16/16；C12/多 cap 更正）→ 2D `bcd84427`（R35 复核；**FN-2 发现**；C23 确认）→ 2E `907f0b9e`（R37 复核；A40 族扩展）→ 2F `814ea1de`（R38 复核；**FnA/FnB 残留发现**）→ 2G `c5209e3d`（R39 复核；A47）→ **P36b 复核 `dd83f02f`** → **P36 终稿（本文件）**；另 `P35 终稿 e5dcab73`。
- **verify 覆盖（B9）**：P33 归档 10/10；P34 10/10（354 checks）；P35 10/10（R21–R30）；P36：R31 `50571964`、R32 技术核 `fcb84d8b`、R33 无代码、R34 `b365ac13`/`344e6b95`、R35/R36 `498e5196`、R37 `014574e8`、R38/R39 `27c82fc2`、**R40 final verify 待**；P36a 待 R32 CI 重跑；P36b 待 R33–R36 CI + verify 补全；P36c 待 R37–R40 CI + R40 verify。

## 4. 状态/边界/签署

- **P36 终稿判定（独立评审）**：**B9 40/40 轮次收口；P36（R31–R40）技术核通过（FN=2 族含嵌套/别名链全部修复；R34 16/16、R35 40/40、R37 28/28、R38/R39 5/5、R40 门 765s PASS、矩阵 109 行）；P36 不 clean：clean 31/40（R1–R31）、R32–R40 未 clean 全因 D321 CI 账单阻塞（非代码/门失败）；P36a 阻塞、P36b/P36c 不 clean；R40 final verify 待**；不宣称 P36 clean/B9 40/40 全 clean。
- **IR/FN**：FN=2 族全部修复；FN-OPEN 0（按 R37–R39 verify + 独立探针；R40 verify 待）；FN-DIFF C23/C23b/A32 接受；FP 冻结 A13/A14/A15/A16-D10/A17/A18/A40/A47/B6/B7/B13/B14+剩余复杂重初始化；GAP-03；HashMap B18/B19=N/A；**IR-83 [P0] 保持 OPEN（不关闭；不新开 IR/P0 族；P0 不 waiver）**；关闭时机由 Lead/verify 在余留 verify/CI 收尾后决定。
- **v56 保持**：83 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 4：IR-01/02/03/83；P2 4：IR-28/29/35/38；P1 0）；closed 67；P0 45/41；不预判 v57。
- **边界**：C+4 冻结/D178；C+5=A；D193–D345 仅记录；D326/D331/D334/D336/D338/D343 编辑器/函数定位条/文件关联仅设计记录（EMB/DRV/LIB 首期；ISO/APP 暂缓；语言 Gate-L 不变；未实现）；教程 v0.3.2；verify task-100/101（B9 覆盖见 §3；R40 待）；docs task-105/108 完成/task-109；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；**B9 结束，下一阶段顺序 B9→Gate-L 其他关键块→Gate-L→Gate-E→Gate-S（D320）**；R41+/post-B9 待 Lead/用户（冻结 FP、GAP-03、HashMap 聚合值、complex reinit、形参闭包/跨函数、CI 账单方案）。
- **CI 待用户**：A 修账单保持私有（推荐）/ B 临时公开 Man_code（需明确授权）/ C 替代 CI；不跳 CI/不 waiver。
- 本终稿为独立评审 L2 只读（P36；task-110；B9 40/40 汇总）：汇总 P36a–P36c + R40 final + 矩阵 2A–2G + P36b 复核 + verify 记录；不代签/不关 IR/不发布/不把未验证写成已验证；未改被审/WIP/锁；未跑全量门（复用 R32/R36/R40 门日志 + 独立探针/构建；CI 经已存凭据只读查询、未打印令牌）；R40 final verify/R40 CI/剩余 verify 收尾由 Lead/verify 继续。
