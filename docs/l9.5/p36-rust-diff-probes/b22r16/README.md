# B22-R16 探针（GAP-25/GL-11j 批 300）：**银行家算法（安全序列/Need/Work/资源释放）4 O 级**——5 进程 3 资源（Avail [3,3,2]）：Need[0][0]=7；Need[2][1]=0；首进程 1；安全计数 5；末进程 2；Work=[10,5,7]；序列码 13；Need 总和 35

> B22（2026-12-29 起；GL-11j/GAP-25 批 285 起；外部主线 AI 接回唯一 core writer D459/D460；B21 40/40 收口 `a4bbe524` 后不停；用户暂停后 R11 恢复）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_need_p0_r0 | Need[0][0] = 7−0 | 7 |
| T2_need_p2_r1 | Need[2][1] = 0−0 | 0 |
| T3_safe_first | 安全序列首进程 P1 | 1 |
| T4_safe_count | 安全序列长度 5 | 5 |
| T5_safe_last | 末进程 P2 | 2 |
| T6_work0 | 完成时 Work[0] = 10 | 10 |
| T7_work1 | 完成时 Work[1] = 5 | 5 |
| T8_order_code | seq[0]·10+seq[1] = 13 | 13 |
| T9_need_total | ΣNeed = 35 | 35 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：扁平 `alloc[15]`/`mx[15]`（进程×3 资源）；Need 现算 `mx−alloc`；`finish[5]`、`work[3]`、`seq[5]`；`changed` 外循环 + 内层找可满足进程（`need<=work` 三项）→ 释放 `work+=alloc`；结果打包 `[i64;16]` 返回（count/seq/work/is_safe/need_total/needs）。
- **注意**：固定 5 进程 3 资源（经典快照）；单实例/多实例资源未区分；未测不安全状态/拒绝请求；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
