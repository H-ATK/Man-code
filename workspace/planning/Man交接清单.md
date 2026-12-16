# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-16 第 193 轮已收口**（项目 **51/60**；续期 50→60 剩 **9 轮**；目标第 **1/10** 轮已执行，下一目标轮 2/10）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 193 轮已完成并推送**（项目 **51/60**；目标第 **1/10** 轮；续期 50→60）：按待修清单/GL-11e 增加内建 **`assert(cond)`（BI-26）**——
  - `cond` 必须是 `bool`（非 bool → `E-TYPE-MISMATCH`，what="`assert` 的条件"；参数数错 → `E-CALL-ARITY`）；
  - 条件为真继续；为假走 panic（`#[panic_handler]`；有定义失败，不是 UB）；需要 `#[panic_handler]`（否则 `E-NO-PANIC-HANDLER`）；
  - **不是关键字**（27 关键字不变）；用户可定义同名函数遮蔽内建；`#[test]` 里可直接用 `assert(cond)`。
- 测试：新增回归 2（`assert_builtin_panics_on_false_and_passes_on_true`：true exit 0 / false 经 `exit(9)` handler exit 9 / `assert(1i64)` 被 `--check` 拒；`lanc_test_assert_builtin_reports_pass_and_fail`：alpha ok / beta FAILED (exit 9)）；**1253→1255 绿**；诊断码 99 不变。
- 门：`check.cmd` exit 0 / **1255** / 93 result 行 / 全门 **402.6s（6 分 43 秒）**；conformance 13 / 62.39s；探针 8 / 3.39s；DAP 端到端 13 / 2.55s；test_cmd 6 / 2.03s；**门后孤儿 0**。
- 报告：13 / 62.04s / groups 211/211 / ELF equal+smoke true / 探针 8 / 3.31s / grammar 4 / wall 68.09s / `commit=b2c8057`。
- 规范：03 章 BI-25→**BI-26**（新增 BI-26 行/计数 26）；18 章内建名索引 25→26（内建函数行加 `assert`(26)）；手册附录 C 加 BI-26。
- 代码提交 `b2c8057`；**Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；**GAP-24 未关闭**。
- 账本：项目已用 51/60（剩 9 轮：194–202）；目标已用 1/10；到 60 轮后需用户续期。

## 二、下一步做什么

1. **第 194 轮（项目 52/60；目标第 2/10）**：
   - 首选：待修清单里可收口的 P0 / GAP-25 收尾（parser 完整等价性、CI 实跑、Linux 全量、真机）；或 DAP payload 字段/值、>32 数组第 32+ 字段、CFI/多帧、pause；或 `lanc test` 进一步（失败消息/`assert_eq`、并行、项目级发现）；
   - 也可做 CI 实跑/工作流修正（注意：GitHub Actions 尚未实跑，不能写成已通过）。
2. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。
3. **额度**：项目剩 9 轮（194–202）；目标剩 9 轮；到 60 轮或真实阻塞再停。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；历史：`21` 章 §162–§179、`docs/l9.5/final-audit-2026-12-16-50.md`（50/50）
- 门：`scripts\check.cmd`（基线 **1255 绿**，约 6–15 分钟）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`

## 四、当前边界（诚实口径）

- `assert(cond)`：只有条件断言；**无 `assert_eq`/失败消息/自定义消息/断言宏**；需要 `#[panic_handler]`；未做 `#[should_panic]`。
- `lanc test`：MVP+（`--list`/`--filter`/`--exact`、内建 `assert`）；无并行/shuffle、无项目级发现、panic 不捕获；测试源不能含 `fn main`。
- DAP 已做：标量/指针、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 前 8 个标量/指针元素、固定数组（≤32 全字段；>32 前 32 + `... (N total)`；`.len` 真实；`a[≥32]` 报错）、枚举变体名（单位 `Color::Green`；带载荷 `Msg::Move`，**payload 不显示**）、`evaluate` 整数/bool + 成员/下标路径、`stopOnEntry`。
- DAP 未做：带载荷枚举 payload 字段/值、>32 数组第 32+ 字段、`Vec`/`&[T]` 聚合元素、结构体里带载荷枚举/切片、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 测试孤儿：第 189 轮根因已修；第 189–193 轮门后均 0；用户侧 `lanc --run` 被外部强杀时子进程未保证随死。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 193 轮）

- 门：exit 0 / **1255** / 93 result 行 / 诊断码 99 / 全门 402.6s；conformance 13 / 62.39s；探针 8 / 3.39s；DAP 13 / 2.55s；test_cmd 6 / 2.03s；**门后孤儿 0**。
- 报告：13 / 62.04s / groups 211/211 / ELF equal+smoke true / 探针 8 / 3.31s / grammar 4 / wall 68.09s / commit `b2c8057`。
- 提交：`b2c8057`（代码）→ 本轮规则/收口/报告/镜像 → docs_commit（收口后更新）；**第 192 轮**：`fb3550d`/`90467f9`/`2f9f988`（审计轮）。
- 账本：项目已用 **51/60**（剩 9）；目标已用 1/10；下一目标轮 2/10。
