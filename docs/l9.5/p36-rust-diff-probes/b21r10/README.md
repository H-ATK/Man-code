# B21-R10 探针（GAP-25/GL-11j 批 254）：**协议帧解析与状态机 4 O 级**

> B21 R1–R40（2026-12-29；Lead D453 派 `b21-mainline` 接 B20 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 254（错编译检测体系化；协议帧解析与状态机 4 O 级）**；IR-83 保持 OPEN；B20 40/40 收口 `c933bed3`（D452；clean 0/40）；B19 40/40 收口 `910f778f`（D446；clean 0/40）；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_payload_checksum | 载荷校验和：字节 [1,2,3,4] 和 10 mod 256 → 10 | 10 |
| T2_valid_single_frame | 合法帧 [AA,3,10,20,30,60]：len 3、sum 60=chk → valid 1、payload 和 60 → 1*100+60=160 | 160 |
| T3_bad_checksum_frame | 坏校验帧 [AA,1,9,10]：sum 9≠chk 10 → valid 0、bad 1 → 1 | 1 |
| T4_count_valid_frames | 流 22 字节 4 帧（3 好 1 坏）→ valid 3、bad 1 → 3*10+1=31 | 31 |
| T5_state_transitions | 状态机转移：4 帧各 4 次（IDLE→LEN→PAYLOAD→CHK→IDLE）→ 16 | 16 |
| T6_payload_bytes_and_sum | 载荷统计：合法帧 payload 字节 9、和 81 → 81*10+9=819 → 819%256=51 | 51 |
| T7_junk_resync | 垃圾字节重同步 [0,99,AA,2,5,6,11]：IDLE 跳过 0/99 后收 1 帧 → valid 1、和 11 → 111 | 111 |
| T8_truncated_frame | 截断帧 [AA,3,10,20]：停在 payload、valid 0；状态转移 2（IDLE→LEN→PAYLOAD）→ 2 | 2 |
| T9_stream_summary | 综合：valid 3、bad 1、payload 和 81 → 3*100+1*10+(81%10)=311 → 311%256=55 | 55 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：字节流 [i64] 有限状态机（IDLE→LEN→PAYLOAD→CHK→IDLE）；帧头 0xAA；长度 1..8；载荷和 mod 256 校验；合法/坏帧计数；payload 字节数与和；垃圾字节跳过与重同步；截断帧停留状态；状态转移计数；综合统计
- **注意**：单字节长度/和校验；帧 ≤8 字节载荷、流 ≤22 字节；未测转义/字节填充/CRC16/大端长度/多字节校验；未测超时重传/窗口/ACK（另轮）；未测流式分片输入；输入写死
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
