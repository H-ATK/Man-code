# Man 语言参考手册（GL-05 骨架）

> 状态：🟡 **v0.2.3 草稿（2026-12-23；九期 docs 索引同步；17:35 清单冻结/HOLD 解除）**：零基础教程 + 可运行示例集（第 14 章）+ 不变量清单（第 15 章）+ **Pure 默认应用/桌面外壳设计稿索引（第 16 章；D112/D113，未实现）**；01–13 章仍只有骨架；**QEMU x86_64 目标机 7 示例 + `lanc new` 流程 8/8 已实测**（UART `BLM`/asm `BLASM`/Cap `BLBV`/软件中断 `BLSOD`/PIT-PIC 异步 `BLSACNRD`/嵌套中断 `BLIOD`/ring3 驱动 `BLGUTPKUTPK` + new_flow `BLM`；保留自六期，八期未重跑）**并已进 CI blocking（QEMU CI Stage 2，B5-R1；`check.ps1`/`ci.yml`；B5 门 QEMU 8/8）**；**顶层片段 33 个按模板逐例 `--check`：22 自包含通过 + 1 上下文模板 + 1 反例 + 9 非代码（0 失败；F9 教程已修；F10 → GAP-33；八期未改教程/HTML）**；桌面 HTML **307,605 B/`c32f8156…`（IR-13 已由 independent P8/P10 复核 CLOSED_BY_REVIEW；以 independent 台账为准；八期后未改）**；Gate-L 要求“只读文档能写代码”，**当前未达标**（真机/arm64/物理仍 ENV_BLOCKED；F-04 带限制关闭；GL-05 干净 VM 教程实跑未做；D112/D113 未实现）。
> 用途：语言环出口的**用户文档**，不是设计规范；设计冲突以 `Man语言开发\设计文档/` 为准。
> 纪律：Gate-L 未过，不写编辑器/Pure 实现；本手册先定章节与验收。
>
> **2026-12-23 17:35 恢复（九期 docs 索引同步）**：用户“暂时就先这样。开始动工”→ 清单冻结、HOLD 解除；D112（Pure 默认应用/目录与构建白名单）、D113（桌面外壳/垃圾桶/任务栏/菜单/Alt+Tab/紫色彼岸花/Lottie 开机动画）已定案（17:1x/17:3x 确认），**均设计稿未实现** → 见 **第 16 章**；QEMU CI Stage 2 blocking 已接（`check.ps1`/`ci.yml`；B5-R1）；R-05/F-04：**F-04 = CLOSED_WITH_LIMITATIONS（非全过）**，clean Win11/clean Linux VM/Fedora 43/Rocky 10 已跑（F-04 记录；安装/FI），**真机/arm64/物理/Inno 内部等仍 ENV_BLOCKED/受限**；29 FI = 16/11/2/0（C03 已执行·限定 PASS；P10 定稿 17:56）（**非 29/29**）；C+2 非 release-ready/C+3 待定；不写通过/发布。详见 §6。

> **2026-12-22（并行 AI-1 `docs-delivery`）新增**：`14-可运行示例集.md`（`examples/*.man` + `examples.json` + `scripts/manual-verify.ps1`；17 个 ✅ 正例 + 9 个负例，实测 26/26 通过，证据 `docs/l9.5/gl-05-manual-verify-2026-12-22.json`）与 `15-不变量清单.md`。教程修正：代码块内 `#` 注释 → `//`（51 行；**`#` 是属性开头，不是注释**）、旧式 `print "..."` → `print("...\n")` 并补 `@`（代码块内 27 行已迁完；`@@` 单独不满足格式串“含插值”要求）、`print`/`format` 必须含 `@`（报错码 `E-FORMAT-MISUSE`）、`static` 读取需 `unsafe` 解引用、`const assert`/`size_of` 过时描述、`Wrapping<T>` 的 `1.x` 措辞、`unsafe` 字面量/裸指针 `as` 写法、`fn main` 块补 `#[panic_handler]`。**教程 19 个含 `fn main() i64` 的完整代码块已逐块 `lanc --check` 通过**（`scripts/manual-tutorial-check.ps1`；证据 `docs/l9.5/gl-05-tutorial-blocks-2026-12-22.json`）；顶层/片段：**QEMU 类（UART/asm/Cap/中断/异步 PIT-PIC/嵌套中断/ring3 驱动 + `#[naked]`）+ `lanc new` 流程已由 `examples/qemu/` + `scripts/manual-qemu-verify.ps1` 实测 8/8**（`gl-05-qemu-verify-2026-12-22.*`；仅 QEMU x86_64 目标机，非真机/干净 VM/Linux）；**顶层片段已清点/不变量 PASS + 33 片段按模板逐例 `--check`**（`gl-05-fragments-2026-12-22.*`、`gl-05-fragments-check-2026-12-22.json`、`docs/manual/fragments-templates.json`；66 块：19 完整 `fn main`、2 entry、7 命令、5 规划、33 片段；22 自包含+1 上下文模板+1 反例+9 非代码；**0 失败**；发现 F9/F10 已修教程；模板只补 panic/main/上下文，不改正文）。**注意**：`docs/manual/examples/` 是当前语法完整示例；仓库根 `examples/*.man` 是旧原型写法（`budget 8KB`/`print "..."`/`fn main -> i32`），不要照抄。**桌面 HTML 已于 2026-12-22 18:59:01 重建**（**307,605 B**；SHA256 `c32f8156…`；对应 md 131,694 B@18:52:28；含 F9/F10 教程修正；`python docs/manual/build_html.py`；仅含 00 教程，不含 14/15 章；**IR-13 增量标注**：四期 303,194/`fa3dd66f…` 已关 IR-13；五期 305,529/`323069ea…`（随六期覆盖）、六期 306,698/`10f743b9…`（independent P3 `594a34cd` 已核 MATCH；Lead 19:0x 仍列增量待复评）、七期 307,605/`c32f8156…`（最新增量）为新 md 对应 HTML；**independent P8 终审/P10 定稿：IR-13 CLOSED_BY_REVIEW（HTML 未变）；本线不自行关闭、以 independent 台账为准**）。
> **零基础教程 v0.2.2**（v0.2.1 内容保留）：维护源 `00-零基础教程.md`（**桌面只保留 HTML：`C:\Users\20823\Desktop\Man语言-零基础教程.html`**；用户已删除桌面 md）；在 v0.1 上补：**预备课（完全零基础）、完整类型总表、String/str/&str 专章、硬件零基础、FAQ、术语表**；按“当前可用/1.0 规划中”标记，不把规划当现状；**示例集已逐例实测（第 14 章）；教程正文尚未逐例 CI 校验**。**HTML 生成**：改本目录 md 后运行 `python build_html.py`（输出桌面 HTML）；已修目录错位、列表、代码双重转义、**白底/浅色代码块**（去 CSS 变量依赖 + html/body 内联深色 + Pygments monokai + 覆盖 `.highlight`）；**代码块为编辑器风格（顶部三点/语言标签）并用 `ManLexer` 做语法高亮**（关键字/类型/函数/字符串/注释/数字/属性；`text` fence 按内容自动识别 Man）；**代码字体直接设在 `pre`（Pygments 输出无 `<code>`，之前落到默认 Courier 类字体）→ Consolas / Cascadia Mono 15.5px、antialias、禁 ligature/合成粗体**。**v0.2.1 增补 3.2.1 `@{}` 完整可运行演示 + 不能放赋值/语句/尾随 token 的完整表**；检查时发现并修复 `parse_expr_only` 不检查尾随 token 的 P0（旧 `@{a += b}` 会静默输出 `a`）；已加解析器 + 端到端回归测试。**手机适配（2026-12-15）**：≤900px 用顶部粘性栏 + 抽屉目录（遮罩/关闭按钮/Esc/点链接自动关）、内容 `min-width:0` 防横向裁切、代码块与表格在自身内部横向滚动、移动端字号/间距/安全区（`viewport-fit=cover`、`env(safe-area-inset-*)`）与回到顶部按钮；桌面侧栏布局不变。**QQ/微信内置“文件预览”会去掉 CSS/JS**（白底、无目录按钮、代码不排版），这是预览器行为；手机系统浏览器/Chrome/Safari 打开正常。HTML 顶部有 `.qqhint`（浏览器里 `display:none`，样式被剥掉时才显示）提示用户改用浏览器打开。**桌面侧栏 sticky 回归**：`html/body` 的 `overflow-x:hidden` 会让 body 成为滚动容器，导致 `position:sticky` 侧栏跟着页面滚走；已移除该声明，横向溢出由 `#layout/main{min-width:0}` + 代码块/表格内部横滑控制（桌面滚到 900px 时侧栏 top 仍为 0；手机无整页横向溢出）。

## 1. 目标读者

- 第一次用 Man 写内核/驱动/裸机程序的开发者；
- 从 C/Rust 迁移、需要知道“哪些能做/哪些不能做”的开发者；
- 编写编辑器/工具、需要 CLI/LSP/DAP 契约的开发者。

## 2. 章节

| 章 | 内容 | 状态 |
|---|---|---|
| 00 | **零基础教程**：预备课（电脑/CPU/内存/终端/编译/错误/硬件/串口/QEMU）；安装、第一行、完整类型表（含 `String`/`str`/`&str`）、变量/类型/控制流/函数/结构体/枚举/数组/切片/字符串/Vec/Option/Result/所有权/借用/trait/闭包/unsafe/Cap/MMIO/中断/UART；FAQ；附录：27 关键字、属性、BI-01..32、概念索引、诊断速查、术语表 | 🟡 v0.2.2 草稿（旧 `print "..."` 已迁完；§9.2/§9.4/§11 已按 QEMU 实测更新） |
| 01 | 安装、`lanc --version`/`doctor`、第一个 `hello` | ⬜ |
| 02 | 词法/语法/语句/表达式/注释/格式化 | ⬜ |
| 03 | 类型、布局、`repr(C)`、整数/浮点、转换 | ⬜ |
| 04 | 所有权、借用、move、生命周期（按已实现子集） | ⬜ |
| 05 | 失败语义：panic/checked arithmetic/`unchecked`/`Result`/`?` | ⬜ |
| 06 | `unsafe`、裸指针、`asm!`、`#[naked]`、中断 | ⬜ |
| 07 | `Cap`/`domain`/`Volatile`/`Mmio`/`fence`/原子 | ⬜ |
| 08 | 模块、包、`#[internal]`、`mans.toml`、`lanc pkg` | ⬜ |
| 09 | `String`/`Vec`/切片/`Option`/`Result`/闭包/`dyn` | ⬜ |
| 10 | 工具链：`build`/`run`/`fmt`/`doc`/`lsp`/`dap` | ⬜ |
| 11 | **第一个 UART 驱动教程**（x86 freestanding/QEMU） | 🟡 教程 §11 + `examples/qemu/uart.man` → `BLM`（QEMU x86_64 目标机实测；真机/干净 VM 未做） |
| 12 | 系统子集：no_std/no_alloc、内核/驱动约束 | ⬜ |
| 13 | 从 C/Rust 迁移与常见坑 | ⬜ |
| 14 | **可运行示例集**（17 个 ✅ 宿主正例 + 9 个负例 + **QEMU 7 例 + `lanc new` 流程**；`examples/` + `examples.json` + `scripts/manual-verify.ps1`；`examples/qemu/` + `scripts/manual-qemu-verify.ps1`；逐例实测） | 🟡 宿主 26/26 + QEMU 8/8 已实测（QEMU 仅目标机；**已进 CI blocking**；干净 VM/F-04 见 §6） |
| 15 | **不变量清单**（INV-01..10 用户视角 + 四条红线 + 已知边界 + 验证入口） | 🟡 首期整理（2026-12-23 同步 D112/D113 边界说明） |
| 16 | **Pure 默认应用与桌面外壳（D112/D113；1.0 设计稿）**：Firefox 隔离 Linux VM/PCK 非原生、图片查看/编辑、视频、目录/构建白名单（非网络安全组）；垃圾桶/任务栏/菜单/Alt+Tab/紫色彼岸花/Lottie 开机动画 | 🟡 **设计稿，未实现**（非可运行；不属 GL-05；BOMB-APP6..8/UI6/7 新 Must） |

## 3. 写作规则

- 每个特性必须标：**已实现 ✅ / 部分 🟡 / 1.0 规划中 ⬜ / 实验 / 未实现**（D103：不再用 `1.x` 划分交付）；不把设计目标写成现状。
- 每个代码块必须能编译（CI 可选跑 `lanc --check`）；不能编译的标 `text` 并说明。
- 失败语义必须写“报错/panic/UB”三分类，禁止“静默错值”。
- 不写“更好的 Rust/通用语言”；按 D71 写“内核/驱动/裸机能力安全语言”。
- 与 17 章/L9.5 计划交叉引用；不复制规范正文。

## 4. 第一个 UART 教程验收

- [x] 教程 §11 示例经 **QEMU x86_64 目标机**实测：`uart.man` → `BLM`、`asm.man` → `BLASM`、`cap_mmio.man` → `BLBV`、`interrupt.man` → `BLSOD`、`timer_irq.man` → `BLSACNRD`、`nested_irq.man` → `BLIOD`、`user_uart.man` → `BLGUTPKUTPK`（7 示例 + `lanc new` 流程 `BLM` = **8/8**；`examples/qemu/` + `scripts/manual-qemu-verify.ps1`；证据 `gl-05-qemu-verify-2026-12-22.*`）；**非真机/arm64/物理**；QEMU ≠ 干净 VM（F-04/clean VM 见 §6；GL-05 干净 VM 教程实跑未做）；**已进 CI blocking（B5-R1；`check.ps1`/`ci.yml`）**；
- [x] 从空目录 `lanc new` 到 QEMU 串口输出：`new_flow` 已实测（`lanc new qdemo` → 覆盖 `src/main.man` → `lanc build --freestanding` → QEMU `BLM`；QEMU 目标机；非真机/干净 VM）；
- [x] 解释 `#[entry]`/`panic_handler`/`asm!`/MMIO（§11.1–§11.3）；
- [x] 不依赖 libc/CRT（freestanding 镜像，`--boot-image`/`--freestanding`）；
- [x] 读者能改输出字符（`0x4D`→其他 ASCII；`asm.man` 演示 `A`/`S`/`M` 3 字符）；
- [x] 文末列“下一步：中断/定时器”（§11.4；中断本身未自动验证）。

## 5. Gate-L 验收

- [ ] 01–13 至少 01–11 完成；**00 零基础教程（v0.2 含预备课/String 专章/FAQ/术语表）+ 完整清单（关键字/属性/BI/概念/工具/诊断）完成并通过审核**
- [ ] 教程在干净 Windows + Linux 各跑一次（**F-04 带限制关闭：clean Win11/clean Linux VM/Fedora 43/Rocky 10 已跑安装/FI（F-04 记录）；GL-05 教程/示例在干净 VM 的实跑仍未见 → 本项仍未达**；真机/arm64/物理 ENV_BLOCKED）；
- [ ] 代码块与当前 `lanc` 行为一致；**每个可运行例子逐例 `--check`/`--run`；标 ⬜ 的例子不得被当成可运行**
- [x] **首期可验证示例集**：17 个 ✅ 正例 + 9 个负例逐例实测（`scripts/manual-verify.ps1`；证据 `docs/l9.5/gl-05-manual-verify-2026-12-22.json`；宿主 Windows，26/26）
- [x] **不变量清单**：`15-不变量清单.md`
- [x] **教程完整代码块校验**：19 个含 `fn main() i64` 的块 `lanc --check` 全过（`scripts/manual-tutorial-check.ps1`；`gl-05-tutorial-blocks-2026-12-22.json`）；旧式 `print "..."` 代码块已迁移（残余仅说明/历史引文）
- [x] **桌面 HTML 重建**：2026-12-22 **18:59:01**（**307,605 B**；SHA256 `c32f8156…`；对应 md 131,694 B@18:52:28；含 F9/F10 教程修正；**IR-13**：四期 303,194 已关；五期 305,529、六期 306,698、七期 307,605；**independent P8 终审/P10 定稿：IR-13 CLOSED_BY_REVIEW（HTML 未变）；本线不自行关闭、以 independent 台账为准**）
- [x] **QEMU 示例 + `lanc new` 流程自动验证**：`scripts/manual-qemu-verify.ps1` + `examples/qemu/` 实测 **8/8**（7 示例 + `new_flow`；`BLM`/`BLASM`/`BLBV`/`BLSOD`/`BLSACNRD`/`BLIOD`/`BLGUTPKUTPK` + `BLM`；QEMU x86_64 目标机；**非真机/arm64/物理**；**已进 CI blocking（B5-R1；`check.ps1` L67-68/`ci.yml` L210-227）**；R-05 剩余：真机/arm64/物理/UEFI/air-gap 仍 ENV_BLOCKED；GL-05 干净 VM 教程实跑未做；F-04 见 §6）
- [x] **`lanc new`→QEMU 全流程**：`new_flow` 实测 `BLM`（`lanc new qdemo` → 覆盖 `src/main.man` → `lanc build --freestanding` → QEMU；QEMU 目标机）
- [x] **`#[naked]`/PIT/PIC 异步中断/嵌套中断示例**：`user_uart.man`（`#[naked] fn driver_main`）、`timer_irq.man`（PIT 1000Hz/8259 PIC 异步 IRQ0 + irqsave）、`nested_irq.man`（嵌套 ISR+f64）→ 均 QEMU 目标机实测
- [x] **顶层片段清点+不变量**：`scripts/manual-fragments-check.ps1` → `gl-05-fragments-2026-12-22.*`（66 块：19 完整 `fn main`、2 entry/QEMU、7 命令、5 规划、33 片段；不变量 6/6 PASS）
- [x] **顶层片段逐例（模板口径）**：`scripts/manual-fragments-verify.ps1` + `fragments-templates.json` → `gl-05-fragments-check-2026-12-22.json`：**22 自包含 + 1 上下文模板 + 1 反例 + 9 非代码；0 失败**；**F9**（`Result::Err(1)`→`1i64`）、**F10**（教程称 inline `mod` 可用但实际整体未实现→标 ⬜/改说明，与 07 章一致）已修教程；非代码 9 块不适用 `--check`
- [x] **GL-05 最终一致（八期 19:0x）**：QEMU 8/8（保留自六期，未重跑）、33 片段（22+1+1+9）、教程 19/19、HTML 307,605/`c32f8156…`（八期未改教程/HTML）；F9 教程已修、F10 → GAP-33（22 L74）；**QEMU CI Stage 2 blocking 已接（B5-R1；`check.ps1` L67-68/`ci.yml` L210-227；B5 门 QEMU 8/8）**；**IR-13 已由 independent P8/P10 复核 CLOSED_BY_REVIEW（HTML 307,605/`c32f8156…` 未变；以 independent 台账为准）**
- [ ] 中断/驱动示例的**真机/arm64/物理**验证（仅 QEMU 目标机；**非**干净 VM 教程实跑）；**D112/D113 设计稿实现/验收**（未实现；第 16 章）；**GL-05 干净 VM 教程实跑**（F-04 clean VM 为安装/FI，不可替代）
- [x] **CI 接入**（R-06）：第一批（B4-R3 `66f84b78`）`contract-all -CheckOnly`/`manual-verify`/`manual-tutorial-check` + `contract-bi`；**QEMU CI Stage 2 blocking 已入 `check.ps1`/`ci.yml`（B5-R1；`check.ps1` L67-68；`ci.yml` L210-227）**；Linux full 第二批待做
- [ ] 真机/UEFI/arm64/物理 air-gap 等仍 ENV_BLOCKED；**GL-05 教程/示例在干净 VM 的实跑**未做（F-04 clean Win11/clean Linux VM/Fedora 43/Rocky 10 已跑安装/FI，带限制关闭；见 §6）；9 非代码块不适用 `--check`（F9 教程已修/GAP-33 注；F10→GAP-33 已登记）；**D112/D113 设计稿未实现**（第 16 章；不属 GL-05 验收）
- [ ] 与 `status/manifest.json` 的 1.0 边界一致（当前 1.0 / 不另设冻结 / GL-11 纳入当前 1.0；**D112/D113 已入 1.0；BOMB-APP6..8/UI6/7 新 Must；设计稿未实现；见 §6/16**）。

## 6. 2026-12-23 九期同步（17:35 恢复；D112/D113 设计稿；QEMU CI；R-05/F-04；IR-13）

> 授权：用户 17:35“暂时就先这样。开始动工”→ 清单冻结、HOLD 解除、工程恢复。本节只做 docs 手册/交付索引同步；**D112/D113 设计稿未实现**；不写通过/发布；P0 不 waiver；L2。

- **D112 默认应用（Pure 23/24/22 §13.4；17:1x 用户“都接受”）**：Firefox 默认浏览器 = 自带官方 Firefox 跑**隔离 Linux VM/PCK**（**非原生**；原生移植不承诺；**自研浏览器后置/不进当前 1.0** = 后续新项、非既有清单排除）；图片查看器/编辑器（查看默认、可隐藏编辑；**编辑 1.0 Must**；高级/RAW/HEIC/PSD/专业调色/插件后置）；视频播放器（**1.0 Must** 本地格式/字幕/音轨/倍速/列表/PiP/硬解；**无 DRM/流媒体/专业剪辑/转码**后置）；**目录/构建白名单**归**安全中心 → 文件与执行保护**（**非网络安全组**；安全组=入站/出站网络；L1 误报排除/L2 允许执行构建产物；仅用户自有/构建目录；默认无；审计；不豁免权限/安全组/L0–L1；非文件索引排除，见 Pure 13 §8.1）。**BOMB-APP6..8 新增 Must（既有 Must 不删）**；**设计稿未实现**；详见 **第 16 章**、`设计文档/19` §4.35、Pure `23/24/22 §13.4`。
- **D113 桌面外壳/品牌/开机（Pure 25；17:3x 用户“都按你的建议来”）**：**垃圾桶**（用户命名；桌面图标可删；文件管理器打开）；底部任务栏（菜单按钮固定最左不可移除；运行应用居中）；Win 菜单（应用/设置顶部左按钮、右侧列表、**≤60% 屏高**、自下而上）；**Alt+Tab 图标-only**（无缩略图/预览；**每窗口一图标**）；**紫色彼岸花**系统图标；**Lottie 彼岸花开机动画**（默认一次/可替换/可循环/加载并发/至少一遍；**第一遍上限 8s/硬上限 30s**；加载未完成不切断；加载完成且第一遍超限→强切锁屏；失败回退静态/不阻断）；**BOMB-UI6/7 新增 Must（既有 Must 不删）**；**设计稿未实现**；详见 **第 16 章**、`设计文档/19` §4.36、Pure `25`。
- **QEMU CI 已接入（Stage 2 blocking；主线 B5-R1）**：`scripts/check.ps1` L67-68 `Step 'manual QEMU examples + lanc new flow (GL-05)'` + `.github/workflows/ci.yml` L210-227（blocking + artifact `gl-05-qemu-verify`；`-FailOnBlocked`）；Stage 1 观察（run `51066915785`/`3b28db3e`）→ Stage 2 CI 实跑（run `51082097182`/`8e24c6b7`，Windows step success + artifact）→ 门 22:07–22:25（1749/0/6/146，QEMU 8/8）；B5-R24 门 1771/0/6/146 + QEMU 8/8；**本线未改 CI**；回滚 = 删 `ci.yml` 两步 + `check.ps1` Step；QEMU 8/8 仍仅 **x86_64 目标机**；`manual-fragments-*` 不进门。
- **R-05 / F-04 clean VM 口径**：**F-04 = CLOSED_WITH_LIMITATIONS（用户签核 + independent P9 `8c4550f3`；非全过；不代表 29/29）**；已做：C+2 clean Win11/持久重启/升级回滚、clean Linux VM 59/0/2、Fedora 43 28/0、Rocky 10.3 33/0/1（F-04 记录）；限制：物理/真机、arm64 clean VM、Inno 内部、硬断电/磁盘满（Linux 子集已做含 2 gaps；Windows/物理/后期未做）、同 clean Win11 VM/无 checkpoint、RHEL/Rocky 9 不支持、C 历史无 SBOM/审计 self-consistency；**真机/物理 UEFI/arm64/物理 air-gap/Inno 内部仍 ENV_BLOCKED/受限**。**29 FI = 16/11/2/0（C03 已执行·限定 PASS；P10 定稿 17:56）（非 29/29）**；**C+2 含 install.sh 缺陷（FI-FIND-01 P0/FI-FIND-02 P1；P10 定稿）→ 不可 release-ready；C+3 待 Lead/用户定**。**QEMU ≠ 干净 VM**；F-04 clean VM 为安装/FI 证据，**GL-05 教程/示例在干净 VM 的实跑仍未做**（R-05 剩余）；不写 F-04 全过/C+2 release-ready。
- **P10 定稿（independent `59b643d5`，2026-12-23 17:56 更新；docs 索引口径）**：33 发现；CLOSED_BY_REVIEW 15（含 IR-30）；CLOSED_WITH_LIMITATIONS 1（F-04）；**FI-FIND-01 P0/IR-31 OPEN、FI-FIND-02 P1/IR-32 OPEN**；**IR-33 收窄**（verify 17:56 readiness c2 **4/22/0/4/1/2 已反映 2 gaps**；残余为 F-04 记录）；**29 FI = 16/11/2/0（C03 已执行·限定 PASS；非 29/29）**；F-04 不变/F-03 OPEN；C+2 不可 release-ready/C+3 待定；**P11 待命（repair 交付+verify clean VM 复测+C+3 后）**。**不写 29/29/F-04 全过/C+2 release-ready。**
- **IR-13/HTML**：桌面 HTML **307,605 B/`c32f8156…` @2026-12-22 18:59:01**（md 131,694 B@18:52:28；八期后未变）；independent P8 终审/P10 定稿：**IR-13 CLOSED_BY_REVIEW**（HTML 未变）；本线不自行关闭、不宣称发布。
- **GL-06/GL-07 不变**：GL-06 未完成（D0–D0.8：18 模块/91 测试/5,355 行；D1/D4 等 GL-08；阶段收口报告 `docs/l7/dogfood-report.md`）；D112/D113 不属 GL-06/GL-08；GL-07 BI 0/0、契约 0 fail（未受 D112/D113 影响）。
- **本轮未做/未跑**：未改教程/HTML、未重跑 QEMU/宿主示例/教程校验（八期结果保留）；未跑 cargo/check.cmd/VM/真机；未改核心/CI/共享/状态；未开始 D112/D113 实现。
