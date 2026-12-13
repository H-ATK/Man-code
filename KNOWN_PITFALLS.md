# KNOWN_PITFALLS（AI 开工先读）

> 目的：把 21 章里“已经踩过、还会再踩”的坑压缩成一页。  
> 21 章是历史证据（2017+ 行），不是每日必读；本文件是索引。  
> 规则：每条修复必须有 **失败用例先入库 → 修复 → 回归测试名 → 端到端验证**。只跑 `--check` 不算。

## P-01 parser 循环必须每轮前进

- **症状**：`=> { ... }` 块状分支体解析时 parser 不前进，内存一路涨到 51.5GB OOM。
- **根因**：循环体在“看到 `{` 但没消费”的路径上继续循环。
- **修法/防线**：所有 parser 循环每轮必须 `bump()` 或报错；加“本轮消费 token 数 > 0”断言/测试。
- **证据**：21 章 §69 附近；这是最危险的 AI 生成 bug 类型。
- **回归**：必须有最小输入 + 超时/OOM 防线；不能只跑正常语法。

## P-02 `repr(packed)` 不能只改 layout

- **症状**：`#[repr(packed)]` 只改了 `layout_of`，LLVM 类型/align 没变，读回 0。
- **根因**：布局层改了，代码生成层没同步；AI 只改一层就以为修完。
- **修法/防线**：layout → LLVM type/align → load/store 三层一起验；用 `--emit-ir` + 运行级读回。
- **证据**：21 章 §77。
- **回归**：packed struct 字段读写、取地址/对齐负例。

## P-03 DCE 不能删间接调用

- **症状**：`let f = double; f(21)` 被 DCE 删成未初始化/错值。
- **根因**：DCE 只认直接 `Callee::Direct`，漏了 `Callee::Indirect { ptr }`。
- **修法/防线**：新增 `Callee`/`ExprKind` 变体后，人工搜所有 `match`；间接调用、asm、经指针读写一律保留。
- **证据**：21 章 §74。
- **回归**：函数指针调用 + `--emit-ir`/运行退出码。

## P-04 `unchecked` 条件不能漏深度

- **症状**：`unchecked` 在 `-O2` 不生效，bytescan 仍 ~0.566。
- **根因**：入口条件写成 `self.overflow_checks && ...`，漏了 `unchecked_depth`。
- **修法/防线**：`unchecked` 是上下文状态，条件必须同时看 `overflow_checks` 与 `unchecked_depth`；加 IR 断言（`nsw/nuw` 是否出现）。
- **证据**：21 章 §34、§32。
- **回归**：`unchecked { a + b }` 在 `-O0/-O2` 的 IR 都要有 `nsw`；块外仍检查。

## P-05 bench 的 `main` 返回宽度会改变结论

- **症状**：bytescan/call_heavy 显示 Man 远慢于 C，实际是 C 的 `int main` 给 LLVM 截断根，Man 的 `i64 main` 不给。
- **根因**：bench 口径不对称，不是 codegen 缺陷。
- **修法/防线**：bench 的 `main` 返回类型必须与 C 对齐（当前 i32）；历史数据不可直接跨口径比较；发布说明写明。
- **证据**：21 章 §50；`docs/l7/bench-2026-12-12-r50.md`。

## P-06 `drop(v)` 还没实现（D68 延后）

- **症状**：AI 看到 21 章/讨论就以为 `drop` 可用，或提前写 `release`/`free` 关键字。
- **事实**：当前 MIR 没有 `Drop`/析构；`drop(v)` 是 1.x、内建函数、非关键字；前置是 `Drop` + `Vec`/`String` 析构 + move。
- **规则**：不要实现/宣称 `drop`；当前用作用域、`clear`、`shrink_to_fit`、`Option::take`、`unsafe free`。
- **证据**：09 §5.4、13、17 P-17、19 D68。

## P-07 文档状态不要从 21 章猜

- **事实**：21 章的 827/935/991/1029/1059 是不同轮次快照；当前值只认 `HANDOFF.md` + `status/manifest.json`。
- **规则**：改完代码/文档同步 status；17/README/18 只引用，不手写当前数字。
- **证据**：D69。

## 使用方式

1. 开工先读本文件 + `HANDOFF.md` + `status/manifest.json`；
2. 修 P0/P1 时先写失败用例；
3. 修完把回归测试名补到对应条目；
4. 端到端证据写进 21 章（带日期/commit）或 `docs/l7/`；
5. 不把“本地绿”当“CI 绿”。
