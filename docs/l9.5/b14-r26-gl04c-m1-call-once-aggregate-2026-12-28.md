# B14-R26（B14 第二十六轮；task-147 GL-04c M1 第十刀）——**`call_once` 聚合 T（tuple/struct）**：解除标量切片限制；聚合 payload 读用 `fence acquire` + 普通 `<T>` load（标量仍 `load atomic acquire`）；两次调用一致；B14 26/40——**用户指示「本轮结束后先暂停」：R26 后暂停**——2026-12-28

> **状态（B14-R26，2026-12-29 01:5x）**：**B14 第二十六轮**（D413 连续制；**用户 2026-12-29 指示「本轮结束后先暂停」→ R26 结束后暂停，不再自动开 R27**）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9–R11、R14、R16–R20、R23–R26）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GL-04c M1 第十刀：`call_once` 聚合 T）
- **checker（`l-hir/check.rs` CallOnce arm）**：移除「仅标量 T」限制 → **T 由 `Once<T>` 的类型参数决定（与构造器 T 白名单一致）**；`fn() -> T` 签名/`FnRef` 直接函数项/`!is_decl`/`#[blocking]` 拒 均保留（R24/R25）。
- **emit（`l-codegen-llvm/emit.rs` CallOnce）**：
  - 标量 T（`Int{..}` / `Bool` / `Char`）：payload 读仍 **`load atomic <T>, ptr (%p+8) acquire, align A`**（原路径不变；R24 的标量正例/IR 仍过）；
  - **聚合 T（tuple/struct/…）**：payload 读 **`fence acquire` + 普通 `load <T>, ptr (%p+8), align A`**（LLVM 原子 load 不支持聚合；fence acquire + 后续普通 load 提供等价 acquire 语义）；payload store 仍普通 `store <T>`，state publish 仍 `store atomic i32 2 release`；`phi <T>` 汇合。
- **实测（`%TEMP%\b14r26`；4 O 级 `-O0/-O2/-O3/-Os` exit 0）**：
  - `static O: Once<(i64, i64)> = once_new()`；`fn init() (i64, i64) { return (3i64, 4i64) }`；`call_once(&*O, init)` 两次 → `t=(3,4)`、`u=(3,4)`（assert）→ exit 0；IR 含 `fence acquire`、`phi { i64, i64 }`；
  - `static O: Once<Pt> = once_new()`；`fn init() Pt { return Pt(3i64, 4i64) }`；两次 `call_once(&*O, init)` → p.x=3/p.y=4、q.x=3/q.y=4（assert）→ exit 0；
  - 标量 `Once<u64>` 路径仍 exit 0（`load atomic`）。
- **测试**：新 `const_static::gl04c_m1_call_once_aggregate`（tuple + struct；IR `fence acquire` + `phi { i64, i64 }`；`--run` exit 0）；`const_static` **17 passed**（11 个 M1 测试）；clippy **0**；contract-bi **PASS**（0 fail/1 warn/2 info；block sha `ac14aa5f…` 未变）；tests 1981→**1982**；evidence OK（**129/1986/6/1980/1982**）。

## 2. 未做 / 边界（M1 仍进行中；不关闭 GL-04c）
- **init 调用图效果（OC-2/3）**：未实现——`init → helper`（及更深）中的 `spin_lock`/`call_once`/alloc/`print`/闭包/fn 指针/未知外部/间接调用**尚未**拒；当前仅**直接** init 的 `#[blocking]`/extern/签名/`FnRef` 检查。`#[no_alloc]` 效果复用未接。
- **`once_get(&ONCE) -> Option<T>`**：未实现——**缺 Option 语言类型**（待 Lead/task-147 决策）。
- **ISR/CS 交互、OC-1..7 完整、`#[no_alloc]` 拦截**：未实现（无 CS/ISR 内建）。
- 一般 borrow「借用后移动整本地」（String/Vec 等）仍不拦（v1 边界；P-384；交 Lead）；SL-2 本地 lock 已强制（R23）。
- 聚合 T 的 `fence acquire` 语义为按 v2/S3 要求实现（LLVM 原子 load 不支持聚合）；**未做多核/contention/ARM 实测**；单线程 x86_64 非竞争。
- 不称 M1 完成/安全；不关闭 GL-04c；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI 回填**：B14-R1–R4、R8、R9、R15–R19 → **success**；**R10–R14 → failure（BI 单源漂移，修复前；保留不追溯）**；**R20 `d77c80d6`、R21 `93670eb9`、R23 `26f1eaf2`、R24 `7ec76364`、R25 `8544adea` 仍 in_progress（Windows runner 队列慢）**；R26 本轮 push 触发；R22 docs-only skip；R5–R7 skip；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑；B14-R26 不称 clean**。
- **并行 Lead**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**代码轮**；改动：`crates/l-hir/src/check.rs`（移除标量限制）、`crates/l-codegen-llvm/src/emit.rs`（聚合 `fence acquire` 路径）、`crates/lanc/tests/const_static.rs`（新聚合测试）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（contract-bi 已验 PASS）**。
- 不动 IR-83（OPEN）；矩阵 129 行；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）；miscompile 64/64 未变（未跑重）。
- **用户指示**：**「本轮结束后先暂停」→ B14-R26 为暂停前最后一轮；goal 置 paused；恢复需用户明确指令**（R27 候选：init 调用图效果 OC-2/3、once_get/Option、ISR/CS、聚合/多核验证、锁窗口全量门、CI 回填 R20–R26）。
