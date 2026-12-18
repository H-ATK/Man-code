# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 240 轮已收口**（项目 **98/100**；目标第 **8/10** 轮；自动轮次运行中；剩 2 轮：241–242）。
> 100 轮收口审计待第 242 轮；90 轮审计：`docs/l9.5/final-audit-2026-12-18-90.md`（80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 另：2026-12-18 并行新增 `docs/strategy/man-language-family-platform-plan.md`（`3917d3a`）、`63ca2bf` 办公优先路线（P-O）、`379b880` P-O 办公预览首批验收矩阵（20 项）——**均非 Gate-L 阻塞项**，不覆盖、不回滚。

## 一、当前进行到哪一步

- **第 240 轮**（项目 **98/100**；目标 **8/10**）：**`assert_eq`/`assert_ne` 支持 `&str`/`&mut str` 内容断言**。
  - 两侧现支持：标量（整数/浮点/bool/char，203/233 起不变）或 **`&str`/`&mut str`（按内容比较）**；两侧均为 `&String`/`&mut String` 时隐式转 `&str`（`assert_eq(&x, &y)`）；`&str` 与 `&mut str`、`&String` 与 `&str` 混用仍 `E-TYPE-MISMATCH`“两侧”；
  - **失败消息**（host）：字符串两侧值带双引号：`assert_eq 失败: left = "hi", right = "yo"` / 带消息 `assert_eq 失败: greet; left = "hi", right = "yo"`；`assert_ne 失败: left = "hi", right = "hi"` 同理；标量消息格式不变；freestanding 不打印；
  - **仍拒绝**：`String` 值（`assert_eq(x, y)` → `E-UNSUPPORTED`；help 提示 `assert_eq(&x, &y)` 或 `assert(string_eq(x, y))`）；聚合/枚举/数组/切片等非标量非 `&str`；聚合 `==` 仍 OQ-22 禁止；BI 仍 28、诊断码 99 不变；
  - 实现：`l-hir/check.rs` 两臂（`Ref{String}` 两侧 coerce 为 `&str`；可比较 = 标量或 `Ref{Str}`）；`l-mir/lower.rs`（`AssertEq`/`AssertNe` 在 `is_str_ref` 时用 `Rvalue::StrEq`，`AssertEq` 再 `Binary Ne(eq, true)`；`assert_cmp_failure_parts` 对 `Ref{Str}` 用 `FormatPart::Str` + 引号字面量）；03 章 BI-27/BI-28、手册附录 C/`lanc test` 行更新；
  - 回归 `checks.rs::assert_eq_assert_ne_support_str_refs`（新）：通过（`a=b="hi"`、`c="yo"`；`assert_eq(a,b)`、`assert_eq(a,b,"same")`、`assert_ne(a,c)`、`assert_ne(a,c,"diff")`、`assert_eq(&x,&y)`、`&mut str` `"zz"`、`assert_ne(a,c,"ok")` → exit 0）；失败（`assert_eq(a,c,"greet")` → exit 9 + `assert_eq 失败: greet; left = "hi", right = "yo"`；`assert_ne(a,b)` → exit 9 + `assert_ne 失败: left = "hi", right = "hi"`）；负例 `assert_eq(string_from("a"), string_from("a"))` → `E-UNSUPPORTED`+“`String`”；`test_cmd.rs::lanc_test_assert_str_refs_report_pass_and_fail`（新；17 个 test_cmd）：`pass_str` ok、`fail_str_eq`/`fail_str_ne` `FAILED (exit 9)` + 带引号消息 + 通过的 `same`/`diff` 不打印 + `1 passed; 2 failed`；
  - checks 342→**343**、test_cmd 16→**17**、全仓 1309→**1311**（dap 31、conformance 13 不变）；诊断码 99 不变；BI 仍 28；
  - **本地门**：exit 0 / **1311** / 93 行 / **673.7s**（含 Linux musl 交叉 check）；conformance 13 / 94.35s；探针 8 / 3.05s；DAP 31 / 12.09s；test_cmd 17 / 12.01s；checks 343+1 ignored / 162.95s；**门后孤儿 0**；clippy 0；无门失败；
  - **CI/release**：CI run `50297512468` **success**（Windows 1311 + Ubuntu），release run `50297512508` **success**（dev-latest 173,553,678 B，digest `3051a1d9...` 与 SHA256SUMS-linux 一致）。
- 报告：首跑（`e494bc1`）13 / 107.49s / 探针 3.10s / wall 113.76s；**收口重跑（`d76a69a`）13 / 107.87s / 探针 3.12s / wall 114.60s**；groups 226/226 / ELF true / grammar 4。
- 证据：`docs/l6/lanc-test-assert-str-2026-12-18.md`、21 §226；代码基线 `d76a69a`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24/GAP-25 未关闭。
- 账本：项目已用 **98/100**（剩 2 轮：241–242；242 预计 100 轮收口审计）；目标 8/10（剩 2 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：`String` 值断言（用 `assert_eq(&x, &y)` 或 `assert(string_eq(x, y))`）；聚合/枚举/数组/切片断言（OQ-22 聚合 `==` 禁止；用 `assert(cond)` 组合/逐字段）；`&String` 与 `&str` 混用；断言宏/格式化消息模板、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时；`&Vec`/`&mut Vec`/数组/`&[T]` 切片、`&mut [T]`；`try_reserve`/`drain`/`retain`/`iter`、`&&Vec<T>` 下标、`vec_get` owned 设计；DAP 剩余（`Vec<*const *const T>`、`*p.f()`、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机、`&mut str` 显示）；`str` 排序比较/切片、`Hash`/`match` on `&str`；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 241 轮起，继续优先待修清单）

1. CI run `50297512468`（`d76a69a`）已确认 **success**（Windows 1311 + Ubuntu）；release `50297512508` **success**；直接开始第 241 轮。
2. **第 241 轮（项目 99/100；目标 9/10）建议**：继续待修清单，二选一/按时间：
   - **`Vec` `&Vec`/`&mut Vec` 切片 + 数组/`&[T]` 再切片**（237 的明确缺口）；或
   - **`lanc test` 跨文件 fixture / 参数化**（187–240 剩余大头）；或
   - **`try_reserve`**；DAP 剩余（`Vec<*const *const T>`、`*p + 1 + *q` 等）；
   - 注意第 242 轮是 **100 轮收口审计轮**（`docs/l9.5/final-audit-2026-12-18-100.md`，计划在 241 后做；242 是否再带代码视审计与时间而定）。
3. 每轮收尾仍按既有纪律：`scripts\check.cmd` 绿（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 保 UTF-8 BOM）→ 更新 manifest/HANDOFF/待修/`17`/`22`/`21`/`AGENTS.md` → `sync-workspace.ps1` → `同步AI规则.ps1` → 代码/规则/文档/`docs_commit` 提交 → push → 验证 `HEAD==origin/main`、镜像 `-Check`、门后孤儿 0 → 覆盖本文件。
4. 并行 AI 提醒：同步前先核对 `git log`/`git status`，不要覆盖/回滚；桌面与镜像一致。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-90.md`（100 轮待 242）、`final-audit-2026-12-18-80.md`、`final-audit-2026-12-17-70.md`、`-60.md`、`final-audit-2026-12-16-50.md`；DAP/测试/编译器证据：`docs/l6/lanc-test-assert-str-2026-12-18.md`、`docs/l6/str-ref-equality-2026-12-18.md`、`docs/l6/dap-scalar-pointer-vec-elements-2026-12-18.md`、`docs/l6/vec-slice-2026-12-18.md`、`docs/l6/vec-with-capacity-2026-12-18.md`、`docs/l6/dap-pointer-arithmetic-2026-12-18.md`、`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、`docs/l6/lanc-test-assert-ne-2026-12-18.md`、`docs/l6/mut-str-target-2026-12-18.md`、`docs/l6/dap-compound-pointer-2026-12-18.md`、`docs/l6/lanc-test-assert-messages-2026-12-18.md`、`docs/l6/conformance-expansion-2026-12-18.md`、`docs/l6/dap-pointer-to-pointer-2026-12-18.md`、`docs/l6/vec-insert-remove-2026-12-18.md`、`docs/l6/vec-clear-free-owned-2026-12-18.md`、`docs/l6/vec-owned-elements-2026-12-18.md`、`docs/l6/vec-index-refs-2026-12-18.md`、`docs/l6/vec-index-2026-12-18.md`、`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/*-2026-12-17.md`；历史：`21` 章 §162–§226
- 门：`scripts\check.cmd`（基线 **1311 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15；新增 DAP 辅助函数也要加，否则 Linux musl 交叉 check 失败）；Defender 误报 Man 生成的 `a.out` 见 P-16；`TEMP` 不得为中文/含空格路径（QEMU boot 串口为空）；测试/源码注释以 `/// + ...` 开头会被 clippy 当 markdown 列表续行（`doc_lazy_continuation`）；**改 EBNF 必须同步回填 05 §4.1.1 副本**（`grammar_contract` 测试校验）；**`==` 允许范围要分胖瘦引用**（`&str` 内容、`&[T]`/`&dyn` 拒绝、薄引用地址）；**`assert_eq`/`assert_ne` 的 `&str` 也不能落到 `Binary`**（用 `StrEq`）。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–239 轮全绿（220 首次红→修复后绿）；`d76a69a` CI `50297512468` **全绿**；Rust 固定 1.100.1。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`d76a69a` run `50297512508` **success**（dev-latest 173,553,678 B）；`bc6ae4d` run `50293108032` success（dev-latest 173,550,017 B）；`00a6bfd` run `50288803958` success（173,549,851 B）；`0805f98` run `50060424199` failure（未替换）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond[, msg])`（BI-26）、`assert_eq(a, b[, msg])`（BI-27；**240 起含 `&str`/`&mut str` 内容与 `&String` 隐式**）、`assert_ne(a, b[, msg])`（BI-28；233/240）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211）、`--shuffle[=<种子>]`（218）；**未做**：`String` 值/聚合/枚举/数组/切片断言、断言宏/格式化消息模板、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针地址、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 元素（前 8；238 起标量指针元素自动解引用）、嵌套 `Vec<Vec<T>>`/`Vec<Struct>`、固定数组（≤32 全字段；>32 前 32；`a[≥32]` 报错）、枚举变体+payload、`evaluate` 成员/下标路径、`evaluate *p`（221 标量+聚合/枚举/String/Vec；222 路径目标；228 连续 `*` 前缀逐层 `**pp`；231 括号解引用接成员 `(*pp).x`、路径指针自动解一层 `p.x`/`h.p.x`/`*h.p.x`、`*p + 1` 标量组合；235 复合指针算术 `(*pp).x + 1`/`(*pp).x * 2 + 1`/`(*pp).x + *q`、`*p + *q`/`*p * *q`/`*p == *q`）、`Vec<&str>`/`Vec<&[T]>`（217）、`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>`（220）、自引用结构体指针真实 DIE（222）、指针链真实 DIE（228）；非 ASCII 错误不崩溃。
- DAP 未做：`Vec<*const *const T>` 自动解引用、`*p.f()`/方法调用、`(*p + 1)` 括号内表达式、`*p + 1 + *q`、`*p + 2 * 3`、`*p + (*pp).x`、`Vec` 各层前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 闭包未验证、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全（`new/with_capacity/len/push/pop/get/set/clear/free/insert/remove/capacity/reserve/shrink_to_fit`）+ **`v[a..b]` 切片**（237；仅 Copy 元素、`&[T]` 视图、`a<=b<=len` 否则 trap）；下标（223 值、224 `&Vec`/`&mut Vec`；仅 Copy 元素、`usize`、越界 trap）；owned 元素（225/226/227/234/236）；显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、`&mut String as &mut str`（232）、实参隐式 `&String`/`&mut String`→`&str`（210）、构造器字段隐式（212）、内建 `&str` 形参隐式（213）、数组字面量按期望类型（214）、`Vec` 元素实参隐式（215）、`&mut str` 形参实参（232）；**`&str`/`&mut str` 内容 `==`/`!=`（239）；`&[T]`/`&dyn` 胖引用 `==` 拒绝（239）；`assert_eq`/`assert_ne` `&str` 内容断言（240）**；`==`/`!=` 只允许标量/裸指针/薄引用/函数指针（208+239）；`&Vec`/`&mut [T]` 切片、`vec_iter`/`try_reserve`、`String`/聚合 `==`、`str` 排序/切片、`&String`/`&[u8]` 等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- 借用：v1 词法借用（无 NLL）；237 起 Vec 内建读写检查 + `for` 迭代器 `<for-iter>`；切片/`&v` 借用活到作用域结束。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4 + 目标 QEMU 6 次；语法契约 rules 64 / decisions 12 / samples 26；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–240 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 240 轮）

- 代码：`d76a69a`（`crates/l-hir/src/check.rs`、`crates/l-mir/src/lower.rs`、`crates/lanc/tests/checks.rs`、`crates/lanc/tests/test_cmd.rs`、`docs/l6/lanc-test-assert-str-2026-12-18.md`）；规范：03 章 BI-27/BI-28、手册附录 C/`lanc test` 行；证据 `docs/l6/lanc-test-assert-str-2026-12-18.md`、21 §226。
- 本地门：exit 0 / **1311** / 93 result 行 / 诊断码 99 / 全门 673.7s（含 Linux musl 交叉 check）；conformance 13 / 94.35s；探针 8 / 3.05s；DAP 31 / 12.09s；test_cmd 17 / 12.01s；checks 343 + 1 ignored / 162.95s；**门后孤儿 0**；clippy 0。
- 报告：首跑 13 / 107.49s / 探针 3.10s / wall 113.76s；收口重跑 13 / 107.87s / 探针 3.12s / wall 114.60s / commit `d76a69a`；groups 226/226 / ELF true / grammar 4。
- CI/release：`d76a69a` CI `50297512468` **success**（Windows 1311 + Ubuntu），release `50297512508` **success**（dev-latest 173,553,678 B）。
- 账本：项目 **98/100**；目标 8/10；自动轮次运行中（剩 2 轮：241–242）；下一轮第 241 轮 = 99/100、目标 9/10。
