# B27-R8 探针（GAP-25/GL-11j 批 492）：**邪恶数与可恶数（二进制 1 的个数奇偶：≤100/1000 计数、和 mod 256、popcount(7)）4 O 级**——evil100→50；odious100→51；evil1000→245；odious1000→244；evilsum100→171；odsum100→15；evilsum1000→126；odsum1000→150；pc7→1

> **B27（2026-12-30 起；GL-11j/GAP-25 批 405 起；b25-takeover 唯一 core writer，D462；B25 35/40 后接管，B25 40/40 后不停自动开 B26，之后每 40 轮自动续下一批）**；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_evil_100 | 0..100 中 evil 个数 | 50 |
| T2_odious_100 | 0..100 中 odious 个数 | 51 |
| T3_evil_1000 | 0..1000 中 evil 个数 501→245 mod256 | 245 |
| T4_odious_1000 | 0..1000 中 odious 个数 500→244 mod256 | 244 |
| T5_evil_sum_100 | 0..100 evil 和 mod 256 | 171 |
| T6_odious_sum_100 | 0..100 odious 和 mod 256 | 15 |
| T7_evil_sum_1000 | 0..1000 evil 和 mod 256 | 126 |
| T8_odious_sum_1000 | 0..1000 odious 和 mod 256 | 150 |
| T9_pc_7 | popcount(7)%2=1（odious） | 1 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；逐次 stderr 记录均空。
- **可用**：evil=popcount 偶、odious=popcount 奇（含 0）：0..100 中 evil 50 个、odious 51 个；0..1000 中 501/500；evil 和≤100=171、odious 和=15；≤1000：126 / 150（mod256）；7=111₂ popcount 3 → odious（1）。
- **注意**：仅 n≤1000 的 popcount 奇偶计数；不验证 Thue–Morse 结构/递推；输入写死；exit code 低 8 位（≤255）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不判 v57。**
