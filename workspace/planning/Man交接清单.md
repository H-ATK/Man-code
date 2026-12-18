# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 236 轮已收口**（项目 **94/100**；目标第 **4/10** 轮；自动轮次运行中；剩 6 轮：237–242）。
> 100 轮收口审计待第 242 轮；90 轮审计：`docs/l9.5/final-audit-2026-12-18-90.md`（80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 另：2026-12-18 并行新增 `docs/strategy/man-language-family-platform-plan.md`（`3917d3a`，语言族平台长期计划）、`63ca2bf` 办公优先路线（P-O）、`379b880` P-O 办公预览首批验收矩阵（20 项）——**均非 Gate-L 阻塞项**，不覆盖、不回滚。

## 一、当前进行到哪一步

- **第 236 轮**（项目 **94/100**；目标 **4/10**）：**`vec_with_capacity(n) -> Vec<T>`**——按待修清单 / 90 轮审计“Vec 后续”补（234 轮已有 capacity/reserve/shrink）。
  - 返回 `{ptr, len=0, cap=n}`；`T` 由**期望类型**决定（无上下文 → `E-INFER-AMBIGUOUS`“无法推断 `Vec<T>` 的元素类型：需要类型上下文”）；`n` 须 `usize`（类型不符 `E-TYPE-MISMATCH`“vec_with_capacity 的容量”）；arity 1（`E-CALL-ARITY`）；
  - `n == 0` → 不分配（`{null,0,0}`，同 `vec_new()`）；`n > 0` → `malloc(n*size)`；`n > usize::MAX/size`（`n*size` 溢出）或 `malloc` 失败 → panic；可能分配 → CS 内 `E-CS-EFFECT`（点名 `vec_with_capacity`）；
  - 与其它 Vec 操作全兼容：`vec_push` 不增长直到 `len==cap`；`vec_capacity` 初始 n；`vec_reserve`/`vec_shrink_to_fit`/`vec_len`/`vec_pop`/`vec_clear`/`vec_free` 正常；Copy/owned 均可；诊断码 99 不变；
  - 实现：`hir.rs` `VecBuiltin::WithCapacity`；`resolve.rs`；`check.rs` 臂（arity、`infer(Some(usize))`+`expect`、结果类型取期望 `Vec<T>`）；`mir.rs` `Rvalue::VecWithCapacity { n, elem, ty }`；`lower.rs`；`verify.rs` 返回 `ty`/used locals `n`/CS 效果；`dce/print/l-borrow check/move_check`；`emit.rs` 收集 `with_caps` 生成 `@__man_vec_with_capacity_<id>(i64 %n) -> {ptr,i64,i64}`（n==0 → zeroinitializer；溢出/OOM → panic；成功 `{buf,0,n}`）；
  - 回归 `checks.rs::vec_with_capacity_runs_and_rules`（新）：Copy `Vec<i64>` cap 8 → push 3 → shrink → cap 3；空 0 → push 1 → cap 4；Owned `Vec<String>` cap 4 → push 2 → reserve(10) → cap 16 → shrink → cap 2 → pop 长度 3/2；输出 `copy 8 3 3 | empty 0 4 | owned 4 16 2 3 2`（exit 0）；`--check` 推断/类型/arity/CS 四类负例；
  - checks 339→**340**、全仓 1305→**1306**（dap 30、test_cmd 16、conformance 13 不变）；13 章 §13.4、手册 `Vec` 列表/规则更新；
  - **本地门**：exit 0 / **1306** / 93 行 / **644.5s**（含 Linux musl 交叉 check）；conformance 13 / 99.50s；探针 8 / 2.88s；DAP 30 / 10.46s；test_cmd 16 / 5.64s；checks 340+1 ignored / 163.63s；**门后孤儿 0**；clippy 0；
  - **CI/release**：CI run `50277516290` **success**（Windows 1306 + Ubuntu），release run `50277516432` **success**（dev-latest 173,547,054 B，digest `1edaf211...` 与 SHA256SUMS-linux 一致）。
- 报告：首跑（`379b880`）13 / 99.76s / 探针 2.90s / wall 106.5s；**收口重跑（`2e21e32`）13 / 94.19s / 探针 2.84s / wall 99.47s**；groups 226/226 / ELF true / grammar 4。
- 证据：`docs/l6/vec-with-capacity-2026-12-18.md`、21 §222；代码基线 `2e21e32`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24/GAP-25 未关闭。
- 账本：项目已用 **94/100**（剩 6 轮：237–242）；目标 4/10（剩 6 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：`try_reserve`/`drain`/`retain`/`iter`；`Vec` 切片 `v[a..b]`、`&&Vec<T>` 下标、`&mut Vec<T>` 内建自动解引用、`vec_get` owned 设计、`Vec::with_capacity` 方法形式；`n*size` 溢出按 64 位 `usize::MAX/size` 静态界（32 位目标未专项）；OOM 为 panic；`vec_clear`/`vec_free` 特殊元素析构未专门验证；DAP 剩余（`*p.f()`/方法调用、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、`Vec<*const T>` 元素自动解引用）；`lanc test` 字符串/聚合比较断言、断言宏、参数化、跨文件 fixture；`str` 写入/比较；聚合 `==`；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 237 轮起，继续优先待修清单）

1. CI run `50277516290`（`2e21e32`）已确认 **success**（Windows 1306 + Ubuntu）；release `50277516432` **success**；直接开始第 237 轮。
2. **待修主线（剩 6 轮：237–242，优先待修清单）**：
   - **`Vec` 后续**：`Vec` 切片 `v[a..b]`、`&&Vec<T>` 下标、`vec_iter`、`vec_get` owned 设计、`&mut Vec` 内建自动解引用、`vec_clear`/`vec_free` 特殊元素析构语义专门验证、`try_reserve`/`drain`/`retain`；
   - **`lanc test` 剩余**：字符串/聚合/枚举比较断言（需与聚合 `==` 设计一致）、断言宏/格式化消息、参数化、跨文件 fixture、`--fail-fast`；
   - **DAP 剩余**：`*p.f()`/方法调用、`(*p + 1)`、`*p + 1 + *q`、`Vec<*const T>` 元素自动解引用、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧、pause、跨平台/裸机、`&mut str` 显示；
   - **编译器/语言**：聚合/枚举/字符串 `==` 语义；`str` 写入/比较；`&mut [T]` 类似 unsizing；其它胖引用转换；**元组字面量语法不存在**（如需先登记设计）；
   - **P0**：GAP-03/07/25 收口（真实硬件/多核、地址空间/syscall/UserPtr、parser 等价性/Linux 全量/独立评审）；
   - **GL-11** 各项（编译期/静态/位域/const 泛型、NLL、`Box`/`HashMap`/完整 std/async、真机/性能/独立验证、SMP/Cap/FFI/Drop）；
   - **资产/平台**：Windows full/portable/deb 更新、Linux 全量（OQ-U-01）、真机、独立评审。
3. 每轮收尾仍按既有纪律：`scripts\check.cmd` 绿（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 保 UTF-8 BOM）→ 更新 manifest/HANDOFF/待修/`17`/`22`/`21`/`AGENTS.md` → `sync-workspace.ps1` → `同步AI规则.ps1` → 代码/规则/文档/`docs_commit` 提交 → push → 验证 `HEAD==origin/main`、镜像 `-Check`、门后孤儿 0 → 覆盖本文件。
4. 并行 AI 提醒：同步前先核对 `git log`/`git status`，不要覆盖/回滚；桌面与镜像一致。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-90.md`（100 轮待 242）、`final-audit-2026-12-18-80.md`、`final-audit-2026-12-17-70.md`、`-60.md`、`final-audit-2026-12-16-50.md`；DAP/测试/编译器证据：`docs/l6/vec-with-capacity-2026-12-18.md`、`docs/l6/dap-pointer-arithmetic-2026-12-18.md`、`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、`docs/l6/lanc-test-assert-ne-2026-12-18.md`、`docs/l6/mut-str-target-2026-12-18.md`、`docs/l6/dap-compound-pointer-2026-12-18.md`、`docs/l6/lanc-test-assert-messages-2026-12-18.md`、`docs/l6/conformance-expansion-2026-12-18.md`、`docs/l6/dap-pointer-to-pointer-2026-12-18.md`、`docs/l6/vec-insert-remove-2026-12-18.md`、`docs/l6/vec-clear-free-owned-2026-12-18.md`、`docs/l6/vec-owned-elements-2026-12-18.md`、`docs/l6/vec-index-refs-2026-12-18.md`、`docs/l6/vec-index-2026-12-18.md`、`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/*-2026-12-17.md`；历史：`21` 章 §162–§222
- 门：`scripts\check.cmd`（基线 **1306 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 Man 生成的 `a.out` 见 P-16；`TEMP` 不得为中文/含空格路径（QEMU boot 串口为空）；测试/源码注释以 `/// + ...` 开头会被 clippy 当 markdown 列表续行（`doc_lazy_continuation`）。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–235 轮全绿（220 首次红→修复后绿）；`2e21e32` CI `50277516290` **全绿**；Rust 固定 1.100.1。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`2e21e32` run `50277516432` **success**（dev-latest 173,547,054 B）；`d7a379f` run `50272728888` success（dev-latest 173,541,781 B）；`e4d43b5` run `50267480421` success（173,542,802 B）；`0805f98` run `50060424199` failure（未替换）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond[, msg])`（BI-26）、`assert_eq(a, b[, msg])`（BI-27）、`assert_ne(a, b[, msg])`（BI-28；233）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211）、`--shuffle[=<种子>]`（218）；**未做**：字符串/聚合/枚举比较、断言宏/格式化消息、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针地址、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 元素（前 8）、嵌套 `Vec<Vec<T>>`/`Vec<Struct>`、固定数组（≤32 全字段；>32 前 32；`a[≥32]` 报错）、枚举变体+payload、`evaluate` 成员/下标路径、`evaluate *p`（221 标量+聚合/枚举/String/Vec；222 路径目标；228 连续 `*` 前缀逐层 `**pp`；231 括号解引用接成员 `(*pp).x`、路径指针自动解一层 `p.x`/`h.p.x`/`*h.p.x`、`*p + 1` 标量组合；235 复合指针算术 `(*pp).x + 1`/`(*pp).x * 2 + 1`/`(*pp).x + *q`、`*p + *q`/`*p * *q`/`*p == *q`）、`Vec<&str>`/`Vec<&[T]>`（217）、`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>`（220）、自引用结构体指针真实 DIE（222）、指针链真实 DIE（228）；非 ASCII 错误不崩溃。
- DAP 未做：`*p.f()`/方法调用、`(*p + 1)` 括号内表达式、`*p + 1 + *q`、`*p + 2 * 3`、`*p + (*pp).x`、`Vec<*const T>` 元素自动解引用、`Vec` 各层前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 闭包未验证、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全（`new/with_capacity/len/push/pop/get/set/clear/free/insert/remove/capacity/reserve/shrink_to_fit`）；下标（223 值、224 `&Vec`/`&mut Vec`；仅 Copy 元素、`usize`、越界 trap）；owned 元素（225/226/227/234/236）；显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、`&mut String as &mut str`（232）、实参隐式 `&String`/`&mut String`→`&str`（210）、构造器字段隐式（212）、内建 `&str` 形参隐式（213）、数组字面量按期望类型（214）、`Vec` 元素实参隐式（215）、`&mut str` 形参实参（232）；`==`/`!=` 只允许标量/裸指针/引用/函数指针（208）；`Vec` 切片/`vec_iter`/`try_reserve`、`str` 写入、`&String as &dyn Trait`/`&[u8]` 等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4 + 目标 QEMU 6 次；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–236 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 236 轮）

- 代码：`2e21e32`（`crates/l-hir/src/hir.rs`/`resolve.rs`/`check.rs`、`crates/l-mir/src/mir.rs`/`lower.rs`/`verify.rs`/`dce.rs`/`print.rs`、`crates/l-borrow/src/check.rs`/`move_check.rs`、`crates/l-codegen-llvm/src/emit.rs`、`crates/lanc/tests/checks.rs`、`docs/l6/vec-with-capacity-2026-12-18.md`）；规范：13 章 §13.4、手册 `Vec` 列表/规则；证据 `docs/l6/vec-with-capacity-2026-12-18.md`、21 §222。
- 本地门：exit 0 / **1306** / 93 result 行 / 诊断码 99 / 全门 644.5s（含 Linux musl 交叉 check）；conformance 13 / 99.50s；探针 8 / 2.88s；DAP 30 / 10.46s；test_cmd 16 / 5.64s；checks 340 + 1 ignored / 163.63s；**门后孤儿 0**；clippy 0。
- 报告：首跑 13 / 99.76s / 探针 2.90s / wall 106.5s；收口重跑 13 / 94.19s / 探针 2.84s / wall 99.47s / commit `2e21e32`；groups 226/226 / ELF true / grammar 4。
- CI/release：`2e21e32` CI `50277516290` **success**（Windows 1306 + Ubuntu），release `50277516432` **success**（dev-latest 173,547,054 B）。
- 账本：项目 **94/100**；目标 4/10；自动轮次运行中（剩 6 轮：237–242）；下一轮第 237 轮 = 95/100、目标 5/10。
