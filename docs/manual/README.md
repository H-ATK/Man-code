# Man 语言参考手册（GL-05 骨架）

> 状态：🟡 **v0.4.28 草稿（2026-12-27；D282–D371：**B9 40/40 收口（B9 结束/自停；clean 36/40＝R1–R32、R37–R40；未 clean 4/40＝R33–R36；P36a clean、P36b 不 clean（R36 树 FN-2 OPEN；R37 修复不追溯）、P36c clean、P36 不 clean；clean 40/40 不成立；borrow 168；测试 1900；R40 `51cf74d2`；R32/R36/R40 CI 4/4 绿）**；**P36 终稿 `9b03b5a3` 验收（D346 `83b7cfe3`；技术核通过；FN-OPEN 0）**；**B10 1/40（R1 `d1ba3023`/回填 `72248415`；A40 族 FIXED（FnOnce 闭包消费路径敏感计数）；A47 FP；borrow 169；测试 1901；矩阵 110 行；B10 非 B9、不入 B9 clean；R41+ 后续结果本批不写）**；**IR-83 [P0] OPEN（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4：IR-28/29/35/38；closed 67；P0 45/41）——Lead 决定：FN-OPEN 0、技术前提满足，但 B9 clean 36/40、P36b/P36 不 clean、Gate-L 未过；关闭留到 Gate-L/GAP-03 收口阶段（须列明残留；不写成已验证；不自行关；P0 不 waiver；v56 保持；不预判 v57）**；**用户选 C：转 Gate-L 其他关键块（`docs/l9.5/gate-l-other-key-blocks-fast-order-2026-12-27.md`；tasks 113–116；B9 goal 完成、新 Gate-L goal）**；**P33+P34+P35 10/10 归档（P35 终稿 `e5dcab73` 验收 D317；P34 终稿 `c2c632e2`；verify R11–R20 10/10=354 checks；P35 verify R21–R30 10/10）**；B7/B8 归档 29/40；task-89 独立 verify 通过（`d89db2aa`）/GAP-35 仍 OPEN；教程 **v0.3.3**/HTML **263,565/`ae773781…`**@2026-12-27 19:25:08/归档 **28/28 MATCH**（旧 v0.3.2 254,082/`6f814e0a…` 保留归档；B5 已完成）；D180 语言侧 `1f793719` 保留；C+4 冻结/C+5=A；D185/D186、D193–D198/设计 26/27（未实现/未冻结）、D310 命名（ManTerm/ManShell）保留；Man-code 长期公开（D353）；Gate-L NOT_PASSED；Gate-E 被 L 阻塞；Gate-S 被 E 阻塞；1.0 未完成；无发布/P0 不 waiver/L2；不代签**。
> 用途：语言环出口的**用户文档**，不是设计规范；设计冲突以 `Man语言开发\设计文档/` 为准。
> 纪律：Gate-L 未过，不写编辑器实现；**D183：当前主攻 = 语言设计清单 + 编辑器开发清单；Pure 不永久移除、保留 1.0/BOMB、慢速开发（低优先级；Gate-L→Gate-E→Gate-S 不变；Gate-S 前不写实现）**；**D185/D186：白帽/安全工具为 Pure 可选组件（默认不装；不做独立白帽 OS）；用户选 A：不列入 1.0/BOMB、不阻塞；白帽工具待 Pure 系统开发时再写；当前未设计/未实施**；本手册先定章节与验收。
>
> **2026-12-23 17:35 恢复（九期 docs 索引同步）**：用户“暂时就先这样。开始动工”→ 清单冻结、HOLD 解除；D112（Pure 默认应用/目录与构建白名单）、D113（桌面外壳/垃圾桶/任务栏/菜单/Alt+Tab/紫色彼岸花/Lottie 开机动画）已定案（17:1x/17:3x 确认），**均设计稿未实现** → 见 **第 16 章**；QEMU CI Stage 2 blocking 已接（`check.ps1`/`ci.yml`；B5-R1）；R-05/F-04：**F-04 = CLOSED_WITH_LIMITATIONS（非全过）**，clean Win11/clean Linux VM/Fedora 43/Rocky 10 已跑（F-04 记录；安装/FI），**真机/arm64/物理/Inno 内部等仍 ENV_BLOCKED/受限**；29 FI 现 **22/7/0/0（verify `c0979857` 归并；非 29/29）**（E01 EXECUTED/E02 PARTIAL；C03 已执行；**非 29/29**；P10 定稿时 16/11/2/0）；C+2 非 release-ready；**C+3/E4 `9b504a93` 已构建+verify（clean VM 19/19；10 项）；C+3 仅内部冻结候选（D119/D120；用户接受）；D121–D126 发布/上传冻结（不向 GitHub Release/dev-latest/pre-release/Assets 上传任何包；内部测试包仅本地；其他 GitHub 正常；dev-latest=R27 历史不新增；正式发布待全清单+全测试+用户同意）；非 release-ready/未发布/当前不建议发布；P11/P12/P13：FI-FIND-01/02、IR-36/37→CLOSED_BY_REVIEW；IR-35/IR-38 OPEN；29 FI 22/7/0/0（非 29/29）；Windows clean Win11 FI 已跑并审阅（限定）；D126 release.yml 已停（56b9f52b）；D127 IR-38 跨平台复现（仍 OPEN/P14 建议）；dev-latest=R27（B5）历史不新增≠C+3；内部包仅本地；不向 GitHub Release 上传 → 见第 17 章/§7**；不写通过/发布。详见 §6/§7。

> **2026-12-22（并行 AI-1 `docs-delivery`）新增**：`14-可运行示例集.md`（`examples/*.man` + `examples.json` + `scripts/manual-verify.ps1`；17 个 ✅ 正例 + 9 个负例，实测 26/26 通过，证据 `docs/l9.5/gl-05-manual-verify-2026-12-22.json`）与 `15-不变量清单.md`。教程修正：代码块内 `#` 注释 → `//`（51 行；**`#` 是属性开头，不是注释**）、旧式 `print "..."` → `print("...\n")` 并补 `@`（代码块内 27 行已迁完；`@@` 单独不满足格式串“含插值”要求）、`print`/`format` 必须含 `@`（报错码 `E-FORMAT-MISUSE`）、`static` 读取需 `unsafe` 解引用、`const assert`/`size_of` 过时描述、`Wrapping<T>` 的 `1.x` 措辞、`unsafe` 字面量/裸指针 `as` 写法、`fn main` 块补 `#[panic_handler]`。**教程 19 个含 `fn main() i64` 的完整代码块已逐块 `lanc --check` 通过**（`scripts/manual-tutorial-check.ps1`；证据 `docs/l9.5/gl-05-tutorial-blocks-2026-12-22.json`）；顶层/片段：**QEMU 类（UART/asm/Cap/中断/异步 PIT-PIC/嵌套中断/ring3 驱动 + `#[naked]`）+ `lanc new` 流程已由 `examples/qemu/` + `scripts/manual-qemu-verify.ps1` 实测 8/8**（`gl-05-qemu-verify-2026-12-22.*`；仅 QEMU x86_64 目标机，非真机/干净 VM/Linux）；**顶层片段已清点/不变量 PASS + 33 片段按模板逐例 `--check`**（`gl-05-fragments-2026-12-22.*`、`gl-05-fragments-check-2026-12-22.json`、`docs/manual/fragments-templates.json`；66 块：19 完整 `fn main`、2 entry、7 命令、5 规划、33 片段；22 自包含+1 上下文模板+1 反例+9 非代码；**0 失败**；发现 F9/F10 已修教程；模板只补 panic/main/上下文，不改正文）。**注意**：`docs/manual/examples/` 是当前语法完整示例；仓库根 `examples/*.man` 是旧原型写法（`budget 8KB`/`print "..."`/`fn main -> i32`），不要照抄。**桌面 HTML 已于 2026-12-22 18:59:01 重建**（**307,605 B**；SHA256 `c32f8156…`；对应 md 131,694 B@18:52:28；含 F9/F10 教程修正；`python docs/manual/build_html.py`；仅含 00 教程，不含 14/15 章；**IR-13 增量标注**：四期 303,194/`fa3dd66f…` 已关 IR-13；五期 305,529/`323069ea…`（随六期覆盖）、六期 306,698/`10f743b9…`（independent P3 `594a34cd` 已核 MATCH；Lead 19:0x 仍列增量待复评）、七期 307,605/`c32f8156…`（最新增量）为新 md 对应 HTML；**independent P8 终审/P10 定稿：IR-13 CLOSED_BY_REVIEW（HTML 未变）；本线不自行关闭、以 independent 台账为准**）。
> **零基础教程 v0.2.2**（v0.2.1 内容保留）：维护源 `00-零基础教程.md`（**桌面只保留 HTML：`C:\Users\20823\Desktop\Man语言-零基础教程.html`**；用户已删除桌面 md）；在 v0.1 上补：**预备课（完全零基础）、完整类型总表、String/str/&str 专章、硬件零基础、FAQ、术语表**；按“当前可用/1.0 规划中”标记，不把规划当现状；**示例集已逐例实测（第 14 章）；教程正文尚未逐例 CI 校验**。**HTML 生成**：改本目录 md 后运行 `python build_html.py`（输出桌面 HTML）；已修目录错位、列表、代码双重转义、**白底/浅色代码块**（去 CSS 变量依赖 + html/body 内联深色 + Pygments monokai + 覆盖 `.highlight`）；**代码块为编辑器风格（顶部三点/语言标签）并用 `ManLexer` 做语法高亮**（关键字/类型/函数/字符串/注释/数字/属性；`text` fence 按内容自动识别 Man）；**代码字体直接设在 `pre`（Pygments 输出无 `<code>`，之前落到默认 Courier 类字体）→ Consolas / Cascadia Mono 15.5px、antialias、禁 ligature/合成粗体**。**v0.2.1 增补 3.2.1 `@{}` 完整可运行演示 + 不能放赋值/语句/尾随 token 的完整表**；检查时发现并修复 `parse_expr_only` 不检查尾随 token 的 P0（旧 `@{a += b}` 会静默输出 `a`）；已加解析器 + 端到端回归测试。**手机适配（2026-12-15）**：≤900px 用顶部粘性栏 + 抽屉目录（遮罩/关闭按钮/Esc/点链接自动关）、内容 `min-width:0` 防横向裁切、代码块与表格在自身内部横向滚动、移动端字号/间距/安全区（`viewport-fit=cover`、`env(safe-area-inset-*)`）与回到顶部按钮；桌面侧栏布局不变。**QQ/微信内置“文件预览”会去掉 CSS/JS**（白底、无目录按钮、代码不排版），这是预览器行为；手机系统浏览器/Chrome/Safari 打开正常。HTML 顶部有 `.qqhint`（浏览器里 `display:none`，样式被剥掉时才显示）提示用户改用浏览器打开。**桌面侧栏 sticky 回归**：`html/body` 的 `overflow-x:hidden` 会让 body 成为滚动容器，导致 `position:sticky` 侧栏跟着页面滚走；已移除该声明，横向溢出由 `#layout/main{min-width:0}` + 代码块/表格内部横滑控制（桌面滚到 900px 时侧栏 top 仍为 0；手机无整页横向溢出）。

## 1. 目标读者

- 第一次用 Man 写内核/驱动/裸机程序的开发者；
- 从 C/Rust 迁移、需要知道“哪些能做/哪些不能做”的开发者；
- 编写编辑器/工具、需要 CLI/LSP/DAP 契约的开发者。

## 2. 章节

| 章 | 内容 | 状态 |
|---|---|---|
| 00 | **零基础教程**：预备课（电脑/CPU/内存/终端/编译/错误/硬件/串口/QEMU）；安装、第一行、完整类型表（含 `String`/`str`/`&str`）、变量/类型/布局（§2.8）/控制流/函数/结构体/枚举/数组/切片/字符串/Vec/Option/Result/所有权/借用/trait/闭包/用户泛型（GL-04b 当前/规划）、const 泛型 v1、位域 S1–S6（未收口）、B10–B13 摘要/unsafe/Cap/MMIO/中断/UART；FAQ；附录：27 关键字、属性、BI-01..32、概念索引、诊断速查、术语表 | 🟡 **v0.3.6 草稿（2027-01-01；§2.8/§6.1 位域 S1–S6 同步（S6 `2725a829d` 规范回填 + const 泛型位宽；含完整示例与预期输出；GAP-28/GL-11a 仍开、GL-05 未关、未收口）、§12/§13.10/附录 D、§12B B10–B13、§8.4.1 const 泛型 v1、GL-04b S6；完整块 15；HTML 328,928 B/`b86f93cc…`@14:38:17；完整清单 19 生成页（104 诊断码+特性快照）；12A/B9 保留；见 §48）** |
| 01 | 安装、`lanc --version`/`doctor`、第一个 `hello` | 🟡 [01-安装与第一个程序.md](01-安装与第一个程序.md) 草稿 v0.1（示例 01 实测） |
| 02 | 词法/语法/语句/表达式/注释/控制流 | 🟡 [02-词法与语法.md](02-词法与语法.md) 草稿 v0.1（控制流示例实测） |
| 03 | 类型、布局、`repr(C)`、整数/浮点、转换、const 泛型、位域 S1–S6（未收口） | 🟡 [03-类型、布局与转换.md](03-类型、布局与转换.md) 草稿 v0.1（类型/布局/位域示例实测；含 OQ-U-06/05 注；`manual-reference-check` 18/18） |
| 04 | 所有权、借用、move、生命周期（按已实现子集） | 🟡 [04-所有权、借用与生命周期.md](04-所有权、借用与生命周期.md) 草稿 v0.1（drop 示例实测） |
| 05 | 失败语义：panic/checked arithmetic/`unchecked`/`Result`/`?` | 🟡 [05-失败语义与错误处理.md](05-失败语义与错误处理.md) 草稿 v0.1（Result/`?` 示例实测） |
| 06 | `unsafe`、裸指针、`asm!`、`#[naked]`、中断 | 🟡 [06-unsafe、裸指针、汇编与中断.md](06-unsafe、裸指针、汇编与中断.md) 草稿 v0.1（示例 17 同型实测；QEMU 引用） |
| 07 | `Cap`/`domain`/`Volatile`/`Mmio`/`fence`/原子/`Shared`/`UserPtr` | 🟡 [07-能力、MMIO、原子与共享状态.md](07-能力、MMIO、原子与共享状态.md) 草稿 v0.1（UserPtr 示例实测；Cap QEMU 引用） |
| 08 | 模块、包、`#[internal]`、`mans.toml`、`lanc pkg` | 🟡 [08-模块、包与可见性.md](08-模块、包与可见性.md) 草稿 v0.1（`mod` 未实现如实标注） |
| 09 | `String`/`Vec`/切片/`Option`/`Result`/闭包/`dyn`/用户泛型/const 泛型 v1 | 🟡 [09-字符串、容器、trait 与闭包.md](09-字符串、容器、trait 与闭包.md) 草稿 v0.1（String/Vec/trait/泛型 S1–S5 + const 泛型 v1 示例实测；17 个 man 块） |
| 10 | 工具链：`build`/`run`/`fmt`/`doc`/`lsp`/`dap`/`test`/`audit` | 🟡 [10-工具链.md](10-工具链.md) 草稿 v0.1（命令以 `--help` 为准；test 示例 text） |
| 11 | **第一个 UART 驱动教程**（x86 freestanding/QEMU） | 🟡 [11-第一个UART驱动教程.md](11-第一个UART驱动教程.md) 草稿 v0.1（教程 §11 + `examples/qemu/uart.man` → `BLM`；**QEMU x86_64 目标机实测；真机/干净 VM 未做；本批未重跑 QEMU**） |
| 12 | 系统子集：no_std/no_alloc、内核/驱动约束、OQ-U-05/06、B10–B13 指针 | 🟡 [12-系统子集与内核约束.md](12-系统子集与内核约束.md) 草稿 v0.1（no_alloc 示例实测；含位域 S1–S6（未收口）/const 泛型 v1） |
| 13 | 从 C/Rust 迁移与常见坑 | 🟡 [13-从C-Rust迁移与常见坑.md](13-从C-Rust迁移与常见坑.md) 草稿 v0.1（迁移示例实测） |
| 14 | **可运行示例集**（**19 个 ✅ 宿主正例 + 15 个负例** + **QEMU 7 例 + `lanc new` 流程**；`examples/` + `examples.json` + `scripts/manual-verify.ps1`；`examples/qemu/` + `scripts/manual-qemu-verify.ps1`；逐例实测；2026-12-24 增 `18-vec-sort-search.man` + 2 个 GAP-03 负例、`19-gap03-move-rehome.man` + 4 个 GAP-03 负例） | 🟡 宿主 **34/34** + QEMU 8/8 已实测（QEMU 仅目标机；**已进 CI blocking**；干净 VM/F-04 见 §6）；2027-01-01 修正 `09-string-format.man` 头注释 `formatted_len 20→34`（`examples.json` 期望 34；实测 34/34 保持） |
| 15 | **不变量清单**（INV-01..10 用户视角 + 四条红线 + 已知边界 + 验证入口） | 🟡 首期整理 + §15.6 B9 + §15.7 状态注 + **§15.8 B10–B13 逐轮/边界**（非 B9；未重跑；不称 clean）+ **§15.9 位域边界**（OQ-U-05 S1–S6 已落、未收口；GAP-28/GL-11a 仍开；不新增/不扩大不变量；GL-05 未关闭） |
| 16 | **Pure 默认应用与桌面外壳（D112/D113；1.0 设计稿；D183：保留 1.0/BOMB、慢速开发、不永久移除；D185/D186：白帽/安全工具为 Pure 可选组件、默认不装、不列入 1.0/BOMB、不阻塞、未实施）**：Firefox 隔离 Linux VM/PCK 非原生、图片查看/编辑、视频、目录/构建白名单（非网络安全组）；垃圾桶/任务栏/菜单/Alt+Tab/紫色彼岸花/Lottie 开机动画 | 🟡 **设计稿，未实现**（非可运行；不属 GL-05；BOMB-APP6..8/UI6/7 新 Must） |
| 17 | **C+3 候选获取与安装校验（E4；仅内部冻结候选，未发布）**（**C+3 冻结/不重打；C+4 内部候选见第 18 章**）：10 项交付（6 包 + `install.sh` 第 10 项 + `SHA256SUMS`/`SHA256SUMS-linux` + provenance）；local-build 声明；hash 校验（tar/installer）；C+2 保留缺陷候选；P12/P13/D119–D126/Windows FI | 🟡 **仅内部冻结候选（D119/D120；用户接受）；D121–D126 发布/上传冻结；非 release-ready/未发布**；C+3 旧 B04 PARTIAL 保留（不回溯）；C+3 不重打；C+4 见第 18 章（未完成验收/非 release-ready） |
| 18 | **C+4 内部候选与已知限制（pinned `7539ff37`；D182：IR-43/IR-45/IR-46 CLOSED_BY_REVIEW 但 **C+4 仍含旧 IR-43/IR-45/IR-46/IR-47 → 冻结留档/不可验收/不重打/不发布/final DEFERRED；D178 用户选 A 暂不做 C+5**；R23–R28 不进 C+4；R27 clean（B6 27/40）；R28/IR-47 已收口（D188/v36；IR-47 CLOSED_BY_REVIEW；R28 clean；P26 更正））**：归档 `candidate-c4-7539ff37`（10 items；installer `9fd24720…`；Linux tar/deb/rpm/`install.sh`）；范围 B6 R1–R22 + D153 图标 + B04 修；变更 vs C+3；已知限制（`lanc.exe` PE 图标未嵌入、E03 PARTIAL、GAP-03/GL-11c OPEN、R-03/R-11 延后、R20 HOLD、R23 不含）；验证状态（Windows clean VM P20b+图标 4/4、audit 24/24、29FI 28/1、readiness 4/24；**Linux clean VM/final pending**）；D171/D174 文档口径 | 🔴 **内部候选；含旧 IR-43 → 冻结/不可验收/非 release-ready/不可关闭/final DEFERRED**（D167/D168/D176/D177；IR-43 已由 R23 修复并 CLOSED_BY_REVIEW，但 R23 不进 C+4；C+5 待用户决定；Linux clean VM 43/0/1；R24 门过/CI 待、不进 C+4；C+3/C+2 未动；R20 HOLD；不代签） |
| 19 | **完整清单（源码对照，生成页）**：27 关键字、30 属性行、32 BI、19 CLI 行、104 诊断码、23 概念 + §7 特性快照（GL-04b S6/OQ-U-06/OQ-U-05 S1–S6（未收口）/B10–B13）；[19-complete-list.md](19-complete-list.md) + [19-complete-list.template.md](19-complete-list.template.md) + `scripts/manual-index.ps1`（`-Sync`/`-CheckOnly`） | 🟡 生成页（2027-01-01；`manual-index -CheckOnly` PASS；证据 `docs/l9.5/gl-05-manual-index-2027-01-01.json`（`source_commit=2725a829d`）；不改 03/18/源码；GL-07 契约仍以 18 为准） |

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
- [x] **可验证示例集**：**19 个 ✅ 正例 + 15 个负例逐例实测（34/34；2026-12-24 十二期；`scripts/manual-verify.ps1`；`gl-05-manual-verify-2026-12-24-r16-r19.json`）**；**IR-42 更正后按轮分函数重跑 34/34（`gl-05-manual-verify-2026-12-24-ir42.json`；lanc 12:26:41；不构成修复/关闭）**；**P21 更正后 R21 12:29 构建重跑 34/34（`gl-05-manual-verify-2026-12-24-p21.json`；仅新快照，非关闭）**；**P21b 后 R21 12:29 构建重跑 34/34（`gl-05-manual-verify-2026-12-24-p21b.json`；仅新快照）**；十一期 18+11=29/29（`gl-05-manual-verify-2026-12-24.json`）；历史 2026-12-22 17+9=26/26（`gl-05-manual-verify-2026-12-22.json`；宿主 Windows）
- [x] **不变量清单**：`15-不变量清单.md`
- [x] **教程完整代码块校验**：19 个含 `fn main() i64` 的块 `lanc --check` 全过（`scripts/manual-tutorial-check.ps1`；`gl-05-tutorial-blocks-2026-12-22.json`；2026-12-24 复跑 19/19 → `gl-05-tutorial-blocks-2026-12-24.json`；**十二期复跑 19/19 → `gl-05-tutorial-blocks-2026-12-24-r16-r19.json`；IR-42 更正后重跑 19/19 → `gl-05-tutorial-blocks-2026-12-24-ir42.json`**）；旧式 `print "..."` 代码块已迁移（残余仅说明/历史引文）
- [x] **桌面 HTML 重建**：**2026-12-26 16:32:30**（**254,082 B**；SHA256 **`6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5`**；对应 md **104,472 B@16:31:47**；**教程 v0.3.2（Lead `76e09be5`；`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头；附录 H；旧 v0.3.0/v0.3.1 作废；本批不含教程）**；**P30 收口/v44/B8 R1–R21/P31 见手册 §29**；**新一期增量**，待 Lead/independent 复评）；历史：2026-12-25 18:33:38（**345,325 B**；`0c945b02…`；已归档）；旧 v0.3.0/v0.3.1 快照作废并移除；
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
- **R-05 / F-04 clean VM 口径**：**F-04 = CLOSED_WITH_LIMITATIONS（用户签核 + independent P9 `8c4550f3`；非全过；不代表 29/29）**；已做：C+2 clean Win11/持久重启/升级回滚、clean Linux VM 59/0/2、Fedora 43 28/0、Rocky 10.3 33/0/1（F-04 记录）；限制：物理/真机、arm64 clean VM、Inno 内部、硬断电/磁盘满（Linux 子集已做含 2 gaps；Windows/物理/后期未做）、同 clean Win11 VM/无 checkpoint、RHEL/Rocky 9 不支持、C 历史无 SBOM/审计 self-consistency；**真机/物理 UEFI/arm64/物理 air-gap/Inno 内部仍 ENV_BLOCKED/受限**。**29 FI 现 22/7/0/0（verify `c0979857` 归并；非 29/29）（E01 EXECUTED/E02 PARTIAL；C03 已执行·限定 PASS；非 29/29；P10 定稿时 16/11/2/0）**；**C+2 含 install.sh 缺陷（FI-FIND-01 P0/FI-FIND-02 P1；P10 定稿）→ 不可 release-ready；C+3/E4 `9b504a93` 已构建+verify（clean VM 19/19；10 项；P11/P12 已出（FI-FIND-01/02、IR-36/37→`CLOSED_BY_REVIEW`；IR-35 OPEN）；C+3 仅内部冻结候选（D119/D120；用户接受）；D121–D126 发布/上传冻结（不向 GitHub Release/dev-latest/pre-release/Assets 上传任何包；内部测试包仅本地；其他 GitHub 正常；dev-latest=R27 历史不新增；正式发布待全清单+全测试+用户同意）；非 release-ready/未发布/当前不建议发布；P13/verify：IR-38 OPEN；29 FI 22/7/0/0；Windows clean Win11 FI 已跑并审阅（限定）；D126 release.yml 已停（56b9f52b）；D127 IR-38 跨平台复现（仍 OPEN/P14 建议）；C+2 保留（已还原））→ 见 §7/第 17 章**。**QEMU ≠ 干净 VM**；F-04 clean VM 为安装/FI 证据，**GL-05 教程/示例在干净 VM 的实跑仍未做**（R-05 剩余）；不写 F-04 全过/C+2/C+3 release-ready。
- **P10 定稿（independent `59b643d5`，2026-12-23 17:56 更新；docs 索引口径）**：33 发现；CLOSED_BY_REVIEW 15（含 IR-30）；CLOSED_WITH_LIMITATIONS 1（F-04）；**FI-FIND-01 P0/IR-31 OPEN、FI-FIND-02 P1/IR-32 OPEN**；**IR-33 收窄**（verify 17:56 readiness c2 **4/22/0/4/1/2 已反映 2 gaps**；残余为 F-04 记录）；**29 FI = 16/11/2/0（P10 定稿时；现 22/7/0/0（verify `c0979857` 归并；非 29/29），见 §7）**；F-04 不变/F-03 OPEN；C+2 不可 release-ready；C+3/E4 已交付+verify；已冻结为候选（D119）；**P11/P12 已出（IR-36/37→CLOSED_BY_REVIEW；IR-35 OPEN；见 §7/17）**。**不写 29/29/F-04 全过/C+2/C+3 release-ready。**
- **IR-13/HTML**：桌面 HTML **307,605 B/`c32f8156…` @2026-12-22 18:59:01**（md 131,694 B@18:52:28；八期后未变）；independent P8 终审/P10 定稿：**IR-13 CLOSED_BY_REVIEW**（HTML 未变）；本线不自行关闭、不宣称发布。
- **GL-06/GL-07 不变**：GL-06 未完成（D0–D0.8：18 模块/91 测试/5,355 行；D1/D4 等 GL-08；阶段收口报告 `docs/l7/dogfood-report.md`）；D112/D113 不属 GL-06/GL-08；GL-07 BI 0/0、契约 0 fail（未受 D112/D113 影响）。
- **本轮未做/未跑**：未改教程/HTML、未重跑 QEMU/宿主示例/教程校验（八期结果保留）；未跑 cargo/check.cmd/VM/真机；未改核心/CI/共享/状态；未开始 D112/D113 实现。

## 7. 2026-12-23 十期同步（C+3 / E4 候选交付与安装校验；未发布）

> 触发：D114–D117（`设计文档/19` §4.37–§4.40；`docs/l9.5/candidate-c3-decision-2026-12-23.md`）；repair 本地重打（D116）→ verify `27d0d355` → **P11 已出（`b831db43`）；P12 已出（`7cb9debe`）；P13 已出（`f8811bdb`）；verify `c0979857`；D118（IR-36 还原）；D119/D120（C+3 内部冻结候选；用户接受）；D121–D127（发布/上传冻结）；Windows clean Win11 FI 已跑并审阅**。**只做 docs 交付/安装索引**；不改教程/HTML/证据 JSON/归档/候选/核心/CI/共享；**不写通过/发布/C+3 release-ready/全过**；P11/P12/P13 复核结论归属独立评审；P0 不 waiver；L2。

- **C+3 = E4 `9b504a93`**（全 `9b504a935b7b12dfb8260fbba82ce7a59e1523e8d29595639352f2fa1a4263c2`）：**C+2 E2 `be292d70` + repair-485 `28cecbb6` + E4 仅 `crates/lanc/tests/checks.rs` test-only install 夹具（93 行；来自 B5-R25 `b7ed0596`）**；**E3 `f989ef49` 作废**；无 B5 产品/其他 crates/CI；**E4 head 固定，不新增 E5**（D117）；E4 CI run **`51314533415` success**（独立证据）。
- **交付面 10 项（归档 `Man大文件\candidate-c3-9b504a93`）**：6 包（Windows full/portable/Inno + Linux tar/deb/rpm）+ **`install.sh`（第 10 项；`38645def…`，33,373 B；= repair-485 交付 = verify 19/19 快照）** + `SHA256SUMS`（6 行）/`SHA256SUMS-linux`（4 行）+ `release-provenance.json`（local-build；`run_id=local`；`assets=9`；`items_total=10`；`is_signed/is_release=false`）；**tar `dc6e629c…`（174,092,736 B）保持原结构、不含 installer**；**获取 = tar + `install.sh` 一起取**；详见 **第 17 章**。
- **local-build（D116）/身份（D117）**：无 gh/token → repair 本地重打 6 包 + 第 10 项；**非 GHA、无 run id/run_url（`run_id=local`）、未上传 dev-latest、未发 Release**；Linux 为 Windows 上 musl 交叉 + C+2 捆绑 LLVM 23.1.7；E4 CI 绿为独立证据；分支 manifest/gate 仍 E3 期 → 以 E4 CI/归档 README/logs/ARCHIVE-SHA256/local provenance/main D115–D117/verify E4 gate/P11 IR-34 覆盖；**tar manifest.commit=E4**；不冒充 GHA/B5 1771；IR-34 P2 候选。
- **verify `27d0d355`**：10 项一致集 **PASS 14/0**；Strict `-ExpectCommit 9b504a93` **OK/0**；audit-packages **OK/0**；WSL rpm **23/0/0**；clean-SDK **PASS**；**clean VM 19/19 PASS**（E4 tar `dc6e629c…` + 交付 `install.sh` `38645def…`；离线；tar 内 installer=0；D4 user-keep 闭环）；readiness c3 **4/24/0/4/1/0**（DEFECT **0**；**C+2 保留 DEFECT 2**）；29 FI **22/7/0/0（verify `c0979857` 归并；非 29/29）**（E01 EXECUTED/E02 PARTIAL；C03 已执行·限定 PASS；E02-H3 22:00 待；Windows FI 待）；**非 29/29**。
- **C+2 保留（IR-36/D118/P12）**：E2 `be292d70`（旧 installer `bd6cdfae…`，20,840 B；原 9 项不含 install.sh；tar `b5d58f0d…`）保留为缺陷/证据候选（已还原）；**C+2 不可 release-ready/发布阻断**；C+2 readiness **DEFECT 2 保留**。**IR-36 [P1]（P11 发现）**：C+2 归档/audit + F-02 fixtures a01/a02 的 `SHA256SUMS` 被干跑（repair-487 `c3sim2`）**NTFS 硬链接**污染为 592B/6 行（18:23:25）→ **D118 已还原 514B/5 行 `88ff6f05…`、解链、清 temp、存证**；**C+2 ARCHIVE 9/9 bad=0**；C+2 其余/C+1/C 未变；**C+3 不受影响**；**verify 复核 `bfae16b8` + P12 → IR-36 `CLOSED_BY_REVIEW`**；**不写“C+2 归档全程未动”**（准确：IR-36 曾污染、已还原解链、verify 复核 + P12 闭环）；C+2 仅作回滚/损坏基线，不作 C+3 交付 installer。
- **P11 定稿（`b831db43`）**：独立确认 E4/CI/10 项/clean VM 19/19 与 P11 抽核一致；**FI-FIND-01 P0/IR-31、FI-FIND-02 P1/IR-32 → `CLOSED_BY_REVIEW`**（残余限制逐项；非全过/非 waiver）；**IR-33/IR-34 关闭**；**IR-36/IR-37 → `CLOSED_BY_REVIEW`（P12）；IR-35 OPEN**（本地重打边界：C+3 未在 Rocky/RHEL/Fedora 复测、非 GHA/同机构建、Linux musl 交叉+C+2 LLVM、clean VM 仅 Ubuntu 24.04.5、Windows 本轮非全新快照/在线未抓包等）；IR-28/24/29 OPEN；F-03/F-02 仍 OPEN。
- **P12 定稿（`7cb9debe`）/ P13（`f8811bdb`）/ D119–D126 / Windows clean Win11 FI**：**P12**：IR-36/IR-37 → `CLOSED_BY_REVIEW`；**IR-35 OPEN**；**P11 FI 闭合不变**。**P13（`f8811bdb`）**：C+3 冻结核实成立；Windows clean Win11 FI 审阅通过（限定）；**IR-38 [P2] OPEN**（D03：损坏已装 manifest→`lanc --version`/doctor 0/0 未告警；Inno 卸载安全；Linux fail-closed；诊断/完整性检出缺口、非 P0/P1、不阻断）；**IR-35 OPEN**；计数 **39 发现 / CLOSED_BY_REVIEW 21 + CLOSED_WITH_LIMITATIONS 1 + FIXED 4 + PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；P2 6：IR-24/28/29/35/38/39）**。**D119/D120**：**C+3 仅内部冻结候选（E4 `9b504a93`；归档 `candidate-c3-9b504a93`；D116 本地重打/`run_id=local`/非 GHA/未上 dev-latest/无签名）；非 release-ready、未发布；用户接受冻结；当前不建议发布**；冻结携带 IR-35/IR-38/F-03/F-02/F-04/H3/29FI/P0；C+2 保留只读；B5 不入；**dev-latest=R27（B5）历史不新增（停自动上传；内部包仅本地）≠C+3；不向 GitHub Release 上传**。**D121–D126 发布/上传冻结**：不向 GitHub Release/dev-latest/pre-release/Assets 上传任何包（含内部测试包）；内部测试包仅本地/内部；其他 GitHub（源码/提交/CI/Actions artifacts）正常；`release.yml` Release 上传已停（`56b9f52b`；仅 workflow_dispatch 构建/自检）；dev-latest=R27 历史不新增、未删/未私有化；C+3 仅内部冻结候选；不因发布冻结停止收口；正式发布需 1.0 全部设计清单+全部门+全部测试/验收+用户明确同意。**verify `c0979857`**：Windows FI 复核 + **29 FI 22/7/0/0（22 EXECUTED_VERIFY / 7 PARTIAL / 0 / 0；非 29/29）**；readiness c3 **4/24/0/4/1/0 不变**（C+2 DEFECT 2 + IR-36 注）。**Windows clean Win11 FI**：C+3 full/portable/Inno；C+2↔C+3 同版本升级/回滚；B05/D03/B08/B09/D04 限定 PASS；B01/B02/B03/E03 PARTIAL；D01/B04 未跑；同一 VM/在线未抓包；**IR-35 仍 OPEN**（C+3 Rocky/RHEL/Fedora 未复测等）。**D126**：`release.yml` 自动发布已停并核对（`56b9f52b`；移除 `on.push`、仅 `workflow_dispatch` 构建/自检、3 处上传 `if:false`、`contents: read`；用户将删除已上传 Releases（**P14 20:4x 核对 `dev-latest` 仍存在（R27 9 资产；非 C+3）→ IR-39 [P2] OPEN；D128：待用户删除 Release+tag 并复核；未删前按历史存在、不新增、不宣传；不得写“已删”**）；CI/源码正常）。**D127/verify `1b3074a7`**：**IR-38 跨平台复现**（Linux/C+3 clean VM 损坏已装 manifest→version/doctor 0/0 不告警；Linux plain/`--force`/升级/重装 fail-closed rc1；Windows Inno 卸载安全；**IR-38 仍 OPEN P2、不阻断**；建议 P14 诊断/恢复 UX+文档+测试）。**P14（`df364ff5`）**：29FI 22/7/0/0 归并；IR-38 跨平台确认（仍 OPEN）；发布冻结 D121–D126 核实；**IR-39 [P2] OPEN**（`dev-latest` R27 prerelease 仍公开、非 C+3；D128：待用户删除 Release+tag 并复核；未删前按历史存在、不新增、不宣传；不得写“已删”）；**39 发现 / OPEN 7（P0 3；P2 6：IR-24/28/29/35/38/39）**；不写 29/29/F-04 全过/C+3 release-ready/发布。
- **状态**：**C+3 仅内部冻结候选（D119/D120；用户接受）；D121–D126 发布/上传冻结（不向 GitHub Release/dev-latest/pre-release/Assets 上传任何包；内部测试包仅本地；其他 GitHub 正常；dev-latest=R27 历史不新增；正式发布待全清单+全测试+用户同意）；非 release-ready、未发布；发布由用户、当前不建议发布**；**IR-35/IR-38/IR-39 OPEN**；**P14（`df364ff5`）**：29FI 22/7/0/0 归并；IR-38 跨平台确认（仍 OPEN）；发布冻结 D121–D126 核实；**IR-39 [P2] OPEN**（`dev-latest` R27 prerelease 仍公开、非 C+3；D128：待用户删除 Release+tag 并复核；未删前按历史存在、不新增、不宣传；不得写“已删”）；**39 发现 / OPEN 7（P0 3；P2 6：IR-24/28/29/35/38/39）**；29 FI 22/7/0/0（非 29/29）；F-04 CLOSED_WITH_LIMITATIONS 不变；F-03/F-02 OPEN；H3 22:00；P0 IR-01/02/03；待办：IR-38 跨平台已复现（P14 诊断/恢复 UX+文档+测试）、IR-35 余项、Windows FI/29FI 收尾、F-02/F-03、H3/E02、P0；P14 按需。**不写 C+3 release-ready/已发布/通过/全过。**
- **文档改动（本轮）**：新增 `docs/manual/17-C+3候选获取与安装校验（未发布）.md`；本 README（v0.2.4；章表 17；§7）；`docs/l9.5/parallel-docs-requests-2026-12-22.md` 十期；`docs/l9.5/gl-05-06-07-common-01-plan-2026-12-22.md` §16；同步 `gl-05-qemu-verify`/`ci-qemu-examples-proposal`/`gl-06-dogfood-d0` 的 29 FI 当前计数（22/7/0/0；verify `c0979857` 归并；非 29/29；P10 快照 16/11/2/0 注明）与 C+3/P11/P12/P13/C+2 状态。**本轮并入 P12（`7cb9debe`）、P13（`f8811bdb`）、verify `c0979857`、D119/D120 冻结候选、D121–D126 发布/上传冻结、Windows clean Win11 FI（`winfi-c3-windows-2026-12-23.md`）与 IR-35/IR-38 限制**；未改教程/HTML/示例/证据 JSON/归档/候选/核心/CI/共享；未跑 cargo/check/QEMU/VM。

## 8. 2026-12-24 十一期同步（B6-R9–R15；GL-05/06/07；H3/D140；当前状态）

> 触发：用户 07:2x“能并行的直接并行”（D142）；主线 B6-R15 完成、R16 在途（**R16 门尝试1 通过 `688ca501`；CI/回填 `97328c74` 已完成；R17 待续；本页只覆盖到 R15**）；H3 双复核/D140–D146。**只改 docs 范围**；未改核心/测试/CI/状态/HANDOFF/19/AGENTS/主线 WIP；未发布。详见 `docs/l9.5/gl-05-b6-manual-sync-2026-12-24.md`。

- **GL-05 手册/教程/示例/HTML（B6-R9–R15）**：教程 §6.6 更新 `vec_sort`（整数/`bool`/`char`/`&str`/`String`/`f64`/`f32`；**NaN 最大、排最后且彼此稳定；-0/+0 相等**）与 `vec_contains`/`vec_position`/`vec_binary_search`（`String` 用 `&str` 键；浮点 contains/position 用 IEEE 相等（NaN 永不等→false/-1），bsearch 用排序总序（NaN 键返回某个 NaN 下标、不保证首个；不校验有序））；§7.2 新增 **GAP-03 R1–R15 边界**（R14 运行时下标多基聚合保守化；R15 聚合/字段/Vec 重赋值清旧映射/结束旧贷款/保留新贷款；R1–R8 摘要；GAP-03 仍 OPEN；**R16 在途不写入保证**）；15 章 §15.3 同步 GAP-03/GL-11c 边界。**示例 18 正例 + 11 负例 = 29/29**（新增 `18-vec-sort-search.man`、`negative/neg-borrow-runtime-index.man`、`negative/neg-borrow-reassign.man`；`gl-05-manual-verify-2026-12-24.json`）；教程完整块 **19/19**（`gl-05-tutorial-blocks-2026-12-24.json`）；片段 **66 块/19 完整/33 片段** + 逐例 **33/33**（`gl-05-fragments-2026-12-24.json`、`gl-05-fragments-check-2026-12-24.json`）；QEMU **8/8**（R16 门 07:34:35；QEMU 目标机，≠真机/干净 VM/Linux）。**HTML 312,043 B / `0d46e05d…` @07:37:40（md 134,926 B@07:37:12）**；新一期增量待 independent/Lead 复评（IR-13 原关闭覆盖旧 307,605/`c32f8156…`）。**GL-05 未关闭**（干净 VM 教程实跑缺、01–13 章骨架、D112/D113 设计稿、真机/arm64/物理 ENV_BLOCKED）。
- **GL-06**：只读核对；**18 模块 / 91 tests / 5,355 行**（`gl-06-dogfood-d0-2026-12-24.json`；verify PASS）；**未新增模块/测试（不堆行；D0.8 已停；GL-08 未落）**；**GL-06 未完成**（D1 文件 I/O、D4 LSP stdio、10k 性能、双端、DAP、最终报告；R-09）。
- **GL-07**：`contract-all -CheckOnly` **0 fail / 2 warn / 5 info**（warn：`termcheck` 不在 `--help` = **R-03**；`binary_stale` = lanc 07:19:09 早于 R16 源 07:20:27，待重建自消、非契约漂移；diagnostics/attrs/keywords/cli 全 PASS）；`contract-bi -CheckOnly` **0 fail / 1 warn / 3 info**（warn：`hashmap_entries` 仅在 03 不在 18 §7 → **R-11**；2026-12-22 曾 0 fail/0 warn）；证据 `gl-07-contract-diff-2026-12-24.*`/`gl-07-bi-contract-2026-12-24.*`；不改 18/03/核心。
- **当前状态（以 19/AGENTS 为准）**：H3 双复核 → **E02 EXECUTED_VERIFY；IR-24 CLOSED_BY_REVIEW；29FI 23/6/0/0（非 29/29；余 B01/B02/B03/B04/D01/E03）；readiness c3 4/24/0/4/1/0**；**40 发现 v18：CLOSED 23 / OPEN 8（P0 3：IR-01/02/03；P2 5：IR-28/29/35/38/39）；IR-40 已 CLOSED（P18c `adb4a4a3`）**；IR-39（`dev-latest` R27 仍存在、非 C+3、待用户删/决定）OPEN；IR-35/38 OPEN；F-03/F-02 OPEN；F-04 CLOSED_WITH_LIMITATIONS；**C+3 内部冻结/未发布；发布冻结（`release.yml` 已停 `56b9f52b`；不向 GitHub Release/dev-latest/pre-release/Assets 上传；内部包仅本地；其他 GitHub 正常）**；无发布；P0 不 waiver；L2。
- **B6 状态**：R15 完成（`83e45f74`；1789；门尝试2 741.2s/1789/0/6/146+QEMU 8/8；CI success）；R16 实现/测试完成（`688ca501`；1790；门尝试1 750.2s/1790/0/6/146+QEMU 8/8；**CI 待回填；R17 待续**）。
- **剩余请求/需 Lead/用户**：R-03（termcheck）、**R-11（新增；`hashmap_entries` 03↔18）**、binary_stale（待重建）、R-05（干净 VM 教程实跑）、R-09（GL-08→D1/D4→GL-06 最终版）、HTML 新一期增量复评、IR-39（用户删/留决定）、C+3 冻结/发布口径。详见 `gl-05-b6-manual-sync-2026-12-24.md`。

## 9. 2026-12-24 12:1x 十二期同步（B6-R16–R19；GL-05/06/07；v22/v23/B04/IR-41；R20 已提交；D153 图标）

> 触发：用户 12:1x“开始干活”→D154 解除暂停、全线恢复；主线 R19 完成、R20 已提交（`ff6bc1b3`；门 976.5s/1794/0/6/146+QEMU 8/8；CI 待回填；R22 `a62031e6`（门 910.1s/1796/0/6/146+QEMU 8/8；borrow 64；CI run `51517506048` 待回填；R23 待续））；B04 v4 A/B 确证 P1（D156）。**只改 docs 范围**；未改核心/测试/CI/状态/HANDOFF/19/AGENTS/主线 WIP；未跑 cargo/check/QEMU/VM；用现有 `lanc`（11:53:00 构建）跑示例/教程/契约/dogfood；未发布。详见 `docs/l9.5/gl-05-b6-manual-sync-r16-r19-2026-12-24.md`。

- **GL-05 手册/教程/示例/HTML（B6-R16–R19；R20 已提交但不写入本页保证）**：教程 §7.2 GAP-03 扩展 R16 移动/字段移动重挂、R17 多级移动链只取当前值、R18 字段到字段 Vec、R19 字段到字段数组/聚合（旧值可写；新值在 q/目标仍用时拒；目标最后使用后可用；逐项边界）；15 章 §15.3 同步。**示例 19 正例 + 15 负例 = 34/34**（新增 `19-gap03-move-rehome.man` + `negative/neg-gap03-r16-move.man`/`neg-gap03-r17-chain.man`/`neg-gap03-r18-field-vec.man`/`neg-gap03-r19-field-array.man`；`gl-05-manual-verify-2026-12-24-r16-r19.json`）；教程 **19/19**；片段 **66/19/33 + 33/33**；QEMU **8/8**（R20 门 12:13:39；`git_head 70f38784`；QEMU 目标机，≠真机/干净 VM/Linux）。**HTML：314,704 B / SHA256 `90db3fa1899d591d01983a4e5a3f3bf102fded6a120d9ae83e2989a90d8bbcde` @2026-12-24 12:19:05（md 137,136 B@12:16:12）**——**已归档**；**IR-42 更正后当前 HTML：316,467 B / `c3b87491…` @12:27:58（md 138,533 B@12:27:54；见 §10）**；新一期增量待 independent/Lead 复评（IR-13 原关闭覆盖旧 312,043/`0d46e05d…`）。**GL-05 未关闭**。**R-12 已升级 IR-42 [P0]（FP+FN/unsound；**非 R20 回归（P21 定论；R5+R1 既有；R18 依赖；R18/R19/R20 受影响；P20 原判撤回）**；R20 CI success 仍 HOLD/不 backfill/不 clean 收口（含既有 IR-42 缺陷；R20 非引入者）、R21 `4c6c80c2` 修复已验证（CI success+回填 `dd410ec0`））——见 §10；示例按轮分函数；不写 R18 同函数保证**。
- **GL-06**：只读核对 + 复跑 verify → **18 模块 / 91 tests / 5,355 行 PASS**（`gl-06-dogfood-d0-2026-12-24-r16-r19.json`）；**未新增模块/测试（不堆行；D0.8 已停；GL-08 未落）**；**GL-06 未完成**（D1 文件 I/O、D4 LSP stdio、10k 性能、双端、DAP、最终报告；R-09）。
- **GL-07**：`contract-all -CheckOnly` **0 fail / 2 warn / 5 info**（areas 全 PASS；warn：`termcheck` 不在 `--help`=R-03；`binary_stale` = lanc 11:53:00 早于最新 crate 源 11:54:48，待重建自消）；`contract-bi -CheckOnly` **0 fail / 1 warn / 3 info**（warn：`hashmap_entries` 仅在 03 不在 18 §7 → **R-11**；2026-12-22 曾 0 fail/0 warn）；证据 `gl-07-contract-diff-2026-12-24-r16-r19.*`/`gl-07-bi-contract-2026-12-24-r16-r19.*`；不改 18/03/核心。
- **当前状态（以 19/AGENTS 为准；v22/v23）**：**29FI 28/1/0/0**（B04、E03 PARTIAL；非 29/29）；**41 发现 / CLOSED 24 / OPEN 8（P0 3：IR-01/02/03；P1 1：IR-41；P2 4：IR-28/29/35/38）**；**B04=PARTIAL+候选；IR-41 CLOSED_BY_REVIEW（P1）；FI-FIND-05 关闭**（v4 A/B 真实注册表 unins001 + Start Menu target 均 exit0 但残留陈旧 unins000.dat/.exe + prefix；fresh clean；P0 不成立；repair task-36；P19e 已复核（P1 确证））；**IR-39/IR-40 CLOSED；dev-latest 已删/无 Release**；readiness 4/24；F-03/F-02 OPEN；F-04 CLOSED_WITH_LIMITATIONS；**C+3 内部冻结/未发布；发布冻结**；无发布；P0 不 waiver；L2。
- **B6 状态**：R16 `688ca501`（1790；门 750.2s；CI `8e0cb7e4`）；R17（1791；门 764.5s；CI `08ff3d6b`/`15999906`）；R18 `681d8c10`（1792；门 1134.3s；CI `6a657255`）；**R19 `94fd5592`（1793；门 927.9s/1793/0/6/146+QEMU 8/8；CI `70f38784`）**；**R20 `ff6bc1b3`（1794；门 976.5s/1794/0/6/146+QEMU 8/8；CI 待回填；R22 `a62031e6`（门 910.1s/1796/0/6/146+QEMU 8/8；borrow 64；CI run `51517506048` 待回填；R23 待续））**；本页只写 R16–R19 保证，R20 待下期。
- **Man 图标（D153；仅品牌资产）**：**彼岸花种子**（`assets/brand/man-icon/`：`man-icon.ico` 16–256 透明紧裁 + 各尺寸 PNG + 白底母版 + preview + `make_icon.py`；源 `seed-lycoris`；旧 D129“Man+花瓣”归档 `archive/d129-text-petals/`；根 README 已加图标）；**仅品牌资产；C+3/安装器/exe/快捷方式/编辑器/Pure 均未重打包/改资源/接入**；不夸大“已接入/已替换图标”；C+3 冻结；不发布。
- **剩余请求/需 Lead/用户**：R-03（termcheck）、**R-11（`hashmap_entries` 03↔18）**、**IR-42 [P0]（原 R-12；FP+FN；**非 R20 回归（P21 定论；R5+R1 既有；R18 依赖；R18/R19/R20 受影响；P20 原判撤回）**；R20 CI success 仍 HOLD/不 backfill/不 clean 收口（含既有 IR-42 缺陷；R20 非引入者）、R21 `4c6c80c2` 修复已验证（CI success+回填 `dd410ec0`）；主线分诊/修复/回归测试/门/CI）**、binary_stale（待重建后复跑）、R-05（干净 VM 教程实跑）、R-09（GL-08→D1/D4→GL-06 最终版）、HTML 新一期增量复评、B04/IR-41 P1 修复与 P20 复测、C+3 冻结/发布口径。详见 `gl-05-b6-manual-sync-r16-r19-2026-12-24.md` 与 §10。

## 10. 2026-12-24 12:5x IR-42 [P0] 更正 + 旧 HTML 归档（task-40；v26）

> 触发：independent P20 `a78dbcee` 把 R-12 升级 **IR-42 [P0] CLOSED_BY_REVIEW（P21b）**；Lead task-40。**只改 docs 范围**；未改核心/测试/CI/status/HANDOFF/19/AGENTS/主线 WIP；未跑 cargo/check/QEMU/VM；未发布；P0 不 waiver；L2。详见 `docs/l9.5/gl-05-r18-ir42-correction-2026-12-24.md`、`gl-05-html-archive-2026-12-24.md`。

- **IR-42 [P0] CLOSED_BY_REVIEW（P21b）（原 R-12；FP+FN；R18 同函数保证失效）**：同函数先 Vec 元素借用（`q=&mut *pv[0]`，甚至未读；或 R16 `v=w`+q）再做 R18 `sa.v=sb.v; q3=&mut *sa.v[0]` → **FP**：写旧 a3 误报 `E-BORROW-CONFLICT`；**FN/unsound**：写新 b3 被接受（exit0）；对照（R18 单独/拆函数/官方负例/标量/仅 push/R19 后/R18 后 R16）正确；P20 用 lanc 11:53:00 独立复现；****非 R20 回归（P21 `60cdf009` 定论：R5 `c318feaa`+R1 `4eec1911` 既有；R18 引入依赖；R18/R19/R20 均受影响，R20 非引入者；P20 原判已撤回）****；**R20 门虽过但含既有 IR-42 缺陷（非引入者）→ CI/回填暂缓/带 IR-42 缺陷跟踪；R21 `4c6c80c2` 修复已验证（CI success+回填 `dd410ec0`）**；**不写修复完成/不自行关闭**；**不得写 R18 同函数保证**；示例 19 仅按轮分函数（34/34 保留），不把跨轮组合写成 R18/R19 保证；R20 不写入本页保证。本线 12:28 用当时二进制（mtime 12:26:41；非 P20 的 11:53:00；**即 R21 `4c6c80c2`（门 805.9s/1795；CI success+回填 `dd410ec0`） 构建**）跑最小样例未复现 FP/FN；verify 对 R21 `4c6c80c2`（CI 待回填）（12:26:41）11 用例 11/11 正确——**均仅临时观察、非验收，不构成修复/关闭**（R21 未提交/无门/CI；需正式提交 + FP/FN 回归测试落库 + 门/CI + independent/Lead 复核；待 R19 vs R20 二分）。
- **旧 HTML 归档（已恢复并 SHA 匹配）**：`C:\Users\20823\Desktop\Man大文件\manual-html-archive-2026-12-24\` 含 306,698/`10f743b9…`（六期）、307,605/`c32f8156…`（七期）、312,043/`0d46e05d…`（十一期）、314,704/`90db3fa1…`（十二期；P20 匹配）、**316,467/`c3b87491…`（当前；IR-42 更正）** + `SHA256SUMS.txt`/`README.md`；旧桌面副本未保留，按 git 历史 md + `build_html.py` 确定性重建且 SHA 与历史记录一致；大文件不入库。当前桌面 HTML=**316,467/`c3b87491…` @12:27:58**（md 138,533 B@12:27:54）；新一期增量待复评；不改变 IR-13 旧覆盖；GL-05 未关闭。
- **v26 状态（以 19/AGENTS 为准）**：**42 发现 / CLOSED 24 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38）**；**29FI 28/1/0/0**（B04、E03 PARTIAL；非 29/29）；**B04=PARTIAL+候选；IR-41 CLOSED_BY_REVIEW（P1）；FI-FIND-05 关闭**（repair task-36；P20 复测待）；**R19 完成；R20 已提交但 CI/回填暂缓/带缺陷跟踪；R21 `4c6c80c2` 修复已验证（CI success+回填 `dd410ec0`）（WIP/未提交/未验证）**；**C+3 内部冻结/未发布；发布冻结；IR-39/40 CLOSED；dev-latest 已删/无 Release**；F-03/F-02 OPEN；F-04 CWL；readiness 4/24；D153 图标仅品牌资产（C+3/安装器/exe 未接入）；无发布；P0 不 waiver；L2。
- **GL-06/GL-07 不关闭**：GL-06 未完成（18/91/5,355；D1/D4/10k/双端/DAP/最终报告；R-09）；GL-07 contract-all 0 fail/2 warn/5 info（R-03/binary_stale；R20 CI success 仍 HOLD/不 backfill/不 clean 语境）、contract-bi 0 fail/1 warn/3 info（R-11）；不改 18/03/核心。
- **剩余请求/需 Lead/用户**：**IR-42 分诊/hotfix/回归测试/门/CI**（主线；R20 CI success 仍 HOLD/不 backfill/不 clean；R21 `4c6c80c2`（门 805.9s/1795；CI success+回填 `dd410ec0`））、R-03、R-11、binary_stale（重建后复跑）、R-05、R-09、HTML 新一期增量复评、B04/IR-41 P1 修复+P20 复测、C+3 冻结/发布口径。

**task-42 更正（P21/v26）**：**归因=非 R20**（R5 `c318feaa`+R1 `4eec1911` 既有；R18 依赖；R18/R19/R20 受影响；R20 非引入者；P20 原判撤回）；**R21 `4c6c80c2` 修复已验证**（verify R21 12:29:00 构建 11/11+P21 24/24；门 805.9s/1795/borrow 63；CI 待回填）；**IR-42 已 CLOSED_BY_REVIEW（P21b `0693c4c3`）**（R21 CI/回填、R18/R19 确认或代码链接受、P21b/Lead）；**R20 CI run `51507322840` success 仍 HOLD/不 backfill/不 clean**；**v26** 42/CLOSED 27/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4）；B04 fixed-build EXECUTED_VERIFY（限定；非 C+3）/C+3 旧 B04 PARTIAL；IR-41 CLOSED；29FI 28/1；C+3 冻结/未发布；IR-39/40 CLOSED；dev-latest 已删/无 Release；GL-05/06/07 未关闭；无发布；P0 不 waiver；L2。

## 11. 2026-12-24 13:2x P21 归因更正（**非 R20**）+ R21/IR-42 + v26（task-42）

> 触发：independent P21 `60cdf009` 定论 + Lead task-42。只改 docs 范围；未改核心/测试/CI/status/HANDOFF/19/AGENTS/主线 WIP；未跑 cargo/check/QEMU/VM；未发布；P0 不 waiver；L2。详见 `gl-05-r18-ir42-correction-2026-12-24.md`。

- **归因更正（P21）：非 R20 回归**；P20 的“R20 回归高置信”撤回。根因：**R5 `c318feaa`**（非入口块 `vec_push` 仅入口映射）+ **R1 `4eec1911`**（静态 `holder_base` 回退）既有；**R18 `681d8c10` 引入依赖**（字段到字段 Vec 传播依赖 `vec_push` 映射）；**R18/R19/R20 均受影响，R20 非引入者**；R16 不触发。机理：直线块 `bb2` 的 `vec_push(sa.v/sb.v)` 在 R5 门控下丢映射 → R18 传播缺失 → `q3` 回退 R1 静态 `holder_base[sa]`=旧 a3 → **FP 旧 a3 + FN 新 b3**。
- **IR-42 已 CLOSED_BY_REVIEW（P21b `0693c4c3`）（P0；不写修复完成/不自行关闭；GAP-03/GL-11c OPEN）**：**R21 `4c6c80c2` 修复已验证**——直线块判定+`vec_push` 门控；borrow 63；测试 1795；新测试 `same_fn_vec_borrow_then_field_vec_move` 2 允+2 拒；门 805.9s/1795/0/6/146+QEMU 8/8；verify R21 构建 12:29:00 11/11 + P21 24/24（FP 0/FN 0/对照 0 误）；**仍待**：R21 CI run `51512273795` success + backfill、R18/R19 复现确认或代码链接受、P21b/Lead；R22 `a62031e6`（门 910.1s/1796/0/6/146+QEMU 8/8；borrow 64；CI run `51517506048` 待回填；R23 待续）。**R20 CI run `51507322840` success 但仍 HOLD/不 backfill/不 clean 收口（非引入者；含既有 IR-42 缺陷）**。
- **手册/示例**：教程 §7.2、15 章 §15.3、14 章、sync/requests/plan 全部改为非 R20 归因；**不写 R18 同函数保证**；示例 19 继续按轮分函数（**34/34**；R21 12:29 构建重跑 → `gl-05-manual-verify-2026-12-24-p21.json`；教程 19/19、片段 33/33 → `-p21`；仅新快照，非修复/关闭）；历史 `-ir42` 证据保留（12:26:41 R21 WIP；不作验收）。
- **HTML**：重建 **318,122 B / `254477a16692670f9e6da7ced7f32d535b31044ea50015bbb0628c51296a6bc9` @13:02:51**（md 142,025 B@13:02:51）；归档 `Man大文件\manual-html-archive-2026-12-24\` 现 **7 份 HTML**（含 316,467/`c3b87491…`、318,122/`254477a1…` 与 **317,442/`3e1ec92a…`**）+ README/SHA256SUMS；新一期增量待 P21b/Lead；IR-13 旧覆盖不变；GL-05 未关闭。
- **v26**：42 发现/CLOSED 27/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38）；29FI 28/1；B04 fixed-build EXECUTED_VERIFY（限定；非 C+3）/C+3 旧 B04-PARTIAL；IR-41 CLOSED（repair task-36 修复 `89e7dfbe`/`4c014919`；TEMP full-fix 零残留；P20b 干净 VM 待跑；full-fix docs 待；不关闭）；R20 HOLD；R21 CI success + 回填 `dd410ec0`；C+3 冻结/未发布；IR-39/40 CLOSED；dev-latest 已删/无 Release；D153 图标仅资产；**GL-05/06/07 不关闭**；无发布；P0 不 waiver；L2。
- **剩余请求/需 Lead/用户**：IR-42 关闭条件（R21 CI/backfill、R18/R19 确认或代码链接受、P21b/Lead）；R-03、R-11、binary_stale（R21 重建后复跑）、R-05、R-09、HTML 增量复评、B04/IR-41 P1 修复+P20b、C+3 冻结/发布口径。

## 12. 2026-12-24 13:4x P21b 后同步（IR-42/IR-41 CLOSED、B04 fixed-build、29FI 28/1、v26、R22/R23；task-45）

> 触发：independent P21b `0693c4c3`；Lead task-45。只改 docs 范围；未改核心/测试/CI/status/HANDOFF/19/AGENTS/主线 WIP；未跑 cargo/check/QEMU/VM；未发布；P0 不 waiver；L2。详见 `gl-05-r18-ir42-correction-2026-12-24.md`、`gl-05-html-archive-2026-12-24.md`。
> **时点说明**：§12 为 13:4x（P21b 后）时点；**C+4 已于 13:3x 经用户批准启动（D167），最新 C+4 状态见 §13 与第 18 章**（不写“C+4 未定”作为当前）。

- **IR-42 → CLOSED_BY_REVIEW（P0；P21b `0693c4c3`）**：非 R20（R5 `c318feaa`+R1 `4eec1911` 既有；R18 `681d8c10` 引入依赖；R18/R19/R20 均受影响、R20 非引入者；P20 原判撤回）；R21 `4c6c80c2` 修复（borrow 63；测试 1795；新测试 `same_fn_vec_borrow_then_field_vec_move` 2 允+2 拒；门 805.9s/1795/0/6/146+QEMU 8/8；verify 11/11+P21 24/24）；R21 CI run `51512273795` success + 回填 `dd410ec0`（仅 ci）；docs `d83dba06` 非 R20；**R22 `a62031e6` 归因矩阵**（R18/R19/R20 各 5/11；R21 11/11；R20 `*r0` 边界回归；borrow 64；测试 1796；无核心改动；门 910.1s/1796/0/6/146+QEMU 8/8；CI run `51517506048` 待回填）；**GAP-03/GL-11c 仍 OPEN/P0 不 waiver**；R21 后残余风险（条件/循环 `vec_push` 保守 FP、R1 其它非直线块回退 FP、直线块顺序假设）→ R22+ 探针（非阻断）；**R20 仍 HOLD/不 backfill/不 clean（非引入者）**。
- **IR-41 → CLOSED_BY_REVIEW（P1）；FI-FIND-05 关闭**：P20b clean Win11 VM Fresh/A/B/L 4/4 PASS（单一 unins000；零残留；L 旧 C3 中断→fixed 新装）；verify `8aeed473`/`verify-b04-repair-496-p20b-*` PASS 4/4；P21b 核验；raw `C:\ManVM\winfi-b04-p20b\` + 归档 `Man大文件\winfi-round2-2026-12-24\b04-p20b-results\`。
- **B04 → fixed-build `EXECUTED_VERIFY`（限定；非 C+3）**：full-fix `feb2fe1d…`（repair `89e7dfbe`/`4c014919`；full-fix docs `297df6c0`）；**C+3/E4 旧构建（旧 C3 `fb79f43c…`）B04 仍 PARTIAL**（C+3 冻结未重打，不回溯）。
- **29FI → 采纳 `28/1/0/0`**（B04 fixed-build PASS **非 C+3**；E03 PARTIAL；C+3/E4 旧 B04-PARTIAL；**非 29/29**）；**readiness c3 → 4/24/0/4/1/0 保持**（不因 post-C 修复上调 C+3 计数；C+4 另算）；F-03/F-02 OPEN；F-04 CWL。
- **v26**：**42 发现；CLOSED_BY_REVIEW 27；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38）**；IR-39/40 CLOSED；dev-latest 已删/无 Release；**C+3 冻结；C+4 未定/待用户决定（未启动，不代签）**；发布冻结；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。
- **R22/R23**：R22 `a62031e6`（门 910.1s/1796/0/6/146+QEMU 8/8；borrow 64；CI run `51517506048` 待回填）；R23 待续；R20 HOLD；B6 不入 C+3。
- **GL-07 现状（13:27 复跑）**：`contract-all` **0 fail/2 warn/5 info**（R-03 termcheck；binary_stale=lanc 12:29:00 < crate 源 13:07:25，瞬态）；`contract-bi` **0 fail/1 warn/3 info**（R-11 `hashmap_entries`）；证据 `gl-07-*-2026-12-24-p21b.*`；不改 18/03/核心；不宣称 0 warn。
- **HTML**：当前 **317,442 B / `3e1ec92a60334c9b724eaf88e458737c3a89dd63f9e2fe78b357963b7774d746` @13:27:44**（md 141,460 B@13:27:44）；归档 `Man大文件\manual-html-archive-2026-12-24\` 7 份 HTML（含 318,122/`254477a1…` 与 317,442/`3e1ec92a…`）+ README/SHA256SUMS；新一期增量待 P21c/Lead；IR-13 旧覆盖不变；GL-05 未关闭。
- **GL-05/06/07 不关闭**：GL-05 未关闭（干净 VM 教程实跑缺 R-05、01–13 章骨架、D112/D113 设计稿、真机/arm64 物理）；GL-06 未完成（18/91/5,355；D1/D4/10k/双端/DAP/最终报告；R-09；未新增模块）；GL-07 如上（R-03/R-11 待 Lead/设计 owner）。
- **剩余请求/需 Lead/用户**：C+4 决定/范围/构建/复测（用户/Lead；未启动）；R-03、R-11、binary_stale（R22/R23 重建后复跑）、R-05、R-09、HTML 增量复评、IR-28/29/35/38、F-03/F-02、C+3 冻结/发布口径；**不写 GL-05/06/07 关闭/29/29/29FI 全过/R20 clean/发布**。

## 13. 2026-12-24 17:1x C+4 内部候选 + D171/D174 同步（task-50；D175 恢复；**D176/D177 更新见 §14/§15**）

> 触发：用户 17:17「开工干活」→ D175 恢复；Lead task-50；与 verify task-48、independent task-51（P22）对齐。只改 docs 范围；未改设计规范正文/status/HANDOFF/19/AGENTS/核心/CI/C+4 归档/C+3/C+2/主线 WIP；未跑 cargo/check/QEMU/VM；**不写 C+4 已验收/已通过/release-ready/已发布**；P0 不 waiver；L2；不代签。**C+4 文档见新增第 18 章**；证据 `gl-05-c4-docs-sync-2026-12-24.md`、`gl-05-html-archive-2026-12-24.md`。

### 13.1 C+4 内部候选（当前：内部候选/未完成验收/非 release-ready/未发布）

- **pinned / archive**：pinned head **`7539ff37ec5d92394510af6412a2b72883ec8d0b038bd9e731165bb5af0e5866`**（D168；= R22 `a62031e6` + D153 图标 + B04 修 + P21b/D167 docs）；archive **`Man大文件\candidate-c4-7539ff37`**（35 文件 ≈724 MB；**10 items** = 9 assets + release-provenance；`SHA256SUMS` 6 行、`SHA256SUMS-linux` 4 行；`ARCHIVE-SHA256.json`；`R22-CI-BACKFILL-POSTPIN.md` post-pin 追加）；**local build**（`is_release=false`/`is_signed=false`/`run_id=local`；非 GHA/未签名）。
- **交付关键件**：Windows full installer **`ManLang-Setup-0.1.0-x64.exe`**（91,416,132 B；sha256 **`9fd247203044a2ec603cf3e19995d6095afed859a5fbfbce0289f7277d096ed5`**）；Linux tar `3482de67…`（174,204,804 B）；deb/rpm/full zip/portable；`install.sh` `38645def…`（=C+3 交付，33,373 B；运行期校验 C+4 sums）；**`install.sh` 不在 tar 内**。
- **范围**：B6 R1–R22（R21/R22；GAP-03/GL-11c OPEN）+ **D153 图标**（安装器/快捷方式/man.ico/Setup/unins；`lanc.exe` PE 图标仍未嵌入）+ **B04 installer fix**（`[InstallDelete]`/`[UninstallDelete]`；旧 C3 中断→C+4 新装→单一 `unins000`）；**不含 R23+ / R20 回填 / R-03 / R-11 / E03**；C+3/C+2 未动（C+3 冻结/不重打；C+3 旧 B04 PARTIAL 保留）；R20 HOLD/不 backfill/不 clean。
- **验证状态（截至 17:2x；详见第 18 章 §18.4）**：**Windows clean VM P20b+图标 PASS 4/4**（Fresh/A/B/L；`failed_checks=[]`；installer `9fd24720…`；单次/VM；B shortcut silent；图标为程序断言）；**archive/pinned/图标/Linux 静态 audit PASS 24/24**；**29FI 28/1/0/0**（B04 C+4 fixed-build；E03 PARTIAL；非 29/29）；**readiness c3 4/24 保持、C+4 独立 4/24**；**Linux clean VM/final：PENDING**（D175 后 verify task-48 正在跑 phase2；未报前不得写通过）；**C+4 最终验收待 verify Linux/final + independent P22 + Lead/用户**；不代签。
- **C+3/C+2**：C+3（E4 `9b504a93`）冻结；C+2 保留；归档未动。
- **D176 更新（历史；D177 见 §15）**：D176 时 IR-43 [P0] OPEN → C+4 受影响、不验收；**D177：IR-43 已由 R23 `304ff0ab` 修复并 CLOSED_BY_REVIEW，但 C+4 仍含旧 IR-43（pinned `7539ff37`）→ 冻结/不可验收/不重打/不发布/final DEFERRED；R23/R24 不进 C+4；C+5 待用户决定（未定）**。
- **变更/已知限制**：C+4 相对 C+3 的变更见第 18 章 §18.3；已知限制见 §18.5（`lanc.exe` PE 图标未嵌入、Linux clean VM PASS 43/0/1 的 rpm/E03 NOTE 限制、B shortcut silent/单次 VM、E03 PARTIAL、R-03/R-11 延后、R20 HOLD、R23/R24 不含、GAP-03/GL-11c/GAP-07/25 OPEN、C+4 含旧 IR-43 → 冻结/DEFERRED、非 release-ready 等）。
- **R22 clean 收口**：R22 `a62031e6` 门 910.1s/1796/0/6/146+QEMU 8/8；**CI run `51517506048` = success（4 job 全绿；仅 ci；release 未触发）+ 回填 `fee5bfc9`（docs-only，post-pin；archive pin 时 pending 保留、不重打）**。
- **v27**：42 发现 / CLOSED_BY_REVIEW 27 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38）；IR-42/IR-41 CLOSED；FI-FIND-05 关闭；**R23 未启动（D170/D175 主线先审计已写完的，不推 R23）**；R20 HOLD；发布冻结；无 Release/dev-latest；F-03/F-02 OPEN；F-04 CWL；Gate-L 未过；1.0 未完成。

### 13.2 D171 / D174 / 审查报告口径

- **D171（OQ-SCOPE-01 裁决 A）**：**BOMB-01 = 1.0 全清单**（W2/P5、完整 U5、GAP-26、原后-BOMB 长尾/非产品线等 1.0 项全部 BOMB-01 前置；硬平台/硬件边界、服务器（D108）、Xtensa Tier3（D109）、D112 后续新项、GAP-32b 真实 Ascend 硬件、Windows 内核反作弊/受保护会话/DRM 除外）；不改语言/不新增 Gate；**1.0 未完成**；C+4 不含 R23+。
- **D174**：**优化要求已从设计清单删除并停止优化线**；不实施/不合并；**默认 release/兼容性不变**（D173 0-risk 保留）；**当前设计清单、手册与建议中不把优化列为要求**；历史优化/审查材料仅存档。
- **设计清单审查报告**：`docs/l9.5/design-list-review-2026-12-24.md` 已由 Lead 标注 **D174 历史**（优化相关部分为历史；D171 裁决/其余审查发现/恢复审计保留）；本手册仅引用其历史存档地位，**不作为当前要求**。
- **恢复后主线先审计已写完的、不推 R23（D170/D175）**；C+4 文档同步不改变该口径。

### 13.3 GL-07 现状（17:19 复跑；只读，不改 18/核心）

- `contract-all -CheckOnly` → **0 fail / 2 warn / 5 info（PASS）**：warn=①`termcheck` 不在 `--help`（**R-03** 仍在，延后/不纳入 C+4）②`binary_stale`（lanc 12:29:00 < 最新 crate 源 13:07:25；瞬态，待重建后复跑）；证据 `gl-07-contract-diff-2026-12-24-c4.{md,json}`。
- `contract-bi -CheckOnly` → **0 fail / 1 warn / 3 info（PASS）**：warn=`hashmap_entries` 仅在 03 不在 18 §7（**R-11** 仍在，延后/不纳入 C+4）；证据 `gl-07-bi-contract-2026-12-24-c4.*`。
- 不改 18/03/核心；不宣称 0 warn；R-03/R-11 待 Lead/设计 owner。

### 13.4 手册/示例/HTML 与归档

- 新增 **第 18 章** `18-C+4内部候选与已知限制（未发布）.md`（身份/范围/获取校验/变更/已知限制/验证状态/文档口径/证据）；第 17 章加 C+4 指针；教程维护注加 C+4/D171/D174；README 章表/§13；`gl-05-c4-docs-sync-2026-12-24.md`。
- **示例 19 仍按轮分函数**；**34/34**（`gl-05-manual-verify-2026-12-24-c4.json`）；教程 **19/19**（`gl-05-tutorial-blocks-2026-12-24-c4.json`）；片段 **33/33**（`gl-05-fragments-*-2026-12-24-c4.json`；66/19/33 不变量 PASS）；**lanc 12:29:00（R21 构建；R22 无核心改动）**——仅快照，不替代 R22/C+4 构建与 Linux clean VM。
- **HTML 当前（§13 时点；D176 后见 §14.5）**：**318,127 B / SHA256 `11eaa7645bbeb959bc2c852299568d221f01ddc466b43523459b7d7f30530d69` @2026-12-24 17:22:38**（md 142,012 B@17:22:38；教程维护注含 C+4/D171/D174）；归档 `Man大文件\manual-html-archive-2026-12-24\` 当时 **8 份 HTML**（含 317,442/`3e1ec92a…`、**318,127/`11eaa764…`**）+ README/SHA256SUMS（复算全部 MATCH）；新一期增量待 Lead/independent 复评；IR-13 旧覆盖不变；GL-05 未关闭。
- **GL-05/06/07 不关闭**：GL-05 未关闭；GL-06 未完成（18/91/5,355；D1/D4/10k/双端/DAP/最终报告；R-09）；GL-07 如上。
- **剩余/需 Lead·用户·verify·independent（§13 时点；D176 后见 §14）**：**Linux clean VM/final（verify task-48）→ C+4 29FI/readiness 定稿 → P22/Lead/用户验收决定**（未完成前保持 pending/内部候选；**D176：IR-43 → C+4 不验收/final DEFERRED**）；R-03、R-11；binary_stale（重建后复跑）；R-05、R-09；IR-28/29/35/38；F-03/F-02；C+3 冻结/发布口径；R23 待 Lead 审计确认后再启；**不写 C+4 已验收/release-ready/已发布、GL-05/06/07 关闭、29/29、R20 clean**。

## 14. 2026-12-24 17:3x D176：IR-43 [P0]（OPEN → D177 CLOSED_BY_REVIEW via R23）→ C+4 含旧 IR-43 仍冻结/DEFERRED + IR-44 [P2] → CLOSED_BY_REVIEW（P22b；task-54）

> 触发：D176（主线审计 `3f0c90e2` + independent P22；Lead task-54）。只改 docs 范围；未改设计规范正文/status/HANDOFF/19/AGENTS/核心/CI/C+4 归档/C+3/C+2/主线 WIP；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。详见第 18 章、`docs/l9.5/mainline-audit-2026-12-24.md`、`independent-review-p22-c4-audit-d171-d174-2026-12-24.md`、`gl-05-c4-docs-sync-2026-12-24.md`。

### 14.1 IR-43 [P0]（D176 OPEN → **D177 CLOSED_BY_REVIEW via R23**；条件多候选 `vec_push` + 重借用 → unsound FN；C+4 含旧 IR-43 仍冻结/DEFERRED；见 §15）

- **探针**（`struct SV{v:Vec<&mut i64>}`）：`if flag { vec_push(sv.v,&mut a3) } else { vec_push(sv.v,&mut b3) }`；`q=&mut *sv.v[0]`；随后写 `b3`（C1）/`a3`（C2）/两者（C3）→ Man **R22 代码 `lanc --check` exit0（接受）**，应拒 → **unsound FN**（**R23 已修，修复后 C1–C3 拒**）；**L1 循环单候选（`while i<1 { vec_push(sv.v,&mut a3) }` 后写 a3）→ 拒（exit1 `E-BORROW-CONFLICT`；与 rustc E0499 一致；正确保守拒，非 FP）**。
- **机理**：非直线块 `vec_push` 记 `vec_ambig` 且不登记 `field_base`；条件两候选基（a3/b3）→ `holder_base[sv]` 歧义为 None；q 重借用映射缺失 → root 回退聚合根 `sv` → q 事实 root=sv（非 a3/b3）→ 写 a3/b3 不与 q 冲突（FN）；循环单候选只有 a3 事实 → 保守拒。
- **与 IR-42/R-12 区别**：R-12 是**直线块**内先 Vec 元素借用再 R18（R21 已修）；IR-43 是**条件/循环块**内 `vec_push` 候选基歧义（R21 文档/P21 曾列“条件/循环 `vec_push` 保守歧义未测”，本轮实测其中**条件多候选为 FN**）。更早构建（R18–R21）与 C+3 未测，**不声称起于何轮**；R23 修复前不得宣称 GAP-03/C+4 干净。
- **影响**：安全漏报（写被借 a3/b3 被接受）；**GAP-03（P0）未闭**；**C+4 pinned `7539ff37`（含 R22 代码）受影响**；C+4 非 release-ready；R20 HOLD 不影响本项（R21/R22 代码同样）。
- **状态/处置（D177 更新）**：**IR-43 → CLOSED_BY_REVIEW（P0；fix=R23 `304ff0ab`；P22c `7086ab0e`）**；R23 门 912.5s/1797/0/6/146+QEMU 8/8；CI `51559858554` success+回填 `dfe2f010`；P22c 复核 C1–C3 拒、L1 正确拒、R-12 11/11；**C+4 仍含旧 IR-43（pinned `7539ff37`；R23 不进 C+4）→ 冻结/不可验收/不可关闭/不重打/不发布/final DEFERRED；C+5 待用户决定（未定）；P0 不 waiver**。
- **修复建议（待 Lead/主线）**：`vec_ambig` 且多候选基的 Vec 重借用保守生成**多基事实**（a3 与 b3 各一条，或整聚合代理+逐元素基，复用 R14 动态多基机制），使写任一候选基在 q 活跃时被拒；新增 C1–C3（拒）+ L1/对照（Rust 一致）+ R-12 11 用例保持；R1 静态 `holder_base` active-base 校验次之；`straight_blocks` lowering 块序边界保留说明。

### 14.2 C+4 状态（D176 更新）

- **C+4 = 内部候选；含旧 IR-43 → 冻结/不可验收/非 release-ready/不可关闭/final DEFERRED**；不重打 C+4、不发布；C+5 待用户决定（未定）；P0 不 waiver。
- 已验（D177：证据齐；限定）：Windows clean VM P20b+图标 **PASS 4/4**（Fresh/A/B/L；`failed_checks=[]`）；audit **PASS 24/24**；**Linux clean VM PASS 43/0/1**（QEMU TCG/Ubuntu 24.04.5；phase1 staging→phase2 离线；tar/deb/install.sh/零残留/SBOM/C+4 sums；rpm NOTE/ENV；E03 build NOTE；`verify-c4-linux-2026-12-24.*`；raw `Man大文件\c4-linux-results\`）；**IR-43 独立复现**（C+4 pinned portable `377eba05…`：C1–C3 rc=0 UNSOUND_FN；L1 rc=1 E-BORROW-CONFLICT 正确拒；`verify-ir43-repro-2026-12-24.*`）；**29FI 28/1/0/0**（B04 C+4 fixed-build；E03 PARTIAL；非 29/29）；readiness c3 **4/24** 保持、C+4 独立 **4/24**；**证据齐但不构成 C+4 验收**；final DEFERRED（C+5 待用户）。
- C+3 冻结/不重打；C+2 未动；C+4 archive 未动；R23 不进 C+4；R22 clean 收口仍为 R22 门/CI 记录，但 **C+4 含 R22 代码 → 受 IR-43 阻断**。
- **不写**：C+4 已验收/已通过/release-ready/已关闭/已发布；C+4 final 通过；29/29。

### 14.3 IR-44 [P2] → CLOSED_BY_REVIEW（P22b；与 Lead 修复对齐；非产品/非阻断）

- P22 发现（`IR-44-a/b/c`）：Gate 与 D171 A 残留冲突；D175 恢复后部分设计/规划/审查横幅仍“暂停”；设计 README GAP 索引仍 `GAP-01..31`、review F-05/§4 与 BOMB §6 残留。
- **Lead 负责**：Gate/设计 README/review/BOMB §6 等设计侧修复（D176 `629920c1`；P22 `2223913e`）；**docs 线不改设计规范正文/共享状态/OQ/AGENTS/HANDOFF/manifest**。
- **docs 线同步（本轮）**：manual 第 18 章、README §14、第 17 章注、教程 §7.2/维护注、`gl-05-c4-docs-sync`、requests/plan/sync/gl-06/dogfood/gl-07：**D175 恢复/D176 横幅、GAP 编号 01..33、IR-43 说明**；历史优化/审查材料仅 `设计文档/19`/review；审查报告标历史；本手册不把已删除优化项列为当前要求。
- **GAP 编号（当前）**：**GAP-01..33**（含 32a/32b；27 已删除；优化项撤销后不新增编号；历史见 19/review）。
- **IR-44 状态**：**CLOSED_BY_REVIEW（P2；P22b `23045dbe`；D176 `629920c1` 修复复检通过；残留 2 项非阻断）**；**不阻断 C+4 Linux/final 本身，但 C+4 验收仍受 IR-43 阻断**。

### 14.4 D175/D176 状态与 v29

- **D175**：用户 17:17「开工干活」→ 恢复工作；主线先审计已写完的、不推 R23（D170）；verify C+4 Linux/final；docs C+4 同步；independent P22；repair 待命；D174 优化删除/停止不恢复；默认/兼容性不变。
- **D176**：接受主线审计 `3f0c90e2`；**IR-43 P0 → C+4 不验收**；**R23 授权为 IR-43 修复轮（B6-R23/40；尚未启动/未完成；不进 C+4）**；IR-44 P2 → CLOSED_BY_REVIEW（P22b）；**v29：44 发现 / CLOSED_BY_REVIEW 27 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 8（P0 4：IR-01/02/03/43；P1 0；P2 4：IR-28/29/35/38）**。
- IR-42/IR-41 CLOSED；FI-FIND-05 关闭；R22 clean 收口（CI `51517506048` success + 回填 `fee5bfc9`）；R20 HOLD；C+3 冻结；C+2 未动；发布冻结；无 Release/dev-latest；F-03/F-02 OPEN；F-04 CWL；Gate-L 未过；1.0 未完成；P0 不 waiver；L2；**GL-05/06/07 未关闭**。

### 14.5 手册/HTML/示例/证据（D176 时点；当前见 §15.5）

- 更新：第 18 章（IR-43/IR-44/C+4 不验收/final DEFERRED/R23 不进 C+4/v29）、第 17 章注、教程 §7.2（IR-43 现象/机理/状态）+ 维护注（D175/D176/GAP 01..33）、15 章 GAP-03 边界、14 章、README §14；`gl-05-c4-docs-sync`、`gl-05-html-archive`、requests/plan/sync/gl-06/dogfood/gl-07。
- **HTML（D176 时点；当前见 §16）**：**319,864 B / SHA256 `f84b4e17…` @2026-12-24 18:38:36**（md 143,519 B）；归档 `Man大文件\manual-html-archive-2026-12-24\` 现 **10 份 HTML** + README/SHA256SUMS（复算全部 MATCH）。
- 重跑（lanc 12:29:00；R21 构建；R22 无核心改动）：示例 **34/34**（`gl-05-manual-verify-2026-12-24-d176.json`）；教程 **19/19**（`-tutorial-blocks-...-d176.json`）；片段 **33/33**（`-fragments-*`；66/19/33 不变量 PASS）；仅快照。
- **GL-07 现状（17:19 复跑；D176 未改代码）**：contract-all **0 fail/2 warn/5 info**（R-03 termcheck；binary_stale=lanc 12:29:00 < crate 源 13:07:25，瞬态）；contract-bi **0 fail/1 warn/3 info**（R-11）；证据 `gl-07-*-2026-12-24-c4.*`；R-03/R-11 延后；不改 18/03/核心；不宣称 0 warn。
- **仍待/下一轮**：**R23 修复 IR-43（C1–C3/L1/R-12/门/CI）→ 重建/复评 C+4 或新候选（Lead/用户处置）**；verify Linux clean VM/final；IR-44 已由 P22b 复检关闭（CLOSED_BY_REVIEW；残留 2 项非阻断）；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02；C+3 冻结/发布口径；**不写 C+4 已验收/release-ready/已关闭/已发布、GL-05/06/07 关闭、29/29、R20 clean、优化为当前要求**。

## 15. 2026-12-24 18:4x D177/v30：R23 收口 + IR-43 CLOSED_BY_REVIEW + verify C+4 final（证据齐/仍冻结 DEFERRED）+ L1 修正（task-55）

> 触发：R23 收口/IR-43 复核关闭（P22c `7086ab0e`）；verify `f84899ee`（Linux clean VM 43/0/1 + IR-43 复现 + C+4 final）；Lead task-55（L1 标注修正 + D177/v30 同步）。只改 docs 范围；未改设计规范正文/status/HANDOFF/19/AGENTS/核心/CI/C+4 归档/C+3/C+2/主线 WIP；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。详见第 18 章、`gl-05-c4-docs-sync-2026-12-24.md`、`mainline-40-rounds-*` B6-R23/R24、`verify-c4-{linux,final}-2026-12-24.*`、`verify-ir43-repro-2026-12-24.*`、`independent-review-p22-*` §11。

### 15.1 R23 收口 → IR-43 CLOSED_BY_REVIEW（P0）

- **R23 `304ff0ab`**（B6-R23/40；仅 `crates/l-borrow/src/check.rs` +177、`crates/lanc/tests/borrow_soundness.rs` +76；无其它 crates/Cargo/CI/C+4/C+3/C+2）：IR-43 修复（条件/循环多候选 `vec_push` 保守多基映射；测试 `conditional_multi_candidate_vec_push_rejects_aliases` 5 拒+4 允；`borrow_soundness` 65/65；R-12 11/11）；**门 912.5s/1797/0/6/146+QEMU 8/8（17:37:36–17:52:49）**；**CI run `51559858554` = success（4 job 全绿；仅 `ci`；release 未触发）**；**回填 `dfe2f010`**（docs-only）。
- **IR-43 → CLOSED_BY_REVIEW（P0；P22c `7086ab0e`）**：P22c 独立复核——C1–C3 **拒（exit1 `E-BORROW-CONFLICT`）**；**L1 拒（exit1；正确保守拒）**；A/B 对照符合；R-12 11/11；测试落库；范围仅 `check.rs`+`borrow_soundness.rs`；**不宣称全部条件/循环/GAP-03 关闭**（GAP-03/GL-11c/GAP-07/25 仍 OPEN；未穷举 3+ 候选/嵌套字段条件 push/条件 push+R18/动态下标混合；R1 静态回退非直线块仍可能 FP）。
- **注意**：**R23 修复不进 C+4**；C+4 pinned `7539ff37` 仍是 R22 代码（含旧 IR-43）。

### 15.2 verify C+4 final（`f84899ee`）：证据齐，但 C+4 仍冻结/DEFERRED

- **Linux clean VM：PASS 43 / 0 FAIL / 1 NOTE**（QEMU TCG；Ubuntu 24.04.5 LTS；phase1 在线 staging → phase2 `-nic none` 离线（仅 lo）；tar 安装/卸载/零残留/用户文件保留/二次卸载幂等；deb dpkg 安装/卸载/零残留/SBOM 两路径一致；`install.sh` + **C+4 sums**；doctor 0/0；manifest commit `7539ff37`；SBOM SPDX-2.3/MITNC；`lanc new hello`；**rpm 未原生/离线（NOTE/ENV）**；**E03 build 环境 NOTE**；单次 VM/TCG）——`verify-c4-linux-2026-12-24.*`；raw `Man大文件\c4-linux-results\`；`verify-c4-linux-phase1-stage.txt`/phase2/run.log。
- **IR-43 独立复现（verify）**：用 **C+4 pinned portable `bin/lanc.exe`**（sha `377eba05…`；commit `7539ff37`；未用 R23 WIP）：**C1/C2/C3 rc=0（接受）= UNSOUND_FN**；**L1 rc=1 `E-BORROW-CONFLICT`（正确拒，非 FP）**；A1–A4/B1 符合；rustc 1.100.1：C1–C3 E0506、L1 E0499+E0506；`verify-ir43-repro-2026-12-24.*`。
- **C+4 final 证据汇总**：Windows P20b+图标 4/4；audit 24/24；Linux 43/0/1；IR-43 复现；R22 CI success+回填 `fee5bfc9`；29FI **28/1**；readiness c3 **4/24**、C+4 独立 **4/24**；`verify-c4-final-2026-12-24.*`。
- **C+4 最终口径**：证据齐，**但 C+4 pinned `7539ff37` 仍含旧 IR-43 → 冻结/不可验收/非 release-ready/不可关闭/不重打/不发布/final DEFERRED；R23 不进 C+4；C+5 是否新建待用户决定（未定）**；不写 C+4 已验收/已通过/已关闭/已发布；P0 不 waiver。C+3 冻结/C+2 未动；R20 HOLD。

### 15.3 L1 事实修正（P22c / task-55）

- 此前 manual 14 L168 与 18 的 IR-43 行把 **L1 循环单候选**写成“FP”，有误：**L1 = Man exit1（`E-BORROW-CONFLICT`），与 rustc E0499 一致 → 正确保守拒，非 FP**；**C1–C3 才是 FN**（R23 已修，修复后拒；P22c 复核）。本轮已修正 manual 14/18、README §14/§15、教程 §7.2/维护注、15/17 章、requests/plan/sync/gl-06/gl-07/c4 sync（不新开 IR；非产品/非阻断）。

### 15.4 R24（扩展回归；不进 C+4；D178 更正：R24 基线 FN 7 类，R25/R26 修，IR-45 关闭，见 §16）

- **R24 `eb2fd0d2`**：IR-43 扩展覆盖（条件多候选 `vec_push` 泛化回归：3 候选/嵌套字段/R18 覆盖与条件源/运行时下标/循环 if；**无核心代码改动**；`conditional_multi_candidate_vec_push_extended_coverage` 7 拒+3 允；`borrow_soundness` 65→66；总测试 1797→1798）；**门 `818.1s/1798/0/6/146+QEMU 8/8` 通过（18:14:41–18:28:20）**；**CI/回填 `97328c74` 已完成**（不得写 R24 CI/回填已过/已验收）；**不修 IR-43（R23 已修）；不是新候选；不进 C+4**；R24+ 后续待 Lead。

### 15.5 v30 / 状态 / HTML / 证据（D177 时点；当前见 §16）

- **v30**：44 发现 / CLOSED_BY_REVIEW 28 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 7（**P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38**）；IR-42/IR-41/IR-43/IR-44 CLOSED；FI-FIND-05 关闭；R22 clean 收口；R23 clean 收口；R24 门过/CI 待回填；C+4 冻结/DEFERRED；R20 HOLD；C+3 冻结；C+2 未动；发布冻结；无 Release/dev-latest；F-03/F-02 OPEN；F-04 CWL；GAP-03/GL-11c/GAP-07/25 OPEN；Gate-L 未过；1.0 未完成；P0 不 waiver；L2；GL-05/06/07 未关闭。
- **HTML（D177 时点）**：**319,864 B / SHA256 `f84b4e175dff0bac2252f42468ff42d4f6b37aca19aff9faaa81bc8083fc9eb8` @2026-12-24 18:38:36**（md 143,519 B@18:38:35）；归档当时 **10 份 HTML**（含 319,864/`f84b4e17…`、**319,864/`f84b4e17…`（当前）**）+ README/SHA256SUMS（**复算全部 MATCH**）；新一期增量待 Lead/independent 复评；IR-13 旧覆盖不变；GL-05 未关闭。
- 重跑（lanc 12:29:00；R21 构建；R22/R23 无核心改动或 R23 修复另证；示例 19 按轮分函数）：示例 **34/34**（`gl-05-manual-verify-2026-12-24-d177.json`）；教程 **19/19**；片段 **33/33**（`-d177`；仅快照）。
- **GL-07 现状**：contract-all **0 fail/2 warn/5 info**（R-03 termcheck；binary_stale=lanc 12:29:00 < crate 源 13:07:25，瞬态）；contract-bi **0 fail/1 warn/3 info**（R-11）；R-03/R-11 延后；不改 18/03/核心；不宣称 0 warn。
- **仍待**：**R24 CI/回填**；**C+5 待 Lead/用户决定**（C+4 冻结/DEFERRED）；verify/independent/Lead 对 C+4 final 证据的复核；R-03/R-11；binary_stale（重建后复跑）；R-05/R-09；IR-28/29/35/38；F-03/F-02；C+3 冻结/发布口径；**不写 R24 已修/已验收/R24 CI 已过、C+4 已验收/已发布/C+5 已定、GL-05/06/07 关闭、29/29、R20 clean、优化为当前要求**。

## 16. 2026-12-24 20:1x D178/v32：R25/R26/IR-45 收口 + R24 基线更正 + C+4 冻结留档/暂不做 C+5 + R26 clean（task-59；D178 时点；D179/D180 见 §17）

> 触发：D177/D178（Lead `6e41731f`，2026-12-24 20:1x）；R25 `57e69437`、R26 `f646277b`；P24 `ba71e6aa`（IR-45 → CLOSED_BY_REVIEW）；verify `cb409986`；D178 `5f4b0ded`（用户选 A：暂不做 C+5）。只改 docs 范围；未改设计规范正文/status/HANDOFF/19/AGENTS/核心/CI/C+4 归档/C+3/C+2/主线 WIP；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。详见第 18 章、`gl-05-r25-r26-ir45-v32-docs-sync-2026-12-24.md`、`gl-05-c4-docs-sync-2026-12-24.md` §8、`ir-45-r25-*`、`ir-45-r26-*`、`independent-review-p23-*`/`p24-*`、`verify-ir45-repro-2026-12-24.*`。

### 16.1 IR-45 [P0] → CLOSED_BY_REVIEW（R25 部分 + R26 修 N5 族）

- **缺陷（P0 unsound FN 族）**：条件分支对同一目标**多次移动/覆盖**时按“最后一条赋值”last-wins 精确映射 → 重借用只挂最后分支/最后值 → 写较早分支/旧值被接受（R24 基线 FN 7 类：A b3、B b3、G1 d3、G2 y1、G3 x、G4 z、G5 z；**A c3、G3 g 在 R24 已拒**）；R25 修 A/B/G1–G5 后，**聚合 RHS 字段投影/嵌套**（N5/N5a/N5b/N5c：`if flag { o.i = Inner(sb.v) } else { o.i = Inner(sc.v) }` 等写 b3）仍 exit0=FN。
- **R25 `57e69437`**（`check.rs`+326、`borrow_soundness.rs`+90）：`mandatory_blocks` + 非必经块字段/Vec/聚合移动“旧目标∪RHS”候选 + R23/R14 多基；A/B/G1–G5 **9/9 拒**；R25 测试 **8 拒+4 允**；`borrow_soundness` 67；门 **848.2s/1799/0/6/146+QEMU 8/8**；CI **`51573236079` success**；回填 **`1eac7c22`**；**N5/N5a/N5b/N5c 仍 FN**（R26 修）。
- **R26 `f646277b`**（`check.rs`、`borrow_soundness.rs`+70）：Aggregate 字段操作数支持字段投影；空局部操作数收集全部候选；字段目标 RHS 候选扁平并入；N5/N5a/N5b/N5c **4/4 拒**；R26 测试 **4 拒+4 允**；`borrow_soundness` 68/68；总测试 1800；门 **829.1s/1800/0/6/146+QEMU 8/8**；CI **`51578632026` success**；回填 **`d8a5bb22`**；**R26 clean（B6-R26/40）**。
- **独立复核**：**P24 `ba71e6aa` → IR-45 CLOSED_BY_REVIEW（P0；fix=R25+R26）**：N5/N5a/N5b/N5c R25=0→R26=1；N1/N1b/N2/N3/N4/N6/N7 保持拒；K8–K12 允；R25 A/B/G 9/9；R24 回归；R-12 11/11；R26 测试 4 拒+4 允；Rust N5 4/4 E0506；范围 `check.rs`+`borrow_soundness.rs`；**verify `cb409986`** 独立复核一致（R26 临时构建 `06eee960…`，P24 `D9660A48…`）；不新开 IR。
- **边界**：R25 保守 FP（旧值/字段目标扁平前缀）；未穷举 3+ 层嵌套聚合、聚合内含条件 push/移动组合、运行时下标、数组/枚举 RHS 嵌套、循环内多次移动、R1 静态回退 FP；**GAP-03/GL-11c/GAP-07/25 仍 OPEN；不宣称 GAP-03 关闭**。

### 16.2 R24 基线更正（历史文案保留；不新开 IR）

- **R24 `eb2fd0d2`** 仅测试+文档、无核心改动；门 818.1s/1798/0/6/146+QEMU 8/8；CI `51565756908` success+回填 `320c6342`；扩展回归测试 7 拒+3 允通过，**但独立探针发现 R24 基线仍存在 IR-45 族 FN 7 类**（A b3、B b3、G1 d3、G2 y1、G3 x、G4 z、G5 z；A c3/G3 g 在 R24 已拒）。
- **R25 报告/commit 原“9 类 R24 exit0 / 10 拒+5 允（含 G5+YD×3；G7 补测拒、不在测试）”为历史文案**，已由 P23/D177 更正：R24 基线 FN **7 类**；R25 9/9 拒；R25 测试 **8 拒+4 允**；R26 测试 **4 拒+4 允**；R25+R26 后 9+4 类全拒；历史文档保留、不改写。
- **R24 回填 commit 文案“IR-43 仍待独立复核”** 为 P22c 前旧口径（R24 文档写于 P22c 前、回填未更新）；manual 用当前 **IR-43 CLOSED**；不改写历史。

### 16.3 D178 / C+4 冻结留档（用户选 A：暂不做 C+5）

- **D178 `5f4b0ded`（用户 2026-12-24 20:0x 选 A）**：**暂不做 C+5**；**C+4 冻结留档（不验收/不重打/不发布/final DEFERRED）**；主线继续 R26–R40；**下一内部候选等 B6 40/40 或 Gate-L 里程碑再定**；C+3/C+2 不动；不发布/P0 不 waiver/L2。
- **C+4 pinned `7539ff37`/archive `candidate-c4-7539ff37` 未变**；含旧 IR-43/IR-45/IR-46/IR-47（R22 代码）；**不含 R23–R28**；C+4 证据齐（Windows 4/4、audit 24/24、Linux 43/0/1、IR-43 复现、R22 CI success+回填 `fee5bfc9`）**但不构成验收**；29FI 28/1；readiness c3 4/24、C+4 独立 4/24；E03 PARTIAL；rpm/E03 NOTE；无 Release/dev-latest；**不写 C+4 已验收/已发布/C+5 已定**。

### 16.4 v32 / R26 clean / R27（另行同步）

- **v32**：45 发现 / CLOSED_BY_REVIEW 29 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 7（**P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38**）；P0 总 7（4 闭：IR-31/42/43/45；3 开：IR-01/02/03）；IR-39/40/41/42/43/44/45 CLOSED；R23–R26 收口；R26 clean（B6 26/40；R27–R40 余 14 轮）；R20 HOLD；C+3 冻结/C+2 未动；GAP-03/GL-11c/GAP-07/25 OPEN；F-03/F-02 OPEN；F-04 CWL；Gate-L 未过；1.0 未完成；P0 不 waiver；L2；GL-05/06/07 未关闭。
- **R27/IR-46**：另行同步（本轮不写 R27/IR-46 结论）；不碰主线 WIP/lock。

### 16.5 HTML / 示例 / 证据

- **HTML（D178 时点；当前见 §17.4）**：**320,483 B / SHA256 `a847bc45061c412aa9fc65864c6d7447ed633149487af696ab88eb93ff4c3f53` @2026-12-24 20:10:55**（md 144,172 B@20:10:54）；归档当时 **11 份 HTML** + README/SHA256SUMS（**复算 11/11 MATCH**）；新一期增量待 Lead/independent 复评；IR-13 旧覆盖不变；GL-05 未关闭。
- 重跑（`-d178`；仅快照）：示例 **34/34**（`gl-05-manual-verify-2026-12-24-d178.json`）；教程 **19/19**；片段 **33/33**（`-tutorial-blocks-...-d178.json`/`-fragments-...-d178.json`）。
- **GL-07 现状**：contract-all **0 fail/2 warn/5 info**（R-03 termcheck；binary_stale 瞬态）；contract-bi **0 fail/1 warn/3 info**（R-11）；R-03/R-11 延后；不改 18/03/核心；不宣称 0 warn。
- **仍待/下一轮**：**B7 23/40=57.5%**（R1–R18 收口 P27 通过；R19 收口；IR-63 OPEN/P0；P28 已复核（R19 部分修复；IR-63 保持 OPEN；YD 残留 FN；v42 不变、P28 当时不给 v40（R20 后 v40））；verify task-75 待）；**R20 WIP 未审（`check.rs`+`borrow_soundness.rs`；必做 YD；不写 R20+）；D197 恢复 R20–R40；余 18 轮**；P28/verify（R19/IR-63）；D180/GAP-35（repair task-62 待）；C+4 冻结/DEFERRED；下一内部候选（B7 40/40 或 Gate-L 后）；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02；C+3 冻结/发布口径；设计 26/27 评审/冻结待安排；D196 芯片清单待用户审。

## 17. 2026-12-24 20:1x D179/D180：当前主攻（语言+编辑器）与更新安装（先卸载旧版，再安装新版；GAP-35 待实现）〔D183/D184r 调整见 §19〕

> 触发：用户 2026-12-24 20:1x 指令；19 §5.2（D179 `63ab76b8`）/§5.3（D180）；编辑器 16/24/AGENTS/README 已改（`b4965c1`）；主仓 14 §3.9.10、15 更新项、17 1.0 安装项、22 GAP-35 正由 Lead 落盘。只改 docs 范围；未改设计规范正文/status/核心/CI/C+4 归档/C+3/C+2/主线 WIP；未发布；P0 不 waiver；L2；不代签。详见 `gl-05-d179-d180-scope-update-docs-sync-2026-12-24.md`、第 14 章 §14.8、第 15 章、第 17 章、第 18 章。

### 17.1 D179：当前主攻 = 语言设计清单 + 编辑器开发清单（D183 调整：Pure 保留 1.0/BOMB、慢速开发）

- **用户指令（2026-12-24 20:1x）**：「暂时先不包含 pure 系统开发。只包含语言设计清单和编辑器开发清单。pure 系统不着急。」
- **当前主攻**：**语言设计清单 + 编辑器开发清单**；其他非语言/编辑器线仍暂缓（不抢主线）；**Pure 按 D183：不永久移除、保留 1.0/BOMB、慢速开发（低优先级；不删除设计/清单/1.0 条目；Gate-S 前不写实现）**。**不再使用“Pure 是否永久移出/暂缓”的旧问法**。
- **门序不变**：**Gate-L → Gate-E → Gate-S**；编辑器纳入当前范围（设计/开发清单/安装更新要求可推进；**Gate-L 未过不写编辑器实现**，Gate-E 按门序）；Pure 保留、慢速（Gate-S 前不写实现）。
- **BOMB-01/1.0 全清单（D171 A）不变**：Pure 等仍属 1.0/BOMB 全清单（D183 保留、不永久移除）；当前主攻语言+编辑器 **不等于 1.0/BOMB 可发布**；**1.0 未完成、发布冻结**；**D185/D186：白帽/安全工具为 Pure 可选组件（默认不装）；D186 用户选 A：不列入 1.0/BOMB、不阻塞；BOMB/1.0 全清单不变；当前未设计/未实施/未排期**。
- **落点**：编辑器仓 16/24/AGENTS/README（`b4965c1`）；主仓 19/AGENTS/HANDOFF/manifest/Gate/BOMB/README 与规划清单由 Lead 同步；**本手册**：本章、第 14/15/17/18 章、第 16 章（Pure 设计稿保留，标 D183 慢速/D185/D186 可选白帽组件/D186 动机）、教程维护注；当前主攻语言+编辑器；Pure 按 D183 慢速；其他线暂缓；**B7 批次重启（2026-12-24 21:5x）：B6 中止于 R28/40（历史保留）；新批 B7 R1–R40（现 20/40=50%；R19 WIP） 启动（B7-R1 = round 1/40）；另行同步（不写 B7 结果）**。

### 17.2 D180：更新安装统一“先卸载旧版，再安装新版”；GAP-35 待实现

- **用户指令**：「编辑器和语言的更新问题。如果用户安装新版本时直接先卸载原有的再安装新的。不然旧的可能会和新的有冲突。」
- **规则（语言 + 编辑器统一）**：安装新版本 = **先卸载旧版 → 确认旧安装项清空 → 安装新版**；**禁止覆盖安装/新旧混放/并存旧文件/默认多版本并存**；保留用户工程/源码/配置（缓存按兼容策略）；旧卸载按 manifest/包管理器/Inno 卸载器执行；**旧卸载失败 → 中止，不安装新版**；deb/rpm 包管理器升级须先移除旧包文件再装新包；tar/Windows 显式先旧卸载再新装；编辑器与语言各自更新（不自动捆绑）；语言/编辑器版本兼容检查按各自设计。
- **GAP-35（待实现，OPEN）**：更新安装“先卸载后安装”；clean VM 更新演练（旧版→新版；旧文件/旧注册/旧快捷方式/旧 PATH 残留检查；用户工程/配置保留；旧卸载失败中止）**未完成**；**GAP-35 未关闭不得宣称“更新已支持/已实现/已验收”**。
- **当前状态（重要）**：**安装器代码尚未按 D180 改造**（repair 待派；不重打 C+4/C+3/C+2、不做 C+5）；当前仅设计/清单/验收口径；**C+4 冻结留档/不发布；C+3 冻结**；**不发布**。
- **当前手动做法（未改造前）**：**先卸载旧版，再安装新版**——Windows：先运行旧版卸载器（开始菜单/设置/旧 Inno 卸载器），确认旧安装项清空后再运行新版安装器；Linux：先 `install.sh --uninstall`（或 `dpkg -r`/`rpm -e`）旧版并确认清空，再安装新版；**不要直接覆盖安装**；保留用户工程/配置（详见第 14 章 §14.8、第 17 章 §17.4）；旧卸载失败则中止。
- **引用**：`设计文档/19` §5.2/§5.3；`设计文档/14` §3.9.10；`设计文档/15` 更新验收；`设计文档/17` 1.0 安装项；`设计文档/22` GAP-35；编辑器 16 §3.3.1/3.3.2/§3.3.5、24 GE-02-7/C-13（`b4965c1`）；不写“更新已实现/已验收/自动更新已支持”。

### 17.3 与 C+4 / 发布口径

- **C+4**：冻结留档（含旧 IR-43/IR-45/IR-46/IR-47；**不验收/不重打/不发布/final DEFERRED**）；D178 用户选 A **暂不做 C+5**；下一内部候选等 B6 40/40 或 Gate-L（B6 已中止 R28/40；B7 40/40 或 Gate-L）；**B7 R1–R19 不进 C+4**；**C+4 不涉及对外更新**；D180 适用于未来发布/更新（语言+编辑器），GAP-35 待实现；C+3/C+2 不动；**R23–R28 不进 C+4**；R28/IR-47 已收口（D188/v36；IR-47 CLOSED_BY_REVIEW；R28 clean；P26 更正）。
- **不写**：更新已实现/已支持/已验收；GAP-35 关闭；C+4 已验收/已发布；C+5 已定；29/29；P0 不 waiver；L2；不代签。

### 17.4 文档 / HTML / 证据（task-61）

- **HTML（D179/D180 时点；当前见 §22.4）**：**322,076 B / SHA256 `fecc39f1aa91311cbb155919b99c2c78401071cb5aed0941b6e77f60ab7edf27` @2026-12-24 20:48:12**（md 145,613 B@20:48:12；教程范围/更新说明 + 维护注含 D179/D180、D178/v32、D177）；归档 `Man大文件\manual-html-archive-2026-12-24\` 现 **12 份 HTML** + README/SHA256SUMS（**复算 12/12 MATCH**）；历史 320,483/`a847bc45…`、319,864/`f84b4e17…` 等保留；新一期增量待 Lead/independent 复评；IR-13 旧覆盖不变；GL-05 未关闭。
- `-d180` 重跑（仅快照）：示例 **34/34**、教程 **19/19**、片段 **33/33**（`gl-05-*-2026-12-24-d180.json`）；GL-07 仍 0 fail/2 warn/5 info（R-03/binary_stale）+BI 0 fail/1 warn/3 info（R-11）。
- 文档同步：README §17、第 14 章 §14.8、第 15 章（GAP-35 边界）、第 17 章 §17.4（D180 更新口径）、第 18 章 §18.10、第 16 章（Pure 保留/慢速（D183）标注）、教程范围/维护注；`gl-05-d179-d180-scope-update-docs-sync-2026-12-24.md`；requests/plan §26/sync §16/gl-06/dogfood/gl-07 §0.9/correction §10/archive §8。
- **不写**：更新已实现/已支持/已验收；GAP-35 关闭；R27/IR-46 结论；C+4 已验收/已发布/C+5 已定；29/29；R20 clean。

## 18. 2026-12-24 21:0x D182/v34：R27/IR-46 收口 + R27 测试更正 + C+4 冻结/C+5=A（task-65）

> 触发：D182（`2eefe56a`；verify 对齐 `acf35049`）；P25 `4147f146`；verify `9c0c12e6`+`6f808132`；R27 `a45b1880`；Lead task-65。只改 docs 范围；未改设计规范正文/status/HANDOFF/19/AGENTS/核心/CI/C+4 归档/C+3/C+2/主线 WIP；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。详见第 18 章 §18.11、`gl-05-r27-ir46-v34-docs-sync-2026-12-24.md`、`gl-05-c4-docs-sync-2026-12-24.md` §10、`ir-46-r27-*`、`independent-review-p25-r27-ir46-2026-12-24.md`、`verify-ir46-repro-2026-12-24.*`。

### 18.1 IR-46 [P0] → CLOSED_BY_REVIEW（R27 修复；P25）

- **缺陷（P0 unsound FN 族）**：引用局部重赋值（`r: &mut i64`）直写/条件写后经 `&mut *r` 重借用 → q 只挂最后/无基 → 写 x/y/z 被接受；**R26 基线 FN 5 类**：M0 写 x、M1 写 x、M1b 写 y、M2 写 x、M3 写旧 z；M0b 旧 z 允、仅 `*q`/q 死后/无关值允。
- **R27 `a45b1880`**（2 文件：`check.rs`+`borrow_soundness.rs`；+197/-47）：`ref_candidates`（引用局部候选基）+ 创建期 `*r` 多基；必经直写覆盖、非必经条件写累积、pass-through 继承；**M0/M1/M1b/M2/M3 → 5/5 拒（E-BORROW-CONFLICT；Rust 1.100.1 E0506）**；M0b/仅 `*q`/q 死后/无关值允；`borrow_soundness` **69/69**；总测试 **1801**；门 **905.9s/1801/0/6/146+QEMU 8/8**；CI **`51585696897` success**；回填 **`7b9f5275`**；**R27 clean（B6-R27/40；B6 27/40；R28–R40 余 13 轮）**。
- **P25 `4147f146` → CLOSED_BY_REVIEW（P0；fix=R27）**：独立复核 M0/M1/M1b/M2/M3 R26=0→R27=1；Rust E0506；R23–R26 回归；R-12 11/11；R27 69/69；范围仅 2 文件；**verify `9c0c12e6`+`6f808132`（task-64 最终）** 独立复现一致（R27 rebuild `85f8db52…` vs R26 baseline `081a71f0…`）；**verify 不代签/不关闭；IR-46 关闭由 P25/Lead/D182**。
- **R27 测试/报告更正（非产品；不新开 IR）**：R27 测试函数实际 **6 拒+5 允（11 例）**，不是“9 拒+4 允”；**M1c 不在测试内**（额外探针；R26/Rust 允→R27 保守拒，保守 FP）；**q 活跃重赋 `r=&mut w`**：R26/R27 拒、**Rust 允**（保守拒；R27 报告“rustc 亦拒”不准确）；M0/M1/M1b/M2/M3 修复有效；历史报告保留并更正（P25/D182）。
- **边界**：引用链多层含重赋值、经字段/数组/枚举保存引用重赋值、3+ 分支/循环重赋、`r=s` 条件 pass-through 混合、方法接收者/参数传递未穷举；R1 静态回退仍可能 FP；**GAP-03/GL-11c/GAP-07/25 OPEN；不宣称全部引用重赋值/GAP-03 关闭**。

### 18.2 v34 / 状态

- **v34**：46 发现 / CLOSED_BY_REVIEW 30 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38）；P0 8（5 闭：IR-31/42/43/45/46；3 开）；P1 12；P2 26（17/2/3/4）；29FI 28/1；readiness c3 4/24；C+4 独立 4/24；R20 HOLD；C+3 冻结/C+2 未动；GAP-03/GL-11c/GAP-07/25 OPEN；发布冻结；无 Release/dev-latest；P0 不 waiver；L2；GL-05/06/07 未关闭。
- **R28/IR-47**：另行同步（**本轮不写 R28/IR-47 结论**）；**R27 遗留 Gate/17/21 WIP 由 Lead 同步**；不碰主线 WIP/lock。

### 18.3 C+4 / D178 / D179 / D180

- **C+4**：冻结留档/不验收/不重打/不发布/final DEFERRED；pinned `7539ff37` 含旧 IR-43/IR-45/IR-46/IR-47、**不含 R23–R28**；**R23–R28 不进 C+4**；D178 用户选 A 暂不做 C+5；下一内部候选等 B6 40/40 或 Gate-L；C+3/C+2 不动；29FI 28/1；readiness 4/24；E03 PARTIAL；rpm/E03 NOTE。
- **D179/D180/D183/D185/D186**：主攻=语言+编辑器；Pure 按 D183 保留 1.0/BOMB、慢速开发；D185/D186 白帽/安全工具为 Pure 可选组件（默认不装；D186 A：不列入 1.0/BOMB、不阻塞；待 Pure 系统开发时再写；当前未设计/未实施/未排期；扫描/渗透/CTF/逆向等未来应做；仅不做 DDoS/CC/DoS）；更新安装先卸载后安装；GAP-35 OPEN（未实现/未验收/未 clean VM）；不写更新已实现/已验收。

### 18.4 HTML / 示例 / 证据

- HTML 见 §18.5（重建后）；`-d182` 重跑（仅快照）：示例 **34/34**、教程 **19/19**、片段 **33/33**；GL-07 仍 0 fail/2 warn/5 info（R-03/binary_stale）+BI 0 fail/1 warn/3 info（R-11）。
- 文档同步：README §18、第 18 章 §18.11、教程 §7.2+维护注、第 14/15/17 章、c4 sync §10、requests/plan §27/sync §17/gl-06/dogfood/gl-07 §0.10/correction §11/archive §9、`gl-05-r27-ir46-v34-docs-sync-2026-12-24.md`。
- **HTML（D182 时点；当前见 §19.3）**：**324,899 B / SHA256 `fe49d4d0…` @2026-12-24 20:54:55**（md 147,957 B@20:54:55）；归档当时 **13 份 HTML**；`-d182` 重跑（仅快照）：示例 34/34、教程 19/19、片段 33/33。
- **不写**：R28 结果/已修/已验收；C+4 已验收/已发布；C+5 已定；更新已实现；29/29；R20 clean；GAP-03 关闭；优化为当前要求。

## 19. 2026-12-24 21:2x D183/D184r：Pure 不永久移除（保留 1.0/BOMB、慢速开发）；白帽转向工具范围澄清（扫描/渗透/CTF/逆向应做；仅不做 DDoS/CC/DoS）〔D185/D186 更新见 §20〕

> 触发：用户 2026-12-24 21:0x–21:2x 指令；19 §5.6（D183 `5870d376`）/§5.7（D184/D184r `cb7bd6e9`）；Pure `0804100`→`1f2d162`；主仓 `cb7bd6e9`；Lead task-66。只改 docs 范围；未改设计规范正文/status/核心/CI/C+4 归档/C+3/C+2/主线 WIP；未发布；P0 不 waiver；L2；不代签。详见 `gl-05-d183-d184r-pure-whitehat-docs-sync-2026-12-24.md`、19 §5.6/§5.7、第 16 章 §16.0。

### 19.1 D183：Pure 不永久移除；保留 1.0/BOMB；慢速开发；当前主攻仍语言+编辑器

- **用户指令（2026-12-24 21:0x）**：「不永久移除。只是 pure 系统慢慢开发。」
- **口径**：**Pure 保留在 1.0/BOMB-01 全清单**；**不删除**设计/清单/条目；**不永久移出**；**慢速开发**（低优先级、不抢语言+编辑器主线）；**当前主攻仍 = 语言设计清单 + 编辑器开发清单**；其他非语言/编辑器线仍暂缓。
- **门序不变**：**Gate-L → Gate-E → Gate-S**；**Gate-S 前不写 Pure 实现**；设计/准备可在不抢锁/不破门序/不抢主线资源前提下慢做；BOMB-01/1.0 全清单（D171 A）不变；1.0 未完成、不发布；**D179 旧口径按 D183 调整为“保留、慢速”；旧问法已废止**。
- 不发布/P0 不 waiver/L2；C+4 冻结/C+5=A；优化不恢复。

### 19.2 D184/D184r（历史方向；D185/D186 更新见 §20）：条件性白帽/安全测试转向；扫描/渗透/CTF/逆向应做；仅不做 DDoS/CC/DoS

- **用户指令（2026-12-24 21:0x–21:2x）**：「如果到时候我的 pure 系统用的人很少完全没人愿意试试的话就转目标用户。弄成白帽子系统。但是不弄 ddos 和 cc 这种直向性攻击工具。」→ 澄清：「如果到时候真打算转的话这些（扫描、渗透、CTF、逆向等）当然要做。只是像 dd 和 cc 这种攻击工具不写而已。dd 和 cc 这种直接攻击的工具本来就不在网安测试范围内。」
- **条件性**：**仅当 Pure 发布后实际用户很少/无人愿意尝试（低采用率/adoption fail）时**，才考虑把目标用户转向**白帽子/安全研究/审计/取证/授权测试**；**不是当前定位、不是当前实现、不改变当前通用 Pure 设计/1.0/BOMB**；**不自动转向**；**需用户届时明确批准** + 法律/合规/伦理/产品/生态评估；具体工具/功能/商业/发布另立设计（OQ/决策），**当前不新增 Gate、不进入 1.0 当前交付**。
- **工具范围（D184r 澄清）**：**转向白帽时，扫描、渗透测试、CTF、逆向工程等安全测试工具应当做**；**仅明确不做 DDoS/CC（及 DoS）等直接拒绝服务攻击工具/攻击服务**（本就不在网安测试范围内）；同时**不做未授权攻击/攻击型黑产/破坏性投放**；**合法授权、隔离实验/靶场、合规与伦理评估**仍为红线；具体白帽工具清单/优先度（含是否含扫描/渗透/CTF/逆向/漏洞研究/PoC/凭据与密码安全测试/样本分析等）**届时列清单确认**；原 D184 中过宽的排除项（如笼统排除凭据测试/漏洞利用）按 D184r 收窄。
- **红线（硬）**：**不做 DDoS/CC/DoS 直接拒绝服务攻击工具/攻击服务**；不做未授权攻击/攻击型黑产/破坏性投放；不宣传为“黑客攻击系统”；仅限防御/审计/可追踪/取证/隔离实验/授权测试/安全研究；合法授权、明确免责声明与合规审查。
- **与现有设计**：Pure 已有安全与可追踪硬 NFR（D108）/审计设计（22）；白帽方向可作为低采用率时的 contingency 差异点，但**当前不代表已支持/已规划为产品**；不改 D183；不改 BOMB/1.0；不新增攻击能力/语言特性；**不写“已支持白帽/已纳入 1.0/已计划攻击工具”**；**不写“不做扫描/渗透/CTF/逆向”旧保守口径**；**不写攻击工具操作细节/教程**。
- **当前状态**：**未实施、未启动**（R28/IR-47、修 bug、Gate-L 优先；白帽方向不启动）；**C+4 冻结/D178 C+5=A**；**D179/D180 更新安装/GAP-35 不变（未实现/未验收）**。

### 19.3 文档/HTML/证据

- 文档同步：README §19、第 16 章 §16.0、第 15 章 §15.3、第 18 章 §18.12、第 14/17 章、教程范围/维护注、`gl-05-d183-d184r-pure-whitehat-docs-sync-2026-12-24.md`、c4 sync §11、requests/plan §28/sync §18/gl-06/dogfood/gl-07 §0.11/correction §12/archive §10。
- **HTML（D185/D186 时点；当前见 §22.4）**：**330,796 B / SHA256 `ccd964af7fde40565bb722963d9ff683714fe20a55f0ad58682110b86dc67b60` @2026-12-24 21:37:30**（md 153,192 B@21:37:30）；归档 `Man大文件\manual-html-archive-2026-12-24\` 现 **15 份 HTML** + README/SHA256SUMS（**15/15 MATCH**）；`-d186` 重跑（仅快照）：示例 34/34、教程 19/19、片段 33/33；GL-07 仍 0 fail/2 warn/5 info + BI 0 fail/1 warn/3 info。
- **不写**：已支持白帽/已纳入 1.0/已计划攻击工具/不做扫描渗透；攻击工具操作细节/教程；R28/IR-47 结论；C+4 已验收/已发布；C+5 已定；更新已实现；29/29；R20 clean；GAP-03 关闭。

## 20. 2026-12-24 21:3x D185/D186：白帽/安全工具并入 Pure 可选组件；用户选 A——不列入 1.0/BOMB、不阻塞；待 Pure 系统开发时再写

> 触发：用户 2026-12-24 21:2x–21:3x 指令；19 §5.8（D185 `0f21814d`）/§5.9（D186 `09d5aacb`）；Pure README/AGENTS；主仓 `09d5aacb`；Lead task-67。只改 docs 范围；未改设计规范正文/status/核心/CI/C+4 归档/C+3/C+2/主线 WIP；未发布；P0 不 waiver；L2；不代签。详见 `gl-05-d185-d186-pure-optional-whitehat-docs-sync-2026-12-24.md`、第 16 章 §16.0、19 §5.8/§5.9。

### 20.1 D185：单一 Pure 统一系统 + 可选白帽/安全工具组件（默认不装；不做独立白帽 OS）

- **用户提议**：「把白帽系统和现有的 pure 系统合并。这样的话万一真有人用时既能日常办公啥的又能直接服务于白帽。只不过白帽工具默认不安装。让白帽工具在安装时变为可选项。」
- **方向**：**单一 Pure 系统**；默认=日常/办公/通用桌面（**默认不安装白帽工具**；安装器可选勾选白帽/安全工具组件、**默认不勾**；可后加/卸载）；安装白帽组件后同一 Pure 系统既日常办公又可服务白帽/安全测试；**不再单独做白帽 OS / 不再把“转目标用户”理解为换一个独立系统**；D184 的低采用率白帽重点目标保留，但以“**Pure + 可选安全工具组件**”承载。
- **白帽工具范围（D184r 延续）**：扫描、渗透测试、CTF、逆向工程、审计/取证、漏洞研究/PoC、授权范围内的凭据/密码安全测试、隔离实验/靶场等；具体清单/优先度待定；**硬排除：DDoS/CC/DoS 直接拒绝服务攻击工具/服务**（本不在网安测试范围）、未授权攻击/攻击型黑产/破坏性投放；合法授权/隔离实验/靶场/合规与伦理。
- **默认与隔离**：白帽工具默认不安装/不随基础系统启用；安装时可选、默认不勾；可后续添加/移除；不进入 TCB/默认启动/默认网络服务；独立组件/签名/版本/审计/隔离/合规提示；不影响默认办公/桌面体验；企业/普通用户可不装；更新/重装时组件选择保留与默认策略待设计（D180 先卸载旧版再安装新版仍适用）。
- **风险/合规**：工具双用途、法律/出口/监管、AV/EDR、品牌与支持成本；需授权提示/EULA/审计/隔离/法律与安全评审；不夸大“安全/白帽”能力；不进默认系统；DDoS/CC 等不做；具体工具清单/组件边界/发布范围待用户确认。

### 20.2 D186（用户选 A）：可选白帽组件不列入 1.0/BOMB、不阻塞；白帽工具待 Pure 系统开发时再写

- **用户指令**：「a。我觉得白帽工具在系统开发时再写完全来得及。」
- **选择 A**：D185 的可选白帽/安全工具组件**不列入 1.0/BOMB-01 必须交付、不作为 BOMB/1.0 阻塞项**；**BOMB-01/1.0 全清单不变**（D171 A）；**白帽工具在 Pure 系统开发阶段（Gate-S 及之后/系统开发时）按资源再写**；**当前不设计/不实现/不排期**；作为 Pure 后续可选组件/增强（D185：统一 Pure、默认不装、安装时可选、不做独立白帽 OS）。
- **范围**：1.0/BOMB 当前**不含白帽工具 Must**；未来若要把某白帽组件纳入 1.0/BOMB，需用户明确再改；D185 中“是否列入 1.0/BOMB”由本决定=A（不列入/不阻塞）。
- **边界**：未来白帽工具应做扫描、渗透、CTF、逆向、审计/取证、漏洞研究/PoC、授权凭据测试、隔离靶场等；**仅明确不做 DDoS/CC/DoS 直接拒绝服务攻击工具/服务**；不做未授权攻击/攻击型黑产/破坏性投放；合法授权/隔离/合规伦理；具体清单/时点后续再定。
- **当前**：**未设计/未实施/未排期**；当前主攻=语言设计清单+编辑器开发清单；Pure 保留 1.0/BOMB、慢速（D183）；D180/GAP-35 为当前更新项；不新增 Gate；不发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。
- **不写**：“1.0/BOMB 已含白帽工具/已排期/已实现/已支持白帽/已纳入 1.0/不做扫描渗透/已计划攻击工具”；不写攻击工具操作细节/教程；不写 R28/IR-47 结论。

### 20.3 HTML / 证据 / 不写

- HTML 见 §20.4（重建后）；`-d186` 重跑（仅快照）：示例 34/34、教程 19/19、片段 33/33；GL-07 仍 0 fail/2 warn/5 info（R-03/binary_stale）+BI 0 fail/1 warn/3 info（R-11）。
- 文档同步：README §20、第 16 章 §16.0、第 15 章 §15.3、第 18 章 §18.13、第 14/17 章、教程范围/维护注、`gl-05-d185-d186-pure-optional-whitehat-docs-sync-2026-12-24.md`、c4 sync §12、requests/plan §29/sync §19/gl-06/dogfood/gl-07 §0.12/correction §13/archive §11。
- **不写**：R28/IR-47 结论；C+4 已验收/已发布；C+5 已定；更新已实现；29/29；R20 clean；GAP-03 关闭；优化为当前要求。

### 20.4 D186 动机补充（用户 Kali 经历）与批次状态（B7 重启）

- **D186 动机（用户 2026-12-24 21:4x 补充）**：用户用过 **Kali**——工具好用，但 Kali 是 Linux，**完全不适合日常使用**；把白帽工具并入 Pure 作为**可选组件**，正好弥补 Kali 的日常短板：一台 Pure 平时日常办公，装了可选安全组件后又能服务白帽/安全测试。**不是做“另一个 Kali”，而是“能日常用的 Pure + 可选白帽工具”**。
- **设计启示（待 Pure 系统开发时评估；当前不实施）**：**日常可用性优先**（默认 Pure 必须先满足日常桌面/办公/应用/驱动/更新/外设等；白帽组件不能拖累默认体验/安全更新；不能复制 Kali“只能安全、不能日常”的短板）；**工具来源可混合**：A) Man 原生安全工具（长期自主）；B) 在**隔离 Linux VM/PCK/容器**中运行现成开源安全工具（D112 已有“隔离 Linux VM”先例）+ Man 前端/审计/隔离/回滚整合；C) 兼容层/C ABI/WASM/RZ；具体等系统开发时评估；不直接照搬 Kali 全量；DDoS/CC 不做；**差异化**：日常可用 + 内置安全/可追踪/隔离 + 可选白帽工具；不能为白帽牺牲日常；**不宣称“已支持白帽/已包含 Kali 工具/已纳入 1.0/BOMB”**。
- **D186=A / 当前**：可选白帽组件**不列入 1.0/BOMB、不阻塞**；BOMB/1.0 全清单不变；白帽工具待 Pure 系统开发阶段（Gate-S 及之后）再写；当前不设计/不实现/不排期；默认不装/安装可选/不进 TCB；扫描/渗透/CTF/逆向未来应做；仅不做 DDoS/CC/DoS；合法授权/隔离/合规。
- **D188/v36（2026-12-24 21:3x）：R28 clean 收口**（`110b9d2b`；门 834.9s/1802/0/6/146+QEMU 8/8；CI `51592276033` success+回填 `2876e8a7`）；**IR-47 → CLOSED_BY_REVIEW（P0；fix=R28；P26 `80d14220`；**verify task-69 最终 `cbe92808`+措辞补充 `bc8be7b6`（D188 `08779060` 对齐）**）**：R27 FN 8 例（+2 额外）→ **R28 8/8+2/2 拒**（Rust 8/8 E0506）；**P26 更正**：R1 旧 z（带 q）R27 拒/R28 允/Rust 带 q 拒（无 q 三者允；不能断言 R27 旧 z 为 rustc FP）；Q5b/条件元素旧 z 三者均拒（对齐）；Q4b else y 补测 0→1（不在测试内）；R28 测试 7+3 准确；**v36 47/CLOSED 46/OPEN 7（P0 8：IR-01/02/03/63/64/65/66/67；P2 4；P1 0；P0 总 9/6 闭）**；**B6 中止 R28/40（历史保留；R29–R40(B6) 未启）→ B7 R1–R18 已完成（20/40=50%；R19 WIP）；**R19 收口（`aa2cdc55`；门 1144.4s/1821/0/6/146+QEMU 8/8；CI `51700005618` success+回填 `6ae72c4c`；IR-63 OPEN/P0；**P28 `92502d10` 已复核：R19 部分修复；IR-63 保持 OPEN（YD 残留 FN）；v42 不变、P28 当时不给 v40（R20 后 v40）；verify task-75 待**；不写 R19 已复核/已关闭）；R20 WIP 未审（`check.rs`+`borrow_soundness.rs`；必做 YD；不写 R20+）****；**C+4 冻结留档/不发布/final DEFERRED；pinned `7539ff37` 含旧 IR-43/IR-45/IR-46/IR-47、不含 R23–R28；R23–R28 不进 C+4；D178 C+5=A**；D185/D186/D183/D184r、D179/D180/GAP-35 保留；见 §21**；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；GL-05/06/07 未关闭。
- **HTML/证据**：**330,796 B / SHA256 `ccd964af7fde40565bb722963d9ff683714fe20a55f0ad58682110b86dc67b60` @2026-12-24 21:37:30**（md 153,192 B@21:37:30）；归档 **15 份 HTML** + README/SHA256SUMS（**15/15 MATCH**）；`-d186` 重跑（仅快照）：示例 34/34、教程 19/19、片段 33/33；GL-07 仍 0 fail/2 warn/5 info（R-03/binary_stale）+BI 0 fail/1 warn/3 info（R-11）。

## 21. 2026-12-24 21:3x D188/v36：R28 clean + IR-47 → CLOSED_BY_REVIEW（P0；P26 更正）；B6 中止 R28/40 → B7 R1–R40（现 20/40=50%；R19 WIP）

> 触发：R28 `110b9d2b`（IR-47 修复）；P26 `80d14220`；Lead D188 `1b8e9306`；**verify task-69 最终 `cbe92808`+措辞补充 `bc8be7b6`（D188 `08779060` 对齐）**；19 §5.11；User/Lead task-70。只改 docs 范围；未改设计规范正文/status/核心/CI/C+4 归档/C+3/C+2/主线 WIP；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。详见 `gl-05-r28-ir47-v36-docs-sync-2026-12-24.md`、第 18 章 §18.14、`ir-47-r28-*`、`independent-review-p26-r28-ir47-2026-12-24.md`。

### 21.1 R28 / IR-47 收口

- **IR-47 → CLOSED_BY_REVIEW（P0；fix=R28 `110b9d2b`；P26 `80d14220`；**verify task-69 最终 `cbe92808`+措辞补充 `bc8be7b6`（D188 `08779060` 对齐）**）**：R27 基线 **FN 8 例**（R1 写 x；Q4b 写 x/else y；R2b 写 x；R3b 写 else y；R5b/R6 写 x；Q5b 写 else y）→ **R28 8/8 拒**；**Rust 1.100.1 8/8 E0506**；Q4b q only/q 死后允；R23–R27 回归、R-12 11/11 保留；**R28 范围 2 文件（`check.rs`+`borrow_soundness.rs`；+263/-1）**；**R28 测试 7 拒+3 允（10 例）**；`borrow_soundness` **70/70**；总 **1802**；门 **834.9s/1802/0/6/146+QEMU 8/8+TOTAL 34/0**；CI **`51592276033` success（4 job）**；回填 **`2876e8a7`**；**R28 clean（B6-R28/40；B6 中止 R28/40；历史保留）**。
- **P26 更正（非阻断；不新开 IR；历史保留）**：**R1 旧 z（带 q）**：测试 `r28_straight_vec_elem_old_z_allowed` 在 q 活跃时写 z；**R27=拒、R28=允、Rust（带 q）=E0506 拒**（不带 q 时 Rust/R27/R28 均允）→ **R1b 旧 z 带 q：R27 拒=Rust 带 q 一致（不称“rustc FP”）**；**R28 允=语义安全但宽松方向（不与 Rust 带 q 对齐）**；字段 `old_z_reject`/`BASELINE_OLD_Z_REJECT` 替换 R1b 旧 z 的 `fp` 标签；**M1c 保守 FP 保留**；R28 报告“旧 z 允（rustc 允）”只在**无 q** 成立；带 q 时 Rust 保守拒，R27 拒与 rustc 一致，**不能以 rustc 证明 R27 旧 z 为 FP（不称“rustc FP”）**；字段 `old_z_reject`/`BASELINE_OLD_Z_REJECT` 替换 R1b 旧 z 的 `fp` 标签；**M1c 保守 FP 保留**；R28 允许旧 z 语义上安全（槽替换结束旧借用），但**与 rustc 带 q 不一致（宽松方向）**；记录为保守/语义差异，**非新 FN**；若未来要求严格对齐 rustc 可复议。**Q5b 旧 z/条件元素旧 z**：**R27/R28/Rust 均拒**（对齐；非 FP）。**Q4b else y**：不在测试内；独立补测 **R27=0→R28=1**。**R28 测试 7+3 准确**；**IR-47 核心 P0 修复有效**。
- **边界**：R28 修复覆盖元素/引用槽赋值（`sv.v[0]=&mut x`/`sc.a[0]=`/`sv.v[0]=r`）与条件引用字段直接 `&mut`；R1 旧 z 宽松差异、Q5b 对齐、Q4b 补测见上；**GAP-03/GL-11c/GAP-07/25 仍 OPEN；不宣称全部引用重赋值/条件元素/旧值语义/GAP-03 关闭**。

### 21.2 v36 / 状态

- **v36**：**47 发现；CLOSED_BY_REVIEW 31；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 8：IR-01/02/03/63/64/65/66/67；P2 4：IR-28/29/35/38；P1 0）**；P0 总 9（6 闭：IR-31/42/43/45/46/47；3 开）；P1 12；P2 26（17/2/3/4）；校验 31+1+4+4+7=47；IR-39/40/41/42/44/45/46/47 CLOSED；29FI 28/1；readiness c3 4/24；C+4 独立 4/24；R20 HOLD；C+3/C+2 不变；F-03/F-02 OPEN；F-04 CWL；发布冻结；无 Release/dev-latest；P0 不 waiver；L2；GL-05/06/07 未关闭；Gate-L NOT PASSED；1.0 未完成。
- ****verify task-69 最终 `cbe92808`+措辞补充 `bc8be7b6`（D188 `08779060` 对齐）****（不代签）；**R28 clean**；**IR-47 关闭由 P26/Lead/D188**。

### 21.3 B6 → B7

- **B6 中止于 R28/40**（clean 收口 `110b9d2b`+回填 `2876e8a7`；**R29–R40(B6) 未启动**；历史保留）；**新批 B7 R1–R18 已完成（20/40=50%；R19 WIP）**（B7 新 goal；`roundsStarted=0`；`maxGoalRounds=40` → **B7-R1 = round 1/40**；goal rounds 29–68）；**B7 R19 WIP（D188 时点；后已完成 R1–R18）**；**不写 B7 R19+ 结果**；B7 R19+ 另行同步、复核另派（P27/verify）。
- **C+4/D178/D185–D186**：C+4 冻结留档/不验收/不重打/不发布/final DEFERRED；pinned `7539ff37` 含旧 IR-43/IR-45/IR-46/IR-47、**不含 R23–R28**；**R23–R28 不进 C+4**；下一内部候选等 B7 40/40 或 Gate-L；D178 C+5=A；D185/D186 白帽可选组件不列入 1.0/BOMB、不阻塞（用户 A）；待 Pure 系统开发时再写；当前未设计/未实施；D183/D184r、D179/D180/GAP-35 保留；C+3/C+2 不动。

### 21.4 HTML / 证据 / 不写

- **HTML（D188 时点；当前见 §22.4）**；`-d188` 重跑（仅快照）：示例 34/34、教程 19/19、片段 33/33；GL-07 仍 0 fail/2 warn/5 info（R-03/binary_stale）+BI 0 fail/1 warn/3 info（R-11）；归档 15 份 HTML + README/SHA256SUMS（MATCH）。
- 文档同步：README §21、第 18 章 §18.14、第 15 章 §15.3、第 14/17 章、教程 §7.2+维护注、`gl-05-r28-ir47-v36-docs-sync-2026-12-24.md`、c4 sync §13、requests/plan §30/sync §20/gl-06/dogfood/gl-07 §0.13/correction §14/archive §12。
- **不写**：B7 R19+ 结果；C+4 已验收/已发布；C+5 已定；白帽已实施；更新已实现；29/29；R20 clean；GAP-03 关闭；优化为当前要求。

## 22. 2026-12-25 D189→D190→D191/D197：B7 R1–R18 收口（P27/v38）；R19 收口（`aa2cdc55`；IR-63 OPEN/P0；v42）；B7 23/40=57.5%；R20 WIP 未审

> 触发：B7 夜间推进到 R18/40、R19 收口；Lead D189 `e63c5a0f`、P27 `b4dd78e5`、D190 `74551ea8`、D191 `e5fd867f`、D197 `57220311`；19 §5.12/§5.20；B7 台账 `mainline-40-rounds-2026-12-24-b7.md`；task-73/76。只改 docs 范围；未改设计规范正文/status/核心/CI/C+4 归档/C+3/C+2/主线 WIP；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。详见 `gl-05-b7-r1-r18-ir48-62-v37-docs-sync-2026-12-25.md`、`gl-05-r19-ir63-v42-d197-docs-sync-2026-12-25.md`、第 18 章 §18.15/§18.16。

### 22.1 B7 R1–R18（P27 已复核通过；verify task-72 待）

- **B7 R1–R18 已提交/门/CI/回填**（**18/40=45%**；R20 收口后 B7 **20/40=50%**）；**R18 `9cc3add2`**；门 **786.7s/1820/0/6/146+QEMU 8/8**；CI **`51694150486` success（4 个 job；仅 ci）**；回填 **`79509520`**；R18 `borrow_soundness` **88/88**；总测试 **1820**；R18 新发现 IR-62 候选 → 已由 P27 关闭。
- **P27 `b4dd78e5`（独立复核；B7 R1–R18 批次通过）**：**15/15 候选真实 FN→拒**、allow 对照保持；Rust 对每候选均有真实拒例；**R1 旧 10 个 sibling-allow 用例 R28=0→R18=1**（rustc E0506；旧 allow 属过宽 FN，更正成立）；**R8 HB/HA/IA 保守拒（Rust 允）**；**R15 CL3/TA/CL3d 保守拒（§3 表更正）**；**R16 UB/UC/TB 保守**；**R5 1 + R6 2 + R9 3 FP→允**（精度；无新 P0）；**R-12 11/11**；**R23–R28 回归**；18 门+CI（R18 `51694150486`）+回填；borrow 70→**88**、总 1802→**1820**；**`independent_commit=b4dd78e5`**；**verify task-72 待（不代签）**。
- **R5/R6/R9 无新 P0**（边界回归固化/精度轮）；其余 **15 轮**各发现 P0 候选：**R1=IR-48、R2=IR-49、R3=IR-50、R4=IR-51、R7=IR-52、R8=IR-53、R10=IR-54、R11=IR-55、R12=IR-56、R13=IR-57、R14=IR-58、R15=IR-59、R16=IR-60、R17=IR-61、R18=IR-62**。
- **B7 23/40=57.5%** 仅当前批次轮次，**不是 1.0 完成度**；B6 中止 R28/40（历史保留）；余 18 轮。

### 22.2 IR-48..62 → CLOSED_BY_REVIEW（P0；15/15；P27 `b4dd78e5`；verify task-72 待）

- **15 个 P0 unsound FN 候选**（`&mut`/容器/元素借用族；根因/修/边界见各轮报告及 B7 台账）：R1=IR-48（元素借用保活整个聚合/兄弟元素根写）；R2=IR-49（Vec 变更与元素借用互斥/重分配悬垂）；R3=IR-50（容器整体替换/借用与元素借用互斥）；R4=IR-51（嵌套容器/聚合整体替换）；R7=IR-52（`&mut` 从容器元素/字段/下标按值复制）；R8=IR-53（`&mut` 按值赋给字段/元素未建立移动/重借用跟踪）；R10=IR-54（经元素引用/`vec_get` 临时写 Vec 元素 while 活跃借用）；R11=IR-55（`*vec_get` 临时读与元素借用互斥）；R12=IR-56（`vec_push/vec_set/vec_insert` 把局部/投影 `&mut` 按值放进 Vec）；R13=IR-57（`vec_extend` 复制 `&mut` 引用元素）；R14=IR-58（`match` 分支把具名 `&mut` 局部/参数按值复制到内部临时）；R15=IR-59（闭包 env 捕获具名 `&mut` 局部后原局部仍可用/可再捕获）；R16=IR-60（闭包 env 复制含 `&mut` 聚合值后原值仍可用/可再捕获）；R17=IR-61（`match` 分支的投影/`vec_get`/聚合并发复制 `&mut`；IR-58/59/60 同族）；R18=IR-62（`&mut *vec_get(v,i)` 重借用未挂容器事实 → 容器替换/变更漏报；IR-48/49/50 同族）。
- **状态：15/15 → CLOSED_BY_REVIEW（P0；P27 `b4dd78e5`；无逐项保留）**；**verify task-72 待（不代签）**；**P0 不 waiver**；**不可把 B7 轮次当作 GAP-03/Gate-L 完成**；GAP-03/GL-11c/GAP-07/25 仍 OPEN。

### 22.3 B7 R19/R20：IR-63/IR-64/IR-65/IR-66/IR-67 OPEN；R20 补 YD；D198/P28/verify；v42（不写 IR-63/64 关闭/v42；不写 R21+）

- **R19 收口（提交/门/CI/回填；部分修复/未关闭）**：`aa2cdc55`；门 **1144.4s/1821/0/6/146+QEMU 8/8**；CI **`51700005618` success（4 个 job；仅 ci）**；回填 **`6ae72c4c`**；`borrow_soundness` **89/89**；总 **1821**；`checks` 406；范围 `check.rs`+`borrow_soundness.rs`（+136/-2）；新测试 3 拒+3 允；**P28 `92502d10` + verify task-75 `f9cf3a64`**：R19 部分修复（YA/YB/YC 3/3+YD2 拒；YL/YM/YN 允；R-12 11/11；B7 R1–R18 54/54 on R19）；**YD（const idx 0）R18/R19 均允=残留 FN**（Rust E0506；R1 K4 拒；YC 拒）；R19 报告“YD 安全顺序写”不成立、已更正；`allow4` 仅 R19 行为；YD 未入 R19 测试 3+3；**R20 必做 YD**。
- **R20 收口（提交/门；R20 CI **`51723172241` success（12:28）**；R20 backfill `cfa85843` 已落；IR-64 复核通过（P29；未关闭）；R20 未 clean/未复核关闭）**：**`e59bfca9`**；门 **991.7s/1822/0/6/146+QEMU 8/8**；**IR-64 OPEN（P0；D199 登记；未关闭）**：**`&mut` 容器参数元素借用漏挂容器事实**（**IR-64 真新 FN F1/F3/F4/G4/G6/G7/G8；G5 回归非新 FN；YD 属 IR-63**）；新测试 `mut_ref_param_container_element_borrow_rejected`（**10 拒+5 允**，含 G5+YD×3；G7 补测拒、不在测试）；`borrow_soundness` **90/90**（89→90）；总测试 **1822**（1821→1822）；`checks` 406；**R20 已补 YD**（D198 必做；常量/动态/非直线块；YD×3 拒；与 R1 K4/Rust E0506/YC 对齐）；**IR-63 保持 OPEN（P0）**；**IR-63/IR-64/IR-65/IR-66/IR-67 保持 OPEN；不预判 v42**；R19/R20 未 clean/未复核关闭；P29 复核通过 R20/YD（未 commit）；**B7 23/40=57.5%；R21–R24 待（未到齐；不写 R21+）**；余 18 轮。
- **v42（D208 时点；D212 后 v43：67/OPEN 7（P0 3）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭）**：**67 发现；CLOSED 46；CWL 1；FIXED 4；PARTIAL 4；OPEN 12（P0 8：IR-01/02/03/63/64/65/66/67；P2 4：IR-28/29/35/38；P1 0）**；P0 总 **26**（21 闭：IR-31/42/43/45/46/47 + IR-48..62；5 开：IR-01/02/03/63/64）；P1 12；P2 26（17/2/3/4）；46+1+4+4+12=67；IR-39/40/41/42/44/45/46/47/48..62 CLOSED；IR-63/64/65/66/67 OPEN；IR-64 复核通过（P29）；R20 未 clean/未复核关闭；P29 复核通过（IR-64 未关闭）；R20 backfill `cfa85843` 已落；R21–R24 待；verify task-75 已对齐 R19；verify R20 对齐/更正待（D200/P29：10+5/G5/G7）；29FI 28/1；readiness 4/24；C+4 独立 4/24；R20 HOLD；C+3/C+2 不变；F-03/F-02 OPEN；F-04 CWL。
- **C+4/D178/D185–D186/D179–D180**：C+4 冻结留档/不验收/不重打/不发布/final DEFERRED；pinned `7539ff37` 含旧 IR-43/IR-45/IR-46/IR-47、**不含 R23–R28/B7 R1–R20**；**R23–R28/B7 R1–R20 不进 C+4**；下一内部候选等 B7 40/40 或 Gate-L；D178 C+5=A；D185/D186 白帽可选组件不列入 1.0/BOMB、不阻塞；D183/D184r；**D180 语言侧安装器改造/证据已落 `1f793719`（Inno/tar/deb-rpm；GAP-35 仍 OPEN；clean VM 未跑；便携 zip 未改；不写已验收/已支持/发布；详见 §24.2）**；C+3/C+2 不动。
- **诚实口径**：**B7 轮次≠GAP-03/Gate-L 完成**；GAP-03/GL-11c/GAP-07/25 仍 OPEN；Gate-L NOT PASSED；1.0 未完成；无发布/P0 不 waiver/L2；不写 R21+ 结果、IR-63/64 关闭、v42。

### 22.4 HTML / 证据 / 不写

- **HTML/证据**：见 §24.4（D200 同步后重建）；`-d199` 重跑（仅快照）：示例 34/34、教程 19/19、片段 33/33；GL-07 仍 0 fail/2 warn/5 info（R-03/binary_stale）+BI 0 fail/1 warn/3 info（R-11）；归档 18 份 HTML + README/SHA256SUMS（MATCH）。
- 文档同步：README §22/§23/§24、第 18 章 §18.15/§18.16/§18.17、第 15 章 §15.3、第 14/16/17 章、教程 §7.2+维护注、`gl-05-r20-ir64-v42-d199-docs-sync-2026-12-25.md`、c4 sync §17、requests/plan §34/sync §23/gl-06/dogfood/gl-07 §0.16/correction §17/archive §16。
- **不写**：R19/R20 已复核/已 clean；IR-63/64 已关闭；v42；R21+ 结果；B7 轮次=GAP-03/Gate-L 完成；C+4 已验收/已发布；C+5 已定；白帽已实施；更新已实现/已验收；29/29；GAP-03 关闭；优化为当前要求。

## 23. 2026-12-25 D193–D198：Pure+Windows 双启动双模式；驱动/连接与渲染设计先行；设计 26/27 v0.1；D197 恢复与清单审计；D198 P28（IR-63 保持 OPEN；R19 部分修复；YD 残留 FN；当时P28 当时不给 v40（R20 后 v40），R20 后 v42 成立）

> 触发：19 §5.16–§5.20；D193 `69cbee06`/`225bb29a`、D194 `86463f32`、D195 `3d9b4533`、D196 `35d15f4e`、D197 `57220311`；设计 26/27 v0.1（Pure 仓 `7ceef88`/`576576b`）；清单审计 `docs/l9.5/checklist-audit-2026-12-25.md`。**均为设计口径/待评审；未实现/未冻结；不改当前实现；不宣称已支持**；不发布/P0 不 waiver/L2；D199 保留不变。

### 23.1 D193：Pure + Windows 双启动双模式（两内核画线；默认 Pure；Windows 模式=真实 Windows）

- **双启动/双模式，不是同时双内核**：每次只有一个内核独占硬件；不在同一运行系统同时跑两个内核、不在 Pure 内加载 Windows 内核；切换靠重启；默认 Pure；Windows 模式=真实 Windows，Windows 软件/单机游戏（及用户自行安装的 Windows 程序）按 Windows 规则运行；Pure 保护在 Windows 模式不生效；Pure 原生不承担 Windows 二进制兼容（不靠 Wine/PCK 作主路径）。
- **兼容范围**：Windows 软件/单机游戏→Windows 模式；Pure 原生以原生应用为主；不承诺所有 Windows 软件/游戏；网游→Pure 原生侧只留厂商接口/受保护会话（20 章），厂商适配才支持，否则 Pure 原生不支持/不承诺；**Windows 模式是完整 Windows**，用户自装 Windows 网游由 Windows/厂商决定，不属 Pure 兼容承诺；**不额外限制 Windows 模式网游，保持完整 Windows；不为此加策略**。
- **磁盘/启动**：两套系统各自系统分区（ESP 共用保留 Windows EFI + OS-A + OS-B + Recovery + Data + Windows 分区 Pure 不写/BitLocker 不碰 + 可选共享数据卷）；单盘通常 4–6 分区并缩 Windows 分区（备份/暂停 BitLocker/关休眠风险）；**推荐第二块盘给 Pure**；启动项由安装器管理（P4，未实现）。
- **状态**：设计口径/未实现/不改 1.0/BOMB；Pure 慢速；不引入 Windows 内核驱动/反作弊进 Pure；D192/20 章/D185/D186 不变。

### 23.2 D194–D196：驱动/连接与渲染设计先行；Ethernet/WiFi/蓝牙纳入 1.0 Must（有限 HCL）；2D/软件基线必做、GPU U4 可选；设计 26/27 v0.1

- **D194 日常可用驱动要求**：网络/以太网、WiFi、蓝牙必须适配；当前缺口：Ethernet 在 P1 network、WiFi 原 P3/不承诺、蓝牙未列；需补驱动路线/芯片支持列表/固件/许可/监管/用户态栈/真机验收/QEMU 基线/失败回退/支持列表与限制；**不宣称已支持**；驱动库 post-Gate-E。
- **D195 设计先行**：驱动/连接与渲染/动画/视效**先冻结契约/归属/接口/验收，再实现**；清单 `docs/l9.5/pure-design-freeze-drivers-render-2026-12-25.md`；可先 mock/契约测试；不实现/不宣称已支持。
- **D196（用户 2026-12-25「按你推荐来」）**：**有线 Ethernet / WiFi / 蓝牙列入 1.0 日常 Must（有限支持列表 HCL；Ethernet 先、WiFi/蓝牙后；不承诺所有芯片）**；首批芯片/设备清单由 Lead 提案（26 章 §6；用户「先这样」按提案先行，后续可增删）；**2D Canvas/软件基线必做、GPU U4 可选、60fps 不承诺所有硬件**；**BOMB-01 新增 BOMB-DRV5、BOMB-UI8；BOMB-SYS2 网络含 WiFi/蓝牙 HCL；BOMB-DRV3 不承诺未列 HCL**；既有 Must 不删；D171 A 不变；不新增 Gate；**不是“已实现”**。
- **设计章 26/27 v0.1（Pure 仓 `7ceef88`/`576576b`）**：`26-网络与连接（Ethernet、WiFi、蓝牙）.md`、`27-渲染、合成与动画.md`；**未实现/未冻结**；评审/冻结待安排；芯片清单（Intel/Realtek/MediaTek/Qualcomm/Broadcom 等）**为提案待用户审**，不承诺未列芯片。
- **D197（用户「先这样吧。先整理一下清单文件看看有没有问题。然后全部开始干活」）**：26/27 v0.1 与芯片提案按现状；Lead 整理清单（`checklist-audit-2026-12-25.md`）；**其他 AI 全部恢复**；R19 收口；R20 WIP（后已收口）；设计评审/冻结待安排；不实现/不发布/P0 不 waiver/L2。

### 23.3 D198 / P28 / verify（保留；R20 后口径）

- **D198（P28 `92502d10`；2026-12-25 12:0x）**：**IR-63 保持 OPEN [P0]；P28 当时P28 当时不给 v40（R20 后 v40）（R20 登记后 v42 成立）**；R19 部分修复/未 clean/未关闭；**YD 残留 FN**（R18/R19 允 vs Rust E0506/R1 K4 拒；R19“YD 安全顺序写”不成立、需更正；`allow4` 仅 R19 行为）；**R20 必做 YD → R20 已补 YD**（常量/动态/非直线块；YD×3 拒；与 R1 K4/Rust/YC 对齐）；verify task-75 `f9cf3a64` 对齐；**R19/IR-64 复核通过（P29）；R20 未 clean/未复核关闭（P29 复核通过（IR-64 未关闭）；R20 backfill `cfa85843` 已落；R21–R24 待）**；不写 IR-63 关闭/v42。
- **不写**：D193/D194/D195/D196 已实现/已支持 WiFi/蓝牙/GPU/双启动；设计 26/27 已冻结；D196 芯片已确认/已支持；1.0/BOMB 因 D196 之外再改；R21+ 结果；IR-63/64 已关闭；C+4 已验收/C+5 已定；白帽已实施；更新已实现/已验收；29/29；GAP-03 关闭。

## 24. 2026-12-25 D199：R20/IR-64/v42；D180/task-62 完成 `1f793719`（GAP-35 OPEN）；D193–D198 保留

> 触发：19 §5.22；D199 `85f798d7`/`20ed760d`；R20 `e59bfca9`；task-62 `1f793719`；`ir-64-r20-mut-ref-param-container-and-yd-2026-12-25.md`；`verify-install-update-d180-2026-12-25.md`；docs task-79。只改 docs 范围；未改设计规范正文/status/核心/CI/C+4 归档/C+3/C+2/主线 WIP；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。

### 24.1 D199 R20/IR-64/v42（不写 IR-63/64 关闭/v42；不写 R21+）

- **R20 收口**：`e59bfca9`；门 **991.7s/1822/0/6/146+QEMU 8/8**；**R20 CI `51723172241` success（12:28）；R20 backfill `cfa85843` 已落**；**IR-64 复核通过（P29；未关闭）；R20 未 clean/未复核关闭**；**IR-63/IR-64/IR-65/IR-66/IR-67 保持 OPEN；不预判 v42**；B7 **20/40=50%**；**R21–R24 待（未到齐；不写 R21+）**；余 18 轮。
- **IR-64 → OPEN（P0；D199 登记；未关闭；P29 复核通过未关闭）**：**`&mut` 容器参数元素借用漏挂容器事实**——**真新 FN=F1/F3/F4/G4/G6/G7/G8；G5 回归非新 FN；YD 属 IR-63**；F1 `*v=nv`、F3 `vec_push(sv.v,..)`、F4 `vec_push(*v,..)`、G8 `vec_set(*v,..)`、G4 共享+替换、G6/G7 动态下标+push 旧 exit0（FN；rustc E0506/E0499）；G5 `*sv=SV(nv)` R18/R19/R20 均拒（回归，非新 FN）；G7 补测 R19=0→R20=1（Rust E0499；不在测试）；修：VecGet 支持 `&mut` 容器参数 + YD 统一动态多基；新测试 **10 拒+5 允**（含 G5+YD×3；G7 补测拒、不在测试）；`borrow_soundness` 90/90；总 1822；R-12 11/11；P29 复核通过（未关闭）；**IR-64 未关闭；不预判 v42；P0 不 waiver**；**R20 报告/verify 需更正 10+5/G5/G7（D200/P29；docs 已更正）**。
- **R20 补 YD（D198 必做；YD 属 IR-63）**：YD 三形态（常量 0 直线/非直线、条件恒 0）→ 拒（R19=0→R20=1；straight/cond/nonstraight/other_elem_write）；与 R1 K4（R20=1）/Rust E0506/YC（R20=1）对齐；YL/YM/YN 允；R19 报告“YD 安全顺序写”更正；**IR-63 保持 OPEN（P0；R19 部分修复；R20 补 YD；P29 复核通过 YD；未关闭；不预判 v42）**；**IR-63/IR-64/IR-65/IR-66/IR-67 保持 OPEN；R20 未 clean/未复核关闭**；不写关闭/v42。
- **v42**：**64 发现；CLOSED 46；CWL 1；FIXED 4；PARTIAL 4；OPEN 9（P0 8：IR-01/02/03/63/64/65/66/67；P2 4；P1 0）**；P0 总 **26**（21 闭 + 5 开）；P1 12；P2 26（17/2/3/4）；46+1+4+4+12=67；IR-63/64/65/66/67 OPEN；IR-64 复核通过（P29）；R20 未 clean/未复核关闭；29FI 28/1；readiness 4/24；C+4 独立 4/24；R20 HOLD；C+3/C+2 不变；F-03/F-02 OPEN；F-04 CWL；GAP-03/GL-11c/GAP-07/25 仍 OPEN；**B7 轮次≠GAP-03/Gate-L 完成**；Gate-L NOT PASSED；1.0 未完成。

### 24.2 D180/task-62 `1f793719`：语言侧安装器更新流程（先卸载旧版→再安装新版）

- **范围/证据**：`dist/windows/inno.iss`+`update-helper.ps1`+`inno-upgrade-smoke.ps1`；`dist/linux/install.sh`、`install-upgrade-smoke.sh`、`make-update-fixture-stage.py`、`install-update-deb-rpm-smoke.sh`；证据 `docs/l9.5/verify-install-update-d180-2026-12-25-{windows,linux,deb-rpm}/`；提交 `1f793719`（47 文件；parent R20 `e59bfca9`；仅 `dist/**`+D180 证据）。
- **结果**：**Windows Inno 105P/0F**（inno-smoke 36/0；interrupt 31/0；旧代码对照 24 FAIL 预期 F2P）；**Linux tar 57/0**、upgrade **91/0**（旧代码 40 FAIL F2P）；**deb/rpm 53/0**（包管理器升级事务 dpkg/rpm；不做 preinst 强删、不是 Inno/tar 字面旧卸载器→安装；old-only 移除/无旧 manifest/单包/用户文件配置保留/降级/purge/erase 零残留）；合法旧版=manifest、旧卸载失败/残留→中止不覆盖；B04 无 manifest→清理→fresh；合法旧版 unins 损坏→中止；tar 默认/`--update`/`--force` + 旧卸载失败回滚 + `--modify-path` 保留。
- **未做/边界**：**clean VM 未跑（ENV_BLOCKED）→ GAP-35 仍 OPEN**；**便携 zip `install.ps1` 未改**（遗留）；编辑器侧待 Gate-E（仅语言侧+证据）；**语言侧 `1f793719` 已实现（D209）；clean VM/编辑器/独立复核未完成；便携 zip 代码已实现（task-88 `0a999265`+`58256df1`；本机 fixture 157/0、25/0、19/0；旧 F2P 58/99；独立 verify task-89 通过（`d89db2aa`）；真实 zip/clean VM/编辑器未验）；GAP-35 OPEN；不写已验收/已支持/已发布**；不发布/P0 不 waiver/L2；不碰 C+4/C+5/C+3/C+2/候选树/优化线。
- **D193–D198 保留**：双启动双模式/D194–D196 驱动与设计 26/27 v0.1（未实现/未冻结）/D197 恢复/D198=P28 口径；详见 §23。

### 24.3 D200 / P29 更正（2026-12-25；不写关闭/v42/R21+）

- **P29（未 commit；R20/R21/R22 复核通过；待 R23–R24 到齐加入批次）**：R19 YD 复检 + R20/IR-64 + R21/IR-65 + R22/IR-66 独立复核**通过**（IR-63/64/65/66 均未关闭）；YD R19=0→R20=1（straight/cond/nonstraight/other_elem_write 等）；R1 K4/YC R20=1；YL/YM/YN 允；IR-64 F1/F3/F4/G4/G6/G8 R19=0→R20=1（Rust E0506/E0499）；**G7 补测 R19=0→R20=1（Rust E0499；不在测试）**；**G5 R18/R19/R20 均拒（回归，非新 FN）**。
- **R20 报告/verify/docs 更正（D200）**：**R20 测试实际 10 拒+5 允**（非 9+5；含 G5+YD×3；G7 不在测试、补测已拒）；R20 报告 §4“9+5”计数误；§1 把 G5 列入“旧 exit0”不准确（R18/R19 已拒）；**IR-64 真新 FN=F1/F3/F4/G4/G6/G7/G8**；**G5 回归**；**YD 属 IR-63**；**IR-63/IR-64/IR-65/IR-66/IR-67 仍 OPEN**；**不预判 v42**。
- **R20 CI**：**`51723172241` success（12:28；4 job 全绿；仅 ci）**；**R20 backfill `cfa85843` 已落；R21–R24 待**；P29 批次未提交；R21+ WIP 未触碰；**R20 未关闭/未 clean/未复核关闭**；R21–R24 未到齐（不写 R21+）。
- **verify task-78 部分 `dd16cf05`/`a47c2916`/`e7b5dd40`/`e7b5dd40`（P29/D200/D202 对齐；R19 YD+R20–R22；矩阵 45 探针×R18–R22=225/225；R23 收口（IR-67 OPEN；未 clean/未复核）；R24 待（不写 R24+）加入）**：R19 YD/R20 复核通过（**IR-63/IR-64/IR-65/IR-66/IR-67 仍 OPEN；不预判 v42；verify 不代签/不关闭**）；R18/R19/R20 临时构建（未用 target/debug；R21+ WIP 未触碰）；R19 YD：R18/R19 允（直 const0 残留）→ R20 拒（YD1/YD2/YD3 全拒；R1 K4/YC 拒；Rust E0506）；IR-64 真新 FN 7=F1/F3/F4/G4/G6/G7/G8（R19→R20 修）；G5 回归（R18/R19/R20 拒，非新 FN）；G7 补测（不在测试）；R20 测试实际 10 拒+5 允（含 G5+YD×3；非 9+5）；allow G1/G2/G3/H1/H2/H3/YL 保持；Rust IR-64 8 拒+7 允、YD×3/K4/YC E0506；R-12 11/11；R23–R28 回归；B7 54/54 on R20；verify 矩阵 75/75；R20 borrow 90/90（总 1822）；R20 门 991.7s/1822/0/6/146+QEMU 8/8；CI `51723172241` success+回填 `cfa85843` docs-only；**R20 范围 2 文件（`check.rs`+`borrow_soundness.rs`；+208/-26）**；P29 未 commit；**R20 未 clean/未复核收口**；R21–R24 待（不写 R21+）；C+4 不含 R23–R28/B7 R1–R20、冻结/deferred；C+5=A；D193–D200 仅记录；不发布/P0 不 waiver/L2。
- **状态**：IR-63/IR-64/IR-65/IR-66/IR-67 保持 OPEN；v42 不变（67/CLOSED 46/OPEN 12；P0 5；P0 29/21 闭）；**通过才关闭 IR-63/IR-64 → 按实际 v42（不预判）**（不预判）；C+4 冻结/C+5=A；D193–D199/设计 26/27 仅记录；不代签/不发布/P0 不 waiver/L2；R20 HOLD；Gate-L 未过；1.0 未完成。

### 24.4 HTML / 证据 / 不写

- **HTML 当前（D212 重建后见 §27.3；历史 R23 批）**：**344,296 B / SHA256 `5556026d550dcd80b6afa160e70cc7717c17e2a7b2a3110dc0c714430a395dca` @2026-12-25 18:28:17**（md 164,697 B@18:28:13）；归档 25 份 HTML（25/25 MATCH）；历史 340,770 B / SHA256 `a375e8ec1efb8a0474671d0b3b0684ef935ca65f899b1c2a9bb9c617dd44fdfc` @2026-12-25 14:00:23**（md 161,688 B@14:00:06）；归档 20 份 HTML（20/20 MATCH）；历史 339,516 B / SHA256 `781bc71dbb0bbc7ea6608fb84a0e9c6c55efb30f6f58f8a88772d7382c1b769c` @2026-12-25 12:31:39**（md 160,643 B@12:31:38）；归档 `Man大文件\manual-html-archive-2026-12-24\` 现 **19 份 HTML** + README/SHA256SUMS（**19/19 MATCH**）；`-d200` 重跑（仅快照）：示例 34/34、教程 19/19、片段 33/33；GL-07 0 fail/2 warn/5 info（R-03/binary_stale）+BI 0 fail/1 warn/3 info（R-11）。
- **不写**：IR-63/64 已复核/已关闭；v42；R21+ 结果；R19/R20 已 clean；B7 轮次=GAP-03/Gate-L 完成；C+4 已验收/已发布；C+5 已定；白帽已实施；更新已实现/已验收/已支持；29/29；GAP-03 关闭；D193–D196 已实现/已支持/已冻结；设计 26/27 已冻结；D196 芯片已确认。

## 25. 2026-12-25 D201：B7 R21/R22 收口；IR-65/IR-66 OPEN/P0；v42 67/CLOSED 46/OPEN 12；B7 23/40=57.5%；P29 R21/R22 复核通过（未 commit）；R23 收口（IR-67 OPEN；未 clean/未复核）；R24 待（不写 R24+）（不写 R23+；不写关闭/v42）

> 触发：D201 `54afa088`/`b9ffdd65`；R21 `52274c2c`、R22 `f5dea3b0`；IR-65/IR-66 OPEN；19 §5.24；B7 台账；`ir-65-r21-*`、`ir-66-r22-*`；Lead。只改 docs 范围；未改设计规范正文/status/核心/CI/C+4 归档/C+3/C+2/主线 WIP；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。

### 25.1 R21/R22（B7 23/40=57.5%；已复核未关闭；R23 收口（IR-67 OPEN；未 clean/未复核）；R24 待（不写 R24+））

- **R21 `52274c2c` / IR-65 OPEN（P0；未关闭）**：**`&mut` 参数字段/嵌套容器写/替换漏挂元素借用事实**；**真新 FN 4：真新 FN 4：N3/M1/M4/M3 R20=0→R21=1（额外 N6/N7 亦修；N5 R18/R19 允→R20/R21 拒）（Rust E0506/E0499）**；**额外 N6/N7 亦修**；**N5 R18/R19 允→R20/R21 拒**；M5/M7/M10/M11 允（M5 Rust E0502 vs 报告“rustc 允”更正；M7/M11 q 未用）；测试 **4+4**；`borrow_soundness` **91/1823**；门 **902.3s/1823/0/6/146+QEMU 8/8**；CI **`51727863991` success**；R21 回填已落（`78ec2668`；并入 R22 `f5dea3b0`）；R20 15 探针/R1–R18 152 探针 R20→R21 0 diff；R-12 11/11；R23–R28 回归保持；verify `ab50b797` 矩阵 55×R18–R23=330/330；R-12 11/11；B7 54/54。
- **R22 `f5dea3b0` / IR-66 OPEN（P0；未关闭）**：**`match` 枚举 payload 移动取出的 `&mut` 绑定别名漏挂事实**；Q2g/Q2k R21=0→R22=1（Rust E0506）；Q2b/Q2o R21=1 保持拒；4 允（Q2e/Q2p/Q2n/Q2）；测试 **4+4**（2 新 FN+2 回归）；`borrow_soundness` **92/1824**；门 **1088.0s/1824/0/6/146+QEMU 8/8**；**R22 CI `51735550568` R22 CI attempt1 `51735550568` P-18 偶发 failure；重跑 `78ec2668` run `51736958315` success（4/4；linux-full 绿）；回填 `97328c74`；R22 CI/回填完成；R22 未 clean/未独立复核**；**R22 回填 `97328c74` 已完成**；R21 探针 R21→R22 0 diff；R-12 11/11；R23–R28 保持；`r22_direct_*` 6 探针一致（无新残留）。
- **R22 报告口径细化（P29；不新开 IR；R22 报告/verify/docs 后续更正；docs 已注明）**：报告“Q2g/Q2j/Q2k 旧 FN”与测试（Q2g/Q2k 新 + Q2b/Q2o 回归（Q2o Rust E0506 vs 报告 E0502 更正））可细化——**Q2g/Q2k 为新 FN（R21=0→R22=1）；Q2b/Q2o 为回归（R21=1 保持拒）；Q2j 为 or-pattern；Man 解析不支持（`|` E-PARSE-TOKEN）；非测试/非旧 FN**；测试 4+4 准确；不新开 IR。
- **P29**：R21/R22 复核通过；**未 commit**；等 R23–R24 到齐加入批次；**通过且 batch 到齐才关闭 IR-63/IR-64/IR-65/IR-66**；**不预判 v42**；**R23 收口（IR-67 OPEN；未 clean/未复核）；R24 待（不写 R24+）**；R25+ 不属本任务。
- **v42（D208 时点；D212 后 v43：67/OPEN 7（P0 3）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭）**：**67 发现；CLOSED 46；CWL 1；FIXED 4；PARTIAL 4；OPEN 12（P0 8：IR-01/02/03/63/64/65/66/67；P2 4：IR-28/29/35/38；P1 0）**；P0 总 **28**（21 闭：IR-31/42/43/45/46/47 + IR-48..62；7 开：IR-01/02/03/63/64/65/66）；P1 12；P2 26（17/2/3/4）；46+1+4+4+12=67；IR-39/40/41/42/44/45/46/47/48..62 CLOSED；**IR-63/64/65/66/67 OPEN**；R19/R20/R21/R22 未最终 clean/关单；**B7 23/40=57.5%**；R23 收口（IR-67 OPEN；未 clean/未复核）；R24 待（不写 R24+）；29FI 28/1；readiness 4/24；C+4 独立 4/24；R20 HOLD；C+3/C+2 不变；F-03/F-02 OPEN；F-04 CWL；GAP-03/GL-11c/GAP-07/25 仍 OPEN；**B7 轮次≠GAP-03/Gate-L 完成**；Gate-L NOT PASSED；1.0 未完成。

### 25.2 D201/D200/D199 保留

- **D200/P29 更正保留**：R20 测试 10 拒+5 允；G5 回归；G7 补测；IR-64 真新 FN 7；YD 属 IR-63；IR-64 复核通过（未关闭）；R20 CI `51723172241` success+回填 `cfa85843`；verify task-78 部分 `dd16cf05`/`a47c2916`/`e7b5dd40`；R20 未 clean/未复核收口。
- **D199/task-62 保留**：D180 `1f793719`（Inno 105P/0F；tar 57/0·91/0；deb/rpm 53/0；GAP-35 OPEN；clean VM 未跑；便携 zip 未改；语言侧 `1f793719` 已实现（D209）；clean VM/编辑器/独立复核未完成；便携 zip 代码已实现（task-88 `0a999265`+`58256df1`；本机 fixture 157/0、25/0、19/0；旧 F2P 58/99；独立 verify task-89 通过（`d89db2aa`）；真实 zip/clean VM/编辑器未验）；GAP-35 OPEN；不写已验收/已支持/已发布）。
- **D193–D198/设计 26/27 保留**（未实现/未冻结）；**C+4 冻结**（含旧 IR-43/IR-45/IR-46/IR-47；不含 R23–R28/B7 R1–R20；D178 C+5=A）；D185/D186、D183/D184r、D179/D180 保留；不发布/P0 不 waiver/L2；不代签。

### 25.3 D202 / verify task-78 `e7b5dd40` 更正（2026-12-25 14:0x；不写关闭/v42/R23+）

- **D202 / verify task-78 `e7b5dd40` 更正（task-81 WIP；2026-12-25 14:0x；不写关闭/v42/R23+）**：verify task-78 部分 `e7b5dd40`（P29/D202 对齐；R18–R22 临时构建；R23 收口（IR-67 OPEN；未 clean/未复核）；R24 待（不写 R24+）加入）：**R21/IR-65：真新 FN 4=N3/M1/M4/M3；额外 N6/N7 亦修；N5 R18/R19 允→R20/R21 拒；N2 保持拒；M5/M7/M10/M11 允；Rust 9 拒+3 允；M5 Rust E0502 vs 报告“rustc 允”更正**；**R22/IR-66：Q2g/Q2k 新 FN 修；Q2b/Q2o 回归；Q2e/Q2p/Q2n/Q2 允；Q2j or-pattern Man 解析不支持（`|` E-PARSE-TOKEN）；Rust 4 拒+4 允；Q2o Rust E0506 vs 报告 E0502 更正**；**矩阵 45 探针×R18–R22=225/225**；R-12 11/11（R20/R21/R22）；R23–R28 回归；B7 54/54；P29 R21/R22 复核通过（未 commit）；**IR-63/64/65/66 保持 OPEN；v42**；**R22 CI `51735550568` R22 CI attempt1 `51735550568` P-18 偶发 failure；重跑 `78ec2668` run `51736958315` success（4/4；linux-full 绿）；回填 `97328c74`；R22 CI/回填完成；R22 未 clean/未独立复核**；**R23 收口（IR-67 OPEN；未 clean/未复核）；R24 待（不写 R24+）**；不预判 v42；不写关闭/R23+；C+4/C+5、D193–D201、D200/D199/task-62 保留；不发布/P0 不 waiver/L2；不代签。
- **R22 报告/verify 更正项**：Q2j 不是旧 FN 探针，而是 or-pattern（`|`）Man 解析不支持（E-PARSE-TOKEN）；Q2o Rust 为 E0506（报告写 E0502 更正）；M5 Rust 为 E0502（报告写“rustc 允”更正）；IR-63/64/65/66 仍 OPEN；v42 不变。

### 25.4 D206 恢复 / R22 CI 回填完成（2026-12-25 17:4x；不写关闭/v42/R23+）

- **D206 恢复 / R22 CI 回填完成（task-81；2026-12-25 17:4x；不写关闭/v42/R23+）**：D205 暂停解除、全部 AI 恢复（mainline R23–R40；P29/verify；docs task-81 先交 R21–R22；repair task-63）；**R22 CI/回填完成**：attempt1 `51735550568` P-18 偶发 failure（`manc/tests/audit.rs:1103 u64_values_are_compared_as_unsigned`；R20/R21 同测试绿；R22 仅 l-borrow+borrow_soundness；非 R22 回归证据）；**重跑 `78ec2668` run `51736958315` success（4/4；linux-full 绿）**；**回填 `97328c74`**；**R22 未 clean/未独立复核**；R21 回填 `78ec2668`；R22 门 1088.0s/1824；**IR-63/64/65/66 保持 OPEN；v42 67/CLOSED 46/OPEN 12（P0 7；P0 29/21 闭）；不预判 v42**；B7 23/40=57.5%；R23 收口（IR-67 OPEN；未 clean/未复核）；R24 待（不写 R24+）；verify task-78 `c3159d0f`（attempt1 P-18 记录；D206 后对齐重跑/回填）；P29 未 commit；D202/D201/D200/D199/task-62/D193–D198/C+4/C+5/D185/D186 保留；不发布/P0 不 waiver/L2；不代签。

### 25.5 D207 / verify task-78 `2a6682b5`（R22 CI 最终对齐；2026-12-25 17:4x；不写关闭/v42/R23+）

- **D207 / verify task-78 `2a6682b5`（R22 CI 最终对齐；2026-12-25 17:4x；不写关闭/v42/R23+）**：verify `2a6682b5` 记录 R22 CI 最终——attempt1 `51735550568` P-18 failure；重跑 `78ec2668` run `51736958315` success（4/4）；回填 `97328c74`（docs-only 8 文件）；**R22 未 clean/未独立复核**；R19–R22 已核；矩阵 225/225；**R23 收口（IR-67 OPEN；未 clean/未复核）；R24 待（不写 R24+）（R23 未提交/无报告）**；**IR-63/64/65/66/67 OPEN/v42；不预判 v42**；不发布/P0 不 waiver/L2；不代签。

### 25.6 HTML / 证据 / 不写

- **HTML 当前（D212 重建后见 §27.3；历史 R23 批）**：**344,296 B / SHA256 `5556026d550dcd80b6afa160e70cc7717c17e2a7b2a3110dc0c714430a395dca` @2026-12-25 18:28:17**（md 164,697 B@18:28:13）；归档 25 份 HTML（25/25 MATCH）；历史 340,770 B / SHA256 `a375e8ec1efb8a0474671d0b3b0684ef935ca65f899b1c2a9bb9c617dd44fdfc` @2026-12-25 14:00:23**（md 161,688 B@14:00:06）；归档 `Man大文件\manual-html-archive-2026-12-24\` 现 **20 份 HTML** + README/SHA256SUMS（**20/20 MATCH**）；`-d201` 重跑（仅快照）：示例 34/34、教程 19/19、片段 33/33；GL-07 0 fail/2 warn/5 info（R-03/binary_stale）+BI 0 fail/1 warn/3 info（R-11）。
- **不写**：IR-63/64/65/66 已复核/已关闭；v42；R23+ 结果；R19–R22 已 clean/已复核关闭；B7 轮次=GAP-03/Gate-L 完成；C+4 已验收/已发布；C+5 已定；白帽已实施；更新已实现/已验收/已支持；29/29；GAP-03 关闭；D193–D196 已实现/已支持/已冻结；设计 26/27 已冻结；D196 芯片已确认；R22 报告 Q2g/Q2j/Q2k 已改定（仅口径细化/待更正）。
- **仍待**：R22 CI/回填；R23–R24（不写 R23+）；P29 commit（R23–R24 到齐）；verify；task-62 clean VM（GAP-35 OPEN）；C+4 冻结/DEFERRED；设计 26/27 评审/冻结；D196 芯片清单；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02；C+3 冻结/发布口径。

## 26. 2026-12-25 D208/D209/D210：R23/IR-67；v42 时点；B7 23/40=57.5%；R23 CI `51768314744` success/回填 `1866879a`（D212 后：IR-67 CLOSED_BY_REVIEW；v43；P29 收口 R19–R23）；R24 待；task-63/D180 状态

> 触发：D208 `082b2c01`、D209 `c14b5566`；R23 `2f5aae87`；IR-67 OPEN（D208–D210 时点）；19 §5.33/§5.34；`ir-67-r23-*`；`verify-install-update-d180-recheck-2026-12-25.md`；`gap-35-residual-matrix-2026-12-25.md`；task-63 `202c1efe`/`db5c04d3`；Lead。**R24 未到、R23 CI `51768314744` success（4/4；仅 ci）；回填 `1866879a`；R23 CI/回填完成**：本批为 WIP 准备；不提交/不抢锁；R24 到齐 + R23 CI/回填后再报窗口。只改 docs 范围；未改设计规范正文/status/核心/CI/C+4 归档/C+3/C+2/主线 WIP；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。

### 26.1 R23/IR-67/v42（D208–D210 时点；**D212/P29 后：IR-67 CLOSED_BY_REVIEW；v43**）

- **R23 `2f5aae87` / IR-67 OPEN（P0；D208–D210 时点；D212/P29 → CLOSED_BY_REVIEW）**：**枚举 payload 聚合（含 `&mut` 的 struct / `Vec<&mut>`）经 `match` 取出后别名事实丢失**——R1f（`EW::A(WR(&mut z1))` 取 w；`z1=5` while w live）、R2c（`EVV::A(v)` 取 `w: Vec<&mut i64>`；`q=&mut *w[0]; z1=5`）、R2d（`z1=5` 在 q 前）R22=0→R23=1（Rust E0506）；R2b 保持拒（E0499 回归）；R1b/R2e/R2f/R7 允；根因：R22 只处理 ref 型 payload；聚合 payload 的 `EnumPayload` 目标未重挂 holder，`Use` 聚合/Vec 移动链未把事实带到 `w`；修：聚合 payload 移动链重挂事实 + holder/根对齐；测试 **4+4**（3 新 FN+1 回归）；**真新 FN 3=R1f/R2c/R2d；R2b 回归；R9/R10 保持拒（R10 Rust rc0 隐式重借用，Man 保守）；R1b/R2e/R2f/R7 允；Rust 5 拒+5 允**；`borrow_soundness` **93/1825**；门 **969.2s/1825/0/6/146+QEMU 8/8**；**R23 CI `51768314744` success（4/4；仅 ci）；回填 `1866879a`；R23 CI/回填完成**；R23 回填 `1866879a` 已完成；R24 待；P29 R23/IR-67 复核通过（未 commit；`r23_cond_*` 9 探针无新残留）；**verify task-78 `ab50b797`：真新 FN 3；R2b 回归；R9/R10 保持拒（R10 Rust rc0 隐式重借用，Man 保守）；Rust 5 拒+5 允；矩阵 55×R18–R23=330/330；R-12 11/11；B7 54/54**；**R23 clean 由 Lead 记（D289）/未独立复核**；**不写关闭**。
- **v42（D208 时点；D212 后 v43：67/OPEN 7（P0 3）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭）**：**67 发现；CLOSED 46；CWL 1；FIXED 4；PARTIAL 4；OPEN 12（P0 8：IR-01/02/03/63/64/65/66/67；P2 4：IR-28/29/35/38；P1 0）**；P0 总 **29**（21 闭：IR-31/42/43/45/46/47 + IR-48..62；8 开：IR-01/02/03/63/64/65/66/67）；P1 12；P2 26（17/2/3/4）；46+1+4+4+12=67；IR-39/40/41/42/44/45/46/47/48..62 CLOSED；**IR-63/64/65/66/67 OPEN**；R19–R23 未最终 clean/关单；**B7 23/40=57.5%**；R23 CI `51768314744` success（4/4；仅 ci）；回填 `1866879a`；R23 CI/回填完成；R24 待；**不预判 v43**；29FI 28/1；readiness 4/24；C+4 独立 4/24；R20 HOLD；C+3/C+2 不变；F-03/F-02 OPEN；F-04 CWL；GAP-03/GL-11c/GAP-07/25 仍 OPEN；B7 轮次≠GAP-03/Gate-L 完成；Gate-L NOT PASSED；1.0 未完成。

### 26.2 D210 / verify task-78 `ab50b797`（R23/IR-67；2026-12-25 18:3x；D212 后 R23 关闭/v43）

- **D210 / verify task-78 `ab50b797`（R23/IR-67）**：R23 真新 FN 3=R1f/R2c/R2d；**R2b 回归**；**R9/R10 保持拒**（R10 Rust rc0 隐式重借用，Man 保守）；R1b/R2e/R2f/R7 允；Rust 5 拒+5 允；**矩阵 55×R18–R23=330/330**；R-12 11/11；R23–R28 回归；B7 54/54；borrow 93/1825；R23 门 969.2s/1825；**R23 CI `51768314744` success（4/4；仅 ci）；回填 `1866879a`；R23 CI/回填完成；R24 待**；R23 clean 由 Lead 记（D289）/未复核；**IR-63/64/65/66/67 OPEN/v42；不预判 v43**；不写关闭/R24+；D180 不写已验收/已支持/已发布；不发布/P0 不 waiver/L2。

### 26.3 D208/D209：task-63 复验 + D180 状态（语言侧 `1f793719` 已实现；GAP-35 OPEN）

- **task-63 `202c1efe` / `db5c04d3`**（D180 复验/GAP-35 残项；只 docs/证据、不改代码）：`1f793719` 47 文件完整、祖先/远端/工作树一致、后续无 D180 改动；**`git archive 1f793719` 干净树重跑六套全 PASS**（Inno 更新 **104P/0F**、inno-smoke 36/0、interrupt 31/0、tar 57/0、upgrade 91/0、deb/rpm 53/0）；**clean-env 探测 ENV_BLOCKED**（无 Sandbox/容器；Hyper-V 干净 VM 存在但非提权、无 UAC；WSL 非 clean VM）；**GAP-35 残项矩阵** `gap-35-residual-matrix-2026-12-25.md`（L5 停 lanc/LSP 单实例 TODO 等）；**自复验，非 verify/independent 独立复核**。
- **D209 D180 状态同步（14 §3.9.10/19 D180 当前状态行）**：**语言侧安装器已按 D180 改造实现（`1f793719`；task-62）**；task-63 干净树六套重跑全 PASS（自复验、非独立）；**不是 clean VM；clean-env ENV_BLOCKED**；**clean VM/便携 zip 代码已实现（task-88 `0a999265`+`58256df1`；本机 fixture 157/0、25/0、19/0；旧 F2P 58/99；独立 verify task-89 通过（`d89db2aa`）；真实 zip/clean VM/编辑器未验）/编辑器侧（待 Gate-E）/独立复核未完成；GAP-35 保持 OPEN**；**不写已验收/已支持/已发布**；旧 D180 `1f793719` 证据与 D199 记录保留。
- **保留**：D208/D207/D206/D202/D201/D200/D199/task-62、D193–D198/设计 26/27（未实现/未冻结）、C+4 冻结（含旧 IR-43/IR-45/IR-46/IR-47；不含 R23–R28/B7 R1–R20；C+5=A）、D185/D186、D183/D184r、D179/D180；不发布/P0 不 waiver/L2；不代签。

### 26.4 HTML / 证据 / 不写

- **HTML 当前（D212 重建后见 §27.3；历史 R23 批）**：**344,296 B / SHA256 `5556026d550dcd80b6afa160e70cc7717c17e2a7b2a3110dc0c714430a395dca` @2026-12-25 18:28:17**（md 164,697 B@18:28:13）；归档 `Man大文件\manual-html-archive-2026-12-24\` 现 **25 份 HTML** + README/SHA256SUMS（**25/25 MATCH**）；`-d210` 重跑（仅快照）：示例 34/34、教程 19/19、片段 33/33；GL-07 0 fail/2 warn/5 info（R-03/binary_stale）+BI 0 fail/1 warn/3 info（R-11）。
- **不写**：R24 候选关闭；v44；R29+ 结果（R24 未到）；R19–R23 clean；B7 轮次=GAP-03/Gate-L 完成；C+4 已验收/已发布；C+5 已定；白帽已实施；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；29/29；GAP-03 关闭；D193–D196 已实现/已支持/已冻结；设计 26/27 已冻结；D196 芯片已确认。

## 27. 2026-12-25 D212/D213：P29 收口 R19–R23；IR-63/64/65/66/67 → CLOSED_BY_REVIEW；v43 67/OPEN 7；R24–R28 另派 P30（R24 仅 check.rs WIP；不写 R24 结果/v44/R29+）

> 触发：D212 `735b66f9`/`dc73185b`；D213 `a055d4ce`；P29 独立复核 `bfd6d234`；19 §5.37；verify task-78 `7190cbfe`；`gl-05-r23-ir67-v42-d208-d209-docs-sync-2026-12-25.md` 为 R23 批（v42 快照）；Lead task-84。只改 docs 范围；未改设计规范正文/status/核心/CI/C+4 归档/C+3/C+2/主线 WIP；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。**R24–R28 未到齐**：本批为 WIP 准备；不提交/不抢锁；待 R24–R28 到齐 + 窗口。

### 27.1 D212/P29 收口（v43）

- **P29 收口 R19–R23（五轮批；D212/D214）**：**P29 `bfd6d234` 已落库（D214；fast-forward）；independent_commit=P29；task-77 完成**；R19 YD、R20/IR-64、R21/IR-65、R22/IR-66、R23/IR-67 复核通过并收口；**IR-63/IR-64/IR-65/IR-66/IR-67 → CLOSED_BY_REVIEW**；**v43**：**67 发现；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（CLOSED_BY_REVIEW 51 + CWL 1）；FIXED 4；PARTIAL 4；P0 29/26 闭**；B7 **23/40=57.5%**；R23 clean 由 Lead 记（D289）/未独立复核；**不预判 v44**。
- **批次依据**：R19 `aa2cdc55`/门 1144.4s/1821/CI `51700005618`/回填 `6ae72c4c`；R20 `e59bfca9`/门 991.7s/1822/CI `51723172241` success/回填 `cfa85843`；R21 `52274c2c`/门 902.3s/1823/CI `51727863991` success/回填 `78ec2668`；R22 `f5dea3b0`/门 1088.0s/1824/R22 CI 重跑 `51736958315` success/回填 `97328c74`；R23 `2f5aae87`/门 969.2s/1825/CI `51768314744` success/回填 `1866879a`；测试 R20 10 拒+5 允、R21/R22/R23 各 4+4；borrow 93/1825；R-12 11/11；矩阵 330/330；B7 54/54；verify `7190cbfe`。
- **P29 独立复核 `bfd6d234`**：R19 YD 复检 + R20–R23/IR-63/64/65/66/67 批次复核通过；**IR-63..67 CLOSED_BY_REVIEW**；v43 67/OPEN 7（P0 3；P2 4）；不代签/不关闭（Lead 登记 D212）。
- **R23 批 docs `fa028816`**：为 **v42 快照**（IR-63..67 OPEN；v42 67/CLOSED 46/OPEN 12；B7 23/40）；本批更新 v43/P29 关闭/D212；R23 批 HTML 344,296/`5556026d…`/归档 25 已记录。
- **R24–R28 另派 P30**（D212/D213）：**R24 仅 `check.rs` WIP（未提交/无报告/未审）；不写 R24 结果；不预判 v44；R29+ 不写**；R24–R28 到齐后另批（task-84 后续）。

### 27.2 D208–D214 / task-63 / D180 保留（不写已验收/已支持/已发布）

- **D208–D214**：D214（P29 `bfd6d234` 落库；independent_commit=P29；task-77 完成；R24 收口（P35d；未 clean）=check.rs+borrow_soundness，未提交/无报告/未审）；R23/IR-67（D208）；task-63（D208/D209）；D210 verify `ab50b797`（真新 FN 3=R1f/R2c/R2d；R2b 回归；R9/R10 保持拒（R10 Rust rc0 隐式重借用，Man 保守）；R1b/R2e/R2f/R7 允；Rust 5 拒+5 允；矩阵 330/330；R-12 11/11；B7 54/54）；D211 R23 CI/回填；D212 P29 收口；D213 verify `7190cbfe`。
- **task-63 `202c1efe`/`db5c04d3`**：`1f793719` 47 文件完整；干净树六套 PASS（Inno 104P/0F、inno-smoke 36/0、interrupt 31/0、tar 57/0、upgrade 91/0、deb/rpm 53/0）；clean-env ENV_BLOCKED；GAP-35 残项矩阵；自复验非独立。
- **D209/D180 状态**：**语言侧安装器 `1f793719` 已实现（D209）**；**clean VM/便携 zip 代码已实现（task-88 `0a999265`+`58256df1`；本机 fixture 157/0、25/0、19/0；旧 F2P 58/99；独立 verify task-89 通过（`d89db2aa`）；真实 zip/clean VM/编辑器未验）/编辑器侧（待 Gate-E）/独立复核未完成；GAP-35 保持 OPEN**；**不写已验收/已支持/已发布**；旧 `1f793719` 证据与 D199 记录保留。
- **保留**：D208/D207/D206/D202/D201/D200/D199/task-62、D193–D198/设计 26/27（未实现/未冻结）、C+4 冻结（含旧 IR-43/IR-45/IR-46/IR-47；不含 R23–R28/B7 R1–R20；C+5=A）、D185/D186、D183/D184r、D179/D180；不发布/P0 不 waiver/L2；不代签。

### 27.3 HTML / 证据 / 不写（D214 时点；D215 后见 §28.3）

- **HTML 当前**：**345,325 B / SHA256 `0c945b0228ff0256b6b19109531bb35b5ffadcf27cc12bb8b527007474ac2f95` @2026-12-25 18:33:38**（md 165,571 B@18:33:29）；归档 `Man大文件\manual-html-archive-2026-12-24\` 现 **26 份 HTML** + README/SHA256SUMS（**26/26 MATCH**）；`-d214` 重跑（仅快照）：示例 34/34、教程 19/19、片段 33/33；GL-07 0 fail/2 warn/5 info（R-03/binary_stale）+BI 0 fail/1 warn/3 info（R-11）。
- **不写**：R24 候选关闭；v44；R29+ 结果（R24 未到）；R19–R23 clean；B7 轮次=GAP-03/Gate-L 完成；C+4 已验收/已发布；C+5 已定；白帽已实施；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；29/29；GAP-03 关闭；D193–D196 已实现/已支持/已冻结；设计 26/27 已冻结；D196 芯片已确认。

## 28. 2026-12-26 D215：P30（B7 R24–R29）启动；R24–R28/IR-68..72 候选；R29 无新 IR FP；B7 归档 29/40；v43 不变（D215/D216 时点；**D220 已收口：IR-68..72 CLOSED_BY_REVIEW；v44；见 §29**）

> **D220 收口更新**：IR-68..72 → CLOSED_BY_REVIEW（P0；fix R24–R28）；**v44 72/OPEN 7（P0 3；P2 4）；closed 57；P0 34/31 闭**；R29 无新 IR（FP）；R1/P16 残余→B8-R1/IR-73 候选；B7 归档 29/40；independent `1286739c`/verify `ed765d6a`；证据 `p30-closure-b7-r24-r29-v44-2026-12-26.md`；B8 R1–R21/P31 见 §29。下文本节保留 D215/D216 时点记录。
>
> 触发：D215 `6a82c49a`；R24 `b5a4e039`/IR-68；R25 `d8245cf9`/IR-69；R26 `f2c2bc48`/IR-70；R27 `3ac30fc1`/IR-71；R28 `16162997`/IR-72；R29 `8275d8d7`；B7 台账 `mainline-40-rounds-2026-12-24-b7.md`；`ir-68..72-*`、`b7-r29-*`；P30 independent task-82/verify task-83/docs task-84；B8 台账 `mainline-40-rounds-2026-12-25-b8.md`（仅背景，不碰）。只改 docs 范围；未改设计规范正文/status/核心/CI/C+4 归档/C+3/C+2/主线 WIP；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。**P30 复核/verify 进行中、IR-68..72 待 Lead 登记、v44 未判**：本批为 WIP；不写关闭/v44；提交前报窗口。

### 28.1 B7 R24–R29（P30；B7 归档 29/40=72.5%；R30–R40 未跑）

- **R24 `b5a4e039` / IR-68 候选（P0；待 Lead 登记/P30 复核；未关闭）**：**聚合构造搬入 `O(w)`/`(w,1)` + 嵌套 `WRV` 的 `vec_get` 元素借用事实丢失**——S6 `let o=O(w); z1=5; *o.w.r=7`、S6c `q=&mut *o.w.r; z1=5`、S6d `let t=(w,1); z1=5; *t.0.r=7`、S3b `q=vec_get(w.v,0); vec_push(w.v,&mut y)` 旧 exit 0（FN；E0506/E0499）；修：moved/derived 扩展 Aggregate 目标重挂 + vec_get 动态根改挂容器；S2b 残留 FN（R25 修）；S6f/S2c/S1/S5/S7 保持拒；S6b/S6e/S6g/S4/S8 允；测试 4+4；`borrow_soundness` **94/1826**；门 **982.7s/1826/0/6/146+QEMU 8/8**；CI **`51773760666` success**；回填 `ecf36a01`/`d3a95651`；R24 clean 由 Lead 记（D292）/未独立复核。
- **R25 `d8245cf9` / IR-69 候选（P0；待 Lead 登记/P30 复核；未关闭）**：**枚举 payload 派生的嵌套 `WRV` + `vec_get` 元素引用事实代理（R24 残留 S2b 修复）**——Q1 `q=vec_get(w.v,1); z1=5; *q=7`、Q2 `q=vec_get(w.v,0); z1=5; *q=7`、Q7 `q=vec_get(w.v,1); z2=5; *q=7` 旧 exit 0（FN；E0506）；修：按容器 w 元素根为 q 追加代理事实（root=z1/z2、holder=q、祖先含 w；仅多元素根）；Q11 push while q 拒（保持；额外 `&mut y` 自冲突诊断，保守）；Q3/Q5/Q4 保持拒；Q6/Q9/Q10/Q13/S4 允；测试 4+4；`borrow_soundness` **95/1827**；门 **819.1s/1827/0/6/146+QEMU 8/8**；CI **`51778422827` success**；回填 `599c05a4`；R25 未 clean/未独立复核。
- **R26 `f2c2bc48` / IR-70 候选（P0；待 Lead 登记/P30 复核；未关闭）**：**`vec_push(p, v)` 把含 `&mut` 的聚合/嵌套 Vec 搬进 Vec p 时元素事实未重挂**——C1 `Vec<Vec<&mut i64>>`：`vec_push(v,&mut z1); vec_push(p,v); z1=5; vec_push(p,v2)`；C3 `Vec<WRV>`：`vec_push(p,WRV(v)); z1=5; vec_push(p,WRV(v2))` 旧 exit 0（FN；E0506）；修：R23 moved 扫描新增 `Rvalue::VecPush`（源集合 `moved[arg]∪{arg}` → p；derived/holder_base/moved）；C4 `Vec<WR>`/B2/B3 `O2(WRV)` 保持拒；A2/C7/D1/D2/A4/B7 允；C6 `vec_get(p,0)` 元素非 Copy 不支持；测试 4+4；`borrow_soundness` **96/1828**；门 **865.8s/1828/0/6/146+QEMU 8/8**；CI **`51782728167` success**；回填 `7a6c7436`；R26 未 clean/未独立复核。
- **R27 `3ac30fc1` / IR-71 候选（P0；待 Lead 登记/P30 复核；未关闭）**：**同一调用的多个实参别名未检**——G1 `two(&mut z1,&mut z1)`、G3 `two(&mut *r,&mut *r)`、G5 `take(&mut z1,z1)`、G6 三同根、G7 `field(&mut w,&mut w)`、G8 `two(&mut *r,&mut z1)` 旧 exit 0（FN；E0499/E0503）；修：`Rvalue::Call` 实参检查（引用事实/非引用读；直接 Fn 形参 `&mut`→Mut/`&`→Shared；两两 conflicts；`inherent_*` 两阶段接收者）；保持 G2/G9、B5-R3 共享重借用、两阶段 `p.bump(p.b)`；允许 G4/`sh(&z1,&z1)`/H4；H6 数组不同元素拒（既有保守）；H9 允；测试 4+4；`borrow_soundness` **97/1829**；门 **974.5s/1829/0/6/146+QEMU 8/8**；CI **`51788558705` success**；回填 `ca367533`；R27 未 clean/未独立复核。
- **R28 `16162997` / IR-72 候选（P0；待 Lead 登记/P30 复核；未关闭）**：**闭包捕获 `&mut` 引用局部后，闭包存活期间写/读被借根未检**——N1 `r=&mut z1; c=||*r=7; z1=5; c(0)`、N2 闭包同时捕获 z1 与 r（env 两 &mut 同根）、N14 `r=&mut z1; z1=5; c=...`、N17 两级 `r2=&mut *r`、N18 循环内 `z1=5; c(0)` 旧 exit 0（FN；E0506/E0499）；修：`check_closure_mut_capture` 加 ref_root 映射（传递）+ env 字段同根拒绝 + 闭包别名链/最后使用窗口内写/读 root 拒绝；N6/N7/N10/N13 保持拒；N5/N9/N8/N12 允；测试 4+4；`borrow_soundness` **98/1830**；门 **939.2s/1830/0/6/146+QEMU 8/8**；CI **`51794124338` success**；回填 `5e81e9d2`；R28 clean 由 Lead 记（D313 `7e0dbbee`）/未独立复核。
- **R29 `8275d8d7`（R27/IR-71 近似修正；FP 修复；不新增 IR）**：**间接调用（fn 指针）/闭包调用的形参种类**——P1 `f(r,r)`（`fn(&i64,&i64)`）、P3 闭包 `g(r,r)`、P9 `f(r,z1)`、P13 闭包 `g(r,z1)`、P15 `apply_sh` 内 `f(r,r)` 旧拒（FP；rustc 允）；修：Call 形参种类扩到 `Indirect{ptr}`（Fn{params}）与 `Closure{code}`（Fn{params}；args[0]=env 偏移1）；P2/P4/P5/P11/P14 保持拒；P12 允；**R30 残留候选：R1 `two(a,a)`、P16 `apply_mut` 内 `f(a,a)` 仍允（rustc E0499；R29 试修回退；R30–R40 未跑）**；测试 4+4；`borrow_soundness` **99/1831**；门 **906.3s/1831/0/6/146+QEMU 8/8**；CI **`51799130362` success**；回填 `2acacf4b`；R29 clean 由 Lead 记（D313 `7e0dbbee`）/未独立复核。
- **B7 归档 29/40=72.5%**：R1–R29 收口；**R30–R40 未跑**；B7 台账 `docs/l9.5/mainline-40-rounds-2026-12-24-b7.md`；R24–R29 clean 由 Lead 记（D313 `7e0dbbee`）/未独立复核；P30 independent task-82/verify task-83 进行中；**IR-68..72 待 Lead 登记；v43 不变、不预判 v44**。

### 28.2 状态 / B8 / 保留（不写关闭/v44；B8 不碰）

- **v43 不变**：**67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；IR-63/64/65/66/67 CLOSED_BY_REVIEW（P29 `bfd6d234`）；IR-68..72 为 **P0 候选**（未登记前不进 v43）；**不预判 v44**；P30 收口/Lead 登记后才按实际（不代签）。
- **B8 主线并行（不碰）**：B8 R1–R40 已启动；**R20 WIP 未审**；B8 结果/候选不属本批范围，不写；B8 台账 `docs/l9.5/mainline-40-rounds-2026-12-25-b8.md`（只读）。
- **D215**：P30（B7 R24–R29）并行启动（independent task-82/verify task-83/docs task-84）；B7 归档 29/40；B8 主线继续；其他 Gate-L 非借还块需另派 disjoint writer；编辑器/Pure 实现仍被 Gate-L/Gate-E 阻塞；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2。
- **保留**：D208–D215（R23/IR-67；task-63；D210 `ab50b797`；D211；D212；D213；D214；D215）；task-63 `202c1efe`/`db5c04d3`（六套 PASS；自复验非独立）；**D180 语言侧 `1f793719` 已实现（D209）；clean VM/编辑器/独立复核未完成；便携 zip 代码已实现（task-88 `0a999265`+`58256df1`；本机 fixture 157/0、25/0、19/0；旧 F2P 58/99；独立 verify task-89 通过（`d89db2aa`）；真实 zip/clean VM/编辑器未验）；GAP-35 OPEN；不写已验收/已支持/已发布**；D207/D206/D202/D201/D200/D199/task-62、D193–D198/设计 26/27（未实现/未冻结）、C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R20；C+5=A）、D185/D186、D183/D184r、D179/D180；C+3/C+2 不动；不发布/P0 不 waiver/L2；不代签。

### 28.3 HTML / 证据 / 不写

- **HTML 当前（教程 v0.3.2；Lead 重写 `76e09be5`）**：**254,082 B / SHA256 `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @2026-12-26 16:32:30**（md 104,472 B@16:31:47）；归档 `Man大文件\manual-html-archive-2026-12-24\` 现 **27 份 HTML** + README/SHA256SUMS（**27/27 MATCH**）；`-v032` 重跑（仅快照）：示例 34/34、教程 19/19（完整块）、片段 33/33（22 自包含+1 上下文+1 反例+9 非代码）；GL-07 0 fail/2 warn/5 info（R-03/binary_stale）+BI 0 fail/1 warn/3 info（R-11）。旧 D215 快照作废（教程重写；归档移除）。GL-07 0 fail/2 warn/5 info（R-03/binary_stale）+BI 0 fail/1 warn/3 info（R-11）。
- **不写**：IR-68..72 已登记/已关闭/已复核；v44；R30+ 结果（R30–R40 未跑）；B8 结果/候选；R19–R29 clean；B7 轮次=GAP-03/Gate-L 完成；C+4 已验收/已发布；C+5 已定；白帽已实施；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；29/29；GAP-03 关闭；D193–D196 已实现/已支持/已冻结；设计 26/27 已冻结；D196 芯片已确认。

## 29. 2026-12-26 D219–D221：P30 收口（v44）+ P31 收口（IR-73..77 CLOSED_BY_REVIEW；v45 77/OPEN 7）；B8 R1–R21/P32（R22–R31）；教程 v0.3.2（不预判 v46）

> **D221 更新（P31 收口）**：**B8 R1–R21 收口；IR-73/74/75/76/77 → CLOSED_BY_REVIEW（P0；fix R1–R5）；v45 77 findings / CLOSED_BY_REVIEW 61 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 62（61+CWL 1）；P0 39/36 闭**；independent `39d51f37`/verify `8af31022`（3762/3762；R-12 11/11×21；borrow 100–120；Rust 54=29 拒+25 允；21/21 CI success；R8 rerun `51887151721`）；B7 归档 29/40；**B8 22/40=55%（R22 收口；P31 时点 21/40）**；R21 S6→R22 `0b2b508c`（R22 回填 `0cc293a6`（门尝试2 1086.1s/1853；CI `51927171521` success；borrow 121；B8 22/40））；**P32 = B8 R22–R31（R22–R31 收口后另批；不预判 v46）**；证据 `p31-closure-b8-r1-r21-v45-2026-12-26.md`。下文本节保留 D219/D220（P30/v44）时点。
>
> 触发：D219 恢复（用户 17:03「全部开始干活」）；D220 P30 收口 `48b06a49`；`p30-closure-b7-r24-r29-v44-2026-12-26.md`；independent `1286739c`；verify `ed765d6a`；B8 台账 `mainline-40-rounds-2026-12-25-b8.md`；教程 v0.3.2 `76e09be5`；D217/D218；Lead task-87。只改 docs 范围；**不改教程/桌面 HTML（Lead 已定稿）**；未改设计规范正文/status/核心/CI/C+4 归档/C+3/C+2/主线 WIP；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。**P31 复核/verify 完成（复核通过；IR-73..77 待 Lead 登记/收口；v44 不变）、B8 R22+ 不入批**：不预判 v45；不写 B8 收口/IR-73..77 关闭。

### 29.1 P30 收口 / v44（D220）

- **P30 复核通过**：independent `1286739c` + verify `ed765d6a`（66 新探针×R23–R29=462/462；old 55×=330/330；B7 54×=324/324；合计 **1116/1116**；R-12 11/11；Rust 31=20 拒+11 允；H6 Rust E0499 更正）；R24–R29 六轮均核验；**IR-68/69/70/71/72 → CLOSED_BY_REVIEW（P0；fix R24–R28）**；R29 为 FP 修复、无新 IR；R1/P16 残余→B8-R1/IR-73 候选（不属 P30）。
- **v44**：**72 findings / CLOSED_BY_REVIEW 56 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 57（56+CWL 1）；P0 34/31 闭**；**不预判 v45**；IR-48..62 CLOSED；IR-63..72 CLOSED_BY_REVIEW；R30–R40 未跑。
- **B7 归档 29/40=72.5%**：R1–R29 收口；B7 台账 `docs/l9.5/mainline-40-rounds-2026-12-24-b7.md`；B7 轮次≠GAP-03/Gate-L 完成。
- **R29 残余**：R1 `two(a,a)`、P16 `apply_mut` 内 `f(a,a)`（`&mut` 引用参数多实参别名）→ **B8-R1 已修（IR-73 候选；B8 范围）**；不属 P30、不关闭。

### 29.2 B8 R1–R21 / P31 收口（D221；21/40=52.5%；P32（R22–R31）；不预判 v46）

- **B8 22/40=55%（R22 收口；P31 时点 21/40）**：R1–R21 已收口；R21 `0215873d`/回填 `e53004f3`/门 859.8s/1852/CI `51921479878` success/borrow 120；R22–R40 恢复；**S6→R22 `0b2b508c`**；B8 台账 `docs/l9.5/mainline-40-rounds-2026-12-25-b8.md`。
- **IR-73..77 → CLOSED_BY_REVIEW（P0；P31/D221；fix R1–R5）**：R1 **IR-73** `&mut` 引用参数多实参别名未检（`two(a,a)`/`apply_mut` 内 `f(a,a)`；旧允 FN；E0499）；R2 **IR-74** 闭包捕获含 `&mut` 聚合后根窗口未检；R3 **IR-75** 重赋值 `&mut` 引用字段后旧根借用未随聚合存活；R4 **IR-76** `vec_pop`/`vec_remove`/`vec_swap_remove` 取出的 `&mut` 元素未建事实；R5 **IR-77** 聚合元素（`Vec<WR>`/`Vec<WR2>`）pop/remove 取出的含 `&mut` 聚合未建事实；**R1–R5 测试 4+4/轮；borrow 99→104；总测试 1832–1836；门 937.3/802.1/794.0/893.7/931.7s；CI `51802269662`/`51804273604`、`51867036438`、`51869639375`、`51872227585`、`51874835028` 全 success（4/4）**。
- **R6–R21 边界修复（FP/FN；不新增 IR）**：R6 重赋值旧借结束；R7 闭包捕获③窗口化；R8 实参从左到右 NLL；R9 实参临时 `&mut` 借次序；R10 实参临时 `&mut` 活到调用；R11 二元操作数从左到右 NLL；R12 聚合字段从左到右 NLL+重挂仅含引用聚合；R13 方法接收者两阶段保留期；R14 方法接收者两阶段保留创建/共享借用；R15 trait impl 方法接收者两阶段；R16 经 `&mut` 参数/引用字段接收者；R17 经 `&mut` 参数/引用字段接收者+不相交 `&mut` 实参；R18 接收者根共享重借用；R19 赋值先求值 RHS；R20 复合赋值先 RHS（lowering）；R21 `&mut` 引用字段方法接收者边界（lowering；S6 残余→R22）；borrow 104→120；总测试 1836→1852；**不预判 v45**。
- **P31 收口（D221）**：independent `39d51f37`/verify `8af31022`（3762/3762；R-12 11/11×21；borrow 100–120；Rust 54=29 拒+25 允；21/21 CI success；R8 rerun `51887151721`）；**IR-73..77 → CLOSED_BY_REVIEW（P0；fix R1–R5）**；**v45 77/OPEN 7（P0 3；P2 4）；closed 62（61+CWL 1）；P0 39/36 闭**；R21 S6→R22 `0b2b508c`（不入 P31；R22 回填 `0cc293a6`；P32 继续）；**P32 = B8 R22–R31（另批；不预判 v46）**。 **R22+ 不入批**；不代签/不关闭；不预判 v45。
- **保留**：D215–D220、task-63 `202c1efe`/`db5c04d3`（六套 PASS；自复验非独立）、**D180 语言侧 `1f793719` 已实现（D209）；clean VM/编辑器/独立复核未完成；便携 zip 代码已实现（task-88 `0a999265`+`58256df1`；本机 fixture 157/0、25/0、19/0；旧 F2P 58/99；独立 verify task-89 通过（`d89db2aa`）；真实 zip/clean VM/编辑器未验）；GAP-35 OPEN；不写已验收/已支持/已发布**、D207/D206/D202/D201/D200/D199/task-62、D193–D198/设计 26/27（未实现/未冻结）、**C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）**、D185/D186、D183/D184r、D179/D180；C+3/C+2 不动；不发布/P0 不 waiver/L2；不代签。

### 29.3 教程 v0.3.2 / HTML / 证据 / 不写

- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅在 3.2–3.3/FAQ/附录；普通示例不再在开头写 `#[panic_handler]`（当前 host 链接限制，非头文件/语言声明；集中附录 H；裸机 11.1 保留）；旧 v0.3.0/v0.3.1 快照作废并移除；**桌面 HTML 254,082 B / SHA256 `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @2026-12-26 16:32:30**（md 104,472 B@16:31:47）；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`，**27 份 HTML + 27/27 MATCH**。
- **证据 `-v032`**：示例 **34/34**；完整块 **11/11**；片段清单 **39（63 块；11 complete-main、2 QEMU、7 命令、4 planned）**；模板校验 **28/28**（19 自包含+1 上下文+8 非代码；0 failed/0 missing）；GL-07/BI 未重跑（上次 0 fail/2 warn/5 info + BI 0 fail/1 warn/3 info）。
- **不写**：R22+ 结果（P32=B8 R22–R31 进行中；不预判 v46）；v46；B8 收口/clean；C+5/发布；P0 waiver；B7/B8 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。

## 30. 2026-12-26 D223/D224：IR-78 [P0] OPEN / v46 78/OPEN 8；R23 收口（B8 23/40）；R24 收口（P35d；未 clean）/R25；task-89 独立 verify 通过/GAP-35 仍 OPEN（D223/D224 时点；**D225–D227 见 §31**）

> 触发：D223 `3defc87b`；D224 `123c5e11`；`ir-78-r24-vec-elem-receiver-fn-2026-12-26.md`；`independent-review-p32a/p32b`；R23 `57fa1a0d`/回填 `14d14073`；R24 `61d953a9`；`verify-install-d180-portable-2026-12-26.md`；`verify-b8-r22-r31-p32-2026-12-26.md`；Lead。只改 docs 范围；**不改教程/桌面 HTML（Lead 定稿 v0.3.2）、B8 R24+/R25+ WIP、verify-b7、C+4/C+3/C+2**；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。**R24 收口（P35d；未 clean） 门/回填在途（本批不写 R24 结果）、R25 收口（verify R25–R26 `7fecac60`（R25 60/60；R26 60/60；P35e/P35f 2A `407eac1a`）；R25 clean 待记）、P32 未收口**：不写 R24+ 结果/IR-78 已修已关闭/v47；提交前报窗口。

### 30.1 IR-78 [P0] OPEN / v46（D224）

- **IR-78 [P0] OPEN（D224 时点；**D227 已 CLOSED_BY_REVIEW，见本手册 §31 / 新记录**；R25 预期修；不预判 v47）**：`v: Vec<&mut T>` 元素字段接收者 `v[0].r.bump(p.b)`（X1–X7 同类）在 R21–R24 均允（FN），Rust E0503/E0502/E0499 拒；根因：R21 lowering 自动重借用事实对 **Vec 元素字段**未解析到元素根 p/q；R21 前 copy 会拒（FP），R21+ 变 allow（FN）；X8（`v[0].r.bump(p.b); let y=v[0].s.b`）拒一致；**P31 复核未覆盖 Vec 元素接收者**（范围 R1–R21；候选 R21–R24 均允；覆盖缺口记录；**P31/v45 结论不变**）；R24 报告/独立 P32c 确认；记录 `docs/l9.5/ir-78-r24-vec-elem-receiver-fn-2026-12-26.md`。
- **v46**：**78 findings / CLOSED_BY_REVIEW 61 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 8（P0 4：IR-01/02/03/78；P2 4：IR-28/29/35/38；P1 0）；closed 62（61+CWL 1）；P0 40/36 闭**；IR-48..62 CLOSED；IR-63..77 CLOSED_BY_REVIEW；**IR-78 OPEN**；**不预判 v47**；B7 归档 29/40；B8 23/40；P32=B8 R22–R31。

### 30.2 B8 R23 收口 / R24 WIP / R25 收口（verify R25–R26 `7fecac60`（R25 60/60；R26 60/60；P35e/P35f 2A `407eac1a`）；R25 clean 待记） / P32

- **R23 收口**：`57fa1a0d`/回填 `14d14073`；门 **884.0s/1854/0/6/146+QEMU 8/8**；CI **`51931952350` success**；borrow 121→**122**；测试 1854；R23 = R22 残留 C1–C3 收口 / R8/R12 边界收口（FP；不新增 IR；C1/C2/C3/C6/C7/C10 允；C8/C9/C11/C12/M1 拒）；P32b independent R23 通过（`07effaad`）；**B8 23/40=57.5%**。
- **R24 WIP（不写结果；未收口/未复核）**：`61d953a9`；Vec 元素里的 `&mut` 引用字段读后读根（R23 边界 FP 修复；V1/V2/V6/V7/V18/Y1 允；V4/V8/V10/V12/Y6 拒；borrow 122→**123**；测试 1855）；**发现新 P0 候选 IR-78**（R25 残留）；门/CI 待回填（门/回填在途（本批不写 R24 结果））；**R24 未收口/未独立复核**；P32c 复核中。
- **R25 收口（verify R25–R26 `7fecac60`（R25 60/60；R26 60/60；P35e/P35f 2A `407eac1a`）；R25 clean 待记）**：预期修 IR-78（Vec 元素接收者）+ W1/W2/B4/D5 残留；**不入本批/WIP 未审**；不写 R25 结果。
- **P32 = B8 R22–R31**：R22/R23 已复核（independent P32a `7a287c6c`/verify `92ab3b70`；P32b `07effaad`）；R24 复核中；R25–R31 待；P32 终稿待 R22–R31 齐；**不预判 v47**；R22/R23 clean 由 Lead 记（D289）/未收口（P32 终稿待）。

### 30.3 task-89 / D180 便携 zip / GAP-35 矩阵（verify 通过；GAP-35 仍 OPEN）

- **repair task-88**：`0a999265`+`58256df1`；便携 zip `install.ps1` 先卸后装（默认/-Update/-Force；旧清空校验；旧卸载失败/残留→恢复旧+中止；新装失败回滚+清本次新增 PATH；`-ModifyPath` 保留；无/损坏 manifest 拒绝；用户文件保留；单 manifest）；10 文件（两脚本+证据）；未碰 core/B8/C+4/C+5/C+3/C+2。
- **独立 verify task-89（`d89db2aa`；D223）**：独立复跑 新 upgrade smoke **157P/0F**、旧代码 **F2P 58P/99F**（预期）、install-smoke **25P/0F**、install-snapshot **19P/0F**；独立手工 fixture **5/5**（A→B 更新、单 manifest、旧清空、用户文件/工程保留、PATH 恰一次、fresh -Update 拒、无 manifest 拒、-Uninstall）；D180 行为/标记/范围/证据核对通过；旧的 `install.ps1` blob `13cd563d…`（内容 sha256 `7a24b9f7…`）自 `b1d569b8` 起未变；未改 dist/repair 证据；无 core/B8/C+4/C+5/C+3/C+2。
- **GAP-35 仍 OPEN**：仅本机 TEMP fixture；**真实 portable/full zip/Setup 仍 12-22 旧构建未重打**；clean-env ENV_BLOCKED；真实 clean Windows VM 未跑；编辑器 Gate-E 未验；停进程/单实例/硬杀断电/磁盘满（仅注入式 mid-copy）/4h/4j OS 级未覆盖；无 manifest 残余不自动清；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 Inno/tar/deb/rpm `1f793719` 保留；**不写已支持/已验收/已关闭**。
- **保留**：D215–D224、task-63、D180 语言侧 `1f793719` 已实现；C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）；D185/D186；D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。

### 30.4 教程 / 证据 / 不写

- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **不写**：IR-78 已修/已关闭/已复核；v47；R24+ 结果（R24 WIP 门中未收口/未复核；R25+ 不入本批）；B8 收口/clean；C+5/发布；P0 waiver；B7/B8 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。

## 31. 2026-12-26 D225–D227：R24/R25 收口；IR-78 → CLOSED_BY_REVIEW（P0）；v47 78/OPEN 7；R27 WIP；P32 B8 R22–R31；不预判 v48（D225–D227 时点；**D228 见 §32**）

> 触发：D225 `1ecebbe2`；D226 `9a6d825a`；D227 `f0d6e0cb`；R24 `61d953a9`/回填 `d66a1d90`；R25 `bfcb0c29`/回填 `78a162c4`；verify `55b2040d`；independent P32c `80b1e129`；`docs/l9.5/ir-78-*`、`b8-r24-*`、`b8-r25-*`；Lead。只改 docs 范围；**不改教程/桌面 HTML（Lead 定稿 v0.3.2）、B8 R26+/R27+ WIP、verify-b7、C+4/C+3/C+2**；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。**R27 WIP、R27–R31 待、P32 未收口**：不写 R26+ 结果/v48；提交前报窗口。

### 31.1 R24 收口 / D225–D226（B8 24/40=60%；IR-78 发现与更正；R25 收口（verify R25–R26 `7fecac60`（R25 60/60；R26 60/60；P35e/P35f 2A `407eac1a`）；R25 clean 待记））

- **R24 收口**：`61d953a9`/回填 `d66a1d90`；门 **975.6s/1855/0/6/146+QEMU 8/8**；CI **`51935210961` success**；borrow **123**；测试 1855；Vec 元素里的 `&mut` 引用字段读后读根（R23 边界 FP 修复；V1/V2/V6/V7/V18/Y1 允；V4/V8/V10/V12/Y6 拒）；**发现 IR-78**（R25 残留）；**B8 24/40=60%**；verify `06c64e2c` 加入 P32 R23/R24 与 IR-78 独立复现（12+25 探针 R21–R24=148/148；IR-78 X1–X7 R21–R24 允 vs Rust E0503/E0502/E0499；X8 拒一致；D5 待 R25）。
- **D226 更正**：**W1/W2/B4 独立 Rust 复核均 E0503 拒**（R24 报告 §4“rustc 允”不成立；已加 Lead correction）；**R25 不应改允 W1/W2/B4**（否则新 FN）；D5 待 R25；R25 正确方向=仅修 IR-78（X1–X7 改拒/X8 保持）+更正报告。
- **独立 P32c（R24 阶段）**：R24 修 V1/V2/V6/V7/V18/Y1 6 探针；V4/V8/V10/V12/Y6 保持拒；IR-78 X1–X7 R21–R24 均允（FN）、X8 拒；Rust X1–X7 E0503/E0502/E0499；R24 无超出 IR-78 新候选；borrow 123/1855；R-12 11/11；B8 R1–R23 探针 6 diff；B7 255 探针 0 diff；**K1/K2 报告行更正**。

### 31.2 R25 收口 / IR-78 → CLOSED_BY_REVIEW / v47（D227）

- **R25 收口**：`bfcb0c29`/回填 `78a162c4`；门 **1059.0s/1856/0/6/146+QEMU 8/8**；CI **`51937899340` success**；borrow 123→**124**；测试 1856；范围 `l-mir/lower.rs` +12/-1 + `borrow` +120；**B8 25/40=62.5%**；R27 WIP；R27–R31 待；B7 归档 29/40。
- **IR-78 → CLOSED_BY_REVIEW [P0]（D227；P31 覆盖缺口记录；P31/v45 结论不变）**：R25 保守收口：**X1–X7 R24 允→R25 拒**；X8 保持拒；Z11 0→1（保守）；Z1/Z2/Z5/Z7/Z8/Z9/Z10/Z12 允；Z6 保持拒；**Z3/Z4（`bump(1)`/`bump(z1)`）R24 允→R25 拒（Rust 允；已知保守 FP；非 P0/不属 IR-78；候选 R26+）**；**W1/W2/B4/D5 真实读 R21–R25 保持拒（Rust E0503；D226 更正已确认；非 FP；R25 不改允）**；D5 ignore 形态 Man 拒/Rust 允（保守；非 FN）；**无新 FN**；Rust 25=14 拒+11 允；B8 171/B7 175 R24→R25 0 diff。
- **verify `55b2040d`**：25 探针×R21–R25=**125/125**；R-12 11/11；borrow 124/124；crates 仅 `l-mir/lower.rs`+`borrow`；R25 已收口；IR-78 保守修复（不代签/不关闭）；P32c 待。
- **independent P32c `80b1e129`**：B8 R24–R25/IR-78 复核通过；**IR-78 → CLOSED_BY_REVIEW [P0]**；R25 残余 Z3/Z4 保守 FP→R26+；R26–R31 待；**D227 Lead 登记/收口**。
- **v47**：**78 findings；CLOSED_BY_REVIEW 62；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 63（62+CWL 1）；P0 40/37 闭**；IR-48..62 CLOSED；IR-63..77 CLOSED_BY_REVIEW；**IR-78 CLOSED_BY_REVIEW**；**不预判 v48**；无 P0 waiver。
- **P32 = B8 R22–R31**：R22/R23/R24/R25 已复核/verify（P32a/P32b/P32c；verify `92ab3b70`/`06c64e2c`/`55b2040d`）；**R27 WIP（不写结果）；R27–R31 待**；P32 终稿待 R22–R31 齐；**不预判 v48**。

### 31.3 task-89 / GAP-35 矩阵（保留；GAP-35 仍 OPEN）

- **repair task-88**：`0a999265`+`58256df1`；便携 zip `install.ps1` 先卸后装；10 文件。
- **独立 verify task-89（`d89db2aa`）通过**：新 upgrade smoke **157/0**、旧代码 **F2P 58/99**（预期）、install-smoke **25/0**、install-snapshot **19/0**、手工 fixture **5/5**；旧 blob `13cd563d…` 自 `b1d569b8` 未变；无 core/B8/C+4/C+5/C+3/C+2。
- **GAP-35 仍 OPEN**：仅本机 TEMP fixture；真实 portable/full zip/Setup 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；真实 clean Windows VM 未跑；编辑器未验；停进程/单实例/硬杀断电/磁盘满（仅注入式 mid-copy）/4h/4j OS 级未覆盖；无 manifest 残余不自动清；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留；**不写已支持/已验收/已关闭**。

### 31.4 教程 / 证据 / 保留 / 不写

- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @2026-12-26 16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **保留**：D215–D227、task-63、D180 语言侧 `1f793719` 已实现；C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）；D185/D186；D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：R26+ 结果（R27 WIP 未审；R27–R31 待；P32 未收口）；v48；B8 收口/clean；C+5/发布；P0 waiver；B7/B8 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。

## 32. 2026-12-26 D228：IR-79 [P0] OPEN / v48 79/OPEN 8；R27 WIP（不写结果）；R27+ 根解析；P32；不预判 v49（D228 时点；**D229/D230 见 §33**）

> 触发：D228 `241abab6`；R26 `31282152`；`ir-79-r26-array-elem-receiver-fn-2026-12-26.md`；`b8-r26-array-ref-field-ir79-2026-12-26.md`；independent P32d；Lead。只改 docs 范围；**不改教程/桌面 HTML（Lead 定稿 v0.3.2）、B8 R26+/R27+ WIP、verify-b7、C+4/C+3/C+2**；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。**R27 WIP（门运行中；不写 R26 结果）；R27–R31 待；P32 未收口**：不写 IR-79 已修/已关闭/v49；提交前报窗口。

### 32.1 IR-79 [P0] OPEN / v48（D228）

- **IR-79 [P0] OPEN（未关闭；不预判 v49）**：数组元素 `&mut` 引用字段接收者 `a[0].r.bump(p.b)`（X1/X2/X5/X6/X7）R25 仍允（FN），R26 保守收口改拒；Rust E0503/E0499；X3 `a[0].r.bump(a[0].r.b+1)`、X4 `add_mut(&mut *a[0].s)` Rust 允但 R26 拒（保守 FP）；Z3/Z4 仍保守 FP→R27+；Z1/Z2 零实参允；结构体保持；根因：R21 lowering 自动重借用事实对**数组元素**（投影 `[Index, Field r]`；IR-78 只覆盖 Vec `Field "ptr"`）未解析到元素根 p/q；R26 以「接收者路径含 `Index` + 有实参 → 不自动重借用」保守收口；**R27+ 待真正根解析/实参分析**；R26 无其它新 P0；记录 `docs/l9.5/ir-79-r26-array-elem-receiver-fn-2026-12-26.md`。
- **v48**：**79 findings / CLOSED_BY_REVIEW 62 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 8（P0 4：IR-01/02/03/79；P2 4：IR-28/29/35/38；P1 0）；closed 63（62+CWL 1）；P0 41/37 闭**；IR-48..62 CLOSED；IR-63..78 CLOSED_BY_REVIEW；**IR-79 OPEN**；**不预判 v49**；B7 归档 29/40；B8 25/40（R27 WIP）；P32=B8 R22–R31。
- **R27 WIP（不写结果）**：`31282152`；数组元素字段引用读 FP 修复（A1–A4/A10 R25 拒→R26 允；A8/A9/A11 保持拒）+ 发现 IR-79 并保守收口；**门运行中；未收口/未复核**；B8 25/40（R26 未收口）；R27–R31 待；**不写 R26 结果/borrow/测试/门/CI**；R26 报告 `b8-r26-array-ref-field-ir79-2026-12-26.md`（只读引用，不预判）。
- **独立 P32d**：确认 IR-79（数组元素接收者 FN）；R26 保守收口 X1/X2/X5/X6/X7 改拒；X3/X4/Z3/Z4 保守 FP→R27+；R26 无其它新 P0；**P32**：R22–R25 已复核/verify；R26 复核待收口；R27–R31 待；P32 终稿待 R22–R31；**不预判 v49**；B8 25/40 已收口（R27 WIP 后 26/40）。

### 32.2 task-89 / GAP-35 矩阵（保留；GAP-35 仍 OPEN）

- **独立 verify task-89（`d89db2aa`）通过**：repair task-88 `0a999265`+`58256df1`（便携 zip `install.ps1` 先卸后装；10 文件）；新 upgrade smoke **157/0**、旧代码 **F2P 58/99**（预期）、install-smoke **25/0**、install-snapshot **19/0**、手工 fixture **5/5**；旧 blob `13cd563d…` 自 `b1d569b8` 未变；无 core/B8/C+4/C+5/C+3/C+2。
- **GAP-35 仍 OPEN**：仅本机 TEMP fixture；真实 portable/full zip/Setup 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；真实 clean Windows VM 未跑；编辑器未验；停进程/单实例/硬杀断电/磁盘满（仅注入式 mid-copy）/4h/4j OS 级未覆盖；无 manifest 残余不自动清；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留；**不写已支持/已验收/已关闭**。

### 32.3 保留 / 教程 / 不写

- **保留**：D215–D228、R24/R25 收口、IR-78 CLOSED/v47、task-63、D180 语言侧 `1f793719` 已实现；C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）；D185/D186；D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **不写**：IR-79 已修/已关闭/已复核；R26+ 结果（R27 WIP 未审；R27–R31 待；P32 未收口）；v49；B8 收口/clean；C+5/发布；P0 waiver；B7/B8 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。

## 33. 2026-12-26 D229/D230：R26 收口（B8 26/40）；IR-79 → CLOSED_BY_REVIEW；v49 79/OPEN 7；A10 更正；R27 WIP；不预判 v50（D229/D230 时点；**D231/D232 见 §34**）

> 触发：D229 `c3f43b49`；D230 `61fc9b4f`；R26 `31282152`/回填 `1976aece`；verify `28220d81`；independent P32d `4bafb40d`；`docs/l9.5/ir-79-*`、`b8-r26-*`；Lead。只改 docs 范围；**不改教程/桌面 HTML（Lead 定稿 v0.3.2）、B8 R27+/R28+ WIP、verify-b7、C+4/C+3/C+2**；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。**R27 WIP；R28–R31 待；P32 未收口**：不写 X3/X4/Z3/Z4 已修/R27+ 结果/v50；提交前报窗口。

### 33.1 R26 收口 / IR-79 → CLOSED_BY_REVIEW / v49（D229/D230）

- **R26 收口**：`31282152`/回填 `1976aece`；门 **1010.6s/1858/0/6/146+QEMU 8/8**；CI **`51941099709` success**；borrow 125→**126**；测试 1858；R-12 11/11；**B8 26/40=65%**；R26=数组元素字段引用读 FP 修复（A1–A4/A10b R25 拒→R26 允；A8/A9/A11 保持拒）+ IR-79 保守收口；R26 无其它新 P0；R27 WIP；R28–R31 待；B7 归档 29/40。
- **IR-79 → CLOSED_BY_REVIEW [P0]（D230；P31/v45、P32c/v47 不变）**：R26 保守收口：**X1/X2/X5/X6/X7 R25 允→R26 拒**（Rust E0503/E0499）；X8/Z6 保持拒；Z1/Z2/Z5 允；结构体保持；**X3/X4（Rust 允但 R26 拒）与 Z3/Z4（数组，Rust 允但 R26 拒）保守 FP→R27+**（非 P0/不属 IR-79）；R26 无其它新 P0；**R27+ 根解析/实参分析/复核**。
- **A10 更正（D230）**：R26 报告 §4 把 A10（if 条件分支）列“R25 拒→R26 允”过宽；verify/independent 一致：**A10 R25/R26 均允（0→0）**；实际变化=**A1–A4 + `array_plain_field`（A10b）**；A8/A9/A11 保持拒；R26 报告已加 Lead correction；P32 终稿记录；台账同步更正。
- **verify `28220d81`**：25 探针×R25/R26=**50/50**；IR-79 X1/X2/X5/X6/X7 R25 允→R26 拒；X8/Z6 拒；Z1/Z2/Z5 允；X3/X4 R25 允→R26 拒（保守 FP；Rust 允）；Z3/Z4 数组 R25 允→R26 拒（保守 FP；Rust 允→R27+）；A1–A4/A10b R25 拒→R26 允；A5/A6/A7 允；A10 if 形态 R25/R26 已允（报告 A10 未复现；A10b 为变化）；A8/A9/A11 拒（Rust E0503）；Rust 25=9 拒+16 允；R25 探针/B8 171/B7 175 R25→R26 0 diff；crates `check.rs` +81/-6、`l-mir/lower.rs` +12/-4、`borrow` +174；R26 已收口；R27 WIP。
- **independent P32d `4bafb40d`**：B8 R26/IR-79 复核通过；**IR-79 → CLOSED_BY_REVIEW [P0]**；残余 X3/X4/Z3/Z4 保守 FP→R27+；R27–R31 待；**D230 Lead 登记/收口**。
- **v49**：**79 findings；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 64（63+CWL 1）；P0 41/38 闭**；IR-48..62 CLOSED；IR-63..79 CLOSED_BY_REVIEW；**不预判 v50**；无 P0 waiver。
- **P32 = B8 R22–R31**：R22–R26 已复核/verify（P32a–P32d；verify `92ab3b70`/`06c64e2c`/`55b2040d`/`28220d81`）；**R27 WIP（不写结果）；R28–R31 待**；P32 终稿待 R22–R31 齐；**不预判 v50**。

### 33.2 task-89 / GAP-35 矩阵（保留；GAP-35 仍 OPEN）

- **独立 verify task-89（`d89db2aa`）通过**：repair task-88 `0a999265`+`58256df1`（便携 zip `install.ps1` 先卸后装；10 文件）；新 upgrade smoke **157/0**、旧代码 **F2P 58/99**（预期）、install-smoke **25/0**、install-snapshot **19/0**、手工 fixture **5/5**；旧 blob `13cd563d…` 自 `b1d569b8` 未变；无 core/B8/C+4/C+5/C+3/C+2。
- **GAP-35 仍 OPEN**：仅本机 TEMP fixture；真实 portable/full zip/Setup 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；真实 clean Windows VM 未跑；编辑器未验；停进程/单实例/硬杀断电/磁盘满（仅注入式 mid-copy）/4h/4j OS 级未覆盖；无 manifest 残余不自动清；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留；**不写已支持/已验收/已关闭**。

### 33.3 教程 / 保留 / 不写

- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **保留**：D215–D230、R24/R25/R26 收口、IR-78/IR-79 CLOSED、v47/v48 保留、task-63、D180 语言侧 `1f793719` 已实现；C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）；D185/D186；D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：X3/X4/Z3/Z4 已修/R27+ 结果（R27 WIP 未审；R28–R31 待；P32 未收口）；v50；B8 收口/clean；C+5/发布；P0 waiver；B7/B8 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。

## 34. 2026-12-26 D231/D232：R27 收口（B8 27/40）+ X3/X4 更正；R28 收口（B8 28/40）；Z3/Z4 FP 收口；array X3/X4→R29+；R29 WIP；P32e/P32f；不预判 v50（D231/D232 时点；**D233–D235 见 §35**）

> 触发：D231 `af2b2382`/`d12f4c18`；D232 `3198d2d4`；R27 `eae13d3c`/回填 `cccdeabd`；R28 `298aac98`/回填 `ba536795`；verify `ac7b6276`；independent P32e `b86b0f0f`、P32f `8a39e30a`；`docs/l9.5/b8-r27-*`、`b8-r28-*`；Lead。只改 docs 范围；**不改教程/桌面 HTML（Lead 定稿 v0.3.2）、B8 R29+/R30+ WIP、verify-b7、C+4/C+3/C+2**；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。**R29 WIP；R30–R31 待；P32 未收口**：不写 array X3/X4 已修/R29+ 结果/v50；提交前报窗口。

### 34.1 R27 收口 / P32e / X3/X4 区分（D231）

- **R27 收口**：`eae13d3c`/回填 `cccdeabd`；门 **1110.5s/1859/0/6/146+QEMU 8/8**；CI **`51944234368` success**；borrow 126→**127**；测试 1859；R-12 11/11；**B8 27/40=67.5%**；R27=结构体/元组字段里的 Vec 元素 `&mut` 引用字段读后读根 FP 修复（P1–P4/P6/P8/P9 R26 拒→R27 允；P5/P7 保持拒；O5–O9 保持拒）；**R27 无新 IR**；R28 收口 28/40（`f0c8a803`/回填 `5ffd80d2`；门 929.2s/1890 PASS；CI 清盘 `2f97fb82`→`41b8d0ff` run `52055687562` 4/4；borrow 158；`vec_extend` 聚合切片复制出 E0507/E0508 + 闭包 env 字段读取边界；P35h `1a0c1830`/2A `c1318172`；verify R28–R29 `16839a90`（R28 25 探针 50/50；Rust 25=7+18；R29 24 探针 48/48；Rust 24=5+19；R-12 11/11；borrow 158/159）；P35h 2A `c1318172`/P35i 2A `89376923`；**R28/R29 clean 由 Lead 记（D313 `7e0dbbee`）；B9 29/40 clean**）；R29 收口 29/40（`9f29ef6b`/回填 `7cad988a`；门 928.6s/1891 PASS；CI attempt1 windows DAP 偶发→attempt2 `52059086531` 4/4；`f1c06c70` run `52060732333` 4/4；borrow 159；`vec_get` 值聚合共享标量读链（P35g FP 修复）+ 可变/整体使用保持拒；P35i `9911e336`/2A `89376923`；verify R28–R29 `16839a90`（R28 25 探针 50/50；Rust 25=7+18；R29 24 探针 48/48；Rust 24=5+19；R-12 11/11；borrow 158/159）；P35h 2A `c1318172`/P35i 2A `89376923`；**R28/R29 clean 由 Lead 记（D313 `7e0dbbee`）；B9 29/40 clean**）；R30 WIP（不写结果）；R29–R31 待；B7 归档 29/40。
- **P32e/verify**：independent P32e `b86b0f0f`（R27 通过；无新 IR；A10 更正对照）；verify `ac7b6276`（20 探针×R26/R27=40/40；Rust 20=9 拒+11 允；R26 25 探针/B8 171/B7 175 0 diff；R-12 11/11；crates `check.rs` +6/-7 + `borrow` +77）；R27 已收口。
- **X3/X4 区分（D231 更正）**：**Vec X3/X4**（`v[0].r.bump(v[0].r.b+1)` / `add_mut(&mut *v[0].s)`）R25–R27 拒、Rust E0502/E0499 拒（**一致；非 FP**）；**array X3/X4** 才保守 FP（Rust 数组允）；**Z3/Z4** 保守 FP；array X3/X4 + Z3/Z4 留 **R28+**；IR-79 不重开；P32e 已加 Lead clarification；v49 不变。
- **v49 不变**：79/CLOSED 63/OPEN 7（P0 3；P2 4）；closed 64；P0 41/38 闭；不预判 v50。

### 34.2 R28 收口 / P32f / Z3/Z4 FP 收口 / R29 WIP（D232）

- **R28 收口**：`298aac98`/回填 `ba536795`；门 **941.6s/1860/0/6/146+QEMU 8/8**；CI **`51947287062` success**；borrow 127→**128**；测试 1860；R-12 11/11；**B8 28/40=70%**；R28=元素接收者 + 纯标量/字面量实参（Z3/Z4 保守 FP 收口）；VZ1–VZ7/AZ1–AZ3 R27 拒→R28 允（10 gate 探针）；X1/X2/X5/X6/X7 保持拒；Vec X3/X4 非 FP（D231；Rust 拒一致）；**array X3/X4 保守 FP（Rust 允）→R29+**；零实参/结构体保持；**R28 无新 IR**；R29 WIP；R30–R31 待；B7 归档 29/40。
- **P32f `8a39e30a`**：B8 R28 复核通过（元素接收者纯标量/字面量实参 Z3/Z4 FP 收口；无新 IR；D231 X3/X4 区分）；array X3/X4→R29+；v49 不变；R29–R31 待；**R28 verify 完成 `32a30c62`（27 探针×R27/R28=54/54；Rust 27=14 拒+13 允；R-12 11/11；borrow 128/128；B8 171/B7 175 0 diff）**；B8 R1–R27 gate 探针仅 R25/R26 Z3/Z4 4 项 1→0；B8 R1–R27 探针 0 diff；B7 0 diff。
- **R29 WIP（不写结果）**：R29 构建中/未收口；R30–R31 待；**不写 R29 结果/array X3/X4 已修**；P32 终稿待 R22–R31。
- **P32 = B8 R22–R31**：R22–R28 已复核（R28 verify 完成 `32a30c62`（54/54；Rust 27=14 拒+13 允；borrow 128/128；B8 171/B7 175 0 diff））；R29 WIP；R30–R31 待；P32 终稿待 R22–R31 齐；**不预判 v50**。
- **v49 不变**：79/OPEN 7（P0 3：IR-01/02/03；P2 4）；closed 64（63+CWL 1）；P0 41/38 闭；IR-78/IR-79 CLOSED_BY_REVIEW；**不预判 v50**。

### 34.3 task-89 / GAP-35 矩阵（保留；GAP-35 仍 OPEN）

- **独立 verify task-89（`d89db2aa`）通过**：repair task-88 `0a999265`+`58256df1`（便携 zip `install.ps1` 先卸后装；10 文件）；新 upgrade smoke **157/0**、旧代码 **F2P 58/99**（预期）、install-smoke **25/0**、install-snapshot **19/0**、手工 fixture **5/5**；旧 blob `13cd563d…` 自 `b1d569b8` 未变；无 core/B8/C+4/C+5/C+3/C+2。
- **GAP-35 仍 OPEN**：仅本机 TEMP fixture；真实 portable/full zip/Setup 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；真实 clean Windows VM 未跑；编辑器未验；停进程/单实例/硬杀断电/磁盘满（仅注入式 mid-copy）/4h/4j OS 级未覆盖；无 manifest 残余不自动清；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留；**不写已支持/已验收/已关闭**。

### 34.4 教程 / 保留 / 不写

- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **保留**：D215–D232、R24–R28 收口、IR-78/IR-79 CLOSED、v47/v48/v49 保留、task-63、D180 语言侧 `1f793719` 已实现；C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）；D185/D186；D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：array X3/X4 已修/R29+ 结果（R29 WIP 未审；R30–R31 待；P32 未收口）；v50；B8 收口/clean；C+5/发布；P0 waiver；B7/B8 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。

## 35. 2026-12-26 D233–D235：B8 归档 29/40（R29 收口；R30–R40 未跑）；P32 归档 R22–R29；用户 21:55 恢复；B9 R1–R40 重启；B9-R1 收口/复核/verify（1/40；P33a `b0933123`/verify `680605c7`；44/44；Rust 22=8 拒+14 允；无新 IR）；B9-R2 WIP；不预判 v50

> **D236 更新**：**B9-R1 复核/verify 通过**（P33a `b0933123`/verify `680605c7`；44/44；Rust 22=8 拒+14 允；S4/S5/S6 修；S7+array X3/X4→B9-R2+；无新 IR；B8-R29/R28/R27 探针、B8 171、B7 175 0 diff）；**B8/P32 归档收尾完成**（task-90 `91d2d834`/task-91 `f1df908c`；R29 verify 完成；P32 最终 R22–R29 已独立 verify；R30–R31 未跑）；B9 1/40；B9-R2 WIP；P33 R2–R10 待；v49 不变；不预判 v50。
>
> 触发：D233 暂停（用户 21:0x）；D234 `43863e5b`（用户 21:1x 重启 40 轮）；D235 `0ee09e58`（用户 21:55「恢复」）；D236 `b328824e`/`66833c49`；R29 `78d71113`/回填 `00fd1cdf`；B9-R1 `f2b1c0c0`/回填 `ed41b771`；P32g `3fc06e4c`；独立 P32 暂停注记 `0b2e94d0`；`docs/l9.5/mainline-40-rounds-2026-12-26-b9.md`；`b9-r1-*`；`b8-r29-*`；Lead。只改 docs 范围；**不改教程/桌面 HTML（Lead 定稿 v0.3.2）、B9-R2+ WIP、verify-b7、C+4/C+3/C+2**；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。**B9-R2 WIP（不写结果）；B9-R3–R40 待；B8 R30–R40 未跑**：不写 B9 R2+ 结果/v50/array X3/X4 已修；提交前报窗口。

### 35.1 B8 归档 29/40 / R29 收口 / P32 归档（R22–R29；R30–R31 未跑；R29 verify `f1df908c`）

- **B8 归档 29/40=72.5%**：R1–R29 收口；**R30–R40 未跑（不再启）**；B7 归档 29/40；B8 台账 `docs/l9.5/mainline-40-rounds-2026-12-25-b8.md`。
- **R29 收口**：`78d71113`/回填 `00fd1cdf`；门 **928.0s/1861/0/6/146+QEMU 8/8**；CI **`51950369896` success**；borrow 128→**129**；测试 1861；R-12 11/11；R29=重借用局部 `r=&mut *w.r` 后二元/调用/聚合读根（R1/R5/R6/Q7 允；R2/R3/R4/R7 拒；`holder_used_in_ops_or_later` + R22/R8/R12 祖先事实剥离）；array X3/X4 仍 FP→R30+；Vec X3/X4 非 FP（D231）；Z3/Z4 已允（R28）；**R29 无新 IR**。
- **P32 归档（B8 R22–R29；R30–R31 未跑）**：R22–R29 已复核（P32a–P32g；P32g `3fc06e4c` R29 通过；Q7 更正；R29 无新 IR）；**R29 verify 完成（verify `f1df908c`；P32 最终 R22–R29 已独立 verify；task-91 完成）**；R30–R31 未跑（B8 归档）；****P32 终稿/归档完成（independent `91d2d834`/verify `f1df908c`；R22–R29 归档复核通过；task-90/91 完成）**；R30–R31 未跑**；独立 P32 暂停注记 `0b2e94d0`；P32a–P32g 结论保留；IR-78/IR-79 CLOSED_BY_REVIEW；array X3/X4 保守 FP→B9-R2+（不属 IR）。
- **暂停/恢复**：D233 用户 21:0x 暂停 → B8 在 R29 收口后暂停；D234 用户 21:1x「先清除后台准备好的待发送目标轮次。然后重新开40轮…」→ scheduled tasks 0、无运行中作业、旧 B8 goal paused；**B8 归档 29/40**；新批 B9 R1–R40 从第一轮开始；D235 用户 21:55「恢复」→ 新 goal active/armed 自动续跑 B9 R1–R40（max 45）。

### 35.2 B9 R1–R40 重启；B9-R1 收口/复核/verify（1/40；P33a `b0933123`/verify `680605c7`；44/44；Rust 22=8 拒+14 允；无新 IR）；B9-R2 WIP；P33

- **B9 基线/台账**：基线=B8 R29 收口 `00fd1cdf`（v49 79/OPEN 7；IR-78/IR-79 CLOSED_BY_REVIEW；borrow 129；测试 1861；array X3/X4 仍 FP）；台账 `docs/l9.5/mainline-40-rounds-2026-12-26-b9.md`；规则同 B8（GAP-03 主线 + 每轮增量/测试/证据/文档/状态/提交/CI/回填/孤儿清理；不新增 Gate/语法；新 P0 报 Lead）；**B9 40 轮跑完自停并写摘要**；**不预判 v50**。
- **B9-R1 收口（B9 1/40）**：`f2b1c0c0`/回填 `ed41b771`；门 **943.3s/1862/0/6/146+QEMU 8/8**；CI **`51953235872` success**；borrow 129→**130**；测试 1862；R-12 11/11；**B9 1/40**；B9-R1=重借用局部跨根祖先事实（R29 边界 FP 修复）：S4 `r.b+q.b`/S5 `f(r.b,q.b)`/S6 `(r.b,q.b)` 旧拒→允（祖先 w 不再用时剥离其**全部**根事实 p/q）；T1–T5 拒；S1/S2/S3/S8/S9 允；**S7 嵌套重借用 + array X3/X4 仍 FP→B9-R2+**；**B9-R1 无新 IR**；B9-R1 报告 `b9-r1-reborrow-ancestor-other-root-2026-12-26.md`。
- **B9-R2 WIP（不写结果）**：lock `mainline B9-R2 nested reborrow`；嵌套重借用（S7）+ array X3/X4 待 R2+；**未收口/未复核；不写 B9 R2+ 结果**；B9-R3–R40 待。
- **P33 = B9 R1–R10**（independent task-92；verify task-93；docs task-94）；P33 终稿/复核待 B9 R1–R10 收口；**不预判 v50**。
- **v49 不变**：**79 findings；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 64（63+CWL 1）；P0 41/38 闭**；IR-78/IR-79 CLOSED_BY_REVIEW；**不预判 v50**；无 P0 waiver。

### 35.3 task-89 / GAP-35 矩阵（保留；GAP-35 仍 OPEN）

- **独立 verify task-89（`d89db2aa`）通过**：repair task-88 `0a999265`+`58256df1`（便携 zip `install.ps1` 先卸后装；10 文件）；新 upgrade smoke **157/0**、旧代码 **F2P 58/99**（预期）、install-smoke **25/0**、install-snapshot **19/0**、手工 fixture **5/5**；旧 blob `13cd563d…` 自 `b1d569b8` 未变；无 core/B8/C+4/C+5/C+3/C+2。
- **GAP-35 仍 OPEN**：仅本机 TEMP fixture；真实 portable/full zip/Setup 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；真实 clean Windows VM 未跑；编辑器未验；停进程/单实例/硬杀断电/磁盘满（仅注入式 mid-copy）/4h/4j OS 级未覆盖；无 manifest 残余不自动清；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留；**不写已支持/已验收/已关闭**。

### 35.4 教程 / 保留 / 不写

- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **保留**：D215–D235、B7/B8 归档 29/40、R24–R29 收口、IR-78/IR-79 CLOSED、v47/v48/v49 保留、task-63、D180 语言侧 `1f793719` 已实现；C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）；D185/D186；D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：B9 R2+ 结果（B9-R2 WIP 未审；B9-R3–R40 待；P33 未收口）；array X3/X4/S7 已修；v50；B8 R30–R40 结果（未跑）；B9 收口/clean；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。

## 36. 2026-12-26 D237：B9-R2 收口（B9 2/40；P33b）；B9-R3 WIP；P33 进度（R1/R2 已复核；R2 verify 待按实际）；不预判 v50（D237 时点；**D238/IR-80/v50 见 §37**）

> 触发：B9-R2 `7fa90759`/回填 `e958ce17`；P33b `36116c04`；B9 台账 `docs/l9.5/mainline-40-rounds-2026-12-26-b9.md`；`b9-r2-nested-reborrow-field-2026-12-26.md`；`independent-review-p33b-b9-r2-2026-12-26.md`；Lead task-95。只改 docs 范围；**不改教程/桌面 HTML（Lead 定稿 v0.3.2）、B9-R3+ WIP、verify-b7、C+4/C+3/C+2**；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。**B9-R3 收口；B9-R4 WIP（不写结果）；R5–R40 待；P33 未收口**：不写 B9 R3+ 结果/array X3/X4 已修/v50；提交前报窗口。

### 36.1 B9-R2 收口 / P33b / P33 进度（B9 2/40）

- **B9-R2 收口（B9 2/40=5%）**：`7fa90759`/回填 `e958ce17`；门 **827.5s/1863/0/6/146+QEMU 8/8**；CI **`51961728155` success**；borrow 130→**131**；测试 1863；R-12 11/11；B9-R2=嵌套重借用 `r2=&mut *r`（B7-R3 字段续借豁免；B9-R1 边界 FP 修复）：S7/S7b/S7c/S7e/S7f 允；S7d/S7g 拒；B7-R3 容器整体借用保持拒；array X3/X4 仍 FP→B9-R3+；Vec X3/X4 非 FP；`check.rs` B7-R3 `field_reborrow`；**B9-R2 无新 IR**；**S7 已收口**（B9-R1 遗留）；B9-R3 WIP；R4–R40 待。
- **P33b `36116c04`**：independent P33b——B9-R2 复核通过（嵌套重借用字段续借 FP；无新 IR；**S7e/S7f 更正**（R1 已允））；array X3/X4→B9-R3+；B9 2/40；R3 WIP；v49 不变（不预判 v50）。
- **P33 = B9 R1–R10 进度**：**R1 已复核/verify**（P33a `b0933123`/verify `680605c7`；44/44；Rust 22=8 拒+14 允；S4/S5/S6 修；S7+array X3/X4→B9-R2+；无新 IR）；**R2 已复核**（P33b `36116c04`）；**R2 verify 待（按实际；task-93）**；R3–R10 待；P33 终稿待 R1–R10；**不预判 v50**。
- **B9-R3 已收口（`1c54e2e1`；B9 3/40；B9-R4 WIP）**：lock `mainline B9-R3`；array X3/X4 等待 R3+；**未收口/未复核；不写 B9 R3+ 结果**；B9-R4–R40 待。

### 36.2 v49 / task-89 / 教程 / 不写（保留）

- **v49 不变**：**79 findings；CLOSED_BY_REVIEW 63；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 64（63+CWL 1）；P0 41/38 闭**；IR-78/IR-79 CLOSED_BY_REVIEW；**不预判 v50**；无 P0 waiver。
- **B8/P32 归档**：B8 29/40（R1–R29；R30–R40 未跑）；P32 归档完成（R22–R29；R29 verify `f1df908c`；task-90 `91d2d834`/task-91 `f1df908c` 完成）。
- **task-89/GAP-35**：verify 通过（`d89db2aa`；157/0、25/0、19/0；旧 F2P 58/99；manual 5/5）；**GAP-35 仍 OPEN**（真实 portable zip 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；编辑器未验；停进程/单实例/硬杀/磁盘满/4h/4j 未覆盖；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留）；**不写已支持/已验收/已关闭**。
- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **保留**：D215–D237、B7/B8 归档 29/40、R24–R29 收口、IR-78/IR-79 CLOSED、v47/v48/v49 保留、task-63、D180 语言侧 `1f793719` 已实现、C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）、D185/D186、D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：B9 R3+ 结果（B9-R3 WIP 未审；R4–R40 待；P33 未收口）；array X3/X4 已修；v50；B8 R30–R40 结果（未跑）；B9 收口/clean；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。

## 37. 2026-12-26 D238：IR-80 [P0] OPEN / v50 80/OPEN 8；B9-R3 WIP（发现 IR-80）；array X3/X4→B9-R4+；P33；不预判 v51（D238 时点；**D239/IR-80 收口/v51 见 §38**）

> 触发：D238 `c68500cb`；B9-R3 `b127669d`；`ir-80-*`；B9 台账 `docs/l9.5/mainline-40-rounds-2026-12-26-b9.md`；Lead task-95。只改 docs 范围；**不改教程/桌面 HTML（Lead 定稿 v0.3.2）、B9-R3+ WIP、verify-b7、C+4/C+3/C+2**；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。**B9-R4 WIP（不写 R4+ 结果）；R5–R40 待；P33 未收口**：不写 IR-80 已修/已关闭/v51；提交前报窗口。

### 37.1 IR-80 [P0] OPEN / v50（D238）

- **IR-80 [P0] OPEN（未关闭；不预判 v51）**：B9-R3 发现**循环回边字段引用读+根 FN**；M4/N4/N8/P1/P2/P3/P4 在 B9-R2 允（FN）→R3 改拒；Rust E0503；根因：循环回边（loop back-edge）字段引用读/根关系；R3 以 `loop_uses_any` 可达表**保守收口**；**R4+ 根解析**；**OPEN/P0；未修复/未关闭**；IR-78/IR-79 保持 CLOSED_BY_REVIEW；B9-R3 无其它新 P0（按实际）；记录 `docs/l9.5/ir-80-*`（IR 报告/B9-R3 报告）。
- **v50**：**80 findings / CLOSED_BY_REVIEW 63 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 8（P0 4：IR-01/02/03/80；P2 4：IR-28/29/35/38；P1 0）；closed 64（63+CWL 1）；P0 42/38 闭**；IR-48..62 CLOSED；IR-63..79 CLOSED_BY_REVIEW；**IR-80 OPEN**；**不预判 v51**；B7 归档 29/40；B8 归档 29/40；B9 2/40（B9-R3 收口后按实际 3/40）；P33=B9 R1–R10。
- **B9-R3 已收口（`1c54e2e1`；B9 3/40；B9-R4 WIP）**：`b127669d`；B9-R3=循环回边字段引用读+根 FN（发现 IR-80；`loop_uses_any` 保守收口）；**门运行中；未收口/未复核**；B9 3/40（B9-R3 收口 `1c54e2e1`；门 862.9s/1864；CI `51964280244` success；borrow 132）；R4–R40 待；**不写 B9 R3+ 结果/门/CI/回填/borrow/测试**；array X3/X4 FP→B9-R4+；Vec X3/X4 非 FP；S7 已收口（R2）。
- **P33 = B9 R1–R10**：R1 复核/verify（P33a `b0933123`/verify `680605c7`；44/44）；R2 复核（P33b `36116c04`）；**R3 复核/verify 进行中（按实际）**；R4–R10 待；P33 终稿待 R1–R10；**不预判 v51**。
- **B9-R2 收口（保留）**：`7fa90759`/回填 `e958ce17`；门 827.5s/1863；CI `51961728155` success；borrow 131；S7/S7b/S7c R1 拒→R2 允；S7e/S7f R1 已允（报告更正）；S7d/S7g 拒；B7-R3 容器整体借用保持拒；S7 已收口；R2 无新 IR。

### 37.2 B8/P32 归档 / task-89 / 教程 / 不写（保留）

- **B8 归档 29/40**：R1–R29 收口；R30–R40 未跑；R29 verify `f1df908c`；P32 归档完成（R22–R29；task-90 `91d2d834`/task-91 `f1df908c` 完成）。
- **task-89/GAP-35**：verify 通过（`d89db2aa`；157/0、25/0、19/0；旧 F2P 58/99；manual 5/5）；**GAP-35 仍 OPEN**（真实 portable zip 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；编辑器未验；停进程/单实例/硬杀/磁盘满/4h/4j 未覆盖；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留）；**不写已支持/已验收/已关闭**。
- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **保留**：D215–D238、B7/B8 归档 29/40、R24–R29 收口、IR-78/IR-79 CLOSED、IR-80 OPEN、v47/v48/v49 保留、task-63、D180 语言侧 `1f793719` 已实现、C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）、D185/D186、D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：IR-80 已修/已关闭/已复核；B9 R3+ 结果（B9-R3 WIP 未审；R4–R40 待；P33 未收口）；array X3/X4 已修；v51；B8 R30–R40 结果（未跑）；B9 收口/clean；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。

## 38. 2026-12-26 D239：IR-80 → CLOSED_BY_REVIEW；v51 80/OPEN 7（closed 65；P0 42/39）；B9-R3 收口（B9 3/40）；array X3/X4→B9-R5+；B9-R4 WIP；P33 R1–R3 复核/verify；不预判 v52（D239 时点；**D240/R4 收口见 §39**）

> 触发：D239 `02071689`；`d49d821b`/`6a9bebe5`；verify `6c31c0c9`；independent P33c `b1ff8601`；B9-R3 `b127669d`/回填 `1c54e2e1`；B9-R4 `22bf0702`；`ir-80-r3-loop-backedge-ref-root-fn-2026-12-26.md`；`independent-review-p33c-b9-r3-ir80-2026-12-26.md`；`b9-r4-ref-field-assign-mut-2026-12-26.md`；Lead task-95。只改 docs 范围；**不改教程/桌面 HTML（Lead 定稿 v0.3.2）、B9-R4+ WIP、verify-b7、C+4/C+3/C+2**；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。**B9-R4 WIP（不写结果）；R5–R40 待；P33 未收口**：不写 IR-80 已修/已关闭（已收口）之外的 R4+ 结果/v52；提交前报窗口。

### 38.1 IR-80 → CLOSED_BY_REVIEW / v51（D239）

- **IR-80 → CLOSED_BY_REVIEW [P0]（D239）**：B9-R3 `b127669d`/回填 `1c54e2e1` 保守收口；verify `6c31c0c9`；independent P33c `b1ff8601` 复核通过；M4/N4/N8/P1/P2/P3/P4 B9-R2 允→R3 拒（Rust E0503）；`loop_uses_any` 可达表保守收口；N2/N7/M3/N9/P5/M1 保持允；N3/N5/N6 保持拒；**array X3/X4 仍 FP→B9-R5+**；Vec X3/X4 非 FP；**R3 无其它新 P0**；**R4+ 根解析/后续**；IR-78/IR-79 保持 CLOSED_BY_REVIEW。
- **v51**：**80 findings；CLOSED_BY_REVIEW 64；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 65（64+CWL 1）；P0 42/39 闭**（计数更正 `6a9bebe5`：closed_total 65；`d49d821b` 补记）；**不预判 v52**；无 P0 waiver；IR-48..62 CLOSED；IR-63..80 CLOSED_BY_REVIEW。
- **B9-R3 收口（B9 3/40=7.5%）**：`b127669d`/回填 `1c54e2e1`；门 **862.9s/1864/0/6/146+QEMU 8/8**；CI **`51964280244` success**；borrow 131→**132**；测试 1864；R-12 11/11；B9-R3=循环回边字段引用读+根 FN；B9-R3 无其它新 P0；B9-R4 WIP；R5–R40 待；B7 归档 29/40。
- **B9-R4 WIP（不写结果）**：`22bf0702`；经 `&mut` 引用字段赋值（`w.r.a = 9`/`+=`）不再要求 `let mut w`（FP 修复；R21 S4 报告更正；`l-hir check.rs` `behind_shared` + Field/Index mutability）；**门/CI 待回填；未收口/未复核**；**不写 R4 结果/borrow/测试/门/CI**；B9 3/40；R5–R40 待；array X3/X4 仍 FP→B9-R5+。

### 38.2 P33 / B8-P32 / task-89 / 教程 / 不写（保留）

- **P33 = B9 R1–R10**：**R1 复核/verify**（P33a `b0933123`/verify `680605c7`；44/44；Rust 22=8 拒+14 允）；**R2 复核/verify**（P33b `36116c04`；verify `6c31c0c9`：16 探针×B9R1/R2=32/32；S7/S7b/S7c R1 拒→R2 允；S7e/S7f R1 已允（报告更正）；S7d/S7g 拒；Rust 16=5 拒+11 允）；**R3 复核/verify**（P33c `b1ff8601`；verify `6c31c0c9`：19 探针×B9R2/R3=38/38；IR-80 M4/N4/N8/P1/P2/P3/P4 R2 允→R3 拒；Rust 19=12 拒+7 允；R2/R1 探针、B8 171、B7 175 0 diff）；**R4–R10 待**；P33 终稿待 R1–R10；**不预判 v52**。
- **B8/P32 归档**：B8 归档 29/40（R1–R29；R30–R40 未跑）；P32 归档完成（R22–R29；R29 verify `f1df908c`；task-90 `91d2d834`/task-91 `f1df908c` 完成）。
- **task-89/GAP-35**：verify 通过（`d89db2aa`；157/0、25/0、19/0；旧 F2P 58/99；manual 5/5）；**GAP-35 仍 OPEN**（真实 portable zip 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；编辑器未验；停进程/单实例/硬杀/磁盘满/4h/4j 未覆盖；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留）；**不写已支持/已验收/已关闭**。
- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **保留**：D215–D239、B7/B8 归档 29/40、R24–R29 收口、IR-78/IR-79/IR-80 CLOSED、v47/v48/v49/v50 保留、task-63、D180 语言侧 `1f793719` 已实现、C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）、D185/D186、D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：B9 R4+ 结果（B9-R4 WIP 未审；R5–R40 待；P33 未收口）；array X3/X4 已修；v52；B8 R30–R40 结果（未跑）；B9 收口/clean；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。

## 39. 2026-12-26 D240–D241：B9-R4 收口（B9 4/40；R21 S4 更正）；P33d/verify（38/38；B3/B6 更正；诚实边界）；array X3/X4→B9-R5+；B9-R5 WIP；v51 保持；不预判 v52（D240–D241 时点；**D242/IR-81/v52 见 §40**）

> 触发：D240；B9-R4 `22bf0702`/回填 `14d14947`；B9 台账 `docs/l9.5/mainline-40-rounds-2026-12-26-b9.md`；`b9-r4-ref-field-assign-mut-2026-12-26.md`；Lead task-96。只改 docs 范围；**不改教程/桌面 HTML（Lead 定稿 v0.3.2）、B9-R5+ WIP、verify-b7、C+4/C+3/C+2**；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。**B9-R5 WIP（不写结果）；R6–R40 待；P33 未收口**：不写 B9 R5+ 结果/v52；提交前报窗口。

### 39.1 B9-R4 收口（B9 4/40）/ B9-R5 WIP / P33 / v51

- **B9-R4 收口（B9 4/40=10%）**：`22bf0702`/回填 `14d14947`；门 **825.4s/1865/0/6/146+QEMU 8/8**；CI **`51967012510` success**；borrow 132→**133**；测试 1865；R-12 11/11；B9-R4=经 `&mut` 引用字段赋值 `w.r.a=9`/`+=` 不再要求 `let mut w`（FP 修复；**R21 S4 报告更正**；`l-hir check.rs` `behind_shared`+Field/Index mutability）：A1–A6/B3/B5/B6/B8/B10 允；B1/B2/C2 拒；**R4 无其它新 P0；无新 IR**；**array X3/X4 仍 FP→B9-R5+**；Vec X3/X4 非 FP；B9-R5 WIP；R6–R40 待；B7 归档 29/40。
- **B9-R5 WIP（不写结果）**：R5 构建中；**未收口/未复核；不写 R5 结果/门/CI/回填/borrow/测试**；B9 4/40；R6–R40 待；array X3/X4 仍 FP→B9-R5+。
- **P33 = B9 R1–R10**：R1 复核/verify（P33a `b0933123`/verify `680605c7`；44/44；Rust 22=8 拒+14 允）；R2 复核/verify（P33b `36116c04`；verify `6c31c0c9`：32/32；Rust 16=5 拒+11 允）；R3 复核/verify（P33c `b1ff8601`；verify `6c31c0c9`：38/38；Rust 19=12 拒+7 允）；**R4 复核/verify（P33d `f2c34043`；verify `67f53b0e`：38/38；**P33d 诚实边界：独立全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明）；0 diff 由 verify `67f53b0e` 覆盖**；**A1–A4/B5/B8 R3 拒→R4 允（6 FP 修；R21 S4 更正）**；B3/B6 R3 已允（R4 报告行过宽；verify 观察）；B10/A5/S7 允；B1/B2/C2/E1 拒（E-ASSIGN-IMMUTABLE；Rust E0594/E0384）；array X3/X4→R5+；Vec X3/X4 非 FP；M4 拒（IR-80）；Rust 19=6 拒+13 允；R3/R2/R1 探针、B8 171、B7 175 0 diff；B9-R4 无新 IR）**；R5–R10 待；P33 终稿待 R1–R10；**不预判 v52**。
- **v51 保持**：**80 findings / CLOSED_BY_REVIEW 64 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 65（64+CWL 1）；P0 42/39 闭**；IR-78/IR-79/IR-80 CLOSED_BY_REVIEW；**不预判 v52**；无 P0 waiver。
- **B9-R3 收口（保留）**：`b127669d`/回填 `1c54e2e1`；门 862.9s/1864；CI `51964280244` success；borrow 132；IR-80 → CLOSED_BY_REVIEW；array X3/X4→B9-R5+；Vec X3/X4 非 FP。

### 39.2 B8/P32 归档 / task-89 / 教程 / 不写（保留）

- **B8 归档 29/40**：R1–R29 收口；R30–R40 未跑；R29 verify `f1df908c`；P32 归档完成（R22–R29；task-90 `91d2d834`/task-91 `f1df908c` 完成）。
- **task-89/GAP-35**：verify 通过（`d89db2aa`；157/0、25/0、19/0；旧 F2P 58/99；manual 5/5）；**GAP-35 仍 OPEN**（真实 portable zip 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；编辑器未验；停进程/单实例/硬杀/磁盘满/4h/4j 未覆盖；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留）；**不写已支持/已验收/已关闭**。
- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **保留**：D215–D240、B7/B8 归档 29/40、R24–R29 收口、IR-78/IR-79/IR-80 CLOSED、v47/v48/v49/v50 保留、task-63、D180 语言侧 `1f793719` 已实现、C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）、D185/D186、D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：B9 R5+ 结果（B9-R5 WIP 未审；R6–R40 待；P33 未收口）；array X3/X4 已修；v52；B8 R30–R40 结果（未跑）；B9 收口/clean；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。

## 40. 2026-12-26/27 D242：IR-81 [P0] OPEN / v52 81/OPEN 8；B9-R5 WIP（发现 IR-81）；array X3/X4→B9-R6+；P33；不预判 v53（D242 时点；**D243/IR-81 收口/v53 见 §41**）

> 触发：D242 `d76822aa`；B9-R5 `8275f102`；`ir-81-r5-shared-ref-mut-fn-2026-12-26.md`；B9 台账 `docs/l9.5/mainline-40-rounds-2026-12-26-b9.md`；Lead task-96 更新。只改 docs 范围；**不改教程/桌面 HTML（Lead 定稿 v0.3.2）、B9-R5+ WIP、verify-b7、C+4/C+3/C+2**；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。**B9-R5 WIP（门运行中；不写 R5+ 结果；若收口写 5/40 按实际）；R6–R40 待；P33 未收口**：不写 IR-81 已修/已关闭/v53；提交前报窗口。

### 40.1 IR-81 [P0] OPEN / v52（D242）

- **IR-81 [P0] OPEN（未关闭；不预判 v53）**：B9-R5 发现**经共享引用调 `&mut self`/写 `&mut` 字段 FN**；D1/E1/E3b/F1/F6/E2/E3 在 B9-R4 允（FN）→R5 改拒；Rust E0596/E0594；`behind_shared_ref`/`vec_index_immutable` 保守收口；**R6+ 根解析**；**OPEN/P0；未修复/未关闭**；IR-78/IR-79/IR-80 保持 CLOSED_BY_REVIEW；R5 无其它新 P0（按实际）；记录 `docs/l9.5/ir-81-*`。
- **v52**：**81 findings / CLOSED_BY_REVIEW 64 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 8（P0 4：IR-01/02/03/81；P2 4：IR-28/29/35/38；P1 0）；closed 65（64+CWL 1）；P0 43/39 闭**；IR-48..62 CLOSED；IR-63..80 CLOSED_BY_REVIEW；**IR-81 OPEN**；**不预判 v53**；B7 归档 29/40；B8 归档 29/40；B9 4/40（R5 收口后 5/40 按实际）；P33=B9 R1–R10。
- **B9-R5 WIP（不写结果）**：`8275f102`；B9-R5=经共享引用调 `&mut self`/写 `&mut` 字段 FN（发现 IR-81；`behind_shared_ref`/`vec_index_immutable` 保守收口）；**门运行中；未收口/未复核**；B9 4/40（收口后 5/40 按实际）；R6–R40 待；**不写 R5 结果/门/CI/回填/borrow/测试**；**array X3/X4 仍 FP→B9-R6+**；Vec X3/X4 非 FP；S7 已收口（R2）。
- **P33 = B9 R1–R10**：R1 复核/verify（P33a `b0933123`/verify `680605c7`；44/44）；R2 复核/verify（P33b `36116c04`；verify `6c31c0c9`：32/32）；R3 复核/verify（P33c `b1ff8601`；verify `6c31c0c9`：38/38）；R4 复核/verify（P33d `f2c34043`/verify `67f53b0e`：38/38；**诚实边界：独立全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明）；0 diff 由 verify 覆盖**）；**R5 待（P33e/verify R5 到齐后写；按实际）**；R6–R10 待；P33 终稿待 R1–R10；**不预判 v53**。
- **B9-R4 收口（保留）**：`22bf0702`/回填 `14d14947`；门 825.4s/1865；CI `51967012510` success；borrow 133；R21 S4 更正；无新 IR；R4 无其它新 P0。

### 40.2 B8/P32 归档 / task-89 / 教程 / 不写（保留）

- **B8 归档 29/40**：R1–R29 收口；R30–R40 未跑；R29 verify `f1df908c`；P32 归档完成（R22–R29；task-90 `91d2d834`/task-91 `f1df908c` 完成）。
- **task-89/GAP-35**：verify 通过（`d89db2aa`；157/0、25/0、19/0；旧 F2P 58/99；manual 5/5）；**GAP-35 仍 OPEN**（真实 portable zip 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；编辑器未验；停进程/单实例/硬杀/磁盘满/4h/4j 未覆盖；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留）；**不写已支持/已验收/已关闭**。
- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **保留**：D215–D242、B7/B8 归档 29/40、R24–R29 收口、IR-78/IR-79/IR-80 CLOSED、IR-81 OPEN、v47/v48/v49/v50/v51 保留、task-63、D180 语言侧 `1f793719` 已实现、C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）、D185/D186、D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：IR-81 已修/已关闭/已复核；B9 R5+ 结果（B9-R5 WIP 未审；R6–R40 待；P33 未收口）；array X3/X4 已修；v53；B8 R30–R40 结果（未跑）；B9 收口/clean；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。

## 41. 2026-12-27 D243：IR-81 → CLOSED_BY_REVIEW；v53 81/OPEN 7（closed 66；P0 43/40）；B9-R5 收口（B9 5/40）；array X3/X4→B9-R6+；B9-R6 WIP；P33 R1–R5 复核/verify；不预判 v54（D243 时点；**D244/IR-82/v54 见 §42**）

> 触发：D243 `9e0658da`；`c3daa658`/`fda22f9c`；verify `33b3cd11`；independent P33e `a9aada7b`；B9-R5 `8275f102`/回填 `33bed442`；`ir-81-*`；B9 台账 `mainline-40-rounds-2026-12-26-b9.md`；Lead task-96 更新。只改 docs 范围；**不改教程/桌面 HTML（Lead 定稿 v0.3.2）、B9-R6+ WIP、verify-b7、C+4/C+3/C+2**；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。**B9-R6 WIP（不写结果）；R7–R40 待；P33 未收口**：不写 B9 R6+ 结果/v54；提交前报窗口。

### 41.1 IR-81 → CLOSED_BY_REVIEW / v53（D243）

- **IR-81 → CLOSED_BY_REVIEW [P0]（D243）**：B9-R5 `8275f102`/回填 `33bed442` 保守收口；verify `33b3cd11`；independent P33e `a9aada7b` 复核通过；**D1/E1/E3b/F6/F1/E2/E3 旧允→拒**；D2/D3/D4/E4/E5/E6/E7/E8/F3/F4/F5 保持允；B1/B2/C2/E11 保持拒；Rust E0596/E0594；`behind_shared_ref`/`vec_index_immutable` 保守收口；**array X3/X4 仍 FP→B9-R6+**；Vec X3/X4 非 FP；R5 无其它新 P0（按实际）；IR-78/IR-79/IR-80 保持 CLOSED_BY_REVIEW；**R6+ 根解析**。
- **v53**：**81 findings；CLOSED_BY_REVIEW 65；CWL 1；FIXED 4；PARTIAL 4；OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 66（65+CWL 1）；P0 43/40 闭**；IR-48..62 CLOSED；IR-63..81 CLOSED_BY_REVIEW；**不预判 v54**；无 P0 waiver。
- **B9-R5 收口（B9 5/40=12.5%）**：`8275f102`/回填 `33bed442`；门 **791.0s/1866/0/6/146+QEMU 8/8**；CI **`51969817624` success**；borrow 133→**134**；测试 1866；R-12 11/11；B9-R5=经共享引用调 `&mut self`/写 `&mut` 字段 FN；B9-R6 WIP；R7–R40 待；B7 归档 29/40。
- **B9-R6 WIP（不写结果）**：R6 构建中；**未收口/未复核；不写 R6 结果/门/CI/回填/borrow/测试**；B9 5/40；R7–R40 待；array X3/X4 仍 FP→B9-R6+。

### 41.2 P33 / B8-P32 / task-89 / 教程 / 不写（保留）

- **P33 = B9 R1–R10**：R1 复核/verify（P33a `b0933123`/verify `680605c7`；44/44；Rust 22=8 拒+14 允）；R2 复核/verify（P33b `36116c04`；verify `6c31c0c9`：32/32；Rust 16=5 拒+11 允）；R3 复核/verify（P33c `b1ff8601`；verify `6c31c0c9`：38/38；Rust 19=12 拒+7 允）；R4 复核/verify（P33d `f2c34043`/verify `67f53b0e`：38/38；Rust 19=6 拒+13 允；B3/B6 R3 已允（R4 报告行过宽；已更正））；**R5 复核/verify**（P33e `a9aada7b`；verify `33b3cd11`；IR-81 D1/E1/E3b/F6/F1/E2/E3 改拒；Rust E0596/E0594；**P33e 诚实边界：independent 全量 B8/B9 探针重扫未完成（不作 0 diff 声明）；0 diff 由 verify `33b3cd11` 覆盖**）；**R6–R10 待**；P33 终稿待 R1–R10；**不预判 v54**。
- **B8/P32 归档**：B8 归档 29/40（R1–R29；R30–R40 未跑）；P32 归档完成（R22–R29；R29 verify `f1df908c`；task-90 `91d2d834`/task-91 `f1df908c` 完成）。
- **task-89/GAP-35**：verify 通过（`d89db2aa`；157/0、25/0、19/0；旧 F2P 58/99；manual 5/5）；**GAP-35 仍 OPEN**（真实 portable zip 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；编辑器未验；停进程/单实例/硬杀/磁盘满/4h/4j 未覆盖；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留）；**不写已支持/已验收/已关闭**。
- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **保留**：D215–D243、B7/B8 归档 29/40、R24–R29 收口、IR-78/IR-79/IR-80/IR-81 CLOSED、v47/v48/v49/v50/v51/v52 保留、task-63、D180 语言侧 `1f793719` 已实现、C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）、D185/D186、D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：B9 R6+ 结果（B9-R6 WIP 未审；R7–R40 待；P33 未收口）；array X3/X4 已修；v54；B8 R30–R40 结果（未跑）；B9 收口/clean；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。

## 42. 2026-12-27 D244–D246：IR-82 → CLOSED_BY_REVIEW；v55 82/OPEN 7（closed 67；P0 44/41）；B9-R6 收口（B9 6/40；verify 48/48；B7 66 诊断变化）；B9-R7 WIP；array X3/X4→B9-R7+；P33 R1–R6；不预判 v56（D244–D246 时点；**D248/R7 收口/array X3/X4 收口见 §43**）

> 触发：D244 `a8913b7c`；B9-R6 `0ca19b69`；B9 台账 `docs/l9.5/mainline-40-rounds-2026-12-26-b9.md`；Lead task-96 更新。只改 docs 范围；**不改教程/桌面 HTML（Lead 定稿 v0.3.2）、B9-R6+ WIP、verify-b7、C+4/C+3/C+2**；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。**B9-R6 WIP（门运行中；不写 R6+ 结果；若收口写 6/40 按实际）；R7–R40 待；P33 未收口**：不写 IR-82 已修/已关闭/v55；提交前报窗口。

### 42.1 IR-82 [P0] → CLOSED_BY_REVIEW / v55（D244 OPEN→D246 CLOSED；D245 仍 OPEN）

- **IR-82 → CLOSED_BY_REVIEW [P0]（D246；D244 登记 OPEN）**：B9-R6 `0ca19b69`/回填 `25e428a3` 保守收口；verify `bdf438a5`；independent P33f `9376e426` 复核通过；**H1/H2/H3/H5/H11/I6 改拒**；I2 R5 已拒更正确认（非 R6 修）；`deref_behind_shared` 保守收口；**array X3/X4 仍 FP→B9-R7+**；Vec X3/X4 非 FP；**B7 66 一个 reject→reject 诊断变化（E-BORROW-CONFLICT→E-ASSIGN-IMMUTABLE；分类不变）**；**R7+ 根解析**；IR-78/IR-79/IR-80/IR-81 保持 CLOSED_BY_REVIEW；R6 无其它新 P0。
- **v55**：**82 findings / CLOSED_BY_REVIEW 66 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67（66+CWL 1）；P0 44/41 闭**；IR-48..62 CLOSED；IR-63..82 CLOSED_BY_REVIEW；**不预判 v56**；B7 归档 29/40；B8 归档 29/40；B9 6/40（B9-R6 收口；B9-R7 WIP）；P33=B9 R1–R10。
- **B9-R6 收口（B9 6/40=15%；D245）**：`0ca19b69`/回填 `25e428a3`；门 **810.9s/1867/0/6/146+QEMU 8/8**；CI **`51972248274` success**；borrow 134→**135**；测试 1867；R-12 11/11；B9-R6=经共享引用字段显式 `&mut *s.r`/`*s.r = …` FN；**verify `bdf438a5` 48/48**；I2 更正确认（R5 已拒；非 R6 修）；**B7 66 一个 reject→reject 诊断变化（IR68_S2c：E-BORROW-CONFLICT→E-ASSIGN-IMMUTABLE；分类不变）**；R6 无其它新 P0；**IR-82 仍 OPEN（P33f 待；R7+ 根解析）**；**B9-R7 WIP（不写结果）；R8–R40 待**；**array X3/X4 仍 FP→B9-R7+**；Vec X3/X4 非 FP；S7 已收口（R2）。
- **P33 = B9 R1–R10**：R1 复核/verify（P33a `b0933123`/verify `680605c7`；44/44）；R2 复核/verify（P33b `36116c04`；verify `6c31c0c9`：32/32）；R3 复核/verify（P33c `b1ff8601`；verify `6c31c0c9`：38/38）；R4 复核/verify（P33d `f2c34043`/verify `67f53b0e`：38/38；B3/B6 R3 已允（R4 报告行过宽；已更正））；R5 复核/verify（P33e `a9aada7b`/verify `33b3cd11`；**诚实边界：independent 全量 B8/B9 探针重扫未完成（不作 0 diff 声明）；0 diff 由 verify 覆盖**）；**R6 verify 完成（`bdf438a5`；48/48）+ P33f `9376e426`（B9-R6 复核通过；IR-82 候选确认）；R7–R10 待**；P33 终稿待 R1–R10；**不预判 v56**。
- **B9-R5 收口（保留）**：`8275f102`/回填 `33bed442`；门 791.0s/1866；CI `51969817624` success；borrow 134；IR-81 → CLOSED_BY_REVIEW；array X3/X4→B9-R6+；Vec X3/X4 非 FP。

### 42.2 B8/P32 归档 / task-89 / 教程 / 不写（保留）

- **B8 归档 29/40**：R1–R29 收口；R30–R40 未跑；R29 verify `f1df908c`；P32 归档完成（R22–R29；task-90 `91d2d834`/task-91 `f1df908c` 完成）。
- **task-89/GAP-35**：verify 通过（`d89db2aa`；157/0、25/0、19/0；旧 F2P 58/99；manual 5/5）；**GAP-35 仍 OPEN**（真实 portable zip 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；编辑器未验；停进程/单实例/硬杀/磁盘满/4h/4j 未覆盖；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留）；**不写已支持/已验收/已关闭**。
- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **保留**：D215–D246、B7/B8 归档 29/40、R24–R29 收口、IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED、v47/v48/v49/v50/v51/v52/v53/v54 保留、task-63、D180 语言侧 `1f793719` 已实现、C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）、D185/D186、D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：B9 R7+ 结果（B9-R7 WIP 未审；R8–R40 待；P33 未收口）；array X3/X4 已修；v56；B8 R30–R40 结果（未跑）；B9 收口/clean；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。

## 43. 2026-12-27 D247–D252：B9-R7 收口（7/40；array X3/X4）；B9-R8 收口（8/40；RB4 动态下标）；B9-R9 收口（9/40；字段读下标无关根；D13 更正非 FP；P-261）；B9-R10 收口（10/40；无关根实参 G1/G4/G5/G8b/G9b/G10/G11；NLL 死亡根→R11+）；P33 终稿 verify 10/10（P33j 待）；B9-R11 WIP；v55 保持；不预判 v56

> 触发：D247 `be055086`；D248 `e72069c0`；B9-R7 `91b62647`/回填 `4f240ea0`；verify `44316d4b`；P33g `7b114354`；`b9-r7-array-elem-same-element-args-2026-12-27.md`；B9 台账 `mainline-40-rounds-2026-12-26-b9.md`；Lead task-97。只改 docs 范围；**不改教程/桌面 HTML（Lead 定稿 v0.3.2）、B9-R8+ WIP、verify-b7、C+4/C+3/C+2**；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。**B9-R8 WIP（不写结果）；R9–R40 待；P33 未收口**：不写 B9 R8+ 结果/v56；提交前报窗口。

### 43.1 B9-R7 收口（7/40）/ array X3/X4；B9-R8 收口（8/40）/ RB4 动态下标；B9-R9 收口（9/40）/ 字段读下标无关根 / D13 更正；B9-R10 收口（10/40）/ 无关根实参 / NLL 死亡根；P33 终稿 verify 10/10；B9-R11 WIP

- **B9-R7 收口（B9 7/40=17.5%）**：`91b62647`/回填 `4f240ea0`；门 **786.4s/1868/0/6/146+QEMU 8/8**；CI **`51975097287` success**；borrow 135→**136**；测试 1868；R-12 11/11；B9-R7=**array X3/X4 FP 收口：数组元素接收者同元素/同字段实参允许**：X3/X4/AR4/AR5/AR9/AR10/AR16 允；AR3/AR15/RB1/RB2/X1/X2/X5/X6/X7/Vec X3/X4 拒；空/动态下标 **RB4 仍 FP→B9-R8+**；`l-mir lower.rs`；**R7 无新 IR**；B9-R8 WIP；R9–R40 待；B7 归档 29/40。
- **verify / P33g**：verify `44316d4b`（B9-R7 `91b62647`/回填 `4f240ea0`；门 786.4s/1868；CI `51975097287` success 4/4；borrow 136/136 复跑 30.12s；R-12 11/11；crates `l-mir/src/lower.rs` +158/-2 + borrow +105/-8；B9-R6 基线；20 探针×B9R6/R7=**40/40**；**array X3/X4 FP 收口：X3/X4/AR4/AR5/AR9/AR10/AR16 R6 拒→R7 允（Rust 允）**；AR3/AR15（同字段 &mut，Rust E0499）、X1/X5 保持拒；**RB4 动态下标（fn 参数）仍拒 FP→R8+**；Vec X3/X4 非 FP 拒；H1（IR-82）/E2（IR-81）/M4（IR-80）拒；H6/D2/A1 允；Rust 20=9 拒+11 允；**R6/R5/R4/R3/R2/R1 探针各 2 diff（均 array X3/X4 拒→允；预期 FP 修复；共 12）**；B8 171、B7 old55/54/66 全 0 diff；**B7 66 R7 0 diff**；RB4 首版本地常量被折叠→改 fn 参数复现；R7 无新 IR；**array X3/X4 FP→B9-R7+ 已收口；R8+ 余 RB4 FP**；B9 7/40）；independent P33g `7b114354`（B9-R7 复核通过；array X3/X4 FP 收口；无新 IR；RB4 动态下标→B9-R8+；Vec X3/X4 仍拒；B9 7/40；R8 WIP；v55）；**P33g 诚实边界：独立全量重扫未完成（不作 0 diff 声明）；0 diff 由 verify `44316d4b` 覆盖**。
- **B9-R8 收口（B9 8/40=20%；D249）**：`7910c7d4`/回填 `e14aa219`；门 **773.0s/1869/0/6/146+QEMU 8/8**；CI **`51977521469` success**；borrow 136→**137**；测试 1869；R-12 11/11；B9-R8=**动态下标数组元素实参允许：RB4 等 FP 收口**：D1/D2/D3/D4/D6/D8/D9/D12 允；D5/D10/D11/D13 拒；**D13 字段读下标仍 FP→B9-R9+**；字段下标/调用仍 FP→B9-R9+；`l-mir lower.rs`；**无新 IR**；**verify `1711b54c` 38/38**；independent P33h `a3b1eb37`；**R7 RB4 探针更正**（R7 用 `&[W24;2]` 切片参数探针无效；实际 RB4=D1 动态下标实参，R7 拒→R8 允已实测）；R7/R6/R5/R4/R3/R2/R1 探针、B8 171、B7 old55/54/66 全 0 diff；**P33h 诚实边界：独立全量重扫未完成（不作 0 diff 声明）；0 diff 由 verify `1711b54c` 覆盖**；B9-R9 WIP；R10–R40 待；Vec X3/X4 仍拒（非 FP）。
- **P33 = B9 R1–R10**：R1 复核/verify（P33a `b0933123`/verify `680605c7`；44/44）；R2 复核/verify（P33b `36116c04`；verify `6c31c0c9`：32/32）；R3 复核/verify（P33c `b1ff8601`；verify `6c31c0c9`：38/38）；R4 复核/verify（P33d `f2c34043`/verify `67f53b0e`：38/38）；R5 复核/verify（P33e `a9aada7b`/verify `33b3cd11`）；R6 复核/verify（P33f `9376e426`/verify `bdf438a5`：48/48）；R7 复核/verify（P33g `7b114354`/verify `44316d4b`：40/40；array X3/X4 FP 收口；诚实边界）；R8 复核/verify（P33h `a3b1eb37`/verify `1711b54c`：38/38；RB4 动态下标 FP 收口；D13→R9+；R7 RB4 探针更正；诚实边界）；R9 复核/verify（P33i `099a12b6`/verify `85e8d379`：44/44；字段读下标无关根 G2/G3/G6；D13 更正非 FP=E0503；G7 更正；G1/G4/G5/G8b/G9b→R10+；P-261 回退；无新 IR；0 diff；诚实边界）；**R10 复核/verify（P33j 待；verify `6a0d9dcd`：R10 44/44 + **P33 终稿 10/10 PASS**；G1/G4/G5/G8b/G9b/G10/G11 放行；NLL 死亡根 FP→R11+；R10 无新 IR/FN；R9 5 diff 预期；R8–R1/B8/B7 0 diff；P33j 待）**；**P33 终稿：verify `6a0d9dcd` 10/10 PASS；P33j 待（独立复核）；R11–R40 不在 P33**；**不预判 v56**。
- **v55 保持**：**82 findings / CLOSED_BY_REVIEW 66 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38；P1 0）；closed 67（66+CWL 1）；P0 44/41 闭**；IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED_BY_REVIEW；**不预判 v56**；无 P0 waiver。

### 43.2 B8/P32 归档 / task-89 / 教程 / 不写（保留）

- **B8 归档 29/40**：R1–R29 收口；R30–R40 未跑；R29 verify `f1df908c`；P32 归档完成（R22–R29；task-90 `91d2d834`/task-91 `f1df908c` 完成）。
- **task-89/GAP-35**：verify 通过（`d89db2aa`；157/0、25/0、19/0；旧 F2P 58/99；manual 5/5）；**GAP-35 仍 OPEN**（真实 portable zip 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；编辑器未验；停进程/单实例/硬杀/磁盘满/4h/4j 未覆盖；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留）；**不写已支持/已验收/已关闭**。
- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
- **保留**：D215–D252、B7/B8 归档 29/40、R24–R29 收口、IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED、v47/v48/v49/v50/v51/v52/v53/v54 保留、task-63、D180 语言侧 `1f793719` 已实现、C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）、D185/D186、D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：B9 R11+ 结果（B9-R11 WIP 未审；R12–R40 待；P33 已收口）；NLL 死亡根已修；v56；B8 R30–R40 结果（未跑）；B9 收口/clean；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。

## 44. 2026-12-27 D253–D288：P33（B9 R1–R10）10/10 归档 + P34（B9 R11–R20）10/10 收口归档；B9-R11–R24 收口（24/40；R21/R22/R23 clean；R24 clean 由 Lead 记（D292）；R25 收口（verify R25–R26 `7fecac60`（R25 60/60；R26 60/60；P35e/P35f 2A `407eac1a`）；R25 clean 待记））；IR-83 [P0] OPEN（v56）；P35a–P35c；verify R21/R22；P35=B9 R21–R30；不预判 v57

> 触发：D253 `1b93fa2d`；independent P33j/终稿 `965e2fb8`；`independent-review-p33j-b9-r10-2026-12-27.md`、`independent-review-p33-final-b9-r1-r10-2026-12-27.md`；verify `6a0d9dcd`/`verify-b9-p33-final-2026-12-27.md`；B9 台账 `mainline-40-rounds-2026-12-26-b9.md`；Lead task-101。只改 docs 范围；**不改教程/桌面 HTML（Lead 定稿 v0.3.2）、B9-R11+ WIP、verify-b7、C+4/C+3/C+2**；未跑 cargo/check/QEMU/VM；不发布；P0 不 waiver；L2；不代签。**B9-R11 WIP（不写结果）；R12–R40 待；P34 未收口**：不写 B9 R11+ 结果/v56；提交前报窗口。

### 44.1 P33（B9 R1–R10）10/10 归档 + P34（B9 R11–R20）10/10 收口归档 / P34 终稿 `c2c632e2` / R20 clean 由 Lead 记 / B9-R21 WIP

- **收口归档（D253）**：**P33（B9 R1–R10）收口归档 10/10 PASS**；independent P33j/终稿 `965e2fb8`（R1–R10 全部通过；新 IR-80/IR-81/IR-82 均 CLOSED_BY_REVIEW [P0]；array X3/X4（R7）/RB4（R8）/字段读下标（R9）/无关根实参（R10）FP 收口；**残留 NLL 死亡借用根 FP→B9-R11+**；无新 FN 遗留；B9 10/40；B8 归档 29/40；v55）；verify 终稿 `6a0d9dcd`（P33 终稿 10/10 PASS）；**new P0：IR-80（R3 循环回边字段引用读+根；D238→CLOSED D239/v51）/IR-81（R5 经共享引用调 `&mut self`/写 `&mut` 字段；D242→CLOSED D243/v53）/IR-82（R6 经共享引用字段显式 `&mut *s.r`/`*s.r = …`；D244→CLOSED D246/v55）**——均保守收口（改拒，保持 Rust 拒/允一致边界）；**无 B9 遗留 OPEN P0**；**task-92/93 完成**；B7/B8 归档 29/40；B9 10/40；v55 保持；不预判 v56。
- **证据/验证（P33 终稿）**：R1–R10 门 10/10 尝试1 通过（943.3/827.5/862.9/825.4/791.0/810.9/786.4/773.0/781.0/799.3s；1862→1872；QEMU 8/8）；CI 10/10 success 4/4；R1–R10 verify 均独立复核（P33a–P33j；46/44/44/38/40/48/40/38/44/44 探针口径按各轮）；R1–R10 新 P0 逐一登记/收口；R10 无新 IR/无新 FN。
- **更正清单（保留）**：R2 S7e/S7f R1 已允（非 R1 拒→R2 允）；R4 B3/B6 R3 已允（非 R4 修）；R21 S4 需 `let mut w` 更正；R6 I2 R5 已拒（非 R6 修）；R7 RB4 切片参数探针无效（实际 RB4=D1；verify `1711b54c`）；R8 D13 分类 FP 误差→R9 更正为非 FP（E0503 对齐）；R9 G7 R8 已允（非 R9 变化）；R9 放宽实参→X1/X2/X5/X6/X7 新 FN 已回退（P-261）。
- **诚实边界**：**independent 全量 B8/B9 gate 探针重扫在 P33 期间未完成（负载下中止；不作 0 diff 声明）**；0 diff 由 verify 逐轮覆盖（R7 报告 R1–R6 各 2 diff；R8 报告 R1–R7 探针 0 diff；R9 报告 R8..R1/B8 171/B7 old55/54/66 0 diff；R10 报告 R8..R1/B8/B7 0 diff；P33 终稿仍以 verify 为准）；**P33j 终稿全量重扫未完成；0 diff=verify**。
- **P34=B9 R11–R20（task-99/100/101）**：P33 收口后新批次；**B9-R11 收口 11/40**（`25d6e991`/回填 `59f09965`；门约 807s/1873；CI `51987157446` success；borrow 141；verify `930e2388` 38/38；P34a `987e8848` 入库）；**B9-R12 收口 12/40**（`f0b5d74c`/回填 `05202acf`；门 825.2s/1874；CI `51991914221` success；borrow 142；verify `ded1f5f6` 40/40；P34b `ff611084` 入库）；**B9-R13 收口/clean 13/40**（`af95bbff`/回填 `7e1d62b9`；门 808.3s/1875；CI 重跑 `51996376635` success 4/4；回填 `e512e303`/台账 `b0ab2876`；borrow 143；Vec 共享+读放行；verify `9b46b21c`；P34c `f15168af`/1A `983b508e`；R13 clean）；**B9-R14 收口 14/40**（`6d6c3e4a`/回填 `e8efee58`；门 828.0s/1876；CI `51999215688` success 4/4；borrow 144；verify `5aac0be2` 48/48；P34d `812c0ce1` 入库；结构兄弟字段互斥借用放行；w→arr &mut、Vec 死亡/循环可变持有者→R15+）；**B9-R15 收口 15/40**（`f2757418`/回填 `fce62e43`；门 809.0s/1877；CI `52001846488` success 4/4；borrow 145；verify `2f67a01a` 44/44；P34e `9ad29c0b`/2A `639981b8` 入库；同字段名跨数组字段互斥借用放行；w→arr &mut、Vec 死亡/循环可变持有者→R16+；R15 收口（门/CI/verify 齐；D266 记 clean 确认））；**B9-R16 收口 16/40**（`8abe93ea`/回填 `d7e364e7`；门 779.8s/1878；CI `52004571143` success 4/4；borrow 146；P34f `4e0f1542` 入库；Vec 死亡可变持有者放行；w→arr `&mut`→R17+；verify R16 待）；**B9-R17 收口 17/40**（`7b9c9458`/回填 `525485c7`；门 771.4s/1879；CI `52007057496` success 4/4；borrow 147；字段引用链兄弟区 `&mut` 放行；本轮未发现新 FP；P34g `5a9f3712` 入库；verify R17 待）；**B9-R18 收口 18/40**（`a4a37aea`/回填 `ae57ff22`；门 800.9s/1880；CI `52009625686` success 4/4；borrow 148；嵌套结构兄弟字段放行；本轮未发现新 FP；P34h `a220f38e` 入库；verify R18 待）；**B9-R19 收口 19/40**（`3686ad55`/回填 `838578dc`；门 789.4s/1881；CI `52012068123` success 4/4；borrow 149；下标后嵌套兄弟字段 `&mut` 放行；本轮未发现新 FP；P34i `ba16b2ed` 入库；verify R19 待）；**R11–R19 收口；R20 进行中；P34 终稿待 R20+verify；P34i 待（按 verify 标注）；不写 R20+ 结果**。
- **B9-R12 收口（B9 12/40=30%；D256）**：`f0b5d74c`/回填 `05202acf`；门 **825.2s/1874/0/6/146+QEMU 8/8**；CI **`51991914221` success**；borrow 141→**142**；测试 1874；R-12 11/11；B9-R12=**借用种类区分：活跃共享借用+只读访问放行（`let x=&o; a[0].r.bump(o.i); let y=x.i` 等）；活跃可变/共享+`&mut` 仍拒；Vec 共享+读/循环持有者 FP→B9-R13+**；`PersistScan` 借用种类/`plain_ok(x,need_mut)`/`arg_same_element`/`vec_plain_arg`；R11 共享活跃 FP→允；R11 测试恢复；`l-mir lower.rs`；**R12 无新 IR/无新 FN**；**verify `ded1f5f6` 40/40**（活跃共享借用+只读 R11 拒→R12 允（Rust 允）；活跃可变借用+读（E0503）、共享+`&mut` 实参（E0502）、共享无关+读被 a 借用根（E0503）、owner alive、X1/X5/AR3/D13 保持拒；**Vec 共享+读仍拒 FP→R13+**；R11 1 diff 预期（active shared holder 拒→允）；R10..R1/B8/B7 全 0 diff；Rust 20=8 拒+12 允；**Rust base 更正 p3/q3**）；**P34b `ff611084` 已入库**（复核通过；无新 IR；Vec 共享+读/循环持有者→R13+；**P34b 诚实边界：全量重扫边界（不作 0 diff 声明）；0 diff=verify**）；B9-R13 WIP；R14–R40 待；B7 归档 29/40。

### 44.2 B8/P32 归档 / task-89 / 教程 / 不写（保留）

- **B8 归档 29/40**：R1–R29 收口；R30–R40 未跑；R29 verify `f1df908c`；P32 归档完成（R22–R29；task-90 `91d2d834`/task-91 `f1df908c` 完成）。
- **task-89/GAP-35**：verify 通过（`d89db2aa`；157/0、25/0、19/0；旧 F2P 58/99；manual 5/5）；**GAP-35 仍 OPEN**（真实 portable zip 仍 12-22 旧构建未重打；clean-env ENV_BLOCKED；编辑器未验；停进程/单实例/硬杀/磁盘满/4h/4j 未覆盖；Inno/tar/deb/rpm 不在 task-88；D180 语言侧 `1f793719` 保留）；**不写已支持/已验收/已关闭**。
- **教程 v0.3.2（Lead `76e09be5`；本批不改教程/桌面 HTML）**：`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头（附录 H；裸机保留）；旧 v0.3.0/v0.3.1 作废；**HTML 254,082 B / `6f814e0a79f6950d4202dc5ae67235a7a65494a32fbc63009d7d47262d43a4c5` @16:32:30**；归档 `Man语言-零基础教程-2026-12-26-v032-254082.html`；**27 份 + 27/27 MATCH**；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）。
### 44.2 D271–D280：verify R16–R19 `3bb9b12a`；R17 过宽更正；P34 interim `b0f8b535`；R20 停顿→收口 20/40（仅测试；未 clean；P34j/verify R20 待）；R18/R19 Rust 探针 p3 修正；B9 20/40；B9-R21 WIP（task-105；2026-12-27）

- **verify R16–R19 `3bb9b12a`（D274 `ef49b57a`）**：R16 26/26、R17 26/26、R18 26/26、R19 24/24；borrow 146–149；R-12 11/11；**无新 IR/FN**；**R20 未收口未写结果**；R-12 保持；R17 过宽更正见下；R18/R19 Rust 探针 p3 复用/重复定义已改为独立根（不据探针 bug 推 FP）。
- **R17 过宽更正（D274）**：R17 文档/D268 将 `arr→w`/`w→w.s`/`arr→arr.s` 列为“R16 拒→R17 允”**过宽**；R16 实测已允 `arr→w`/`w→w.s`/`arr→arr.s`；**R17 实际仅 `w→arr`、`w→arr.s`**（R17 其余 `&mut` 兄弟区放行不变；同字段/同元素/跨索引/借根仍拒；B7-R3 容器整体借用保持；本轮未发现新 FP）；历史 D268/§18.51 保留并按此更正。
- **P34 进度 / interim 2A（D273/D275 `43ce5bec`→D280）**：**P34 R11–R20 全 20 轮收口**（R20 收口 20/40）；P34 interim `b0f8b535`/2A `10f41ab7` 为 R11–R19（9/10，**非终稿/非 P34 收口**）；verify R16–R19 已核（`3bb9b12a`）；R17 过宽更正已纳入；**P34j/verify R20 待**；**P34 终稿（10/10）待 verify R20 后再写**；**P34 终稿未出**。
- **R20 停顿→收口（D271/D273→D280）**：R20 自 `05:53:43` 后曾停顿（无 fix/报告/回填/门产物；lock `05:51:37` 无进程；B9 保持 19/40）；后恢复并于 D280 收口 20/40（`76c4cb33`/回填 `ee41d1e5`；门 814.9s/1882/0/6/146+QEMU 8/8 PASS；CI `52026559901` success 4/4 attempt1；borrow 150；测试 1882；仅测试/无代码改动；17 允+2 拒；无新 FP/FN/IR；**R20 未 clean/未独立复核**）；**P34j/verify R20 待**；**B9-R21 WIP（不写结果）**；R22–R40 待。
- **保留**：R13 clean（D261）、R15 clean（D266）、R11–R19 收口 11–19/40、P34a–P34i 入库、P33 收口归档、B8/P32 归档、task-89/GAP-35（verify 通过；GAP-35 OPEN）、教程 v0.3.2/HTML 254,082/`6f814e0a…`/归档 27/27 MATCH。
- **不写**：R20 任何结果/门/CI/回填/borrow/测试/结论；R21+ 结果；verify R16–R19 之外的 verify 结论；P34 终稿/收口；R17 过宽表述（已更正）；v56；B9 收口/clean；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。

### 44.3 D281：P34 收口（B9 R11–R20 10/10）；P34 终稿 `c2c632e2`；verify R11–R20 10/10（354 checks）；R20 clean 由 Lead 记；P35=B9 R21–R30（task-106/107）；B9-R21 WIP（task-105 收尾；2026-12-27；不预判 v56）

- **P34 收口（D281 `8e0b9fb1`；B9 R11–R20 10/10）**：**P34 终稿 `c2c632e2`**（independent）：B9 R11–R20 全 20 轮复核通过 + verify R11–R20 **10/10** 已核；**354 checks**；R16–R19 `3bb9b12a`、R20 `28b211a5`；P34a–P34j 入库；R17 过宽更正保持；**无新 IR/FN**；**P34 已收口归档（P33 10/10 + P34 10/10）**；task-99/100 完成。
- **R20 clean 由 Lead 记（D281）**：门 814.9s/1882 PASS；CI `52026559901` success 4/4 attempt1；回填 `ee41d1e5`；P34j `04cba34e`（R20 复核通过；仅测试/无代码改动；17 允+2 拒；无新 FP/FN/IR）；verify R20 `28b211a5`（R20 独立复核通过；borrow 150/150；19 探针 38/38；Rust 17 允+2 E0506；回归 0 diff）；**R20 clean（Lead 记录；D281）**。
- **B9 20/40=50%**；**B9-R21 WIP（`crates/l-borrow/src/check.rs`；lock 07:57:25；不写结果）**；R22–R40 待；**P35=B9 R21–R30（task-106/107）**；docs task-105 收尾。
- **保留**：R13 clean（D261）、R15 clean（D266）、R11–R20 收口 11–20/40、P34a–P34j 入库、P33/P34 收口归档、B8/P32 归档、task-89/GAP-35（verify 通过；GAP-35 OPEN）、教程 v0.3.2/HTML 254,082/`6f814e0a…`/归档 27/27 MATCH；**v55 保持**（82/OPEN 7；P0 3；P2 4；closed 67；P0 44/41；本批只到 D281；D282+ 见下一批；不预判 v57）。
- **不写**：R24+ 结果/门/CI/回填/borrow/测试；verify R23 已通过（待）；IR-83 关闭/新开 IR；P35 终稿/收口；v57；B8 R30–R40（未跑）；B9 收口/clean（整体）；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。

### 44.4 P35（D282–D288）：B9-R21/R22/R23 收口；P35a/P35b/P35c；verify R21 `8532d40b`/R22 `9b5dc63a`；IR-83 [P0] OPEN（v56）；R24 收口（P35d；未 clean）（task-108；2026-12-27；不预判 v57）

- **B9-R21 收口 21/40（D283 `a10fc4af`；之后 R21 clean 由 Lead 记 D284）**：`968b7b7c`/回填 `70a53ce5`；门尝试1 通过 **905.3s/1883/0/6/146+QEMU 8/8 PASS**；CI **`52029651798` success 4/4（attempt1）**；borrow 151；测试 1883；**IR-83 保守部分收口**：元素/字段/元组复制拒；合法局部移动转保守 FP；残留裸局部复制→R22+；P35a `9e5fe4c9`/2A `35facf16`（6 真 FN 收口；4 FP：`sa.w.inner`/`sa.w`/`w2.inner`/`let h=t.0`→R22+；5 残留 FN→R22+；**更正 `sa.w=t.0` 非 FP**（P35a 初稿误记；R21/Rust 均允））；verify R21 `8532d40b`（6 真 FN 收口、4 FP、5 残留；无新其他 FP/FN）；**R21 clean 由 Lead 记（D284）**。
- **B9-R22 收口 22/40（D285 `403421a4`；R22 clean 由 Lead 记 D286）**：`57d4ac22`/回填 `9bc74c9f`；门尝试1 通过 **850.7s/1884/0/6/146+QEMU 8/8 PASS**；CI **`52032601148` success 4/4（attempt1）**；borrow 152；测试 1884；**IR-83 残留 2/5 收口 + `sa.w=w`/`sa.arr[0]=w`/`sa.w.inner=w` 已修；更正 R22 残留②**（字段目标←裸局部 R22 已修；源不用=合法移动）；**P35b 新 FN A/B→R23+**；P35b `ebe12520`/2A `f771757f`；verify R22 `9b5dc63a`（**29 探针 × R21/R22 = 58/58**；Rust 29=20 拒+9 允；11 收口/更正；残留①③ 4 + A 3 + B 2→R23+；路径不敏感 FP 1；R-12 11/11；borrow 152/152；回归 0 diff）；**R22 clean 由 Lead 记（D286）**。
- **B9-R23 收口 23/40（D287 `f00ca0c0`；未 clean）**：`650a1863`（初版）→门尝试1 失败（`sort_heap` 真实负载被元素来源规则误伤）→`622dd121` 修（按来源地点类型 `place_ty_of`/`is_agg_val`；`v[i]` 标量读写允许；`sa.arr[0]`=W2 仍拒）→门尝试2 **905.1s/1885/0/6/146+QEMU 8/8 PASS**；CI 尝试1 `52035541707` 失败（旧 head；linux-full+windows-latest；sort_heap）→**`52037024022` success 4/4（attempt1）**；回填 `6c0454e1`（AGENTS fix `7766f340`）；borrow 153；测试 1885；**收口**：①③ 元素来源→字段/元素目标 + P35b A 调用实参移动 + B 条件/循环重初始化；**P35c 新残留 FN C（元素目标←字段来源源再用 E0382）→R24+（R24 收口（P35d；未 clean）；不写结果）；残留 5/5→6/6**；FP：入口块外重初始化/路径敏感/容器 API FN FN（`vec_push(vv,w2); w2` 源再用 E0382）→R25+；R21 4 FP + `return t.0`/`return w`→R25+；P35c `107cb6fc`（保守部分收口通过）；**R23 clean 由 Lead 记（D289）；verify R23 `18a2c67c`（56/56；R23 clean 由 Lead 记 D289）**；R24 收口（P35d；未 clean）。
- **IR-83 [P0] OPEN（D282；v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4：IR-28/29/35/38；closed 67；P0 45/41）**：含 `&mut` 嵌套聚合按值复制出地点→双独占别名（Rust E0508/E0507/E0382）；R21 保守部分收口/4 FP/5 残留；R22 收口/残留②更正；R23 收口①③+A+B/新残留 C；**C 已随 R24 收口（R24 clean 由 Lead 记（D292））；路径敏感/入口块外重初始化/容器 API/FP→R25+**；**IR-83 保持 OPEN、不新开 IR、不关闭；v56 保持；不预判 v57**。
- **B9-R24 收口 24/40（D290）：`7948b14d`/回填 `425bf856`；门尝试1 通过 **871.4s/1886/0/6/146+QEMU 8/8 PASS**（`09:44:54–09:59:29`）；CI **`52039860571` success 4/4（attempt1）**；borrow 153→**154**；测试 1886；**IR-83 残留 C 收口（元素目标←字段来源源再用）+ CFG 路径敏感 may-moved（分支/循环/重初始化 FP 收窄）**：`check_aggregate_move_uses` 重写 + 字段路径跟踪；新测试（7 允+5 拒）；**P35d `7e682e8f`**（保守部分收口通过；IR-83 仍 OPEN/不关闭；C 收口；CFG 路径敏感 FP 收窄；仍 FP/容器 API→R25+）；**verify R24 `3135f624`（58/58；Rust 29=11+18；C 5 + CFG 6）**；**R24 clean 由 Lead 记（D292）**；**R25 收口 25/40**（`c91b5f27`/回填 `5325e630`；门 820.3s/1887 PASS；CI `52043234024` success 4/4 attempt1；borrow 155；R21 4 FP 修复 + P35d 容器 API 移动 + P35d a/b/c 字段路径 CFG 敏感；P35e `91a797bd`；新残留 FN A–E→R26+；verify R25–R26 `7fecac60`（R25 30 探针 60/60；R26 30 探针 60/60；Rust 12+；P35e `91a797bd`/P35f `5c4ea5c7`/2A `407eac1a`）；**R25/R26 clean 由 Lead 记（D301 `0f76a9da`）；R21–R26 clean**（待 verify+Lead 记）；R27 WIP）；**不写 R25 结果/门/CI/回填/borrow/测试**；B9 26/40；R26 收口 26/40（`58bb550b`/回填 `0dbc5d5b`；门 796.1s/1888；CI `52045956329` 4/4；borrow 156；P35e A–E + R21 ① 收口；P35f `5c4ea5c7`；verify R25–R26 `7fecac60`（R25 30 探针 60/60；R26 30 探针 60/60；Rust 12+；P35e `91a797bd`/P35f `5c4ea5c7`/2A `407eac1a`）；**R25/R26 clean 由 Lead 记（D301 `0f76a9da`）；R21–R26 clean**；R27 WIP）；R28–R40 待；**verify R24 `3135f624`（58/58；Rust 29=11+18；C 5 + CFG 6）**。
- **不写**：R24+ 结果/门/CI/回填/borrow/测试；verify R23 已通过（待）；IR-83 关闭/新开 IR；P35 终稿/收口；v57；B8 R30–R40（未跑）；B9 收口/clean（整体）；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。

### 44.5 D304：B9-R27 收口 27/40（`5037e4ca`/回填 `e91b498e`；门 895.4s/1889 PASS；CI `52048421279` 4/4 attempt1；borrow 157；`vec_get` 值聚合元素复制出 E0507 + Format/Print 字段读取 E0382；P35g `24efdd55`/2A `6a740377`；**R27 clean 由 Lead 记（D307 `811104c4`）；verify R27 `da260a35`（28 探针 56/56；Rust 28=10+18；vec_get 4+…）；P35g 2A `6a740377`**；R28 收口 28/40（`f0c8a803`/回填 `5ffd80d2`；门 929.2s/1890 PASS；CI 清盘 `2f97fb82`→`41b8d0ff` run `52055687562` 4/4；borrow 158；`vec_extend` 聚合切片复制出 E0507/E0508 + 闭包 env 字段读取边界；P35h `1a0c1830`/2A `c1318172`；verify R28–R29 `16839a90`（R28 25 探针 50/50；Rust 25=7+18；R29 24 探针 48/48；Rust 24=5+19；R-12 11/11；borrow 158/159）；P35h 2A `c1318172`/P35i 2A `89376923`；**R28/R29 clean 由 Lead 记（D313 `7e0dbbee`）；B9 29/40 clean**）；R29 收口 29/40（`9f29ef6b`/回填 `7cad988a`；门 928.6s/1891 PASS；CI attempt1 windows DAP 偶发→attempt2 `52059086531` 4/4；`f1c06c70` run `52060732333` 4/4；borrow 159；`vec_get` 值聚合共享标量读链（P35g FP 修复）+ 可变/整体使用保持拒；P35i `9911e336`/2A `89376923`；verify R28–R29 `16839a90`（R28 25 探针 50/50；Rust 25=7+18；R29 24 探针 48/48；Rust 24=5+19；R-12 11/11；borrow 158/159）；P35h 2A `c1318172`/P35i 2A `89376923`；**R28/R29 clean 由 Lead 记（D313 `7e0dbbee`）；B9 29/40 clean**）；R30 WIP（不写结果） 不写结果；B9 29/40 clean（R28 clean 由 Lead 记（D313 `7e0dbbee`）；R29 收口 29/40（未 clean；verify R29 `16839a90`（48/48））；R30 WIP）；IR-83 OPEN v56）（task-109；2026-12-27；不预判 v57）

- **B9-R27 收口 27/40（D304 `2eeb8af8`；未 clean）**：`5037e4ca`/回填 `e91b498e`；门尝试1 通过 **895.4s/1889/0/6/146+QEMU 8/8 PASS**（`11:06:39–11:21:38`）；CI **`52048421279` success 4/4（attempt1）**；borrow 156→**157**；测试 1889；**`vec_get` 值聚合元素复制出（E0507）+ Format/Print 字段读取（E0382）**：`VecGet` + `is_agg_val` 拒；格式实参纳入字段路径；新 R27 测试（6 允+5 拒）；**P35g `24efdd55`/2A `6a740377`**（B9-R27 复核：保守部分收口通过；IR-83 仍 OPEN/不关闭；A27 探针无效已记录）；**R27 clean 由 Lead 记（D307 `811104c4`）；verify R27 `da260a35`（28 探针 56/56；Rust 28=10+18；vec_get 4+…）；P35g 2A `6a740377`**。
- **R28 收口 28/40（`f0c8a803`/回填 `5ffd80d2`；门 929.2s/1890 PASS；CI 清盘 `2f97fb82`→`41b8d0ff` run `52055687562` 4/4；borrow 158；`vec_extend` 聚合切片复制出 E0507/E0508 + 闭包 env 字段读取边界；P35h `1a0c1830`/2A `c1318172`；verify R28–R29 `16839a90`（R28 25 探针 50/50；Rust 25=7+18；R29 24 探针 48/48；Rust 24=5+19；R-12 11/11；borrow 158/159）；P35h 2A `c1318172`/P35i 2A `89376923`；**R28/R29 clean 由 Lead 记（D313 `7e0dbbee`）；B9 29/40 clean**）；R29 收口 29/40（`9f29ef6b`/回填 `7cad988a`；门 928.6s/1891 PASS；CI attempt1 windows DAP 偶发→attempt2 `52059086531` 4/4；`f1c06c70` run `52060732333` 4/4；borrow 159；`vec_get` 值聚合共享标量读链（P35g FP 修复）+ 可变/整体使用保持拒；P35i `9911e336`/2A `89376923`；verify R28–R29 `16839a90`（R28 25 探针 50/50；Rust 25=7+18；R29 24 探针 48/48；Rust 24=5+19；R-12 11/11；borrow 158/159）；P35h 2A `c1318172`/P35i 2A `89376923`；**R28/R29 clean 由 Lead 记（D313 `7e0dbbee`）；B9 29/40 clean**）；R30 WIP（不写结果）（不写结果；CI linux-full 磁盘满→清盘修复 `2f97fb82` CI 运行中；R28 clean 由 Lead 记（D313 `7e0dbbee`）；R29 收口 29/40（未 clean；verify R29 `16839a90`（48/48））；R30 WIP）**：`vec_extend` 聚合切片复制出（E0507/E0508）+ 闭包 env 字段读取边界；**不写 R28 结果/门/CI/回填/borrow/测试**；B9 29/40 clean（R28 clean 由 Lead 记（D313 `7e0dbbee`）；R29 收口 29/40（未 clean；verify R29 `16839a90`（48/48））；R30 WIP）；R30 WIP（不写结果）；R31–R40 待；P35h/verify R28 `16839a90`（50/50）。
- **IR-83 [P0] OPEN（D282；v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4：IR-28/29/35/38；closed 67；P0 45/41）**：残留 ack→R31+（return-ref GAP、VecExtend/VecGet 嵌套/HashMapGet、复杂/循环重初始化、闭包 env、HashMap 字段来源未独立验证）；**不新开 IR、不关闭；v56 保持；不预判 v57**。
- **不写**：R28+ 结果/门/CI/回填/borrow/测试；verify R27 已核（`da260a35` 56/56）；R27 clean 由 Lead 记（D307）；R27 clean 由 Lead 记（D307 `811104c4`）；R28 收口 28/40（`f0c8a803`/回填 `5ffd80d2`；门 929.2s/1890 PASS；CI 清盘 `2f97fb82`→`41b8d0ff` run `52055687562` 4/4；borrow 158；`vec_extend` 聚合切片复制出 E0507/E0508 + 闭包 env 字段读取边界；P35h `1a0c1830`/2A `c1318172`；verify R28–R29 `16839a90`（R28 25 探针 50/50；Rust 25=7+18；R29 24 探针 48/48；Rust 24=5+19；R-12 11/11；borrow 158/159）；P35h 2A `c1318172`/P35i 2A `89376923`；**R28/R29 clean 由 Lead 记（D313 `7e0dbbee`）；B9 29/40 clean**）；R29 收口 29/40（`9f29ef6b`/回填 `7cad988a`；门 928.6s/1891 PASS；CI attempt1 windows DAP 偶发→attempt2 `52059086531` 4/4；`f1c06c70` run `52060732333` 4/4；borrow 159；`vec_get` 值聚合共享标量读链（P35g FP 修复）+ 可变/整体使用保持拒；P35i `9911e336`/2A `89376923`；verify R28–R29 `16839a90`（R28 25 探针 50/50；Rust 25=7+18；R29 24 探针 48/48；Rust 24=5+19；R-12 11/11；borrow 158/159）；P35h 2A `c1318172`/P35i 2A `89376923`；**R28/R29 clean 由 Lead 记（D313 `7e0dbbee`）；B9 29/40 clean**）；R30 WIP（不写结果） 结果；R31+；v57；B8 R30–R40（未跑）；B9 收口/clean（整体）；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。

### 44.6 P35 收口归档（D317 `0d99042c`）：P35 终稿 `e5dcab73` 验收（B9 R21–R30 10/10；verify R21–R30 10/10）；R30 clean `ba776101`；R27–R30 收口/P35g–P35j+2A；IR-83 OPEN（v56；残留→R31+/P36）；B9 30/40；不预判 v57（task-109；2026-12-27）

- **P35 终稿验收（D317 `0d99042c`）**：**P35（B9 R21–R30）10/10 收口归档**；终稿 `e5dcab73`（independent：保守部分收口通过；IR-83 [P0] 仍 OPEN/不关闭；P35 内无新 P0 族/新 IR）；**verify R21–R30 10/10**（R21 `8532d40b`、R22 `9b5dc63a`、R23 `18a2c67c`、R24 `3135f624`、R25–R26 `7fecac60`、R27 `da260a35`、R28–R29 `16839a90`、R30 `ba776101`）；**R21–R30 clean**（D284/D286/D289/D292/D301/D307/D313/D316）；**P35a–P35j + 各 2A 齐**；**B9 30/40**。
- **B9-R27–R30 收口**：R27 `5037e4ca`/回填 `e91b498e`（门 895.4s/1889 PASS；CI `52048421279` 4/4；borrow 157；`vec_get` 值聚合元素复制出 E0507 + Format/Print 字段读取 E0382；P35g `24efdd55`/2A `6a740377`；verify R27 `da260a35` 28 探针 56/56；Rust 28=10+18；R27 clean D307 `811104c4`）；R28 `f0c8a803`/回填 `5ffd80d2`（门 929.2s/1890 PASS；CI 清盘 `2f97fb82`→`41b8d0ff` run `52055687562` 4/4；borrow 158；`vec_extend` 聚合切片复制出 E0507/E0508 + 闭包 env 字段读取边界；P35h `1a0c1830`/2A `c1318172`；D306 根因=linux-full runner 磁盘满）；R29 `9f29ef6b`/回填 `7cad988a`（门 928.6s/1891 PASS；CI 尝试1 windows DAP 偶发→尝试2 `52059086531` 4/4；`f1c06c70` run `52060732333` 4/4；borrow 159；`vec_get` 值聚合共享标量读链 + 可变/整体使用保持拒；P35i `9911e336`/2A `89376923`）；**verify R28–R29 `16839a90`**（R28 25 探针 50/50；Rust 25=7+18；R29 24 探针 48/48；R24=5+19；R-12 11/11；borrow 158/159；R28 1 diff 预期=P35g FP 修复）；**R28/R29 clean 由 Lead 记（D313 `7e0dbbee`）**；R30 `2a3996de`/回填 `2b6f35ea`（门 967.2s/1892 PASS；CI 尝试1 windows DAP 偶发→尝试2 `52064220697` 4/4；borrow 160；`vec_get` 只读链 Index 读；P35j `d82aa4ba`/2A `f4b4f19a`/2A `1c013655`；verify R30 `ba776101` 23 探针 46/46；**R30 clean 由 Lead 记（D316 `f050a959`）**）。
- **IR-83 [P0] OPEN（v56 不变）**：P35 结束无已确认 FN（R26 后未再发现）；`HashMapInsert`/`HashMapGetOrInsert` 字段来源、Vec-of-agg 嵌套、部分 Rvalue 变体未独立验证/未覆盖（不写成已验证）；保守 FP/GAP：`return t.0`/`return w` 返回引用 GAP（v1 无生命周期；非 FN）、`vec_get` 可变·写（E-NOT-A-PLACE 结构规则，R30 ack）、`vec_extend` 值传递保守、闭包整根 env、复杂/循环重初始化、HashMap 字段来源→**R31+/P36**；**不新开 IR、不关闭；v56 保持；不预判 v57**。
- **R31–R40 属 P36（task-110/112；最后 10 轮）**：**本批不写 R31+**；R31 WIP 未收口/未复核；P36 待 verify/clean。
- **不写**：B10 R12+/R41+ 结果/门/CI/回填/borrow/测试；教程 v0.3.3 不发布/不 tag；clean 40/40/P36 clean；P36 终稿；IR-83 关闭/新开 IR；v57；B8 R30–R40（未跑）；B9 收口/clean（整体）；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认；R31+ 新 FP/FN 结论。

### 44.7 P36 收口（D346 `83b7cfe3`）：B9 40/40 收口；P36 终稿 `9b03b5a3` 验收（技术核）；verify R40 `d2f5814e`；clean 31/40（R1–R31）；R32–R40 未 clean（CI 账单 D321）；P36 不 clean；IR-83 OPEN；不预判 v57（task-112；2026-12-27）

- **B9 40/40 收口（D346；B9 结束/自停）**：R31–R40 收口；**clean 31/40（R1–R31）；未 clean 9/40（R32–R40）——全部因 D321 CI 账单阻塞（GitHub Actions job 未启动；最后成功 R31 `52069690900`；非代码/门失败）**；门 PASS：R32 853.4s/1894、R36 波末 758s、R40 final 765s（R39 树 `da7e29f5`；evidence 129/1904/6/1898/1900；QEMU 8/8；TOTAL fail=0 warn=2 info=5）；borrow 168；测试 1900；**P36a 阻塞、P36b/P36c 不 clean、P36 不 clean**；CI 方案 A 已选（D347：修账单/提 spending limit、保持私有）；待账单恢复后重跑 R32 `e22917c6`/R36 `7c731280`/R40 `545d8bff`，成功+verify 后再判 P36a/b/c clean→P36 clean/B9 clean 40/40→IR-83 关闭时机复核；当前仍不 clean、不预判、不跳 CI/不 waiver/不伪造。
- **P36 终稿验收（D346 `83b7cfe3`）**：终稿 `9b03b5a3`（独立：P36 技术核通过；FN=2 族含嵌套/别名链全部修复；R40 门 765s PASS；矩阵 109 行；FN-OPEN 0）；verify R40/P36c 终核 `d2f5814e`；**不宣称 P36 clean / B9 clean 40/40**；IR-83 [P0] 保持 OPEN、不关闭、不新开 IR/P0 族。
- **R31–R40 收口关键**：R31 `4bd0e45c`/回填 `5e65507f`（门 954.0s/1893 PASS；CI `52069690900` 4/4 attempt1；borrow 161；闭包 env 精确捕获；P35h/P35j FP 收口；verify `50571964`；**R31 clean D322**）；R32 `e22917c6`/回填 `16d47e11`（门 853.4s/1894 PASS；borrow 162；闭包捕获路径重叠；CI `52073235904` attempt1/2 4 job 瞬失败＝账单阻塞；**未 clean**）；R33（P36 Rust 差分矩阵主线 69 行 + HashMap 值聚合 N/A 复核；无运行时改动；波内）；R34 `5319ccc9`（**D325 FN 修复：闭包体元素来源 A26**；borrow 164；测试 1896；矩阵 88 行）；R35 `d07cb22b`（**D325 同族 A29 修复：闭包体按值移出字段→外层源字段移出**；H7/H8 FN-DIFF；borrow 165；测试 1897；矩阵 94 行）；R36 `7c731280`/回填 `2cf26403`（P36b 波末门 758s PASS（R35 树）；CI run `52078613675` 失败＝账单；**D332 FN-2 登记（FnOnce 闭包重复调用/复制）**；矩阵 99 行；P36b 不 clean）；R37 `1fa3347d`（**FN-2 修复：FnOnce 闭包消费/线性化**；D337 4 缺口全拒；A40 保守 FP；borrow 166；测试 1898；矩阵 103 行；verify `014574e8` 28/28）；R38 `701adcfa`（**FN-2 嵌套 A43 修复**；borrow 167；测试 1899；矩阵 105 行；verify `27c82fc2`；D344 残留 FnA/FnB 真实别名→R39）；R39 `da7e29f5`（**D344/D345 FnA/FnB 修复**；A47 保守 FP；borrow 168；测试 1900；矩阵 109 行）；R40 `51cf74d2`/回填/哈希修正 `5ab25f26`（R40 final；门 765s PASS（R39 树）；CI run `52083678580` 失败＝账单；FN-OPEN 0；**未 clean**）；**verify R31 `50571964`、R35/R36 `498e5196`、R37 `014574e8`、R38–R39 `27c82fc2`、R40/P36c `d2f5814e`**；P36 final `9b03b5a3`；P36b 复核 `dd83f02f`。
- **IR-83 [P0] OPEN（v56 不变；不新开 IR、不关闭）**：FN-1（A26/A29）R34/R35 修；FN-2（A34/A35/A39/A43/A45/A46）R37/R38/R39 修；**FN-OPEN 0**；A40/A47 保守 FP 冻结；C23/C23b=Rust 保守差异非 Man FN/P0；H7/H8 FN-DIFF 接受；残留/冻结 FP/GAP/未验证项→**R41+/post-B9**；**不预判 v57**。
- **R41+ / post-B9（本批不写）**：B9 结束/自停；R41+ 不在本批；CI 账单方案 A 已选（D347；修账单/提额度、保持私有；待账单恢复重跑 R32/R36/R40 再判 clean）；之后 Gate-L 其他关键块→Gate-L→Gate-E→Gate-S；**不写 R41+ 结果**。
- **不写**：R41+ 结果/门/CI/回填/borrow/测试；P36 clean/B9 clean 40/40；IR-83 关闭/新开 IR；v57；B8 R30–R40（未跑）；B9 全部 clean；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认；R41+ 新 FP/FN 结论；账单已恢复/CI 已重跑通过。

### 44.8 D355 clean 复核采纳：B9 clean 36/40（R1–R32、R37–R40）；P36a/P36c clean、P36b/P36 不 clean；R32/R36/R40 CI 4/4；B10 1/40（非 B9）；IR-83 OPEN；转 Gate-L 其他关键块（task-113；2026-12-27；不预判 v57）

- **clean 复核采纳（D355 `ea827a5d`/`b144252b`；independent `fded4637` + verify `cfebe195`）**：**B9 40/40 收口（B9 结束/自停）**；**clean 36/40（R1–R32、R37–R40）；未 clean 4/40（R33–R36）**；**P36a（R31–R32）clean 2/2；P36b（R33–R36）不 clean（R36 树=R35 含 FN-2 OPEN；R37 修复不追溯）；P36c（R37–R40）clean 4/4；P36 = 6/10 clean、不 clean；clean 40/40 不成立（不追溯改 P36b）**；R40 回填 docs-only 账单 failure 保留；R37–R39 单轮 CI 账单 failure 记录保留（D320 波次制以 R40 head 覆盖 R39 树）。
- **CI 恢复（D353/D354；Man-code 长期公开）**：**R32 `e22917c6` run `52073235904` att3 success 4/4；R36 `7c731280` run `52080147547` att2 success 4/4；R40 `545d8bff` run `52083678580` att2 success 4/4**；R31 `4bd0e45c` run `52069690900` att1 success；失败 attempts 保留；`releases=0`；clean 36/40 为复核采纳结论（非 40/40 clean）。
- **B10 1/40（R41+；非 B9、不入 B9 clean）**：B10-R1 `d1ba3023`/回填 `72248415`；**A40 族 FIXED**（FnOnce 闭包消费路径敏感计数；`if/else 各一次`/提前返回/各 return/分支 alias 各一次→允；顺序/join/循环/同分支两次/alias 后复用→拒）；A47 仍 FP；borrow 169；测试 1901；矩阵 110 行；探针 `b10r1/`；**本批只记 B10 1/40，不写 B10 R2+ 结果**。
- **IR-83 [P0] OPEN（Lead 决定；v56 保持）**：FN-OPEN 0；A26/A29 R34/R35、A34/A35/A39 R37、A43 R38、A45/A46 R39 已修+verify；A40 族 B10-R1 修（非 B9）；A47 FP；C23/C23b/A32 FN-DIFF；**技术前提满足但 B9 clean 36/40、P36b/P36 不 clean、Gate-L 未过；关闭留到 Gate-L/GAP-03 收口阶段，须列明 scope/caveats/残留 FP/FN-DIFF/GAP/未验证，不写成已验证、不自行关、P0 不 waiver、不预判 v57**；**不新开 IR**。
- **用户选 C：转 Gate-L 其他关键块（D355）**：计划 `docs/l9.5/gate-l-other-key-blocks-fast-order-2026-12-27.md`；tasks 113–116；B9 goal 完成、新 Gate-L goal active；最快顺序：P0 与语言核心（GAP-03/07/25 + GL-04c/04d + GL-11）→其他；B10 主线继续（非 B9）；并行 GL-05/06/07、GL-01/CI/Linux、COMMON-01、GL-09/10/11d 证据；**R41+/B10 R2+ 结果本批不写**。
- **不写**：B10 R2+/R41+ 结果；clean 40/40；P36 clean；IR-83 关闭/新开 IR；v57；B8 R30–R40（未跑）；B9 全部 clean；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认；Gate-L 通过/1.0 完成；R41+ 新 FP/FN 结论；账单未恢复（已恢复并重跑绿）。

- **保留**：D215–D371、B7/B8 归档 29/40、R24–R29 收口、IR-78/IR-79/IR-80/IR-81/IR-82 CLOSED、v47/v48/v49/v50/v51/v52/v53/v54 保留、task-63、D180 语言侧 `1f793719` 已实现、C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R29；C+5=A）、D185/D186、D193–D198/设计 26/27（未实现/未冻结）；不发布/P0 不 waiver/L2；不代签。
- **不写**：B9 R21+ 结果/门/CI/回填/borrow/测试（R21 WIP 未审）；R22+；P35 结果；v56；B8 R30–R40 结果（未跑）；B9 收口/clean；C+5/发布；P0 waiver；B7/B8/B9 轮次=Gate-L/1.0；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；GAP-35 已关闭/已支持/已验收；C+4 已验收/已发布；29/29；GAP-03 关闭；设计 26/27 已冻结；D196 芯片已确认。

### 44.9 B2 手册同步（D357；2026-12-27；task-117；14/15/16/17 已同步；不改教程/HTML）

- **B2 完成**：`14 §14.9`（B9 R21–R40 借用/移动边界，含接受/拒绝/FP/GAP 表）、`15 §15.6`（不变量与边界）、`16 §16.6`（Pure/编辑器/命名状态注）、`17 §17.12`（C+3/C+4/C+5 口径注）已按 B9 R21–R40 已验收行为与 D355 状态同步；**只写已验收行为**；未验证/FP/GAP/未覆盖显式标注；**本轮未新增逐例运行**（逐例证据以 B9 门/verify/矩阵为准）。
- **口径**：B9 40/40 收口；clean **36/40**（R1–R32、R37–R40）；R33–R36 不 clean；P36a/P36c clean、P36b/P36 不 clean；**clean 40/40 不成立**；B10 1/40 非 B9、不入 B9 clean（A40 族 FIXED；A47 FP；B10 R2+ 不写）；IR-83 OPEN（Lead 决定暂不关；v56 保持）；GL-05/06/07 未关闭；Gate-L NOT_PASSED；1.0 未完成。
- **未做/不写**：不重写教程（v0.3.2/`76e09be5` 冻结）；不改 HTML（254,082/`6f814e0a…` 冻结）；不改语言/CI；不写 R41+/B10 R2+ 结果；不宣称 GL-05 关闭/Gate-L 通过/1.0；不代签/不预判 v57；P0 不 waiver；L2；无发布。
- **B4 另行**：R-11（18 §7 补 `hashmap_entries`）/BI-30/9 source-missing 归类/contract JSON 归档由 task-118 处理；**B5 HTML 重建暂不授权**；GL-06 verify 刷新由 task-119（空窗）处理。

### 44.10 B5：教程 v0.3.3（12A B9 R21–R40 补充章+B10 短注）/ HTML 重建 263,565/`ae773781…` / 归档 28/28 MATCH（D371；task-126；2026-12-27；GL-05 仍未关闭）

- **授权**：用户“你看着来。不冲突的话就开始吧”（D371 `ce404920`）授权 B5 + 教程解冻；本地构建/无付费（D367）；不发布/不 tag；不改语言/核心/CI/18 其他。
- **教程 v0.3.3**：`docs/manual/00-零基础教程.md`（113,419 B；原 104,472）**只新增 12A B9 借用/移动边界补充章（R21–R40）+ B10 非 B9 短注**：B9 40/40 收口、clean 36/40（R1–R32、R37–R40）、R33–R36 不 clean；P36a clean/P36b 不 clean/P36c clean/P36 not clean；clean 40/40 不成立；FN-OPEN 0；A40/A47 保守 FP（B10-R1/R2 修，非 B9）；IR-83 OPEN；GAP/FP/FN-DIFF 标注；不写 R41+/B10 R12+ 结果。前 13 章/附录/示例不改。
- **HTML 重建/归档**：桌面 HTML **263,565 B / SHA256 `ae773781b457a563361020ae3ce7025ad468ce303eb970c7439e3b58f15fe744` @2026-12-27 19:25:08**（`python docs/manual/build_html.py`；19:25 安静窗口/锁内）；旧 v0.3.2 **254,082/`6f814e0a…`** 保留归档 `...-v032-254082.html`；新增 `Man语言-零基础教程-2026-12-27-v033-263565.html`；归档 **28 份 HTML、28/28 MATCH**（旧 27/27 + 新 1/1）；`SHA256SUMS.txt`/archive README 已更新；大文件不入库。
- **校验（2026-12-27 19:25；安静窗口/锁内；现有 lanc；`-v033` 证据）**：`manual-verify` **34 passed/0 failed**；`manual-tutorial-check` **PASS**（11/11 完整块）；`manual-fragments-verify` **28/28**（self 19+template 1+non-code 8；failed 0）；`manual-fragments-check` **0 failed invariants**（fences 126；complete-main=11；blocks=63；fragments=39）；证据 `docs/l9.5/gl-05-*-2026-12-27-v033.json`（4 份）；`contract-all` 复核 fail=0 warn=1 info=5（**WARN 已非 R-03**：`binary_stale`——lanc 19:12:55 旧于最新源码 19:25:24；B10 WIP；需最新构建复跑；R-03 由 B10-R13 修，非 B9）。
- **B6 矩阵/plan/requests**：`gl-05-06-07-closure-readiness-matrix-2026-12-27.md` 已更新（GL-05 B5 完成；GL-07 R-03 已由 B10-R13 修、WARN=binary_stale；仍 0/3 可签核、GL-05/06/07 未关闭）；plan §80、requests §79 记录。
- **仍未做/不宣称**：GL-05 未关闭（clean VM/真机/“只读文档能写代码”未证/P0 GAP-03/07/25/GL-04/08/11 依赖）；GL-06 D1–D4 等 GL-08；GL-07 contract-bi CI/单一源/生成化；教程 v0.3.3 不发布/不 tag；Gate-L NOT_PASSED；1.0 未完成；P0 不 waiver；L2；不代签/不预判 v57。历史 §28.3/§29.3/§30.4 的 v0.3.2/254,082 为当时记录，当前以 L3/§44.10 为准。

## 45. 2027-01-01 D514/D515 manual-writer：教程 v0.3.4（§2.8 布局 + GL-04b 当前状态 + 附录修正）/ HTML 重建 / 完整清单生成页（GL-05 未关闭）

> 触发：D514/D515 清单优先与并行车道（manual-writer=GL-05 文档；只写 docs/`scripts/manual-*`；不改 core/CI/18；不关 GL-05/Gate/IR；不称 clean/Gate/1.0/已发布；无付费）。逐项盘点与计划见 `docs/l9.5/gl-05-manual-inventory-2027-01-01.md`。

- **教程 v0.3.4（2027-01-01；123,826 B）**：在 v0.3.3 上**小增量**：①新增 §2.8“布局：大小、对齐、偏移与 `repr(C)`”（`size_of`/`align_of`/`offset_of`/`repr(C)`/`repr(packed)`/`repr(align(N))`；完整 const-assert 示例；`lanc --check`/`--run` 实测 exit 0）；②§8.4 用户泛型改为“实施中：GL-04b S1–S5 已可用（`af11c4165`→`6bc60d69d`；S6 规范回填 `1042ce592` 已提交；是否收口由 Lead/验收决定）”：S1 泛型函数、S2 泛型 struct、S3 泛型 impl/方法（含 trait 静态分派）、S4 泛型 enum/构造/`match`、S5 约束 `T: Copy/Send/Sync`（`E-TRAIT-BOUND`）+ 预算；附可运行示例 `a=41 sz=16`，实测派生例 `first=40 sum=42 maybe=38`、`dup::<i64>(7i64)`/`dup::<bool>(true)`→`a=7 b=true`、`dup::<String>`→`E-TRAIT-BOUND`；缺 turbofish/arity/预算/属性等失败语义；§12 同口径；③附录 B：`#[test]` ✅ 函数级、拆 `#![no_std]` ⬜；附录 C：`mem_replace`/`mem_swap`、`c"..."`/`fmt::write`/`log` 标 ⬜、指向 19 生成清单；附录 D：用户泛型状态；12A 与其余正文不改。
- **HTML 重建（2027-01-01 14:08:15；同日 S1–S5 状态更新后重建）**：`python docs/manual/build_html.py` → 桌面 `C:\Users\20823\Desktop\Man语言-零基础教程.html` **284,494 B / SHA256 `053880d1e0b76a7ad576e38448d942de1067327e859da3d4787494a027eb557c`**；对应 md 123,826 B。14:05:03 初版 281,474/`e40ce0eb…`（S1/S2 时点）已被覆盖（文本留在提交 `a71746f3e` 的 md 中；桌面 HTML 仅保留当前版）。旧 v0.3.3 263,565/`ae773781…` 与历史 28 份归档保留（不删）；**v0.3.4 尚未归档/未独立复核**（本轮只重建桌面 HTML；不宣称归档 28/28 含 v0.3.4）。
- **校验（2027-01-01 14:08；现有 lanc；`-v034` 证据已按最终版刷新）**：`manual-verify` **34/34**；`manual-tutorial-check` **PASS（13/13 完整块；原 11）**；`manual-fragments-check` **0 failed**（fences 128；complete-main=13；blocks 64；fragments 39；planned-fragment 3）；`manual-fragments-verify` **28/28**（self 19+template 1+non-code 8）；证据 `docs/l9.5/gl-05-*-2027-01-01-v034.json`（4 份）。
- **完整清单生成页（B1 `776b242ba`；2027-01-01 14:08 重生成）**：`docs/manual/19-complete-list.md`（生成；勿手改）+ `19-complete-list.template.md` + `scripts/manual-index.ps1`（`-Sync`/`-CheckOnly`/`-JsonOut`）；抽取 18 §3.0/§5/§6/§7/§8 + 教程附录 A/D；计数 **27 关键字 / 30 属性行（27+11）/ 32 BI / 19 CLI 行 / 104 诊断码（S5 新增 `E-TRAIT-BOUND`）/ 21 概念**；校验含 `codes::ALL`↔18 §3.0 双向对照；证据 `docs/l9.5/gl-05-manual-index-2027-01-01.json`（`md_sha256=569c2c15…`）；B1 首版为 103 码时点，已随 S5 提交更新。
- **时点/漂移（已处理）**：14:05 观察到 b29 S5 WIP 未提交时 `diag.rs` 104 而 18 §3.0 仍 103 → `manual-index` 失败；随后 S5 `6bc60d69d` 提交、18 §3.0 同步 104；14:08 重生成后 `-CheckOnly` PASS（104/104，`E-TRAIT-BOUND` 入表）。当前无该漂移；`Once`/`SpinLock` 仍为 source-only types WARN（GL-07/03 范围，本线不改）；`contract-bi` 0 fail/1 warn/2 info（BI 32 概念索引 vs 源码 131 函数/33 类型）。
- **仍未做/不宣称**：GL-05 未关闭（GL-05/06/07=1/3，仅 GL-07 CLOSED F1）；参考手册 01–13 草稿见 §46；不宣称 clean/Gate-L 通过/1.0/已发布/只读能写代码已独立验证/真机/干净 VM/arm64；P0 不 waiver；L2；不代签/不预判。

## 46. 2027-01-01 manual-writer B3：参考手册 01–13 草稿 + 逐例运行校验（GL-05 未关闭）

> 触发：D515 并行车道；目标补 README §2 的 01–13 空骨架（“只读文档能写代码”判据的最大缺口）。**草稿 v0.1；未独立复核/未达“只读能写代码已证”**；只写 docs/`scripts/manual-*`；不改 core/18/CI；不关 GL-05/Gate/IR。

- **新增 13 章**：`01-安装与第一个程序.md`、`02-词法与语法.md`、`03-类型、布局与转换.md`、`04-所有权、借用与生命周期.md`、`05-失败语义与错误处理.md`、`06-unsafe、裸指针、汇编与中断.md`、`07-能力、MMIO、原子与共享状态.md`、`08-模块、包与可见性.md`、`09-字符串、容器、trait 与闭包.md`、`10-工具链.md`、`11-第一个UART驱动教程.md`、`12-系统子集与内核约束.md`、`13-从C-Rust迁移与常见坑.md`。每章含状态/✅🟡⬜、规则表、最小可运行例/预期、失败语义/常见坑、延伸；不把未实现写成可用（`mod`/`#![no_std]`/`Rc` 等明确 ⬜；GL-04b S1–S5 已落、S6 规范回填已提交，收口由 Lead/验收）。
- **校验**：新增 `scripts/manual-reference-check.ps1`：扫描 01–13 的 ```` ```man ```` 块（完整宿主程序；规划/负例/QEMU/片段用 ```` ```text ```` 不运行），逐块 `lanc --run` 要求 exit 0 并记录 stdout；**16/16 PASS**（13 章；宿主 lanc 14:05:50）；证据 `docs/l9.5/gl-05-reference-check-2027-01-01.json`。QEMU 示例（11 章）不重跑，引用 `gl-05-qemu-verify-2026-12-22.json`（8/8）；`lanc test` 示例为 `text`，由 `examples/16-tests.man`/`manual-verify` 覆盖。
- **同时修正**：`examples/09-string-format.man` 头注释 `formatted_len=20`→`34`（与 `examples.json` 期望/实测一致；`manual-verify` 仍 34/34）；`15` §15.7 状态注；README §2 表 01–13/15/19 状态与本节。
- **证据/边界**：16/16 只证明“宿主可运行块按当前 lanc 通过”；`text` 块（规划/负例/QEMU/片段）由既有证据/边界覆盖；不是“只读能写代码”独立验证，不是性能/全量门/clean；GL-05 未关闭（GL-05/06/07=1/3）；P0 GAP-03/07/25 OPEN；IR-83 OPEN。
- **请求/余项**：见 `docs/l9.5/parallel-docs-requests-2027-01-01.md`；未做：教程 v0.3.4 归档/独立复核、clean VM/真机、B10–B13 进教程、GL-04b 收口（Lead）、`Once`/`SpinLock` BI 归类（GL-07/Lead）。

## 47. 2027-01-01 manual-writer B5：OQ-U-06 const 泛型 v1 / OQ-U-05 位域 S1 / GL-04b S6 / B10–B13 同步（教程 v0.3.5、19、15；GL-05 未关闭）

> 触发：Lead B5 指令（D517 提交路径限定；只写 GL-05 文档；不关 GL-05/Gate；不称 clean）。快照 HEAD `97c272771`（Lead D516/D517 文档 `7096ba166` 不改变语义）；**OQ-U-05 S2+ 由 core-2 推进中**——本节按 **S1 已落、语义未实现** 写；若后续 S2+ 落地，以 core-2 最新提交/计划为准，不把未落语义写成可用。提交拆 B5-1/B5-2（`git commit --only -- <自己文件>`，提交后 `show --stat` 核对只含本线文件；见 §47 末）。

- **教程 v0.3.5（2027-01-01；md 141,746 B）**：新增 §8.4.1 **const 泛型 v1（OQ-U-06）**（`const N: usize`；Buffer/Arr/zeros/impl；`N` 参与类型身份、`N=0` 合法；显式实参/`+ - * / %`；示例 `len=4 sz=4 z0=0` 实测）；§2.8/§6.1 **位域 S1（OQ-U-05）**（语法 `field: u8 : N` + 基类型/位宽校验；语义未实现 → `E-UNSUPPORTED`；S2–S6 待做）；§8.4/§12 **GL-04b S6** 状态（`1042ce592`；GAP-05 仍 OPEN；收口由 Lead；未完成项列明）；新增 **§12B B10–B13 逐轮摘要**（非 B9；未重跑；不称 clean）；附录 D 增加 const 泛型/位域/B10–B13 行；完整块 13→14；12A 正文仅更新指针。
- **参考手册**：`03`（布局/位域 S1/const 泛型/失败语义）、`09` §9.5.1（const 泛型 v1 + 可运行示例）、`12`（系统子集/位域/const 泛型/B10–B13 指针）、`13`（迁移表）；`manual-reference-check` **17/17 PASS**（13 章；+const 泛型示例；宿主 `lanc --run`）；`gl-05-reference-check-2027-01-01.json` 更新。
- **15 §15.8（B10–B13 逐轮/边界）**：非 B9；B10 28/40 停、B11 6/40 停、B12 1/40 停、B13 40/40 收口 **clean 0/40**；B10–B12 未 clean；不新增/不扩大不变量；A57 拒/IR-83 OPEN、`vec_extend(v1,v2)` 保守拒、A59 codegen 修复、B13-R3/R11 评估不关 GL-04a/04c；§15.7 指针更新。
- **19 完整清单（本次重生成）**：**104 诊断码**（含 `E-MONO-BUDGET`/`E-TRAIT-BOUND`）+ 27 关键字/30 属性行/32 BI/19 CLI 行/23 概念（附录 D）+ **§7 特性状态快照**（GL-04b S6 / OQ-U-06 / OQ-U-05 S1 / B10–B13；手工摘要、非源码枚举；不写收口/不称 clean）；`manual-index -CheckOnly` PASS；证据 `gl-05-manual-index-2027-01-01.json` 更新；脚本/模板 104 计数保持。
- **校验（2027-01-01 14:22；`-v035` 证据）**：`manual-verify` **34/34**；`manual-tutorial-check` **14/14**（原 13）；`manual-fragments-check` **0 failed**（fences 130；complete-main 14；blocks 65；fragments 39；planned-fragment 3）；`manual-fragments-verify` **28/28**；`manual-reference-check` **17/17**；`manual-index -CheckOnly` **PASS**；`doc_budget` PASS；证据 `docs/l9.5/gl-05-*-2027-01-01-v035.json`（4 份）+ 参考/清单证据。
- **HTML 重建（2027-01-01 14:21:56）**：桌面 `Man语言-零基础教程.html` **315,055 B / SHA256 `8514dc627730de24a6a96794f6588044a7957a6ce312fbb32b38ca57e569780f`**；对应 md 141,746 B。v0.3.4 284,494/`053880d1…` 保留为历史（不删）；**v0.3.5 尚未归档/未独立复核**（归档后置）。
- **边界/不宣称**：B10–B13 仅按台账同步、**未重跑/未 verify/未独立复核**；OQ-U-05 仅 S1、语义未实现（S2–S6 待 core-2；GAP-28/GL-11a 仍开）；OQ-U-06 为 v1（限制见 §8.4.1）；GL-04b 是否收口由 Lead/验收；B14+ 未进本批；`Once`/`SpinLock` BI WARN 仍 OPEN（ISS-20270101-04；不改 03/18）；GL-05 未关闭（GL-05/06/07=1/3，仅 GL-07 CLOSED F1）；Gate-L NOT_PASSED；1.0 未完成；不称 clean/已发布/已证明；P0 不 waiver。
- **B5 提交（D517 协议）**：B5-1 `f2c86000f`（教程/参考手册/15/HTML/证据；`show --stat` 仅 11 个本线文件）；B5-2 为 19/README/盘点/请求（见 `git log --oneline -- docs/manual/README.md`）；未带入他人 staged 文件；若后续发现混入按 Lead 指示报告、不 reset/force。

## 48. 2027-01-01 manual-writer B8：OQ-U-05 位域 S1–S6 文档同步（教程 v0.3.6；03/12/13；15 §15.9；19 §7；GL-05 未关闭、位域未收口）

> 触发：Lead B8 指令（D517 提交路径限定；只写 GL-05 文档/证据；不关 GL-05/Gate；不称 clean）。**执行期间 core-2 相继落 S5 `b06e31aaa`（泛型/packed/align/边界；顺带修 ISS-20270101-07）与 S6 `2725a829d`（规范回填 05/06/22/19 + const 泛型参数作位宽 `N`/`8 - N`/`N + 5`；`bitfields` 14 tests）**；最终按 **S1–S6 已落、未收口** 写（S1 `516ed13f8`、S2 `d26385267`、S3/S4 `7919f8d69`、S5 `b06e31aaa`、S6 `2725a829d`），明确 **GAP-28/GL-11a 仍开、GL-05 未关、不能写成全部位域已完成/已收口**。快照 HEAD `2725a829d`（2027-01-01 14:36:54）；用户 D519：B7 试用材料仅草稿、不激活/不公开/不邀请，COMMON-01-4 仍 ⬜。

- **教程 v0.3.6（2027-01-01 14:38；md 148,034 B / SHA256 `7606bea789eb9f5c08ff673db9ebd900d9486bbdc987315a722649675400c5bc`）**：§2.8/§6.1 位域更新为 **S1–S6**：声明/宽度（含量表达式与 const 泛型参数作位宽）、LSB 同单元打包/新单元规则、`size_of`/`align_of`、`packed`/`align`、泛型 struct/`impl`、const 泛型位宽实例；构造打包、读 `(U>>off)&mask`、写 RMW 保兄弟位域、截断、复合赋值（按基类型运算）、方法/嵌套/数组/引用/`Box`/模式；显式拒绝 `offset_of`、`&s.f`/`&mut s.f`、未初始化直接写、`const`/`static`/`const fn` 构造、`Volatile`/`Mmio`/`Cap<Mmio>` 含位域；**§6.1 新增完整位域示例**（当前 `lanc --run` 实测 `a=2 b=31 c=12 d=2748 ga=7 gb=31 size=4 wz=1`、退出码 0）与逐项解释；§12/§13.10/附录 D/版本记录同步；完整块 **14→15**。**未改 §12B/12A 正文与 GL-04b 既有内容。**
- **参考手册**：`03`（类型表加位域行；§3.3 位域 S1–S6 + 边界；新增可运行 `man` 位域示例与预期输出；失败语义/常见坑）、`12`（子集表/常见坑）、`13`（迁移表）；`manual-reference-check` **18/18 PASS**（13 章；`gl-05-reference-check-2027-01-01.json` 更新；17→18）。
- **15 §15.9（本次新增）**：位域边界（用户可依赖行为 / 明确拒绝 / 未做；不新增/不扩大不变量）；§15.7 快照与手册入口更新为 S1–S6/14 tests/v0.3.6。
- **19 完整清单（本次重生成）**：`22,159 chars` / `md_sha256=699a89dd5b1d25dd4649ed2be1e8bbe1c51cb9272ce89df973e02315decf443e`；计数不变（27 关键字/30 属性行/32 BI/19 CLI 行/**104 诊断码**/23 概念）；**§7 特性快照**：OQ-U-05 → S1–S6 已落、未收口（S6 `2725a829d` 规范回填 + const 泛型位宽；`bitfields` 14 tests；`volatile_field` 2 tests；GAP-28/GL-11a 仍开）；`manual-index -CheckOnly` **PASS**；证据 `gl-05-manual-index-2027-01-01.json`（`source_commit=2725a829d`）。
- **校验（2027-01-01 14:38；`-v036` 证据）**：`manual-verify` **34/34**；`manual-tutorial-check` **15/15**（原 14）；`manual-fragments-check` **0 failed**（fences 132；complete-main 15；blocks 66；fragments 39；planned 3）；`manual-fragments-verify` **28/28**；`manual-reference-check` **18/18**（原 17）；`manual-index -CheckOnly` **PASS**；`doc_budget` PASS。证据：`docs/l9.5/gl-05-*-2027-01-01-v036.json`（4 份）+ `gl-05-reference-check-2027-01-01.json` + `gl-05-manual-index-2027-01-01.json`（旧 `-v034`/`-v035` 保留）。
- **HTML 重建（2027-01-01 14:38:17）**：桌面 `Man语言-零基础教程.html` **328,928 B / SHA256 `b86f93cc2892dea20dcf5c3fd3df179a0a0c13835dd81a1a17f79aeb9c200b82`**；对应 md 148,034 B。v0.3.5（315,055 B/`8514dc62…`@14:21:56）保留为历史；**v0.3.6 尚未归档/未独立复核**。
- **边界/不宣称**：OQ-U-05 **S1–S6 已落但未收口**——未做/未收口：与 C 位域布局交叉验证、真实 MMIO 驱动回归、`const fn` 中位域读写、`const`/`static` 位域结构体初始化（v1 显式拒绝）、最终验证/独立复核；**GAP-28/GL-11a 仍 OPEN、GL-05 未关闭**；`bitfields` 14 tests/`volatile_field` 2 tests 为 core-2 提交证据（本线只跑手册 `lanc` 示例/脚本，未重跑 cargo/未独立复核）；B7 仅草稿（D519 不激活/不公开/不邀请）；COMMON-01-4 仍 ⬜；**本线未改 common-01 文件**（B6 evidence/trial kit 中“GL-05 文档仍 S1 快照”在 B8 后已过时；需 Lead 授权后一行同步）；未改源码/状态/Gate/许可/CI；不称 clean/1.0/已发布。
- **B8 提交（D517 协议）**：本次提交（`git log --oneline -- docs/manual/README.md`）；`git show --stat` 核对仅本线文件；未带入他人 staged 文件（`gl-05-qemu-verify-2026-12-22.json` 等他人改动/旧 untracked 证据未纳入）。
