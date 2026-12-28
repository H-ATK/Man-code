# B14-R4（B14 第四轮；GAP-25/GL-11j 批 44）——HashMap 收尾/边界 4 O 级：remove 部分后 entries、增长后 remove、多表并置、enum 载荷 HashMap、循环 get_or_insert、覆盖后 entries、remove 后 keys/values：7 形状 × 4 O 级（160/250/59/10/135/120/44）；B14 4/40；CI B14-R1 4/4 success——2026-12-28

> **状态（B14-R4，2026-12-28 12:3x）**：**B14 第四轮**（用户 11:53“继续。直接开40轮。每轮结束后自动下一轮。”→ 解除 D415 暂停；**D413 连续制**：不因 40 轮/批次结束停）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；**B9 40/40 收口、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1；Gate-L 仍 NOT_PASSED）**；**GL-04a/GL-04c 🟡 未完成**；**D363/D365**：每轮单次推送；**D366/D367**：public 免费；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 44：HashMap 收尾/边界 4 O 级；R115）
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b14_r4_hashmap_boundary_opt_levels`；归档 `b14r4/` P1–P8 + README）：
  - P1 insert (1,10)..(4,40)；remove(2)；len 3；entries 和 k*10+v → **160**；
  - P2 100 键 i→i；remove 偶数键（50）；len 50；entries 值 sum/10 → **250**；
  - P3 两表并置：get(a,2)+get(b,2)+len(a)+len(b) → **59**；
  - P4 `enum E { A(HashMap<i64,i64>), B(i64) }`；E::A(m)；match 表达式臂 `E::A(t) => hashmap_get(t,1i64)` → **10**；
  - P6 while i<10：`hashmap_get_or_insert(m,i,i*3)`；acc；len 10 → **135**；
  - P7 insert(1,10),(2,20),insert(1,100)；entries 值和 → **120**；
  - P8 insert 1,2,3；remove(2)；keys 和 4 + values 和 40 → **44**；
  - **7 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 28 运行、全部 exit 0/值正确、stderr 空**。
- **记录（v1 语法边界）**：enum 载荷可含 `HashMap<i64,i64>`；**match 块臂 `=> { ... }` 仍 E-PARSE-EXPR**（表达式臂可）；`for (k,v) in entries` 中 `k` 未使用触发 `W-UNUSED-VARIABLE`（`k * 0i64` 消除）。
- 结果：`miscompile_probes` 59→**60/60**；探针 `b14r4/`；矩阵 129 行不变；`summary.r115`；矩阵 MD 批 44 记录。

## 2. 验证（B14-R4；binary sha `AADCC60594F1B8FA` 沿用——无编译器改动）
- `miscompile_probes` **60/60**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA`）；总测试 1966→**1967**；evidence OK（129/1971/6/1965/1967）。
- **CI 回填（本轮查询）**：**B14-R1 `ac5ed915` run 52221082227 success 4/4 att1**（新确认）；**B14-R2 `bb44c460` run 52221843220 in_progress att1**；**B14-R3 `0388b557` run 52222544493 in_progress att1**；Lead docs run 52220507295 `43b05c4b` success；B13 终稿产品轮 32/32 success（R9/R35 att2；R35 att1 infra failure 保留；R9 att1 P-18 候选保留）；B13 clean 0/40 不变。
- **锁/全量门**：`ai-write.lock` 本轮仍 busy（Lead 并行 task-170 verify 占用）→ **全量门未跑**；**B14-R4 不称 clean**；锁窗口待补跑。
- **并行（Lead）**：task-170 verify（Ubuntu strict air-gap/Debian）running；D398 待用户；不关 GL-01/GL-10；HEAD=`0388b557`（本线 R3）。

## 3. 边界（诚实）
- **B14-R4**：只增 4 O 级运行探针（不改编译器语义；binary 未变）；**不写成“已验证/无错编译保证”**（样本 7 形状 × 4 O 级，非穷尽）；**B13 40/40 自停，clean 0/40**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B14 4/40；非 B13/B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）。
- **后续（B14-R5+，连续制）**：HashMap 4 批（41–44）共 27 形状×4 O 已归档；下一阶段按队列转 **GAP-07/GL-04d 评审/语言层可行项** 或 **GL-04c M1（task-147；3 spikes 前置；v2 `eefb0cbb`）**，并继续 GL-11j 补强/锁窗口全量门；CI 回填 R2–R4。
