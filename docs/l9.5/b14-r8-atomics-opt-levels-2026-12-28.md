# B14-R8（B14 第八轮；GAP-25/GL-11j 批 45）——原子内建 4 O 级运行值：load/store seq_cst、fetch_add ×2、xchg、cmpxchg 成功/失败、u32 fetch_add、release→acquire 配对、fetch_add acq_rel：7 形状 × 4 O 级（42/25/16/10/13/77/4）；B14 8/40；CI B14-R3 4/4 success——2026-12-28

> **状态（B14-R8，2026-12-28 12:4x）**：**B14 第八轮**（用户 11:53“继续。直接开40轮。每轮结束后自动下一轮。”→ 解除 D415 暂停；**D413 连续制**：不因 40 轮/批次结束停）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；**B9 40/40 收口、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1；Gate-L 仍 NOT_PASSED）**；**GL-04a/GL-04c 🟡 未完成**；**D363/D365**：每轮单次推送；**D366/D367**：public 免费；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 45：原子内建 4 O 级；R116；GL-04c M1 基线）
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b14_r8_atomics_opt_levels`；归档 `b14r8/` A1–A7 + README）：
  - A1 store_u64(42,4)；load_u64(4) → **42**；
  - A2 store(10,4)；fetch_add(5,4) 两次→10,15；x+y → **25**；
  - A3 store(7,4)；xchg(9,4)→7；load→9；old+now → **16**；
  - A4 L32=0；cmpxchg(L,0,1,3)→0；再次→1；o1+o2*10 → **10**；
  - A5 store_u32(5,0)；fetch_add(3,0)→5；load→8；old+now → **13**；
  - A6 store_u64(77,2=release)；load_u64(1=acquire) → **77**；
  - A7 store(1,2)；fetch_add(2,3=acq_rel)→1；load(1)→3；old+now → **4**；
  - **7 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 28 运行、全部 exit 0/值正确、stderr 空**；全部 `unsafe` + `static mut AtomicU64/AtomicU32`。
- **记录**：原子内建 API：`atomic_load_u64/u32(A, order)`、`atomic_store_u64/u32(A, v, order)`、`atomic_fetch_add_u64/u32(A, v, order)`、`atomic_xchg_u64/u32(A, v, order)`、`atomic_cmpxchg_u64/u32(A, expected, new, order)`；order 0=relaxed/monotonic、1=acquire、2=release、3=acq_rel、4=seq_cst；`cmpxchg` 返回旧值（成功当旧==expected）；`static mut` 原子访问需 `unsafe`（缺则 E-UNSAFE-REQUIRED）。
- 结果：`miscompile_probes` 60→**61/61**；探针 `b14r8/`；矩阵 129 行不变；`summary.r116`；矩阵 MD 批 45 记录。**GL-04c M1 基线证据**（为 task-147 实现提供现有原子内建 4 O 级运行值基线；不改变 GL-04c 状态）。

## 2. 验证（B14-R8；binary sha `AADCC60594F1B8FA` 沿用——无编译器改动）
- `miscompile_probes` **61/61**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA`）；总测试 1967→**1968**；evidence OK（129/1972/6/1966/1968）。
- **CI 回填（本轮查询）**：**B14-R3 `0388b557` run 52222544493 → success 4/4 att1（新确认）**；**B14-R4 `98671d47` run 52223316315 in_progress att1**；B14-R1 `ac5ed915`、R2 `bb44c460` 4/4 success；R5–R7 docs-only skip；Lead docs `43b05c4b` success；B13 终稿产品轮 32/32 success（R9/R35 att2；R35 att1 infra failure 保留；R9 att1 P-18 候选保留）；B13 clean 0/40 不变。
- **锁/全量门**：`ai-write.lock` 本轮仍 busy（Lead 并行 task-170 verify 占用）→ **全量门未跑**；**B14-R8 不称 clean**；锁窗口待补跑。
- **并行（Lead）**：task-170 verify（Ubuntu strict air-gap/Debian）running；D398 待用户；不关 GL-01/GL-10；HEAD=`683378e5`（本线 R7）。

## 3. 边界（诚实）
- **B14-R8**：只增 4 O 级运行探针（不改编译器语义；binary 未变）；**不写成“已验证/无错编译保证/多核安全”**（单线程；样本 7 形状 × 4 O 级，非穷尽）；**B13 40/40 自停，clean 0/40**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B14 8/40；非 B13/B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）。
- **后续（B14-R9+，连续制）**：**task-147 M1 实现第一刀**（内置泛型类型 `SpinLock<T>`/`Once<T>`、`spin_new`/`once_new` 常量初始化、`spin_lock`/`call_once`/`once_get` 检查/lowering；按 v2 规格；先核对 `TyData`/builtin 设施与原子路径）；GL-11j 补强；锁窗口全量门；CI 回填 R4；GAP-07/GL-04d、GAP-03 余、GL-04a。
