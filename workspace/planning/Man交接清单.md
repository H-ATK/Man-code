# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-16 第 198 轮已收口**（项目 **56/60**；续期 50→60 剩 **4 轮**；目标第 **6/10** 轮已执行，下一目标轮 7/10）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 198 轮**（项目 **56/60**；目标第 **6/10** 轮）：继续 GL-11e，**`lanc test` 并行 / 失败输出 / 项目级发现**。
  - 多文件/目录：`lanc test <文件或目录>...`；目录递归 `*.man`（跳过 target/.git/dist/workspace/docs/node_modules），只跑含 `#[test]` 的文件；多文件标签 `相对路径::测试名`（单文件保持旧格式）；`--filter/--exact` 只匹配原始测试名；空目录报错。
  - 并行：`--jobs <N>`（1..=64；默认 min(可用 CPU,4)）；worker pool + AtomicUsize + mpsc；结果按声明顺序输出；每测试独立临时源/可执行文件。
  - 失败输出：测试非 0 退出时捕获并显示 `stdout`/`stderr`（缩进）；编译失败仍打印编译 stderr；通过的不刷屏。
  - 回归：`tests/test_cmd.rs` 6→**8**（并行顺序+失败输出；目录发现+多文件+空目录）；全仓 1256→**1258**；证据 `docs/l6/lanc-test-2026-12-16.md`。
  - **CI**：run `49799043711`（`d04588a`）**completed / success**（Windows 1258 项全过 + Ubuntu 绿）；**release**：run `49799043645`（`d04588a`）**success**（dev-latest Linux full 173,524,218 B，digest `b0485600...` 与 SHA256SUMS-linux 一致）。
- 本地门：exit 0 / **1258** / 93 result 行 / 诊断码 99 / 全门 **479.2s**；conformance 13 / 90.71s；探针 8 / 3.64s；DAP 14 / 6.23s；test_cmd 8 / 9.77s；**门后孤儿 0**。
- 报告：13 / 87.63s / groups 211/211 / ELF true / 探针 8 / 3.74s / grammar 4 / wall 93.45s / `commit=d04588a`。
- 代码基线 `d04588a`（第 198 轮代码提交）；**Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；**GAP-24 未关闭**。
- 账本：项目已用 56/60（剩 4 轮：199–202）；目标已用 6/10；到 60 轮后需用户续期。

## 二、下一步做什么

1. **第 199 轮（项目 57/60；目标第 7/10）**：
   - CI run `49799043711`（`d04588a`）与 release `49799043645` 均已 **success**（Windows + Ubuntu 全绿；dev-latest 173,524,218 B）；直接回主线；
   - **回主线待修清单**：P0 GAP-03/07/25、GAP-25 收尾（真机/parser 完整等价性/独立评审/Linux 全量）、DAP 剩余（>32 数组第 32+ 字段、Vec/`&[T]` 聚合元素、结构体字段里的枚举/切片、CFI/多帧、pause、跨平台）、`lanc test` 剩余（参数化/断言宏/`assert_eq`/shuffle/超时/跨文件 fixture）、GL-11；
   - 可选：更新 Windows 资产（full zip/portable/deb 仍 2026-12-12 旧包）。
2. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。
3. **额度**：项目剩 4 轮（199–202）；目标剩 4 轮；到 60 轮或真实阻塞再停。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；测试/DAP 证据：`docs/l6/lanc-test-2026-12-16.md`、`docs/l6/dap-enum-payload-2026-12-16.md`；历史：`21` 章 §162–§184
- 门：`scripts\check.cmd`（基线 **1258 绿**，约 6–15 分钟）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–198 轮全绿；Rust 固定 1.100.1；`d04588a`（`49799043711`）**全绿**。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：197 轮 run `49794483833` success（173,498,101 B）；198 轮 run `49799043645` **success**（dev-latest Linux full **173,524,218 B**，digest `b0485600...` 与 `SHA256SUMS-linux` 一致）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`（返回 i64 0=通过/`()`）、`--list`/`--filter`/`--exact`、`assert(cond)`、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现；**未做**：参数化、断言宏/`assert_eq`、shuffle、超时/看门狗、跨文件导入/fixture、实时流式输出。
- DAP 已做：标量/指针、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 前 8 个标量/指针元素、固定数组（≤32 全字段；>32 前 32 + `... (N total)`；`.len` 真实；`a[≥32]` 报错）、枚举变体名、**payload 值/展开（197 轮）**、`evaluate` 整数/bool + 成员/下标路径、`stopOnEntry`。
- DAP 未做：>32 数组第 32+ 字段、`Vec`/`&[T]` 聚合元素、结构体字段里的枚举/切片、payload 不可表示字段、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 测试孤儿：第 189 轮根因已修；第 189–198 轮门后均 0；用户侧 `lanc --run` 被外部强杀时子进程未保证随死。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 198 轮）

- 代码：`d04588a`（`crates/lanc/src/test_runner.rs`、`crates/lanc/src/cli.rs`、`crates/lanc/tests/test_cmd.rs`、`docs/l6/lanc-test-2026-12-16.md`）。
- 本地门：exit 0 / **1258** / 93 result 行 / 诊断码 99 / 全门 479.2s；conformance 13 / 90.71s；探针 8 / 3.64s；DAP 14 / 6.23s；test_cmd 8 / 9.77s；**门后孤儿 0**。
- 报告：13 / 87.63s / groups 211/211 / ELF equal+smoke true / 探针 8 / 3.74s / grammar 4 / wall 93.45s / commit `d04588a`。
- CI/release：CI run `49799043711` **success**（Windows 1258 项全过 + Ubuntu 绿）；release run `49799043645` **success**（dev-latest 173,524,218 B）。
- 账本：项目已用 **56/60**（剩 4）；目标已用 6/10；下一目标轮 7/10。
