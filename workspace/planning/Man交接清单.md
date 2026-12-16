# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-16 第 192 轮 = 项目 50/50 已收口**（**50 轮额度用尽**；目标第 8/10 轮 = 50 轮额度收口审计）。
> **⏸ 自动轮次停止：需用户续期后从第 193 轮继续。** 本轮为审计，不新增代码轮。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 192 轮已完成并推送**（项目 **50/50**；目标第 **8/10** 轮）：**50 轮额度收口审计**，不新增代码轮；代码未改，基线 `528f580`（第 191 轮）。
- 审计文件：`docs/l9.5/final-audit-2026-12-16-50.md`（基线 / 183–191 完成项 / 未做 / 发现 / 继续方式 / 收口门）；40/40 快照见 `final-audit-2026-12-16.md`。
- 收口重跑门（代码未改）：`check.cmd` exit 0 / **1253** / 93 result 行 / 诊断码 99 / 全门 **358.6s（5 分 59 秒）**；conformance 13 / 67.57s；探针 8 / 3.49s；DAP 端到端 13 / 9.18s；**门后孤儿 0**。
- 报告重生成：13 / 66.58s / groups 211/211 / ELF equal+smoke true / 探针 8 / 3.42s / grammar 4 / wall 73.24s / `commit=76d78c1`（生成时 HEAD；代码基线 `528f580`）。
- 额度内（183–191 = 项目 41–49）：DAP 固定数组/切片/枚举/路径/>32 数组/带载荷枚举变体名、`lanc test` MVP + `--list/--filter/--exact`、**孤儿根因修复**；测试 1237→1253（+16）。**本轮额度内未关闭任何 P0**；GAP-24 未关闭。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。
- 账本：项目已用 **50/50**（用尽）；目标第 8/10；**自动轮次停止；需用户续期后从第 193 轮继续**。

## 二、下一步做什么（需用户续期/新目标）

1. 用户明确“**续期/继续**”并给出新额度后，从**第 193 轮**继续（若延续项目编号；建议更新待修清单/manifest 的额度与目标轮次）；**不要自动开第 193 轮**，除非用户续期。
2. 续期后优先级：
   - P0 **GAP-03/07/25**；GAP-25 收尾（parser 完整等价性/CI 实跑/真机/独立验证）；
   - GAP-24 剩余：payload 字段/值、>32 数组第 32+ 字段、Vec/`&[T]` 聚合元素、结构体里的枚举/切片、指针解引用、函数/浮点/char/寄存器、CFI/多帧、pause、跨平台/裸机；
   - `lanc test`：`assert`/断言宏、并行/shuffle、项目级测试发现、panic 捕获；CI 实跑；Linux 全量构建/测试；full 安装包/干净 VM；GL-11a..k。
3. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；审计：`docs/l9.5/final-audit-2026-12-16-50.md`（50/50）、`final-audit-2026-12-16.md`（40/40）；历史：`21` 章 §162–§178
- 门：`scripts\check.cmd`（基线 **1253 绿**，约 6–15 分钟）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`

## 四、当前边界（诚实口径）

- DAP 已做：标量/指针、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 前 8 个标量/指针元素、固定数组（≤32 全字段；>32 前 32 + `... (N total)`；`.len` 真实；`a[≥32]` 报错）、枚举变体名（单位 `Color::Green`；带载荷 `Msg::Move`，**payload 不显示**）、`evaluate` 整数/bool + 成员/下标路径、`stopOnEntry`。
- DAP 未做：带载荷枚举 payload 字段/值、>32 数组第 32+ 字段、`Vec`/`&[T]` 聚合元素、结构体里带载荷枚举/切片、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- `lanc test`：MVP + `--list/--filter/--exact`；无 `assert`/断言宏、无并行/shuffle、无项目级测试发现、panic 不捕获；测试源不能含 `fn main`。
- 测试孤儿：第 189 轮根因已修；第 189–192 轮门后均 0；用户侧 `lanc --run` 被外部强杀时子进程未保证随死（未做 Job Object/prctl）。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AGENTS/清单/文档均未宣称 1.0 已发布。

## 五、最近收口证据（第 192 轮 = 50/50 审计）

- 门：exit 0 / **1253** / 93 result 行 / 诊断码 99 / 全门 358.6s；conformance 13 / 67.57s；探针 8 / 3.49s；DAP 13 / 9.18s；**门后孤儿 0**。
- 报告：13 / 66.58s / groups 211/211 / ELF equal+smoke true / 探针 8 / 3.42s / grammar 4 / wall 73.24s / commit `76d78c1`（生成时 HEAD；代码基线 `528f580`）。
- 代码基线：`528f580`（第 191 轮）；测试 **1253**；诊断码 **99**。
- 提交：本轮规则/收口/报告/镜像/审计 → docs_commit（收口后更新）；**第 191 轮**：`528f580`/`d7a1053`/`7d25a6b`/`76d78c1`。
- 账本：项目 **50/50（用尽）**；目标第 8/10；**自动轮次停止；续期后从第 193 轮继续**。
