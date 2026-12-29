# B23-R6（B23 第六轮；GAP-25 / GL-11j 批 330）——**WAV/RIFF 音频头解析（LE 读 16/32/44 字节/字段/时长）4 O 级**（9 形状）；`miscompile_probes` 347/347；tests 2273；**B23 6/40**——2026-12-29

> **状态（B23-R6，2026-12-29）**：**B23 第六轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~20:35）：B21 R1–R40 success（40）；B22 R1–R29 success（29）；B22 R30–R39 in_progress（10）；R40 新 run 待跑；未见 failure；不 rerun**；clean 0/6（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 330：WAV/RIFF 头解析）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r6/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r6_wav_header_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；44 字节 PCM 头（8000Hz/1ch/16bit/16000B/s/data 1000）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_riff_ok | "RIFF" 魔数 1 | **1** |
  | T2_format | PCM 1 | **1** |
  | T3_channels | 1 | **1** |
  | T4_sample_rate_div100 | 8000/100 | **80** |
  | T5_bits | 16 | **16** |
  | T6_block_align | 2 | **2** |
  | T7_byte_rate_div100 | 16000/100 | **160** |
  | T8_data_size_div10 | 1000/10 | **100** |
  | T9_duration_ms | 1000·1000/16000 | **62** |
- **可用**：44 字节头 `b[44]`；LE 读 `b[i]+256*b[i+1]+65536*b[i+2]`；字段偏移：format 20、channels 22、sampleRate 24、byteRate 28、blockAlign 32、bits 34、dataSize 40；`&&` 多条件判 `RIFF` 魔数；时长 `ds*1000/br`。
- **注意**：仅固定 44 字节 PCM 头示例，不含扩展 fmt/多 chunk/实际采样数据；无文件 IO（字节硬编码）；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r401` + MD `批 330`；行数 129 不变；`miscompile_probes` 346→**347/347**；tests 2272→**2273**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 20:59`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~20:35）**：**B21 R1–R40 success（40）**；**B22 R1–R29 success（29）**；**B22 R30–R39 in_progress（10）**；R40 新 run 待跑；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/6（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R7（批 331）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
