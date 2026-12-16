# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-16 第 189 轮已收口**（项目 **47/50**；续期 40→50 剩 3 轮；目标第 5/10 轮已执行）。
> **⏸ 用户要求：本轮结束后先暂停。** 自动下一轮暂停；恢复后从 **第 190 轮（项目 48/50；目标第 6/10）** 继续。
> 文件名已按用户改名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 189 轮已完成并推送**（项目 **47/50**；目标第 **5/10** 轮）：**修复每轮 3 个 `a.out` 孤儿的根因**——
  - 根因：`crates/lanc/tests/checks.rs` 的 3 个 trap 测试（`slice_out_of_bounds_traps_instead_of_wrong_value`/`vec_get_out_of_bounds_traps`/`vec_pop_on_empty_traps`）用 `lanc --run` 启动后只 `child.kill()` 杀 `lanc`，未杀其子进程 `a.out`（panic 块死循环）；父死子活 → 每轮 3 个孤儿；第 188 轮首次门因此被锁输出而失败。
  - 修复：新增 `spawn_run`（Unix `process_group(0)`）+ `kill_process_tree`（Windows `taskkill /PID <pid> /T /F`；Unix `kill -KILL -<pgid>`；再 `child.kill()/wait()` 兜底）；3 个 trap 测试改用。
- 验证：`cargo test -p lanc --test checks traps` → 13 passed / 40.50s，随后孤儿 **0**；全门一次通过、**门后孤儿 0**（此前每轮 3 个）。
- 门：`check.cmd` exit 0 / **1250** / 93 result 行 / 全门 **445.1s（7 分 25 秒）**；conformance 13 / 65.11s；探针 8 / 3.42s。
- 报告：13 / 92.80s / groups 211/211 / ELF equal+smoke true / wall 99.37s / `commit=4452e5f`。
- 代码提交 `4452e5f`；**Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；**GAP-24 未关闭**。
- 账本：项目已用 47/50（剩 3 轮：190–192）；目标已用 5/10（剩 5 轮）。

## 二、下一步做什么（恢复后）

1. **第 190 轮（项目 48/50；目标第 6/10）**：
   - **首选：DAP 带载荷枚举**（payload 变体；当前只发单位变体；不得假称已完成）；
   - 或 **`lanc test` 增强**：`assert`/`assert_eq` 内置、测试过滤/`--list`、减少重复编译；
   - 或 **GAP-25/CI**：parser 完整等价性/证据进 CI、CI 实跑、Linux 全量构建测试、真机；P0 GAP-03/07/25、GL-11；
   - 备选：Vec/`&[T]` 聚合元素、>32 数组第 32+ 字段、结构体里的枚举/切片、CFI/多帧、pause。
2. **每轮收尾必须**（用户明确要求）：
   - `git status/log` 核对；更新 `status/manifest.json`（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、`HANDOFF.md`、待修清单、`17`/`22`/`21`、`AGENTS.md`。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；**门后/重跑前先清一次孤儿**；报告候选数；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。
3. **剩余额度**：项目剩 3 轮（190–192）；到 50 轮或真实阻塞再停。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；历史：`21` 章 §162–§175、`docs/l9.5/final-audit-2026-12-16.md`
- 门：`scripts\check.cmd`（基线 **1250 绿**，约 7–15 分钟）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`

## 四、当前边界（诚实口径）

- DAP 已做：标量/指针、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 前 8 个标量/指针元素、固定数组（≤32 全字段；>32 前 32 + `... (N total)`；`.len` 真实；`a[≥32]` 报错）、单位变体枚举 `Color::Green`、`evaluate` 整数/bool + 成员/下标路径、`stopOnEntry`。
- DAP 未做：带载荷枚举、>32 数组第 32+ 字段、`Vec`/`&[T]` 聚合元素、结构体里带载荷枚举/切片、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- `lanc test`：MVP（无断言宏/`assert`、无过滤/并行/项目级发现、panic 不捕获、每测试一次编译）；测试源不能含 `fn main`。
- 测试孤儿：根因已修（3 个 trap 测试整树清理）；第 189 轮门后 0；用户侧 `lanc --run` 被外部强杀时子进程未保证随死（未做 Job Object/prctl）。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线；不写“1.0 已发布/可用”。

## 五、最近收口证据（第 189 轮）

- 门：exit 0 / **1250** / 93 result 行 / 诊断码 99 / 全门 445.1s；conformance 13 / 65.11s；探针 8 / 3.42s；grammar 4 / 0.03s；**门后孤儿 0**。
- 报告：13 / 92.80s / groups 211/211 / ELF equal+smoke true / wall 99.37s / commit `4452e5f`。
- 提交：`4452e5f`（代码）→ 本轮规则/收口/报告/镜像 → docs_commit（收口后更新）；**第 188 轮**：`330d37d`/`d9127cc`/`dc42a25`/`e219cad`。
- 账本：项目已用 **47/50**（剩 3）；目标已用 5/10（第 185–189 轮）；下一目标轮 6/10（恢复后）。
