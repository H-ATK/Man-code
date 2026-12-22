> **D102（2026-12-22 用户计划校准：1.0 覆盖语言设计清单全部项/全部线路；主线先、其他后）**：**1.0 完整交付 = Gate-L 核心 + 全部设计清单线路/产品线**（含嵌入式、编辑器、Pure/PC、UI/驱动、服务器完整栈 GAP-27、Man-App、N/MR/CC/UX、H4 等原 1.x 规划项）；**不推 1.x、缺一项不算 1.0**；**D96 的“服务器 1.x/不进 1.0”与 D101 的“产品线不纳入 1.0”条款由 D102 覆盖**；**主线核心先、其他线路后**（不抢 P0/资源；D72 阶段不变；修复 AI 支线排在主线后）；不新增 Gate/语法，不改 D90/测试，BOMB-01 既有清单不变；仍排除宏/L10、GPU/W2/原生游戏、P5/W3、完整 U5、认证等后-BOMB/非目标；当前主线暂停 B3-R20、修复 AI 待命；详见 19 §4.25。

# Man 语言开发 · 每轮交接清单（规划清单；2026-12-19 已迁入项目仓）

> **📣 Lead 留言（2026-12-22，给主线 AI / 修复 AI）**：用户明确：**语言设计清单全部项都在 1.0**，包括嵌入式、编辑器、Pure/PC、UI/驱动、服务器完整栈等；**先推主线，其他后面**。D102 已校准：D101 的“产品线不纳入 1.0”和 D96 的“服务器 1.x”作废；**1.0 完整交付 = Gate-L + 全部设计清单线路（含原 1.x 规划项；仍排除宏/L10、GPU/W2/原生游戏、P5/W3、完整 U5、认证等后-BOMB/非目标）；BOMB-01 既有清单不变**；当前主线暂停 B3-R20、修复 AI 待命；收到请在下一轮汇报/交接确认已读。详见 19 §4.25。

> **D101（2026-12-22 用户计划：1.0 完成语言设计清单全部线路；主线先、支线后）**：**1.0 = Gate-L 核心 + 全部主线/支线**；支线不推给 1.x；D93/D94/D97/D98/D99、待修/工具链/文档/测试/CI/打包均属 1.0；缺一项不算 1.0；**先完成主线核心，再做支线**（支线不得提前抢 P0；修复 AI 支线排在主线核心完成之后；恢复并行需用户明确）；不新增 Gate/不改 D90/语法/测试/BOMB must；**D102 校准：产品/平台线（编辑器/Pure/嵌入式/D95/服务器完整栈等）也纳入 1.0**（阶段按 D72/D96；BOMB-01 既有清单不变）；当前主线暂停 B3-R20、修复 AI 待命；详见 19 §4.24。

> **📣 Lead 留言（2026-12-22，给主线 AI / 修复 AI）**：**D100 已定：Android native `.so`/JNI/NDK target 彻底取消**，已从设计/规划/清单/当前验收/CI/TODO 移除（19 §4.23；01/02/03/14/18/24；暴测/待修/验收）。**不得再恢复/排期/测试/写回 Android `.so`/JNI**；发现残留请删除并在下轮汇报/交接中确认已读。历史实测/修复记录中的 Android 可选条目仅作历史证据，不再作为计划/承诺。主线仍按用户要求暂停在 B3-R20，等用户指示恢复 R21；修复 AI 支线照旧，不碰 Android `.so`/JNI。详见 `设计文档/19 §4.23 D100`。

> **📣 Lead 留言（2026-12-22，给主线 AI / 修复 AI）**：D93（主线优先 + 1.0 兼容最大化 + 兼容隔离/源码分开放）已落盘 `设计文档/19 §4.16`、`AGENTS.md`、`compat/README.md`，并同步全部 10 仓。**请开工先看 19 §4.16 + `compat/README.md` + AGENTS 顶部 D93**：主线继续当前 Gate-L 核心，不因 ESP/其他兼容插队或挤占 P0；修复 AI 支线同样不得把兼容代码混入核心；后续所有兼容源码统一 `compat/<item>/`（一个兼容项一个目录、隔离/可选/非 TCB/可卸载、支持矩阵+真机证据），1.0 兼容批次排在主线核心完成后、BOMB-01 前，不推给 1.x。**收到请在下一轮汇报/交接中确认已读**；主线仍按用户要求暂停在 B3-R20，等用户指示恢复 R21。

> **📢 2026-12-19 设计文档/规划清单已迁入项目仓（所有 AI 必读）**：本清单新路径=`Man语言开发\规划清单\Man语言-待修清单.md`（旧 Desktop 根路径失效）；语言设计文档=`Man语言开发\设计文档\`；三环/暴力/交接同目录；编辑器/Pure 设计文档在各自 `设计文档\`；UI/驱动规划在各自仓 `docs\`；`workspace/design|gates|planning` 镜像已删除。双 AI 规则/锁不变（`Man本地文件\ai-write.lock`）；继续按本清单顶部“双 AI 简化规则”使用。

> **双 AI 简化规则（2026-12-19 用户）**：两个 AI 都在原仓库 `Man语言开发`、原路径；**不新建交接文件、不拆 worktree**。主线 AI 把“需要修”的功能**直接写进本清单**（原位置）；修复 AI 直接读、认领、修复、删除。写同一文件前先排队：抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重新读最新 → 改 → 原子写 → 释放；同一时间只一个 AI 写共享文件/提交/跑全量门；**不并发 `github-sync.ps1`**（它会 `git add -A`）；只 add 自己的文件。

> **长期路线（2026-12-18 用户决定，非当前 Gate-L 阻塞项）**：Man 先做系统语言地基，再做“衍生语言母体/语言平台”；详见仓库 `docs/strategy/man-language-family-platform-plan.md`（桌面副本已归档）。**Gate-L 前不实现语言族/宏/GC/UI/游戏平台；只记录需求、不改当前 Gate-L 清单。** 状态/当前轮次仍以 `status/manifest.json` 与仓库 HANDOFF 为准。
>
> **分工与协作（2026-12-19 用户指示；本清单顶部“双 AI 简化规则”）**：**本窗口 = 修复 AI，只负责修待修清单/支线内容**（§3.2 技术债/已知缺口、DAP/`lanc test`/Vec/String 小缺口、CI 偶发与测试稳定性、打包/验收缺口、清单过期条目清理）；**主线 AI 推 Gate-L 大题（P0/GL-11 等）**，本窗口不碰 P0 设计、GL-11 大题、语义/ABI/安全规则变更；core 仅修复必需且最小。**硬规则**：只 `git add` 自己拥有的文件（**禁用 `git add -A`/`git add .`**）；**不运行 `scripts\github-sync.ps1`**（会 `add -A` 带入对方 WIP）；不 `reset --hard`/`checkout -- .`/`clean`/`force`；共享文件（`AGENTS.md`、`KNOWN_PITFALLS.md`、`HANDOFF.md`、`status/manifest.json`、`docs/l9.5/*`、`21-实测记录`、手册、`workspace/` 镜像除待修清单镜像、`Man语言开发\规划清单\Man交接清单.md`）**由主线 AI/Lead 单一写者维护，本窗口不改**；`Man语言开发\规划清单\Man语言-待修清单.md` 由修复 AI 维护；全量门同一时刻只跑一个（另方在跑就只跑定向测试）；轮末只清自己的测试子进程；push 被拒只处理自己的提交、不 force/rebase 别人；WIP 混合时交 Lead/用户裁决。

> **用途**：跨窗口交接。每轮结束**必须**更新这个文件。
> 修完的条目**删掉**；新发现的**加上**；卡住的写清"卡在哪、需要谁裁决"。
>
> **清单核对（2026-12-15，三环清单 `4961d51` 校准已核对）：权威 = `Man语言开发\规划清单\Man三环Gate清单.md` v2（**2026-12-15 校准**：新增 **§0.2 三环总图与状态源分工**——R2/R3 开仓/写代码前必须补独立 `status/manifest.json`，三环总图以该表为准；Gate-L 结论 = **GL-04a/c/d 部分；GL-04b/e/f 与 GL-05/06/07/08/09/10 未完成；GL-01 部分红；剩余 P0 GAP-03/07/25 未关闭**；GL-04c 记第 142–158 轮、GL-04d 记第 157 轮；下一步 **GL-04c → GL-04d → GL-04a/b/e/f → GL-08**；COMMON-01 + GE-01..04 + GS-M1..M4 + P1–P5）。**核对结论：本仓库 HANDOFF/22 章/17 章/status 与更新后清单一致，无冲突；17 章补 §0.2 引用与 Gate-L 定义、HANDOFF/本清单补核对记录。**规范 25 文件（01–24 + README）；**唯一 1.0 门 = 17 章 §3.6.2**；22 章 GAP-01..27：**GAP-01/GAP-02/GAP-18 已关闭（第 133/138/141 轮）**；GAP-03 部分（第 142–158 轮：ISR-1/2/3/4/5/6/7/8/9 检查 + `#[blocking]`/ISR-4/ISR-8 静态 + ISR 内间接调用拒绝 + **ISR/`#[no_alloc]` 外部调用拒绝 `E-ISR-EXTERN`（第 158 轮）** + 原子序/对齐证据 + QEMU ISR 共享/异步 PIT/嵌套测试 + 15 条并发负例 + asm 内存 clobber + DCE 证据 + `Send`/`Sync` 自动推导 + 不可变 static 必须 Sync + ISR 仅 x86 目标 + `CriticalSection` 令牌/RAII + 类型可命名/防伪造 + 临界区内效果检查 `E-CS-EFFECT` + `Shared<T>` 令牌门控（Copy 纯数据 T）+ 聚合/容器 move 补齐）；**GAP-07 部分（第 157 轮：`cap_from_mmio`/`cap_mmio_*` 进 BI-25；`lanc audit unsafe` 审计 Cap 构造点与 `unsafe fn`；Cap 反伪造/反复制——未初始化/static/const/聚合复制/重复 move 全拒；仍缺撤销/派生、`UserPtr`/`UserSlice`、MMIO 解映射、跨包域/页表隔离）**；**GAP-25 部分（第 159–172 轮：conformance 正例 100 例 × 五优化级 + 负例 111 例（≥200 达标）+ 差分 smoke 6 例退出码 + 2 例 stdout + IR/MIR 确定性 + 宿主 exe 可复现（`/Brepro`；`-g` 第 165 轮修复）+ freestanding ELF 可复现 + 7 target × 五档 IR smoke + QEMU 目标机运行（3 target × `-O0/-O2`，第 167 轮；`target_runs=6`）+ 失败最小化归档（`tests/regressions/` 10 例，第 168 轮；探针 8 测试）+ 机器可读文法/判定规则（`docs/spec/man-grammar.ebnf` 64 规则 + `grammar-decisions.json` 12 条/11 优先级 + 契约测试 2 个，第 169 轮）+ parser 代表样本 26 条 + 05 §4.1.1 回填 + extern 声明返回类型修复（契约测试 4 个，第 170 轮）+ conformance 系统分组（9 类 / 211 例 / `min_total` 全过，第 171 轮）+ Linux/ELF 目标产物（musl 交叉构建）两次 clean rebuild 哈希一致 + Alpine quick smoke（第 172 轮）+ 探针 8 测试（P0-20/21 已补；P0-24 由 l-mir 回归覆盖）；第 164 轮修 2 个 P0（f32↔f64 `as` 非法 bitcast、重复结构体字段未拒绝）；第 165 轮修 Windows 宿主 `-g` 可复现；第 166 轮证据脚本 + 报告（12 tests / 100 正 + 111 负 / 探针 7）、H2 stdout 差分 2 例、跨目标五档；第 167 轮 QEMU 目标机运行（6 次串口计算断言）；第 168 轮失败最小化归档（10 例；`regression_cases=10`）；第 169 轮机器可读文法 + 判定规则 + 契约测试 2 个；第 170 轮 parser 代表样本 26 条 + 05 §4.1.1 回填 + extern 声明返回类型修复 + 契约测试 4 个；第 171 轮 conformance 系统分组（9 类 / 211 例 / min_total 全过）；第 172 轮 Linux/ELF 目标产物 clean rebuild 哈希一致 + Alpine quick smoke；仍缺 parser 完整等价性、Linux 宿主原生全量构建/测试、真机运行、CI 实跑、证据进 CI）**；**GAP-01 补漏（第 161 轮）**：数组越界默认检查在 place 路径不完整，已补齐（GAP-01 仍关闭，记录补漏）；GAP-03/07/25 是 P0；GAP-27 服务器系统软件属 1.x 生态、非 Gate-L。**第 162 轮（按用户指示先清待修清单）：`dist/package.sh` Linux 实测 28/28（修 `bin/lanc` 可执行位；含 install/uninstall 全链路）；`lanc dap` 标量局部变量/参数（GAP-24 部分）；L7d 剩余核对闭环；1196→1201 测试 / 99 诊断码不变。** 当前代码基线/测试数只认 `status/manifest.json`（第 188 轮 1250 测试 / 99 诊断码）。计划：`docs/l9.5/implementation-plan.md`（GL-04a..f）、`docs/l9.5/gl-08-platform-contract-plan.md`（GL-08）、`docs/l9.5/gl-09-floor-hardening-plan.md`（GL-09）、**`docs/l7/stability-gate-plan.md`（GL-10，D81 稳定性门）**、`docs/l7/dogfood-plan.md`、`docs/l7/contract-generation-plan.md`。**Gate-L 项：GL-04a..f + GL-08 + GL-09 + GL-10 + GL-05/06/07 + GL-01 + COMMON-01。****⚠️ GL-01 性能门须按 D70 语义重测；vec_free/string_free 自第 173 轮起必须 unsafe（D75 对齐）；GAP-17 仅第一刀（OOM→panic），try_*/allocator 注入未做。**
> **规范全目录审计（2026-12-14）**：`Man语言开发\设计文档\` **25 个 .md** = 01–24 + README（无子目录/非 md 文件）；README 索引 01–24 齐全、无缺号/重号、题名行齐全；修正 README `D1–D72→D1–D81`/`GAP 26→27`、19 §2.4 标题 `D73–D77→D73–D81`、17 §3.2.16.1 增加 GAP-27 非 Gate-L 规则；README 补 GAP-27 服务器方向索引。**P17-5 已于第 132 轮修复：`TyData::ALL_KINDS` + `kind()` 穷尽 + `l-types/tests/matrix.rs` 25/25 矩阵（含 Format 无布局负例），硬规则 3 达成、1085 绿（第 152 轮加 `TyData::Shared` 后 26/26）。**
> **规划核对（2026-12-14 审计提交 99ce433，lead 复核）**：审计口径 = **GAP-01/02/18 已关闭、GAP-03 部分、剩余 P0 = GAP-03/07/25**、性能门按 D73/GAP-13 为 🟡（不写"已达标"）、"P0-* 队列清零"与"GAP P0 未关"分层。核对发现并修正：① 22 章 GAP-07 表行/小节标题仍写 **P1** → 校准为 **P0**（与三环清单 P0 集合、22 章 §4.0、17 章、AGENTS、HANDOFF、本清单一致）；② `status/manifest.json` 的 `open_p0` 原为空 → 填入 **GAP-03/07/25**，`open_p1` 移除 GL-04c/GL-04d（它们在 P0 列表）；`gl09_items` G9-a 注明 GAP-01/02 已关闭；`language_1_0` 乱句修正；③ HANDOFF 头部/现状/下一步仍停在**第 140 轮（1138 测试、代码基线 28e869c）** → 刷新为**第 150 轮（1171 测试 / 94 诊断码、代码基线 d358df1）**；④ `docs_commit` 指向审计提交。**下一项仍是 GAP-03 收尾**（线程/跨上下文 API、Shared/SpinLock/Mutex/Once、happens-before、SMP/litmus）→ GAP-07 → GAP-25。**目标窗口**：2026-12-14 审计核对后按用户要求重新 armed（已用 10 轮 / 上限 20 轮，续 10 轮；每轮结束自动开始下一轮）。
> **规划核对（2026-12-15 `eb74f0e` + `b3024fb` + `3980f5a` + `41b7614`）**：Pure 09/N0–N4/D84（N 轨道，D86 修订为语言中立原生、Man 不强制应用）、Pure 10/MR0–MR4/D85（MR 轨道）、Pure 11/CC0–CC3/D86（CC 轨道；PCK/兼容等级/第三方移植）与 Pure 12/UX0–UX3/D87（UX 轨道；完全本地/无云；Owner；权限可指定；UX0/UX1 纳入 P4）已入 AGENTS/HANDOFF/manifest/17/19/三环清单 §3.4/§3.5/§3.6/§3.7；N/MR/CC 为 P4 后/1.x 生态，UX0/UX1 纳入 P4 基线（UX2/UX3 为 P4 后/1.x）；均不阻塞 P1–P5、**不影响 Gate-L/P0/语言轮次**；语言侧仍按 GL-04c → GL-04d → GL-04a/b/e/f → GL-08。本清单此前未列 N/MR/CC/UX 轨道，本轮补此核对（不改变 Gate-L 结论）。
>
> **D88 校准（2026-12-15）**：本清单已加 **§0.0 系统级语言 1.0 一次性补齐（GL-11；GAP-28..31）**；**NLL、系统服务 std/async、编译期/静态/位域/const 泛型、真机/性能/验证等已进当前 1.0**，不再写 1.x。旧核对记录中的 **GAP-01..27/1.0 冻结**措辞按历史阅读；当前口径 = 本清单 §0.0 + AGENTS/HANDOFF/manifest/17/19/22 + 三环 GL-11。
>

## ▶ 当前窗口与状态（每轮原地更新，只留最新；历史进 `docs/l6/repair-index`）

> **轮次额度**：2026-12-20 第 462 轮 = 项目 **320/320**（用户 2026-12-20 “那就继续。每轮结束后自动开启下一轮。直接开40轮。如果都修完了就先在后台等着。等主线往前推。有新的内容需要修时就直接动手开始修。” → 额度 280→320（+40），**新窗口 40 轮：423–462**；当前 goal 轮次头 **40/40**（**本窗口额度用尽**；真实状态见 §顶 本轮与下方状态块））。**2026-12-21 18:39 检查**：待修无新增、§3.2 可独立项 0、修复 AI 范围文件无改动 → 按用户 2026-12-21 指示「没有要修的就直接停止并清空准备好的后续目标轮次」：**未开新 40 轮、未建 goal/定时任务，停止待命**（项目额度仍 320/320；本窗口 423–462 已收尾）。。**本清单已按用户要求瘦身**：已修项当场删除、不再保留逐轮长日志/「已修」列表；证据只进 `docs/l6/repair-<轮>-*.md` + 索引 + `docs/l7/acceptance-18.8.md` §0.4。
>
> **修复即删（用户 2026-12-20 明确）**：每修完一条并验证 → **立即从 `§3 待修清单` 彻底删除**；§3.2 只写「还差什么」（≤3 行/项）；主线如需修复 AI 协助，直接加一行。
>
> **主线状态**：R4 `122c1c6`+`c747555`（门 1540）、R5 `043d5fd`+`5347fba`（门 1552/最终 1554）、R6 `27ffe06`+`618f8ce`+`68b5866`（门 1559/最终 1566）、R7 `f7d416c`+`0cbbe15`（门 1572/最终 1577；E-UNINIT-USE=102；P-64）、R8 `bd72ae6`+`c491cc5`+`7b6a86e`（初始化分析第二刀；门 1585/0/6/130 行/561.6s；P-65；最终 1589）、**R9 `eaf0087`+`a46faaa`**（GAP-03 第七刀/GL-04a+GL-10；门 1603/0/6/131 行/758.6s；最终 1608；P-66）、**R10 `f43fc14`+`9b99434`**（GAP-03 第八刀/GL-04a+GL-11c：`mem_replace`/`mem_swap`；BI-31/BI-32；门 1615/0/6/132 行/591.3s；最终 1618；P-67；诊断码仍 102）、**R11 `7c4921b`+`73a93da`+`6f29d15`**（GAP-25 第五刀/GL-11j：QEMU 五档 15 次 + H2 随机种子 4 + 夜间 `MAN_H2_SEED_BASE`；门尝试 5：1631/0/6/132 行/811.2s；`conformance` 15；P-68；最终 1631）、**R12 `ecb0805`+`c3bc048`**（GAP-03 第九刀/GL-04a：数组元素级部分初始化 + 常量下标元素级 move/drop；`array_init` 2；门尝试 1：1633/0/6/133 行/749.4s；P-69；最终 1633）、**R13 `ebe71b7`+`0ef5329`**（GAP-07 第七刀/GL-04d：`user_slice_addr` + `user_copy_in/out` 重叠检测 + 32 位 2^31/64 位 2^47 USER 上限；`user_overlap_addr` 2；门尝试 1：1635/0/6/134 行/714.4s；P-70；最终 1635）、**R14 `4c80ce4`+`784c3c9`**（GAP-07 第八刀/GL-04d：字节级严格批量 checked 读写；`user_bytes_checked` 2；门尝试 1：1637/0/6/135 行/809.3s；P-71；最终 1637）、**R15 `6edaebf`+`a2b9877`**（GAP-07 第九刀/GL-04d：riscv32 QEMU 运行期验证 2^31 + 修 cap helper 32 位链接 + 钉住 32 位切片胖指针缺陷（R16 修）；`user_addr_limit_32` 3；门尝试 1：1640/0/6/136 行/692.5s；P-72；最终 1640）、**R16 `cfd97c6`+`ad47ba0`**（GAP-07 第十刀/GL-04d：32 位切片胖指针修复——Aggregate 16B 槽 + zext len；riscv32 QEMU 扩 UserSlice/字节级五档；R15 pin 翻转；诊断码仍 102；**测试数不变 1640**；**precheck 1 ≈298s/937 passed；官方门尝试 1：1640/0/6/136 行/784.1s/门后孤儿 0**；P-73；**最终 1640**；**D91 连续五轮 1 次过无 flake**；**R1–R16 完成**）、**R17–R19 收口**（GAP-03 第十–十二刀：for 借用遍历、`Box<T>` 非 Copy 字段部分移动、初始化 drop 标志；测试 1645；`4daad20`+`6d39663`/`dc16b1d`+`bce18ac`/`cac903d`+`a2bd79e`）、**B2 新一批 40 轮 R1–R26 收口**（B2-R26 `3ae43b3`+`e1e30bf`：GAP-28/GL-11a 函数指针静态初值 + 指针/函数指针聚合初值；测试 **1699**；诊断码 102；B2-R27 自动下一轮；B2-R20/R21 GAP-13 真实负载 6 项 + `bench/real/`；B2-R22–R26：GAP-28 字符串/常量/指针/函数指针静态初值、GAP-03 动态下标形状推广、GL-11c Box 链 for-each；`b59fb3d` LICENSE→MITNC-1.0/D92）。D90（`e878a7d`）：1.0/Gate-L 全部功能必须实现、不后置/不省略；完成度约 60–65%；**GAP-25/GAP-07/GAP-03 仍 🟡**。
>
> **dev-latest**：**一致于 `1c97f02`**（B2-R25 收口）：`updated=06:56:26Z`（SHA256SUMS 06:56:26、win 06:56:22、linux 06:52:29）；`1c97f02` release **success**（06:56:32）；`dc46234`/`79a2336`/`ffc453e` 等亦 success；**`e1e30bf`（B2-R26 收口）release in_progress**（10:38:16Z 起）→ 后续核终态。
>
> **计数**：**当前 1699**（B2-R26 收口口径；以 `status/manifest.json` 为准）；修复 AI 窗口 423–462 贡献 +13 保留；B2 增测明细以 manifest/主线台账为准；下一门 = 1699 + B2-R27 增量；修复 AI 侧组件未变：`checks` **383（1 ignored；384 总）** / `cli` **64** / `bin` **68** / `dap` **107**；**诊断码 102**（`E-*` 99 + `W-*` 3）；内建名以 03 章/BI 清单为准。
>
> **口径**：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。
>
> **2026-12-21 18:39 检查（修复 AI 待命，无新代码）**：B2-R26 已收口（`3ae43b3`+`e1e30bf`；测试 **1699**；诊断码 102；dev-latest 仍 `1c97f02`、`e1e30bf` release in_progress）；待修 **无新增**（`git diff` 无新增 `[ ]`；工作树无待修改动）、**§3.2 可独立项仍 0**（DAP=GAP-24/主线；临时目录余项=既有语义/非 Win/Linux；§18.8=外部环境/主线；UEFI=主线；性能门 GAP-13=主线；签名 1.0 不做）；修复 AI 范围文件（`edit.rs`/`dap.rs`/`cli.rs`/`main.rs`/`tests/{dap,cli,checks}.rs`）自 `6f318d3` 起**无改动** → 无回归；**按用户 2026-12-21 指示「没有要修的就直接停止并清空准备好的后续目标轮次」：未开新 40 轮、未建 goal/定时任务，停止待命**（项目额度仍 320/320）。顺手清单维护：`LICENSE` 口径 MIT→**MITNC-1.0**（`b59fb3d`/D92，source-available；非 OSI 开源）；状态块/计数改为当前真实值。
>
> **本轮（462·新窗口 423–462 第 40 轮/终轮；项目 320/320、goal 40/40；无新代码）**：**R16 发布终态确认**：`ad47ba0`（R16 收口）**success**（09:28:05）→ dev-latest 一致于 `ad47ba0`（`09:28:01Z`；run 09:16:53–09:28:05 ≈11min 偏久但成功）。**R17 WIP 窗口末仍在编辑**（`crates/l-hir/src/check.rs`、`crates/l-mir/src/lower.rs`、`crates/l-types/src/lib.rs`；GAP-07 后续 32 位容器/聚合布局；未进 precheck/门；未触碰；主线下一窗口续）。**新窗口 423–462 收尾**：修复落地 423（DAP output 事件）、424（stepIn+pause 竞态）、425（跨命令 TEMP 清扫）、426（stepOut 返回地址守护）、428（edit CRLF）、429（edit BOM）、430（edit --script BOM）、431（DAP 门满载测试硬化并删主线登记待修；R11 门验证）；427/432–462 待命/巡检 + R11–R16 收口核对（D91 门中只读、不跑 Cargo/不提交；435 主动跳过提交）；主线 R10 1631→R11 1631→R12 1633→R13 1635→R14 1637→R15 1640→R16 1640（测试数不变），**D91 连续五轮 1 次过无 flake**；发布链到 R16 `ad47ba0`；本窗口主线未新增待修（431 删掉的那条未再现），§3.2 可独立项全程归零；**当前 1640**（修复 AI 贡献 +13）；**Gate-L 未过、无发布**；诊断码 102；GAP-25/GAP-07/GAP-03 仍 🟡；D90 约 60–65%；**项目 320/320、goal 40/40 → 本窗口额度用尽**（真实状态写入本清单；R17+ 由后续窗口/主线续接）。证据 `docs/l6/repair-458-462-d91-standby-r17-wip-window-end-2026-12-20.md`；索引加 458–462 行；acceptance §0.4 加 17:28 复核。**此前（457 等）**：**此前（453 等）**：**此前（448 等）**：**此前（443 等）**：**此前（439 等）**：**此前（433 等）**：**此前（432 等）**：**此前（431/430 等）**：**此前（429 等）**：**此前（428 等）**：**此前（427 待命巡检等）**：**此前（426 等）**：**此前（425 及 423 等）**：**此前（424 及 423 等）**：**此前（423 及窗口 383–422 收口）**：**此前（窗口 383–422 收口）**：**此前 383–421**：**此前 383–420**：**此前 383–419**：**此前 383–418**：**此前 383–417**：**此前 383–416**：**此前 383–416**：**此前 383–413**：清单瘦身（`06d0536`）；模式互斥 + `--run -o <相对名>`（`d9bcd27`）；选项解析缺口 + `--run` 宿主限制（`ecadc15`）；`dap` 拒绝多余参数（`97f0853`）；`edit` 二选一/缺值 + `build/run -O9` exit 2（`7eec093`）；`audit unsafe` 拒收未知选项（`96f4ae2`）；LSP 状态机（`b79fa16`）；DAP 状态机（`85bda92`）；包名路径穿越（`3552f24`）；`target list` 损坏告警（`268f833`）；`edit` 非 UTF-8 数据丢失（`c1758f6`）；`doc` 参数（`0362c45`）；`run --freestanding` 构建前拒绝（`125ec66`）；D16 额外文件/重复条目（`d8bc7e0`）；`--emit-ir/mir -o`（`bc6a228`）；D16 rooted 路径逃逸（`e51843e`）；build/run 参数校验（`0cebc4f`）；`new` 写 mans.lock（`993f38d`）；`mans.toml` 重复键（`9398316`）；target add host 重复副本（`aecd26f`）；dap/doctor 死 PID 清扫（`f0f8713`）；D16 安装器文件回归修复（`fc7d530`）；Windows 保留设备名（`e383965`）；陈旧 lanc/man-test/boot-image 清扫（`f15c2d4`）；target tar 单层顶层目录（`76a8706`）；release `e383965` 验证 Inno 通过（408）；`.tar` 长路径（`4622b00`）；D16 反斜杠路径（`d81735e`）；`--hover --at` 静默 exit 2（`70895eb`）；target add 空白/结尾点 triple（`7e0a9c9`）；`.tar` 同名条目（`b613728`）；清单清理 §0.x 陈旧/重复块 + BOM/控制字符清理（`ecaeb04` 等，415）；BOM token 偏移（`2c0a880`，416）；doc 解析错 exit 1（`4f5bf75`，417）；D16 大小写变体（`01e23d3`，418）；build --freestanding 产物 `.elf`（`eec0085`，419）；test --filter 标签匹配（`ea52847`，420）；DAP 条目标题措辞修正 + 发布核对（421）；窗口收口（422）；DAP 输出转发（`773de63`+`f89e8a9`，423）；stepIn 长调用 pause 竞态（`604a97b`，424）；跨命令临时清扫（`ba8068c`，425）；stepOut 返回地址用户断点守护（`b1ae4b0`，426）；待命巡检（427，无代码）；edit CRLF 修复（`ec60c7d`，428）；edit BOM 修复（`ae2649b`，429）；edit --script BOM（`c998360`，430）、DAP 门偶发测试硬化（431）；待命巡检（432，无代码）；R11 收口核对（433）；D91 门中待命 + R12 收口核对（434–439）；D91 门中待命 + R13 收口核对（440–443）；D91 门中待命 + R14 收口核对（444–448）；D91 门中待命 + R15 收口核对（449–453）；D91 门中待命 + R16 收口核对（454–457）；R16 发布终态 + R17 WIP 观察 + 窗口收尾（458–462）；均已留档索引/证据。

>
> **用户 2026-12-21 约 09:0x 指示：本轮（B2-R22）结束后先暂停** → R22 收口后已暂停；随后恢复并完成 B2-R23、B2-R24（后续未再暂停，自动进入下一轮；下一轮 B2-R25）。
> **用户 2026-12-21 约 13:5x 指示：本轮（B2-R25）结束后先暂停** → R25 收口后暂停（不自动进入 B2-R26），待用户恢复。
>
> **用户 2026-12-21 约 22:0x 指示：先清除后台准备的待发送自动目标，然后重新开 40 轮并继续，每轮结束后自动开始下一轮** → 后台待发送自动目标已清除（无定时任务/无后台作业）；**旧 goal（B2，暂停 30/40）已终止/清除**；**B2 在 R30 收口（`1756b0e5`，30/40）后终止**；**新一批 B3 R1–R40 从 `1756b0e5` 起**（新台账 `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md`、新 goal `goal-e5e84fad` max 40 armed）；B3 起每轮结束后自动开始下一轮（B3-R40 后收口）。（前：约 09:0x B2-R22 后暂停、约 13:5x B2-R25 后暂停、约 21:1x B2-R30 后暂停均已执行，恢复/重置后推进。）
>
> **D91（2026-12-20 用户批准：质量不降提速）**：**主线 precheck/全量门运行期间，修复 AI 只读/证据草稿/待命：不跑 Cargo 测试、不提交、不改共享文件；门结束主线提交/释放锁后再恢复**（避免 P-48/P-51 重跑与 DAP/checks 满载 flake）。修复 AI 要跑全量门先确认主线未跑；同一时间只一个全量门；紧急 P0 写待修/通知主线。非门窗口继续独立待修；每修完一条即删；证据只进 docs/l6 + 索引 + acceptance；详见 19 §4.14。

---

## 0.0 系统级语言 1.0 一次性补齐（2026-12-15 用户要求；直接进当前 1.0）

> **用户明确**：应用语言只是可选拓展、甚至可以不考虑；**Man 只走系统级语言方向**；**能补的直接一次性补上，直接进当前开发（当前开发就是 1.0）**；**不另设“1.0 冻结/1.0 后版本”，不把这些推到 1.x 再说**；**不新建文件**，就补在原清单。
> **范围**：内核/驱动/裸机 + OS 用户态系统服务（FS/网络/安全/服务）；**不包含应用/UI/WebView/脚本/L10**；应用侧走 Pure 的 C ABI/WASM/RZ/VM（D86），Man 不塞应用糖。
> **通用宏不纳入系统核心**：用 const 泛型/const eval/静态初始化/位域/寄存器布局/编译期断言/受限编译期代码生成替代；通用宏/L10 留作非核心，不阻塞系统语言。
> **验收**：以下全部进 **Gate-L 的 GL-11**（与现有 Gate-L 合并验收，不新增版本/冻结门）；P0 仍为 GAP-03/07/25；新缺口登记 GAP-28..31（P1，1.0 必过）。

- [ ] **GL-11a 编译期/静态能力（GAP-28）**：const 泛型 + 完整 const eval + 静态聚合初始化 + 位域/寄存器布局 + 编译期断言 + 受限编译期代码生成；`static`/`const` 支持结构体/数组/设备表；无通用宏的等价系统表达能力；编译期/单态化/代码体积预算。（🟡 **2026-12-19 首刀 `0695dfe`**：`const` 标量/单层聚合读 + `static` 聚合初始化（数组/结构体/嵌套/`const` 引用/零值）+ `static` 初值类型检查；**需修复项见 §3.2「GL-11a 首刀遗留」；主线继续项见 `docs/l9.5/gl-11a-const-static-2026-12-19.md` §6**；其余未做）
- [ ] **GL-11b NLL/借用精度（GAP-29）**：NLL 纳入当前 1.0；真实驱动/内核借用模式（条件借用、返回引用、结构体字段借用、临时生命周期）回归；诊断解释 NLL；不再用“1.x 后可选”推迟。
- [ ] **GL-11c 系统服务标准库（GAP-30）**：host std/allocator/TLS/threads + `Box`/`HashMap`/完整 std 的系统服务子集 + async/事件循环库（系统服务用，不做应用框架）；`no_std`/`#[no_alloc]` 子集保持；应用/UI 不纳入。
- [ ] **GL-11d 真实硬件/性能/独立验证（GAP-31）**：x86_64 真机 + UEFI、Cortex-M/SBC 至少各一；SMP/中断/DMA/IOMMU；真实驱动/内核/Pure 系统服务 dogfood；真实负载性能（非微基准/waiver）；独立评审/证据可复现。
- [ ] **GL-11e 调试/测试/工具链**：DAP 多帧/CFI/完整变量/panic 故障帧；`lanc test` 剩余（参数化、断言宏/失败消息、shuffle、跨文件导入/fixture；`assert_eq` 已做（BI-27，第 203 轮；同类型标量；无失败消息/字符串/聚合/枚举比较）；**第 211 轮自动注入退出型 `#[panic_handler]`**（无 handler 时 `exit(9)`+`loop {}`；`assert_eq` 失败立即 `FAILED (exit 9)`；已有 handler 不覆盖），证据 `docs/l6/lanc-test-auto-panic-2026-12-17.md`、`docs/l6/lanc-test-assert-eq-2026-12-17.md`、`docs/l6/lanc-test-2026-12-16.md`）；**P2 panic handler 挂死已由 `--timeout` 兜底（第 200 轮）；用户自写 `loop {}` handler 仍等超时（不强制替换）**；CI/Linux 全量；full 安装包/干净 VM；可复现构建/证据脚本（与 GAP-24/GL-01/GL-10 合并）。
- [ ] **GL-11f SMP/内存模型/ISR/DMA/IOMMU**：SMP 锁/调度/优先级反转、弱内存序/litmus、DMA/IOMMU、ISR 嵌套/抢占/超时/取消（GAP-03/23 收口）。
- [ ] **GL-11g Cap/UserPtr/撤销/地址空间**：Cap 派生/撤销/epoch、UserPtr/UserSlice、syscall copy/validate、共享内存/设备能力、跨包域/页表隔离（GAP-07/GL-04d 收口）。
- [ ] **GL-11h FFI/ABI/host std/PlatformSpec/allocator**：C ABI 稳定、回调/varargs/unwind 边界、TLS/线程、allocator/`Region`、PlatformSpec、C 库/固件链接（GL-08/GAP-10 收口）。
- [ ] **GL-11i Drop/RAII/panic=abort**：Drop trait、泛型 move、pattern binding、panic=abort 资源清理规则、double drop/use-after-move 全路径（GL-04a 收口）。
- [ ] **GL-11j 编译器正确性**：GAP-25 收口（conformance/探针/差分/跨目标/真实目标运行/独立评审/证据脚本化）；不再只以测试数量计。
- [ ] **GL-11k 稳定/ABI/edition**：GL-10 稳定性门、C ABI/驱动/内核 ABI、edition/弃用/迁移/回滚；**不另设“冻结 1.0”**，按当前 1.0 完成门执行。
- [ ] **映射到现有门**：GL-04a..f（泛型/Drop/并发/Cap/可见性/人体工程学）、GL-08/09/10、GAP-03/07/10/24/25 仍在；GL-11 只补未覆盖项并收口，不重复造第二套。
- [ ] **非目标（不补/不进系统核心）**：应用语言、应用 SDK、UI/L10/WebView/Electron、通用宏、C++ ABI、动态加载、形式化/认证（GAP-26 可选）、服务器/本地 AI/GPU/W3/PCK/UX 轨道（按各自原边界）。

> **AI 铺路/加速器基础设施（2026-12-15 用户决定）**：当前不做；不纳入语言设计/1.0；原 AI 铺路方向与调研设计已移除。未来若需要，**单独立项、独立仓库，在完整 Man 上改**，不进本语言仓库/1.0。

---

## 0. 每轮固定动作（缺一不可）

- [ ] 跑 `scripts\check.cmd` → 必须 **exit 0**
- [ ] 更新 `Man语言开发\设计文档\` 的 **17 / 19 / 21 章** 与 `AGENTS.md` 状态源（测试数 + commit）
- [ ] `git commit`（中文提交信息，功能提交与"状态源同步"分开）
- [ ] 工作树干净、**无垃圾产物**（`.exe/.elf/.o/.ll/.log` 不得留在仓库；`target/`、`dist/stage/`、`dist/out/` 已忽略；**产物不入库**，用 `scripts/publish-artifacts.ps1` 发到 `dev-latest`）
- [ ] 运行 `powershell -NoProfile -ExecutionPolicy Bypass -File scripts\github-sync.ps1 -Message "..."` **同步到 GitHub**（只源码；不打 tag、不发 Release、不 bump 版本）
- [ ] 更新**本清单**
- [ ] **检查窗口 token 缓存**（见 §1）

---

## 0.1 语言安装器 full 包（D53，1.0 后必须做）

- [x] full 包已落地：私有 LLVM/LLD + MSVC CRT/UCRT/SDK 库；静态 CRT；`find_tool` 顺序 `MAN_LLVM` → `MAN_HOME/lib/man/llvm/bin` → exe 相对 → `PATH`（`doctor` D4/D5/D6 同一套）；Linux `.deb`/`.rpm` 与 Windows full/Inno 由 release 构建；Inno 验收在 release `e383965`/`d81735e` 转绿（`docs/l7/acceptance-18.8.md` §0.4/§1、`docs/l7/install-d61-2026-12-13.md`）。
- [ ] D53 仍缺：Windows SDK **头文件**未打包（当前 lanc 不编译 C/头文件；要编译 C 源码/生成绑定时才需要）；host sysroot 决定（Linux glibc/musl）。
- [ ] 干净 Windows/Linux VM 完整验收、slim 包标注「开发者版」→ 见 §3.2「§18.8 安装验收」。

---

---

## 0.2 工作区与外部大文件（D54）

- [x] 语言仓库：`target/`、`dist/out/` 移出到 `C:\Users\20823\Desktop\Man大文件`，仓库内只留 junction；Git 忽略。
- [x] 根目录 `环境准备\下载大文件.ps1`（中文名）+ `大文件清单.json` + `说明.md`；支持已有 LLVM 或按官方 SHA256 下载；Rust 1.100.1 缺失时用 rustup 安装。
- [ ] 其他仓库：`环境准备\检查环境.ps1`（只检查 `lanc`，不下载 LLVM）。
- [ ] 四个仓库 AGENTS 写明：源码/文档/测试全入库；大文件外置；不在源码目录下载。
- [ ] 以后新增/迁移项目按同一规则：源码全量入库，大文件走外部目录 + 中文下载脚本（仅语言仓库需要）。

---

## 0.3 编译器主从（D55）

已完成：stage0（Rust `crates/` 的 `lanc`）是唯一官方/主力（构建/发布/CI 只用它）；bootstrap stage1/stage2 仅自编译验证、不替换/不入库/失败不阻塞；新特性先改 stage0 再同步 bootstrap；规则已写入 AGENTS.md「编译器主从」。

---

---
## 0.4 UI 库（D56）

- [x] 桌面清单已落盘：`C:\Users\20823\Desktop\Man应用ui库\docs\Man应用ui库-开发规划清单.md`（U0–U5、MVP 控件、测试/性能/发布/协作）。
- [ ] UI 库 AI：先做 U0（契约/骨架/headless harness），再按清单进 U1；U1 等 L8 的 `String`/`Vec`/`Result`/`?`/切片。
- [ ] 语言 AI：只补 UI 所需语言能力（L8/L9），**不写 UI 控件/布局/渲染**；缺能力登记 OQ。
- [ ] 编辑器/系统：只提 `MU-REQ`、只消费 `man-ui` 发布包；不复制控件、不把 UI 源码搬进本仓库。

---
## 0.5 驱动库（D57）

- [x] 决策：早期驱动放 `Pure系统开发/drivers/`，按可移植驱动包写；启动驱动留系统；ABI 稳定/多消费者后再拆 `Man驱动库`。
- [ ] S4 前先写 `docs/driver-model.md`（DriverOps/OS 胶水、MMIO/IRQ/DMA 生命周期、错误/超时）。
- [ ] 语言侧先补 `Volatile<T>`/`Mmio<T>`/volatile place、`Cap<Mmio<T>>`、`fence`；不按驱动逐个改编译器。
- [ ] APIC/IOAPIC/MSI、DMA/IOMMU、PCI/ACPI、物理页分配器在 `Pure系统开发` 做，不放进语言仓库。
- [ ] 驱动仓库拆分条件：ABI/DDK 稳定 + 至少两个消费者/独立发版；不做一驱动一仓库。
- [ ] **D58 覆盖顺序**：P0 GPIO/UART/定时器/中断/I2C/SPI/PWM/ADC → P1 DMA/MMIO/PCI/framebuffer/block/input/network → P2 USB/audio/RTC；P3 WiFi/GPU/camera 不承诺。
- [ ] 先 HAL/DriverOps + 类驱动，再做具体设备；平台先 x86 QEMU/UEFI，再一个 Cortex-M、一个 SBC。
- [ ] 语言只补原语：`Volatile`/`Mmio`/`fence`/`packed`/函数指针/更多 ARM 目标；不按驱动加语法。

---
## 0.6 安装/卸载零残留（D61）

已落地并验收：Windows 便携 zip（`install.ps1`：HKCU 用户 PATH 精确增删）、Inno 安装包（`inno.iss` + `inno-smoke.ps1`）、Linux tar（`install.sh`：manifest 白名单/`created_root`/`--force` 升级清旧/`--modify-path` 标记块/`../` 拒绝）、deb/rpm（包管理器删除；release linux-full 构建）、统一 `install-manifest.json` schema；零残留快照（`install-snapshot.sh/.ps1`）与 QEMU+Alpine 真实 Linux 实测 ALL PASS；证据 `docs/l7/install-d61-2026-12-13.md`、`docs/l7/acceptance-18.8.md` §1。
- [ ] 仍缺：**干净 Windows VM** 端到端（安装→doctor/new/run→卸载→重装升级）→ 见 §3.2「§18.8 安装验收」；签名按 D48 1.0 不做。

---

---

## 0.7 暴力测试（D66）

H0 确定性 smoke（`check.cmd` 必跑）、H1 结构化语法 fuzz（check 串行 120 例；`scripts/fuzz-long.ps1` 长跑 2000 例）、H2 差分骨架（`#[ignore]`）、H3 压测（`stress-h3.ps1`：1 万函数/1 万字段/10 万行/200 层）均已落地；旧细化指标/长跑记录见 AGENTS「暴力测试」与 `docs/l7/fuzz-stress-plan.md`。
- [ ] H4 coverage-guided fuzz 按 OQ-U-02 列 1.x；1.0 不硬塞。

---

---

## 0.8 提前释放 `drop(v)`（D68；D90 后并入 1.0，见 GL-04a/GL-11i）

已落地：MIR `Drop`/`Statement::Drop`、`drop(v)` 内建（move + 析构 + drop 后不可用）、`Vec`/`String` 析构与 `E-DROP-*`/`E-USE-AFTER-MOVE`/`E-DOUBLE-DROP` 等（第 128–129 轮起；回归 `replace_drop`/`tests/checks.rs`）。剩下的是 GL-11i（Drop trait、泛型 move、pattern binding、panic=abort 资源清理规则）→ §0.0/§3.2。

---

---

## 0.9 文档状态单一源（D69）

- [ ] 当前测试数/诊断码/阶段/门禁只认 `HANDOFF.md` + `status/manifest.json`；不要从 21 章历史数字里猜。
- [ ] `README`/`17`/`18`/`21` 只引用当前值；21 是历史证据，18 旧表 58 条只作历史（源码 `codes::ALL` 当前 **102**）。
- [ ] 开工顺序：`HANDOFF` → `status/manifest.json` → `AGENTS` → `KNOWN_PITFALLS` → 对应规范章。
- [ ] 并行 AI 的 WIP 在 status/HANDOFF 如实写，不替它提交/回滚。
- [ ] 自动生成脚本后续做；本轮先手工同步。

## 0.10 F-4 重裁（D70，P0-26）

已实现（第 127 轮）：默认所有 `-O0..-O3/-Os` 都检查整数 `+ - *` 溢出；`unchecked {}` 是性能承诺（UB）；`--overflow-checks=off` 仅显式 C-like 逃逸；`Wrapping<T>`/`wrapping_*` 1.x。当前口径以 AGENTS「F-4 已撤销（D70）」为准（不再跟随优化级别回绕）。

---

## 0.11 1.0 定位与第一周体验（D71）

- [ ] 对外只写“内核/驱动/裸机能力安全语言”；不写“通用语言/更好的 Rust”。
- [ ] 写一份《语言参考手册》+《第一个 UART 驱动》+《不变量清单》；**另：GL-05 要交付完整清单（27 关键字/属性/BI-01..25/概念/工具/诊断）+ 零基础详细教程（桌面 `Man语言-零基础教程.html`，仓库 `docs/manual/00-零基础教程.md`）；每节概念→例子→输出/错误→常见坑；例子标当前可用/1.0 规划并逐例校验。**
- [ ] 找一个非作者用户/AI 只读文档写 UART 驱动，卡点补文档。
- [ ] UI/编辑器/OS 是产品，不是 1.0 语言采用理由；应用层等 1.x。

## 0.12 三阶段严格串行（D72）

- [ ] **Gate-L（语言出口）**：1.0 门 + L8 + L9 + L9.5 + **GL-11（D88/D90）** + 手册 + dogfood + 契约生成 + COMMON-01；权威 `Man三环Gate清单.md`、17 章 §3.7。
- [ ] Gate-L 未过：**不写编辑器/UI/Pure 代码**；不搞 B 期、S0–S2 原型并行、U0 立即开始。
- [ ] **Gate-E（编辑器出口）**：U0–U2 + E0–E5；**Gate-S（Pure）**：S0–S7；缺能力回上一环补。

---

---

## 1. 停止规则（重要）

- 每轮结束前看当前窗口的 **token 缓存用量**。
- **超过 900M（900,000,000）token → 立即停止**：不再开始下一轮，在本文件顶部写
  `⛔ STOPPED: <日期> 缓存 <数值>`，并把这轮成果提交干净。
- 未超时：**自动开始下一轮**（用户已授权连续推进，不必等确认）。
- **缓存值怎么读**：优先看 DSH GUI 的会话用量/上下文计数（`cacheRead` 累计）；若读不到，
  按"每轮新增 token ≈ 本轮工具输出 + 对话"保守累加，记在 §1 末尾的 `缓存记录` 行里，
  并在每轮收工时更新（格式：`缓存记录：<时间> ≈ <数值>`）。
- 若工作被"设计决策"卡住（需要用户拍板）：**不要干等**——在 §3 登记，然后继续做不依赖它的下一项。

**缓存记录**：由 DSH GUI 会话用量读取（旧记录已清，历史见 `git log`）。

---

## 2. 顺序（当前口径：D90；旧 L6/L7/L8/L9 阶段记录已清出，历史见 git/`设计文档/21`/`docs/l6`/`docs/l7`）

- **主线 AI**：Gate-L 大题（D90/17 章 §3.7：GAP-03/07/25、GL-11a..k、GL-04b、GL-08/09/10、手册/dogfood/契约/COMMON-01、UEFI 等）；台账 `docs/l9.5/mainline-40-rounds-2026-12-20.md`、三环 `Man三环Gate清单.md`。
- **修复 AI**：按本清单 §3.2 未修项 + 用户 2026-12-20 指示（修完并验证 → **立即从本清单彻底删除**）；不碰主线特性/共享文件（HANDOFF/manifest/21/KNOWN_PITFALLS/docs/l9.5/docs/manual/AGENTS）。
- **顺序**：不影响后面的小项按 §3.2 自上而下；影响后面规划的项按 §2.1 先修。

### 2.1 优先级例外（用户 2026-12-11 补充，**优先于上面的顺序**）

> **如果本清单里有"影响后面规划任务"的条目，先修那一条**——哪怕它不在当前顺序位上。

- 判断标准：**"不修它，下一项是不是只能假装完成？"** 是 → 先修。
- 典型：`MIR 缺 span` → 语句级行表做不了 → `lanc dap` 整个卡住；或某个 P0/P1 让后面的验收假绿。
- 修完：在本清单**删掉那一条**，然后**回到原顺序**继续。
- 不要用这条当借口乱序：只有"真的挡住后面"才算。

---

## 3. 待修清单（修完就删；已修项立即彻底删除，不保留「已修」列表）

### 3.1 需要用户裁决（不能自己定）

（当前无待裁决项；原 bytescan 机制/复合赋值已核验并从清单删除。**D90（2026-12-20）：OQ-U-05/06/07/08/09 已全部裁决纳入 1.0 必须实现、不后置；见 19 §4.13。** 旧 §4.1/§5.1 遗留：shifts waiver 已批、OQ-U-01/02 已裁；OQ-U-03/OQ-17-04/05 等 2026-12-12 条目已被 D82/D88/D90 与 §18.8 覆盖/收口——如主线认为仍待裁，请直接在本节重登。）

### 3.2 技术债 / 已知缺口（可以自己做）

> **修复即删规则（用户 2026-12-20）**：修完并验证的条目**立即从本清单删除**（不留「已修」记录、不写逐轮长日志）；证据写 `docs/l6/repair-<轮>-*.md` + 索引 + `acceptance-18.8` §0.4。新增条目 ≤3 行、只写「还差什么」；主线如需修复 AI 协助，直接在本节加一行。

- [ ] **DAP 长期剩余（主体已实现：断点/单步/pause/栈帧/局部变量/输出转发/stepIn-pause 竞态/stepOut 返回地址用户断点守护，`dap` 107 测试；**以下均属 GAP-24/GL-11 主线范围**，修复 AI 不再单列）**：DWARF CFI / 内联帧（当前仅 PE `.pdata` 展开、单线程）；跨平台/裸机 DAP；行表回跳（273；LLVM 同值常量物化调试行，GAP-24 质量）；`next`/`stepOut` 对 `jmp`/优化尾调不识别（当前 `-g -O2` 内联不可达）；词法块结束隐藏启发式边界。
- [ ] **DAP 测试偶发超时 flake（修复 AI 范围；测试稳健性）**：`dap_exception_step_in_then_continue_ends_process`（`recv_timeout(20s)`，`dap.rs:175`）与 `dap_pause_during_step_in_into_long_call_then_continue`（`dap.rs:15980`）在机器高负载时偶发超时（R26 precheck 尝试 2、R27 门尝试 1、R29 门尝试 1 各 1 次；低负载 `dap` 107/107 通过；三轮均未改 DAP）。建议提高该等待超时/对慢启动预热或重试；不阻塞主线。；**B3-R5 precheck 尝试 2（2026-12-22 00:45:24–00:49:56）又现 1 次（第 4 次；该次 precheck 仅此 1 失败，重试尝试 3 通过；主线改动无关）**
- [ ] **临时目录卫生（巡检项；403/406/423/425 清扫已补齐）**：强杀/退出残留已有启动清扫——`lanc lsp` 清 `man_lsp-<pid>`（311）、`lanc dap` 清 `lanc-dap-<pid>`/`man-dap-*-<pid>`（403）、`lanc doctor` 清 `lanc-doctor-smoke-<pid>`（403）、编译清「死 PID 且最新文件 >15min」`lanc-<pid>`（406；最近 15 分钟保留）、`lanc test` 清死 `man-test-<pid>`（406）、boot-image 清死 `lanc-boot-image-<pid>`（406）；只删已死 PID/非自己；**第 425 轮起任一真实子命令启动都会跨命令统一清所有已知模式**（`lanc-<pid>` 仍 >15min；含 `lanc-dap-<pid>.{stdout,stderr}.log`）。**仍开放**：非 Windows/Linux 平台 `pid_alive` 保守不删；`--emit-asm` 无 `-o` 产物 >15min 后可能被清（既有语义）。轮末查残留（`%TEMP%`/孤儿进程），有则清。
- [ ] **§18.8 安装验收（仍开放项；外部环境/主线）**：干净 Windows VM 双击/UAC/升级；Fedora/RHEL 实机 `rpm`/`dnf`；arm64/网络隔离/target 包 §18.4b/干净 Linux full 独立 VM。已 PASS/PARTIAL 见 `docs/l7/acceptance-18.8.md` §1。
- [ ] **UEFI 服务表/驱动（D90：1.0 必做，不后置；主线）**：只证明固件加载 + 一条 out；UEFI 服务调用未做。
- [ ] **性能门（GAP-13 / GL-11d，主线）**：R20/R21 已落真实负载 6 项（`bench/real/`）+ 真中位 0.75 + 原始样本/来源 + 独立评审 + `scripts/real-bench.ps1`；仍缺：更大真实应用/多机/统计显著性/RSS、release 编译器基准、自动证据计数；`shifts` 仍 <0.95（OQ-17-01 waiver，不是修复）。
- [ ] **签名**：按 D48 **1.0 不做**（sha256/SBOM 不是签名；发布说明写明未签名；LICENSE=MITNC-1.0（MIT+NO CLAUDE，source-available；2026-12-21 D92）已加，非 OSI 开源）。

> **边界（非待修，别重复开项）**：`lanc test` 设计非目标（宏/参数化/跨文件 fixture/`==` 扩展/OQ-22；**聚合/枚举/结构体深比较保持 v1 非目标，helper 模式**）保持非目标；LSP 未做 definition/completion/documentSymbol/rename/formatting（GAP-21 主线）；DAP 的 CFI/内联/多线程/跨平台（GAP-24/GL-11 主线）；`target add` 接受未知 triple、`lanc new` 允许数字开头/大写（既有限制）。

---

### 3.3 纪律提醒（每次都要看）

- **修复即删 + 清单瘦身（用户 2026-12-20）**：修完并验证的条目立即彻底删除；不写逐轮长日志/「已修」清单；每轮只原地更新顶部「当前窗口与状态」块；证据只进 `docs/l6/repair-*` + 索引 + `acceptance-18.8` §0.4。
- 改源码**只用 `edit`/`write` 工具**；不要用 PowerShell 拼字符串/按行号改 Rust 文件。
- 新增诊断码必须同时进 `codes::ALL` + `docs/l1|l2|l6/diagnostics.md`（契约测试双向检查）；改语义前**先读规范**；别「假装支持」（解析了但不生效 = 最严重的坑）。
- **QEMU boot 测试在机器忙时会空输出**：全量红了先单跑这一条，别急着改代码。
- **P-51 前先 `cargo build -p lanc`**（P-63：门构建 bin 可能早于新测试落盘 → 假失败）。
- 改 `#[cfg(windows)]`/平台相关代码必须跑 `cargo check --target x86_64-unknown-linux-musl -p lanc`（364 P0 教训）；假死 PID 测试用高位空闲 PID；全量 dap 后查 `man-dap-*` 残留。

---

## 4. 历史与交接指针

- **2026-12-20 11:12 Lead 独立复核（已修 342–382，验证后删除）**：从 `e484e23`（382 收口；383 `06d0536` 仅文档瘦身）导干净快照实跑：`cargo test -p lanc --bin lanc --test dap --test cli --test lsp --test fmt --test test_cmd` → **dap 102、cli 36、lsp 7、fmt 7、test_cmd 25、bin 63 全过**；`cargo test -p lanc --test checks` → **372 passed / 1 ignored**；合计 **612 passed / 1 ignored / 0 failed**。41 份证据 `docs/l6/repair-342..382-*.md` 在案；已修项仍按用户要求不在本清单保留（383 已删）；当前未修项 = §3.2 的 6 类 + 边界注。**未在本机重跑的外部验收**（干净 VM/Fedora/arm64/Android/网络隔离）仍在 §3.2 开放项，未误删。
- 交接/状态：`HANDOFF.md`、`status/manifest.json`（主线维护）；三环 `规划清单/Man三环Gate清单.md`；主线台账 `docs/l9.5/mainline-40-rounds-2026-12-20.md`。
- 修复 AI 证据：`docs/l6/repair-342..382-*.md`（索引 `docs/l6/repair-index-342-381.md`）；新窗口 `docs/l6/repair-383..422-*.md`（索引 `docs/l6/repair-index-383-422.md`）；逐轮复核 `docs/l7/acceptance-18.8.md` §0.4。
- 本清单旧历史（逐轮「最近更新」/已修列表/旧 §4–§7 L8/L9 会话日志/旧 §5 冻结条目）已按用户 2026-12-20「修完即删、不要臃肿」清理；回溯用 `git log -p -- 规划清单/Man语言-待修清单.md`。

## 长期路线（非当前 Gate-L）：Man 语言族平台（MLF）

> 用户 2026-12-18 明确：**Man 是地基；以后其他语言作为 Man 的衍生语言**。本计划只作长期路线，不改变当前 Gate-L/编辑器/Pure 顺序。

- 计划正文：仓库 `docs/strategy/man-language-family-platform-plan.md`（桌面副本已归档）。
- **Gate-L 前（当前）**：不实现语言族/宏/GC/UI/游戏平台；只在做 GL-11/GL-08/GL-11e 等时记录平台就绪约束（公共 MIR/IR、C ABI、WASM、调试/source map、FFI、编译器平台）。
- **Gate-L 后**：MLF-0 设计门（只设计、ADR、选试点）；MLF-1 平台契约（公共 IR/ABI、编译器平台、前端 SDK、宏/DSL 可选）；MLF-2 第一个衍生语言 + 宿主运行时；MLF-3/4 生态与稳定。
- **建议**：Gate-L → 编辑器 Gate-E 按 D72 开工；MLF-0 设计可并行；MLF 实现放独立实验仓库/分支，不破坏核心、不阻塞编辑器/Pure；每阶段由用户裁决。
- 成功标准不是“语言数量”，是真实可维护、可调试、可安全运行的衍生语言/宿主运行时与共享契约证据。
