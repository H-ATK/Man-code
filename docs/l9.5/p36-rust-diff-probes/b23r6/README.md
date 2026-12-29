# B23-R6 探针（GAP-25/GL-11j 批 330）：**WAV/RIFF 音频头解析（LE 读 16/32/44 字节/字段/时长）4 O 级**——44 字节 PCM 头（8000Hz/1ch/16bit/16000B/s/data 1000）：RIFF ok 1；format 1；channels 1；sampleRate/100=80；bits 16；blockAlign 2；byteRate/100=160；dataSize/10=100；时长 ms 62

> **B23（2026-12-29 起；GL-11j/GAP-25 批 325 起；外部主线 AI 唯一 core writer；D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_riff_ok | "RIFF" 魔数 1 | 1 |
| T2_format | PCM 1 | 1 |
| T3_channels | 1 | 1 |
| T4_sample_rate_div100 | 8000/100 | 80 |
| T5_bits | 16 | 16 |
| T6_block_align | 2 | 2 |
| T7_byte_rate_div100 | 16000/100 | 160 |
| T8_data_size_div10 | 1000/10 | 100 |
| T9_duration_ms | 1000*1000/16000 | 62 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：44 字节头 `b[44]`；LE 读 `b[i]+256*b[i+1]+65536*b[i+2]`；字段偏移：format 20、channels 22、sampleRate 24、byteRate 28、blockAlign 32、bits 34、dataSize 40；`&&` 多条件判 `RIFF` 魔数；时长 `ds*1000/br`。
- **注意**：仅固定 44 字节 PCM 头示例，不含扩展 fmt/多 chunk/实际采样数据；无文件 IO（字节硬编码）；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
