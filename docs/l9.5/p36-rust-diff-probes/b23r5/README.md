# B23-R5 探针（GAP-25/GL-11j 批 329）：**伙伴系统 allocator（free list/分裂/合并/伙伴地址）4 O 级**——16 块（order 4）；12 步：alloc4→0、alloc4→4、alloc8→8、alloc1 失败、free(0,4)、free(4,4) 合并、alloc8→0、alloc2 失败、free(0,8)、free(8,8) 合并、alloc16→0、alloc1 失败；成功 5、失败 3、合并 2、末空闲 0

> **B23（2026-12-29 起；GL-11j/GAP-25 批 325 起；外部主线 AI 唯一 core writer；D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_success | 成功 5 | 5 |
| T2_fail | 失败 3 | 3 |
| T3_merges | 合并 2 | 2 |
| T4_first_addr | 首次 0 | 0 |
| T5_second_addr | 4 | 4 |
| T6_third_addr | 8 | 8 |
| T7_after_merge_addr | 0 | 0 |
| T8_alloc16_addr | 0 | 0 |
| T9_final_freecnt | 末空闲 0 | 0 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`p2=[1,2,4,8,16]`；free list 平铺 `fl[5×8]`+`fc[5]`（初始 order4 一个 addr0）；alloc(k)：向上取 order → 找最小 oo 有空 → pop addr → `while oo>o: oo−=1; buddy=a+p2[oo]; push`；free(a,size)：`b=a^p2[o]` 在 free[o] 中则移除、`a=min(a,b)`、o++、merges++，否则**停止合并（go=0）**，最后 push 到当前 order；`^` 异或；`min` 用 if。
- **注意**：仅 16 块/order 4、12 步、单线程；free 列表 FIFO 取首，未测多种 order/free 顺序；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
