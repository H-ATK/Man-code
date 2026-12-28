# B19-R22（B19 第二十二轮；GAP-25 / GL-11j 批 188）——**编码与校验（RLE 编码/解码/Base64 三字节/十六进制/XOR 校验和/二进制补码和/奇偶统计/ISBN-10） 4 O 级**（9 形状：K1、K2、K3、K4、K5、K6、K7、K8、K9）；`miscompile_probes` 205/205；tests 2131；B19 22/40——2026-12-29

> **状态（B19-R22，2026-12-29）**：**B19 第二十二轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：success 13 轮（R1–R13）；in_progress/queued R14–R22；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 188：编码与校验（RLE 编码/解码/Base64 三字节/十六进制/XOR 校验和/二进制补码和/奇偶统计/ISBN-10））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r22/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r22_encoding_checksums_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | K1_rle_encode | RLE 编码 "aaabbc" → 3 游程、编码长 6 → 36 | **36** |
  | K2_rle_decode | RLE 解码 "a3b2c1" → "aaabbc" 长 6、'a' 3 个 → 63 | **63** |
  | K3_base64_three_bytes | Base64 三字节 "Man" → "TWFu" 比较相等 → 31 | **31** |
  | K4_hex_encode | 十六进制 "Hi" → "4869" 比较相等 → 31 | **31** |
  | K5_luhn | Luhn：79927398713 合法、79927398710 非法 → 11 | **11** |
  | K6_isbn10 | ISBN-10：0306406152 合法、0306406153 非法 → 11 | **11** |
  | K7_xor_checksum | XOR 校验和 "Man"：77 ^ 97 ^ 110 → 66 | **66** |
  | K8_odd_popcount | 奇 popcount 计数 1..10 → 1,2,4,7,8 共 5 个、n=10 → 60 | **60** |
  | K9_twos_complement_sum | 二进制补码和："Man" 字节和 284 → (256-28)%256=228 | **228** |
- **可用**：`string_pop` 逆序扫描计数游程；配对解析（数字→char 连续 pop）；Base64 三字节 6-bit 分块 + 字母表 `&table[i..i+1]` + `string_push_str`；十六进制 `table` 高低半字节；XOR 字节校验；二进制补码和 `(256 - sum % 256) % 256`；`c as i64`/`'0' as i64` 数字转换；`x & 1`/`x >> 1` popcount；ISBN-10 权 1..10 从右累加 `% 11`
- **注意**：ASCII/字节级（未测多字节 UTF-8）；Base64 仅 3 字节无填充；ISBN-10 不含 X 校验位；RLE 仅小写字母/单数字计数（≤9）；未测 CRC 多项式/大文件流式
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r22` → 1 passed（204 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2135/6/2129/2131。
- **矩阵**：JSON `summary.r259` + MD `批 188`；**行数 129 不变**；**`miscompile_probes` **205/205**（204→205）**（新测试 1 passed；`--list` 计数 205）；tests 2130→**2131**；evidence OK（**131/2135/6/2129/2131**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 04:29–04:29`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：success 13 轮（R1–R13）；in_progress/queued R14–R22。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/22；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：success 13 轮（R1–R13）；in_progress/queued R14–R22；R1 起 push 前 `cargo fmt --check` 0；**B19 0/22 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 188 边界：ASCII/字节级（未测多字节 UTF-8）；Base64 仅 3 字节无填充；ISBN-10 不含 X 校验位；RLE 仅小写字母/单数字计数（≤9）；未测 CRC 多项式/大文件流式
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r22_encoding_checksums_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r22/`（9 `.man` + README）、矩阵（r259/批 188）、B19 台账、报告、P-554、21 §789、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R23+）**：GL-11j/GAP-25 批 189+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
