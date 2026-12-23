# GL-06 D0–D0.8 发现 F1–F8 + GL-05 文档发现 F9/F10 路由与证据（供 Lead 转 22 章/待修/GL）— 2026-12-22

> 角色：并行 AI-1 `docs-delivery`（task-10/11/13 / R-10）｜**只做分诊/路由建议，不改核心/测试/22 章/待修**（均非本线写范围）。
> 证据：`docs/l9.5/gl-06-dogfood-d0-2026-12-22.md` §4（F1–F8）；`dogfood/editor-core/src/*.man`（18 模块/91 测试/5,355 行）；`docs/l9.5/gl-05-fragments-2026-12-22.md`（F9/F10 文档发现）；`docs/l9.5/parallel-docs-requests-2026-12-22.md` §R-10。
> **Lead 决定（IR-17 + F10 补充，2026-12-22 19:0x）**：**F1/F2/F4/F8/F10 登记 GAP-33**（`设计文档/22-规范缺口与冻结条件.md` L74；Lead 已改 22：`2adf8722` + F10 `4ae932a4`；已知语言边界、**非 Gate-L 阻塞**、D1/GL-04f 设计输入、**不改行为**）；**F3 → GL-04f**；**F5 → 已文档化**（GL-05/GL-11c）；**F6/F7 正面**；**F8/F10 含在 GAP-33**（F8→GL-04f/GAP-19；F10→GL-04f）；**F9 教程已修**（GAP-33 注“F9 教程已修”；不改核心/行为）。**不改 22/核心**（22 由 Lead 登记；本线只更新路由/请求引用）。
> 状态：F1–F5/F8/F10 为边界/限制（不是 bug）；F6/F7 为正面证据（无需修）；**F9 为文档问题（教程已修）**；借用检查误报 **0**（5,355 行）。

## 1. 总表（分类 / 路由建议 / 请求动作）

| ID | 现象（最小复现） | 分类 | 建议路由（owner） | 请求动作 | 现状 |
|---|---|---|---|---|---|
| **F1** | 含 `&str` 字段的结构体**不能从函数返回**：`struct T { names: Vec<&str> }`；`fn make() T { ... return T(v) }` → `E-BORROW-ESCAPE` | **GAP**（v1 无生命周期；GAP-01/GL-04b 边界） | **已登记 GAP-33**（22 L74；非 Gate-L 阻塞；D1/GL-04b 设计输入）；**不改行为** | 无需再决定登记；D1/GL-04b 设计时按 owned `String`/生命周期规划 | **已登记 GAP-33**（IR-17）；D0–D0.8 内联构造规避 |
| **F2** | `Vec<String>` 非 Copy：`vec_get(v, i)` / `v[i]` → `E-UNSUPPORTED`；只能 `vec_pop`/`vec_remove` 移出 | **GAP**（GAP-03/GL-11c 边界） | **已登记 GAP-33**（22 L74；非 Gate-L 阻塞；D1/GL-11c 设计输入）；**不改行为** | 无需再决定登记；D1 前评估只读借用/owned 容器 API（GAP-03/GL-11c） | **已登记 GAP-33**（IR-17）；D0 用 `take_line`/pop、D0.6 用 `Vec<&str>` 快照 |
| **F3** | Vec 内建要求 place 写法：`vec_push(&mut self.lines, x)`/`vec_len(&self.lines)`/`vec_get(&v, i)` → 类型错；须 `vec_push(self.lines, x)` 等 | **设计/人体工学**（GL-04f/GAP-19；非安全错） | **→ GL-04f**（IR-17；非阻塞）；教程/示例已文档化（`14` §14.5） | 是否在 GL-04f 评估放宽；当前按 place 写法文档化 | 已文档化；D0–D0.8 按 place 写法；IR-17 归 GL-04f |
| **F4** | `string_push_char(s, 65 as char)` → `E-CAST-INVALID`（`i32` 不能 `as char`） | **GAP/设计**（GL-11c/GL-04f） | **已登记 GAP-33**（22 L74；非 Gate-L 阻塞；→GL-04f）；**不改行为** | 无需再决定登记；低优先（D0 未依赖） | **已登记 GAP-33**（IR-17）；无 workaround 需求 |
| **F5** | `print`/`format` 必须含真插值 `@`；`print("@@\n")` → `E-FORMAT-MISUSE` | **文档/格式规范**（GL-05 已文档化；GL-11c 格式化后续） | **→ 已文档化**（IR-17；GL-05/GL-11c）；教程/示例已修 | 是否放宽纯字面量可 print 留 GL-11c；当前按现行规则写 | 已文档化；不改语言；IR-17 已文档化 |
| **F6** | 正面：仅含 `i64`/`bool` 字段的结构体可从函数返回（`selection_at`）；`Vec<i64>` 可作方法返回值；`Vec<&str>` 可 `vec_get`；`&str` 切片/索引/`str_*` 正常；`f[0..n]` 局部切片正常 | **正面证据**（设计参考） | 记录到 GL-06 证据/D1 设计参考（无需 22 章登记） | 无（可选：作为 F1 的边界说明“仅含引用字段结构体”） | 已记录（D0.5） |
| **F7** | 正面：自递归函数（`json_scan` 递归下降）可编译运行；深层嵌套 object/array；`Vec<&str>`/`Vec<i64>` 字段 + 嵌套循环；`&str` 字段可变结构体（`UndoRedo.current`）赋值/入栈；D0.6 四模块一次通过 | **正面证据**（设计参考） | 记录到 GL-06 证据/D1 设计参考；不改核心 | 无 | 已记录（D0.6） |
| **F8** | 开区间切片 `s[i..]` 报 `E-PARSE-EXPR: 这里需要表达式，却看到 ]`；需显式终点 `s[i..n]`（`s[i..3usize]` 通过）。最小复现：`let t: &str = s[i..]`（`i: usize`） | **解析器/人体工学**（GL-04f/GAP-19 候选；非安全/非误报） | **已登记 GAP-33**（22 L74；→GL-04f/GAP-19；非 Gate-L 阻塞）；**不改行为**；教程/工作区按显式终点 | 无需再决定登记；是否支持 `s[i..]` 留 GL-04f/GAP-19 设计 | **已登记 GAP-33**（IR-17）；D0.7 两模块改显式终点后通过；最小复现保留 |
| **F9**（七期，GL-05 片段） | 教程 §6.5 `Result<i64,i64>` 示例 `Result::Err(1)`：未后缀整数默认 i32 → `E-TYPE-MISMATCH`（payload 需 i64） | **文档/易用性**（GL-11c/GL-04f 输入：未后缀字面量默认 i32 的推断体验） | **教程已修**（`1i64` + 说明）；GAP-33 注“F9 教程已修”；不改核心/行为 | 是否在 GL-11c 评估更友好推断/提示（Lead 未单列，留后续） | **已修教程**（#42 `--check` 通过）；GAP-33 已注 |
| **F10**（七期，GL-05 片段） | 教程 §10.1 旧文“当前 `mod` 只支持 inline”，实际 **`mod` 整体未实现**（07 章 §3.2/OQ-25；`lanc --check` 报 `E-PARSE-ITEM`） | **GAP**（语言边界；07 已记未实现；D2 目标 inline only） | **已登记 GAP-33**（22 L74；→GL-04f；非 Gate-L 阻塞）；**不改行为**；教程已标 ⬜/改说明 | 保持教程与 07/OQ-25/实现一致；`mod` 实现由主线按 07/D2 推进后重跑片段检查 | **已修教程**（#57 转 planned；33 片段）；**GAP-33 已登记**（Lead `4ae932a4`） |
| — | 借用检查误报：D0–D0.8 5,355 行 **0 例** | 证据 | R-10 量化项 | 无 | 已量化（`gl-06` §5）；**D0.8 无新语言边界** |

## 2. 逐条最小复现/证据（摘要）

- **F1**：`dogfood/editor-core/src/file_tree.man`/`command.man` 测试内联构造 `FileTree(vec_new(), ...)`/`CommandTable(vec_new(), ...)`；`fn file_tree_new() FileTree` 曾报 `E-BORROW-ESCAPE`。D0.6 的 `UndoRedo`/`Dispatcher` 同样内联构造（`UndoRedo("a", vec_new(), vec_new())`）。
- **F2**：`text_buffer.man` 的 `take_line`/`pop_line` 用 `vec_remove`/`vec_pop`（移出）；`vec_get` 对 `Vec<String>` 报 `E-UNSUPPORTED`。
- **F3**：`vec_push(self.lines, x)` vs `vec_push(&mut self.lines, x)`；D0.6 全部按 place 写法；`14` §14.5 与 `gl-06` §4 记录。
- **F4**：D0 探针（未保留在最终代码）；`E-CAST-INVALID`。
- **F5**：教程 §3.2/§2.3.4/`14` §14.5；`print("@@\n")` → `E-FORMAT-MISUSE`（纯 `@@` 不满足“含插值”）；需 `@@` + 另一个真插值。
- **F6**：`selection.man`（`fn selection_at(line, col) Selection` 返回值）；`file_tree.visible_rows`/`search.find_all` 返回 `Vec<i64>`；`search`/`file_tree` 的 `vec_get(Vec<&str>)`。
- **F7**：`json_scan.man`（`scan_value` 自递归；`json_scan` 5 测试）；`undo_redo.man`（`current: &str` 字段赋值/入栈；`vec_push(self.undo, self.current)`）；D0.6 四模块一次 `lanc test` 通过（61/61）。
- **F8**：`lanc --check` 最小复现（`let t: &str = s[i..]` → `E-PARSE-EXPR: 这里需要表达式，却看到 ]`；`s[i..3usize]` → exit 0）；`search_replace.man`/`outline.man` 中改用 `s[i..(n as usize)]` 后通过；D0.7 其余无新边界；初次 80/81 是测试断言写反（非语言问题）。
- **F9**：教程 §6.5 `Result<i64,i64>` + `Result::Err(1)` → 模板补全后 `--check` 报 `E-TYPE-MISMATCH`（payload 需 i64，却得到 i32）；改 `Result::Err(1i64)` 后通过（`gl-05-fragments-check` #42）。
- **F10**：教程 §10.1 `mod math { ... }` → `E-PARSE-ITEM`（需要 fn/use/const，却看到 `mod`）；07 章 §3.2/OQ-25 明确 `mod` 整体未实现；教程已标 ⬜/改说明（#57 转 planned）；无核心改动。

## 3. 路由结果（Lead IR-17 已裁决；2026-12-22 19:0x）

1. **F1/F2/F4/F8/F10 → GAP-33（已登记）**：`设计文档/22-规范缺口与冻结条件.md` L74；**已知语言边界、非 Gate-L 阻塞、D1/GL-04f 设计输入、不改行为**；F1→GAP-01/GL-04b、F2→GAP-03/GL-11c、F4→GL-04f、F8→GL-04f/GAP-19、**F10→GL-04f（`mod` 整体未实现，07 §3.2/OQ-25）**。本线不再请求登记；D1/GL-04b 按 owned `String`/生命周期/只读或 owned 容器 API 规划。
2. **F3（设计/人体工学）→ GL-04f**：Vec 内建 place 写法已在教程/示例文档化；是否放宽接收者留 GL-04f；不阻塞。
3. **F5（文档/格式）→ 已文档化**：GL-05 教程/示例已修；放宽纯字面量留 GL-11c；不登记 bug。
4. **F6/F7（正面证据）**：保留在 GL-06 证据与 D1 设计参考；避免把 F1 误读为“所有结构体/容器不可返回”。
5. **F9/F10（七期，GL-05 文档/边界发现）**：**F9 已修教程**（`Result::Err(1i64)`；GAP-33 注“F9 教程已修”）；**F10 已登记 GAP-33**（Lead `4ae932a4`；22 L74；→GL-04f；`mod` 整体未实现）；教程 `mod` 块已标 ⬜/改说明，与 07 §3.2/OQ-25 一致；不改核心/07。
6. **不做的**：不修改核心/测试/待修/22 章；不为 F1–F8 写绕过检查的 workaround；不为凑行数继续加模块（D0.8 后行数 5,355 已过 5k 但 GL-06 未完成，**不再加**）。

## 4. 决定记录与请求（交 Lead）

- **IR-17（2026-12-22 19:0x，Lead）**：**F1/F2/F4/F8/F10 → GAP-33**（22 L74 已登记；非 Gate-L 阻塞；不改行为）；**F3 → GL-04f**；**F5 → 已文档化**；**F6/F7 正面**；F8/F10 含在 GAP-33；F9 教程已修；**22 由 Lead 登记，本线不改 22/核心**。
- **F10 补充（Lead `4ae932a4`，2026-12-22 19:0x）**：`mod` 整体未实现纳入 GAP-33（22 L74；→GL-04f；07 §3.2/OQ-25；E-PARSE-ITEM）；教程 `mod` 块标 ⬜/改说明（与 07 一致）；本线更新路由/请求引用，不改 22/核心。
- **旧记录（已被 IR-17 覆盖）**：六期时 F1–F7 暂不改 22 章、F8 待路由；七期 18:5x F9/F10 已修教程。
- R-10 状态：**已裁决**（F1–F10：F1/F2/F4/F8→GAP-33；F3→GL-04f；F5 文档化；F6/F7 正面；F9/F10 已修教程）；F1–F5/F8 非阻塞；借用误报 0；**本线已更新路由/请求引用，未改 22/核心/待修**。
- 请求：① Lead/independent 对 IR-17/GAP-33 引用与七期证据复评（IR-13 增量、片段逐例、F9/F10）；② 主线在 B4-R6/后续落 QEMU CI Stage 1（Stage 1 观察→Stage 2 blocking）；③ 如需把 F9/F10 或 GAP-33 细节写入 22/待修，请 Lead 直接改或授权（22 不在本线写范围）。
- **九期更新（2026-12-23 17:35 后恢复）**：② 已收敛——**QEMU CI Stage 2 blocking 已由主线 B5-R1 落地**（`check.ps1` L67-68/`ci.yml` L210-227；B5 门 QEMU 8/8）；① 中 IR-13 已由 independent P8 终审/P10 定稿 **CLOSED_BY_REVIEW**（HTML 307,605/`c32f8156…` 未变）；**D112/D113 为 Pure 1.0 设计稿（未实现），不属 GL-06**；GL-06 仍未完成（D1–D4 等 GL-08）；本轮未跑 cargo/check/QEMU/构建；请求 ③ 不变。

## 5. 不宣称 / 边界

- 以上均为 D0–D0.6 实测（宿主纯内存；现有 `lanc` mtime 13:12:11；未跑 cargo/check/QEMU 构建）；**不是** GL-06 完成/≥5k 证据；未改核心。
- QEMU 相关发现/验证另见 `gl-05-qemu-verify-2026-12-22.md`（仅目标机）；与 F1–F7 无关。
