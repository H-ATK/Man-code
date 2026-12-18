# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 234 轮已收口**（项目 **92/100**；目标第 **2/10** 轮；自动轮次运行中；剩 8 轮：235–242）。
> 100 轮收口审计待第 242 轮；90 轮审计：`docs/l9.5/final-audit-2026-12-18-90.md`（80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 另：2026-12-18 并行新增 `docs/strategy/man-language-family-platform-plan.md`（`3917d3a`，语言族平台长期计划，**非 Gate-L 阻塞项**）——不覆盖、不回滚。

## 一、当前进行到哪一步

- **第 234 轮**（项目 **92/100**；目标 **2/10**）：**Vec 容量内建 `vec_capacity` / `vec_reserve` / `vec_shrink_to_fit`**——按待修清单 / 90 轮审计“Vec 后续”补。
  - `vec_capacity(v) -> usize`：读 `Vec` 第 3 字段（cap）；不改 Vec；可读不可变 Vec；不分配（CS 内允许）；
  - `vec_reserve(v, additional)`：`cap >= len + additional`；够用 → 不分配/不变；不够 → 循环倍增（`cap*2`，最小 4）+ malloc+memcpy(len)+free（OOM panic）；`len+additional` 溢出 → panic；元素只搬字节、不复制所有权/不析构；`v` 须可变地点；CS 内报 `E-CS-EFFECT`（点名 `vec_reserve`）；
  - `vec_shrink_to_fit(v)`：`cap > len` 缩到 `cap == len`；`len == 0` → free+ptr null+cap 0；`len > 0` → malloc(len*size)+memcpy+free（OOM panic）；`cap <= len` 不动；`v` 须可变地点；CS 内报 `E-CS-EFFECT`（点名 `vec_shrink_to_fit`）；
  - Copy/owned 元素均可用；`with_capacity`/`try_reserve`/`drain`/`retain`/`iter` 仍未做；诊断码 99 不变；
  - 实现：`hir.rs` `VecBuiltin::{Capacity, Reserve, ShrinkToFit}`；`resolve.rs`；`check.rs` 三臂；`mir.rs` 三个 Rvalue；`lower.rs` 三臂；`verify.rs` 返回/used locals/CS 效果；`dce/print/l-borrow check/move_check`；`emit.rs` 生成 `@__man_vec_reserve_<id>`（溢出 trap、循环倍增、够用不 realloc、OOM panic）与 `@__man_vec_shrink_<id>`（cap>len 才动；len==0 释放；否则重分配）；
  - 回归 `checks.rs::vec_capacity_reserve_shrink_runs_and_rules`（新）：Copy `Vec<i64>` → `0 4 4 16 5 5`（exit 0）；Owned `Vec<String>` → `4 8 2 0 0 3 2`（exit 0，元素内容/析构正确）；不可变 reserve/shrink `E-TYPE-MISMATCH`+“可变地点”、capacity 不报；`vec_reserve(v,1i64)` `E-TYPE-MISMATCH`；`vec_reserve(v)` `E-CALL-ARITY`；CS 内 reserve/shrink `E-CS-EFFECT` 分别点名、capacity 允许；`vec_reserve(v, usize::MAX)`（len 1）溢出 → exit 9；
  - checks 338→**339**、全仓 1303→**1304**（dap 29、test_cmd 16、conformance 13 不变）；13 章 §13.4、手册 `Vec` 列表/规则更新；
  - **本地门**：exit 0 / **1304** / 93 行 / **647.9s**（含 Linux musl 交叉 check）；conformance 13 / 99.20s；探针 8 / 2.79s；DAP 29 / 10.14s；test_cmd 16 / 15.77s；checks 339+1 ignored / 162.64s；**门后孤儿 0**；
  - **CI/release**：release run `50267480421` **success**（dev-latest Linux full **173,542,802 B**，digest `8ef3dbec...` 与 SHA256SUMS-linux 一致）；CI run `50267480212` **success**（Windows 1304 项全过 + Ubuntu 绿）。
- 报告：首跑（`7baf9b6`）13 / 94.81s / 探针 2.83s / wall 100.33s；**收口重跑（`e4d43b5`）13 / 92.71s / 探针 3.23s / wall 98.46s**；groups 226/226 / ELF true / grammar 4。
- 证据：`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、21 §220；代码基线 `e4d43b5`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24/GAP-25 未关闭。
- 账本：项目已用 **92/100**（剩 8 轮：235–242）；目标 2/10（剩 8 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：`with_capacity`/`try_reserve`/`drain`/`retain`/`iter`；`Vec` 切片 `v[a..b]`、`&&Vec<T>` 下标、`&mut Vec<T>` 内建自动解引用、`vec_get` owned；`vec_reserve` 容量不保证精确；倍增 `cap*2` 极端值未专项检查；shrink OOM 为 panic（非 best-effort）；`vec_clear`/`vec_free` 特殊元素析构语义未专门验证；DAP 剩余（`(*pp).x + 1`/`*p + *q`/`*p.f()`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机）；`lanc test` 字符串/聚合比较断言、断言宏/格式化消息、参数化、跨文件 fixture、`--fail-fast`；`str` 写入/比较；聚合 `==`；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 235 轮起，继续优先待修清单）

1. CI run `50267480212`（`e4d43b5`）已确认 **success**（Windows 1304 + Ubuntu）；release `50267480421` **success**；直接开始第 235 轮。
2. **待修主线（剩 8 轮：235–242，优先待修清单）**：
   - **`Vec` 后续**：`&&Vec<T>` 下标、`Vec` 切片 `v[a..b]`、`vec_iter`、`with_capacity`、`vec_get` owned 设计、`&mut Vec` 内建自动解引用、`vec_clear`/`vec_free` 特殊元素析构语义专门验证；
   - **`lanc test` 剩余**：字符串/聚合/枚举比较断言（需与聚合 `==` 设计一致）、断言宏/格式化消息、参数化、跨文件 fixture、`--fail-fast`；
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
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-90.md`（100 轮待 242）、`final-audit-2026-12-18-80.md`、`final-audit-2026-12-17-70.md`、`-60.md`、`final-audit-2026-12-16-50.md`；DAP/测试/编译器证据：`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、`docs/l6/lanc-test-assert-ne-2026-12-18.md`、`docs/l6/mut-str-target-2026-12-18.md`、`docs/l6/dap-compound-pointer-2026-12-18.md`、`docs/l6/lanc-test-assert-messages-2026-12-18.md`、`docs/l6/conformance-expansion-2026-12-18.md`、`docs/l6/dap-pointer-to-pointer-2026-12-18.md`、`docs/l6/vec-insert-remove-2026-12-18.md`、`docs/l6/vec-clear-free-owned-2026-12-18.md`、`docs/l6/vec-owned-elements-2026-12-18.md`、`docs/l6/vec-index-refs-2026-12-18.md`、`docs/l6/vec-index-2026-12-18.md`、`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/*-2026-12-17.md`；历史：`21` 章 §162–§220
- 门：`scripts\check.cmd`（基线 **1304 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 Man 生成的 `a.out` 见 P-16；`TEMP` 不得为中文/含空格路径（QEMU boot 串口为空）。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–233 轮全绿（220 首次红→修复后绿）；`e4d43b5` CI `50267480212` **全绿**；Rust 固定 1.100.1。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`e4d43b5` run `50267480421` **success**（dev-latest 173,542,802 B）；`5185a4b` run `50262732078` success（173,540,099 B）；`0805f98` run `50060424199` failure（未替换）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond[, msg])`（BI-26）、`assert_eq(a, b[, msg])`（BI-27）、`assert_ne(a, b[, msg])`（BI-28；233）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211）、`--shuffle[=<种子>]`（218）；**未做**：字符串/聚合/枚举比较、断言宏/格式化消息、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针地址、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 元素（前 8）、嵌套 `Vec<Vec<T>>`/`Vec<Struct>`、固定数组（≤32 全字段；>32 前 32；`a[≥32]` 报错）、枚举变体+payload、`evaluate` 成员/下标路径、`evaluate *p`（221 标量+聚合/枚举/String/Vec；222 路径目标；228 连续 `*` 前缀逐层 `**pp`；231 括号解引用接成员 `(*pp).x`、路径指针自动解一层 `p.x`/`h.p.x`/`*h.p.x`、`*p + 1` 标量组合）、`Vec<&str>`/`Vec<&[T]>`（217）、`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>`（220）、自引用结构体指针真实 DIE（222）、指针链真实 DIE（228）；非 ASCII 错误不崩溃。
- DAP 未做：`(*pp).x + 1`/`*p + *q`/`*p.f()` 更复杂组合、`Vec<*const T>` 元素自动解引用、`Vec` 各层前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 闭包未验证、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全（`new/len/push/pop/get/set/clear/free/insert/remove/capacity/reserve/shrink_to_fit`）；下标（223 值、224 `&Vec`/`&mut Vec`；仅 Copy 元素、`usize`、越界 trap）；owned 元素（225/226/227/234）；显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、`&mut String as &mut str`（232）、实参隐式 `&String`/`&mut String`→`&str`（210）、构造器字段隐式（212）、内建 `&str` 形参隐式（213）、数组字面量按期望类型（214）、`Vec` 元素实参隐式（215）、`&mut str` 形参实参（232）；`==`/`!=` 只允许标量/裸指针/引用/函数指针（208）；`Vec` 切片/`vec_iter`/`with_capacity`、`str` 写入、`&String as &dyn Trait`/`&[u8]` 等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4 + 目标 QEMU 6 次；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–234 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 234 轮）

- 代码：`e4d43b5`（`crates/l-hir/src/hir.rs`/`resolve.rs`/`check.rs`、`crates/l-mir/src/mir.rs`/`lower.rs`/`verify.rs`/`dce.rs`/`print.rs`、`crates/l-borrow/src/check.rs`/`move_check.rs`、`crates/l-codegen-llvm/src/emit.rs`、`crates/lanc/tests/checks.rs`、`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`）；规范：13 章 §13.4、手册 `Vec` 列表/规则；证据 `docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、21 §220。
- 本地门：exit 0 / **1304** / 93 result 行 / 诊断码 99 / 全门 647.9s（含 Linux musl 交叉 check）；conformance 13 / 99.20s；探针 8 / 2.79s；DAP 29 / 10.14s；test_cmd 16 / 15.77s；checks 339 + 1 ignored / 162.64s；**门后孤儿 0**。
- 报告：首跑 13 / 94.81s / 探针 2.83s / wall 100.33s；收口重跑 13 / 92.71s / 探针 3.23s / wall 98.46s / commit `e4d43b5`；groups 226/226 / ELF true / grammar 4。
- CI/release：`e4d43b5` CI `50267480212` **success**（Windows 1304 + Ubuntu），release `50267480421` **success**（dev-latest 173,542,802 B）。
- 账本：项目 **92/100**；目标 2/10；自动轮次运行中（剩 8 轮：235–242）；下一轮第 235 轮 = 93/100、目标 3/10。
