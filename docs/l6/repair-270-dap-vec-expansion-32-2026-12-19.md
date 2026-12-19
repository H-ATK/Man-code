# 待修专项第 270 轮：DAP `Vec`/`&[T]` 展开上限 8 → 32（2026-12-19）

> 修复 AI 待修专项（用户 2026-12-19：只修待修清单/支线；主线交另一 AI；桌面 `Man双AI协作规则.md` + 待修清单顶部“双 AI 简化规则”）。
> 轮次：第 270 轮 = 项目 **128/130**；目标 **28/30**；剩 2 轮（271–272）。
> 待修来源：`Man语言开发\规划清单\Man语言-待修清单.md` §3.2 “`lanc dap` 当前剩余边界 → `Vec` 各层展开仅前 8 个元素子项、payload 多层/嵌套结构体/`Vec` 深路径”。
> **隔离说明**：本轮主线 AI R4/40 WIP 期间（改 `l-frontend`/`l-hir`/`l-mir`/`l-types` 等，工作树一度编译不过）；按协作规则只改 `crates/lanc/src/dap.rs` + `crates/lanc/tests/dap.rs`（+ 证据/待修镜像），不碰主线文件；等其可编译后构建/测试/提交，尽量缩短 WIP 窗口。

## 1. 语义

原限制（第 204 轮起）：`Vec<T>`/`&[T]` 的**展开子项**只列前 8 个元素（`[0]`…`[7]`）；嵌套 `Vec<Vec<T>>` 各层同样前 8；摘要 `elems:` 也是前 8 + `... (N total)`。第 270 轮：

- **展开上限 8 → 32**：`variables` 展开 `Vec<T>`/`&[T]` 时列出 `[0]`..`[min(len,32)-1]`（结构体/String 元素带子 ref 可继续展开；枚举 payload 元素带子 ref；标量/指针元素显示值；`Vec<*const T>`/`Vec<&T>` 标量指针元素按既有规则解引用显示被指值）；
- **超过 32 追加占位子项**：`... (N total)`（`value`/`type` 为空、ref 0）——与第 269 轮固定数组占位同形；`len <= 32` 不追加；
- **嵌套各层同规则**：`Vec<Vec<T>>` 外层展开到 32；每个内层元素（带子 ref）再展开时同样到 32（含 8..31）；`[0]`.. 索引名格式不变；
- **摘要不变**：Locals 摘要 `elems: [前 8 个, ... (N total)]`（`[0, 2, 4, 6, 8, 10, 12, 14, ... (40 total)]`）、嵌套内层摘要同样前 8 + total；`ptr/len/cap` 照旧；
- **下标求值不变**：`v[35]`、`pts[35].y`、`outer[0][9]`、`sl[11]` 等（DAP 路径按 ptr/len 直接读内存；不依赖展开上限）；
- **不做**：展开超过 32 个元素（前 32 + 占位；完整访问用 `evaluate v[i]`）；摘要 elems 仍前 8（摘要≠展开）；`Vec` 元素为切片/闭包等既有未验证类型；payload 多层/嵌套结构体/`Vec` 深路径（后续轮）；`*p.f()`/char 算术等其余项。

## 2. 实现（`crates/lanc/src/dap.rs`，隔离于主线 WIP）
- `aggregate_variables` 的 `Vec<T>`/`&[T]` 块：`let show = (len as usize).min(8)` → `min(32)`；在 `if ptr != 0 { ... }` 之后、`if let (Some(ptr), Some(len), Some(elem_size))` 内追加：`if (len as usize) > show { out.push(...("name", "... ({len} total)"), ("value",""), ("type",""), ("variablesReference",0)) }`；
- 注释/模块文档同步：`Vec` 展开上限 32、超 32 占位、摘要仍前 8、嵌套各层同规则；“明确没做”列表由“只列前 8”改为“展开超过 32（前 32+占位；`evaluate v[i]`）”；
- 无新诊断码/关键字/EBNF 变更；`l-hir`/`l-mir`/`l-codegen`/`l-borrow` 未改；`lanc/doc.rs`、`l-frontend/*` 等主线 WIP 未碰。

## 3. 回归（dap 37→**38**；bin 单测 58 不变；全仓 1365→**1366** 预期，以主线 R4 合并后为准）
- 新端到端 `crates/lanc/tests/dap.rs::dap_expands_vec_beyond_eight`：
  - 程序：`v: Vec<i64>`（40 个：`i*2`）、`pts: Vec<Point>`（40 个 `Point(j, j+1)`）、`outer: Vec<Vec<i64>>`（3 个内层各 12 个 `0..11`）、`arr: [i64; 12] = [5; 12]`、`sl: &[i64]`；`n = v[35] + pts[35].y + sl[11] + vec_len(v) + vec_len(outer)`（=70+36+5+40+3=154）；断点行运行时按源码 `return n` 定位；
  - 求值 11 条：`v.len`/`pts.len`/`outer.len`、`v[35]`=70、`v[39]`=78、`pts[35].y`=36、`pts[39].x`=39、`outer[0][9]`=9、`outer[1][11]`=11、`outer[2][0]`=0、`sl[11]`=5；
  - 摘要：`v` → `elems: [0, 2, 4, 6, 8, 10, 12, 14, ... (40 total)]`；`outer` → `... (12 total)`；Locals 含 `... (40 total)` 与 `... (12 total)`；
  - 展开 `v`：`[0]`/`[7]`/`[8]`/`[31]` 存在、`[32]` 不存在、`... (40 total)` 占位、`[31]` 值 62；
  - 展开 `pts`：`[31]`=`Point { x: 31, y: 32 }`、无 `[32]`、占位；`pts[31]` 子 ref → 展开 `x=31, y=32`；
  - 展开 `outer`：`[0]`..`[2]`；`outer[0]` 子 ref → 内层 `[0]`..`[11]` 全列（含 `[9]`=9）、无 `[12]`、无占位；**嵌套层同样 32 上限**；
  - 展开 `sl`：`[0]`..`[11]` 全列、`[11]`=5；
  - 运行期 `exitCode` 154；
- 既有 DAP 37 测试全过 → **38**；bin 单测 58 不变；`fmt`/`clippy` 见 §4。

## 4. 验证 / 提交 / 协作纪律
- 构建/测试状态受主线 R4 WIP 影响：等到主线可编译后执行 `cargo test -p lanc --test dap`、`--bin lanc`、`cargo fmt --all --check`、`cargo clippy -p lanc --all-targets -- -D warnings`；结果如实写入收口报告；
- **未并发跑全量 `scripts\check.cmd`**（协作规则；主线/Lead 收口）；
- 协作：写待修清单前抢 `ai-write.lock` → 重读最新 → 改 → 原子写 → 释放；只 `git add` 自己文件（`dap.rs`、`tests/dap.rs`、本证据、待修镜像）；不运行 `github-sync.ps1`/`sync-workspace.ps1`；不碰主线 WIP；
- 提交/CI：见收口报告（如实记录；`b345a57` 之后新提交）。

## 5. 仍待修（下一轮起，待修清单 §3.2）
- DAP：CFI/多帧回溯、运行中 `pause`、跨平台/裸机、词法块结束隐藏；payload 多层/嵌套结构体/`Vec` 深路径；`*p.f()` 方法调用、`Vec<*const *const T>` 元素、char 算术/位运算、函数调用；`next` 间接调用识别；切片/闭包元素；payload 字段类型不可表示只显示变体名；
- `lanc test`：`String` 值/聚合/枚举/数组/切片断言（OQ-22 聚合 `==` 禁止，需先定设计）、断言宏/格式化消息模板、参数化、跨文件 fixture/import；
- rpm、CI arm64/Linux 全量、§18.8、UEFI、性能、签名（D48 1.0 不做）；Vec/String/str 小缺口（`vec_iter`/`vec_concat`、`str_split`/`str_replace`、`i as char` 等，待主线 core WIP 提交后再动）；
- 主线 GL-11a §6.2/GL-11b 等继续项；P0 GAP-03/07/25。
- **Gate-L 未过、无发布**。
