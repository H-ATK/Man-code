# B17-R9 缺陷候选探针（**待 Lead 判定；不新开 IR/P0 族**）：Vec 下标用裸字段访问 → invalid LLVM IR（clang 失败）

- **V1_simple_struct_index**：`struct S { n: usize }`；`let s = S(1usize)`；`v[s.n]`（`Vec<i64>`）→ `--check` 通过；`--run`：`clang 失败`，`out.ll:47: icmp ult %struct.0 %t5, %t6` → `error: '%t6' defined with type 'i64' but expected '%struct.0 = type { i64 }'`（**索引 lowering 成整个 struct 值**）。
- **V4_tuple_field_index**：`let tt: (usize, usize) = (1usize, 0usize)`；`v[tt.0]` → `error: '%t7' defined with type 'i64' but expected '{ i64, i64 }'`；`icmp ult { i64, i64 } %t6, %t7`。
- **对照（均正常）**：`ar[s.n]`（数组字段下标 → 7）；`v[s.n + 0usize]`（→ 20）；`ar[s.n + 1usize]`（→ 7）；`let k: usize = s.n; v[k]`（→ 20）；`v[m.idx()]`（方法调用下标 → 30）；直接 `let k: usize = 1usize; v[k]`（→ 20）。
- **影响**：合法程序编译失败（`--check` 过、`--run` clang 失败）；**非静默错编译/非安全性绕过**；**候选 P0/P1 待 Lead 定级与归族**（是否 IR-83 同族）；**不自行新开 IR/P0；IR-83 保持 OPEN**。
- **复现**：`target\debug\lanc.exe --check <file>`（过）→ `target\debug\lanc.exe -O0 --run <file>`（clang 失败）；4 O 级同（V1/V4 至少 -O0/-O2 失败）。
- 本轮 **不修复**（按“新 P0 候选先报 Lead”）；已写入 KNOWN_PITFALLS P-462、B17 台账 R9、报告、HANDOFF。
