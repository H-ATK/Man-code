# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-17 第 203 轮已收口**（项目 **61/70**；目标第 **1/10** 轮；2026-12-17 续期 **60→70**）。
> 下一轮：**第 204 轮 = 62/70、目标 2/10**。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 203 轮**（项目 **61/70**；目标 **1/10**；续期 60→70 后首轮）：**`assert_eq(a, b)` 内建 BI-27**。
  - 语义：同类型标量（整数/浮点/bool/char）；两侧各求值一次；相等继续、不等走 `#[panic_handler]`（有定义失败）；返回 `()`；类型不一致 `E-TYPE-MISMATCH`、非标量 `E-UNSUPPORTED`、参数个数 `E-CALL-ARITY`；浮点按 IEEE（`NaN != NaN` panic、`-0.0 == 0.0` 相等）。
  - 实现：`hir.rs` `Callee::AssertEq`；`resolve.rs` `"assert_eq"`；`check.rs` 参数/类型/标量检查；`lower.rs` 算 `a != b` → `SwitchInt`（相等继续，否则 `trap_block()`）。
  - 回归：`checks.rs::assert_eq_builtin_passes_equal_panics_unequal_and_checks_types`；`test_cmd.rs::lanc_test_assert_eq_builtin_reports_pass_and_fail`；checks 319 + 1 ignored、test_cmd 10→**11**、全仓 1266→**1268**。
  - 文档：03 章 BI-26→**BI-27**（计数 27）、18 章 27、手册附录 C BI-27 + TOC/anchor。
  - **本地门**：exit 0 / **1268** / 93 行 / **374.2s**；conformance 53.97s；探针 2.78s；DAP 18 测试 2.06s；test_cmd 11 测试 1.69s；checks 319+1 ignored 159.62s；**门后孤儿 0**。
  - **CI/release**：release run `49932363087` **success**（dev-latest Linux full **173,527,854 B**，digest `4d7e3191...` 与 SHA256SUMS-linux 一致）；CI run `49932363091` **success**（Windows 1268 项全过 + Ubuntu 绿）。
- 报告：13 / 52.97s / groups 211/211 / ELF true / 探针 8 / 2.75s / grammar 4 / wall 57.81s / `commit=830912a`。
- 证据：`docs/l6/lanc-test-assert-eq-2026-12-17.md`、21 §189；代码基线 `830912a`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24 未关闭。
- 账本：项目已用 61/70（剩 9 轮：204–212）；目标 1/10（剩 9 轮）；到 70 轮或真实阻塞再停。
- 仍没做（本轮不假装）：`assert_eq` 失败消息/两侧值打印；字符串/聚合/枚举比较；`assert_ne`/自定义消息/断言宏；`lanc test` 参数化/shuffle/跨文件 fixture/自动 handler；DAP 剩余；P0；GL-11；Windows 资产/Linux 全量。

## 二、下一步做什么（第 204 轮）

1. **先确认** CI run `49932363091` / release run `49932363087`（`830912a`）结果。
2. **继续待修主线**：
   - DAP 剩余：嵌套 `Vec<Vec<T>>`、`Vec<Struct>` 元素子 ref、>32 数组第 32+ 字段、结构体内枚举 payload 子 ref、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、跨平台；
   - `lanc test` 剩余：断言失败消息（`assert_eq` 打印两侧值/消息）、参数化、shuffle、跨文件 fixture、自动 panic handler 注入；
   - 编译器：`&String as &str` 等其它胖引用转换；`==` 对聚合/字符串的类型层收紧或支持；
   - P0 GAP-03/07/25、GAP-25 收尾、GL-11、Linux 全量/真机/独立评审、Windows 资产（仍 2026-12-12 旧包）。
3. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`。
   - 注意**并行 AI**：可能同时改 `workspace/planning/Man语言-待修清单.md` 并提交；同步前先核对（`git log`/`git status`），不要覆盖/回滚它的提交；待修清单改动后确保桌面与镜像一致。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。
4. **额度**：剩 9 轮（204–212）；到 70 轮或真实阻塞再停。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；DAP/测试证据：`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/slice-cast-2026-12-17.md`；审计：`docs/l9.5/final-audit-2026-12-17-60.md`；历史：`21` 章 §162–§189
- 门：`scripts\check.cmd`（基线 **1268 绿**，约 6–15 分钟）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–203 轮全绿；Rust 固定 1.100.1；`830912a`（`49932363091`）**全绿**；`5812dc6` CI `49928462527` success。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`830912a` run `49932363087` **success**（dev-latest 173,527,854 B）；`9b8334d` run `49926632639` success（173,530,075 B）；`f36db01` run `49922843350` success。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond)`（BI-26）、`assert_eq(a,b)`（BI-27；同类型标量）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）；**未做**：参数化、断言宏/失败消息、`assert_eq` 打印两侧值、字符串/聚合/枚举比较、shuffle、跨文件 fixture、自动 panic handler 注入。
- DAP 已做：标量/指针、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 前 8 个标量/指针/枚举/结构体/String 元素、固定数组（≤32 全字段；>32 前 32 + `... (N total)`；`.len` 真实；`a[≥32]` 报错）、枚举变体名 + payload（197 轮）、结构体/数组字段里的枚举（199 轮）、结构体字段切片 `&[i64]`（202 轮）、`evaluate` 整数/bool + 成员/下标路径（含 `m.0`/`m[0]`、`v[0]`、`pts[0]`、`names[1]`、`v.xs[1]`）、`stopOnEntry`；非 ASCII 表达式返回错误不崩溃（199 轮）。
- DAP 未做：嵌套 `Vec<Vec<T>>`、`Vec<Struct>` 元素子 ref、>32 数组第 32+ 字段、结构体内枚举 payload 子 ref、payload 不可表示字段、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`&[T;N] as &[T]`/`&mut [T;N] as &mut [T]` 已支持（`SliceFromArray`）；`&String as &str` 等其它胖引用转换明确 `E-CAST-INVALID`；`assert_eq` 已支持同类型标量；`==` 对聚合/字符串的类型层仍未收紧（本轮未改）。
- 测试孤儿：第 189 轮根因已修；第 189–203 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 203 轮）

- 代码：`830912a`（`crates/l-hir/src/hir.rs`、`resolve.rs`、`check.rs`、`crates/l-mir/src/lower.rs`、`crates/lanc/tests/checks.rs`、`test_cmd.rs`、`docs/l6/lanc-test-assert-eq-2026-12-17.md`、手册）；证据 `docs/l6/lanc-test-assert-eq-2026-12-17.md`、21 §189。
- 本地门：exit 0 / **1268** / 93 result 行 / 诊断码 99 / 全门 374.2s；conformance 13 / 53.97s；探针 8 / 2.78s；DAP 18 / 2.06s；test_cmd 11 / 1.69s；checks 319 + 1 ignored / 159.62s；**门后孤儿 0**。
- 报告：13 / 52.97s / groups 211/211 / ELF equal+smoke true / 探针 8 / 2.75s / grammar 4 / wall 57.81s / commit `830912a`。
- CI/release：`830912a` CI `49932363091` **success**（Windows 1268 + Ubuntu），release `49932363087` **success**（dev-latest 173,527,854 B）；`5812dc6` CI `49928462527` success；`9b8334d` CI `49926632636`/release `49926632639` success。
- 账本：项目已用 **61/70**（剩 9）；目标 1/10（剩 9）；下一轮第 204 轮 = 62/70、目标 2/10。
