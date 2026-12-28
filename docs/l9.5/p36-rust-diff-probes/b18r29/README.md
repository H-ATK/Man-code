# B18-R29 探针（GAP-25/GL-11j 批 156）：**状态机/控制流（红绿灯/闸机/DFA/continue-break/retry/enum 折叠）4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 156（错编译检测体系化；状态机/控制流（红绿灯/闸机/DFA/continue-break/retry/enum 折叠）4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| E1_traffic_light | 红绿灯 9 次迁移 → Green 计 3 | 3 |
| E2_turnstile | 闸机（coin=0/push=1）→ unlock 2 次*10 | 20 |
| E3_dfa_even_ones | 奇偶 DFA（bits 1,0,1,1,0,1）even 访问→2 | 2 |
| E4_continue_odd_sum | continue 奇数和 1..19 → 100 | 100 |
| E5_break_triangular | break 三角和 >100 的最小 n → 14 | 14 |
| E6_nested_break_count | 嵌套 break 计数（j>i break）→ 10 | 10 |
| E7_retry_attempts | 重试 3 次成功 → attempts*10+1=31 | 31 |
| E8_mode_accumulator | enum 载荷 Mode::Add/Mul 折叠 acc → 32 | 32 |
| E9_fizzbuzz_sum | continue 跳过 3 的倍数（1..15）→ 75 | 75 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：enum 状态 + `fn next(Light) Light { return match l {...} }`；`fn is_locked(State) bool` 辅助；`if`/`else` 分支状态迁移；`greens = greens + match l {...}`；`while` 中 `continue`/`break`；嵌套内层 `break` 只跳出内层；`bool` 翻转 `!even`；`if success` / `!is_locked(st)`；`Vec<Mode>`（enum 载荷）+ for-in + `acc = match m { Mode::Add(x)=>..., Mode::Mul(x)=>... }` 折叠
- **注意**：enum 状态为 unit 变体 + 载荷变体（见 E8）；状态迁移写显式函数；未测 `loop {}` 无限循环（用 while 条件）；控制流无 goto/label（v1 边界）
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
