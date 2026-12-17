# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-17 第 221 轮已收口**（项目 **79/80**；目标第 **9/10** 轮；2026-12-17 续期 70→80）。
> **用户 2026-12-17 指示“本轮结束后先暂停” → 自动轮次暂停；恢复后从第 222 轮 = 80/80、目标 10/10（额度最后一轮）开始。**
> 70 轮审计：`docs/l9.5/final-audit-2026-12-17-70.md`。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 221 轮**（项目 **79/80**；目标 **9/10**）：**聚合 pointee 指针真实 DWARF baseType**。
  - `emit.rs`：`DebugPointerInfo` → `(String, DebugPtrBase)`，`DebugPtrBase::{Scalar,Type(TyId),Void}`；`*const Point`/`*const Msg`/`&String`/`Vec<T> *` 发真实结构体/枚举/合成聚合 DIE 并作 `baseType`（类型名 `Point *`/`Msg *`/`String *`/`Vec<i64> *`）；
  - 自引用哨兵：结构体发字段前 `struct_ids.insert(name, 0)`；递归指针见 0 → 回退 `void *`；字段失败移除哨兵；枚举查表同样把 0 视为不可用；仅指针参数/局部时按需发被指 DIE（`show(pp: *const Point)`）；
  - DAP：`evaluate *pp` → `Point { x: 3, y: 4 }`；`*mp` → `Msg::Move(9)`；`*sp` → `"hi"`；自引用 `Node.next` 仍 `void *` 地址；`-g` 可复现保持；
  - 回归 `dap_derefs_aggregate_pointers`（新）、`dap_evaluates_pointer_deref`（216 测试更新：`*pp` 从应报错改为应解引用）、`debug_info_emits_aggregate_pointer_types`（新，`llvm-dwarfdump`）；`formats_pointer_addresses` 补 `Point *`/`Msg *`/`String *`；
  - dap 25→**26**、checks 326→**327**、全仓 1285→**1287**；诊断码 99 不变；
  - **本地门**：exit 0 / **1287** / 93 行 / **577.9s**（含 Linux musl 交叉 check）；conformance 56.68s；探针 2.81s；DAP 26 测试 9.02s；test_cmd 14 测试 5.84s；checks 327+1 ignored 161.59s；**门后孤儿 0**；
  - **CI/release**：CI run `50069927020` **success**（Windows 1287 项全过 + Ubuntu 绿）；release run `50069926979` **success**（dev-latest Linux full **173,548,580 B**，digest `927af10c...` 与 SHA256SUMS-linux 一致）。
- 报告：首跑（`b217fba`）13 / 56.68s / 探针 3.05s / wall 63.07s；**收口重跑（`9490467`）13 / 54.01s / 探针 2.94s / wall 60.02s**；groups 211/211 / ELF true / grammar 4。
- 证据：`docs/l6/dap-aggregate-pointer-die-2026-12-17.md`、21 §207；代码基线 `9490467`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24 未关闭。
- 账本：项目已用 79/80（剩 1 轮：222）；目标 9/10（剩 1 轮）；**暂停**；到 80 轮或真实阻塞再停。
- 仍没做（本轮不假装）：自引用/互递归结构体指针字段真实 DIE；`**pp`/`*p + 1`/`(*pp).x` 复合表达式；`lanc test` 参数化/跨文件 fixture/自定义消息；`Vec` 下标/`vec_get` 等；聚合 `==` 语义；P0；GL-11；Windows 资产/Linux 全量。

## 二、下一步做什么（第 222 轮，恢复后）

1. CI run `50069927020`（`9490467`）已确认 **success**（Windows 1287 + Ubuntu）；release `50069926979` **success**；恢复后直接开始第 222 轮。
2. **额度最后一轮**（项目 80/80、目标 10/10）：优先做**收口审计 + 真实缺口**，建议：
   - 自引用/互递归结构体指针字段真实 DIE（可选，风险高）或 `*p` 复合表达式/`evaluate` 增强；或 `lanc test` 参数化/跨文件 fixture；
   - P0 GAP-03/07/25、GAP-25 收尾、GL-11、Linux 全量/真机/独立评审、Windows 资产（仍 2026-12-12 旧包）；
   - **80 轮审计**（参考 `docs/l9.5/final-audit-2026-12-17-70.md`：汇总 71–80 轮、测试数、CI/release、P0 状态、诚实习缺口）；额度用尽后自动轮次停止，需用户续期。
3. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`（含 Linux musl 交叉 check）；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`、必要时 `KNOWN_PITFALLS.md`。
   - 注意**并行 AI**：可能同时改 `workspace/planning/Man语言-待修清单.md` 或其它文档并提交；同步前先核对（`git log`/`git status`），不要覆盖/回滚它的提交；待修清单改动后确保桌面与镜像一致。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。
4. **额度**：续期 70→80；当前 79/80；剩 1 轮（222）；**本轮（221）后按用户指示暂停**；222 收口即 80/80，自动轮次停止，需用户续期。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；DAP/测试/编译器证据：`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/slice-cast-2026-12-17.md`、`docs/l6/string-ref-cast-2026-12-17.md`、`docs/l6/equality-types-2026-12-17.md`、`docs/l6/dap-nested-vec-2026-12-17.md`、`docs/l6/string-arg-coercion-2026-12-17.md`、`docs/l6/lanc-test-auto-panic-2026-12-17.md`、`docs/l6/ctor-string-coercion-2026-12-17.md`、`docs/l6/builtin-str-coercion-2026-12-17.md`、`docs/l6/array-str-coercion-2026-12-17.md`、`docs/l6/vec-str-coercion-2026-12-17.md`、`docs/l6/dap-pointer-deref-2026-12-17.md`、`docs/l6/dap-vec-str-refs-2026-12-17.md`、`docs/l6/lanc-test-shuffle-2026-12-17.md`、`docs/l6/lanc-test-assert-eq-message-2026-12-17.md`、`docs/l6/dap-vec-aggregate-refs-2026-12-17.md`、`docs/l6/dap-aggregate-pointer-die-2026-12-17.md`；审计：`docs/l9.5/final-audit-2026-12-17-60.md`、`docs/l9.5/final-audit-2026-12-17-70.md`；历史：`21` 章 §162–§207
- 门：`scripts\check.cmd`（基线 **1287 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`scripts/check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（见 `KNOWN_PITFALLS.md` P-15）。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–221 轮全绿（220 首次红→修复后绿）；`9490467` CI `50069927020` **全绿**；Rust 固定 1.100.1。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`9490467` run `50069926979` **success**（dev-latest 173,548,580 B）；`7a2de39` run `50064240779` success（173,533,291 B）；`0805f98` run `50060424199` failure。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond)`（BI-26）、`assert_eq(a,b)`（BI-27；同类型标量；**219 轮起失败先打印两侧值**）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211 轮）、`--shuffle[=<种子>]`（218 轮）；**未做**：参数化、字符串/聚合/枚举比较、跨文件 fixture、`assert(cond)`/`assert_eq` 自定义消息、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针地址、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 元素（前 8）、嵌套 `Vec<Vec<T>>`/`Vec<Struct>`、固定数组（≤32 全字段；>32 前 32；`a[≥32]` 报错）、枚举变体+payload、`evaluate` 成员/下标路径、`evaluate *p`（**221 轮起标量 + 聚合/枚举/String/Vec**：`*pp`/`*mp`/`*sp`）、`Vec<&str>`/`Vec<&[T]>`（217）、`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>`（220）；非 ASCII 错误不崩溃。
- DAP 未做：自引用/互递归结构体指针字段真实 DIE（回退 `void *`）、`**pp`/`*p + 1`/`(*pp).x` 复合表达式、`Vec<i64 *>` 元素自动解引用、`Vec<String * *>` 递归、`Vec` 各层前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 闭包未验证、payload 不可表示字段、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、实参隐式 `&String`/`&mut String`→`&str`（210）、构造器字段隐式（212）、内建 `&str` 形参隐式（213）、数组字面量按期望类型（214）、`Vec` 元素实参隐式（215）已支持；`==`/`!=` 只允许标量/裸指针/引用/函数指针（208；聚合/字符串/枚举/切片 `E-TYPE-MISMATCH`）；`Vec` 下标、`vec_get`/未来 `vec_insert`、`&mut str` 目标、`&String as &dyn Trait`/`&[u8]` 等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- 测试孤儿：第 189 轮根因已修；第 189–221 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 221 轮）

- 代码：`9490467`（`crates/l-codegen-llvm/src/emit.rs`、`crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、`crates/lanc/tests/checks.rs`、`docs/l6/dap-aggregate-pointer-die-2026-12-17.md`）；证据 `docs/l6/dap-aggregate-pointer-die-2026-12-17.md`、21 §207。
- 本地门：exit 0 / **1287** / 93 result 行 / 诊断码 99 / 全门 577.9s（含 Linux musl 交叉 check）；conformance 13 / 56.68s；探针 8 / 2.81s；DAP 26 / 9.02s；test_cmd 14 / 5.84s；checks 327 + 1 ignored / 161.59s；**门后孤儿 0**。
- 报告：首跑 13 / 56.68s / 探针 3.05s / wall 63.07s；收口重跑 13 / 54.01s / 探针 2.94s / wall 60.02s / commit `9490467`；groups 211/211 / ELF true / grammar 4。
- CI/release：`9490467` CI `50069927020` **success**（Windows 1287 + Ubuntu），release `50069926979` **success**（dev-latest 173,548,580 B）。
- 账本：项目已用 **79/80**（剩 1）；目标 9/10（剩 1）；**已暂停；恢复后第 222 轮 = 80/80、目标 10/10（额度最后一轮）**。
