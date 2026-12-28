# B19-R30 探针（GAP-25/GL-11j 批 196）：**错误处理进阶（? 链/超类型 Option→Result/重试循环/错误码映射/校验链/Result Vec 收集/Result<Option> 两层/Option 值 ? 传播/Ok-Err 统计） 4 O 级**

> B19 R1–R40（2026-12-29；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 196（错编译检测体系化；错误处理进阶（? 链/超类型 Option→Result/重试循环/错误码映射/校验链/Result Vec 收集/Result<Option> 两层/Option 值 ? 传播/Ok-Err 统计） 4 O 级）**；IR-83 保持 OPEN；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| F1_question_chain | ? 链 run(8)=Ok(4)=4、run(0)=Err(1)→10、run(5)=Err(2)→20 → 34 | 34 |
| F2_option_to_result | Option→Result：Some(5)→Ok 5、None→Err(7) → 57 | 57 |
| F3_retry_loop | 重试循环：第 3 次成功 → 尝试 3、成功 1 → 31 | 31 |
| F4_error_code_map | 错误码映射 [1,2,3,9] → [10,20,30,0] 和 60 | 60 |
| F5_validate_chain | 校验链 [-5,50,150,7,4] → Ok 2 个（和 54）、Err 3 个 → 234 | 234 |
| F6_result_vec_collect | Vec<Result> [Ok(1),Err(9),Ok(4),Ok(2)] → Ok 和 7、Err 1 → 71 | 71 |
| F7_result_option | Result<Option<i64>,i64>：f(3)→3、f(−2)→None→1、f(0)→Err(5)→50 → 54 | 54 |
| F8_question_in_for | for-in 内 ?：正例和 6、负例 Err(2)→20 → 80 | 80 |
| F9_ok_err_stats | Ok-Err 统计 [Ok(1),Err(2),Ok(3),Err(4)] → Ok 2 个、Ok 和 4 → 24 | 24 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`?` 链跨两个返回 `Result<i64,i64>` 的 helper（Err 提前返回）；Option→Result 转换 match；重试 while + 计数；错误码 if 链映射；校验链按顺序 Err(1/2/3)；`Vec<Result<i64,i64>>`（纯数据 Copy）for-in + match 表达式收集；`Result<Option<i64>, i64>` 两层 match（`Option::None` 需显式类型）；for-in 内 `let v = check(x)?`；`is_ok` 手写谓词（臂内 `v-v` 防 W-UNUSED-VARIABLE）
- **注意**：错误码用 i64 小整数（无错误消息字符串）；未测自定义 enum 错误（R26 已测）；未测 `?` 跨不同错误类型 From 转换；未测 unwrap/expect 方法；嵌套 `Result<Result>` 需显式类型（B18 R38）；未测错误链追踪
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
