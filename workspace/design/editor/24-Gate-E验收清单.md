# 24 Gate-E 验收清单（编辑器环出口）
> **2026-12-19 UI 库拆分（用户决定；优先于本目录旧 UI 表述）**：编辑器消费**应用开发 UI 库** `Man-ui-application`（本地 `Man应用ui库`）；**系统 UI 库** `Man-ui-pure-system`（本地 `pure系统ui库`）归 Pure/系统侧，编辑器不消费、不写。旧文 `man-ui`、`Man应用ui库` 在编辑器语境均指应用 UI 库；旧“Pure 系统 UI 复用同一 core”作废（系统 UI 另仓；是否共享底层 core 另定）。
> **2026-12-19 项目中心与五模式（ED-48，必做）**：26 章五模式（ISO/应用/嵌入式/驱动/库）均必做，不是可选；**Gate-E 判定仍按本清单 GE-01..04/E0–E5，不把 ISO/嵌入式/驱动/应用原生提前纳入 Gate-E**；模式就绪门 DM-*（含 DM-DRV）按 26 章分阶段；Gate-E 通过 ≠ 五模式完成；不得伪造可用或标可选。

> 状态（校准日 **2026-12-14**）：**Gate-L 未过**（`..\Man语言开发\status\manifest.json` 的 `gates.gate_l` 当前为 `NOT_PASSED`）→ 本清单**全部 ⬜**，任何项不得提前标 ✅。本文件只定义验收，不写代码、不自证。
> 上级：`20-路线图与里程碑E0-E5.md`（E0–E5 里程碑与 ET-20 编号）、`C:\Users\20823\Desktop\Man三环Gate清单.md`（GE-01..GE-04）；语言侧对齐语言 `17` 章 GL-01..GL-10、`22` 章 GAP-01..GAP-27、`23/24` 章（并发/平台契约）。与 `18`（测试）、`19`（安全/信任）、`20`（路线）**同批校准**。
> 判定规则（v2 收口）：每项 = **命令/API + 产物 + CI 证据 + 签核人**；四项缺一 → 该项不得 ✅。不得用模糊措辞（“看起来正常”“应该可以”“差不多”）冒充通过；只认命令输出、CI 运行记录、产物哈希。
> 签核规则：**实现者不得签自己实现的项**；签核字段 = 姓名/角色 + 日期 + 证据引用（CI job 记录或产物 sha256）。**AI 不得自签**；最终 Gate-E 结论由项目负责人（用户）签字。
> Waiver 规则：每项都写“未过时怎么办”；waiver 必须项目负责人签核、写理由/降级行为/到期条件，登记到 §8。**带 waiver 的 Gate-E 不得对外宣称“全绿”**。

---

## 0. 入口（E-01..E-06 全过才允许开 E0/U0）

| # | 判定 | 命令/API | 产物 | CI 证据 | 签核人 | 降级/waiver 规则 | 状态 |
|---|---|---|---|---|---|---|---|
| E-01 | 语言 Gate-L 已过 | C-01：读 `status/manifest.json`，`gates.gate_l` 等于 `passed`；且三环清单 **GL-01..GL-10**（含 GL-08 平台契约、GL-09 地基硬化门、GL-10 稳定性门）逐项 ✅ 或 waiver 已登记 | status 快照（路径 + sha256）+ 三环清单核查记录 | 编辑器 CI job `gate-e/entry`（脚本 `scripts\check-gate-l.ps1`，计划）exit 0 | 语言侧契约负责人 + 项目负责人 | **不可 waiver**：Gate-L 未过 → Gate-E 不启动（D72） | ⬜ |
| E-02 | 语言 CLI/LSP/DAP 版本锁定 | C-02：`scripts\gen-editor-contracts.ps1 -Check` 校验 `contracts/lanc.lock.json`（lanc version/commit/sha256、`env --json.schema`、LSP capabilities 哈希、DAP adapterID）；用锁定二进制跑 `lanc --version`、`lanc env --json` | `contracts/lanc.lock.json` + 契约快照 | CI job `gate-e/entry`：锁定 sha256 与 lock 一致 | 契约快照维护人 | 不可 waiver（版本不锁定 = 结果不可复现） | ⬜ |
| E-03 | `bootstrap/` 无产品代码（E0–E4 允许 mock/probe/夹具/benchmark；E5 终态为空） | C-03：列 `bootstrap/` 全部文件；E0–E4 只允许 `bootstrap\tests\`、`bootstrap\scripts\`、`bootstrap\mocks\`、`bootstrap\probes\`、`bootstrap\fixtures\`、`bootstrap\bench\`；**产品路径（UI/文本/索引/协议客户端）一律禁止**；E5 终态输出 0 行（测试夹具迁根 `tests/`） | 目录树快照 + 命令输出 | CI job `gate-e/entry`：越界文件数 = 0 | 编辑器评审 | 不可 waiver（入口定义；`src/` 不得有产品代码） | ⬜ |
| E-04 | 契约快照 CI 绿 | C-04：`gen-editor-contracts.ps1 -Check` 后 `git diff --exit-code -- contracts/` 为 0；无 `lanc`/LSP/DAP 的环境对应段必须 `unavailable` 且 job 失败 | `contracts/editor-contracts.json` + diff 空日志 | CI job `gate-e/contracts` | 契约快照维护人 | 不可 waiver（**手写快照禁止**） | ⬜ |
| E-05 | 语言侧缺口 GAP-11/GAP-21 已关闭或已登记 waiver（20 章入口口径） | C-01 附带读语言 `22` 章 GAP-11/GAP-21 状态；或 §8 有 `W-##` 覆盖：GAP-11（增量/常驻 LSP）、GAP-21（LSP 工程上下文/语言智能）关闭 | 语言 22 章状态摘录 + §8 waiver 记录 | CI job `gate-e/entry`：状态摘录存在且与 22 章一致 | 语言侧契约负责人 | 可 waiver：功能面按 waiver 置灰（E1-b/E4），**不得**把未支持能力当通过 | ⬜ |
| E-06 | 入口总签核 | 复核 E-01..E-05 证据（§7 格式）；并核对三环清单**共同门 COMMON-01**（开源 LICENSE、不圈钱/不锁定、可复现、无遥测、实际使用/诚实状态） | 签核记录 + COMMON-01 证据 | 上述 job 全绿 | 语言侧契约负责人 + 项目负责人 | 不可 waiver | ⬜ |

### 0.1 与语言 Gate-L（GL-01..GL-10）的对齐

> 决定书 §5 要求 GE-01..GE-04 与语言 GL-01..GL-10 对齐；下表只写**对齐关系与证据落点**，GL 判定本身属语言 17 章/三环清单。**GL-09（地基硬化门）**含地址空间/syscall、调试信息、编译器正确性；**GL-10（稳定性门）**含 edition/ABI/回归/回滚；编辑器 E1/E3/E5 的工程上下文、调试、更新体验依赖它们，不得跳过。

| GE | 对齐的 GL | 对齐点 | 证据在本清单的落点 |
|---|---|---|---|
| 入口 E-01 | GL-01..GL-10（全部门） | Gate-E 不得先于 Gate-L（D72） | §0 E-01 + COMMON-01 |
| GE-01 | **GL-08**（平台契约/host std）+ GL-02（L8 容器） | U1/U2 host backend 消费 host std；core portable/no_std | GE-01-1..6 + C-05/C-06/C-07/C-14 |
| GE-02 | GL-02/GL-03/GL-04（L8/L9/L9.5 可用）、GL-05（手册/工具状态可查） | E0–E5 全 Man 依赖这些语言能力；入口已要求 GL 全过 | GE-02-1..8 + C-08..C-14 |
| GE-03 | **GL-01**（1.0 门与质量）+ **GL-07**（契约生成） | ET-20 证据质量 + 契约快照/发布门 | GE-03-1..6 + C-15..C-19 |
| GE-04 | **GL-06**（dogfood） | R2 编辑 R3 即编辑器侧 dogfood；与语言 dogfood 互补 | GE-04-1..5 + C-20/C-21 |

---

## 1. GE-01 UI 库 U0–U2（对齐语言 GL-08）

> 前置：E-01 已含 **GL-08（平台契约/host std）**；`man-ui` core 必须 **portable/no_std**，**最终 UI 必须 Man**（Rust/TS 只允许一次性 prototype，不进 UI 核心或发布包）。

| # | 判定 | 命令/API | 产物 | CI 证据 | 签核人 | 降级/waiver 规则 | 状态 |
|---|---|---|---|---|---|---|---|
| GE-01-1 | 应用 UI U0 契约 + headless harness | C-05（U0 段）：`Man应用ui库`（应用 UI，`Man-ui-application`）仓库 headless harness 编译并运行，退出码 0；编辑器侧消费测试 C-06 | U0 契约文档（版本化）+ harness 日志 + consumer 退出码 | man-ui CI job `ui/u0` + 编辑器 job `gate-e/ge01-1` | UI 负责人 + 编辑器评审 | 不可 waiver（E5 硬前置） | ⬜ |
| GE-01-2 | U1 几何/颜色/事件/焦点/布局/绘制列表/命中测试 | C-05（U1 段）：headless 用例集逐项断言；绘制列表输出为可 diff 文本/哈希 | 用例报告 + 绘制列表快照 | man-ui CI job `ui/u1` | UI 负责人 + 编辑器评审 | 单个视觉/焦点用例可 waiver（记 §8）；**整层不可 waiver** | ⬜ |
| GE-01-3 | U2 文本/主题/IME/CJK/字体/damage | C-05（U2 段）：文本/主题/IME mock/CJK 宽度/字体回退/damage 契约用例 | 用例报告 + damage 契约 | man-ui CI job `ui/u2` | UI 负责人 + 编辑器评审 | **IME/CJK P0 不可 waiver**；字体回退可 waiver（记 §8） | ⬜ |
| GE-01-4 | host backend（Windows/Linux） | C-07：Windows CI 真机跑 host backend 自检；Linux 同命令在容器跑 | 自检日志 + 平台清单 | CI matrix `gate-e/ge01-4`（Windows + Linux） | UI 负责人 + 编辑器评审 | Windows 不可 waiver；Linux 可按 25 章“Windows 先行”waiver 到 1.x（记 §8） | ⬜ |
| GE-01-5 | `man-ui` 发布包 semver + 消费 | C-06：编辑器样例只依赖发布包编译并运行；记录 semver、包哈希 | 样例产物 + `contracts/lanc.lock.json` 中的 man-ui 版本/哈希 | CI job `gate-e/ge01-5` | 契约快照维护人 + 编辑器评审 | 不可 waiver（Gate-E 出口条件） | ⬜ |
| GE-01-6 | GL-08 对齐（host std 使用面） | C-14（GL-08 段）：列出 man-ui host backend 使用的语言 host std API（文件/线程/时间/进程），逐项对应语言 24 章条目；`lanc doctor --json` 0 errors | API 使用清单 + doctor JSON | CI job `gate-e/ge01-6` | 语言侧契约负责人 + UI 负责人 | 不可 waiver；若 Gate-L 对 GL-08 带 waiver，本项同步登记同一 waiver（记 §8） | ⬜ |

---

## 2. GE-02 编辑器 E0–E5（全 Man）

> 前置：GE-01 全过（E5 尤其）；E0 起不再有 Tauri/WebView/Rust 壳（25 章/B 期仅历史）。E0–E5 的阶段定义与 ET-20 编号见 20 章 §3.4–§3.9/§6。

| # | 判定 | 命令/API | 产物 | CI 证据 | 签核人 | 降级/waiver 规则 | 状态 |
|---|---|---|---|---|---|---|---|
| GE-02-1 | E0 协议壳/文件树/命令（全 Man） | C-08：`lanc build src\main.man` 成功；headless 下真实 spawn `lanc --check --diag-format json` 与 `lanc lsp`；ET-20-01..06/11/12 有证据 | 可执行文件 + headless 日志 + ET-20 证据索引 | CI job `gate-e/ge02-1`（Windows） | 编辑器评审 + 契约对接人 | ET-20-01/02/03 性能目标可 waiver（按语言 GAP-13 方法学，记 §8）；协议壳不可 waiver | ⬜ |
| GE-02-2 | E1 项目/标签/搜索/LSP 接线（TUI 不是交付） | C-09：外部 harness 驱动编辑、保存、LSP 诊断、崩溃重启；ET-20-11..14 | harness 日志 + 截图（辅助）+ ET-20 证据 | CI job `gate-e/ge02-2` | 编辑器评审 | completion/definition 未支持（**GAP-21**）→ 置灰并 waiver；**不得自造分析器**（21 章 R1–R9） | ⬜ |
| GE-02-3 | E2 诊断/补全/跳转 | C-10：`lanc --check` 一致性、`lanc fmt --check`、构建→运行闭环；ET-20-04/13/21/22/23 | 诊断 diff 报告 + 构建/运行日志 | CI job `gate-e/ge02-3` | 编辑器评审 + 契约对接人 | 补全/跳转缺 → 置灰 waiver；构建/运行/诊断位置一致不可 waiver | ⬜ |
| GE-02-4 | E3 DAP 客户端 + 裸机运行 | C-11（Windows x64 真 `lanc dap` 会话）+ C-12（QEMU 启动/串口）；ET-20-31/32/33 | DAP 会话日志 + 串口日志 + 崩溃隔离记录 | CI job `gate-e/ge02-4`（Windows + QEMU） | 编辑器评审 + 语言契约负责人 | Linux/QEMU 源码级调试、局部变量/多帧/运行中 pause 不在 v1 → **明确 waiver**（替代证据：机器级断点/寄存器/串口）；**不得宣称已支持** | ⬜ |
| GE-02-5 | E4 多文件/搜索/重构 | C-09（E4 段）：多文件打开/搜索/重命名演练；ET-20-35/41 | 演练日志 + 命令表 diff（23 章） | CI job `gate-e/ge02-5` | 编辑器评审 | rename/codeAction 依赖 **GAP-21** → 置灰 waiver 到 1.x（记 §8） | ⬜ |
| GE-02-6 | E5 Man GUI（Man + man-ui） | 前置 GE-01 全过；C-07：Man 实现的 GUI 构建并启动，UI 来自 `man-ui` 发布包 | GUI 产物 + 启动日志 | CI job `gate-e/ge02-6` | 编辑器评审 + 项目负责人 | **不可 waiver**（E5 是 Gate-E 终点） | ⬜ |
| GE-02-7 | 安装/卸载（Windows/Linux） | C-13：干净 Windows VM + Linux 容器：安装→打开→LSP 诊断→构建→运行→卸载；ET-20-40 | 安装/卸载日志 + 卸载前后快照 diff | CI job `gate-e/ge02-7` | 编辑器评审 + 项目负责人 | Windows 不可 waiver；Linux 可按 25 章 waiver 到 1.x（记 §8） | ⬜ |
| GE-02-8 | **Man-only 收口检查**（E0–E5 全程） | C-14：① `src/` 全 `.man`/`.mans`（0 个其他扩展名）；② `bootstrap/` 仅 mock/probe/夹具/benchmark/tests/scripts（非产品路径），E5 终态 0 文件；③ 产品路径无 `Cargo.toml`/`package.json`/tauri/webview/electron；④ 发布包无 Rust/TS/WebView 核心；⑤ UI 只来自 `man-ui` 发布包 | 扫描输出 + 发布包 manifest + 依赖清单 | CI job `gate-e/man-only` | 编辑器评审 + 项目负责人 | **不可 waiver**（Man-only 是 Gate-E 定义；`tests/`/`scripts/` 夹具例外见 E-03） | ⬜ |

---

## 3. GE-03 ET-20 验收（登记到 18 章 + 19 发布门）

> 决定书要求：ET-20 登记到 **18 章**（含命令/证据/签核列），并覆盖 **19 章发布门**。18/19 章为同批改稿文件，本节只定义判定，不复述其正文。

| # | 判定 | 命令/API | 产物 | CI 证据 | 签核人 | 降级/waiver 规则 | 状态 |
|---|---|---|---|---|---|---|---|
| GE-03-1 | ET-20 登记齐全（18 章） | C-15：从 20 章 §6 抽取全部 `ET-20-##`，与 18 章登记表做集合 diff = 空；18 章每行必须有命令/证据/签核人列 | 18 章更新 diff + 对照表 | CI job `gate-e/ge03-1`（文档检查脚本） | 契约对接人 + 编辑器评审 | 不可 waiver（GE-03 定义） | ⬜ |
| GE-03-2 | ET-20 逐条证据 | C-16：证据包中每条 ET-20-## 有命令输出/CI 日志/必要截图；性能类证据按语言 GAP-13 方法学（真实负载，不用微基准充数） | `dist\out\gate-e\<date>\et20\` 证据包 + 索引 | CI job `gate-e/ge03-2` | 编辑器评审（逐条按实现者回避） | 性能/预览类可 waiver（逐条登记 §8）；功能正确性不可 waiver | ⬜ |
| GE-03-3 | 19 章发布门 | C-17：发布门每条有证据：签名或 **D48 waiver**、SHA256/SBOM、`lanc doctor --json`（D16 自校验）0 errors、插件负例（C-22）、离线/无遥测（0 外连） | 发布门证据表 + SHA256SUMS + SPDX SBOM + 网络日志 | CI job `gate-e/ge03-3`（release） | 安全评审 + 项目负责人 | 签名按 D48 = 明确 waiver（**不得写“已签名/受信任”**）；完整性/SBOM/无遥测不可 waiver | ⬜ |
| GE-03-4 | LSP 能力矩阵与语言 14/22 章一致 | C-18：快照 `lsp.capabilities` 与语言 14 章 §3.5.1 + 22 章 GAP-21 状态逐项对照 | 对照表（支持/未支持逐项） | CI job `gate-e/ge03-4` | 契约对接人 | **GAP-21 未支持项写“未支持”不算违约**；宣称支持 = 失败；不得自造语言智能 | ⬜ |
| GE-03-5 | DAP 边界登记与语言 12/14 章一致 | C-19：12 章必须写“Windows x64 行断点/单帧/寄存器；局部变量/多帧/pause/Linux 无” | 12 章段落 diff + 对照记录 | CI job `gate-e/ge03-5`（文档检查） | 契约对接人 | 不可 waiver（边界必须写） | ⬜ |
| GE-03-6 | 崩溃隔离 / 无遥测 / 默认离线 | C-11（崩溃隔离）+ C-17（网络 0 外连）+ 源码扫描遥测端点 | 崩溃重启日志 + 网络日志 + 扫描结果 | CI job `gate-e/ge03-6` | 安全评审 | 无遥测/离线不可 waiver（HC-11） | ⬜ |

---

## 4. GE-04 R2 编辑 R3 + 裸机调试闭环

> 三环清单 GE-04 = 用 R2 编辑器开发 R3 第一个内核模块。**“写最小 Man 服务/应用并在 Pure 上运行”属 Gate-S（GS-05），不在 Gate-E 判定**。

| # | 判定 | 命令/API | 产物 | CI 证据 | 签核人 | 降级/waiver 规则 | 状态 |
|---|---|---|---|---|---|---|---|
| GE-04-1 | R2 编辑器打开 R3 内核工程 | C-20：Man 编辑器（E2 起可用版本）打开 `Pure系统开发` 内核工程；编辑并保存；`lanc build --target x86_64-unknown-none` 成功 | 操作录屏/截图（辅助）+ 构建日志 + 文件 diff | CI job `gate-e/ge04-1`（E2E） | 编辑器评审 + 系统侧负责人 | R3 首个模块未就绪 → 用 R3 最小 boot 工程替代并 waiver（记 §8）；**不得降级为“能打开文件”** | ⬜ |
| GE-04-2 | 编辑→构建→QEMU 启动 | C-12：构建 freestanding 镜像并 QEMU 启动，串口出现预期标记 | 串口日志（含标记）+ 镜像 sha256 | CI job `gate-e/ge04-2`（QEMU） | 编辑器评审 + 系统侧负责人 | 真机可 waiver；QEMU 启动不可 waiver | ⬜ |
| GE-04-3 | DAP 行断点/单步/寄存器（对 R3 工程） | C-21：Windows x64 真 `lanc dap` 会话；freestanding 无源码级 DAP 时用机器级证据 | DAP 会话日志 + 断点命中记录 | CI job `gate-e/ge04-3` | 编辑器评审 + 语言契约负责人 | freestanding/QEMU 源码级调试当前无能力（语言缺口 G-03）→ **明确 waiver**，替代证据 = QEMU monitor 断点/RIP/寄存器 + 串口；**不得宣称源码级断点** | ⬜ |
| GE-04-4 | 串口/panic 帧面板 | C-12：QEMU 串口输出在编辑器面板可见；panic/异常帧按语言 11/12 章格式展示 | 面板截图 + 捕获文本日志 | CI job `gate-e/ge04-4` | 编辑器评审 | 不可 waiver（25 章 M3 最小堡垒） | ⬜ |
| GE-04-5 | 记录语言/驱动/调试缺口 | 逐条记录本次闭环暴露的缺口（含复现命令），回写 22 章/本章 §8 | `docs/gate-e/gap-report-<date>.md` + 22 章 diff | CI job `gate-e/ge04-5`（文档检查） | 编辑器评审 + 项目负责人 | 不可 waiver | ⬜ |

---

## 5. 信任门（TG，与 GE-01..GE-04 并列，不替代其编号）

| # | 判定 | 命令/API | 产物 | CI 证据 | 签核人 | 降级/waiver 规则 | 状态 |
|---|---|---|---|---|---|---|---|
| TG-01 | 签名或明确 waiver | D48：1.0 **不签名** → 必须有项目负责人签核的 waiver + 发布说明写明；同时 C-17 的 SHA256/SBOM 校验通过 | 发布说明（含 waiver 原文）+ SHA256SUMS + SPDX SBOM | CI job `gate-e/tg01` | 项目负责人 | 本项以 waiver 为机制；**无签名不得写“已签名/受信任”** | ⬜ |
| TG-02 | `lanc` 完整性校验 | C-17：`lanc doctor --json`（D16 按 manifest sha256 自校验）0 errors + 篡改负例（改 1 字节 → 必须失败） | doctor JSON + 负例日志 | CI job `gate-e/tg02` | 语言侧契约负责人 | 不可 waiver（D16 已实现） | ⬜ |
| TG-03 | 插件权限 | C-22：v1 不加载第三方插件/不做市场；侧载必须显示来源路径 + 权限 + 未签名警告；越权/崩溃/死循环三负例全拒；OS 强制沙箱或**明确不承诺**（19 章） | 负例日志 + 权限/警告截图 + 19 章条款引用 | CI job `gate-e/tg03` | 安全评审 | 若 v1 关闭插件系统（不加载）→ 以“不承诺 + 负例全拒”为降级证据，登记 §8；**不得假装有沙箱** | ⬜ |

---

## 6. Gate-E 结论与状态

```text
Gate-E = 入口 E-01..E-06 + GE-01..GE-04 + 信任门 TG-01..TG-03
```

- **任一 ⬜ → Gate-E 不得标过**；不得用“编辑器能打开文件”“语言侧能用一半”“带 waiver 所以全绿”替代。
- 当前（2026-12-14）：Gate-L `NOT_PASSED` → **E-01 ⬜ → 其余全部阻塞/⬜**；未进入 Gate-E。
- 通过定义：所有项 ✅，或未过项**全部**登记 §8 waiver 且 waiver 签核齐全；结论写“**Gate-E 通过（含 N 项 waiver，见 §8）**”。
- 结论只能写进**编辑器仓库**状态源 + 本清单 §6；语言仓库 `status/manifest.json` 的 `gate_e` 字段由语言侧维护，编辑器**不得自改**。
- 签核：语言侧契约负责人（入口/契约项）+ 编辑器评审（实现项）+ 安全评审（信任门）+ 项目负责人（最终结论）；**实现者/被验项本人不得签该项**。

---

## 7. 证据与签核格式（可执行）

### 7.1 证据包结构

```text
dist/out/gate-e/<date>/
  commands.txt        # 本节 C-xx 命令的逐条实际执行命令 + 时间 + 执行人
  ci-urls.txt         # 每个 CI job 的运行记录标识/URL
  artifacts/          # 可执行文件/镜像/日志/截图（截图只作辅助）
  hashes.txt          # 产物 sha256（与 sha256 文件对应）
  signoff.md          # §7.3 签核表
```

### 7.2 命令清单（C-xx）

```powershell
# C-01 Gate-L（当前输出 NOT_PASSED → exit 1）
$m = Get-Content '..\Man语言开发\status\manifest.json' -Raw | ConvertFrom-Json
if ($m.gates.gate_l -ieq 'passed') { exit 0 } else { exit 1 }

# C-02 契约锁定（计划脚本）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\gen-editor-contracts.ps1 -Check
lanc --version
lanc env --json

# C-03 bootstrap 边界（E0–E4 只允许 bootstrap\tests\ / scripts\ / mocks\ / probes\ / fixtures\ / bench\；E5 终态 0 行）
Get-ChildItem bootstrap -Recurse -File -ErrorAction SilentlyContinue | ForEach-Object { $_.FullName }

# C-04 契约快照 CI diff
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\gen-editor-contracts.ps1 -Check
git diff --exit-code -- contracts/

# C-05 man-ui headless（U0/U1/U2；计划命令，U1/U2 开工后落地）
cd ..\Man应用ui库
lanc build tests\headless\core.man -o dist\out\ui-core.exe; .\dist\out\ui-core.exe
lanc build tests\headless\text.man -o dist\out\ui-text.exe; .\dist\out\ui-text.exe

# C-06 man-ui 发布包消费样例
cd ..\Man编辑器开发
lanc build tests\gate-e\ge01_consumer.man -o dist\out\gate-e\ge01_consumer.exe
.\dist\out\gate-e\ge01_consumer.exe   # 退出码 0 = 能消费 man-ui 发布包

# C-07 host backend / E5 GUI 启动自检（Windows；Linux 同命令在 CI runner 跑）
lanc build src\main.man -o dist\out\e0\manide.exe
.\dist\out\e0\manide.exe --selftest

# C-08 E0 headless 协议壳（真实 spawn CLI/LSP）
lanc build src\main.man -o dist\out\e0\manide.exe
.\dist\out\e0\manide.exe --headless --fixtures tests\gate-e\fixtures\e0

# C-09 E1/E4 外部 harness（无 lanc test，测试走仓库脚本）
powershell -NoProfile -ExecutionPolicy Bypass -File tests\gate-e\run-e1.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tests\gate-e\run-e4.ps1

# C-10 E2 闭环
lanc build examples\ret42.man -o dist\out\e2\ret42.exe
lanc run examples\ret42.man                    # 退出码 42
lanc fmt --check src\main.man                  # 0=已格式化
powershell -NoProfile -ExecutionPolicy Bypass -File tests\gate-e\run-e2.ps1

# C-11 E3 DAP（仅 Windows x64）
powershell -NoProfile -ExecutionPolicy Bypass -File tests\gate-e\run-e3.ps1

# C-12 QEMU 启动/串口（含 GE-04）
lanc build --target x86_64-unknown-none --boot-image examples\kernel.man -o dist\out\e3\boot.elf
qemu-system-x86_64 -kernel dist\out\e3\boot.elf -serial file:dist\out\e3\serial.log -display none -no-reboot

# C-13 安装/卸载（干净 Windows VM + Linux 容器）
powershell -NoProfile -ExecutionPolicy Bypass -File dist\windows\install.ps1
sh dist/linux/install.sh
# 安装→打开→LSP 诊断→构建→运行→卸载；卸载后快照与安装前逐项一致

# C-14 Man-only 扫描（GE-01-6 / GE-02-8）
Get-ChildItem src -Recurse -File | Where-Object { $_.Extension -notin '.man','.mans' }
Get-ChildItem bootstrap -Recurse -File -ErrorAction SilentlyContinue
Select-String -Path (Get-ChildItem src,tests,scripts -Recurse -File) -Pattern 'Cargo\.toml|package\.json|tauri|webview|electron'
Get-ChildItem dist\out -Recurse -File | Where-Object { $_.Extension -in '.rs','.ts','.tsx','.js' }
Get-ChildItem dist\out -Recurse -File | Select-String -Pattern 'WebView2|WebKitGTK'

# C-15 ET-20 登记对照（18 章 vs 20 章 §6）
$src = Select-String -Path '20-路线图与里程碑E0-E5.md' -Pattern 'ET-20-\d{2}' -AllMatches | ForEach-Object { $_.Matches.Value } | Sort-Object -Unique
$dst = Select-String -Path '18-测试策略与验收.md' -Pattern 'ET-20-\d{2}' -AllMatches | ForEach-Object { $_.Matches.Value } | Sort-Object -Unique
Compare-Object $src $dst   # 必须为空

# C-16 证据包检查（计划脚本）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\check-gate-e-evidence.ps1 -Bundle dist\out\gate-e\<date>

# C-17 发布门 / 完整性
lanc doctor --json
Get-FileHash dist\out\man-lang-*.zip -Algorithm SHA256
sha256sum -c SHA256SUMS
Get-ChildItem dist\out\*.spdx.json
# 离线/无遥测：CI 防火墙/代理日志跑一次启动+编辑+构建，断言 0 外连

# C-18 LSP 能力对照
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\gen-editor-contracts.ps1 -Check
# 对照 contracts/editor-contracts.json 的 lsp.capabilities 与语言 14 章 §3.5.1 + 22 章 GAP-21

# C-19 DAP 边界文档对照
Select-String -Path '12-DAP调试客户端.md' -Pattern 'Windows x64|单帧|局部变量|多帧|pause|Linux'

# C-20 R3 工程：打开 + 编辑 + 构建
lanc build --target x86_64-unknown-none
# 编辑器 E2E：打开工程→改一行→保存→构建（CI E2E job）

# C-21 R3 调试闭环（win x64 真 DAP；freestanding 用机器级证据）
powershell -NoProfile -ExecutionPolicy Bypass -File tests\gate-e\run-e3-r3.ps1

# C-22 插件负例（越权/崩溃/死循环 + 侧载警告）
powershell -NoProfile -ExecutionPolicy Bypass -File tests\gate-e\run-plugins.ps1
```

### 7.3 签核表模板

| 项号 | 判定 | 签核人/角色 | 日期 | 证据引用（CI job / 产物 sha256） | 结论 |
|---|---|---|---|---|---|
| （示例行仅说明格式） | E-01 | 语言侧契约负责人 | — | — | ⬜ |

### 7.4 禁止事项

1. **不得自证**：实现者不得签自己实现的项；AI 不得自签；不得用本轮改稿的“文档一致性”当功能证据。
2. **不得用主观措辞**：“看起来正常”“应该可以”“差不多”等一律改为“命令 C-xx exit 0 + 产物 sha256 + CI job 绿”。
3. **不得用截图替代命令输出**：截图只作辅助，证据主体是命令日志/CI 记录/哈希。
4. **不得缺 CI 证据**：本地手跑不算；必须能在 CI 复现（QEMU/干净 VM 类除外，需记录环境与哈希）。
5. **不得把 mock 当真实**：mock 只允许在 `tests/`/`scripts/`，报告标 `mode: mock|real`；产品路径只调真 `lanc`。

---

## 8. Waiver 登记表（Gate-E 通过时必须为空或全部签核）

| W-# | 适用项 | 理由 | 降级行为（用户可见） | 到期/解除条件 | 签核人 | 状态 |
|---|---|---|---|---|---|---|
| （当前无） | — | Gate-L 未过，未进入 Gate-E，尚无 waiver | — | — | — | — |

> 追加 waiver 时必须同时更新：本表 + §6 结论的 waiver 计数 + 对应项状态说明；未登记的降级 = 未通过。

