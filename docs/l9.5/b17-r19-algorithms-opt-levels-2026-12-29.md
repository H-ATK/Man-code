# B17-R19（B17 第十九轮；GAP-25 / GL-11j 批 108）——**栈/队列/排序/双指针算法形态 4 O 级**（9 形状：栈弹空求和、`v[vec_len(v)-1usize]` 栈顶、`[i64;4]` 冒泡排序、队列 `vec_remove(v,0)`、`vec_set`、嵌套 while 对数、双指针原地反转、`while` + `vec_get`、倒计数）；`miscompile_probes` 124/124；tests 2050；**CI 回填：B17-R10 `403aecc5` → success（B17 success 8 轮）；B17-R11 att1 failure（linux-full 旧 `manc` audit P-18 同族；本地复跑通过）→ rerun att2**；B17 19/40——2026-12-29

> **状态（B17-R19，2026-12-29）**：**B17 第十九轮**（用户 21:45/21:51 新开 40 轮；goal `goal-eba768f9…` active）；**D423/D428：B17 40/40 收口后主线停手、不自动开 B18（Lead 派新 AI 接 B18；自动交接检查 00:00 起每 30 分钟）**；**B16 6/40（暂停时；CI 6/6 success）**；**B15 40/40 收口（clean 0/40）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。
> **⚠ 未决（待 Lead；见 B17-R9/P-462）**：`v[s.n]`/`v[tt.0]` 裸字段作 Vec 下标 → clang invalid IR（缺陷候选；未新开 IR/P0、未修复）；本轮未触碰相关路径。

## 1. 本轮增量（GAP-25/GL-11j 批 108：栈/队列/排序/双指针算法形态 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r19/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r19_algorithms_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | V1_stack_sum | `while vec_len(v)>0` → `vec_pop` 求和（1..5） | **15** |
  | V2_top_index | `v[vec_len(v)-1usize]` 栈顶 | **9** |
  | V3_bubble_sort | `[i64;4]` 冒泡排序；a[0]*10+a[3] | **14** |
  | V4_queue_sum | 队列 `vec_remove(v,0)` 求和（1+2+3） | **6** |
  | V5_vec_set | `vec_set(v,1usize,99)` → get(1) | **99** |
  | V6_nested_pairs | 嵌套 while 对数（0+1+2+3） | **6** |
  | V7_two_pointer | `[i64;4]` 双指针原地反转 → 4*10+1 | **41** |
  | V8_while_get | `while i<vec_len(v)` + `vec_get(v,i)` 求和 | **18** |
  | V9_countdown | 倒计数 5+4+3+2+1 | **15** |
- **可用**：`while vec_len(v) > 0usize { let x: i64 = vec_pop(v); … }` 栈弹空；`v[vec_len(v) - 1usize]` 下标含调用/减法；`[i64;4]` 冒泡与双指针原地交换（`a[j] > a[j+1usize]`、`j + 1usize < 4usize - i`）；`vec_remove(v, 0usize)` 队列出队；`vec_set`/`vec_get`；嵌套 while 计数；倒计数。
- **限制记录**：函数参数默认**不可变**（`fn fill(v: Vec<i64>, n)` 内 `vec_push(v, …)` → **E-TYPE-MISMATCH**：须 `let mut v`；helper 传参未测通；`&mut Vec<i64>` 参数未测）；另 `#[panic_handler]` 必需（数组索引/除零检查 → E-NO-PANIC-HANDLER，若无 handler）。
- **矩阵**：JSON `summary.r179` + MD `批 108`；**行数 129 不变**；**`miscompile_probes` 123→124/124**（新测试通过）；tests 2049→**2050**；evidence OK（**131/2054/6/2048/2050**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 23:08:01–23:10:44`（Asia/Shanghai）。
- **🎉 新确认 success：B17-R10 `403aecc5` → success**（run 52317532798）→ **B17 success 8 轮（R1、R3、R5、R6、R7、R8、R9、R10）**。
- **⚠ 新 failure（旧 `manc` audit 偶发，P-18 同族；非代码回归；att1 保留）：B17-R11 `6b83718e` → failure**（run 52318160968）：**linux-full「cargo test --workspace (linux full v1)」step 失败：`struct_pointer_reads_and_writes_the_same_memory`（`crates/manc/tests/audit.rs:837`：stdout 断言失败，expected `1\n77`；FAILNAMES 仅此 1 项；实际输出部分被 annotation 截断）**；**Windows job success、ubuntu/ubuntu-arm success**；**本地同测试 `cargo test -p manc --test audit struct_pointer_reads_and_writes_the_same_memory -- --exact` 通过（1 passed, 1.02s）**；该测试属**旧 `manc` crate（非 lanc/Gate-L 测试面）**，与 P-18（`audit.rs` stdout 瞬时失败；`deref_reads_the_value_behind_the_pointer`、`u64_values_are_compared_as_unsigned` 同族）一致；本轮仅改 `miscompile_probes.rs` + 文档，未改 manc/lanc 编译器；**已发起 `rerun-failed-jobs`（HTTP 201 免费）→ att2 queued**；att1 failure 保留，不写已确认 flaky、不追溯 clean、无新 P0/IR、不 waiver。
- **B17-R12 att2**（run 52318707964；att1 failure 保留：Windows QEMU choco `QEMU not found at C:\Program Files\qemu after choco install`；Linux 3 job success）→ **in_progress att=2**（等待中）。
- **已确认**：**B16 6/6 success（R1–R6）**；**B15 success 33 轮**；failure 保留 B15-R25/R26/R27 att1（QEMU choco）、历史 R10–R14、R35 主 `1336f02f`。
- **in_progress**：**B17-R11 att2**（52318160968；queued）、**B17-R12 att2**（52318707964）、**B17-R13 `cbe0db02`**（52319259316）、**B17-R14 `1d02b632`**（52319834104）、**B17-R15 `e514b464`**（52320580673）、**B17-R16 `15bc6cc7`**（52321195219）、**B17-R17 `f8984819`**（52321794196）、**B17-R18 `c5c1e2d8`**（52322346513）；**B17-R19 提交后 queued**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **B17-R4 `7ba9dc54` 无独立 run**（push-head 为 `[skip ci]` 的 D427 `52b62b09`）→ 其测试改动随 R5 `1997e1fa` run 覆盖；**D427/D428 docs-only `[skip ci]`** 无 run。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/19；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10；B18 接棒简报 `b18-handoff-brief-2026-12-29.md`；自动交接检查 00:00 起每 30 分钟（D428）。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 108 边界：栈/队列/冒泡/双指针/倒计数；`&mut Vec<i64>` 参数、Vec 排序（`vec_sort`）未测；未新增语言特性。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r19_algorithms_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r19/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r179/批108）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R20+）**：**等 Lead 对 P-462 缺陷候选定级/归族**；回填 CI（B17-R11 att2、R12 att2、R13–R19）；**锁窗口全量门**；GL-11j 批 109+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。**B17 40/40 后停手交 Lead（D423）**。
