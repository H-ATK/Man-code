# DAP `evaluate` 链式解引用表达式（2026-12-18，第 249 轮）

> 用户 2026-12-18“继续。直接开30轮。每轮结束后自动下一轮” → 续期 100→130；第 249 轮 = 107/130；目标 7/30。
> 按待修清单 / 100 轮审计 §6“DAP 剩余”补：`(*p + 1)`、`*p + 1 + *q`、`*p + 2 * 3`、`*p + (*pp).x`（235 轮遗留边界）。

## 1. 语义（`evaluate` 观察用表达式）

- 解引用项现在可以出现在**任意操作数位置**，并与标量运算/括号/优先级/一元负/比较自由组合：
  - `(*p + 1)` → 8；`(*p + 1) + 2` → 10；`(*p + *q) * 2` → 22；`(*p + *q) - 1` → 10；
  - `*p + 1 + *q` → 12（`p`→7、`q`→4）；`*p + 2 * 3` → 13；`*p - *q` → 3；`*p - 10` → -3；
  - `*p + (*pp).x` → 10；`(*pp).x + *q` → 7；`(*pp).x + 1` → 4；`*p + 1 == 8` → `true`；`*p == *q` → `false`；
- 语义保持“只读观察”：解引用按 DWARF 类型读值；类型须为标量（整数/浮点/bool/char）才参与标量表达式；
- 既有行为不变：`(*pp)` 聚合摘要（`Point { x: 3, y: 4 }`）、`*pp`（pointee 为指针时给地址，pointee 为聚合时给聚合摘要）、`*p`（标量）、`(**pp)`/`*h.p.x`/`p.x`/`(*pp).x`、`*pp` 地址显示；
- 负例（明确失败、不崩溃）：`*p + *x`（x 非指针）→ “不是指针”；`(*pp) + 1`（聚合参与算术）→ “不能参与标量表达式”；`*p +`、`(*p + 1` 残缺表达式 → `success:false`；
- 边界：仍不做函数调用（`*p.f()`）、`Vec<*const *const T>` 元素、`Vec` 各层 >8、payload 多层、>32 数组后段、浮点/char/寄存器表达式（标量表达式求值器仍只整数/bool）、词法块隐藏、CFI/多帧/pause、跨平台/裸机。

## 2. 实现（`crates/lanc/src/dap.rs`）

- 新模块级 `#[cfg(windows)] fn expand_dap_derefs(...)`：把表达式中的解引用项展开为标量常量，再交给既有 `eval_expression`（括号/优先级/一元负/比较/逻辑）——**不重写表达式求值器**；
  - `expand_inner`（递归）扫描：
    - `(`…`)` 组 + 后缀（`.x`/`[i]`）：内容为 `*<stars><target>`（`*<路径>`）时求值 → 标量则替换为 `(<值>)`；后缀路径经 `walk_segs`（用最后一层被指地址），仍标量则替换；
    - 括号内含运算（`(*p + 1)`、`(1 + *p)`）：递归展开内部 → 若内部被替换且整式可由 `eval_expression` 求成标量 → 替换为 `(<常量>)`；
    - 操作数位置的 `*`（开头或前一非空格字符是运算符/`(`）→ 解析 `*` 个数 + 目标路径（`p`/`h.p.x`/`pp` 等）→ 经 `deref_target`（base 取局部或 `eval_path`；逐层 `deref_value` 等价：指针检查/pointee/地址解析/`typed_value_at`）→ 标量则替换为 `(<值>)`；非标量/未知则原样复制交回既有路径（乘法 `2 * 3` 的 `*` 前一字符是操作数 → 保留为乘法）；
  - 只有“至少替换了一项且整式可求值为标量”才返回 `Some`；否则 `None` → 下方既有按形状处理（`*p`、`(*pp)`、`(*pp).x`、`*h.p.x`、`p.x`、`*pp`、错误消息）不变；
  - 入口在 `evaluate` 的 `let (value, ty) = if let Some(dv) = deref …` 链中插入 `else if let Some(x) = expanded` 分支（位于既有 deref 之后、字面量/局部/路径/通用表达式之前）。
- 兼容：235 轮测试中“`*p + 1 + *q` 明确失败”改为期望成功（= 7 + 1 + 3 = 11）；`*p + 2 * 3` 不再因右侧含 `*` 被拒。
- 文档：17 章 GAP-24 进度（补 216/217/220/221/222/228/231/235/238/249 轮与剩余边界）、14 章 `lanc dap` 行、手册 `lanc dap` 行；本证据、21 §235。

## 3. 回归（dap 31→32；全仓 1319→1320）

- `tests/dap.rs::dap_evaluates_chained_pointer_expressions`（新）：程序 `x=7, y=4, pt=Point(3,4), pp=&pt, p=&x, q=&y, r=x+y`，停第 20 行：
  - 正例（9 条）：`(*p + 1)`=8、`(*p + 1) + 2`=10、`*p + 1 + *q`=12、`*p + 2 * 3`=13、`*p + (*pp).x`=10、`(*pp).x + *q`=7、`(*p + *q) * 2`=22、`*p - *q`=3、`(*p + *q) - 1`=10；
  - `*p + 1 == 8` = bool true；`*p - 10` = i64 -3；`(*pp)` = `Point { x: 3, y: 4 }`；`p` = `i64 *` 地址（0x…）；
  - 负例：`*p + *x` → “不是指针”；`(*pp) + 1` → “不能参与标量表达式”；`*p +`、`(*p + 1` → `success:false`；
  - continue → exitCode 11；
- `dap_evaluates_pointer_arithmetic_combinations`（235）：`*p + 1 + *q` 断言改为 11；其余 10+ 断言不变全过；
- `dap_evaluates_compound_pointer_expressions`（231）全过；
- dap 31→**32**、全仓 1319→**1320**；checks 350、test_cmd 18、conformance 13 不变；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门**：exit 0 / **1320** / 93 行 / 诊断码 99 / 全门 **349.6s**（含 Linux musl 交叉 check）；conformance 13 / 56.65s；探针 8 / 2.55s；DAP 32 / 3.25s；test_cmd 18 / 5.34s；checks 350+1 ignored / 165.30s；**门后孤儿 0**；clippy 0；**一次通过（无首次门失败）**。
- **报告**：首跑（`e6e73d0`）13 / 56.79s / 探针 2.81s / wall 61.86s；**收口重跑（`53953b8`）13 / 58.18s / 探针 2.54s / wall 62.91s**（以 `conformance-report.json` 为准：commit=`53953b8`）；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`53953b8` → release run `50336644310` **success**（`dev-latest` Linux full **173,563,021 B**，digest `sha256:bdc47a9f...` 与 `SHA256SUMS-linux` 一致）；CI run `50336644400` **success**（Windows 1320 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- `*p.f()` 方法调用、`*p + 1.5`（浮点/char 格式）、`Vec<*const *const T>` 元素、`Vec` 各层仅前 8 项、payload 仅一层、>32 数组第 32+ 字段、`(*pp).x` 的更深路径/下标组合、`Vec` 元素参与链式表达式（如 `*v[0] + 1`）、函数调用/寄存器、词法块隐藏、CFI/多帧、pause、跨平台/裸机、`&mut str` 显示；
- `lanc test` 剩余（`String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、`--fail-fast` 并行不取消在跑）；
- `&mut [T]` 可变切片/写穿、`String` 直接切片、`str` `Hash`/`match`/字符迭代/`find`/`split`/`trim`、`String`/`&[T]`/结构体排序、`drain`/`retain`/`vec_iter`、`char` `Hash`/`match`/移位右侧；
- P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
