# Man 语言开发 · 交接文档（新窗口第一读）

> **▶ 当前（2026-12-16 第 195 轮已收口；项目 53/60；续期 50→60 剩 7 轮；目标第 3/10 轮已执行；下一轮第 196 轮 = 54/60、目标第 4/10）**：剩余 P0 = GAP-03/07/25；**CI 矩阵首次全绿**：run `49785271602`（commit `1809dab`）Windows + Ubuntu 两个 job 都 success（Windows Tests 5m06s、1255 项全过）；关键链：checkout v6.0.3（SHA-256）→ 完整 LLVM 23.1.7（choco 缺 llvm-as/llvm-dwarfdump）→ tar.xz；release 此前成功更新 dev-latest Linux full（LLVM 版本 caveat 仍在）；证据 `docs/l9.5/ci-runs-2026-12-16.md`；本地 1255 绿 / 门后孤儿 0；代码基线 `b2c8057`（194–195 轮只改 workflows+文档）。下一项：固定 `rust-toolchain` 1.100.1、release 固定 LLVM 23.1.7 + 强制 doctor；然后回待修清单。滚动交接清单 `C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`，已加入恢复清单）。**2026-12-16 用户说“继续”：额度续期 40→50；第 182 轮收口审计见 `docs/l9.5/final-audit-2026-12-16.md`；Gate-L 未过、无发布。** **2026-12-16 用户指示：先不交接；桌面交接文档改为滚动“进度+下一步”，每轮结束直接覆盖；然后继续。当前第 185 轮进行中（项目 43/50）；滚动交接清单 `C:\Users\20823\Desktop\Man交接清单-第184轮.md`（镜像 `workspace/planning/`）；goal 处于 paused（模型不能自行 resume，需用户恢复自动轮次；本轮手动继续）。**
>
> **GL-05 教程/清单（2026-12-15 用户要求）**：`docs/manual/00-零基础教程.md` **v0.2.1** 维护源；**桌面只保留 HTML：`C:\Users\20823\Desktop\Man语言-零基础教程.html`（用户已删桌面 md；HTML 为直接使用版）**；维护时改仓库 md → 运行 `python docs/manual/build_html.py` 输出桌面 HTML。**手机适配（2026-12-15）**：≤900px 顶部粘性栏 + 抽屉目录（遮罩/关闭/Esc/点链接关）、`min-width:0` 防裁切、代码块/表格内部横向滚动、安全区 + 回到顶部；无外部资源，单文件可离线打开。**QQ/微信“文件预览”会剥 CSS/JS（白底/无目录/代码不排版），是内置预览器行为，不是文件坏；用系统浏览器/Chrome/Safari 打开正常；HTML 顶部 `.qqhint` 仅在样式被剥时显示提示。**v0.2 补 **预备课（完全零基础：电脑/CPU/内存/终端/编译/错误/硬件/串口/QEMU）**、**完整类型表**、**String/str/&str/Format 专章（回应“没有 string 类型？”：有 String/str，不是关键字）**、硬件零基础、FAQ、术语表；v0.1 已有 27 关键字/属性/BI-01..25/概念/诊断附录；**按“✅ 当前可用 / 🟡 部分 / ⬜ 1.0 规划”标注，不把规划当现状**；GL-05 已新增“完整清单 + 零基础教程 + 逐例校验”验收项；**v0.2.1 尚未逐例 CI 验证**；v0.2.1 修复 HTML **白色背景/浅色代码块**（去 CSS 变量依赖、html/body 内联深色、Pygments 改 monokai 并覆盖 .highlight）、目录错位、列表、代码双重转义；**HTML 代码块已改代码编辑器风格（顶部三点+Man/终端/文本标签）并用 ManLexer 语法高亮**；**代码字体修复：Pygments 输出无 `<code>`，原 `code` 字体规则不生效→落到 Courier 类字体；现直接设 `pre` 为 Consolas/Cascadia Mono 15.5px + antialias + 禁 ligature/合成粗体**。
>
> **规划核对（2026-12-15，D88 追加）**：三环清单/AGENTS/HANDOFF/manifest/17/22/19 已入 **GL-11 系统级语言补齐（D88）**：**当前开发即 1.0、不另设冻结/1.0 后版本；Man 只走系统级语言；应用语言可选甚至不考虑**；**NLL、编译期/静态/位域/const 泛型、系统服务 std（Box/HashMap/完整 std 子集 + async/事件循环）、真机/性能/独立验证、调试/测试/工具链直接进当前 1.0**；应用/UI/L10/通用宏/C++ ABI/动态加载不纳入系统核心；**不新建文件**，补在原 `待修清单 §0.0`、三环 `GL-11`、17/22/19；GAP-28..31（P1，当前 1.0 必过）；P0 仍 GAP-03/07/25；Gate-L 未过；语言侧仍按 GL-04c → GL-04d → GL-04a/b/e/f → GL-08 + GL-11 推进。
>
> **规划核对（2026-12-15）**：三环清单/AGENTS/HANDOFF/manifest 已入 **N 轨道**（Pure 09、N0–N4、D84；D86 修订为语言中立原生、Man 不强制应用）、**MR 轨道**（Pure 10、MR0–MR4、D85）、**CC 轨道**（Pure 11、CC0–CC3、D86；PCK/兼容等级/第三方移植）与 **UX 轨道**（Pure 12、UX0–UX3、D87；完全本地用户/权限、Owner 最高、权限可指定、Windows-like/可定制桌面；UX0/UX1 纳入 P4）。N/MR/CC/UX 都不阻塞 P1–P4 其余门槛、不改变 Gate-L/P0/语言轮次；语言侧仍按 GL-04c → GL-04d → GL-04a/b/e/f → GL-08。**桌面待修清单此前未列 N/MR/CC/UX 轨道，本轮已补核对记录。**
>
> **轮末孤儿清理（2026-12-15 用户要求，强制）**：每轮结束必须清理测试产生的孤儿进程（`a.out`/`lanc`/QEMU/测试 harness/后台脚本等），否则 CPU 持续上涨；规则已写入四仓库 `AGENTS.md`。此前发现并清理 **10 个孤儿 `a.out`**（`%TEMP%\lanc-*`、`C:\tmp\man-temp-r164\lanc-*`，父进程已死、CPU 数百至数千秒）；**第 166 轮门后复核发现 3 个孤儿 `a.out`**（PID 33532/30376/8176，`%TEMP%\lanc-4912/31380/21844\a.out`，父进程已死），按 PID 清理；清理后候选 0；**第 167 轮门后复核发现 1 个孤儿 `a.out`**（PID 9596，父进程 14840 已退出，`%TEMP%\lanc-14840\a.out`），按 PID 清理；**第 168 轮门后复核发现 3 个孤儿 `a.out`**（PID 32440/12672/34196，父进程 33920/10372/27120 已退出，`%TEMP%\lanc-*\a.out`），按 PID 清理；**第 169 轮首轮门（clippy 失败）后发现 3 个**（PID 38140/23516/38844，父进程 9420/36500/35164 已退出），重跑门后 **3 个**（PID 36240/12404/10216，父进程 29284/35476/30508 已退出），按 PID 清理；**第 170 轮门后 3 个**（PID 33352/35632/38764，父进程 24756/32680/30208 已退出），按 PID 清理；**第 171 轮门后 3 个**（PID 11472/30976/15892，父进程 28932/36780/38180 已退出），按 PID 清理；**第 172 轮门后 3 个**（PID 19424/12060/33088，父进程 9896/37536/27428 已退出），按 PID 清理；**第 173 轮门后 3 个**（PID 37908/23520/37988，父进程 23340/37744/19092 已退出），按 PID 清理；**第 174 轮门后 3 个**（PID 2888/35124/34740，父进程 30208/35320/10444 已退出），按 PID 清理；**第 175 轮门后 1 个**（PID 34396，父进程 34584 已退出），按 PID 清理；**第 176 轮门后 3 个**（PID 33432/36136/31624，父进程 22240/35096/22488 已退出），按 PID 清理；**第 177 轮首次门（clippy 失败）后 3 个**（PID 18124/14420/34836，父进程 37672/13712/34464 已退出）、**重跑门后 3 个**（PID 36300/37544/25020，父进程 3064/32340/35052 已退出），按 PID 清理；**第 178 轮门后 3 个**（PID 36120/34260/780，父进程 4700/33532/30064 已退出），按 PID 清理；**第 179 轮门后 3 个**（PID 3744/38028/34260，父进程 38140/26820/37088 已退出），按 PID 清理；**第 180 轮首次门（测试失败）后 3 个**（PID 2524/32800/36768，父进程 34240/38168/34488 已退出）、**重跑门后 3 个**（PID 36024/13624/24500，父进程 32612/14768/36320 已退出），按 PID 清理；**第 181 轮门后 2 个**（PID 30132/14344，父进程 13420/14808 已退出），按 PID 清理；**第 182 轮门后 3 个**（PID 32132/27784/26892，父进程 28356/12548/4824 已退出），按 PID 清理；**第 183 轮门后 1 个**（PID 27164，父进程 30868 已退出），按 PID 清理；**第 184 轮门后 1 个**（PID 27448，父进程 17480 已退出），按 PID 清理；**第 185 轮门后 3 个**（PID 8448/22324/34936，父进程 1540/556/29948 已退出），按 PID 清理；**第 186 轮门后 3 个**（PID 28572/29552/32208，父进程 35352/26744/13216 已退出），按 PID 清理；**第 187 轮门后 3 个**（PID 36164/13416/37332，父进程 18964/29456/26840 已退出），按 PID 清理；**第 188 轮门期间 3 个**（PID 34280/32756/35764，父进程 37188/36180/3532 已退出；34280 占用输出致第一次门失败），按 PID 清理后重跑；**重跑后 3 个**（PID 23692/33516/14396，父进程 16476/19520/7360 已退出），按 PID 清理；清理后精确名/临时路径候选 0；**第 189 轮根因已定位并修复**：3 个 `a.out` 来自 `checks.rs` 的 3 个 trap 测试（`slice_out_of_bounds_traps_instead_of_wrong_value`/`vec_get_out_of_bounds_traps`/`vec_pop_on_empty_traps`）只 kill `lanc`、未杀其子进程 `a.out`（panic 死循环）；新增 `spawn_run`（Unix 独立进程组）+ `kill_process_tree`（Windows `taskkill /T`；Unix 杀组）整树清理；复跑 3 个 trap 测试后候选 0；**第 189 轮全门后候选 0（首次不再出现 3 个 `a.out`）**；**未清理 = 本轮未完成，不得开下一轮**。
>
> 上次窗口（第 163 轮）交接清单：`C:\Users\20823\Desktop\Man交接清单-第163轮.md`（历史）。
>
> 最后更新 **2026-12-16 第 186 轮**（目标第 2/10 轮；按待修清单补 `evaluate` 成员/下标路径；**1244 条测试** / 诊断码 99 不变；桌面滚动交接清单每轮覆盖）。
> 开工顺序：**本文件 → `AGENTS.md` → `status/manifest.json` → `KNOWN_PITFALLS.md` → 桌面 `C:\Users\20823\Desktop\Man语言-待修清单.md`
> → 规范 `C:\Users\20823\Desktop\Man语言设计文档\README.md`**。
> 本文件是「当前真相」；`21-实测记录（第5轮）.md` 是历史实测；旧 `新语言设计路径.md` 只是历史基线。
---

## 0. 一句话现状（2026-12-16，第 183 轮；用户“继续”续期 40→50）

- **代码基线见 `status/manifest.json` 的 `commit`**（第 193 轮：`assert(cond)` 内建 BI-26——条件 bool、假走 panic（有定义失败）；`#[test]` 可用；新增回归 2；门后孤儿 0；conformance 13 / 探针 8 / 文法 4；诊断码 99 不变）；**第 194–195 轮只改 `.github/workflows/*` + 文档/状态，未改代码/测试**；**文档基线见 `docs_commit`**。最新提交见 `git log -1`。工作树**干净**，已推送（`HEAD == origin/main`），`workspace/` 镜像 `-Check` 通过。
- **`scripts\check.cmd` exit 0 / 1255 条测试**（2026-12-16 第 193 轮；含第 168 轮并行 `9a65479` 的 3 条 `@{}` P0 回归；H1/H2/H3 长跑是 `#[ignore]`/脚本，不计入门内数）。**当前值只认 `status/manifest.json` + 本文件**，不要从 21 章历史数字猜。
- **Gate-L 未过**：**GAP-01/GAP-02/GAP-18 已关闭**；**GAP-03/07/25 仍是剩余 P0**（GAP-03 部分：第 142–158 轮 + 第 163 轮跨架构原子序指令证据；**GAP-07 部分：第 157 轮**；**GAP-25 部分：第 159–172 轮**）；**GL-04a/c/d 部分，GL-04b/e/f、GL-05/06/07/08、GL-09、GL-10、GL-01 未完成（GL-01 部分红）**；COMMON-01 未签核。**GL-08/09/10 未过，不写编辑器/Pure 代码（D72 严格串行）；R2/R3 开仓前补独立 status/manifest（三环清单 §0.2）。**
- **GAP-02 已关闭（第 138 轮，P0）**：按块数据流 + join 并集 + 不动点；投影读写 provenance-lite；枚举 tag/payload 读；`asm!` 输入/输出；编译器临时借用语句作用域。反例集 `crates/lanc/tests/borrow_soundness.rs` **42 例（38 负例 + 4 正例）**。`noalias`/`nonnull`/`dereferenceable` **仍默认关**（`--param-attrs=on` 实验性，等独立复核/基准）。关闭范围=安全子集；嵌套引用只映射一层、引用重绑定被 `E-ASSIGN-IMMUTABLE` 拒绝、`scope` 恒 0（详见 22 章 §5）。
- **GAP-01 已关闭（第 133 轮，P0）**：返回引用 `E-BORROW-ESCAPE`（保守拒绝所有返回引用）、引用算术 `E-REF-ARITH`、负移位 trap、返回型 panic handler `E-PANIC-HANDLER-RET`、越界既有检查；诊断码 84→**87**。
- **GAP-18 已关闭（P1，第 141 轮）**：`cld`、x86_64 裸机 `-mno-red-zone`、freestanding `--kernel-only` 符号/动态依赖审计（`llvm-nm -u` 空、无 NEEDED/.dynamic；x86_64+i386；`crates/lanc/tests/symbols.rs`）、`_start` 打开 CR4.OSFXSR/OSXMMEXCPT、ISR 用 `fxsave`/`fxrstor` 保存 x87/XMM（含 r12/ebx；帧偏移 x64 88/96、i386 28/32）。**第 141 轮修 P0**：FXSAVE 区地址错位（保存/恢复相差 512B = 假恢复）；新增 QEMU 浮点往返 `crates/lanc/tests/fp_context.rs`（串口 `BLSHOD`），IR 回归锁"先 sub 再记地址 + fxsave/fxrstor 同寄存器"（x86_64+i386）。契约见 12 章 §12.3.5.1（第 148 轮同步：软件 `int` 嵌套与 `sti` 已实测；硬件中断嵌套/PIC 优先级仍未验证）。
- **GAP-03 部分（P0，第 142–158 轮 + 第 163 轮跨架构原子序，未关闭）**：第 142 轮 ISR 静态检查进 `l-mir` verify——ISR-6 返回类型（`E-ISR-RET`）、ISR-1/2 签名引用/切片（`E-ISR-REF-SIGNATURE`）、ISR-3 调用图分配（`E-ISR-ALLOC`，复用 `no_alloc` 不动点）；原子序证据 `crates/lanc/tests/atomics.rs`（IR 5 档 + x86-64 指令：无 lfence/sfence、fence(4)=`lock orl`）。**第 143 轮**：ISR-7 非原子 `static mut`（`E-ISR-STATIC-MUT`，含调用图；Atomic/只读 static 放行，直接访问的函数带 `#[unsafe(reason = "...")]` 可显式豁免）+ QEMU ISR/主上下文共享测试 `crates/lanc/tests/isr_shared.rs`（软件 `int 0x80`：发布-获取 + 原子 RMW 计数，串口 `BLSOD`，**单核非 SMP**）。**第 144 轮**：R-09 原子指针对齐——非静态已知对齐的原子指针运行期检查（不对齐 → panic），静态全局免查；QEMU `misaligned_atomic_pointer_traps_at_runtime` + IR `atomic_alignment_is_checked_only_for_pointer_arguments`。**第 145 轮**：`#[repr(align(N))]` < 自然对齐 → `E-ATTR-VALUE`；15 条并发规则负例（内存序/指针类型/值宽度/参数个数/fence 类型）全部拒绝。**第 146 轮**：BAR-3——普通 `asm!` 默认 `~{memory}`（`pure`/`nomem` 除外；`clobber("memory")` 接受，与 pure/nomem 冲突 → `E-ASM-OPTION`）；A-04 DCE 不删原子/volatile 的 IR 回归。**第 147 轮**：`Send`/`Sync` 自动推导（`l-types` `is_send`/`is_sync`，SS-1..SS-8）+ 不可变 `static` 必须 `Sync`（`E-STATIC-NOT-SYNC`）；诊断码 92。**第 148 轮**：ISR-9——ISR 调用图碰任何可变静态状态（含 Atomic）而 handler 无 `#[unsafe(reason = "...")]` → `E-ISR-REASON`（诊断码 93）；parser 支持属性叠写（`#[unsafe(reason)]` + `#[interrupt]`）；QEMU `isr_async.rs`：PIT/PIC 异步 IRQ + irqsave 临界区（`BLSACNRD`）+ 嵌套 ISR GP/XMM 保持（`BLIOD`）。**第 149 轮**：`#[interrupt]` 仅 x86 目标（非 x86 → `E-ISR-TARGET`，修跨目标错发 x86 桩；诊断码 94）；12 章 §12.3.5.1 同步 `sti`/嵌套现状。**第 150 轮**：`CriticalSection` 令牌/RAII 进语言——`critical_section_enter()` 返回隐藏不可伪造令牌（非 Copy/非 Send/非 Sync），析构 `popfq` 恢复先前 IF（嵌套安全）；QEMU `BLSAFRNQD` + IR/负例；`let _cs` 的 `_` 前缀不再报未使用。**第 151 轮**：`#[blocking]` 属性 + ISR-4 阻塞调用图（`E-ISR-BLOCKING`）+ ISR-8 禁止在 ISR 内创建 `CriticalSection` 令牌（`E-ISR-CS`）；顺带修 `CriticalSection` 析构被误当分配（`E-ISR-ALLOC` 误报、`#[no_alloc]` 可用令牌）；诊断码 96。**第 152 轮**：SYN-3 第一刀——`Shared<T>` 令牌门控（`TyData::Shared`；`shared_new`/`shared_read`/`shared_write`；第二参必须 `&CriticalSection`，否则 `E-TYPE-MISMATCH`；v1 标量 T；非 Copy→`E-USE-AFTER-MOVE`；`drop`→`E-DROP-CAP`；`static` 初值→`E-UNSUPPORTED`；QEMU `shared.rs` 串口 `BLV`；矩阵 26/26）。**第 153 轮**：SYN-2/SYN-3 收口 + GL-04a 补齐——`CriticalSection` 类型可命名（`&CriticalSection` 参数/返回/字段，helper 可持令牌）；防伪造（未初始化 `let`/`const`/`static`/返回 `&CriticalSection` 均拒绝）；聚合/容器 move 补齐（`[s,s]`/`[cs,cs]`/`H(cs)`/`vec_push(v,s)` 后源不可再用 → `E-USE-AFTER-MOVE`/`E-DOUBLE-DROP`；旧行为 String 聚合双 free、令牌可复制）；BI-24（24 条内建名）。**第 154 轮**：ISR-4/ISR-8 收口 + `#[no_alloc]` 补齐——ISR 调用图内禁止间接调用（fn 指针/`dyn`/闭包）→ 新码 `E-ISR-INDIRECT`（诊断码 97）；`#[no_alloc]` 也拒间接调用（`E-UNSUPPORTED`）；实测旧行为 ISR 经 fn 指针调分配/阻塞函数 exit 0 已修。**第 155 轮**：`Shared<T>` 放宽到 Copy 纯数据 T（标量/裸指针/Copy 结构体/数组/元组；整值 volatile load/store，IR `load/store volatile %struct.0`、`[2 x i64]`；非 Copy/引用/令牌载荷仍 `E-UNSUPPORTED`；QEMU `Pair` `BLV`）。**第 156 轮**：SYN-2 收口——`CriticalSection` 临界区内效果检查（`E-CS-EFFECT`，诊断码 98）：令牌持有期间禁止分配/释放（`format`/`vec_push`/`drop(String)` 等）、`print`/`kprint`、`#[blocking]`（含经调用链）、未知外部（库函数/extern 声明/间接调用）；`drop(cs)` 后解除；owned 令牌参数入口即持有。**第 158 轮**：ISR/`#[no_alloc]` 调静态不可分析外部调用（库函数 `Callee::Lib` / 无函数体 `extern "C"` 声明）→ `E-ISR-EXTERN`（诊断码 99）/`E-UNSUPPORTED`；`l-mir` 新增 `unknown_external_usage`（不动点）+ `no_alloc_unknown_external_violations`；回归 `isr_and_no_alloc_reject_unknown_external_calls`。**仍缺**：线程/跨上下文 API、`SpinLock`/`Mutex`/`Once`、happens-before 借用、可睡 `Mutex`/优先级/锁序死锁、QEMU SMP/litmus、非 x86 ISR、`Shared` 引用/非 Copy T 与 `static` Shared、字段级/部分 move、循环/跨函数令牌精确建模。
- **GAP-07 部分（P0，第 157 轮第一刀，未关闭）**：`cap_from_mmio`/`cap_mmio_read`/`cap_mmio_write` 进 03/18 内建名 **BI-25**（内建名 25 条；`Mmio<T>` 在 BI-11）；`lanc audit unsafe` 扩展为同时审计 `cap_from_mmio` 构造点与 `unsafe fn`（缺 `#[unsafe(reason)]` 失败；`audit.rs` 表达式遍历统计构造点）；Cap 反伪造/反复制——`TyData::Cap` `needs_drop=true` 仅 move 追踪（`drop_glue_allocs` 不算分配）→ `[cap,cap]`/`take(cap);take(cap)`/含 Cap 结构体复制 → `E-USE-AFTER-MOVE`；`TypeTable::contains_cap` → 未初始化 Cap/含 Cap 聚合、`static`/`static mut`/`const` 含 Cap → `E-UNSUPPORTED`。回归 `cap_forgery_and_duplication_are_rejected`（7 负例 + 正例）+ `audit_covers_cap_construction_and_unsafe_fn`；`docs/l3/kernel-unsafe-policy.md` 同步。**仍缺**：撤销/派生、`UserPtr`/`UserSlice`、MMIO 解映射、在途 DMA/任务重启、跨包域检查/链接分节/页表隔离、`&Mmio` 共享访问。
- **GAP-25 部分（P0，第 159–172 轮十三刀，未关闭）**：`crates/lanc/tests/conformance.rs` 常驻 **13 测试**（含 211 例系统分组）；`miscompile_probes.rs` 探针 **8 测试**（含失败编译归档 10 例）；`crates/l-frontend/tests/grammar_contract.rs` 文法契约 **4 测试**（含 26 条样本 + 05 同步）：语义**正例 100 例 × `-O0/-O1/-O2/-O3/-Os` 五档**（500 次运行；stdout/退出码/五优化级一致）、**负例 111 例**预期诊断码（≥200 规模达标）、**Man↔C 差分 smoke 6 例退出码 + 2 例 stdout**、**IR/MIR 确定性**、**宿主 exe 可复现**（Windows `-Wl,/Brepro`；**第 165 轮起 `-g` 也可复现**）、**freestanding 内核镜像 + `--kernel-only` ELF 可复现**、**7 target × 五档 IR smoke**、**QEMU 目标机运行（3 target × `-O0/-O2`，第 167 轮）**；**第 161 轮**：数组越界检查 place 路径补漏（P0，已修 + QEMU/MIR 回归）；**第 163 轮**：错编译探针集（`miscompile_probes.rs`）、`-g` 不可复现定位、带参方法/bool 插值 2 个 P0；**第 164 轮**：conformance 扩量 + 探针 P0-20/21（`miscompile_probes.rs` 7 测试；P0-24 由 `l-mir/tests/verify.rs` 回归覆盖）+ 2 个 P0（f32↔f64 `as` 非法 bitcast、重复结构体字段未拒绝）；**第 165 轮**：Windows 宿主 `-g` 可复现（`/debug:none` + `/debug:dwarf`；不产 PDB、保留 DWARF）；**第 166 轮**：证据脚本 `scripts/conformance-report.ps1` + 报告 `docs/l9.5/conformance-report.json`（12 测试 / 100 正 + 111 负 / 探针 7）、H2 stdout 差分 2 例、跨目标五档；**第 167 轮**：QEMU 目标机运行（aarch64/riscv64/riscv32 × `-O0/-O2`，6 次串口计算断言；`target_runs=6`）；**第 168 轮**：失败最小化归档（`tests/regressions/` 10 例 + 归档测试；探针 7→8；`regression_cases=10`）；**第 169 轮**：机器可读文法（`docs/spec/man-grammar.ebnf` 64 规则）+ 判定规则（`docs/spec/grammar-decisions.json` 12 决策/11 优先级）+ 契约测试 2 个；**第 170 轮**：26 条 parser 代表样本（`docs/spec/grammar-samples.json`）+ 05 §4.1.1 回填 + extern 声明返回类型修复；契约测试 4 个；**第 171 轮**：conformance 系统分组（9 类 / 211 例 / `min_total` 全过；`docs/l9.5/conformance-groups.json`）；**第 172 轮**：Linux/ELF 目标产物 clean rebuild 哈希一致 + Alpine quick smoke（`scripts/linux-elf-repro.ps1` / `docs/l9.5/linux-elf-repro.json`）；计划 `docs/l9.5/gap-25-compiler-correctness-plan.md`。**仍缺**：parser 与机器文法完整等价性验证（现有 26 条代表样本，非证明）、Linux 宿主原生全量构建/测试、真机运行、CI 实跑、证据进 CI。
- **待修清单推进（第 162 轮，按用户“先修复待修清单里的任务”）**：① **`dist/package.sh` Linux 实测**（QEMU+Alpine，`SKIP_BUILD=1`，**28/28 断言 PASS**）——tarball/SHA256SUMS/manifest `jq`/解包/`bin/lanc` 可执行/`--version`/`--check`/`install.sh` 可执行 + **`install.sh --prefix` 安装→运行→`--uninstall` 全链路**；修 `package.sh` 未保证 `bin/lanc` 可执行（加 `chmod 755`）；证据 `docs/l7/linux-package-sh-smoke-2026-12-15.md`；脚本 `scripts/linux-package-smoke.ps1`（含 BOM；PS5.1 无 BOM UTF-8 中文注释吞行本轮踩到）；边界：slim 包、guest 无 LLVM（`LLVM 未找到` 预期）、Linux 全量测试/构建未验。② **`lanc dap` 标量局部变量/参数**（GAP-24 部分）——`-g` 发 `DILocalVariable`/`DIBasicType` + `llvm.dbg.declare`（参数+用户 `let`，只标量；聚合/指针/字符串不发），LLVM 出 `DW_OP_fbreg`（-O0，frame base RSP）；`dap.rs` 解析 `.debug_info`、`scopes` 加 Locals(ref=2)、`variables` 读 `RSP/RBP+off`；可见性按声明行（参数入口、局部声明行之后、同名取最大）；顺手修 `parse_functions` 的 `DW_TAG_` 匹配 bug；证据 `docs/l6/dap-locals-2026-12-15.md`；单元 3 条 + `checks.rs::debug_info_emits_scalar_and_string_locals` + `dap_shows_scalar_locals_and_params_at_breakpoint`（端到端 a=3,b=4,c=7 → next → d=14，约 5s）；仍缺聚合变量/`evaluate`/词法块隐藏/`pause`/多帧/CFI/跨平台/裸机。③ **L7d 剩余核对闭环**（aarch64/riscv QEMU、thumbv8m/wasm32、UEFI OVMF、Linux 宿主+安装+打包）；剩 Linux 全量测试/构建。**待修清单剩余**：DAP 余下边界、CI 实跑、§18.8（VM/容器/arm64/网络隔离）、UEFI 服务表/驱动、Linux 全量测试/构建。
- **P0 修复 #2（第 161 轮，GAP-01 关闭后补漏 / GAP-25 错编译回归首例）**：数组运行期越界检查只插在 `lower_expr` 的 Index 分支；`return a[i]`、`a[i] = v`、`g(a[i])` 经 `try_place` 直接取地址 → **静默越界**（读错值/写坏内存）。修：`try_place` 数组 Index 分支补 `check_array_bounds`；并新增 `lower_array_index` 让下标**只求值一次**（否则 `a[next()] += 1` 的 `next()` 调两次——`compound_assignment_evaluates_the_place_once` 抓到后修复）；回归 `array_bounds_check_is_not_bypassed_in_place_paths`（MIR `lt`+`switch`+`panic()`，3 路径）+ `place_path_index_out_of_bounds_panics`（QEMU 3 内核，越界 panic `P`）。**GAP-01 仍关闭（已修复），但记录为关闭后补漏**；GAP-25 错编译/安全回归首例。
- **P0 修复 #3（第 163 轮）：带接收者的方法 + 额外参数类型错位**（`crates/l-hir/src/resolve.rs::build_fn`）：`fn add(&self, k: i64)` 的 `k` 被当成 `&Self`（接收者分支未消费 `param_types[0]`）→ `p.add(4i64)` 报 `E-TYPE-MISMATCH`“方法实参需要 `&P`，却得到 `i64`”；无参方法正常，所以 D65/D67 测试漏掉。修：`let _ = ty_iter.next()`；回归 `checks.rs::methods_with_receiver_and_parameters_are_typed_correctly`（固有 `&self`/`&mut self`/`self` + trait 静态 + `&dyn`；错类型/错个数仍报错）+ conformance `struct_method_args`。
- **P0 修复 #4（第 163 轮）：bool 变量插值 i8/i1**（`crates/l-codegen-llvm/src/emit.rs`）：bool 变量栈槽是 `i8`，`print`/`format` 的 bool 分支直接 `call ... i1 %v` → clang 报 `defined with type 'i8' but expected 'i1'`（语义层接受、代码生成拒绝 = P0；字面量 `true` 是 i1 所以没暴露）。修：`bool_to_i1`（`icmp ne i8 %v, 0`）；回归 `checks.rs::format_and_print_interpolate_bool_variables` + `miscompile_probes.rs::bool_variable_interpolation_probe` + conformance `bool_vars`。
- **P0 修复 #5（第 164 轮）：f32↔f64 的 `as` 发非法 `bitcast`**（`crates/l-codegen-llvm/src/emit.rs::int_bits`）：`int_bits` 漏 Float 分支，f32/f64 都按 64 位 → `f32 as f64`/`f64 as f32` 发 `bitcast float`/`bitcast double`，clang 拒绝（语义层接受、codegen 拒绝 = P0）。修：`TyData::Float { bits } => *bits`（`fpext`/`fptrunc`）；回归 `checks.rs::float_width_casts_emit_fpext_and_fptrunc` + conformance `f32_to_f64`/`f64_to_f32`。
- **P0 修复 #6（第 164 轮）：重复结构体字段未拒绝**（`crates/l-hir/src/resolve.rs::fill_struct_decl`）：`struct P { x: i64, x: i64 }` 通过 `--check`；修：`HashSet` 查重 → `E-RESOLVE-DUPLICATE`（跳过重复字段）；回归 `checks.rs::duplicate_struct_fields_are_rejected` + conformance `duplicate_struct_field`。
- **GAP-25 第 165 轮：Windows `-g` 宿主 exe 可复现**（`crates/lanc/src/main.rs`）：第 163 轮定位 `-g` 默认 CodeView/PDB 导致随机 RSDS GUID/时间戳；第 165 轮在 Windows 宿主 `-g` 构建时追加 `-Wl,/debug:none` 再 `-Wl,/debug:dwarf`（顺序敏感）→ 不产 PDB、保留 DWARF；回归 `conformance.rs::host_debug_executable_build_is_reproducible`（`-O0`/`-O2` 两次构建逐字节相同、含 `.debug_info`/`.debug_line`）+ 既有 DAP/debug info 回归仍绿；Linux 宿主 `-g` 未验。
- **GAP-25 第 166 轮：证据脚本 + H2 stdout 差分 + 跨目标五档**（`scripts/conformance-report.ps1`、`crates/lanc/tests/conformance.rs`）：脚本运行 conformance `--nocapture` + `miscompile_probes`，解析 5 个 `CONFORMANCE_INVENTORY` 行与测试结果，产出 `docs/l9.5/conformance-report.json`（commit / 12 测试 / 100 正 + 111 负 / 探针 7 / 耗时 / 源文件 SHA-256）；conformance 新增 `man_vs_c_stdout_differential_smoke`（2 例：循环和 `sum=4950 mod=1 ok=true`、递归阶乘和 `fact_sum=873 ok=true`；Man `-O0/-O2` 与 clang `-O0/-O2` 四路 stdout+退出码一致并等于手算期望）；跨目标从 `-O0/-O2` 扩到 `-O0/-O1/-O2/-O3/-Os`（7×5 IR）。**门后复核**：精确名/临时路径发现 3 个孤儿 `a.out`（PID 33532/30376/8176，`%TEMP%\lanc-4912/31380/21844\a.out`，父进程已死），按 PID 清理；清理后候选 0。
- **GAP-25 第 167 轮：目标机 QEMU 运行**（`crates/lanc/tests/conformance.rs`、`scripts/conformance-report.ps1`）：新增 `cross_target_runs_in_qemu_at_two_opt_levels`——aarch64-unknown-none / riscv64-unknown-none-elf / riscv32-unknown-none-elf × `-O0/-O2` 实跑同一计算程序（`sum_to(10)` 循环累加 + 写目标 UART；串口期望 `n`；6 次），缺 QEMU 时如实 skip、`target_runs=0`；报告脚本新增解析 `CONFORMANCE_INVENTORY target_runs` 并写入 JSON `target_machine_runs`。**门后复核**：发现 1 个孤儿 `a.out`（PID 9596，父进程 14840 已退出），按 PID 清理；清理后候选 0。**不是真机**；真机/CI/Linux 仍缺。
- **GAP-25 第 168 轮：失败最小化归档**（`crates/lanc/tests/regressions/`、`crates/lanc/tests/miscompile_probes.rs`）：新增 10 个最小 `.man` 复现（P0-23/26 值、P0-26 溢出 panic、P0-11 短路、P0-14/161 数组越界 place、P0-20 struct as、P0-21 Cap 复制、第 163 轮方法参数/bool 插值、第 164 轮 f32↔f64/重复字段）+ `minimized_regression_archive_stays_fixed` 常驻测试；运行级在 `-O0/-O2` 检查退出码/stdout，拒绝级检查诊断码；`README.md` 归档表与约定；探针 7→8 测试；`regression_cases=10`；证据报告 13 tests / 100.42s / `target_runs=6` / 探针 8 / `regression_cases=10`（`commit=fb3d212`）。
- **并行 P0（`9a65479`，非本轮归档改动；教程工作发现）**：`@{}` 必须恰好一个完整表达式——旧 `parse_expr_only` 不查尾随 token，`@{a += b}` 被解析成 `a`、静默丢 `+= b`（P0 静默错误）。修 `crates/l-frontend/src/parser.rs`（首尾 NL 跳过 + `p.at_end()`）；新增 parser 2 测试 + checks 1 测试；教程 3.2.1 同步；`cargo fmt` 由 `fb3d212` 补。**本轮门含这 3 条**，故测试总数 1220→**1224**（归档 +1，并行 +3）。
- **GAP-25 第 169 轮：机器可读文法 + 判定规则**（`docs/spec/man-grammar.ebnf`、`docs/spec/grammar-decisions.json`、`crates/l-frontend/tests/grammar_contract.rs`）：64 条 EBNF 规则（含 impl/trait/extern/for/闭包/dyn/fn 指针/切片）、12 条判定规则与 11 级优先级表；契约测试 2 个校验规则闭包（70 refs）、KEYWORDS 覆盖（27，`mod` 死关键字除外）、JSON 字段与关键优先级；`crates/l-frontend/Cargo.toml` 加 dev-dep `serde_json`；`05 §4.1` 加机器可读权威指针；报告脚本纳入 `grammar_contract` 套件；首轮门因 `doc_lazy_continuation` clippy 失败，改为普通段落注释后重跑通过；两批共 6 个孤儿 `a.out` 已按 PID 清理。**05 阅读版未全量回填、parser 与文法等价性未证**；GAP-25 未关闭。测试 1224→1226；全门 381.6s（6 分 22 秒）；conformance 13 测试 74.44s；探针 8 测试 3.89s；grammar 2 测试 0.99s；报告 13 / 71.22s / 探针 8 / grammar 2（rules=64/decisions=12/levels=11）/ wall 77.33s / commit 93ee37c（生成时 HEAD=并行教程 HTML 提交；代码提交 52e213f）。
- **GAP-25 第 170 轮：parser 代表样本 + 05 回填 + extern 声明修复**：`docs/spec/grammar-samples.json` 26 条（23 接受 / 3 拒绝；样本映射到规则）；`grammar_contract.rs` 新增样本执行 + 05 §4.1.1 逐字同步测试（共 4 测试，输出 `GRAMMAR_SAMPLES total=26 accept=23 reject=3`、`GRAMMAR_DOC_SYNC bytes=4634`）；**样本发现真 bug**：`parse_extern_block`/`parse_fn` 在块尾/文件尾省略返回类型时误把 `}`/EOF 当返回类型（`extern "C" { fn exit(code: i32) }` / `extern "C" fn exit(code: i32)` 解析失败），已修并补样本 G-S-09/G-S-10；G-S-26 锁定“非 extern 函数必须有函数体”；机器文法 `FnItem`/`ImplMethod` 同步收紧。`05 §4.1.1` 回填 64 规则并与机器文件逐字同步；旧编号块标为历史节选。**parser 完整等价性仍未证明（26 条样本为代表性证据）；系统分组仍缺**；GAP-25 未关闭。测试 1226→1228；全门 627.7s（10 分 28 秒）；conformance 13 测试 103.62s；探针 8 测试 3.74s；grammar 4 测试 0.16s；报告 13 / 97.15s / 探针 8 / grammar 4 / samples=26（23 接受/3 拒绝）/ rules=64 / decisions=12 / levels=11 / wall 103.55s / commit 750d018。
- **GAP-25 第 171 轮：conformance 系统分组**（`docs/l9.5/conformance-groups.json`、`crates/lanc/tests/conformance.rs`、`scripts/conformance-report.ps1`）：9 类前缀税则（capability/concurrency/borrow/abi/pattern/control/aggregate/tooling/type）；5 个套件各调用 `report_case_groups`，未匹配任一类别即失败并打印 `CONFORMANCE_GROUPS`；**211/211 分组**：capability=10、concurrency=38、borrow=19、abi=4、pattern=6、control=23、aggregate=36、tooling=19、type=56；`min_total` 全过；报告新增 `conformance_groups`（聚合、总数、min_total_met、ok）并把分组不完整视作失败；`lanc` 加 dev-dep `serde_json`。无新增测试函数（仍 **1228**）；全门 394.6s（6 分 35 秒）；conformance 13 测试 74.65s；探针 8 测试 4.07s；grammar 4 测试 0.15s；报告 13 / 68.68s / groups total=211（concurrency=38 等）/ min_total_met=true / 探针 8 / grammar 4 / wall 75.43s / commit 5233b8a；门后 3 个孤儿 `a.out`（11472/30976/15892，父 28932/36780/38180 已退出）按 PID 清理。
- **GAP-25 第 172 轮：Linux/ELF 目标产物 clean rebuild 可复现 + Alpine quick smoke**（`scripts/linux-elf-repro.ps1`、`docs/l9.5/linux-elf-repro.json`、报告脚本 `linux_elf_repro`）：Windows 交叉构建 `x86_64-unknown-linux-musl` 静态 `lanc`；两次都从 `cargo clean --target` 开始（build1 13.64s / build2 13.41s）；SHA-256 均 `7534855fafd9c99367831f978c752e079e8ae90350cd6f2da68acf687348aa68`、2,790,192 B、`equal=true`；Alpine `-Quick` smoke `ok=true`（53.49s；`lanc --version` 输出 `lanc 0.1.0`、`VER_OK`/`QUICK_OK`）；报告新增 `linux_elf_repro`（present/equal/smoke_ok/hash/size/scope）。**诚实边界：Windows 交叉构建，不是 Linux 宿主原生构建/全量测试；guest 里 `commit unknown`；freestanding Linux 宿主/发布物哈希未做**。测试仍 **1228**；全门 731.4s（12 分 11 秒）；conformance 13 测试 100.07s；探针 8 测试 4.03s；grammar 4 测试 0.15s；报告新增 `linux_elf_repro`（equal/smoke_ok 均 true）；报告 13 / 96.81s / linux equal=true smoke_ok=true / 探针 8 / grammar 4 / wall 103.69s / commit 6ecb24b；门后 3 个 `a.out`（19424/12060/33088，父 9896/37536/27428 已退出）按 PID 清理。
- **第 173 轮：D75 手动释放出口收紧（待修清单/已知差异）**：`check.rs` 对 `VecBuiltin::Free` / `StringBuiltin::Free` 检查 `unsafe_depth`；安全上下文报 `E-UNSAFE-REQUIRED`，帮助指向 `unsafe { vec_free(v) }`/`unsafe { string_free(s) }` 或作用域自动清理。更新 `checks.rs`/`oom.rs`/`conformance.rs`/`drop_frontend.rs` 中 20 处测试调用为 `unsafe { ... }`；新增 `checks.rs::free_builtins_require_unsafe`（安全上下文拒绝 + unsafe 通过）；教程 `00-零基础教程.md` 与 HANDOFF 速查同步；manifest 移除“vec_free/string_free 仍是安全调用内建”known gap；22 章 GAP-06 同步为“已降级 unsafe、Drop/RAII 仍缺”。测试 1228→**1229**；全门 416.3s（6 分 56 秒）；conformance 13 测试 90.49s；探针 8 测试 3.12s；grammar 4 测试 0.12s；报告 13 / 81.97s / groups 211/211 / linux equal=true smoke_ok=true / 探针 8 / grammar 4 / wall 88.34s / commit 881dd18；门后 3 个 `a.out`（37908/23520/37988，父 23340/37744/19092 已退出）按 PID 清理。
- **第 174 轮：DAP `evaluate` 部分（待修清单 GAP-24/DAP 边界）**：`dap.rs` 新增 `eval_literal`（整数 `i*/u*/isize/usize` 后缀、`0x`/`0b`/负数、范围检查；bool）与 `visible_locals`（Locals/evaluate 共用 DWARF `DW_OP_fbreg` 读取/可见性）；`evaluate` 支持当前帧标量局部变量/参数名 + 上述字面量，未知变量/任意表达式/聚合/寄存器返回失败；DAP 端到端扩展 `x=3/y=6/0x2a/true/missing`；新增单元测试 `evaluates_scalar_literals_with_suffixes_and_ranges`；测试 1229→**1230**；DAP header/待修清单/22 GAP-24/17 同步；仍缺聚合/指针/字符串变量、完整表达式/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。全门 666.7s（11 分 6 秒）；conformance 13 测试 258.11s；探针 8 测试 30.33s；grammar 4 测试 0.15s；报告 13 / 97.51s / groups 211/211 / linux equal=true smoke_ok=true / 探针 8 / grammar 4 / wall 103.23s / commit 4eeeb27（并行 docs(plan) 提交；本轮代码 0513500）；门后 3 个 `a.out`（2888/35124/34740，父 30208/35320/10444 已退出）按 PID 清理。
- **第 175 轮：DAP `stopOnEntry` RSP 边界修复（待修清单/GAP-24）**：`dap.rs` 的 `set_entry_breakpoint` 改为 `after_prologue(low, high)`（行表第一条 `addr > low && line > 函数声明行` 的记录；找不到退回 `low`），使 `stopOnEntry` 停在 **prologue 之后第一条语句**（RSP 已调整，`DW_OP_fbreg` 不会读未调整栈顶）；新增端到端回归 `dap_stop_on_entry_lands_after_prologue_and_reads_locals`（stopOnEntry 停第 7 行 → next → evaluate `x=7`/`y=8` → exit 8）；测试 1230→**1231**；DAP header/待修清单/17/22 GAP-24/manifest 同步；仍缺聚合/指针/字符串变量、完整表达式/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机、REX 前缀间接调用。全门 521.6s（8 分 41 秒）；conformance 13 测试 91.34s；探针 8 测试 3.17s；grammar 4 测试 0.12s；报告 13 / 90.43s / groups 211/211 / linux equal=true smoke_ok=true / 探针 8 / grammar 4 / wall 96.34s / commit 4384910（并行 docs(plan) 提交；本轮代码 616f21e）；门后 1 个 `a.out`（34396，父 34584 已退出）按 PID 清理。并行 docs(plan) 提交已保留。
- **第 176 轮：DAP `evaluate` 标量表达式（待修清单/GAP-24）**：在 174/175 基础上新增整数/bool 表达式求值——`+ - * / %`、`== != < <= > >=`、`&& || !`、括号；优先级/结合/短路；除零/取余零/溢出/语法错误报错；裸变量/字面量保留原类型；结果按 i64/u64 报（**不复制 Man 精确类型/溢出规则**，只作观察用）；新增单元 `evaluates_scalar_expressions_with_short_circuit_and_errors` + 端到端 `x + y * 2 = 23`；测试 1231→**1232**；DAP header/待修清单/17/22 GAP-24/manifest 同步；仍缺聚合/指针/字符串变量、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机、REX 前缀间接调用。全门 503.6s（8 分 23 秒）；conformance 13 测试 103.62s；探针 8 测试 3.38s；grammar 4 测试 0.15s；报告 13 / 91.46s / groups 211/211 / linux equal=true smoke_ok=true / 探针 8 / grammar 4 / wall 97.29s / commit f9c7409；门后 3 个 `a.out`（33432/36136/31624，父 22240/35096/22488 已退出）按 PID 清理。
- **第 177 轮：DAP 指针局部变量（待修清单/GAP-24）**：`emit.rs` 新增 `debug_pointer_type`，为 `Ptr`/`Ref` 发 `DIDerivedType(tag: DW_TAG_pointer_type, baseType: 标量或 void, size: 64)` + `DILocalVariable`（聚合 pointee 显示 `void *`）；`dap.rs` 的 `var_size`/`format_scalar` 识别指针类型（8 字节、`0x%016x` 地址），Locals/evaluate 显示 `T *`/`void *` 地址（**不解引用**）；新增单元 `formats_pointer_addresses` + 端到端 `dap_shows_pointer_local_address`（停第 11 行 → evaluate `p` → `i64 *` + `0x...`；x=7；exit 8）；测试 1232→**1234**；DAP header/待修/17/22 GAP-24/manifest 同步；仍缺聚合/字符串/枚举/切片变量、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。**门**：首次 clippy 失败（`type_complexity`，加 `DebugPointerInfo` 别名修复）；重跑 exit 0 / **1234**；conformance 13 测试 103.04s；探针 8 测试 3.87s；grammar 4 测试 0.17s；全门 611.2s（10 分 11 秒）；失败门后 3 个 `a.out`（18124/14420/34836，父 37672/13712/34464 已退出）+ 重跑门后 3 个（36300/37544/25020，父 3064/32340/35052 已退出）按 PID 清理；报告 13 / 99.32s / groups 211/211 / linux equal=true smoke_ok=true / 探针 8 / grammar 4 / wall 105.61s / commit 3ea517c。
- **第 178 轮：DAP 结构体局部变量摘要（待修清单/GAP-24）**：`emit.rs` 新增 `debug_type_id`（标量/指针/结构体，结构体递归字段、depth≤4），发 `DICompositeType(DW_TAG_structure_type)` + `DW_TAG_member`（标量/指针/嵌套结构体；聚合 pointee `void *`）；`dap.rs` 新增 `parse_struct_types`/`load_struct_types`/`aggregates` 与 `format_aggregate`，Locals/evaluate 显示 `Point { x: 1, y: 2 }` 摘要（**不展开子变量**；未知字段 `?`）；新增单元 `parses_struct_types` + 端到端 `dap_shows_struct_local_summary`（`p` → 摘要；`q=3`；exit 3）；测试 1234→**1236**；DAP header/待修/17/22 GAP-24/manifest 同步；仍缺结构体子变量展开、字符串/枚举/数组/切片变量、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。全门 625.9s（10 分 26 秒）；conformance 13 测试 116.10s；探针 8 测试 4.22s；grammar 4 测试 0.15s；报告 13 / 102.53s / groups 211/211 / linux equal=true smoke_ok=true / 探针 8 / grammar 4 / wall 108.78s / commit 6464f3a；门后 3 个 `a.out`（36120/34260/780，父 4700/33532/30064 已退出）按 PID 清理。
- **第 179 轮：DAP 结构体子字段展开（待修清单/GAP-24）**：`dap.rs` 新增 `LocalEntry`（值/类型/结构体地址）；`visible_locals` 返回 `LocalEntry`，Locals 里结构体变量带 `variablesReference`（从 1000 起）；`aggregate_variables` 按 ref 返回字段 `{name,value,type,variablesReference}`（标量/指针直接读值；嵌套结构体继续分配 ref 可递归展开；未知字段 `?`）；`variables` handler 支持 ref=2（Locals）、ref≥1000（结构体字段）、寄存器；`evaluate` 仍走摘要/标量；端到端 `dap_shows_struct_local_summary` 扩展（Locals `p` → ref=1000 → `x=1`/`y=2`）；测试数仍 **1236**；DAP header/待修/17/22 GAP-24/manifest 同步；仍缺字符串/枚举/数组/切片变量、结构体字段里的非标量/指针/结构体字段、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。全门 522.6s（8 分 43 秒）；conformance 13 测试 106.64s；探针 8 测试 4.30s；grammar 4 测试 0.17s；报告 13 / 112.41s / groups 211/211 / linux equal=true smoke_ok=true / 探针 8 / grammar 4 / wall 118.92s / commit e249551；门后 3 个 `a.out`（3744/38028/34260，父 38140/26820/37088 已退出）按 PID 清理。
- **第 180 轮：DAP `String`/`Vec` 元数据聚合（待修清单/GAP-24）**：`emit.rs` 新增 `debug_void_ptr_id`/`debug_synthetic_aggregate`/`debug_synthetic_id`，为 `String`/`Vec` 发合成 `DICompositeType`（`ptr: void *`、`len: u64`、`cap: u64`；`str`/`&str`/`&[T]` 为 `{ptr,len}`）；DAP 复用结构体聚合解析/摘要/展开，Locals/evaluate 显示 `String { ptr: 0x..., len: 2, cap: ... }` / `Vec { ... }`；**不读字符串内容/Vec 元素**；新增端到端 `dap_shows_string_and_vec_aggregates`（`s`/`v` len=2；Locals ref=1000/1001；v 展开 len=2；exit 4）；测试 1236→**1237**；DAP header/待修/17/22 GAP-24/manifest 同步；仍缺字符串内容/Vec 元素值、枚举/数组/切片变量、结构体字段里的数组/枚举/切片等、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。**门含一次失败修复**：首次门在 `checks.rs::debug_info_emits_scalar_locals_and_skips_aggregates` 失败（旧断言要求 String 不进 DWARF）→ 改为 `debug_info_emits_scalar_and_string_locals`（断言 String 合成聚合）并同步 docs 引用；失败门后 3 个 `a.out`（2524/32800/36768，父 34240/38168/34488 已退出）按 PID 清理。重跑 exit 0 / **1237**；conformance 13 测试 104.59s；探针 8 测试 4.21s；grammar 4 测试 0.17s；全门 532.5s（8 分 53 秒）；重跑门后 3 个 `a.out`（36024/13624/24500，父 32612/14768/36320 已退出）按 PID 清理；报告 13 / 290.64s / groups 211/211 / linux equal=true smoke_ok=true / 探针 8 / grammar 4 / wall 299.67s / commit da8984f（本轮机器较慢，conformance 耗时偏高）。
- **第 181 轮：DAP `String` 内容显示（待修清单/GAP-24）**：`dap.rs` 新增 `format_string_value`/`read_u64_at`；`String`/`str`/`&str` 聚合读 `ptr`+`len`（最多 4096 字节），UTF-8 lossy + 转义（`\\`/`"`/`\n`/`\r`/`\t`/控制字符）；成功时 Locals/evaluate 显示 `"hi"`（type 仍 `String`），失败/超长退回元数据摘要；字段仍可展开；Vec 仍只元数据、不读元素；端到端 `dap_shows_string_and_vec_aggregates` 扩展（evaluate `s` → `"hi"`；Locals `s` value `"hi"`）；测试数仍 **1237**；DAP header/待修/17/22 GAP-24/manifest 同步；仍缺 Vec 元素值、枚举/数组/切片变量、结构体字段里的数组/枚举/切片等、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。全门 692.2s（11 分 32 秒）；conformance 13 测试 302.19s（机器较慢）；探针 8 测试 27.66s；grammar 4 测试 0.17s；门后 2 个 `a.out`（30132/14344，父 13420/14808 已退出）按 PID 清理；报告 13 / 76.75s / groups 211/211 / linux equal=true smoke_ok=true / 探针 8 / grammar 4 / wall 82.96s / commit 2d97dd1。
- **第 182 轮：DAP `Vec<T>` 元素值（待修清单/GAP-24）**：`emit.rs` 新增 `debug_type_name`，`Vec` 合成类型名带元素类型（如 `Vec<i64>`；元素可为标量/指针/结构体/String/嵌套 Vec，无法命名退回 `Vec`）；DAP 新增 `format_vec_elements` 读 `ptr`+`len`，最多显示前 8 个**标量/指针**元素（`elems: [1, 2]`；超出 `... (N total)`）；聚合元素/未知元素类型只显示元数据；端到端 `dap_shows_string_and_vec_aggregates` 扩展（evaluate `v` → `Vec<i64>` + `elems: [1, 2]`；Locals v 值含元素；ref 1001 字段仍可展开）；测试数仍 **1237**；DAP header/待修/17/22 GAP-24/manifest 同步；仍缺 Vec 聚合元素值、枚举/数组/切片变量、结构体字段里的数组/枚举/切片等、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。全门 546.3s（9 分 6 秒）；conformance 13 测试 94.20s；探针 8 测试 3.35s；grammar 4 测试 0.13s；门后 3 个 `a.out`（32132/27784/26892，父 28356/12548/4824 已退出）按 PID 清理；报告 13 / 93.38s / groups 211/211 / linux equal=true smoke_ok=true / 探针 8 / grammar 4 / wall 99.18s / commit c276832。
- **目标第 10/10 轮：收口审计（2026-12-16；不新增项目轮次）**：核对 HEAD/工作树/镜像/测试/报告/孤儿/清单与 manifest 一致；结论 = 项目 40/40 额度用尽、自动轮次停止、**Gate-L 未过/无发布**、剩余 P0 GAP-03/07/25、GAP-24 未关闭；审计文档 `docs/l9.5/final-audit-2026-12-16.md`（基线、已完成、未做、继续方式）；收口时孤儿 0、镜像 `-Check` 通过、工作树干净。
- **第 183 轮（2026-12-16 用户“继续”，额度续期 40→50；第 1/10 目标轮）：DAP 固定数组局部变量（待修清单/GAP-24）**：`emit.rs` 在 `debug_type_id` 增加数组分支（`[T; N]`，N≤32；合成结构体类型名 `[T; N]`、字段名 `0..N-1`，元素递归支持标量/指针/结构体/String/Vec/嵌套数组；>32 或不支持返回 None）；DAP 复用聚合摘要/展开，Locals/evaluate 显示 `[i64; 3] { 0: 1, 1: 2, 2: 3 }`，字段可经 ref 展开；新增端到端 `dap_shows_fixed_array_locals`（evaluate `a`、Locals ref=1000、字段 0/1/2、exit 4）；测试 1237→**1238**；DAP header/待修/17/22 GAP-24/manifest 同步；仍缺 Vec 聚合元素值、>32 元素数组、枚举/切片变量、结构体字段里的枚举/切片等、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。全门 901s（15 分 1 秒）；conformance 13 测试 426.66s（机器较慢）；探针 8 测试 34.85s；grammar 4 测试 0.17s；门后 1 个 `a.out`（27164，父 30868 已退出）按 PID 清理；报告 13 / 259.87s / groups 211/211 / linux equal=true smoke_ok=true / 探针 8 / grammar 4 / wall 284.83s / commit 1b5d6e0（本轮机器较慢）。
- **第 184 轮（2026-12-16 用户“继续”；第 2/10 目标轮）：DAP 切片/`&str` 参数（待修清单/GAP-24）**：`emit.rs` 为 `Ref(Slice(elem))` 合成类型名带元素类型（`&[i64]`）；DAP `format_aggregate` 对 `&[...]` 复用 `format_vec_elements`，显示 `&[i64] { ptr: 0x..., len: 3, elems: [1, 2, 3] }`（前 8 个标量/指针；聚合元素只元数据）；`&str` 参数走 `format_string_value` 显示 `"hi"`（验证此前未端到端测的路径）；新增端到端 `dap_shows_slice_elements`（`sum(xs: &[i64])`；Locals ref=1000；ref 1000 展开 len=3；exit 6）+ `dap_shows_str_param_content`（`slen(s: &str)`；evaluate `s` → `"hi"`；exit 2）；DAP 端到端 7→9；测试 1238→**1240**；DAP header/待修/17/22 GAP-24/manifest 同步；仍缺 Vec/`&[T]` 聚合元素值、>32 元素数组、枚举变量、结构体字段里的枚举/切片等、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。全门 592.9s（9 分 53 秒）；conformance 13 测试 115.70s；探针 8 测试 10.32s；grammar 4 测试 0.14s；门后 1 个 `a.out`（27448，父 17480 已退出）按 PID 清理；报告 13 / 104.31s / groups 211/211 / linux equal=true smoke_ok=true / 探针 8 / grammar 4 / wall 113.58s / commit aece7ed。
- **第 185 轮（2026-12-16 用户“然后继续”；项目 43/50）：DAP 单位变体枚举（待修清单/GAP-24）**：`emit.rs` 为 `TyData::Enum`（仅全单位变体）发 `DICompositeType(tag: DW_TAG_enumeration_type, name, size, elements: DIEnumerator(name, value=index))`；带载荷枚举返回 None；`dap.rs` 新增 `EnumType`/`parse_enum_types`/`load_enum_types`、Adapter `enums`、`visible_locals` 读取 4 字节 tag → `Color::Green`（未知 tag `Color(tag)`）；新增单元 `parses_enum_types` + 端到端 `dap_shows_unit_enum_param`（`pick(c: Color)` 停第 13 行 → `Color::Green`；Locals 同；exit 2）；测试 1240→**1242**；DAP header/待修/17/22 GAP-24/manifest 同步；仍缺带载荷枚举、Vec/`&[T]` 聚合元素值、>32 元素数组、结构体里的枚举/切片等、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。全门 580s（9 分 40 秒）；conformance 13 测试 112.57s；探针 8 测试 3.89s；grammar 4 测试 0.17s；门后 3 个 `a.out`（8448/22324/34936，父 1540/556/29948 已退出）按 PID 清理；报告 13 / 100.58s / groups 211/211 / linux equal=true smoke_ok=true / 探针 8 / grammar 4 / wall 106.57s / commit 41ef77f。
- **第 186 轮（2026-12-16；项目 44/50；目标第 2/10 轮）：`evaluate` 成员/下标路径（待修清单/GAP-24）**：新增 `parse_eval_path`/`array_len_of`/`seq_elem_of`；`Debugger::typed_value_at`/`format_enum_at`/`eval_path` 支持结构体字段（嵌套/枚举）、数组字段/`.len`、`Vec<T>`/`&[T]` 下标/`.len`（仅标量/指针元素；越界/未知字段报错；只读不调用）；`evaluate` 先走路径再退回标量表达式；新增单元 `parses_eval_paths` + 端到端 `dap_evaluates_member_and_index_paths`（`p.x`=7、`p.y`=8、`a[1]`=2、`a.len`=3、`v[1]`=5、`v.len`=2；exit 11）；单元 51→52、DAP 端到端 10→11；测试 1242→**1244**；DAP header/待修/17/22 GAP-24/manifest 同步；仍缺带载荷枚举、Vec/`&[T]` 聚合元素、>32 数组、结构体里的枚举/切片、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。全门 505.6s（8 分 26 秒）；conformance 13 测试 104.49s；探针 8 测试 3.84s；门后 3 个 `a.out`（28572/29552/32208，父 35352/26744/13216 已退出）按 PID 清理；报告 13 / 97.35s / groups 211/211 / linux equal=true smoke_ok=true / 探针 8 / grammar 4 / wall 103.37s / commit c3675f7。
- **第 187 轮（2026-12-16；项目 45/50；目标第 3/10 轮）：`lanc test` MVP（待修 GL-11e）**：`l-hir` 属性表新增 `test`（仅函数；static/struct 报错）；新增 `crates/lanc/src/test_runner.rs`（`find_tests` 拒绝 main/参数/方法/非 i64 返回；`harness` 为每个测试生成 main；逐测试独立编译+运行；失败/编译失败报告并继续；临时目录清理）；`main` 分发 `test` + usage 行；新增单元 2（`test_runner::tests`）+ 端到端 3（`crates/lanc/tests/test_cmd.rs`：全通过/失败退出码/拒绝 main）；测试 1244→**1249**；待修 GL-11e/17/22/21/manifest 同步；仍缺断言宏/`assert`、过滤/并行/shuffle、项目级测试发现、panic 捕获/栈回溯、CI 实跑。全门 420.8s（7 分 1 秒）；conformance 13 测试 72.87s；探针 8 测试 3.60s；门后 3 个 `a.out`（36164/13416/37332，父 18964/29456/26840 已退出）按 PID 清理；报告 13 / 66.71s / groups 211/211 / linux equal=true smoke_ok=true / 探针 8 / grammar 4 / wall 73.09s / commit c95ed9a。
- **第 188 轮（2026-12-16；项目 46/50；目标第 4/10 轮）：DAP >32 固定数组（部分；待修清单/GAP-24）**：`emit.rs` 数组分支允许 N>32，字段只发 0..31；DAP `format_aggregate` 对字段数 <N 的数组追加 `... (N total)`；`a.len` 由类型名取真实 N；`evaluate a[≥32]` 明确报 `不在 DWARF（仅前 32 个）`；新增端到端 `dap_shows_large_array_locals`（`[i64; 40]`；`a.len`=40、`a[0]`=7、`a[31]`=7、`a[32]` 报错；Locals ref=1000；展开 0..31 无 32；exit 14）；测试 1249→**1250**；DAP header/待修/17/22 GAP-24/manifest 同步；仍缺 >32 数组第 32+ 字段、带载荷枚举、Vec/`&[T]` 聚合元素、结构体里的枚举/切片、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。**门第一次 exit 1**（`miscompile_probes::minimized_regression_archive_stays_fixed`：`lld-link` 写 `%TEMP%\lanc-37188\a.out` permission denied；根因是门期间遗留 `a.out` 孤儿 PID 34280 占用输出；非本轮代码回归）；清理 3 个孤儿（34280/32756/35764，父 37188/36180/3532 已退出）后**重跑 exit 0 / 1250**；全门 396.6s（6 分 37 秒）；conformance 13 测试 98.43s；探针 8 测试 3.62s；重跑后 3 个 `a.out`（23692/33516/14396，父 16476/19520/7360 已退出）按 PID 清理；报告 13 / 62.91s / groups 211/211 / linux equal=true smoke_ok=true / 探针 8 / grammar 4 / wall 68.92s / commit 330d37d。**测试套件每轮遗留 3 个 `a.out` 孤儿（待定位/修）。**
- **第 189 轮（2026-12-16；项目 47/50；目标第 5/10 轮）：修复每轮 3 个 `a.out` 孤儿根因**：`checks.rs` 的 3 个 trap 测试（`slice_out_of_bounds_traps_instead_of_wrong_value`/`vec_get_out_of_bounds_traps`/`vec_pop_on_empty_traps`）`lanc --run` 后只 kill `lanc`、未杀其子进程 `a.out`（panic 死循环）；新增 `spawn_run`（Unix `process_group(0)`）+ `kill_process_tree`（Windows `taskkill /PID /T /F`；Unix `kill -KILL -<pgid>`；再 `child.kill()/wait()`），3 个测试改用；复跑 `checks traps` → 13 passed / 40.50s，孤儿 0；全门一次通过：exit 0 / **1250** / 93 result 行 / 全门 **445.1s（7 分 25 秒）** / conformance 13 测试 65.11s / 探针 8 测试 3.42s；**门后孤儿 0**；报告 13 / 92.80s / groups 211/211 / linux equal=true smoke_ok=true / 探针 8 / grammar 4 / wall 99.37s / commit 4452e5f；仍缺：用户侧 `lanc --run` 被外部强杀时产物子进程未保证随死（测试侧已修）；带载荷枚举、Vec/`&[T]` 聚合元素、>32 数组第 32+ 字段、结构体里的枚举/切片、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- **第 190 轮（2026-12-16；项目 48/50；目标第 6/10 轮）：`lanc test` 增强（`--list`/`--filter`/`--exact`）**：`test_runner.rs` 参数解析支持 `--list`、`--filter <子串>`/`--filter=...`、`--exact`；`--list` 只解析/列名（`test <name>` + `N tests`）不编译；`--filter` 子串、`--exact` 精确；`--filter` 未匹配运行时报错 exit 1；`--list` 未匹配列 0 tests exit 0；`cli.rs` usage 更新；新增端到端 2（`lanc_test_lists_and_filters_names_without_compiling`、`lanc_test_filter_runs_only_matching_tests`）；测试 1250→**1252**；门 exit 0 / 1252 / 93 result 行 / 全门 **690.9s（11 分 31 秒）** / conformance 13 测试 306.09s（机器慢） / 探针 8 测试 22.04s；**门后孤儿 0**；报告 13 / 82.36s / groups 211/211 / linux equal=true smoke_ok=true / 探针 8 / grammar 4 / wall 88.25s / commit 773276f；仍缺断言宏/`assert`、并行/shuffle、项目级测试发现、panic 捕获、CI 实跑。
- **第 191 轮（2026-12-16；项目 49/50；目标第 7/10 轮）：DAP 带载荷枚举变体名（payload 不显示）**：`emit.rs` 去掉“带载荷枚举返回 None”的限制；所有枚举发 `DICompositeType(tag: DW_TAG_enumeration_type, size: 32, elements: DIEnumerator)`（只表示 4 字节 tag；payload 布局不进枚举类型）；DAP 复用枚举表/tag 读取 → `Msg::Move`（未知 tag `Msg(tag)`）；**payload 字段/值不显示**；新增端到端 `dap_shows_payload_enum_variant`（`enum Msg { Quit, Move(i64) }`；`pick(m: Msg)` 停第 12 行 → evaluate/Locals `Msg::Move`；exit 9）；测试 1252→**1253**；门 exit 0 / 1253 / 93 result 行 / 全门 **367.7s（6 分 8 秒）** / conformance 13 测试 61.16s / 探针 8 测试 3.27s / DAP 端到端 13 测试 1.86s；**门后孤儿 0**；报告 13 / 59.43s / groups 211/211 / linux equal=true smoke_ok=true / 探针 8 / grammar 4 / wall 66.07s / commit 528f580；仍缺 payload 字段/值、>32 数组第 32+ 字段、Vec/`&[T]` 聚合元素、结构体里的枚举/切片、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- **第 192 轮（2026-12-16；项目 50/50；目标第 8/10 轮）：50 轮额度收口审计**（不新增代码轮；代码未改，基线 `528f580`）：全门 exit 0 / **1253** / 93 result 行 / 全门 **358.6s（5 分 59 秒）**；conformance 13 测试 67.57s；探针 8 测试 3.49s；DAP 端到端 13 测试 9.18s；**门后孤儿 0**；报告重生成 13 / 66.58s / groups 211/211 / ELF equal=true smoke_ok=true / 探针 8 / 3.42s / grammar 4 / wall 73.24s / commit 76d78c1（生成时 HEAD；代码基线 528f580）；审计 `docs/l9.5/final-audit-2026-12-16-50.md`；**50 轮额度用尽，自动轮次停止；需用户续期后从第 193 轮继续**；Gate-L 未过、无发布；P0 = GAP-03/07/25；GAP-24 未关闭。
- **第 193 轮（2026-12-16；项目 51/60；目标第 1/10 轮；续期 50→60）：`assert(cond)` 内建（BI-26）**：`l-hir` 加 `Callee::Assert` + `resolve.rs` 未解析到同名函数时映射 `assert`；`check.rs` 要求 1 参数（`E-CALL-ARITY`）且为 `bool`（`E-TYPE-MISMATCH`，what="`assert` 的条件"）；`l-mir/lower.rs` 用 `branch_on(cond, trap_block())`——真继续、假走 panic（`#[panic_handler]`；有定义失败）；非关键字（用户可定义同名函数遮蔽）；新增回归 2（`assert_builtin_panics_on_false_and_passes_on_true`：true exit 0 / false exit 9 / 非 bool 报错；`lanc_test_assert_builtin_reports_pass_and_fail`：alpha ok / beta FAILED (exit 9)）；测试 1253→**1255**；门 exit 0 / 1255 / 93 result 行 / 全门 **402.6s（6 分 43 秒）** / conformance 13 测试 62.39s / 探针 8 测试 3.39s / DAP 13 测试 2.55s / test_cmd 6 测试 2.03s；**门后孤儿 0**；03/18 内建名 25→26 + 手册附录 C 加 BI-26；报告 13 / 62.04s / groups 211/211 / linux equal=true smoke_ok=true / 探针 8 / grammar 4 / wall 68.09s / commit b2c8057；仍无 `assert_eq`/失败消息/断言宏/并行/项目级发现。
- **第 194 轮（2026-12-16；项目 52/60；目标第 2/10 轮）：CI 实跑**（代码/测试未改；只改 `.github/workflows` + 文档）：发现 Actions 一直在跑（482 次历史 run）但全部在 `actions/checkout@v4` 失败——根因 SHA-256 仓库 + checkout v4 不支持（#1843；v6.0.3 修复）；改 `actions/checkout@v6.0.3`（ci+release）+ Windows 装 QEMU/LLVM。run `49772156031`：Ubuntu job **success**；Windows Tests **failure**（checks 2 + conformance 1 + dap 13 全失败）→ 定位为 runner 自带 **LLVM 20**，项目要 **LLVM 23**（doctor D4、`-g`/DAP、可复现 `-g` 构建）；下载 tar.zst 路径失败后改 **choco LLVM 23.1.3**；run `49778705609` 仍红（doctor + DAP 13；换 23.1.3 未解决，根因未完全定位）；`5d7d1e9` 诊断步骤的 here-string 未缩进→YAML 非法（run `49780467010` 失败），`ade6a63` 修复→run `49780507618` 验证中（下一轮读 warning 注解）。release run `49772156080` **success**：linux-full 全步骤过、`dev-latest` Linux full 更新（68,945,317 B；asset digest 与 `SHA256SUMS-linux` 一致）；**caveat**：runner apt LLVM 未固定 23.1.7 + Sanity doctor `|| true`，不能当 full 验收。证据 `docs/l9.5/ci-runs-2026-12-16.md`；本地门 exit 0 / 1255 / 93 行 / 349.6s / conformance 13 测试 60.20s / 探针 8 测试 3.12s / 门后孤儿 0；报告 13 / 95.91s / groups 211/211 / ELF true / wall 102.52s / commit da95b07（生成时 HEAD；代码基线 b2c8057）；**CI 尚未全绿**。
- **第 195 轮（2026-12-16；项目 53/60；目标第 3/10 轮）：CI 矩阵首次全绿**（代码/测试未改；只改 workflow+文档）：诊断 run `49780507618` annotations 显示 `doctor: [FAIL] D4 找不到 llvm-as`、DAP 各测试停在 `setBreakpoints verified:true`（推断缺 `llvm-dwarfdump`）、诊断 `-g` 构建 OK → choco LLVM 23.1.3 工具不全；`1ba2210` tar.zst+bsdtar 失败（tar extract failed:1）→ `927e3eb` zstd.exe 解压失败 → `1809dab` 改 **tar.xz**（901,266,728 B，大小校验）→ **run `49785271602` success**：Windows job 7m50s（LLVM 23.1.7+QEMU 1m42s、Tests 5m06s 全 1255 项过、package/smoke 绿）、Ubuntu job 18s 绿；本地门 exit 0 / 1255 / 353.8s / conformance 13 测试 64.60s / 探针 3.42s / DAP 2.50s / 门后孤儿 0；报告 13 / 127.8s / groups 211/211 / ELF true / 探针 8 / 10.65s / grammar 4 / wall 140.8s / commit 1809dab（生成时 HEAD；代码基线 b2c8057）；证据 `docs/l9.5/ci-runs-2026-12-16.md`；仍待：`rust-toolchain@stable` 固定 1.100.1、release 固定 LLVM 23.1.7 + 去 `|| true`、Linux 全量测试/真机/parser 等价性；Gate-L 未过、无发布。
- **GAP-03 跨架构原子序指令证据（第 163 轮）**：`atomics.rs::atomic_orders_lower_to_arm_and_riscv_instructions`——aarch64：relaxed `ldr`/acquire `ldar`、relaxed `str`/release `stlr`、RMW `ldaxr`+`stlxr`、seq_cst fence `dmb ish`；riscv64/32：relaxed `lw`/`sw` 无 fence、acquire/release 带 `fence`、`amoadd.w.aqrl`、`lr.w.aqrl`+`sc.w.rl`、`fence rw, rw`；与 x86 TSO 证据并列（13/23 章差异有指令级证据）。GAP-03 仍未关闭：线程/`SpinLock`/`Mutex`/`Once`/SMP/litmus 等。
- **GAP-17 仅第一刀**：String/Vec/alloc 的 OOM→panic；`try_*`/allocator 注入未做。`vec_free`/`string_free` 自第 173 轮起必须 `unsafe`（与 D75 对齐）；`Drop`/RAII 完整替代仍未做。
- **Gate-L = 当前 1.0 验收门（17 章 §3.6.2 的 9 条 + L8/L9/L9.5 + GL-08/09/10/GL-11 等）**；**当前开发即 1.0，不另设冻结/1.0 后版本**；1.0 语言本体（D82/D88）= Gate-L 全部内容；安装/CI/Linux 未绿；**未发布**。对外只能写“开发中 / Gate-L 未过 / 未发布”；文档里的“1.0”是内部验收名、不是已发布版本。
- **1.0 范围/一次性加核心（D82/D88，2026-12-15 用户明确）**：当前开发即 1.0；1.0 采用承诺只覆盖内核/驱动/裸机；Man 只走系统级语言（内核/驱动/裸机 + OS 系统服务）；应用语言可选甚至不考虑；**D88：NLL、Box/HashMap/完整 std 系统子集、async/事件循环、编译期/静态/位域/const 泛型、真机/性能/独立验证、调试/测试/工具链直接进当前 1.0（GL-11；GAP-28..31）**；宏/L10、应用/UI、服务器、本地 AI、GPU/加速器、认证 = 非当前/可选或非目标；详见 17 章 §3.7.2、19 章 D82/D88。L8/L9/L9.5/GL-11 必选（不是 1.x）。
- **规范目录**：`Man语言设计文档\` **25 个 .md**（01–24 + README）；GAP-01..31；22 章是缺口台账；23 章并发/内存模型/ISR；24 章平台契约/host std；GL-09 地基门、GL-10 稳定性门（D81）、**GL-11 系统级语言补齐（D88，当前 1.0）**；GAP-28..31 当前 1.0/GL-11；GAP-27 服务器系统软件（1.x 生态，非当前系统核心）。
- **停止规则**：窗口缓存 > 900M token 就停，在桌面待修清单顶部写 `⛔ STOPPED` 并整理交接；**每轮结束自动开始下一轮**（目标窗口：第 163 轮起续期，已用 52 轮 / 上限 60 轮（第 195 轮 = 第 53 轮；2026-12-16 用户“继续。并每轮结束后自动开始下一轮”续期 50→60；新目标 10 轮，第 3/10）；到限后需用户再次续期；**2026-12-15 用户要求“第 180 轮结束后先暂停”，2026-12-16 恢复（第 181–182 轮），同日“继续”续期 40→50（第 183 轮起）**）。
## 0.1 四条要求（用户 2026-12-14 澄清，D73–D75；**最高优先级**）

> 详见 `AGENTS.md`「🎯 四条要求」、规范 `01` 章 §4.3、`19` 章 §2.4。

1. **极致性能 = 可预测性能**：零隐藏成本、与 C/Rust 同量级、热路径经审计 `unchecked`/`unsafe` 追平或超过 C；**不承诺全面超越 C**；证据必须是真实负载基准（GAP-13）。
2. **安全 = 默认安全、用户放心写**：越界/整数溢出/未初始化/悬垂/数据竞争 = 编译错或有定义失败、**禁止静默错值**；安全默认不可关；**GAP-01/02/18 已关闭，GAP-03/07/25 是剩余 P0**；GAP-03/07 关闭前不得宣称"安全子集无 UB"。
3. **简洁 = 语法短、概念少**：27 关键字、无分号/`->`/`pub`/宏(v1)/隐式转换；冻结参考 ≤100 页、概念 ≤12；**不是功能少**。
4. **易用 = 表层语法人体工程学 + 编译器代管内存**：`@` 插值、表达式导向、模式糖、`fmt` 折行、强诊断；普通值 RAII 自动析构、**不用手动 malloc/free**；**不是傻瓜化/一行流/隐藏魔法**。
5. **裁决顺序**：安全 > 性能 > 简洁 > 易用；易用糖必须编译期去糖、零运行时、无隐藏分配、格式化稳定；每 edition 新糖 ≤5（D74）。
6. **并发/平台**：数据竞争/happens-before/ISR 借用/Send-Sync 见 **23 章**；host std/allocator/`PlatformSpec`/freestanding 见 **24 章**；它们是 **GL-04c/GL-08** 的规范正文，**未落地前不得开工编辑器/Pure**。

## 0.2 文档大改（2026-12-14，本轮已完成）

- 规范目录从 22 → **25 个文件**：01–19 规范、**22 章《规范缺口与冻结条件》（GAP-01..31）**、**23 章《并发、内存模型与 ISR 契约》**、**24 章《平台契约与 host std》**、20/21 非规范台账、README 重写为诚实索引。
- 数字单一源：各章删除手写"当前测试数/诊断码/HEAD"，只引用 `status/manifest.json`；历史数字带日期。
- 已按实现真值修正：D70 全量回写、关键字 27、TokenKind 77、属性 25/11/8、优先级唯一表、`;`/括号换行/嵌套泛型/repr/CLI/target；安全子集 UB 4 类写入 GAP-01（当时诊断码 84；当前值以 `status/manifest.json` 为准）。
- 用户要求写入：01 §4.3、19 D73–D81、22 GAP-06（内存代管）/17（OOM）/19（语法人体工程学）/20（平台契约）；17 章新增 **GL-04f（语法人体工程学）**、**GL-08（平台契约）**。
- **23/24 章 = 编辑器/Pure 的共同前置**（D76/D77）：23 章定义执行上下文/数据竞争/happens-before/原子序/Send-Sync/ISR 借用/同步原语；24 章定义 core/alloc/std 分层、allocator/Region/OOM、host std 最小 API（文件/进程/线程/时间）、freestanding、FFI/ABI、`PlatformSpec`。**两章都是规范+目标形态，实现全 ⬜**。
- 未覆盖项见 22 章 §4.1（12/09/05 大表重生成、行号快照等）；下一步优先：**GAP-03/07/25（剩余 P0；GAP-01/02/18 已关闭）** → GAP-04/06/17/20（未初始化/内存代管/OOM/平台契约）→ GAP-19（`@`/表达式/模式糖/`fmt` 折行）。**GL-08 未过不得开工编辑器/Pure。**
- **UI 库规划清单 v1.2（2026-12-14）**：已按 01 §4.3 / 22 GAP-01..31 / 23 并发 / 24 平台契约 / GL-08 校准；新增 **动画 + 2D Canvas**（U1）与启动动画边界（Pure 启动阶段负责，UI 库只提供 `no_std` Canvas 核心）；U 代码等 Gate-L，U2 host backend 等 GL-08；最终 UI 必须 Man（Rust/TS 不进发布包）；core 必须 portable/no_std（Pure UI 复用）；`lanc test` 不存在（测试先外部 harness）。
- **Pure 安装介质/开机动画（2026-12-14 补充）**：Pure **P4** 定义 ISO/U 盘安装介质、主安装程序在 **PE/Windows** 运行、UEFI/BIOS 启动、分区/ESP/A-B/回滚、开机 2D 动画；**Gate-S 不含安装器/ISO/动画**；编辑器只提供“构建安装介质”入口，不实现 ISO/安装器。规范落点：Pure 03 §4.1、系统设计路径 §4.2/§7.1/§10.1、编辑器 16 §3.1.1。
- **编辑器设计文档 v2（2026-12-14）**：`Man编辑器设计文档\` 25 章 + README + 台账；路线收口（Gate-L 后 E0 全 Man，bootstrap 仅 mock/probe/夹具）；新增 25 章护城河/最小堡垒/退出策略；24 章 Gate-E 可判定；21 章 G 表重挂语言 GAP-01..31/GL；语言侧新增 **GAP-21（LSP 工程上下文与语言智能）**、**GAP-22（多包工程/目标选择）** 并写入 22 章/17 章 Gate-E 前置；README/01–25 契约基线 2026-12-14。
- **开放/商业定位（2026-12-14 用户澄清）**：语言/编辑器/man-ui/Pure **全部开源**（最终 MIT，发布前落 LICENSE）；**不圈钱、不做封闭生态/许可/账号/遥测锁定**；护城河 = **Man 语言根基 + 四产品垂直整合 + 开源可自持**。Pure 面向**实际使用**（先自用、再给其他用户用、市场多一个选择），不以替代 Windows/macOS 为定位；Windows 应用兼容是 Pure 产品目标（VM/无缝/GPU 直通/Win32 子集）。三环清单 v2：共同门 **COMMON-01**、GL-04a..f/GL-08/**GL-09 地基硬化门**/**GL-10 稳定性门**、GE-01..04、GS-M1..M4 + P1–P5；D78–D81 已入语言 19 章；**不写工期**。
- **稳定性（2026-12-14 用户追加，D81）**：稳定性优先于新特性；语义/ABI/布局/工具链行为不得静默改变；破坏性变更只进 edition + 迁移；发布可复现/可回滚/可离线/工具链可固定；数据损坏/静默错值/无法启动/无法回滚 = P0；对应 **GL-10 稳定性门**（17 章 §3.2.16.2）。
- **服务器系统软件（2026-12-14 补充，1.x 生态）**：服务器系统软件（init/服务管理、设备服务、网络数据面、存储/安全服务、嵌入式服务器）是 **1.x 扩展方向**，不是 1.0；**不新增服务器专用关键字/语法、不改语言核心**；缺口 **GAP-27**（host 网络/异步/FS/TLS/可观测/部署），方向见 17 章 §3.2.19、24 章 §9.3。**通用 Web/后端/控制面/云原生业务不是目标。**
- **本地 AI 小模型/事件代理（2026-12-15 补充，Pure A 轨道，1.x 可选）**：Pure **08 章**规划 A0–A4——只在新图片/文档进入**用户授权路径**时按条件做小模型分类/打标/整理建议；**默认关、路径限定、事件驱动、空闲卸载、资源有上限、无网络、不进 TCB、不默认删除/移动**；**A1a 默认小任务模型（CPU）；A1b 4B/8B 可选增强（默认关、按硬件档、峰值不低）；A1c 模型槽（导入/校验/选择/回滚）**；A 轨道可选、**非 Gate-S/P1–P5 底线**；**不改语言核心、不加 AI 关键字**；**开源=可审计≠绝对安全**；依赖 GL-08 host std/FFI + GL-04a/b/c + **1.x FS 变化通知**（24 §9.4）；语言 17 §3.2.20；三环清单 §3.3。
- **原生应用策略（2026-12-15 用户批准，Pure N 轨道，D84；D86 修订）**：Pure **09 章** / N0–N4——原生应用=**直接在 Pure 上运行、不依赖 VM**，使用 Pure ABI/Host API/man-ui/能力沙箱；**实现语言语言中立（Man/C ABI/WASM/RZ）；Man 是系统级语言，不强制应用用 Man**；VM/Windows 兼容是可选旁路；**第一方保底 + 开放 SDK + 契约可替换 + 失败可回退**；**P4 后产品/1.x 生态，不阻塞 P1–P5**；**VM 未安装/已移除时 N 门必须能通过**；不做 WebView/Electron 主模型、不让原生依赖 Windows/VM、不把应用框架/注册表/COM 塞核心（D83）；不承诺原生浏览器/Office/AAA 游戏。语言 17 §3.7.1；三环清单 §3.4；Pure AGENTS；19 D84/D86。
- **多语言运行时区/兼容边界（2026-12-15 用户批准，Pure MR 轨道，D85）**：Pure **10 章** / MR0–MR4——**Man 语言核心不内置其他语言**；只补通用 C ABI/FFI/托管原语；Pure 以可选用户态 **运行时区（RZ）+ Host API + Provider 契约**承载 Python/Node/JVM/.NET/Lua/WASM；profile = hosted/embedded/WASM/VM-backed；**VM 提供者显式标注**；运行时区不进 TCB、无全局 PATH/注册表/COM、可删除；P4 后/1.x 可选，不阻塞 P1–P5；不做万能语言 ABI、不承诺全语言/现有 Windows-Linux 应用/反作弊/DRM；原生应用不依赖 RZ/VM。语言 17 §3.7.1、24 §9.5；三环清单 §3.5；Pure AGENTS；19 D85。
- **第三方兼容与移植（2026-12-15 用户批准，Pure CC 轨道，D86）**：Pure **11 章** / CC0–CC3——兼容等级 **Pure VM / Pure WASM / Pure Runtime / Pure Native**；**不强制 Man**；不复制注册表/COM/PATH；PCK=Host API/C ABI 绑定、manifest/包/能力、移植映射表、UI/门户、RZ/VM 接入、测试/标签、示例；VM 不冒充原生；允许闭源；无商店抽成/账号/遥测；不承诺全量应用/游戏/反作弊/DRM/外设；CC 属 P4 后/1.x 可选，不阻塞 P1–P5；兼容层/移植库/VM/RZ 全用户态、不进 TCB。语言 17 §3.7.1；三环清单 §3.6；Pure AGENTS；19 D86。
- **用户/会话/权限/Windows-like 桌面（2026-12-15 用户批准，Pure UX 轨道，D87）**：Pure **12 章** / UX0–UX3——**完全本地、无云账号/云同步/在线身份/遥测**；安装时创建 **Owner（最高权限；唯一）**；Administrator/Standard/Guest/Custom/Service；**创建用户可指定具体权限**；本地登录/锁屏/切换/注销；UAC-like 提权；本地审计/恢复（无云找回）；**UX0/UX1 纳入 P4 日常可用基线；UX2/UX3 为 P4 后/1.x 可选**；桌面默认 **Windows-like**、高度可定制（主题/布局/小组件/安全模式/回退；沙箱、不进 TCB）；**不是 Win32/注册表/COM 兼容**；**VM 未安装时 UX0/UX1 必须可运行**；不进内核/TCB；不阻塞 Gate-L/Gate-S。语言 17 §3.7.1；三环清单 §3.7；Pure AGENTS；19 D87。
- **地基硬化（2026-12-14 新增）**：语言 17 章 §3.2.16.1、22 章 §4.0。GL-09 = 语义健全性（GAP-01/02/04/08）+ 并发/ISR（GL-04c/GAP-03/18）+ 能力/地址空间（GL-04d/GAP-07/23）+ 生命周期/分配（GL-04a/GL-08/GAP-06/17/20）+ ABI/FFI（GAP-10）+ 工程模型（GAP-22/11）+ 调试（GAP-24）+ 编译器正确性（GAP-25）+ 规范/手册/契约（GL-05/06/07）；GAP-26（形式化/认证）可选不进 Gate-L。**先过地基门，再谈编辑器/Pure 的真实系统开发。**
- **对外状态（2026-12-15）**：语言**尚未对外公布、无公开版本、无公开用户**；当前**没有任何已发布版本**；**当前开发即 1.0 本体**；不另设冻结/1.0 后版本；文档里的 **“1.0” 是内部验收名**，不是已存在或已发布版本；当前开发阶段（Gate-L 未过）。对外只能写“开发中/Gate-L 未过/未发布”。**后续补足**（泛型/GL-04b、Drop 剩余/GL-04a、并发/GL-04c、Cap 撤销/GL-04d、包可见性/GL-04e、host std/GL-08 为 Gate-L；NLL/宏/完整 std 为 1.x 可选）集中表见语言 17 章 §3.7.1。

---

## 0.3 工作环境备份与恢复（GitHub，用户 2026-12-14 要求）

> 目标：**电脑全没了**也能从 GitHub 恢复到原路径并继续干活。GitHub 不只存源码，还存工作环境文本。

- **备份内容**：`workspace/`（四套设计文档镜像、三环 Gate、待修清单、暴力测试规划、`restore/` 脚本与 `workspace-manifest.json`）+ 各仓库源码/脚本/配置/status。
- **日常同步（关键）**：改完任何设计文档/规划/清单后，先跑：
  ```powershell
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts\sync-workspace.ps1
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts\github-sync.ps1 -Message "docs: ..."
  ```
  提交前可用 `sync-workspace.ps1 -Check` 校验镜像是否最新（有差异退出 1）。
- **恢复（新电脑/全丢）**：
  ```powershell
  git clone git@gh-man-code:H-ATK/Man-code.git C:\Users\20823\Desktop\Man语言开发
  powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\20823\Desktop\Man语言开发\workspace\restore\restore-workspace.ps1 -BasePath C:\Users\20823\Desktop
  powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\20823\Desktop\Man语言开发\环境准备\下载大文件.ps1
  powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\20823\Desktop\Man语言开发\scripts\check.cmd
  ```
  `restore-workspace.ps1` 会克隆/更新 Man-code、Man-code-editor、Man-ui、Man-pure-system 四仓库，并把设计文档/Gate/清单复制回 `Desktop` 原路径。
- **不备份（所以不是整机镜像）**：LLVM/Rust/QEMU 等工具链二进制、`target/`、`dist/out/`、日志/缓存、密钥/证书、本机 IDE 配置；工具链由 `环境准备\下载大文件.ps1` 重装，SSH key/签名需重配。
- **详细规则**：`workspace/README.md`；镜像权威关系：Desktop 工作副本为准，`workspace/` 为备份，`sync-workspace.ps1` 单向镜像。

## 1. 环境与开场命令（Windows，只有 PowerShell 5.1）

```powershell
$env:PATH = "$env:USERPROFILE\llvm\bin;$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\git\cmd;$env:PATH"
cd 'C:\Users\20823\Desktop\Man语言开发'

Get-Content HANDOFF.md -TotalCount 120
Get-Content 'C:\Users\20823\Desktop\Man语言-待修清单.md' -TotalCount 160
git status --porcelain
git log --oneline -12
.\scripts\check.cmd          # 必须 exit 0；约 5-10 分钟（含 QEMU 测试）
```

工具链：Rust **1.100.1**、LLVM **23.1.7**（`C:\Users\20823\llvm`）、Git（`C:\Users\20823\git`）、
QEMU（`C:\Program Files\qemu`）。`target/`、`dist/out/` 是指向 `Man大文件` 的 junction（D54）。

**仓库布局（别搞混）**：
- 主线编译器 crate：`crates/l-frontend`、`l-types`、`l-hir`、`l-mir`、`l-borrow`、`l-codegen-llvm`、`lanc`（CLI）。
- **`crates/man-*` 是 v0.1–v0.5 旧原型，不是主线**（它里面有 `volatile {}` 等旧实现——别当成主线已有能力）。
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`（01–19 规范，20/21 台账；**权威**）。
- 规划清单：`C:\Users\20823\Desktop\Man语言-待修清单.md`（跨窗口交接 + 停止规则）。
- 桌面其他：`Man语言ui库-开发规划清单.md`（UI 库，D56）、`Man语言ui库`（UI 仓库，语言 AI 不写 UI）。

**GitHub 同步（D52，强制）**：
```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\github-sync.ps1 -Message "说明"
# 或直接： git push origin HEAD:main   （origin 是 SSH 别名 gh-man-code，不要改 HTTPS）
```
产物发 `dev-latest` 用 `scripts\publish-artifacts.ps1`（打包内容变了才需要）。**不 bump 版本、不打 tag、不 force push。**

---

## 2. 硬纪律（用户明确要求，违反即 P0）

1. `match Ty/TyData` **必须穷尽**；codegen 禁用 `_ =>`。
2. 「语义层接受、代码生成拒绝」= P0；「静默错值」= P0。
3. 加 `Type/Ty/ExprKind/Rvalue/Place` 变体后，**人工搜所有 match 点**（`_` 兜底不报警）。
4. 单一布局源：`layout_of(TyId)`；packed 时 **布局 / LLVM 类型 / align 指令三层必须一致**（见 §6）。
5. 改 Rust 源码**只用编辑工具**（edit/write），不要用 PowerShell 做行级手术。
6. 每轮收工：`check.cmd` 绿 → 更新 `docs/` + 21 章 + 清单 → 中文提交 → push → 工作树干净。
7. 用户已授权**每轮结束自动做下一轮**；缓存 > 900M token 时按清单 §1 写 `⛔ STOPPED` 并收尾。
8. 有清单以外的决定按自己建议来，但**先登记**到清单/HANDOFF。

---

## 3. 当前语言能力（主线 l-* crates）

```text
前端：类型、泛型语法（Result/Option/Vec/Volatile/Mmio 实例化；自定义泛型显式拒绝）、
      控制流 while/loop/`for i in a..b`（整数范围，D62）/`for x in xs`（切片遍历，D63）；
      **trait impl 静态分派**（D65 第 112 轮：`impl Trait for Ty` + `recv.m(args)` 直接调用；`&mut self` 可用；`&self` 方法体写 `(*self).r`）
      闭包 |x: i64| -> i64 {..}（不捕获；捕获 = E-UNSUPPORTED）、fn(A)->R 类型、
类型：TyData = Int/Float/Bool/Char/Never/Unit/Ptr/Ref/Array/Slice/Tuple/Struct/Enum/Cap/
      Atomic/Str/String/Vec(elem)/Fn{params,ret}/Volatile(inner)/Mmio(inner)/Format
      —— 每个变体都有矩阵测试（crates/l-types/tests/layout.rs）
语义：名字解析/借用（词法，无 NLL）/能力/域检查/unsafe 检查/穷尽性
MIR ：CFG、Slices、原子 load/store/RMW/cmpxchg、fence、Volatile/Mmio、Cap<Mmio<T>>、
      Vec（new/len/free/push/get/pop/set/clear）、String（new/from/len/free/push_str/
      eq/eq_str、str_eq）、format/print（编译期展开）、FnAddr/间接调用、DCE/验证器
后端：LLVM 23、freestanding/QEMU/UEFI/Linux、packed 与 align 指令、参数属性
工具：--check/--emit-ir/--emit-mir/--run/--version/doctor/new/build/run/target/pkg/lsp/dap/fmt/doc/audit
```

常用 API 速查（Man 源码里直接可调）：
- Vec：`vec_new()`（要类型上下文）`vec_len(v)` `vec_push(v,x)` `vec_get(v,i)` `vec_pop(v)` `vec_set(v,i,x)` `vec_clear(v)` `vec_free(v)`（**显式释放需 `unsafe { vec_free(v) }`**，第 173 轮起）
- String：`string_new()` `string_from(&str)` `string_len(s)` `string_push_str(s,&str)` `string_eq(a,b)` `string_eq_str(s,&str)` `str_eq(a,b)` `string_free(s)`（**显式释放需 `unsafe { string_free(s) }`**，第 173 轮起）
- Result/Option：`Result::Ok/Err`、`Option::Some/None` + `match` + `expr?`（同构 T/E）
- 原子：`atomic_load_u32/u64(ptr, order)` 等；`fence(order)`（0=Relaxed 无指令）
- 驱动：`volatile_new/read/write`、`mmio_new/read/write`（unsafe）、`cap_from_mmio(addr)`、`cap_mmio_read/write(cap,i)`（unsafe）
- 格式化：`format("x=@x b=@{true} n=@{3i32}") -> String`、`print("...")`（stdout，host）、
  `format_into(buf: &mut [u8], "x=@x") -> Result<usize, usize>`（无堆 sink；`Ok(写入)` / `Err(所需)`）、
  `kprint("x=@x")`（UART；x86 `--freestanding` 专用）
- 函数指针/闭包：`let f: fn(i64)->i64 = double`、`|x: i64| -> i64 { return x+1i64 }`
- 循环：`for i in a..b { }`（整数范围，左闭右开；两端同型；`continue` 先自增）、
  `for x in xs { }`（切片/`&[T]`/`&[T;N]`/数组值/`&mut [T;N]`/`Vec<T>`；元素复制；Vec 不消费）、
  `while`、`loop`；`str`/`&Vec<T>` 直接遍历与 `Iterator` 未支持（D63）

---

## 4. 本次会话的提交（从旧到新，便于回溯）

```text
74b2a67 docs: D58 驱动覆盖优先级
c06ef43 feat(l9a): fn(A)->R 类型层（AST/parser/TyData::Fn 8字节/显示/矩阵）+ D57/D58 核对
062a2b4 feat(l9a): 函数指针端到端（函数名当值 + 间接调用）；修 DCE 删掉 fn 指针存值的 P0
3ef327b feat(d57): fence(order) 内存屏障（relaxed 为 no-op，LLVM 不允许 monotonic fence）
7163fae feat(d57): Volatile<T>/Mmio<T> 透明包装类型 + volatile load/store 内建
46303f4 feat(d57): repr(packed) 结构体（无填充布局 + packed LLVM 类型 + 全量 align 指令）
9961d93 feat(d57): Cap<Mmio<T>> 能力句柄 + cap_mmio_read/write；解析器支持嵌套泛型 >> 闭合
f3f922c feat(l9b): 不捕获环境的闭包（反糖成匿名 HirFn + FnRef）；捕获显式 E-UNSUPPORTED
060d0d6 feat(l8c): Vec pop/set/clear（空/越界 panic + clear 保留容量）
7c15768 feat(l8b): String 追加 + 按字节比较（push_str/eq/eq_str/str_eq）
ebe38c4 feat(format): format(fmt) -> String 编译期展开（整数/bool/&str；@name 统一 Interp 并修类型检查漏洞）
bf81b9e feat(format): print(fmt) stdout sink（编译期展开、不建中间 String；跨 CRT 取 stdout）
b406d78 feat(format): 浮点格式化（f32/f64；最多 6 位小数去尾零、|x|>=2^64 指数、NaN/inf，不走 snprintf）
5cbd209 feat(format): format_into(buf, fmt) 无堆 sink（Result<usize, usize>，Err=所需字节数；不越界写）
adf702f feat(format): kprint(fmt) UART sink（x86 freestanding；Target 加 arch/freestanding；helper 排用户函数后修入口偏移）
```

---

## 5. 下一步（按优先级；有清单外决定先登记）

> **2026-12-14 审计 `99ce433` 核对**：GAP-01/02/18 已关闭；剩余 P0 = **GAP-03/07/25**（22 章 GAP-07 优先级已校准 P0，与 §4.0/17 章/AGENTS/待修清单一致）；"P0-* 队列清零"≠"GAP P0 关闭"。下一步从第 2 条（GAP-03 收尾）继续。

1. **GAP-18 ✅ 已关闭（第 141 轮）**：QEMU 浮点上下文往返测试落地，并抓到/修掉 FXSAVE 区地址错位的 P0；契约写进 12 章 §12.3.5.1。**下一步从第 2 条开始。**
2. **GAP-03 / GL-04c（P0，进行中）**：**第 163 轮补 aarch64/riscv 原子序指令证据（`ldar/stlr/ldaxr/stlxr/dmb ish`；`fence/amoadd.w.aqrl/lr.w.aqrl+sc.w.rl`）**；第 142 轮 ISR-1/2/3/6 静态检查 + 原子序证据；第 143 轮 ISR-7 + QEMU ISR/主上下文共享测试（单核软件中断）；第 144 轮 R-09 原子指针对齐（运行期检查，静态免查）；第 145 轮静态对齐校验 + 15 条并发负例（≥10 已满足）；第 146 轮 `asm!` 默认内存 clobber（BAR-3）+ DCE 不删原子/volatile 证据（A-04）；第 147 轮 `Send`/`Sync` 自动推导 + 不可变 static 必须 `Sync`（`E-STATIC-NOT-SYNC`）；第 148 轮 ISR-9 理由强制（`E-ISR-REASON`）+ 属性叠写 + PIT 异步 IRQ/irqsave/嵌套 ISR QEMU 证据；第 149 轮 `#[interrupt]` 仅 x86 目标（`E-ISR-TARGET`）+ 12 章现状同步；第 150 轮 `CriticalSection` 令牌/RAII（`critical_section_enter()`；非 Copy/Send/Sync、析构恢复先前 IF、可嵌套；QEMU `BLSAFRNQD`）+ `let _x` 局部不再报未使用；第 151 轮 `#[blocking]`+ISR-4 阻塞调用、ISR-8 嵌套 CS 静态检查（`E-ISR-BLOCKING`/`E-ISR-CS`）；第 152 轮 `Shared<T>` 令牌门控（`shared_read`/`shared_write` 必须 `&CriticalSection`；标量 T；QEMU `BLV`）；第 153 轮令牌类型可命名/防伪造 + 聚合/容器 move 补齐（`[s,s]`/`H(cs)`/`vec_push` 后源不可再用）；第 154 轮 ISR 调用图禁止间接调用（`E-ISR-INDIRECT`）+ `#[no_alloc]` 拒间接调用；第 155 轮 `Shared<T>` 放宽到 Copy 纯数据 T（Copy 结构体/数组/元组整值 volatile 读写；QEMU `Pair`）；第 156 轮临界区内效果检查（`E-CS-EFFECT`：CS 内禁分配/阻塞/未知外部调用）；**还剩**：线程/跨上下文 API、`SpinLock`/`Mutex`/`Once`、happens-before 落借用、可睡 `Mutex`/优先级/锁序、QEMU SMP/litmus、ISR 调库函数/extern 静态分析、`Shared` 引用/非 Copy T 与 `static` Shared、字段级/部分 move。
3. **GAP-07 / GL-04d（P0，进行中）**：第 157 轮第一刀——`cap_from_mmio`/`cap_mmio_read`/`cap_mmio_write` 进 03/18 内建名 **BI-25**（`Mmio<T>` 在 BI-11）；`lanc audit unsafe` 扩展为同时审计 `cap_from_mmio` 构造点与 `unsafe fn`（缺 `#[unsafe(reason)]` 失败；旧行为 `unsafe fn` 里铸能力 exit 0）；Cap 反伪造/反复制——`needs_drop=true` 仅 move 追踪（`drop_glue_allocs` 不算分配）→ `[cap,cap]`/`take(cap);take(cap)`/含 Cap 结构体复制 → `E-USE-AFTER-MOVE`；`TypeTable::contains_cap` → 未初始化 Cap/含 Cap 聚合、`static`/`static mut`/`const` 含 Cap → `E-UNSUPPORTED`；回归 `cap_forgery_and_duplication_are_rejected` + `audit_covers_cap_construction_and_unsafe_fn`。**还剩**：能力撤销/派生（`Cap::new`/`grant`/epoch、`E-CAP-REVOKED`）、`UserPtr`/`UserSlice`、MMIO 解映射、在途 DMA/任务重启、跨包域检查/链接分节/页表隔离、`&Mmio` 共享访问。
4. **GAP-25（P0，GL-09 G9-h；进行中）**：第 159–172 轮十三刀——`crates/lanc/tests/conformance.rs` 常驻 13 测试、`miscompile_probes.rs` 探针 8 测试（含失败编译归档 10 例）、`crates/l-frontend/tests/grammar_contract.rs` 4 测试：**正例 100 例 × `-O0/-O1/-O2/-O3/-Os`**、**负例 111 例**预期诊断码（≥200 达标）、**Man↔C 差分 smoke 6 例退出码 + 2 例 stdout**、**IR/MIR 确定性**、**宿主 exe 可复现（`/Brepro`；`-g` 第 165 轮修复）**、**freestanding ELF 可复现**、**7 target × 五档 IR smoke**、**QEMU 目标机运行（3 target × `-O0/-O2`，第 167 轮）**、探针 7 测试（P0-20/21；P0-24 由 l-mir 回归覆盖）；**第 161 轮 P0 修复**：数组越界 place 路径；**第 164 轮 2 个 P0**：f32↔f64 `as` 非法 bitcast、重复结构体字段未拒绝；**第 165 轮**：Windows 宿主 `-g` 可复现（`/debug:none` + `/debug:dwarf`）；**第 166 轮**：证据脚本 `scripts/conformance-report.ps1` + 报告 `docs/l9.5/conformance-report.json`（12 测试 / 100 正 + 111 负 / 探针 7）、H2 stdout 差分、跨目标五档；**第 167 轮**：QEMU 目标机运行（aarch64/riscv64/riscv32 × `-O0/-O2`，6 次串口计算断言；`target_runs=6`）；**第 168 轮**：失败最小化归档（`tests/regressions/` 10 例 + 归档测试；`regression_cases=10`）；**第 169 轮**：机器可读文法 64 规则 + 判定规则 12 条/11 优先级 + 契约测试 2 个；**第 170 轮**：26 条 parser 代表样本 + 05 §4.1.1 回填 + extern 声明返回类型修复 + 契约测试 4 个；**第 171 轮**：conformance 系统分组（9 类 / 211 例 / `min_total` 全过）；**第 172 轮**：Linux/ELF 目标产物（musl 交叉构建）两次 clean rebuild 哈希一致 + Alpine quick smoke；计划 `docs/l9.5/gap-25-compiler-correctness-plan.md`。**还剩**：parser 与机器文法完整等价性验证（26 条代表样本非证明）、Linux 宿主原生全量构建/测试、真机运行、GitHub Actions/CI 实跑、证据进 CI。
5. **之后**：GAP-17 剩余（`try_*`/allocator 注入）、GL-04a 剩余（Drop trait/pattern binding/泛型 move/`panic=abort`）、GAP-18 启动契约全量、G9-i 规范/手册/契约、GL-10 稳定性证据、GL-01 安装/CI/Linux + **D70 后性能复采**（微基准/waiver 不算证据）、COMMON-01 签核。
6. **每轮收工**：`scripts\check.cmd` 绿 → 更新 `status/manifest.json`/HANDOFF/桌面待修清单/相关规范 → `sync-workspace.ps1` → commit → push → 验证 `HEAD==origin/main`、`sync-workspace.ps1 -Check` 通过、工作树干净。

**不要做**：在 Gate-L 未过时写编辑器/Pure 代码；把 GAP 写成已实现；用微基准/waiver 宣称性能门通过；跳过 `scripts\check.cmd` 直接 commit。
## 6. 本次会话踩过的坑（**新窗口务必看**）

1. **PowerShell 里 `'''` 会往 Rust 文件里插单引号**：曾多次造成 `unterminated character literal`。
   教训：改 Rust 一律用 **edit/write 工具**；用 PowerShell 时只用 `@'...'@` 单引号 here-string。
2. **Rust 字符串行续行对 CRLF 敏感**：`"...\n\` + CRLF → `\` 被当成 escape 报错
   （"unknown start of token: \"）。`edit` 工具写文件可能带 CRLF；如果 Rust 文件从某行开始整段报
   `unknown start of token: \`，先检查/转成 LF。
3. **`repr(packed)` 是三层一致**：`layout_of` 无填充 + LLVM 类型必须是 `<{...}>`（尖括号）
   + 所有 load/store 带显式 `align 1`。少任一层都是**静默错值**（实测读字段得 0，不是 panic）。
   锚点：`crates/l-codegen-llvm/src/ty.rs` `llvm_typedefs`、`emit.rs` `place_align`。
4. **helper 必须按需发射**：字符串/format 的 helper 引用 `malloc/fwrite/...`；freestanding 下多一个
   未用定义就会链接失败（boot 测试踩过）。锚点：`emit_string_helpers` 里的 `need_*` 扫描。
5. **DCE 不认识的「读」会删出静默错值**：间接调用的 callee 指针原先没算读，`let f = double` 被当死赋值删掉，
   运行时 `call %fp` 调未初始化槽（那次退出码 5）。新增 rvalue 时记得同时补 dce/verify/borrow/print。
6. **解析器 `>>`**：嵌套泛型 `Cap<Mmio<u32>>` 的 `>>` 是 `Shr` 单 token；`eat_gt()` + `pending_gt` 负责拆。
7. **主线没有 `print` 关键字**：`print`/`format` 都是普通内建函数名（`Callee::Print/Format`）。
   `volatile {}` 是旧原型 crate 的东西，主线没有（别被 `crates/man-*` 误导）。
8. **QEMU 测试是串行 + 轮询**：并行全量时 CPU 争抢会 flake；`boot()` 已改成"先给足窗口再宽限 15s 轮询 `BL`"，
   OVMF 轮询 90s，跨目标 QEMU 20s 轮询串口文件——如果又红，先单跑确认是不是 flake。
9. **闭包 FnId 方案**：闭包在 resolver 里反糖成匿名 `HirFn`，`FnId = closure_base + 序号`，
   解析完顶层函数后追加到 `hir.fns`（body 全新作用域；捕获用 `lookup_scoped` 下标 < floor 判定）。
10. **`Mir` 的测试字面量**：`crates/l-mir/tests/{print,verify}.rs` 里构造 `Mir` 要带 `strings: Vec::new()`。
11. **词法/解析器死循环曾 OOM**：`match` 分支 body 写成块（`=> { ... }`）曾让 parser 不前进 → 无限诊断 → 51GB OOM；
   已加「分支必须前进」守卫（`E-PARSE-EXPR` + 强制 bump），别把守卫删了。
12. **浮点格式化必须先取 `|x|` 再拆位数**：`select` 选成 `-abs` 会让 `fptoui` 吃到负数 → poison，
   实测 `-0.5` 输出 `-0.051617`、`-1e20` 打成一串垃圾（静默错值）；现在只传 `%abs`。
   IR 里的 `fptoui` 只允许 `[0, 2^64)`，所以 `>= 2^64` 必须先走指数分支。
13. **%TEMP% 被测试产物堆爆会表现为「拒绝访问」**：`--run` 与集成测试都在 `%TEMP%` 建
   `manc-*` / `lanc-*` / `l-types-*` / `man-dap-*` 目录；堆到约 7 万项时 Windows 起新 exe 会
   `os error 5（拒绝访问）`，一批 `run_in` 测试假红（2026-12-13 实测：清理 3 万项 + 重启后恢复）。
   处理：清掉这些前缀的旧目录；测试失败会留目录，别让它无限堆。
   **同类假红**（2026-12-13 实测，用户确认是**卡巴斯基**拦截）：目录很干净也会偶发
   `lld-link: error: failed to write output ...\lanc-<pid>\a.out: permission denied`
   （杀软实时保护锁住/拦截刚生成的 exe）。表现是单个 `--run` 集成测试失败、直接重跑就过；
   先清 `%TEMP%\lanc-*` 再跑，别当语言 bug。
   **已验证的绕法**（第 109 轮）：跑门前把测试临时目录挪出 `%TEMP%` ——
   `New-Item -ItemType Directory C:\tmp\man-temp -Force; $env:TEMP='C:\tmp\man-temp'; $env:TMP=$env:TEMP;`
   再跑 `scripts\check.cmd`（第 109 轮这样一次全绿）。
   **但第 110 轮在 `C:\tmp` 也偶发了一次同样的 `lld-link permission denied`**——说明是杀软锁刚生成的
   exe，不是路径问题；**标准动作：清临时目录后整门重跑一次**（重跑即过）。
   要一劳永逸：把 `%TEMP%` 加进杀软排除项。
14. **手造 `Result` 要问布局层**：`FormatInto` 写 tag(i32)@0 + payload@`enum_payload_field_offset(...)`，
   别假设 payload 偏移是 4/8/12（`Result<usize, usize>`：tag@0、payload@8、size 16、align 8）。
15. **helper 函数体必须排在所有用户函数之后**：freestanding 的链接脚本断言 `_start == 镜像基址`，
   而 `.text` 内的顺序就是 IR 里的定义顺序；helper（Vec/String/format）排在 `_start` 前面会让
   入口偏移，`ld.lld` 直接失败（2026-12-13 做 `kprint` 时踩到，已改成 `helper_tail` 末尾追加）。
16. **平台相关内建要在 checker 拒绝**：`Target` 现在带 `arch` + `freestanding`；`kprint` 只在
   x86 freestanding 放行。别等到 codegen 才拒绝（违反硬规则 2）。

---

## 7. 质量门与测试口径

```powershell
cargo fmt --all                     # 收工前必须先跑（fmt --check 在 check.cmd 里）
.\scripts\check.cmd                 # fmt --check + clippy -D warnings + cargo test --workspace
```

测试条数 = `check.cmd` 输出里所有 `test result: ok. N passed` 的 N 求和。
**当前以 `status/manifest.json` 为准**（2026-12-16 第 183 轮收口 **1238** 条测试 / **99** 诊断码；每个新功能都要带回归测试，运行级 + 负例）。

---

## 8. 停止规则（用户定的，必须遵守）

- 每轮结束看窗口 token 缓存用量（GUI 会话用量/上下文计数）。
- **> 900,000,000 token → 立即停止**：在清单顶部写 `⛔ STOPPED: <日期> 缓存 <数值>`，
  把成果提交干净，不开始下一轮。
- 未超 → 已授权自动开始下一轮。
- 需要用户裁决的决策：登记到清单 §3.1，**不要干等**，继续做不依赖它的下一项。

---

## 9. 新窗口第一轮建议

1. 跑 `git status` / `git log -3`；**不要假设干净**：并行 AI 的 WIP 可能还在，先看 `status/manifest.json` 的 `worktree_notes`，不要回滚/替它提交。
2. 读 `status/manifest.json`、`KNOWN_PITFALLS.md`、待修清单 §0（固定动作）§0.9（D69）§2（顺序）§3（待修）。
3. 跑 `scripts\check.cmd` 确认 exit 0 / **1255**（以 status 为准；诊断码 99 不变；第 172 轮新增：Linux/ELF 目标产物可复现 + Alpine quick smoke（无新增测试函数，仍 1228）；第 171 轮新增：conformance 系统分组 9 类 / 211 例（无新增测试函数，仍 1228）；第 170 轮新增：26 条 parser 代表样本 + 05 §4.1.1 回填 + extern 声明返回类型修复 + 契约测试 2 个（1226→1228）；第 169 轮新增：机器可读文法 + 判定规则 + 契约测试 2 个；新测试 2 个（1224→1226）；第 168 轮新增：失败最小化归档 10 例 + 归档测试、探针 7→8；新测试 1 个（1220→1221），并行 `9a65479` 另加 3 条 `@{}` P0 回归（→**1224**）；第 167 轮新增：QEMU 目标机运行（3 target × `-O0/-O2`，6 次串口计算断言）、证据报告 `target_machine_runs`；第 166 轮新增：证据脚本 `scripts/conformance-report.ps1` + `docs/l9.5/conformance-report.json`、H2 stdout 差分 2 例、跨目标五档、conformance 用例清单打印；P0-26、GL-04a Drop 主体、G8-0 OOM→panic、P17-5 类型矩阵 26/26、GAP-01/02/18 已关闭（GAP-01 第 161 轮补漏：数组越界 place 路径）、GAP-03 部分（第 142–158 轮 + 第 163 轮跨架构原子序）、GAP-07 部分（第 157 轮）、GAP-25 部分（第 159–170 轮）、GAP-24 部分（第 162 轮：DAP 标量局部/参数）；待修清单第 162 轮：package.sh Linux 28/28、L7d 核对闭环；Drop trait/pattern binding/泛型 move/panic=abort、GL-09 地基均未做）。
4. **不要重做 L8/L9**：L8 核心、L9 dyn/闭包已收口；D66 H3 已落地（第 126 轮）。**用户 2026-12-15 指示“开始并每轮结束自动下一轮”，2026-12-16“继续”续期 40→50（第 188 轮 = 46/50 轮；目标第 4/10 轮）**；本轮按待修清单补 >32 固定数组（前 32 字段 + `... (N total)`；`.len` 真实；`a[≥32]` 明确报错）；**此前暂停已执行，D88/GL-11 与清单核对完成；本轮为目标续跑**；下一轮建议：继续待修清单（DAP 聚合/多帧/完整表达式、CI 实跑、§18.8、UEFI 服务表、Linux 全量）或 GAP-25 收尾（parser 完整等价性、Linux 宿主原生全量构建/测试、真机）或 GAP-03 线程/锁/SMP/litmus 或 GAP-07 撤销/UserPtr 或 GL-11（GAP-28..31，当前 1.0）。
5. **不要提前写编辑器/Pure**：D72 Gate-L 未过，编辑器/UI/Pure 只读文档、不写代码；L9.5 是当前语言出口。
6. **Gate-L 执行计划**：`docs/l9.5/implementation-plan.md`（GL-04a..f）、**`docs/l9.5/gl-08-platform-contract-plan.md`（GL-08，已补齐）**、`docs/l9.5/gl-09-floor-hardening-plan.md`（GL-09）、`docs/l7/stability-gate-plan.md`（GL-10）、`docs/l7/dogfood-plan.md`、`docs/l7/contract-generation-plan.md`；先按 GAP-03 收尾 → GAP-07/25 → 其余 GL，不跳。

---

## 10. 需要用户注意的未决项

- `dyn Trait`（L9c）与 `更多 ARM 目标`（L7d）尚未做——后者属构建矩阵。
- **D75 手动释放出口（第 173 轮已修正）**：`vec_free`/`string_free` 已降级为 **必须 `unsafe`** 的兼容 API（安全上下文报 `E-UNSAFE-REQUIRED`；回归 `checks.rs::free_builtins_require_unsafe`）；`Drop` trait/pattern binding/泛型 move/`panic=abort` 仍缺，别把"手动释放需 unsafe"当成"RAII 已完成"。
- **GAP-01..31 全开（P0=GAP-03/07/25；GAP-28..31 当前 1.0/GL-11 P1 必过）**：安全子集（GAP-01/02/03）修好前，对外不得写"安全子集无 UB"；不要用微基准/waiver 充性能证据（GAP-13）。
- `Pure系统开发\drivers` 目录仍不存在（D57 说早期驱动放那，系统侧未开工；语言侧原语已备齐）。
- **AI 铺路 / 加速器基础设施（2026-12-15 用户决定）**：**当前不做、不纳入语言设计/1.0/三环**；原 AI 铺路方向与调研设计已从 `Man语言-待修清单.md`/`Man三环Gate清单.md` 移除。未来若需要，**单独立项、独立仓库，在完整 Man 上改**；后续自动轮次按待修清单主线推进，不排此方向。
- 1.0 冻结时的 1.0 门（安装 PARTIAL、coverage fuzz、Linux install.sh/全量测试）按 19 章 OQ 处理过；
  之后没有新的冻结重审——如需重审请先问用户。
