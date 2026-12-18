# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 235 轮已收口**（项目 **93/100**；目标第 **3/10** 轮；自动轮次运行中；剩 7 轮：236–242）。
> 100 轮收口审计待第 242 轮；90 轮审计：`docs/l9.5/final-audit-2026-12-18-90.md`（80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 另：2026-12-18 并行新增 `docs/strategy/man-language-family-platform-plan.md`（`3917d3a`，语言族平台长期计划）与 `63ca2bf` 办公优先路线（P-O；Pure 18 章/Gate；D72 顺序不变）——**均非 Gate-L 阻塞项**，不覆盖、不回滚。

## 一、当前进行到哪一步

- **第 235 轮**（项目 **93/100**；目标 **3/10**）：**DAP 复合指针算术**——按待修清单 / 90 轮审计“DAP 剩余（`(*pp).x + 1`/`*p + *q`/`*p.f()`）”补。
  - 括号解引用+成员后接标量表达式：`(*pp).x + 1`=4、`(*pp).x * 2 + 1`=7、`(*pp).x - 1`=2、`(*pp).x == 3`=true、`(*pp).x + *q`=6、`(*pp) + 1`（结构体 → “不能参与标量表达式”）；
  - 右侧同为解引用：`*p + *q`=10、`*p * *q`=21、`*p == *q`=false（右侧 `*<路径>` 可多层 `**`，至多 8 层；空指针/`void *`/非指针报错）；
  - 左/右解引用结果须标量（整数/浮点/bool/char）；非标量/非指针/更深混合（`*p + 1 + *q`、`*p + 2 * 3`）明确失败、不崩溃；**`*p.f()`/方法调用仍未做**；
  - 实现：`dap.rs::evaluate` 新增 `scalar_eval_ok` + `eval_tail(left_val, left_ty, tail, label)`（解析尾操作符；右侧以 `*` 开头 → 数层数、取 `<路径>`、查局部/`eval_path`、`deref_value` 逐层解、校验标量；否则作为右侧文本；含 `*` 且非以 `*` 开头 → 本轮返回 None）；括号分支后缀从“纯路径”扩为“路径+尾”（`(*pp).x + 1` → 路径 `.x`、尾 `+ 1`；`(*pp) + 1` → 路径空、尾 `+ 1`）；非括号分支统一 `eval_tail`；`dap.rs` 头注释、22 章 GAP-24 行更新；
  - 回归 `dap.rs::dap_evaluates_pointer_arithmetic_combinations`（新；30 个 DAP 测试）：源 `x=7`、`z=3`、`pt=(3,4)`、`pp=&pt`、`p=&x`、`q=&z`，断点第 16 行；8 通过 + 3 失败 + `continue`→exitCode 4；既有 29 个 DAP 测试（含 231 轮复合表达式）全过；
  - dap 29→**30**、全仓 1304→**1305**（checks 339、test_cmd 16、conformance 13 不变）；诊断码 99 不变；
  - **本地门**：exit 0 / **1305** / 93 行 / **878.7s**（本轮机器较慢；含 Linux musl 交叉 check）；conformance 13 / 61.46s；探针 8 / 2.55s；DAP 30 / 3.28s；test_cmd 16 / 4.43s；checks 339+1 ignored / 159.18s；**门后孤儿 0**；
  - **门小插曲**：首次门 clippy 失败（测试文档注释 `/// + 成员...` 被当 markdown 列表续行 → `doc_lazy_continuation`；纯注释/风格）；改注释后 clippy 0、重跑全门通过；首次失败门 344.2s 不计最终门；
  - **CI/release**：CI run `50272728792` **success**（Windows 1305 + Ubuntu），release run `50272728888` **success**（dev-latest 173,541,781 B，digest `c260aa23...` 与 SHA256SUMS-linux 一致）。
- 报告：首跑（`8fc8d8d`）13 / 64.14s / 探针 2.95s / wall 70.21s；**收口重跑（`d7a379f`）13 / 61.86s / 探针 2.77s / wall 67.11s**；groups 226/226 / ELF true / grammar 4。
- 证据：`docs/l6/dap-pointer-arithmetic-2026-12-18.md`、21 §221；代码基线 `d7a379f`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24/GAP-25 未关闭。
- 账本：项目已用 **93/100**（剩 7 轮：236–242）；目标 3/10（剩 7 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：DAP `*p.f()`/方法调用、`(*p + 1)` 括号内表达式、`*p + 1 + *q`、`*p + 2 * 3`、`*p + (*pp).x`、`Vec` 各层 >8、payload 多层、>32 数组后段、`Vec` 闭包、函数调用/浮点/char/寄存器、词法块隐藏、CFI/多帧、pause、跨平台/裸机、`&mut str` 显示、`Vec<*const T>` 元素自动解引用；`lanc test` 字符串/聚合比较断言、断言宏、参数化、跨文件 fixture；`with_capacity`/`try_reserve`/`drain`/`Vec` 切片/`&&Vec<T>` 下标；`str` 写入/比较；聚合 `==`；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 236 轮起，继续优先待修清单）

1. CI run `50272728792`（`d7a379f`）已确认 **success**（Windows 1305 + Ubuntu）；release `50272728888` **success**；直接开始第 236 轮。
2. **待修主线（剩 7 轮：236–242，优先待修清单）**：
   - **DAP 剩余**：`*p.f()`/方法调用、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧、pause、跨平台/裸机、`&mut str` 显示、`Vec<*const T>` 元素自动解引用；
   - **`Vec` 后续**：`&&Vec<T>` 下标、`Vec` 切片 `v[a..b]`、`vec_iter`、`with_capacity`、`vec_get` owned 设计、`&mut Vec` 内建自动解引用、`vec_clear`/`vec_free` 特殊元素析构语义专门验证；
   - **`lanc test` 剩余**：字符串/聚合/枚举比较断言（需与聚合 `==` 设计一致）、断言宏/格式化消息、参数化、跨文件 fixture、`--fail-fast`；
   - **编译器/语言**：聚合/枚举/字符串 `==` 语义；`str` 写入/比较；`&mut [T]` 类似 unsizing；其它胖引用转换；**元组字面量语法不存在**（如需先登记设计）；
   - **P0**：GAP-03/07/25 收口（真实硬件/多核、地址空间/syscall/UserPtr、parser 等价性/Linux 全量/独立评审）；
   - **GL-11** 各项（编译期/静态/位域/const 泛型、NLL、`Box`/`HashMap`/完整 std/async、真机/性能/独立验证、SMP/Cap/FFI/Drop）；
   - **资产/平台**：Windows full/portable/deb 更新、Linux 全量（OQ-U-01）、真机、独立评审。
3. 每轮收尾仍按既有纪律：`scripts\check.cmd` 绿（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 保 UTF-8 BOM）→ 更新 manifest/HANDOFF/待修/`17`/`22`/`21`/`AGENTS.md` → `sync-workspace.ps1` → `同步AI规则.ps1` → 代码/规则/文档/`docs_commit` 提交 → push → 验证 `HEAD==origin/main`、镜像 `-Check`、门后孤儿 0 → 覆盖本文件。
4. 并行 AI 提醒：同步前先核对 `git log`/`git status`，不要覆盖/回滚；桌面与镜像一致。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-90.md`（100 轮待 242）、`final-audit-2026-12-18-80.md`、`final-audit-2026-12-17-70.md`、`-60.md`、`final-audit-2026-12-16-50.md`；DAP/测试/编译器证据：`docs/l6/dap-pointer-arithmetic-2026-12-18.md`、`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、`docs/l6/lanc-test-assert-ne-2026-12-18.md`、`docs/l6/mut-str-target-2026-12-18.md`、`docs/l6/dap-compound-pointer-2026-12-18.md`、`docs/l6/lanc-test-assert-messages-2026-12-18.md`、`docs/l6/conformance-expansion-2026-12-18.md`、`docs/l6/dap-pointer-to-pointer-2026-12-18.md`、`docs/l6/vec-insert-remove-2026-12-18.md`、`docs/l6/vec-clear-free-owned-2026-12-18.md`、`docs/l6/vec-owned-elements-2026-12-18.md`、`docs/l6/vec-index-refs-2026-12-18.md`、`docs/l6/vec-index-2026-12-18.md`、`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/*-2026-12-17.md`；历史：`21` 章 §162–§221
- 门：`scripts\check.cmd`（基线 **1305 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 Man 生成的 `a.out` 见 P-16；`TEMP` 不得为中文/含空格路径（QEMU boot 串口为空）；**测试/源码注释以 `/// + ...` 开头会被 clippy 当 markdown 列表续行**（`doc_lazy_continuation`；改行首词/缩进）。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–234 轮全绿（220 首次红→修复后绿）；`d7a379f` CI `50272728792` **全绿**；Rust 固定 1.100.1。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`d7a379f` run `50272728888` **success**（dev-latest 173,541,781 B）；`e4d43b5` run `50267480421` success（dev-latest 173,542,802 B）；`5185a4b` run `50262732078` success（173,540,099 B）；`0805f98` run `50060424199` failure（未替换）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond[, msg])`（BI-26）、`assert_eq(a, b[, msg])`（BI-27）、`assert_ne(a, b[, msg])`（BI-28；233）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211）、`--shuffle[=<种子>]`（218）；**未做**：字符串/聚合/枚举比较、断言宏/格式化消息、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针地址、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 元素（前 8）、嵌套 `Vec<Vec<T>>`/`Vec<Struct>`、固定数组（≤32 全字段；>32 前 32；`a[≥32]` 报错）、枚举变体+payload、`evaluate` 成员/下标路径、`evaluate *p`（221 标量+聚合/枚举/String/Vec；222 路径目标；228 连续 `*` 前缀逐层 `**pp`；231 括号解引用接成员 `(*pp).x`、路径指针自动解一层 `p.x`/`h.p.x`/`*h.p.x`、`*p + 1` 标量组合；**235 复合指针算术 `(*pp).x + 1`/`(*pp).x * 2 + 1`/`(*pp).x + *q`、`*p + *q`/`*p * *q`/`*p == *q`**）、`Vec<&str>`/`Vec<&[T]>`（217）、`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>`（220）、自引用结构体指针真实 DIE（222）、指针链真实 DIE（228）；非 ASCII 错误不崩溃。
- DAP 未做：`*p.f()`/方法调用、`(*p + 1)` 括号内表达式、`*p + 1 + *q`、`*p + 2 * 3`、`*p + (*pp).x`、`Vec<*const T>` 元素自动解引用、`Vec` 各层前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 闭包未验证、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全（`new/len/push/pop/get/set/clear/free/insert/remove/capacity/reserve/shrink_to_fit`）；下标（223 值、224 `&Vec`/`&mut Vec`；仅 Copy 元素、`usize`、越界 trap）；owned 元素（225/226/227/234）；显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、`&mut String as &mut str`（232）、实参隐式 `&String`/`&mut String`→`&str`（210）、构造器字段隐式（212）、内建 `&str` 形参隐式（213）、数组字面量按期望类型（214）、`Vec` 元素实参隐式（215）、`&mut str` 形参实参（232）；`==`/`!=` 只允许标量/裸指针/引用/函数指针（208）；`Vec` 切片/`vec_iter`/`with_capacity`、`str` 写入、`&String as &dyn Trait`/`&[u8]` 等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4 + 目标 QEMU 6 次；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–235 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 235 轮）

- 代码：`d7a379f`（`crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、`docs/l6/dap-pointer-arithmetic-2026-12-18.md`）；规范：22 章 GAP-24 行；证据 `docs/l6/dap-pointer-arithmetic-2026-12-18.md`、21 §221。
- 本地门：exit 0 / **1305** / 93 result 行 / 诊断码 99 / 全门 878.7s（含 Linux musl 交叉 check）；conformance 13 / 61.46s；探针 8 / 2.55s；DAP 30 / 3.28s；test_cmd 16 / 4.43s；checks 339 + 1 ignored / 159.18s；**门后孤儿 0**；首次门 clippy 注释失败→改注释后重跑通过。
- 报告：首跑 13 / 64.14s / 探针 2.95s / wall 70.21s；收口重跑 13 / 61.86s / 探针 2.77s / wall 67.11s / commit `d7a379f`；groups 226/226 / ELF true / grammar 4。
- CI/release：`d7a379f` CI `50272728792` **success**（Windows 1305 + Ubuntu），release `50272728888` **success**（dev-latest 173,541,781 B）。
- 账本：项目 **93/100**；目标 3/10；自动轮次运行中（剩 7 轮：236–242）；下一轮第 236 轮 = 94/100、目标 4/10。
