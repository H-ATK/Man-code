# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 227 轮已收口**（项目 **85/90**；目标第 **5/10** 轮；2026-12-18 用户“继续并每轮结束后自动下一轮”续期 80→90；自动轮次运行中）。
> 下一轮：**第 228 轮 = 86/90、目标 6/10**；剩 5 轮（228–232）。
> 80 轮审计：`docs/l9.5/final-audit-2026-12-18-80.md`。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 227 轮**（项目 **85/90**；目标 **5/10**）：**`vec_insert` / `vec_remove`**。
  - `vec_insert(v, index, value)`：`v` 可变地点、`index: usize`、`0 <= index <= len`（==len 追加；>len trap）；值类型 `T`（含 `&String`→`&str` 强转）；owned 值 move 进（`E-USE-AFTER-MOVE`）；容量不足倍增（malloc 失败 panic；增长在移位前）；`[index..len)` `llvm.memmove` 右移；`len+1`；
  - `vec_remove(v, index) -> T`：`v` 可变地点、`index: usize`、`index < len`（否则 trap）；取 `index` 处值返回（owned = move 出）；`[index+1..len)` 左移；`len-1`；不缩容量；
  - CS：`vec_insert` 可能分配 → `E-CS-EFFECT`（点名 `vec_insert`）；`vec_remove` 只 memmove → CS 内允许；Copy 与 owned 元素均支持；
  - 实现：`hir.rs` `VecBuiltin::{Insert, Remove}`；`resolve.rs` 名字；`check.rs` 两臂（arity/可变地点/`Vec<T>`/usize 下标/值+强转/返回）；`mir.rs` `VecInsert`/`VecRemove`；`lower.rs`（`args[0].ty` 取 elem；Insert 值 `mark_operand_moved`）；`dce/print/verify`（读写/打印/返回类型/used locals/CS 效果）；`l-borrow/check.rs`；`move_check.rs`；`emit.rs` 生成 `@__man_vec_insert_<id>`/`@__man_vec_remove_<id>` + helper 调用；
  - 回归 `vec_insert_and_remove_runs`（新）：Copy `Vec<i64>` → exitCode **32**（1312）；Owned `Vec<String>` → exitCode **222**；`vec_insert_remove_rules_and_traps`（新）：不可变/`i64` 下标/owned move/CS Insert/Insert 与 Remove 越界 trap（2s 不退出+整树 kill）；
  - checks 332→**334**、全仓 1293→**1295**；13 章 §13.4、手册更新；
  - **本地门**：exit 0 / **1295** / 93 行 / **599.3s**（含 Linux musl 交叉 check）；conformance 79.44s；探针 2.43s；DAP 27 测试 9.34s；test_cmd 14 测试 4.09s；checks 334+1 ignored 161.62s；**门后孤儿 0**；
  - **CI/release**：release run `50219317461` **success**（dev-latest Linux full **173,539,190 B**，digest `dfe77be0...` 与 SHA256SUMS-linux 一致）；CI run `50219317381` **success**（Windows 1295 项全过 + Ubuntu 绿）。
- 报告：首跑（`dd152d3`）13 / 78.1s / 探针 2.46s / wall 83.07s；**收口重跑（`ba54f9e`）13 / 78.64s / 探针 2.64s / wall 84.12s**；groups 211/211 / ELF true / grammar 4。
- 证据：`docs/l6/vec-insert-remove-2026-12-18.md`、21 §213；代码基线 `ba54f9e`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24 未关闭。
- 账本：项目已用 85/90（剩 5 轮：228–232）；目标 5/10（剩 5 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：`&&Vec<T>` 下标；`Vec` 切片 `v[a..b]`；`vec_iter`；`vec_get` owned；`vec_insert`/`vec_remove` 的 `&mut Vec` 自动解引用（与 vec_push 一致未做）；`vec_reserve`/`with_capacity`/`shrink_to_fit`；`vec_clear`/`vec_free` 特殊元素（`Shared`/`CriticalSection`/Cap）析构语义未专门验证；`vec_pop`/`vec_remove` 返回值丢弃是否析构未审；`**pp`/复合表达式；`lanc test` 参数化/跨文件 fixture；聚合 `==` 语义；P0；GL-11；Windows 资产/Linux 全量。

## 二、下一步做什么（第 228 轮）

1. CI run `50219317381`（`ba54f9e`）已确认 **success**（Windows 1295 + Ubuntu）；release `50219317461` **success**；直接开始第 228 轮。
2. **继续待修主线**（剩 5 轮：228–232）：
   - `Vec` 后续：`&&Vec<T>` 下标、`Vec` 切片 `v[a..b]`、`vec_iter`、`vec_get` owned 设计、`vec_reserve`/`shrink_to_fit`；`vec_clear`/`vec_free` 特殊元素析构语义审计；
   - `lanc test` 参数化/跨文件 fixture；`assert`/`assert_eq` 自定义消息；
   - DAP：`**pp`/复合表达式、`Vec` 各层前 8 项、payload 仅一层、>32 数组后段、CFI/多帧、pause、跨平台；
   - 编译器：聚合/枚举/字符串 `==` 语义；`&mut str` 目标；其它胖引用转换；
   - P0 GAP-03/07/25、GAP-25 收尾、GL-11、Linux 全量/真机/独立评审、Windows 资产（仍 2026-12-12 旧包）。
3. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 必须保 UTF-8 BOM）；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`、必要时 `KNOWN_PITFALLS.md`。
   - 注意**并行 AI**：可能同时改文档并提交；同步前先核对（`git log`/`git status`），不要覆盖/回滚；桌面与镜像一致。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。
4. **额度**：续期 80→90；当前 85/90；剩 5 轮（228–232）；到 90 轮或真实阻塞再停。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-80.md`、`final-audit-2026-12-17-70.md`、`-60.md`、`final-audit-2026-12-16-50.md`；DAP/测试/编译器证据：`docs/l6/vec-insert-remove-2026-12-18.md`、`docs/l6/vec-clear-free-owned-2026-12-18.md`、`docs/l6/vec-owned-elements-2026-12-18.md`、`docs/l6/vec-index-refs-2026-12-18.md`、`docs/l6/vec-index-2026-12-18.md`、`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/slice-cast-2026-12-17.md`、`docs/l6/string-ref-cast-2026-12-17.md`、`docs/l6/equality-types-2026-12-17.md`、`docs/l6/dap-nested-vec-2026-12-17.md`、`docs/l6/string-arg-coercion-2026-12-17.md`、`docs/l6/lanc-test-auto-panic-2026-12-17.md`、`docs/l6/ctor-string-coercion-2026-12-17.md`、`docs/l6/builtin-str-coercion-2026-12-17.md`、`docs/l6/array-str-coercion-2026-12-17.md`、`docs/l6/vec-str-coercion-2026-12-17.md`、`docs/l6/dap-pointer-deref-2026-12-17.md`、`docs/l6/dap-vec-str-refs-2026-12-17.md`、`docs/l6/lanc-test-shuffle-2026-12-17.md`、`docs/l6/lanc-test-assert-eq-message-2026-12-17.md`、`docs/l6/dap-vec-aggregate-refs-2026-12-17.md`、`docs/l6/dap-aggregate-pointer-die-2026-12-17.md`、`docs/l6/dap-self-ref-pointer-path-deref-2026-12-18.md`；历史：`21` 章 §162–§213
- 门：`scripts\check.cmd`（基线 **1295 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 Man 生成的 `a.out` 见 P-16；`TEMP` 不得为中文/含空格路径（QEMU boot 串口为空）。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–226 轮全绿（220 首次红→修复后绿）；`ba54f9e` CI `50219317381` **全绿**；Rust 固定 1.100.1。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`ba54f9e` run `50219317461` **success**（dev-latest 173,539,190 B）；`4134c69` run `50216222304` success（173,546,293 B）；`0805f98` run `50060424199` failure（未替换）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond)`（BI-26）、`assert_eq(a,b)`（BI-27；同类型标量；**219 轮起失败先打印两侧值**）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211 轮）、`--shuffle[=<种子>]`（218 轮）；**未做**：参数化、字符串/聚合/枚举比较、跨文件 fixture、`assert(cond)`/`assert_eq` 自定义消息、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针地址、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 元素（前 8）、嵌套 `Vec<Vec<T>>`/`Vec<Struct>`、固定数组（≤32 全字段；>32 前 32；`a[≥32]` 报错）、枚举变体+payload、`evaluate` 成员/下标路径、`evaluate *p`（**221 轮起标量+聚合/枚举/String/Vec；222 轮起支持路径目标 `*h.p`/`*node.next`**）、`Vec<&str>`/`Vec<&[T]>`（217）、`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>`（220）、自引用结构体指针真实 DIE（222：`Node.next`=`Node *`）；非 ASCII 错误不崩溃。
- DAP 未做：`**pp`（指针的指针）仍 `void *`、`*p + 1`/`(*pp).x`/`*h.p.x` 复合表达式、`Vec<*const T>` 元素自动解引用、`Vec` 各层前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 闭包未验证、payload 不可表示字段（结构体 partial 已做）、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全（`new/len/push/pop/get/set/clear/free/insert/remove`）；下标（223 值 `v[i]`/`v[i]=x`；224 `&Vec`/`&mut Vec`；仅 Copy 元素、`usize`、越界 trap）；owned 元素（225 `vec_get` 非 Copy 拒绝、`vec_set` 析构旧值、`vec_pop` move；226 `vec_clear`/`vec_free` 逐个析构；227 `vec_insert`/`vec_remove` memmove + move 安全）；显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、实参隐式 `&String`/`&mut String`→`&str`（210）、构造器字段隐式（212）、内建 `&str` 形参隐式（213）、数组字面量按期望类型（214）、`Vec` 元素实参隐式（215）已支持；`==`/`!=` 只允许标量/裸指针/引用/函数指针（208）；`Vec` 切片/`vec_iter`、`&mut str` 目标、`&String as &dyn Trait`/`&[u8]` 等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- 测试孤儿：第 189 轮根因已修；第 189–227 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 227 轮）

- 代码：`ba54f9e`（`crates/l-hir/src/hir.rs`、`resolve.rs`、`check.rs`、`crates/l-mir/src/{mir,lower,dce,print,verify}.rs`、`crates/l-borrow/src/{check,move_check}.rs`、`crates/l-codegen-llvm/src/emit.rs`、`crates/lanc/tests/checks.rs`、`docs/l6/vec-insert-remove-2026-12-18.md`、`docs/manual/00-零基础教程.md`）；证据 `docs/l6/vec-insert-remove-2026-12-18.md`、21 §213。
- 本地门：exit 0 / **1295** / 93 result 行 / 诊断码 99 / 全门 599.3s（含 Linux musl 交叉 check）；conformance 13 / 79.44s；探针 8 / 2.43s；DAP 27 / 9.34s；test_cmd 14 / 4.09s；checks 334 + 1 ignored / 161.62s；**门后孤儿 0**。
- 报告：首跑 13 / 78.1s / 探针 2.46s / wall 83.07s；收口重跑 13 / 78.64s / 探针 2.64s / wall 84.12s / commit `ba54f9e`；groups 211/211 / ELF true / grammar 4。
- CI/release：`ba54f9e` CI `50219317381` **success**（Windows 1295 + Ubuntu），release `50219317461` **success**（dev-latest 173,539,190 B）。
- 账本：项目已用 **85/90**（剩 5）；目标 5/10（剩 5）；下一轮第 228 轮 = 86/90、目标 6/10。
