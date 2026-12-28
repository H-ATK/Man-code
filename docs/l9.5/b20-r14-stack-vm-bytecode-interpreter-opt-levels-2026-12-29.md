# B20-R14（B20 第十四轮；GAP-25 / GL-11j 批 219）——**栈式虚拟机与字节码解释器（算术/栈操作/循环/条件跳转/CALL-RET/阶乘/后缀表达式/LOAD-STORE/取模 GCD/平方和） 4 O 级**（9 形状：V1、V2、V3、V4、V5、V6、V7、V8、V9）；`miscompile_probes` 236/236；tests 2162；B20 14/40——2026-12-29

> **状态（B20-R14，2026-12-29）**：**B20 第十四轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 5 轮（R1–R3、R5–R6）；in_progress/queued R4、R7–R14；**B19**：success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 219：栈式虚拟机与字节码解释器（算术/栈操作/循环/条件跳转/CALL-RET/阶乘/后缀表达式/LOAD-STORE/取模 GCD/平方和））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r14/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r14_stack_vm_bytecode_interpreter_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | V1_vm_arithmetic | VM 算术 (3+4)*5：PUSH 3/4 ADD PUSH 5 MUL HALT → 35 | **35** |
  | V2_vm_stack_ops | VM 栈操作：PUSH2 PUSH3 SWAP SUB DUP ADD PUSH10 MUL → 20 | **20** |
  | V3_vm_loop_sum | VM 循环（LOAD/STORE + LT/JZ/JMP）：1+2+3+4+5 → 15 | **15** |
  | V4_vm_call_ret | VM CALL/RET 子程序（平方）：3²+4²=25 | **25** |
  | V5_vm_factorial | VM 循环阶乘 5! = 120（LOAD/STORE + MUL 累乘） | **120** |
  | V6_vm_postfix | VM 后缀表达式 3 4 + 2 * 7 − → 7 | **7** |
  | V7_vm_memory_sum | VM 内存槽 STORE/LOAD 求和 10+20+30+40 → 100 | **100** |
  | V8_vm_gcd | VM 取模欧几里得 GCD(48,18)=6（MOD/JZ/JMP 循环） | **6** |
  | V9_vm_sum_squares | VM 循环平方和 1²+2²+3²+4²+5² = 55（DUP/MUL/ADD） | **55** |
- **可用**：手写栈式 VM：`ops/args` 指令数组 + `ip` 取指；`st:[i64;32]` + `sp` 栈顶；op 1 PUSH/2 ADD/3 SUB/4 MUL/5 DUP/6 SWAP/7 POP/8 JMP/9 JZ/10 HALT/11 STORE/12 LOAD/14 LT/15 CALL/16 RET/17 MOD；`ip=arg` 跳转、循环 `JMP` 回跳；`rs/rsp` 返回栈支持 CALL/RET；`mem:[i64;16]` 变量槽；HALT 返回栈顶；后缀表达式与条件循环程序
- **注意**：指令 ≤32、栈 ≤32；操作码无边界/类型检查（合法程序）；整数 64 位；未测深递归/尾调用；未测字符串/浮点指令；未测异常指令与诊断；程序写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r14` → 1 passed（235 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2166/6/2160/2162。
- **矩阵**：JSON `summary.r290` + MD `批 219`；**行数 129 不变**；**`miscompile_probes` **236/236**（235→236）**（新测试 1 passed；`--list` 计数 236）；tests 2161→**2162**；evidence OK（**131/2166/6/2160/2162**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 06:31–06:31`（Asia/Shanghai）。
- **B20 CI**：success 5 轮（R1–R3、R5–R6）；in_progress/queued R4、R7–R14。
- **B19 CI**：success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/14；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 5 轮（R1–R3、R5–R6）；in_progress/queued R4、R7–R14；R1 起 push 前 `cargo fmt --check` 0；**B20 0/14 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 219 边界：指令 ≤32、栈 ≤32；操作码无边界/类型检查（合法程序）；整数 64 位；未测深递归/尾调用；未测字符串/浮点指令；未测异常指令与诊断；程序写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r14_stack_vm_bytecode_interpreter_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r14/`（9 `.man` + README）、矩阵（r290/批 219）、B20 台账、报告、P-586、21 §821、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R15+）**：GL-11j/GAP-25 批 220+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
