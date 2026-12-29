# B21-R22 探针（GAP-25/GL-11j 批 266）：**LZ77 令牌流解码（重叠复制/字面量）4 O 级**——"ABABABAB" 令牌解码码和 12、重叠 run "aaaaa" 229、解码长度 8、"abcabcabc" 114、混合 "aaaaab" 71、"xyxy" 226、"ABCABCBC" 17、重叠 8 连 a→8、空令牌 0

> B21（2026-12-29；GL-11j/GAP-25 批 245 起；外部主线 AI 接回唯一 core writer D459/D460）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_decode_abababab | (0,0,'A'),(0,0,'B'),(2,6,0) → "ABABABAB" 码和 524%256 | 12 |
| T2_decode_run_a | (0,0,'a'),(1,4,0) → "aaaaa" 485%256 | 229 |
| T3_decode_len | 同 T1 令牌 → 解码长度 8 | 8 |
| T4_decode_abc | "abc"×3（(3,6,0)）882%256 | 114 |
| T5_decode_aaaaab | "aaaaa"+(0,0,'b') → 583%256 | 71 |
| T6_decode_xyxy | (0,0,'x'),(0,0,'y'),(2,2,0) → 482%256 | 226 |
| T7_decode_mixed | ABC+(3,3,0)+(2,2,0) → "ABCABCBC" 529%256 | 17 |
| T8_decode_overlap | (0,0,'a'),(1,7,0) → 8 个 a 776%256 | 8 |
| T9_decode_empty | m=0 → sum 0 + len 0 | 0 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`&[i64]` 令牌数组 + `[i64; 32]` 输出缓冲；**切片下标须 `usize`**（`tok[(i*3i64) as usize]`，否则 E-UNSUPPORTED）；重叠复制须先定 `base0 = n - off` 再 `src = base0 + k`（不能每步用变动的 n）；
- **注意**：仅解码（未实现 greedy 编码器）；令牌/输入写死；输出 ≤32；`decode_sum`/`decode_len` 两函数；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
