# Man-ui-embedded（嵌入式 UI 库）开发规划清单

> 位置：`C:\Users\20823\Desktop\Man-ui-embedded-开发规划清单.md`（镜像 `Man语言开发\workspace\design\ui\`）
> 版本：v0.1（2026-12-19，嵌入式 UI 仓建立后的第一版规划）
> 状态：**设计/规划，未实现**；Gate-L 未过，按 D72 不写实现。
> 仓库：`H-ATK/Man-ui-embedded`（本地 `C:\Users\20823\Desktop\embedded系统ui库`，SSH 别名 `gh-man-ui-embedded`）。
> 依据：编辑器 `26-项目中心与五种开发模式.md`（26.8/26.8.7，ED-49/ED-50）、UI 三仓拆分（应用/系统/嵌入式）、`Man应用ui库-开发规划清单.md`（仅作应用 UI 边界参考）、`Man驱动库-开发规划清单.md`、`Pure系统设计文档`（不由 Pure 消费）。
> 用户决定（2026-12-19）：UI 三仓——应用 UI `Man-ui-application`、系统 UI `Man-ui-pure-system`、**嵌入式 UI `Man-ui-embedded`**；本仓只做嵌入式，不建 `Man-ui-library`，不预建 `Man-ui-core`。
> EM-4 计划（2026-12-19）：`embedded系统ui库/docs/EM-4-sample-acceptance-budget-plan.md`（样例/验收/预算/证据）；未实现。
> EM-3 草案（2026-12-19）：`embedded系统ui库/docs/EM-3-board-backend-target-contract.md`（Display/Input/Time backend、BSP/驱动边界、目标矩阵）；未实现/未冻结 ABI。
> EM-2 草案（2026-12-19）：`embedded系统ui库/docs/EM-2-hmi-widget-input-contract.md`（HMI/控件/输入/焦点/布局）；未实现/未冻结 ABI。
> EM-1 草案（2026-12-19）：`embedded系统ui库/docs/EM-1-canvas-displaylist-contract.md`（Canvas/DisplayList/裁剪/文本/图像/脏区）；未实现/未冻结 ABI。
> EM-0 草案（2026-12-19）：`embedded系统ui库/docs/EM-0-contract.md`（数据模型/Canvas/DisplayList/backend/headless）；未实现、未冻结 ABI。

---

## 1. 定位与边界

**定位**：给嵌入式开发（MCU / SBC / HMI）用的**轻量显示、2D Canvas/DisplayList、基础界面与输入库**；可被嵌入式固件/设备项目消费。

**只做**

- 嵌入式 UI core：显示抽象、2D Canvas/DisplayList、基础布局/控件（简单 HMI）、输入事件、最小文本/字体；
- 提供 portable/no_std 的 UI 核心 + 可替换的板级 backend；
- 为嵌入式项目提供可测试、可预算（内存/帧时间）、无隐藏分配/线程的 UI 层。

**不做（硬边界）**

- 不是应用 UI（`Man-ui-application`）：不服务编辑器/Pure 应用；不复制其源码；
- 不是系统 UI/桌面（`Man-ui-pure-system`）：无窗口管理器、无合成器、无桌面壳、无多窗口、无 system UI/AppReg；
- 不依赖 Pure App SDK/Host API/系统服务；不服务 Pure 应用；
- 不写驱动/BSP/启动/时钟/pinmux：显示/触摸/按键/帧缓冲等硬件访问全部走嵌入式 BSP/board backend；
- 不使用 Rust/TS/WebView 作为产品实现；不用 WebView/Electron；
- 不实现通用浏览器/办公/游戏引擎/完整无障碍/应用商店/AI；
- 不建 `Man-ui-library`；不把 `Man-ui-embedded` 当通用库目录；`Man-ui-core` 共享纯核心未建、按需另议。

**模式/库类型**

- 编辑器：`embedded` 模式；`kind=ui-embedded`；`supported_modes=["embedded"]`；
- 仅 `embedded` 模式消费；ISO/应用/驱动/库模式不得依赖；`driver` 模式无 UI；
- 独立 semver/发布；三 UI 仓不复制、不互相依赖；共享纯几何/Canvas 需以后显式建 `Man-ui-core` 或协议，当前不假定共用；
- BSP/板级：显示接口、触摸/按键/编码器、帧缓冲、DMA/刷新时序；由嵌入式项目/BSP 提供 backend。

## 2. 目标与非目标

**目标**

- 最小内存/可预测帧时间；无隐藏 GC/线程/分配；适合无 MMU、有限 RAM/Flash 的 MCU/SBC；
- 在一个小屏幕上完成基本 HMI：文本/标签、按钮、列表/菜单、滑动/触摸/按键、简单动画；
- 核心与 backend 解耦；同一 core 可在 mock/QEMU/真实板卡上测试；
- 与 `Man-driver-embedded`/`Man-driver-common` 边界清晰：驱动管设备/寄存器，UI 管绘制/事件/控件；
- 为后续嵌入式 UI 扩展（主题、字体、多语言、图形）留接口，但不提前过度设计。

**非目标**

- 不追桌面级窗口/合成器/GPU/3D/视频播放/WebView；
- 不做完整 Unicode shaping/排版（先最小 ASCII/必要字形；CJK 后按目标决定）；
- 不承诺跨所有 MCU/SBC；先选定目标/MCU/SBC，再扩展；
- 不做安全性/权限/AppReg（属于 Pure）；嵌入式 UI 不授予权限、不访问受保护资源；
- 不做“一套 UI 同时跑应用/系统/嵌入式”；三仓独立。

## 3. 架构与包结构（目标）

```text
Man-ui-embedded/
  core/             # 几何/事件/布局/Canvas/DisplayList/绘制命令（portable/no_std）
  widgets/          # 基础 HMI 控件：label/button/list/slider/text input 等（按需）
  text/             # 最小位图字体/文本行；Unicode 子集与 shaping 后置
  backend/          # 抽象接口：Display/Input/Timer/Flush（由 BSP/board 实现）
  mocks/            # headless/mock display/input/time（测试）
  tests/            # 单元/快照/交互/预算测试
  examples/         # HMI 小样例（后续，不早于 Gate-L）
  docs/             # backend 契约/内存与帧预算/控件清单
```

- 依赖方向：`widgets → core/text`；`core/text` 不依赖 OS/驱动/UI；`backend` 由 BSP 实现；UI 不直接读寄存器/MMIO；
- 无隐藏分配：默认固定缓冲/调用方提供 arena/allocator；若使用 alloc，必须显式 feature/预算（目标待定）；不创建线程/隐藏锁；事件循环/时基由调用方驱动；
- 绘制：DisplayList → Canvas/backend 光栅化；支持双缓冲/部分刷新/脏区（按目标/后端）；
- backend 契约（目标）：
  - `Display`：尺寸、像素格式（RGB565/RGB888/单色，按目标）、flush/翻页、刷新完成/异步回调、DMA 句柄（可选）；
  - `Input`：触摸/按键/编码器/GPIO 事件；时间戳；队列/去抖由 backend/调用方；
  - `Time`：帧时钟/定时器（由调用方/backend）；UI 不持有隐藏线程；
  - 错误：返回 `Result`；不 panic 吞错；显示失败/输入溢出可见；
- 内存/帧预算：每控件/DisplayList/Canvas 的 RAM/Flash 目标后续按板卡定；不写死数字，但必须有可测预算；
- 无 MMU 也可运行（core/widgets 不使用虚拟内存/动态链接）；需要 `core/no_std`；
- 安全：core 默认安全；unsafe 只在 backend/硬件边界并审计；不越界绘制/不读越界事件；无权限/机密概念。

## 4. 功能范围与优先级

| 批次 | 内容 | 说明 |
|---|---|---|
| **EM-0 契约/骨架**（先） | UI core 数据模型、DisplayList/Canvas、backend 接口、mock/headless；无具体控件 | 对应 26.8 的 `ui-embedded` 类型；不写实现直到 Gate-L |
| **EM-1 核心绘制** | 几何/事件/Clip/Canvas 2D（线/矩形/圆/文本/图像位图可选）、脏区/双缓冲；基础动画 | 与 app UI 的 U1 不共享源码；纯 core 是否共享另议 |
| **EM-2 基础 HMI** | label/button/list/menu、简单布局、触摸/按键/编码器输入、最小文本；简单主题 token | 不做窗口管理/桌面 |
| **EM-3 板级 backend 与目标** | 选定 MCU/SBC + 显示/触摸/按键 backend；QEMU/板级测试；内存/帧预算 | BSP 在项目/板级；本仓提供 backend trait + 示例 backend |
| **EM-4 验收/样例** | 第一方 HMI 示例、测试矩阵、文档、性能证据 | 不宣称“通用 UI/桌面” |

- 输入类型：触摸、按键、编码器/方向键、GPIO 事件；不保证所有类型都有；
- 图形：2D Canvas/DisplayList；无 3D/GPU 必需；DMA/GPU 刷新由 backend 决定；
- 文本：位图字体/最小字符集先行；CJK/Unicode shaping 后置；不做完整排版引擎；
- 主题：最小 token；不做桌面主题/皮肤市场；
- 不提供多窗口/桌面/合成器；一个设备/屏幕的 HMI 场景。

## 5. 依赖、模式与消费

| 项 | 规则 |
|---|---|
| 模式 | 仅 `embedded`；`kind=ui-embedded`；不进入 app/iso/driver/lib 依赖 |
| 语言前置 | Gate-L；U 轨与嵌入式目标支持；不依赖 Pure Gate-S；不依赖纯 host std（core 无 OS） |
| 驱动/BSP | 显示/触摸/按键/帧缓冲由 BSP/board 实现或经 `Man-driver-embedded`/common 驱动；**BSP 不写入 UI 库**；UI 不直接 MMIO |
| 驱动模式 | 无 UI；驱动库不依赖本仓 |
| 应用/系统 UI | 三仓互不依赖、不复制；应用 UI 只 app；系统 UI 只 ISO；本仓只 embedded |
| Pure | 不消费；不依赖 Pure App SDK/Host API/系统服务 |
| 共享 core | 纯几何/Canvas 是否与应用/系统 UI 共用 `Man-ui-core` 后续另定；当前不预建、不复制；窗口/主题/控件/合成器策略不共享 |
| 库开发模式 | 可打开/构建官方 UI 库特殊项目，但普通库不生成 UI；本仓不是通用库 |

## 6. 测试、性能与安全

- **测试层**：
  - L0 headless/mock：Canvas/DisplayList/控件/输入/布局/脏区；固定缓冲；无硬件；
  - L1 QEMU：可用的显示/输入模拟；帧循环/刷新/输入；
  - L2 板级：开发板/MCU/SBC；显示/触摸/按键；刷新/帧时间/RAM/Flash；按需，不默认破坏性；
  - 负例：越界绘制/尺寸为 0/溢出/输入队列满/backend 错误/刷新失败；不得 panic 吞错/静默丢帧；
  - 预算：帧时间、RAM/Flash、刷新/拷贝；按目标测量；证据绑定版本/板卡/命令；
  - 测试纪律：超时/看门狗；超时/退出清理进程；不 detach；不伪造。
- **安全/稳健**：core 默认安全；unsafe 只在 backend 并审计；不隐藏分配/线程/锁；不直接访问硬件资源；显示/输入无权限提升；无 UI 安全边界之外的东西。
- **无 UI 依赖**：不依赖 app UI/system UI；不依赖驱动内部；不使用 Rust/TS/WebView 产品实现。

## 7. 验收（目标）

- 仓库 AGENTS/README/本规划；`kind`/`supported_modes`/模式负例；
- EM-0 契约/headless；EM-1 Canvas/DisplayList；EM-2 基础 HMI/输入；EM-3 至少一个目标 backend/板级或 QEMU；EM-4 测试/预算/样例/文档；
- 不依赖 app/system UI、Pure、驱动内部、BSP 源码；
- 通过 `embedded` 模式消费/构建；无应用/系统/桌面能力；
- 不能用“只画一个矩形/只编译/静态假页面”冒充 HMI 完成；证据需命令/板卡/日志/预算；
- 未过 Gate-L 前只设计/契约，不写实现；实现后必须逐项验收。

## 8. 开放问题（先设计，后实现）

| ID | 问题 | 当前口径 |
|---|---|---|
| `EMB-OQ-01` | 首批 MCU/SBC/显示/触摸目标 | 由嵌入式路线/BSP 优先级确定；先 QEMU/mock |
| `EMB-OQ-02` | 固定缓冲 vs 调用方 allocator；是否允许受控 alloc | 默认无隐藏分配；固定缓冲/调用方 arena 优先；alloc 显式/预算 |
| `EMB-OQ-03` | 像素格式/颜色深度/双缓冲/脏区 | 由 backend/目标定；core 抽象，不写死 |
| `EMB-OQ-04` | 字体/Unicode/CJK 范围 | 位图/最小字符集先行；CJK/shaping 后置 |
| `EMB-OQ-05` | 输入类型（触摸/按键/编码器/GPIO） | 首批按目标；事件模型兼容 |
| `EMB-OQ-06` | 是否/如何与应用/系统 UI 共享纯 `Man-ui-core` | 当前不建；只纯几何/Canvas 可候选；策略/控件/合成器不共享 |
| `EMB-OQ-07` | 控件清单/主题 token/动画范围 | EM-2 前定；不追桌面控件库 |
| `EMB-OQ-08` | 板级 backend 的形态（函数表/能力/中断/DMA） | 与 BSP/驱动接口对齐；不直接 MMIO |

## 9. 下一步

1. 评审本规划与三 UI 仓边界；
2. 写 `EM-0`：core 数据模型、DisplayList/Canvas、backend 接口、mock/headless 契约（不写实现）；
3. 定首批目标板/MCU/SBC 与显示/输入类型（与嵌入式路线/BSP 对齐）；
4. Gate-L 后按 EM-0→EM-4 推进；不先做桌面/合成器/多窗口；不复制 app/system UI；不建 `Man-ui-core` 直到有真实共享需求。

> 本规划只定结构与边界；不改变 D72；不写实现；不宣称可用/发布。驱动库见 `驱动库-开发规划清单.md`；三 UI 仓见 26.8.7/ED-50。
