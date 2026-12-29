# B21-R10（B21 第十轮；GAP-25 / GL-11j 批 254）——**协议帧解析与状态机 4 O 级**（9 形状：T1、T2、T3、T4、T5、T6、T7、T8、T9）；`miscompile_probes` 271/271；tests 2197；B21 10/40——2026-12-29

> **状态（B21-R10，2026-12-29）**：**B21 第十轮**（Lead D453 派 DSH subagent `b21-mainline` 接 B20 40/40；唯一 core writer）；**B20 40/40 收口 `c933bed3`（D452；clean 0/40；tests 2187；miscompile 261/261）**；**CI：B21 in_progress/queued R1–R8；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）；**clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 254：协议帧解析与状态机）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b21r10/`**（9 `.man` + README）；新测试 `miscompile_probes::b21_r10_protocol_frame_state_machine_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_payload_checksum | 载荷校验和：字节 [1,2,3,4] 和 10 mod 256 → 10 | **10** |
  | T2_valid_single_frame | 合法帧 [AA,3,10,20,30,60]：len 3、sum 60=chk → valid 1、payload 和 60 → 1*100+60=160 | **160** |
  | T3_bad_checksum_frame | 坏校验帧 [AA,1,9,10]：sum 9≠chk 10 → valid 0、bad 1 → 1 | **1** |
  | T4_count_valid_frames | 流 22 字节 4 帧（3 好 1 坏）→ valid 3、bad 1 → 3*10+1=31 | **31** |
  | T5_state_transitions | 状态机转移：4 帧各 4 次（IDLE→LEN→PAYLOAD→CHK→IDLE）→ 16 | **16** |
  | T6_payload_bytes_and_sum | 载荷统计：合法帧 payload 字节 9、和 81 → 81*10+9=819 → 819%256=51 | **51** |
  | T7_junk_resync | 垃圾字节重同步 [0,99,AA,2,5,6,11]：IDLE 跳过 0/99 后收 1 帧 → valid 1、和 11 → 111 | **111** |
  | T8_truncated_frame | 截断帧 [AA,3,10,20]：停在 payload、valid 0；状态转移 2（IDLE→LEN→PAYLOAD）→ 2 | **2** |
  | T9_stream_summary | 综合：valid 3、bad 1、payload 和 81 → 3*100+1*10+(81%10)=311 → 311%256=55 | **55** |
- **可用**：字节流 [i64] 有限状态机（IDLE→LEN→PAYLOAD→CHK→IDLE）；帧头 0xAA；长度 1..8；载荷和 mod 256 校验；合法/坏帧计数；payload 字节数与和；垃圾字节跳过与重同步；截断帧停留状态；状态转移计数；综合统计
- **注意**：单字节长度/和校验；帧 ≤8 字节载荷、流 ≤22 字节；未测转义/字节填充/CRC16/大端长度/多字节校验；未测超时重传/窗口/ACK（另轮）；未测流式分片输入；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b21_r10` → 1 passed（270 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2201/6/2195/2197。
- **R10 全量 checkpoint**：`cargo test -p lanc --test miscompile_probes` → **271 passed / 0 failed（899.52s）**（B20 261 → B21 271；R1–R10 全量）。
- **矩阵**：JSON `summary.r325` + MD `批 254`；**行数 129 不变**；**`miscompile_probes` **271/271**（270→271）**（新测试 1 passed；`--list` 计数 271）；tests 2196→**2197**；evidence OK（**131/2201/6/2195/2197**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 08:23`（Asia/Shanghai）。
- **CI**：B21 in_progress/queued R1–R8。
- **B20 CI**：B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip；**B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17 CI**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/40、B21 0/{r}；不称 clean。
- **并行 Lead**：唯一 core writer `b21-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19/B20 终稿历史。

## 3. 未做 / 边界
- **CI 记录**：B21 in_progress/queued R1–R8；R1 起 push 前 `cargo fmt --check` 0；**B21 0/10 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B21 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 254 边界：单字节长度/和校验；帧 ≤8 字节载荷、流 ≤22 字节；未测转义/字节填充/CRC16/大端长度/多字节校验；未测超时重传/窗口/ACK（另轮）；未测流式分片输入；输入写死
- 全量门未跑 → **B21 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b21_r10_protocol_frame_state_machine_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b21r10/`（9 `.man` + README）、矩阵（r325/批 254）、B21 台账、报告、P-622、21 §857、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B21-R11+）**：GL-11j/GAP-25 批 255+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。
