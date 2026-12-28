# B20-R14 探针（GAP-25/GL-11j 批 219）：**栈式虚拟机与字节码解释器（算术/栈操作/循环/条件跳转/CALL-RET/阶乘/后缀表达式/LOAD-STORE/取模 GCD/平方和） 4 O 级**

> B20 R1–R40（2026-12-29；Lead D447 派 `b20-mainline` 接 B19 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 219（错编译检测体系化；栈式虚拟机与字节码解释器（算术/栈操作/循环/条件跳转/CALL-RET/阶乘/后缀表达式/LOAD-STORE/取模 GCD/平方和） 4 O 级）**；IR-83 保持 OPEN；B19 40/40 收口 `910f778f`（D446；clean 0/40）；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| V1_vm_arithmetic | VM 算术 (3+4)*5：PUSH 3/4 ADD PUSH 5 MUL HALT → 35 | 35 |
| V2_vm_stack_ops | VM 栈操作：PUSH2 PUSH3 SWAP SUB DUP ADD PUSH10 MUL → 20 | 20 |
| V3_vm_loop_sum | VM 循环（LOAD/STORE + LT/JZ/JMP）：1+2+3+4+5 → 15 | 15 |
| V4_vm_call_ret | VM CALL/RET 子程序（平方）：3²+4²=25 | 25 |
| V5_vm_factorial | VM 循环阶乘 5! = 120（LOAD/STORE + MUL 累乘） | 120 |
| V6_vm_postfix | VM 后缀表达式 3 4 + 2 * 7 − → 7 | 7 |
| V7_vm_memory_sum | VM 内存槽 STORE/LOAD 求和 10+20+30+40 → 100 | 100 |
| V8_vm_gcd | VM 取模欧几里得 GCD(48,18)=6（MOD/JZ/JMP 循环） | 6 |
| V9_vm_sum_squares | VM 循环平方和 1²+2²+3²+4²+5² = 55（DUP/MUL/ADD） | 55 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：手写栈式 VM：`ops/args` 指令数组 + `ip` 取指；`st:[i64;32]` + `sp` 栈顶；op 1 PUSH/2 ADD/3 SUB/4 MUL/5 DUP/6 SWAP/7 POP/8 JMP/9 JZ/10 HALT/11 STORE/12 LOAD/14 LT/15 CALL/16 RET/17 MOD；`ip=arg` 跳转、循环 `JMP` 回跳；`rs/rsp` 返回栈支持 CALL/RET；`mem:[i64;16]` 变量槽；HALT 返回栈顶；后缀表达式与条件循环程序
- **注意**：指令 ≤32、栈 ≤32；操作码无边界/类型检查（合法程序）；整数 64 位；未测深递归/尾调用；未测字符串/浮点指令；未测异常指令与诊断；程序写死
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
