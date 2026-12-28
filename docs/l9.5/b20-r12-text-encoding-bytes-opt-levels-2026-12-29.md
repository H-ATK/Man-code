# B20-R12（B20 第十二轮；GAP-25 / GL-11j 批 217）——**文本编码与字节处理（UTF-8 编码/解码、hex 解析、Base64 编码/解码、RLE、字节序、popcount、FNV-1a） 4 O 级**（9 形状：E1、E2、E3、E4、E5、E6、E7、E8、E9）；`miscompile_probes` 234/234；tests 2160；B20 12/40——2026-12-29

> **状态（B20-R12，2026-12-29）**：**B20 第十二轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 4 轮（R1–R3、R5）；failure R4（保留）；in_progress/queued R6–R12；**B19**：success 38 轮（R1–R36、R38–R39）；failure R37（保留）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 217：文本编码与字节处理（UTF-8 编码/解码、hex 解析、Base64 编码/解码、RLE、字节序、popcount、FNV-1a））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r12/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r12_text_encoding_bytes_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | E1_utf8_encode | UTF-8 编码码点 [65,233,20013] → 6 字节 [41,C3,A9,E4,B8,AD]、字节和 1014 → (6*10+246)%256=50 | **50** |
  | E2_utf8_decode | UTF-8 解码 [C3,A9,E4,B8,AD] → 233、20013，和 %256=22 | **22** |
  | E3_hex_decode | hex 解析 "6d616e" → 0x6d/0x61/0x6e = 109/97/110，和 316%256=60 | **60** |
  | E4_base64_encode | Base64 编码 "Man" → 六位组 [19,22,5,46]（TWFu）全部匹配 → 31 | **31** |
  | E5_base64_decode | Base64 解码 "TWFu" → 字节 77/97/110，和 284%256=28 | **28** |
  | E6_rle | RLE "aaabbc" → 3 段（a×3,b×2,c×1）、解码长 6 → 36 | **36** |
  | E7_little_endian | u32 0x12345678 小端字节 [0x78,0x56,0x34,0x12] 和 276%256=20、4 字节 → 204 | **204** |
  | E8_popcount | popcount 字节 [255,15,170] → 8+4+4=16、3 字节 → 163 | **163** |
  | E9_fnv1a | FNV-1a 32 位哈希 "Man" → 1319632911，%256=15 | **15** |
- **可用**：码点→UTF-8 位运算分支（`<128`/`<2048`/`<65536`：`192+cp/64` 等）；UTF-8 字节→码点解码（前缀 `b<128`/`<224`/`<256`）；`string_remove(s,0)` + `char as i64` 逐字符 hex 解析；Base64 六位组 `b0>>2` / `(b0&3)<<4|b1>>4` 与字符值映射（A-Z/a-z/0-9/+/）；`TWFu` 解码回字节；RLE 行程计数；u32 小端拆字节 `(v>>8i)&255`；popcount 位移；FNV-1a `h^=b; h=(h*16777619)&0xFFFFFFFF`
- **注意**：字节/码点小样本（1–6 字节）；未测 4 字节 emoji/代理对/非法 UTF-8；未测完整 Base64 padding 解码；RLE 仅小写短串；未测大文件哈希/CRC32 表；未测有符号字节；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r12` → 1 passed（233 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2164/6/2158/2160。
- **矩阵**：JSON `summary.r288` + MD `批 217`；**行数 129 不变**；**`miscompile_probes` **234/234**（233→234）**（新测试 1 passed；`--list` 计数 234）；tests 2159→**2160**；evidence OK（**131/2164/6/2158/2160**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 06:26–06:26`（Asia/Shanghai）。
- **B20 CI**：success 4 轮（R1–R3、R5）；failure R4（保留）；in_progress/queued R6–R12。
- **B19 CI**：success 38 轮（R1–R36、R38–R39）；failure R37（保留）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/12；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 4 轮（R1–R3、R5）；failure R4（保留）；in_progress/queued R6–R12；R1 起 push 前 `cargo fmt --check` 0；**B20 0/12 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 217 边界：字节/码点小样本（1–6 字节）；未测 4 字节 emoji/代理对/非法 UTF-8；未测完整 Base64 padding 解码；RLE 仅小写短串；未测大文件哈希/CRC32 表；未测有符号字节；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r12_text_encoding_bytes_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r12/`（9 `.man` + README）、矩阵（r288/批 217）、B20 台账、报告、P-584、21 §819、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R13+）**：GL-11j/GAP-25 批 218+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
