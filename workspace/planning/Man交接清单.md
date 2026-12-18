# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 238 轮已收口**（项目 **96/100**；目标第 **6/10** 轮；自动轮次运行中；剩 4 轮：239–242）。
> 100 轮收口审计待第 242 轮；90 轮审计：`docs/l9.5/final-audit-2026-12-18-90.md`（80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 另：2026-12-18 并行新增 `docs/strategy/man-language-family-platform-plan.md`（`3917d3a`）、`63ca2bf` 办公优先路线（P-O）、`379b880` P-O 办公预览首批验收矩阵（20 项）——**均非 Gate-L 阻塞项**，不覆盖、不回滚。

## 一、当前进行到哪一步

- **第 238 轮**（项目 **96/100**；目标 **6/10**）：**DAP 标量指针 Vec 元素自动解引用**——按待修清单 / 90 轮审计“DAP 剩余：`Vec<*const T>` 元素自动解引用”补（220 轮已有 `Vec<&String>`/`&Point`/`&Enum`）。
  - `Vec<*const T>`/`Vec<&T>`（T 为标量）与 `&[*const T]`/`&[&T]`：`elems:` 自动解引用显示被指值（`[7, 3]`）；空指针显示 `0x0000000000000000`；读失败 `?`；类型名不变（`Vec<i64 *>`/`&[i64 *]`）；
  - Locals 展开 `[i]` 子项与摘要一致（同样解引用；无子 ref）；聚合/枚举/String pointee 行为不变（220）；
  - `evaluate v[0]` 仍返回指针地址（`i64 *` `0x...`）；用 `*v[0]` 取到 7；`Vec<i64 **>`（pointee 也是指针）不自动解引用（仍地址）；
  - 实现：`dap.rs` 新增 `#[cfg(windows)] scalar_pointee_name`（`pointee_type_of` + 排除聚合/枚举 + `var_size` 标量判定）与方法 `format_ptr_scalar_elem(eaddr, base)`；`format_vec_elements` 加标量指针分支；`aggregate_variables` 的 `[i]` else 分支加同样自动解引用；头注释、22 章 GAP-24 行更新；
  - 回归 `dap.rs::dap_derefs_scalar_pointer_vec_elements`（新；31 个 DAP 测试）：`a=7`、`b=3`、`p1/p2/pn(0)`；`Vec<*const i64>` push p1/p2/pn；`Vec<&i64>` push `&a`；`arr:[*const i64;2]`、`sl:&[*const i64]`；断点第 20 行；Locals 摘要 `v` → `elems: [7, 3, 0x0000000000000000]`、`vr` → `[7]`、`sl` → `[7, 3]`；展开 `v`：`[0]`=7、`[1]`=3、`[2]`=空指针地址；展开 `sl`：`[0]`=7、`[1]`=3；`evaluate v[0]` 为 `i64 *` `0x...`、`*v[0]`=7；exitCode 16；既有 30 个 DAP 测试全过；
  - dap 30→**31**、全仓 1307→**1308**（checks 341、test_cmd 16、conformance 13 不变）；诊断码 99 不变；
  - **门小插曲**：首次门 `cargo check (linux musl target)` 失败——新函数用了 Windows-only `BTreeMap`/`StructType`/`EnumType` 却缺 `#[cfg(windows)]`（485.2s）；补 cfg 后 musl check 通过、重跑全门；首次失败门不计最终门；
  - **本地门**：exit 0 / **1308** / 93 行 / **883.3s**（机器较慢；含 Linux musl 交叉 check）；conformance 13 / 66.50s；探针 8 / 3.15s；DAP 31 / 3.98s；test_cmd 16 / 5.38s；checks 341+1 ignored / 159.31s；**门后孤儿 0**；clippy 0；
  - **CI/release**：CI run `50288803914` **success**（Windows 1308 + Ubuntu），release run `50288803958` **success**（dev-latest 173,549,851 B，digest `bf4a46fe...` 与 SHA256SUMS-linux 一致）。
- 报告：首跑（`be134f1`）13 / 66.59s / 探针 3.06s / wall 73.22s；**收口重跑（`00a6bfd`）13 / 67.38s / 探针 3.13s / wall 74.22s**；groups 226/226 / ELF true / grammar 4。
- 证据：`docs/l6/dap-scalar-pointer-vec-elements-2026-12-18.md`、21 §224；代码基线 `00a6bfd`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24/GAP-25 未关闭。
- 账本：项目已用 **96/100**（剩 4 轮：239–242）；目标 6/10（剩 4 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：`Vec<*const *const T>` 自动解引用；`evaluate v[0]` 不自动解引用（用 `*v[0]`）；DAP `*p.f()`/`(*p + 1)`/`*p + 1 + *q`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机、`&mut str` 显示；`&Vec`/`&mut Vec`/数组/`&[T]` 切片、`&mut [T]`；`try_reserve`/`drain`/`retain`/`iter`、`&&Vec<T>` 下标、`vec_get` owned 设计；`lanc test` 字符串/聚合比较断言、断言宏、参数化、跨文件 fixture；`str` 写入/比较；聚合 `==`（OQ-22 禁止）；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 239 轮起，继续优先待修清单）

1. CI run `50288803914`（`00a6bfd`）已确认 **success**（Windows 1308 + Ubuntu）；release `50288803958` **success**；直接开始第 239 轮。
2. **待修主线（剩 4 轮：239–242，优先待修清单；242 预计 100 轮收口审计）**：
   - **`Vec` 后续**：`&Vec`/`&mut Vec` 切片、数组/`&[T]` 再切片、`&mut [T]` 可变切片/写穿、`&&Vec<T>` 下标、`try_reserve`/`drain`/`retain`、`vec_get` owned 设计、`&mut Vec` 内建自动解引用；
   - **DAP 剩余**：`Vec<*const *const T>` 自动解引用、`*p.f()`/方法调用、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧、pause、跨平台/裸机、`&mut str` 显示；
   - **`lanc test` 剩余**：字符串/聚合/枚举比较断言（注意 OQ-22 聚合 `==` 已决禁止——需先明确策略）、断言宏/格式化消息、参数化、跨文件 fixture、`--fail-fast`；
   - **编译器/语言**：聚合/枚举/字符串 `==` 语义（OQ-22 已决禁止，勿擅改）；`str` 写入/比较；`&mut [T]` 类似 unsizing；其它胖引用转换；**元组字面量语法不存在**（如需先登记设计）；
   - **P0**：GAP-03/07/25 收口（真实硬件/多核、地址空间/syscall/UserPtr、parser 等价性/Linux 全量/独立评审）；
   - **GL-11** 各项（编译期/静态/位域/const 泛型、NLL、`Box`/`HashMap`/完整 std/async、真机/性能/独立验证、SMP/Cap/FFI/Drop）；
   - **资产/平台**：Windows full/portable/deb 更新、Linux 全量（OQ-U-01）、真机、独立评审。
3. 每轮收尾仍按既有纪律：`scripts\check.cmd` 绿（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 保 UTF-8 BOM）→ 更新 manifest/HANDOFF/待修/`17`/`22`/`21`/`AGENTS.md` → `sync-workspace.ps1` → `同步AI规则.ps1` → 代码/规则/文档/`docs_commit` 提交 → push → 验证 `HEAD==origin/main`、镜像 `-Check`、门后孤儿 0 → 覆盖本文件。
4. 并行 AI 提醒：同步前先核对 `git log`/`git status`，不要覆盖/回滚；桌面与镜像一致。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-90.md`（100 轮待 242）、`final-audit-2026-12-18-80.md`、`final-audit-2026-12-17-70.md`、`-60.md`、`final-audit-2026-12-16-50.md`；DAP/测试/编译器证据：`docs/l6/dap-scalar-pointer-vec-elements-2026-12-18.md`、`docs/l6/vec-slice-2026-12-18.md`、`docs/l6/vec-with-capacity-2026-12-18.md`、`docs/l6/dap-pointer-arithmetic-2026-12-18.md`、`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、`docs/l6/lanc-test-assert-ne-2026-12-18.md`、`docs/l6/mut-str-target-2026-12-18.md`、`docs/l6/dap-compound-pointer-2026-12-18.md`、`docs/l6/lanc-test-assert-messages-2026-12-18.md`、`docs/l6/conformance-expansion-2026-12-18.md`、`docs/l6/dap-pointer-to-pointer-2026-12-18.md`、`docs/l6/vec-insert-remove-2026-12-18.md`、`docs/l6/vec-clear-free-owned-2026-12-18.md`、`docs/l6/vec-owned-elements-2026-12-18.md`、`docs/l6/vec-index-refs-2026-12-18.md`、`docs/l6/vec-index-2026-12-18.md`、`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/*-2026-12-17.md`；历史：`21` 章 §162–§224
- 门：`scripts\check.cmd`（基线 **1308 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15；新增 DAP 辅助函数也要加，否则 Linux musl 交叉 check 失败）；Defender 误报 Man 生成的 `a.out` 见 P-16；`TEMP` 不得为中文/含空格路径（QEMU boot 串口为空）；测试/源码注释以 `/// + ...` 开头会被 clippy 当 markdown 列表续行（`doc_lazy_continuation`）；**改 EBNF 必须同步回填 05 §4.1.1 副本**（`grammar_contract` 测试校验）。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–237 轮全绿（220 首次红→修复后绿）；`00a6bfd` CI `50288803914` **全绿**；Rust 固定 1.100.1。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`00a6bfd` run `50288803958` **success**（dev-latest 173,549,851 B）；`858220c` run `50284070479` success（dev-latest 173,549,729 B）；`2e21e32` run `50277516432` success（173,547,054 B）；`0805f98` run `50060424199` failure（未替换）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond[, msg])`（BI-26）、`assert_eq(a, b[, msg])`（BI-27）、`assert_ne(a, b[, msg])`（BI-28；233）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211）、`--shuffle[=<种子>]`（218）；**未做**：字符串/聚合/枚举比较、断言宏/格式化消息、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针地址、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 元素（前 8；**238 起标量指针元素自动解引用**）、嵌套 `Vec<Vec<T>>`/`Vec<Struct>`、固定数组（≤32 全字段；>32 前 32；`a[≥32]` 报错）、枚举变体+payload、`evaluate` 成员/下标路径、`evaluate *p`（221 标量+聚合/枚举/String/Vec；222 路径目标；228 连续 `*` 前缀逐层 `**pp`；231 括号解引用接成员 `(*pp).x`、路径指针自动解一层 `p.x`/`h.p.x`/`*h.p.x`、`*p + 1` 标量组合；235 复合指针算术 `(*pp).x + 1`/`(*pp).x * 2 + 1`/`(*pp).x + *q`、`*p + *q`/`*p * *q`/`*p == *q`）、`Vec<&str>`/`Vec<&[T]>`（217）、`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>`（220）、自引用结构体指针真实 DIE（222）、指针链真实 DIE（228）；非 ASCII 错误不崩溃。
- DAP 未做：`Vec<*const *const T>` 自动解引用、`*p.f()`/方法调用、`(*p + 1)` 括号内表达式、`*p + 1 + *q`、`*p + 2 * 3`、`*p + (*pp).x`、`Vec` 各层前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 闭包未验证、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全（`new/with_capacity/len/push/pop/get/set/clear/free/insert/remove/capacity/reserve/shrink_to_fit`）+ **`v[a..b]` 切片**（237；仅 Copy 元素、`&[T]` 视图、`a<=b<=len` 否则 trap）；下标（223 值、224 `&Vec`/`&mut Vec`；仅 Copy 元素、`usize`、越界 trap）；owned 元素（225/226/227/234/236）；显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、`&mut String as &mut str`（232）、实参隐式 `&String`/`&mut String`→`&str`（210）、构造器字段隐式（212）、内建 `&str` 形参隐式（213）、数组字面量按期望类型（214）、`Vec` 元素实参隐式（215）、`&mut str` 形参实参（232）；`==`/`!=` 只允许标量/裸指针/引用/函数指针（208）；`&Vec`/`&mut [T]` 切片、`vec_iter`/`try_reserve`、`str` 写入、`&String as &dyn Trait`/`&[u8]` 等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- 借用：v1 词法借用（无 NLL）；237 起 Vec 内建读写检查 + `for` 迭代器 `<for-iter>`；切片/`&v` 借用活到作用域结束。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4 + 目标 QEMU 6 次；语法契约 rules 64 / decisions 12 / samples 26；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–238 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 238 轮）

- 代码：`00a6bfd`（`crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、`docs/l6/dap-scalar-pointer-vec-elements-2026-12-18.md`）；规范：22 章 GAP-24 行；证据 `docs/l6/dap-scalar-pointer-vec-elements-2026-12-18.md`、21 §224。
- 本地门：exit 0 / **1308** / 93 result 行 / 诊断码 99 / 全门 883.3s（含 Linux musl 交叉 check）；conformance 13 / 66.50s；探针 8 / 3.15s；DAP 31 / 3.98s；test_cmd 16 / 5.38s；checks 341 + 1 ignored / 159.31s；**门后孤儿 0**；clippy 0；首次门 Linux musl 缺 `#[cfg(windows)]` 失败→补后重跑通过。
- 报告：首跑 13 / 66.59s / 探针 3.06s / wall 73.22s；收口重跑 13 / 67.38s / 探针 3.13s / wall 74.22s / commit `00a6bfd`；groups 226/226 / ELF true / grammar 4。
- CI/release：`00a6bfd` CI `50288803914` **success**（Windows 1308 + Ubuntu），release `50288803958` **success**（dev-latest 173,549,851 B）。
- 账本：项目 **96/100**；目标 6/10；自动轮次运行中（剩 4 轮：239–242）；下一轮第 239 轮 = 97/100、目标 7/10。
