# B17-R5 探针（GAP-25/GL-11j 批 94）：**struct 持 `HashMap` 字段 + 方法操作 4 O 级**——put/get（20）、len（3）、has（1）、**has 守护缺键后 get(1)+7（17）**、覆盖写（99）、while 内 put 1..5 后 get(4)+len（45）、`hashmap_remove` 后 len+get(2)（21）、`hashmap_get_or_insert`（17）、has 缺键（0）

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第五轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 94（错编译检测体系化；struct 持 HashMap 字段 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| H1_put_get | put(1,10),(2,20) → get(2) | 20 |
| H2_len | put×3 → len | 3 |
| H3_has | put(5,50) → has(5) → 1 | 1 |
| H4_guard_missing | has(9) 假 → else `get(1)+7` | 17 |
| H5_overwrite | put(1,10) 后 put(1,99) → get(1) | 99 |
| H6_loop_put | while 1..=5 put(i,i*10) → get(4)+len | 45 |
| H7_remove | `let _r: bool = hashmap_remove(m,1)` → len+get(2) | 21 |
| H8_get_or_insert | 存在→10；缺→7；a+b | 17 |
| H9_has_missing | put(4,40)；has(7) 假 → 0 | 0 |

## 记录（重要语义）
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`struct Store { m: HashMap<i64, i64> }`；`impl` 方法内 `hashmap_insert(self.m,k,v)`、`hashmap_get(self.m,k)`（返回 **i64**，非 Option）、`hashmap_len(self.m) as i64`、`hashmap_contains(self.m,k)`、`hashmap_remove(self.m,k)`（返回 **bool**）、`hashmap_get_or_insert(self.m,k,default)`。
- **⚠ `hashmap_get` 缺键 = panic（有定义失败；同 GAP-30 规范）**：探针 H4_missing（先不查 contains 直接 `get(m,9)`）在 4 O 级全部 **TIMEOUT**（panic handler `loop {}` 使 panic 表现为挂起）——**非错编译/非挂起 bug，是规范的有定义失败**；正确用法：`hashmap_contains` 守护（H4_guard=17）或 `hashmap_get_or_insert`（H8=17）。
- **类型记录**：`hashmap_get(m,k) -> i64`；`hashmap_remove(m,k) -> bool`（须绑定/使用）；`hashmap_get_or_insert(m,k,default) -> i64`（`m` 须 `let mut`）；`hashmap_insert` 首参必须可变（`let mut m`）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
