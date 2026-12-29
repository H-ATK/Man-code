# B21-R21 探针（GAP-25/GL-11j 批 265）：**字符串哈希与 Rabin-Karp 子串计数 4 O 级**——poly hash("abc")%256=98；hash 相等判定 10；"ab" in "ababab" 计数 3；重叠 "aa" in "aaaa" 3；空串 hash 0；hash 和 251；"a" in "banana" 3；缺席 "xy" 0；"ll" in "hello" 1

> B21（2026-12-29；GL-11j/GAP-25 批 245 起；外部主线 AI 接回唯一 core writer D459/D460）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_hash_abc | `phash("abc") = (97*31+98)*31+99 % 1000003`，%256 | 98 |
| T2_hash_eq | hash("abc")==hash("abc")→+10；!=hash("abd") → 10 | 10 |
| T3_count_ab | `cnt_hash("ababab","ab")` → 3 | 3 |
| T4_count_overlap | `cnt_hash("aaaa","aa")` 重叠 → 3 | 3 |
| T5_hash_empty | `phash("")` → 0 | 0 |
| T6_hash_sum | (phash("abc")+phash("xyz"))%256 | 251 |
| T7_count_single | `cnt_hash("banana","a")` → 3 | 3 |
| T8_count_absent | `cnt_hash("abc","xy")` → 0 | 0 |
| T9_count_hello | `cnt_hash("hello","ll")` → 1 | 1 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`phash` 多项式滚动哈希（`h = (h*31 + code) % 1000003`）；`cnt_hash` 逐窗口建串 + hash 比较 + `string_eq` 二次确认；`string_len(string_from(s)) as i64` 长度；`string_remove(t, 0usize)` 取首字符；窗口平移（丢弃 i 个前缀）；`skip` 累加避免 ch0 未用警告（否则 W-UNUSED-VARIABLE）；`string_remove` 返回值须使用（否则 E-UNUSED-RESULT）。
- **注意**：非真正 O(n) 滚动（每窗重建，O(n²)）；模 1000003、基数 31；未测碰撞对/长文本/UTF-8；输入写死。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
