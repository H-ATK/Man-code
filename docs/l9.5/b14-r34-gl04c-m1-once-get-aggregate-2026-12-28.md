# B14-R34（B14 第三十四轮；task-147 GL-04c M1 第十八刀）——**`once_get` 聚合 T（tuple/struct）**：`fence acquire` + 普通 `load <T>`；Some/None tag 写；`Once<(i64,i64)>` / `Once<Pt>` 前 None 后 Some(3,4)；B14 34/40——2026-12-28

> **状态（B14-R34，2026-12-29 13:3x）**：**B14 第三十四轮**（D413 连续制；goal active）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9–R11、R14、R16–R20、R23–R34）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GL-04c M1 第十八刀：`once_get` 聚合 T 单测；**test-only**）
- **补测（新 `const_static::gl04c_m1_once_get_aggregate`）**：
  - `Once<(i64,i64)>`：`once_get(&*O)` 在 `call_once` 前 → `Option::None`（match→0）；`call_once(&*O, init)` → (3,4)；之后 `once_get` → `Option::Some((3,4))`（t.0+t.1=7）；
  - `Once<Pt>`（struct）：前 → None；`call_once(&*P, initp)` → Pt(3,4)；后 → Some(Pt(3,4))（p.x+p.y=7）；
  - 4 O 级 exit 0（`%TEMP%\b14r34` probes）；IR 含 **`fence acquire`**（聚合 payload 读）与 **`store i32 0` / `store i32 1`**（SomeIdx/NoneIdx tag 写）。
  - 验证 R33 的 OnceGet emit 聚合分支（`fence acquire` + 普通 `load <T>`；R26 同语义）正确工作。
- **测试**：新 `gl04c_m1_once_get_aggregate`；`const_static` **23 passed**（17 个 M1）；clippy **0**；contract-bi **PASS**（0 fail/1 warn/2 info；sha `58cd568f…` 未变——无新内建名）；tests 1987→**1988**；evidence OK（**129/1992/6/1986/1988**）；borrow 179；矩阵 129；R-12 11/11。

## 2. 未做 / 边界（M1 仍进行中；不关闭 GL-04c）
- **真竞争/多核/QEMU 实测**：OC-2 状态机（R29）、once_get（R33–R34）均未多核/QEMU 实测；不称多核安全；OC-5 panic→InProgress 未测。
- **SL-2 一般 borrow 边界**（String/Vec 等；P-384）未修；本地 lock 已强制（R23）；`E-STATIC-NOT-SYNC` 专门负例未加；性能数字未做；CS 单独负例未加。
- `once_get` 语义：仅 `&Once<T>`（`&O` 拒）；guard 内存活 → SL-3 拒；CS 内允许；init 内 OC-2/OC-3 拒；ISR 允许（OC-4）；`Option<T>` 其它泛型形态/嵌套 Option 未测。
- 单线程 x86_64；无 contention/多核/ARM；不称安全/多核；不关闭 GL-04c；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI 回填**：B14-R1–R4、R8、R9、**R15–R26 → success**；**R10–R14 → failure（BI 单源漂移，修复前；保留不追溯；R15 修复 4/4 success）**；**R27 `cd032b6d`、R28 `089d5516`、R29 `207cfcb8`、R30 `7508f62e`、R31 `9801f676`、R32 `92b7e41c`、R33 `cc310a54` in_progress（Windows runner 慢）**；R34 本轮 push 触发；R5–R7、R22 docs-only skip；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑；B14-R34 不称 clean**。
- **并行 Lead**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试轮（test-only）**；改动：`crates/lanc/tests/const_static.rs`（新 `gl04c_m1_once_get_aggregate`）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 不动 IR-83（OPEN）；矩阵 129 行；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）；miscompile 64/64 未变（未跑重）。
- **下一步（B14-R35+）**：回填 R27–R34 CI；M1 验收矩阵 v3（once_get 聚合已测）；多核/QEMU 真竞争验证（如可行）；OC-5 测试；锁窗口全量门；交 Lead 独立 verify。
