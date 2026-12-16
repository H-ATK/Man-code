# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-16 第 194 轮已收口**（项目 **52/60**；续期 50→60 剩 **8 轮**；目标第 **2/10** 轮已执行，下一目标轮 3/10）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 194 轮**（项目 **52/60**；目标第 **2/10** 轮）：**CI 实跑**；代码/测试未改（只改 `.github/workflows/*` + 文档/状态）。
  - 发现 GitHub Actions **一直在跑**（482 次历史 run），但 `ci.yml` **0 次成功**；全部在 `actions/checkout@v4` 失败。根因：仓库 **SHA-256 对象格式**，checkout v4 不支持（#1843；v6.0.3 修复）。
  - 修复：`2a99c21` 改 `actions/checkout@v6.0.3`（ci+release）+ Windows 装 QEMU/LLVM。run `49772156031`：**Ubuntu job 绿**；Windows Tests 红（2 checks + 1 conformance + 13 dap 失败）。
  - 诊断：`6402369`/`e1dfe3f` 输出 `::error::` 注解（大小写敏感 + `--no-fail-fast`）→ 失败测试名；根因是 **runner 自带 LLVM 20，项目要 LLVM 23**（doctor D4、`-g`/DAP、可复现 `-g` 构建）；本机 LLVM 23.1.7 全过，不是代码回归。
  - `da95b07` 下载 tar.zst 失败 → `24b271f` 改 **choco LLVM 23.1.3** + QEMU 分开安装 + try/catch；run `49778705609`：LLVM 23+QEMU/Format/Clippy 过，但 **doctor + DAP 13 仍红**（换 23.1.3 未解决；根因未完全定位）。
  - `5d7d1e9` 加 Toolchain diagnostics（doctor FAIL + `-g` stderr → warning 注解）但 here-string 未缩进 → YAML 非法（run `49780467010` 失败）；`ade6a63` 修复 → run `49780507618` **收口时进行中**（下一轮读 warning 注解定位）。**CI 尚未全绿**；本轮曾误推非法 YAML，已如实记录并修复。
  - release run `49772156080` **success**：`linux-full` 58s 全过；`dev-latest` 更新 `man-lang-0.1.0-linux-x86_64-full.tar.gz`（68,945,317 B；asset digest `sha256:5682679d...` 与 `SHA256SUMS-linux` 一致）。**Caveat**：runner apt LLVM 未固定 23.1.7 + Sanity doctor `|| true`；不能当 full 验收；Windows 资产未更新；`dev-latest` 是滚动预发布，不是 1.0 发布。
- 本地门（代码未改）：exit 0 / **1255** / 93 result 行 / 全门 **349.6s**；conformance 13 / 60.20s；探针 8 / 3.12s；**门后孤儿 0**；报告 13 / 95.91s / groups 211/211 / wall 102.52s / commit da95b07（生成时 HEAD；代码基线 b2c8057）。
- 证据：[ci-runs-2026-12-16.md](C:/Users/20823/Desktop/Man语言开发/docs/l9.5/ci-runs-2026-12-16.md)。
- 代码基线 `b2c8057`（第 193 轮）；**Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；**GAP-24 未关闭**。
- 账本：项目已用 52/60（剩 8 轮：195–202）；目标已用 2/10；到 60 轮后需用户续期。

## 二、下一步做什么

1. **第 195 轮（项目 53/60；目标第 3/10）**：
   - **首选：等/查 run `49778705609` 结果**（GitHub Actions 页面/API），确认 Windows Tests 是否绿；若仍红，按注解失败测试名继续修（看是否 23.1.3 vs 23.1.7 差异 / 其他环境依赖）；
   - 若绿：更新 `ci-runs` 文档/17/22/待修/manifest 为“CI 矩阵全绿（Windows+Ubuntu）”，并把 `rust-toolchain@stable` 固定 1.100.1；然后修 release workflow 固定 LLVM 23.1.7 + 强制 doctor（去掉 `|| true`）并重传 dev-latest；
   - 之后回到待修清单：P0 GAP-03/07/25、GAP-25 收尾、DAP payload/>32 第 32+ 字段/CFI/多帧、`lanc test` 并行/项目级发现、GL-11。
2. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。
3. **额度**：项目剩 8 轮（195–202）；目标剩 8 轮；到 60 轮或真实阻塞再停。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；历史：`21` 章 §162–§180
- 门：`scripts\check.cmd`（基线 **1255 绿**，约 6–15 分钟）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`

## 四、当前边界（诚实口径）

- **CI**：已实际运行；Ubuntu 绿；Windows 需 LLVM 23（choco 23.1.3 验证中）；release 绿但 LLVM 版本 caveat；**CI 未全绿**；`rust-toolchain@stable` 未固定 1.100.1；无 token 读不到 job 日志（靠注解）；`windows-latest` 每次装 LLVM+QEMU 约 2 分钟。
- `assert(cond)`：只有条件断言；无 `assert_eq`/失败消息/断言宏；需要 `#[panic_handler]`。
- `lanc test`：MVP+；无并行/项目级发现/panic 捕获；测试源不能含 `fn main`。
- DAP 已做：标量/指针、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 前 8 个标量/指针元素、固定数组（≤32 全字段；>32 前 32 + `... (N total)`；`.len` 真实；`a[≥32]` 报错）、枚举变体名（单位 `Color::Green`；带载荷 `Msg::Move`，**payload 不显示**）、`evaluate` 整数/bool + 成员/下标路径、`stopOnEntry`。
- DAP 未做：带载荷枚举 payload 字段/值、>32 数组第 32+ 字段、`Vec`/`&[T]` 聚合元素、结构体里带载荷枚举/切片、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 测试孤儿：第 189 轮根因已修；第 189–194 轮门后均 0；用户侧 `lanc --run` 被外部强杀时子进程未保证随死。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 194 轮）

- 本地门：exit 0 / **1255** / 93 result 行 / 诊断码 99 / 全门 349.6s；conformance 13 / 60.20s；探针 8 / 3.12s；**门后孤儿 0**。
- 报告：13 / 95.91s / groups 211/211 / ELF equal+smoke true / 探针 8 / 3.72s / grammar 4 / wall 102.52s / commit `da95b07`（生成时 HEAD；代码基线 `b2c8057`）。
- CI：Ubuntu 绿；Windows doctor+DAP 仍红（`49778705609`）；诊断 run `49780507618` 进行中；release 成功（`49772156080`；dev-latest Linux full 68,945,317 B，digest 与 SHA256SUMS-linux 一致）。
- 本轮提交：`2a99c21`（checkout v6.0.3+QEMU/LLVM）、`6402369`/`e1dfe3f`（诊断注解）、`da95b07`（LLVM 23.1.7 tar 尝试失败）、`24b271f`（choco LLVM 23.1.3）、`5d7d1e9`（诊断步骤/YAML 非法）、`ade6a63`（修复 YAML）；收口 docs_commit 待补。
- 账本：项目已用 **52/60**（剩 8）；目标已用 2/10；下一目标轮 3/10。
