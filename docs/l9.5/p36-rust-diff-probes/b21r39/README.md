# B21-R39 探针（GAP-25/GL-11j 批 283）：**算术编码（整数区间/固定频表 a3:b2:c1/编码-解码）4 O 级**——"abc" low 84、range 6；解码 84→3 符号；"aaa" range 27；"bbb" low 156；"ca" low 180；解码 156→"bbb" 码和 38；"ab" low 54；解码 180→2 符号

> B21（2026-12-29；GL-11j/GAP-25 批 245 起；外部主线 AI 接回唯一 core writer D459/D460）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_encode_abc_low | "abc" 编码末 low（216 尺度） | 84 |
| T2_encode_abc_range | "abc" 编码末 range | 6 |
| T3_decode_abc_count | 解码 84 得 3 符号 | 3 |
| T4_encode_aaa_range | "aaa" 末 range 216·(3/6)³=27 | 27 |
| T5_encode_bbb_low | "bbb" 末 low | 156 |
| T6_encode_ca_low | "ca" 末 low | 180 |
| T7_decode_bbb_sum | 解码 156 → "bbb" 码和 294%256 | 38 |
| T8_encode_ab_low | "ab" 末 low | 54 |
| T9_decode_ca_count | 解码 180 → 2 符号 | 2 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`enc_low`/`enc_range`：`range=216`，a→`range*3/6`，b→`low+=range*3/6; range=range*2/6`，c→`low+=range*5/6; range=range*1/6`；`dec_sum(v,n)`：`r3=range*3/6; r2=range*2/6`，按 `v < low+r3` / `< low+r3+r2` 分支得 a/b/c；解码需已知长度 n。
- **注意**：固定频表 a3:b2:c1、3 符号、整数除法截断（非唯一可译码的一般实现）；未测自适应频率/位流/溢出；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
