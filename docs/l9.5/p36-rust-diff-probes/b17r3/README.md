# B17-R3 探针（GAP-25/GL-11j 批 92）：**struct 持 Vec 字段 + 方法操作 4 O 级**——add×3 后 total（6）、len（2）、first+10（17）、has(9)（1）、while 内 add 0..4 求和（10）、vec_sort 后 first（1）、方法内 `self.add()`×2（10）、方法内 `vec_pop`（18）、方法内 `vec_truncate(…,0)` 清空（5）；total-len 另验（28）

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第三轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 92（错编译检测体系化；struct 持 Vec 字段 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| B1_add_total | add 1,2,3 → total 6 | 6 |
| B2_len | add 5,6 → len 2 | 2 |
| B3_first | add 7,8 → first+10 | 17 |
| B4_has | add 4,9 → has(9) → 1 | 1 |
| B5_loop_add | while 内 add(0..4) → total 10 | 10 |
| B6_sort_first | add 3,1,2；vec_sort(items)；first=1 | 1 |
| B8_add_twice | `self.add(x)`×2；4,4,1,1 → 10 | 10 |
| B9_pop_val | 方法内 `vec_pop(items)` 返回 8；+10 | 18 |
| B10_clear | `vec_truncate(items, 0u64)` → total 0 + 5 | 5 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。B7（total-len=28）另验（未入 9 形）。
- **可用**：`struct Bag { items: Vec<i64> }`；`impl` 方法内 `vec_push(self.items, x)`、`vec_len(self.items) as i64`、`for x in self.items`、`self.items[0]` 索引、`vec_contains(self.items, x)`、`vec_sort(self.items)`、`vec_truncate(self.items, 0u64)`；**方法内调另一 `self` 方法（`self.add(x)`）**。
- **签名/类型记录（探针实测）**：**`vec_pop(v)` 返回元素类型 `T`**（`Vec<i64>` → i64；此前 W3 的 `Vec<Option<i64>>` 得到 `Option<i64>` 也是元素类型，不是 Option 包装）→ 写 `let x: i64 = vec_pop(self.items)`；`vec_truncate(v, u64)`。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
