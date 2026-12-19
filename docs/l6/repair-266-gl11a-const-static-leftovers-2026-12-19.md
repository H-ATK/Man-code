# 待修专项第 266 轮：GL-11a 首刀遗留——需修复项（2026-12-19）

> 修复 AI 待修专项（用户 2026-12-19：只修待修清单/支线；主线交另一 AI；桌面 `Man双AI协作规则.md` + 待修清单顶部“双 AI 简化规则”）。
> 轮次：第 266 轮 = 项目 **124/130**；目标 **24/30**；剩 6 轮（267–272）。
> **认领来源**：主线 AI 在 `Man语言开发\规划清单\Man语言-待修清单.md` §3.2 写入的 **「GL-11a 首刀遗留——需修复项」（2026-12-19 主线 `0695dfe`；修复 AI 可认领）**；对应主线证据 `docs/l9.5/gl-11a-const-static-2026-12-19.md` §6.1。本轮认领并修复其全部三项，修完从待修清单删除。

## 1. 三项修复内容

### 1.1 二元/一元表达式的字面量期望类型传播
- **原问题**：`let x: i64 = 2 + 3`、`const N: i64 = 2 + 3` 中 `2`/`3` 先落 `i32` → `E-TYPE-MISMATCH`；`let x: i64 = -1 + 2`、`(2 + 3) * 4`、`let f: f32 = 1.0 + 2.0` 同样误报；`let x: i64 = N + 1`（`N` 是 `const`）可过。
- **修复**（`crates/l-hir/src/check.rs`）：
  - 新增纯字面量识别 `is_int_lit_expr` / `is_float_lit_expr`：无后缀、无变量、无调用的整/浮点字面量树（`Int`/`Float` + 一元负号 + 算术/位运算二元），带后缀或含变量/常量/调用的不算；
  - `HirExprKind::Binary` 推断开头：若 `expected` 是整数（或浮点）且两侧都是纯字面量树 → 两侧都按 `Some(expected)` 推断，再做 `binary` 类型检查；否则走原有“谁不是字面量就以谁的类型为准”逻辑；
  - 一元负号已有 `UnOp::Neg => infer(inner, expected)`，配合本项覆盖 `-1 + 2`；比较（`1 < 2`）结果仍由 `Binary` 比较分支定为 bool（不变）。
- **结果**：`let x: i64 = 2 + 3` → 5；`-1 + 2` → 1；`(2 + 3) * 4` → 20；`let f: f32 = 1.0 + 2.0` → 3；`let x: u8 = 3 + 4` → 7；`let h: i64 = 1 << 4` → 16；`let g: i64 = 7 / 2` → 3；带后缀（`2i32 + 3`、`1.0f64 + 2.0`）与含变量（`2 + n`、`n + 2`、`N + 1`）行为不变（后缀/变量类型优先）。
- **边界（如实）**：`const N: i64 = 2 + 3` 类型传播已修（不再 `E-TYPE-MISMATCH`），但 **`const` 常量算术表达式仍不支持** → 一致报 `E-UNSUPPORTED`「`const N` 的初值必须是常量（暂不支持算术/位运算常量表达式）」；常量算术/负号/转换/比较等属主线 GL-11a §6.2 继续项，不在本修复项内。

### 1.2 `const`/`static` 初值 `infer` 返回 `None` 时不再静默跳过 `expect`
- **原问题**：`static B: bool = 0` 在 check 放过、lower 才报 `E-UNSUPPORTED`；`const B: bool = 0` 未读时 `--check` 通过（`static X: i64 = true` 已于 `0695dfe` 修复）。
- **修复**（`check.rs`）：
  - `static` / `const` 初值检查改为：`infer(Some(declared))` 返回 `None` 时调用新助手 `fallback_init_mismatch`；
  - 助手：若 infer 期间已新增诊断（前面已报错）则不重复；**整数 0 对 `Ptr`/`Atomic`/`Float` 的零初始化仍放行**（`static mut P: *mut u8 = 0`、`AtomicU64 = 0`、`f64 = 0` 等既有依赖）；否则按字面量默认类型（整数→`i32`、浮点→`f64`）调 `expect` 报 `E-TYPE-MISMATCH`；无法判定类型的表达式给通用 `E-TYPE-MISMATCH`。
- **结果**：
  - `static B: bool = 0` → `E-TYPE-MISMATCH`「static 初值需要 `bool`，却得到 `i32`」（不再 `E-UNSUPPORTED`）；
  - `const B: bool = 0`（未读/读取）→ `E-TYPE-MISMATCH`「常量初值需要 `bool`，却得到 `i32`」（读取时不再有 lower 级联）；
  - `static X: i64 = "s"` → `E-TYPE-MISMATCH`「static 初值需要 `i64`，却得到 `&str`」；
  - `static B: bool = 1 + 2` → `E-TYPE-MISMATCH`（走正常 `expect`）；
  - `static mut PTR: *mut u8 = 0`、`static mut F: f64 = 0`、`const P: *mut u8 = 0`、`static B: bool = false`、`static C: char = 'a'` 仍通过；`static mut PTR: *mut u8 = 1` → `E-TYPE-MISMATCH`。

### 1.3 未读 `const` 初值也在声明处校验常量性
- **原问题**：`const N: i64 = foo()`、`const N: i64 = 2i64 + 3i64` 未读时 `--check` 静默通过（读取/用于 `static` 才 `E-UNSUPPORTED`）；未读循环引用也不报。
- **修复**（`crates/l-mir/src/lower.rs`）：
  - `lower_with_opts` 在所有函数降级前，对 `hir.consts` **逐个**调用 `eval_const_expr`（含未读）；失败则 `E-UNSUPPORTED`「`const {name}` 的初值必须是常量（{reason}）」，与读取路径同一函数/同一消息；记录坏常量下标到 `bad_consts`；
  - `FnBuilder.bad_consts`：`lower_const` 读到声明处已报错的常量时不再重复报同一诊断（仍返回 `None`，由调用方走原有降级失败路径）；循环引用/深度/坏初值都在声明处发现。
- **结果**：未读 `const N: i64 = foo()` → `E-UNSUPPORTED`「函数调用不是常量」；未读 `const N: i64 = 2i64 + 3i64` → `E-UNSUPPORTED`「暂不支持算术/位运算常量表达式」；未读循环引用 → `E-UNSUPPORTED`「循环引用」；读取这些常量时同一“初值必须是常量”诊断只出现一次（≤1）；合法未读 `const`（字面量/数组/结构体/引用）不误报。

## 2. 改动文件（仅修复必需最小面）
- `crates/l-hir/src/check.rs`：
  - `is_int_lit_expr` / `is_float_lit_expr` 纯字面量识别；
  - `Binary` 推断开头期望类型传播；
  - `static`/`const` 初值循环改为 `None` 走 `fallback_init_mismatch`（零初始化指针/原子/浮点放行）；
  - 新 `Checker::fallback_init_mismatch`。
- `crates/l-mir/src/lower.rs`：
  - 声明处 `const` 初值校验循环 + `bad_consts`；
  - `FnBuilder.bad_consts` 字段 + `lower_const` 去重。
- `crates/lanc/tests/const_static_repair.rs`（**新独立测试文件**，5 测试）：见 §3。
- 文档：本证据 + `Man语言开发\规划清单\Man语言-待修清单.md`（删除已修项、加记录）（旧工作区镜像已取消）。
- **无新诊断码（99 不变）、无新关键字、无 EBNF 变更**；`l-codegen-llvm` 未改；`const_static.rs` 主线测试文件未改（新增放独立文件，避免同文件冲突）。

## 3. 回归（新文件 5 测试；全仓 1343→1348 预期）
- `crates/lanc/tests/const_static_repair.rs`：
  1. `binary_literal_expected_type_propagates_at_runtime`：运行 `a=5 b=1 c=20 d=3 e=6 f=7 g=3 h=16 ok=true`（i64/u8/f32/负数/嵌套/移位/除法/比较）；`2 + n`、`n + 2`、`N + 1` → `x=9 y=9 z=6`；
  2. `suffixed_literals_keep_their_own_type`：`1.0f64 + 2.0`→`f32` 报 E-TYPE-MISMATCH；`2i32 + 3`→`i64` 报 E-TYPE-MISMATCH；`1 + true` 报算术两侧不匹配；
  3. `static_and_const_init_none_infer_is_type_mismatch`：`static B: bool = 0` / `const B: bool = 0`（未读/读取）/`static X: i64 = "s"` / `static B: bool = 1 + 2` 全部 `E-TYPE-MISMATCH`，且无 `E-UNSUPPORTED` 级联；
  4. `unread_const_initializers_are_validated_at_declaration`：未读 `foo()`、未读 `2i64 + 3i64`、未读循环引用均 `E-UNSUPPORTED`；`const N: i64 = 2 + 3`（未读/读取）→ `E-UNSUPPORTED` 且**不再** `E-TYPE-MISMATCH`，读取时“初值必须是常量”≤1 次；合法未读 const 通过；
  5. `zero_init_pointer_atomic_float_statics_still_pass`：`*mut u8 = 0`/`f64 = 0`/`const P: *mut u8 = 0`/`bool`/`char` 通过；`*mut u8 = 1` 报 E-TYPE-MISMATCH。
- 既有 `const_static.rs` **6/6 全过**（GOOD 程序运行、IR 常量初始化、类型检查、const 读取类型不匹配、循环引用、非常量初值）。
- 定向回归：`checks`（363）+ `const_static`（6）+ `const_static_repair`（5）见 §4；`cargo clippy --workspace --all-targets -- -D warnings`、`cargo fmt --all --check` 见 §4。
- 全仓测试数：1343 → **1348**（+5）；CI 全量复核。

## 4. 验证 / 提交 / 协作纪律
- 定向：`cargo test -p lanc --test const_static` 6/6；`const_static_repair` 5/5；`checks` 363+1 ignored、`const_static`、`const_static_repair` 联合回归见收口报告；fmt/clippy 见报告；
- **未并发跑全量 `scripts\check.cmd`**（协作规则：同一时刻只一个全量门；本轮主线 AI 在推进 GL-11a §6.2/GL-11b；改动经 `checks` 定向 + CI 全量覆盖；全量门/合并由主线/Lead 收口）；
- 协作：写待修清单前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` → 重读最新 → 改 → 原子写 → 释放；只 `git add` 自己文件（`check.rs`/`lower.rs`/`const_static_repair.rs`/本证据/待修镜像）；不运行 `github-sync.ps1`/`sync-workspace.ps1`；不碰 `HANDOFF`/`manifest`/`21`/`KNOWN_PITFALLS`/`docs/l9.5/*`/`AGENTS`/`交接清单`；push 前 `git fetch` 核对、只让行不覆盖；
- 提交：见收口报告；CI：见收口报告（`9f90d78` 之后的新提交，如实记录）。
- 认领/删除：待修清单 §3.2「GL-11a 首刀遗留——需修复项」三项均已修 → **整条删除**；记录写入「最近更新（修复 AI · 待修专项 3）」与 2026-12-19 待修专项注 ⑤。

## 5. 仍待修（下一轮起，待修清单 §3.2）
- `lanc test`：`String` 值/聚合/枚举/数组/切片断言（OQ-22 聚合 `==` 禁止，需先定设计）、断言宏/格式化消息模板、参数化、跨文件 fixture/import；用户自写 `loop {}` 仅 `--timeout`；
- DAP 剩余边界（CFI/多帧、pause、`*p.f()`、`Vec<*const *const T>`、寄存器、`as`、char 算术、`Vec` 各层 >8、>32 数组后段、payload 多层、词法块隐藏等）；
- rpm、CI arm64/Linux 全量、§18.8、UEFI、性能、签名（D48 1.0 不做）；
- Vec/String/str 小缺口（`vec_iter`/`vec_concat`、`str_split`/`str_replace`、`i as char` 等）；
- 主线 GL-11a 继续项（`const` 算术/负号/转换/比较、`const` 数组长度、嵌套聚合 const 读、`const fn`/GAP-28 等，见 `docs/l9.5/gl-11a-const-static-2026-12-19.md` §6.2）——不属本修复项，由主线推进。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25（主线）。
