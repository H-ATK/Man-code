# B17-R32 探针（GAP-25/GL-11j 批 121）：**状态机（enum 状态 + while + 转移函数）4 O 级**——toggle 5 次（1）、Light 7 步（2）、状态码累加 6 步（12）、Light 3 步（1）、Cnt 状态机步数（5）、Run 计数（12）、直到 Red 的步数×10+code（21）、if 中 match 状态（3）、struct 字段状态 tick（2）；Vec<Light> 历史求和（7）另验

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第三十二轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 121（错编译检测体系化；状态机 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| S1_toggle | `Sw::Off` 翻转 5 次 → On → 1 | 1 |
| S2_light7 | Red 7 步 → Green → 2 | 2 |
| S3_sum_codes | 6 步状态码 1+2+3+1+2+3 | 12 |
| S4_light3 | Red 3 步 → Red → 1 | 1 |
| S5_cnt_steps | Idle→Run(0..3)→Done 步数 | 5 |
| S6_cnt_final | 3 步后 Run(2) → +10 | 12 |
| S7_light_until_red | 从 Green 到 Red：2 步 → 2*10+1 | 21 |
| S8_sw_multi | 6 步中 On 的次数（`if match s {...}`） | 3 |
| S9_struct_state | `Machine{ l: Light }` `tick(&mut self)` ×4 → Green | 2 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。另验：`Vec<Light>` 历史 push/for-in 求和→7。
- **可用**：enum 状态 + `fn f(s: S) S` 转移函数（**函数返回类型不写 `->`**；`->` 仅用于函数指针类型 `fn(i64) -> i64`）；`while !is_done(c)`；match 移出 enum 载荷（`Cnt::Run(n)`）；**`if match s { … } { … }`**（match 作 if 条件）；`struct` 字段存 enum + `&mut self` 方法 + `self.l = next_light(self.l)`；`Vec<Light>`（unit enum 为 Copy）push/for-in。
- **限制记录**：`fn flip(s: Sw) -> Sw`（返回类型写 `->`）→ **E-PARSE-TYPE**（「这里需要类型，却看到 `->`」）——Man 函数返回类型直接写类型；`->` 只在函数指针类型中。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
