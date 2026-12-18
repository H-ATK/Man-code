# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 226 轮已收口**（恢复后首轮；项目 **84/90**；目标第 **4/10** 轮；2026-12-18 用户“继续并每轮结束后自动下一轮”续期 80→90；自动轮次运行中）。
> 下一轮：**第 227 轮 = 85/90、目标 5/10**；剩 6 轮（227–232）。
> 80 轮审计：`docs/l9.5/final-audit-2026-12-18-80.md`。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 226 轮**（项目 **84/90**；目标 **4/10**）：**`vec_clear` / `vec_free` 对 owned 元素逐个析构**。
  - 背景：225 轮把 `vec_clear`/`vec_free` 对非 Copy 元素临时拒绝（旧行为只置 len 0 / 只 free 缓冲 → 元素泄漏）；本轮按“MIR 携带元素类型 + 逐个析构”真正实现；
  - `mir.rs`：`VecClear { vec, elem, ret }`、`VecFree { value, elem, ret }`；`lower.rs` Clear/Free 从 `args[0].ty` 取 `TyData::Vec(elem)` 填入（`VecFree` 仍标 moved）；
  - `emit.rs`：`collect_drop_types` 扫描 `VecSet | VecClear | VecFree` 元素类型；`emit_vec_helpers` 为 needs_drop 元素生成 `@__man_vec_drop_elems_<id>(ptr %data, i64 %len)`（`for i in 0..len drop(data+i*size)`）；`VecClear` 先 drop_elems 再 `store len=0`（cap/缓冲保留可复用）；`VecFree` extract ptr/len → drop_elems → `free`；Copy 元素不生成 helper（行为同旧）；
  - `check.rs`：移除 225 对 clear/free 非 Copy 的 `E-UNSUPPORTED` 拒绝（`vec_free` 仍须 unsafe；`vec_get` 非 Copy 拒绝保留）；
  - 回归 `vec_owned_element_ops_are_sound`（扩展，exitCode **63**）：base 51 + `Vec<String>` clear→len0→push→len1→pop1 + free + `Vec<String>` free + `Vec<Vec<i64>>` clear→push→len1→free；新 `vec_owned_clear_and_free_drop_elements`（exitCode **10**）；手工探针 exitCode 12；
  - checks 331→**332**、全仓 1292→**1293**；13 章 §13.4、手册 `Vec` 速查更新；
  - **本地门**：首轮门 clippy `collapsible_match`（`collect_drop_types` 的 `if let` + `match`）→ 合并模式后重跑；最终 exit 0 / **1293** / 93 行 / **640.1s**（含 Linux musl 交叉 check）；conformance 122.54s；探针 11.24s；DAP 27 测试 8.48s；test_cmd 14 测试 15.98s；checks 332+1 ignored 162.10s；**门后孤儿 0**；
  - **CI/release**：release run `50216222304` **success**（dev-latest Linux full **173,546,293 B**，digest `42dd5c74...` 与 SHA256SUMS-linux 一致）；CI run `50216222440` **success**（Windows 1293 项全过 + Ubuntu 绿）。
- 报告：首跑（`fef177d`）13 / 83.35s / 探针 2.47s / wall 88.28s；**收口重跑（`4134c69`）13 / 83.07s / 探针 2.53s / wall 88.31s**；groups 211/211 / ELF true / grammar 4。
- 证据：`docs/l6/vec-clear-free-owned-2026-12-18.md`、21 §212；代码基线 `4134c69`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24 未关闭。
- 账本：项目已用 84/90（剩 6 轮：227–232）；目标 4/10（剩 6 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：`vec_get` owned 未实现；`vec_insert`/`remove`/`iter`；`Vec` 切片 `v[a..b]`；`&&Vec<T>` 下标；`vec_clear`/`vec_free` 对 `Shared`/`CriticalSection`/Cap 等特殊元素析构语义未专门验证；`vec_pop` 返回值直接丢弃是否析构未审；`**pp`/复合表达式；`lanc test` 参数化/跨文件 fixture；聚合 `==` 语义；P0；GL-11；Windows 资产/Linux 全量。

## 二、下一步做什么（第 227 轮）

1. CI run `50216222440`（`4134c69`）已确认 **success**（Windows 1293 + Ubuntu）；release `50216222304` **success**；直接开始第 227 轮。
2. **继续待修主线**（剩 6 轮：227–232）：
   - `Vec` 后续：`vec_insert`/`remove`/`iter`、`Vec` 切片 `v[a..b]`、`&&Vec<T>` 下标、`vec_get` owned 设计；`vec_set`/`vec_clear`/`vec_free` 特殊元素析构语义审计；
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
4. **额度**：续期 80→90；当前 84/90；剩 6 轮（227–232）；到 90 轮或真实阻塞再停。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-80.md`、`final-audit-2026-12-17-70.md`、`-60.md`、`final-audit-2026-12-16-50.md`；DAP/测试/编译器证据：`docs/l6/vec-clear-free-owned-2026-12-18.md`、`docs/l6/vec-owned-elements-2026-12-18.md`、`docs/l6/vec-index-refs-2026-12-18.md`、`docs/l6/vec-index-2026-12-18.md`、`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/slice-cast-2026-12-17.md`、`docs/l6/string-ref-cast-2026-12-17.md`、`docs/l6/equality-types-2026-12-17.md`、`docs/l6/dap-nested-vec-2026-12-17.md`、`docs/l6/string-arg-coercion-2026-12-17.md`、`docs/l6/lanc-test-auto-panic-2026-12-17.md`、`docs/l6/ctor-string-coercion-2026-12-17.md`、`docs/l6/builtin-str-coercion-2026-12-17.md`、`docs/l6/array-str-coercion-2026-12-17.md`、`docs/l6/vec-str-coercion-2026-12-17.md`、`docs/l6/dap-pointer-deref-2026-12-17.md`、`docs/l6/dap-vec-str-refs-2026-12-17.md`、`docs/l6/lanc-test-shuffle-2026-12-17.md`、`docs/l6/lanc-test-assert-eq-message-2026-12-17.md`、`docs/l6/dap-vec-aggregate-refs-2026-12-17.md`、`docs/l6/dap-aggregate-pointer-die-2026-12-17.md`、`docs/l6/dap-self-ref-pointer-path-deref-2026-12-18.md`；历史：`21` 章 §162–§212
- 门：`scripts\check.cmd`（基线 **1293 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 Man 生成的 `a.out` 见 P-16；`TEMP` 不得为中文/含空格路径（QEMU boot 串口为空）。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–225 轮全绿（220 首次红→修复后绿）；`4134c69` CI `50216222440` **全绿**；Rust 固定 1.100.1。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`4134c69` run `50216222304` **success**（dev-latest 173,546,293 B）；`8163996` run `50197536081` success（173,535,072 B）；`0805f98` run `50060424199` failure（未替换）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond)`（BI-26）、`assert_eq(a,b)`（BI-27；同类型标量；**219 轮起失败先打印两侧值**）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211 轮）、`--shuffle[=<种子>]`（218 轮）；**未做**：参数化、字符串/聚合/枚举比较、跨文件 fixture、`assert(cond)`/`assert_eq` 自定义消息、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针地址、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 元素（前 8）、嵌套 `Vec<Vec<T>>`/`Vec<Struct>`、固定数组（≤32 全字段；>32 前 32；`a[≥32]` 报错）、枚举变体+payload、`evaluate` 成员/下标路径、`evaluate *p`（**221 轮起标量+聚合/枚举/String/Vec；222 轮起支持路径目标 `*h.p`/`*node.next`**）、`Vec<&str>`/`Vec<&[T]>`（217）、`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>`（220）、自引用结构体指针真实 DIE（222：`Node.next`=`Node *`）；非 ASCII 错误不崩溃。
- DAP 未做：`**pp`（指针的指针）仍 `void *`、`*p + 1`/`(*pp).x`/`*h.p.x` 复合表达式、`Vec<*const T>` 元素自动解引用、`Vec` 各层前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 闭包未验证、payload 不可表示字段（结构体 partial 已做）、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec<T>` 下标（223 值 `v[i]`/`v[i]=x`；224 `&Vec`/`&mut Vec` 下标；仅 Copy 元素、`usize` 下标、越界 trap、读不搬走 Vec）；`Vec` owned 元素（225：`vec_get` 非 Copy 拒绝、`vec_set` 析构旧值、`vec_pop` move；226：`vec_clear`/`vec_free` 逐个析构后归零/释放；`vec_push` move 进；作用域 `drop(v)` 逐个析构）；显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、实参隐式 `&String`/`&mut String`→`&str`（210）、构造器字段隐式（212）、内建 `&str` 形参隐式（213）、数组字面量按期望类型（214）、`Vec` 元素实参隐式（215）已支持；`==`/`!=` 只允许标量/裸指针/引用/函数指针（208）；`Vec` 切片/`vec_insert`/`remove`/`iter`、`&mut str` 目标、`&String as &dyn Trait`/`&[u8]` 等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- 测试孤儿：第 189 轮根因已修；第 189–226 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 226 轮）

- 代码：`4134c69`（`crates/l-mir/src/mir.rs`、`crates/l-mir/src/lower.rs`、`crates/l-hir/src/check.rs`、`crates/l-codegen-llvm/src/emit.rs`、`crates/lanc/tests/checks.rs`、`docs/l6/vec-clear-free-owned-2026-12-18.md`、`docs/manual/00-零基础教程.md`）；证据 `docs/l6/vec-clear-free-owned-2026-12-18.md`、21 §212。
- 本地门：exit 0 / **1293** / 93 result 行 / 诊断码 99 / 全门 640.1s（含 Linux musl 交叉 check）；conformance 13 / 122.54s；探针 8 / 11.24s；DAP 27 / 8.48s；test_cmd 14 / 15.98s；checks 332 + 1 ignored / 162.10s；**门后孤儿 0**。
- 报告：首跑 13 / 83.35s / 探针 2.47s / wall 88.28s；收口重跑 13 / 83.07s / 探针 2.53s / wall 88.31s / commit `4134c69`；groups 211/211 / ELF true / grammar 4。
- CI/release：`4134c69` CI `50216222440` **success**（Windows 1293 + Ubuntu），release `50216222304` **success**（dev-latest 173,546,293 B）。
- 账本：项目已用 **84/90**（剩 6）；目标 4/10（剩 6）；下一轮第 227 轮 = 85/90、目标 5/10。
