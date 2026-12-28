# B14-R1（B14 第一轮；GAP-25/GL-11j 批 41）——`HashMap<i64,i64>` 基础操作 4 O 级：insert/get/覆盖、contains/len、remove、get_or_insert、entries for 解构、clear+复插：6 形状 × 4 O 级（130/31/30/200/60/170）；B14 1/40——2026-12-28

> **状态（B14-R1，2026-12-28 15:5x）**：**B14 第一轮**（用户 11:53“继续。直接开40轮。每轮结束后自动下一轮。”→ 解除 D415 暂停；D413 连续制：不因 40 轮/批次结束停）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；**B9 40/40 收口、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1；Gate-L 仍 NOT_PASSED）**；**GL-04a/GL-04c 🟡 未完成**；**D363/D365**：每轮单次推送；**D366/D367**：public 免费；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 41：HashMap<i64,i64> 4 O 级；R112）
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b14_r1_hashmap_ops_opt_levels`；归档 `b14r1/` M1–M6 + README）：
  - M1 insert(1,10),(2,20),insert(1,11)；get(1)*10+get(2) → **130**；
  - M2 insert 3 键；len=3；contains(2) 真；contains(9) 假 → **31**；
  - M3 insert 1,2；remove(1) 真、remove(9) 假；len*10+get(2) → **30**；
  - M4 get_or_insert(5,50)=50；get_or_insert(5,999)=50（不覆盖）；len=1；a+b+len*100 → **200**；
  - M5 `for (k, v) in hashmap_entries(m)`；acc += k*10+v（(1,10),(2,20)）→ **60**；
  - M6 insert(3,30)；clear；len=0；insert(7,70)；len*100+get(7) → **170**；
  - **6 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 24 运行、全部 exit 0/值正确、stderr 空**。
- **记录**：HashMap 仅 `i64` 键/值（非 i64 → E-UNSUPPORTED；B18/B19 值聚合 N/A 不变）；`hashmap_get` 缺键=有定义失败/panic（本批不取缺键）；`hashmap_remove` 存在才删返回 bool；`get_or_insert` 已存在返回旧值不覆盖；`for (k,v) in hashmap_entries(m)` 元组解构可用；`hashmap_keys/values` 亦可（未归档）。
- 结果：`miscompile_probes` 56→**57/57**；探针 `b14r1/`；矩阵 129 行不变；`summary.r112`；矩阵 MD 批 41 记录。

## 2. 验证（B14-R1；binary sha `AADCC60594F1B8FA` 沿用——无编译器改动）
- `miscompile_probes` **57/57**（本地，B14-R1 新测）；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA`）；总测试 1963→**1964**；evidence OK（129/1968/6/1962/1964）。
- **锁/全量门**：`ai-write.lock` 本轮 busy（Lead 并行 task-170 verify Ubuntu air-gap 占用：PID 5536 + qemu）；**全量门未跑**；**B14-R1 clean 不能宣称**（待锁窗口/verify 完成补跑 `scripts\check.cmd`）。
- **CI**：B14-R1 本轮 push 触发（下轮回填）；B13 终稿 CI：产品轮 32/32 success（R9/R35 att2；R35 att1 infra failure 保留；R9 att1 P-18 候选保留）；B13 clean 0/40 不变。
- **并行**：Lead D416–D418：task-170 verify（Ubuntu strict air-gap/Debian，running）、task-171 docs `94959683` 验收（GL-01 Rocky10 同步）、task-172 independent `43b05c4b` 验收（D398 证据/选项；只读不代签）；D398 仍待用户；不关 GL-01/GL-10。

## 3. 边界（诚实）
- **B14-R1**：只增 4 O 级运行探针（不改编译器语义；binary 未变）；**不写成“已验证/无错编译保证”**（样本 6 形状 × 4 O 级，非穷尽）；**B13 40/40 自停，clean 0/40**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B14 1/40；非 B13/B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）。
- **后续（B14-R2+，连续制 D413）**：GAP-25/GL-11j 批 42（HashMap 进阶：keys/values 求和、get 缺键 panic 边界归档、增长/reserve、struct 持有 HashMap、Vec<HashMap>? 等）→ GAP-07/GL-04d → GL-04c M1（task-147；3 spikes 前置；v2 `eefb0cbb`；非竞争）→ GL-11j；GAP-03 余（E5/E6）；GL-04a；锁窗口全量门。
