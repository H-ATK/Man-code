# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-17 第 201 轮已收口**（项目 **59/60**；续期 50→60 剩 **1 轮**；目标第 **9/10** 轮已执行）。
> **下一轮第 202 轮 = 项目 60/60、目标 10/10（额度最后一轮）**；结束后需用户续期才能继续。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 201 轮**（项目 **59/60**；目标第 **9/10** 轮）：**DAP `Vec<结构体>`/`Vec<String>` 元素与下标**。
  - `format_vec_elements`：元素步长 = 标量/指针 → 枚举 DIE `size` → **结构体/String DIE `size`**；结构体/String 元素走 `format_aggregate`：`Vec<Point>` → `elems: [Point { x: 1, y: 2 }, Point { x: 3, y: 4 }]`；`Vec<String>` → `elems: ["hi", "yo"]`；仍只前 8 个（`... (N total)`）。
  - `evaluate` 的 `Vec<T>`/`&[T]` 下标（`eval_path`）加结构体 size 回退：`pts[0]` → `Point { x: 1, y: 2 }`、`names[1]` → `"yo"`。
  - 回归 `dap_shows_vec_of_structs_and_strings`（dap 16→**17**、全仓 1262→**1263**）；既有 16 条 DAP 测试全过。
  - **本地门**：exit 0 / **1263** / 93 行 / **508.2s**；conformance 124.52s；探针 12.10s；DAP 2.45s；test_cmd 13.06s；checks 159.04s；**门后孤儿 0**。
  - **CI/release**：CI run `49922843358` **success**（Windows 1263 项全过 + Ubuntu 绿）；release run `49922843350` **success**（dev-latest Linux full **173,528,194 B**，digest `6437d026...` 与 SHA256SUMS-linux 一致）。
- 报告：13 / 61.71s / groups 211/211 / ELF true / 探针 8 / 4.38s / grammar 4 / wall 68.93s / `commit=f36db01`。
- 证据：`docs/l6/dap-vec-aggregates-2026-12-17.md`、21 §187；代码基线 `f36db01`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；**GAP-24 未关闭**。
- 账本：项目已用 59/60（剩 1 轮：202）；目标已用 9/10（剩 1 轮：10）；**本轮未暂停，自动下一轮 = 第 202 轮（最后一轮）**。

## 二、下一步做什么（第 202 轮，最后一轮）

1. CI run `49922843358` 与 release `49922843350` 均已 **success**（Windows 1263 + Ubuntu；dev-latest 173,528,194 B）；直接回最后一轮。
2. **最后一轮定位 = 收口审计 + 小步真实修复**（不再开大特性）：
   - 核对 60 轮账本（第 193–202 轮）、未完成项、欠账与证据真实性；
   - 可做的小修复：DAP 剩余边界（嵌套 Vec、>32 数组等）中的一个；或 `lanc test` 剩余小项；或更新文档/证据；
   - 收口审计文档（如 `docs/l9.5/final-audit-2026-12-17-60.md`：60 轮总账、测试/诊断码/CI/release/门禁、未完成项、诚实边界）；
   - 60 轮后自动轮次停止，需用户续期/决定。
3. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`。
   - 注意**并行 AI**：它可能同时改 `workspace/planning/Man语言-待修清单.md` 并提交；同步前先核对（`git log` / `git status`），不要覆盖/回滚它的提交；待修清单改动后确保桌面与镜像一致。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本/是否到限”。
4. **额度**：第 202 轮 = 60/60、目标 10/10；结束后自动轮次停止；需用户续期/决定。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；测试/DAP 证据：`docs/l6/lanc-test-2026-12-16.md`、`docs/l6/dap-enum-payload-2026-12-16.md`、`docs/l6/dap-enum-fields-2026-12-16.md`、`docs/l6/dap-vec-aggregates-2026-12-17.md`；历史：`21` 章 §162–§187
- 门：`scripts\check.cmd`（基线 **1263 绿**，约 8–15 分钟）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–201 轮全绿；Rust 固定 1.100.1；`f36db01`（`49922843358`）**全绿**。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`f36db01` run `49922843350` **success**（dev-latest 173,528,194 B）；`9a65b02` run `49812932595` success（173,528,263 B）；`5f1b243` run `49807215827` success。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond)`、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）；**未做**：参数化、断言宏/`assert_eq`、shuffle、跨文件 fixture、自动 panic handler 注入/断言消息。
- DAP 已做：标量/指针、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 前 8 个标量/指针/枚举/**结构体/String** 元素、固定数组（≤32 全字段；>32 前 32 + `... (N total)`；`.len` 真实；`a[≥32]` 报错）、枚举变体名 + payload（197 轮）、结构体/数组字段里的枚举（199 轮）、`evaluate` 整数/bool + 成员/下标路径（含 `m.0`/`m[0]`、`v[0]`、`pts[0]`、`names[1]`）、`stopOnEntry`；非 ASCII 表达式返回错误不崩溃（199 轮）。
- DAP 未做：嵌套 `Vec<Vec<T>>`、`Vec<Struct>` 元素子 ref、>32 数组第 32+ 字段、结构体字段里的切片（未完整验证）、结构体内枚举 payload 子 ref、payload 不可表示字段、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 测试孤儿：第 189 轮根因已修；第 189–201 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 201 轮）

- 代码：`f36db01`（DAP `Vec<结构体>`/`Vec<String>` 元素与下标；`dap.rs`、`tests/dap.rs`、证据文档）；证据 `docs/l6/dap-vec-aggregates-2026-12-17.md`。
- 本地门：exit 0 / **1263** / 93 result 行 / 诊断码 99 / 全门 508.2s；conformance 13 / 124.52s；探针 8 / 12.10s；DAP 17 / 2.45s；test_cmd 10 / 13.06s；checks 316 / 159.04s；**门后孤儿 0**。
- 报告：13 / 61.71s / groups 211/211 / ELF equal+smoke true / 探针 8 / 4.38s / grammar 4 / wall 68.93s / commit `f36db01`。
- CI/release：`f36db01` CI `49922843358` **success**（Windows 1263 + Ubuntu），release `49922843350` **success**（dev-latest 173,528,194 B）；`e10b06c` CI `49815563768` success；`9a65b02` CI `49812932784`/release `49812932595` success。
- 账本：项目已用 **59/60**（剩 1）；目标已用 9/10（剩 1）；下一轮第 202 轮 = 60/60、目标 10/10（最后一轮）。
