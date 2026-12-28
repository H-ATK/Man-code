# GL-04c M1 spike S3 报告（B14-R7，2026-12-28）——LLVM CAS 序 / acquire-release / payload 非投机读 / 原子不被优化掉：**S3 条件通过**（现有 lowering 的 order=3 cmpxchg 已为 `acq_rel acquire`；load acquire/store release 可发；IR 4 O 级一致；x86_64 asm 保留 `lock cmpxchg`；Once 实现期 payload 读须用 atomic acquire 或等价手段保序）

> **性质**：**只读 spike 调查**（B14-R7；task-147 前置 S3；不改核心/不实现 SpinLock/Once/不注册诊断/不新开 IR/P0）；**不关闭 GL-04c**；**不宣称安全/多核/无数据竞争**；**不预判 v57**；无付费；`docs-only [skip ci]`。
> **状态**：B14 7/40（连续制 D413）；B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）；B10 28/B11 6/B12 1 停；B9 clean 36/40 不变；**GL-04c 🟡 未完成**；**GL-07 CLOSED（F1）**；IR-83 OPEN；Gate-L NOT_PASSED；1.0 未完成；L2；P0 不 waiver；不发布。
> **依据**：`gl-04c-minimal-spinlock-once-design-draft-2026-12-27.md` §6（S3 通过标准/失败处理）；binary sha `AADCC60594F1B8FA` 沿用（B13 终稿构建，无核心改动）。

## 1. 问题（S3）
现有 LLVM lowering 能否保证：CAS 循环 success=AcqRel、failure=Acquire；SpinLock 自旋 load(acquire)；Once state store(release)/load(acquire)；**payload 读仅在 acquire 之后、不被投机/提前读未初始化 payload**；原子状态不被优化掉/消除/提升；x86_64 TSO 降级；-O0/-O2/-O3/-Os 的 IR/运行值一致。

## 2. 结论（S3：**条件通过**）
**现有 atomic lowering 已具备所需顺序语义**（`crates/l-codegen-llvm/src/emit.rs`）：
- `atomic_cmpxchg_orders(order)`：**order=3 → `"acq_rel acquire"`**（success AcqRel，failure Acquire —— 恰好满足 S3「success=AcqRel、failure 必须 Acquire」；order 0/1/2/4 分别 `monotonic monotonic`/`acquire acquire`/`release monotonic`/`seq_cst seq_cst`）。
- `atomic_order(order)`：0..4 → `monotonic`/`acquire`/`release`/`acq_rel`/`seq_cst`；`AtomicLoad`/`AtomicStore`/`AtomicRmw` 直接用该后缀 → `load atomic ... acquire`、`store atomic ... release` 可发（Once state、SpinLock 自旋 load、release store）。
- **探针实测**（`gl-04c-m1-spike-s3/`；用现有原子内建模拟 Once/SpinLock）：`S3_once_payload.man` 在 **-O0/-O2/-O3/-Os 运行值均 42**；IR 四个 O 级完全一致，含：`load atomic i32 ... acquire`、`store atomic i32 2 ... release`、`cmpxchg ... acq_rel acquire`、`store atomic i32 0 ... release`；**payload `load i64, ptr %t7` 仅在 Done 分支（bb1）内**；payload 写在 release store STATE 之前。
- **x86_64 asm（-O2/-O3/-Os）**：spin 循环 `lock cmpxchgl %ecx, LOCK(%rip)` + `jne` 回环保留（**未被优化掉/提升**）；Once 成功路径：`movl STATE(%rip), %eax` → `cmpl $2` → 分支 → payload 读；失败路径：`movb $1, PAYLOAD(%rip)`（payload 写）先于 `movl $2, STATE(%rip)`（release store）；acquire load/release store 在 x86_64 TSO 降为普通 `mov`（**正确**：x86_64 load 具 acquire、store 具 release 语义，无需 fence；`lock` 仅 CAS 必要）。-O0 asm 用 `leaq` 等更直接序列，语义一致。
- **实现期要求（S3 条件）**：Once 的 payload 读**必须**在 Done acquire 之后且不得被 LLVM 投机/提前——建议实现 `once_get`/`call_once` 时把 payload 读发成 **`load atomic <T> ... acquire`**（或等价 volatile/数据依赖屏障；T 白名单 Copy 标量且对齐可保证），而**不是**普通 `load`（普通 load 从可解引用全局可被 LLVM 提升/投机）。S3 的探针只证明现有 atomic 机制可表达所需语义与顺序；**未验证** Once 隐藏布局实现后的 payload 读（该实现不存在）。

## 3. 证据 A（源码；当前 lowering）
| 项 | 位置（`crates/l-codegen-llvm/src/emit.rs`） | 事实 |
|---|---|---|
| cmpxchg 序 | `atomic_cmpxchg_orders` | 0→`monotonic monotonic`；1→`acquire acquire`；2→`release monotonic`；**3→`acq_rel acquire`**；4→`seq_cst seq_cst` |
| 通用序 | `atomic_order` | `["monotonic","acquire","release","acq_rel","seq_cst"]` |
| AtomicLoad | `Rvalue::AtomicLoad` | `load atomic {lt}, ptr {p} {order}, align {align}` |
| AtomicStore | `Rvalue::AtomicStore` | `store atomic {vt} {v}, ptr {p} {order}, align {align}` |
| AtomicRmw | `Rvalue::AtomicRmw` | `atomicrmw add|xchg ... {order}` |

## 4. 证据 B（探针；`gl-04c-m1-spike-s3/`；模拟实现，非真实 Once）
- `S3_atomic_orders.man`：`static mut STATE: AtomicU32 = 0`；`static mut PAYLOAD: u64 = 0`；`static mut LOCK: AtomicU32 = 0`；`once_like`（`atomic_load_u32(STATE,1u32)` acquire；`if s==2 { return *PAYLOAD }`；else `*PAYLOAD=42`；`atomic_store_u32(STATE,2u32,2u32)` release）、`spin_acquire`（`while atomic_cmpxchg_u32(LOCK,0u32,1u32,3u32) != 0u32 {}`）、`spin_release`（`atomic_store_u32(LOCK,0u32,2u32)`）。
- `S3_once_payload.man`（同一逻辑、payload 写 42、main 调 once_like 两次 + spin 环绕）：**-O0/-O2/-O3/-Os run 42**（一致）；`--check` OK；无错。
- IR（4 O 级一致，摘录）：`%t1 = load atomic i32, ptr %t0 acquire, align 4`；`%t8 = load i64, ptr %t7`（bb1，Done 分支内）；`store i64 42, ptr %t9, align 1`；`store atomic i32 2, ptr %t10 release, align 4`；`%t1 = cmpxchg ptr %t0, i32 0, i32 1 acq_rel acquire, align 4`；`store atomic i32 0, ptr %t0 release, align 4`。
- asm x86_64 -O2（`once_like` 摘录）：`movl STATE(%rip), %eax`；`cmpl $2, %eax`；`jne .LBB1_2`；成功分支读 PAYLOAD（`cmpb $0, PAYLOAD(%rip)`，LLVM 对 42/0 做了优化）；失败分支 `movb $1, PAYLOAD(%rip)` 后 `movl $2, STATE(%rip)`；`spin_acquire`：`movl $1, %ecx`；`.LBB2_1: xorl %eax,%eax; lock cmpxchgl %ecx, LOCK(%rip); jne .LBB2_1`；`spin_release`：`movl $0, LOCK(%rip)`。
- 说明：-O0 asm 采用 `leaq`/栈槽序列（未优化），同样保留 `lock cmpxchgl`、`load/store` 顺序；**-O2/-O3/-Os 的普通 mov 是 x86_64 TSO 的正确降级，不是“原子被消掉”**（CAS 的 `lock` 前缀保留；acquire/release load/store 在 x86 不需要额外指令）。

## 5. 对 S3 通过标准的对照
| 标准 | 结果 |
|---|---|
| CAS success=AcqRel / failure=Acquire | ✅ lowering order=3 即 `acq_rel acquire`（§3）；IR 探针证 `cmpxchg ... acq_rel acquire` |
| SpinLock 自旋 load(acquire) | ✅ `atomic_load_u32(...,1)` → `load atomic ... acquire`；可表达 |
| Once state store(release)/load(acquire) | ✅ order 2/1 → `store atomic ... release`/`load atomic ... acquire`（IR 探针） |
| payload 读仅在 acquire 后 | ✅ 探针 IR：payload load 只在 Done 分支内；asm 成功路径在 `cmpl $2` 分支后；**实现期须用 atomic acquire/volatile 读防投机**（条件） |
| 原子不被优化掉/消除/提升 | ✅ x86_64 -O2/-O3/-Os：`lock cmpxchgl` 循环保留；state 读写保留（TSO 普通 mov）；IR 4 O 一致 |
| x86_64 TSO 降级 | ✅ acquire/release→mov；CAS→lock cmpxchg；符合 TSO |
| -O0/-O2/-O3/-Os IR/运行值一致 | ✅ IR 完全相同；run 42 四档一致 |
| ARM/多核 | ❌ 不验（M2；本 spike 仅 x86_64 单核 QEMU/宿主） |

## 6. 限制 / 未决（交 task-147 / Lead）
- 仅**模拟**（用现有 `static mut` + `unsafe` + 原子内建）；**未实现** SpinLock/Once 隐藏布局、`spin_new`/`once_new`、guard 的 RAII release、SL/OC 静态规则；**未验证**真实 Once payload 的未初始化读防护。
- **实现期必须**：Once payload 读用 atomic acquire（或等价防投机）；否则普通 load 可能被 LLVM 提升/投机（S3 条件）。CAS failure 序已满足（无需改 lowering）；如 future 用 Relaxed/其他 order 需另行评审（不采用）。
- 未做 `-smp 2`/litmus/ARM QEMU（M2）；不宣称弱序/多核安全；不关闭 GL-04c；不新开 IR/P0；不预判 v57。
- 计数：**无测试新增**（tests 1967；miscompile 60/60；矩阵 129；borrow 179 均不变）；docs-only `[skip ci]`。

## 7. 三项 spike 汇总（S1+S2+S3 = 前置完成；条件均通过）
| Spike | 结论 | 关键条件/落地要求 |
|---|---|---|
| S1 | 条件通过 | HIR 实参需 `FnRef(FnId)` 且 `!is_decl`（extern 拒）；类型/MIR 不可区分 |
| S2 | 条件通过 | `SpinLock<T>`/`Once<T>` 须内置泛型类型（用户泛型未实现）；const 可求值 builtin 初始化；static 须 Sync；payload 零初始化+状态门控 |
| S3 | 条件通过 | 现有 `acq_rel acquire` cmpxchg/acquire load/release store 可满足；Once payload 读须 atomic acquire/volatile 防投机；仅 x86_64 单核 |

→ **M1 实现（task-147）可进入**（实现期多轮：内置泛型类型/常量初始化器/检查规则 SL-1..9、OC-1..7/ISR/CS 交互/lowering/RAII guard/测试/QEMU/IR）；**本轮不开始实现**；不关闭 GL-04c；不称安全。
