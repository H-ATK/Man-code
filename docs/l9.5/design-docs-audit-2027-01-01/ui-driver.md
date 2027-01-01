# UI 库与四驱动库设计/规划文档审阅报告（D497）

- 审阅：`audit-uidrv`（只读审阅员）
- 时间：2027-01-01（Asia/Shanghai；目标文件快照见 §1）
- 交付：仅本文件；未修改任何设计文档、未写代码、未做 git 操作、未运行构建、未使用付费服务。
- **结论：范围文档 10 组问题（P0 1 / P1 5 / P2 4）+ 定位条规则文本 1 组（P2）；最高 P0；另 1 项参照阶段冲突（X-01）需裁决。**

## 1. 范围

### 1.1 审阅文件（只读；末次修改时间均为 2026-12-19 至 2026-12-23）

| 组 | 文件 |
|---|---|
| `APP` = `C:\Users\20823\Desktop\Man应用ui库` | `README.md`、`AGENTS.md`、`docs/backend-contract.md`、`docs/editor-ui-requirements.md`、`docs/Man应用ui库-开发规划清单.md` |
| `PUREUI` = `C:\Users\20823\Desktop\pure系统ui库` | `README.md`、`AGENTS.md`（仓库无独立规划文档） |
| `EMUI` = `C:\Users\20823\Desktop\embedded系统ui库` | `README.md`、`AGENTS.md`、`docs/EM-0-contract.md`、`docs/EM-1-canvas-displaylist-contract.md`、`docs/EM-2-hmi-widget-input-contract.md`、`docs/EM-3-board-backend-target-contract.md`、`docs/EM-4-sample-acceptance-budget-plan.md`、`docs/Man-ui-embedded-开发规划清单.md` |
| `DCORE` = `C:\Users\20823\Desktop\驱动核心库` | `README.md`、`AGENTS.md`、`docs/驱动库-开发规划清单.md`、`docs/driver-core-contract.md`、`docs/mock-harness-spec.md` |
| `DCOMMON` = `C:\Users\20823\Desktop\通用驱动库` | `README.md`、`AGENTS.md`、`docs/P0-driver-specs.md` |
| `DISO` = `C:\Users\20823\Desktop\iso驱动库` | `README.md`、`AGENTS.md`、`docs/boot-required-drivers-spec.md`、`docs/pure-driver-host-boundary.md` |
| `DEMB` = `C:\Users\20823\Desktop\embedded驱动库` | `README.md`、`AGENTS.md`（**无 `docs/` 目录**；仅 `compat/`，不在本次 `docs/*` 范围） |
| `LANG` = `C:\Users\20823\Desktop\Man语言开发` | `AGENTS.md`、`设计文档/19-风险登记册与决策记录.md`（D497、D326、D98/D99/D124、D495–D496）、`规划清单/Man三环Gate清单.md`（§0.3 行 41–53）、`docs/l9.5/editor-scope-and-function-locator-bar-2026-12-27.md` |
| `EDITOR` = `C:\Users\20823\Desktop\Man编辑器开发` | 仅参照读取 `设计文档/26-项目中心与五种开发模式.md` §26.4、§26.7、§26.8；`设计文档/06-UI框架与man-ui集成.md` 的 ED-52 说明/§3.5/§3.8 边界；只读检索确认整个 `Man编辑器开发\*.md` 无“函数定位条/Function Locator/定位条”命中 |

> 行文简写：`APP/plan` = `APP/docs/Man应用ui库-开发规划清单.md`；`EMUI/plan` = `EMUI/docs/Man-ui-embedded-开发规划清单.md`（相应行内单写 `plan:` 时按所在仓上下文理解）；`19` = `LANG/设计文档/19-风险登记册与决策记录.md`；`Gate` = `LANG/规划清单/Man三环Gate清单.md`；`26`/`26.7`/`26.8` = `EDITOR/设计文档/26-项目中心与五种开发模式.md`；`EM-0..EM-4` = `EMUI/docs/EM-*.md`。

参照读取的其它路径：`Pure系统开发\设计文档\02-驱动模型与ABI.md`、`03-构建、镜像与调试链.md`、`系统设计路径.md`（仅核存在，均存在）；`docs\demo\function-locator-demo-2026-12-27.html`（存在；本次不审 demo 视觉）。

### 1.2 权威口径

1. **D497（2027-01-01）**：`LANG/设计文档/19-风险登记册与决策记录.md:4020-4028`；`LANG/AGENTS.md:3,45`。语言清单全量；顺序语言→编辑器→驱动库；编辑器各路径页面独立设计/重写，仅真可复用组件/基础设施复用；功能不得越界；函数定位条每个编辑器页面/模式必备，补入编辑器设计文档与 `editor-ui-requirements.md`（MU-REQ）；四驱动库全部 post-Gate-E。
2. **现行 Gate**：`LANG/规划清单/Man三环Gate清单.md:45-48`；Gate-L 未过；Gate-L→Gate-E 才写应用+编辑器 UI U0–U2；Gate-E 后嵌入式 UI、embedded 驱动、core/common 驱动与 B0 等。
3. **UI/driver 归属**：`EDITOR/设计文档/26-项目中心与五种开发模式.md` §26.7（DM-*）、§26.8（UI 三仓、四驱动库、kind/supported_modes）；D56/ED-52（`19:81,136`；`EDITOR/06:3,9,204`）。
4. **函数定位条定稿**：`LANG/docs/l9.5/editor-scope-and-function-locator-bar-2026-12-27.md` §2–§3（D326/D328/D331/D334/D336/D338）。

### 1.3 说明与限制

- 目标文件均早于 D497 落盘（最晚 2026-12-23 16:54；D497 已于 2027-01-01 11:00 写入 19/AGENTS）。**本次只把与 D497/现行 Gate 的实质冲突计为问题，不把“尚未出现 D497 字样”本身计为缺陷。**
- 各仓 2026-12-23 的 HOLD 提示是**现行状态**（D497 未解除 HOLD），不作为陈旧状态问题。
- 未审编辑器全章、Pure 规划全文、实现源码、CI、git 历史；未运行构建或测试。行号以本次读取的快照为准。
- 级别定义：**P0** 违反最新决定或漏掉强制必备项，按现状收口会直接缺交付；**P1** 阶段/归属/发布模型或范围级矛盾，可能导致错误排期或错误实现；**P2** 陈旧口径、坏引用、边界不清或规则文本残留。

## 2. 总评

**总体方向已对齐的部分：**

- **没有目标文档写成“Gate-L 前可写 UI/驱动实现”。** UI 仓 README/AGENTS/规划明确 Gate-L 前只文档；四驱动库顶层均写 post-Gate-E；嵌入式 UI 顶层均写 post-Gate-E。
- **没有文档把驱动库排到编辑器之前。** 四驱动库全部 post-Gate-E；B0 归 Pure S0/M1、不是 Gate-S 入口前置；core/common 可与 B0 并行、common P0 不要求 B0 全量；embedded 驱动待目标/BSP，与 Pure 并行。
- **四驱动库归属统一**：core/common/iso/embedded 四仓、kind/supported_modes、Pure 专用进 iso、BSP 不进库、无 UI、库模式不产 driver——各 README/AGENTS/总规划基本一致。
- **UI 三仓归属总体成立**：应用+编辑器在 `APP`；系统 UI 在 `PUREUI`；嵌入式 UI 在 `EMUI`；不复制、不混用；系统 UI 未被列入 Gate-E 首期，嵌入式 UI 顶层明示 post-Gate-E。
- **未发现把普通库当驱动/UI 库、或驱动含 UI 的越界写法**；当前无实现/无包的状态也未被目标文档否认。

**主要问题：**

1. **函数定位条在 UI 单一来源中完全缺失**（P0，UD-01）：`editor-ui-requirements.md` 只到 MU-REQ-22，规划仍把 P0 范围登记为 MU-REQ-01..22；而 D497 要求每个编辑器页面必备并明确要补 MU-REQ。
2. **UI 首期范围没有真正收窄，且残留系统 U3/Pure 复用口径**（P1，UD-02）：仍以完整应用+编辑器 U0–U2 描述 Gate-E，并把“系统 U3 真正需要”的控制写进 U2；与 D495–D497、26.8.3 冲突。
3. **U2 验收仍是四区统一“编辑器 mock 壳”**（P1，UD-03）：未体现 D497 的各开发路径页面独立设计/重写，也把编辑器工作台装配放进 UI 库验收。
4. **驱动与嵌入式 UI 的正文阶段多处只剩 Gate-L**（P1，UD-04/05）：虽顶层正确写 post-Gate-E，但 README/EM 契约/驱动契约与规格多次写“Gate-L 后/实现前过 Gate-L”，形成内部自相矛盾。
5. **UI 发布/消费模型仍是旧 dev-latest/tarball/源码包**（P1，UD-06）：与 D98 单文件 `.manpkg`、D99 整包验证及 D124 发布冻结冲突。
6. 另有参照阶段冲突 **X-01**：D497 与 D326 的“Gate-E 首期 EMB/DRV/LIB”与现行 Gate/26.7 把 DM-EMB/DM-DRV 放在 Gate-E 后不一致，需先裁决。

### 2.1 逐项核对

| 核对项 | 结论 |
|---|---|
| UI 是否被写成 Gate-L 前可开工？ | **未发现**。UI 顶层均写 Gate-L 前只文档、Gate-E 内实现。 |
| 驱动是否被写成 Gate-L 前可开工？ | **未发现**；四仓顶层全写 post-Gate-E。但契约/规格正文“实现前只过 Gate-L”会造成误读（UD-05）。 |
| 驱动是否先于编辑器？ | **未发现**。全部 post-Gate-E；core/common 与 B0 并行、B0 属 S0/M1 的写法与 D497/Gate 行 47–48一致。 |
| UI 范围是否被扩大？ | **是**：未标注仅编辑器所需子集；把系统 U3 需要、Pure 复用写进 U2 基础控件/风险（UD-02）；U2 验收仍为统一编辑壳（UD-03）。 |
| 系统 UI 是否被误纳入首期？ | **未作为交付物纳入**；但 `APP` 规划 `:255` 把“系统 U3 真正需要”纳为 U2 控件依据（UD-02）。 |
| 嵌入式 UI 是否被误纳入首期？ | **未纳入**；顶层 post-Gate-E 正确，但正文明示 Gate-L-only 的语句使阶段不稳（UD-04）。 |
| 四驱动库归属/阶段是否统一？ | **归属统一、顶层阶段统一**；契约/规格/README 正文有 Gate-L-only 遗漏（UD-05），三仓 AGENTS 有坏引用（UD-07）。 |
| UI 三仓与库模式？ | 三仓分离、库模式不生成 driver/普通库不生成 UI，基本一致；现有 `supported_modes` 用词有风险（UD-10），系统 U3 残留见 UD-02。 |
| D98/D99 发布？ | 仓 AGENTS 正确；U1/U2 需求/规划仍为旧 tarball/源码包模型（UD-06）。 |
| 函数定位条？ | **缺失**（UD-01）；定稿规则文本本身另有残留（UD-11）。 |

### 2.2 问题计数

| 类别 | 数量 | 明细 |
|---|---|---|
| 范围文档问题 | 10 组 | P0 1（UD-01）；P1 5（UD-02–UD-06）；P2 4（UD-07–UD-10） |
| 定位条规范文本 | 1 组 | P2（UD-11，参照规则文件，不计入目标文档） |
| **合计** | **11 组** | **P0 1 / P1 5 / P2 5；最高 P0** |
| 另需裁决 | 1 项 | X-01 参照阶段冲突（不计入上表） |

## 3. 问题表

> 路径缩写见 §1.1。证据均取自本次只读快照；原文为短引，完整上下文见行号。按“问题组”计数，同一根因的多处位置合并为一行。

| ID | 级别 | 证据（文件:行；短引） | 冲突对象 | 建议修法 |
|---|---|---|---|---|
| **UD-01** | **P0** | `APP/docs/editor-ui-requirements.md:24,43`：控件需求只到 `MU-REQ-01..14`、基础能力只到 `MU-REQ-15..22`，全文无定位条章节；`APP/docs/Man应用ui库-开发规划清单.md:32,85` 与 `APP/README.md:5,32`、`APP/AGENTS.md:17` 的 P0/阶段范围只写 MU-REQ-01..22，无定位条；全仓检索“函数定位条/Function Locator Bar/定位条”无条目。 | D497 `19:4025-4026`：定位条是真正可复用组件、每个编辑器页面/模式必备，且明确“需补入编辑器设计文档与 `editor-ui-requirements.md`（MU-REQ）”；定稿规则全篇 `editor-scope...md:10-59`。 | 在 `editor-ui-requirements.md` 新增 §3.8.8 与 MU-REQ-23/24（建议方案见 §4），优先 P0；同步更新 U2/P0 清单、`01..24` 范围与验收；在编辑器设计文档补页面挂载/装配约束，不复制规则正文。 |
| **UD-02** | **P1** | `APP/AGENTS.md:13`：“阶段：Gate-E（U0–U2；U3–U5 按规划）”；`APP/docs/Man应用ui库-开发规划清单.md:32`：“本清单的 U1/U2 同时覆盖应用 + 编辑器 UI”；`:84`：“core 无 OS/文件/线程依赖（Pure 可复用）”；`:255`：“只做编辑器 E5 和系统 U3 真正需要的”；`:431`：“Pure UI 无法复用 man-ui”。均未标注 Gate-E 仅交付编辑器所需子集。 | D495–D497（`19:4007,4024-4026`）：Gate-E 只先交付编辑器所需 `Man应用ui库` 子集（U0–U2 + P0 MU-REQ）；纯应用/非编辑器能力与 U5 可后置；系统 UI 仍 Gate-S 后。`26.8.3:292-295`：ui-app 仅服务 app/编辑器、不服务系统/ISO；系统 UI 另仓、不链接应用 UI。 | 在 `APP` 的 AGENTS/规划顶部显著标注“Gate-E 首期=编辑器所需子集；纯应用 UI/U5、系统/Pure 复用后置，设计保留不删”；把 U2 基础控件中的“系统 U3 需要”删去/移出，风险表 `Pure 无法复用` 改为仅可移植性目标；保留完整应用 UI 设计但明确 post-Gate-E。 |
| **UD-03** | **P1** | `APP/docs/Man应用ui库-开发规划清单.md:285`：U2 验收“编辑器 mock 壳：左/中/右/底四区 + Tabs + 文本输入 + 菜单 + 状态栏”；`:451` 又以“编辑器 mock 壳…消费发布包”为完成项；`APP/docs/editor-ui-requirements.md:169` 却写“编辑器仓库只保留编辑器产品/工作台集成（布局/命令/功能/LSP/DAP 等）”。 | D497 `19:4025`：各开发路径页面独立设计/重写，不是“一套统一界面 + 隐藏/禁用按钮”；仅真正可复用组件/基础设施（明确含外壳/LSP/DAP/项目基础设施）可复用。D56/ED-52；26.8.3:297。 | 从 UI 库 U2 验收移除“四区编辑器工作台壳”；UI 库改为 MU-REQ 组件级离屏/最小宿主验收。若确需可复用外壳测试，移到编辑器产品层并明确“仅基础设施、不代表任何模式页面完成”，另补 EMB/DRV/LIB 各页面独立验收与禁止功能负例。 |
| **UD-04** | **P1** | **顶层正确**：`EMUI/README.md:3`、`EMUI/AGENTS.md:13`、`EMUI/docs/Man-ui-embedded-开发规划清单.md:5,17`、`EM-0..EM-4` 文件头均写 post-Gate-E。**正文相反**：`EMUI/README.md:39`“先设计契约、再在 Gate-L 后按语言 target/BSP 支持推进”；`plan:158`“Gate-L 后按 EM-0→EM-4 推进”；`EM-0:4,117,140`、`EM-1:130,153`、`EM-2:126,149`、`EM-3:167,190`、`EM-4:109,112,135` 均只列 Gate-L（或“实现前仍需 Gate-L/目标/BSP”“Gate-L/目标具备后”），未提 Gate-E 完成后。 | 同文件顶层 post-Gate-E 与 `EMUI/AGENTS.md:13`；D497 四驱动/嵌入 UI 后置与 Gate-E 前不写实现的现行顺序；`Man三环Gate清单.md:48`“不得在 Gate-E 前开工”。 | 全仓统一为“Gate-L 仅语言前置；实现须 **Gate-E 后**且目标/BSP/评审就绪”；README/规划/EM-0..4 的状态、验收门、下一步一并替换，保留“Gate-E 前只文档”表述。 |
| **UD-05** | **P1** | **顶层正确**：四仓 `README.md:3`、`AGENTS.md:13`、`DCORE/docs/驱动库-开发规划清单.md:5,183-191,223` 全部 post-Gate-E。**正文不完备/相反**：`DCORE/README.md:17`、`DCOMMON/README.md:17`、`DISO/README.md:17`、`DEMB/README.md:17` 只写“Gate-L 未过…实现随 Gate-L 驱动原语、GL-08/PlatformSpec、driver 模式与目标/BSP 支持推进”；`DCORE/docs/driver-core-contract.md:4,138`“实现前需过 Gate-L、GL-08/PlatformSpec、driver 模式与评审”；`DCORE/docs/mock-harness-spec.md:124`“实现前仍须过 Gate-L/GL-08 与 driver 模式”；`DCOMMON/docs/P0-driver-specs.md:4,155` 只写 Gate-L/“Gate-L 前不写实现”。 | 同上四仓 post-Gate-E 顶层；D497 顺序语言→编辑器→驱动库；Gate `:48`“不得在 Gate-E 前开工”；B0 归 Pure S0/M1、全部驱动 post-Gate-E。 | 契约定稿/规格/README 的开工条件统一改为“Gate-L 通过且 **Gate-E 完成后**，并满足 GL-08/PlatformSpec、driver 模式、目标/BSP 与评审”；ISO 两规范文档（`boot-required-drivers-spec.md`、`pure-driver-host-boundary.md`）已正确处保留并作为模板；不要只留 Gate-L 作为实现门槛。 |
| **UD-06** | **P1** | `APP/docs/Man应用ui库-开发规划清单.md:68`“先走 dev-latest/tarball + path+lock”；`:291`“当前先走 dev-latest/tarball + mans.lock”；`:399`“源码包/编译产物（按 D52 走 Release）”；`:433,451`“dev-latest tarball / tarball+lock”；`:105` 发布文档仍列 dev-latest；`APP/docs/editor-ui-requirements.md:64`“先 dev-latest/tarball + mans.lock”。 | `APP/AGENTS.md:18`：D98 单文件 `.manpkg`、D99 全量验证/模式强制。`19:721-731` D98 发布物为单文件 `.manpkg`、源码仓不存产物；`19:733-749` D99 当前无 `.manpkg`/验证器/registry；`19:949-960` D124 当前所有构建包仅本地/内部、不上传 Release/dev-latest。 | 改为：当前只内部归档，**不上传 Release/dev-latest**；发布物按 D98 单文件 `.manpkg`，消费前按 D99 全量/模式/目标验证；删除 tarball/源码包作为交付物的表述及 D52 直接套用到库发布的做法；`docs/release`、U2 验收、风险表同步。 |
| **UD-07** | **P2** | `DCOMMON/AGENTS.md:20`、`DISO/AGENTS.md:20`、`DEMB/AGENTS.md:20` 都把 `docs/驱动库-开发规划清单.md` 列为本仓规划，但三仓 `docs/` 无该文件（四仓总规划仅在 `DCORE/docs/`）；`DCOMMON/docs/P0-driver-specs.md:5` 还引用本仓 `docs/mock-harness-spec.md`（实际在 `DCORE/docs/`）。`EMUI/docs/Man-ui-embedded-开发规划清单.md:7`、`EMUI/docs/EM-0-contract.md:6` 写 `Man驱动核心库\docs\...`，该目录不存在（实际为 `驱动核心库`；同规划 `:160` 已用正确名）。`APP/docs/backend-contract.md:155`、`APP/docs/Man应用ui库-开发规划清单.md:136` 仍以编辑器 06 §3.5 为“编辑器侧 UI 需求/MVP 控件”来源；但 `EDITOR/06:3,204` 与 ED-52 明确规范副本已迁到 `APP/docs/editor-ui-requirements.md`（单一来源）。 | ED-52/单一来源；各 README 已使用正确路径（`DCOMMON/README.md:19`、`DISO/README.md:20`、`DEMB/README.md:18`、`EMUI/plan:160`）；实际目录/文件存在性由本次 `Test-Path` 核验（11:04）。 | 三仓 AGENTS 改为经核验的 `C:\Users\20823\Desktop\驱动核心库\docs\...` 或各自落盘副本；`P0-driver-specs` 的 mock 规格改指 `DCORE/docs`；`Man驱动核心库` 统一改 `驱动核心库`；`APP` 两处需求引用改到本仓 `editor-ui-requirements.md` §3.5/§3.8（06 仅作集成/历史上下文）。加一次全仓 Markdown 链接/路径检查。 |
| **UD-08** | **P2** | `PUREUI/README.md:13`：“系统 UI 的具体规划/启动时点待建立与确认”；同仓 `PUREUI/AGENTS.md:13`：“阶段：Gate-S 后 / P1–P4”；README 无独立规划文件。 | D497 `19:4024`：Pure/Gate-S 未提、按现行 Gate-S 不改；Gate `:47` Gate-E→Gate-S；26.7:247/252；AGENTS `:17` 同样写 Gate-S 后。 | README 改为“阶段=Gate-S 后/P1–P4；当前只有规划/契约，无实现/包”；如规划尚未建立，写“规划文件待建”并链接 AGENTS/26 章，不写“启动时点待确认”。 |
| **UD-09** | **P2** | `APP/docs/editor-ui-requirements.md:72` 将 §3.8.2–3.8.7 置于“编辑器专用控件”，但其中 `:105`（1 万行 diff 计算 ≤300ms/后台线程）、`:112`（RE2 子集）、`:135`（终端 PowerShell 探测顺序）、`:147`（禁止自建类型/作用域解析）、`:149-161`（状态栏字段固定顺序/交互）已包含产品算法、命令与集成语义；`:169` 又说编辑器仓库保留产品/工作台集成。 | D56/ED-52：UI 库=编辑器 UI 需求/专用控件；编辑器仓库=产品/工作台集成；D497 `19:4025` 页面/功能边界；`APP/plan:40` UI 库不负责编辑器功能。 | 在 §3.8 增加逐项归属声明：UI 库交付控件面/交互/服务接口；编辑器产品层交付 diff/search 算法、终端 shell、LSP 数据源、命令、状态栏字段贡献与各模式功能开关/页面装配。纯产品规则移编辑器文档，保留交叉引用；不要将产品逻辑写成 UI 库验收。 |
| **UD-10** | **P2** | `APP/AGENTS.md:16`：“`kind=ui-app`，`supported_modes` 仅应用/编辑器”；`PUREUI/AGENTS.md:16`：“`kind=ui-system`，`supported_modes` 仅 ISO/Pure”。 | `26.8.4:306-308`：ui-app 仅 `app`、ui-system 仅 `iso`、ui-embedded 仅 `embedded`；五模式集合无 `editor`/`Pure` 令牌；26.8.3:292-297 也把编辑器视为 app 消费者。 | 字段值改为 `supported_modes=["app"]`（ui-app）与 `["iso"]`（ui-system）；在说明文字写“服务应用+编辑器”“服务系统/Pure”，不要把消费方写成 mode。避免包验证器/库模式按非法模式拒绝。 |
| **UD-11** | **P2** | `LANG/docs/l9.5/editor-scope-and-function-locator-bar-2026-12-27.md:53`：“**仅剩假设**：独立窗口开启时左键色块=滚动+高亮但不关窗；普通悬停浮窗仍左键关闭；若不对请纠正。”但同文件 `:41`、`:51` 与 D338（`19:2727`）已确认“左键色块不关闭独立窗口”，`:26` 也写左键点击色块/他处立即关闭悬停浮窗。另 `:16` 明确“右键固定窗口是否跨页保留待确认；默认切页关闭”，`:45` 拦截系统右键菜单仍是设计假设。 | D338 的已确认结论；D497 `:4026` 的定稿规则；同文件 §2.6。 | 清理 `:53` 为“无此残留假设”，把左键不关独立窗口/普通悬停左键关闭写成已确认；把“跨页保留”“系统右键菜单拦截”保留为显式待确认项（见 X-02/X-03）；随后再把规则转写进 MU-REQ，避免把已确认项误写成假设。 |

## 4. 函数定位条建议

### 4.1 核实结论

- **在 UI 单一来源中确实缺失。** `editor-ui-requirements.md` 只有 MU-REQ-01..14（控件）与 15..22（基础能力）；没有“函数定位条/Function Locator Bar/定位条”条目；计划清单 `:32,85`、README `:5,32`、AGENTS `:17` 的 P0 范围也无它。`README.md:32` 对编辑器 UI 的列举止于 Dock/Split/…/A11y，无定位条。
- 编辑器仓 `*.md` 亦无命中（本次只读检索）；D497 明确还须补编辑器设计文档。本报告只给 UI 库单一来源建议，不代替编辑器审阅。
- D497 将其归为**真正可复用的组件**，并明确要求作为 **MU-REQ** 补入 —— 因此不能只写成“编辑器产品层自行实现、UI 库不管”，也不能把它做成通用基础控件或统一页面壳。

### 4.2 归属判断（D56/ED-52 边界）

**推荐分类：编辑器专用、可复用的复合 UI 控件（UI 库）+ 页面装配/数据联动（编辑器产品层）。**

| 层 | 归属/应负责 | 不应负责 |
|---|---|---|
| UI 库（`Man应用ui库`，MU-REQ-23/24） | 定位条轨道与色块绘制、点击/悬停命中、0.5s 悬停延时与浮窗显示、左键/右键意图事件、自身滚动；只读预览面的显示、纵向滚动、内容实时替换、关闭按钮/Esc 的关闭请求、几何 hook。 | 解析 Man 源码/AST、生成 fn 列表、计算当前 fn、决定声明行高亮、驱动编辑器滚动/光标、知道开发模式、组装页面、创建/置顶系统窗口、维护跨页业务状态。 |
| 编辑器产品/工作台 | 从当前代码页抽取 `fn` 声明（顺序、声明行、起止行）、稳定 `FnId`、编辑/改名/删除时增量更新；由视口顶部首可见行算当前 fn（嵌套取最内层）；把当前 fn 映射为声明行整行背景并处理声明行不可见；接收左键意图后滚动居中且不改光标/选区/语法色；右键时创建/更新独立只读系统窗口（置顶、移动/缩放、失焦不关、关闭序列、几何记忆）；处理标签页状态、切页关闭、~100ms 刷新节流；把定位条挂到每个编辑器页面。 | 复制控件源码、重写第二套定位条控件/浮窗/预览 UI；让 UI 库反向依赖编辑器模型。 |

**为什么不是纯产品层：** D497 明说它是可复用组件且要 MU-REQ；D56/ED-52 把编辑器专用控件归 UI 库，且 UI 三路径页面必须一致具备相同交互，做成 UI 库复合控件可避免三套实现。
**为什么不能把产品逻辑塞进 UI 库：** fn 扫描、当前 fn、代码区滚动/行高亮、模式/标签页/页面装配、独立窗口生命周期都属于编辑器当前代码页状态，必须留在编辑器；UI 库只吃调用方给的 `FnMark[]`、active id 和预览文本。建议把这一归属表直接写入新 §3.8.8，与 UD-09 的 §3.8 归属清理一致。

### 4.3 建议新增两条 MU-REQ（编号接 22；均为建议草案，名称/签名非冻结 ABI）

> 若 Lead 只愿增加一个编号，可把 24 作为 23 的子能力（23a 定位条、23b 只读预览面）；但不建议把独立窗口生命周期塞进控件。两项均建议 **P0**，因为 D497 要求每个编辑器页面/模式必备且首期三路径页面都要有。

| 编号 | 控件 | API 形态（建议） | 必须的事件 | 约束/验收要点 | 优先级 |
|---|---|---|---|---|---|
| **MU-REQ-23** | **函数定位条** `ui::editor::FunctionLocatorBar` | `FnMark { id: FnId, decl_line: u32, start_line: u32, end_line: u32 }`；`set_marks(&[FnMark], active: Option<FnId>)`；`set_active(Option<FnId>)`；`ensure_visible(FnId)`；`hit_test(Point) -> LocatorHit`；`show_hover_preview(FnId, text_ref)`；`close_hover()`。**不接收源码路径/编辑器 AST/模式参数**；预览文本由编辑器提供，借用/arena 快照，控件不长期拥有源码。 | `fn_navigate{fn_id}`（左键；控件先关悬停浮窗；本身不滚代码、不关独立窗口）；`fn_preview_request{fn_id, mode: Hover/Window, anchor}`（悬停 0.5s 或右键；由编辑器供文本/开窗）；`fn_preview_dismissed{fn_id, reason}`（悬停浮窗关闭）。 | 只显示橙色色块+小间隙，无文字/图标/编号；一 `fn` 一块；顺序严格按调用方给的 marks（编辑器负责源码从上到下扫描；a/c/b 例）；块高按 `end_line-start_line+1`，有下限/上限，短函数取下限；块多时定位条自身可滚；仅绘制可视块；空模型安全；模型/active 变化实时更新；不读/不改代码；右键不触发代码滚动。**事件/文本/焦点在控件内模拟验收；不解析 `.man`**。 | **P0** |
| **MU-REQ-24** | **函数只读预览面** `ui::editor::FunctionPreviewPane`（悬停浮窗与独立窗口共用） | `set_mode(Hover/Window)`；`set_content(text_ref, revision)`；`update_content(text_ref, revision)`（保持/夹紧滚动）；`scroll_by(dy)`；`close(reason)`；几何 hook `restore_geometry(rect)` / `geometry()`。窗口宿主由编辑器/平台创建并嵌入本控件；控件不负责创建/置顶/记住窗口。 | `preview_close_requested{reason}`（关闭按钮/Esc）；`preview_geometry_changed{rect}`（可选，供产品层持久化）；`preview_scroll_changed{offset}`（可选）。 | 只读，不可编辑；`Window` 模式可上下滚、保持滚动位置，内容实时替换（~100ms 节流由编辑器施加）不跳/尽量夹紧；`Hover` 模式不可滚动、不可移入；浮窗在块正左边、边缘夹紧；关闭按钮/Esc 发出关闭请求；无内容时安全；不解析/不持有编辑器模型；独立窗口的“失焦不关/左键不关/右键他块切换/置顶/移动缩放/几何记忆”由产品层验收（规则见 §4.5）。 | **P0** |

**边界补充：**
- 左键后“滚动到 `fn` 名称行居中 + 只高亮声明行整行背景 + 不改光标/选区/文本”是编辑器产品层对 `fn_navigate` 的处理，不放进 MU-REQ-23 的控件 API；UI 库只保证发出事件、关闭悬停浮窗、不关独立窗口。
- 悬停 0.5s 的计时/开关、浮窗位置夹紧在控件内；右键请求独立窗口只发意图，窗口宿主与焦点行为归编辑器。
- 性能：定稿规则未给像素/延迟数字；建议在 Gate-E 契约中定硬预算，至少要求扫描/更新不阻塞输入与代码滚动、仅实例化可视色块/块滚动 60fps 目标。不要把未定数字写成既定验收。

### 4.4 编辑器产品层必须补的规范（不是新的 UI 控件 MU-REQ）

D497 要求补入编辑器设计文档；建议在编辑器页面设计/验收中增加“每页挂载 + 联动”条款，只引用 MU-REQ，不重抄视觉规则：

1. **每页必备**：首期 EMB/DRV/LIB 的每个**有当前代码页**的编辑器页面都必须挂载；以后每个模式页面同样；不得隐藏/灰掉/以别的控件替代。项目中心等无代码页是否属于“每个编辑器页面”需明确（见 X-02）。
2. **数据模型**：按当前代码页从上到下扫描所有 `fn`（含嵌套，不按层级分组；a 内 c 在 b 上 → a、c、b）；一块一 `fn`；改名/删除/新增实时更新；稳定 `FnId` 跨编辑不漂移。
3. **当前 fn**：可视区最上面那条代码行所属 `fn`，嵌套取最内；滚出所有函数则无；色块同步高亮；**只高亮当前 fn 的 `fn` 声明行整行背景**，声明行不在可视区则无行背景；不整段函数体、不改代码文字/语法色、不选中、不光标。
4. **左键**：立即关悬停浮窗 → 代码滚到 `fn` 名称行、默认居中/边界夹紧 → 高亮声明行；不移动光标、不选中、不编辑；独立窗口不关闭。
5. **悬停**：0.5s 只读浮窗，块正左/视口内收敛；离开块/切块立即关，切新块重新等 0.5s；不可滚动、不可移入；左键块/他处立即关。
6. **右键**：不滚代码；打开/切换到该 fn 的**独立系统只读窗口**（单实例；可移动/缩放/关闭；始终在编辑器上；失焦不关；只能看+上下滚；窗口关闭按钮/Esc/右键其他块关闭；左键块不关；点编辑器/别处不关；记忆上次位置/大小；实时刷新约 100ms/帧）；右键应拦截系统右键菜单（设计假设，Gate-E 验证）。
7. **多标签/多页**：每页独立列表和定位条滚动位置；切页更新定位条并关普通浮窗；固定窗口跨页保留否待确认（默认切页关闭，见 X-02）。
8. **删除/改名/空页**：删除 fn 关对应窗口；改名更新内容/块；空页无块安全；无 fn 不报错。
9. **模式/页面边界**：页面独立设计；定位条不能成为把 ISO 打包等无关功能带进 EMB/DRV/LIB 的借口；每个模式页面单独验收“定位条在 + 禁止功能不存在（非隐藏/禁用）”。

### 4.5 验收分层（建议直接纳入 Gate-E）

**A. UI 控件级（离屏/最小宿主，喂合成 `FnMark[]` 与文本，不加载真实源码）**
- 视觉：只橙块+间隙、无文字/图标/编号；一 fn 一块；高度随行数、min/max、短函数下限；超出后定位条自身可滚。
- 顺序/更新：按 marks 顺序（a,c,b 例）；增/删/改名更新；active 高亮同步；空模型/空页不崩。
- 悬停：0.5s 延时；块正左/视口边夹紧；离开/切块/左键/他处关闭；切新块重新计时；不可滚/不可移入。
- 左键：发出 `fn_navigate`，先关悬停；不滚动代码/不改模型；不关独立窗口（由产品层测试）。
- 右键：发出 `fn_preview_request{mode=Window}`；不滚代码；无系统右键菜单泄漏（控件范围内或产品验证）。
- 预览面：只读、不可编辑；Window 纵向滚动；Hover 不可滚；内容实时替换保持/夹紧滚动；关闭按钮/Esc 发关闭请求；几何 hook 可恢复。
- 架构负例：UI 库/控件测试不读 `.man` 文件、不依赖编辑器 AST/模式枚举；`rg`/源码扫描无 `fn` 扫描逻辑。

**B. 编辑器页面级（真实当前代码页/编辑模型）**
- EMB/DRV/LIB 首期每页（以及后续各模式页）都有定位条；无页面缺失、隐藏、灰禁或替换实现；项目中心/无代码页按裁决明确排除或包含。
- 顺序 a,c,b（嵌套/位置变化）；当前 fn（顶部行/嵌套最内/声明行可见性）；色块与声明行整行背景同步；不改文字/选区/光标/语法色；无代码文本。
- 左键居中+夹紧、高亮、只导航；悬停各关闭条件；右键独立窗口全部已确认行为；删除/改名/空页/长函数；多标签/切页/实时刷新/节流；几何记忆。
- 每种模式的禁止功能负例：EMB 无 ISO 打包/系统 UI，DRV 无任何 UI/应用/ISO 打包，LIB 无可执行/运行应用入口；不得仅用禁用/隐藏充数；定位条必须在。
- 证据绑定版本/页面/命令；不得用静态截图/假页面冒充。

### 4.6 应补文件（按优先级；本次未改）

1. **`APP/docs/editor-ui-requirements.md`**：新增 §3.8.8“函数定位条（含只读预览面）”、MU-REQ-23/24 两行、控件 API/事件/约束/优先级与 §4.5A 验收；更新 `:24`、`:43` 的条目范围到 01..24；在 §C 声明“UI 库只交付控件面，编辑器产品层负责模型/装配/代码区联动”；与 UD-09 归属表一并落。
2. **`APP/docs/Man应用ui库-开发规划清单.md`**：`:32` 的 MU-REQ 范围、`:19` 和 `:85` 的 P0 清单/编辑器专用控件列表加入 MU-REQ-23/24；`:285` 的 U2 验收替换为控件级测试（不要保留统一四区壳）；§6.6/§13 验收补“定位条每条路径页面必有”的引用；同步改 UD-02/06。
3. **`APP/README.md`、`APP/AGENTS.md`**：`:5/:32` 的 P0/编辑器 UI 清单加入定位条；`AGENTS:17` 的 U2/P0 范围同步；AGENTS/README 顶部补 D497 的“仅编辑器所需子集”边界与 HOLD/Gate 现状（与 UD-02 一并）。
4. **编辑器设计文档（由编辑器 owner 补）**：在 `EDITOR/设计文档/26-...md`（或新的逐模式页面规范）写“每页挂载 + 页面独立 + 模式禁止功能”条款；在 `24-Gate-E验收清单.md` 或相应 Gate-E 验收补逐模式页面证据；只引用 MU-REQ/定稿规则，不复制 UI 行为正文。当前编辑器 `*.md` 检索无定位条，D497 已明确指出需补。
5. **规则文本清理**：`editor-scope...md:53` 去掉与 D338 冲突的“仅剩假设”，`:16` 跨页保留由用户确认后写入；`19` D497 的“优先级/P0 归属”在 Lead 决定后补一句即可。**不新增第三份规则副本**；`editor-ui-requirements.md` 仍是编辑器 UI 需求单一来源。

## 5. 跨仓引用清单

> “状态”为本次只读路径/内容核对；引用存在不代表已审全文。

| # | 引用/被引用 | 状态 | 备注 |
|---|---|---|---|
| R1 | `LANG/设计文档/19` §5.321 D497（`:4020-4028`） | 已核对 | 最新权威；2027-01-01 已落盘；指出定位条补 MU-REQ、页面独立重写、四驱动后置。 |
| R2 | `LANG/设计文档/19` §5.151–5.163（`:2621-2729`）D326/D328/D331/D334/D336/D338 | 已核对 | 定位条定稿史；D326 `:2624` 仍记“E0–E5 验收口径与三模式首期关系待 Gate-E 前明确”。 |
| R3 | `LANG/docs/l9.5/editor-scope-and-function-locator-bar-2026-12-27.md` | 存在、已读 | §2–§3 规则；存在 UD-11 文本残留及 X-02/X-03 待确认。 |
| R4 | `LANG/规划清单/Man三环Gate清单.md` §0.3（`:45-48`） | 已核对 | Gate-E 只 HUB/LIB；DM-EMB/DM-DRV 后置；与 D497 首期 EMB/DRV 叙述有 X-01 阶段冲突。 |
| R5 | `EDITOR/设计文档/26-项目中心与五种开发模式.md` §26.7（`:243-252`）、§26.8（`:264-373`） | 相关段已读 | DM-EMB/DM-DRV=Gate-E 后（`:245-246`）；DM-LIB=随 Gate-E（`:243`）；26.8.3 归属/26.8.4 kind 表支持 UD-02/UD-10；26.8 “兼容/移植”不在本次范围。 |
| R6 | `EDITOR/设计文档/06-UI框架与man-ui集成.md` §3.5/§3.8 | 存在、相关段已读 | ED-52 已声明规范副本迁到 `APP/docs/editor-ui-requirements.md`（`:3,204`）；但 `APP/backend-contract.md:155`、`APP/plan:136` 仍以 06 为需求源（UD-07）。 |
| R7 | `Pure系统开发/设计文档/02-驱动模型与ABI.md`、`03-构建、镜像与调试链.md`、`系统设计路径.md` | **存在**（仅核存在） | `DCORE`/`DISO` 引用路径有效；未在本审阅中核对其内容一致性。 |
| R8 | `DCORE/docs/驱动库-开发规划清单.md` | 存在 | 四仓总规划唯一所在；`DCOMMON`/`DISO`/`DEMB` 的 AGENTS 把它写成各自 `docs/` 内文件（UD-07）。 |
| R9 | `DCORE/docs/mock-harness-spec.md` | 存在 | 仅 `DCORE/docs`；`DCOMMON/docs/P0-driver-specs.md:5` 的 `docs/mock-harness-spec.md` 指错仓（UD-07）。 |
| R10 | `EMUI` 的 `Man驱动核心库\docs\...`（plan:7、EM-0:6） | **不存在** | 实际本地目录/仓库为 `驱动核心库`；EMUI plan:160 使用正确名（UD-07）。 |
| R11 | `LANG/设计文档/19` D98/D99/D124（`:721-749,949-960`）；`APP/AGENTS.md:18` | 已核对 | D98 `.manpkg`/D99 验证/发布冻结；`APP` 规划/需求仍 tarball/源码包（UD-06）。 |
| R12 | `APP/docs/editor-ui-requirements.md`（D56/ED-52 单一来源） | 存在、已读 | 缺定位条（UD-01）；`APP/README.md:14,24`、`APP/plan:10` 均确认其为单一来源；`APP/README.md:32`/`AGENTS.md:12` 的编辑器 UI 列举需补。 |
| R13 | 编辑器仓全部 `*.md` 的定位条检索 | **0 命中** | D497 要求补编辑器设计文档；编辑器侧由对应审阅/owner 补，UI 侧负责 MU-REQ。 |
| R14 | `LANG/AGENTS.md` 现行 HOLD/D497（`:3,45`） | 已读 | HOLD 未解除；目标仓只读/不实现；不以 HOLD 为问题。 |
| R15 | `EMUI` 的 `Man-ui-embedded` 规划、EM-0..4；`DISO` 的 boot/host 两规格 | 已核对 | 顶层阶段正确；正文 Gate-L-only 为 UD-04/05；UD-07 的坏路径已列。 |

## 6. 需用户裁决项

| ID | 事项 | 证据 | 建议/影响 |
|---|---|---|---|
| **X-01** | **首期 EMB/DRV/LIB 页面是否在 Gate-E 内交付/验收？** | D497 `19:4024`“编辑器属 Gate-E…首期 EMB/DRV/LIB + 项目中心”；D326 `19:2623-2624`；现行 Gate `:46`“DM-HUB/DM-LIB 随 Gate-E；DM-APP/DM-EMB/DM-DRV/DM-ISO 后置”；26.7 `:243-249` 把 DM-EMB/DM-DRV 列为 Gate-E 后；D326 明言 E0–E5 验收与三模式首期关系“待 Gate-E 前明确”。 | 三选一并同步 Gate/26.7/19：A) Gate-E 就交付/验收 EMB/DRV/LIB 页面 → 修改 Gate `:46`、26.7 `:245-249` 的 DM-EMB/DM-DRV 阶段及可能的前置（目标/BSP/驱动）；B) Gate-E 仅 HUB/LIB，EMB/DRV 仍 post-Gate-E → 在 D497/D326 明说“首期”是 post-Gate-E 的编辑器内部顺序；C) Gate-E 做 EMB/DRV 页面壳、DM 完整验收后置 → 明确“页面可用”与 DM 完成不混算。未裁决前，UI/驱动文档不得把 EMB/DRV 首期页面写成 Gate-E 的可验收交付。 |
| **X-02** | “每个编辑器页面/模式”是否包括项目中心和无代码页？固定窗口切标签页是否保留？ | D497 `19:4026`“每个编辑器页面/模式都必须有”；D326 `:2623` 项目中心为入口；定稿规则 `:12`“代码区旁/当前代码页”；`:16` 跨页保留待确认、默认切页关闭。 | 建议：定位条适用于**各开发路径的代码编辑页面**；项目中心/纯无代码页面不挂（否则无 fn 可示）。跨页固定窗口由用户确认：默认切页关闭已写，若保留则须给例外；无论哪种都写进 MU-REQ-24/页面验收。 |
| **X-03** | 定位条未定细节：键盘/无障碍、min/max 像素、长函数悬停裁切、右键菜单拦截确认。 | 定稿规则 `:14` 高度只定按行数+min/max，无像素值；`:45` 右键拦截系统菜单为“设计假设”；全文无键盘交互/a11y 细则；`:59` 只列长函数滚动验收；D497 无新增细则。 | 作为 Gate-E 契约阻塞前必须补的细节：U2 最小 a11y 是否要求键盘定位/选中/打开窗口；min/max 像素；长函数在不可滚动 Hover 中如何显示/裁切；右键菜单拦截在 Win/Linux 实测。无需现在改语言/UI 结构，但不得把未定项当已验收。 |
| **X-04** | 定位条 P0 的排期归属：E0 起跑线 vs 各页面验收。 | `APP/plan:19,85` 以 U0–U2+P0 MU-REQ 为 E0 起跑线；D497 `:4026` 要求每页必有；当前 Gate `:46` E0–E5 与首期页面关系本身待 X-01。 | 建议 MU-REQ-23/24 列为 P0 组件（U2 交付），但编辑器“每页挂载/联动”验收绑定到各首期页面（X-01 定后）而不是把 E0 起跑线悄然扩大；若 Lead 要 E0 即验收一页，则需把定位条纳入该页 E0 验收。请在修订时写清，不接受“后续再补”。 |
| **X-05** | `editor-ui-requirements.md` 中 §3.8.2–3.8.7 的产品算法/功能规则保留还是迁移？ | UD-09 证据（diff/search/终端/大纲/状态栏固定顺序等产品语义）与 D56/ED-52、D497 页面功能边界。 | 建议不整段迁移、但**逐项标注归属**：UI 控件面留 UI 库，产品算法/数据源/命令/页面模式开关写编辑器产品文档；由 Lead 与编辑器 owner 确认。否则定位条新增后，同类边界会继续把产品逻辑注入 UI 库。 |

**建议处理顺序（供 Lead 汇总）：** 先裁 X-01（决定 Gate-E 验收边界）→ 修 UD-01（补定位条 MU-REQ，P0）→ 修 UD-02/03（UI 范围与统一壳）→ 修 UD-04/05/06（阶段/发布）→ 清理 UD-07–UD-11 与 X-02–X-05。所有修法都应以 D497 为最新用户指令；若 D497 与现行 Gate/26.7 的 X-01 冲突无法由文本解释，请先形成明确 D 记录，再回写 Gate/26.7/UI/驱动文档，避免多个“现行”同时存在。
