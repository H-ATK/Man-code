# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 237 轮已收口**（项目 **95/100**；目标第 **5/10** 轮；自动轮次运行中；剩 5 轮：238–242）。
> 100 轮收口审计待第 242 轮；90 轮审计：`docs/l9.5/final-audit-2026-12-18-90.md`（80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 另：2026-12-18 并行新增 `docs/strategy/man-language-family-platform-plan.md`（`3917d3a`）、`63ca2bf` 办公优先路线（P-O）、`379b880` P-O 办公预览首批验收矩阵（20 项）——**均非 Gate-L 阻塞项**，不覆盖、不回滚。

## 一、当前进行到哪一步

- **第 237 轮**（项目 **95/100**；目标 **5/10**）：**`v[a..b]` Vec 切片 + 借用检查补强**——按待修清单 / 90 轮审计“`Vec` 切片 `v[a..b]`”实现。
  - `v[a..b]` → `&[T]` 只读视图（`{ptr,len}`）；base 须 `Vec<T>` 地点（局部/字段；`&Vec`/数组/切片切片 `E-TYPE-MISMATCH`“只支持 `Vec<T>` 基”）；`a/b` 须 `usize`（否则 `E-UNSUPPORTED`）；**仅 Copy 元素**（`Vec<String>` → `E-UNSUPPORTED`“不是 Copy…v[a..b]”）；运行期 `a <= b <= len` 否则 panic（trap）；空切片合法；
  - 用法：`s[i]`、`s.len`、`sum(v[2..5])`（传 `&[T]` 形参）、`for x in v[0..3]`、`let s = v[1..4]`；写穿 `&[T]`（含 `let mut s`）→ `E-ASSIGN-IMMUTABLE`“不能通过 `&T` 写”；
  - **借用补强（关键）**：`v[a..b]` 登记共享借用事实；Vec 写内建（`push/pop/set/clear/free/insert/remove/reserve/shrink_to_fit`）查对 Vec 的写、`vec_get`/slice 查读；`for` 迭代器临时 `<for-iter>`（不再按 `tmp` 语句末释放）→ `let s=&v; vec_push(v,2)`、`let s=v[0..1]; vec_push(v,2)`、`let r=&mut v; vec_push(v,2)`、`for x in v[0..1] { vec_push(v,2) }` 均 `E-BORROW-CONFLICT`；`if`/循环块结束释放（`if true { let s=v[0..2]; ... } vec_push(v,3)` 合法）；仍 v1 词法借用（无 NLL）；
  - 实现：`ast.rs` `Expr::Slice`；`parser.rs` `[` 后遇 `..`；`dump.rs`；`resolve.rs` → `HirExprKind::Slice`；`check.rs` 臂；`audit.rs` walker；`mir.rs` `Rvalue::VecSlice { vec, start, end, elem, ret }`；`lower.rs` 臂 + `for` 迭代器 `<for-iter>`；`verify/dce/print`；`move_check`；`l-borrow/check.rs`（VecSlice 借用事实 + 读 + Vec 内建读写检查；`VecFree` 写）；`emit.rs` 生成 `@__man_vec_slice_<id>(ptr, i64 s, i64 e) -> {i8*,i64}`（`s<=e<=len` 否则 panic；ptr=data+s*size、len=e-s）与 Rvalue 臂；EBNF `Postfix` 增 `"[" Expr [ ".." Expr ] "]"` + 05 §4.1.1 回填；10 章 §3.1/13 章 §13.4/手册更新；
  - 回归 `checks.rs::vec_slice_runs_borrows_and_traps`（新）：`v=[10,20,30,40,50]`，`if true` 块内 `s=v[1..4]`、`s[0]`=20、`s[2]`=40、`v[0..0].len`=0、`sum(v[2..5])`=120、`for x in v[0..3]`=60；块结束 push 60 → `v[5..6][0]`=60；输出 `20 40 120 60 0 | 60`（exit 0）；`v[2..1]`/`v[0..3]`→exit 9；四类借用冲突；`s[0]=9`→`E-ASSIGN-IMMUTABLE`；`Vec<String>`/数组基/`&Vec` 基/`i64` 下标负例；
  - checks 340→**341**、全仓 1306→**1307**（dap 30、test_cmd 16、conformance 13 不变）；诊断码 99 不变；
  - **门小插曲**：首次门 `grammar_contract::grammar_doc_copy_is_in_sync_with_machine_readable_copy` 失败（EBNF 改了、05 §4.1.1 副本未回填；契约测试按设计拦住；58.6s）→ 回填 05 后契约 4/4 过、重跑全门通过；首次失败门不计最终门；
  - **本地门**：exit 0 / **1307** / 93 行 / **847.6s**（本轮机器较慢；含 Linux musl 交叉 check）；conformance 13 / 88.64s；探针 8 / 4.50s；DAP 30 / 7.07s；test_cmd 16 / 8.31s；checks 341+1 ignored / 159.17s；**门后孤儿 0**；clippy 0；
  - **CI/release**：CI run `50284070404` **success**（Windows 1307 + Ubuntu），release run `50284070479` **success**（dev-latest 173,549,729 B，digest `759fb388...` 与 SHA256SUMS-linux 一致）。
- 报告：首跑（`e93f4c5`）13 / 62.06s / 探针 2.71s / wall 67.15s；**收口重跑（`858220c`）13 / 68.26s / 探针 3.08s / wall 74.15s**；groups 226/226 / ELF true / grammar 4（rules 64 / decisions 12 / samples 26）。
- 证据：`docs/l6/vec-slice-2026-12-18.md`、21 §223；代码基线 `858220c`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24/GAP-25 未关闭。
- 账本：项目已用 **95/100**（剩 5 轮：238–242）；目标 5/10（剩 5 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：`&Vec`/`&mut Vec` 切片、数组/`&[T]` 再切片、`&mut [T]` 可变切片/写穿、非 Copy 元素切片（`Vec<&T>` 可用）；v1 词法借用（切片/for 迭代器借用活到作用域结束）；Vec 内建借用字段路径细分未逐一验证；`try_reserve`/`drain`/`retain`/`iter`、`&&Vec<T>` 下标、`&mut Vec` 内建自动解引用、`vec_get` owned 设计；DAP 剩余（`*p.f()`/`(*p + 1)`/`*p + 1 + *q`、`Vec<*const T>` 自动解引用、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause）；`lanc test` 字符串/聚合比较断言、断言宏、参数化、跨文件 fixture；`str` 写入/比较；聚合 `==`（OQ-22 禁止）；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 238 轮起，继续优先待修清单）

1. CI run `50284070404`（`858220c`）已确认 **success**（Windows 1307 + Ubuntu）；release `50284070479` **success**；直接开始第 238 轮。
2. **待修主线（剩 5 轮：238–242，优先待修清单）**：
   - **`Vec` 后续**：`&Vec`/`&mut Vec` 切片、数组/`&[T]` 再切片、`&mut [T]` 可变切片/写穿、`&&Vec<T>` 下标、`try_reserve`/`drain`/`retain`、`vec_get` owned 设计、`&mut Vec` 内建自动解引用、`vec_clear`/`vec_free` 特殊元素析构语义专门验证；
   - **`lanc test` 剩余**：字符串/聚合/枚举比较断言（注意 OQ-22 聚合 `==` 已决禁止——需先明确策略）、断言宏/格式化消息、参数化、跨文件 fixture、`--fail-fast`；
   - **DAP 剩余**：`*p.f()`/方法调用、`(*p + 1)`、`*p + 1 + *q`、`Vec<*const T>` 元素自动解引用、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧、pause、跨平台/裸机、`&mut str` 显示；
   - **编译器/语言**：聚合/枚举/字符串 `==` 语义（OQ-22 已决禁止，勿擅改）；`str` 写入/比较；`&mut [T]` 类似 unsizing；其它胖引用转换；**元组字面量语法不存在**（如需先登记设计）；
   - **P0**：GAP-03/07/25 收口（真实硬件/多核、地址空间/syscall/UserPtr、parser 等价性/Linux 全量/独立评审）；
   - **GL-11** 各项（编译期/静态/位域/const 泛型、NLL、`Box`/`HashMap`/完整 std/async、真机/性能/独立验证、SMP/Cap/FFI/Drop）；
   - **资产/平台**：Windows full/portable/deb 更新、Linux 全量（OQ-U-01）、真机、独立评审。
3. 每轮收尾仍按既有纪律：`scripts\check.cmd` 绿（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 保 UTF-8 BOM）→ 更新 manifest/HANDOFF/待修/`17`/`22`/`21`/`AGENTS.md` → `sync-workspace.ps1` → `同步AI规则.ps1` → 代码/规则/文档/`docs_commit` 提交 → push → 验证 `HEAD==origin/main`、镜像 `-Check`、门后孤儿 0 → 覆盖本文件。
4. 并行 AI 提醒：同步前先核对 `git log`/`git status`，不要覆盖/回滚；桌面与镜像一致。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-90.md`（100 轮待 242）、`final-audit-2026-12-18-80.md`、`final-audit-2026-12-17-70.md`、`-60.md`、`final-audit-2026-12-16-50.md`；DAP/测试/编译器证据：`docs/l6/vec-slice-2026-12-18.md`、`docs/l6/vec-with-capacity-2026-12-18.md`、`docs/l6/dap-pointer-arithmetic-2026-12-18.md`、`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、`docs/l6/lanc-test-assert-ne-2026-12-18.md`、`docs/l6/mut-str-target-2026-12-18.md`、`docs/l6/dap-compound-pointer-2026-12-18.md`、`docs/l6/lanc-test-assert-messages-2026-12-18.md`、`docs/l6/conformance-expansion-2026-12-18.md`、`docs/l6/dap-pointer-to-pointer-2026-12-18.md`、`docs/l6/vec-insert-remove-2026-12-18.md`、`docs/l6/vec-clear-free-owned-2026-12-18.md`、`docs/l6/vec-owned-elements-2026-12-18.md`、`docs/l6/vec-index-refs-2026-12-18.md`、`docs/l6/vec-index-2026-12-18.md`、`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/*-2026-12-17.md`；历史：`21` 章 §162–§223
- 门：`scripts\check.cmd`（基线 **1307 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 Man 生成的 `a.out` 见 P-16；`TEMP` 不得为中文/含空格路径（QEMU boot 串口为空）；测试/源码注释以 `/// + ...` 开头会被 clippy 当 markdown 列表续行（`doc_lazy_continuation`）；**改 EBNF 必须同步回填 05 §4.1.1 副本**（`grammar_contract` 测试校验）。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–236 轮全绿（220 首次红→修复后绿）；`858220c` CI `50284070404` **全绿**；Rust 固定 1.100.1。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`858220c` run `50284070479` **success**（dev-latest 173,549,729 B）；`2e21e32` run `50277516432` success（dev-latest 173,547,054 B）；`d7a379f` run `50272728888` success（173,541,781 B）；`0805f98` run `50060424199` failure（未替换）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond[, msg])`（BI-26）、`assert_eq(a, b[, msg])`（BI-27）、`assert_ne(a, b[, msg])`（BI-28；233）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211）、`--shuffle[=<种子>]`（218）；**未做**：字符串/聚合/枚举比较、断言宏/格式化消息、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针地址、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 元素（前 8）、嵌套 `Vec<Vec<T>>`/`Vec<Struct>`、固定数组（≤32 全字段；>32 前 32；`a[≥32]` 报错）、枚举变体+payload、`evaluate` 成员/下标路径、`evaluate *p`（221 标量+聚合/枚举/String/Vec；222 路径目标；228 连续 `*` 前缀逐层 `**pp`；231 括号解引用接成员 `(*pp).x`、路径指针自动解一层 `p.x`/`h.p.x`/`*h.p.x`、`*p + 1` 标量组合；235 复合指针算术 `(*pp).x + 1`/`(*pp).x * 2 + 1`/`(*pp).x + *q`、`*p + *q`/`*p * *q`/`*p == *q`）、`Vec<&str>`/`Vec<&[T]>`（217）、`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>`（220）、自引用结构体指针真实 DIE（222）、指针链真实 DIE（228）；非 ASCII 错误不崩溃。
- DAP 未做：`*p.f()`/方法调用、`(*p + 1)` 括号内表达式、`*p + 1 + *q`、`*p + 2 * 3`、`*p + (*pp).x`、`Vec<*const T>` 元素自动解引用、`Vec` 各层前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 闭包未验证、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全（`new/with_capacity/len/push/pop/get/set/clear/free/insert/remove/capacity/reserve/shrink_to_fit`）+ **`v[a..b]` 切片**（237；仅 Copy 元素、`&[T]` 视图、`a<=b<=len` 否则 trap）；下标（223 值、224 `&Vec`/`&mut Vec`；仅 Copy 元素、`usize`、越界 trap）；owned 元素（225/226/227/234/236）；显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、`&mut String as &mut str`（232）、实参隐式 `&String`/`&mut String`→`&str`（210）、构造器字段隐式（212）、内建 `&str` 形参隐式（213）、数组字面量按期望类型（214）、`Vec` 元素实参隐式（215）、`&mut str` 形参实参（232）；`==`/`!=` 只允许标量/裸指针/引用/函数指针（208）；`&Vec`/`&mut [T]` 切片、`vec_iter`/`try_reserve`、`str` 写入、`&String as &dyn Trait`/`&[u8]` 等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- 借用：v1 词法借用（无 NLL）；237 起 Vec 内建读写检查 + `for` 迭代器 `<for-iter>`；切片/`&v` 借用活到作用域结束。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4 + 目标 QEMU 6 次；语法契约 rules 64 / decisions 12 / samples 26；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–237 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 237 轮）

- 代码：`858220c`（前端/HIR/check/audit/MIR/lower/verify/dce/print/borrow/move/emit、`tests/checks.rs`、`docs/l6/vec-slice-2026-12-18.md`）；规范：`docs/spec/man-grammar.ebnf`（Postfix）、05 §4.1.1、10 章 §3.1、13 章 §13.4、手册 `Vec` 规则；证据 `docs/l6/vec-slice-2026-12-18.md`、21 §223。
- 本地门：exit 0 / **1307** / 93 result 行 / 诊断码 99 / 全门 847.6s（含 Linux musl 交叉 check）；conformance 13 / 88.64s；探针 8 / 4.50s；DAP 30 / 7.07s；test_cmd 16 / 8.31s；checks 341 + 1 ignored / 159.17s；**门后孤儿 0**；clippy 0；首次门 grammar 05 副本未回填失败→回填重跑通过。
- 报告：首跑 13 / 62.06s / 探针 2.71s / wall 67.15s；收口重跑 13 / 68.26s / 探针 3.08s / wall 74.15s / commit `858220c`；groups 226/226 / ELF true / grammar 4。
- CI/release：`858220c` CI `50284070404` **success**（Windows 1307 + Ubuntu），release `50284070479` **success**（dev-latest 173,549,729 B）。
- 账本：项目 **95/100**；目标 5/10；自动轮次运行中（剩 5 轮：238–242）；下一轮第 238 轮 = 96/100、目标 6/10。
