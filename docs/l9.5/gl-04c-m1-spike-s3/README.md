# GL-04c M1 spike S3 探针（B14-R7）：LLVM CAS 序 / acquire-release / payload 读位置 / 原子不被优化掉

> 只读调查；不改核心/不实现 SpinLock/Once；B14-R7（2026-12-28）；binary `AADCC60594F1B8FA` 沿用；无付费；不称安全/多核；不预判 v57。

| 文件 | 内容 | 结果 |
|---|---|---|
| S3_atomic_orders.man | `static mut STATE: AtomicU32`；`atomic_load_u32(STATE,1)`（acquire）；`atomic_store_u32(STATE,2,2)`（release）；`while atomic_cmpxchg_u32(LOCK,0,1,3)!=0 {}`（order 3）；`atomic_store_u32(LOCK,0,2)` | `--check` OK；-O0/-O2/-O3/-Os run 0 |
| S3_once_payload.man | 模拟 Once：acquire load state；Done 才 `return *PAYLOAD`；否则 `*PAYLOAD=42`；release store state；两次调用 once_like；spin_lock/acquire+release 环绕 | `--check` OK；**-O0/-O2/-O3/-Os run 42（一致）** |

## 关键点（IR 全部 4 O 级一致）
- `%t1 = load atomic i32, ptr %t0 acquire, align 4`（STATE acquire）
- `store atomic i32 2, ptr %t10 release, align 4`（STATE release）
- `%t1 = cmpxchg ptr %t0, i32 0, i32 1 acq_rel acquire, align 4`（**成功=acq_rel，失败=acquire**）
- `store atomic i32 0, ptr %t0 release, align 4`（spin_release）
- payload `load i64, ptr %t7` 仅在 Done 分支（bb1）内；payload 写（`store i64 42`）在 release store STATE 之前。
- asm x86_64（-O2/-O3/-Os）：spin 循环 `lock cmpxchgl` 保留并 `jne` 回环；Once 路径 `movl STATE` → `cmpl $2` → 分支 → payload 读（成功）/ `movb $1, PAYLOAD` 然后 `movl $2, STATE`（失败路径）；acquire load/release store 在 x86_64 TSO 降为普通 `mov`（正确；无多余 fence）；`lock` 前缀未被优化掉。
- 结论见 `docs/l9.5/gl-04c-m1-spike-s3-llvm-atomic-2026-12-28.md`：**S3 条件通过**（现有 lowering 顺序语义可满足；实现期 Once payload 读建议以 atomic acquire/volatile 形式保证不被投机；ARM/smp 不验）。
