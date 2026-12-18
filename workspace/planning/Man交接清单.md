# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 232 轮已收口**（项目 **90/90**；目标第 **10/10** 轮；2026-12-18 用户“继续并每轮结束后自动下一轮”续期 80→90 **已用尽**）。
> **⛔ 额度用尽 → 自动轮次停止；需用户再次续期（→100）后从第 233 轮继续。**
> **⏸ 用户 2026-12-18 指示“本轮结束后先暂停”：第 232 轮已收口；当前暂停；续期并说“继续”后从第 233 轮开始。**
> **90 轮审计：`docs/l9.5/final-audit-2026-12-18-90.md`**（80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 232 轮**（项目 **90/90**；目标 **10/10** = 额度最后一轮）：**`&mut String as &mut str`（`&mut str` 目标）**。
  - 显式 `&mut String as &mut str` 允许（`StrFromString` 读 ptr/len 构造 `{ptr,len}`，不分配）；`&mut str` 形参实参 `&mut s` 隐式转；`&mut String as &str`/`&String as &str` 不变；
  - `&String as &mut str` 仍 `E-CAST-INVALID`（不可变来源无可变权限）；`take(&s)`（`&mut str` 形参）→ `E-TYPE-MISMATCH`；返回指向局部 String 的 `&mut str` 仍 `E-BORROW-ESCAPE`；
  - `&mut str` 可作参数/局部/字段类型、读 `.len`、打印/插值、再传出；**不提供**对 `str` 的写入/下标/切片（当前为只读视图，诚实边界）；
  - 实现：`check.rs::coerce_ref_string_to_str` 去掉目标 `!*mutable` 限制（`(want_str, want_mut)` + 源 `src_mut`；`want_mut && !src_mut` 返回 false）；06 章 C6-4/`str` 行/转换表/§3.6.5、08 章 `as` 行更新；既有 `string_ref_cast_to_str_reads_ptr_and_len` 的 `bad_mut` 改为 `&String as &mut str`；
  - 回归 `mut_str_target_unsizing`（新）：`s="hello"`、`t="abcd"` → `(&mut s) as &mut str` len 5、`slen(&mut s)` 5、`&mut String` 变量强转 len 4 → print `5 5 4`（exit 0）；`--check` 三类负例 `E-CAST-INVALID`/`E-TYPE-MISMATCH`/`E-BORROW-ESCAPE`；
  - checks 336→**337**、全仓 1300→**1301**（dap 29、test_cmd 15、conformance 13 不变）；诊断码 99 不变；
  - **本地门**：exit 0 / **1301** / 93 行 / **589.2s**（含 Linux musl 交叉 check）；conformance 13 / 97.99s；探针 8 / 3.11s；DAP 29 / 9.47s；test_cmd 15 / 8.63s；checks 337+1 ignored / 161.96s；**门后孤儿 0**；
  - **CI/release**：release run `50235542249` **success**（dev-latest Linux full **173,540,552 B**，digest `df323daa...` 与 SHA256SUMS-linux 一致）；CI run `50235542266` **success**（Windows 1301 项全过 + Ubuntu 绿）。
- 报告：首跑（`95d9475`）13 / 105.9s / 探针 3.49s / wall 111.78s；**收口重跑（`85c9fa6`）13 / 98.33s / 探针 2.87s / wall 103.7s**；groups 226/226 / ELF true / grammar 4。
- 证据：`docs/l6/mut-str-target-2026-12-18.md`、21 §218；代码基线 `85c9fa6`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24/GAP-25 未关闭；**90 轮审计 `docs/l9.5/final-audit-2026-12-18-90.md`**。
- 账本：项目已用 **90/90**；目标 **10/10**；**额度用尽 → 自动轮次停止**；需用户续期（→100）后从第 233 轮继续。
- 仍没做（本轮不假装）：`str` 写入/可变操作（`&mut str` 只读视图）；`str` 的 `==`/比较（走 `str_eq`/`string_eq_str`）；`&mut str` DAP 显示未验证（可能显示 `str *`）；`&mut [T]` 类似 unsizing；其它胖引用转换（`&String as &dyn Trait`/`&[u8]`）；`assert_ne`/字符串/聚合比较/断言宏；`lanc test` 参数化/跨文件 fixture/`--fail-fast`；`&&Vec<T>`/`Vec` 切片/`vec_iter`/`vec_reserve`/`vec_get` owned；DAP 剩余（`(*pp).x + 1`/`*p + *q`/`*p.f()`、`Vec` 各层、CFI/多帧/pause）；聚合 `==`；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（续期后 / 第 233 轮起）

1. **先让用户续期额度（→100）**；未续期前不自动开新轮（额度用尽；本轮已确认 CI `50235542266` **success**、release `50235542249` **success**）。
2. 续期后按 `final-audit-2026-12-18-90.md` §5 的优先级继续：
   - **P0**：GAP-03/07/25 收口（真实硬件/多核、地址空间/syscall/UserPtr、parser 等价性/Linux 全量/独立评审）；
   - **GAP-24**：CFI/多帧、pause、跨平台/裸机、`Vec` 各层 >8、payload 多层、>32 数组后段、更复杂复合表达式、浮点/char/寄存器求值；
   - **lanc test**：`assert_ne`、字符串/聚合/枚举比较（与聚合 `==` 设计一致）、断言宏/格式化消息、参数化、跨文件 fixture、`--fail-fast`；
   - **Vec/切片**：`&&Vec<T>` 下标、`Vec` 切片 `v[a..b]`、`vec_iter`、`vec_reserve`/`with_capacity`/`shrink_to_fit`、`vec_get` owned 设计、`&mut Vec` 自动解引用、`vec_clear`/`vec_free` 特殊元素析构语义专门验证；
   - **str/比较**：`str` 的 `==`/比较、`&mut str` 写/切片或收紧为只读视图并文档化、`&mut [T]` 类似 unsizing、其它胖引用转换；
   - **GL-11**：编译期/静态/位域/const 泛型、NLL、`Box`/`HashMap`/完整 std/async、真机/性能/独立验证、SMP/Cap/FFI/Drop；
   - **资产/平台**：Windows full/portable/deb 更新、Linux 全量（OQ-U-01）、真机、独立评审、parser 完整等价性。
3. 每轮收尾仍按既有纪律：`scripts\check.cmd` 绿（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 保 UTF-8 BOM）→ 更新 manifest/HANDOFF/待修/`17`/`22`/`21`/`AGENTS.md` → `sync-workspace.ps1` → `同步AI规则.ps1` → 代码/规则/文档/`docs_commit` 提交 → push → 验证 `HEAD==origin/main`、镜像 `-Check`、门后孤儿 0 → 覆盖本文件。
4. 并行 AI 提醒：同步前先核对 `git log`/`git status`，不要覆盖/回滚；桌面与镜像一致。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：**`docs/l9.5/final-audit-2026-12-18-90.md`**、`final-audit-2026-12-18-80.md`、`final-audit-2026-12-17-70.md`、`-60.md`、`final-audit-2026-12-16-50.md`；DAP/测试/编译器证据：`docs/l6/mut-str-target-2026-12-18.md`、`docs/l6/dap-compound-pointer-2026-12-18.md`、`docs/l6/lanc-test-assert-messages-2026-12-18.md`、`docs/l6/conformance-expansion-2026-12-18.md`、`docs/l6/dap-pointer-to-pointer-2026-12-18.md`、`docs/l6/vec-insert-remove-2026-12-18.md`、`docs/l6/vec-clear-free-owned-2026-12-18.md`、`docs/l6/vec-owned-elements-2026-12-18.md`、`docs/l6/vec-index-refs-2026-12-18.md`、`docs/l6/vec-index-2026-12-18.md`、`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/*-2026-12-17.md`；历史：`21` 章 §162–§218
- 门：`scripts\check.cmd`（基线 **1301 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 Man 生成的 `a.out` 见 P-16；`TEMP` 不得为中文/含空格路径（QEMU boot 串口为空）。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–231 轮全绿（220 首次红→修复后绿）；`85c9fa6` CI `50235542266` **全绿**；Rust 固定 1.100.1。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`85c9fa6` run `50235542249` **success**（dev-latest 173,540,552 B）；`ddbf561` run `50232383830` success（173,538,769 B）；`0805f98` run `50060424199` failure（未替换）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond[, msg])`（BI-26）、`assert_eq(a, b[, msg])`（BI-27；同类型标量；219 两侧值；230 自定义 `&str` 消息）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211）、`--shuffle[=<种子>]`（218）；**未做**：`assert_ne`、字符串/聚合/枚举比较、断言宏/格式化消息、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针地址、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 元素（前 8）、嵌套 `Vec<Vec<T>>`/`Vec<Struct>`、固定数组（≤32 全字段；>32 前 32；`a[≥32]` 报错）、枚举变体+payload、`evaluate` 成员/下标路径、`evaluate *p`（221 标量+聚合/枚举/String/Vec；222 路径目标；228 连续 `*` 前缀逐层 `**pp`；231 括号解引用接成员 `(*pp).x`、路径指针自动解一层 `p.x`/`h.p.x`/`*h.p.x`、`*p + 1` 标量组合）、`Vec<&str>`/`Vec<&[T]>`（217）、`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>`（220）、自引用结构体指针真实 DIE（222）、指针链真实 DIE（228）；非 ASCII 错误不崩溃。
- DAP 未做：`(*pp).x + 1`/`*p + *q`/`*p.f()` 更复杂组合、`Vec<*const T>` 元素自动解引用、`Vec` 各层前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 闭包未验证、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全（`new/len/push/pop/get/set/clear/free/insert/remove`）；下标（223 值、224 `&Vec`/`&mut Vec`；仅 Copy 元素、`usize`、越界 trap）；owned 元素（225/226/227）；显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、`&mut String as &mut str`（**232**）、实参隐式 `&String`/`&mut String`→`&str`（210）、构造器字段隐式（212）、内建 `&str` 形参隐式（213）、数组字面量按期望类型（214）、`Vec` 元素实参隐式（215）、`&mut str` 形参实参（232）；`==`/`!=` 只允许标量/裸指针/引用/函数指针（208）；`Vec` 切片/`vec_iter`、`str` 写入、`&String as &dyn Trait`/`&[u8]` 等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4 + 目标 QEMU 6 次；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–232 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 232 轮 = 90/90）

- 代码：`85c9fa6`（`crates/l-hir/src/check.rs`、`crates/lanc/tests/checks.rs`、`docs/l6/mut-str-target-2026-12-18.md`）；规范：06 章 C6-4/`str` 行/转换表/§3.6.5、08 章 `as` 行；证据 `docs/l6/mut-str-target-2026-12-18.md`、21 §218；**90 轮审计 `docs/l9.5/final-audit-2026-12-18-90.md`**。
- 本地门：exit 0 / **1301** / 93 result 行 / 诊断码 99 / 全门 589.2s（含 Linux musl 交叉 check）；conformance 13 / 97.99s；探针 8 / 3.11s；DAP 29 / 9.47s；test_cmd 15 / 8.63s；checks 337 + 1 ignored / 161.96s；**门后孤儿 0**。
- 报告：首跑 13 / 105.9s / 探针 3.49s / wall 111.78s；收口重跑 13 / 98.33s / 探针 2.87s / wall 103.7s / commit `85c9fa6`；groups 226/226 / ELF true / grammar 4。
- CI/release：`85c9fa6` CI `50235542266` **success**（Windows 1301 + Ubuntu），release `50235542249` **success**（dev-latest 173,540,552 B）。
- 账本：项目 **90/90**；目标 **10/10**；**额度用尽 → 自动轮次停止；需用户续期（→100）后从第 233 轮继续**。
