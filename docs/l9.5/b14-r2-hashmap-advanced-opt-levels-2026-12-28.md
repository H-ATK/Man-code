# B14-R2（B14 第二轮；GAP-25/GL-11j 批 42）——HashMap 进阶 4 O 级：keys/values 求和、struct 持有 HashMap、返回/按值传参、200 键增长、try_reserve/reserve、循环内自动 Drop、负/大键：7 形状 × 4 O 级（66/75/70/200/110/30/62）；B14 2/40——2026-12-28

> **状态（B14-R2，2026-12-28 12:3x）**：**B14 第二轮**（用户 11:53“继续。直接开40轮。每轮结束后自动下一轮。”→ 解除 D415 暂停；**D413 连续制**：不因 40 轮/批次结束停）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；**B9 40/40 收口、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1；Gate-L 仍 NOT_PASSED）**；**GL-04a/GL-04c 🟡 未完成**；**D363/D365**：每轮单次推送；**D366/D367**：public 免费；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 42：HashMap 进阶 4 O 级；R113）
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b14_r2_hashmap_advanced_opt_levels`；归档 `b14r2/` K1–K7 + README）：
  - K1 `for k in hashmap_keys(m)` 和 6；`for v in hashmap_values(m)` 和 60 → **66**；
  - K2 `Holder(hashmap_new())`（struct 持有 HashMap）；insert(h.m,7,70),(1,5)；get(7)+get(1) → **75**；
  - K3 `fn make() HashMap<i64,i64>`；`fn take(m: HashMap<i64,i64>)`；take(make()) → **70**；
  - K4 `while i<200 { hashmap_insert(m, i, i*2); i+=1 }`；len=200；get(100) → **200**；
  - K5 `hashmap_try_reserve(m,4)` 真；`hashmap_reserve(m,16)`；insert 5/6；50+60 → **110**；
  - K6 `while i<3 { let mut m=hashmap_new(); insert(i,i*10); acc+=get(m,i) }` → **30**（自动 Drop）；
  - K7 insert(-5,55)、insert(1000000000,7)；get 两者 → 55+7 → **62**；
  - **7 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 28 运行、全部 exit 0/值正确、stderr 空**。
- **记录（v1 语法边界）**：**结构体命名域字面量 `Holder { m: ... }` 表达式位 → E-PARSE-EXPR「需要表达式却看到 `{`」**；**位置式 `Holder(hashmap_new())` 可**（K2）；`hashmap_keys`/`hashmap_values` 快照 for 可；HashMap 返回值/按值传参可；循环内 HashMap 自动 Drop 可；负键与大键可；`hashmap_try_reserve`/`hashmap_reserve` 可。
- 结果：`miscompile_probes` 57→**58/58**；探针 `b14r2/`；矩阵 129 行不变；`summary.r113`；矩阵 MD 批 42 记录。

## 2. 验证（B14-R2；binary sha `AADCC60594F1B8FA` 沿用——无编译器改动）
- `miscompile_probes` **58/58**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA`）；总测试 1964→**1965**；evidence OK（129/1969/6/1963/1965）。
- **CI 回填**：**B14-R1 `ac5ed915` run 52221082227 in_progress att1**（本轮查询；下轮继续回填）；B13 终稿 CI 产品轮 32/32 success（R9/R35 att2；R35 att1 infra failure 保留；R9 att1 P-18 候选保留）；B13 clean 0/40 不变。
- **锁/全量门**：`ai-write.lock` 本轮仍 busy（Lead 并行 task-170 verify 占用）→ **全量门未跑**；**B14-R2 不称 clean**；锁窗口待补跑。
- **并行（Lead）**：D419 `87dd7ec0` 确认 B14 启动 1/40（R1 `ac5ed915`；57/57；1964；全量门因 task-170 占锁未跑；不称 clean）；task-170 verify（Ubuntu strict air-gap/Debian）running；D398 待用户；不关 GL-01/GL-10。

## 3. 边界（诚实）
- **B14-R2**：只增 4 O 级运行探针（不改编译器语义；binary 未变）；**不写成“已验证/无错编译保证”**（样本 7 形状 × 4 O 级，非穷尽）；**B13 40/40 自停，clean 0/40**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B14 2/40；非 B13/B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）。
- **后续（B14-R3+，连续制）**：GAP-25/GL-11j 批 43（HashMap 综合：entries/keys/values 组合、remove 全部后 len/再插、struct 持有+方法、HashMap 嵌套? 等）或 GAP-07/GL-04d → GL-04c M1（task-147；3 spikes）→ GL-11j；GAP-03 余（E5/E6）；GL-04a；锁窗口全量门。
