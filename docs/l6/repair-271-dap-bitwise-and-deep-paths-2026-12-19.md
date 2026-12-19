# 待修专项第 271 轮：DAP 位运算 + `Vec<*const *const T>` / 嵌套 payload / 深路径验证（2026-12-19）

> 修复 AI 待修专项（用户 2026-12-19：只修待修清单/支线；主线交另一 AI；桌面 `Man双AI协作规则.md` + 待修清单顶部“双 AI 简化规则”）。
> 轮次：第 271 轮 = 项目 **129/130**；目标 **29/30**；剩 1 轮（272）。
> 待修来源：`Man语言开发\规划清单\Man语言-待修清单.md` §3.2 “`lanc dap` 当前剩余边界 → payload 多层/嵌套结构体/`Vec` 深路径；更复杂表达式：…`Vec<*const *const T>` 元素、char 算术/位运算…”。
> **隔离说明**：主线 AI R5/40 WIP 期间（`l-mir/lower.rs`、`const_static.rs`、`const_nested_read.rs`、`docs/l9.5/*`、HANDOFF/05/08 等）；本轮只改 `crates/lanc/src/dap.rs` + `crates/lanc/tests/dap.rs`（+ 证据/待修镜像），不碰主线文件。

## 1. 新增：`evaluate` 位运算（与 Man 语义/优先级一致）

- **运算符**：`&`（BitAnd）、`|`（BitOr）、`^`（BitXor）、`<<`（Shl）、`>>`（Shr）——整数二元运算（观察用 i128 位宽；负数按补码/算术右移）；
- **优先级与 Man parser 完全一致**（`crates/l-frontend/src/parser.rs::binary_op` + `docs/spec/grammar-decisions.json`）：
  `||`(1) < `&&`(2) < 比较与 `|`(3，同优先级左结合) < `&`(4) < `^`(5) < `<<`/`>>`(7) < `+`/`-`(8) < `*`/`/`/`%`(9) < `as` < 一元；DAP parser 新增 `parse_bitand → parse_bitxor → parse_shift`，`|` 并入 `parse_cmp` 同级；tokenizer 双字符先匹配 `<<`/`>>`，单字符加 `& | ^`；
- **行为**：`x & y`、`x | y`、`x ^ y`、`m & 15`、`m & 0x0f`、`neg & 0xff`=255、`neg >> 1`=-1、`1 << 4`=16、`256 >> 4`=16、`1 << 63`=9223372036854775808（u64）、`1 << 4 + 1`=32（`+` 高于 `<<`）、`1 + 2 << 1`=6、`2 * 3 << 1`=12、`1 ^ 2 | 4`=7、`x | y & 3`=14、`x & y | 1`=9、`x & y == 8`=true（`&` 高于 `==`）、`c as i64 & 0xFF`=65；
- **报错**：非整数操作数（float/bool/char 直接位运算）→「`&` 两边必须是整数」；移位量不在 `0..=127` →「移位量必须在 0..=127（观察用 i128 位宽）」；`~`（Man 无位非，非 Man 运算符）→「表达式含不支持的字符：`~`」；语法错误照旧；
- **char 算术**：按 **Man 语义保持拒绝**（Man 本身不允许 char 算术；既有 `'a' + 1` →「两边必须是数字（整数/浮点）」测试保持不变；用 `c as i64 + 1`=98 即可）；`~` 不添加（Man 无该运算符，不发明语义）；
- **不做**：位运算不复制 Man 的精确类型宽度规则（观察用 i128；`1 << 64` 等超 `u64` 结果报“超出 i64/u64 范围”）；浮点位运算；`&`/`|` 用于 bool（Man 用 `&&`/`||`，DAP 保持 `&&`/`||`）。

## 2. 验证并锁定（此前待修列为“未验证/未做”，实测已支持）

- **`Vec<*const *const T>` 元素**（实测已支持，补回归锁定）：
  - `vpp: Vec<*const *const i64>` 类型名 `Vec<i64 * *>`；摘要 `elems: [内层地址, …]`（元素自动解一层：显示 `*vpp[i]` 的值即内层 `*const i64` 地址）；子项 `[0]` 值同为内层地址；
  - 路径逐层：`vpp[0]` → 外层地址（`i64 * *`）、`*vpp[0]` → 内层地址（`i64 *`）、`**vpp[0]` → 7（`i64`）；`vpp.len`=2；
- **payload 多层 / 嵌套结构体 / `Vec` 深路径**（实测已支持，补回归锁定）：
  - 嵌套枚举 payload：`o = Outer::Wrap(Inner::A(9))` → 摘要 `Outer::Wrap(Inner::A(9))`；`o.0`=`Inner::A(9)`/`Inner`；`o.0.0`=9；`o2=Outer::Wrap(Inner::B)`、`o2.0`=`Inner::B`、`o2.0.0` → 明确报「类型 `Inner` 没有字段 `0`」（unit 无 payload）；子 ref 链 `o`→`0`(Inner::A)→`0`=9、`o2`→`0`(Inner::B, 无子 ref)；
  - 嵌套结构体：`h.msg.0`=5、`h.msg`=`Inner::A(5)`、`h.p.x`=3、`h.p.y`=4；子 ref `h`→`p`→x,y、`h`→`msg`→0=5；
  - `Vec` 深路径：`vp[1].x`=30、`vp[0].y`=20；`vv: Vec<Vec<Point>>`：`vv[0]`=`Vec<Point> { … elems: [Point { x: 50, y: 60 }] }`、`vv[0][0]`=`Point { x: 50, y: 60 }`、`vv[0][0].y`=60；子 ref 链 `vv`→`[0]`(Vec<Point>)→`[0]`(Point)→x=50,y=60；
  - 结论：待修条目中 “payload 多层/嵌套结构体/`Vec` 深路径”“`Vec<*const *const T>` 元素” **并非缺失**——补 E2E 回归后从待修“仍没做”中移出（保留 CFI/多帧、pause、`*p.f()`/函数调用、切片/闭包元素、payload 类型不可表示等真实剩余项）。

## 3. 实现（`crates/lanc/src/dap.rs`，隔离于主线 WIP）
- tokenizer：双字符 `<<`/`>>`、单字符 `& | ^`；parser：`parse_bitand`/`parse_bitxor`/`parse_shift`，`parse_cmp` 合并 `|`；
- `eval_ast`：新增 `"&" | "|" | "^" | "<<" | ">>"` 臂（整数检查、`checked_shl/checked_shr`、移位量 0..=127、错误消息）；
- 文档：`EvalExpr` 注释加位运算；`parse_cmp`/新函数注释说明优先级；
- 无新诊断码/关键字/EBNF 变更；`l-hir`/`l-mir`/`l-codegen`/`l-borrow` 未改。

## 4. 回归（dap 38→**40**；bin 单测 58→**59**；全仓 1369→**1372** 预期，以主线 R5 合并后为准）
- 单元 `dap.rs::tests::evaluates_bitwise_operators`：约 30 断言（基本位运算/移位/负值/`u64` 范围/优先级 8 组/错误 10 组）；
- 端到端 `crates/lanc/tests/dap.rs::dap_evaluates_bitwise_operators`：真实 `-g` + 断点；18 成功用例（`x & y`…`c as i64 & 0xFF`、`x & y == 8 && 1 << 4 == 16`）+ 8 错误（含 `'a' + 1` 仍按 Man 拒绝）+ 运行期 `exitCode` 269（8+6+255）；
- 端到端 `crates/lanc/tests/dap.rs::dap_nested_payload_and_pointer_vecs`：`vpp`/`o`/`o2`/`h`/`vp`/`vv` 六类对象；13 深路径/摘要求值 + 指针链 `vpp[0]`/`*vpp[0]`/`**vpp[0]` + 嵌套 payload 摘要 + `o2.0.0` 报错 + 7 组子 ref 展开（o→0→0；o2→0；h→p→x,y；h→msg→0；vpp→[0]；vv→[0]→[0]→x,y）+ 运行期 `exitCode` 43（7+30+3+1+2）；
- 既有 DAP 38 测试全过 → **40**；bin 单测 58 → **59**；`cargo test -p lanc --test dap` 40/40（9.47s）；`--bin lanc` 59/59；`fmt --check` 0；`cargo clippy -p lanc --all-targets -- -D warnings` 0。

## 5. 验证 / 提交 / 协作纪律
- 未并发跑全量 `scripts\check.cmd`（协作规则；主线/Lead 收口；本轮只影响 DAP 求值/展开，CI 全量覆盖）；
- 协作：写待修清单前抢 `ai-write.lock` → 重读最新 → 改 → 原子写 → 释放；只 `git add` 自己文件（`dap.rs`、`tests/dap.rs`、本证据、待修镜像）；不运行 `github-sync.ps1`/`sync-workspace.ps1`；不碰主线 WIP；
- 提交/CI：见收口报告（如实记录；`f82045f` 之后新提交）。

## 6. 仍待修（最后一轮 272 参考，待修清单 §3.2）
- DAP 真实剩余：CFI/多帧回溯、运行中 `pause`、跨平台/裸机、词法块结束隐藏；`*p.f()` 方法调用、函数调用（观察用求值；不执行任意调用）；`next` 间接调用识别（REX/复杂寻址可能退化成 `stepIn`）；`Vec` 元素类型为切片/闭包等未验证；payload 字段类型不可表示只显示变体名；
- `lanc test`：`String` 值/聚合/枚举/数组/切片断言（OQ-22 聚合 `==` 禁止，需先定设计）、断言宏/格式化消息模板、参数化、跨文件 fixture/import；
- rpm、CI arm64/Linux 全量、§18.8、UEFI、性能、签名（D48 1.0 不做）；Vec/String/str 小缺口（`vec_iter`/`vec_concat`、`str_split`/`str_replace`、`i as char` 等，待主线 core WIP 提交后再动）；
- 主线 GL-11a §6.2/GL-11b 等继续项；P0 GAP-03/07/25。
- **Gate-L 未过、无发布**。
