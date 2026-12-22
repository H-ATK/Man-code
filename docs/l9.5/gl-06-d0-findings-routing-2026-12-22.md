# GL-06 D0–D0.7 发现 F1–F8 路由与证据（供 Lead 转 22 章/待修/GL）— 2026-12-22

> 角色：并行 AI-1 `docs-delivery`（task-10/11 / R-10）｜**只做分诊/路由建议，不改核心/测试/22 章/待修**（均非本线写范围）。
> 证据：`docs/l9.5/gl-06-dogfood-d0-2026-12-22.md` §4（F1–F8）；`dogfood/editor-core/src/*.man`（16 模块/81 测试/4,631 行）；`docs/l9.5/parallel-docs-requests-2026-12-22.md` §R-10。
> **Lead 决定（2026-12-22 晚）**：**F1–F7 暂不改 22 章**（保留本路由文档，后续由 Lead 决定 F1/F2/F4 是否登记 GAP 备注）；不改核心/待修；**F8（D0.7 新）待 Lead 路由**。
> 状态：F1–F5/F8 为边界/限制（不是 bug）；F6/F7 为正面证据（无需修）；借用检查误报 **0**（4,631 行）。

## 1. 总表（分类 / 路由建议 / 请求动作）

| ID | 现象（最小复现） | 分类 | 建议路由（owner） | 请求动作 | 现状 |
|---|---|---|---|---|---|
| **F1** | 含 `&str` 字段的结构体**不能从函数返回**：`struct T { names: Vec<&str> }`；`fn make() T { ... return T(v) }` → `E-BORROW-ESCAPE` | **GAP**（v1 无生命周期；GAP-01/GL-04b 边界） | 22 章 GAP-01 / GL-04b 备注（主线/Lead）；D1 设计输入 | 是否在 22 章/GL-04b 记一条“含引用字段结构体不可返回”的边界；不改行为 | 已记录；D0–D0.6 内联构造规避 |
| **F2** | `Vec<String>` 非 Copy：`vec_get(v, i)` / `v[i]` → `E-UNSUPPORTED`；只能 `vec_pop`/`vec_remove` 移出 | **GAP**（GAP-03/GL-11c 边界） | 22 章 GAP-03 / GL-11c 备注（主线/Lead）；D1/D2 设计输入 | 是否登记；D1 前是否考虑只读借用/owned 容器 API（需设计决策） | D0 用 `take_line`/pop；D0.6 改用 `Vec<&str>` 快照 |
| **F3** | Vec 内建要求 place 写法：`vec_push(&mut self.lines, x)`/`vec_len(&self.lines)`/`vec_get(&v, i)` → 类型错；须 `vec_push(self.lines, x)` 等 | **设计/人体工学**（GL-04f/GAP-19；非安全错） | GL-04f/GAP-19（主线/Lead）；教程/示例已文档化（`14` §14.5） | 是否在 GL-04f 记录/评估放宽；当前按 place 写法文档化（不阻塞） | 已文档化；D0–D0.6 按 place 写法 |
| **F4** | `string_push_char(s, 65 as char)` → `E-CAST-INVALID`（`i32` 不能 `as char`） | **GAP/设计**（GL-11c/GL-04f） | GL-11c/GL-04f 输入（主线/Lead） | 是否登记为已知限制；低优先（D0 未依赖） | 已记录；无 workaround 需求 |
| **F5** | `print`/`format` 必须含真插值 `@`；`print("@@\n")` → `E-FORMAT-MISUSE` | **文档/格式规范**（GL-05 已文档化；GL-11c 格式化后续） | GL-05 教程/示例（已修）；GL-11c 可选（是否放宽纯字面量可 print） | 是否在 GL-11c 评估放宽；当前按现行规则写（教程/`14` 已修） | 已文档化；不改语言 |
| **F6** | 正面：仅含 `i64`/`bool` 字段的结构体可从函数返回（`selection_at`）；`Vec<i64>` 可作方法返回值；`Vec<&str>` 可 `vec_get`；`&str` 切片/索引/`str_*` 正常；`f[0..n]` 局部切片正常 | **正面证据**（设计参考） | 记录到 GL-06 证据/D1 设计参考（无需 22 章登记） | 无（可选：作为 F1 的边界说明“仅含引用字段结构体”） | 已记录（D0.5） |
| **F7** | 正面：自递归函数（`json_scan` 递归下降）可编译运行；深层嵌套 object/array；`Vec<&str>`/`Vec<i64>` 字段 + 嵌套循环；`&str` 字段可变结构体（`UndoRedo.current`）赋值/入栈；D0.6 四模块一次通过 | **正面证据**（设计参考） | 记录到 GL-06 证据/D1 设计参考；不改核心 | 无 | 已记录（D0.6） |
| **F8** | 开区间切片 `s[i..]` 报 `E-PARSE-EXPR: 这里需要表达式，却看到 ]`；需显式终点 `s[i..n]`（`s[i..3usize]` 通过）。最小复现：`let t: &str = s[i..]`（`i: usize`） | **解析器/人体工学**（GL-04f/GAP-19 候选；非安全/非误报） | GL-04f/GAP-19（主线/Lead）；教程注明显式终点 | 是否支持 `s[i..]`（以及 `s[..j]`/`s[..]` 现状）需 Lead/主线决定；当前按显式终点写（D0.7 工作区通过） | 已记录（D0.7）；D0.7 两模块初次编译遇到，改显式终点后 81/81 |
| — | 借用检查误报：D0–D0.7 4,631 行 **0 例** | 证据 | R-10 量化项 | 无 | 已量化（`gl-06` §5） |

## 2. 逐条最小复现/证据（摘要）

- **F1**：`dogfood/editor-core/src/file_tree.man`/`command.man` 测试内联构造 `FileTree(vec_new(), ...)`/`CommandTable(vec_new(), ...)`；`fn file_tree_new() FileTree` 曾报 `E-BORROW-ESCAPE`。D0.6 的 `UndoRedo`/`Dispatcher` 同样内联构造（`UndoRedo("a", vec_new(), vec_new())`）。
- **F2**：`text_buffer.man` 的 `take_line`/`pop_line` 用 `vec_remove`/`vec_pop`（移出）；`vec_get` 对 `Vec<String>` 报 `E-UNSUPPORTED`。
- **F3**：`vec_push(self.lines, x)` vs `vec_push(&mut self.lines, x)`；D0.6 全部按 place 写法；`14` §14.5 与 `gl-06` §4 记录。
- **F4**：D0 探针（未保留在最终代码）；`E-CAST-INVALID`。
- **F5**：教程 §3.2/§2.3.4/`14` §14.5；`print("@@\n")` → `E-FORMAT-MISUSE`（纯 `@@` 不满足“含插值”）；需 `@@` + 另一个真插值。
- **F6**：`selection.man`（`fn selection_at(line, col) Selection` 返回值）；`file_tree.visible_rows`/`search.find_all` 返回 `Vec<i64>`；`search`/`file_tree` 的 `vec_get(Vec<&str>)`。
- **F7**：`json_scan.man`（`scan_value` 自递归；`json_scan` 5 测试）；`undo_redo.man`（`current: &str` 字段赋值/入栈；`vec_push(self.undo, self.current)`）；D0.6 四模块一次 `lanc test` 通过（61/61）。
- **F8**：`lanc --check` 最小复现（`let t: &str = s[i..]` → `E-PARSE-EXPR: 这里需要表达式，却看到 ]`；`s[i..3usize]` → exit 0）；`search_replace.man`/`outline.man` 中改用 `s[i..(n as usize)]` 后通过；D0.7 其余无新边界；初次 80/81 是测试断言写反（非语言问题）。

## 3. 路由建议（供 Lead 裁决）

1. **F1/F2（GAP 边界）**：建议写入 22 章 GAP-01/03 或 GL-04b/GL-11c 的备注/边界清单（一句话 + 最小复现指针即可），**不改行为**；D1/D4 设计时按“owned `String`/按值结构体 + 只读/owned 容器 API”规划。**不要求本轮修**。
2. **F3（设计/人体工学）**：建议进 GL-04f/GAP-19 候选（是否放宽 Vec 内建接收者到 `&mut`/`&`）；当前已文档化，不阻塞。
3. **F4（GAP）**：建议 GL-11c/GL-04f 低优先登记；当前无需求。
4. **F5（文档/格式）**：已在 GL-05 教程/示例修复；是否放宽“纯字面量可 print”留 GL-11c 决策；不登记 bug。
5. **F6/F7（正面证据）**：无需 22 章/待修；保留在 GL-06 证据与 D1 设计参考；避免把 F1 误读为“所有结构体/容器不可返回”。
6. **F8（D0.7 新，解析/人体工学）**：建议进 GL-04f/GAP-19 候选（是否支持开区间切片 `s[i..]`）；当前工作区/教程按显式终点写；**不改核心**；待 Lead 路由。
7. **不做的**：不修改核心/测试/待修/22 章；不为 F1–F8 写绕过检查的 workaround；不为凑 ≥5k 行继续堆内存模块。

## 4. 请求（交 Lead）与决定记录

- **Lead 决定（2026-12-22 晚）**：**F1–F7 暂不改 22 章**（保留本路由文档；后续由 Lead 决定 F1/F2/F4 是否登记 GAP 备注）；不改核心/待修。F8 为六期新增，**待 Lead 路由**。
- R-10 状态：已分诊（F1–F8）、路由建议已列、F1–F7 暂不登记 22 章、F8 待定；F1–F5/F8 非阻塞；借用误报 0。
- 若 Lead 后续决定登记：F1/F2/F4 → 22 章 GAP-01/03/GL-11c 备注；F3/F8 → GL-04f/GAP-19；F5 → 已文档化/GL-11c 可选；可由 Lead 直接写或授权我写 22 章对应小段（22 章目前不在我写范围）。

## 5. 不宣称 / 边界

- 以上均为 D0–D0.6 实测（宿主纯内存；现有 `lanc` mtime 13:12:11；未跑 cargo/check/QEMU 构建）；**不是** GL-06 完成/≥5k 证据；未改核心。
- QEMU 相关发现/验证另见 `gl-05-qemu-verify-2026-12-22.md`（仅目标机）；与 F1–F7 无关。
