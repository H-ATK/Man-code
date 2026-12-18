# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 233 轮已收口**（项目 **91/100**；目标第 **1/10** 轮；用户“继续。并每轮结束后自动下一轮。优先修理待修清单任务”续期 **90→100** 并解除暂停；自动轮次运行中；剩 9 轮：234–242）。
> 100 轮收口审计待第 242 轮；90 轮审计：`docs/l9.5/final-audit-2026-12-18-90.md`（80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 另：2026-12-18 并行新增 `docs/strategy/man-language-family-platform-plan.md`（`3917d3a`，语言族平台长期计划，**非 Gate-L 阻塞项**）——不覆盖、不回滚。

## 一、当前进行到哪一步

- **第 233 轮**（项目 **91/100**；目标 **1/10**）：**`assert_ne(a, b[, msg])`（BI-28）**——按待修清单 / 90 轮审计“`lanc test` 剩余”补。
  - `assert_ne(a, b)`：两侧须同类型标量（整数/浮点/bool/char）、各求值一次；不等→继续不打印；相等→panic；host 失败先打印 `assert_ne 失败: left = <a>, right = <b>\n` 再 panic；freestanding 不打印；
  - `assert_ne(a, b, msg)`：可选第 3 参 `&str`（`&String`/`&mut String` 隐式转；类型不符 `E-TYPE-MISMATCH` “`assert_ne` 的消息需要 `&str`”）；失败打印 `assert_ne 失败: <msg>; left = <a>, right = <b>\n`；不等不打印；
  - 类型不一致 `E-TYPE-MISMATCH`（“`assert_ne` 两侧”）；非标量 `E-UNSUPPORTED`；arity 2/3 否则 `E-CALL-ARITY`；普通内建函数 **BI-28**（非关键字）；`assert`/`assert_eq` 行为不变；
  - 实现：`hir.rs` `Callee::AssertNe`；`resolve.rs` `"assert_ne"`；`check.rs` 臂（arity/类型/标量/可选消息）；`lower.rs` `assert_eq_failure_parts` → `assert_cmp_failure_parts(label, …)`；`HirCallee::AssertNe` 先算 `a == b`、`SwitchInt` eq==0→next 否则 fail、fail 块 host 打印+`Panic`+`Unreachable`；
  - 回归 `checks.rs::assert_ne_builtin_passes_panics_and_checks`（新）：通过（i64/f64/bool/char/带消息/`&String` 消息）；`assert_ne(1,1)`→exit 9+`assert_ne 失败: left = 1, right = 1`；`assert_ne(3,3,"should differ")`→exit 9+`assert_ne 失败: should differ; left = 3, right = 3`；三类负例；`test_cmd.rs::lanc_test_assert_ne_reports_pass_and_fail`（新）：`#[test] pass_ne`/`fail_ne`/`fail_ne_msg` → `FAILED (exit 9)`、两侧值/消息、`1 passed; 2 failed`、通过不打印；
  - checks 337→**338**、test_cmd 15→**16**、全仓 1301→**1303**（dap 29、conformance 13 不变）；诊断码 99 不变；03 章 BI-28/18 章 §7/手册附录 C 更新；
  - **本地门**：exit 0 / **1303** / 93 行 / **813.7s**（本轮机器较慢；含 Linux musl 交叉 check）；conformance 13 / 240.52s；探针 8 / 15.61s；DAP 29 / 9.13s；test_cmd 16 / 31.35s；checks 338+1 ignored / 162.35s；**门后孤儿 0**；
  - **CI/release**：release run `50262732078` **success**（dev-latest Linux full **173,540,099 B**，digest `6c7b479d...` 与 SHA256SUMS-linux 一致）；CI run `50262732119` **success**（Windows 1303 项全过 + Ubuntu 绿）。
- 报告：首跑（`3917d3a`）13 / 157.17s / 探针 11.21s / wall 171.03s；**收口重跑（`5185a4b`）13 / 102.32s / 探针 2.95s / wall 108.46s**；groups 226/226 / ELF true / grammar 4。
- 证据：`docs/l6/lanc-test-assert-ne-2026-12-18.md`、21 §219；代码基线 `5185a4b`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24/GAP-25 未关闭。
- 账本：项目已用 **91/100**（剩 9 轮：234–242）；目标 1/10（剩 9 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：字符串/聚合/枚举比较断言（`assert`/`assert_eq`/`assert_ne` 仍仅标量）；断言宏/格式化消息（`assert(cond, "x = @{x}")` 不支持）；`lanc test` 参数化/跨文件 fixture/`--fail-fast`；用户自写 `loop {}` handler 仍等超时；DAP 剩余（`(*pp).x + 1`/`*p + *q`/`*p.f()`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机）；`&&Vec<T>`/`Vec` 切片 `v[a..b]`/`vec_iter`/`vec_reserve`/`vec_get` owned；聚合 `==`；`str` 写入/比较；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 234 轮起，继续优先待修清单）

1. CI run `50262732119`（`5185a4b`）已确认 **success**（Windows 1303 + Ubuntu）；release `50262732078` **success**；直接开始第 234 轮。
2. **待修主线（剩 9 轮：234–242，优先待修清单）**：
   - **`lanc test` 剩余**：字符串/聚合/枚举比较断言（需与聚合 `==` 设计一致）、断言宏/格式化消息、参数化、跨文件 fixture、`--fail-fast`；
   - **`Vec` 后续**：`&&Vec<T>` 下标、`Vec` 切片 `v[a..b]`、`vec_iter`、`vec_reserve`/`with_capacity`/`shrink_to_fit`、`vec_get` owned 设计、`&mut Vec` 自动解引用、`vec_clear`/`vec_free` 特殊元素析构语义专门验证；
   - **DAP 剩余**：`(*pp).x + 1`/`*p + *q`/`*p.f()`、`Vec<*const T>` 元素自动解引用、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧、pause、跨平台/裸机、`&mut str` 显示；
   - **编译器/语言**：聚合/枚举/字符串 `==` 语义；`str` 写入/比较；`&mut [T]` 类似 unsizing；其它胖引用转换；**元组字面量语法不存在**（如需先登记设计）；
   - **P0**：GAP-03/07/25 收口（真实硬件/多核、地址空间/syscall/UserPtr、parser 等价性/Linux 全量/独立评审）；
   - **GL-11** 各项（编译期/静态/位域/const 泛型、NLL、`Box`/`HashMap`/完整 std/async、真机/性能/独立验证、SMP/Cap/FFI/Drop）；
   - **资产/平台**：Windows full/portable/deb 更新、Linux 全量（OQ-U-01）、真机、独立评审。
3. 每轮收尾仍按既有纪律：`scripts\check.cmd` 绿（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 保 UTF-8 BOM）→ 更新 manifest/HANDOFF/待修/`17`/`22`/`21`/`AGENTS.md` → `sync-workspace.ps1` → `同步AI规则.ps1` → 代码/规则/文档/`docs_commit` 提交 → push → 验证 `HEAD==origin/main`、镜像 `-Check`、门后孤儿 0 → 覆盖本文件。
4. 并行 AI 提醒：同步前先核对 `git log`/`git status`，不要覆盖/回滚；桌面与镜像一致。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-90.md`（100 轮待 242）、`final-audit-2026-12-18-80.md`、`final-audit-2026-12-17-70.md`、`-60.md`、`final-audit-2026-12-16-50.md`；DAP/测试/编译器证据：`docs/l6/lanc-test-assert-ne-2026-12-18.md`、`docs/l6/mut-str-target-2026-12-18.md`、`docs/l6/dap-compound-pointer-2026-12-18.md`、`docs/l6/lanc-test-assert-messages-2026-12-18.md`、`docs/l6/conformance-expansion-2026-12-18.md`、`docs/l6/dap-pointer-to-pointer-2026-12-18.md`、`docs/l6/vec-insert-remove-2026-12-18.md`、`docs/l6/vec-clear-free-owned-2026-12-18.md`、`docs/l6/vec-owned-elements-2026-12-18.md`、`docs/l6/vec-index-refs-2026-12-18.md`、`docs/l6/vec-index-2026-12-18.md`、`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/*-2026-12-17.md`；历史：`21` 章 §162–§219
- 门：`scripts\check.cmd`（基线 **1303 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 Man 生成的 `a.out` 见 P-16；`TEMP` 不得为中文/含空格路径（QEMU boot 串口为空）。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–232 轮全绿（220 首次红→修复后绿）；`5185a4b` CI `50262732119` **全绿**；Rust 固定 1.100.1。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`5185a4b` run `50262732078` **success**（dev-latest 173,540,099 B）；`85c9fa6` run `50235542249` success（173,540,552 B）；`0805f98` run `50060424199` failure（未替换）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond[, msg])`（BI-26）、`assert_eq(a, b[, msg])`（BI-27；同类型标量；219 两侧值；230 自定义 `&str` 消息）、`assert_ne(a, b[, msg])`（**BI-28**；233）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211）、`--shuffle[=<种子>]`（218）；**未做**：字符串/聚合/枚举比较、断言宏/格式化消息、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针地址、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 元素（前 8）、嵌套 `Vec<Vec<T>>`/`Vec<Struct>`、固定数组（≤32 全字段；>32 前 32；`a[≥32]` 报错）、枚举变体+payload、`evaluate` 成员/下标路径、`evaluate *p`（221 标量+聚合/枚举/String/Vec；222 路径目标；228 连续 `*` 前缀逐层 `**pp`；231 括号解引用接成员 `(*pp).x`、路径指针自动解一层 `p.x`/`h.p.x`/`*h.p.x`、`*p + 1` 标量组合）、`Vec<&str>`/`Vec<&[T]>`（217）、`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>`（220）、自引用结构体指针真实 DIE（222）、指针链真实 DIE（228）；非 ASCII 错误不崩溃。
- DAP 未做：`(*pp).x + 1`/`*p + *q`/`*p.f()` 更复杂组合、`Vec<*const T>` 元素自动解引用、`Vec` 各层前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 闭包未验证、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全（`new/len/push/pop/get/set/clear/free/insert/remove`）；下标（223 值、224 `&Vec`/`&mut Vec`；仅 Copy 元素、`usize`、越界 trap）；owned 元素（225/226/227）；显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、`&mut String as &mut str`（232）、实参隐式 `&String`/`&mut String`→`&str`（210）、构造器字段隐式（212）、内建 `&str` 形参隐式（213）、数组字面量按期望类型（214）、`Vec` 元素实参隐式（215）、`&mut str` 形参实参（232）；`==`/`!=` 只允许标量/裸指针/引用/函数指针（208）；`Vec` 切片/`vec_iter`、`str` 写入、`&String as &dyn Trait`/`&[u8]` 等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4 + 目标 QEMU 6 次；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–233 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 233 轮）

- 代码：`5185a4b`（`crates/l-hir/src/hir.rs`/`resolve.rs`/`check.rs`、`crates/l-mir/src/lower.rs`、`crates/lanc/tests/checks.rs`、`crates/lanc/tests/test_cmd.rs`、`docs/l6/lanc-test-assert-ne-2026-12-18.md`）；规范：03 章 BI-28/18 章 §7/手册附录 C；证据 `docs/l6/lanc-test-assert-ne-2026-12-18.md`、21 §219。
- 本地门：exit 0 / **1303** / 93 result 行 / 诊断码 99 / 全门 813.7s（含 Linux musl 交叉 check）；conformance 13 / 240.52s；探针 8 / 15.61s；DAP 29 / 9.13s；test_cmd 16 / 31.35s；checks 338 + 1 ignored / 162.35s；**门后孤儿 0**。
- 报告：首跑 13 / 157.17s / 探针 11.21s / wall 171.03s；收口重跑 13 / 102.32s / 探针 2.95s / wall 108.46s / commit `5185a4b`；groups 226/226 / ELF true / grammar 4。
- CI/release：`5185a4b` CI `50262732119` **success**（Windows 1303 + Ubuntu），release `50262732078` **success**（dev-latest 173,540,099 B）。
- 账本：项目 **91/100**；目标 1/10；自动轮次运行中（剩 9 轮：234–242）；下一轮第 234 轮 = 92/100、目标 2/10。
