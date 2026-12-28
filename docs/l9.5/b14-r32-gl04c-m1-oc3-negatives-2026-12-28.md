# B14-R32（B14 第三十二轮；task-147 GL-04c M1 第十六刀）——**OC-3 效果分类负例补测**：`format` / `print` / `static mut` / fn 指针间接调用 均 `E-UNSUPPORTED`（OC-2/OC-3）；**immutable static 正例**（`*K`→5）通过；B14 32/40——2026-12-28

> **状态（B14-R32，2026-12-29 05:3x）**：**B14 第三十二轮**（D413 连续制；goal active）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9–R11、R14、R16–R20、R23–R32）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GL-04c M1 第十六刀：OC-3 分类负例 + immutable static 正例；**test-only**）
- **补测（`const_static::gl04c_m1_call_once_init_effects` 扩展，未新增测试函数）**：
  - 负例（`--check` → 均 `E-UNSUPPORTED`「`call_once` 的 init `init` 违反 OC-2/OC-3 效果约束」）：
    1. helper 内 **`format`**：`let x: i64 = 3i64; let s: String = format("x=@x"); let n: usize = string_len(s); return n as u64`；
    2. helper 内 **`print`**：`print("x=@x")`；
    3. helper **读 `static mut`**：`static mut COUNT: u64 = 0u64; unsafe { return *COUNT }` → 命中「可变静态/`static mut`（COUNT）」；
    4. helper **经 fn 指针间接调用**：`let f = h2; return f()` → 命中「间接调用（函数指针）」。
  - **正例**：init 读 **immutable static**（OC-3 允许）：`static K: u64 = 5u64; fn init() u64 { return *K }` → `call_once` 得 5、`--run` exit 0。
- **验证**：`const_static` **21 passed**（15 个 M1 测试；`gl04c_m1_call_once_init_effects` 现 1+1 正例 / 9 负例）；clippy **0**；contract-bi **PASS**（sha `ac14aa5f…` 未变）；tests **1986** 不变；evidence OK（**129/1990/6/1984/1986**）；borrow 179；矩阵 129；R-12 11/11。
- 含义：R27 的 OC-3 近似分类（print/format/static mut/间接）**已有负例证据**；OC-3 可读 immutable static 的正例**已有证据**（矩阵中 OC-3 缺口相应收窄，剩 CS 单独负例/allowlist 保守近似）。

## 2. 未做 / 边界（M1 仍进行中；不关闭 GL-04c）
- **`once_get(&ONCE) -> Option<T>`**：未实现——缺 Option 语言类型（待 Lead/task-147 决策）；OC-4「ISR 仅 once_get 允许」当前无 once_get 可放行。
- **真竞争/多核/QEMU 实测**：R29 OC-2 状态机（0/1/2、CAS 0→1 赢家、输家自旋、release Done）未多核/QEMU 实测；不称多核安全；OC-5 panic→InProgress 未测。
- **SL-2 一般 borrow 边界**（String/Vec 等；P-384）未修；本地 lock 已强制（R23）。
- **CS 单独负例**（init 调 `critical_section_enter` → `critical_section_usage` 命中）未加测试；allowlist 外一律副作用（保守）；`E-STATIC-NOT-SYNC` 专门负例未加；性能数字未做。
- 单线程 x86_64；无 contention/多核/ARM；不称安全/多核；不关闭 GL-04c；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI 回填**：B14-R1–R4、R8、R9、**R15–R26 → success**；**R10–R14 → failure（BI 单源漂移，修复前；保留不追溯；R15 修复 4/4 success）**；**R27 `cd032b6d`、R28 `089d5516`、R29 `207cfcb8`、R30 `7508f62e`、R31 `9801f676` in_progress（Windows runner 慢）**；R32 本轮 push 触发；R5–R7、R22 docs-only skip；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑；B14-R32 不称 clean**。
- **并行 Lead**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试轮（test-only）**；改动：`crates/lanc/tests/const_static.rs`（extend `gl04c_m1_call_once_init_effects`：+4 负例、+1 正例；doc 注释更新）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（contract-bi 已验 PASS）**。
- 不动 IR-83（OPEN）；矩阵 129 行；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）；miscompile 64/64 未变（未跑重）。
- **下一步（B14-R33+）**：回填 R27–R32 CI；`once_get`/Option 决策；多核/QEMU 真竞争验证（如可行）；OC-5/6/7 单测；锁窗口全量门；交 Lead 独立 verify。
