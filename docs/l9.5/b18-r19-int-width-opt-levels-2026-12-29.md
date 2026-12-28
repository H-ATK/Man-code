# B18-R19（B18 第十九轮；GAP-25 / GL-11j 批 146）——**整数宽度/转换（u8/u16/u32/u64/i32/usize）4 O 级**（9 形状：J1、J2、J3、J4、J5、J6、J7、J8、J9）；`miscompile_probes` 163/163；tests 2089；B18 19/40——2026-12-29

> **状态（B18-R19，2026-12-29）**：**B18 第十九轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：R5 `f1df03ff` → success 4/4（首个 B18 success）；R1–R4 failure @ Format 步保留；R6–R18 in_progress；R19 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 146：整数宽度/转换（u8/u16/u32/u64/i32/usize））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r19/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r19_int_width_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | J1_u8_sum | `[u8;4]` for-in `x as i64` 求和 1+2+3+4 | **10** |
  | J2_u32_add | u32 300+200=500 → `%256` | **244** |
  | J3_u64_mul_div | u64 1000000*3 / 1000000 | **3** |
  | J4_i32_div_neg | i32 `(-7)/3=-2`；+10 | **8** |
  | J5_usize_len_i64 | `usize as i64`：len 3*10+v0 4 | **34** |
  | J6_i64_to_usize_index | `i64 as usize` 下标 i=2 → v[2] | **30** |
  | J7_u8_digits | `[u8;3]` ASCII 50/52/56 减 48 求和 | **14** |
  | J8_i64_to_u8_cast | `300i64 as u8` 截断 → 44 | **44** |
  | J9_u16_mul | u16 300*200=60000；低 8 位 | **96** |
- **可用**：u8/u16/u32/u64/i32/i64/usize 字面量后缀与 `as` 转换；`[u8; N]` 数组 for-in + `x as i64`；u32/u64/u16 算术（加法/乘法/除法）；**`i64 as u8` 截断**（300→44；4 O 级一致）；i32 负除法 `-7/3=-2`（截断向零）；`usize as i64` 与 `i64 as usize` 双向转换（len/下标）
- **注意**：未测溢出/回绕语义（除 `as` 截断 J8 外；u16 60000 在范围内）；有符号负数除零/越界未测；未测 u128/i128
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r19` → 1 passed（162 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2093/6/2087/2089。
- **矩阵**：JSON `summary.r217` + MD `批 146`；**行数 129 不变**；**`miscompile_probes` **163/163**（162→163）（新测试 1 passed；`--list` 计数 163）；tests 2088→**2089**；evidence OK（**131/2093/6/2087/2089**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 01:41–01:44`（Asia/Shanghai）。
- **B18 CI**：**R5 `f1df03ff` success 4/4（首个）**；R1–R4 failure @ Format 步保留；**R6 `4653229c`–R18 `5a714ab5` in_progress**（R6 17:07Z 起 ~36min；R5 用时 ~36min → 接近完成）；R19 提交后 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/19；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：R5 success（4/4）；R1–R4 failure @ Format 保留；R6–R18 in_progress；R19 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/19 clean**（R5 success 不等于 clean；全量门未跑；CI 未全绿）。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 146 边界：整数宽度/转换（u8/u16/u32/u64/i32/usize；i64 as u8 截断；i32 负除法）；未测溢出/回绕/128 位。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r19_int_width_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r19/`（9 `.man` + README）、矩阵（r217/批 146）、B18 台账、报告、P-511、21 §746、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R20+）**：**R20 全量 checkpoint（批 147；`miscompile_probes` 全量 + 阶段盘点）**；跟踪 B18-R6–R19 CI；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
