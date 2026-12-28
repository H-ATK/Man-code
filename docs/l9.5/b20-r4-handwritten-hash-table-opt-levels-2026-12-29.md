# B20-R4（B20 第四轮；GAP-25 / GL-11j 批 209）——**手写哈希表（开放寻址/线性探测/链地址/计数/两数和/再哈希/字符串哈希/集合交/分桶） 4 O 级**（9 形状：H1、H2、H3、H4、H5、H6、H7、H8、H9）；`miscompile_probes` 226/226；tests 2152；B20 4/40——2026-12-29

> **状态（B20-R4，2026-12-29）**：**B20 第四轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：in_progress/queued R1–R4；**B19**：success 38 轮（R1–R36、R38–R39）；failure R37（保留）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 209：手写哈希表（开放寻址/线性探测/链地址/计数/两数和/再哈希/字符串哈希/集合交/分桶））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r4/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r4_handwritten_hash_table_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | H1_open_address | 开放寻址插入 [23,11,37,5,19,29] cap 8：探测 5 次、占用 6 → 56 | **56** |
  | H2_lookup | 表内 [12,25,37,8,20] cap 7；查询 12/99/37/25 → 命中 3、探测 5 → 35 | **35** |
  | H3_chaining | 链地址 5 桶键 [1,6,11,16,2,7,3]：桶长 [0,4,2,1,0]，最大 4、非空 3 → 43 | **43** |
  | H4_count_dup | 计数表 [2,5,2,7,5,2,9,7,2]：不同 4、最大频次 4 → 44 | **44** |
  | H5_two_sum | 两数之和 [2,7,11,15,3,6] target 9：2 对 (0,1)(4,5)、下标和 10 → 30 | **30** |
  | H6_rehash | 再哈希：插入 [10,20,30,40,50,60,70] cap 4→8→16（2 次）→ (7*100+2*10+16)%256=224 | **224** |
  | H7_string_hash | string_pop + char as i64 反向多项式哈希：abc→98274、Man→108794 → 和%256=220 | **220** |
  | H8_intersection | 手写哈希集合交：A=[1,3,5,7,9] B=[3,4,5,9,10] → 交 3 个、和 17 → 47 | **47** |
  | H9_buckets | 按 x%5 分桶 12 键 → 桶计数 [2,2,4,2,2]：最大 4、非空 5 → 45 | **45** |
- **可用**：手写开放寻址线性探测（`h=k%cap`；`while tab[h]!=-1 { h=(h+1)%cap }`）；哈希表查找/未命中终止；链地址 bucket 头 + `next` 数组；计数表（key→count）；两数之和哈希一次扫描（存下标）；装载因子 `(sz+1)*2>cap` 触发再哈希（重置+重插）；`string_pop` + `char as i64` 多项式字符串哈希 `h=h*31+c`；集合交（先建表后查询）；按 `x%5` 分桶统计
- **注意**：容量写死 4–16；键为非负小整数；线性探测未测删除/墓碑；未测高负载/最坏 O(n) 探测；字符串哈希仅 2 个短串；未测 HashMap 内置 API；未测碰撞攻击
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r4` → 1 passed（225 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2156/6/2150/2152。
- **矩阵**：JSON `summary.r280` + MD `批 209`；**行数 129 不变**；**`miscompile_probes` **226/226**（225→226）**（新测试 1 passed；`--list` 计数 226）；tests 2151→**2152**；evidence OK（**131/2156/6/2150/2152**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 05:55–05:55`（Asia/Shanghai）。
- **B20 CI**：in_progress/queued R1–R4。
- **B19 CI**：success 38 轮（R1–R36、R38–R39）；failure R37（保留）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/4；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：in_progress/queued R1–R4；R1 起 push 前 `cargo fmt --check` 0；**B20 0/4 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 209 边界：容量写死 4–16；键为非负小整数；线性探测未测删除/墓碑；未测高负载/最坏 O(n) 探测；字符串哈希仅 2 个短串；未测 HashMap 内置 API；未测碰撞攻击
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r4_handwritten_hash_table_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r4/`（9 `.man` + README）、矩阵（r280/批 209）、B20 台账、报告、P-576、21 §811、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R5+）**：GL-11j/GAP-25 批 210+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
