# B17-R9 探针（GAP-25/GL-11j 批 98）：**struct 持 usize/bool/char/f64 字段 + 方法 4 O 级**——bool 字段 if（1）、char 字段 eq（1）、`v[m.idx()]`（30）、f64 字段 as i64（7）、`pick()` 用 flag/n（5）、`is_x()`（3）、`Tab { xs: [i64;3], i: usize }` 数组字段索引 `t.xs[t.i]`（6）、usize 算术 `m.n + 2`（5）、**`let k: usize = s.n; v[k]` 工作形态（20）**；**⚠ 另见 `b17r9-defect/`：`v[s.n]` / `v[tt.0]` 裸字段作 Vec 下标 → codegen 失败（候选缺陷，待 Lead 判定）**

> B15 40/40 收口后 D413 连续制 → B16（R1–R6 暂停）→ 用户 21:45/21:51“继续…重新开40轮”→ **B17（2026-12-29；B17 第九轮）**；Man `lanc --check/--run`；**GAP-25/GL-11j 批 98（错编译检测体系化；primitive 字段 struct + 方法 4 O 级）**；IR-83 保持 OPEN；B15 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B13 40/40 自停（clean 0/40）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| U2_bool_field | `m.flag` → if → 1 | 1 |
| U3_char_field | `m.ch == 'x'` → 1 | 1 |
| U4_method_idx | `v[m.idx()]`（方法返回 usize 作 Vec 下标） | 30 |
| U5_f64_field | `f64` 字段 `as i64` → 7 | 7 |
| U6_pick_method | `pick()`：flag 真→n as i64；假→0；5+0 | 5 |
| U7_is_x | `is_x()` → 3 | 3 |
| U8_tab_index | `struct Tab { xs: [i64;3], i: usize }` → `t.xs[t.i]` | 6 |
| U9_usize_arith | `m.n + 2usize` → as i64 | 5 |
| V3_let_workaround | `let k: usize = s.n; v[k]`（字段赋给局部后再下标） | 20 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`struct Meta { n: usize, flag: bool, ch: char, f: f64 }` 字段读；`bool`/`char` 字段比较与 if；`f64` 字段 `as i64`；`usize` 字段算术；`v[m.idx()]`（**方法调用**返回 usize 作 Vec 下标，U4=30）；`t.xs[t.i]`（**数组字段 + usize 字段下标**，U8=6）；`let k: usize = s.n; v[k]`（V3=20）。
- **⚠ 缺陷候选（详见 `b17r9-defect/`；待 Lead 判定；未登记 IR/P0）**：**Vec 下标用“裸字段访问”表达式 `v[s.n]` / `v[tt.0]` → `lanc --check` 通过，但 `--run` 时 clang 报 invalid IR**：`icmp ult %struct.0 %t5, %t6` → `error: '%t6' defined with type 'i64' but expected '%struct.0 = type { i64 }'`（V1）与 `icmp ult { i64, i64 } %t6, %t7`（V4）——索引值 lowering 成整个 struct 值而非字段值。**数组 `ar[s.n]`（V2=7）、`v[s.n + 0usize]`（V6=20）、`ar[s.n + 1usize]`（V7=7）、`let k = s.n; v[k]`（V3=20）、`v[m.idx()]`（U4=30）均正常**（说明为字段表达式 case 的 codegen/IR 缺陷，非静默错编译）；**待 Lead 定级/归族**。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
