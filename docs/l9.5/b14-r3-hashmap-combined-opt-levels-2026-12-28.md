# B14-R3（B14 第三轮；GAP-25/GL-11j 批 43）——HashMap 综合/边界 4 O 级：entries 乘积和、with_capacity/capacity、remove 全部+复插、覆盖 len 不变、clear 保留容量、entries 与 len 一致、get_or_insert after remove：7 形状 × 4 O 级（44/4/90/31/7/44/200）；B14 3/40——2026-12-28

> **状态（B14-R3，2026-12-28 12:2x）**：**B14 第三轮**（用户 11:53“继续。直接开40轮。每轮结束后自动下一轮。”→ 解除 D415 暂停；**D413 连续制**：不因 40 轮/批次结束停）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；**B9 40/40 收口、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1；Gate-L 仍 NOT_PASSED）**；**GL-04a/GL-04c 🟡 未完成**；**D363/D365**：每轮单次推送；**D366/D367**：public 免费；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 43：HashMap 综合/边界 4 O 级；R114）
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b14_r3_hashmap_combined_opt_levels`；归档 `b14r3/` N1–N7 + README）：
  - N1 `for (k, v) in hashmap_entries(m)`；acc += k*v（(1,2),(3,4),(5,6)）→ **44**；
  - N2 `hashmap_with_capacity(10usize)`；len 0；capacity>=10；插 10 键 len 10 → **4**；
  - N3 insert 1,2,3；逐个 remove；len 0；insert(9,90)；len 1；get(9) → **90**；
  - N4 insert(1,1),(1,2),(1,3)；len 1；get(1)*10+len → **31**；
  - N5 with_capacity(8)；insert 2；c1；clear；c2==c1；len 0 → **7**；
  - N6 4 键；`vec_len(hashmap_entries(m))*10 + hashmap_len(m)` → **44**；
  - N7 get_or_insert(2,20)；remove(2)；get_or_insert(2,200) → **200**；
  - **7 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 28 运行、全部 exit 0/值正确、stderr 空**。
- **记录**：`hashmap_with_capacity(10)` 后 `hashmap_capacity(m) >= 10`；clear 保留容量（c1==c2）；remove 全部后 len 0 可复插；entries 长度 == len；remove 后 get_or_insert 重新按 default 插入。
- 结果：`miscompile_probes` 58→**59/59**；探针 `b14r3/`；矩阵 129 行不变；`summary.r114`；矩阵 MD 批 43 记录。

## 2. 验证（B14-R3；binary sha `AADCC60594F1B8FA` 沿用——无编译器改动）
- `miscompile_probes` **59/59**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA`）；总测试 1965→**1966**；evidence OK（129/1970/6/1964/1966）。
- **CI 回填（本轮查询）**：**B14-R1 `ac5ed915` run 52221082227 in_progress att1**；**B14-R2 `bb44c460` run 52221843220 in_progress att1**；Lead docs run 52220507295 `43b05c4b` in_progress；B13 终稿产品轮 32/32 success（R9/R35 att2；R35 att1 infra failure 保留；R9 att1 P-18 候选保留）；B13 clean 0/40 不变。公开仓 runner 队列延迟；不预判。
- **锁/全量门**：`ai-write.lock` 本轮仍 busy（Lead 并行 task-170 verify 占用）→ **全量门未跑**；**B14-R3 不称 clean**；锁窗口待补跑。
- **并行（Lead）**：task-170 verify（Ubuntu strict air-gap/Debian）running；D398 待用户；不关 GL-01/GL-10；无新 Lead 提交（HEAD=`bb44c460`，本线 R2）。

## 3. 边界（诚实）
- **B14-R3**：只增 4 O 级运行探针（不改编译器语义；binary 未变）；**不写成“已验证/无错编译保证”**（样本 7 形状 × 4 O 级，非穷尽）；**B13 40/40 自停，clean 0/40**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B14 3/40；非 B13/B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）。
- **后续（B14-R4+，连续制）**：GAP-25/GL-11j 批 44（HashMap 收尾：remove 部分键后 entries、增长后 remove、多表并置、HashMap 作为 enum 载荷? 探测边界等）或转入 GAP-07/GL-04d/GL-04c M1（task-147；3 spikes）；锁窗口全量门；CI 回填 R1–R3。
