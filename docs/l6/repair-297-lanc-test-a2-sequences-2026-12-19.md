# 待修专项第 297 轮：`lanc test` 断言 A2（标量元素数组/切片/Vec，294 设计门/用户+Lead 批准）（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 297 轮 = 项目 **155/160**（续期窗口 25/30）。
> 来源：待修 §3.2 `lanc test` 剩余项——**294 设计稿 `docs/l7/lanc-test-assertions-oq22-design.md` 已获用户/Lead 批准 A1+A2（`4a9018e`）**；296 已实现 A1（`String` 值）；本轮实现 **A2**，294 批准的 v1 断言范围收口。
> 范围：新增 MIR `Rvalue::AssertSeq` + host `@__man_assert_seq` helper；改 `l-hir/check.rs`、`l-mir/{mir,print,verify,dce,lower}.rs`、`l-borrow/{check,move_check}.rs`、`l-codegen-llvm/emit.rs`、`lanc/src/test_runner.rs`（help）、`lanc/tests/test_cmd.rs`（+1 测试）；不改 `==` 运算符、不加内建名/诊断码；提交 `5d02d93`（基于 R31 收口 `3203e52`）。

## 1. 交付：A2 标量元素序列断言

**按批准的 A2（不重开 OQ-22；`==` 不变）**
- `assert_eq`/`assert_ne` 接受**两侧同类型**的：
  - `[T; N]` 值（`N` 两侧必须相同；`[T;N]` vs `[T;M]` N≠M 是类型不同 → `E-TYPE-MISMATCH`，不是运行期长度消息）；
  - `&[T]` / `&mut [T]`（胖指针 `{ptr,len}`；`&mut` 只读比较、不写）；
  - `Vec<T>`（`{ptr,len,cap}`，只读、不 move、不 push/clear）。
  - 元素 `T ∈ {i8,i16,i32,i64,u8,u16,u32,u64,bool,char}`（**整数/bool/char**）；**不支持** f32/f64、引用/指针、聚合/struct/enum、`String`、嵌套数组、`&[T;N]`（`&[T;N]` → `E-UNSUPPORTED`；用数组值或 `a[..]`/`a[0..n]` 切片）。
- **失败消息（host；带引号/中文与标量断言一致风格）**：
  - `assert_eq` 长度不同：`assert_eq 失败: [msg; ]left.len() = A, right.len() = B\n`
  - `assert_eq` 首差：`assert_eq 失败: [msg; ]left[i] = A, right[i] = B\n`
  - `assert_ne` 全等：`assert_ne 失败: [msg; ]left.len() = N, all elements equal\n`
  - 值的打印：`bool` → `true`/`false`；`char` → 码位十进制（同标量断言）；整数按元素类型 signed/unsigned（负号/i64 极值正确）。
  - 通过（含 `assert_ne` 长度不同/首差）不打印；不 move（数组按值比较、Vec/切片只读）；断言后仍可使用/移动/再断言；临时数组字面量 `assert_eq([1i64,2i64], [1i64,2i64])` 可用。
- **freestanding**：`@__man_assert_seq` 发**只比较不打印**版本（不引 `__man_print_str`/`__man_fmt_*`/libc；`do_print=false`），失败仍走 `Panic`；IR 实测无 print/fmt 引用，`--freestanding` 数组断言 boot 镜像可构建（9,880 B）。

**实现（新增 `Rvalue::AssertSeq`，检查器/lower/借用/验证/DCE/打印/codegen 全链）**
- `l-hir/check.rs`：新增 `assert_seq_info(t) -> Option<(elem, Option<u64> /*数组 N*/, bool /*is_vec*/)>`（`[T;N]`/`Vec<T>`/`Ref{Slice}`，元素限整数/bool/char）；`AssertEq`/`AssertNe` 在 `String` 分支后加 `seq_ok`；`E-UNSUPPORTED` 文案/help 更新（列数组/切片/Vec 标量元素与不支持项）。
- `l-mir/mir.rs`：`Rvalue::AssertSeq { a, b, elem, len: Option<u64>, is_vec, want_eq, msg: Option<Operand>, ret }`（返回 `bool` 通过）。
- `l-mir/lower.rs`：`assert_seq_info` 同口径；`AssertEq`/`AssertNe` 分支：`pass = AssertSeq{...}; SwitchInt(pass, [1→next], else→fail); fail: Panic; Unreachable`（`assert_ne` `want_eq=false`）。不新增 Print/FormatPart/MIR 语句。
- `l-mir/verify.rs`（`rvalue_ty`/`used_locals`）、`l-mir/dce.rs`（读 `a/b/msg`；`is_pure=false`）、`l-mir/print.rs`（`assert_seq_eq/ne(...)`）。
- `l-borrow/check.rs`：`check_reads_in_rvalue` 提前读检查 `a/b/msg`；`collect_operands`/`collect_refs` 补臂；`move_check.rs`：`check_rvalue` 按读 `a/b/msg`（元素标量 Copy，不 move）。
- `l-codegen-llvm/emit.rs`：`need_assert_seq` 扫描（host 时联动 `need_print/need_into` 发 fmt/print helper；freestanding 不发）；`emit_assert_seq_helper` 生成 `@__man_as_pval`（bool/有符号/无符号打印）、`@__man_as_ext`（按 esz 符号扩展）、`@__man_as_pmsg`（头+可选 msg+`; `）与 `@__man_assert_seq`（长度比较 + 1/2/4/8 字节元素加载 + 首差/全等分支）；`Rvalue::AssertSeq` arm：数组值落 alloca 取首元素指针+常量 N、切片取 `{i8*,i64}`、Vec 取 `{ptr,i64,i64}` 前两字段、msg 取 `{i8*,i64}`；返回 i1 通过。`lanc/src/test_runner.rs`：`--help` 说明补断言支持类型。

## 2. 测试

- **`crates/lanc/tests/test_cmd.rs` 新增 `lanc_test_assert_sequences_scalar_elements`（`test_cmd` 21→22）**：
  - 通过（`pass_seq`）：i64/u8/u16/u32/u64/i16/i32 数组、bool/char 数组、msg、`assert_ne` 首差、临时数组字面量、`&[T]` 切片（`s1[1..3]`）、Vec 切片、Vec i64 不 move（断言后 push 再断言）、数组断言后移动 `let d = a`；覆盖 `&mut [T]`（探针：`&mut a[0..3]` 两个不同数组断言通过/失败消息正确）。
  - 失败消息 8 条精确匹配：`arr; left[1] = 2, right[1] = 7`、`left.len() = 2, right.len() = 3`、`slice; left[2] = 3, right[2] = 5`、`left.len() = 1, right.len() = 2`、`left[1] = 7, right[1] = 9`、`left[1] = false, right[1] = true`、`left[1] = 98, right[1] = 99`、`same; left.len() = 2, all elements equal`；`1 passed; 8 failed`。
  - 负例 7 个：`[f64;2]`、`[[i64;2];2]`、`[P;2]`（struct）、`Vec<String>`、`&[i64;2]` → `E-UNSUPPORTED`；`[i64;2]` vs `[i64;3]`、`[i64;2]` vs `Vec<i64>` → `E-TYPE-MISMATCH`。
- **验证**：
  - 快照 A `C:\tmp\man-origin-297` = `4de596c` + A2：`test_cmd` **22/22（30.91s）**；`checks` **363 passed / 0 failed / 1 ignored（163.53s）**；`l-mir`/`l-borrow` 单测全过；`clippy -p l-hir -p l-mir -p l-borrow -p l-codegen-llvm -p lanc --tests -- -D warnings` 0；`fmt --all --check` 0；freestanding 数组断言 boot 镜像构建成功；探针（`C:\tmp\a2probe`）覆盖 1/2/4/8 字节、负值、u64 极值、bool/char、切片/Vec、`&mut [T]`。
  - **合并到 R31 收口 `3203e52`**（R31 已提交 `ae224d3` 并收口 `3203e52`；工作树干净窗口；A2 与 R31 在 `emit.rs`/`lower.rs` 的改动不重叠）：相对基线 `4de596c` 的 patch 以 `git apply -p2` 干净应用（R31 的 GAP-03 enum-drop 改动保留）；快照 B `C:\tmp\man-origin-297b` = `3203e52` + A2 11 文件：`test_cmd` **22/22（11.29s）**、`enum_drop` **2/2**、`checks` **363 passed / 0 failed / 1 ignored（160.96s）**、clippy 0、fmt 0。
  - 提交前核对：11 个文件与快照 B 逐字节一致（无 R32 WIP 混入）；只 `git add` 自己的 11 文件；R32 WIP（`lanc/src/audit.rs`、`lanc/src/main.rs`、untracked `audit_cap.rs`、docs）未触碰。

## 3. 计数与 CI/发布

- **计数**：R31 门 **1461**（= 1458 + `enum_drop` 2 + 296 `test_cmd` 1）；A2 +1（`test_cmd` 21→22）→ **1462 预期**（R32 门）；`test_cmd` **22**、`checks` 364 总（363 passed / 1 ignored）、`dap` 62、`enum_drop` 2、bin 62。
- **CI/发布**：`5d02d93` CI `50491085341`（ubuntu/arm 已 success；windows 见回填）／release `50491085313`（排在 R31 `3203e52` release 之后）；dev-latest 当前为 R31 轮次资产（`SHA256SUMS` 514 B/5 行、`SHA256SUMS-linux` 291 B/3 行，逐行与 API 摘要核对 **5/5、3/3 OK**）；296 release `50488366239` success（已核对）。
- 本轮 CI/发布结果见待修“最近更新 34”回填。

## 4. 边界（诚实）

- `&[T;N]` 不支持（`E-UNSUPPORTED`；用数组值或 `a[..]`/`a[0..n]` 切片）；数组长度不同是**静态类型**差异（`E-TYPE-MISMATCH`），长度消息只用于切片/Vec 运行期长度不同。
- 元素仅整数/bool/char；f32/f64、引用/指针、聚合/enum、`String`、嵌套数组、`Vec<String>` 等仍 `E-UNSUPPORTED`（294 裁决 v1 范围）；聚合/枚举仍用 helper/逐字段断言。
- 不新增 `==` 语义、不新增内建名（BI 不变）、不新增诊断码（仍 100）；不 move、不写操作数；freestanding 不打印失败消息（只 panic）。
- 消息打印格式为本轮实测口径（bool `true`/`false`、char 码位、整数按 signed/unsigned）；`assert_ne` 全等消息固定 `left.len() = N, all elements equal`。
