# B18-R27（B18 第二十七轮；GAP-25 / GL-11j 批 154）——**进制转换/大数（2/3/10/16 进制、罗马数字、竖式乘法、快速幂）4 O 级**（9 形状：A1、A2、A3、A4、A5、A6、A7、A8、A9）；`miscompile_probes` 171/171；tests 2097；B18 27/40——2026-12-29

> **状态（B18-R27，2026-12-29）**：**B18 第二十七轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：success 14 轮（R5–R17、R19）；R1–R4 failure @ Format 保留；R18、R20–R26 in_progress；R27 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 154：进制转换/大数（2/3/10/16 进制、罗马数字、竖式乘法、快速幂））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r27/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r27_number_systems_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | A1_dec_to_bin_ones | 45 的二进制 101101 中 1 的个数 | **4** |
  | A2_bin_to_dec | 二进制串 101101 → 45 | **45** |
  | A3_hex_digits_to_dec | hex 数字 [2,15] → 2*16+15 | **47** |
  | A4_dec_to_hex_count_sum | 255 → hex 位数 2、位和 30 → 2*10+30 | **50** |
  | A5_roman_to_int | "XIV" → 14（减法规则） | **14** |
  | A6_digit_sum | 12345 数位和 | **15** |
  | A7_big_mul_digit_sum | 竖式 123×456=56088 → 数位和 27 | **27** |
  | A8_powmod | 快速幂 2^10 mod 1000 | **24** |
  | A9_base3_convert | 50 的 3 进制 1212 → 位数 4*10+位和 6 | **46** |
- **可用**：`%`/`/` 进制拆分与重组（2/3/10/16）；`[i64;2]` 数字数组；`fn rv(c: &str) i64` + `&s[i..i+1]` 逐字符罗马数字减法规则；学校竖式卷积 `r[i+j] += a[i]*b[j]` + 进位（123×456）；快速幂 `exp%2`/`exp/2` + `base=base*base % m`；数位和/位计数；`[i64;6]` 乘积位数组
- **注意**：大数用十进制位数组（i64 每格 0..9）；未测任意精度除法；罗马数字只支持 I/V/X/L/C；未测 D/M/非法串；未测溢出边界；快速幂 m=1000 范围内
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r27` → 1 passed（170 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2101/6/2095/2097。
- **矩阵**：JSON `summary.r225` + MD `批 154`；**行数 129 不变**；**`miscompile_probes` **171/171**（170→171）（新测试 1 passed；`--list` 计数 171）；tests 2096→**2097**；evidence OK（**131/2101/6/2095/2097**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 02:28–02:30`（Asia/Shanghai）。
- **B18 CI**：success 14 轮（R5–R17、R19）；R1–R4 failure @ Format 保留；**R18、R20–R26 in_progress**；R27 提交后 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/27；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：success 14 轮（R5–R17、R19）；R1–R4 failure @ Format 保留；R18、R20–R26 in_progress；R27 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/27 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 154 边界：进制转换/大数（二进制/三进制/十六进制/罗马数字/竖式乘法/快速幂）；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r27_number_systems_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r27/`（9 `.man` + README）、矩阵（r225/批 154）、B18 台账、报告、P-519、21 §754、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R28+）**：GL-11j 批 155+（迭代数值算法：调和/牛顿/素数筛/矩阵幂）；跟踪 B18-R18–R27 CI；R30 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
