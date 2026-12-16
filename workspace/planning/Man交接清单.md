# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-16 第 195 轮已收口**（项目 **53/60**；续期 50→60 剩 **7 轮**；目标第 **3/10** 轮已执行，下一目标轮 4/10）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 195 轮**（项目 **53/60**；目标第 **3/10** 轮）：**CI 矩阵首次全绿**；代码/测试未改（只改 `.github/workflows/ci.yml` + 文档/状态）。
  - 诊断 run `49780507618` annotations 给出根因：`doctor: [FAIL] D4 找不到 llvm-as`（1 errors）；DAP 13 个测试全停在 `setBreakpoints` 的 `verified:true`（推断缺 `llvm-dwarfdump`）；诊断步骤的 `lanc -g` 构建 OK → **choco LLVM 23.1.3 工具不全**。
  - 尝试：`1ba2210` tar.zst + bsdtar → `tar extract failed: 1`（run `49783072834`）；`927e3eb` 官方 zstd.exe → `zstd decompress failed: 1`（run `49783944756`）；`1809dab` 改 **tar.xz**（901,266,728 B；大小校验；bsdtar 原生支持 xz）。
  - **结果：run `49785271602`（commit `1809dab`，head `1809dab0e`）`completed / success`**：Windows job 7m50s（LLVM 23.1.7+QEMU 1m42s、Tests 5m06s 全 1255 项过、package/smoke 绿）；Ubuntu job 18s 绿。
  - 进一步诊断：Windows 现在用完整 LLVM 23.1.7（含 `llvm-as`/`llvm-dwarfdump`）；doctor/DAP 绿；1255 项全过。
- 本地门（代码未改）：exit 0 / **1255** / 93 result 行 / 全门 **353.8s**；conformance 13 / 64.60s；探针 8 / 3.42s；DAP 2.50s；**门后孤儿 0**。
- 报告：13 / 127.8s / groups 211/211 / ELF true / 探针 8 / 10.65s / grammar 4 / wall 140.8s / `commit=1809dab`（生成时 HEAD；代码基线 `b2c8057`）。
- 证据：[ci-runs-2026-12-16.md](C:/Users/20823/Desktop/Man语言开发/docs/l9.5/ci-runs-2026-12-16.md)。
- 代码基线 `b2c8057`（第 193 轮）；**Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；**GAP-24 未关闭**。
- 账本：项目已用 53/60（剩 7 轮：196–202）；目标已用 3/10；到 60 轮后需用户续期。

## 二、下一步做什么

1. **第 196 轮（项目 54/60；目标第 4/10）**：
   - **首选：固定工具链**——CI 的 `rust-toolchain@stable` 固定到 1.100.1；release workflow 固定 LLVM 23.1.7 + 去掉 `Sanity doctor` 的 `|| true` 并重传 dev-latest（上一个 Linux full 包 LLVM 版本 caveat 仍在）；
   - 然后回待修清单：P0 GAP-03/07/25、GAP-25 收尾（真机/parser 完整等价性/独立评审）、DAP payload/>32 第 32+ 字段/CFI/多帧、`lanc test` 并行/项目级发现、GL-11。
2. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。
3. **额度**：项目剩 7 轮（196–202）；目标剩 7 轮；到 60 轮或真实阻塞再停。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；历史：`21` 章 §162–§181
- 门：`scripts\check.cmd`（基线 **1255 绿**，约 6–15 分钟）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI 运行：<https://github.com/H-ATK/Man-code/actions>（本机 github.com API 可访问；无 token，日志不可读，注解可读；未认证 API 限 60 次/小时）

## 四、当前边界（诚实口径）

- **CI**：矩阵（Windows+Ubuntu）**第 195 轮全绿**（run `49785271602`）；Windows 用完整 LLVM 23.1.7（tar.xz 901MB，每次约 1m42s 下载/解压）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。**仍未做**：`rust-toolchain@stable` 固定 1.100.1；release 固定 LLVM 23.1.7 + 强制 doctor；Linux 全量测试；真机；独立评审；parser 完整等价性。
- release `dev-latest`：`man-lang-0.1.0-linux-x86_64-full.tar.gz` 68,945,317 B（digest 与 `SHA256SUMS-linux` 一致）但 LLVM 版本 caveat（runner apt LLVM，未固定 23.1.7；Sanity doctor `|| true`）；不是发布版本。
- `assert(cond)`：只有条件断言；无 `assert_eq`/失败消息/断言宏；需要 `#[panic_handler]`。
- `lanc test`：MVP+；无并行/项目级发现/panic 捕获；测试源不能含 `fn main`。
- DAP 已做：标量/指针、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 前 8 个标量/指针元素、固定数组（≤32 全字段；>32 前 32 + `... (N total)`；`.len` 真实；`a[≥32]` 报错）、枚举变体名（单位 `Color::Green`；带载荷 `Msg::Move`，**payload 不显示**）、`evaluate` 整数/bool + 成员/下标路径、`stopOnEntry`。
- DAP 未做：带载荷枚举 payload 字段/值、>32 数组第 32+ 字段、`Vec`/`&[T]` 聚合元素、结构体里带载荷枚举/切片、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 测试孤儿：第 189 轮根因已修；第 189–195 轮门后均 0；用户侧 `lanc --run` 被外部强杀时子进程未保证随死。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 195 轮）

- CI：run `49785271602`（`1809dab`）**success**；Windows Tests 5m06s 全 1255 项过；Ubuntu 18s；详见 `ci-runs-2026-12-16.md` §3.6。
- 本地门：exit 0 / **1255** / 93 result 行 / 诊断码 99 / 全门 353.8s；conformance 13 / 64.60s；探针 8 / 3.42s；DAP 13 / 2.50s；**门后孤儿 0**。
- 报告：13 / 127.8s / groups 211/211 / ELF equal+smoke true / 探针 8 / 10.65s / grammar 4 / wall 140.8s / commit `1809dab`（生成时 HEAD；代码基线 `b2c8057`）。
- 本轮提交：`1ba2210`、`927e3eb`、`1809dab`（workflow）；收口规则/文档/docs_commit 待补（见 git log）。
- 账本：项目已用 **53/60**（剩 7）；目标已用 3/10；下一目标轮 4/10。
