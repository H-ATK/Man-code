# dogfood/editor-core — GL-06 D0（纯内存核心）

> 状态：🟡 **D0 + D0.5 + D0.6 已落地并可测**（2026-12-22；并行 AI-1 `docs-delivery`；D0.6 五期 18:0x 实测）；**不是 ≥5k 行 dogfood，不是 GL-06 完成**。
> 计划/依赖：`docs/l7/dogfood-plan.md`；证据：`docs/l9.5/gl-06-dogfood-d0-2026-12-22.md` / `.json`；总览 `dogfood/README.md`。
> 纪律：只做语言/工具链验证，**不是编辑器产品**；不依赖 GL-08 文件/进程/线程/时间；不写 Rust/TS/Python 运行时替代。

## 当前模块（D0；全部 pure in-memory）

| 文件 | 内容 | 依赖 | 测试（`#[test]`） |
|---|---|---|---:|
| `src/text_buffer.man` | 行缓冲：追加/插入/移出/pop/删除入撤销栈/撤销/清空 | `Vec<String>` + `String` 内建 | 5 |
| `src/highlight.man` | 词法级高亮：27 关键字/行注释/字符串（含 `\"` 转义、串内 `//`）/数字/属性 → 每字节 kind | `&str` 字节切片 + `str_*` + `Vec<i64>` | 6 |
| `src/file_tree.man` | 文件树模型：根/子节点、depth/parent、child_count、leaf、open/toggle/close_all；**D0.5** 加 `expand_all`/`visible_rows`/`visible_count`（根可见；子需全部祖先展开） | `Vec<&str>` + `Vec<i64>` | 6 |
| `src/command.man` | 命令表/快捷键模型：注册、find(first-wins)、has、has_binding | `Vec<&str>` + `Vec<i64>` | 3 |
| `src/lsp_msg.man` | LSP 帧模型：`Content-Length` 帧构造、头部结束/声明长度/正文长度/自洽校验；**D0.5** 加 `frame_typed`/`header_has`/`content_type_is_json`/`body_eq`（**不接 stdio、不解析 JSON**） | `String`/`format`/`str_*` | 7 |
| `src/selection.man`（D0.5 新） | 选区/光标模型：anchor+cursor `(line,col)`；active/空、方向无关 start/end、`line_span`、`contains`（终点开）、`extend_to`/`collapse_to_cursor`/`clear`；纯 i64/bool 结构体可返回值 | 纯 `i64`/`bool` | 5 |
| `src/search.man`（D0.5 新） | 行集合 `Vec<&str>` 字面量搜索：`find_next`/`find_prev`（越界夹取）/`count_matches`/`find_all`/`find_col`/`line_len`/`line_eq`；空 needle 非法 | `Vec<&str>` + `str_find`/`str_contains` | 5 |
| `src/command_history.man`（D0.5 新） | 命令历史：record（连续重复去重；limit 淘汰最旧；非连续重复保留）、prev/next（到端停）、reset/clear、`prefix_count`/`first_prefix`（区分大小写） | `Vec<&str>` + `Vec<i64>` + `str_starts_with` | 5 |
| `src/undo_redo.man`（D0.6 新） | 多级 undo/redo 快照：`UndoRedo { current: &str, undo: Vec<&str>, redo: Vec<&str> }`；set（相同文本 no-op；旧值入 undo、清 redo 新分支）、undo/redo（一步 bool；到端 false）、depth、reset | `Vec<&str>` + `&str` | 5 |
| `src/range_edit.man`（D0.6 新） | 整行范围编辑：`LineList { lines: Vec<&str> }`；insert_at（夹取返回位置）、replace_at、delete_range（夹取返回移除数）、truncate、clear | `Vec<&str>` | 5 |
| `src/json_scan.man`（D0.6 新） | JSON 子集校验/扫描（递归下降）：object/array/string（转义/`\uXXXX`）/number（严格前导 0/小数/指数）/true/false/null；`valid_json` + `root_kind`（不建 DOM/不分配） | `&str` 切片 + 递归 | 5 |
| `src/dispatch.man`（D0.6 新） | LSP/消息分派表：register、find（first-wins）、kind_of（request/notification）、is_notification、prefix_count、handler_at/method_eq、clear | `Vec<&str>` + `Vec<i64>` | 4 |

合计：**12 模块，61 个 `#[test]`**；行数/测试/耗时以 `verify.ps1` 输出与 `gl-06-dogfood-d0-2026-12-22.json` 为准（D0.6 当次 **3,464 行**，其中测试段 1,757 行，代码+注释约 1,484 行，空行 223；`lanc test` **61 passed / 0 failed**，耗时 28.42s；D0.5 8 模块/42 测试/2,287 行；D0 首期 5 模块/23 测试/1,114 行，见 git 历史）。

## 验证

```powershell
# 只跑 D0 测试（需已构建 lanc；不跑 cargo/QEMU）
powershell -NoProfile -ExecutionPolicy Bypass -File dogfood\editor-core\verify.ps1 -JsonOut docs\l9.5\gl-06-dogfood-d0-2026-12-22.json

# 等价直接命令
lanc test dogfood\editor-core\src
# 单模块
lanc test dogfood\editor-core\src\text_buffer.man
```

`verify.ps1` 用现有 `target/debug/lanc`（或 `-Lanc`）跑 `lanc test` 目录发现，解析 `test result: ...`，统计各模块行数/测试数并写 JSON；**不跑 cargo/QEMU/文件 I/O**。

## D0 边界（如实）

- **没有**文件 I/O（打开/保存/目录扫描）→ 需 GL-08 G8-1；**没有**进程/stdio/LSP 客户端 → 需 GL-08 G8-2/3；**没有** DAP/fmt/pkg 闭环（D0/D0.5 范围）。
- **没有**字符级编辑/搜索替换/语法树/真实渲染/鼠标拖拽；高亮只做单行词法级、按字节 kind；**没有**跨行高亮/块注释/Unicode 列宽；JSON 只做语法校验+根类型（无 DOM/重复键/深度上限/错误定位）；分派表不调 handler；undo 不做差量/合并/事务。
- **没有**持久化/重命名/移动子树/文件监听；`Vec<String>` 读一行需移出（见下）。
- 总量 **3,464 行**（12 模块/61 测试），**仍远未达 ≥5k 行**；不得把 D0/D0.5/D0.6 当作 GL-06 完成。

## D0 实测发现（已写入 evidence / requests R-10）

1. **含 `&str` 字段的结构体不能从函数返回**（`fn file_tree_new() FileTree` → `E-BORROW-ESCAPE`，v1 无生命周期）→ 测试内联构造 `FileTree(vec_new(), ...)`；D1 若要返回/持久化需 owned `String` 或等生命周期/GL-04b。
2. **`Vec<String>` 非 Copy 元素不可读**（`vec_get`/下标 → `E-UNSUPPORTED`；只能 `vec_pop`/`vec_remove` 移出）→ `TextBuffer` 的读取用 `take_line`/`pop_line`（移出返回）；D1 若要“读一行不销毁”，需 API/语言侧支持或改容器设计。
3. **Vec 内建要 place 写法**：`vec_push(self.lines, x)`、`vec_len(self.lines)`、`vec_get(v, i)`；`&mut self.lines`/`&self.lines` 会被拒（类型错误，不是安全错）→ 人体工学候选（GL-04f/GAP-19）。
4. `string_push_char(s, 65 as char)` → `E-CAST-INVALID`（`i32` 不能 `as char`）；D0 未用到。
5. `print`/`format` 必须含真插值 `@`；`@@` 单独不满足（`print("@@\n")` → `E-FORMAT-MISUSE`）；教程已按此修正。
6. 借用检查误报：**0 例**（D0 + D0.5 共 2,287 行未发现误报；上述为 v1 边界/人体工学限制）。
7. **D0.5 正面证据**：仅含 `i64`/`bool` 字段的结构体可从函数返回（`selection_at`）；`Vec<i64>` 可作方法返回值（`visible_rows`/`find_all`）；`Vec<&str>` 可 `vec_get`；`&str` 切片/索引 + `str_find`/`str_contains`/`str_starts_with` 正常；`f[0..n]` 局部切片正常。**F1 是“含引用字段的结构体”边界，不是所有结构体/容器**。D0.5 三个新模块 + 两处扩展**一次编译/测试通过**（42/42），未绕过检查。
8. **D0.6 正面证据**：自递归函数（`json_scan` 的 `scan_value` 递归下降）可编译运行；深层嵌套 object/array 正常；`Vec<&str>`/`Vec<i64>` 字段 + 嵌套循环解析正常；`&str` 字段可变结构体（`UndoRedo.current`）赋值/入栈正常；D0.6 四模块（undo_redo/range_edit/json_scan/dispatch）**一次编译/测试通过**（61/61）。未新增语言边界；JSON 无深度上限/错误定位。

## 下一步（不是本轮）

- **D0.6 已做（2026-12-22 五期）**：多级 undo/redo、整行范围编辑、JSON 子集校验、LSP 消息分派表；测试 42→61、行数 2,287→3,464。**仍 <5k**。
- **D0.7（可选，低优先；不为凑行数堆模块）**：跨行高亮、搜索替换、JSON 错误定位/深度上限、命令面板过滤；需 GL-08 的 D1/D4 仍优先。
- **D1（阻塞）**：文件打开/保存 → 需 GL-08 G8-1；**D4**：LSP 客户端 → 需 GL-08 G8-2/3；**≥5k 行 + Win/Linux 闭环** → D1–D4 之后；不伪造。F1–F7 路由见 `docs/l9.5/gl-06-d0-findings-routing-2026-12-22.md`。
