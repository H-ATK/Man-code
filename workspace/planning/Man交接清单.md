# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-16 第 191 轮已收口**（项目 **49/50**；续期 40→50 剩 **1 轮**；目标第 7/10 轮已执行，下一目标轮 8/10）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 191 轮已完成并推送**（项目 **49/50**；目标第 **7/10** 轮）：按待修清单补 **DAP 带载荷枚举变体名**——
  - 所有枚举（含带载荷）都发 `DICompositeType(tag: DW_TAG_enumeration_type, size: 32, elements: DIEnumerator)`；只表示 4 字节 tag，payload 布局不进枚举类型。
  - DAP 读 tag → `Msg::Move`（未知 tag `Msg(tag)`）；**payload 字段/值不显示**（不假装支持）。
- 测试：新增端到端 `dap_shows_payload_enum_variant`（`enum Msg { Quit, Move(i64) }`；`pick(m: Msg)` 停第 12 行 → evaluate/Locals `Msg::Move`；exit 9）；**1252→1253 绿**；诊断码 99 不变。
- 门：`check.cmd` exit 0 / **1253** / 93 result 行 / 全门 **367.7s（6 分 8 秒）**；conformance 13 / 61.16s；探针 8 / 3.27s；DAP 端到端 13 / 1.86s；**门后孤儿 0**。
- 报告：13 / 59.43s / groups 211/211 / ELF equal+smoke true / wall 66.07s / `commit=528f580`。
- 代码提交 `528f580`；**Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；**GAP-24 未关闭**。
- 账本：项目已用 49/50（剩 **1 轮：192**）；目标已用 7/10；到 50 轮后需用户续期/新目标。

## 二、下一步做什么

1. **第 192 轮（项目 50/50；目标第 8/10）= 50 轮额度收口审计（不新增代码轮，除非用户续期）**：
   - 核对 `HEAD`/工作树/镜像/测试数/报告/孤儿/清单/`status/manifest.json` 一致性；
   - 写 `docs/l9.5/final-audit-2026-12-16-50.md`（或同类）：额度内（第 183–191 轮 = 项目 41–49）完成项、未完成、基线、诚实边界、继续方式；
   - 更新 HANDOFF/待修/21 `§178`/manifest：**项目 50/50 用尽、自动轮次停止、需用户续期后从第 193 轮继续**；Gate-L 未过、无发布；
   - 门：若只改文档/状态，不重跑全门；以第 191 轮门/报告为最后代码基线（commit `528f580`）。
2. **恢复/续期后（第 193 轮起）优先**：
   - DAP：payload 字段/值、>32 数组第 32+ 字段、Vec/`&[T]` 聚合元素、结构体里的枚举/切片、CFI/多帧、pause；
   - 测试/工具链：`lanc test` 断言/并行/项目级发现、CI 实跑、Linux 全量构建测试；
   - 编译器正确性：GAP-25 收尾、GAP-03/07/25、GL-11；`lanc test` 与 CI 证据进报告。
3. **每轮收尾必须**：
   - `git status/log` 核对；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；历史：`21` 章 §162–§177、`docs/l9.5/final-audit-2026-12-16.md`（40/40 时点）
- 门：`scripts\check.cmd`（基线 **1253 绿**，约 6–15 分钟）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`

## 四、当前边界（诚实口径）

- DAP 已做：标量/指针、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 前 8 个标量/指针元素、固定数组（≤32 全字段；>32 前 32 + `... (N total)`；`.len` 真实；`a[≥32]` 报错）、枚举变体名（单位 `Color::Green`；带载荷 `Msg::Move`，payload 不显示）、`evaluate` 整数/bool + 成员/下标路径、`stopOnEntry`。
- DAP 未做：带载荷枚举 payload 字段/值、>32 数组第 32+ 字段、`Vec`/`&[T]` 聚合元素、结构体里带载荷枚举/切片、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- `lanc test`：MVP + `--list/--filter/--exact`；无 `assert`/断言宏、无并行/shuffle、无项目级测试发现、panic 不捕获；测试源不能含 `fn main`。
- 测试孤儿：第 189 轮根因已修；连续三轮门后 0；用户侧 `lanc --run` 被外部强杀时子进程未保证随死（未做 Job Object/prctl）。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线；不写“1.0 已发布/可用”。

## 五、最近收口证据（第 191 轮）

- 门：exit 0 / **1253** / 93 result 行 / 诊断码 99 / 全门 367.7s；conformance 13 / 61.16s；探针 8 / 3.27s；DAP 13 / 1.86s；grammar 4 / 0.03s；**门后孤儿 0**。
- 报告：13 / 59.43s / groups 211/211 / ELF equal+smoke true / wall 66.07s / commit `528f580`。
- 提交：`528f580`（代码）→ 本轮规则/收口/报告/镜像 → docs_commit（收口后更新）；**第 190 轮**：`773276f`/`1dcaef8`/`f1e881f`/`08b9cbd`。
- 账本：项目已用 **49/50**（剩 1）；目标已用 7/10（第 185–191 轮）；下一目标轮 8/10。
