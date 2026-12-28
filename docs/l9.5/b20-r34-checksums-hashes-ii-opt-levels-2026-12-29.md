# B20-R34（B20 第三十四轮；GAP-25 / GL-11j 批 239）——**校验和与哈希 II（CRC32 位运算/Adler-32/FNV-1a/djb2/Fletcher-16/Luhn 校验/CRC-8/奇偶位计数/和与异或校验） 4 O 级**（9 形状：K1、K2、K3、K4、K5、K6、K7、K8、K9）；`miscompile_probes` 256/256；tests 2182；B20 34/40——2026-12-29

> **状态（B20-R34，2026-12-29）**：**B20 第三十四轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 21 轮（R1–R19、R21–R22）；in_progress/queued R20、R23–R34；**B19**：success 39 轮（R1–R39）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 239：校验和与哈希 II（CRC32 位运算/Adler-32/FNV-1a/djb2/Fletcher-16/Luhn 校验/CRC-8/奇偶位计数/和与异或校验））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r34/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r34_checksums_hashes_ii_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | K1_crc32 | CRC32("123456789") = 0xCBF43926 → %256=38 | **38** |
  | K2_adler32 | Adler-32("Wikipedia") = 300286872 → %256=152 | **152** |
  | K3_fnv1a | FNV-1a 32：hello→%256=171、abc→11 → 185 | **185** |
  | K4_djb2 | djb2("hello") = 261238937 → %256=153 | **153** |
  | K5_fletcher16 | Fletcher-16("abcde") = 51440 → %256=240 | **240** |
  | K6_luhn | Luhn：4539148803436467 是、79927398713 是、79927398710 否 → 110 | **110** |
  | K7_crc8 | CRC-8（poly 0x07）("123456789") = 0xF4=244 | **244** |
  | K8_parity_bits | 奇偶位计数："abc" 的 1 位总数 10、3 字节 → 103 | **103** |
  | K9_sum_xor | 和校验 294%256=38、异或校验 96 → 3896%256=56 | **56** |
- **可用**：CRC32 逐位（`crc=0xFFFFFFFF`，`c&1 ? (c>>1)^0xEDB88320 : c>>1`，末尾 `^0xFFFFFFFF`，全程 `&0xFFFFFFFF`）；Adler-32（`a=(a+c)%65521; b=(b+a)%65521`）；FNV-1a（`h^=c; h=(h*16777619)&0xFFFFFFFF`）；djb2 `h=h*33+c`；Fletcher-16（mod 255 双和）；Luhn（反向、隔位×2、>9 减 9、%10==0）；CRC-8（poly 0x07，高位判）；奇偶位计数；和校验 `&0xFF`/异或校验
- **注意**：ASCII 短串；32 位掩码用 i64 安全模拟；未测 64 位 FNV-1a/CRC-64；未测查表加速（逐位慢）；未测流式分块；Luhn 仅 3 个号；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r34` → 1 passed（255 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2186/6/2180/2182。
- **矩阵**：JSON `summary.r310` + MD `批 239`；**行数 129 不变**；**`miscompile_probes` **256/256**（255→256）**（新测试 1 passed；`--list` 计数 256）；tests 2181→**2182**；evidence OK（**131/2186/6/2180/2182**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 07:26–07:26`（Asia/Shanghai）。
- **B20 CI**：success 21 轮（R1–R19、R21–R22）；in_progress/queued R20、R23–R34。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/34；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 21 轮（R1–R19、R21–R22）；in_progress/queued R20、R23–R34；R1 起 push 前 `cargo fmt --check` 0；**B20 0/34 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 239 边界：ASCII 短串；32 位掩码用 i64 安全模拟；未测 64 位 FNV-1a/CRC-64；未测查表加速（逐位慢）；未测流式分块；Luhn 仅 3 个号；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r34_checksums_hashes_ii_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r34/`（9 `.man` + README）、矩阵（r310/批 239）、B20 台账、报告、P-606、21 §841、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R35+）**：GL-11j/GAP-25 批 240+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
