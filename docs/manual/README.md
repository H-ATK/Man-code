# Man 语言参考手册（GL-05 骨架）

> 状态：🟡 **v0.2.2 草稿（2026-12-22；八期 19:0x 最终一致）**：零基础教程 + 可运行示例集（第 14 章）+ 不变量清单（第 15 章）；01–13 章仍只有骨架；**QEMU x86_64 目标机 7 示例 + `lanc new` 流程 8/8 已实测**（UART `BLM`/asm `BLASM`/Cap `BLBV`/软件中断 `BLSOD`/PIT-PIC 异步 `BLSACNRD`/嵌套中断 `BLIOD`/ring3 驱动 `BLGUTPKUTPK` + new_flow `BLM`；保留自六期，八期未重跑）；**顶层片段 33 个按模板逐例 `--check`：22 自包含通过 + 1 上下文模板 + 1 反例 + 9 非代码（0 失败；F9 教程已修；F10 → GAP-33；八期未改教程/HTML）**；Gate-L 要求“只读文档能写代码”，**当前未达标**（干净 VM/Linux/真机等未做）。
> 用途：语言环出口的**用户文档**，不是设计规范；设计冲突以 `Man语言开发\设计文档/` 为准。
> 纪律：Gate-L 未过，不写编辑器/Pure 实现；本手册先定章节与验收。

> **2026-12-22（并行 AI-1 `docs-delivery`）新增**：`14-可运行示例集.md`（`examples/*.man` + `examples.json` + `scripts/manual-verify.ps1`；17 个 ✅ 正例 + 9 个负例，实测 26/26 通过，证据 `docs/l9.5/gl-05-manual-verify-2026-12-22.json`）与 `15-不变量清单.md`。教程修正：代码块内 `#` 注释 → `//`（51 行；**`#` 是属性开头，不是注释**）、旧式 `print "..."` → `print("...\n")` 并补 `@`（代码块内 27 行已迁完；`@@` 单独不满足格式串“含插值”要求）、`print`/`format` 必须含 `@`（报错码 `E-FORMAT-MISUSE`）、`static` 读取需 `unsafe` 解引用、`const assert`/`size_of` 过时描述、`Wrapping<T>` 的 `1.x` 措辞、`unsafe` 字面量/裸指针 `as` 写法、`fn main` 块补 `#[panic_handler]`。**教程 19 个含 `fn main() i64` 的完整代码块已逐块 `lanc --check` 通过**（`scripts/manual-tutorial-check.ps1`；证据 `docs/l9.5/gl-05-tutorial-blocks-2026-12-22.json`）；顶层/片段：**QEMU 类（UART/asm/Cap/中断/异步 PIT-PIC/嵌套中断/ring3 驱动 + `#[naked]`）+ `lanc new` 流程已由 `examples/qemu/` + `scripts/manual-qemu-verify.ps1` 实测 8/8**（`gl-05-qemu-verify-2026-12-22.*`；仅 QEMU x86_64 目标机，非真机/干净 VM/Linux）；**顶层片段已清点/不变量 PASS + 33 片段按模板逐例 `--check`**（`gl-05-fragments-2026-12-22.*`、`gl-05-fragments-check-2026-12-22.json`、`docs/manual/fragments-templates.json`；66 块：19 完整 `fn main`、2 entry、7 命令、5 规划、33 片段；22 自包含+1 上下文模板+1 反例+9 非代码；**0 失败**；发现 F9/F10 已修教程；模板只补 panic/main/上下文，不改正文）。**注意**：`docs/manual/examples/` 是当前语法完整示例；仓库根 `examples/*.man` 是旧原型写法（`budget 8KB`/`print "..."`/`fn main -> i32`），不要照抄。**桌面 HTML 已于 2026-12-22 18:59:01 重建**（**307,605 B**；SHA256 `c32f8156…`；对应 md 131,694 B@18:52:28；含 F9/F10 教程修正；`python docs/manual/build_html.py`；仅含 00 教程，不含 14/15 章；**IR-13 增量标注**：四期 303,194/`fa3dd66f…` 已关 IR-13；五期 305,529/`323069ea…`（随六期覆盖）、六期 306,698/`10f743b9…`（independent P3 `594a34cd` 已核 MATCH；Lead 19:0x 仍列增量待复评）、七期 307,605/`c32f8156…`（最新增量）为新 md 对应 HTML，**增量待 independent/候选 C 复评，不自行关闭**）。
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
| 14 | **可运行示例集**（17 个 ✅ 宿主正例 + 9 个负例 + **QEMU 7 例 + `lanc new` 流程**；`examples/` + `examples.json` + `scripts/manual-verify.ps1`；`examples/qemu/` + `scripts/manual-qemu-verify.ps1`；逐例实测） | 🟡 宿主 26/26 + QEMU 8/8 已实测（QEMU 仅目标机） |
| 15 | **不变量清单**（INV-01..10 用户视角 + 四条红线 + 已知边界 + 验证入口） | 🟡 首期整理 |

## 3. 写作规则

- 每个特性必须标：**已实现 ✅ / 部分 🟡 / 1.0 规划中 ⬜ / 实验 / 未实现**（D103：不再用 `1.x` 划分交付）；不把设计目标写成现状。
- 每个代码块必须能编译（CI 可选跑 `lanc --check`）；不能编译的标 `text` 并说明。
- 失败语义必须写“报错/panic/UB”三分类，禁止“静默错值”。
- 不写“更好的 Rust/通用语言”；按 D71 写“内核/驱动/裸机能力安全语言”。
- 与 17 章/L9.5 计划交叉引用；不复制规范正文。

## 4. 第一个 UART 教程验收

- [x] 教程 §11 示例经 **QEMU x86_64 目标机**实测：`uart.man` → `BLM`、`asm.man` → `BLASM`、`cap_mmio.man` → `BLBV`、`interrupt.man` → `BLSOD`、`timer_irq.man` → `BLSACNRD`、`nested_irq.man` → `BLIOD`、`user_uart.man` → `BLGUTPKUTPK`（7 示例 + `lanc new` 流程 `BLM` = **8/8**；`examples/qemu/` + `scripts/manual-qemu-verify.ps1`；证据 `gl-05-qemu-verify-2026-12-22.*`）；**非真机/干净 VM/Linux**；
- [ ] 从空目录 `lanc new` 到 QEMU 串口输出（未单独录；当前直接构建 `uart.man`）；
- [x] 解释 `#[entry]`/`panic_handler`/`asm!`/MMIO（§11.1–§11.3）；
- [x] 不依赖 libc/CRT（freestanding 镜像，`--boot-image`/`--freestanding`）；
- [x] 读者能改输出字符（`0x4D`→其他 ASCII；`asm.man` 演示 `A`/`S`/`M` 3 字符）；
- [x] 文末列“下一步：中断/定时器”（§11.4；中断本身未自动验证）。

## 5. Gate-L 验收

- [ ] 01–13 至少 01–11 完成；**00 零基础教程（v0.2 含预备课/String 专章/FAQ/术语表）+ 完整清单（关键字/属性/BI/概念/工具/诊断）完成并通过审核**
- [ ] 教程在干净 Windows + Linux 各跑一次；
- [ ] 代码块与当前 `lanc` 行为一致；**每个可运行例子逐例 `--check`/`--run`；标 ⬜ 的例子不得被当成可运行**
- [x] **首期可验证示例集**：17 个 ✅ 正例 + 9 个负例逐例实测（`scripts/manual-verify.ps1`；证据 `docs/l9.5/gl-05-manual-verify-2026-12-22.json`；宿主 Windows，26/26）
- [x] **不变量清单**：`15-不变量清单.md`
- [x] **教程完整代码块校验**：19 个含 `fn main() i64` 的块 `lanc --check` 全过（`scripts/manual-tutorial-check.ps1`；`gl-05-tutorial-blocks-2026-12-22.json`）；旧式 `print "..."` 代码块已迁移（残余仅说明/历史引文）
- [x] **桌面 HTML 重建**：2026-12-22 **18:59:01**（**307,605 B**；SHA256 `c32f8156…`；对应 md 131,694 B@18:52:28；含 F9/F10 教程修正；**IR-13 增量**：四期 303,194 已关；五期 305,529、六期 306,698、七期 307,605 增量待 independent/候选 C 复评，不自行关闭）
- [x] **QEMU 示例 + `lanc new` 流程自动验证**：`scripts/manual-qemu-verify.ps1` + `examples/qemu/` 实测 **8/8**（7 示例 + `new_flow`；`BLM`/`BLASM`/`BLBV`/`BLSOD`/`BLSACNRD`/`BLIOD`/`BLGUTPKUTPK` + `BLM`；QEMU x86_64 目标机；**非真机/干净 VM/Linux**；R-05 剩余环境项仍开放）
- [x] **`lanc new`→QEMU 全流程**：`new_flow` 实测 `BLM`（`lanc new qdemo` → 覆盖 `src/main.man` → `lanc build --freestanding` → QEMU；QEMU 目标机）
- [x] **`#[naked]`/PIT/PIC 异步中断/嵌套中断示例**：`user_uart.man`（`#[naked] fn driver_main`）、`timer_irq.man`（PIT 1000Hz/8259 PIC 异步 IRQ0 + irqsave）、`nested_irq.man`（嵌套 ISR+f64）→ 均 QEMU 目标机实测
- [x] **顶层片段清点+不变量**：`scripts/manual-fragments-check.ps1` → `gl-05-fragments-2026-12-22.*`（66 块：19 完整 `fn main`、2 entry/QEMU、7 命令、5 规划、33 片段；不变量 6/6 PASS）
- [x] **顶层片段逐例（模板口径）**：`scripts/manual-fragments-verify.ps1` + `fragments-templates.json` → `gl-05-fragments-check-2026-12-22.json`：**22 自包含 + 1 上下文模板 + 1 反例 + 9 非代码；0 失败**；**F9**（`Result::Err(1)`→`1i64`）、**F10**（教程称 inline `mod` 可用但实际整体未实现→标 ⬜/改说明，与 07 章一致）已修教程；非代码 9 块不适用 `--check`
- [x] **GL-05 最终一致（八期 19:0x）**：QEMU 8/8（保留自六期，未重跑）、33 片段（22+1+1+9）、教程 19/19、HTML 307,605/`c32f8156…`（八期未改教程/HTML）；F9 教程已修、F10 → GAP-33（22 L74）；QEMU CI Stage 1 仍未接（19:03）；IR-13 增量 307,605 待 P4/候选 C
- [ ] 中断/驱动示例的**真机/干净 VM/Linux** 验证（仅 QEMU 目标机）；IR-13 增量复评（independent P4/候选 C）；QEMU CI Stage 1（待主线 B4-R6）
- [x] **CI 接入**（R-06 第一批）：主线 B4-R3 已把 `contract-all -CheckOnly`/`manual-verify`/`manual-tutorial-check` 加入 `check.ps1` 与 `ci.yml`（`66f84b78`）；本线脚本已被调用；Linux full 第二批待做
- [ ] 干净 Windows VM + Linux 宿主实跑；真机/UEFI；IR-13 增量复评（independent P4/候选 C）；QEMU CI Stage 1（待主线）；9 非代码块不适用 `--check`（F9 教程已修/GAP-33 注；F10→GAP-33 已登记）
- [ ] 与 `status/manifest.json` 的 1.0 边界一致（当前 1.0 / 不另设冻结 / GL-11 纳入当前 1.0）。
