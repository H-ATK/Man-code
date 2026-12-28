# B17-R11 探针（GAP-25/GL-11j 批 100）：**Vec 变更组合 4 O 级**——`vec_insert`（get(1)=99+len→103）、`vec_remove`（删首 10+len*100→210）、`vec_binary_search` 命中（2+10=12）、未命中（-1→1）、`vec_position`（2*10+1=21）、`vec_reverse`（get(0)=4+10=14）、`vec_truncate(2)`（len 2+10=12）、`vec_drain(0,2)`（len 1*10+get(0)=13）、`vec_extend(a, &b)`（len 4*10+get(3)=44）

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第十一轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 100（错编译检测体系化；Vec 变更组合 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| W1_insert | [10,20,30]；insert(1,99)；get(1)+len | 103 |
| W2_remove | 删 index0 → x=10；len 2；10+200 | 210 |
| W3_binsearch | [1,3,5]；search 5 → 2；+10 | 12 |
| W4_binsearch_missing | search 4 → -1 → return 1 | 1 |
| W5_position | [3,1,4]；position(4) → 2；2*10+1 | 21 |
| W6_reverse | [1,2,3,4] → reverse → get(0)=4；+10 | 14 |
| W7_truncate | truncate(2) → len 2；+10 | 12 |
| W8_drain | drain(0,2) → len 1；1*10+get(0)=10+3 | 13 |
| W9a_extend_amp | a=[1,2]；b=[3,4]；`vec_extend(a, &b)` → len 4*10+get(3)=40+4 | 44 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **返回值/类型记录**：`vec_position(v, x)` 与 `vec_binary_search(v, x)` 返回 **i64**（找到=下标；未找到=**-1**）；`vec_remove(v, usize)` 返回被删 **i64**；`vec_drain(v, start, end)` 返回 **unit**（bare 调用即可；其返回值不能 `@{...}` 格式化——E-FORMAT-TYPE）；`vec_insert(v, usize, i64)`；`vec_truncate(v, usize)`；`vec_reverse(v)`。
- **vec_extend**：`Vec<i64>` 需源切片：`vec_extend(a, &b)`（b: Vec<i64>）或 `vec_extend(a, &[3i64,4i64])` → 可用（44）；直接 `vec_extend(a, b)` → **E-TYPE-MISMATCH**（源切片需 `&[i64]`，却得到 `Vec<i64>`）。**对照 B6 旧探针 `vec_extend(v1, v2)` 用 `Vec<P>`（struct 元素）直接传可用**——元素类型差异（i64 需切片，struct 直传）；记录不判 bug。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
