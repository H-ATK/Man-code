# `char` 排序比较 + `lanc test --fail-fast`（2026-12-18，第 248 轮）

> 用户 2026-12-18“继续。直接开30轮。每轮结束后自动下一轮” → 续期 100→130；第 248 轮 = 106/130；目标 6/30。
> 按待修清单 / 100 轮审计 §6：
> - 语言侧：`char` 排序比较（06 章矩阵一直标“早期设计说应有顺序，未实现”；D29“`char` 比较/移位右侧类型仍待统一”）；
> - 工具链侧：`lanc test` 剩余项 **`--fail-fast`**（首个失败后不启动新测试）。

## 1. `char` 排序比较（`<`/`<=`/`>`/`>=`）

- 两侧同为 `char` → `bool`；按 **Unicode 码点无符号**比较；例：`'a' < 'b'`、`'A' < 'a'`（65<97）、`'9' < 'A'`（57<65）、`'a' <= 'a'`、`'b' > 'a'`、`'z' >= 'a'` 均 `true`；`'a' < 'a'` `false`；`'é' > 'z'`（233 > 122）`true`；
- `char` 的 `==`/`!=` 维持既有（208/239 的“可比较”集合含 Char）；`bool` 排序仍拒绝；`char` 与整数/`&str` 混用 → `E-TYPE-MISMATCH`“比较两侧”；
- 不支持的排序类型文案更新为“`<`/`>` 比较不支持类型 `X`（只支持整数、浮点与 `&str`/`&mut str` 按内容比较，以及 `char`）”，help 增加“`char` 按码点无符号比较”；
- 实现：仅 `crates/l-hir/src/check.rs` `binary()` 的 `Lt|Le|Gt|Ge` 臂——`ordered` 增加 `TyData::Char`；codegen 无需改：`Rvalue::Binary` 对非浮点走整数比较，`signedness(Char)` 为 `None → unwrap_or(false)` 即**无符号**谓词 `ult/ule/ugt/uge`，操作数类型由 HIR/MIR 的 char 值给出（i32）；
- 文档：06 章类型×运算矩阵 `char` 行排序列 → `✅（第 248 轮起；按码点无符号）` + 新增 248 段；08 章检查规则表；D29 行更新（`char` 比较已统一；移位右侧类型仍待统一）；手册 `char` 排序说明。

## 2. `lanc test --fail-fast`

- 语义：遇到**第一个失败**后**不再启动新测试**（已启动的并行测试跑完）；未启动的测试按声明顺序打印 `test <label> ... skipped (fail-fast)`；摘要为 `test result: FAILED. <passed> passed; <failed> failed; <skipped> skipped (fail-fast)`；退出码仍非 0；
- `--jobs 1`（串行）时**严格**在第一个失败处停止：`a ok`、`b FAILED`、`c skipped`；`--jobs >1` 时已在跑的任务会完成（可能仍显示 ok），不再启动后续任务（因此并行下 skipped 数量可能为 0/不确定，语义是“不启动新测试”而非“取消在跑测试”）；
- 不带 `--fail-fast`：行为完全不变（跑完所有测试，摘要不变）；全通过时与普通模式一致（无 skipped）；`--list` 忽略 `--fail-fast`（仍列全部、exit 0）；`--shuffle` 与 `--fail-fast` 可组合（按洗牌后的顺序在首个失败处停）；
- 实现（`crates/lanc/src/test_runner.rs`）：`fail_fast` 选项 + `--fail-fast` 解析；`AtomicBool stop`——worker 取任务前若 `fail_fast && stop` 则退出，失败结果返回后置位；结果表 `None` 在 fail-fast 下算 skipped 而非内部错误；摘要分支增加 skipped；usage/模块注释更新；`cli.rs` `--help` 的 `lanc test` 行补 `[--shuffle[=<种子>]] [--fail-fast]` 与说明；
- 文档：手册 `lanc test` 工具表行加入 `--fail-fast`；`test_runner.rs` 顶部范围说明；`cli.rs --help`。

## 3. 回归（checks 349→350；test_cmd 17→18；全仓 1317→1319）

- `checks.rs::char_ordering_compares_code_points`（新）：
  - 运行：`if 'a'<'b'`(+1)、`'A'<'a'`(+10)、`'9'<'A'`(+100)、`'a'<='a'`(+1000)、`'b'>'a'`(+10000)、`'z'>='a'`(+100000)、`'a'<'a'`(+1000000 不加)、`'é'>'z'`(+10000000) → 输出 **`10111111`**（exit 0）；
  - 负例：`true < false` → `E-TYPE-MISMATCH`+“只支持整数、浮点与 `&str`/`&mut str` 按内容比较，以及 `char`”；`'a' < 1i64`、`"a" < 'a'` → `E-TYPE-MISMATCH`+“比较两侧”；
- `test_cmd.rs::lanc_test_fail_fast_stops_after_first_failure`（新）：测试 `a`(pass)/`b`(return 1)/`c`(pass)：
  - `--jobs 1 --fail-fast`：exit 非 0；`test a ... ok`、`test b ... FAILED`、`test c ... skipped (fail-fast)`、**不含** `test c ... ok`；摘要 **`test result: FAILED. 1 passed; 1 failed; 1 skipped (fail-fast)`**；
  - `--jobs 1`（无 fail-fast）：`test c ... ok`、`test result: FAILED. 2 passed; 1 failed`、不含 `skipped`；
  - `--jobs 1 --fail-fast --filter a`：exit 0、`ok. 1 passed; 0 failed`、无 skipped；
  - `--list --fail-fast`：列出 a/b/c、exit 0；
  - `lanc --help`：含 `--fail-fast`；
- 既有 349 checks、17 test_cmd 全过（`--timeout`/`--shuffle`/`--jobs` 等不变）；checks 349→**350**、test_cmd 17→**18**、全仓 1317→**1319**；dap 31、conformance 13 不变；诊断码 99 不变。

## 4. 本地门 / 报告 / CI

- **本地门**：exit 0 / **1319** / 93 行 / 诊断码 99 / 全门 **461.5s**（含 Linux musl 交叉 check）；conformance 13 / 65.27s；探针 8 / 2.54s；DAP 31 / 9.23s；test_cmd 18 / 7.93s；checks 350+1 ignored / 159.05s；**门后孤儿 0**；clippy 0；**一次通过（无首次门失败）**。
- **报告**：首跑（`8f5eea4`）13 / 58.12s / 探针 2.73s / wall 62.84s；**收口重跑（`34dec4a`）13 / 59.40s / 探针 2.54s / wall 64.98s**（以 `conformance-report.json` 为准：commit=`34dec4a`）；groups 226/226 / ELF true / grammar 4。
- **CI/release**：`34dec4a` → release run `50332531988` **success**（`dev-latest` Linux full **173,566,710 B**，digest `sha256:75f7fbb4...` 与 `SHA256SUMS-linux` 一致）；CI run `50332531831` **success**（Windows 1319 项全过 + Ubuntu 绿）。

## 5. 仍没做（不假装）

- `char` 的 `Hash`/`match`/排序 API；`char` 与整数隐式转换（无隐式转换）；`char` 排序的单独 verifier 检查（走既有 Binary 路径）；`char` 移位右侧类型仍待统一（D29 剩余）；
- `--fail-fast` 并行下**不取消在跑测试**（只不启动新测试）；无 `--fail-fast` 对 `--shuffle` 顺序的额外保证；无“失败重跑/`--retry`”；
- `lanc test` 剩余：`String` 值/聚合/枚举/数组/切片断言（聚合 `==` OQ-22 禁止）、断言宏/格式化消息模板、参数化、跨文件 fixture、用户自写 `loop {}` 仍等超时；
- `str` 的 `Hash`/`match`、按字符迭代/`find`/`split`/`trim`、`sort`/`min`/`max`；`String` 排序（先转 `&str`）、`&[T]`/结构体排序；`&mut [T]` 可变切片/写穿；`String` 直接切片；`drain`/`retain`/`vec_iter`；DAP 剩余（`(*p + 1)`、`*p + 1 + *q`、`*p + 2 * 3`、`*p + (*pp).x`、`*p.f()`、`Vec<*const *const T>`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机）；P0 GAP-03/07/25、GAP-25 收尾、GL-11、Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
