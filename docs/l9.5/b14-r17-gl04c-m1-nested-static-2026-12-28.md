# B14-R17（B14 第十七轮；task-147 GL-04c M1 第五刀）——含 `SpinLock`/`Once` 字段的聚合 `static` 也发可写 `internal global`（递归 interior-mut：struct/tuple/array/enum/Box）+ `spin_lock(&h.lock)` 字段加锁；B14 17/40——2026-12-28

> **状态（B14-R17，2026-12-29 05:0x）**：**B14 第十七轮**（D413 连续制）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9–R11、R14、R16、R17）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GL-04c M1 第五刀：聚合 static 的可写数据段）
- **`crates/l-codegen-llvm/src/emit.rs`**：新 `type_has_interior_mut(types, ty)` —— 递归判断类型是否（经 struct 字段 / tuple / array / enum 变体字段 / Box）含 `SpinLock<T>`/`Once<T>`；global 发射的 `kw` 用 `g.mutable || type_has_interior_mut(types, g.ty)`；保留 R14 的直接判定。
- **修正 R14 限制**：R14 只对**直接** `static L: SpinLock<T>`/`Once<T>` 发 `global`；含 SpinLock 字段的 static struct/数组仍发 `constant`（若加锁 CAS 写只读段 → fault）。本轮修复为递归 → 聚合 static 也 `global`。
- **实测**（`%TEMP%\b14r17`）：`struct Holder { lock: SpinLock<u64>, pad: u64 }`；`static H: Holder = Holder(spin_new(3u64), 11u64)` → IR **`@H = internal global %struct.0 { { i64, i64 } { i64 0, i64 3 }, i64 11 }`**；`let h: &Holder = &*H; let g = spin_lock(&h.lock); *g` → **3**（`--run` exit 0）；`h.pad` → 11；`spin_lock(&(*H).lock)` 亦可（3）。
- **记录**：`H.lock` 直接字段访问不支持（E-TYPE-MISMATCH「不能直接透过裸指针访问字段」；static 名是 `*const Holder`）→ 须 `(*H).lock` 或 `let h: &Holder = &*H; &h.lock`。
- **测试**：新 `const_static::gl04c_m1_spin_static_nested_struct`（IR `@H = internal global %struct.` + `{ i64, i64 } { i64 0, i64 3 }`；run payload 3 / pad 11 / exit 0）；`const_static` **12 passed**（6 个 M1 测试）；`l-types` 未改（50 上轮）；clippy **0**；`contract-bi -CheckOnly` **PASS**（0 fail/1 warn/2 info）；tests 1975→**1976**；evidence OK（**129/1980/6/1974/1976**）。

## 2. 本轮**未做**（M1 仍进行中；不关闭 GL-04c）
- **SL-3 guard 内禁调用/分配/嵌套/CS**：未实现（guard 存活期内仍可调用/分配/嵌套；**不可据此宣称锁语义完整/安全**）。
- **SL-6 静态同上下文重入禁令**：未实现（同上下文两次 spin_lock 会真自旋死锁；探针只做「先释放再获取」）。
- **`call_once`/`once_get`**（OC-1..7；S1 `FnRef`+`!is_decl`；S3 序；payload acquire 读）：未实现。
- **ISR/CS 交互、blocking-effect、`#[no_alloc]` 拦截**：未实现。
- **数组 static 加锁探针**：`&ARR[1]` 语法不支持（static 名是 `*const [SpinLock;2]`；须 `(*ARR)[1]`，未测/未加测试）；递归 helper 已覆盖 array 字段但未以其运行验证。
- 单线程 x86_64；无 contention/多核/ARM；不称安全/多核；不关闭 GL-04c；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI 回填**：B14-R1–R4、R8、R9 → **4/4 success att1**；**R10 `32f2d220`、R11 `c462c129`、R12 `f2b9f61d`、R13 `b2c29972` → Windows job step 13 failure（BI 单源漂移；其余 3 job success；保留不追溯；R15 修复）**；**R14 `503439bd` in_progress（修复前树；同因预计 failure，待回填）；R15 `e60d6bb9`（BI 同步修复）in_progress（Windows step 13 验证中）；R16 `9367a54b` in_progress**；R17 本轮 push 触发；R5–R7 docs-only skip；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑；B14-R17 不称 clean**。
- **并行 Lead**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**代码轮**；改动：`crates/l-codegen-llvm/src/emit.rs`（helper + kw）、`crates/lanc/tests/const_static.rs`（新测试）、文档/状态；单次推送（含测试）；D363/D365（code 不 skip）；D367 public 免费无计费；**BI 未变（contract-bi 已验 PASS）**。
- 不动 IR-83（OPEN）；矩阵 129 行；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）；miscompile 63/63 未变（未跑重）。
- **下一步（B14-R18+）**：回填 R14–R17 CI（R15 修复是否转绿）；SL-3 guard 内禁调用/分配/嵌套/CS（效果检查）+ SL-6 静态重入；`call_once`/`once_get`；ISR/CS/`#[no_alloc]`；QEMU/4 O 探针；锁窗口全量门。
