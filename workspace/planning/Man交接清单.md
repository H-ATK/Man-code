# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 239 轮已收口**（项目 **97/100**；目标第 **7/10** 轮；自动轮次运行中；剩 3 轮：240–242）。
> 100 轮收口审计待第 242 轮；90 轮审计：`docs/l9.5/final-audit-2026-12-18-90.md`（80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 另：2026-12-18 并行新增 `docs/strategy/man-language-family-platform-plan.md`（`3917d3a`）、`63ca2bf` 办公优先路线（P-O）、`379b880` P-O 办公预览首批验收矩阵（20 项）——**均非 Gate-L 阻塞项**，不覆盖、不回滚。

## 一、当前进行到哪一步

- **第 239 轮**（项目 **97/100**；目标 **7/10**）：**`&str`/`&mut str` 内容 `==`/`!=` + 其它胖引用 `==` 拒绝**。
  - **发现的缺陷**：208 轮后 `==`/`!=` 允许“引用”，但未分胖瘦；`&str == &str` 通过类型检查 → codegen 对 16 字节胖指针发 `icmp eq { i8*, i64 }` → clang 报 `icmp requires integer operands`（非法 IR 泄漏到 clang；非静默错值但违反强诊断/GAP-25 方向）。
  - **语义**：`&str`/`&mut str` 的 `==`/`!=` 按**内容**比较（与 `str_eq` 同一 `@__man_str_eq` 字节比较；`!=` 为相等取反；不分配）；支持字面量、`&str` 形参、`&String` 实参隐式转 `&str`、`&mut str`；
  - **其它胖引用**（`&[T]`/`&mut [T]`/`&dyn Trait`/`&dyn Fn`）→ `E-TYPE-MISMATCH`“`==`/`!=` 不支持胖引用类型 `&[i64]`（`&[T]`/`&dyn` 不能直接按整体比较）”；
  - **薄引用**（`&i64`/`&Point`/`&String`/`&[T;N]`）仍按地址比较（既有语义）；`String`/聚合仍 `E-TYPE-MISMATCH`（OQ-22 禁止）；`string_eq`/`string_eq_str`/`str_eq` 仍可用；
  - 实现：`l-hir/check.rs::binary()` `Eq|Ne`（`Ref{Str}` 放行；`Ref{Slice/TraitObject/DynFnObject}` 拒绝）；`l-mir/lower.rs` `HirExprKind::Binary`（两侧 `Ref{Str}` 且 `Eq`/`Ne` → `Assign eq = Rvalue::StrEq`；`Ne` 再 `Binary Ne (eq, true)`；复用既有 `StrEq` 的 verify/dce/print/borrow/move/codegen）；06 章 §4.2 表+说明、08 章二元行、手册 §2.3.3；
  - 回归 `checks.rs::str_reference_equality_by_content_and_fat_refs`（新）：`a="hi"`、`b="hi"`、`c="yo"`；`a==b`=true、`a!=b`=false、`a==c`=false、`a!=c`=true；`same(&x,&y)`=1、`same(&x,&z)`=0（`&String` 实参→`&str` 形参）；`&mut str` 两个 `"ab"` `==`=true；输出 `true false false true 1 0 true true`（exit 0）；负例 `&[i64] == &[i64]`、`&dyn T == &dyn T` → `E-TYPE-MISMATCH`+“胖引用”；`String == String` 仍 `E-TYPE-MISMATCH`+“String”；手工探针 `&[i64;2] == &[i64;2]` 地址比较 true、`str_eq` 仍 true/false；
  - checks 341→**342**、全仓 1308→**1309**（dap 31、test_cmd 16、conformance 13 不变）；诊断码 99 不变；
  - **本地门**：exit 0 / **1309** / 93 行 / **600.1s**（含 Linux musl 交叉 check）；conformance 13 / 93.57s；探针 8 / 3.11s；DAP 31 / 10.05s；test_cmd 16 / 5.62s；checks 342+1 ignored / 161.83s；**门后孤儿 0**；clippy 0；无门失败；
  - **CI/release**：CI run `50293108270` **success**（Windows 1309 + Ubuntu），release run `50293108032` **success**（dev-latest 173,550,017 B，digest `a71a1072...` 与 SHA256SUMS-linux 一致）。
- 报告：首跑（`7bd8c4e`）13 / 109.91s / 探针 3.11s / wall 116.63s；**收口重跑（`bc6ae4d`）13 / 101.28s / 探针 3.14s / wall 107.57s**；groups 226/226 / ELF true / grammar 4。
- 证据：`docs/l6/str-ref-equality-2026-12-18.md`、21 §225；代码基线 `bc6ae4d`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24/GAP-25 未关闭。
- 账本：项目已用 **97/100**（剩 3 轮：240–242）；目标 7/10（剩 3 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：`String == String`/`String == &str`（OQ-22 禁止；用 `string_eq`/`string_eq_str`/`str_eq`）、`&String == &String` 仍地址比较；`&[T]`/`&dyn` 内容比较未做（明确报错）；`str` 排序比较/切片、`Hash`/`match` on `&str` 未做；`&Vec`/`&mut Vec`/数组/`&[T]` 切片、`&mut [T]`；`try_reserve`/`drain`/`retain`/`iter`、`&&Vec<T>` 下标、`vec_get` owned 设计；DAP 剩余（`Vec<*const *const T>`、`*p.f()`、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机、`&mut str` 显示）；`lanc test` 字符串/聚合比较断言、断言宏、参数化、跨文件 fixture；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 240 轮起，继续优先待修清单）

1. CI run `50293108270`（`bc6ae4d`）已确认 **success**（Windows 1309 + Ubuntu）；release `50293108032` **success**；直接开始第 240 轮。
2. **待修主线（剩 3 轮：240–242，优先待修清单；242 预计 100 轮收口审计）**：
   - **`lanc test` 剩余**：`&str` 比较断言（如 `assert_eq` 支持 `&str`？注意标量限制/`assert` 布尔表达式可用 `a == b`）、字符串/聚合/枚举比较断言（聚合 `==` OQ-22 禁止——用逐字段/`assert` 组合）、断言宏/格式化消息、参数化、跨文件 fixture、`--fail-fast`；
   - **`Vec` 后续**：`&Vec`/`&mut Vec` 切片、数组/`&[T]` 再切片、`&mut [T]` 可变切片/写穿、`&&Vec<T>` 下标、`try_reserve`/`drain`/`retain`、`vec_get` owned 设计、`&mut Vec` 内建自动解引用；
   - **DAP 剩余**：`Vec<*const *const T>` 自动解引用、`*p.f()`/方法调用、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧、pause、跨平台/裸机、`&mut str` 显示；
   - **编译器/语言**：聚合/枚举/字符串 `==` 语义（OQ-22 已决禁止，勿擅改）；`str` 排序比较/切片、`Hash`/`match` on `&str`；`&mut [T]` 类似 unsizing；其它胖引用转换；**元组字面量语法不存在**（如需先登记设计）；
   - **P0**：GAP-03/07/25 收口（真实硬件/多核、地址空间/syscall/UserPtr、parser 等价性/Linux 全量/独立评审）；
   - **GL-11** 各项（编译期/静态/位域/const 泛型、NLL、`Box`/`HashMap`/完整 std/async、真机/性能/独立验证、SMP/Cap/FFI/Drop）；
   - **资产/平台**：Windows full/portable/deb 更新、Linux 全量（OQ-U-01）、真机、独立评审。
3. 每轮收尾仍按既有纪律：`scripts\check.cmd` 绿（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 保 UTF-8 BOM）→ 更新 manifest/HANDOFF/待修/`17`/`22`/`21`/`AGENTS.md` → `sync-workspace.ps1` → `同步AI规则.ps1` → 代码/规则/文档/`docs_commit` 提交 → push → 验证 `HEAD==origin/main`、镜像 `-Check`、门后孤儿 0 → 覆盖本文件。
4. 并行 AI 提醒：同步前先核对 `git log`/`git status`，不要覆盖/回滚；桌面与镜像一致。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-90.md`（100 轮待 242）、`final-audit-2026-12-18-80.md`、`final-audit-2026-12-17-70.md`、`-60.md`、`final-audit-2026-12-16-50.md`；DAP/测试/编译器证据：`docs/l6/str-ref-equality-2026-12-18.md`、`docs/l6/dap-scalar-pointer-vec-elements-2026-12-18.md`、`docs/l6/vec-slice-2026-12-18.md`、`docs/l6/vec-with-capacity-2026-12-18.md`、`docs/l6/dap-pointer-arithmetic-2026-12-18.md`、`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、`docs/l6/lanc-test-assert-ne-2026-12-18.md`、`docs/l6/mut-str-target-2026-12-18.md`、`docs/l6/dap-compound-pointer-2026-12-18.md`、`docs/l6/lanc-test-assert-messages-2026-12-18.md`、`docs/l6/conformance-expansion-2026-12-18.md`、`docs/l6/dap-pointer-to-pointer-2026-12-18.md`、`docs/l6/vec-insert-remove-2026-12-18.md`、`docs/l6/vec-clear-free-owned-2026-12-18.md`、`docs/l6/vec-owned-elements-2026-12-18.md`、`docs/l6/vec-index-refs-2026-12-18.md`、`docs/l6/vec-index-2026-12-18.md`、`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/*-2026-12-17.md`；历史：`21` 章 §162–§225
- 门：`scripts\check.cmd`（基线 **1309 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15；新增 DAP 辅助函数也要加，否则 Linux musl 交叉 check 失败）；Defender 误报 Man 生成的 `a.out` 见 P-16；`TEMP` 不得为中文/含空格路径（QEMU boot 串口为空）；测试/源码注释以 `/// + ...` 开头会被 clippy 当 markdown 列表续行（`doc_lazy_continuation`）；**改 EBNF 必须同步回填 05 §4.1.1 副本**（`grammar_contract` 测试校验）；**`==` 允许范围要分胖瘦引用**（`&str` 内容、`&[T]`/`&dyn` 拒绝、薄引用地址）。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–238 轮全绿（220 首次红→修复后绿）；`bc6ae4d` CI `50293108270` **全绿**；Rust 固定 1.100.1。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`bc6ae4d` run `50293108032` **success**（dev-latest 173,550,017 B）；`00a6bfd` run `50288803958` success（dev-latest 173,549,851 B）；`858220c` run `50284070479` success（173,549,729 B）；`0805f98` run `50060424199` failure（未替换）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond[, msg])`（BI-26）、`assert_eq(a, b[, msg])`（BI-27）、`assert_ne(a, b[, msg])`（BI-28；233）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211）、`--shuffle[=<种子>]`（218）；**未做**：字符串/聚合/枚举比较、断言宏/格式化消息、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针地址、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 元素（前 8；238 起标量指针元素自动解引用）、嵌套 `Vec<Vec<T>>`/`Vec<Struct>`、固定数组（≤32 全字段；>32 前 32；`a[≥32]` 报错）、枚举变体+payload、`evaluate` 成员/下标路径、`evaluate *p`（221 标量+聚合/枚举/String/Vec；222 路径目标；228 连续 `*` 前缀逐层 `**pp`；231 括号解引用接成员 `(*pp).x`、路径指针自动解一层 `p.x`/`h.p.x`/`*h.p.x`、`*p + 1` 标量组合；235 复合指针算术 `(*pp).x + 1`/`(*pp).x * 2 + 1`/`(*pp).x + *q`、`*p + *q`/`*p * *q`/`*p == *q`）、`Vec<&str>`/`Vec<&[T]>`（217）、`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>`（220）、自引用结构体指针真实 DIE（222）、指针链真实 DIE（228）；非 ASCII 错误不崩溃。
- DAP 未做：`Vec<*const *const T>` 自动解引用、`*p.f()`/方法调用、`(*p + 1)` 括号内表达式、`*p + 1 + *q`、`*p + 2 * 3`、`*p + (*pp).x`、`Vec` 各层前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 闭包未验证、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全（`new/with_capacity/len/push/pop/get/set/clear/free/insert/remove/capacity/reserve/shrink_to_fit`）+ **`v[a..b]` 切片**（237；仅 Copy 元素、`&[T]` 视图、`a<=b<=len` 否则 trap）；下标（223 值、224 `&Vec`/`&mut Vec`；仅 Copy 元素、`usize`、越界 trap）；owned 元素（225/226/227/234/236）；显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、`&mut String as &mut str`（232）、实参隐式 `&String`/`&mut String`→`&str`（210）、构造器字段隐式（212）、内建 `&str` 形参隐式（213）、数组字面量按期望类型（214）、`Vec` 元素实参隐式（215）、`&mut str` 形参实参（232）；**`&str`/`&mut str` 内容 `==`/`!=`（239）；`&[T]`/`&dyn` 胖引用 `==` 拒绝（239）**；`==`/`!=` 只允许标量/裸指针/薄引用/函数指针（208+239）；`&Vec`/`&mut [T]` 切片、`vec_iter`/`try_reserve`、`String`/聚合 `==`、`str` 排序/切片、`&String`/`&[u8]` 等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- 借用：v1 词法借用（无 NLL）；237 起 Vec 内建读写检查 + `for` 迭代器 `<for-iter>`；切片/`&v` 借用活到作用域结束。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4 + 目标 QEMU 6 次；语法契约 rules 64 / decisions 12 / samples 26；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–239 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 239 轮）

- 代码：`bc6ae4d`（`crates/l-hir/src/check.rs`、`crates/l-mir/src/lower.rs`、`crates/lanc/tests/checks.rs`、`docs/l6/str-ref-equality-2026-12-18.md`）；规范：06 章 §4.2、08 章二元行、手册 §2.3.3；证据 `docs/l6/str-ref-equality-2026-12-18.md`、21 §225。
- 本地门：exit 0 / **1309** / 93 result 行 / 诊断码 99 / 全门 600.1s（含 Linux musl 交叉 check）；conformance 13 / 93.57s；探针 8 / 3.11s；DAP 31 / 10.05s；test_cmd 16 / 5.62s；checks 342 + 1 ignored / 161.83s；**门后孤儿 0**；clippy 0。
- 报告：首跑 13 / 109.91s / 探针 3.11s / wall 116.63s；收口重跑 13 / 101.28s / 探针 3.14s / wall 107.57s / commit `bc6ae4d`；groups 226/226 / ELF true / grammar 4。
- CI/release：`bc6ae4d` CI `50293108270` **success**（Windows 1309 + Ubuntu），release `50293108032` **success**（dev-latest 173,550,017 B）。
- 账本：项目 **97/100**；目标 7/10；自动轮次运行中（剩 3 轮：240–242）；下一轮第 240 轮 = 98/100、目标 8/10。
