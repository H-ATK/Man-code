# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 230 轮已收口**（项目 **88/90**；目标第 **8/10** 轮；2026-12-18 用户“继续并每轮结束后自动下一轮”续期 80→90；自动轮次运行中）。
> 下一轮：**第 231 轮 = 89/90、目标 9/10**；剩 2 轮（231–232）。
> 80 轮审计：`docs/l9.5/final-audit-2026-12-18-80.md`。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 230 轮**（项目 **88/90**；目标 **8/10**）：**`assert` / `assert_eq` 自定义消息**。
  - `assert(cond, msg)`：`msg: &str`（`&String`/`&mut String` 隐式转；类型不符 `E-TYPE-MISMATCH` “`assert` 的消息需要 `&str`”）；真→继续不打印；假→host 先打印 `assert 失败: <msg>\n` 再 panic；freestanding 不打印；
  - `assert_eq(a, b, msg)`：两侧同类型标量 + `msg: &str`；相等不打印；不等→host 先打印 `assert_eq 失败: <msg>; left = <a>, right = <b>\n` 再 panic；2 参 `assert_eq` 原格式不变；1 参 `assert` 原行为不变；
  - arity：`assert` 1/2、`assert_eq` 2/3，否则 `E-CALL-ARITY`（保留“需要 2 个参数”措辞）；
  - 实现：`check.rs` 两臂（arity + 消息参 infer/coerce/expect）；`lower.rs` `assert_eq_failure_parts(..., msg: Option<Operand>)`、新增 `assert_failure_parts`、Assert 有消息时自建 fail/next 块（host Print+Panic+Unreachable）、AssertEq 取 `lowered.get(2)`；
  - 回归 `checks.rs::assert_and_assert_eq_optional_messages`（新）：带消息通过不打印；`assert(2<1, &s)`→exit 9 + `assert 失败: why`；`assert_eq(3,4,"counts differ")`→exit 9 + `assert_eq 失败: counts differ; left = 3, right = 4`；`--check` 消息类型错/4 参错；`test_cmd.rs::lanc_test_assert_custom_messages`（新）：`#[test] pass_msg`/`fail_assert`/`fail_assert_eq` → `assert 失败: bad state`、`assert_eq 失败: mismatch!; left = 1, right = 2`、`1 passed; 2 failed`；通过不打印；`--filter pass_msg` 无 `失败:`；
  - checks 335→**336**、test_cmd 14→**15**、全仓 1297→**1299**；03 章 BI-26/BI-27、手册附录 C/`lanc test` 行更新；
  - **本地门**：exit 0 / **1299** / 93 行 / **654.3s**（含 Linux musl 交叉 check）；conformance 13 / 110.91s；探针 8 / 3.14s；DAP 28 / 12.43s；test_cmd 15 / 7.30s；checks 336+1 ignored / 163.55s；**门后孤儿 0**；
  - **CI/release**：release run `50228695805` **success**（dev-latest Linux full **173,538,877 B**，digest `f7966989...` 与 SHA256SUMS-linux 一致）；CI run `50228695597` **success**（Windows 1299 项全过 + Ubuntu 绿）。
- 报告：首跑（`a204712`）13 / 105.8s / 探针 3.49s / wall 111.8s；**收口重跑（`89c67c6`）13 / 109.05s / 探针 3.62s / wall 114.87s**；groups 226/226 / ELF true / grammar 4。
- 证据：`docs/l6/lanc-test-assert-messages-2026-12-18.md`、21 §216；代码基线 `89c67c6`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24/GAP-25 未关闭。
- 账本：项目已用 88/90（剩 2 轮：231–232）；目标 8/10（剩 2 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：`assert_ne`；字符串/聚合/枚举比较断言；断言宏/格式化消息（`assert(cond, "x = @{x}")` 不支持）；消息仅 `&str`；`lanc test` 参数化/跨文件 fixture/`--fail-fast`；DAP 复合表达式/`Vec` 各层/CFI/多帧/pause；`&&Vec<T>` 下标；`Vec` 切片 `v[a..b]`/`vec_iter`/`vec_reserve`；`vec_get` owned；聚合 `==`；`&mut str`；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 231 轮）

1. CI run `50228695597`（`89c67c6`）已确认 **success**（Windows 1299 + Ubuntu）；release `50228695805` **success**；直接开始第 231 轮。
2. **继续待修主线**（剩 2 轮：231–232）：
   - 断言/测试：`assert_ne`、字符串/聚合比较断言（需与 `==` 语义一起考虑）、跨文件 fixture/参数化；
   - DAP：`(*pp).x`/`*p + 1`/`*h.p.x` 复合表达式、`Vec` 各层前 8 项、payload 仅一层、>32 数组后段、CFI/多帧、pause、跨平台；
   - `Vec` 后续：`&&Vec<T>` 下标、`Vec` 切片 `v[a..b]`、`vec_iter`、`vec_get` owned 设计、`vec_reserve`/`shrink_to_fit`、`vec_clear`/`vec_free` 特殊元素析构语义审计；
   - 编译器：聚合/枚举/字符串 `==` 语义；`&mut str` 目标；其它胖引用转换；
   - P0 GAP-03/07/25、GAP-25 收尾、GL-11、Linux 全量/真机/独立评审、Windows 资产（仍 2026-12-12 旧包）。
3. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 必须保 UTF-8 BOM）；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`、必要时 `KNOWN_PITFALLS.md`。
   - 注意**并行 AI**：可能同时改文档并提交；同步前先核对（`git log`/`git status`），不要覆盖/回滚；桌面与镜像一致。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。
4. **额度**：续期 80→90；当前 88/90；剩 2 轮（231–232）；到 90 轮或真实阻塞再停。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-80.md`、`final-audit-2026-12-17-70.md`、`-60.md`、`final-audit-2026-12-16-50.md`；DAP/测试/编译器证据：`docs/l6/lanc-test-assert-messages-2026-12-18.md`、`docs/l6/conformance-expansion-2026-12-18.md`、`docs/l6/dap-pointer-to-pointer-2026-12-18.md`、`docs/l6/vec-insert-remove-2026-12-18.md`、`docs/l6/vec-clear-free-owned-2026-12-18.md`、`docs/l6/vec-owned-elements-2026-12-18.md`、`docs/l6/vec-index-refs-2026-12-18.md`、`docs/l6/vec-index-2026-12-18.md`、`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/slice-cast-2026-12-17.md`、`docs/l6/string-ref-cast-2026-12-17.md`、`docs/l6/equality-types-2026-12-17.md`、`docs/l6/dap-nested-vec-2026-12-17.md`、`docs/l6/string-arg-coercion-2026-12-17.md`、`docs/l6/lanc-test-auto-panic-2026-12-17.md`、`docs/l6/ctor-string-coercion-2026-12-17.md`、`docs/l6/builtin-str-coercion-2026-12-17.md`、`docs/l6/array-str-coercion-2026-12-17.md`、`docs/l6/vec-str-coercion-2026-12-17.md`、`docs/l6/dap-pointer-deref-2026-12-17.md`、`docs/l6/dap-vec-str-refs-2026-12-17.md`、`docs/l6/lanc-test-shuffle-2026-12-17.md`、`docs/l6/lanc-test-assert-eq-message-2026-12-17.md`、`docs/l6/dap-vec-aggregate-refs-2026-12-17.md`、`docs/l6/dap-aggregate-pointer-die-2026-12-17.md`、`docs/l6/dap-self-ref-pointer-path-deref-2026-12-18.md`；历史：`21` 章 §162–§216
- 门：`scripts\check.cmd`（基线 **1299 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 Man 生成的 `a.out` 见 P-16；`TEMP` 不得为中文/含空格路径（QEMU boot 串口为空）。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–229 轮全绿（220 首次红→修复后绿）；`89c67c6` CI `50228695597` **全绿**；Rust 固定 1.100.1。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`89c67c6` run `50228695805` **success**（dev-latest 173,538,877 B）；`223ca65` run `50225372188` success（173,537,328 B）；`0805f98` run `50060424199` failure（未替换）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond[, msg])`（BI-26）、`assert_eq(a, b[, msg])`（BI-27；同类型标量；**219 轮起失败先打印两侧值；230 轮起可选 `&str` 自定义消息**）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211 轮）、`--shuffle[=<种子>]`（218 轮）；**未做**：`assert_ne`、字符串/聚合/枚举比较、断言宏/格式化消息、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针地址、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 元素（前 8）、嵌套 `Vec<Vec<T>>`/`Vec<Struct>`、固定数组（≤32 全字段；>32 前 32；`a[≥32]` 报错）、枚举变体+payload、`evaluate` 成员/下标路径、`evaluate *p`（**221 轮起标量+聚合/枚举/String/Vec；222 轮起路径目标；228 轮起连续 `*` 前缀逐层 `**pp`**）、`Vec<&str>`/`Vec<&[T]>`（217）、`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>`（220）、自引用结构体指针真实 DIE（222：`Node.next`=`Node *`）、指针链真实 DIE（228：`i64 *`→`i64 **`）；非 ASCII 错误不崩溃。
- DAP 未做：`(*pp).x`/`*p + 1`/`*h.p.x` 复合表达式、`Vec<*const T>` 元素自动解引用、`Vec` 各层前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 闭包未验证、payload 不可表示字段（结构体 partial 已做）、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全（`new/len/push/pop/get/set/clear/free/insert/remove`）；下标（223 值、224 `&Vec`/`&mut Vec`；仅 Copy 元素、`usize`、越界 trap）；owned 元素（225 `vec_get` 非 Copy 拒绝、`vec_set` 析构旧值、`vec_pop` move；226 `vec_clear`/`vec_free` 逐个析构；227 `vec_insert`/`vec_remove` memmove + move 安全）；显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、实参隐式 `&String`/`&mut String`→`&str`（210）、构造器字段隐式（212）、内建 `&str` 形参隐式（213）、数组字面量按期望类型（214）、`Vec` 元素实参隐式（215）已支持；`==`/`!=` 只允许标量/裸指针/引用/函数指针（208）；`Vec` 切片/`vec_iter`、`&mut str` 目标、`&String as &dyn Trait`/`&[u8]` 等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4 + 目标 QEMU 6 次；**GAP-25 未关闭**（parser 完整等价性/Linux 全量/真机/独立评审/H2 扩量未做）。
- 测试孤儿：第 189 轮根因已修；第 189–230 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 230 轮）

- 代码：`89c67c6`（`crates/l-hir/src/check.rs`、`crates/l-mir/src/lower.rs`、`crates/lanc/tests/checks.rs`、`crates/lanc/tests/test_cmd.rs`、`docs/l6/lanc-test-assert-messages-2026-12-18.md`、`docs/manual/00-零基础教程.md`）；03 章 BI-26/BI-27；证据 `docs/l6/lanc-test-assert-messages-2026-12-18.md`、21 §216。
- 本地门：exit 0 / **1299** / 93 result 行 / 诊断码 99 / 全门 654.3s（含 Linux musl 交叉 check）；conformance 13 / 110.91s；探针 8 / 3.14s；DAP 28 / 12.43s；test_cmd 15 / 7.30s；checks 336 + 1 ignored / 163.55s；**门后孤儿 0**。
- 报告：首跑 13 / 105.8s / 探针 3.49s / wall 111.8s；收口重跑 13 / 109.05s / 探针 3.62s / wall 114.87s / commit `89c67c6`；groups 226/226 / ELF true / grammar 4。
- CI/release：`89c67c6` CI `50228695597` **success**（Windows 1299 + Ubuntu），release `50228695805` **success**（dev-latest 173,538,877 B）。
- 账本：项目已用 **88/90**（剩 2）；目标 8/10（剩 2）；下一轮第 231 轮 = 89/90、目标 9/10。
