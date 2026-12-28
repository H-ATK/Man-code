# B18-R11（B18 第十一轮；GAP-25 / GL-11j 批 138）——**位运算/哈希算法 4 O 级**（9 形状：B1、B2、B3、B4、B5、B6、B7、B8、B9）；`miscompile_probes` 155/155；tests 2081；B18 11/40——2026-12-29

> **状态（B18-R11，2026-12-29）**：**B18 第十一轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：R1–R4 → failure @ Format 步（保留；R5 起 fmt 修复）；R5 `f1df03ff`、R6 `4653229c`、R7 `f4f26920`、R8 `1ad39c1c`、R9 `694d8893` in_progress；R10 `b1199c4c` queued；R11 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 138：位运算/哈希算法）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r11/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r11_bitwise_hash_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | B1_popcount | popcount(0x2D)=4（while x>0：cnt+=x&1; x>>=1） | **4** |
  | B2_bit_reverse | 8 位反转 0xB1→0x8D=141 | **141** |
  | B3_is_power_two | `(x & (x-1)) == 0`：64/63/1 → 10+0+1 | **11** |
  | B4_xor_swap | XOR 交换 a=5,b=9 → a*10+b | **95** |
  | B5_hash_string | `string_pop` 循环 char→i64 XOR 校验 "abc" | **96** |
  | B6_hash_vec | 滚动哈希 `(h*31+x)%1000` over [1,2,3] | **26** |
  | B7_bit_fields | 0xABCD 低字节 0xCD ^ 高字节 0xAB | **102** |
  | B8_trailing_zeros | 0x60=0b1100000 trailing zeros | **5** |
  | B9_lcg | LCG 5 步 `(x*1103515245+12345)&0xFFFF` 后 &0xFF | **50** |
- **可用**：i64 `&`/`|`/`^`/`<<`/`>>`；十六进制字面量 `0x2Di64`；`(x & (x - 1i64)) == 0i64` 判 2 的幂；XOR 交换两变量；`string_pop(s)` 返回 char → `char as i64`；while `string_len(s) > 0usize`；`for x in v` 滚动哈希 + `% 1000i64`；位域 `n & 0xFF`、`(n >> 8) & 0xFF`；LCG 大数乘加 + `& 0xFFFF` 掩码
- **注意**：移位/掩码用 i64（有符号）；未测 u32/u64 位宽（另批）；`%` 用于非负 i64 取模（负数取模语义未测）；哈希为手写简单算法（非语言内建）
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r11` → 1 passed（154 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2085/6/2079/2081。
- **矩阵**：JSON `summary.r209` + MD `批 138`；**行数 129 不变**；**`miscompile_probes` **155/155**（154→155）（新测试 1 passed；`--list` 计数 155）；tests 2080→**2081**；evidence OK（**131/2085/6/2079/2081**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 01:22–01:25`（Asia/Shanghai）。
- **B18 CI**：R1–R4 failure @ Format 步（保留；R5 起 fmt 修复）；**R5 `f1df03ff`、R6 `4653229c`、R7 `f4f26920`、R8 `1ad39c1c`、R9 `694d8893` in_progress**（R5 17:04:57Z 起 ~20min；慢 runner / 可能排队）；R10 `b1199c4c` queued；R11 提交后 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/11；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：R1–R4 failure @ Format（保留；已 fmt 于 R5）；R5–R9 in_progress；R10/R11 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/11 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 138 边界：位运算/哈希算法（popcount/bit reverse/is_pow2/XOR swap/string XOR/Vec 滚动哈希/位域/trailing zeros/LCG）；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r11_bitwise_hash_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r11/`（9 `.man` + README）、矩阵（r209/批 138）、B18 台账、报告、P-503、21 §738、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R12+）**：GL-11j 批 139+（format/format_into 字符串构建）；确认 B18-R5–R11 CI；R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
