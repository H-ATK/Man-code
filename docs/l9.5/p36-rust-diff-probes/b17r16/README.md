# B17-R16 探针（GAP-25/GL-11j 批 105）：**`?` 操作符（Result 提前返回）4 O 级**——OK 路径 step(1)=12、Err 路径 step(-1)=99、链式 `?` sum2=13、while 内 `?` sum_ok(3)=18、循环内 Err 提前返回=99、串行 `add(x)?`→`add(a)?` twice(1)=11、`Result<String,i64>` 的 `?`（len 3）、嵌套 Err=99、bool 映射=1

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第十六轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 105（错编译检测体系化；`?` 操作符 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| Q1_try_ok | step(1)：add(1)?=6 → Ok(12) | 12 |
| Q2_try_err | step(-1)：add(-1)? → Err(99) | 99 |
| Q3_try_chain | sum2：add(1)? + add(2)? = 6+7 | 13 |
| Q5_try_loop | while 内 `add(i)?` i=0..2；s=5+6+7 | 18 |
| Q6_try_loop_err | while 内 `add(i-2)?`；i=0 → Err(99) | 99 |
| Q7_try_serial | twice(1)：add(1)?=6；add(6)?=11 | 11 |
| Q8_try_string | `Result<String,i64>` 的 `?`；wrap → Ok("abc") → len | 3 |
| Q9_try_nested_err | twice(-2)：add(-2)? → Err(99) | 99 |
| Q10_try_bool_map | add(1)?=6 偶 → Ok(1) | 1 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`expr?`（`let v: i64 = add(x)?`）在返回 `Result<_, E>` 的函数内；Ok 取 T、Err 直接提前返回；链式多个 `?`；循环内 `?`（Err 立即退出循环/函数）；`Result<String, i64>` 的 `?`；嵌套两层函数均 Err 传播；`?` 后继续计算/if。
- **签名记录**：`fn add(x: i64) Result<i64, i64> { if x < 0i64 { return Result::Err(99i64) } return Result::Ok(x + 5i64) }`；`?` 操作数须 `Result<T,E>` 且与函数返回 `Result<T,E>` 同型（v1 无 From 转换）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
