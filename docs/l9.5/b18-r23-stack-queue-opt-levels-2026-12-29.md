# B18-R23（B18 第二十三轮；GAP-25 / GL-11j 批 150）——**栈/队列（Vec 实现；括号匹配/双栈队列/环形队列/RPN/最小栈）4 O 级**（9 形状：W1、W2、W3、W4、W5、W6、W7、W8、W9）；`miscompile_probes` 167/167；tests 2093；B18 23/40——2026-12-29

> **状态（B18-R23，2026-12-29）**：**B18 第二十三轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：R5–R12、R14、R15 → success 4/4（10 轮 success）；R1–R4 failure @ Format 保留；R13 in_progress（仅 windows 慢 runner；其余 3 job success）；R16–R22 in_progress；R23 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 150：栈/队列（Vec 实现；括号匹配/双栈队列/环形队列/RPN/最小栈））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r23/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r23_stack_queue_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | W1_stack_push_pop | push 1,2,3；pop 3、2 → 3*10+2 | **32** |
  | W2_brackets_stack | 括号匹配（`&s[i..i+1]` 切片）：`(()())` 真 +10；`(()` 假 | **10** |
  | W3_queue_two_stacks | 双栈队列（b 空才转移）：1,2,3→enq4；deq 1、2 | **12** |
  | W4_ring_queue | 环形队列 cap4 回绕：入 1..4，出 1,2，入 5,6，出 3,4,5,6 | **41** |
  | W5_stack_reverse | 栈反转 Vec → out[0]*10+out[4]=5*10+1 | **51** |
  | W6_min_stack | 最小栈两栈：min=2；pop 后 min=3 → 23 | **23** |
  | W7_rpn_eval | RPN [3,4,+,2,*] → 14 | **14** |
  | W8_binary_stack | 13 的二进制 1101 入栈；位和 3 | **3** |
  | W9_max_depth | `(()(()))` 括号最大深度 3 | **3** |
- **可用**：`Vec<i64>`/`Vec<char>` 栈：`vec_push`/`vec_pop`/`vec_len`；栈顶 `st[vec_len(st)-1usize]`；双栈队列需「b 空才转移」；`&s[i..i+1]` 切片遍历括号；环形队列 `[i64;4]` + head/tail/cnt + `%4` 回绕；cap4 满后回绕；最小栈用 vals/min 两并行栈；RPN 求值（负数编码运算符 -1=+、-2=*）；栈反转 Vec、十进制→二进制入栈
- **注意**：未读局部变量 → **W-UNUSED-VARIABLE**（`e1/e2` 被使用后消除）；`string_pop` 从尾部取字符，按原序扫描用 `&s[i..i+1]` 切片；环形队列满/空未做溢出保护（本批容量 4 界内）
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r23` → 1 passed（166 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2097/6/2091/2093。
- **矩阵**：JSON `summary.r221` + MD `批 150`；**行数 129 不变**；**`miscompile_probes` **167/167**（166→167）（新测试 1 passed；`--list` 计数 167）；tests 2092→**2093**；evidence OK（**131/2097/6/2091/2093**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 02:11–02:14`（Asia/Shanghai）。
- **B18 CI**：**success 10 轮（R5–R12、R14、R15）**；R1–R4 failure @ Format 保留；**R13 `23cf6433`：3/4 job success（linux-full/ubuntu/arm），windows-latest in_progress 43min**（慢 runner）；**R16–R22 in_progress**；R23 提交后 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/23；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：success 10 轮；R1–R4 failure @ Format 保留；R13 3/4 job success（windows 慢）；R16–R22 in_progress；R23 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/23 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 150 边界：栈/队列（Vec 栈/双栈队列/环形队列/最小栈/RPN/括号匹配与深度/二进制入栈）；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r23_stack_queue_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r23/`（9 `.man` + README）、矩阵（r221/批 150）、B18 台账、报告、P-515、21 §750、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R24+）**：GL-11j 批 151+（图/邻接矩阵 BFS/DFS）；跟踪 B18-R13–R23 CI；R30 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
