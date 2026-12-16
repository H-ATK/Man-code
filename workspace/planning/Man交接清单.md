# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-16 第 200 轮已收口**（项目 **58/60**；续期 50→60 剩 **2 轮**；目标第 **8/10** 轮已执行）。
> **⏸ 用户指示（2026-12-16 本轮结束）：“本轮结束后先暂停”** → 自动下一轮已暂停；**恢复后从第 201 轮（项目 59/60；目标 9/10）继续**。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 200 轮**（项目 **58/60**；目标第 **8/10** 轮）：**`lanc test --timeout`**（P2 挂死兜底）。
  - `--timeout <秒>`/`--timeout=<秒>`：0..=3600；**默认 60s**；`0`=不限；非法值 exit 2；`--list` 忽略。
  - `run_test_exe`：spawn + `try_wait` 轮询（5ms）；stdout/stderr 独立线程并发读取；超时 `kill`+`wait` 回收、计失败、`FAILED (超时 Ns)`；失败时仍显示捕获输出；`--jobs` 并行时每测试各自计时。
  - 回归 `lanc_test_timeout_kills_hanging_test`：`loop {}` 测试 + `--timeout 1` → 约 1s 报 `FAILED (超时 1s)`、摘要 0 passed/1 failed；`--timeout 0` 正常通过；`--timeout abc` 报错；test_cmd 9→**10**、全仓 1261→**1262**。
  - P2：挂死由超时兜底；**仍不自动注入/强制退出型 handler、无断言失败消息**；`test_runner.rs` 注释/手册/证据已写明应使用退出型 handler。
  - **本地门**：exit 0 / **1262** / 93 行 / **807s**（机器忙：conformance 362.97s、探针 38.61s、DAP 12.04s、test_cmd 11.28s、checks 161.79s）/ **门后孤儿 0**。
  - **CI/release**：CI run `49812932784` **success**（Windows 1262 项全过 + Ubuntu 绿）；release run `49812932595` **success**（dev-latest Linux full **173,528,263 B**，digest `17fa1fbc...` 与 SHA256SUMS-linux 一致）。
- 报告：13 / 98.4s / groups 211/211 / ELF true / 探针 8 / 3.94s / grammar 4 / wall 105.64s / `commit=9a65b02`。
- 证据：`docs/l6/lanc-test-2026-12-16.md` §3.2/§3.3、21 §186；代码基线 `9a65b02`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；**GAP-24 未关闭**。
- 账本：项目已用 58/60（剩 2 轮：201–202）；目标已用 8/10（剩 2 轮：9、10）；**已按用户指示暂停**。

## 二、恢复后下一步做什么（第 201 轮）

1. CI run `49812932784` 与 release `49812932595` 均已 **success**（Windows 1262 + Ubuntu；dev-latest 173,528,263 B）；直接回主线。
2. **继续待修主线**：P0 GAP-03/07/25；GAP-25 收尾（真机/parser 完整等价性/独立评审/Linux 全量）；DAP 剩余（>32 数组第 32+ 字段、`Vec<T>` 结构体/String/Vec 聚合元素、结构体字段切片、结构体内枚举 payload 子 ref、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、跨平台）；`lanc test` 剩余（参数化、断言宏/`assert_eq`、shuffle、跨文件 fixture、自动 handler 注入）；GL-11；Windows 资产仍 2026-12-12 旧包。
3. 恢复方式：用户说“继续/恢复”后，重新激活 goal（`update_goal` resume）并从第 201 轮继续；到 60 轮后需再次续期。
4. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`。
   - 注意**并行 AI**：它可能同时改 `workspace/planning/Man语言-待修清单.md` 并提交；同步前先核对（`git log` / `git status`），不要覆盖/回滚它的提交；待修清单改动后确保桌面与镜像一致。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本/是否暂停”。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；测试/DAP 证据：`docs/l6/lanc-test-2026-12-16.md`、`docs/l6/dap-enum-payload-2026-12-16.md`、`docs/l6/dap-enum-fields-2026-12-16.md`；历史：`21` 章 §162–§186
- 门：`scripts\check.cmd`（基线 **1262 绿**，约 6–15 分钟；机器忙时更久）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–200 轮全绿；Rust 固定 1.100.1；`9a65b02`（`49812932784`）**全绿**；`1b6e546` CI `49809500289` success。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`9a65b02` run `49812932595` **success**（dev-latest Linux full 173,528,263 B）；`5f1b243` run `49807215827` success；`f4effd5` run `49803696561` success。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond)`、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）；**未做**：参数化、断言宏/`assert_eq`、shuffle、跨文件导入/fixture、实时流式输出、自动 panic handler 注入/断言消息。
- DAP 已做：标量/指针、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 前 8 个标量/指针/**枚举**元素、固定数组（≤32 全字段；>32 前 32 + `... (N total)`；`.len` 真实；`a[≥32]` 报错）、枚举变体名 + payload（197 轮）、结构体/数组字段里的枚举（199 轮）、`evaluate` 整数/bool + 成员/下标路径（含 `m.0`/`m[0]`、`v[0]`）、`stopOnEntry`；非 ASCII 表达式返回错误不崩溃（199 轮）。
- DAP 未做：>32 数组第 32+ 字段、`Vec<T>` 结构体/String/Vec 聚合元素、结构体字段里的切片、结构体内枚举 payload 子 ref、payload 不可表示字段、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 测试孤儿：第 189 轮根因已修；第 189–200 轮门后均 0（200 轮超时测试 `kill`+`wait` 后无残留）。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 200 轮）

- 代码：`9a65b02`（`lanc test --timeout`；`test_runner.rs`、`cli.rs`、`tests/test_cmd.rs`、证据/手册）；证据文档 `docs/l6/lanc-test-2026-12-16.md` §3.2/§3.3。
- 本地门：exit 0 / **1262** / 93 result 行 / 诊断码 99 / 全门 807s；conformance 13 / 362.97s；探针 8 / 38.61s；DAP 16 / 12.04s；test_cmd 10 / 11.28s；checks 316 / 161.79s；**门后孤儿 0**。
- 报告：13 / 98.4s / groups 211/211 / ELF equal+smoke true / 探针 8 / 3.94s / grammar 4 / wall 105.64s / commit `9a65b02`。
- CI/release：CI `49812932784` **success**（Windows 1262 + Ubuntu）；release `49812932595` **success**（dev-latest 173,528,263 B）。
- 账本：项目已用 **58/60**（剩 2）；目标已用 8/10（剩 2）；**用户指示本轮结束后暂停 → goal 已暂停**；恢复后第 201 轮（项目 59/60；目标 9/10）。
