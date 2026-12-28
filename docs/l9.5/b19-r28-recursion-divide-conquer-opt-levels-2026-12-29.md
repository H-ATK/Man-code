# B19-R28（B19 第二十八轮；GAP-25 / GL-11j 批 194）——**递归与分治（归并排序/快速排序/递归二分/汉诺塔/快速幂/逆序对/最大子数组分治/递归 gcd/递归组合数） 4 O 级**（9 形状：R1、R2、R3、R4、R5、R6、R7、R8、R9）；`miscompile_probes` 211/211；tests 2137；B19 28/40——2026-12-29

> **状态（B19-R28，2026-12-29）**：**B19 第二十八轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：success 17 轮（R1–R17）；in_progress/queued R18–R28；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 194：递归与分治（归并排序/快速排序/递归二分/汉诺塔/快速幂/逆序对/最大子数组分治/递归 gcd/递归组合数））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r28/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r28_recursion_divide_conquer_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | R1_merge_sort | 递归归并排序 [5,2,9,1,5,6] → [1,2,5,5,6,9] 加权和 124 | **124** |
  | R2_quick_sort | 递归快排 [4,7,2,9,1,8,3] → [1,2,3,4,7,8,9] 平方和 224 | **224** |
  | R3_recursive_bsearch | 递归二分：7 在下标 3、4 未命中 −1 → 3*10+(−1+1)=30 | **30** |
  | R4_hanoi_count | 汉诺塔步数：n=4 → 15、n=3 → 7 → 157 | **157** |
  | R5_fast_power | 递归快速幂：2^10=1024、3^5=243 → (1024%256)+(243%256)=243 | **243** |
  | R6_count_inversions | 归并统计逆序对 [2,4,1,3,5] → 3 个、n=5 → 35 | **35** |
  | R7_max_subarray_divide | 分治最大子数组 [-2,1,-3,4,-1,2,1,-5,4] → 6、n=9 → 69 | **69** |
  | R8_recursive_gcd | 递归 gcd：gcd(48,18)=6、gcd(1071,462)=21 → 81 | **81** |
  | R9_recursive_comb | 递归组合数：C(10,3)=120、C(8,4)=70 → 190 | **190** |
- **可用**：递归 `fn f(a: &mut [i64], l: usize, r: usize, tmp: &mut [i64])`；归并排序 + 辅助 `tmp` 数组；Lomuto 快排（`i64` 下标、`pivot`）；递归二分；汉诺塔计数 `&mut [i64]`；快速幂 `e/2`/`e%2`；归并逆序对（取右时 `m-i`）；分治最大子数组（跨中扫描 + `max3`）；递归 gcd；递归组合数 Pascal
- **注意**：数组 5–9 元素；递归深度浅（≤9）；未测栈溢出/尾递归优化；快排最坏 O(n²) 未测；汉诺塔仅计数（不验证步骤）；未测大 n 幂溢出
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r28` → 1 passed（210 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2141/6/2135/2137。
- **矩阵**：JSON `summary.r265` + MD `批 194`；**行数 129 不变**；**`miscompile_probes` **211/211**（210→211）**（新测试 1 passed；`--list` 计数 211）；tests 2136→**2137**；evidence OK（**131/2141/6/2135/2137**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 04:42–04:42`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：success 17 轮（R1–R17）；in_progress/queued R18–R28。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/28；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：success 17 轮（R1–R17）；in_progress/queued R18–R28；R1 起 push 前 `cargo fmt --check` 0；**B19 0/28 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 194 边界：数组 5–9 元素；递归深度浅（≤9）；未测栈溢出/尾递归优化；快排最坏 O(n²) 未测；汉诺塔仅计数（不验证步骤）；未测大 n 幂溢出
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r28_recursion_divide_conquer_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r28/`（9 `.man` + README）、矩阵（r265/批 194）、B19 台账、报告、P-560、21 §795、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R29+）**：GL-11j/GAP-25 批 195+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
