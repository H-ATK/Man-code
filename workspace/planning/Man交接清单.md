# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-16 第 190 轮已收口**（项目 **48/50**；续期 40→50 剩 2 轮；目标第 6/10 轮已执行，下一目标轮 7/10）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 190 轮已完成并推送**（项目 **48/50**；目标第 **6/10** 轮）：按待修清单/GL-11e **增强 `lanc test`**——
  - `--list`：只解析/列测试名（`test <name>` + `N tests`），**不编译/不运行**；
  - `--filter <子串>` / `--filter=<子串>`（可配 `--exact` 精确匹配）：只跑选中测试；
  - `--filter` 未匹配任何测试：运行时报错 exit 1；`--list` 未匹配列 `0 tests` exit 0；未知选项 exit 2。
- 测试：新增端到端 2（`lanc_test_lists_and_filters_names_without_compiling`、`lanc_test_filter_runs_only_matching_tests`）；**1250→1252 绿**；诊断码 99 不变。
- 门：`check.cmd` exit 0 / **1252** / 93 result 行 / 全门 **690.9s（11 分 31 秒）**；conformance 13 / 306.09s（本机较慢）；探针 8 / 22.04s；grammar 4 / 0.03s；**门后孤儿 0**（第 189 轮根因修复保持有效）。
- 报告：13 / 82.36s / groups 211/211 / ELF equal+smoke true / wall 88.25s / `commit=773276f`。
- 代码提交 `773276f`；**Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；**GAP-24 未关闭**。
- 账本：项目已用 48/50（剩 **2 轮：191、192**）；目标已用 6/10（剩 4 轮）；到 50 轮后需用户续期/新目标。

## 二、下一步做什么

1. **第 191 轮（项目 49/50；目标第 7/10）**：
   - **首选：DAP 带载荷枚举（至少变体名，如 `Message::Move`；payload 值若做不到就如实标注未显示）**；
   - 或 **GAP-25/CI**：parser 完整等价性/证据进 CI、CI 实跑、Linux 全量构建测试、真机；
   - 或 `lanc test` 进一步：`assert`/`assert_eq` 内置、并行/shuffle、项目级测试发现；
   - 备选：Vec/`&[T]` 聚合元素、>32 数组第 32+ 字段、CFI/多帧、pause。
2. **第 192 轮（项目 50/50；目标第 8/10）**：建议做 **项目额度 50 轮收口审计**（基线/完成/未做/诚实边界/继续方式；不新增代码轮或只做小收尾）；到 50 轮自动轮次应停，需用户续期。
3. **每轮收尾必须**（用户明确要求）：
   - `git status/log` 核对；更新 `status/manifest.json`（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、`HANDOFF.md`、待修清单、`17`/`22`/`21`、`AGENTS.md`。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；报告候选数；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；历史：`21` 章 §162–§176、`docs/l9.5/final-audit-2026-12-16.md`
- 门：`scripts\check.cmd`（基线 **1252 绿**，约 7–15 分钟）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`

## 四、当前边界（诚实口径）

- DAP 已做：标量/指针、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 前 8 个标量/指针元素、固定数组（≤32 全字段；>32 前 32 + `... (N total)`；`.len` 真实；`a[≥32]` 报错）、单位变体枚举 `Color::Green`、`evaluate` 整数/bool + 成员/下标路径、`stopOnEntry`。
- DAP 未做：带载荷枚举、>32 数组第 32+ 字段、`Vec`/`&[T]` 聚合元素、结构体里带载荷枚举/切片、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- `lanc test`：MVP + `--list/--filter/--exact`；无 `assert`/断言宏、无并行/shuffle、无项目级测试发现、panic 不捕获、每测试一次编译；测试源不能含 `fn main`。
- 测试孤儿：第 189 轮根因已修（3 个 trap 测试整树清理）；连续两轮门后 0；用户侧 `lanc --run` 被外部强杀时子进程未保证随死。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线；不写“1.0 已发布/可用”。

## 五、最近收口证据（第 190 轮）

- 门：exit 0 / **1252** / 93 result 行 / 诊断码 99 / 全门 690.9s；conformance 13 / 306.09s；探针 8 / 22.04s；grammar 4 / 0.03s；**门后孤儿 0**。
- 报告：13 / 82.36s / groups 211/211 / ELF equal+smoke true / wall 88.25s / commit `773276f`。
- 提交：`773276f`（代码）→ 本轮规则/收口/报告/镜像 → docs_commit（收口后更新）；**第 189 轮**：`4452e5f`/`1efa7b2`/`4b9e57e`/`f9d28f8`。
- 账本：项目已用 **48/50**（剩 2）；目标已用 6/10（第 185–190 轮）；下一目标轮 7/10。
