# 待修专项第 296 轮：`lanc test` 断言 A1（`String` 值内容断言，294 设计门/用户+Lead 批准）（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 296 轮 = 项目 **154/160**（续期窗口 24/30）。
> 来源：待修 §3.2 `lanc test` 剩余项（设计门）——**294 设计稿 `docs/l7/lanc-test-assertions-oq22-design.md` 已获用户/Lead 批准 A1+A2（`4a9018e`）**；本轮实现 **A1**（`String` 值断言）；A2（标量元素数组/切片/`Vec` 逐元素断言）留待下一 core 窗口。
> 范围：`crates/l-hir/src/check.rs`（A1 唯一生产代码改动）、`crates/lanc/tests/test_cmd.rs`（+1 测试）、`crates/lanc/tests/checks.rs`（240 轮断言测试适配）、本证据、待修清单；不改 MIR/codegen/诊断码/`==` 运算符。

## 1. 交付：A1 `assert_eq`/`assert_ne` 支持 `String` 值

**设计（按批准的 A1；不重开 OQ-22）**
- `assert_eq(s1, s2)` / `assert_ne(s1, s2)`（`s1/s2: String` 值；第 3 参消息同现状）按**内容**比较，失败消息引号打印两侧：
  `assert_eq 失败: greet; left = "hi", right = "yo"` / `assert_ne 失败: left = "hi", right = "hi"`。
- **实现（仅 `check.rs`，复用既有 `&str` 断言路径，零 MIR/codegen 改动）**：新增
  `coerce_string_value_arg_to_str_ref(arg, string_ty, str_ref)`——把 `String` 值实参改写成
  `StrFromString(Unary{Ref(arg)})`（`&String` → `&str` 视图），两侧都改写成功后 `t = &str`，
  后续沿用 240 轮的 `StrEq` 比较与 `FormatPart::Str` 引号消息。
  - **不 move**：`&s` 是借用（临时引用按语句释放）；断言后 `String` 仍可使用/移动/再断言（下测实测）。
  - **临时值**：`assert_eq(string_from("hi"), string_from("hi"))` 走 `lower_place` 回退物化临时 + 取引用，实测可用。
  - **混用仍拒绝**：`String` 与 `&String`/`&str` 两侧类型不同 → 既有 `E-TYPE-MISMATCH`（“`assert_eq`/`assert_ne` 两侧”）；`String` 与 `String` 才走 A1。
  - **OQ-22 不变**：未改 `Binary`/`==` 判定；聚合/枚举/数组/切片/`Vec` 仍 `E-UNSUPPORTED`（A2 待做）；无新内建名（BI 仍 28/29…不变）、无新诊断码（仍 100）。
- **文案更新**：arity 提示改为“同类型标量/`&str`/`String`”；`E-UNSUPPORTED` 文案/help 列出 `&String`/`String` 值，并说明不混用、聚合/数组/切片/`Vec` 用 helper/循环（A2 未落地前）。

## 2. 测试

- **`crates/lanc/tests/test_cmd.rs` 新增 `lanc_test_assert_string_values_content_and_messages`（`test_cmd` 20→21）**：
  - 通过：`assert_eq(a,b)`、带消息、`assert_ne(a,c)`、带消息、临时值 `assert_eq(string_from("hi"), string_from("hi"))`；
  - 不 move：`assert_eq` 后 `string_len(a)`、`let d = a`（移动）、`assert_eq(d,b)`、`assert(string_eq(d,b))`、`assert_eq(m,e)` 后 `string_push_str(m,"!")` 再 `assert_ne(m,e)`；
  - 失败消息：`assert_eq 失败: greet; left = "hi", right = "yo"`、`assert_ne 失败: left = "hi", right = "hi"`；通过断言不打印消息；
  - 混用拒绝（3 个独立文件）：`assert_eq(a, &b)`、`assert_eq(a, "hi")`、`assert_ne(a, &b)` → 编译失败 `E-TYPE-MISMATCH`。
- **`crates/lanc/tests/checks.rs` 适配（`44925c3` / 296b）**：240 轮测试 `assert_eq_assert_ne_support_str_refs` 中“`String` 值仍拒绝”改为——String 值 `assert_eq`/`assert_ne` 按内容通过（`--run` exit 0）+ `assert_eq(x, &y)` 混用仍 `E-TYPE-MISMATCH`；注释更新。聚合负例（struct P）仍 `E-UNSUPPORTED`（既有测试 12775-12784、12911-12920 不变）。
- 验证：`cargo test -p lanc --test test_cmd` → **21 passed**（12.31s）；`cargo test -p lanc --test checks` → **363 passed; 0 failed; 1 ignored**（163.34s）；`cargo test -p l-hir`（0 tests）；`cargo clippy -p l-hir -p lanc --tests -- -D warnings` 0；`cargo fmt --all --check` 0。
- 快照：`C:\tmp\man-origin-296` = `git archive HEAD`@`94c35a6`（R30 收口；含 R27–R30 代码）+ 本轮 3 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`；避开 R31 WIP（`l-codegen-llvm/emit.rs`、`l-mir/lower.rs`、`l-types/lib.rs`、`enum_drop.rs`）。

## 3. 落盘与协作

- A1 **仅改 `l-hir/src/check.rs`**（+ 测试）——R31 WIP 当时在 `l-codegen-llvm/emit.rs`/`l-mir/lower.rs`/`l-types/lib.rs`，**无重叠**；先落 `b99b585`（A1），随后 `44925c3`（296b 适配 checks 测试）；提交前 `git status` 核对目标文件 clean、只 `git add` 自己的文件；R31 WIP 未触碰。
- **预期**：`b99b585` 的 CI 会因旧 240 测试（仍断言 String 值拒绝）失败；`44925c3`（296b）修复后 CI 应绿（见待修“最近更新 33”回填）。
- 计数：R30 门 **1458**；本轮 +1 测试（test_cmd 20→21）→ **1459 预期**（R31 门）；`checks` 363（计数不变，1 例适配）、`dap` 62、`test_cmd` **21**、bin 62。

## 4. 边界（诚实）

- **A2 尚未落地**：`[T;N]`/`&[T]`/`Vec<T>`（标量元素）断言仍 `E-UNSUPPORTED`；聚合/枚举仍 `E-UNSUPPORTED`（v1 文档化 helper：字段逐一/`match`/循环——294 设计稿 §1/§5 有实测写法）。A2 需改 `l-hir/check.rs` + `l-mir/lower.rs` + 可能 `l-mir/mir.rs`/`print.rs`/`l-codegen-llvm/emit.rs`（新比较/消息路径），排下一 core 窗口（避开 R31/R32 WIP）。
- `String` 值断言只读/借用覆盖断言语句；与 `&String`/`&str` 不混用；`&mut String` 既有路径不变（`&mut String`→`&str` 只读比较）；freestanding 目标仍不打印失败消息（既有行为，仍 panic）。
- 未新增断言宏/消息模板/参数化/跨文件 fixture（v1 非目标，294 裁决）。

## 5. CI / 发布

- **`b99b585`（A1 本体）**：CI `50487974761` **failure**（windows `Tests` 失败——旧 240 轮 `checks` 测试仍断言 `String` 值 `assert_eq` 应拒；linux/arm 通过）；release `50487974750` **success**（构建不受测试影响）。
- **`44925c3`（296b 适配 checks 测试）**：CI `50488366244` **success**（windows/ubuntu/arm）；release `50488366239` **进行中**（linux/windows；b99b585 release 之后排队；待回填 dev-latest 资产/SHA256SUMS 核对）。
- 教训：改断言/诊断语义时先 grep 既有负例测试（`checks.rs::assert_eq_assert_ne_support_str_refs`）；本轮已在快照全量跑 `checks` 363/1 ignored 抓到并适配。
