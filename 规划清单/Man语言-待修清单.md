# Man 语言开发 · 每轮交接清单（规划清单；2026-12-19 已迁入项目仓）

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
> **▶ 轮次额度（2026-12-20 第 344 轮 = 项目 202/240；用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”→ 额度 200→240（+40），窗口 **40 轮：342–381（第 3/40）**；**2026-12-19 起本窗口 = 修复 AI，只修待修清单/支线（主线交另一 AI；见本清单顶部“双 AI 简化规则”）**；自动轮次运行中（新目标 goal-a1063f7f，40 轮）；剩 37 轮：345–381；**主线新一批 R1/40 已落**（`f65c10a`+`1b6694b`；R1 门 1523）；R2 未开始**）：剩余 P0 = GAP-03/07/25（主线 AI）；**第 306–344 轮（待修专项 43–81）**：306：`next` 间接调用返回行（`dap` 71→72）+ 全量回归复核 + `lanc test` 边界探针无 bug；307：DAP +2（`dap` 72→74）+ OQ-22 设计稿状态回填；308：`lanc doctor` D11 冒烟目录 `lanc-doctor-smoke-<pid>`（修 304 引入并发互踩；旧代码 FAILED；20/60→60/60）；309：子命令 `--help`/`-h` 统一（修 `new --help` 建 `--help/` 目录；13 子命令回归；usage 帮助段、doctor D1–D16）；310：`lanc doctor` D10 优雅收尾（修每次 doctor 漏 1 个 `man_lsp-<pid>`：实测 194 个；6 并行 doctor 6/6 0 errors 且 0 新目录；`TempDir::drop` 重试）；死 PID 清理 559 目录/46.6MB；311：`lanc lsp` 启动清扫死进程 `man_lsp-<pid>` 目录（旧代码 FAILED、修复后 1/1；`cli` 19→20）；312：**§18.8 安装验收五次复核回填**（状态头+§0.4；R36 收口 1493；23:41 dev-latest 一致 5/5+3/3；未重跑打包/安装器、§1 结论不变）；313：**`dap_disconnect_keep_debuggee_runs_free` 时序 flaky 加固**（修 `9538a0b` CI windows 失败；`46812ea`）：`spin(2e9)`+立即存活+500ms 仍存活+`tasklist /FO CSV` 取唯一 `dk303.exe` PID+`taskkill /PID`+目录可删；`dap` 74/74（9.15s）、pre-303 仍 FAILED；`46812ea` CI/release success；314：**子命令 `--help`/`-h` 支持任意位置**（`e7a2495`）：`pkg lock --help`、`build --target x --help`、`new proj --help`（不建 `proj/`）等打印用法/exit 0/无副作用；`cli` 20→**21**（旧代码 FAILED）；`e7a2495` CI success；315：**`lanc test --help` 断言/规则/退出码说明补全**（`8e20dff`）：`()` 返回、禁止 `fn main`、断言失败 exit 9、`--retry` 覆盖范围、`--list` 不编译、A1/A2 支持范围与失败消息、`&[T;N]` 不支持、断言不扩展 `==`；帮助测试 +8 needles（旧代码 FAILED）；`test_cmd` 22/22；316：**doctor/LSP 临时目录三测试改隔离 temp 根**（`7715955`；修 `8e20dff` CI windows flaky：`doctor_handshake_cleans_lsp_temp_dir` 与并行 `lsp_sweeps_dead_man_lsp_dirs_on_start` 的**假死目录互踩**；`IsoTemp` 子进程 `TMP/TEMP/TMPDIR`→测试专用目录；churn 复现旧失败、新测试 PASS；pre-310 仍 FAILED；`cli` 5 连跑 21/21）；`7715955` CI success（windows 通过）+ release success；317：**`pause` 停住后 `disconnect(terminateDebuggee=false)` 保活+解冻端到端**（`0261d34`；`dap` 74→**75**）：`dap_disconnect_keep_debuggee_after_pause_runs_free`（去掉 `release_paused` 实测 FAILED）；318：**`next` 越过调用期间 `pause` 后再 `disconnect(false)` 保活+解冻+无残断点端到端**（`68a793a`；`dap` 75→**76**）：`dap_disconnect_keep_debuggee_after_pause_during_next_runs_free`（298 清理+detach；**CPU 1s 增量 >0.2s** 断言；残 0xCC/缺 `release_paused` 两实验均 FAILED；首版仅存活判定在 WER 下误通过→改 CPU 断言）；**319（本轮）**：**`stepOut` 越过长调用期间 `pause` 后再 `disconnect(false)` 保活+解冻+无残断点端到端**（`b99d067`；`dap` 76→**77**）：`dap_disconnect_keep_debuggee_after_pause_during_step_out_runs_free`（bp 调用行→`stepIn` 进 slow 2 帧→`stepOut`（返回地址 temp_break）→150ms 后 `pause`（298 清理）→`reason=pause` 在 slow 循环→`disconnect(false)`→DAP 退出→立即存活→2.4s 后仍存活→CPU 1s 增量 >0.2s（进入 k 循环）→`taskkill`→目录可删；残 0xCC 实验 → 新测试 FAILED（5.51s）；**+ 主帮助 `lanc test` 行同步** 296/297/315（返回 i64 或 ()、断言 A1/A2、失败 exit 9、详见 `lanc test --help`；旧帮助主断言 FAILED）；验证：`cli` 21/21（1.59s）、`dap` **77/77**（10.17s）、`bin` 63/63、fmt/clippy 0；`acceptance-18.8` §0.4 追加 01:22 最终核对。**落盘**：`b99d067`（319，3 文件 +232/−1；base `3d8a26a`）。**320（本轮）**：**callee 内断点（2 帧 slow←main）停住后 `disconnect(terminateDebuggee=false)` 恢复运行端到端**（`5341c94`；`dap` 77→**78**）：`dap_disconnect_keep_debuggee_from_breakpoint_in_callee_runs_free`（bp 在 slow 循环行→`reason=breakpoint`、stackTrace 2 帧 `l.slow`←`main`→`disconnect(false)`→DAP 退出→立即存活→2.4s 后仍存活→CPU 1s 增量 >0.2s（从断点恢复越过 slow 返回点进入 k 循环）→`taskkill`→目录可删；覆盖 303 仅 main 调用行断点(1 帧)之外的「callee 断点+hold_event 放行+断点原字节恢复」组合；**实验**：临时让 `on_breakpoint` 不恢复断点原字节（残 0xCC）→新测试 **FAILED**（2.4s 后目标消失，5.26s）；已恢复；clean 新测试 7.35s、全量 `dap` **78/78**（10.50s）、fmt/clippy 0；清理陈旧 `lanc-cli-help-12872`。**321（本轮）**：**`lanc test` 选项组合校验**（`1c96cf2`；`test_cmd` 22→**23**）：`--filter ""`/`--filter=` 空子串与 `--exact` 未配 `--filter` 此前静默（空子串 `contains("")` 匹配全部、`--exact` 单独被忽略照跑全部）→ 现在在读文件/编译前报错 exit 2（`--filter` 不能为空子串 / `--exact` 需配合 `--filter <子串>`）；帮助同步（`--filter`「不能为空」、`--exact`「单独使用报错」）；新测试 `lanc_test_rejects_empty_filter_and_exact_without_filter`（含编译错误 `bad.man` 证明校验在编译前；正例 `--filter adds --exact` 只跑 adds；`--list` 同样校验）+ 帮助 needles +2；**旧代码实测 FAILED**（空 filter 照编译 `bad.man`：`test bad ... FAILED (编译失败)`）、修复后 1/1（1.26s）；`test_cmd` **23/23**（10.78s）、`cli` 21/21、`bin` 63/63、fmt/clippy 0；其他数值校验（`--jobs`/`--timeout`/`--retry`/`--shuffle=abc`）实测已正确 exit 2（缺独立测试，留后续）。**322（本轮）**：**`lanc test` 数值/取值选项校验回归补覆盖**（`a31b77d`；`test_cmd` 23→**24**）：`lanc_test_rejects_invalid_numeric_options_and_missing_values`——缺值（`--jobs`/`--timeout`/`--retry`/`--filter` 作末参数、`--list --jobs`）、取值非法（`--jobs 0/65/abc/=0/=` → 1..=64；`--timeout abc/3601/=abc/=` → 0..=3600；`--retry 0/21/abc/=0/=` → 1..=20；`--shuffle=abc/=/ -1` → u64 种子；`-x`/`--nope` → 暂不支持）全部 exit 2 + stderr 点名 + stdout 空（用含编译错误的 `bad.man` 证明校验在读文件/编译前）；边界正例 `--jobs 64 --timeout 3600 --retry 20 --shuffle=0` 与 `--jobs=1 --timeout=0 --retry=1 --shuffle`（随机）→ `--list` 列出两测试 exit 0；行为 321 已实测正确（本轮**纯补覆盖、不改产品代码**，旧代码同样通过）；验证：新测试 1.11s、`test_cmd` **24/24**（9.25s）、`cli` 21/21、`bin` 63/63、fmt/clippy 0；清理陈旧 `man-lanc-test-*` 4 个（auto-ph/jobs/opt-filter/timeout）。**323（本轮）**：**`lsp`/`dap` 子命令帮助补全真实能力 + 主帮助指向 `--help`**（`0b73a78`）：`lanc lsp --help` 列已实现方法（`initialize`/`initialized`/`shutdown`/`exit`；`textDocument/didOpen`/`didChange`/`hover`/`inlayHint`；服务端推送 `textDocument/publishDiagnostics`）；`lanc dap --help` 列 16 个已实现请求（`initialize`/`launch`/`configurationDone`/`setBreakpoints`/`threads`/`stackTrace`/`scopes`/`variables`/`evaluate`/`next`/`stepIn`/`stepOut`/`continue`/`pause`/`terminate`/`disconnect`）与语义（断点按源码行、`stepIn` 进调用/`next`·`stepOut` 越过调用返回地址临时断点、运行中 `pause` 清理未决步进、`scopes`/`variables`/`evaluate` 需 `-g`、`terminate` 结束目标、`disconnect(terminateDebuggee=false)` 保活脱离含 pause/断点/单步停住时解冻放行）；主帮助 lsp/dap 行补「详见 `--help`」；`tests/cli.rs` 子命令帮助测试 +lsp 5 needles/dap 6 needles/主帮助指针（首版方法名写法不完整曾 FAILED → 改完整方法名后通过）；**旧帮助实测 FAILED**（缺 `textDocument/hover` 等）、修复后通过；`cli` 21/21（2.01s）、`checks help` 2/2、`bin` 63/63、fmt/clippy 0。**324（本轮）**：**其余子命令帮助准确性 + `build`/`run` 未知参数提示补全**（`b2571cd`）：`cli.rs::subcommand_help`——`new`（名字规则：字母/数字/`_`/`-`）、`build`（`-O0..-O3|-Os`、`--overflow-checks=on|off`、**包构建默认 `-O2`**）、`run`（默认 `-O2`）、`target`（`list`/`add <triple>`/`add --file <目录|.tar>`/`remove <triple>`）、`edit`（`--script <命令文件> | --keys <按键文件>`，与运行时用法一致）、`audit`（账本列 unsafe 块/Cap 构造/用户地址/用户拷贝；缺理由 `E-UNSAFE-REASON`）、`env`（`--json` 可省、始终输出 JSON）；`build.rs::parse_build_args` 未知参数提示由 `[-O2] [--freestanding]` 补全为 `[-O0..-O3|-Os] [--freestanding] [--overflow-checks=on|off]`；`tests/cli.rs` 帮助测试 +build 3/run 1/target 3/edit 2/audit 3/new/env needles + `build/run --nope` 错误提示断言（exit 2 + 不认识的参数 + --overflow-checks=on|off + 用法）；**旧帮助实测 FAILED**（缺「默认 -O2」，1.23s）、修复后通过（1.70s）；验证：`cli` 21/21（1.71s）、**`checks` 363/1 ignored（159.11s 全量复核）**、`bin` 63/63、fmt/clippy 0。**325（本轮）**：**静态测试目录 `lanc-checks`/`lanc-tests` 陈旧清理**（`faf98f7`；`checks` 363→**364**、`cli` 21→**22**）：平时跨轮复用从不清理 → 实测 `lanc-checks` **874 文件 / 18.37MB**（21 个陈旧大产物占 ~17.7MB，最早 12-13）；改：`tests/checks.rs::dir()` 首次使用递归清 **mtime >15min** 旧文件并删空子目录（本 run/并发 run 新鲜文件保留；checks 全量 ~160s、门内 ~2.7min → 15min 阈值安全），`tests/cli.rs::temp_source` 同规则清 `lanc-tests`；各 +1 测试（`set_modified` 造 30min 旧文件+新鲜文件+子目录（混/纯旧）→ 旧清/新留/空目录删/幂等）；**实测清理：874 文件/18.37MB/older15min=21 → 853 文件/0.66MB/older15min=0（≈17.7MB）**；清扫后全量 `checks` **364 passed / 1 ignored（159.36s）**、`cli` **22/22**（1.86s）、`bin` 63/63、fmt/clippy 0；清理后目录稳定 853 文件/0.66MB。**326（本轮）**：**DAP 行为 bug 修复——`next` 越过调用途中命中 callee 用户断点后 `continue` 在返回地址假停**（`3c63efe`；`dap` 78→**79**）：旧 `on_breakpoint` 用户断点分支未清未决步进状态（`temp_break`/`StepState`/TF）→ `next` 的返回地址临时断点 0xCC 残留，命中 callee 断点后 `continue` 回到返回地址撞 0xCC → 假停 `reason=step`（continue 后多一次 stopped、不跑到退出、客户端卡在假停）；修：用户断点分支恢复 `temp_break` 原字节（异地址时）、`self.step=None`、`set_tf(tid,false)` 后再报 `reason=breakpoint`；新端到端 `dap_next_over_call_hitting_callee_breakpoint_then_continue_runs_to_exit`（bp 调用行 + callee 首行；`next` 途中命中 callee 断点 `reason=breakpoint`；`continue` 直接跑完 `exitCode=1000&255=232`、不得假停）；**旧代码实测 FAILED**（`continue` 后等 `exited` 20s 超时=卡在假停，21.91s）→ 修复后 PASS（1.02s）；全量 `dap` **79/79**（11.69s）、`cli` 22/22、`bin` 63/63、fmt/clippy 0。**327（本轮）**：**DAP 步进边角端到端 +2**（`c366899`；`dap` 79→**81**；**旧代码均通过、纯补覆盖**）：① `dap_next_over_same_line_calls_and_indirect_call`（`let a = inc(1i64) + dbl(2i64)` 同行两调用 → l2 → l3 → `let c = f(10i64)` fn 指针间接调用 → l5；连续 4 次 `next` 每步 `reason=step`、栈 1 帧 main 不进入 callee；`continue` → exitCode=(6+11)&255=17）；② `dap_step_out_through_indirect_call_chain`（bp 在 inc 首行；3 帧 inc←apply←main；`stepOut` → apply `let r = f(x)` 2 帧 → `stepOut` → main `let a = apply(inc, 41i64)` 1 帧；`continue` → exitCode=42；验证 PE 展开对间接调用帧成立）；验证：全量 `dap` **81/81**（10.29s）、`bin` 63/63、fmt/clippy 0；无残留。**328（本轮）**：**DAP `stepIn` 落在 callee 入口用户断点同址双停 bug 修复 + `setBreakpoints` 中途更换覆盖**（`f0c8904`；`dap` 81→**83**）：旧行为：bp 调用行 + callee 入口 fn 行，`stepIn` 先报 `reason=step`（callee 入口），`continue` 才在同址再报 `reason=breakpoint`（同址双停）；因单步陷阱在 0xCC 执行前到达（RIP 指向断点地址）；修：`on_single_step` 行变化判定**之前**若 `breakpoints.contains_key(&ctx.rip)` → 恢复断点原字节、`set_tf(false)`、`step=None`、`stop_addr=Some(ctx.rip)`、报 `reason=breakpoint`；新端到端 `dap_step_in_landing_on_callee_breakpoint_stops_at_bp`（`stepIn` → 停 callee 入口 `reason=breakpoint`、2 帧 slow←main；`continue` 直接退出 exitCode=3）——**旧代码实测 FAILED**（`reason=step`，0.73s）→ 修复后 PASS（2.48s）；另补 `dap_set_breakpoints_update_mid_session_replaces_old`（会话中途第二次 `setBreakpoints` 撤销 L1/装 L2 + 注释行无代码 `verified=false`+message；`continue` 不再停已撤销 L1、L2 停一次；exitCode=5；**旧代码通过、纯补覆盖**）；全量 `dap` **83/83**（10.27s）、`cli` 22/22、`bin` 63/63、fmt/clippy 0。**329（本轮）**：**DAP 运行中 `terminate`/`disconnect(false)` 无响应（Stop 按钮卡死）bug 修复**（`68b7dbc`；`dap` 83→**85**）：旧代码在 `resume` 期间只对 `pause` 立即处理，`terminate`/`disconnect` 一律排队到「停下后」→ 死循环/长跑目标永不停 → 请求无应答/DAP 卡死/客户端超时（目标自然退出时请求被丢弃无响应）；修：`Debugger.preempt` + `PreemptRequest{Terminate(seq), Disconnect{seq,keep}}` + `StopOutcome::Preempted`；`drain_pending_requests` 运行中立即处理（terminate→kill；disconnect 按 `terminateDebuggee` 决定 kill 或保活；仅首个生效）；`wait_loop` 见 preempt 立即返回；`Adapter::resume` 应答 `terminate`/`disconnect` success（keep→`keep_debuggee=true`→Drop detach 放行）并 quit；新端到端：① `dap_terminate_while_running_responds_and_kills_target`（死循环 launch+200ms→terminate→<5s 应答、DAP 退出、目标 ≤5s 消失、目录可删）——**旧代码 FAILED**（`等 DAP 消息超时` 21.95s）→ 修复后 PASS（2.10s）；② `dap_disconnect_keep_debuggee_while_running_runs_free`（`spin(1.5e9)`→disconnect(false)→<5s 应答、DAP 退出、目标仍存活并自行跑完退出≤20s）——**旧代码 FAILED**（`等 DAP 消息超时: Disconnected` 4.71s）→ 修复后 PASS（4.09s）；全量 `dap` **85/85**（15.99s）、`cli` 22/22、`bin` 63/63、fmt/clippy 0；无残留。**330（本轮）**：**`lanc-<pid>` 旧构建目录清扫 + 待修清单清理**（`a8f70ed`；`checks` 364→**365**）：`checks` 里不少测试跑 `lanc --emit-ir`（无 `-o`）→ 按 300 设计默认产物留在 `%TEMP%\lanc-<pid>`，每次全量 checks 累积十余个（实测 **15 个**，01:41–01:46，`a.out`/`out.ll`/`link.ld`/`out.o`）；新增 `sweep_stale_lanc_build_dirs`（`dir()` 首次触发，与 325 静态清扫同处）：只删「目录内**文件最新 mtime >15min**」的 `lanc-<数字>` 目录（并发/正在构建的新文件→保留；非 `lanc-<数字>` 不碰；无文件退回目录 mtime）；新测试 `stale_lanc_build_dirs_are_swept`（旧删/新鲜留/其它不碰/幂等）；**实测：15 个陈旧 `lanc-*` → 0；全量 checks 后仅本轮 8 个新鲜目录（下一轮 >15min 自动清）；另清 3 个陈旧 `lanc-cli-help-*`**；全量 `checks` **365/1 ignored**（160.71s）、`cli` 22/22、`bin` 63/63、fmt/clippy 0；**待修清单清理**：DAP 项标题 `dap` 61/61、bin 62 → **85/85、63**，删过期句「运行中其它请求排队，terminate/disconnect 永不停止时需等停止」→ 改为「运行中其它请求（setBreakpoints/threads/stackTrace/evaluate 等）仍排队到下次停下（329 已把 terminate/disconnect 改为立即处理）」；临时目录项标题补 +316+317+325+330，「lanc-tests/lanc-checks 未清」→ 325 静态清扫 + 330 `lanc-*` 清扫；`已修` 补 329/330 事实。**331（本轮）**：**DAP 运行中 `setBreakpoints` 立即应用并应答**（`f405298`；`dap` 85→**86**）：旧代码运行中改断点/加断点排队到「停下后」→ 运行中无应答；目标自然跑完时请求被丢弃、DAP 退出 → 客户端 `Disconnected`、断点永不生效；修：`PreemptRequest::SetBreakpoints{seq,args}`（drain 运行中立即收集；剩余请求留通道下一轮）；`Adapter::resume` 循环化——`Preempted::SetBreakpoints` → 调 handler 应用断点+应答 verified → `Debugger::wait_more`（不重发 ContinueDebugEvent）继续等事件；terminate/disconnect/Stopped/Exited/Err 分支不变；新端到端 `dap_set_breakpoints_while_running_applies_immediately`（`spin(1.5e9)` launch+200ms→运行中 setBreakpoints 循环后行→5s 内 success/verified→目标跑到该行 `reason=breakpoint` 停住 1 帧 main→continue `exitCode=0`）；**旧代码 FAILED**（`等 DAP 消息超时: Disconnected` 4.59s）→ 修复后 PASS（4.75s）；全量 `dap` **86/86**（13.32s）、`cli` 22/22、`bin` 63/63、fmt/clippy 0。**332（本轮）**：**DAP `launch` 错误路径端到端**（`54d5eb2`；`dap` 86→**87**；**旧代码通过、纯补覆盖**）：`dap_launch_errors_then_valid_launch_recovers`——同一会话：`launch {}` → failure「launch 缺少 program」；不存在的 exe → failure「找不到可执行文件」；有类型错误的 `.man` → failure「编译失败」（299 临时目录回收）；随后合法 launch → success 进入运行；运行中 `terminate`（329 preempt）成功退出；验证失败路径不留半初始化状态；验证：全量 `dap` **87/87**（13.65s）、`bin` 63/63、fmt/clippy 0。**333（本轮）**：**DAP 运行中查询请求立即应答**（`a79991f`；`dap` 87→**88**）：旧代码运行中 `threads`/`stackTrace`/`scopes`/`variables`/`evaluate` 在 `resume` 期间排队到「停下后」→ 死循环/长跑目标时客户端挂起；目标自然退出时请求丢失 → `Disconnected`；修：`PreemptRequest::RunningRequest{seq,command,args}`（drain 立即收集；剩余请求留通道）；`Adapter::resume` 循环新分支——`threads` 立即调 handler 返回当前线程列表（success）；`stackTrace`/`scopes`/`variables`/`evaluate` 立即 failure「目标正在运行：请先 pause（或等停下）再查询」（不读上次停点陈旧数据）→ `wait_more` 继续等事件；新端到端 `dap_running_queries_respond_immediately`（死循环 launch+200ms→运行中 `threads` 5s 内 success+线程列表；`evaluate`/`stackTrace` 5s 内 failure 含「目标正在运行」；随后运行中 `terminate`（329 preempt）成功退出、目标结束、目录可删）；**旧代码 FAILED**（`等 DAP 消息超时` 21.77s）→ 修复后 PASS（2.12s）；全量 `dap` **88/88**（13.14s）、`cli` 22/22、`bin` 63/63、fmt/clippy 0。**334（本轮）**：**异常停住完善——`exceptionInfo` 请求 + 第一次/第二次机会区分 + `dap --help` 同步**（`4149dbf`；`dap` 88→**89**）：旧代码异常停住后客户端 `exceptionInfo` 收到「不支持的 DAP 请求」；且 continue（NOT_HANDLED）后未处理异常再次停住 message 与第一次相同；修：`Debugger.last_exception`/`exception_passed`（异常码记录、resume 清空；第二次机会=上次 continue 交回后再次命中 → message 标「第二次机会：程序未处理」）；`Adapter::handle` 新增 `exceptionInfo`（0xc0000005 访问冲突/0xc0000094 除零/0xc00000fd 栈溢出/0x80000003 断点；`exceptionId`/`description`/`breakMode=always`/`details`；未停异常明确报错）；新端到端 `dap_exception_stop_and_exception_info`（unsafe 空指针解引用 → `stopped reason=exception` message `异常 0x`；`exceptionInfo` success `0xc0000005`/`访问冲突`/`always`；`continue` → 第二次机会 `stopped` 含「第二次机会」；再 `continue` → `exited exitCode=3221225477`）；**旧代码 FAILED**（exceptionInfo 不支持 1.76s）→ 修复后 PASS（3.15s）；`cli.rs` `dap --help` 请求表 +`exceptionInfo`、新增「运行中请求」与「第二次机会」说明；`tests/cli.rs` dap needles +3（**旧帮助 FAILED** 缺 exceptionInfo）；全量 `dap` **89/89**（13.63s）、`cli` 22/22、`bin` 63/63、fmt/clippy 0。**335（本轮）**：**`exceptionInfo` 错误路径端到端**（`a570de5`；`dap` 89→**90**）：`dap_exception_info_error_paths`——① `initialize` 后 `launch` 前 `exceptionInfo` → failure「尚未开始调试」；② 停普通断点 `reason=breakpoint` 时 → failure「当前未停在异常上」；随后 `continue` 正常退出 `exitCode=42`（错误请求不影响会话）；**旧代码（334 前 `3d63dfd` dap.rs）实测 FAILED**（两者均回「不支持的 DAP 请求：exceptionInfo」1.03s）→ 新代码 PASS（1.65s）；本轮纯补覆盖、无产品代码改动；全量 `dap` **90/90**（14.44s）、`bin` 63/63、fmt/clippy 0。**336（本轮）**：**`lanc --help` 主帮助与真实行为同步**（`16aa6c2`）：① overflow 说明由「默认跟随 -O：-O0/-O1 检查、-O2 起回绕，规格 F-4」→「**默认所有 -O 级别都检查溢出（D70；F-4 已撤销）；=off 显式回绕；unchecked {} 仍 nsw/nuw**」（旧文案误导 -O2 默认回绕）；② build/run 选项与默认 -O2；③ target 形式（list | add <triple> | add --file <目录|.tar> | remove <triple>）；④ edit `[--script <命令文件> | --keys <按键文件>]` 且不再写「TUI 编辑器」（全屏前端未接入）；⑤ audit 账本列/E-UNSAFE-REASON；⑥ new 名字规则；⑦ env 始终输出 JSON；`tests/cli.rs` 主帮助 +14 needles +2 反断言（不得再含「TUI 编辑器」「默认跟随 -O」）；**旧帮助实测 FAILED**（缺「默认所有 -O 级别都检查溢出」）、修复后通过（1.30s）；`cli` 22/22（1.82s）、`bin` 63/63、fmt/clippy 0；不增测试数。**337（本轮）**：**doctor 并发探针竞态修复 + 全量自检**（`201dd47`；`cli` 22→**23**）：**CI 50523152361（`7ccb5db`）windows failure**——`doctor_concurrent_runs_use_isolated_temp_dirs`（cli.rs:438 某 doctor 退出非 0）；根因 = `dir_writable` 固定探针 `.lanc-doctor-probe` 并发互踩（同一 MAN_HOME/包缓存目录：一方删除 delete-pending 时另一方 create 失败）→ **D2/D9 假失败、doctor 退出 1**；本地 240 并发复现 `[FAIL] D2 E-DOCTOR-HOME`；修：探针改 `.lanc-doctor-probe-<pid>`（用完即删自己的）；新回归 `doctor_concurrent_runs_ignore_legacy_shared_probe_churn`（`MAN_HOME=临时目录` + 同伴线程不停建/删旧固定名；并发 12 doctor 全 exit 0 + `0 errors` + 无探针残留）；**旧代码实测 2/4 FAILED** → 新代码 PASS（1.66s）；**全量自检**：`checks` **365/1 ignored**（160.44s）、`dap` **90/90**（13.19s）、`cli` **23/23**（2.48s）、`test_cmd` 24/24（6.32s）、`enum_drop` 2/2、`bin` 63/63、`audit_cap` 2/2、fmt/clippy 0；**临时目录实测**：全量 checks 前 `lanc-*` **7 陈旧（02:08）→ 330 清扫全删（0 残留）**、本轮仅 7 新鲜（02:30）保留；`lanc-checks` 853/0.66MB、`lanc-tests` 22/0.13MB；清 `lanc-cli-help-*` 2、`man-doctor-probe-churn-*` 2；无孤儿进程。**338（本轮）**：**异常停住后的步进语义端到端**（`7cc48d8`；`dap` 90→**91**）：`dap_exception_next_then_step_out_ends_process`——unsafe 空指针解引用 → 第一次机会 `stopped reason=exception`（`异常 0xc0000005`，**不含**「第二次机会」）→ `next`（NOT_HANDLED 交回）→ 未处理 → **第二次机会** `stopped`（含「第二次机会」）→ `stepOut`（顶层无 Man 调用者 → 交回/结束）→ `exited exitCode=3221225477`；**旧代码（334 前 `3d63dfd` dap.rs）实测 FAILED**（`next` 后 stopped 无「第二次机会」2.15s；步进本身不挂死）→ 新代码 PASS（3.38s）；本轮**纯补覆盖、无产品代码改动**；全量 `dap` **91/91**（15.35s）、`bin` 63/63、fmt/clippy 0。**339（本轮·窗口末轮）**：**全量稳定树门 + CI/发布最终核对**（只读验证 + 证据/清单回填）：**`cargo test --workspace` = 1518 passed / 0 failed / 6 ignored**（121 个测试二进制，约 7min；`checks` 365/1 ignored 159.14s、`conformance` 14 passed 102.34s、`dap` 91、`cli` 23、`test_cmd` 24、`bin` 63、`enum_drop` 2、`audit_cap` 2、`grammar_contract` 4/4）+ 显式 2 个 `#[ignore]` 门测试 `global_address_is_valid_at_runtime`（4.22s）、`fuzz_h1_structural_smoke`（1.83s）→ **稳定树门 1520 passed / 0 failed / 6 ignored = 预期 1520 ✓**；快照 `man-origin-339`（`04c0621` + 设计文档/规划清单副本）；`git archive` 中文目录乱码曾致 `grammar_contract` 首次失败（复制后通过；非产品缺陷）。**CI 验证**：`201dd47`（337 doctor 修复）CI `50524449830` **success** ✓；`143f07a`/`c02e22b`/`8f8ef0f`/`fde9464`/`a570de5`/`ebbd418`/`2c38be7`/`56c449e`/`4149dbf` CI success；`16aa6c2` CI failure = 修复前 doctor 竞态（历史）。**dev-latest 一致**（18:44:33Z：5/5+3/3）= **336 `16aa6c2` release `50523592383` success**；337 release cancelled；338 release in_progress；339 CI/发布触发。**清理**：gate 后 `lanc-*` 仅 3 新（02:41–02:42；02:30 的 7 个旧目录已不在 → 330 清扫生效）；`lanc-checks` 855/0.67MB、`lanc-tests` 22/0.13MB；无残留/无孤儿进程；仓库干净、无锁。**340（本轮·goal 39/40）**：**异常停住后的 `stepIn` 端到端**（`991f3f4`；`dap` 91→**92**）：`dap_exception_step_in_then_continue_ends_process`——unsafe 空指针解引用 → 第一次机会 `stopped reason=exception`（`异常 0xc0000005`，不含「第二次机会」）→ `stepIn`（fault 指令非 call → TF 单步 + `DBG_EXCEPTION_NOT_HANDLED`）→ **第二次机会** `stopped`（含「第二次机会」）→ `continue` → `exited exitCode=3221225477`；**旧代码（334 前 `3d63dfd` dap.rs）实测 FAILED**（`stepIn` 后 stopped 无「第二次机会」1.66s；步进本身不挂死）→ 新代码 PASS（3.32s）；本轮**纯补覆盖、无产品代码改动**；全量 `dap` **92/92**（15.65s）、`bin` 63/63、fmt/clippy 0；**异常停住后 `next`/`stepIn`/`stepOut` 均已端到端（338/340）**。**341（本轮·goal 40/40 末轮）**：**最终全量稳定树门 + 收尾**（只读验证 + 证据/清单回填）：**`cargo test --workspace` = 1519 passed / 0 failed / 6 ignored**（121 个测试二进制，约 9min；`checks` 365/1 ignored 159.15s、`conformance` 14 passed 109.53s、`dap` 92、`cli` 23、`test_cmd` 24、`bin` 63、`enum_drop` 2、`audit_cap` 2、`grammar_contract` 4/4）+ 显式 2 个 `#[ignore]` 门测试 `global_address_is_valid_at_runtime`（4.22s）、`fuzz_h1_structural_smoke`（1.85s）→ **稳定树门 1521 passed / 0 failed / 6 ignored = 预期 1521 ✓**（= R40 1497 + 317–340 共 +24；快照 `man-origin-341` = `77d9fd1` + 设计文档/规划清单副本）。**CI**：`13a90da`/`e515246`（339）CI success；338/337 全部 CI success（`201dd47` doctor 修复 CI `50524449830` success）；340 `991f3f4` CI `50526067557` in_progress；341 CI 触发。**dev-latest 一致**（18:56:19Z：5/5+3/3）= **338 `7cc48d8` release `50524741262` success**（linux sums 18:51:35；windows 18:56:14；SHA256SUMS 18:56:19）；340 release `50526067588` in_progress。**清理**：`lanc-*` 4 新（02:55；旧 3 已不在 → 330 清扫生效）；`lanc-checks` 855/0.67MB、`lanc-tests` 22/0.13MB；无残留/无孤儿进程；仓库干净/无锁；无新主线轮。**342（前轮·补回填）**：**DAP 能力位与已实现请求一致性**（`4cc8e73`；`dap` 92→**93**）：334 已实现 `exceptionInfo` 但 `capabilities()` 里 `supportsExceptionInfoRequest` 仍 false → 合规客户端（VS Code 等）按能力位不发 `exceptionInfo`（形同虚设）；修：改 true（terminate/terminateDebuggee/configurationDone true、未实现项保持 false）；新测试 `dap_initialize_advertises_exception_info_capability`；**旧代码 FAILED**（0.75s）→ PASS（1.18s）；全量 `dap` 93/93（16.50s）；**342 CI+release 双绿**（CI `50558564258`、release `50558564244`）；**dev-latest 一致 00:31:45Z（5/5+3/3）= 342 release**（linux 00:26:36；windows 00:31:41）；证据 `ba507ca`。**343（本轮）**：**条件断点/命中次数/日志点不支持时不得静默当普通断点**（`dcf800f`；`dap` 93→**94**）：旧 `setBreakpoints` 只取 `line` → 带 `condition`/`hitCondition`/`logMessage` 的项静默当普通断点（用户以为条件生效、实际每次都停）；修：这些项**不安装** + 逐项 `verified=false` + 明确说明（不支持条件断点/不支持命中次数断点/不支持日志点）；普通行断点照旧；`dap --help` 语义同步「仅普通行断点；带 condition/hitCondition/logMessage 返回 verified=false」；新端到端 `dap_conditional_hit_and_log_breakpoints_are_rejected`（三种同请求 → 均 verified=false + 各自 message + 无 verified=true → 直接退出 0 不停）；**旧代码 FAILED**（条件断点应 verified=false，旧 verified=true 1.11s）→ PASS（2.25s）；**旧帮助 FAILED**（缺「仅普通行断点」）→ 通过；全量 `dap` **94/94**（18.23s）、`cli` 23/23（1.58s）、`bin` 63/63、fmt/clippy 0。**主线 R1/40**：`f65c10a`（GAP-03 细化第一刀：owned enum match 静态 move 追踪 + 未绑定 owned 载荷析构；`enum_drop` +1）+ `1b6694b`（收口/HANDOFF/manifest/交接/21）；R1 官方门 08:31:53 实测 **1523 passed / 0 failed / 6 ignored**（511.7s；= 基线 1521 + R1 enum_drop 1 + 342 dap 1）；mainline 08:17:13 持锁→约 08:33 释放。**344（本轮）**：**`stepIn` 在间接调用返回行端到端**（`98bee1c`；`dap` 94→**95**；**当前代码通过、纯补覆盖**）：`dap_step_in_on_indirect_return_line_enters_callee`——`apply(cb: fn(i64)->i64, x)` 的 `return cb(x)` 上 bp → 停 breakpoint（2 帧 `l.apply`←`l.main`）→ `stepIn` 进入 `double`（`reason=step`；3 帧 `l.double`（fn 入口行）←`l.apply`←`l.main`）→ `continue` exitCode=20；补齐待修边界「`stepIn` 在间接返回行未单独测」（304 间接调用点、307 直接返回行已测）；全量 `dap` **95/95**（20.56s）、`bin` 63/63、fmt/clippy 0。**计数**：**当前 1523**（主线 R1 官方门）；R1 门后 +343 `dap` 1 + 344 `dap` 1 → **下一门预期 1525**（=1523+2；主线新轮另计）；`dap` **95**、`cli` 23、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2。**主线**：R1/40 已落 `f65c10a`+`1b6694b`（R1 门 1523）；R2 未开始；无锁。**CI/发布（08:37 认证查询）**：dev-latest 仍 `00:31:45Z` 一致（5/5+3/3；= 342 `4cc8e73` release）；343 `dcf800f` CI `50560027776` in_progress、release `50560027780` pending；`67119c9`/`e1890e1`/`1b6694b` CI in_progress（windows runner 慢）→ 下轮核；`acceptance-18.8` §0.4 追加 08:37 复核。**边界**：`stepOut` 守护仍未加（未复现危害）；`stepIn` 进入外部/运行时函数仍停 `0x...`；多线程/CFI/内联/行表回跳等长期边界；§18.8 外部开放项不变。**下一步（345）**：核 343/344 CI·release 与 dev-latest；待修回填 345（=203/240、窗口 4/40、最近更新 82）；继续待修；观察主线 R2 动向、不越界。证据 `docs/l6/repair-306..344-*.md`。**
>
> **历史注**：第 157 轮起恢复连续推进；当前下一项以本清单最新一条与 `status/manifest.json` 为准。
>
> **最近更新（主线 AI · GL-11a 首刀）：2026-12-19 `0695dfe`（已 push；已合入 main）**：`const` 标量/单层聚合读 + `static` 聚合初始化（数组/结构体/嵌套/`const` 引用/零值）+ `static` 初值类型检查；新 `crates/lanc/tests/const_static.rs` 6 项；官方门（隔离 target/TEMP、串行）exit 0 / **1342** / 414.1s；合并 265（`9f90d78`，`test_cmd` +1）后定向 `test_cmd` 19/19 + `const_static` 6/6 + fmt 0，预期全量 1343；诊断码 99 不变；无新关键字/属性/BI/EBNF；规范 05/08/17/21/22/三环/手册/AGENTS/KNOWN P-18；证据 `docs/l9.5/gl-11a-const-static-2026-12-19.md`、21 §250；**需修复项已写 §3.2；主线继续项留 evidence §6**；**GAP-28 仍 🟡、Gate-L 未过**。
>
> **最近更新（修复 AI · 待修专项 81）：2026-12-20 第 344 轮（项目 202/240；窗口 342–381 第 3/40；`stepIn` 在间接调用返回行端到端；`dap` 94→95；当前代码通过纯补覆盖）**：`crates/lanc/tests/dap.rs` +1：`dap_step_in_on_indirect_return_line_enters_callee`——`apply(cb: fn(i64) -> i64, x)` 的 `return cb(x)` 上断点 → 停 breakpoint（2 帧 `l.apply`←`l.main`）→ `stepIn` 进入 `double`（`reason=step`；3 帧 `l.double`（fn 入口行）←`l.apply`←`l.main`）→ `continue` exitCode=20；补齐待修边界「`stepIn` 在间接返回行未单独测」（304 间接调用点、307 直接返回行已测）。**当前代码通过（0.88s）** → 本轮纯补覆盖、无产品代码改动、不声称 FAILED；全量 `dap` **95/95**（20.56s）、`bin` 63/63、fmt/clippy 0；无残留。**落盘 `98bee1c`**（`tests/dap.rs` +125；base `e1890e1`；仅 own 1 文件）。**计数**：**当前 1523**（主线 R1 官方门）；R1 门后 +343 `dap` 1 + 344 `dap` 1 → **下一门预期 1525**（主线新轮另计）；`dap` **95**、`cli` 23、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2。**主线**：R1/40 已落 `f65c10a`+`1b6694b`（R1 门 1523）；R2 未开始；无锁。**CI/发布（08:37）**：dev-latest 仍 00:31:45Z 一致（5/5+3/3；= 342 release）；343 `dcf800f` CI in_progress、release pending；`67119c9`/`e1890e1`/`1b6694b` CI in_progress（windows runner 慢）→ 下轮核；§18.8 §0.4 追加 08:37 复核。**边界**：`stepOut` 守护仍未加；`stepIn` 进入外部/运行时函数仍停 `0x...`；长期边界/§18.8 外部项不变。**下一步（345）**：核 343/344 CI·release 与 dev-latest；待修回填 345；继续待修；观察主线 R2 动向。证据 `docs/l6/repair-344-dap-stepin-indirect-return-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 80）：2026-12-20 第 343 轮（项目 201/240；窗口 342–381 第 2/40；条件/命中次数/日志点断点不静默当普通断点；`dap` 93→94；主线 R1/40 已开跑）**：**bug**：旧 `setBreakpoints` 只取 `line`——请求里带 `condition`/`hitCondition`/`logMessage` 时静默当普通行断点（用户以为条件生效、实际每次都停；capabilities 对应位均 false）。**修复**（`crates/lanc/src/dap.rs::setBreakpoints`）：这些项**不安装**、逐项 `verified=false` + 明确说明（不支持条件断点 / 不支持命中次数断点 / 不支持日志点）；普通行断点照旧（`self.breakpoints` 只存普通行；混合请求中普通项仍装）。`cli.rs` `dap --help` 语义同步「仅普通行断点；带 condition/hitCondition/logMessage 返回 verified=false」。**回归**（`tests/dap.rs` +1）：`dap_conditional_hit_and_log_breakpoints_are_rejected`——条件/命中次数/日志点三断点同请求 → 均 `verified=false` + 各自 message + 无 `verified=true` → 配置后直接退出 0（不停）；**旧代码实测 FAILED**（条件断点应 verified=false，旧 verified=true 1.11s）→ 新代码 **PASS（2.25s）**；`tests/cli.rs` dap needles +3（**旧帮助 FAILED** 缺「仅普通行断点」）。**验证**（快照 `C:\tmp\man-origin-343` = `ba507ca`+4 文件）：全量 `dap` **94/94**（18.23s）、`cli` 23/23（1.58s）、`bin` 63/63、fmt/clippy 0；无残留。**落盘 `dcf800f`**（`dap.rs` +51/−4、`tests/dap.rs` +105、`cli.rs` +1/−1、`tests/cli.rs` +4；base `1b6694b`（含主线 R1 两个提交）；仅 own 4 文件）。**主线**：主线新一批 **R1/40**：`f65c10a`（GAP-03 owned enum match move）+ `1b6694b`（收口）；R1 官方门 **1523 passed / 0 failed / 6 ignored**（511.7s）；`enum_drop` +1。**计数**：**当前 1523**（R1 官方门）；343 +1 → **下一门预期 1524**；`dap` **94**、`cli` 23、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2。**CI/发布（08:34）**：342 CI+release 双绿；`dev-latest` 一致 00:31:45Z（5/5+3/3）= 342 release；343 `dcf800f` CI/release 触发 → 下轮核。**边界**：`stepOut` 守护仍未加；长期边界/§18.8 外部项不变。**下一步（344）**：核 343 CI/release 与 dev-latest；待修回填 344；继续待修；观察主线 R2 动向。证据 `docs/l6/repair-343-dap-unsupported-breakpoints-rejected-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 79）：2026-12-20 第 342 轮（项目 200/240；新窗口 342–381 第 1/40；DAP 能力位 `supportsExceptionInfoRequest` 改 true；`dap` 92→93）**：**bug**：334 已实现 `exceptionInfo` 请求，但 `capabilities()` 里 `supportsExceptionInfoRequest` 仍 `false` → 合规客户端（VS Code 等）按能力位不会发 `exceptionInfo`（该请求形同虚设）。**修复**（`crates/lanc/src/dap.rs::capabilities`）：`supportsExceptionInfoRequest` → `true`（其余：`supportsTerminateRequest`/`supportTerminateDebuggee`/`supportsConfigurationDoneRequest` true、未实现项保持 false）。**回归**（`tests/dap.rs` +1）：`dap_initialize_advertises_exception_info_capability`——initialize 响应含 4 个 true 与 `supportsConditionalBreakpoints`/`HitConditionalBreakpoints`/`StepBack`/`ExceptionOptions` false；**旧代码实测 FAILED**（`supportsExceptionInfoRequest=false` 0.75s）→ 新代码 **PASS（1.18s）**；全量 `dap` 93/93（16.50s）、`bin` 63/63、fmt/clippy 0。**落盘 `4cc8e73`**（`dap.rs` +3/−1、`tests/dap.rs` +41；base `51d4e13`）；证据 `ba507ca`。**CI/发布**：342 CI `50558564258` success、release `50558564244` success；**dev-latest 一致 00:31:45Z（5/5+3/3）= 342 release**（linux 00:26:36；windows 00:31:41；`SHA256SUMS` 00:31:45）。**备注**：342 待修回填因主线 08:17:13–约 08:33 持锁顺延，与 343 合并补入。**计数**：当前 1521（341 门）→ 342 +1、343 +1 → 下一门预期 1524；`dap` 94。**下一步**：见 343。
>
> **最近更新（修复 AI · 待修专项 78）：2026-12-20 第 341 轮（项目 199/200；goal 40/40 末轮；窗口 300–339 已满 40/40；最终全量稳定树门 1521/0 failed/6 ignored + 收尾）**：**最终全量门**（快照 `C:\tmp\man-origin-341` = `77d9fd1` + `设计文档`/`规划清单` 副本；`cargo test --workspace`，约 9min）：**1519 passed / 0 failed / 6 ignored**（121 个测试二进制；`checks` 365/1 ignored 159.15s、`conformance` 14 passed 109.53s、`dap` 92（15.18s）、`cli` 23（1.21s）、`test_cmd` 24（6.34s）、`bin` 63、`enum_drop` 2、`audit_cap` 2、`grammar_contract` 4/4）+ 显式 `#[ignore]` 门测试 `global_address_is_valid_at_runtime`（4.22s）、`fuzz_h1_structural_smoke`（1.85s）→ **稳定树门 1521 passed / 0 failed / 6 ignored = 预期 1521 ✓**（= R40 1497 + 317–340 +24）。**CI**：`13a90da`/`e515246`（339）CI success；338/337 全部 CI success；`201dd47`（337 doctor 修复）CI `50524449830` success；340 `991f3f4` CI `50526067557` in_progress；341 CI 触发。**dev-latest 一致**（18:56:19Z：5/5+3/3 全 OK）= **338 `7cc48d8` release `50524741262` success**（linux sums 18:51:35；windows 18:56:14；`SHA256SUMS` 18:56:19）；340 `991f3f4` release `50526067588` in_progress。**清理**：`lanc-*` 4 新（02:55；旧 3 已不在 → 330 清扫生效）；`lanc-checks` 855 文件/0.67MB、`lanc-tests` 22 文件/0.13MB；无 `man-dap-*`/`lanc-dap-*`/`lanc-cli-help-*`/`lanc-doctor-smoke-*`/`man-doctor-probe-churn-*`/`man_lsp-*`/`man-lanc-test-*` 残留；无 `lanc`/`a.out`/`qemu`/`clang` 孤儿；仓库干净、无锁；无新主线轮。**计数**：**当前 1521**（最终门；1519 cargo + 2 显式 ignored）；下一门预期 = **1521**；`dap` **92**、`cli` **23**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**收尾**：窗口 300–339 共 40 轮已满；goal 40/40 末轮；项目 **199/200**（额度 200 差 1 轮——goal 40 轮上限，非真实阻塞；未虚报）；**Gate-L 未过、无发布**；**未做/边界**：`stepOut` 守护（未复现危害）、多线程/CFI/内联/行表回跳/间接返回行 `stepIn` 等长期边界、§18.8 外部开放项、`lanc test` 剩余/`Wrapping`/`Box` 等主线/1.x；总结与证据索引见 `docs/l6/repair-341-final-full-gate-and-wrapup-2026-12-20.md`。**下一步**：若用户续期（342 轮→200/200）再继续；否则窗口/goal 到此收口。
>
> **最近更新（修复 AI · 待修专项 77）：2026-12-20 第 340 轮（项目 198/200；goal 39/40；窗口 300–339 已满 40/40；异常停住后 `stepIn` 端到端；`dap` 91→92）**：`crates/lanc/tests/dap.rs` +1：`dap_exception_step_in_then_continue_ends_process`——unsafe 空指针解引用（0xC0000005）→ 第一次机会 `stopped reason=exception`（`异常 0xc0000005`，不含「第二次机会」）→ `stepIn`（故障指令非 call → TF 单步 + `DBG_EXCEPTION_NOT_HANDLED` 交回）→ **第二次机会** `stopped`（含「第二次机会」）→ `continue`（第二次机会 NOT_HANDLED）→ `exited exitCode=3221225477`。**旧代码（334 前 `3d63dfd` dap.rs）实测 FAILED**（`stepIn` 后 stopped message 无「第二次机会」1.66s；步进本身不挂死）→ 新代码 **PASS（3.32s）**；本轮纯补覆盖、无产品代码改动；全量 `dap` **92/92**（15.65s）、`bin` 63/63、fmt/clippy 0；无残留。**落盘 `991f3f4`**（`tests/dap.rs` +87；base `13a90da`；仅 own 1 文件）。**计数**：**当前 1520**（339 全量稳定树门）；340 再 +1 → **下一门预期 1521**（主线新轮另计）；`dap` **92**、`cli` 23、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**CI/发布（02:52）**：dev-latest 仍 18:44:33Z 一致（5/5+3/3；= 336 `16aa6c2` release）；338 `7cc48d8` release in_progress；337 cancelled；339 `e515246`/`13a90da` CI in_progress；**338 代码/证据 CI 全绿**（`7cc48d8`/`5bb8904`/`04c0621` success）；340 `991f3f4` CI 触发 → 下轮（341，goal 40/40 末轮）核 338/339/340 release 最终与 340 CI；§18.8 §0.4 追加 02:52 复核。**边界**：异常停住后 `next`/`stepIn`/`stepOut` 均已测；`stepOut` 守护仍未加；长期边界/§18.8 外部项不变。**下一步（341，goal 40/40 末轮）**：核 338/339/340 release 最终 dev-latest 与 340 CI；待修回填 341；最终收尾 + 最终总结（诚实：额度 199/200 未满因 goal 40 轮上限；Gate-L 未过/无发布）。证据 `docs/l6/repair-340-dap-exception-stepin-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 76）：2026-12-20 第 339 轮（项目 197/200；窗口 300–339 第 40/40 末轮；全量稳定树门 1520/0 failed/6 ignored + CI/发布最终核对）**：**全量门**（快照 `C:\tmp\man-origin-339` = `04c0621` + `设计文档`/`规划清单` 副本；`cargo test --workspace`，约 7min）：**1518 passed / 0 failed / 6 ignored**（121 个测试二进制；`checks` 365/1 ignored 159.14s、`conformance` 14 passed 102.34s、`dap` 91（14.07s）、`cli` 23（1.22s）、`test_cmd` 24（6.26s）、`bin` 63、`enum_drop` 2、`audit_cap` 2、`grammar_contract` 4/4）+ 显式 `#[ignore]` 门测试 `global_address_is_valid_at_runtime`（4.22s）、`fuzz_h1_structural_smoke`（1.83s）→ **稳定树门 1520 passed / 0 failed / 6 ignored = 预期 1520 ✓**（R40 1497 + 317–338 +23）。注：`git archive` 中文目录名乱码（`设计文档`→乱码）致 `grammar_contract` 首次失败，复制真实 `设计文档`/`规划清单` 后通过——非产品/测试缺陷。**CI 验证**：`201dd47`（337 doctor 探针修复）CI `50524449830` **success**；`143f07a`/`c02e22b`/`8f8ef0f`/`fde9464`/`a570de5`/`ebbd418`/`2c38be7`/`56c449e`/`4149dbf` CI success；`16aa6c2` CI failure = 修复前 doctor 竞态（历史）。**dev-latest 一致**（18:44:33Z：5/5+3/3 全 OK）= **336 `16aa6c2` release `50523592383` success**（linux sums 18:40:52；`SHA256SUMS` 18:44:33）；337 `201dd47` release cancelled；338 `7cc48d8` release in_progress；339 CI/发布触发。**清理**：gate 后 `lanc-*` 仅 3 新（02:41–02:42；02:30 的 7 个旧目录已不在 → 330 清扫生效）；`lanc-checks` 855 文件/0.67MB、`lanc-tests` 22 文件/0.13MB；无 `man-dap-*`/`lanc-dap-*`/`lanc-cli-help-*`/`lanc-doctor-smoke-*`/`man-doctor-probe-churn-*`/`man_lsp-*`/`man-lanc-test-*` 残留；无 `lanc`/`a.out`/`qemu`/`clang` 孤儿；仓库干净、无锁。**计数**：**当前 1520**（全量门；1518 cargo + 2 显式 ignored）；下一门预期 = **1520**（无待入新测试；主线新轮另计）；`dap` **91**、`cli` **23**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**额度**：339=197/200；窗口 40/40 已满；goal 轮次 38/40（若续 340/341 → 198/199，额度 200 未满）。**边界**：`stepOut` 守护仍未加；异常停住后 `stepIn` 未单测；其余长期边界/§18.8 外部项不变。**下一步**：核 338/339 release 最终 dev-latest 与 CI；若 goal 续行则回填 340 并只做复核/收尾，直到 goal 40/40 或真实阻塞。证据 `docs/l6/repair-339-window-final-full-gate-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 75）：2026-12-20 第 338 轮（项目 196/200；窗口 300–339 第 39/40；异常停住后步进语义端到端；`dap` 90→91）**：`crates/lanc/tests/dap.rs` +1：`dap_exception_next_then_step_out_ends_process`——unsafe 空指针解引用（0xC0000005）→ 第一次机会 `stopped reason=exception`（`异常 0xc0000005`，不含「第二次机会」）→ `next`（`DBG_EXCEPTION_NOT_HANDLED` 交回）→ 未处理 → **第二次机会** `stopped`（含「第二次机会」）→ `stepOut`（顶层 main 无 Man 调用者 → 交回/结束）→ `exited exitCode=3221225477`。**旧代码（334 前 `3d63dfd` dap.rs）实测 FAILED**（`next` 后 stopped message 无「第二次机会」2.15s；步进本身不挂死）→ 新代码 **PASS（3.38s）**；本轮纯补覆盖、无产品代码改动；全量 `dap` **91/91**（15.35s）、`bin` 63/63、fmt/clippy 0；无残留。**落盘 `7cc48d8`**（`tests/dap.rs` +87；base `143f07a`；仅 own 1 文件）。**计数**：当前 1497；317–320 各 dap +1 + 321/322 各 test_cmd +1 + 325 checks/cli 各 +1 + 326 dap +1 + 327 dap +2 + 328 dap +2 + 329 dap +2 + 330 checks +1 + 331 dap +1 + 332 dap +1 + 333 dap +1 + 334 dap +1 + 335 dap +1 + 337 cli +1 + 338 dap +1 → **下一门预期 1520**（主线新轮另计）；`dap` **91**、`cli` 23、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**CI/发布（02:39）**：dev-latest 仍 18:33:54Z 一致（5/5+3/3；= 333 release）；336 `16aa6c2` release in_progress；337 `201dd47` release pending；**CI 再次命中同一 doctor 竞态**：`50523592396`（16aa6c2）windows failure 仍为 `doctor_concurrent_runs_use_isolated_temp_dirs`（cli.rs:438；与 336 帮助无关）→ 印证 337 修复必要；`335` CI success；`fde9464`/`8f8ef0f`/`a570de5` CI success；`201dd47` CI `50524449830` in_progress；338 `7cc48d8` CI 触发 → 下轮核 `201dd47` CI 绿色与 336/337 release 最终；§18.8 §0.4 追加 02:39 复核。**边界**：异常停住后 `stepIn` 未单测；`stepOut` 守护仍未加；其余边界不变。**下一步（339）**：核 `201dd47` CI 绿色与 336/337 release 最终 dev-latest；待修回填 339；窗口末轮收尾；观察主线动向。证据 `docs/l6/repair-338-dap-exception-step-semantics-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 74）：2026-12-20 第 337 轮（项目 195/200；窗口 300–339 第 38/40；doctor 并发探针竞态修复 + 全量自检；`cli` 22→23）**：**CI 事故**：`50523152361`（`7ccb5db`，334 证据提交，docs-only）windows CI **failure**——`doctor_concurrent_runs_use_isolated_temp_dirs`（cli.rs:438 某 doctor 退出非 0）；根因 = `dir_writable` 探针用**固定名 `.lanc-doctor-probe`** 写共享目录（MAN_HOME/包缓存）：并发 doctor 互相 write/remove 同名探针（一方删除 delete-pending 时另一方 create 失败）→ D2（E-DOCTOR-HOME）/D9 假失败、doctor 退出 1；本地 240 并发复现 1 次 `[FAIL] D2`；与 334 代码无关。**修复**（`crates/lanc/src/cli.rs::dir_writable`）：探针改 `.lanc-doctor-probe-<pid>`（用完即删自己的；同 304/308 smoke 隔离思路）。**回归**（`tests/cli.rs` +1）：`doctor_concurrent_runs_ignore_legacy_shared_probe_churn`——`MAN_HOME=临时目录`，同伴线程不停建/删旧固定名；并发 12 doctor 必须全 exit 0 + `0 errors` + 无探针残留；**旧代码实测 2/4 FAILED**（竞态窗口小、间歇；CI 32 次命中）→ 新代码 **PASS（1.66s）**。**全量自检**（快照 `C:\tmp\man-origin-337` = `ebbd418`+2 文件）：`checks` **365/1 ignored**（160.44s）、`dap` **90/90**（13.19s）、`cli` **23/23**（2.48s）、`test_cmd` 24/24（6.32s）、`enum_drop` 2/2、`bin` 63/63、`audit_cap` 2/2、fmt/clippy 0。**临时目录实测**：全量 checks 前 `lanc-*` **7 陈旧（02:08）→ 330 清扫全删（0 残留）**、本轮仅 7 新鲜（02:30）保留；`lanc-checks` 853/0.66MB、`lanc-tests` 22/0.13MB；清 `lanc-cli-help-*` 2、`man-doctor-probe-churn-*` 2；无孤儿进程。**落盘 `201dd47`**（`cli.rs` +5/−1、`tests/cli.rs` +77；base `ebbd418`；仅 own 2 文件）。**计数**：当前 1497；317–320 各 dap +1 + 321/322 各 test_cmd +1 + 325 checks/cli 各 +1 + 326 dap +1 + 327 dap +2 + 328 dap +2 + 329 dap +2 + 330 checks +1 + 331 dap +1 + 332 dap +1 + 333 dap +1 + 334 dap +1 + 335 dap +1 + 337 cli +1 → **下一门预期 1519**（主线新轮另计）；`dap` **90**、`cli` **23**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**CI/发布（02:36）**：**dev-latest 一致**（18:33:54Z：5/5+3/3 全 OK；= **333 `a79991f` release success**；linux sums 18:28:57；windows full 18:33:51；SHA256SUMS 18:33:54）；334/335 release cancelled；336 `16aa6c2` release in_progress；337 `201dd47` release pending；`50523152361`（7ccb5db）failure（=本轮修复的 doctor 竞态；与 334 无关）；`fde9464`/`56c449e`/`4149dbf` CI success；其余 CI in_progress → 下轮核 336 release 最终与 201dd47 CI；§18.8 §0.4 追加 02:36 最终核对（含 CI 事故与修复）。**边界**：doctor 探针残留仅在 remove 失败时可能留 `.lanc-doctor-probe-<pid>`（极小）；`stepOut` 守护仍未加；其余边界不变。**下一步（338）**：核 336 release 最终 dev-latest 与 201dd47 CI；待修回填 338；最终核对/收尾；观察主线动向。证据 `docs/l6/repair-337-doctor-probe-race-and-final-suite-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 73）：2026-12-20 第 336 轮（项目 194/200；窗口 300–339 第 37/40；`lanc --help` 主帮助与真实行为同步——含 F-4 撤销后 overflow 默认说明纠正）**：`crates/lanc/src/cli.rs::usage_text()`：① overflow 说明「默认跟随 -O：-O0/-O1 检查、-O2 起回绕，规格 F-4」→「**默认所有 -O 级别都检查溢出（D70；F-4 已撤销）；=off 显式回绕；unchecked {} 仍 nsw/nuw**」（旧文案误导 -O2 默认回绕）；② build `[-O0..-O3|-Os] [--freestanding] [--overflow-checks=on|off]` + 包构建默认 -O2、run 默认 -O2；③ target `list | add <triple> | add --file <目录|.tar> | remove <triple>`；④ edit `[--script <命令文件> | --keys <按键文件>]` + 「编辑器核心（脚本驱动/按键记录；全屏前端未接入）」（不再写「TUI 编辑器」）；⑤ audit 账本列 + `E-UNSAFE-REASON`；⑥ new 名字规则（字母/数字/_/-）；⑦ env「--json 可省，始终输出 JSON」。`crates/lanc/tests/cli.rs` 主帮助断言 +14 needles +2 反断言（不得再含「TUI 编辑器」「默认跟随 -O」）。**验证**（快照 `C:\tmp\man-origin-336` = `8f8ef0f`+2 文件）：**旧帮助实测 FAILED**（缺「默认所有 -O 级别都检查溢出」）→ 修复后通过（1.30s）；`cli` **22/22**（1.82s）、`bin` 63/63、fmt/clippy 0；不增测试数。**落盘 `16aa6c2`**（`cli.rs` +13/−8、`tests/cli.rs` +32；base `8f8ef0f`；仅 own 2 文件）。**计数**：当前 1497；317–320 各 dap +1 + 321/322 各 test_cmd +1 + 325 checks/cli 各 +1 + 326 dap +1 + 327 dap +2 + 328 dap +2 + 329 dap +2 + 330 checks +1 + 331 dap +1 + 332 dap +1 + 333 dap +1 + 334 dap +1 + 335 dap +1；336 不增 → **下一门预期 1518**（主线新轮另计）；`dap` **90**、`cli` 22、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**CI/发布（02:27）**：dev-latest 仍 18:22:08Z 一致（5/5+3/3；= 329 release）；333 `a79991f` release in_progress；334 `4149dbf` release cancelled（并发）；335 `a570de5` release pending；`56c449e`/`7ccb5db`/`4149dbf`/`3d63dfd`/`f6098cb`/`a79991f`/`fde9464`/`8f8ef0f` CI 排队；336 `16aa6c2` CI 触发 → 下轮核 333/335 release 最终；§18.8 §0.4 追加 02:27 复核。**边界**：主帮助不展开 `lanc test` 全表（指 `lanc test --help`）；`stepOut` 守护仍未加；其余边界不变。**下一步（337）**：核 333/335 release 最终 dev-latest 与 336 CI；待修回填 337；继续待修；观察主线动向。证据 `docs/l6/repair-336-main-help-sync-overflow-and-commands-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 72）：2026-12-20 第 335 轮（项目 193/200；窗口 300–339 第 36/40；exceptionInfo 错误路径端到端；`dap` 89→90）**：`crates/lanc/tests/dap.rs` +1：`dap_exception_info_error_paths`——① `initialize` 后 `launch` 前 `exceptionInfo` → failure「尚未开始调试」；② `launch`+bp 停普通行 `reason=breakpoint` 时 `exceptionInfo` → failure「当前未停在异常上」；③ 随后 `continue` 正常退出 `exitCode=42`（错误请求不影响会话状态）。**旧代码（334 前 `3d63dfd` 的 `dap.rs`）实测 FAILED**（两者均回「不支持的 DAP 请求：exceptionInfo」，1.03s）→ 新代码 **PASS（1.65s）**；本轮纯补覆盖、无产品代码改动；全量 `dap` **90/90**（14.44s）、`bin` 63/63、fmt/clippy 0；无残留。**落盘 `a570de5`**（`tests/dap.rs` +104；base `56c449e`；仅 own 1 文件）。**计数**：当前 1497；317–320 各 dap +1 + 321/322 各 test_cmd +1 + 325 checks/cli 各 +1 + 326 dap +1 + 327 dap +2 + 328 dap +2 + 329 dap +2 + 330 checks +1 + 331 dap +1 + 332 dap +1 + 333 dap +1 + 334 dap +1 + 335 dap +1 → **下一门预期 1518**（主线新轮另计）；`dap` **90**、`cli` 22、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**CI/发布（02:26）**：dev-latest 仍 18:22:08Z 一致（5/5+3/3；= 329 release）；333 `a79991f` release in_progress；334 `4149dbf` release pending；`56c449e`/`7ccb5db`/`4149dbf`/`3d63dfd`/`f6098cb`/`a79991f`/`90af26c`/`fc3357f` CI 排队；335 `a570de5` CI 触发 → 下轮核 333/334 release 最终；§18.8 §0.4 追加 02:26 复核。**边界**：exceptionInfo 错误信息中文固定文本；`stepOut` 守护仍未加；其余 DAP/§18.8 边界不变。**下一步（336）**：核 333/334 release 最终 dev-latest 与 335 CI；待修回填 336；继续待修；观察主线动向。证据 `docs/l6/repair-335-dap-exception-info-error-paths-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 71）：2026-12-20 第 334 轮（项目 192/200；窗口 300–339 第 35/40；DAP 异常停住完善——exceptionInfo + 第一/二次机会 + dap 帮助同步；`dap` 88→89）**：**问题**：异常停住（`reason=exception`）无端到端测试；`exceptionInfo` 未实现（客户端收到「不支持的 DAP 请求：exceptionInfo」）；continue（NOT_HANDLED）后未处理异常再次停住 message 与第一次相同。**修复**：`Debugger.last_exception`（异常停住写入、resume 清空）+ `exception_passed`（resume 以 NOT_HANDLED 交回 → 下一异常事件为第二次机会，message「第二次机会：程序未处理」）；`Adapter::handle` 新增 `exceptionInfo`（`exceptionId`=`0x{code:08x}`、`description`（0xc0000005 访问冲突/0xc0000094 整数除零/0xc00000fd 栈溢出/0x80000003 断点/其它 Win32 异常）、`breakMode: "always"`、`details{message,typeName,fullTypeName}`；未启动/未停异常明确报错）；`cli.rs` `dap --help` 请求表 +`exceptionInfo`、新增「运行中请求」与「第二次机会」说明。**回归**：`dap_exception_stop_and_exception_info`（unsafe 空指针解引用 → `stopped reason=exception` message `异常 0x`；`exceptionInfo` success `0xc0000005`/`访问冲突`/`always`；`continue` → 第二次机会 `stopped` 含「第二次机会」；再 `continue` → `exited exitCode=3221225477`）；**旧代码 FAILED**（exceptionInfo 不支持 1.76s）→ 修复后 **PASS（3.15s）**；`tests/cli.rs` dap needles +3（**旧帮助 FAILED** 缺 exceptionInfo，1.23s）。**验证**（快照 `C:\tmp\man-origin-334` = `3d63dfd`+4 文件）：全量 `dap` **89/89**（13.63s）、`cli` 22/22、`bin` 63/63、fmt/clippy 0。**落盘 `4149dbf`**（`dap.rs` +68/−1、`tests/dap.rs` +101、`cli.rs` +1/−1、`tests/cli.rs` +4；base `3d63dfd`；仅 own 4 文件）。**计数**：当前 1497；317–320 各 dap +1 + 321/322 各 test_cmd +1 + 325 checks/cli 各 +1 + 326 dap +1 + 327 dap +2 + 328 dap +2 + 329 dap +2 + 330 checks +1 + 331 dap +1 + 332 dap +1 + 333 dap +1 + 334 dap +1 → **下一门预期 1517**（主线新轮另计）；`dap` **89**、`cli` 22、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**CI/发布（02:23）**：**dev-latest 一致**（18:22:08Z：5/5+3/3 全 OK；= **329 `68b7dbc` release success**；linux sums 18:17:03；windows full 18:22:04；SHA256SUMS 18:22:08）；330/331/332 release cancelled；333 `a79991f` release in_progress；334 `4149dbf` release pending；`3d63dfd`/`f6098cb`/`a79991f`/`90af26c`/`fc3357f` CI 排队 → 下轮核 333/334 release 最终；§18.8 §0.4 追加 02:23 最终核对。**边界**：exceptionInfo breakMode 固定 always、details.stackTrace 未给；`stepOut` 守护仍未加；其余 DAP/§18.8 边界不变。**下一步（335）**：核 333/334 release 最终 dev-latest 与 334 CI；待修回填 335；继续待修；观察主线动向。证据 `docs/l6/repair-334-dap-exception-info-second-chance-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 70）：2026-12-20 第 333 轮（项目 191/200；窗口 300–339 第 34/40；DAP 运行中查询请求立即应答；`dap` 87→88）**：**bug**：运行中 `threads`/`stackTrace`/`scopes`/`variables`/`evaluate` 在 `resume` 期间排队到「停下后」——死循环/长跑目标时客户端（刷新线程/变量）永不回应而挂起；目标自然退出时请求丢失 → `Disconnected`。**修复**（`crates/lanc/src/dap.rs`，+66 行）：`PreemptRequest::RunningRequest{seq,command,args}`（drain 运行中立即收集 threads/stackTrace/scopes/variables/evaluate；剩余请求留通道）；`Adapter::resume` 循环新分支——`threads` 立即调 handler 返回当前线程列表（`Debugger::thread_ids()` 运行中可用，success）；`stackTrace`/`scopes`/`variables`/`evaluate` 立即 failure「目标正在运行：请先 pause（或等停下）再查询」（不读上次停点陈旧数据）→ `Debugger::wait_more` 继续等事件。**回归**（`tests/dap.rs` +1）：`dap_running_queries_respond_immediately`——死循环 launch+`process`+200ms→运行中 `threads` 5s 内 success+线程列表；`evaluate`/`stackTrace` 5s 内 failure 含「目标正在运行」；随后运行中 `terminate`（329 preempt）成功退出、`rq.exe` 结束、目录可删；**旧代码 FAILED**（`等 DAP 消息超时` 21.77s）→ 修复后 **PASS（2.12s）**。**验证**（快照 `C:\tmp\man-origin-333` = `90af26c`+2 文件）：全量 `dap` **88/88**（13.14s）、`cli` 22/22、`bin` 63/63、fmt/clippy 0；无残留。**落盘 `a79991f`**（`dap.rs` +66、`tests/dap.rs` +144；base `90af26c`；仅 own 2 文件）。**计数**：当前 1497；317–320 各 dap +1 + 321/322 各 test_cmd +1 + 325 checks/cli 各 +1 + 326 dap +1 + 327 dap +2 + 328 dap +2 + 329 dap +2 + 330 checks +1 + 331 dap +1 + 332 dap +1 + 333 dap +1 → **下一门预期 1516**（主线新轮另计）；`dap` **88**、`cli` 22、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**CI/发布（02:19）**：dev-latest **发布中间态**（18:17:03Z：linux 18:17:03 已更新 3/3 OK；windows/`SHA256SUMS` 仍 18:09:37/41 = 326 release）；327 pending；329 in_progress；330 cancelled；`90af26c`/`fc3357f`/`54d5eb2`/`295bd29`/`7c054ce`/`f405298` CI 排队；333 `a79991f` CI 触发 → 下轮核 327/329 release 最终；§18.8 §0.4 追加 02:19 复核。**边界**：运行中请求现全部即时应答；`threads` 列表为当前已知目标线程；`stepOut` 守护仍未加；其余 DAP/§18.8 边界不变。**下一步（334）**：核 327/329 release 最终 dev-latest 与 333 CI；待修回填 334；继续待修；观察主线动向。证据 `docs/l6/repair-333-dap-running-queries-immediate-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 69）：2026-12-20 第 332 轮（项目 190/200；窗口 300–339 第 33/40；DAP `launch` 错误路径端到端；`dap` 86→87；旧代码通过纯补覆盖）**：`crates/lanc/tests/dap.rs` +1：`dap_launch_errors_then_valid_launch_recovers`——同一会话：`launch {}` → failure「launch 缺少 program」；`program` 指向不存在的 exe → failure「找不到可执行文件」；`program` 为有类型错误的 `.man` → failure「编译失败」（覆盖 299 编译失败临时目录回收路径）；三次失败后 DAP 仍存活、合法 `launch` 成功进入运行、`configurationDone`→`process`、运行中 `terminate`（329 preempt）成功退出；验证失败路径不留半初始化状态。**旧代码通过**（1.93s）→ 本轮**纯补覆盖、不改产品代码、不声称 FAILED**；全量 `dap` **87/87**（13.65s）、`bin` 63/63、fmt/clippy 0；无残留进程/目录。**落盘 `54d5eb2`**（`tests/dap.rs` +119；base `295bd29`；仅 own 1 文件）。**计数**：当前 1497；317–320 各 dap +1 + 321/322 各 test_cmd +1 + 325 checks/cli 各 +1 + 326 dap +1 + 327 dap +2 + 328 dap +2 + 329 dap +2 + 330 checks +1 + 331 dap +1 + 332 dap +1 → **下一门预期 1515**（主线新轮另计）；`dap` **87**、`cli` 22、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**CI/发布（02:16）**：dev-latest 仍 18:09:41Z 一致（5/5+3/3；= 326 release）；327 `c366899` release pending；329 `68b7dbc` release in_progress；330 `a8f70ed` release cancelled（并发）；`295bd29`/`7c054ce`/`f405298`/`0c518c4`/`4629419` CI 排队；332 `54d5eb2` CI 触发 → 下轮核 327/329 release 最终；§18.8 §0.4 追加 02:16 复核。**边界**：`configurationDone` 无 launch 未测；运行中 threads/stackTrace/evaluate 仍排队；`stepOut` 守护仍未加；其余 DAP/§18.8 边界不变。**下一步（333）**：核 327/329 release 最终 dev-latest 与 331/332 CI；待修回填 333；继续待修；观察主线动向。证据 `docs/l6/repair-332-dap-launch-error-paths-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 68）：2026-12-20 第 331 轮（项目 189/200；窗口 300–339 第 32/40；DAP 运行中 setBreakpoints 立即应用并应答；`dap` 85→86）**：**bug**：运行中 `setBreakpoints` 在 `resume` 期间排队到「停下后」——运行中改断点/加断点无应答；目标自然跑完时请求被丢弃、DAP 退出 → 客户端 `Disconnected`、断点永不生效。**修复**（`crates/lanc/src/dap.rs`，+147/−40）：`PreemptRequest::SetBreakpoints{seq,args}`（drain 运行中立即收集；剩余请求留通道下一轮；preempt 占用时 terminate/disconnect 入 deferred）；`Adapter::resume` 循环化——`Preempted::SetBreakpoints` → 调 `self.handle("setBreakpoints")` 应用断点+应答 verified → `Debugger::wait_more`（= 再入 `wait_loop`，不重发 ContinueDebugEvent、不碰 TF/停住状态）继续等事件；Stopped/Exited/terminate/disconnect/Err 分支不变。**回归**（`tests/dap.rs` +1）：`dap_set_breakpoints_while_running_applies_immediately`——`spin(1_500_000_000)` launch+`process`+200ms→运行中 `setBreakpoints` 循环后行→5s 内 success/verified→目标跑到该行 `reason=breakpoint` 停住（1 帧 main）→`continue` exitCode=0；**旧代码 FAILED**（`等 DAP 消息超时: Disconnected` 4.59s）→ 修复后 **PASS（4.75s）**。**验证**（快照 `C:\tmp\man-origin-331` = `0c518c4`+2 文件）：全量 `dap` **86/86**（13.32s）、`cli` 22/22、`bin` 63/63、fmt/clippy 0；无残留进程/目录。**落盘 `f405298`**（`dap.rs` +147/−40、`tests/dap.rs` +114；base `0c518c4`；仅 own 2 文件）。**计数**：当前 1497；317–320 各 dap +1 + 321/322 各 test_cmd +1 + 325 checks/cli 各 +1 + 326 dap +1 + 327 dap +2 + 328 dap +2 + 329 dap +2 + 330 checks +1 + 331 dap +1 → **下一门预期 1514**（主线新轮另计）；`dap` **86**、`cli` 22、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**CI/发布（02:13）**：dev-latest 仍 18:09:41Z 一致（5/5+3/3；= 326 release）；327 pending；329 in_progress；330 pending；`0c518c4`/`4629419`/`a8f70ed`/`0e33dcd`/`4dbc0d1`/`68b7dbc` CI 排队；331 `f405298` CI 触发 → 下轮核 327/329/330 release 最终；§18.8 §0.4 追加 02:13 复核。**边界**：运行中 pause/terminate/disconnect/setBreakpoints 现均立即处理；运行时 threads/stackTrace/evaluate 仍排队到下次停下；`stepOut` 守护仍未加；其余 DAP/§18.8 边界不变。**下一步（332）**：核 327/329/330 release 最终 dev-latest 与 331 CI；待修回填 332；继续待修；观察主线动向。证据 `docs/l6/repair-331-dap-setbreakpoints-while-running-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 67）：2026-12-20 第 330 轮（项目 188/200；窗口 300–339 第 31/40；`lanc-<pid>` 旧构建目录清扫 + 待修清单清理；`checks` 364→365）**：`crates/lanc/tests/checks.rs`：新增 `sweep_stale_lanc_build_dirs`（在 `dir()` 的 `OnceLock` 首次触发，与 325 静态清扫同处）——遍历 `%TEMP%`，只匹配 `lanc-<数字>` 目录、取**目录内文件最新 mtime**（无文件退回目录 mtime），最新 < now-15min → `remove_dir_all`（并发/正在构建的新文件→保留；非 `lanc-<数字>` 不碰；幂等）；+1 测试 `stale_lanc_build_dirs_are_swept`（旧文件目录删/新鲜留/其它名字不碰/幂等）。**实测清理**：`lanc-*` **15 个**（01:41–01:46，`a.out`/`out.ll`/`link.ld`/`out.o`）→ **0**；全量 checks 后仅本轮 **8 个**新鲜目录（下一轮 >15min 自动清）；另清 3 个陈旧 `lanc-cli-help-*`。**待修清单清理**：DAP 项标题计数 `dap` 61/61、bin 62 → **85/85、63**；过期句「运行中其它请求排队，terminate/disconnect 永不停止时需等停止」→「运行中其它请求（setBreakpoints/threads/stackTrace/evaluate 等）仍排队到下次停下（329 已把 terminate/disconnect 改为立即处理）」，`已修` 补 329 事实；临时目录项标题补 +316+317+325+330，`lanc-tests`/`lanc-checks`「未清」→ 325 静态清扫 + 330 `lanc-*` 清扫，`已修` 补 330 事实。**验证**（快照 `C:\tmp\man-origin-330` = `0e33dcd`+1 文件）：全量 `checks` **365 passed / 1 ignored（160.71s）**、`cli` 22/22、`bin` 63/63、fmt/clippy 0；`lanc-checks` 853 文件/0.66MB、`lanc-tests` 22 文件/0.13MB。**落盘 `a8f70ed`**（`tests/checks.rs` +99/−1；base `0e33dcd`；仅 own 1 文件）。**计数**：当前 1497；317–320 各 dap +1 + 321/322 各 test_cmd +1 + 325 checks/cli 各 +1 + 326 dap +1 + 327 dap +2 + 328 dap +2 + 329 dap +2 + 330 checks +1 → **下一门预期 1513**（主线新轮另计）；`dap` 85、`cli` 22、`test_cmd` 24、`checks` **365**/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**CI/发布（02:10）**：**dev-latest 一致**（18:09:41Z：5/5+3/3 全 OK；= **326 `3c63efe` release success**；deb 172,603,230 @18:05:10Z；linux sums 18:05:13；windows full 153,196,315 @18:09:37Z）；327 `c366899` release pending；328 `f0c8904` release cancelled；329 `68b7dbc` release in_progress；`0e33dcd`/`4dbc0d1`/`68b7dbc`/`16c5bfd`/`1eca594` CI 排队；330 `a8f70ed` CI 触发 → 下轮核 327/329 release 最终；§18.8 §0.4 追加 02:10 最终核对。**边界**：`--emit-ir` 等无 `-o` 仍保留默认产物（只清 >15min 旧目录）；`stepOut` 守护仍未加；其余 DAP/§18.8 边界不变。**下一步（331）**：核 327/329 release 最终 dev-latest 与 330 CI；待修回填 331；继续待修；观察主线动向。证据 `docs/l6/repair-330-lanc-build-dirs-sweep-and-list-cleanup-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 66）：2026-12-20 第 329 轮（项目 187/200；窗口 300–339 第 30/40；DAP 运行中 terminate / disconnect(false) 无响应（Stop 按钮卡死）bug 修复；`dap` 83→85）**：**bug**：旧代码在 `resume` 期间只对 `pause` 立即处理，`terminate`/`disconnect` 一律排队到「停下后」→ 死循环/长跑目标永不停 → 请求无应答/DAP 卡死/客户端超时（目标自然退出时请求被丢弃且无响应）。**修复**（`crates/lanc/src/dap.rs`，+62 行）：`Debugger.preempt: Option<PreemptRequest>`（`Terminate(seq)`/`Disconnect{seq,keep}`）+ `StopOutcome::Preempted`；`drain_pending_requests` 运行中立即处理 terminate（kill）/disconnect（按 `terminateDebuggee` 决定 kill 或保活；仅首个生效）；`wait_loop` 见 preempt 立即返回（不等调试事件）；`Adapter::resume` 应答 `terminate`/`disconnect` success（keep→`keep_debuggee=true`→Drop `Debugger::detach` 放行目标）并 `quit=true`。**回归**（`tests/dap.rs` +2）：① `dap_terminate_while_running_responds_and_kills_target`——死循环 launch+`process`+200ms→`terminate`→<5s 应答 success、DAP 退出、`tr.exe` ≤5s 消失、目录可删；**旧代码 FAILED**（`等 DAP 消息超时` 21.95s）→ 修复后 **PASS（2.10s）**；② `dap_disconnect_keep_debuggee_while_running_runs_free`——`spin(1.5e9)`→`disconnect {"terminateDebuggee":false}`→<5s 应答、DAP 退出、目标仍存活并自行跑完退出≤20s；**旧代码 FAILED**（`等 DAP 消息超时: Disconnected` 4.71s）→ 修复后 **PASS（4.09s）**。**验证**（快照 `C:\tmp\man-origin-329` = `16c5bfd`+2 文件）：全量 `dap` **85/85**（15.99s）、`cli` 22/22、`bin` 63/63、fmt/clippy 0；无残留进程/目录。**落盘 `68b7dbc`**（`dap.rs` +62、`tests/dap.rs` +253；base `16c5bfd`；仅 own 2 文件）。**计数**：当前 1497；317–320 各 dap +1 + 321/322 各 test_cmd +1 + 325 checks/cli 各 +1 + 326 dap +1 + 327 dap +2 + 328 dap +2 + 329 dap +2 → **下一门预期 1512**（主线新轮另计）；`dap` **85**、`cli` 22、`test_cmd` 24、`checks` 364/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**CI/发布（02:05）**：dev-latest 仍 17:56:39Z 一致（5/5+3/3；= 324 release）；326/327/328 release 仍处理/排队（`c366899`/`f0c8904` pending；`3c63efe` 未见完成）；`16c5bfd`/`1eca594`/`f0c8904`/`d9dfb74`/`824de8b` CI in_progress；329 `68b7dbc` CI 触发 → 下轮核 326–329 release 最终；§18.8 §0.4 追加 02:05 复核。**边界**：运行中 pause（289）与 terminate/disconnect（329）现均立即处理；运行中 setBreakpoints/threads/stackTrace/evaluate 仍排队到下次停下；`stepOut` 守护仍未加（未复现危害）；其余 DAP/§18.8 边界不变。**下一步（330）**：核 326–329 release 最终 dev-latest 与 329 CI；待修回填 330；继续待修；观察主线动向。证据 `docs/l6/repair-329-dap-terminate-disconnect-while-running-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 65）：2026-12-20 第 328 轮（项目 186/200；窗口 300–339 第 29/40；DAP `stepIn` 落在 callee 入口用户断点同址双停 bug 修复 + `setBreakpoints` 中途更换覆盖；`dap` 81→83）**：**bug**：bp 调用行 + callee 入口（fn 行）时，`stepIn` 先报 `reason=step`（callee 入口），`continue` 才在同址再报 `reason=breakpoint`（同址双停）——单步陷阱在 0xCC 执行前到达（RIP 指向断点地址、字节仍 0xCC），旧 `on_single_step` 只按行/函数变化报 step。**修复**（`crates/lanc/src/dap.rs::on_single_step`，+13 行）：在行变化判定**之前**，若 `self.breakpoints.contains_key(&ctx.rip)` → `write_u8(ctx.rip, bp.original)`、`set_tf(false)`、`step=None`、`stop_tid`、`stop_addr=Some(ctx.rip)`（resume 走 `pending_reinsert` 单步越过再补回 0xCC），报 `reason=breakpoint`。**回归**（`tests/dap.rs` +2）：① `dap_step_in_landing_on_callee_breakpoint_stops_at_bp`——bp 调用行 + callee 入口 fn 行；`stepIn` → 入口 `reason=breakpoint`、2 帧 slow←main；`continue` → 直接退出 `exitCode=3`；**旧代码 FAILED**（`reason=step`，0.73s）→ 修复后 PASS（2.48s）；② `dap_set_breakpoints_update_mid_session_replaces_old`——停循环断点 L1（执行 5 次）→ 中途 `setBreakpoints` 只留 L2 + 注释行（无代码 → `verified=false`+message）→ continue 不再停 L1、L2 停一次 → exitCode=5（**旧代码通过、纯补覆盖** 0.76s）。过程：callee bp 初放 `let mut i=0`（stepIn 实停 fn 行，非该行）→ 改 fn 行发现真 bug；无代码行改用注释行（第 2 行有 prologue 代码）。**验证**（快照 `C:\tmp\man-origin-328` = `d9dfb74`+2 文件）：全量 `dap` **83/83**（10.27s）、`cli` 22/22、`bin` 63/63、fmt/clippy 0；无残留。**落盘 `f0c8904`**（`dap.rs` +13、`tests/dap.rs` +254；base `d9dfb74`；仅 own 2 文件）。**计数**：当前 1497；317–320 各 dap +1 + 321/322 各 test_cmd +1 + 325 checks/cli 各 +1 + 326 dap +1 + 327 dap +2 + 328 dap +2 → **下一门预期 1510**（主线新轮另计）；`dap` **83**、`cli` 22、`test_cmd` 24、`checks` 364/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**CI/发布（02:01）**：dev-latest 仍 17:56:39Z 一致（5/5+3/3；= 324 release）；326 `3c63efe` release in_progress；327 `c366899` release pending；`d9dfb74`/`824de8b`/`c366899`/`9d89d99`/`66a4126` CI 排队；328 `f0c8904` CI 触发 → 下轮核 326/327 release 最终；§18.8 §0.4 追加 02:01 复核。**边界**：`stepOut` 守护仍未加（未复现危害）；其余 DAP/`lanc test`/§18.8 边界不变。**下一步（329）**：核 326/327 release 最终 dev-latest 与 328 CI；待修回填 329；继续待修；观察主线动向。证据 `docs/l6/repair-328-dap-step-onto-breakpoint-and-bp-update-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 64）：2026-12-20 第 327 轮（项目 185/200；窗口 300–339 第 28/40；DAP 步进边角端到端 +2——`next` 同行多调用/间接调用 + `stepOut` 穿间接调用链；`dap` 79→81；旧代码均通过纯补覆盖）**：`crates/lanc/tests/dap.rs` +2：① `dap_next_over_same_line_calls_and_indirect_call`——`let a = inc(1i64) + dbl(2i64)`（同行两调用）→ `let b...` → `let f: fn(i64) -> i64 = inc` → `let c = f(10i64)`（fn 指针间接调用）→ `let d...`；bp 首行，连续 4 次 `next` l1→l2→l3→l4→l5 每步 `reason=step`、`stackTrace` 1 帧 main（不进入 callee）；`continue` → exitCode=(6+11)&255=17；② `dap_step_out_through_indirect_call_chain`——main→apply→`f(x)` 间接调用，bp 在 inc 首行（3 帧 inc←apply←main）→ `stepOut` 回 apply `let r = f(x)`（2 帧）→ `stepOut` 回 main `let a = apply(inc, 41i64)`（1 帧）→ `continue` → exitCode=42；验证 PE 展开对间接调用帧成立。**两条在旧代码上均通过**（1.56s / 0.68s）→ **纯补覆盖、不改产品代码、不声称 FAILED**；全量 `dap` **81/81**（10.29s）、`bin` 63/63、fmt/clippy 0；无残留进程/目录。**落盘 `c366899`**（`tests/dap.rs` +253；base `9d89d99`；仅 own 1 文件）。**计数**：当前 1497；317–320 各 dap +1 + 321/322 各 test_cmd +1 + 325 checks/cli 各 +1 + 326 dap +1 + 327 dap +2 → **下一门预期 1508**（主线新轮另计）；`dap` **81**、`cli` 22、`test_cmd` 24、`checks` 364/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**CI/发布（01:58）**：**dev-latest 一致**（17:56:39Z：5/5+3/3 全 OK；= **324 `b2571cd` release success**；deb 172,603,332 @17:51:50Z；linux sums 17:51:53；windows full 153,196,695 @17:56:35Z）；325 release cancelled；326 `3c63efe` release in_progress；`675df38`/`92d1542`/`faf98f7`/`3c63efe`/`66a4126`/`9d89d99` CI 排队；327 `c366899` CI 触发 → 下轮核 326 release 最终；§18.8 §0.4 追加 01:58 最终核对。**边界**：`stepOut` 返回地址已有用户断点守护仍未加（未复现危害）；其余 DAP/`lanc test`/§18.8 边界不变。**下一步（328）**：核 326 release 最终 dev-latest 与 327 CI；待修回填 328；继续待修；观察主线动向。证据 `docs/l6/repair-327-dap-next-same-line-indirect-and-stepout-chain-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 63）：2026-12-20 第 326 轮（项目 184/200；窗口 300–339 第 27/40；DAP 行为 bug：`next` 越过调用途中命中 callee 断点后 `continue` 在返回地址假停；`dap` 78→79）**：**问题**：`next` 越过调用设返回地址 `temp_break`；途中命中 callee 内用户断点时，旧 `on_breakpoint` 用户断点分支只恢复断点原字节/RIP，**未清 `temp_break`/`StepState`/TF** → 之后 `continue` 回到返回地址撞残留 0xCC → 假停 `reason=step`（continue 后多一次 stopped、不跑到退出；DAP 客户端卡在假停）。**修复**（`crates/lanc/src/dap.rs::on_breakpoint` 用户断点分支，+10 行）：恢复 `temp_break` 原字节（`temp.addr != addr` 时）、`self.step=None`、`set_tf(tid,false)`，再报 `reason=breakpoint`。**回归**（`tests/dap.rs` +1：`dap_next_over_call_hitting_callee_breakpoint_then_continue_runs_to_exit`）：bp 调用行 + callee 首行（只执行一次）；launch→调用行断点→`next` 途中命中 callee 断点（`reason=breakpoint`）→`continue` 直接跑完 `exitCode=1000&255=232`、不得假停。**验证**（快照 `C:\tmp\man-origin-326` = `675df38`+2 文件）：**旧代码实测 FAILED**（`continue` 后等 `exited` 20s 超时=卡假停；21.91s）→ 修复后 **PASS（1.02s）**；全量 `dap` **79/79**（11.69s）、`cli` 22/22、`bin` 63/63、fmt/clippy 0；无残留进程/目录。过程：初版「stepOut 落到 after_line 用户断点」不成立（返回地址映射调用行 13，`reason=step` 属正常）→ 改「next 途中命中 callee 断点」真 bug；callee bp 不能放循环内（continue 再命中属正常）；`exitCode` 期望修正为 232。**落盘 `3c63efe`**（`dap.rs` +10、`tests/dap.rs` +109；base `675df38`；仅 own 2 文件）。**计数**：当前 1497；317–320 各 dap +1 + 321/322 各 test_cmd +1 + 325 checks/cli 各 +1 + 326 dap +1 → **下一门预期 1506**（主线新轮另计）；`dap` **79**、`cli` 22、`test_cmd` 24、`checks` 364/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**CI/发布（01:55）**：324 `b2571cd` CI `50518895378` success、release in_progress → dev-latest **中间态**（17:51:53Z：linux 17:51:53 已更新 3/3 OK；windows/`SHA256SUMS` 仍 17:44:32/36 = 322）；325 `faf98f7` CI in_progress/release pending；`5e773b8`/`fe69fea`/`675df38`/`92d1542` CI 排队；326 `3c63efe` CI 触发 → 下轮核 324 release 最终；§18.8 §0.4 追加 01:55 复核。**边界**：`stepOut` 未加 `!breakpoints.contains_key(&ret)` 守护（未复现危害）；其余 DAP/`lanc test`/§18.8 边界不变。**下一步（327）**：核 324 release 最终 dev-latest 与 325/326 CI；待修回填 327；继续待修；观察主线动向。证据 `docs/l6/repair-326-dap-next-callee-bp-continue-fake-stop-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 62）：2026-12-20 第 325 轮（项目 183/200；窗口 300–339 第 26/40；静态测试目录 `lanc-checks`/`lanc-tests` 陈旧清理——实测 18.37MB→0.66MB；`checks` 363→364、`cli` 21→22）**：`crates/lanc/tests/checks.rs`：新增 `sweep_tree`/`sweep_stale`——`dir()` 首次使用时（`OnceLock`）递归清 **mtime >15min** 的旧文件并删空子目录（本 run/并发 run 新鲜文件保留；checks 全量 ~160s、门内 ~2.7min → 15min 阈值安全；已核对 `mansproj`/`libspan`/`libdbg` 均由测试自建）；`crates/lanc/tests/cli.rs`：`sweep_stale_tests_dir` + `temp_source` 首次清扫 `lanc-tests`；各 +1 测试：`stale_static_check_dir_entries_are_swept`（旧文件+新鲜文件+混/纯旧子目录 → 旧清/新留/含新子目录留/纯旧空目录删/幂等）、`stale_static_test_dir_entries_are_swept`（`lanc-tests` 同语义，`set_modified` 造 30min 旧文件）。**实测清理**：`lanc-checks` **874 文件 / 18.37MB / older15min=21 → 853 文件 / 0.66MB / older15min=0**（21 个陈旧大产物清 ≈17.7MB，最早 12-13 16:11）；`lanc-tests` 22 文件/0.13MB 无陈旧。**验证**（快照 `C:\tmp\man-origin-325` = `5c55236`+2 文件）：清扫后全量 `checks` **364 passed / 1 ignored（159.36s）**、`cli` **22/22**（1.86s）、`bin` 63/63、fmt/clippy 0；清扫后目录稳定 853 文件/0.66MB。**落盘 `faf98f7`**（`tests/checks.rs` +75、`tests/cli.rs` +39；base `5c55236`；仅 own 2 文件）。**计数**：当前 1497；317–320 各 dap +1 + 321/322 各 test_cmd +1 + 325 checks/cli 各 +1（323/324 不增）→ **下一门预期 1505**（主线新轮另计）；`dap` 78、`cli` **22**、`test_cmd` 24、`checks` **364**/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**CI/发布（01:47）**：**dev-latest 一致**（17:44:36Z：5/5+3/3 全 OK；= **322 `a31b77d` release success**；linux/deb 17:39:46；windows/SHA256SUMS 17:44:36）；323 `0b73a78` CI success/release cancelled；324 `b2571cd` release in_progress；325 `faf98f7` CI 触发；`5e773b8`/`fe69fea`/`b2571cd`/`5c55236` CI 排队 → 下轮核 324/325 CI 与 release 后 dev-latest；§18.8 §0.4 追加 01:47 最终核对。**边界**：15min 阈值对当前套件安全；`lanc-checks` 常态 ~0.7MB、大 ELF 保留至下轮清扫；DAP/`lanc test`/§18.8 不变。**下一步（326）**：核 324/325 CI/release dev-latest；待修回填 326；继续待修；观察主线动向。证据 `docs/l6/repair-325-static-test-dirs-stale-sweep-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 61）：2026-12-20 第 324 轮（项目 182/200；窗口 300–339 第 25/40；其余子命令帮助准确性 + `build`/`run` 未知参数提示补全）**：`crates/lanc/src/cli.rs::subcommand_help`：`new`（名字规则：字母/数字/`_`/`-`）、`build`（`-O0..-O3|-Os`、`--overflow-checks=on|off`、**包构建默认 `-O2`**）、`run`（默认 `-O2`）、`target`（`list` / `add <triple>` / `add --file <目录|.tar>` / `remove <triple>`）、`edit`（`--script <命令文件> | --keys <按键文件>`，对齐运行时用法）、`audit`（账本列 unsafe 块/Cap 构造/用户地址/用户拷贝；缺 `#[unsafe(reason = "...")]` 即 `E-UNSAFE-REASON`）、`env`（`--json` 可省、始终输出 JSON）；`crates/lanc/src/build.rs::parse_build_args` 未知参数提示由 `[-O2] [--freestanding]` 补全为 `[-O0..-O3|-Os] [--freestanding] [--overflow-checks=on|off]`。`crates/lanc/tests/cli.rs` 帮助测试扩展（build 3 / run 1 / target 3 / edit 2 / audit 3 / new / env needles；`build --nope`、`run --nope` → exit 2 + 不认识的参数 + `--overflow-checks=on|off` + 用法）。**验证**（快照 `C:\tmp\man-origin-324` = `5e773b8`+3 文件）：**旧帮助实测 FAILED**（缺「默认 -O2」，1.23s）→ 修复后通过（1.70s）；`cli` **21/21**（1.71s）、**`checks` 363 passed / 1 ignored（159.11s 全量复核）**、`bin` 63/63、fmt/clippy 0。**落盘 `b2571cd`**（`cli.rs` +7/−7、`build.rs` +2/−2、`tests/cli.rs` +79；base `5e773b8`；仅 own 3 文件）。**计数**：当前 1497；317–320 各 dap +1 + 321/322 各 test_cmd +1；323/324 不增 → **下一门预期 1503**（主线新轮另计）；`dap` 78、`cli` 21、`test_cmd` 24、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**CI/发布（01:42）**：322 `a31b77d` CI `50517752228` **success**、release `50517752231` in_progress → dev-latest **中间态**（17:39:46Z：linux 17:39:46 已更新 3/3 OK；windows/`SHA256SUMS` 仍 17:34:12 = 318）；323 `0b73a78` CI/release pending；324 `b2571cd` CI 触发；`ddac1fa`/`d1abdf9`/`a31b77d` CI success；`5e773b8`/`fe69fea`/`0b73a78`/`80aeb1b`/`43a1ae0` CI 排队 → 下轮核 322 release 最终；§18.8 §0.4 追加 01:42 复核。**边界**：`-O*` 任意值实收（非法值后续报错）、`--overflow-checks on|off` 独立形式实收；DAP/`lanc test`/静态目录/§18.8 边界不变。**下一步（325）**：核 322 release 最终 dev-latest；待修回填 325；继续待修；观察主线动向。证据 `docs/l6/repair-324-subcommand-help-accuracy-and-build-hints-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 60）：2026-12-20 第 323 轮（项目 181/200；窗口 300–339 第 24/40；`lsp`/`dap` 子命令帮助补全真实能力 + 主帮助指向 `--help`）**：`crates/lanc/src/cli.rs`：`subcommand_help("lsp")` 列已实现方法（`initialize`/`initialized`/`shutdown`/`exit`；`textDocument/didOpen`、`textDocument/didChange`、`textDocument/hover`、`textDocument/inlayHint`；服务端推送 `textDocument/publishDiagnostics`）；`subcommand_help("dap")` 列 16 个已实现请求（`initialize`/`launch`/`configurationDone`/`setBreakpoints`/`threads`/`stackTrace`/`scopes`/`variables`/`evaluate`/`next`/`stepIn`/`stepOut`/`continue`/`pause`/`terminate`/`disconnect`）+ 语义（断点按源码行；`stepIn` 进调用，`next`/`stepOut` 越过调用返回地址临时断点；运行中 `pause` 清理未决步进；`scopes`/`variables`/`evaluate` 需 `-g`；`terminate` 结束目标；`disconnect(terminateDebuggee=false)` 保活脱离含 pause/断点/单步停住时解冻放行）；主帮助 lsp/dap 行补「详见 `--help`」。`crates/lanc/tests/cli.rs` 扩展 `subcommand_help_flags_print_usage_without_side_effects`（lsp 5 needles、dap 6 needles、主帮助 `lanc lsp --help`/`lanc dap --help`）；首版 lsp 帮助方法名不完整曾 FAILED → 改完整方法名后通过。**验证**（快照 `C:\tmp\man-origin-323` = `80aeb1b`+2 文件）：**旧帮助实测 FAILED**（缺 `textDocument/hover`，1.45s）→ 修复后通过（1.06s）；`cli` **21/21**（2.01s）、`checks help` 2/2、`bin` 63/63、fmt/clippy 0。**落盘 `0b73a78`**（`cli.rs` +4/−4、`tests/cli.rs` +42；base `80aeb1b`；仅 own 2 文件）。**计数**：当前 1497；317–320 各 dap +1 + 321/322 各 test_cmd +1；323 不增 → **下一门预期 1503**（主线新轮另计）；`dap` 78、`cli` 21、`test_cmd` 24、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**CI/发布（01:37）**：**dev-latest 一致**（17:34:12Z：5/5+3/3 全 OK；= **318 `68a793a` release success**；deb 172,601,874 @17:29:19Z；windows full 153,195,761 @17:34:04Z）；319/320/321 release cancelled；322 `a31b77d` release in_progress；323 `0b73a78` CI 触发；`e2240f7` CI success；`80aeb1b`/`43a1ae0`/`a31b77d`/`ddac1fa`/`d1abdf9`/`1c96cf2`/`2a7883ec` CI 排队 → 下轮核 322/323 CI 与 release 后 dev-latest；§18.8 §0.4 追加 01:37 最终核对。**边界**：dap 帮助如实列 Windows x64/已实现请求；LSP/其余 DAP/`lanc test`/静态目录/§18.8 边界不变。**下一步（324）**：核 322/323 CI/release dev-latest；待修回填 324；继续待修；观察主线动向。证据 `docs/l6/repair-323-lsp-dap-help-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 59）：2026-12-20 第 322 轮（项目 180/200；窗口 300–339 第 23/40；`lanc test` 数值/取值选项校验回归补覆盖；`test_cmd` 23→24；清理陈旧测试目录 4 个）**：`crates/lanc/tests/test_cmd.rs` +1：`lanc_test_rejects_invalid_numeric_options_and_missing_values`——**缺值**（`--jobs`/`--timeout`/`--retry`/`--filter` 作末参数、`--list --jobs` →「需要一个正整数/需要秒数/需要一个子串」）；**取值非法**（`--jobs 0/65/abc/=0/=` → 1..=64；`--timeout abc/3601/=abc/=` → 0..=3600；`--retry 0/21/abc/=0/=` → 1..=20；`--shuffle=abc/=/ -1` → u64 种子；`-x`/`--nope` → 暂不支持）全部 exit 2 + stderr 点名 + stdout 空；用**含编译错误**的 `bad.man` 证明校验在读文件/编译前；**边界正例** `--jobs 64 --timeout 3600 --retry 20 --shuffle=0` 与 `--jobs=1 --timeout=0 --retry=1 --shuffle`（随机）→ `--list` 列出两测试 exit 0。**行为 321 已实测正确，本轮纯补覆盖、不改产品代码**（旧代码同样通过，不声称 FAILED）。**验证**（快照 `C:\tmp\man-origin-322` = `ddac1fa`+1 文件）：新测试 **PASS（1.11s）**、`test_cmd` **24/24（9.25s）**、`cli` 21/21、`bin` 63/63、fmt/clippy 0；清理陈旧 `man-lanc-test-*` 4 个（`auto-ph-17884`/`jobs-7604`/`opt-filter-19212`/`timeout-38552`），`man-lanc-test-*` 现 0。**落盘 `a31b77d`**（`tests/test_cmd.rs` +157；base `ddac1fa`；仅 own 1 文件）。**计数**：当前 1497；317–320 各 dap +1 + 321/322 各 test_cmd +1 → **下一门预期 1503**（主线新轮另计）；`dap` 78、`cli` 21、`test_cmd` **24**、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**CI/发布（01:34）**：318 `68a793a` CI success/release in_progress；**319、320 release cancelled**（并发）；windows runner 仍消化 318–322 CI backlog；321 `1c96cf2` release pending；322 `a31b77d` CI 触发；**dev-latest 01:34 中间态**（updated 17:29:22Z：linux/`SHA256SUMS-linux` 17:29 已更新 3/3 OK；windows/`SHA256SUMS` 仍 17:22 = 317）→ 下轮核最终；§18.8 §0.4 追加 01:34 复核。**边界**：`lanc test` 选项校验覆盖数值/缺值/未知/组合（321+322）；其余边界不变。**下一步（323）**：核 318 release 最终 dev-latest 与 320–322 CI；待修回填 323；继续待修；观察主线动向。证据 `docs/l6/repair-322-test-numeric-option-validation-regression-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 58）：2026-12-20 第 321 轮（项目 179/200；窗口 300–339 第 22/40；`lanc test` 选项组合校验——`--filter` 空子串 / `--exact` 未配 `--filter` 不再静默；`test_cmd` 22→23）**：**问题**：`--filter ""`/`--filter=` 空子串 `contains("")` 静默匹配**全部**测试；`--exact` 单独使用被静默忽略（照跑全部）；其他数值校验（`--jobs 0/65/abc`、`--retry 0/21`、`--timeout abc/3601`、`--shuffle=abc`）实测已正确 exit 2。**修复**（`crates/lanc/src/test_runner.rs`）：args 解析后、读文件/编译前校验——空 `--filter` → `错误：`--filter` 不能为空子串（配 `--exact` 时须给完整测试名）`；`--exact` 无 `--filter` → `错误：`--exact` 需配合 `--filter <子串>` 使用（测试名必须完全相等）`；帮助同步（`--filter`「不能为空」、`--exact`「单独使用报错」）。**回归**（`tests/test_cmd.rs` +1：`lanc_test_rejects_empty_filter_and_exact_without_filter`）：用**含编译错误**的 `bad.man` 证明校验在编译前；`--filter ""`/`--filter=`/`--list --filter=` → exit 2 + stderr 含 `` `--filter` 不能为空 `` + stdout 空；`--exact`/`--exact --list` → exit 2 + `` `--exact` 需配合 `--filter` ``；正例 `--filter adds --exact`/`--filter=adds --exact` → 只跑 adds 不跑 other；帮助测试 +2 needles（`不能为空`/`单独使用报错`）。**验证**（快照 `C:\tmp\man-origin-321` = `e2240f7`+2 文件）：**旧代码实测 FAILED**（空 filter 照编译 `bad.man`：`test bad ... FAILED (编译失败)`，1.02s）→ 修复后 1/1（1.26s）；`test_cmd` **23/23**（10.78s）、`cli` 21/21、`bin` 63/63、fmt/clippy 0。**落盘 `1c96cf2`**（`test_runner.rs` +17/−2、`tests/test_cmd.rs` +106；base `e2240f7`；仅 own 2 文件）。**计数**：当前 1497；317–320 各 dap +1 + 321 test_cmd +1 → **下一门预期 1502**（主线新轮另计）；`dap` 78、`cli` 21、`test_cmd` **23**、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**CI/发布（01:29）**：318 `68a793a` CI `50516449094` **success**、release in_progress；319 `b99d067` release **cancelled**（并发）；`9e87a87`/`3d8a26a`/`b99d067`/`b1cc7d7`/`fbd9fba`/`5341c94`/`2a7883e`/`e2240f7` CI 仍在 windows runner 排队；320 release pending；321 `1c96cf2` CI 触发；dev-latest 仍 `17:22:35Z` 一致 5/5+3/3（= 317 release）→ 下轮核 318 release 最终；`acceptance-18.8` §0.4 追加 01:29 复核。**边界**：数值校验缺独立测试；`lanc test` 宏/参数化/fixture 非目标；DAP/静态目录/§18.8 边界不变。**下一步（322）**：核 318/320/321 CI 与 release 后 dev-latest；待修回填 322；继续待修；观察主线动向。证据 `docs/l6/repair-321-test-option-filter-exact-validation-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 57）：2026-12-20 第 320 轮（项目 178/200；窗口 300–339 第 21/40；callee 内断点（2 帧）停住后 `disconnect(false)` 恢复运行端到端；`dap` 77→78）**：`crates/lanc/tests/dap.rs` +1：`dap_disconnect_keep_debuggee_from_breakpoint_in_callee_runs_free`——bp 在 slow 循环行（callee 内）→`reason=breakpoint`、`stackTrace` **2 帧** `l.slow`←`main`→`disconnect {"terminateDebuggee":false}`→DAP ≤3s 退出→立即存活→2.4s 后仍存活→**CPU 1s 增量 >0.2s**（从断点恢复、越过 slow 返回点进入 `k(8e9)` 循环；残 0xCC/未放行 hold_event → 崩溃或 CPU 冻结）→`taskkill /PID`→目录可删；覆盖 303 仅 main 调用行断点（1 帧）之外的「callee 断点 + `hold_event` 放行 + 断点原字节恢复」组合。**验证**（快照 `C:\tmp\man-origin-320` = `fbd9fba`+1 文件）：干净新测试 **PASS（7.35s）**、全量 `dap` **78/78（10.50s）**、fmt/clippy 0；**回归实验**：临时让 `on_breakpoint` 不恢复断点原字节（残 0xCC）→新测试 **FAILED**（`目标应从断点恢复并越过 slow 返回点继续运行（2.4s 后仍存活…）`，5.26s）；已恢复（产品代码未改）；清理实验遗留与陈旧 `lanc-cli-help-12872`。**落盘 `5341c94`**（`tests/dap.rs` +196；base `fbd9fba`；仅 own 1 文件）。**计数**：当前 1497（R40 稳定树门）；317–320 各 dap +1 → **下一门预期 1501**（主线新轮另计）；`dap` **78**、`cli` 21、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；`e96c0b6` 回填；无新主线轮/无锁。**CI/发布（01:25）**：dev-latest 仍 17:22:35Z 一致（5/5+3/3；= 317 release）；windows runner 仍消化 backlog：318 `68a793a` CI/release in_progress；`9e87a87`/`3d8a26a`/`b99d067`/`b1cc7d7`/`fbd9fba` CI in_progress；320 `5341c94` CI 触发 → 下轮核 318–320 CI 与 release 后 dev-latest。**边界**：`stepIn` 长调用期间 pause 竞态仍未单测；其余 DAP/`lanc test`/§18.8 边界不变。**下一步（321）**：核 318–320 CI/release dev-latest；待修回填 321；继续待修；观察主线动向。证据 `docs/l6/repair-320-dap-detach-from-callee-breakpoint-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 56）：2026-12-20 第 319 轮（项目 177/200；窗口 300–339 第 20/40；`stepOut` 越过长调用期间 `pause` 后 `disconnect(false)` 保活+解冻+无残断点端到端；主帮助 `lanc test` 行同步；`dap` 76→77）**：① `crates/lanc/tests/dap.rs` +1：`dap_disconnect_keep_debuggee_after_pause_during_step_out_runs_free`——bp 在 `slow(800M)` 调用行→`stepIn` 进 slow（2 帧 `l.slow`←`main`）→`stepOut`（返回地址 temp_break、TF 关）→150ms 后 `pause`（298 清理）→`reason=pause` 在 slow 循环→`disconnect {"terminateDebuggee":false}`→DAP 3s 内退出→立即存活→2.4s 后仍存活→CPU 1s 增量 >0.2s（解冻并越过 slow 返回点进入 `k(8e9)` 循环）→`taskkill /PID`→目录可删；**回归实验**：临时让 pause 的 temp_break 不恢复原字节（残 0xCC）→新测试 **FAILED**（`目标应在解冻后越过 slow 返回点继续运行（2.4s 后仍存活…）`，5.51s）；已恢复。② `crates/lanc/src/cli.rs` 主帮助 `lanc test` 行同步 296/297/315：「跑 `#[test]` 函数（返回 **i64 或 ()**；0/()=通过）；断言 `assert`/`assert_eq`/`assert_ne`（标量、`&str`/`String` 值、标量元素数组/切片/`Vec`；**失败 exit 9**；详见 `lanc test --help`）…」；`crates/lanc/tests/cli.rs` 主帮助断言增 `返回 i64 或 ()`/`exit 9`/`lanc test --help`（**旧帮助实测 FAILED**、修复后通过）。**验证**（快照 `C:\tmp\man-origin-319` = `3d8a26a`+3 文件）：`cli` **21/21**（1.59s）、`dap` **77/77**（10.17s；新测试单跑 7.72s）、`bin` 63/63、fmt/clippy 0；清理实验遗留。**落盘 `b99d067`**（`cli.rs` +1/−1、`tests/cli.rs` +5、`tests/dap.rs` +226；base `3d8a26a`；仅 own 3 文件）。**计数**：当前 1497；317/318/319 各 dap +1 → **下一门预期 1500**（主线新轮另计）；`dap` **77**、`cli` 21、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**CI/发布（01:22 认证查询）**：**dev-latest 一致**（17:22:35Z：5/5+3/3 全 OK；= **317 `0261d34` release success**；deb 172,601,748 @17:17:03Z；windows/SHA256SUMS @17:22:32/35Z）；`e96c0b6`/`720dc01`/`d04c6ba`/`0261d34`/`65aa006`/`6af6f15`/`7715955` CI success；318 `68a793a` CI in_progress/release in_progress；`9e87a87`/`3d8a26a` CI in_progress；319 `b99d067` CI 触发；`acceptance-18.8` §0.4 追加 01:22 最终核对 → 下轮核 318/319 CI 与 release 后 dev-latest。**边界**：`stepIn` 长调用期间 pause 竞态仍未单测；其余 DAP/`lanc test`/§18.8 边界不变。**下一步（320）**：核 318/319 CI/release dev-latest；待修回填 320；继续待修；观察主线动向。证据 `docs/l6/repair-319-dap-stepout-pause-detach-and-main-help-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 55）：2026-12-20 第 318 轮（项目 176/200；窗口 300–339 第 19/40；`next` 越过调用期间 `pause` 后再 `disconnect(terminateDebuggee=false)` 保活+解冻+无残断点端到端；`dap` 75→76）**：`crates/lanc/tests/dap.rs` +1：`dap_disconnect_keep_debuggee_after_pause_during_next_runs_free`——bp 在 `slow(800_000_000)` 调用行→`next` 越过（返回地址 temp_break、TF 关）→150ms 后 `pause`（**298 清理**：恢复 temp_break 原字节、清 step/TF）→`reason=pause` 在 slow 循环→`disconnect {"terminateDebuggee":false}`→DAP 3s 内退出→**立即**存活→等 2.4s（slow 跑完返回 main）→采样目标 **CPU 时间**→再等 1s 采样：**CPU 必须增长 >0.2s**（证明解冻并进入 `k(8e9)` 第二循环；残 0xCC 崩溃/WER 或挂起→CPU 冻结或进程消失）→`taskkill /PID`→目录可删；为什么加 CPU 采样：仅 tasklist 存活判定分不出「崩溃后仍在 WER」——首版 2.0s 存活判定在残 0xCC 实验里**误通过**（5.19s）。**验证**（快照 `C:\tmp\man-origin-318` = `e96c0b6`+1 文件）：干净新测试 **PASS（8.49s）**、全量 `dap` **76/76（9.01s）**、fmt/clippy 0；**回归实验（已恢复）**：① pause temp_break 不恢复原字节（残 0xCC）→新测试 **FAILED**（`目标应在解冻后越过 slow 返回点继续运行（2.4s 后仍存活…）`）；② 注释 `detach` 的 `release_paused()` → **FAILED**（`cpu1=0.19s cpu2=0.19s → 差 0.00s`）；清理实验遗留 `dk318`/`man-dap-keep-pause-next-*`。**落盘 `68a793a`**（`tests/dap.rs` +213；base `e96c0b6`；仅 own 1 文件）。**计数**：当前 1497（R40 稳定树门）；317+318 dap +2 → **下一门预期 1499**（主线新轮另计）；`dap` **76**、`cli` 21、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 收口；**R40 CI `50513824217` success**；`e96c0b6`（R40 收口回填：R40 CI success、315 failure 由 316 根因修复、316/317 支线记录）；无新主线轮/无锁。**CI/发布（01:19）**：`6ac80d4`/`6af6f15`/`65aa006`/`0261d34`/`d04c6ba`/`720dc01`/`e96c0b6` CI success；**316 `7715955` CI success + release success**；317 `0261d34` CI success/release in_progress；318 `68a793a` CI in_progress/release pending；dev-latest 01:19 中间态（316 release success 后 317 release 进行中：linux 17:17 已更新；windows/SHA256SUMS 17:10）→ 下轮核最终；§18.8 §0.4 已追加 01:19 复核。**边界**：`disconnect(false)` 在 stepOut/stepIn 暂停路径未单测；其余 DAP/`lanc test`/§18.8 边界不变。**下一步（319）**：核 317/318 release 最终 dev-latest；待修回填 319；继续待修；观察主线动向。证据 `docs/l6/repair-318-dap-pause-during-next-detach-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 54）：2026-12-20 第 317 轮（项目 175/200；窗口 300–339 第 18/40；`pause` 停住后 `disconnect(terminateDebuggee=false)` 保活+解冻端到端；`dap` 74→75）**：`crates/lanc/tests/dap.rs` +1：`dap_disconnect_keep_debuggee_after_pause_runs_free`——`spin(1_500_000_000)` 长循环（保活窗口足够长，避免 313 式 CI 先跑完）→ 无断点 launch→`process`→sleep 250ms→`pause`（`reason=pause`）→`disconnect {"terminateDebuggee":false}`→DAP 3s 内退出→**立即**断言 `dk317.exe` 仍存活→**等目标自行跑完退出（≤20s）**（覆盖 303 未走的 `Debugger::detach` `release_paused()`/`ContinueDebugEvent` 解冻路径；若留暂停态则永不退出→失败）→目录可删；`proc_pid` 用 `tasklist /FO CSV /NH` 解析唯一 `dk317.exe` PID。**验证**（快照 `C:\tmp\man-origin-317` = `65aa006`+1 文件）：新测试 **PASS（4.37s）**、全量 `dap` **75/75（8.69s）**、fmt/clippy 0；**回归验证**：临时注释 `detach` 的 `self.release_paused();` → 新测试 **FAILED**（`pause 后保活的目标应被解冻并自行跑完退出（不应留在暂停态/永久残留）`；已恢复，产品代码未改）；清理失败实验遗留 `man-dap-keep-pause-35616`；**死 PID 清理** 17 目录/1.44MB（`lanc-*` 16、`lanc-cli-help` 1；`man-dap`/`man_lsp`/`lanc-doctor*`/`boot` 0）。**落盘 `0261d34`**（`tests/dap.rs` +144；base `65aa006`；仅 own 1 文件）。**计数**：**当前 1497**（R40 稳定树门；= R38 1496 + 314 cli 1；315/316 不增）；317 dap +1 → **下一门预期 1498**（主线新轮另计）；`dap` **75**、`cli` 21、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**主线**：R1–R40 全部收口（`50a938f`；Gate-L 未过、无发布）；当前无新主线轮/无锁。**CI/发布（01:02）**：dev-latest 16:51:36Z 一致 5/5+3/3（= 315 `8e20dff` release success）；R40/316 CI 在 windows runner 排队（`50a938f`、`6ac80d4`、`7715955`（CI+release）、`6af6f15`、`65aa006`、`0261d34`）→ 下轮核 316 CI 与 R40/316 release 最终 dev-latest。**边界**：`disconnect(false)` 在 next/stepOut/stepIn 暂停清理路径（298）未单测；其余 DAP/`lanc test`/§18.8 边界不变。**下一步（318）**：核 316 CI（windows）/R40+316 release 最终 dev-latest（更新则 §0.4 追加）；待修回填 318；继续待修；观察主线动向。证据 `docs/l6/repair-317-dap-disconnect-after-pause-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 53）：2026-12-20 第 316 轮（项目 174/200；窗口 300–339 第 17/40；doctor/LSP 临时目录三测试改隔离 temp 根——修 `8e20dff` CI windows flaky；dev-latest 最终核对）**：**定位**（token 取 CI 日志；run `50512192186` windows job `155858729843`）：`test doctor_handshake_cleans_lsp_temp_dir ... panicked at tests/cli.rs:581`（`doctor` 前后 `man_lsp-*` 快照）；同测试树 `b746ff0` CI success → **flaky**；根因：同一 cli 测试二进制内并行 `lsp_sweeps_dead_man_lsp_dirs_on_start` **故意造死 PID 的 `man_lsp-<pid>` 目录**，doctor 测试对全局 `%TEMP%\man_lsp-*` 快照 → 把并行测试的假死目录当泄漏；本地后台 churn 造死 PID 目录**稳定复现旧失败**（`man_lsp-700020..`）。**修复**（`crates/lanc/tests/cli.rs`，仅测试）：新增 `IsoTemp`（子进程 `TMP/TEMP/TMPDIR`→测试专用目录 + Drop 清理）；`doctor_handshake_cleans_lsp_temp_dir` 改为只查隔离根内无 `man_lsp-*`/`lanc-doctor-smoke*`（去掉全局快照/`tasklist` PID 判定）；`lsp_cleans_temp_dir_on_stdin_eof` 与 `lsp_sweeps_dead_man_lsp_dirs_on_start` 同根造目录/起 lsp；不再读写全局 `%TEMP%`。**验证**（快照 `C:\tmp\man-origin-316` = `6ac80d4`+重写）：churn 并发下新 doctor 测试 **PASS**（旧版 FAILED）；**pre-310 `cli.rs`（D10 kill）新测试 FAILED**（残留 `man_lsp-21324`）仍抓回归；`cli` **5 连跑 21/21**（1.69/0.85/0.74/0.71/0.75s）、`checks lsp` 3/3、`bin` 63/63、fmt/clippy 0；测试数不变（`cli` 21）。**落盘 `7715955`**（`tests/cli.rs` +62/−54；base `6ac80d4`）。**dev-latest 最终核对（00:57）**：**一致**（16:51:36Z：`SHA256SUMS` 5/5、`SHA256SUMS-linux` 3/3 全 OK；= 315 `8e20dff` release success；deb 172,601,854 @16:46:39Z；windows full 153,196,367 @16:51:32Z）；`docs/l7/acceptance-18.8.md` §0.4 追加 00:57 最终核对。**R40 已收口**：`50a938f`（R1–R40 全部完成；稳定树门 1497/0/6 ignored/406.0s；Gate-L 未过、无发布）；R40 CI 仍 in_progress；当前无锁/无新主线轮。**计数**：**当前 1497**（= R38 1496 + 314 cli 1；315/316 不增）→ **下一门预期 1497**（主线新轮另计）；`dap` 74、`cli` 21、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**边界**：三测试不再读写全局 `%TEMP%`；`lanc-tests`/`lanc-checks` 未清；§18.8 开放项不变。**下一步（317）**：核 R40 收口 CI/release 最终 dev-latest；待修回填 317；继续待修；观察 R1–R40 后主线动向。证据 `docs/l6/repair-316-doctor-lsp-temp-tests-hermetic-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 52）：2026-12-20 第 315 轮（项目 173/200；窗口 300–339 第 16/40；`lanc test --help` 断言/规则/退出码说明补全）**：`crates/lanc/src/test_runner.rs` 的 `--help`「说明」由 1 行扩为 5 行：`#[test]` 返回 **i64 或 ()**（i64 0 / () = 通过；非 0 = 失败）；**禁止 `fn main`**（自动生成入口）；无 `#[panic_handler]` 自动注入退出型 handler；失败显示 stdout/stderr；**断言失败 exit 9**；`--retry` 覆盖编译失败/超时/非 0/断言失败；**`--list` 不编译**；断言 `assert`/`assert_eq`/`assert_ne`：标量、`&str`/`&String`/`String` 值（按内容、引号打印）；标量元素（整数/bool/char）`[T;N]` 值、`&[T]`/`&mut [T]`、`Vec<T>`（逐元素 `left.len()`/`left[i]`；`assert_ne` 相等 `left.len() = N, all elements equal`；`&[T;N]`/浮点/引用/聚合/String 元素不支持）；断言内建不扩展 `==`（OQ-22）。`crates/lanc/tests/test_cmd.rs` 扩展现有 `lanc_test_help_flag_prints_usage`（+8 needles：`返回 i64 或 ()`/`fn main`/`exit 9`/`String`/`all elements equal`/`&[T;N]`/`不扩展`/`` `--list` 不编译 ``；不增测试数）。**验证**（快照 `C:\tmp\man-origin-315` = `51685da`+2 文件）：**旧代码 FAILED**（缺「返回 i64 或 ()」）、修复后 1/1（0.86s）；`test_cmd` **22/22**（6.55s）、`cli` 21/21、`bin` 63/63、fmt/clippy 0。**落盘 `8e20dff`**（`test_runner.rs` +9/−1、`tests/test_cmd.rs` +12；base `51685da`；R40 WIP 未触碰）。**计数**：**当前 1497**（R39 门 `26ff805`+R39：1497/0/6 ignored/426.6s = R38 1496 + 314 cli 1）；315 不增数 → **下一门预期 1497**（R40 另计）；`dap` 74、`cli` 21、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**R39 收口**：`ec7a730`/`a95207f`/`353afe9`；**R40 进行中**（主线窗口最后一轮；WIP：`docs/l9.5/mainline-40-rounds-final-audit-2026-12-20.md`；锁 00:36:00；未触碰）。**CI/发布（00:38）**：`e7a2495` CI success/release in_progress；`26ff805` CI success；`a95207f` CI in_progress/release cancelled（并发）；`353afe9`/`51685da` CI in_progress；`8e20dff` CI queued/release pending；dev-latest 00:38 中间态（linux 16:34 已更新；windows/SHA256SUMS 16:27）→ 下轮核最终。**边界**：帮助只列 v1 断言范围（宏/参数化/fixture 非目标）；静态目录未清；§18.8 开放项不变。**下一步（316）**：核 R40 收口 release 最终 dev-latest/CI；待修回填 316；继续待修；R40 后主线窗口结束、不越界。证据 `docs/l6/repair-315-lanc-test-help-assertions-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 51）：2026-12-20 第 314 轮（项目 172/200；窗口 300–339 第 15/40；子命令 `--help`/`-h` 支持任意位置）**：`crates/lanc/src/main.rs`：帮助判定由 `args[1] == --help|-h` 改为 `args.iter().skip(1).any(|a| a == "--help" || a == "-h")`，仅对 `cli::subcommand_help` 表内子命令（new/build/run/pkg/target/fmt/doc/lsp/dap/edit/audit/doctor/env；`test` 仍走 test_runner）；`lanc pkg lock --help`、`lanc build --target aarch64-unknown-none --help`、`lanc new proj --help`（只打用法、不建 `proj/`）、`fmt --check --help`、`edit f.man --script s --help`、`doctor --json -h`、`env --json --help`、`dap --help` 等均打印该子命令用法、退出 0、不执行子命令/无副作用；`crates/lanc/tests/cli.rs` +1（`cli` 20→**21**）：`subcommand_help_is_recognized_anywhere_after_command`（12 组带参 `--help`/`-h`：exit 0、stdout 以「用法：lanc <cmd>」开头、pid 隔离 cwd 无新增；`test --help` 仍列选项；**旧代码 FAILED**：`lanc new ["proj","--help"] 应退出 0：错误：new 只接受一个项目名`；修复后 1/1 0.90s）。**验证**（快照 `C:\tmp\man-origin-314` = `c6588b8`+2 文件）：`cli` **21/21**（1.82s）、`checks help` 2/2、`bin` 63/63、fmt/clippy 0。**落盘 `e7a2495`**（`main.rs` +10/−4、`tests/cli.rs` +63；base `c6588b8`；R39 WIP 未触碰）。**计数**：**当前 1496**（R38 门 `6d53877`+R38：1496/0/6 ignored/467.8s = R37 1495 + hashmap 4th 1；313 不增数；**更正**：313 回填「1495/下一门 1495」已被 R38 门取代）；314 cli +1 → **下一门预期 1497**（R39 另计）；`dap` 74、`cli` 21、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**R38 收口**：`8a994c5`/`c77cff1`/`c6588b8`；**R39 进行中**（GAP-03/Box/GAP-25；WIP：ci.yml/conformance/scripts；锁 00:16:26；未触碰）。**CI/发布（00:16）**：**dev-latest 一致**（16:15:56Z；5/5+3/3 OK；= 313 `46812ea` release success）；R38 `c77cff1` release in_progress（将覆盖 → 下轮核最终）；`46812ea`/`6d53877`/`a16dcc9`/`da81cd0` CI success；R37 `74d8779` CI success/release cancelled；`c77cff1`/`c6588b8` CI in_progress；`e7a2495` CI 触发。**边界**：帮助仅在 `args[0]` 为已知子命令时拦截；`--emit-ir --help` 不变；`lanc-tests`/`lanc-checks` 未清；§18.8 开放项不变。**下一步（315）**：核 314 CI / R38 release 最终 dev-latest；继续待修；避开 R39 WIP。证据 `docs/l6/repair-314-cli-help-anywhere-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 50）：2026-12-20 第 313 轮（项目 171/200；窗口 300–339 第 14/40；`dap_disconnect_keep_debuggee_runs_free` 时序 flaky 加固——修 `9538a0b` CI windows 失败）**：**定位**（认证 token 取 CI 日志；run `50506494617`、windows job `155841120902`）：`9538a0b`（311 证据 docs-only）windows Tests 失败 = `test dap_disconnect_keep_debuggee_runs_free ... panicked at tests/dap.rs:11116`（`proc_alive("dk303.exe")`）；同测试树 `5f6819e` CI success → **flaky 非 Drop kill 回归**；根因：303 版 `spin(300_000_000)`≈3.5s 保活窗口 + 等目标自然跑完，CI 更快 + `tasklist` 冷启动 → 目标先跑完。**加固**（`crates/lanc/tests/dap.rs`，仅测试）：`spin(2_000_000_000)` 长循环 + DAP 退出后立即断言存活 + `sleep(500ms)` 后仍存活（自由运行）+ `tasklist /FI ... /FO CSV /NH` 解析唯一 `dk303.exe` PID + `taskkill /PID` 定向结束 + 断言进程消失/exe 目录可删；不再依赖自然结束时间。**验证**（快照 `C:\tmp\man-origin-313` = `a16dcc9`+测试重写）：新测试 3 连跑通过（2.74/1.70/1.84s；旧 5.69s）；全量 `dap` **74/74（9.15s；旧 17.00s）**；**pre-303 `dap.rs`（Drop kill）新测试 FAILED（1.80s）仍抓回归**；fmt/clippy 0；测试数不变。**落盘 `46812ea`**（`tests/dap.rs` +55/−19；base `a16dcc9`；R38 WIP 未触碰）。**计数**：**当前 1495**（R37 门 `9538a0b`+R37：1495/0/6 ignored/457.7s = R36 1493 + user_copy 1 + 311 cli 1；312 docs-only；308–310 回填的 1487/1490/1494 已被后续门取代）；313 不增测试 → **下一门预期 1495**（R38 另计）；`dap` 74、`cli` 20、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**R37 收口**：`d4612ba`/`74d8779`；**R38 进行中**（GAP-03/HashMap 第二刀/Box；WIP；锁 23:59:12；未触碰）。**CI/发布（00:20）**：`9538a0b` CI failure（=本测试 flaky；313 加固后待 CI 复核）；`5f6819e` CI success/release in_progress；`74d8779` release cancelled（并发）；`da81cd0` CI success；`9ce1587`/`a16dcc9` CI in_progress；`46812ea` CI queued/release pending；dev-latest 00:20 中间态（linux 15:59:19 已更新；windows/SHA256SUMS 15:51）→ 下轮核最终。**下一步（314）**：核 313 CI（windows `dap`）/dev-latest 最终；继续待修；避开 R38 WIP。证据 `docs/l6/repair-313-dap-disconnect-flaky-hardening-2026-12-20.md`。
>
> **最近更新（修复 AI · 待修专项 49）：2026-12-19 第 312 轮（项目 170/200；窗口 300–339 第 13/40；§18.8 安装验收五次复核回填）**：`docs/l7/acceptance-18.8.md`：状态头新增「2026-12-19 五次复核（修复 AI 312 轮）」+ 新增 **§0.4 五次复核**——R36 收口 `5af7b17`（官方门 1491；P-51 最终测试 **1493**）；**23:41 核对 dev-latest 一致**（`SHA256SUMS` 514 B/5 行 5/5、`SHA256SUMS-linux` 291 B/3 行 3/3；updated 15:37:31Z；= 310 `1b7ee4e` release），R36 收口 release 随后覆盖（23:51 中间态，以最终为准）；R35 release `3ca50ca` 并发取消（非失败；CI success；`1a562ca` 更正）；R34 `8b3e472` CI/release success；308–311 修复（doctor D11 pid 隔离/D10 优雅收尾/LSP 启动清扫死 PID 目录/子命令 `--help` 统一含 `new --help` 不再建目录与 doctor `D1–D16`）对重复运行稳定性的支撑；**口径：未重跑打包/安装器/QEMU 安装往返 → §1 PASS/PARTIAL/SKIP 结论不变**；开放项不变（干净 Windows VM、rpm 的 Fedora/RHEL 实机、Windows arm64、Android 可选、网络隔离、target 包 §18.4b、干净 Linux full 独立 VM）；`status/manifest.json` 为当前值源。**修正**：编辑时曾把四次复核行前缀替换致该行拼坏，已按 `git show HEAD` 原文恢复四次复核行并另起五次复核行。**验证**：`git show 9ce1587 --stat` 仅 `docs/l7/acceptance-18.8.md` +23/−0；仅 own 1 文件。**落盘 `9ce1587`**（base `9538a0b`；R37 WIP 未触碰）。**计数**：当前 1493；311 cli +1 → **下一门预期 1494**（R37 另计）；312 不增测试；`dap` 74、`cli` 20、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**R37 进行中**（锁 23:41:17 起；WIP；未触碰）。**CI/发布**：23:41 一致；23:51–00:00 R36 收口 release 中间态 → 下轮核最终。**下一步（313）**：核最终 dev-latest/CI 并（如需）在 §0.4 追加 R36 收口 release 最终态；继续待修；避开 R37 WIP。证据 `docs/l6/repair-312-acceptance-18.8-five-review-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 48）：2026-12-19 第 311 轮（项目 169/200；窗口 300–339 第 12/40；`lanc lsp` 启动清扫死进程 `man_lsp-<pid>` 目录）**：`crates/lanc/src/lsp.rs` 新增 `sweep_dead_man_lsp_dirs` + `pid_alive`（Windows `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)` 非空→存活、`GetLastError()==5` 保守存活；Linux `/proc/<pid>`；其它 Unix 保守不删；只删严格 `man_lsp-<数字>`、非自己、PID 不存在的目录；活进程不碰）+ `serve()` 建自己目录前调用（补 310 边界：被强杀/旧版 LSP 残留）；`crates/lanc/tests/cli.rs` +1（`cli` 19→**20**）：`lsp_sweeps_dead_man_lsp_dirs_on_start`（刚退出 `lanc --version` 的 PID 造死目录 + 测试进程自身 PID 造活目录 → 起 lsp 握手后关 stdin：死目录删、活目录留、lsp 自身 pid 目录回收；**旧代码 FAILED** 留 `man_lsp-26292`、修复后 1/1（1.44s））。**验证**（快照 `C:\tmp\man-origin-311` = `6d4d4ce`+2 文件）：`cli` **20/20**（2.95s）、`checks lsp` 3/3、`bin` 63/63、fmt/clippy 0；清旧测试遗留 `man_lsp-26292`/`man_lsp-9568`；`man_lsp-*` 目录 0。**落盘 `5f6819e`**（2 文件 +131/−0；base `6d4d4ce`；R37 WIP 未触碰）。**计数**：当前 1493；311 cli +1 → **下一门预期 1494**（R37 另计）；`dap` 74、`cli` 20、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**R37 进行中**（锁 23:41:17 起；WIP；未触碰）。**CI/发布（23:41）**：dev-latest 一致（15:37:31；5/5+3/3；`1b7ee4e` 310 release）；`5af7b17` release in_progress；`5f6819e` CI in_progress；`9538a0b` CI 触发。证据 `docs/l6/repair-311-lsp-startup-dead-dir-sweep-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 47）：2026-12-19 第 310 轮（项目 168/200；窗口 300–339 第 11/40；`lanc doctor` D10 优雅收尾——修 `man_lsp-<pid>` 泄漏 + DAP TempDir 重试 + 死 PID 清理）**：`crates/lanc/src/cli.rs::check_lsp`：读完 initialize 回包后不再 `child.kill()`，改为关 stdin（LSP 读到 EOF → 退出并回收 `man_lsp-<pid>`）+ `try_wait` 最多 2s 再兜底 kill（304 起 LSP 按 pid 临时目录，被强杀不回收 → **每次 doctor 漏 1 个**；实测 **194 个** `man_lsp-<pid>`，多来自 doctor 并发探针/旧代码测试/门/自检）；`crates/lanc/tests/cli.rs` +2（`cli` 17→**19**）：`doctor_handshake_cleans_lsp_temp_dir`（doctor 前后 `man_lsp-*` 差值：新增且 PID 已死即泄漏；存活 PID 容忍并发 LSP 测试；**旧代码 FAILED** 留下 `man_lsp-4260`）、`lsp_cleans_temp_dir_on_stdin_eof`（spawn lsp→initialize→关 stdin→exit 0、回 serverInfo、pid 目录已删）；`crates/lanc/tests/dap.rs` `TempDir::drop` 重试 40×50ms（单次 remove 遇 exe 短暂占用静默失败 → 残留 `man-dap-*` 12 个；与 299 Adapter 同策略）。**验证**（快照 `C:\tmp\man-origin-310` = `6b44e0d`+3 文件）：6 并行 doctor **6/6 `0 errors` 且 0 新 `man_lsp-*`**（before=7 after=7）；`cli` **19/19**（1.86s）、`checks lsp` 3/3、`dap` **74/74**（17.00s；前后 `man-dap`=0）、`bin` 63/63、fmt/clippy 0；死 PID 清理 **559 目录/46.6MB**（`lanc-*` 232 + `lanc-boot-image-*` 120 + `lanc-dap-*` 2 + `man-dap-*` 12 + `man_lsp-*` 193；另清 PID 复用 `man_lsp-11700`）。**落盘 `99a1117`**（3 文件 +123/−1；base `6b44e0d`；R36 WIP 未触碰）。**计数**：当前 **1487**（R35 门 `aadb6d0`）；309 cli +1 → 1488；310 cli +2 → **下一门预期 1490**（R36 另计）；`dap` 74、`cli` 19、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**R35 收口**：`0f597ad`/`3ca50ca`/`4cafc2e`；**R36 进行中**（GL-11c HashMap/GAP-07 第五刀；WIP；未触碰）。**CI/发布（23:25）**：`88dde87` CI success/release in_progress；`6b44e0d` CI in_progress；`99a1117` CI 触发；`aadb6d0`/`4cafc2e`/`07c472d`/`3ca50ca` CI success；dev-latest 23:21 中间态（linux 已更新；windows 15:12:01）→ 下轮核最终。**边界**：被强杀 `lanc lsp` 仍可能留 `man_lsp-<pid>`（dead-PID 清；D10 已不制造）；静态 `lanc-tests`/`lanc-checks` 未清；子命令帮助只认紧跟子命令的首个参数；其余 DAP/`lanc test`/§18.8 边界不变。**下一步（311）**：核 309/310/R36 release 最终 dev-latest/CI；继续待修（`lanc test`/测试稳健/静态目录/打包验收文档/§18.8/dead-PID 收尾）；避开 R36 WIP。证据 `docs/l6/repair-310-d10-lsp-temp-leak-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 46）：2026-12-19 第 309 轮（项目 167/200；窗口 300–339 第 10/40；`lanc` 子命令 `--help`/`-h` 统一）**：`crates/lanc/src/cli.rs` 新增 `subcommand_help`（new/build/run/pkg/target/fmt/doc/lsp/dap/edit/audit/doctor/env；`test --help` 仍走 test_runner 详细帮助）+ `usage_text` 补「帮助」段、doctor 改 **D1–D16**；`crates/lanc/src/main.rs` 子命令分发前处理 `lanc <子命令> --help|-h` 与 `lanc help <子命令>`（打印用法、exit 0、**不执行子命令**）；`crates/lanc/tests/cli.rs` +1（`cli` 16→**17**）：`subcommand_help_flags_print_usage_without_side_effects`（13 子命令 × `--help`/`-h` + `help <cmd>`：exit 0、stdout 以「用法：lanc <cmd>」开头、pid 隔离 cwd 无新增文件/目录；`test --help` 仍列选项；主帮助含子命令帮助与 D1–D16）。**问题（修前）**：`new --help` 把 `--help` 当项目名**创建 `--help/` 目录**（探针在仓库根执行时确实建了 `--help/`，已即时清理、untracked=0）；build/run/fmt/doc/edit/audit/doctor `--help` 报不认识参数；pkg `--help` 读 mans.toml；target `--help` 退 2；env `--help` 打 JSON；lsp/dap `--help` 起服务等 stdin。**验证**（快照 `C:\tmp\man-origin-309` = `4cafc2e`+3 文件）：旧代码新测试 **FAILED**（`new --help 应打印用法：已创建 --help/`）、修复后 1/1（1.22s）；`cli` **17/17**（1.51s）、`checks help` 2/2、`bin` 63/63、fmt/clippy 0。**落盘 `88dde87`**（3 文件 +132/−1；base `4cafc2e`；R36 WIP 未触碰）。**计数**：R35 门 `aadb6d0` **1487**（含 308 cli 1 + R35 生成式 1；308 回填「1486」应为 1487）；309 cli+1 → 1488；310 cli+2 → 下一门 1490；`dap` 74、`cli` 17→19、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**R35 收口**：`0f597ad`/`3ca50ca`/`4cafc2e`；**R36 开始**（`l-types` WIP；未触碰）。**CI/发布（23:11）**：`aadb6d0`/`44c04ae` CI success；`44c04ae` release in_progress；`3ca50ca` release cancelled；`88dde87` CI queued；dev-latest 中间态 → 下轮核最终。**边界**：子命令帮助只认紧跟子命令的首个参数；其余 DAP/`lanc test`/§18.8 边界不变。证据 `docs/l6/repair-309-cli-subcommand-help-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 45）：2026-12-19 第 308 轮（项目 166/200；窗口 300–339 第 9/40；`lanc doctor` D11 冒烟目录按 pid 隔离——修 304 引入的并发竞态）**：`crates/lanc/src/cli.rs::check_smoke`：目录 `lanc-doctor-smoke` → **`lanc-doctor-smoke-<pid>`**（只删自己的；304 的「用完删共享目录」在并发 doctor 下会删掉对方正在用的 `smoke.man` → D11 读不到/写不了；R34 门第 2 次 `doctor_is_green_on_a_working_machine` 偶发因此作废；R34 已在待修登记并建议 pid 隔离）；`tests/checks.rs`：`lanc-doctor-not-a-dir` → pid 命名；`tests/cli.rs` +1（`cli` 15→**16**）：`doctor_concurrent_runs_use_isolated_temp_dirs`（6 并行 doctor + 同伴线程反复建删共享 `lanc-doctor-smoke`；全部 exit 0/`0 errors`、各 pid 目录用后已删、共享不残留）。**验证**：**修前**并发探针 10 轮×6 → **20/60** D11 失败（`读不到 ...\lanc-doctor-smoke\smoke.man`）；**修后** → **60/60** `0 errors`、无残留；新测试在**旧代码上 FAILED**（`[FAIL] D11 (E-DOCTOR-SMOKE) 写不了冒烟源`）、修复后 1/1（1.06s）；`cli` **16/16**（2.29s）、`checks doctor` **3/3**（1.96s）、`bin` 63/63、fmt/clippy 0。**落盘 `44c04ae`**（3 文件 +81/−4；base `c18b8db`；R35 WIP 未触碰）。**计数**：R34 门（`98ac9f4`）**1485**（含 306/307；=1478+cap 4+306 dap1+307 dap2）；307 回填「1481」有误→更正；308 cli+1 → **下一门预期 1486**；`dap` 74、`cli` 16、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**CI/发布（22:50）**：dev-latest 一致（14:49:15；5/5+3/3 OK）；`1620f41`/`1c88454` CI/release success；`8b3e472` CI/release in_progress；`c18b8db` CI in_progress；`44c04ae` CI queued/release pending。**边界**：pid 目录强杀残留可 dead-PID 清；`lanc-tests`/`lanc-checks` 未清；其余 DAP/`lanc test`/§18.8 边界不变。**下一步（309）**：核最终 dev-latest/CI；继续待修（`lanc test`/测试稳健/打包验收文档/§18.8/静态目录/dead-PID 收尾）；避开 R35 WIP。证据 `docs/l6/repair-308-doctor-smoke-pid-isolation-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 44）：2026-12-19 第 307 轮（项目 165/200；窗口 300–339 第 8/40；DAP `stepIn` 返回行 + 顶层 main 间接返回 `next` + OQ-22 设计稿状态）**：① `crates/lanc/tests/dap.rs` +2（`dap` 72→**74**）：`dap_step_in_at_return_line_enters_callee`（断点 `return g()` → stepIn 进入 g：3 帧 g←outer←main→stepOut 回 outer 2 帧→exit 8）、`dap_next_at_indirect_return_in_main_runs_to_exit`（顶层 main `return f(5i64)` → next→不得 stopped→exit 10）。② `docs/l7/lanc-test-assertions-oq22-design.md`：状态→A1+A2 已实现（296/297）；新增 §6 实现状态（实际实现与草图差异：A1 HIR 改写复用 `&str`；A2 `Rvalue::AssertSeq`+host helper；`assert_ne` 消息 `all elements equal`；`&[T;N]` 未接受；`test_cmd` 20→21→22 等）；决策记录补实现。**验证**：`dap` **74/74（11.78s）**、fmt 0、clippy 0；文档 diff +20/−3。**落盘 `1620f41`**（测试 +236）、`0c480bc`（设计稿）。**计数**：R33 最终 1478；306 +1、307 +2 → **下一门预期 1481**。**CI/发布（22:31）**：R33 CI/release success；`2fcd82e`/`bd333f4`/`1c88454` CI success；`ab0c97c`/`1620f41` CI in_progress；306 release in_progress → dev-latest 中间态；`0c480bc` CI queued。**锁**：306–307 期间主线 R34 持锁（22:13→22:36+）→ 待修 306/307 合并回填（本条）；未抢锁。**边界**：`stepIn` 外部函数仍停 `0x...`；间接返回行 stepIn 未单独测。**下一步（308）**：核 dev-latest 最终；继续待修（`lanc test`/测试稳健/打包验收文档/§18.8/静态目录/dead-PID 收尾）；避开 R34 WIP。证据 `docs/l6/repair-307-dap-stepin-return-design-status-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 43）：2026-12-19 第 306 轮（项目 164/200；窗口 300–339 第 7/40；`next` 间接调用返回行 + 全量回归复核 + `lanc test` 边界探针）**：① `dap_next_at_indirect_return_returns_to_caller`（`dap` 71→**72**；`apply` 的 `return f(x)` → next → 回 main 调用行 1 帧 main → exit 10）；② **全量回归复核**（快照 `C:\tmp\man-origin-306`）：`checks` **363/0/1 ignored（159.59s；含 LSP 端到端，验证 304 `man_lsp-<pid>` 无回归）**、`test_cmd` 22、`dap` 72/72（14.91s）、`cli` 15、`enum_drop` 2、`bin` 63、fmt/clippy 0；③ `lanc test` 边界探针（过滤/精确/缺值/非法值/未知选项/非法声明）均正确、无 bug；④ R33 收口 `5a0f4e7`/`354a7d6`/`2fcd82e`（门 1475；最终 1478）；R34 开始 GAP-07 Cap 协议（WIP 未触碰）。**落盘 `1c88454`**（测试 +110）、`ab0c97c`（证据）。**计数**：`dap` 72；R33 最终 1478；下一门预期 1479→（307 后）1481。**CI/发布**：R33 release success；`1c88454` CI success/release 随后 in_progress；dev-latest 14:13 一致 5/5+3/3（R33 轮）。证据 `docs/l6/repair-306-dap-indirect-next-return-verification-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 42）：2026-12-19 第 305 轮（项目 163/200；窗口 300–339 第 6/40；DAP `next` 在 `return g()` 行为修复）**：`crates/lanc/src/dap.rs::on_single_step`：`StepState` Copy 取值 + `if !step.step_in && new_fn.is_none()` → 关 TF/清 StepState/继续跑到退出——修复「顶层 main `return g()` 发 next 后停在 CRT 原始地址（frame 名 `0x...`、行号错报）」。`crates/lanc/tests/dap.rs` +2（`dap` 69→**71**）：`dap_next_at_return_with_call_returns_to_caller`（回调用者 1 帧 main→exit 8）、`dap_next_at_return_in_main_runs_to_exit`（next→exited 7 且不得出现 stopped）。**验证**（快照 `C:\tmp\man-origin-305`）：修复前顶层测试 FAILED（21.74s，停在 CRT 等不到 exited）；修复后 `dap` **71/71（10.39s）**、fmt 0、clippy 0。**落盘 `c5684d4`**（2 文件 +227/−1；base `7471eab`；R32 WIP 未触碰）。**计数**：`dap` 71；下一门预期 **1478**。**CI/发布（22:11）**：303 `27dd2f1` release in_progress（dev-latest 中间态：linux 已更新/windows+SHA256SUMS 待更新）；301/302/304 release cancelled；305 `c5684d4` CI queued；待最终核对。**边界**：`stepIn` 进入外部/运行时函数仍停 `0x...`；`next` 间接调用返回行未单独测；其余 DAP 边界不变。**下一步（306）**：核最终 dev-latest/CI；继续待修（`lanc test` 小项/文档、测试稳健、打包验收文档、§18.8、静态测试目录/dead-PID 收尾）。证据 `docs/l6/repair-305-dap-next-at-return-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 41）：2026-12-19 第 304 轮（项目 162/200；窗口 300–339 第 5/40；DAP `stepIn` 间接调用端到端 + `threads` 强化 + LSP/doctor 临时目录卫生）**：① `crates/lanc/tests/dap.rs` +1（`dap` 68→**69**）：`dap_step_in_indirect_call_enters_target`（fn 指针间接调用 stepIn 真进入 `double`：2 帧 double←main、reason=step→stepOut 回 main→exit 10）；`threads` 断言强化（恰 1 个目标线程、id/name 匹配、不列 DebugBreak 辅助线程）。② `crates/lanc/src/lsp.rs`：`man_lsp` → 按进程 `man_lsp-<pid>`，`exit` 与 stdin 关闭时回收；帧协议实测 exit 0 且目录已删；历史 `man_lsp` 清理（剩 0）。③ `crates/lanc/src/cli.rs`：doctor D11 后回收 `lanc-doctor-smoke`（实测 0 errors 且目录已清）。④ 死 PID 再清 324 目录/32.5 MB；**300 修复生效实测**：`lanc-<pid>` 近 5 分钟新增 0（旧 8,267）。**验证**（快照 `C:\tmp\man-origin-304`）：`dap` **69/69（8.21s）**、`bin` **63/63**、`cli` **15/15**、fmt 0、clippy 0。**落盘 `f91a1f2`**（3 文件 +158/−6；base `c0ab0e6`；R32 WIP 未触碰）。**计数**：`dap` 69；下一门预期 **1476**。**CI/发布（22:06）**：300 CI success；dev-latest 一致态（14:02:35；5/5+3/3 OK）；303 `27dd2f1` release in_progress；CI 排队中（`c0ab0e6`/`27dd2f1`/`ee709f4`/`606a862`/`f7f5034`/`398e3c6`/`6d47254`）；304 `f91a1f2` 触发。**边界**：`lanc-tests`/`lanc-checks` 静态目录未清；LSP 强杀残留 `man_lsp-<pid>` 可 dead-PID 清；其余 DAP 边界不变。**下一步（305）**：核 303/304 release 最终 dev-latest sums 与 CI；继续待修（`lanc test` 小项/文档、测试稳健、打包验收文档、§18.8、静态测试目录清理、dead-PID 收尾）。证据 `docs/l6/repair-304-dap-stepin-indirect-lsp-doctor-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 40）：2026-12-19 第 303 轮（项目 161/200；窗口 300–339 第 4/40；DAP `disconnect terminateDebuggee=false` 真正保活）**：`crates/lanc/src/dap.rs`：`Adapter` 增 `keep_debuggee`；`disconnect` 非终止分支置 true；`Drop`：keep → `Debugger::detach()`（`release_paused` + `continue_event(DBG_CONTINUE)` 放行挂起事件 + `DebugActiveProcessStop`；不 TerminateProcess；跳过 `temp_program_dir` 回收因目标 exe 在其中）；文档头补 303。**问题**：此前 Drop 无条件 `dbg.kill()` → `terminateDebuggee=false` 被忽略（目标仍被杀）；未修实测新测试 FAILED（目标立即消失；首次因 P-48 mtime 假 fresh 假通过，touch 后复现）。**测试**：`crates/lanc/tests/dap.rs` +1（`dap` 67→**68**）：`dap_disconnect_keep_debuggee_runs_free`（`spin(300M)`+`dk303.exe`；断点→disconnect(false)→DAP 退出后目标仍存活→自行跑完退出→exe/目录可删）。**验证**（快照 `C:\tmp\man-origin-303`）：未修 FAILED（1.89s）；修复后单测 1/1（5.69s）、全量 `dap` **68/68（10.40s）**、fmt 0、clippy 0。**落盘 `27dd2f1`**（2 文件 +171/−2；base `ee709f4`；R32 WIP 未触碰）。**计数**：`dap` 68；下一门预期 **1475**。**CI/发布（22:02）**：300 `a39c73c` release in_progress 约 10 分钟（dev-latest 中间态：linux 已更新、windows/`SHA256SUMS` 待更新；runner 排队所致）；301 release cancelled；302 `606a862` release pending；303 `27dd2f1` CI 触发；待排队清空后核对最终 sums。**边界**：源码启动+disconnect(false) 保留 `lanc-dap` 目录为刻意边界；运行中 disconnect(false) 未测。**下一步（304）**：核 dev-latest 最终态；继续待修（`lanc test`/测试稳健/打包验收文档/§18.8/`man_lsp`/`lanc-doctor-smoke`/`lanc-tests`/`lanc-checks` 清理等）。证据 `docs/l6/repair-303-dap-disconnect-keep-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 39）：2026-12-19 第 302 轮（项目 160/200；窗口 300–339 第 3/40；DAP `stepIn` 退化 P0 修复 + `stepIn`/`disconnect` 端到端）**：`crates/lanc/src/dap.rs`：`StepState` 增 `step_in: bool`（StepIn 构造 true、Next 构造 false）；`on_single_step` 仅 `!step_in` 时走 `call_return` 越过调用（temp_break+关 TF），`stepIn` 保持 TF 执行 call 停进被调函数；修复「断点行首非 call（-O0 常见）时 stepIn 退化成 next（停下一行）」P0；文档头补 302。`crates/lanc/tests/dap.rs` +2（`dap` 65→**67**）：`dap_step_in_enters_callee_then_step_out_and_exit`（stepIn→add 2 帧→stepOut 回 main 1 帧→continue 退出 6）、`dap_disconnect_terminates_debuggee_and_exits`（显式/默认 terminateDebuggee 均 success+退出+目标终止、目录可删）。**验证**（快照 `C:\tmp\man-origin-302` = `f7f5034`+2 文件）：修复前 stepIn 测试 FAILED（停 line 12）；修复后 `dap` **67/67（9.26s）**、fmt 0、clippy 0。**落盘 `606a862`**（2 文件 +291/−7；base `f7f5034`；R32 WIP 未触碰）。**计数**：`dap` 67；下一门预期 **1474**（1467+299 dap 1+300 cli 4+302 dap 2）。**CI/发布（21:58）**：301 `6d47254` CI 进行中/release pending；300 `a39c73c` CI 进行中/release in_progress；`6cffdb1`/`398e3c6`/`f7f5034` CI 进行中；302 `606a862` CI 触发；dev-latest 仍 R32 轮资产（13:51:57；5/5+3/3 已核对）→ 下轮按最终 release 核对。**边界**：`disconnect terminateDebuggee=false` 未测；`stepIn` 长调用期间 pause 竞态未单测；多线程暂不可测（无线程原语）；间接调用 stepIn 未单独测试。**下一步（303）**：回填 300–302 CI/release + dev-latest 最终 sums；继续待修（`lanc test` 小项/文档、测试稳健、打包验收文档、§18.8、`man_lsp`/`lanc-doctor-smoke`/`lanc-tests`/`lanc-checks` 清理、`disconnect terminateDebuggee=false`）。证据 `docs/l6/repair-302-dap-stepin-disconnect-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 38）：2026-12-19 第 301 轮（项目 159/200；窗口 300–339 第 2/40；DAP `scopes`/`variables` 越界 `frameId` 明确报错）**：`crates/lanc/src/dap.rs`：`scopes` 增加 `frame_count=frames.len().max(1)` 校验——`debugger.is_some() && frame_id>frame_count` → `Err("scopes 的 frameId=N 越界（当前停点只有 M 帧）")`；`variables` 对 `ref in 100..1000`：`frame=ref-100`，`frame==0 || frame>frame_count` → `Err("variables 的 variablesReference=100+N（frameId=N）越界（当前停点只有 M 帧）")`；未停止仍空、聚合 ref≥1000 越界仍空、frameId=0 按 1、有效 ref 行为不变；文档头更新。**测试**：强化 `dap_stack_trace_frames_and_caller_locals`（3 帧，不增计数）：scopes frameId=9 → success=false+越界+3 帧；variables ref=100/104/109 → success=false+越界+3 帧；原有断言保留。**验证**（快照 `C:\tmp\man-origin-301`）：多帧测试 1/1（1.54s）、`dap` **65/65（7.10s）**、fmt 0、clippy 0。**落盘 `6d47254`**（2 文件 +54/−9；base `6cffdb1`；R32 WIP 未触碰）。**R32/发布回填**：`fb3ca46` CI success；R32 release `50493980819` 仍 in_progress，但 **dev-latest 最终态已核对一致**（13:51:57Z：`SHA256SUMS` 5/5 OK、`SHA256SUMS-linux` 3/3 OK）；300 `a39c73c` CI 进行中/release pending；`6cffdb1` CI 进行中；`6d47254` CI 触发；`e84e54c` CI success、release cancelled；298 success。**计数**：`dap` 65（不增）；下一门预期 **1472**。**边界**：多线程 DAP 暂不可测（Man 尚无线程原语/GL-11c 主线推进中）；未停止 scopes/variables 仍空、聚合 ref≥1000 越界仍空。**下一步（302）**：回填 301 CI/release；继续待修（`lanc test` 小项/文档、测试稳健、打包验收文档、§18.8、`man_lsp`/`lanc-doctor-smoke`、dead-PID 收尾）。证据 `docs/l6/repair-301-dap-scopes-variables-framing-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 37）：2026-12-19 第 300 轮（项目 158/200；窗口 300–339 第 1/40；“直接开40轮”首轮；`lanc` 构建临时目录 `%TEMP%\lanc-<pid>` 回收）**：`crates/lanc/src/main.rs`：新增模块级 `TempDirGuard { dir, remove }`（Drop 按 remove 删目录）；`dir` 创建后挂 `remove = output.is_some() || run`——`-o` 编译（含 `--emit-asm -o`、`--freestanding --kernel-only -o`）函数返回（成功/错误/提前 return）回收；`--run`（有无 `-o`）运行结束（退出码转发后）回收；无 `-o` 且不 `--run` 保留旧行为（默认产物在临时目录）。`crates/lanc/tests/cli.rs` +4 回归（`run_lanc_capture_pid` 取 child pid → 核对 `%TEMP%\lanc-<pid>`）：-o / --run（退出码 7）/ --emit-asm -o 后无残留；无 -o/--run 保留 a.out（测试自清）；`cli` 11→**15**。**验证**（快照 `C:\tmp\man-origin-300`）：`cli` **15/15（0.94s）**、`checks` **363/0/1 ignored（159.70s）**、fmt 0、clippy 0。**落盘 `a39c73c`**（`main.rs`+22、`tests/cli.rs`+109；base=HEAD=`01c7182`；R32 GAP-25 WIP 未触碰）。**历史清理**：再删 515 个死 PID 目录/58.4 MB（跳过 349 活 + 472 近期）；残留 824 活/近期；21:40–44 主线旧二进制跑出的 `lanc-<pid>` 已在修复落盘后停止新增；两轮合计约 8.3 GB。**计数**：R32 门 1467；本轮 +4 → 下一门预期 **1472**；`cli` 15、`dap` 65、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。**CI/发布**：298 success；`e84e54c` release cancelled（后续发布取代）；R32 `fb3ca46` release in progress（dev-latest 21:47 中间态：`SHA256SUMS-linux` 已更新一致、`SHA256SUMS` 待更新，临时 mismatch 属预期）；`a39c73c` CI 进行中/release pending；恢复后等 release 完成再核对 dev-latest 5/5、3/3。**下一步（301）**：核对最终 dev-latest sums；继续待修（DAP 剩余/测试稳健/打包验收文档/§18.8）。证据 `docs/l6/repair-300-lanc-build-temp-dir-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 36）：2026-12-19 第 299 轮（项目 157/160；续期窗口 27/30；临时目录泄漏修复 + 历史清理；用户 21:32 后暂停）**：① `crates/lanc/src/dap.rs`（DAP 源码启动临时目录）：`Adapter` 增 `temp_program_dir`；`launch` 编译 `.man` 后记录；`impl Drop for Adapter` kill 调试目标 + 删除 `%TEMP%\lanc-dap-<pid>`（重试 ≤~2s 防 exe 暂占用）；`compile_source` 失败立即回收；文档头补 299。② `crates/lanc/src/image.rs`：`lanc-boot-image-<pid>` 加 `TempDirGuard`（成功/失败/提前返回 Drop 回收；产物写 `-o`）。③ `crates/lanc/tests/dap.rs`：64 处 `man-dap-*` 改 `TempDir` 守卫（panic/中断也删；`Dap` 已有 Drop kill+wait）；+新测试 `dap_launch_source_file_compiles_and_cleans_temp_dir`（`.man` 源文件 launch/断点/evaluate/terminate 后目录回收 + 编译失败立即回收；`dap` 64→**65**）。④ 清理死 PID 旧目录 **13,061 个 / 1,402.9 MB**（`lanc-\d+`/`lanc-boot-image-\d+`/`lanc-dap-\d+`/`man-dap-*`；跳过活 PID 350 + 近期 158）；两轮合计 ~8.26 GB。**验证**（快照 `C:\tmp\man-origin-299`）：新测试 1/1（0.81s）、`dap` **65/65（9.43s）**、`checks` **363/0/1 ignored（159.48s）**、`image::tests` 5/5、fmt 0、clippy 0；`--freestanding` 构建不再新增 `lanc-boot-image-*` 目录。**落盘 `e84e54c`**（3 文件 +302/−212；R32 base `18a75ca`，`2202efa..18a75ca` 未触碰这 3 文件；R32 GAP-25 WIP 未触碰）。**并行/暂停**：R32 已收口 `18a75ca`（门 **1467** = 1461 + audit_cap 2 + audit 单测 1 + 297 test_cmd 1 + 298 dap 2）并于 21:32 暂停；**用户 21:32 指示本轮结束后先暂停 → 299 后暂停，不自动开 300**；目标保持 active。**仍未做**：`main.rs:1268` `lanc-<pid>` 泄漏（8,267 个 / ~1.3 GB 大头）因 R32 正在改 main.rs 未触碰（现 main.rs 工作树 clean，恢复后优先修 + 回归）；残留 508 个 dir 为活 PID/近期；`man_lsp`/`lanc-doctor-smoke` 未排查。**CI/发布**：`e84e54c` 待回填；297/298/R31/R32 记录见上。**计数**：下一门预期 **1468**；`dap` 65、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63。证据 `docs/l6/repair-299-temp-dir-cleanup-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 35）：2026-12-19 第 298 轮（项目 156/160；续期窗口 26/30；DAP 运行中 pause 清理未决步进状态）**：`crates/lanc/src/dap.rs::on_breakpoint` 运行中 pause 分支：① `temp_break.take()` → `write_u8(addr, original)` 恢复原字节；② `self.step = None`；③ `pending_reinsert.take()` 若仍为断点则补回 0xCC（越过断点/单步未到竞态防御：宁可多停一次断点不丢断点）；④ 对 `paused_threads` 逐个 `set_tf(false)`；模块文档头补 298 边界。**修复问题**：运行中 pause 落在 `next`/`stepOut` 越过调用或单步期间时，残留 `temp_break`/`StepState`/TF → ① `pause→continue` 在返回地址假停 `reason=step`；② `pause→stepOut` 覆盖旧 temp_break 时旧 0xCC 未恢复且 `make_temp` 把 0xCC 当原字节 → 命中后恢复 0xCC 回代码 → 后续 `continue` 撞 int3（误判 pause/断连）；③ 单步期间 TF 未关。**测试**：`crates/lanc/tests/dap.rs` +2 端到端（`dap` 62→**64**）：`dap_pause_during_next_over_long_call_then_continue`（断点调用行+after 行；`next` 越过 `slow(200000000)` 有限长循环 → 250ms 后 `pause` 停 slow 循环 `reason=pause` → `continue` 必须 `reason=breakpoint` 在 after 行）、`dap_pause_during_next_over_long_call_then_step_out_then_continue`（`next`→`pause`→`stepOut` 回 main（1 帧，`reason=step`）→`continue` `exited` `exitCode=0`）；共用 `slow` 程序 `-g` 编译；`Dap` stdio。**验证**：快照 `C:\tmp\man-origin-298`（`0759155`+修复+2 测试）：定向 **2/2（9.40s）**、全量 `dap` **64 passed/0 failed（23.12s）**、fmt 0、clippy 0；**修复前复现**（未修 dap + 新测试）：**2 failed（7.22s）**——`暂停后 continue 应跑到真实断点（reason=breakpoint），不得在返回地址假停：{..."reason":"step",..."line":13}`、`等 DAP 消息超时: Disconnected`。**落盘**：`4705db6`（`crates/lanc/src/dap.rs` +23、`crates/lanc/tests/dap.rs` +261；只 `git add` 这 2 文件；R32 WIP（`lanc/src/audit.rs`、`lanc/src/main.rs`、untracked `audit_cap.rs`、docs）未触碰）。**297 轮回填**：`5d02d93` CI `50491085341` **success**（windows/ubuntu/arm）；A2 release `50491085313` in progress；R31 release `50490777331` **success**（`3203e52`）；dev-latest 已为 R31 轮资产（`SHA256SUMS` 514 B/5 行、`SHA256SUMS-linux` 291 B/3 行，逐行 **5/5、3/3 OK**，updated 13:16:50Z）；**298 轮 CI/release（`4705db6`）与 dev-latest A2 资产待下轮回填**。计数：R31 门 1461；+1 → **1462 预期**（R32 门）；`dap` **64**、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 62。**边界**：多线程目标/多线程 pause、`stepIn` 进入长调用期间 pause 单测、`pending_reinsert` 竞态确定性测试未做；并行跑 dap 全量曾一次 2 例无关偶发失败（含 `dap_shows_pointer_local_address`，重跑全过）→ 测试稳健候选。证据 `docs/l6/repair-298-dap-pause-step-cleanup-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 34）：2026-12-19 第 297 轮（项目 155/160；续期窗口 25/30；`lanc test` 断言 A2：标量元素 `[T;N]`/`&[T]`/`&mut [T]`/`Vec<T>`，按 294 批准实现；A1+A2 收口）**：新增 MIR `Rvalue::AssertSeq { a, b, elem, len, is_vec, want_eq, msg, ret }`；`l-hir/check.rs`/`l-mir/lower.rs` 新增 `assert_seq_info`（`[T;N]`/`Vec<T>`/`Ref{Slice}`，元素限整数/bool/char）；`AssertEq`/`AssertNe`：lower 生成 `pass = AssertSeq; SwitchInt(pass, [1→next], else→fail: Panic; Unreachable)`；`mir/print/verify/dce/l-borrow(check_reads+collect_operands+collect_refs)/move_check` 补臂（读 a/b/msg；不 move/不写；`is_pure=false`）；`l-codegen-llvm/emit.rs`：`need_assert_seq` 扫描（host 联动 `need_print/need_into`；freestanding 不发 print/fmt）+ `emit_assert_seq_helper`（`@__man_as_pval` bool/有符号/无符号打印、`@__man_as_ext` 按 esz 符号扩展、`@__man_as_pmsg` 头+可选 msg+`; `、`@__man_assert_seq` 长度比较 + 1/2/4/8 字节加载 + 首差/全等分支）+ `Rvalue::AssertSeq` arm（数组值落 alloca 取首元素指针+常量 N；切片 `{i8*,i64}`；Vec `{ptr,i64,i64}` 前两字段；msg `{i8*,i64}`；返回 i1 通过）；`test_runner.rs` help 补断言类型。**语义**：长度+逐元素；失败消息 `assert_eq 失败: [msg; ]left.len() = A, right.len() = B` / `assert_eq 失败: [msg; ]left[i] = A, right[i] = B` / `assert_ne 失败: [msg; ]left.len() = N, all elements equal`；bool→`true`/`false`、char→码位、整数按 signed/unsigned；不 move；断言后仍可用/移动/再断言；临时数组字面量可用；`&mut [T]` 只读比较可用（探针）；**不支持**：f32/f64、引用/指针、聚合/enum、`String`、嵌套数组、`Vec<String>`、`&[T;N]` → `E-UNSUPPORTED`；`[T;N]` vs `[T;M]`（N≠M）、数组 vs Vec/切片 → `E-TYPE-MISMATCH`；`==` 不变、OQ-22 不重开；无新内建/诊断码（仍 100）。**测试**：`crates/lanc/tests/test_cmd.rs` +1 `lanc_test_assert_sequences_scalar_elements`（21→**22**：通过用例含 i64/u8/u16/u32/u64/i16/i32/bool/char 数组、切片、Vec 切片/Vec 不 move、数组移动、临时字面量；8 条失败消息精确匹配；7 个负例）。**验证**：快照 A `C:\tmp\man-origin-297`（`4de596c`+A2）：`test_cmd` 22/22（30.91s）、`checks` 363/0/1 ignored（163.53s）、`l-mir`/`l-borrow` 单测全过、clippy 0、fmt 0、freestanding 数组断言 boot 镜像构建成功（9,880 B；IR 无 `__man_print_str`/`__man_fmt_*` 引用）；探针 `C:\tmp\a2probe`（12+8 用例）。**合并/落盘**：R31 已收口 `3203e52`（门 1461）；A2 相对 `4de596c` 的 patch `git apply -p2` 干净应用到 `3203e52`（R31 emit/lower 改动保留）；快照 B `C:\tmp\man-origin-297b` = `3203e52`+A2：`test_cmd` 22/22（11.29s）、`enum_drop` 2/2、`checks` 363/0/1 ignored（160.96s）、clippy 0、fmt 0；提交 **`5d02d93`**（11 文件 +828/−7；只 `git add` 自己的 11 文件；R32 WIP `lanc/src/audit.rs`/`lanc/src/main.rs`/untracked `audit_cap.rs` 未触碰；提交前 11 文件与快照 B 逐字节一致）。**计数**：R31 门 1461；+1 → **1462 预期**（R32 门）；`test_cmd` 22、`checks` 364 总（363/1 ignored）、`dap` 62、`enum_drop` 2、bin 62。**CI/发布**：`5d02d93` CI `50491085341`（ubuntu/arm success、windows 进行中；待回填）/release `50491085313` pending（R31 release `50490777331` 之后）；dev-latest 当前为 R31 轮资产（`SHA256SUMS` 5/5、`SHA256SUMS-linux` 3/3 逐行 OK）；296 release `50488366239` success。**A1+A2 均完成**（294 批准 v1 断言范围收口）；294 非目标（宏/消息模板/参数化/跨文件 fixture）保持非目标。证据 `docs/l6/repair-297-lanc-test-a2-sequences-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 33）：2026-12-19 第 296 轮（项目 154/160；续期窗口 24/30；`lanc test` 断言 A1：`String` 值内容断言，按 294 批准实现）**：`crates/l-hir/src/check.rs`（唯一生产代码改动）：新增 `coerce_string_value_arg_to_str_ref(arg, string_ty, str_ref)`——把 `String` 值实参改写为 `Unary{op:Ref}`（`&String`）再 `coerce_ref_string_to_str` → `StrFromString`（`&str` 视图）；`AssertEq`/`AssertNe` 新增 `else if matches!(data(t), TyData::String)` 分支（两侧都改写后 `t = &str`），复用既有 `StrEq` 比较与引号 `FormatPart::Str` 失败消息；**不 move**（`&s` 借用只覆盖断言语句：断言后仍可使用/移动/再断言；临时值 `assert_eq(string_from("hi"), string_from("hi"))` 经 `lower_place` 回退）；混用 `String` 与 `&String`/`&str` 仍 `E-TYPE-MISMATCH`；`==` 运算符不变、OQ-22 不重开；无新内建/诊断码（BI/100 不变）；arity 与 `E-UNSUPPORTED` 文案更新（列出 `&String`/`String` 值、不混用、聚合/数组/切片/Vec 用 helper/循环）。测试：`test_cmd` +1 `lanc_test_assert_string_values_content_and_messages`（20→**21**：通过/临时值/复用与移动/`string_push_str` 后再断言/失败消息 `assert_eq 失败: greet; left = "hi", right = "yo"`、`assert_ne 失败: left = "hi", right = "hi"`/3 个混用文件 `E-TYPE-MISMATCH`）；`checks.rs` 240 轮 `assert_eq_assert_ne_support_str_refs` 适配（`44925c3`）：String 值现按内容通过 + `assert_eq(x, &y)` 混用仍拒；聚合负例不变。**验证**（快照 `C:\tmp\man-origin-296` = `git archive HEAD`@`94c35a6` + 3 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`；避开 R31 WIP）：`cargo test -p lanc --test test_cmd` → **21 passed（12.31s）**；`cargo test -p lanc --test checks` → **363 passed; 0 failed; 1 ignored（163.34s）**；`clippy -p l-hir -p lanc --tests -- -D warnings` 0；`fmt --all --check` 0。**落盘**：`b99b585`（A1）+ `44925c3`（296b 适配）；只 `git add` 自己的 3 个文件；R31 WIP（`l-codegen-llvm/emit.rs`、`l-mir/lower.rs`、`l-types/lib.rs`、untracked `enum_drop.rs`）未触碰。**CI/发布**：`b99b585` CI `50487974761` failure（旧 checks 负例；linux/arm 过）→ `44925c3` CI `50488366244` **success**（windows/ubuntu/arm）；release `50487974750`（b99b585）success、`50488366239`（44925c3）进行中（待回填资产/sums）。计数：R30 门 **1458**；+1 → **1459 预期**（R31 门）；`test_cmd` 21、`checks` 363、`dap` 62、bin 62。**A2 待做**：标量元素 `[T;N]`/`&[T]`/`Vec<T>` 逐元素断言 + 长度/首差消息；预计需 `l-mir/lower.rs`（+`mir.rs`/`print.rs` 若新 Rvalue/FormatPart）+ `l-codegen-llvm/emit.rs` + `test_cmd`；排下一 core 窗口并避开主线 WIP。教训：改断言语义前先 grep 既有负例测试（本轮旧 checks 负例导致 `b99b585` CI 失败，296b 适配后绿）。证据 `docs/l6/repair-296-lanc-test-a1-string-assert-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 32）：2026-12-19 第 295 轮（项目 153/160；续期窗口 23/30；DAP `evaluate` frameId 语义收紧 + `jmp`/尾调边界实测）**：`crates/lanc/src/dap.rs`：① evaluate 在 frameId 解析后校验：帧数 = `frames.len().max(1)`；越界 → 错误 `evaluate 的 frameId=N 越界（当前停点只有 M 帧）`（此前字面量/纯表达式静默成功、局部退化成普通未定义/求值失败）；② `frame > 1` 且表达式含 `$` → 错误 “`$reg` 只支持当前帧（frameId=1）；frameId=N 是调用者帧，寄存器未恢复（可看该帧 Locals 或 evaluate 局部）”——此前静默返回当前停点线程寄存器（误导）；调用者帧普通局部/表达式/聚合路径不变；帧 1 `$reg` 行为不变；③ 头注释：第 295 轮完成项 + 未做边界更新；④ `jmp`/尾调边界实测（`C:\tmp\tc295\tc.man`，`return g()`）：`-g` → `l.f: callq l.g; retq`（无尾调）；`-g -O2` → `l.g/l.f/main` 内联为 `retq`（无跨函数 `jmp`）→ 该边界在当前 codegen **不可达**（保留为未来尾调/跨函数 `jmp` 边界；不改 `call_return`，避免误判函数内分支）；测试 +1 `dap_evaluate_frame_scope_errors`（61→**62**）：inner←outer←main 3 帧；帧 1 `$rip` → `success:true` 且 `result` 以 `0x` 开头；帧 2 `$rip` → `success:false`、消息含“当前帧”“调用者帧”、无 `0x…` 结果；帧 2 `a`=5 / `a + b`=15 / `1 + 2`=3；帧 9 `a` 与 `1 + 2` → 均失败含“越界”与当前帧数 3；terminate。**验证**（快照 `C:\tmp\man-origin-293`@`04df285` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`；避开 R31 WIP）：`cargo test -p lanc --test dap` → **62 passed; 0 failed; 22.92s**；`cargo clippy -p lanc --tests -- -D warnings` 0；`cargo fmt --all --check` 0（快照 fmt 后回拷）；**CI `50484885634` success（windows/ubuntu/arm）；release `50484885649` success**（linux 12:12:40→12:19:55Z；windows 12:19:58→12:24:54Z；dev-latest 20:25：rpm 129,041,903 B/`48326b3a…`、deb 172,578,238 B/`fa12d552…`、linux full 173,753,597 B/`93762965…`、windows full 153,155,905 B/`75965ed0…`、`ManLang-Setup` 89,579,988 B/`ee8232df…`、`SHA256SUMS` 514 B/5 行、`SHA256SUMS-linux` 291 B/3 行，逐行一致）。**R30 已收口 `a0f7518` 门 1458 = 1455 + move_borrow 2 + 295 dap 1**（dap 62/62 门内通过）。**294 A1+A2 已获用户/Lead 批准（`4a9018e`）**：待实现（A1 `String` 值先、A2 标量元素数组/切片/Vec 随后；预计 `l-hir/check.rs`+`l-mir/lower.rs`(+`mir.rs`/`print.rs`)+`l-codegen-llvm/emit.rs`+`test_cmd`），排 core 窗口、避开主线 WIP（R31 正改 `l-codegen-llvm/emit.rs`/`l-mir/lower.rs`/`l-types/lib.rs`）；R31 WIP 未触碰；全仓 **1458**；`dap` 62、bin 62、`test_cmd` 20/20；待修 DAP 段更新（已修加 295、61→62；仍未做去掉调用者 `$reg` 歧义并注明 jmp 不可达）；证据 `docs/l6/repair-295-dap-evaluate-frame-scope-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 31）：2026-12-19 第 294 轮（项目 152/160；续期窗口 22/30；`lanc test` 断言设计门（OQ-22）设计稿）**：新 `docs/l7/lanc-test-assertions-oq22-design.md`（**设计门；不改 core**）：① 现状实测（快照 `C:\tmp\man-origin-293`@`04df285` + `CARGO_TARGET_DIR=C:\tmp\target-283` 的 `lanc.exe`；探针 `C:\tmp\lt294`）：`assert_eq(&s1,&s2)`（`&String` 内容）通过、失败消息 `assert_eq 失败: greet; left = "hi", right = "yo"`（exit 9）；`assert(string_eq(a,b))`/`string_eq_str`/`str_eq` 通过；数组 `while i<3 { assert_eq(a[i as usize], b[i as usize]) }` 通过；`Vec<i64>` `assert_eq(vec_len(a),vec_len(b))` + `i: u64` 循环 `assert_eq(a[i], b[i])` 通过（`vec_len` 返回 `u64`；`vec_push` 需 `let mut`）；**`assert_eq` 对 `String` 值/`Vec<i64>`/`[i64;2]`/`struct P`/`&[i64]` 均 `E-UNSUPPORTED`**；`let x: &[i64] = &a`（`[i64;2]`）→ `E-TYPE-MISMATCH`（无隐式转换）；② 规范约束：OQ-22 已决“聚合 `==` 禁止”（06 §4.2 / G-06-15）；`assert_eq` 不是 `==` 运算符；③ 选项：A（推荐：A1 `String` 值断言 + A2 标量元素 `[T;N]`/`&[T]`/`Vec<T>` 逐元素断言；不新增 `==`/内建名/诊断码；消息给长度/首差下标+值；host 打印、freestanding 不打印保持）/ B（扩 `==` 到聚合，违反 OQ-22，拒绝）/ C（`lanc test` 注入 Man prelude helper；名字污染/消息弱/无泛型，二期可选）/ D（宏/消息模板/参数化/跨文件 fixture → v1 非目标，L10/外部 harness/测试框架设计）；聚合/枚举/结构体 v1 文档化 helper 模式（字段逐一/`match`/循环，实测可行）；④ 验收与实现草图（批准后：`l-hir/check.rs` 断言类型判定、`l-mir/lower.rs`、`l-codegen-llvm/emit.rs`、`test_cmd` 新用例；需避开主线 core WIP；不新增诊断码/BI）；⑤ 决策记录：**待 Lead/用户裁决**（A1+A2 推荐 / 仅 A1 / 维持现状）；未批准前不改 core。本轮仅文档+探针；全仓仍 **1453**（R28 收口）；`dap` 61、`test_cmd` 20/20；证据 `docs/l7/lanc-test-assertions-oq22-design.md`。
>
> **最近更新（修复 AI · 待修专项 30）：2026-12-19 第 293 轮（项目 151/160；续期窗口 21/30；DAP `stepOut` 修复 + `stepOut` 运行中 `pause`）**：`crates/lanc/src/dap.rs`：`return_address` 旧实现 `if ctx.rbp != 0 { read_u64(rbp+8) } else { read_u64(rsp) }`——Man 函数是 RSP 帧（无帧指针），`RBP` 是调用者/CRT 值 → 取到错误返回地址 → `stepOut` 临时断点永不命中、程序直接跑完（手工驱动 `C:\tmp\dbg293`：bp 停 inner 后 `stepOut` → `exited exitCode=11`）；改为 `unwind_step(ctx.rip, ctx.rsp, ctx.rbp)` 求返回地址（失败兜底 `[RSP]`）+ 新增 `step_out_target`（返回地址须落在 Man 函数内才设临时断点；顶层 `main` 返回 CRT → `None` → 直接跑到退出）；`ResumeMode::StepOut` 断点分支/非断点分支均先 `set_tf(tid,false)`（避免残留 TF 单步进 CRT/未知区）；`crates/lanc/tests/dap.rs` +2（59→**61**）：`dap_step_out_returns_to_caller`（inner←outer（`Pair` 取址 → RBP 帧）←main：bp 在 inner → `stepOut` 停 outer 调用行、2 帧 l.outer/main、evaluate a=5 → 再 `stepOut`（RBP 帧展开）停 main 调用行、1 帧 main、evaluate v=5 → continue exit 11）、`dap_pause_during_step_out_stops_in_callee`（main bp 在 `let r = slow()` → 顶层 `stepOut` 直接跑（slow 永续循环）→ 250ms 后 `pause` → reason=pause、line=slow 循环行 7/8、2 帧 l.slow←main、evaluate i、terminate）。**验证**（快照 `C:\tmp\man-origin-293` = `git archive HEAD`@`04df285` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`；避开 R29 WIP）：`cargo test -p lanc --test dap` → **61 passed; 0 failed; 20.46s**；`cargo clippy -p lanc --tests -- -D warnings` 0；`cargo fmt --all --check` 0（快照 fmt 后回拷）；手工驱动修复前 `stepOut` 直接 `exited exitCode=11`。**CI `50481732605` success（windows/ubuntu/arm）；release `50481732524` success**（linux 11:36:17→11:43:43Z；windows 11:43:46→11:48:38Z；dev-latest 19:49：rpm 128,984,288 B/`6ddb2e1f…`、deb 172,554,790 B/`ae046174…`、linux full 173,743,658 B/`fa68f34d…`、windows full 153,146,391 B/`c869d1a1…`、`ManLang-Setup` 89,569,566 B/`b2102cf4…`、`SHA256SUMS` 514 B/5 行、`SHA256SUMS-linux` 291 B/3 行，逐行一致）。**Lead 19:30 独立复核**（`67d21a2` 干净快照只读）：`dap 61/61` + `test_cmd 20/20` 全过；Lead 已清理 §3.2 已修项（DAP bullet 列 293 为“已修（不再列）”，剩余边界以该 bullet 为准）。**R28 已收口 `929fe9c`**（`3cd7a51` GAP-07 `user_copy_in/out`；门 **1453 = 1451 + 293 dap 2**；dap 61/61 门内通过；GAP-07 仍 🟡）；R29 WIP 未触碰；全仓 **1453**；`dap` 61、bin 62、`test_cmd` 20/20；证据 `docs/l6/repair-293-dap-stepout-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 29）：2026-12-19 第 292 轮（项目 150/160；续期窗口 20/30；DAP 多帧栈回溯 + 调用者帧 Locals/evaluate）**：`crates/lanc/src/dap.rs`：`load_pdata` 读 PE32+ 节表取 `.pdata` RUNTIME_FUNCTION（失败空表→只当前帧）；`unwind_step(pc,rsp,rbp)` 按 `.xdata` UNWIND_INFO/UNWIND_CODE 展开（PUSH_NONVOL 恢复 RBP、ALLOC_SMALL/LARGE、SET_FPREG（RBP 帧 RSP=RBP−FrameOffset*16）、SAVE_NONVOL/FAR 恢复 RBP、跳过 SAVE_XMM128*、PUSH_MACHFRAME；序言按 CodeOffset 部分应用；无 `.pdata` 叶子回退 `[RSP]`；CHAININFO 停；跟踪 RSP+RBP）；`FrameInfo{name,line,rsp,rbp}`+`unwind_frames`（top→callers ≤16；caller PC=ret−1→调用行；仅 Man 函数帧，CRT 停；`stop_info` 展开缓存；`stack_frames` 回退 current_frame）；`stackTrace` 多帧（id 1..N、`totalFrames=N`）；`scopes` 帧 1→Locals ref=2+Registers ref=1、帧 N≥2→Locals ref=100+N、越界空；`variables` ref=2/100..1000→对应帧 Locals、≥1000 聚合；`evaluate` 按 frameId（字面量/路径/表达式/聚合路径；`$reg` 仍当前线程）；`visible_locals(frame)` 用帧 rsp/rbp（RSP/RBP 帧基）；块结束隐藏/遮蔽同当前帧；聚合子变量按地址读（调用者帧可用）。开发中解决：`Pair p` 未使用被 DCE → 测试 `(&p) as *const Pair` 物化；取址后 `outer` 变 **RBP 帧**（PUSH_NONVOL RBP+ALLOC_LARGE 208+SET_FPREG RBP 0x80；DWARF `DW_OP_reg6 RBP`）→ 初版仅 RSP 帧在 outer 停（2 帧）→ 加 RBP 跟踪后 3 帧、`p.x/p.y`/`a/b` 可读。`crates/lanc/tests/dap.rs` +2（57→**59**）：`dap_stack_trace_frames_and_caller_locals`（inner←outer←main：totalFrames=3、名/行；scopes 2/102/103、帧 9 空；Locals x=10 / a=5,b=10,p ref=1000 / v=5；聚合 x=5,y=10；evaluate 帧 1 x、帧 2 a/a+b=15/p.x、帧 3 v+1；exit 11）、`dap_stack_trace_recursive_frames`（rec(0..3)+main：totalFrames=5、4×l.rec；行 base/rec/main；帧 2/3/4 n=1/2/3；main Locals 空；帧 4 evaluate n=3；exit 6）。**验证**（快照 `C:\tmp\man-origin-291` = `git archive HEAD`@`969ccc9` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`；避开 R27 WIP；快照不含 R26 Box 代码 → 提交后 CI 完整树复验）：`cargo test -p lanc --test dap` → **59 passed; 0 failed; 19.96s**；`cargo clippy -p lanc --tests -- -D warnings` 0（修正多余 `as usize` 强转、`chunks_exact` → 索引循环）；`cargo fmt --all --check` 0（快照 fmt 后回拷）；手工 DAP 驱动（`C:\tmp\dbg292`）验证 3 帧/scopes/Locals/evaluate/聚合；**CI `50479716196` success（windows/ubuntu/arm；完整树 = R26 Box + 本轮 dap）；release `50479716217` success**（linux 11:06:17→11:13:27Z；windows 11:13:31→~11:19Z；dev-latest 19:19：rpm 129,039,319 B/`3d33e8ac…`、deb 172,555,402 B/`2ec489f5…`、linux full 173,740,984 B/`71ea579d…`、windows full 153,142,876 B/`8ae3c54b…`、`ManLang-Setup` 89,591,866 B/`72a8a52a…`、`SHA256SUMS` 514 B/5 行、`SHA256SUMS-linux` 291 B/3 行）；**R26 已收口 `17c3ffb`/`1433057`**（GL-11c Box<T> 收尾；门 **1444/494.7s**；GAP-30 仍 🟡）；**R27 WIP**（HashMap 评估/Box 剩余/GL-11a/GAP-07/GAP-25）未触碰；全仓 **1446 预期**（R27 门）；`dap` 59、bin 62、`test_cmd` 20/20；边界：PE `.pdata` 启发式（非 DWARF CFI；CHAININFO 停、内联帧/尾调不显示、CRT 帧不含、`$reg` 不映射调用者、仅单线程验证）；证据 `docs/l6/repair-292-dap-multiframe-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 28）：2026-12-19 第 291 轮（项目 149/160；续期窗口 19/30；DAP `next` 落在 `call` 上的 TF 缺陷 + `pause` 边界测试）**：`crates/lanc/src/dap.rs`：`Debugger::resume` 断点停点分支先统一 `set_tf(tid,true)`；`ResumeMode::Next` 且 `call_return(addr)` 命中时设返回地址临时断点/`StepState` 却**未关 TF** → 继续后主线程单步进入被调函数，在其首行（`fn` 行）就按 `reason=step` 停住（`next` 退化成 `stepIn`；手工驱动：`line:5` = `fn slow` 行）；修：该分支加 `self.set_tf(tid,false)?`（与 `on_single_step` 273 轮 call 分支一致；返回地址由临时断点接管，同一源码行由 273 行判断继续单步）；头注释加第 291 轮；`crates/lanc/tests/dap.rs` +4（53→**57**）：`dap_pause_then_next_continue_and_repause`（pause→`next`→`continue`→再 pause→terminate；next 后 `reason=step` line 7/8）、`dap_pause_during_next_call_stops_in_callee`（`next` 跨调用/返回地址临时断点期间 pause → `reason=pause` line 7/8 在 callee、`evaluate i` 成功、主线程）、`dap_pause_at_breakpoint_does_not_inject_break`（bp 停住时 pause 只应答；continue 逐条断言无 stopped、直接 exited exitCode 3）、`dap_next_at_breakpoint_on_call_skips_callee`（回归：bp 在 `let r = seven()`；next → 调用后下一行、`evaluate r`=7、continue exit 8；修复前 line=5）。**验证**（快照 `C:\tmp\man-origin-291` = `git archive HEAD`@`969ccc9` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`；避开 R26 WIP）：`cargo test -p lanc --test dap` → **57 passed; 0 failed; 6.22s**；`cargo clippy -p lanc --tests -- -D warnings` 0；`cargo fmt --all --check` 0（新测试 1 处 `assert!` 折行 → 快照 fmt 后回拷再验 0）；**自查**：新测试最初复用 `man-dap-nextcall-{pid}`/`nextcall.man|exe` 与既有 `dap_next_steps_over_indirect_calls` 撞名 → 并行 `lld-link: failed to write output ... permission denied`（56/57）→ 改名 `man-dap-nextcall-bp-{pid}`/`nextcall_bp.*` 后 57/57；**CI `50476952304` success（windows/ubuntu/arm）；release `50476952301` success**（linux 10:42:40→10:49:27Z；windows 10:49:30→~10:54Z；`needs`+`concurrency` 串行约 11.5min；dev-latest 18:55：rpm 129,199,187 B/`662e2c6c…`、deb 172,552,700 B/`8864b7bf…`、linux full 173,739,459 B/`72b352eb…`、windows full 153,136,805 B/`38161cf7…`、`ManLang-Setup` 89,576,566 B/`1d47c9b1…`、`SHA256SUMS` 514 B/5 行、`SHA256SUMS-linux` 291 B/3 行）；**R25 已收口 `456bfa3`/`969ccc9`**（GL-11c Box<T> 第一刀；门 **1438/689.3s**）；**R26 已收口 `17c3ffb`/`1433057`**（GL-11c Box<T> 收尾：非 Copy/带析构元素 + box_take + 字段自动解引用；门 **1444/494.7s**；`1444 = 1440 + 291 dap 4`；dap 57/57 门内通过；GAP-30 仍 🟡）；**R27 WIP**（HashMap 评估/Box 剩余/GL-11a/GAP-07/GAP-25）未触碰；全仓 **1444**；`dap` 57、bin 62、`test_cmd` 20/20；证据 `docs/l6/repair-291-dap-pause-edges-and-next-call-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 27）：2026-12-19 第 290 轮（项目 148/160；续期窗口 18/30；Linux full `.rpm`（§18.8 #6）+ release 串行化）**：`dist/linux/make-rpm.py`（新）：校验 full stage；生成 spec + `rpmbuild -bb`（同一 `/usr/lib/man-lang` 布局 + `/usr/bin/lanc` 启动器；`Requires: glibc`、`AutoReqProv: no`、`__os_install_post %{nil}`、`debug_package %{nil}`、`_build_id_links none`；`%files` 列 `/usr/bin/lanc`、`/usr/lib/man-lang`、share 文档；`--dry-run` 生成/打印 spec；输出 `man-lang-0.1.0-1.x86_64.rpm`；`STRUCT_OK`）。`.github/workflows/release.yml` linux-full：**Build full .rpm**（缺 rpmbuild 时 `apt-get install -y rpm`；`rpm -qp --qf`、`rpm -qp --requires` 断言 `glibc`、`rpm -qpl` 落 `rpm.list` 断言 `/usr/bin/lanc`、bundled clang、无 `.git`、条目 28、size<800MB）+ **Sanity: full .rpm payload**（`rpm2cpio | cpio` 解包 → 干净 env（无 MAN_LLVM/MAN_HOME）跑解包 lanc：`--version` LLVM 23.1.7+commit/`doctor` 0 errors/0 warnings/hello；`rpm --root --initdb`→`-i --nodeps --noscripts`→`-q man-lang`→`-e man-lang` 断言无残留 → `RPM SANITY OK`）+ 上传 rpm + `SHA256SUMS-linux` 3 行（rpm+tar+deb）。**290b**：`windows-full: needs: linux-full`；**290c**：workflow `concurrency: {group: release-dev-latest, cancel-in-progress: false}`。**本地验证**：`py_compile` 0；合成 stage `--dry-run` → spec 核对。**发布实跑**：首跑 `50473767542`（`a3ed0f0`）linux+windows 双绿（rpmbuild ~3m22s、`RPM SANITY OK`、`rpm -qpl` 28 条、`rpm size 129,120,134`），但与 R24 收口 `50bd788` 的 release `50473886658`（同一 push 含 crates+docs）重叠 → Windows job 在 Linux 上传新 deb/rpm 前重建 sums（`SHA256SUMS` 419 B/4 行、deb 旧 digest `6cd43f6f…`、缺 rpm；`SHA256SUMS-linux` 291 B/3 行正确）；**修复后验证 run `50474888945`（`75597f4`）双绿**（linux 10:12:55→10:19:29Z；windows 10:19:32→10:24:16Z；`needs` 生效；重叠 run `50474804807` 已取消）；dev-latest（18:25）：`man-lang-0.1.0-1.x86_64.rpm` **129,137,226 B**/`da5ab425…`、deb 172,551,162 B/`07e5ab56…`、linux full 173,737,011 B/`51f32b8b…`、windows full 153,135,812 B/`933d4665…`、`ManLang-Setup` 89,574,376 B/`5ab74a00…`、portable 834,480 B；`SHA256SUMS` **514 B/5 行**（deb+rpm+full+portable+setup，逐行与资产 digest 一致）、`SHA256SUMS-linux` **291 B/3 行**（rpm+tar+deb，逐行一致）；`docs/l7/acceptance-18.8.md` 四次复核：**#6 SKIP→PARTIAL**（rpm 已打+runner 解包/`rpm --root` 装查卸；Fedora/RHEL 实机未验）、#13（rpm 28 条）、#14（5 行/3 行）、#15（rpm 129.1MB）、§0.3（资产/竞态/修复）、§3（PASS 不变；SKIP 剩 #4/#9/#11；仍开放移除 rpm→Fedora 实机未验）；**CI `50474888948` success、release `50474888945` success**；首跑 release `50473767542` success、`50bd788` release `50473886658` success、重叠 run `50474804807` cancelled；**未改编译器/测试**（仅 `dist/linux/make-rpm.py` + `release.yml`，无 Cargo）；**R24 已收口 `8274bd9`/`50bd788`**（GL-11b NLL 收尾；门 **1435/779.8s**；`1435 = 1434 + 289 dap 1`；dap 53/53；GAP-29 仍 🟡）；R25 WIP 未触碰；全仓 **1435**；`dap` 53、bin 62、`test_cmd` 20/20；证据 `docs/l6/repair-290-full-rpm-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 26）：2026-12-19 第 289 轮（项目 147/160；续期窗口 17/30；DAP 运行中 `pause`）**：`crates/lanc/src/dap.rs`：① 读请求线程——`serve_windows` 独立线程 `read_message(stdin)`→`mpsc` 通道；主循环先取 `deferred` 再 `recv`；`Adapter` 增 `pending`/`deferred`；`Adapter::resume` 把通道/排队交给 `Debugger::resume`，返回后恢复并**先应答 pause 再发 stopped/exited**；`pause` handler 已停住时只应答；② `wait_raw(timeout)`（超时 `ERROR_SEM_TIMEOUT(121)`→`Ok(None)`；`new` 仍 `INFINITE`）；`wait_loop` 每轮 `drain_pending_requests`（`pause`→记 seq+`DebugBreakProcess` 一次；其它请求进 `deferred`）再 `wait_raw(20)`；③ **`PROCESS_ALL_ACCESS` 加入 `OpenProcess`**（`DebugBreakProcess` 要求；此前权限不足静默失败→pause 直到程序自然退出才应答）；④ **停点切主线程**：`DebugBreakProcess` 断点落在注入辅助线程（tid/行号/Locals 错）→ pause 分支对 `threads` 中除辅助线程外逐个 `SuspendThread`（新 `THREAD_SUSPEND_RESUME`/`SuspendThread`/`ResumeThread`）、辅助线程移出 `threads`、`stop_tid=main_tid`；resume 每次 `continue_event` 前 `release_paused()` 放行；`kill` 清空；⑤ 头注释更新（完成项；未做移除 pause，改“运行中其它请求排队/永不停止时 terminate 需等停止”）。`crates/lanc/tests/dap.rs` 新增 `dap_pause_while_running_stops_with_pause_reason`（`let mut i: i64 = 0; while i >= 0i64 { i = i + 1i64 }` 永续；无断点/stopOnEntry=false；process 事件+200ms 后 pause：应答成功→stopped reason=pause 且 line=7/8→threads→evaluate i→二次 pause 应答→terminate；单独 3.29s）。**验证**（快照 `C:\tmp\man-origin-288` = `git archive HEAD`@`55493fe` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`；避开 R24 WIP）：`cargo test -p lanc --test dap` → **53 passed; 0 failed; 19.40s**；`cargo clippy -p lanc --tests -- -D warnings` exit 0；`cargo fmt --all --check` exit 0（一轮缩进→快照 fmt 后回拷）；手工 DAP 驱动定位（① `1e9` 循环被折叠/跑完→改永续循环；② `DebugBreakProcess` 权限不足静默失败→`PROCESS_ALL_ACCESS`；③ 辅助线程 line=10→冻结目标线程+切主线程 line=8/tid=主线程）；**CI `50472454555` success（windows/ubuntu/arm）、release `50472454576` success**；`dap` 52→**53**、bin 62 不变、全仓 1431（R23 门）+1 → **1432 预期**（待 R24 门确认）；未并发全量门（协作规则；R24 WIP：`l-hir/check.rs` 等，未触碰）；待修 DAP 段更新（52→53，补 289，“仍没做”移除 pause）；证据 `docs/l6/repair-289-dap-running-pause-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 25）：2026-12-19 第 288 轮（项目 146/160；续期窗口 16/30；DAP 词法块结束隐藏 + 调试目标 stdio 修复）**：`crates/lanc/src/dap.rs`：① **词法块结束隐藏**——新增 `block_ends(src)`（轻量扫 `{}`，跳过 `"..."`/`'...'` 字面量与 `//`、`/* */` 可嵌套注释；对声明行 L 取最内层块结束行：优先 `open < L < close` → `open == L < close`（函数体行参数）→ `close == L`；保证 `let g = |x| {` 按外层块）；`source_text()`（`self.source` 为 exe 时回退同名 `.man`）；`visible_locals()` 在原声明行过滤外增 `block_end > 0 && line > block_end` 跳过（Locals 与 `evaluate` 共用过滤；同名遮蔽仍取最近声明行，出块后外层同名恢复可见）；② **调试目标 stdout/stderr 改 `Stdio::null()`**（`Debugger::new`）：测试中发现程序 `print` 继承 `lanc dap` stdout 写进协议管道（抓包 `in=31Content-Length: 126...`）致客户端帧错位/Disconnected；现丢弃（DAP 暂不转发程序 `output`，已知边界）；头注释更新（完成项 + 启发式边界 + 未做项）。`crates/lanc/tests/dap.rs` 新增 `dap_hides_block_locals_after_block`（源码 outer=10/inner=100、if 块内 inner=20/tmp/extra/print，块后 after=30/result；断点 `let extra` 与 `let result`：块内 Locals outer=10/inner=20、extra/after 未声明；块后 outer=10/inner=100/after=30、extra 隐藏、`evaluate inner`=100、`evaluate extra` 失败；exit 140；程序内 `print` 同时验证 stdio 修复）；`let tmp` 被编译器折叠无 DWARF（实测 dwarfdump；测试不依赖）。**验证**（快照 `C:\tmp\man-origin-288` = `git archive HEAD`@`55493fe` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`；避开主线 R23 WIP）：`cargo test -p lanc --test dap` → **52 passed; 0 failed; 15.86s**；`cargo clippy -p lanc --tests -- -D warnings` → exit 0；首版启发式致 `dap_closure_dyn_and_fat_refs` 回归（`g` 出闭包后消失）→ 改优先级后全量绿；`dap` 51→**52**、bin 62 不变、全仓 1428（R22 门）+1 → **1429 预期**（待 R23 门确认）；未并发全量门（协作规则；主线 R23 WIP：l-borrow/check.rs、l-mir/verify.rs、checks.rs、新 nll.rs 等，未触碰）；待修 DAP 段更新（51→52，“仍没做”移除词法块隐藏）；证据 `docs/l6/repair-288-dap-lexical-blocks-and-stdio-2026-12-19.md`；CI 首推 `50469835197` Format 失败→288b `fa411ed` 仅格式化新测试 assert 后重推；release `aa2d02b`/`fa411ed` 均 success。
>
> **最近更新（修复 AI · 待修专项 24）：2026-12-19 第 287 轮（项目 145/160；续期窗口 15/30；Linux 默认 full `.deb`（D53 打包形态收口）+ 发布验收）**：`dist/linux/make-deb.py`：新增 `--full-tree <stage>`（`/usr/lib/man-lang/{bin/lanc,lib/man/llvm/{bin,lib},README.md,mans.toml,mans.lock,LICENSE,manifest.json,man-env.sh}` + `/usr/bin/lanc` 349 B 启动器设 `LD_LIBRARY_PATH` 后 exec；兼容 `/usr/share/doc|man-lang`；`Depends: libc6`、`Installed-Size 551769`；校验 ar/模式/必需文件/无 `..`）；slim 保留；`.github/workflows/release.yml` linux-full：**Build full .deb**（`tar -xzf full.tar.gz`→`stage-full`→`--full-tree`→`dpkg-deb -I/-c` 落 `deb.list` 后断言 `/usr/bin/lanc`/bundled clang/无 `.git`/size<800MB）+ **Sanity: full .deb install + clean-env doctor/hello + uninstall**（`sudo dpkg -i`；`env -i HOME PATH=/usr/bin:/bin`（无 MAN_LLVM/MAN_HOME）`/usr/bin/lanc --version` 须 LLVM 23.1.7+commit；`doctor` 0 errors/0 warnings；`new/--check/build/run hello`；`sudo dpkg -r` 后 `/usr/bin/lanc`、`/usr/lib/man-lang`、`/usr/share/man-lang` 无残留）+ 上传 `*-full.tar.gz` + `man-lang_0.1.0_amd64.deb`（覆盖旧 slim）+ `SHA256SUMS-linux` 改 tar+deb 两行（197 B）。**本地结构验证**（合成 stage）：`kind: full`、`STRUCT_OK`、17 条目、control `Depends: libc6`、模式/启动器正确；slim `STRUCT_OK`。**发布实跑**：首跑 `50467352721`（`49049ce`）linux-full 在 Build full .deb **假失败**（`dpkg-deb -c | head/grep -q` 提前关管道 + `set -o pipefail` → `tar: stdout: write error`；deb 本体已生成 172,530,612 B/19 条目）→ 287b `ca3ed37` 改列表落文件后 **run `50467852940` `linux-full`+`windows-full` 双绿**；runner 日志：`deb size: 172532446 bytes`、`Unpacking/Setting up man-lang`、`doctor 0 errors, 0 warnings`、`hello OK`、`Removing man-lang`、`DEB SANITY OK`；dev-latest（17:01）：`man-lang_0.1.0_amd64.deb` **172,532,446 B**/`d733083e…`（原 slim 857,242 B 被替换）、linux full 173,722,010 B/`bbed5c6b…`、windows full 153,104,449 B/`c0178380…`、`ManLang-Setup` 89,545,854 B/`42b9d807…`、portable 834,480 B、`SHA256SUMS` **419 B/4 行**（逐行与 digest 一致）、`SHA256SUMS-linux` **197 B/2 行**（均与 digest 一致）；**D53 打包形态全部 full**（full zip/Inno full/linux tar/full deb；portable zip 明确为开发者 slim，不再作默认）；`docs/l7/acceptance-18.8.md` 三次复核：#5 → **PASS**（ubuntu-latest 实跑 dpkg 装/干净 env doctor 0/0/hello/卸无残留；边界 runner 非独立 VM）、#13（deb 34 行/19 文件）、#14（4 行+2 行）、#15（deb 172.5MB）、§0.3/§3（③ 全修、剩余收敛）；**未改编译器/测试/语言**；主线 R22 收口 `1220ff9`/`3a23e9d`（GL-11a match 常量求值；门 **1428/613.9s**）；R23 待起/WIP（未触碰）；`dap` 51、bin 62、`test_cmd` 20/20、全仓 1428；证据 `docs/l6/repair-287-full-deb-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 23）：2026-12-19 第 286 轮（项目 144/160；续期窗口 14/30；Inno 安装器 full 化（D53）+ 发布流程）**：`dist/windows/inno.iss`：`[Files]` 增 `LICENSE`/`mans.lock`/`sbom.spdx.json` 与 full 载荷 `lib\man\llvm\*`→`{app}\lib\man\llvm`、`lib\man\msvc\*`→`{app}\lib\man\msvc`（`skipifsourcedoesntexist`，slim stage 仍可编译）；`[Icons]` 乱码非 ASCII 改 `Man Language Docs`/`Uninstall Man Language`；`[UninstallDelete]` 增 full 目录 `dirifempty`（深到浅）。`dist/windows/inno-smoke.ps1`：新增 `-Full`（stage 缺失/非 full → `package.ps1 -Full -KeepStage -SkipBuild`；断言 full 载荷 9 项 + 干净 PATH（System32/Windows、清 MAN_LLVM/MAN_HOME）`--version` 含 LLVM 23.1.7 + `doctor` 0 errors/0 warnings + `new/--check/build/run hello` exit 0 + 卸载零残留）。`.github/workflows/release.yml` `windows-full`：`package.ps1 -Full ... -KeepStage` → 安装 Inno（`INNO_ISCC` 或 `choco install innosetup`）→ `inno-smoke.ps1 -Full` → 上传 `*-full.zip` + `ManLang-Setup-*.exe` → 由 dev-latest 资产 digest 重建 `SHA256SUMS`（含安装器行）→ 替换上传；`dist/package.ps1` 结尾提示更新。**本地实测**（快照 `C:\tmp\man-origin-282` @ `ddd33e7`）：full stage 449 文件；`ISCC compile exit 0` → **`ManLang-Setup-0.1.0-x64.exe` 89,474,700 B（~85.3MB）**；`inno-smoke -Full` **ALL PASS**（静默装/卸 exit 0；full 载荷 9 文件；干净 PATH `--version`=`lanc 0.1.0 (commit ddd33e7)`/`LLVM 23.1.7`、doctor 0/0、hello exit 0；安装根含 `lib` 全移除；scratch PATH 精确恢复；REAL PATH 不变；Start Menu/卸载项移除）。**release 实跑已验**：`50465216369`（`1ca78ba`）`windows-full`+`linux-full` 双绿、R21 收口 `50465837716` 亦绿；dev-latest `ManLang-Setup-0.1.0-x64.exe` **89,563,185 B**/`0cfd86c9…`、windows full 153,100,098 B/`54e6ef24…`、linux full 173,715,617 B/`58c5868e…`、`SHA256SUMS` **419 B/4 行**（deb+full+portable+setup，逐行与 digest 一致）、`SHA256SUMS-linux` 106 B；首跑–五跑逐层修 runner 环境差异（裸 powershell PATH → pwsh7 PSModulePath 致 helper Get-FileHash 不可用 → cmd 重定向/引号 → 8.3 短/长路径 compare），未放宽断言。`docs/l7/acceptance-18.8.md`：#1/#3/#16 文案（安装器 full；干净 Windows VM/升级仍未验）、#15 增 Inno full 89.5MB、§0.3 Inno full 段、§3 ③ Inno 已修/deb 仍 slim。**deb 仍 slim**（full deb/waiver 待 287）。主线 R18 WIP 进行中（未触碰）；`dap` 51、bin 62、`test_cmd` 20/20、全仓 1424（R17 门）；证据 `docs/l6/repair-286-inno-full-installer-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 22）：2026-12-19 第 285 轮（项目 143/160；续期窗口 13/30；§18.8 二次复核回填 + `publish-artifacts -UpdateSums`）**：`docs/l7/acceptance-18.8.md` 二次复核：状态头（280 复核→285；R16 门 1421）；新增 §0.3 发布流程补齐（`release.yml` `windows-full`/`linux-full`；run `50455598540`/`50456358839`/`50456898785` 双绿；dev-latest 当前：Windows full 153,097,601 B/`ac758e5f…`、Linux full 173,713,357 B/`262d904e…`、portable 834,480 B、deb 857,242 B、`SHA256SUMS` 324 B 3 行（deb+full+portable）、`SHA256SUMS-linux` 106 B；本机快照新 full 149,624,882 B/`87eb8e2f…`，449 文件 bad=0，干净 PATH `--version`=`lanc 0.1.0 (commit ddd33e7)`/`LLVM 23.1.7`、doctor 0/0、hello build+run exit 0）；15 条表：#12 → **PASS**（full 干净 PATH 由 release 每轮 sanity；slim `E-DOCTOR-*`；边界 installer/deb 仍 slim）、#14 → **PASS**（3 行 sums 与资产 digest 一致；`SHA256SUMS-linux`；SBOM/LICENSE；签名 D48 不做）、#2/#13/#15/#16 文案更新；§2 加发布矩阵；§3 结论 PASS #7/#8/#10/#12/#13/#14、PARTIAL #1/#2/#3/#5/#15/#16、SKIP #4/#6/#9/#11；发布缺口 ①④⑤ 已修、② 更正、③ Inno/deb slim 仍开放；仍开放平台/宿主类（干净 Windows VM、Debian dpkg、rpm、Windows arm64、Android、网络隔离、target 包 §18.4b、干净 Linux full E2E）。`scripts/publish-artifacts.ps1`：新增 `-UpdateSums`（只由 dev-latest Windows 资产 digest 重建+上传 `SHA256SUMS`；普通上传后也自动刷新）；恢复 UTF-8 BOM（PS 5.1 读中文提示按 ANSI 错位吞引号；实测 `-UpdateSums` exit 0、3 行 324 B 上传、资产内容一致）；未改代码/测试/发布工作流。主线：**R16 收口 `1113001`**（`6ec6da9`：GAP-03 第三刀 `Shared<T>` 纯数据枚举；`shared_enum.rs` 3 项；QEMU `BLE`；官方门 **1421/398.2s**；`1421 = 1418 + shared_enum 3`；precheck 623/1 ignored、clippy 0）；R17 WIP 进行中（`l-hir/check.rs`、`foreach_ownership.rs`、`shared_enum.rs` 等；未触碰）；Lead `8365a7e`/`1807c7b`（ED-56/D89：Man 双版本）；`dap` 51、bin 62、`test_cmd` 20/20、全仓 **1421**；证据 `docs/l6/repair-285-acceptance-release-and-publish-sums-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 21）：2026-12-19 第 284 轮（项目 142/160；续期窗口 12/30；Windows full 进发布流程 + 构建注入 commit + SHA256SUMS 合并）**：`dist/package.ps1`：新增 `-Commit`（默认 `git rev-parse --short HEAD`）；构建时注入 `MAN_COMMIT=$commit`（restore 原值）→ `--version`/`env --json` 不再 `commit unknown`；`-LlvmBin` 注入进程 PATH（llvm 版本/objdump CRT 检查/无系统 LLVM 环境）；`SHA256SUMS` 改为合并更新（已有行保留、当前 zip upsert、按名排序；此前覆盖导致 full/portable 互顶）；唯一非 ASCII 注释改 ASCII（PS 5.1 无 BOM 解析）。`.github/workflows/release.yml`：新增 `windows-full (windows)` job（LLVM 23.1.7 Windows tar.xz 下载 → `./dist/package.ps1 -Full -LlvmBin $env:LLVM_BIN -OutDir dist/out -Commit $env:GITHUB_SHA` → 干净 PATH sanity：manifest `kind=portable-zip-full`/`llvm=23.1.7`/`commit=$GITHUB_SHA`/`crt` bundled/`llvm_bundled` + `--version` LLVM+commit + `doctor` 0 errors/0 warnings + `new/check/build/run hello` exit 0 → 上传 `*-full.zip` + 合并 dev-latest `SHA256SUMS`（保留 portable/deb/Inno 行并补 full））；`linux-full`：`cargo build` 注入 `MAN_COMMIT=${{ github.sha }}` + sanity 增加 `commit $GITHUB_SHA` 校验；头部注释更新。**本地实测**（快照 `C:\tmp\man-origin-282` @ `ddd33e7`；`powershell -File dist/package.ps1 -Full -LlvmBin C:\Users\20823\llvm\bin -Commit ddd33e7`）：release 17.74s；`D53 self-check` static CRT 通过；LLVM 6 文件 280.6MB；MSVC/UCRT/SDK 436 文件 142.5MB；SBOM 447 files；full zip **149,624,882 B**（sha256 `87eb8e2f…`）；manifest `commit=ddd33e7`/`crt=bundled`/448 files；`-SkipBuild` portable 后 `SHA256SUMS` **两行**（full+portable）；干净 PATH 实测（`C:\tmp\man-full-284`）：`--version`=`lanc 0.1.0 (commit ddd33e7)`/`LLVM 23.1.7`/`host x86_64-pc-windows-msvc`、`env --json` commit=ddd33e7、`doctor` 0 errors/0 warnings（D4/D5/D6 包内 LLVM；D16 448 文件）、`hello` new/check/build/run exit 0。**release 实跑已验**：run `50455598540`（`505805c`）windows-full 绿（Windows full 153,096,900 B，digest `637d3533…`；linux-full 绿）但旧远端 `SHA256SUMS` 仅 full 行（114 B）→ 二改 `60d8a7d` 由 dev-latest 资产 digest 重建；run `50456358839`（`60d8a7d`）`linux-full`+`windows-full` **双绿**；dev-latest：新 Windows full **153,096,901 B**（digest `7ff1e2fc…`，06:51:31Z）、Linux full **173,710,789 B**（06:50:51Z）、**`SHA256SUMS` 324 B / 3 行**（deb+full+portable，与 digest 一致）、`SHA256SUMS-linux` 更新；`505805c` CI `50455598605` **success**、`fc24aa5` CI success；`9fd38e3`/`fcf432d`/`4e66088` CI 红均为 R15 迁移兼容修复前（`grammar_contract` 旧路径），已由 R15 修；`60d8a7d` CI 推送后触发。主线：**R15 `a22694e`**（GAP-03 第二刀 for-each 所有权收口 + `grammar_contract` 迁移兼容修复；`foreach_ownership.rs` 3 项；官方门 **1418/520.7s**；`1418 = 1413 + foreach 3 + 282 dap 1 + 283 test_cmd 1`；`precheck 619/1 ignored`、clippy 0）；R15 收口进行中；`9fd38e3` CI 红根因 `grammar_contract` 读旧 `workspace/.../05` 已由 R15 修复（独立 target 4/4）；Lead `4e66088`（ED-53）；`test_cmd` 20/20、`dap` 51、bin 62、全仓 **1418**（R15 门确认）；未并发全量门；只 `git add` 自己文件；证据 `docs/l6/repair-284-windows-full-release-and-sums-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 20）：2026-12-19 第 283 轮（项目 141/160；续期窗口 11/30；`lanc test --help`/`-h` + `lanc test`/Vec·String 缺口复核）**：`crates/lanc/src/test_runner.rs::run` 开头：`--help`/`-h` 打印用法（`--list`/`--filter`/`--exact`/`--jobs`/`--timeout`/`--retry`/`--shuffle`/`--fail-fast`/`<文件或目录>`）、逐项说明（默认值/范围）、`#[test]` 返回 i64 与断言/自动 handler 说明，exit 0（此前走未知选项分支 `错误：lanc test 暂不支持选项 --help` exit 2）；未知选项仍 exit 2 并点名；`crates/lanc/tests/test_cmd.rs` 新回归 `lanc_test_help_flag_prints_usage`（`--help`/`-h` 全选项/无 stderr/不报未知选项 + `--no-such-flag` exit 2）；`test_cmd` 19→**20**。缺口复核（R14 快照 `C:\tmp\man-origin-282`）：`lanc test` 剩余仍设计门（`String`/聚合断言 OQ-22；断言宏/参数化/跨文件 fixture；`loop {}` panic handler 依赖 `--timeout` 已文档化）；Vec/String 缺口：`vec_concat`/`vec_iter`/`str_split`/`str_replace` → `E-RESOLVE-UNDEFINED`；`65i64 as char` → `E-CAST-INVALID`；`char as i64` 通过；已存在清单见待修。**布局迁移（Lead 2026-12-19）**：设计文档/规划清单入项目仓；待修新路径 = `Man语言开发\规划清单\Man语言-待修清单.md`（旧 Desktop/`workspace` 镜像退役，不再复制回）；本轮起按新路径更新并随仓库提交。仓库 `target` 被主线 R15 全量门占用（`cargo test --quiet`；重建 lanc 报 `拒绝访问`）→ 按规则不杀主线进程，改用独立 `CARGO_TARGET_DIR=C:\tmp\target-283`：`fmt --check` 0、`test_cmd` 20/20（含新回归）；未并发全量门；未碰 R15 WIP（`l-hir/src/check.rs` 等）与 Lead 迁移 134 项 WIP；只 `git add` 自己 4 个文件；证据 `docs/l6/repair-283-lanc-test-help-and-gap-audit-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 19）：2026-12-19 第 282 轮（项目 140/160；续期窗口 10/30；核对 R14 GAP-03 字段级/部分 move 的 DAP 表现 + move 状态边界）**：无生产代码改动；核对基线：`git archive HEAD` @ `ddd33e7`（含 R14 `8555a55`、收口；不含 R15 WIP）→ `C:	mp\man-origin-282`，`cargo build -p lanc` 8.56s。探针（`Holder { s: String, n: i64 }`；`Pair { x: i64, y: String }`；`Outer { inner: Holder, z: i64 }`）：`let s = h.s; let n = h.n`（部分 move+Copy 读）、`let q = p.x; let t = p.y`、`let s2 = o.inner.s; let n2 = o.inner.n; let z = o.z`；运行期 2+7+3+2+2+5+9=**30**（exit 30）。DAP 实测：`h`=`Holder { s: "hi", n: 7 }`、`h.s`=`"hi"`、`h.n`=`7`、`s`=`"hi"`、`n`=`7`、`p`=`Pair { x: 3, y: "yo" }`、`p.x`=`3`、`p.y`=`"yo"`、`q`=`3`、`t`=`"yo"`、`o`=`Outer { inner: Holder { s: "ab", n: 5 }, z: 9 }`、`o.inner`=`Holder { s: "ab", n: 5 }`、`o.inner.s`=`"ab"`、`o.inner.n`=`5`、`z`=`9`、`s2`=`"ab"`、`n2`=`5`、`r`=`30`；Locals/子 ref：`h→s,n`、`p→x,y`、`o→inner,z`。**边界（如实）**：DAP 不跟踪 move/部分 move——移走字段仍按内存显示（与目标同值；不伪造 `<moved>`/清空），属观察用内存视图；编译期由 `E-USE-AFTER-MOVE`/`E-DROP-REF` 拒绝（本轮实测：二次用 `h.s`、部分后整体 `let h2 = h` → `E-USE-AFTER-MOVE`；`drop(h.s)` → `E-DROP-REF`；`h.s = string_from("ok")` 与 `h.n` 读通过），R14 `field_moves.rs`（3 项/7 边界）覆盖运行期/MIR。新端到端 `dap_field_partial_move_display`（18 组求值 + Locals 7 项 + 子 ref + exit 30）；`dap` 50→**51**、bin 单测 62 不变、全仓 1413→**1414** 预期；`dap` 51/51、`--bin lanc` 62/62、fmt 0；未并发全量门（协作规则）；证据 `docs/l6/repair-282-verify-r14-field-move-dap-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 18）：2026-12-19 第 281 轮（项目 139/160；续期窗口 9/30；核对 R13 修复的 DAP 表现：`&dyn Trait` 字段/枚举 payload + `Vec<&dyn Trait>` 元素方法）**：无生产代码改动；核对基线用 `git archive origin/main` 干净快照 `C:	mp\man-origin-281`（`fcb42ce`，含 R13 `741970f`、不含 R14 WIP）构建 lanc（11.1s）。实测探针（`trait Op`/`Add`；`Holder { d: &dyn Op, cb: &dyn Fn(i64) -> i64 }`；`enum W { D(&dyn Op), F(&dyn Fn(i64) -> i64), O(Option<&dyn Op>), U }`；`Vec<&dyn Op>`）：**全部编译/运行通过**（277 轮 ①② 已由 R13 修复；`v[0].run(5)` 不再误报 `E-DOUBLE-DROP`）；DAP：`hh`=`Holder { d: &dyn Op { data: 0x…, vtable: 0x… }, cb: &dyn Fn(i64) -> i64 { data, vtable } }`、`hh.d`/`hh.d.data`/`hh.d.vtable`/`hh.cb`；`wd`=`W::D(&dyn Op { data, vtable })`/`wd.0`/`wd.0.data`；`wf`=`W::F(&dyn Fn(...) { … })`/`wf.0`；`wo`=`W::O(Option<&dyn Op>::Some(&dyn Op { data, vtable }))`/`wo.0`/`wo.0.0`/`wo.0.0.data`；`v`=`Vec<&dyn Op> { ptr, len: 1, cap: 4, elems: [&dyn Op { data, vtable }] }`/`v[0]`/`v[0].data`/`v[0].vtable`；子 ref：`hh→d/cb`（→data/vtable）、`wd→0`、`wo→0`、`v→[0]`；`a`=4、`b`=5、`c`=10、`e`=7、`f`=8、`q`=13；运行期 exit 47。新端到端 `crates/lanc/tests/dap.rs::dap_dyn_storage_and_vec_methods`（25 组求值 + Locals 6 项 + 子 ref + 运行期 `4+5+10+7+8+13=47`）；`dap` 49→**50**、bin 单测 62 不变、全仓 1409→**1410** 预期；`dap` 50/50、`--bin lanc` 62/62、fmt 0（clippy：主线 R14 WIP 可能带 lint，如实记录）。**核对删除待修“修复 AI 277 发现”条**（主线已标 `[x]`；①② 已修并有 DAP 回归；③ `&dyn Fn` 字段/Vec 直接调用保留为“调用语法边界：先 `let cb = hh.cb`”）；payload 边界更正为“只剩不可命名的闭包值”；未碰主线 R14 WIP（GAP-03 字段 move + 门运行中）；证据 `docs/l6/repair-281-verify-r13-dyn-storage-dap-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 17）：2026-12-19 第 280 轮（项目 138/160；续期窗口 8/30；§18.8 安装验收复核 + Windows full/slim 包干净环境实测 + 发布缺口发现）**：无代码/脚本/workflow 改动。`docs/l7/acceptance-18.8.md` 更新（2026-12-19 复核：`§0.1` 实测/`§0.2` 产物 commit、15 条逐条状态、`§2` CI 矩阵、`§3` 结论与缺口）。干净 PATH（`C:\Windows\System32;C:\Windows`；`MAN_LLVM`/`MAN_HOME` 未设）实测：**full zip**（149,038,027 B/449 文件；manifest `commit=47dc7a0`，`kind=portable-zip-full`，`llvm_bundled=true`）`--version` 打印 LLVM 23.1.7、`doctor` D4/D5/D6 全走包内 `lib\man\llvm\bin` → **0 errors, 0 warnings**、`lanc new hello`+`--check`+`lanc build`（产出 `target\hello.exe`）+运行 **exit 0**；**slim portable**（922,473 B/7 文件；`commit=9ccf705`）`--version` 报 `LLVM 未找到…`、`doctor` D4/D5/D6 FAIL 带 `E-DOCTOR-LLVM`/`E-DOCTOR-LLD`/`E-DOCTOR-CLANG`+建议（**3 errors, 0 warnings**）、`--check` exit 0、`build` 报“跑不了 clang”；内容审计：full 449/slim 7/deb 11 条目均无 `编辑器/UI库/Pure/.git`；hash：portable=`SHA256SUMS`，full=`8dfcfb91…`/deb=`ce80dae4…`（= dev-latest asset digest，不在 `SHA256SUMS`）；full/slim manifest 每文件 sha256、`sbom.spdx.json` SPDX-2.3/MIT、LICENSE=MIT 在包内；deb：`man-lang_0.1.0_amd64.deb` 857,242 B，`usr/bin/lanc` ELF 2,069,448 B，control 无 Depends、说明 clang/ld.lld 为运行期依赖（slim 形态）；Inno：`ManLang-Setup-0.1.0-x64.exe` 2,772,637 B，`Source: dist\stage\*`（slim 6 文件，无 LLVM）。**新发现（交主线/后续）**：① Windows full 未进 `.github/workflows/release.yml`（只构建 Linux full；dev-latest 的 Windows full 仍 2026-12-12/manifest `47dc7a0`；当前 HEAD 的 full 不存在）；② 无 `dist/package-full.ps1`（Windows full 不可复现构建）；③ Inno/deb 为 slim，与 D53“对外默认 full 自包含”不一致；④ full manifest 有 `commit=47dc7a0` 但 `--version` 为 `commit unknown`（未烘 MAN_COMMIT）；⑤ `SHA256SUMS` 只列 portable zip。§18.8 结论：PASS #7（Linux arm64 runner：build+CLI；产物=§18.4b）、#8、#10、#13；PARTIAL #2/#12/#14/#15/#5/#1/#3/#16；SKIP #4（Windows arm64 无宿主）、#6（无 rpmbuild/Fedora）、#9（Android）、#11（无网络隔离）；WSL 未安装（`wsl.exe -l -v` 报未安装）、GitHub 资产下载本机受限（curl 连接重置）→ 干净 Linux full 端到端未做。未碰主线 R13 WIP；未并发全量门；证据 `docs/l6/repair-280-install-acceptance-audit-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 16）：2026-12-19 第 279 轮（项目 137/160；续期窗口 7/30；CI 矩阵接入 Linux arm64）**：`.github/workflows/ci.yml`：矩阵 `[windows-latest, ubuntu-latest, ubuntu-24.04-arm]`；arm64 复用 Linux 步骤（checkout v6.0.3 → Rust 1.100.1 → `apt` clang/lld/llvm → `cargo fmt --all --check` → `cargo build -p lanc` → Smoke (Linux)），Smoke 中 `lanc build`+`./target/hello` 仅 `RUNNER_ARCH != ARM64` 执行（arm64 打印跳过原因；`host_triple()` 仍 `x86_64-unknown-linux-gnu`，交叉 target 包 §18.4b 未交付 → arm64 宿主产物构建/运行记 §18.4b）；头注释同步当前矩阵/证据/OQ-U-01/arm64 边界（删“未在 GitHub 跑过/arm64 以后再说”过期描述）。实跑 run `50448348753`（提交 `47c70f1`）：`test (ubuntu-24.04-arm)` **success**（05:21:15→05:21:51，36s；Set up/checkout/Rust 1.100.1/LLVM+LLD/Format/Build lanc/Smoke(Linux) 全 success）、`test (ubuntu-latest)` success（39s，含 `lanc build`+运行）、`test (windows-latest)` 复核中（Windows oracle，与 arm64 改动无关）。待修 §3.2“CI 仍待”收口：① arm64 runner 已接入（build+CLI/check/emit-ir/fmt）；② Linux 全量测试按 OQ-U-01 不在 1.0（Windows oracle；Linux=build+CLI smoke；测试驱动移植=1.x）；③ Linux 宿主 release 构建由 `release.yml` `linux-full (ubuntu)` 覆盖（已有成功 run）；剩余 §18.4b arm64 宿主产物与 §18.8 实机项仍列对应条目。未改编译器/测试代码；未碰主线 R12 WIP；全仓测试数不变 1405（278 提交；CI 50447105407 success）；证据 `docs/l6/repair-279-ci-arm64-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 15）：2026-12-19 第 278 轮（项目 136/160；续期窗口 6/30；`&dyn Trait` 具体 trait 名）**：`crates/l-codegen-llvm/src/emit.rs`（仅 `debug_dyn_type_name`，仅 `-g` 调试类型、不改语义/IR）：`TyData::TraitObject { trait_id }` 与 `Ref{TraitObject}` 改用 `TypeTable::trait_name(trait_id)`（`trait_object(trait_id, name)` 早已登记）→ `dyn Op`/`&dyn Op`、`&dyn Named`；未登记 trait 名回退通用 `dyn Trait`/`&dyn Trait`（不伪造）；`DynFnObject` 保持 `&dyn Fn(...)`；`debug_synthetic_id`/`debug_pointer_type`（`*const &dyn Op` → `&dyn Op *`）自动跟随。实测（`-g`+DAP，程序含 `trait Op` 与 `trait Named`）：DWARF `d`=`&dyn Op`、`nm`=`&dyn Named`、`o`=`Option<&dyn Op>`；DAP `d`=`&dyn Op { data: 0x…, vtable: 0x… }`、`nm`=`&dyn Named { data: 0x…, vtable: 0x… }`（vtable 与 Op 不同，可区分）、`o`=`Option<&dyn Op>::Some(&dyn Op { data: 0x…, vtable: 0x… })`、`o.0`、子 ref（o→0→data/vtable、nm→data/vtable、hh→cb）；运行期 exit 49（a=4、b=5、c=10、z=nm.name()=30）。测试：`dap.rs` 新单测 `dyn_trait_aggregate_names`（`&dyn Op`/`&dyn Named` 合成结构体解析为 16B 聚合、data/vtable 偏移；`&dyn Op` 非指针；`pointee_type_of("&dyn Op *")`）；更新 `dap_closure_dyn_and_fat_refs`（`d` → `&dyn Op`）；重写 `dap_dyn_trait_param_and_closure_field`（加 `trait Named`/`nm`、`&dyn Op` vs `&dyn Named` 区分、exit 49）。`dap` 49 不变、bin 单测 61→**62**、全仓 1404→**1405** 预期；`dap` 49/49、`--bin lanc` 62/62、`cargo test -p l-codegen-llvm` 全过、fmt 0、`cargo clippy -p lanc -p l-codegen-llvm --all-targets -- -D warnings` 0；未并发全量门（协作规则）；证据 `docs/l6/repair-278-dyn-trait-names-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 14）：2026-12-19 第 277 轮（项目 135/160；续期窗口 5/30；枚举 payload 类型边界收窄 + `&dyn` 核心缺口发现）**：无生产代码改动。DAP 实测：`enum W` 的 `&str`/`[i64; 3]`/`fn(i64)->i64`/`Option<i64>`/`Vec<i64>`/`&dyn Fn(i64)->i64`/`&[i64]`/`*const &[i64]` payload 全部可显示/取路径/展开子 ref（`W::S("hi")`、`W::A([i64; 3] { … })`、`W::C(0x…)`、`W::O(Option<i64>::Some(5))`、`W::V(Vec<i64> { … })`、`W::F(&dyn Fn(i64) -> i64 { data, vtable })`、`W::R(&[i64] { … })`、`W::P(0x…)`；`wf.0.data`/`wr.0[1]`/`wp.0[2]`）；`&dyn Trait` 形参/局部、`Option<&dyn Op>`、`Holder { cb: &dyn Fn }` 字段 DAP 正常（`d`=`&dyn Trait { data, vtable }`、`o`=`Option<&dyn Op>::Some(&dyn Trait { … })`、`hh.cb`）。**修复 AI 277 发现（编译器核心，交主线，修复 AI 不碰 l-hir/l-mir/l-borrow）**：① `&dyn Trait` 出现在结构体字段/枚举 payload（含 `Option<&dyn Op>` payload）→ `E-TYPE-UNKNOWN：找不到 trait Op`（同文件已声明 trait+impl；形参/局部/`&dyn Fn` 字段与 payload 均正常）——字段/payload 类型解析未带 trait 表；② `Vec<&dyn Trait>`：`v[0].run(1)` 误报 `E-DOUBLE-DROP v`（`let r = v[0]; r.run(1)` 与 `vec_len(v)` 正常）；③ `&dyn Fn` 字段/Vec 元素调用 `hh.cb(2)`/`vh[0](2)` → `E-RESOLVE-NOT-CALLABLE 只能调用函数名`（先 `let cb = hh.cb`；调用语法边界）；`&fn_ptr as &dyn Fn` → `E-UNSUPPORTED`（设计）。边界收窄：payload 不可表示只剩不可命名闭包值 + 被编译器挡住的 `&dyn Trait` payload；`*p.f()`/函数调用从“仍没做”归“明确不做（观察用求值不执行调用）”。新端到端 `dap_enum_payload_types`（20 组求值 + 子 ref + exit 38）与 `dap_dyn_trait_param_and_closure_field`（11 组求值 + 子 ref + exit 19）；`dap` 47→**49**、bin 单测 61 不变、全仓 1399→**1401** 预期；`dap` 49/49、`--bin lanc` 61/61、fmt 0；clippy：`-p lanc --all-targets -D warnings` 当前被主线 R11 WIP `l-mir` 3 个 `too_many_arguments` 挡住（非我文件），加 `-A clippy::too_many_arguments` 后 0；未并发全量门（协作规则）；证据 `docs/l6/repair-277-enum-payload-and-dyn-boundaries-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 13）：2026-12-19 第 276 轮（项目 134/160；续期窗口 4/30；`&closure`/`&&dyn` 引用验证 + `next` return/多调用语义回归）**：无生产代码改动（`dap.rs`/`emit.rs` 未改）；核对并更正第 273/275 轮三处表述：① `let rg = &g; let _ = &rg` 后 `rg` 不进 DWARF 并非类型发射缺陷——`let _ = &rg` 不构成真实使用、MIR 无赋值（死变量省略）；实际使用（`let x = *rg`）后：`rg`=`closure fn(i64) -> i64 *`、`*rg`=闭包摘要/`rg.code`/`rg.env` 可读；`rgh = &h`（`&&dyn Fn`）与 `ph: *const &dyn Fn` 均=`&dyn Fn(i64) -> i64 *`、`*rgh`/`*ph` 胖指针摘要、`rgh.data`/`ph.data` 可读；`x`/`h2`/`h3` 值可见；② `next` 同一行多调用一次全部越过（`let x = inc(1i64) + inc(2i64)` → 下一行；原“逐个停在该行”不准确）；③ `next` 在 `return` 行：执行 return 后停在调用者**调用行**（返回地址行：`inc` 行 7→`wrap` 行 10 / `main` 行 13；`wrap` 行 10→`main` 行 14），再 `next` 到调用者下一行；`-g`/-O0 下 `return f(x)` 为 `call`+`ret`（反汇编确认，无尾调 `jmp`；`jmp` 链/优化尾调不识别，DAP 只用 `-g` -O0）。新端到端 `dap_closure_refs_and_dyn_ptr`（15 组求值 + Locals + exit 62）与 `dap_next_at_return_and_multicall`（9 次 next 的 (行,reason) 序列 + 参数/值验证 + exit 11）；`dap` 45→**47**、bin 单测 61 不变、全仓 1394→**1396** 预期；`dap` 47/47、`--bin lanc` 61/61、fmt 0、`cargo clippy -p lanc --all-targets -- -D warnings` 0；未并发全量门（协作规则）；证据 `docs/l6/repair-276-dap-refs-and-return-call-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 12）：2026-12-19 第 275 轮（项目 133/160；续期窗口 3/30；`-g` 调试类型补齐：闭包 / `&dyn Trait` / `&dyn Fn` / 指向胖引用）**：`crates/l-codegen-llvm/src/emit.rs`（仅 `debug_*`）：`debug_fn_sig` 拆出（`(p1, p2) -> ret`）；`debug_dyn_type_name`（`TraitObject`→`dyn Trait`/`&dyn Trait` 通用名；`DynFnObject`→`dyn Fn(...)`/`&dyn Fn(...)` 带签名）；`debug_closure_type_name`（`closure fn(...) -> ...`）；`debug_type_name` 先查 dyn + 新增 `Closure`/`Tuple`；`debug_synthetic_id` 为 dyn/&dyn 发 16 字节合成结构体 `{data: void*, vtable: void*}`；`debug_type_id` 为 `Closure` 发 `closure fn(...) -> ... { code, env: (T1, ...) }`（按 layout 的 env 偏移，`debug_aggregate_with_offsets`）、`Tuple` 发 `(T1, T2)`；`debug_pointer_type` 支持 `Closure` 与指向胖引用（`Ref{Slice|Str|TraitObject|DynFnObject}` → `&[T] *`/`&str *`/`&dyn Fn(...) *`）。DAP 复用聚合/子 ref 机制（`dap.rs` 未改）；新端到端 `dap_closure_dyn_and_fat_refs`（`g`=`closure fn(i64) -> i64 { code: 0x…, env: (i64) { 0: 7 } }`、`g.code`/`g.env`/`g.env.0`；`d`=`&dyn Trait { data, vtable }`、`h`=`&dyn Fn(i64) -> i64 { data, vtable }`、`vh`=`Vec<&dyn Fn(i64) -> i64>` + `[0]` 子 ref；`ps`=`&[i64] *`/`*ps`/`(*ps)[1]`/`ps.len`；`pstr`=`&str *`/`*pstr`/`(*pstr).len`；`*d`/`*g` 报不是指针；exit 37）。`dap` 44→**45**、bin 单测 61 不变、全仓 1390→**1391** 预期；`dap` 45/45、`--bin lanc` 61/61、`cargo test -p l-codegen-llvm` 全过、fmt 0、`cargo clippy -p lanc -p l-codegen-llvm --all-targets -- -D warnings` 0；未并发全量门（协作规则）；证据 `docs/l6/repair-275-dwarf-closure-dyn-2026-12-19.md`；**仍未表示**：`&dyn Trait` 无具体 trait 名、`&closure`/`&&dyn` 局部未入 DWARF、`*const &dyn` 未单独测。
>
> **最近更新（修复 AI · 待修专项 11）：2026-12-19 第 274 轮（项目 132/160；续期窗口 2/30；`-g` 调试类型补齐：fn 指针 + 指向数组的引用/指针）**：`crates/l-codegen-llvm/src/emit.rs`（仅 `debug_*`，不改语义/IR 生成）：`debug_pointer_type` 新增 `TyData::Array`→`DebugPtrBase::Type`（`[T; N] *`）与 `TyData::Fn`（`fn(...) *`）；`debug_type_name` 新增 `TyData::Fn`→`debug_fn_type_name`（`fn(p1, p2) -> ret`；`()` 返回省略箭头）；`debug_type_id` 新增 `TyData::Fn` 分支发同名 8 字节合成结构体（成员 `code`，使 `Vec<fn>`/数组/payload 递归可表示）。`crates/lanc/src/dap.rs`：`is_fn_ptr_type`（`fn(` 前缀）→ `var_size`/`format_scalar` 按 8 字节地址；`parse_struct_types` 跳过 fn 合成体（不做聚合展开）；`eval_path` 下标前对指向数组/`Vec`/切片的指针/引用自动解一层（`r[2]`/`pr[1]`/`(*r)[2]`）。测试：单测 `fn_pointer_type_helpers`；更新 `dap_edge_element_types_verified`（`Vec<fn(i64) -> i64>` 地址元素、`vf[0]`、`Weird::Fn(0x…)`、`w2.0`、payload 子 ref `0`）；新端到端 `dap_fn_pointers_and_array_refs`（fn 指针/`&fn`/`Vec<fn>`/payload fn/`[i64; 3] *` 引用·指针；exit 8）与 `dap_arrays_of_enums_and_containers`（`[Color; 3]`/`[Msg; 2]`/`[Option<i64>; 2]`/`[&str; 2]`/`[String; 2]`；exit 42）。`dap` 42→**44**、bin 单测 60→**61**、全仓 1384→**1387** 预期；`dap` 44/44、`--bin lanc` 61/61、`cargo test -p l-codegen-llvm` 全过、fmt 0、`cargo clippy -p lanc -p l-codegen-llvm --all-targets -- -D warnings` 0；未并发全量门（协作规则）；证据 `docs/l6/repair-274-dwarf-fnptr-arrayptr-2026-12-19.md`；**仍未表示**：闭包值（16B `{code,env}`）/`&dyn Trait`·`&dyn Fn`（16B 胖指针）/`*const &[T]`（仍 `void *`/`T`，不伪造）。
>
> **最近更新（修复 AI · 待修专项 10）：2026-12-19 第 273 轮（项目 131/160；续期窗口 1/30；DAP `next` 越过调用）**：`dap.rs`：新增 `call_return_offset`/`x86_call_len(bytes,pos)`（`E8 rel32`；`FF /2`、`FF /3`；REX `0x40..=0x4F`、`66`/`67`、段前缀；SIB/disp8/disp32；`FF /4`=jmp 等非调用返回 None）并把 `call_return` 改为读 12/8 字节 + `call_return_offset`；`on_single_step`：StepState 单步到 `call` 指令时不进 callee，改在返回地址下临时断点（保留 StepState，TF 关）；`on_breakpoint` 临时断点命中：若返回地址仍在 `step.from_line` 同一源码行 → 不报停，TF 开继续单步到行变化；`resume` 两处 Next 分支设置 StepState 再下临时断点并在返回地址已有用户断点时跳过临时断点。新单测 `dap::tests::decodes_call_instruction_lengths`（22 断言：E8/FF /2/SIB/REX/多前缀/非调用/缺字节）+ 端到端 `crates/lanc/tests/dap.rs::dap_next_steps_over_indirect_calls`（fn 指针 `f(5)`、直接 `double(2)`、`&dyn Trait` `d.run(4)`、闭包 `g(2)`、`&dyn Fn` `h(4)`；next 均停在下一行 reason=step；evaluate 验证 a=10/q=4/b=7/c=9/e=11；exit 41）。**新发现（记入待修）**：`Add(3i64)` 行 23 + `h(3i64)` 行 33 → DWARF 行表 `0x…1287` 映射 line 23（回跳）→ `next` 从 33 跳到 23；IR `call i64 3, !dbg !line33` 正确；最小复现 `let o = Add(3i64); let z = take(3i64)`（`store i64 3` line 10 + `call @take(i64 3) !dbg !line11`，行表 0x…105c 映射 line 10）；触发矩阵：仅结构体字面量字段同值字面量在前触发；根因 LLVM 常量物化调试位置（GAP-24；核心区留主线/后续）；DAP 不做补偿；测试用 `h(4i64)` 规避。`dap` 41→**42**、bin 单测 59→**60**、全仓 1379→**1381** 预期；定向 `dap` 42/42、`--bin lanc` 60/60、fmt 0、`cargo clippy -p lanc --all-targets -- -D warnings` 0；未并发全量门（协作规则）；主线 R6 收口 `364dc48`（R7 WIP=const 断言）；证据 `docs/l6/repair-273-dap-next-over-calls-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 9·收口）：2026-12-19 第 272 轮（项目 130/130；目标 30/30；DAP 切片/载荷边界验证 + 收口审计）**：`crates/lanc/tests/dap.rs` 新端到端 `dap_edge_element_types_verified`（`Vec<&[i64]>` 摘要/子 ref 嵌套展开/`vs[0][1]`=2/`vs[0].len`=3；枚举 payload 切片 `Weird::Slice(&[i64] { … })`、`w.0[1]`=2、子 ref 链 w→0→[0]；fn 指针元素/载荷：`Vec<fn(i64)->i64>` 因 `-g` DWARF 类型名为 `T` 显示 `Vec<T>`、无 elems/子项、`vf[0]` 报「元素类型 `T` 暂不支持下标求值」，payload 为 fn 指针只显示 `Weird::Fn`、无子 ref、`w2.0` 报「不是聚合/序列」——不伪造；运行期 exit 6）。待修清单清理：⑦–⑩ 从 `lanc test` 条目归位到“待修专项”记录、修掉多余“。。。。”；`lanc test` 条目区分“需设计（String/聚合断言，OQ-22）”、明确“断言宏/参数化/跨文件 fixture：v1 无宏（D88 宏=L10 非目标）/设计门 → 不在 v1 待修”；DAP 剩余项收窄（切片已验证；fn 指针根因在 `l-codegen-llvm` DWARF 类型发射，核心区留主线/后续）；DAP 条 41/41、bin 59；新增收口审计 `docs/l6/repair-final-audit-2026-12-19.md`（264–272 共 9 轮交付/CI/剩余/协作与诚实记录）；全仓 1375→**1376** 预期；定向 `dap` 41/41、`--bin lanc` 59/59、fmt 0、`cargo clippy -p lanc --all-targets -- -D warnings` 0；未并发全量门（协作规则）；**修复 AI 额度 130/130 用尽，自动轮次收口**。
>
> **最近更新（修复 AI · 待修专项 8）：2026-12-19 第 271 轮（项目 129/130；目标 29/30；DAP 位运算 + 深路径验证）**：`dap.rs`：tokenizer 双字符 `<<`/`>>`、单字符 `& | ^`；parser 新增 `parse_bitand→parse_bitxor→parse_shift`、`|` 并入 `parse_cmp`（优先级与 Man parser 一致：`||`(1)<`&&`(2)<比较/`|`(3)<`&`(4)<`^`(5)<`<< >>`(7)<`+ -`(8)<`* / %`(9)<`as`<一元）；`eval_ast` 新 `& | ^ << >>` 臂（整数、`checked_shl/shr`、移位量 0..=127、负数补码/算术右移、非整数/越界错误）；`EvalExpr` 注释更新。验证（实测已支持→补回归锁定）：`Vec<*const *const i64>` → `Vec<i64 * *>`、摘要/子项 `elems: [内层地址]`、`vpp[0]`(外层)/`*vpp[0]`(内层)/`**vpp[0]`=7；嵌套枚举 payload `Outer::Wrap(Inner::A(9))`、`o.0`、`o.0.0`=9、`o2.0`=`Inner::B`、`o2.0.0` 报 `Inner` 无字段 0；`h.msg.0`=5、`h.p.x`=3、`vp[1].x`=30、`vv[0][0].y`=60；子 ref 链 o→0→0、o2→0、h→p→x,y、h→msg→0、vpp→[0]、vv→[0]→[0]→x,y。新单测 `dap::tests::evaluates_bitwise_operators`（约 30 断言）+ 端到端 `dap_evaluates_bitwise_operators`（18 成功 + 8 错误含 `'a' + 1` 仍拒绝 + exit 269）与 `dap_nested_payload_and_pointer_vecs`（13 求值 + 指针链 + 嵌套 payload + 7 组子 ref + exit 43）；`dap` 38→**40**、bin 单测 58→**59**、全仓 1369→**1372** 预期（主线 R5 合并后为准）；定向 `dap` 40/40（9.47s）、`--bin lanc` 59/59、fmt 0、`cargo clippy -p lanc --all-targets -- -D warnings` 0；只改 `dap.rs`/`tests/dap.rs`/证据/待修镜像（未碰主线 R5 WIP）；未并发全量门（协作规则）；证据 `docs/l6/repair-271-dap-bitwise-and-deep-paths-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 7）：2026-12-19 第 270 轮（项目 128/130；目标 28/30；DAP `Vec`/`&[T]` 展开上限 8→32）**：`dap.rs`：`aggregate_variables` 的 `Vec<T>`/`&[T]` 元素块 `show = min(len, 32)`（原 8）；`if ptr != 0` 块后、`(Some(ptr), Some(len), Some(elem_size))` 内追加：`len > show` 时 push 占位子项 `... ({len} total)`（value/type 空、variablesReference 0），与固定数组占位同形；摘要 `elems:` 仍 `format_vec_elements` 前 8 + `, ... (N total)`（括号外）；嵌套 `Vec<Vec<T>>` 各层同规则；模块文档/注释同步（“明确没做”改为“展开超过 32（前 32+占位；`evaluate v[i]`）”；去掉“寄存器求值”已做字样维持 268 更新）。新端到端 `crates/lanc/tests/dap.rs::dap_expands_vec_beyond_eight`：`v: Vec<i64>` 40 个（`i*2`）、`pts: Vec<Point>` 40 个、`outer: Vec<Vec<i64>>` 3×12、`arr:[i64;12]`+`sl:&[i64]`；断点按源码 `return n` 动态定位；11 求值（`v.len`/`pts.len`/`outer.len` 为 u64、`v[35]`=70、`v[39]`=78、`pts[35].y`=36、`pts[39].x`=39、`outer[0][9]`=9、`outer[1][11]`=11、`outer[2][0]`=0、`sl[11]`=5）；摘要 `v`=`elems: [0, 2, 4, 6, 8, 10, 12, 14], ... (40 total)`、`outer` 含 `... (12 total)`；展开 `v` `[0]`..`[31]`（含 `[8]`/`[31]`=62、无 `[32]`、占位 `... (40 total)`）；展开 `pts` `[31]`=`Point { x: 31, y: 32 }`、子 ref→`x=31,y=32`；展开 `outer` `[0]`..`[2]`、`outer[0]` 子 ref→内层 `[0]`..`[11]`（`[9]`=9、无 `[12]`、无占位）；展开 `sl` `[0]`..`[11]`（`[11]`=5）；运行期 `exitCode` 154（70+36+5+40+3）；`dap` 37→**38**、bin 单测 58 不变、全仓 1365→**1366** 预期（主线 R4 合并后为准）；定向 `dap` 38/38、`--bin lanc` 58/58、fmt 0、`cargo clippy -p lanc --all-targets -- -D warnings` 0；主线 R4 WIP 期间等其可编译后构建/测试（未碰其文件）；未并发全量门（协作规则）；证据 `docs/l6/repair-270-dap-vec-expansion-32-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 6）：2026-12-19 第 269 轮（项目 127/130；目标 27/30；DAP 固定数组 >32 字段/下标）**：`dap.rs`：新增 `array_elem_of`（`[T; N]` → 元素类型，支持嵌套）；`eval_path` 固定数组分支不再查 DWARF 合成字段（仅前 32），改为 `基址 + idx × 元素大小` 直读（大小取 `var_size`/聚合 size/枚举 size；支持标量/指针/结构体/String/枚举/嵌套数组；`b[35].x`、`c[19][1]` 链式继续；越界报 `越界（数组长度 N）`）；`aggregate_variables` 在既有 0..31 字段后补出 `32..min(N,128)-1` 合成字段（值格式同 0..31；结构体/枚举带子 ref），`N>128` 追加 `... (N total)` 占位；摘要仍前 32 + `... (N total)`；模块文档同步（去掉已做“寄存器求值”字样、更新 >32 数组限制）。更新既有 `dap_shows_large_array_locals`（`a[32]`=7、`a[39]`=7、`a[40]`→越界、展开 0..39 无占位；摘要仍 `... (40 total)`）；新端到端 `dap_expands_large_arrays_beyond_32`（`a:[i64;40]`/`b:[Point;40]`/`c:[[i64;2];20]`/`d:[i64;140]`；17 求值 + 2 摘要 + 4 越界 + 展开 `b[39]` 子 ref→`x=39,y=40` + `d` 0..127 + `... (140 total)` 占位 + 运行为 7+35+4+9=55）；单测 `array_type_name_helpers`；`dap` 36→**37**、bin 单测 57→**58**、全仓 1358→**1360** 预期（主线 R3 合并后为准）；定向 `dap` 37/37、`--bin lanc` 58/58、fmt 0、`cargo clippy -p lanc --all-targets -- -D warnings` 0；主线 R3 WIP 期间先等其可编译（未碰其文件）；未并发全量门（协作规则）；证据 `docs/l6/repair-269-dap-large-arrays-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 5）：2026-12-19 第 268 轮（项目 126/130；目标 26/30；DAP `evaluate` 寄存器求值 `$rax` 等）**：`dap.rs`：`EvalExpr::Reg(String)`、`EvalTok::Reg(String)`（tokenizer 处理 `$` + 名字，大小写规范小写；`$` 后无名字报错）、`parse_primary` 支持 `$reg`、`eval_ast` 加 `regs: &BTreeMap<String,u64>` 参数（`Reg` → `EvalValue::Int(v as i128)`）、旧 `eval_expression` 保持无寄存器上下文（`$reg` → 未知寄存器）、新 `eval_expression_regs`（顶层 `$reg` 直接返回 `0x{:016x}`/u64，与 Registers 面板同格式；其余走既有 cast 类型提示与值格式化）；evaluate 兜底分支从 `Debugger::register_values()`（17 个：rip/rsp/rbp/rax/rbx/rcx/rdx/rsi/rdi/r8..r15，与 `register_variables` 同源；`stop_tid` 取 `GetThreadContext`）构造表后调用；`register_variables` 改为复用 `register_values`（面板行为不变）。语义：`$rax`=面板 `0x…`/u64；`$RAX`/`$Rax` 大小写不敏感；`$rax + 1`、`1 + $rax`、`$rax * 2`、`$rax + x`、`$rbx - $rax`、`$rsp - $rsp`、`$rax == $rax`、`$rsp as u64/i64`、`$rip as u64`、`$r8 as u64/i64/u8`、`$rax as i64/u8/f64/f32`；错误：`未知寄存器：$foo（可用：…）`、`` `$` 后需要寄存器名 ``、`as char`/`as bool` 沿用 267 白名单错误、语法错误。新单测 `dap::tests::evaluates_registers_and_register_expressions`（约 50 断言）+ 端到端 `crates/lanc/tests/dap.rs::dap_evaluates_registers`（真实 `-g` + 断点 + Registers 面板 17 寄存器逐一比对 + 14 表达式 + 5 错误）；`dap` 35→**36**、bin 单测 56→**57**、全仓 1353→**1355** 预期；定向 `dap` 36/36（10.45s）、`--bin lanc` 57/57；fmt 0；`cargo clippy -p lanc --all-targets -- -D warnings` 0；只改 `crates/lanc/src/dap.rs`/`crates/lanc/tests/dap.rs`/证据/待修镜像（未碰主线 core WIP）；未并发全量门（协作规则）；证据 `docs/l6/repair-268-dap-evaluate-registers-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 4）：2026-12-19 第 267 轮（项目 125/130；目标 25/30；DAP `evaluate` 的 `as` 转换）**：`dap.rs` 的 `EvalExpr` 加 `Cast(Box<EvalExpr>, String)`、`EvalTok::As`（tokenizer 把关键字 `as` 识别为转换符）、`parse_mul → parse_cast → parse_unary`（与 Man parser 同优先级：`as` 紧于 `* / %`、松于一元；可链式 `x as u8 as u16`）、`eval_cast` + `int_target_meta`/`wrap_int_target`/`float_to_int_target`（整数低 N 位截断+符号扩展；浮点→整数向零截断、越界饱和、NaN→0；`f32` 经 f32 往返）；目标仅 `i8/i16/i32/i64/isize/u8/u16/u32/u64/usize/f32/f64`；`as char`/`as bool`/未知目标/指针目标明确报错；`bool`/`char`→浮点报「不能 `as` 成浮点」（Man 白名单只允许 bool/char→整数）；顶层 `as T` 按目标类型报告（`c as i64`→i64 65、`x as u8`→u8 44、`neg as u32`→4294967295、`f as f32`→f32 3.9、`0.1 as f32`→0.1），`f32` 按最短表示显示；`c as i64 + 1`→66、`2 * 3 as i64`→6、`-(c as i64)`→-65；新单测 `dap::tests::evaluates_as_casts`（~60 断言）+ 端到端 `crates/lanc/tests/dap.rs::dap_evaluates_as_casts`（真实 `-g` + DAP 断点 + evaluate：27 成功 + 7 错误；`x=300/neg=-1/c='A'/e='é'/flag/off/f=3.9`）；`dap` 34→**35**、bin 单测 55→**56**、全仓 1348→**1350** 预期；`cargo test -p lanc --test dap` 35/35、`--bin lanc` 56/56；fmt 0；`cargo clippy -p lanc --all-targets -- -D warnings -A clippy::too-many-arguments` 0（该 `-A` 仅因主线 WIP `l-mir` 的 too_many_arguments；全仓 clippy 待主线）；**主动避开主线 core WIP**（只改 `dap.rs`/`tests/dap.rs`，未碰 `l-mir`/`l-hir`/`const_static*`/docs/l9.5）；未并发全量门（协作规则）；证据 `docs/l6/repair-267-dap-evaluate-as-casts-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 3）：2026-12-19 第 266 轮（项目 124/130；目标 24/30；认领修复 GL-11a 首刀遗留三项）**：① **二元/一元纯字面量期望类型传播**：`check.rs` 新增 `is_int_lit_expr`/`is_float_lit_expr`（无后缀/无变量/无调用），`Binary` 推断开头若 `expected` 为整数（或浮点）且两侧纯字面量 → 两侧按 `Some(expected)` 落位；`let x: i64 = 2 + 3`→5、`-1 + 2`→1、`(2 + 3) * 4`→20、`let f: f32 = 1.0 + 2.0`→3、`let x: u8 = 3 + 4`→7、`let h: i64 = 1 << 4`→16；带后缀/含变量（`2i32 + 3`、`1.0f64 + 2.0`、`2 + n`、`n + 2`、`N + 1`）行为不变；② **`const`/`static` 初值 `infer` 返回 `None` 不再静默跳过**：`fallback_init_mismatch`（infer 期间已有诊断则不重复；整数 0 对 `Ptr`/`Atomic`/`Float` 零初始化仍放行；否则按字面量默认类型 `expect` / 通用 `E-TYPE-MISMATCH`）→ `static B: bool = 0`、`const B: bool = 0`（未读/读取）、`static X: i64 = "s"` 全报 `E-TYPE-MISMATCH` 且无 lower 级联；`static mut PTR: *mut u8 = 0`/`f64 = 0`/`const P: *mut u8 = 0` 仍通过、`= 1` 报错；③ **未读 `const` 初值声明处校验常量性**：`lower_with_opts` 对所有 `const` 调 `eval_const_expr`（含未读）→ `const N: i64 = foo()`、`2i64 + 3i64`、循环引用未读也 `E-UNSUPPORTED`；`bad_consts` 让读取路径不重复报同一诊断；`const N: i64 = 2 + 3` 不再 `E-TYPE-MISMATCH`，一致报「暂不支持算术/位运算常量表达式」（`const` 算术/负号/转换等仍属主线 GL-11a §6.2 继续项）；④ 新独立测试文件 `crates/lanc/tests/const_static_repair.rs`（5 测试：运行值/后缀与混合/None 兜底/未读校验与去重/零初始化）；既有 `const_static` 6/6；`checks` 363+1 ignored；全仓 1343→**1348** 预期；⑤ 仅改 `crates/l-hir/src/check.rs`、`crates/l-mir/src/lower.rs`、新测试、证据、待修镜像；未并发全量门（协作规则）；证据 `docs/l6/repair-266-gl11a-const-static-leftovers-2026-12-19.md`。
>
> **最近更新（修复 AI · 待修专项 2）：2026-12-19 第 265 轮（项目 123/130；目标 23/30；`lanc test --retry <N>`）**：`lanc test` 新增 `--retry <N>`（1..=20；默认 1 = 不重试）——失败测试（含编译失败/超时/非 0 退出/断言失败 `exit 9`）在 worker 内串行重跑，最多 N 次尝试；通过即止；只有最终仍失败才计失败/触发 `--fail-fast`；重试后通过/最终失败打印 `(after N attempts)`，摘要追加 `(retried K test(s), M extra attempt(s))`；`--retry=3` 等价；`--list` 不重试；`--jobs`/`--shuffle`/`--filter`/`--exact`/`--fail-fast`/`--timeout` 兼容；`--retry 0`/非数字/缺值/`--retry=` → exit 2；`--help` 列出。新回归 `test_cmd.rs::lanc_test_retry_reruns_failed_tests`（10 组断言：3 次重试失败/`=` 等价/默认不重试/全通过不重试/fail-fast 最终失败才停+skipped/list 不重试/jobs 并行/断言 exit 9 重试/非法值 exit 2/help）；`test_cmd` 18→**19**、全仓 1336→**1337**；定向 `test_cmd` 19/19、`cargo clippy -p lanc --all-targets -D warnings` 0、`fmt --check` 0；未并发跑全量门（协作规则）；不碰主线热点；证据 `docs/l6/repair-265-lanc-test-retry-2026-12-19.md`；仅改 `crates/lanc/src/test_runner.rs`、`crates/lanc/src/cli.rs`（1 行 help）、`crates/lanc/tests/test_cmd.rs`、证据、待修清单镜像。
>
> **最近更新：2026-12-18 第 263 轮（项目 121/130；目标第 21/30；**`vec_contains`/`vec_position` 只读线性查找**）**：① `vec_contains(v, x) -> bool` 查是否存在等于 `x` 的元素；`vec_position(v, x) -> i64` 返回**首个**等于 `x` 的下标（重复元素返回首个；未找到 `-1`）；两者**只读** `v`（可读不可变 Vec；`&v` 活跃时查找不冲突；CS 内允许；不分配/不析构/无回调）；元素仅**整数/`bool`/`char`/`&str`**（`&str` 按内容 `@__man_str_eq`，`&mut str` 元素同；查找值 `&str`/`&mut str`/`&String`/`&mut String` 隐式转 `&str`）；`f64`/String/结构体/枚举等 `E-UNSUPPORTED`“`vec_contains` 只支持整数/`bool`/`char`/`&str` 元素，`Vec<T>` 不支持”（help）；查找值类型不符 `E-TYPE-MISMATCH`（“vec_contains 的查找值需要 `i64`，却得到 `i32`”；“需要 `&str`，却得到 `i64`”）；首参非 Vec → “第一个参数必须是 `Vec<T>`”；元数 2；② 运行 `r=11111 c1=true p1=1 p3=-1`（`Vec<i64>` `[10,20,30,20]`：contains 20=true/99=false、position 20=1（首个）/30=2/99=-1；空不可变 Vec false/-1；`Vec<bool>` `[true,false]`；`Vec<char>` `[a,é,z]`；`Vec<&str>` `[pear,apple,fig,apple]` contains fig=true、position apple=1、kiwi false/-1；`&String` 查找值）；只读性：`&Vec` 活跃可查、CS 内可查（编译通过）；负例 7 例；③ 实现：hir.rs VecBuiltin 加 Contains/Position；resolve.rs；check.rs 共享臂（元数 2；首参 Vec<T>；元素白名单 Int|Bool|Char|Ref<Str>；&str 查找值 infer+coerce+is_str_ref_like/mismatch；其它 expect；返回 bool/i64）；mir.rs VecContains/VecPosition{vec,value,elem,ret}；lower.rs；emit.rs：need_eq 扫描为 VecContains/VecPosition{&str} 置位；sets contains/positions + 扫描；helper `@__man_vec_contains_<id>(ptr %v, {ty} %x) -> i1` 与 `@__man_vec_position_<id>(ptr %v, {ty} %x) -> i64`（entry 读 len/datap；&str 预取 %xd/%xl；loop %i phi；body load %val；标量 icmp eq {ty} %val, %x、&str @__man_str_eq；found true/ret %i；miss false/-1）；codegen 臂（i1/i64）；l-borrow check_place_read(..., Shared, ...) + check_read_operand；只读列表+collect_refs 加 value；move_check check_place+check_operand；dce mark_place_read+mark_operand、纯 operand_is_pure(value)；print；verify；13（263 段）/10/手册；无新码/无 EBNF 变更；④ 新回归 `vec_contains_position_run_and_borrow`（运行 r=11111 c1=true p1=1 p3=-1 + 2 只读/CS 编译 + 7 负例）；既有 362 checks 全过；checks 362→**363**、全仓 1335→**1336**；dap 34、bin 55、test_cmd 18、conformance 13 不变；诊断码 99 不变；门一次通过 395.0s；报告/CI 见 21 §249；Gate-L 未过、无发布）**。历史：第 262 轮 DAP char 求值（1335）、第 261 轮 `vec_sort`（1334）、第 260 轮 `vec_retain`/`vec_swap_remove` + `&mut v[i]` 更正（1333）、第 259 轮 `str_trim`/`str_rfind`/`&mut str` 读重借（1331）、第 258 轮 `Vec` 原地编辑（1330）、第 257 轮 `String` 编辑内建（1329）、第 256 轮 `match` 字面量模式（1328）、第 255 轮 `str` 谓词/查找（1327）、第 254 轮 DAP 浮点表达式（1326）、第 253 轮 `String` 字符/截断/缩容（1324）、第 252 轮 `String` 容量/清空（1323）、第 251 轮 `&mut [T]` 可变切片（1322）、第 250 轮 `String` 直接切片 + 借用洞修复（1321）、第 249 轮 DAP 链式解引用表达式（1320）、第 248 轮 `char` 排序 + `--fail-fast`（1319）、第 247 轮 `@{}` 接受 `&str`/`&mut str`（1317）、第 246 轮 `&str` 排序比较（1316）、第 245 轮 `vec_try_reserve`（1315）、第 244 轮 `&str` 切片 + UTF-8 边界（1314）、第 243 轮数组/`&[T;N]`/`&[T]`/`&mut [T]` 切片 + DCE 读基修复（1313）、第 242 轮 100 轮收口审计（100/100 用尽→停止）、第 241 轮引用链切片/下标（1312）、第 240 轮 `assert_eq`/`assert_ne` `&str` 内容断言（1311）、第 239 轮 `&str` 内容 `==` + 胖引用 `==` 拒绝（1309），见 `docs/l6/`、21 §184–§249。
> **第 162 轮（历史，按用户“先修复待修清单里的任务”推进 §3.2）：① `dist/package.sh` 在 Linux 真跑——QEMU+Alpine 里最小仓库树 + HEAD 的 musl `lanc`，`SKIP_BUILD=1 sh dist/package.sh`，**28/28 断言 PASS**（tarball/SHA256SUMS/manifest `jq`/解包/`bin/lanc` 可执行/`--version`/`--check`/`install.sh` 可执行 + **`install.sh --prefix` 安装→运行→`--uninstall` 全链路**）；修 `package.sh` 未保证 `bin/lanc` 可执行（加 `chmod 755`）；踩坑：Windows 工作树 `dist/package.sh` 是 CRLF（真实 Linux clone 是 LF），脚本按 LF 归一化；PS5.1 无 BOM UTF-8 脚本中文注释吞行（脚本改 BOM）；证据 `docs/l7/linux-package-sh-smoke-2026-12-15.md`。② `lanc dap` **标量局部变量/参数**：`-g` 发 `DILocalVariable`/`DIBasicType` + `llvm.dbg.declare`（只标量），DAP `scopes`→Locals(ref=2) 读 `DW_OP_fbreg`，可见性按声明行；顺手修 `parse_functions` 函数名被变量名覆盖；证据 `docs/l6/dap-locals-2026-12-15.md`；端到端 DAP 测试（a=3,b=4,c=7 → next → d=14，约 5s）；仍缺聚合变量/evaluate/词法块隐藏/pause/多帧/跨平台。③ L7d 剩余核对闭环（aarch64/riscv QEMU、thumbv8m/wasm32、UEFI OVMF、Linux 宿主+安装+打包）；剩 Linux 全量测试/构建。④ GAP-24 记为 🟡 部分（第 162 轮）；1196→**1201** 测试、诊断码 99 不变。下一步：待修清单余项（DAP 余下/CI/VM/UEFI/Linux 全量）或续期后 Gate-L（剩余 P0 GAP-03/07/25）**
> **对外状态（2026-12-15 写死；D88 校准）**：语言**尚未对外公布、无公开版本、无公开用户**；文档里的“1.0”是**当前开发/内部验收名**（Gate-L 验收对象），**不是已发布版本**；**当前开发即 1.0 本体，不另设“1.0 冻结/1.0 后版本”**；对外只能写“开发中/Gate-L 未过/未发布”。**后续补足**（泛型/GL-04b、Drop 剩余/GL-04a、并发/GL-04c、Cap 撤销/GL-04d、包可见性/GL-04e、host std/GL-08 属 Gate-L；**NLL、系统服务 std/async 已按 D88 进当前 1.0 GL-11**；宏/L10/应用/UI/通用宏/C++ ABI/动态加载不纳入系统核心）集中表见 17 章 §3.7.1。
> **交接状态（2026-12-18 第 263 轮；**续期 100→130；第 263 轮 = 121/130；目标 21/30；自动轮次运行中（剩 9 轮：264–272）**）：代码基线见 `status/manifest.json`（`commit` 字段 = 第 263 轮代码提交；`vec_contains`/`vec_position`），`check.cmd` exit 0 / **1336** 条测试 / 99 诊断码；**CI 矩阵全绿（220 首次红→修复后绿）+ Rust 1.100.1 固定；release 完整 LLVM 23.1.7 + 严格 Sanity 成功；见 ci-runs-2026-12-16.md §3.34–§3.73**；2026-12-18 用户“继续。直接开30轮。每轮结束后自动下一轮”续期 100→130 并解除停止；第 263 轮 = 121/130；100 轮审计 `docs/l9.5/final-audit-2026-12-18-100.md`；Gate-L 按 D88 追加 **GL-11 系统级语言补齐（当前 1.0 必过）**（GAP-01/02/18 已关闭；GAP-03 部分、GAP-07 部分、GAP-24 部分（第 162/174/175/176/177/178/179/180/181/182/183/184/185/186/188/191/197/199/201/204/205/206/209/216/217/219/220/221/222/231/235/238/249/254/262 轮）、GAP-25 部分（第 159–172 轮 + 第 229 轮 conformance 226 例）；剩余 P0 GAP-03/07/25）；工作树干净、已推送；`workspace/` 镜像 `-Check` 通过；**用户 2026-12-18 续期 100→130；第 263 轮 = 121/130；目标 21/30；自动轮次运行中（剩 9 轮：264–272）**。新窗口第一读 `HANDOFF.md` + 本清单 + 100 轮审计。**
> 已完成：L8 全部（切片/str/String/Vec/Result/Option/?/原子/分配器/no_alloc）+ L9a/L9b（函数指针/不捕获闭包）
> + D57 语言原语全齐（fence/Volatile/Mmio/repr(packed)/Cap+Mmio）+ L5-format D 的 `format`/`print`
> + **浮点格式化**（`f32`/`f64`；6 位小数去尾零 / 指数 / `NaN`·`inf`；不走 `snprintf`）
> + **`format_into`**（`&mut [u8]` 无堆 sink，`Result<usize, usize>`，D59）
> + **`kprint`**（UART sink，x86 freestanding；`Target` 加 `arch`/`freestanding`，D60）
> + **`for i in a..b`**（整数范围，D62）+ **`for x in xs`**（切片/数组/`&[T;N]`/Vec，D63）+ 空数组字面量 `[]` 修复 + **trait/固有 impl 静态分派**（D65，第 112/114 轮）+ **字段/方法自动解引用**（第 113 轮）+ **关联函数 `Ty::new`**（第 115 轮）+ **`dyn Trait` 端到端可用**（D67 S1/S2a/S2b，第 116–118 轮）+ **`dyn Fn` 语法**（S3a）+ **捕获闭包可用**（S3b-1）+ **`dyn Fn` 端到端可用**（D67 收口）+ **D66 H0–H3 全部落地** + **P0-26/D70 已实现** + **GL-04a 第一层已落地**（needs_drop/MIR Statement::Drop+E-MIR-DROP/codegen drop glue：String/Vec<T> 递归/Array/Tuple/Struct 逆序）；1077 测试 / 84 诊断码；**GL-04a 显式 drop/move + 隐式 Drop 已落地**（缺 Drop trait/pattern binding/泛型 move/panic=abort）。**下一轮按 v2 清单：GL-04c（23 章并发）→ GL-04d（Cap 撤销）→ GL-04a 剩余 → GL-04b（泛型）→ GL-04e（包可见性）→ GL-04f（语法人体工程学）→ GL-08（平台契约/host std）→ GL-05/06/07 → GL-01；COMMON-01 随三环签核。**
> **新窗口先读仓库根 `HANDOFF.md`（第 97 轮重写版）**，它含环境/纪律/坑/下一步锚点。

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

- [x] `dist/package.ps1` 增加 **full 模式**：打包私有 `llvm/`（`clang`/`ld.lld`/`lld-link`/`llvm-as`/`llvm-objcopy`/`llvm-dwarfdump`）——2026-12-12 完成，zip 111 MB，PATH 只剩 System32 验证 build/run 通过（std/、sysroot 仍待补）、`sysroot/`、私有 VC runtime（或静态 CRT）、licenses。
- [x] `find_tool()` 已按 `MAN_LLVM` → `MAN_HOME/lib/man/llvm/bin` → **exe 相对 `../lib/man/llvm/bin`** → `PATH`；`doctor` D4/D5/D6 用同一套并打印解析路径（Windows full 包实测指向包内 LLVM）。
- [x] **`lanc` 静态 CRT（2026-12-12 完成）**：`dist/package.ps1` 构建时加 `-C target-feature=+crt-static`，并加 **D53 自检**（objdump 发现 VCRUNTIME/MSVCP/ucrtbase 就打包失败）。实测：包内 `lanc.exe` imports 只剩 `KERNEL32/bcryptprimitives/ntdll/api-ms-win-core-synch`；full zip 干净 PATH（仅 System32）`doctor` **0 errors**、`new`/`build`/`run` 全过。产物已重发 `dev-latest`。
- [x] **D53：host 编译的 MSVC CRT/UCRT/SDK 库已打包（2026-12-12 完成）**：`package.ps1 -Full` 自动探测 VS（vswhere）+ Windows Kits，把 `libcmt/libvcruntime/oldnames` + `ucrt` + `um`(426 个 import lib) + `clang_rt.builtins` 共 **436 文件 / 142.5 MB** 放到 `lib/man/msvc/lib/x64/{msvc,ucrt,um,clang}`；`lanc` 链接时用 `bundled_msvc_lib_dirs()` 加 `-L`。
  **证据**：干净 PATH 下用包内 lld-link + **仅包内 libpath** 直接链接 hello.obj 成功且 exe 退出码 0；包内 `lanc build`/`run` 退出码 0；`doctor` 0 errors（D16 校验 447 文件）；full zip 149,038,027 B 已发 dev-latest。
- [ ] **D53 仍缺**：Windows SDK **头文件**没打包（当前 lanc 不编译 C/头文件，暂不需要；一旦要编译 C 源码/生成绑定才需要）；rpm 未做（Inno 已编译实测，见 §0.6）。
- [ ] 决定 host target/sysroot：Windows（GNU/mingw 或 MSVC CRT 打包）与 Linux（musl/glibc sysroot）；不能要求用户装 VS/GCC。
- [ ] 干净 Windows/Linux VM（无 Rust/LLVM/Clang/VS/GCC）验收：安装 → `lanc --version`/`doctor`/`new`/`build`/`run`。
- [ ] slim 包保留但标"开发者版"；full 包完成前，1.0 发布说明不得写"开箱即用/生产"。

---

## 0.2 工作区与外部大文件（D54）

- [x] 语言仓库：`target/`、`dist/out/` 移出到 `C:\Users\20823\Desktop\Man大文件`，仓库内只留 junction；Git 忽略。
- [x] 根目录 `环境准备\下载大文件.ps1`（中文名）+ `大文件清单.json` + `说明.md`；支持已有 LLVM 或按官方 SHA256 下载；Rust 1.100.1 缺失时用 rustup 安装。
- [ ] 其他仓库：`环境准备\检查环境.ps1`（只检查 `lanc`，不下载 LLVM）。
- [ ] 四个仓库 AGENTS 写明：源码/文档/测试全入库；大文件外置；不在源码目录下载。
- [ ] 以后新增/迁移项目按同一规则：源码全量入库，大文件走外部目录 + 中文下载脚本（仅语言仓库需要）。

---

## 0.3 编译器主从（D55）

- [x] **stage0（Rust `crates/` 的 `lanc`）是唯一官方/主力编译器**：构建、编辑器、发布、CI 只用它。
- [x] Man 自编译 stage1/stage2 只做"秀肌肉"：证明 Man 能自编译、固定点一致、暴露语言缺陷；**不替换 `lanc`、不作为默认**，产物不入库。
- [x] 新关键字/特性先改 stage0；bootstrap 在验证阶段同步，失败不阻塞主线。
- [x] 四个仓库 `AGENTS.md` 已写明；改完 AGENTS 运行 `scripts\同步AI规则.ps1` 立即推送。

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

- [ ] 安装器写 `install-manifest.json`：文件/目录/PATH/环境变量/快捷方式/注册表/缓存/卸载项全记录。
- [ ] Windows per-user Inno：HKCU 卸载项 + 开始菜单；PATH 只加用户条目，卸载精确移除。
- [ ] Linux tar `install.sh --uninstall`；deb/rpm 由包管理器；默认不改 shell profile，`--modify-path` 用标记块。
- [ ] 卸载验收：安装前/后快照对比；安装根/PATH/环境变量/快捷方式/注册表/缓存回滚；用户工程不动；重复卸载不报错。
- [ ] 升级验收：旧版本独有文件清理；缓存按选项保留/删除。
- [ ] 安全：只删 manifest 白名单；不跟随 junction/symlink 越界；不递归删用户目录；占用/权限失败给手动步骤。

**现状（2026-12-13 核对，HANDOFF §5 P0-D61）**：
- ✅ **Linux tar 已落地（第 101 轮）**：`dist/linux/install.sh` 写 `install-manifest.json`
  （files/dirs/sha256/kind + `profile_edits`）；`--uninstall` 白名单删除、可重复、用户文件保留、
  `../` 越界拒绝；`--force` 升级清旧文件；`--modify-path` 标记块。
  `sh dist/linux/install-smoke.sh` → **ALL PASS**；证据 `docs/l7/install-d61-2026-12-13.md`。
- ✅ **Windows 便携 zip 已落地（第 102 轮）**：`dist/windows/install.ps1` 写同一 schema 的
  `install-manifest.json`；`-Uninstall` 白名单；`-ModifyPath` 只改 **HKCU 用户 PATH**（保留
  `REG_EXPAND_SZ` 类型、精确删条目）；`-Force` 升级清旧文件；`../` 拒绝；旧安装拒猜。
  `dist/windows/install-smoke.ps1` → **ALL PASS**（测试用 `MAN_INSTALL_PATH_KEY` 隔离）。
  （`dist/package.ps1` 的 `manifest.json` 是**包清单**，供 D16 doctor 自校验，不是安装清单。）
- 🟡 deb 由包管理器删（不需要 manifest）；无 postrm（符合"不递归删用户目录"）；rpm 未做。
- ✅ **零残留快照验收已落地（第 103 轮）**：`dist/linux/install-snapshot.sh`（装前拷贝 `$HOME`，
  卸载后 `diff -r` **逐字节一致**）、`dist/windows/install-snapshot.ps1`（真实 `HKCU Path` 原值+类型、
  `MAN_*`、开始菜单/桌面、安装根逐项回到快照）均 **ALL PASS**；manifest 加 `created_root`
  （只删安装器自建的根）。
- ✅ **真实 Linux 已实测（第 105 轮）**：`scripts/linux-install-smoke.ps1` 在 QEMU+Alpine（musl，
  无 Rust/LLVM）里跑新版 `install.sh` → **ALL PASS**（31 条断言：真实 symlink 分支、lanc 可运行、
  manifest/sha256、用户文件保留、重复卸载 no-op、`created_root` 删根、`--modify-path` 后
  `~/.bashrc` 逐字节还原）；日志 `%TEMP%\d61-linux-install.log`。
- 🟡 仍缺：**干净 Windows VM** 端到端（安装→doctor/new/run→卸载→重装升级）；
  `docs/l7/acceptance-18.8.md` #3 仍 PARTIAL。
- ✅ **Inno 安装包已落地（第 104 轮）**：本机装 Inno Setup 6.7.3（winget per-user），
  `inno.iss` 首次编译（2.77 MB）；`[Code]` 写 `install-manifest.json`、`[UninstallDelete]` 清空目录；
  `dist/windows/inno-smoke.ps1` 静默装/卸 **ALL PASS**（隔离 PATH、真实 PATH 未变、
  开始菜单/HKCU 卸载项零残留）。修了 3 个旧 bug（stage 路径、`{app}` 注释、`Out` 保留字）。
- 🟡 仍缺：**干净 Windows VM** 端到端（安装→doctor/new/run→卸载→重装升级；Linux 干净环境已由
  QEMU+Alpine 覆盖）；rpm（无 rpmbuild）与签名（D48 1.0 不做）。

---

## 0.7 暴力测试（D66）

- [ ] H0 确定性 smoke 保留在 `check.cmd`；parser/HIR/MIR 改动跑长跑。
- [ ] H1 结构化语法 fuzz：1k–5k/轮，2s/256MB；不许 panic/挂死/超时/OOM；失败最小化进 corpus。
- [ ] H2 差分：Man O0/O2 vs C（算术/控制流子集）；无 mismatch；MIR 解释器列 1.x。
- [ ] H3 压测：1 万函数、1 万字段、10 万行；记录耗时/峰值内存，不崩/不爆栈。
- [ ] H4 coverage-guided fuzz：按 OQ-U-02 列 1.x；1.0 不硬塞。
- [ ] 每轮记录 `docs/l7/fuzz-stress-YYYY-MM-DD.md`；不要用“10 万随机文件”充数。

---

## 0.8 提前释放 `drop(v)`（D68，延后 1.x）

- [ ] 先做 MIR `Drop`/析构（`Statement::Drop`、字段→变量逆序、DCE 不删 Drop）——阻塞项。
- [ ] `Vec`/`String` 析构 + `shrink_to_fit`；`Option::take`。
- [ ] 再加 `drop(v)` 内建函数：移动 + 析构 + drop 后不可用；有借用拒绝；`Copy` 拒绝/no-op。
- [ ] 不是关键字；不加入 1.0 关键字集；不阻塞 L8/1.0。
- [ ] 编译器强制 R1–R10 见 `Man语言开发\设计文档\09` §5.4（owned T、drop 后不可用、借用拒绝、`Copy` 拒绝、`Cap`/MMIO 拒绝、double drop、析构顺序、`Drop` trait、`#[no_alloc]` drop glue、`panic=abort` 不保证 Drop）；诊断码 `E-DROP-REF`/`E-USE-AFTER-MOVE`/`E-DROP-COPY`/`E-DROP-CAP` 等。
- [x] 现在用作用域/clear/shrink_to_fit/Option::take/unsafe free；`vec_free`/`string_free` 自第 173 轮起也必须 `unsafe`（安全上下文 `E-UNSAFE-REQUIRED`；回归 `free_builtins_require_unsafe`）。

---

## 0.9 文档状态单一源（D69）

- [ ] 当前测试数/诊断码/阶段/门禁只认 `HANDOFF.md` + `status/manifest.json`；不要从 21 章历史数字里猜。
- [ ] `README`/`17`/`18`/`21` 只引用当前值；21 是历史证据，18 旧表 58 条只作历史（源码 `codes::ALL` 当前 77）。
- [ ] 开工顺序：`HANDOFF` → `status/manifest.json` → `AGENTS` → `KNOWN_PITFALLS` → 对应规范章。
- [ ] 并行 AI 的 WIP 在 status/HANDOFF 如实写，不替它提交/回滚。
- [ ] 自动生成脚本后续做；本轮先手工同步。

## 0.10 F-4 重裁（D70，P0-26）

- [ ] **规范已定，代码待实现**：默认所有 `-O` 级别检查；`unchecked` 是性能承诺（UB）；`Wrapping<T>`/`wrapping_*` 才 wrap；`--overflow-checks=off` 仅显式逃逸。
- [ ] 先写 `-O0/-O2` 都 panic 的失败用例，再改 `main.rs`/`lower.rs`。
- [ ] 旧 `overflow_wraps_in_release_builds` 改为显式 `--overflow-checks=off` 用例。
- [ ] 1.0 冻结重开；完成前不得宣称 D70 已实现。

## 0.11 1.0 定位与第一周体验（D71）

- [ ] 对外只写“内核/驱动/裸机能力安全语言”；不写“通用语言/更好的 Rust”。
- [ ] 写一份《语言参考手册》+《第一个 UART 驱动》+《不变量清单》；**另：GL-05 要交付完整清单（27 关键字/属性/BI-01..25/概念/工具/诊断）+ 零基础详细教程（桌面 `Man语言-零基础教程.html`，仓库 `docs/manual/00-零基础教程.md`）；每节概念→例子→输出/错误→常见坑；例子标当前可用/1.0 规划并逐例校验。**
- [ ] 找一个非作者用户/AI 只读文档写 UART 驱动，卡点补文档。
- [ ] UI/编辑器/OS 是产品，不是 1.0 语言采用理由；应用层等 1.x。

## 0.12 三阶段严格串行（D72）

- [ ] **Gate-L（语言出口）**：1.0 门 + L8 核心 + L9 核心 + **L9.5**（Drop/drop(v)、用户泛型、并发/Send-Sync、Cap 撤销/UserPtr、包可见性）+ 语言参考手册。
- [ ] Gate-L 未过：**不写编辑器/UI/Pure 代码**；不搞 B 期、S0–S2 原型并行、U0 立即开始。
- [ ] **Gate-E（编辑器出口）**：U0–U2（man-ui）+ E0–E5 可用；Pure 才开工。
- [ ] **Gate-S（Pure）**：S0–S7；S0 也不再做原型；缺能力回语言环节补。
- [ ] 终极目标：别人用 Man + 自己用 Man 写 Pure；两件事都靠“上一环真正结束”保证，不靠抢跑。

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

**缓存记录**：2026-12-12 11:58 第 55 轮（goal round 2）—— 工具侧仍读不到 DSH 的
cacheRead 计数；本窗口上下文已处高水位。本轮动作：deb 打包 + VM dpkg 验证 + check 绿
（exit 0 / 935）+ 推送 `8dfdbd5`。下轮继续短轮次（rpm/CI 事项），出现截断迹象即按
`⛔ STOPPED` 收尾。

---

## 2. 顺序（默认不许跳、不许换序）

按 `Man语言开发\设计文档\17-路线图、里程碑与验收.md` §3.3：

1. **L6 余项**：✅ **4/4 完成**（`118ef88`：`lanc dap` v1 + 语句级 DWARF 行表）
2. **L7c 性能**：✅ **达标**（第 54 轮）：中位 **1.001**、≥1.00 12–14/22，
   唯一 <0.95 的 shifts（0.766）按 **OQ-17-01 批准 waiver**（下限 0.75，
   已进 `scripts\bench.ps1` + `docs/l7/release-notes-1.0.md` §2.1）；
   复查条件见 `docs/l7/waiver-shifts.md`。
3. **L7d 目标矩阵**：🟡 aarch64/riscv32/riscv64 QEMU A/S/R；thumbv8m/wasm32 编译级；
   **UEFI PE32+ 在 OVMF 真启动**（0xE9 0x55）；**Linux 已实跑**（QEMU+Alpine：
   CLI/LSP/`--check`/`--emit-ir`/`fmt` + `lanc build`/运行 + `install.sh` 安装卸载往返全过，
   `docs/l7/linux-host-smoke-2026-12-12.md`）；**全量 cargo test 仍未验**（Windows oracle）
4. **L7p 发布线**：命令层 7/7 + 便携包（752,898 B）+ 安装器骨架；
   **deb ✅**：`dist\linux\make-deb.py` 在 Windows 上产出结构正确的 `.deb`
   （857,242 B），并在 QEMU/Alpine 里 `dpkg-deb -I/-c`、`dpkg -i`、`lanc --version`、
   `dpkg -r` **全通过**（`docs/l7/deb-packaging-2026-12-12.md`）；
   **rpm 未做**（无 rpmbuild）；Inno 已编译实测（第 104 轮）；VM/arm64 未做；**CI 2026-12-16 已实跑（Ubuntu 绿 / Windows 修 LLVM 23.1.7 验证中）**；签名按 D48 不做
5. **L7e 冻结**：🟡 `docs/l7/freeze-checklist.md` 已同步 **935 条 / 性能达标（含 waiver）**；
   **rustc 编译基线 + 体积都已实测**（编译中位 0.75×、体积中位 0.901×）；
   **Linux 侧能验的都验了**（可移植性/CLI/LSP/build/run/安装往返；见 `linux-host-smoke`）；
   1.0 门仍红（全量 cargo test、coverage fuzz、安装 PARTIAL/SKIP）
6. **D52（2026-12-12 新）**：构建产物不入库、走 GitHub Releases 滚动 `dev-latest`
   （`scripts/publish-artifacts.ps1`）；`.gitignore` 已忽略 `dist/out/` 与 `dist/stage/`。
   **流程已跑通**（第 55 轮）：portable.zip + `man-lang_0.1.0_amd64.deb` + SHA256SUMS
   已上到 `dev-latest`（替换附件）。每轮收工：源码 `github-sync.ps1`，产物 `publish-artifacts.ps1`。

### 2.1 优先级例外（用户 2026-12-11 补充，**优先于上面的顺序**）

> **如果本清单里有"影响后面规划任务"的条目，先修那一条**——哪怕它不在当前顺序位上。

- 判断标准：**"不修它，下一项是不是只能假装完成？"** 是 → 先修。
- 典型：`MIR 缺 span` → 语句级行表做不了 → `lanc dap` 整个卡住；或某个 P0/P1 让后面的验收假绿。
- 修完：在本清单**删掉那一条**，然后**回到原顺序**继续。
- 不要用这条当借口乱序：只有"真的挡住后面"才算。

---

## 3. 待修清单（修完就删）

### 3.1 需要用户裁决（不能自己定）

（当前无待裁决项；原 bytescan 机制/复合赋值已核验并从清单删除。）

### 3.2 技术债 / 已知缺口（可以自己做）

> **2026-12-19 19:30 Lead 独立复核（用户要求“修过的全部验证一遍”；只读验证，不改代码）**：从 `HEAD=67d21a2` 导干净快照，`CARGO_TARGET_DIR=C:\tmp\target-283` 实跑 `cargo test -p lanc --test dap --test test_cmd` → **dap 61/61、test_cmd 20/20 全过**（覆盖 264–293 已修项；288–293 新修全部覆盖）。静态复核：`dist/package.ps1` 的 `-Full/-KeepStage/-Commit/-LlvmBin`、`release.yml` 的 `linux-full`（full tar/deb/rpm + 验收/上传/`SHA256SUMS-linux`）与 `windows-full`（`needs: linux-full`、full zip/Inno/`SHA256SUMS` 重建）、`ci.yml` 的 `ubuntu-24.04-arm`、`publish-artifacts.ps1 -UpdateSums`、`make-deb.py`/`make-rpm.py`（`py_compile` 通过）均存在；`repair-279/284/286/287/290/292/293` 证据与发布 run（`50474888945` 等）在案。**边界**：本机无 rpmbuild/iscc/gh，rpm/deb/Inno 的最终验收以 Ubuntu/Windows runner 实跑记录为准（Fedora/RHEL 实机、干净 Windows VM 未验，§18.8 保持开放）；CI 矩阵以工作流+已记录 run 为准；bench 只核对 `bytescan/call_heavy` 已为 `main() i32` 与证据，不重跑 22 对基准。**已删除已修/已收口项**：`rpm 打包仍未做`、`CI 矩阵 [x]`、`修复 AI 280 发现`（①–⑤ 发布/打包已修）、`bench 出口宽度修正`；`lanc test` / `lanc dap` 只保留未做边界。`shifts` waiver 保留（已批准记录，不是修复）；`签名` 按 D48 1.0 不做，保留为决策/边界。

- [ ] **`lanc test` 剩余项（设计门；294 已获用户/Lead 批准 A1+A2（`4a9018e`）；**296 实现 A1（`b99b585`+`44925c3`）、297 实现 A2（`5d02d93`）——294 批准 v1 断言范围已收口；未动 `==`、未重开 OQ-22、无新内建/诊断码**）**：**A1（296）**：`assert_eq`/`assert_ne` 支持 `String` 值（按内容比较、引号失败消息、不 move；`String` 与 `&String`/`&str` 混用仍 `E-TYPE-MISMATCH`；仅 `l-hir/check.rs`）。**A2（297）**：支持标量元素（整数/bool/char）`[T;N]` 值、`&[T]`/`&mut [T]`、`Vec<T>`（长度+逐元素比较；失败消息 `assert_eq 失败: [msg; ]left.len() = A, right.len() = B` / `left[i] = A, right[i] = B`、`assert_ne 失败: [msg; ]left.len() = N, all elements equal`；bool→`true`/`false`、char→码位、整数按 signed/unsigned；不 move；新 MIR `Rvalue::AssertSeq` + host `@__man_assert_seq` helper；freestanding 只比较不打印；`&[T;N]`/浮点/引用/聚合/String/嵌套数组 → `E-UNSUPPORTED`；`[T;N]` vs `[T;M]`（N≠M）、数组 vs Vec/切片 → `E-TYPE-MISMATCH`；`test_cmd` 21→22；`checks` 363/1 ignored、clippy/fmt 0；R31 `3203e52` 合并；CI `5d02d93` 待回填）。**294 设计 v1 非目标（宏/消息模板/参数化/跨文件 fixture）保持非目标**；若发现 `lanc test` 其它小项（如 `--list`/`--filter` 与断言类型交互、帮助/文档细节）按新待修项登记再修。 **设计稿状态已回填（307：`docs/l7/lanc-test-assertions-oq22-design.md` 状态改为 A1+A2 已实现；新增 §6 记录实际实现与草图差异——A1 走 HIR 改写复用 `&str` 路径、A2 走 `Rvalue::AssertSeq`+host helper、`assert_ne` 相等消息 `all elements equal`、`&[T;N]` 未接受等；`0c480bc`）**。 **315 帮助补全**：`lanc test --help` 说明扩为 5 行（`()` 返回、禁止 `fn main`、断言失败 exit 9、`--retry` 覆盖范围、`--list` 不编译、A1/A2 支持范围与失败消息、`&[T;N]` 不支持、断言不扩展 `==`）；帮助测试 +8 needles（旧代码 FAILED）；`8e20dff`。 **321 选项组合校验**：`--filter ""`/`--filter=` 空子串与 `--exact` 未配 `--filter` 此前静默（匹配全部/照跑全部）→ 编译前报错 exit 2；帮助同步；`test_cmd` 22→23（旧代码 FAILED；`1c96cf2`）。 **322 数值/缺值校验回归**：`--jobs`/`--timeout`/`--retry`/`--shuffle`/缺值/未知选项全部 exit 2 + 点名 + 不编译；边界正例；`test_cmd` 23→24（纯补覆盖、无产品改动；`a31b77d`）。
- [ ] **`lanc dap` 当前剩余边界（`dap` 95/95、bin 单测 63；2026-12-20 修复 AI 复核；已修项清出）**：
      - **已修（不再列）**：多帧 PE `.pdata`/`.xdata` 回溯 + 调用者帧 Locals/evaluate（292）；`stepOut`（PE 返回地址 + 顶层 main 跑到退出）+ `stepOut` 运行中 `pause`（293）；词法块结束隐藏 + 调试目标 stdio 丢弃（288）；运行中 `pause`（289）；`next` 在 call 上关 TF + pause 边界（291）；`evaluate` frameId 越界报错 + 调用者帧 `$reg` 明确报错（295）；其余 264–287 的 DAP 项（`as`/寄存器/位运算/大数组/Vec 展开/深路径/切片/fn 指针/闭包/`&dyn`/字段/payload/多帧前身/词法块前身等）已由 `dap` 62 测试覆盖。；运行中 pause 清理未决步进（298：next/stepOut 越过调用/单步期间暂停 → 恢复 temp_break 原字节、清 StepState、关目标线程 TF、pending_reinsert 断点补回 0xCC；pause→continue / pause→stepOut→continue 端到端 2 例）。；299：`.man` 源码 launch 的 `%TEMP%\lanc-dap-<pid>` 编译失败立即回收、成功由 `Adapter::drop` 回收（重试防 exe 占用）；`tests/dap.rs` 64 处 `man-dap-*` 改 `TempDir` 守卫；+dap 1（dap 64→65）。；301：`scopes` frameId 越界、`variables` 调用者帧 ref=100+N 越界/无效 ref=100 明确报错（与 295 evaluate 对齐；多帧测试强化）。；302：`stepIn` 退化 P0 修复（`StepState.step_in`；真进入被调函数）+ `stepIn`/`disconnect` 端到端（dap 65→67）。；303：`disconnect {"terminateDebuggee":false}` 真正保活（`keep_debuggee` + `Debugger::detach`；此前 Drop 无条件 kill 致选项被忽略；+1 测试 dap 67→68）。；304：`stepIn` 间接调用端到端（fn 指针真进入被调函数）+ `threads` 断言强化（恰 1 目标线程/id-name 匹配/无辅助线程；dap 68→69）。；305：`next` 在 `return g()`（调用在返回行）——非 main 回调用者（1 帧 main）、顶层 main 不再假停 CRT 而跑到退出（dap 69→71）。；306：`next` 间接调用返回行端到端（`return f(x)`→回调用者 1 帧 main）+ 全量回归复核绿（checks 363/1 ignored、test_cmd 22、cli 15、enum_drop 2、bin 63、dap 72）；307：`stepIn` 在 `return g()` 返回行进入被调函数（3 帧 g←outer←main）+ 顶层 main 间接 `return f()` 的 next 跑退出（dap 72→74）。；313：`dap_disconnect_keep_debuggee_runs_free` 时序加固（修 `9538a0b` CI windows flaky：spin 2e9 + 立即存活 + 500ms 仍存活 + tasklist PID + taskkill；dap 74/74、9.15s；pre-303 仍 FAILED 抓回归；`46812ea`）。；317：`pause` 停住后 `disconnect(terminateDebuggee=false)` 保活+解冻端到端（`detach` release_paused/ContinueDebugEvent 路径；`dap` 74→75；去掉 release_paused 实测新测试 FAILED；`0261d34`）。；318：`next` 越过调用期间 `pause` 后再 `disconnect(false)` 保活+解冻+无残断点端到端（298 清理+detach 组合；CPU 增长 >0.2s 断言；残 0xCC/缺 release_paused 两实验均 FAILED；`dap` 75→76；`68a793a`）。；319：`stepOut` 越过长调用期间 pause 后 disconnect(false) 保活+解冻+无残断点端到端（298 stepOut 清理+detach；CPU 增量 >0.2s；残 0xCC 实验 FAILED；`dap` 76→77；`b99d067`）+ 主帮助 `lanc test` 行同步（i64 或 ()/断言/exit 9；旧帮助 FAILED）。；320：callee 内断点（2 帧）停住后 disconnect(false) 恢复运行端到端（callee 断点+hold_event 放行+断点原字节恢复；CPU 增量 >0.2s；残 0xCC 实验 FAILED；`dap` 77→78；`5341c94`）。；326：**`next` 越过调用途中命中 callee 用户断点后 `continue` 在返回地址假停（`reason=step`）bug 修复**（`on_breakpoint` 用户断点分支清 `temp_break`/`StepState`/TF；旧代码 `continue` 后 20s 超时卡假停 → 修复后退出 232；`dap` 78→79；`3c63efe`）。；327：DAP 步进边角 +2 端到端（`next` 同行多调用/间接调用；`stepOut` 穿间接调用链；旧代码均通过、纯补覆盖；`dap` 79→81；`c366899`）。；328：**`stepIn` 落在 callee 入口用户断点同址双停（先 step 后 breakpoint）bug 修复**（`on_single_step` 落到断点地址直接报 `reason=breakpoint`；旧代码 FAILED 0.73s → PASS 2.48s；`dap` 81→83；`f0c8904`）+ `setBreakpoints` 会话中途更换/无代码行覆盖（纯补覆盖）。；329：**运行中 terminate / disconnect(false) 无响应（Stop 按钮卡死）bug 修复**（preempt 立即处理；旧代码 terminate 21.95s 超时 / disconnect(false) Disconnected 4.71s → 修复后 2.10s/4.09s；`dap` 83→85；`68b7dbc`）。；331：**运行中 setBreakpoints 无响应/不生效 bug 修复**（Preempted::SetBreakpoints → handler 应用+应答 → wait_more；旧代码 Disconnected 4.59s → 修复后 4.75s；`dap` 85→86；`f405298`）。；332：DAP `launch` 错误路径端到端（缺 program/不存在 exe/`.man` 编译失败 → failure + 合法 launch 恢复；旧代码通过纯补覆盖；`dap` 86→87；`54d5eb2`）。；333：**运行中查询请求无响应 bug 修复**（Preempted::RunningRequest → threads 立即列表 / stackTrace·evaluate 立即 failure「目标正在运行」→ wait_more；旧代码 21.77s 超时 → 修复后 2.12s；`dap` 87→88；`a79991f`）。；334：异常停住完善（`exceptionInfo` 请求 + 第一/二次机会区分 + `dap --help` 同步；旧代码 exceptionInfo 不支持 FAILED 1.76s / 旧帮助 FAILED → 修复后 3.15s PASS；`dap` 88→89；`4149dbf`）。；335：`exceptionInfo` 错误路径端到端（未启动「尚未开始调试」/非异常停点「当前未停在异常上」→ failure；旧代码 3d63dfd FAILED 1.03s → 新代码 PASS 1.65s；`dap` 89→90；`a570de5`）。；336：`lanc --help` 主帮助同步（F-4 撤销后 overflow 默认说明纠正 + build/run/target/edit/audit/new/env 行；旧帮助 FAILED → 修复后通过；`16aa6c2`）。；337：**doctor 并发探针竞态修复**（`dir_writable` 固定 `.lanc-doctor-probe` → `-<pid>`；CI 50523152361 失败根因；本地 240 并发复现 D2 FAIL；旧代码 2/4 FAILED → 新代码 PASS；`cli` 22→23；`201dd47`）+ 全量自检（checks 365/1 ignored、dap 90、cli 23、test_cmd 24、bin 63、enum_drop 2、audit_cap 2）。；338：异常停住后步进语义端到端（first→`next`→第二次机会→`stepOut`→exit 0xC0000005；旧代码 3d63dfd FAILED 2.15s → 新代码 PASS 3.38s；`dap` 90→91；`7cc48d8`）。；339：窗口末轮全量稳定树门 **1520/0 failed/6 ignored**（cargo workspace 1518/0/6 + 2 显式 ignored；约 7min）+ CI/发布最终核对（`201dd47` CI success；dev-latest 18:44:33Z=336 release 5/5+3/3）。；340：异常停住后 `stepIn` 端到端（first→`stepIn`→第二次机会→`continue`→exit 0xC0000005；旧代码 3d63dfd FAILED 1.66s → 新代码 PASS 3.32s；`dap` 91→92；`991f3f4`）。；341：最终全量稳定树门 **1521/0 failed/6 ignored**（cargo workspace 1519/0/6 约 9min + 2 显式 ignored）+ CI/发布收尾（`13a90da`/`e515246` CI success；dev-latest 18:56:19Z=338 release 5/5+3/3；340 release in_progress）；项目 199/200（goal 40/40 上限，额度差 1 轮）。；342：**DAP 能力位 `supportsExceptionInfoRequest` 改 true**（334 已实现 exceptionInfo 但能力位 false → 合规客户端不发；旧代码 FAILED 0.75s → 新代码 PASS 1.18s；`dap` 92→93；`4cc8e73`）；343：**条件断点/命中次数/日志点不支持时不静默当普通断点**（逐项 verified=false + 说明 + 不安装；旧代码 FAILED 1.11s → PASS 2.25s；旧帮助 FAILED → 通过；`dap` 93→94；`dcf800f`）。；344：`stepIn` 在间接调用返回行端到端（`return cb(x)` → 进入 `double` 3 帧←apply←main；exit 20；当前代码通过 0.88s 纯补覆盖；`dap` 94→95；`98bee1c`）。
      - **仍未做（接着修）**：DWARF CFI / 内联帧（当前仅 PE `.pdata` 展开，非 DWARF CFI；仅单线程目标）；跨平台/裸机 DAP；行表回跳（273；LLVM 同值常量物化调试行，属 GAP-24 调试信息质量；DAP 不做补偿）；`next`/`stepOut` 对 `jmp`/优化尾调不识别（`call_return` 只识别 call；**295 实测 `-g` 下 `return g()` 为 `call+ret`（无尾调）、`-g -O2` 内联 → 当前 codegen 不可达；保留为未来尾调/跨函数 `jmp` 边界**）；词法块结束隐藏的启发式边界（单行块、`} else { let` 等按外层块；调试目标 stdout/stderr 不转发 `output`；**运行中请求现全部立即应答**（不再排队到停下）：`pause`（289 注入断点）、`terminate`/`disconnect`（329 preempt：立即 kill / 保活脱离）、`setBreakpoints`（331：Preempted → handler 应用+应答 → wait_more）、`threads`（333：立即返回当前线程列表）、`stackTrace`/`scopes`/`variables`/`evaluate`（333：立即 failure「目标正在运行」）；`threads` 列表为当前已知目标线程（运行时无 per-thread 状态））；**343 起条件/命中次数/日志点断点不支持→逐项 `verified=false`+说明、不静默当普通断点**；`stepIn` 已修并端到端（302；`stepIn` 进入长调用期间 `pause` 竞态仍未单测）、`disconnect` 已端到端（302 终止/默认；303 `terminateDebuggee=false` 保活 detach——源码启动场景保留 `lanc-dap` 目录为边界；317 `pause` 停住后 disconnect(false) 保活+解冻已测；`next` 越过调用期间 pause 后 disconnect(false) 已端到端（318：298 清理+detach 组合、CPU 增长断言；残 0xCC/缺 release_paused 两实验均 FAILED）；stepOut 暂停清理路径后 disconnect(false) 已端到端（319）；callee 断点（2 帧）停住后 disconnect(false) 已端到端（320：hold_event 放行+断点原字节恢复+CPU 增长断言）；stepIn 进入长调用期间 pause 竞态仍未单测（长调用更接近 next/stepOut，已由 298/318/319 覆盖）；单步/断点交互已修 326（next 途中命中 callee 断点后 continue 假停）/328（stepIn 落入口断点同址双停）；`stepOut` 返回地址已有用户断点时未加 `!breakpoints.contains_key(&ret)` 守护（与 `next` 不一致；现有代码生成下未复现危害））、间接调用 `stepIn` 已端到端（304：fn 指针进入被调函数）；`next` 在 `return g()` 返回行已修（305：非 main 回调用者、顶层 main 跑退出；306 间接返回行、307 顶层 main 间接返回已测）；`stepIn` 在 `return g()` 返回行已端到端（307：进入被调函数 3 帧）；**异常停住已完善（334）**：`reason=exception` 第一次机会 → `exceptionInfo`（exceptionId/description/breakMode/details；**342 起 `supportsExceptionInfoRequest=true` 能力位生效**）→ continue 以 NOT_HANDLED 交回 → 未处理则第二次机会再停（message 标「第二次机会：程序未处理」）→ 再 continue 进程终止；**338/340 已补 `next`/`stepIn`/`stepOut` 步进端到端**；`stepIn` 进入外部/运行时函数仍停在 `0x...` 原始地址（边界）；`stepIn` 在间接返回行已端到端（344：进入 `double` 3 帧、exit 20）；多线程目标/多线程 `pause` 未单测（301 核实 Man 尚无线程原语/GL-11c 未落地 → 暂不可测）（298 已覆盖 `next`/`stepOut` 越过调用期间 pause 后 continue/stepOut 的清理；`pending_reinsert` 竞态仅防御性实现、未确定性测试；并行跑 dap 全量曾一次 2 例无关偶发失败、重跑全过 → 测试稳健待查）；`evaluate` 明确不执行调用/副作用（`*p.f()`、fn 指针/闭包/`&dyn Fn` 调用需走源码或先 `let cb = ...`）；调用者帧（frameId>1）的 `$reg` 已明确报错（295；不静默给当前线程寄存器）；`evaluate` 的 `frameId` 越界报错（295）；`scopes`/`variables` 越界已报错（301；未停止仍空、聚合 ref≥1000 越界仍空）；CRT 帧不包含、叶子回退 `[RSP]`、`CHAININFO` 停止。
      - 依据：`docs/l6/repair-288..295-*.md`、`docs/l9.5/final-audit-2026-12-18-100.md` §6；新实现项需补 DAP 端到端并更新本段。
- [ ] **临时目录卫生（299+300+304+308+310+311+316+317+325+330 已修；剩边界）**：**已修**：`lanc-dap-<pid>`（299）、`lanc-boot-image-<pid>`（299）、`man-dap-*`（299；**310** `TempDir::drop` 重试 ≤2s，旧单次 remove 遇 exe 占用静默失败残留 12 个）、`lanc-<pid>`（300；近 5 分钟新增 0 实测）、`man_lsp`→`man_lsp-<pid>`（304）+ 退出/EOF 回收；**310** `doctor` D10 优雅收尾（关 stdin → LSP EOF→回收；此前 `child.kill()` 致**每次 doctor 漏 1 个**，实测 194 个；修后 6 并行 doctor 0 新目录）；**311** `lanc lsp` 启动清扫**死进程** `man_lsp-<pid>` 目录（`sweep_dead_man_lsp_dirs`+`pid_alive`；旧代码 FAILED、修复后 1/1；`5f6819e`）；`lanc-doctor-smoke` → **`lanc-doctor-smoke-<pid>`**（304 清理；**308** 按 pid 隔离修并发互踩：修前 20/60 D11 失败、修后 60/60；`lanc-doctor-not-a-dir` 同 pid 命名）；`lanc-cli-help-<pid>`（309 测试 cwd）；`man-test-<pid>`（既有）；历史清理：299–304 约 8.36 GB（13,061+515+324 目录）+ **310：559 目录/46.6 MB**（`lanc-*` 232、boot 120、lanc-dap 2、man-dap 12、man_lsp 193）。**330**：`lanc-<pid>` 旧构建目录清扫（checks 首用清 >15min 旧文件；15→0；`a8f70ed`）；**337 全量实测**：checks 前 7 陈旧（02:08）→ 清扫全删、仅本轮 7 新鲜保留；另清 `lanc-cli-help-*`/`man-doctor-probe-churn-*`。**仍未做/边界**：`lanc-tests`/`lanc-checks` 静态目录 **325 已加首次使用 >15min 陈旧清扫**（`lanc-checks` 18.37MB→0.66MB；本 run/并发 run 保留）；**330 起 checks 首次使用也清 >15min 的 `lanc-<pid>` 旧构建目录**（15→0；本轮 8 个新鲜保留）；无 `-o` 且不 `--run`（含 `--emit-asm` 无 `-o`）默认产物保留旧行为；被**强杀**的 `lanc lsp`/`lanc doctor` 仍可能留 `man_lsp-<pid>`/`lanc-doctor-smoke-<pid>` 或 `man-dap-*`（dead-PID 清；**311 已加 `lanc lsp` 启动时清扫死 PID `man_lsp-<pid>` 目录**——Windows `OpenProcess`/Linux `/proc` 存活判定、活进程不碰、其它 Unix 保守不删；长期不启动 LSP 的残留仍需 dead-PID 清）；残留 `lanc-*` 旧目录多为活 PID/PID 复用，待后再扫。**主线 R34 发现（2026-12-19）→ 308 已修**：`doctor` D11 固定 `lanc-doctor-smoke` 并发互踩 → 308 按 pid 隔离 + 并发回归（旧代码 FAILED、修复后 1/1）；`44c04ae`。**304 引出的第二处（310 已修；311 补强）**：per-pid `man_lsp-<pid>` + D10 `kill` 致每 doctor 泄漏 → 310 优雅收尾 + 2 回归；`99a1117`。 **316**：doctor/LSP 三个临时目录测试改**隔离 temp 根**（`IsoTemp`：子进程 `TMP/TEMP/TMPDIR`→测试专用目录；不再读写全局 `%TEMP%`；修 `8e20dff` CI windows flaky：`doctor_handshake_cleans_lsp_temp_dir` 与并行 `lsp_sweeps_dead_man_lsp_dirs_on_start` 的**假死目录**互踩；本地 churn 复现旧失败、新测试 PASS；pre-310 仍 FAILED；`7715955`）。 **317**：死 PID 清理 17 目录/1.44MB（`lanc-*` 16、`lanc-cli-help` 1；`man-dap`/`man_lsp`/`lanc-doctor*`/`boot` 0）；静态 `lanc-tests` 22 文件、`lanc-checks` 874 文件未动。 **325 静态目录清扫**：`lanc-checks`/`lanc-tests` 首次使用时清 **mtime >15min** 旧文件（并删空子目录）；实测 `lanc-checks` 874 文件/18.37MB→853 文件/0.66MB（21 陈旧大产物 ≈17.7MB）；`checks` 363→364、`cli` 21→22；`faf98f7`。
- [ ] **§18.8 安装验收（仍开放项）**：**还差**：干净 Windows VM 双击/UAC/升级；Fedora/RHEL 实机 `rpm`/`dnf` 安装（#6 仍 PARTIAL；Ubuntu runner `rpm --root --nodeps --noscripts` 已验）；Windows arm64（#4 SKIP）、Android（#9 SKIP）、网络隔离（#11 SKIP）、target 包 §18.4b、干净 Linux full 独立 VM。**已 PASS**：#5/#7/#8/#10/#12/#13/#14；**PARTIAL**：#1/#2/#3/#6/#15/#16；发布/包审计/SHA256SUMS 证据见 `docs/l7/acceptance-18.8.md`、`docs/l6/repair-284/286/287/290-*.md`（release `50474888945` 双绿：rpm 129,137,226 B；`SHA256SUMS` 514 B/5 行、`SHA256SUMS-linux` 291 B/3 行）。 **312 五次复核已回填**（`docs/l7/acceptance-18.8.md` 状态头 + §0.4，`9ce1587`）：R36 收口 `5af7b17`（门 1491；P-51 最终 1493）；23:41 dev-latest 一致（5/5+3/3；=310 `1b7ee4e` release），R36 收口 release 随后覆盖（中间态，下轮核最终）；R35 release 并发取消非失败；308–311 修复支撑重复运行；**未重跑打包/安装器，§1 结论与开放项不变**。
- [ ] **UEFI 服务表/驱动**：只证明固件加载 + 一条 out；UEFI 服务调用未做。
- [ ] **性能门仍未过（GAP-13 / GL-11d）**：真实负载复采、独立验证、证据脚本化未完成；`shifts` 仍 <0.95（OQ-17-01 已批准 waiver，不是修复）；`bytescan`/`call_heavy` 出口宽度已修（第 50 轮证据）并核验。
- [ ] **签名**：按 D48 **1.0 不做**（manifest 每文件 sha256 + SPDX SBOM 已有；**sha256/SBOM 不是签名**；发布说明写明未签名）；LICENSE=MIT 已加；`#[no_mangle]`/`extern "C"`、非 `"C"` ABI 拒绝已实现；`acceptance-18.8` #14 PARTIAL（签名未做、干净 VM 未验）。

### 3.3 纪律提醒（每次都要看）

- 改源码**只用 `edit`/`write` 工具**；不要用 PowerShell 拼字符串/按行号改 Rust 文件
  （本轮因此把 `emit.rs` 改乱两次，都回滚重做）。
- 新增诊断码必须同时进 `codes::ALL` + `docs/l1|l2|l6/diagnostics.md`（契约测试双向检查）。
- 改语义前**先读规范**（`Man语言开发\设计文档\`）：`-O2` 溢出回绕是规格、不是 bug。
- 别"假装支持"：解析了但不生效 = 最严重的坑（历史 P0-12/P0-15/P0-22 都是这个形状）。
- **QEMU boot 测试在机器忙时会空输出**（第 50 轮实录：跑完 bench 立刻全量，
  `global_address_is_valid_at_runtime` 的 `left: []` 失败；单跑 2/2 过）。
  全量红了先单跑这一条，别急着改代码。

---

## 4. 最近几轮的关键提交（便于回溯）

```text
fb82dc5  perf(l7c)+fix(l7d): shifts waiver 批准启用；Linux 可移植性修复 + QEMU/Alpine 运行验收
a0cddf9  fix(l7d): lanc 能在 Linux 上编译（dap 的 Windows-only 类型 + term 的 Drop）
e6f3f58  perf(l7c): 启用 shifts waiver（用户 2026-12-12 批准）+ 1.0 发布说明底稿
91f32a7  docs(l7e): 体积升级为 rustc 实测（0.901x）+ shifts waiver 提案（待批准）
349b339  perf(l7): waiver 允许列表（默认空）+ 编译脚本同时测体积
c62c2bb  docs(l7e): 冻结清单 #2 编译部分升级为 rustc 实测（0.75x 中位 / 1.03x 最差）
3d2df32  perf(l7e): 22 对 Rust 等价基准 + 编译时间对比脚本（lanc vs rustc）
1d355d9  docs: 状态源同步 —— 第 51 轮 1.004/14 项/仅 shifts 红
4d28807  docs(l7c): 第 51 轮达标门 —— 中位 1.004、14/22 >=1.00
732916a  perf(l7c): 达标门加边缘项复测（与 -Check 同策略）
0f15b14  docs(l7): §18.8 #13 的源码审计补上第四产品 Man应用ui库（D50）
336ca7c  docs: 记录 QEMU boot 测试的负载型 flake（全量红先单跑）
2059189  docs(l7c): sieve 0.947 经三次单跑复测确认为噪声
bbfeaeb  docs(l7c): shifts 的 VF=0 实验与 llvm-mca 结果
f23417b  docs: 状态源同步 —— 935 条 / 出口宽度根因 / 第 50 轮达标门 2 项
ec72bde  perf(l7c): bytescan/call_heavy 的 main 改为 i32
```

**当前**：935 条测试，`scripts\check.cmd` exit 0，工作树干净（HEAD `ed03f96`）。
**3 个提交待推送 GitHub**（`26846ca` S 轨道核对表、`fee1791` README 语言简介、
`ed03f96` Linux build/run 尝试记录）——2026-12-12 11:2x 起 `github.com:443` 连不上，
按规则**停下不 force push**；网络恢复后 `git push origin HEAD:main` 或跑
`scripts\github-sync.ps1` 补推。

### 4.3 系统轨道（S）登记（2026-12-12）

- 新规划文件：`C:\Users\20823\Desktop\Pure系统开发\设计文档\系统设计路径.md`（Pure 系统，628 行）；
  规则「系统最终用 Man 写，缺能力就停下登记，不得换语言」。
- 语言侧核对表：`docs/sys-track-requirements.md`（仓库内）。
- **结论：没有新增 P0/P1**。内核级能力已全有；缺的是 L8/L9 既定内容
  （切片/原子/分配器+`#[no_alloc]`/`Result`/`String`/dyn）。
- 新登记的小项（L8 前补）：`static` 结构体数组字面量初始化、原子最小集；
  `Cap<T>` 撤销属系统策略，不进语言。
- S0–S2 只做原型；正式系统等 L5b/L7/E5。

### 4.1 待用户确认

- [x] **shifts 逐项 waiver**（OQ-17-01）：**已批准**（2026-12-12）并启用——
      `Waivers = @{ shifts = 0.75 }` 已进 `scripts\bench.ps1`，
      发布说明 `docs/l7/release-notes-1.0.md` §2.1，复查条件见 `docs/l7/waiver-shifts.md`。

### 4.2 Linux 宿主（第 54 轮进展）

- ✅ **可移植性已修**（`a0cddf9`）：交叉编译 `x86_64-unknown-linux-musl` 发现 3 处
  Windows-only 泄漏（dap 的 `stopped_body`/imports、term 的 `RawMode` 无 `Drop`）；
  修后 **build + clippy -D warnings 全绿**，静态产物 2,069,448 B。
- ✅ **运行验收（QEMU 9 + Alpine 3.22，TCG）**：musl 静态 `lanc` 实跑通过
  `--version`、`doctor`（D1/D2/D7/D9/**D10 LSP 握手**/**D11 `--check`**）、
  `new`、`--check`、`--emit-ir`、`fmt --check`，以及 **`lanc build`（→ `target/demo`）
  + 运行（`RUN_EXIT=0`）**；证据 `docs/l7/linux-host-smoke-2026-12-12.md`，
  驱动 `scripts\linux-smoke.ps1`（采集已修：独立行匹配 + 文件标记轮询）。
  **坑：`lanc build` 不接受 `-o`**，项目模式产物固定 `target/<name>`。
- 🟡 **仍未验**：`dist/linux/install.sh`、全量 `cargo test`（Windows oracle）。

---

## 5. 1.0 冻结还差什么（2026-12-12 第 57 轮，等用户拍板）

**语言/工具链本体已经没有阻塞项**：935 测试 exit 0、性能门达标（含批准 waiver）、
编译/体积实测、Windows 全功能、Linux 能用能装能打 deb、产物有 dev-latest。

| 待办 | 类型 | 需要谁 |
|---|---|---|
| **OQ-U-01 ✅ 已裁（提案 A）**：Linux 只跑构建+CLI/构建/安装冒烟；全量测试保持 Windows-only；1.x 移植 | 口径裁决 | 用户/规划清单 |
| **OQ-U-02 ✅ 已裁**：1.0 只要求确定性 fuzz 绿；coverage-guided 放 1.x | 口径裁决 | 用户/规划清单 |
| **CI 实跑**：✅ 第 195 轮 run `49785271602`（`1809dab`）Windows+Ubuntu 双绿；✅ 第 196 轮 Rust 固定 1.100.1（run `49788577082`/`9ae1c96` success）+ release 完整 LLVM 23.1.7 + 严格 Sanity（run `49790009685`/`f4db805` success）；仍待 Linux 全量/Windows 资产；见 `docs/l9.5/ci-runs-2026-12-16.md` | 环境/CI | 第 197 轮回待修主项 |
| **rpm**：无 `rpmbuild`；等有该工具的宿主/CI | 环境 | 用户/后续轮次 |
| **Debian 原生宿主不带 `--force-architecture` 安装**：只有 Alpine/dpkg 验过 | 环境 | 用户 |
| **签名**：按 D48 1.0 不做（已写进发布说明） | 决策已定 | — |

**结论**：除上表外，1.0 冻结清单的证据链已齐（`docs/l7/freeze-checklist.md` §5 索引）。
用户回来后：裁 OQ-17-04/05 → 决定是否按提案 A 冻结 1.0；CI/rpm 作为 1.x 环境项。

### 5.1 新增待裁决

- **OQ-U-03（1.0 安装验收口径）**：提案 A（建议）= Win 便携包 + Linux install.sh + deb 作为
  1.0 安装面，Inno/rpm/VM/arm64/CI 列 1.x；提案 B = 等环境齐。已登记 19 章 §4.8。
  同样只需你一句"按 A"。

### 5.2 D53 安装器状态（2026-12-12）

- ✅ `find_tool` 查找顺序：`MAN_LLVM` → `MAN_HOME/lib/man/llvm/bin` → `PATH`（doctor 同一套，3 条回归测试）。
- ✅ full 模式已实现并验证（2026-12-12）：私有 LLVM/LLD/lld-link（工具静态 CRT，无需 vcruntime），PATH 只剩 System32 时 doctor/build/run 全过；产物 exe 只 import KERNEL32。🔴 仍缺：extern "C"→CRT 导入库、Linux full 包、无系统 LLVM 的 Windows 真机（当前用清 PATH 近似）。
- 口径：1.0 只能标 **developer preview**（17 章 P-9）；full 完成后才能改口径。
### 5.3 Linux full 包（2026-12-12）

- ✅ 新增 `dist/linux/package-full.sh`：按 D53 布局打包 `<pkg>/lib/man/llvm/bin/{clang,ld.lld,llvm-as,llvm-objcopy,llvm-dwarfdump}`，
  用 `ldd` 收集**非系统** .so 进 `lib/man/llvm/lib/`，生成 `man-env.sh`（导出 LD_LIBRARY_PATH）与 manifest；
- ✅ 已验：`sh -n` 通过（Git sh）；Alpine 里 `--dry-run` 正常（打印将打包的工具清单，exit 0）；
- 🔴 未验：真实 Linux full 包构建 + 装到干净环境跑 `doctor`/`build`/`run`（需要一个 Linux LLVM bin 目录；
  下一轮在 QEMU/Alpine 里 `apk add clang lld` 后跑该脚本，并把系统 clang 移开做"私有 LLVM"验证）。
### 5.4 Linux full 包首次真实构建（2026-12-12，未全绿）

- ✅ 在 QEMU/Alpine（6 GB RAM）里用 `LLVM_BIN=/usr/lib/llvm20/bin sh dist/linux/package-full.sh` **成功产出**
  `man-lang-0.1.0-linux-x86_64-full.tar.gz`（106,900,882 B，`PKG_EXIT=0`）；解包路径正确（`/tmp/t/bin/lanc`）。
- 🔴 **失败点**：把系统 `clang/ld.lld/...` 改名后，`bin/lanc doctor` 报 **D4/D5/D6 找不到**（私有 LLVM 没被解析到）。
  怀疑：Alpine 的 `/usr/bin/clang` 是符号链接，忙 busybox `cp` 复制方式 / 或 tar 内 `lib/man/llvm/bin` 结构问题。
  需下一轮用 `tar -tzf | grep lib/man/llvm` + `ls -l` 定位（先验证包内结构，再查 find_tool）。
- 另：早期失败是 VM RAM 2 GB 导致 tmpfs 满（已改 6 GB 解决）。
### 5.5 Linux full 包：机制已通，卡在 LLVM 版本（2026-12-12）

- ✅ **打包机制通了**：QEMU/Alpine 里 `package-full.sh` 成功打出 tar.gz（106,900,882 B，含
  `lib/man/llvm/bin/{clang,ld.lld,llvm-as,llvm-objcopy,llvm-dwarfdump}`，`cp -L` 解引用系统符号链接）；
  移走系统 clang/lld 后 `lanc doctor` **能解析到包内私有 LLVM**（D5 20.1.8、D6 Alpine clang 20.1.8）。
- ✅ **build/run 已通**（2026-12-12 修正 `--ld-path` 平台选择：Linux 传 `ld.lld`、Windows 传 `lld-link`；之前把 lld-link 传给 Linux clang 导致 "could not open now/relro"）。D4 仍 `[warn] llvm-as 20.1.8，期望 23.x`（可编可跑，但版本承诺未对齐）：
  编译器按 LLVM 23 生成 IR，用 clang 20 编译失败（"已构建"不成立，`./target/hello` 不存在）。
- 🔴 **卡点 2：D12 `pkg verify`** 失败（doctor 在含 repo `mans.toml` 的 cwd 下跑，缺/不匹配 `mans.lock`）——环境问题，换中性 cwd 即可。
- 下一轮：拿 **LLVM 23 的 Linux 二进制**（官方 release tarball 或自建）打进 full 包；doctor 在 `/tmp` 下跑避免 D12。
- 坑记录：musl 版 `lanc` 必须**重新交叉编译**才带 exe-relative 查找（本轮旧二进制导致 D4/D5/D6 误判"找不到"）；VM 需 ≥6 GB。
### 5.6 Linux full 包验收结果（2026-12-12，收口）

- ✅ 打包 + 私有 LLVM 解析 + **`lanc build`/运行都通过**（移走系统 clang/lld，PATH 只剩 /usr/bin:/bin，
  `man-env.sh` 提供私有 .so；`--target x86_64-unknown-linux-musl`）。
- ⚠️ D4 `[warn] llvm-as 20.1.8 vs 期望 23.x`：**能编能跑**，但版本承诺未对齐 → 1.x 需随包带 LLVM 23
  （官方 release tarball，GitHub release 资产可用但慢）。
- ⚠️ D12 `pkg verify` 失败：doctor 在该 cwd 下找到没有 lock 的 `mans.toml`（包内边界文件）——环境噪声，非打包缺陷；
  下一轮在全新空目录跑 doctor 复核。
- 归档：Linux full tar 目前只在 VM 内生成（106.9 MB），**未上传 dev-latest**（VM 内无 GitHub token/上传工具）；
  需在 Linux CI/宿主上重打后发布。
### 5.7 D12 收口 + 包根 doctor 全绿（2026-12-12）

- ✅ 两个打包器现在都**随包生成 `mans.lock`**（0 依赖）——doctor 在包根跑 D12 也一致。
- ✅ 复核：Windows full 包解压后在**包根**跑 `lanc doctor` → **0 errors, 0 warnings**
  （D4/D5/D6 走私有 LLVM 23.1.7、D12 一致、D16 校验 11 个文件）。
- 说明：Linux VM 里的 D12 FAIL 确认是 cwd 里有 `mans.toml` 缺 lock 的**环境噪声**（复现并验证：
  `lanc pkg lock` 后立即全绿）。
### 5.8 Linux full 发布路径（2026-12-12）

- ✅ `.github/workflows/release.yml` **2026-12-16 第 196 轮严格化并成功**（run `49790009685`，commit `f4db805`）：完整 **LLVM 23.1.7** Linux tar.xz（2,014,889,512 B）进包；Sanity 干净 env 强制 `doctor` **0 errors, 0 warnings**、`lanc --version`/`manifest.llvm`=23.1.7、`man-env.sh` source（去掉 `|| true`）；上传 `man-lang-0.1.0-linux-x86_64-full.tar.gz` **173,486,103 B**（digest `sha256:04287c13...` 与 `SHA256SUMS-linux` 一致）；上一轮 caveat（apt LLVM + `|| true`）已消除。**第 197 轮** crates 变更再次触发 release run `49794483833` success：`dev-latest` Linux full **173,498,101 B**（digest `427b78ae...` 与 `SHA256SUMS-linux` 一致；含 DAP payload 新代码）。历史：第 194 轮 run `49772156080` 首次成功（68,945,317 B，带 caveat）；第 196 轮首次严格 Sanity 抓到 `LANC` 相对路径→缺 `mans.lock`→D12（`49788577227`），已修。见 `docs/l9.5/ci-runs-2026-12-16.md`。
- 说明：Linux full tar 只在 QEMU VM 内生成过（106.9 MB），VM 无 token/上传工具；发布走 CI 或
  有 token 的 Linux 宿主。
### 6. L8 开工（2026-12-12）

- ✅ 设计稿：`docs/l8/collections-design.md`（切片/`str`/`String`/`Vec`/`Result`+`?`/分配器/原子/`#[no_alloc]`；
  含 Ty/语义/MIR/codegen 落点、失败语义表、测试矩阵、6 步落地顺序、与 D53 的 std 打包关系）。
- 原则：容器用 std 源码 + 少量 compiler-known 内建，不把容器语义写进 codegen；`Slice`/`Str`/`Atomic` 才进类型层。
- 下一步（按 6 步）：Step 1 = `Ty::Slice` + 布局 + 索引/子切片 + codegen + 矩阵测试。
### 6.1 L8 Step 1 盘点（2026-12-12）

- ✅ `docs/l8/slice-step1-inventory.md`：`Ty::Slice` 的真实改动面（`check.rs` 42 处、codegen 32 处、
  `l-mir` 27 处）+ 为什么必须垂直切片一次做完（P0 纪律）+ C1–C4 提交拆分 + C1 准确定义。
- 下一步：C1 = `l-types` 加 `TyData::Slice(TyId)` + 布局 + 矩阵/负例（先让用户构造不出该类型）。
### 6.2 L8 Step 1 / C1 完成（2026-12-12）

- ✅ `TyData::Slice(TyId)` 进类型层：`layout_of` = `{2×指针, align=指针}`、`TypeTable::slice(elem)`、
  矩阵测试补 `Slice` 变体、新增 `slice_layout_is_fat_pointer`（64 位 16/8）。
- ✅ 显式分支补齐（无 `_ =>`）：`l-hir::display_type` → `[T]`、`l-mir::ty_name` → `[T]`、
  `l-codegen-llvm::llvm_ty` → `{ i8*, i64 }`；`is_copy` 把切片视作 Copy（胖指针）。
- 边界：用户**还写不出切片语法**（parser/HIR 未暴露）→ 不存在"语义接受、codegen 拒绝"的 P0 面。
- 门：`check.cmd` exit 0 / **940** 条。
- 下一步：C2 语义层（`&[T]` 参数位置 + 索引/`len` + 边界检查 + MIR 降低 + 负例）。
### 6.3 L8 C2 前段（2026-12-12）

- ✅ parser/AST 认 `[T]`（`Type::Slice{elem}`；`[T;N]` 仍是数组）；dump/doc 渲染 `[T]`。
- ✅ HIR `lower_type`：切片类型**显式报 `E-UNSUPPORTED`**（提示用 `[T;N]`）并 intern 出 `TyData::Slice`
  → 不会出现"语义接受、codegen 拒绝"的 P0 面（用户写切片会得到明确诊断，而不是 panic/错值）。
- ✅ 测试：`slice_type_parses_to_slice_node`（parser 层）；门 `check.cmd` **exit 0 / 941**。
- 下一步：C3 = 切片真实语义（`&[T]` 参数 ABI + 索引/len + 边界 trap）后，把 `E-UNSUPPORTED` 拿掉。
### 6.4 L8 C3 实施方案（2026-12-12）

- ✅ `docs/l8/slice-c3-plan.md`：grep 出的真实锚点（checker 逐参数推断 `check.rs:513-520`、
  `new_temp`/`Rvalue::Aggregate`、codegen `is_aggregate:430-433` 必须加 `Slice`、`fn_params:504`），
  以及关键发现：**代码库没有 coercion 基础设施**，`&[T;N]`→`&[T]` unsizing 要新增 HIR 节点 + MIR 降级。
- 拆成 C3a（MIR/codegen 基础、不暴露语法）→ C3b（强转+参数+e2e）→ C3c（索引/边界）→ C3d（矩阵/差分/文档）。
- 失败语义表与风险（ABI byval 先最小 e2e 验证）已写。
### 6.5 L8 C3a 完成（2026-12-12）

- ✅ `emit.rs::is_aggregate` 把 `Slice` 纳入聚合（`{ i8*, i64 }` 走结构体传参，避免 ABI 错）。
- ✅ 新测试 `slice_is_fat_pointer_aggregate`：`llvm_ty = "{ i8*, i64 }"`、layout 16/8。
- 门：`check.cmd` **exit 0 / 942**。
- 下一步 C3b：HIR `SliceFromArray` 强转 + checker 逐参数 coerction + MIR 降级 + `fn first(xs: &[i64]) i64` e2e。
### 6.6 L8 C3b1 完成（2026-12-12）

- ✅ `&[T]` 参数/借用类型放行（`lower_type` 的 `Ref` 分支特判 `inner=Slice`，不再触发 `E-UNSUPPORTED`）；
  裸 `[T]` 值类型仍显式报 `E-UNSUPPORTED`。
- ✅ 测试：`slice_ref_parameter_type_is_allowed`（`fn f(xs: &[i64])` 过 `--check`）、
  `bare_slice_value_type_is_rejected`（`let x: [i64]` 报 E-UNSUPPORTED）。
- 门：`check.cmd` exit 0 / **944**。
- 下一步 C3b2：`SliceFromArray` + checker 强转 + MIR Aggregate，`f(&[1,2,3])` e2e。
### 6.7 `&[T]` 胖指针布局修正（2026-12-12，C3b1 补）

- ✅ 关键修正：`&[T]` 是**胖指针（ptr+len，16/8）**，不是普通引用（8）。
  - `l-types::layout_of`：`Ref{inner=Slice}` → `2×ptr`；
  - `l-codegen-llvm::llvm_ty`：`Ref{inner=Slice}` → `{ i8*, i64 }`（不再 `ptr`）；
  - `emit::is_aggregate`：`&[T]` 也按聚合类型传参（否则 ABI 错）。
- ✅ 测试：`ref_slice_layout_is_fat_pointer`（16/8）、`ref_slice_llvm_ty_is_fat_pointer_struct`。
- 门：exit 0 / **946**。
- 若不做这步，C3b2 的 e2e 会在 ABI 上读到垃圾长度——这就是先修的原因。
### 6.8 L8 C3b2 目标锁定（2026-12-12）

- 本轮受上下文预算限制，没有硬写 C3b2 的半成品（避免把树弄红）。改为**锁定期望行为**：
  `crates/lanc/tests/checks.rs::slice_argument_coercion_e2e`，`#[ignore = "L8 C3b2 待实现"]`。
  它不是"通过"——是实现后要去掉 ignore 的目标测试（`&[T;3]` → `&[T]` 实参强转 + e2e）。
- 已确认的实现落点（本轮读码）：`HirExprKind::Unary{op: UnOp::Ref}` 是 `&x`；MIR 对应
  `lower.rs:1000 Rvalue::Ref{place,mutable,ty}`；`Rvalue::Aggregate{ty,fields}` 可用于造胖指针；
  checker 参数循环 `check.rs:513-520`；`HirExprKind` 需加 `SliceFromArray{array,len}`。
- 下一步：先实现 MIR/codegen 侧 `Aggregate{ptr,len}`（可独立单测），再接 checker 强转。
### 6.9 L8 C3b2 完成（2026-12-12）

- ✅ `HirExprKind::SliceFromArray { array, len, ty, len_ty }`（**checker 插入**，用户语法写不出；
  类型在 checker 期填好，lowering 不 intern 类型）。
- ✅ checker 调用实参强转：目标 `&[T]`、实参 `&[T; N]`（同 elem）→ 包成 `SliceFromArray`。
- ✅ MIR 降级：`Rvalue::Aggregate{ ty: &[T], fields: [ptr(=数组地址), len 常量] }`（胖指针 {ptr,len}）。
- ✅ e2e：`fn peek(xs: &[i64]) i64` + `let a: [i64;3] = [...]` + `peek(&a)`
  → `--emit-mir` 与 `--emit-ir` 都通过（测试已从 `#[ignore]` 转为真跑）。
- 门：`check.cmd` exit 0 / **947**。
- 下一步 C3b3：`xs.len`（读胖指针第 2 字段的内建字段读）+ 扩展 e2e 断言返回值。
### 6.10 L8 C3b3 完成（2026-12-12）

- ✅ `xs.len` 内建字段读（不引入 trait）：checker 对 `&[T]`/`[T]` 的 `.len` 返回 `usize`，
  其它字段名报 `E-UNSUPPORTED`（切片只有 `len`）。
- ✅ MIR：`Projection::Field { offset = 总大小 - usize 大小 }` = 胖指针第 2 字段；
  复用现有字段投影路径，codegen 不用改。
- ✅ e2e 扩展到 `return xs.len as i64`：`--emit-mir` 与 `--emit-ir` 均通过。
- 门：`check.cmd` exit 0 / **947**。
- 下一步 C3c：`xs[i]` 索引（ptr + i*size + 边界 trap）+ **运行级断言**（`peek(&a) == 3`）。
### 6.11 切片**运行时**首次打通（2026-12-12）

- ✅ `fn len_of(xs: &[i64]) i64 { return xs.len as i64 }` + `let a: [i64;3]` + `&a`：
  `lanc --run` **退出码 0**（len==3 断言成立），并有回归测试 `slice_len_runs_and_returns_three`。
- 修掉两个真实 codegen bug（都是运行期才暴露的）：
  1. **参数属性**：`&[T]` 是胖指针结构体，`nonnull` 属性非法 → LLVM 报
     "Attribute 'nonnull' applied to incompatible type"；`param_attrs` 对 `Ref{Slice}` 只给 `noundef`。
  2. **聚合字段偏移**：`field_offset` 对切片未知 → 两个字段都落在 offset 0（**长度覆盖了指针**）。
     修法：`field_offset` 给 `Slice`/`Ref{Slice}` 返回 `index * 指针宽`（0/1）。
- 门：`check.cmd` exit 0 / **948**。
- 下一步 C3c：`xs[i]`（ptr + i*size + 运行期边界 trap），并补常量越界编译期诊断。
### 6.12 L8 C3c 完成：切片索引 + 运行期边界检查（2026-12-12）

- ✅ checker：`&[T]`/`[T]` 的 `xs[i]` 返回元素类型；下标期望 `usize`（字面量 `xs[0]` 落成 usize）；
  非 usize 显式报 `E-UNSUPPORTED`（v1 不做整数提升，避免静默截断）。
- ✅ MIR：读胖指针 ptr 字段 → `Deref` → `Index{i*stride}`；**运行期边界检查** `idx < len`
  走 P0-14 的同一套 CFG trap（越界 → panic 块，不是 UB/错值）。
- ✅ 运行级测试 `slice_index_runs`：`sum2(&a) == 3`（`xs[0]+xs[1]`）退出码 0。
- 门：`check.cmd` exit 0 / **949**。
- 未测：**越界运行路径**（panic handler 是 `loop {}`，测试会挂死）→ 记入 C3d：
  用"越界后打标记再退出"的 panic_handler 写一个能断言的 trap 测试。
### 6.13 L8 C3d（进行中）：越界 trap 已断言（2026-12-12）

- ✅ 新增 `slice_out_of_bounds_traps_instead_of_wrong_value`：`at(&a, 5usize)` 在 2 秒内
  **不退出**（panic_handler 是死循环）→ 证明走的是**边界 trap 路径**，而不是读到越界值后正常返回。
- ✅ 门：`check.cmd` exit 0 / **950**。
- 剩余 C3d：`&mut [T]`（写元素）、差分测试（Man vs C 切片程序）、文档收口（17/21/AGENTS 已知不足）。
- 切片 v1 已知边界（写进文档）：
  - 只支持 `&[T]`/`[T]` 的 `len` 与索引；**不支持** `&mut [T]` 写、子切片 `xs[a..b]`、`for` 迭代；
  - 下标只接受 `usize`（不做整数提升）；
  - 常量越界对切片不适用（长度运行期才知道）。
### 6.14 L8：`&mut [T]` 写元素（2026-12-12）

- ✅ coercion 支持 `&mut [T;N]` → `&mut [T]`（可变目标要求实参也是可变借用）；
- ✅ checker 可变性：`&mut T` 类型的局部/参数**可经它写**（与绑定是否 `let mut` 无关，
  与 Rust 语义一致）；`&T` 明确拒绝；
- ✅ MIR `try_place` 增加切片下标分支（读 ptr → Deref → Index + 运行期边界检查），
  写入不再落到临时变量；
- ✅ 运行级测试 `mutable_slice_write_runs_and_writes_through`：`set0(&mut a)` 返回 42
  且 `a[0] == 42`（**写穿到原数组**）。
- 门：`check.cmd` exit 0 / **951**。
- 切片 v1 能力至此：`&[T]`/`&mut [T]` 参数、`len`、索引读写、边界 trap、数组实参强转。
  仍未做：子切片、`for` 迭代、切片模式。
### 6.15 切片差分测试（Man vs C）（2026-12-12）

- ✅ `slice_sum_matches_c`：Man 版 `fn sum(xs: &[i64]) i64`（`while` + `xs.len` + `xs[i]`）与
  C 版 `sum(const long long*, size_t)`（`clang -O2`）对同一输入 **都返回 10**（1+2+3+4），
  退出码逐字节一致。
- 这同时验证了：切片参数、`usize` 循环变量、`xs.len`、`xs[i]`、循环/比较/加法在真实优化级别下的一致性。
- 门：`check.cmd` exit 0 / **952**。
- 切片 v1 收口完成；下一步 L8 的 `Result`/`?`（不依赖分配器）。
### 6.16 关键发现：L8 的 Result/?/Vec 被"泛型"卡住（2026-12-12）

- 核实：v1 **没有泛型**（只有 `Cap<T>` 特例，`parser.rs:836-848` 其它类型参数直接报错）。
- 因此 `Result<T,E>`/`?`/`Vec<T>` 在泛型落地前**做不了**（不是工作量问题，是依赖顺序问题）。
- 已登记 **OQ-U-04**（19 章 §4.9）：提案 A = L8 拆 L8a(切片 ✅)/L8b(非泛型: str/String/原子/分配器/no_alloc)/L8c(泛型+Result/?+Vec)；
  提案 B = 立刻做最小泛型（风险大）。**未裁决前按提案 A 推进**（可逆）。
### 6.17 L8b 开工：原子类型层（2026-12-12）

- ✅ `TyData::Atomic { bits }`：布局同宽整数（32→4/4、64→8/8）、`is_copy = false`（原子有内部可变性）；
  `TypeTable::atomic(bits)` 构造；变体矩阵与布局测试补齐。
- ✅ 显式分支（无 `_ =>`）：`display_type` → `Atomic64`、`ty_name`、`llvm_ty` → `i32`/`i64`、
  `is_aggregate` → false（原子不是聚合）。
- 门：`check.cmd` exit 0 / **953**。
- 注：用户还写不出原子语法（无 parser/类型名入口），所以没有 P0 面。
- 下一步 L8b-2：原子操作（`load/store/swap/fetch_add/fetch_sub/cmpxchg` + 内存序）——
  MIR 新 Rvalue + codegen `load atomic`/`atomicrmw`/`cmpxchg` + 负例（普通算术拒绝）。
### 6.18 L8b：原子类型名可用（2026-12-12）

- ✅ parser 认内建类型名 `AtomicU32`/`AtomicU64`（AST `Type::Atomic{bits}`）→ HIR 落成 `TyData::Atomic`；
  dump/doc 渲染 `AtomicU64`。
- ✅ 测试 `atomic_type_name_is_recognized`：`fn peek(a: &AtomicU64) i64` 过 `--check`。
- 门：`check.cmd` exit 0 / **954**。
- 下一步 L8b-3：原子操作（load/store/fetch_add/fetch_sub/xchg/cmpxchg + 内存序）——
  MIR 指令 + codegen `load atomic`/`atomicrmw`/`cmpxchg`；普通算术对原子类型要显式报错。
### 6.19 L8b-3 原子操作施工图（2026-12-12）

- ✅ `docs/l8/atomics-plan.md`：盘点后确认**没有方法/泛型/内建函数机制**，选定
  "resolve 白名单 `atomic_*` → `Callee::Lib` → checker 硬编码签名 → MIR 原子指令 → codegen 特判"。
- 关键约定：内存序 = 编译期常量 0..4（Relaxed/Acquire/Release/AcqRel/SeqCst），**Consume 拒绝**；
  `cmpxchg` 结果拆 (old, ok)；原子类型上普通算术必须编译期报错。
- 测试计划：单线程 store/load、fetch_add、cmpxchg 成败两路 + 非法内存序负例；
  多线程对比 C11 需先有线程创建（当前没有），暂列后续。
- 风险：内存序是指令后缀，映射错会静默降级 → IR 字符串断言 + 运行测试双保险。
### 6.20 L8b：原子静态存储已验证（2026-12-12）

- ✅ 复核发现 `static mut A: AtomicU64 = 0` **现有实现已经支持**（语义层过、IR 是
  `@A = internal global i64 zeroinitializer`），不需要改代码。
- ✅ 新增回归测试 `atomic_static_global_is_zero_initialized` 锁住该行为（防止后续改布局/静态初始化时回归）。
- 门：`check.cmd` exit 0 / **955**。
- 下一步：原子**操作**（按 `docs/l8/atomics-plan.md`）——白名单 callee + 硬编码签名 + MIR 指令 + codegen。
## 7. 会话检查点（2026-12-12 第 33 轮）

- ✅ 本会话成果：L7p deb + dev-latest、D53 full（Windows 完整/Linux 机制通）、1.0 冻结（slim+waiver）、
  **L8 切片 v1 完成**（运行级验证 + C 差分）、L8b 原子类型层/类型名/静态存储。
- 🔴 下一步：原子操作（`docs/l8/atomics-plan.md` 施工图）→ L8b 其余（str/String/分配器/no_alloc）
  → L8c 泛型 → Result/?/Vec（OQ-U-04 提案 A）。
- ⛔ 本轮暂停原因：会话上下文/缓存预算耗尽；`check.cmd` 955 绿、工作树干净、无未推送提交。
  新会话从 HANDOFF「会话检查点」继续即可。
### 6.21 L8b-3 第一步：原子操作内建函数给出明确诊断（2026-12-12）

- ✅ resolve：调用名以 `atomic_` 开头时不再报"找不到函数"，改为
  `E-UNSUPPORTED: 原子操作 `atomic_load_u64` 尚未实现（L8b-3）` + help 指向 `docs/l8/atomics-plan.md`。
  （真实实现仍按施工图：白名单 callee → checker 硬编码签名 → MIR 原子指令 → codegen。）
- ✅ 回归测试 `atomic_intrinsic_reports_unimplemented_instead_of_undefined`：
  断言错误码 E-UNSUPPORTED、含"原子操作"、且**不退化成"找不到函数"**。
- 门：`check.cmd` exit 0 / **956**。
- 下一步：实现白名单 callee + checker 签名（load/store 两种操作先行）。
### 6.22 L8b-3 第一刀：原子 load/store 端到端（2026-12-12）

- ✅ 内建函数（无方法/泛型）：`atomic_load_u64(ptr, order) -> u64`、`atomic_store_u64(ptr, value, order) -> ()`；
  其它 `atomic_*` 继续报"尚未实现"。
- ✅ checker 硬编码签名：第一参 `*mut AtomicU64`、store 值 `u64`、内存序 `u32` **且必须是编译期字面量**；
  合法性按操作区分：**load 只允许 0/1/4，store 只允许 0/2/4**（0=Relaxed 1=Acquire 2=Release 3=AcqRel 4=SeqCst，无 Consume）。
- ✅ MIR：`Rvalue::AtomicLoad` / `Rvalue::AtomicStore`；dce 视为**非纯**（有可见性语义，不许删）、borrow/verify/print 全补。
- ✅ codegen：`load atomic i64, ptr %p <order>, align 8` / `store atomic i64 %v, ptr %p <order>, align 8`
  （LLVM 要求原子指令显式非零对齐，漏了会 verifier 报错——本轮踩到并修）。
- ✅ 测试：运行级 `atomic_store_load_runs`（store 7 → load 7 → 退出码 0）、负例 `atomic_memory_order_rules_are_enforced`
  （load 用 release 拒绝、非常量内存序拒绝）、未实现操作仍明确诊断。
- 门：`check.cmd` exit 0 / **958**。
- 下一步：`atomic_fetch_add_u64` / `atomic_xchg_u64` / `atomic_cmpxchg_u64`（结果拆 (old, ok)）+ `_u32` 版本。
### 6.23 L8b-3 第二刀：fetch_add / xchg / cmpxchg（2026-12-12）

- ✅ 新内建：`atomic_fetch_add_u64(ptr, v, order)`、`atomic_xchg_u64(ptr, v, order)`、
  `atomic_cmpxchg_u64(ptr, expected, new, order)`；**都返回旧值**。
  cmpxchg 因为 v1 没有元组解构，**"旧值 == expected" 即成功**（文档写清，不返回 (old, ok)）。
- ✅ 内存序：RMW/cmpxchg 允许 0..=4；codegen 对 `cmpxchg` 发**成功/失败两个**序
  （0→`monotonic monotonic`、1→`acquire acquire`、2→`release monotonic`、3→`acq_rel acquire`、4→`seq_cst seq_cst`）
  且都带 `align`。
- ✅ MIR：`Rvalue::AtomicRmw{op: Add|Exchange}`、`Rvalue::AtomicCmpxchg`（cmpxchg 取 `{ty,i1}` 的第 0 个）；
  dce/borrow/verify/print 全补；DCE 视为非纯。
- ✅ 测试：运行级 `atomic_rmw_and_cmpxchg_run`（fetch_add→xchg→cmpxchg 成功→cmpxchg 失败→load，全值断言）、
  负例 `atomic_cmpxchg_arity_is_checked`。
- **坑**：`cmpxchg` 必须两个内存序（第一版只给一个 → clang 报 "Expected ordering on atomic instruction"）。
- 门：`check.cmd` exit 0 / **960**。
- 下一步：`_u32` 版本（u32 原子），或转 L8b 其它项（str/String、分配器）。
### 6.24 L8b-3 第三刀：原子操作 u32 版本（2026-12-12）

- ✅ `AtomicBuiltin` 参数化：`{ Load | Store | FetchAdd | Xchg | Cmpxchg } { bits }` + `AtomicOp`/`bits()`；
  解析器认 10 个名字：`atomic_{load,store,fetch_add,xchg,cmpxchg}_u{32,64}`。
- ✅ checker 按位宽选 `AtomicU32/AtomicU64` 指针与 `u32/u64` 值类型；内存序规则与 64 位一致。
- ✅ 运行级：`atomic_u32_ops_run`（fetch_add→xchg→cmpxchg→load→store→load，全部值断言，退出码 0）。
- ✅ 仍有明确拒绝：`atomic_fetch_sub_u64` 等未实现名字 → `E-UNSUPPORTED` "尚未实现"。
- 门：`check.cmd` exit 0 / **961**。
- 原子 v1 至此：类型 + 静态存储 + load/store/fetch_add/xchg/cmpxchg（u32/u64）+ 内存序校验。
### 6.25 L8b-4 最小分配器接口：alloc/free（2026-12-12）

- ✅ 内建：`alloc(size: usize, align: usize) -> *mut u8`、`free(ptr: *mut u8) -> ()`；
  host 侧映射到 **CRT `malloc`/`free`**（静态 CRT 已含，无需用户装任何东西）。
- ✅ checker 校验：参数类型 `usize`；**对齐必须是编译期常量、2 的幂、≤16**（malloc 保证 16），否则 `E-UNSUPPORTED`。
- ✅ MIR：`Rvalue::Alloc` / `Rvalue::Free`；dce/borrow/verify/print 全补；DCE 视为非纯。
- ✅ codegen：模块头无条件 `declare ptr @malloc(i64)` / `declare void @free(ptr)`（未用也无害），
  调用点发 `call ptr @malloc(...)` / `call void @free(...)`。
- ✅ 运行级：`alloc_free_roundtrip_runs`（alloc 64B → 偏移 8 写 u64 42 → 读回 42 → free，退出码 0）；
  负例 `alloc_align_rules_are_enforced`（对齐 3 非 2 的幂、32 超上限都报错）。
- 门：`check.cmd` exit 0 / **963**。
- **v1 限制（已记录）**：仅 host 目标（freestanding 用 alloc 会链接期缺 `malloc` 符号，属显式失败）；
  无 realloc/calloc；无分配器 trait（语言暂无 trait）；String/Vec 可在此接口上继续。
### 6.26 L8b：`#[no_alloc]` 落地（2026-12-12）

- ✅ 属性从"未实现列表"移出：`#[no_alloc] fn` 现在被接受并**强制检查**。
- ✅ 检查位置：MIR 后（DCE 之后、codegen 之前）——`no_alloc_violations()` 找 `Rvalue::Alloc/Free`，
  沿 `Call` 调用图做不动点传播，**直接/间接**用分配器都拒绝（报 `E-UNSUPPORTED`，列出违规函数名）。
- ✅ 测试：`no_alloc_attribute_is_enforced`（直接 alloc 拒 / 间接 helper alloc 拒 / 纯函数放行）；
  HIR 属性契约测试把 `no_alloc` 的例子换成仍未实现的 `#[global_allocator]`。
- 门：`check.cmd` exit 0 / **964**（一次 `slice_index_runs` 因临时文件被占用误报，重跑即绿，与本改动无关）。
- 下一步：`str`/`String`（L8b 最后一块）。
### 6.27 L8b-5 第一刀：`str` 字面量 + `&str` 参数 + `.len`（2026-12-12）

- ✅ 类型层：`str` = **16 字节胖指针** `{ptr, len}`（与 `[u8]` 同构）；`&str` 也 16/8；
  `llvm_ty` = `{ i8*, i64 }`，按聚合传参（不能加 nonnull）；`field_offset` 给两字段偏移。
- ✅ 语法：parser 认 `str` 类型名（`Type::Str`）；字符串字面量类型 = **`&str`**。
- ✅ MIR：`Mir.strings`（字面量字节表，去重）+ `Rvalue::StrLit{index}`；
  codegen 在模块头发 `@.str.N = private unnamed_addr constant [n x i8] c"..."`（转义处理 `"`/`\`/非可打印字节），
  使用点构造 `{i8*, i64}` 胖指针。
- ✅ `.len`：`&str`/`str` 的 `.len` → `usize`（读第 2 字段，复用切片的路径）。
- ✅ 运行级测试 `str_literal_len_and_param_run`：`"hello".len == 5`、`fn len_of(s: &str)` 传参、`len_of("hi") == 2` → 退出码 0。
- ✅ 旧测试更新：`"@@name"` 现在作为普通 `&str` 编译通过（仍不能当 Format）。
- 门：`check.cmd` exit 0 / **965**。
- **v1 不做（下一步 String）**：堆上 `String`、字符串比较/拼接、按字节索引、UTF-8 校验/迭代、`print`。
### 6.28 L8b-6 `String`（堆上字符串）第一刀（2026-12-12）

- ✅ 类型：`String` = `{ptr, len, cap}`（**24/8**，`llvm_ty` = `{ i8*, i64, i64 }`，按聚合传参，**不可 Copy**）；
  parser 认 `String` 类型名；显示/matrix 测试齐全。
- ✅ 内建（无方法/泛型）：`string_new() -> String`、`string_from(&str) -> String`、
  `string_len(String) -> usize`、`string_free(String) -> ()`（显式释放自第 173 轮起需 `unsafe`）。
- ✅ codegen：`string_from` 走模块级 helper `@__man_string_from(ptr, i64)`（malloc + 拷贝循环；
  **只在用到时才发**，避免 freestanding 白背 malloc 依赖；分配失败返回空串，len=0 可发现）；
  `string_new` 是常量 `{ i8* null, i64 0, i64 0 }`；`len/free` 用 `extractvalue` 取字段。
- ✅ 运行级 `string_ops_run`：`string_new()` len=0、`string_from("hello")` len=5、`string_free` 两个 → 退出码 0。
- 门：`check.cmd` exit 0 / **966**。
- **v1 不做**：`string_push/append`（需要 realloc/增长策略）、`String` 与 `&str` 互相比较、拼接、
  UTF-8 校验/迭代、`print`。分配失败返回空串是显式可检测语义（不是静默截断）。
### 6.29 L8c 最小泛型施工图（2026-12-12）

- ✅ `docs/l8/generics-plan.md`：**不做类型构造器/泛型函数**，把 `Result<T,E>`/`Option<T>` 做成
  **prelude 泛型实例化**（按 `(name,args)` 缓存 → 用现有 enum 机制生成名义类型）；
  用户自定义 `<T>` 先显式 `E-UNSUPPORTED`（不静默，P0 纪律）。
- 关键判断：`?` **不需要泛型函数**——`fn f() Result<i64,E>` 是具体实例，编译器按返回类型的 E 检查即可。
- 分步 G1（parser/AST/拒绝）→ G2（实例化 + 同一性缓存）→ G3（构造/match/`?`）→ G4（矩阵/e2e/文档）；`Vec<T>` 最后。
- 失败语义表（用户泛型拒绝、`?` 误用、未实例化裸 `Result` 等）与风险（类型同一性/实例化时机）已写。
### 6.30 L8c G1：泛型语法层 + 显式拒绝（2026-12-12）

- ✅ AST/parser：`Type::Generic { name, args }`（`Result<i64, i64>`、`Option<u8>` 等可解析）；
  `struct/enum` 声明支持 `<T>`（AST `type_params`，语法先认）。
- ✅ **语义层显式拒绝**（守 P0 纪律，不静默接受）：
  - 泛型类型应用 → `E-UNSUPPORTED`「泛型类型 `Name<...>` 的实例化还没实现（L8c G2 先做 Result/Option）」；
  - 用户自定义泛型声明 → `E-UNSUPPORTED`「用户自定义泛型 `Foo<T>` 还没实现」。
- ✅ `Cap<T>` 行为不变（仍走 `Type::Cap`）。
- ✅ 测试：parser 两条（Generic 解析、`type_params` 记录）；lanc 负例两条（泛型应用 / 用户泛型都报未实现）；
  旧 `other_generics_are_rejected_for_now` 改为"语法接受 + 语义显式拒绝"（不再要求 parser 报错）。
- 门：`check.cmd` exit 0 / **969**（一次切片写穿透测试因临时文件被占用误报，重跑即绿，与本改动无关）。
- 下一步 G2：`Result<T,E>`/`Option<T>` 按 `(name,args)` 缓存实例化 + 类型同一性。
### 6.31 L8c G2：`Result`/`Option` 类型实例化（2026-12-12）

- ✅ Resolver 加 `generic_cache: HashMap<(名字, Vec<TyId>), TyId>`（**类型同一性**：同一实参 → 同一 TyId）；
  `Result<T,E>` / `Option<T>` 代入实参后用现有 `define_enum` 生成名义 enum
  （`Ok/Err`、`Some/None`），布局/显示/MIR 类型名全复用现有机制。
- ✅ 负例：实参个数不对 → `E-TYPE-MISMATCH`；裸 `Result`/`Option` → `E-TYPE-UNKNOWN` +
  "这是内建泛型类型，必须写实参"；其它泛型名（`Vec<u32>`）→ `E-UNSUPPORTED`。
- ✅ 测试 `prelude_generics_instantiate_types`：`Result<i64,i64>` 作参数/返回类型通过，
  两处注解在 `--emit-mir` 里是同一类型名；负例三个。
- ✅ **顺手修测试 flake**：`tier2_uefi_boots_in_ovmf` 固定等 8 秒在并行全量跑时偶发假失败
  → 改**轮询最多 30 秒**（看到 0x55 提前结束）。单跑/全量都稳定。
- 门：`check.cmd` exit 0 / **970**。
- 下一步 G3：`Result::Ok/Err`、`Option::Some/None` 的**构造**与 match 解构 + `?` 运算符。
### 6.32 L8c G3（上）：prelude 变体构造 + match 解构（2026-12-13）

- ✅ HIR/解析：`Result::Ok/Err`、`Option::Some/None` 的值形式与调用形式都先落成
  "prelude 变体"节点（实例与下标留给 checker）；match 模式同理（`HirArmPat::PreludeVariant`）。
- ✅ checker：**按期望类型定实例**（函数返回类型 / `let` 注解 / match scrutinee），
  再校验 payload 类型；没有上下文时显式 `E-INFER-AMBIGUOUS`（不猜 `E` 类型）；
  无载荷变体（`None`）带 payload 写法会报错；match 模式按 scrutinee 实例改写成普通变体模式，
  复用现有 tag 分支/穷尽性检查。
- ✅ MIR/codegen：prelude 变体构造降级为 `Aggregate{tag + payload}`（与普通枚举完全同一路径，
  **没有新增 codegen 指令**）。
- ✅ 运行级 `prelude_variants_construct_and_match_runs`：
  `Result::Ok(7)`/`Result::Err(9)` + match → 16；`Option::Some(5)`/`Option::None` + match → 5；退出码 0。
- ✅ 负例 `prelude_variant_without_context_is_rejected`（无上下文构造 → E-INFER-AMBIGUOUS）。
- ✅ **修掉一个 OOM/死循环 P0 级解析器缺陷**：match 分支 body 写成块时（`=> { ... }`），
  parser 不前进、外层 loop 无限 push 诊断 → 51.5GB 分配崩溃。已加"分支必须前进"守卫 + 回归测试
  `malformed_match_arm_does_not_hang`。
- 门：`check.cmd` exit 0 / **973**。
- 剩余 G3：`?` 运算符（parser 后缀 + checker 校验 + MIR 按 tag 分支提前返回）。
### 6.33 L8c G3 收尾：`?` 运算符（2026-12-13）

- ✅ 语法：后缀 `?`（lexer `Question` + AST/ HIR `Try` 节点）。
- ✅ checker：所在函数必须返回 `Result<_, E>`；操作数必须是 `Result<T, E2>`；
  **T 与 E 都必须与函数返回类型一致**（v1 不做隐式 From），`?` 表达式类型 = Ok payload。
- ✅ MIR：inner 只求值一次 → 读 tag → `SwitchInt`：
  Ok 分支取 `EnumPayload` 继续；Err 分支把整个 Result 值写回返回槽并提前 `Return`
  （checker 已保证同构，所以布局一致、无需重新构造）。
- ✅ 运行级 `question_mark_propagates_errors`：`step(x)?` 链（add(1)=Ok(6)、add(-1)=Err(99)）→ 退出码 0；
  负例 `question_mark_rules_are_enforced`：非 Result 函数用 `?`、错误类型不一致都报 `E-TYPE-MISMATCH`。
- **踩坑并修**：`out` 临时若只在 Ok 块里 `StorageLive`，Err 分支 `emit_return` 的
  `release_all_locals()` 会报 `E-MIR-DEAD-NOT-LIVE`；改成**分支前**创建 `out`（live 覆盖两条路径）。
- 门：`check.cmd` exit 0 / **975**。
- L8c 至此：`Result`/`Option` 类型 + 构造 + match + `?` 全通；剩余 `Vec<T>`（要 push/增长策略，单独一步）。
### 6.34 D56 规划核对（2026-12-13）

- ✅ 17 章 P-12 / 19 章 D56 / README 第 11–12 轮 / AGENTS D56 段 / 桌面 `Man应用ui库\docs\Man应用ui库-开发规划清单.md` 均已落盘一致。
- ✅ 边界实测：语言仓库**没有** `ui/`、`src/ui/`、`crates/ui/`、`man-ui` 任何 UI 源码；`Man应用ui库` 仓库存在。
- ✅ 分工核对：语言 AI 只补语言能力（L8/L9），不写控件/布局/渲染；UI 库 U1 依赖
  **`String`/`Vec`/`Result`/`?`/切片** —— 其中 `String`、`Result`、`?`、切片**已完成**，
  **只剩 `Vec<T>`** → 按 §2.1「不修它下一项只能假装完成」，`Vec<T>` 立即提为当前任务。
- 注：UI 规划清单第 48 行的"`String` 进行中；`Vec`、`Result`/`?` 未完成"已过期（本仓库实测已完成 3 项），
  该文件归 UI 库维护，这里不改，只登记状态。
### 6.35 L8c：`Vec<T>` 第一刀（2026-12-13）

- ✅ 类型：`TyData::Vec(TyId)` = `{ptr, len, cap}`（**24/8**，`{ ptr, i64, i64 }`，按聚合传参，不可 Copy）；
  `TypeTable::vec_ty(elem)`；`Vec<T>` 走 prelude 泛型实例化（同一 elem → 同一 TyId，intern 天然保证）。
- ✅ 内建：`vec_new() -> Vec<T>`（T 由期望类型定，没上下文报 `E-INFER-AMBIGUOUS`）、
  `vec_len(Vec<T>) -> usize`、`vec_free(Vec<T>) -> ()`（显式释放自第 173 轮起需 `unsafe`）。
- ✅ MIR/codegen：`Rvalue::VecNew/VecLen/VecFree`（空 `{ null, 0, 0 }`、`extractvalue` 取字段），
  dce/borrow/verify/print 全补；矩阵测试补 `Vec`。
- ✅ 运行级 `vec_new_len_free_runs`（`Vec<i64>`/`Vec<u8>` 空 Vec 的 len==0 + free）→ 退出码 0；
  负例 `vec_new_without_context_is_rejected`。
- ✅ 旧测试更新：`Vec<u32>` 已实现 → 泛型拒绝测试改用仍未实现的 `HashMap<u32>`。
- 门：`check.cmd` exit 0 / **977**。
- 下一步 `Vec` 第二刀：`vec_push`（增长策略：倍增 + malloc/free + 拷贝；每元素类型单独生成 helper）与
  `vec_get`（越界 trap）。
### 6.36 L8c：`Vec<T>` 第二刀（push/get，Vec v1 收口）（2026-12-13）

- ✅ `vec_push(v, x)`：**地点语义**（第一参直接写 `v`，checker 要求可变地点）。
  为什么不用 `&mut v`：v1 借用是**词法**的（无 NLL），连续两次 `&mut v` 会判冲突；
  改用地点语义既避开假冲突，又仍由 checker 强制"必须 `let mut`"。
- ✅ `vec_get(v, i)`：地点语义读；**越界 panic**（helper 里 `idx >= len` → `@l.panic`，与切片/数组同一失败语义）。
- ✅ codegen：**按元素 TyId 生成 helper**（`@__man_vec_push_{id}` / `@__man_vec_get_{id}`，stride=`layout_of(elem).size`）：
  push 用倍增（4→8→16…）+ `malloc`/`memcpy`/`free`；分配失败返回（长度不变，不写坏内存）。
- ✅ MIR：`VecPush/VecGet` 的 vec 字段是 **Place**（不是指针值），codegen 直接 `place_addr`，不需要额外指针类型。
  借用检查**不登记**这两个内建的借用（否则词法借用会误报）；dce 视为"读+写"（不可删）。
- ✅ 运行级：`vec_push_get_growth_runs`（push 10 个、容量 4→8→16、sum=45、len=10 → 退出码 0）；
  `vec_get_out_of_bounds_traps`（越界 2 秒不退出 = trap）；负例 `vec_push_rules_are_enforced`
  （不可变 Vec 拒绝、元素类型不匹配拒绝）。
- 门：`check.cmd` exit 0 / **980**。
- **L8c 收口**：`String`/`Vec`/`Result`/`Option`/`?`/切片全可用 → **UI 库 U1 的语言前置已满足**。
  Vec v1 限制：无 pop/insert/remove/迭代器/切片视图；`push/get` 用地点语义（不是 `&mut v`）。
### 6.37 L9 开工方案：函数指针优先（2026-12-13）

- ✅ `docs/l9/fnptr-closures-plan.md`：盘点确认 **`fn` 类型/函数指针值/间接调用全都没有**；
  而 UI 01 章写明 v1 immediate-mode =「`Msg` 枚举 + **函数指针**」→ **函数指针是 UI 第一语言前置**，比 `dyn` 急。
- 分步：**L9a 函数指针**（类型 `fn(A)->B`、函数当值 `FnRef`、`Callee::Indirect` 间接调用）→
  **L9b 非捕获闭包**（降级成函数指针；捕获闭包显式 `E-UNSUPPORTED`）→ **L9c `dyn Trait`**（需 trait 系统，等 UI 实际 MU-REQ）。
- 失败语义/风险已写：null 函数指针不可能（v1 无 null 可写成 fn）、LLVM opaque pointer 间接调用语法
  `call i64 (ptr %f)(i64)` 必须实测、ABI 与直接调用一致、取地址要用 `fn_symbol()` 同一套命名。
- 下一步实现 L9a 类型层（AST/TyData/layout/llvm/显示/矩阵）。
### 6.38 核对 D57/D58（驱动边界）+ L9a 类型层（2026-12-13）

- ✅ 规划核对：19 章 **D57**（驱动分阶段：早期放 `Pure系统开发/drivers/`，可移植驱动包，启动驱动留系统）
  + **D58**（P0/P1/P2/P3 覆盖顺序）已登记；17 章 **P-13/P-14** 一致；README/AGENTS §D57 段一致。
- ✅ 边界实测：语言仓库**没有** `drivers/`、`src/drivers/`、`crates/drivers/`（符合 D57"语言 AI 不写驱动"）；
  系统仓库 `Pure系统开发\drivers` **尚未创建**（系统侧未开工，不是语言侧问题，仅登记）。
- ✅ 语言原语现状：`volatile { }` 块**已有**（l-borrow/`dce` 注释可证），原子 load/store/RMW/cmpxchg **已有**；
  **缺**：`Volatile<T>`/`Mmio<T>` 类型、`fence`、`repr(packed)`（显式 E-ATTR-UNSUPPORTED）、函数指针（本轮开工）、更多 ARM 目标。
- ✅ **L9a 类型层落地**：AST/parser 支持类型位置 `fn(A, B) -> R`（`-> ()` 可省略）；
  `TyData::Fn{params, ret}`（布局 8/8、Copy、`llvm_ty="ptr"`、标量传参）；`fn_ty()`；
  显示 `fn(i64) -> i64`；矩阵测试补 `Fn`。
- ⚠️ 当前行为：函数名当值仍显式报 `E-RESOLVE-UNDEFINED`（**不是静默错值**）；下一刀做 `FnRef` + 间接调用。
- 下一步顺序（按 D57 原语清单 + L9 计划）：`FnRef`/`Callee::Indirect` → 非捕获闭包 →
  `Volatile<T>`/`Mmio<T>`/`fence`/`repr(packed)` → 更多 ARM 目标。
### 6.39 L9a 收口：函数指针端到端（2026-12-13）

- ✅ 函数名当值 → `HirExprKind::FnRef` → `Rvalue::FnAddr` → IR `@<symbol>`（符号规则与直接调用同一套）。
- ✅ 间接调用：callee 是局部/参数（类型 `fn(...) -> R`）→ `Callee::Indirect{ptr}` →
  IR **`call i64 %fp(i64 %x)`**（opaque pointer 语法；`call i64 (ptr %fp)(...)` 会被 llvm-as 判
  "argument name invalid in function type"——实测确认）。
- ✅ checker：签名按 `fn_sigs` 构造并校验实参个数/类型；非 `fn` 类型调用报 `E-TYPE-MISMATCH`。
- ✅ 运行级 `function_pointers_call_through`：`let f: fn(i64)->i64 = double; f(21)==42`、
  `apply(double, 10)`（函数指针作参数）== 20 → 退出码 0。
- ✅ 负例 `function_pointer_rules_are_enforced`：签名不匹配、调用 i64 → `E-TYPE-MISMATCH`。
- **踩坑并修（P0 级静默错值）**：DCE 的 `Rvalue::Call` 只看 args、**没把间接调用的 callee 指针算作读**，
  于是 `let f = double` 的存指针语句被当死赋值删掉 → 运行时 `call %fp` 用的是未初始化槽（退出码 5）。
  修法：DCE 里把 `Callee::Indirect{ptr}` 也 mark 成读。回归测试已覆盖。
- 门：`check.cmd` exit 0 / **982**。
- L9a 完成；下一步 L9b 非捕获闭包（`|x| x+1` 降级成函数指针；捕获闭包显式 E-UNSUPPORTED）。
### 6.40 D57 原语：`fence(order)` 内存屏障（2026-12-13）

- ✅ 内建 `fence(order: u32 const)`：0=Relaxed 1=Acquire 2=Release 3=AcqRel 4=SeqCst；
  必须是**编译期整数字面量**、范围 0..=4（同原子操作一套校验）。
- ✅ MIR：`Rvalue::Fence { order, ret }`（视为有副作用，DCE 不删）；codegen 发 `fence <name>`。
- **LLVM 实测坑**：`fence monotonic` 被 llvm-as 拒绝（"fence cannot be monotonic"）；
  C++11 的 relaxed fence 本来就是 no-op，所以 **order=0 不发指令**（语义忠实，非静默错值）。
- ✅ 运行级 `fence_emits_barrier_and_runs`：`fence(4)` IR 里出现 `fence seq_cst`、`fence(0)` 无指令，退出码 0；
  负例 `fence_order_rules_are_enforced`：越界（5）/非常量 → `E-UNSUPPORTED`。
- 门：`check.cmd` exit 0 / **984**。
- D57 原语剩余：`Volatile<T>`/`Mmio<T>` 类型、`Cap<Mmio<T>>`、`repr(packed)`、更多 ARM 目标；
  L9b 非捕获闭包仍待做（设计已定：不捕获 → 降级函数指针；捕获显式 E-UNSUPPORTED）。
### 6.41 D57 原语：`Volatile<T>` / `Mmio<T>`（2026-12-13）

- ✅ 类型：`TyData::Volatile(T) / Mmio(T)`，**布局与 T 完全一致**（透明包装；`is_copy` 跟内层）；
  泛型实例化 `Volatile<u32>` / `Mmio<u16>`；显示/矩阵测试/LLVM 映射（`llvm_ty` = 内层、聚合判定跟内层）。
- ✅ 内建：`volatile_new(v)` / `mmio_new(v)`（包成包装类型）、`volatile_read(p)` / `mmio_read(p)`、
  `volatile_write(p, v)` / `mmio_write(p, v)`；读写**必须 `unsafe`**（否则 `E-UNSAFE-REQUIRED`），
  写要求 `let mut` 地点；回调参数类型按内层校验。
- ✅ MIR：`Transparent`（纯值变换）、`VolatileRead`/`VolatileWrite`（place 语义，**DCE 永不删**）；
  codegen 发 **`load volatile` / `store volatile`**。
- ✅ 运行级 `volatile_and_mmio_emit_volatile_ops`：IR 里有 volatile load/store，运行时读写往返正确 → 退出码 0；
  负例 `volatile_rules_are_enforced`（缺 unsafe、对非包装类型读写 → E-UNSAFE-REQUIRED / E-TYPE-MISMATCH）。
- **更正上一轮记录（§6.38）**：主线 `l-*` crates **没有** `volatile {}` 块——之前 grep 到的
  `volatile_depth`/`StmtKind::Volatile` 都在**旧原型** `man-sema`/`man-codegen-llvm` 里，
  主线实际是空白。本轮补的是主线（包装类型 + volatile 指令），不是复用旧块。
- **顺带修测试基建 flake**：整套测试并行时 QEMU 启动/OVMF 偶发超时（`BL` 前缀/0x55 没等到）；
  已把 boot 的等待改成「先给足窗口，再宽限 15 秒轮询加载器前缀」、OVMF 轮询上限 30→90 秒。
- 门：`check.cmd` exit 0 / **986**。
- D57 原语剩余：`Cap<Mmio<T>>`、`repr(packed)`、更多 ARM 目标；L9b 闭包仍待做。
### 6.42 D57 原语：`#[repr(packed)]`（2026-12-13）

- ✅ 布局：`StructDef.packed`；`define_struct_packed` 字段**无填充**（size=Σ字段、align=1），`field_offset` 连续排布；
  `refresh_nominal`/两遍声明都保留 packed；`repr(packed)` 在 **struct 上允许**、在 **enum 上报错**
  （`packed` 只对 struct 有意义）；`repr(Rust)` 等仍 `E-ATTR-UNSUPPORTED`。
- ✅ **LLVM 类型必须也是 packed struct**：`%struct.N = type <{ i8, i64 }>`（尖括号）。
  这个不做就是 P0 错值：LLVM 按 ABI 在字段间插填充 → 逻辑偏移 1、LLVM 偏移 8。
- ✅ **对齐指令**：新增 `place_align()`（packed 字段 / 指针解引用后 = 1，弱承诺永远安全），
  `emit_operand` load、聚合 load/store、标量 store、asm 输出 store、`EnumTag/EnumPayload` load、聚合构造内 store
  全部带显式 `align N`（之前裸 load/store 用 ABI 对齐，packed 下是 UB/错值）。
- ✅ 运行级 `packed_struct_field_access_runs`：`Regs { a: u8, b: u64 }` 的 x/y/写回 z 全对、IR 有 `<{` + `align 1` → 退出码 0；
  l-types 单测 `packed_struct_has_no_padding`（size=9、align=1、b 偏移 1）；负例 packed-on-enum。
- **踩坑实录**：只改 `layout_of` 不够——第一版运行读 `r.b` 得到 0（不是 panic，是**静默错值**），
  原因就是 LLVM 类型没加 `<>` + load/store 没写 align。已按"布局/LLVM 类型/对齐指令三层一致"修完。
- 顺带修测试 flake：`cross_targets_boot_in_qemu` 固定 2 秒等待改成 20 秒轮询串口文件。
- 门：`check.cmd` exit 0 / **989**。
- D57 原语剩余：`Cap<Mmio<T>>`、更多 ARM 目标；L9b 闭包待做。
### 6.43 D57 原语收口：`Cap<Mmio<T>>` + 嵌套泛型 `>>`（2026-12-13）

- ✅ 类型：`Cap<Mmio<T>>` 由现有 `TyData::Cap` + `TyData::Mmio` 组合而成（能力本来就不 Copy/不可铸造）。
- ✅ 内建（全部 `unsafe`，否则 `E-UNSAFE-REQUIRED`）：
  - `cap_from_mmio(addr: usize) -> Cap<Mmio<T>>`（**内核/引导代码铸能力**；T 由类型上下文定，无上下文 `E-INFER-AMBIGUOUS`）
  - `cap_mmio_read(cap, index: usize) -> T`（地址 = cap + index*sizeof(T)，volatile load）
  - `cap_mmio_write(cap, index: usize, value: T)`（volatile store）
- ✅ MIR/codegen：`CapFromRaw`（`inttoptr i64 → ptr`）、`CapMmioRead/Write`
  （`mul idx,stride` + `getelementptr i8` + `load/store volatile ..., align 1`）；dce/borrow/verify/print 全补。
- ✅ **解析器支持嵌套泛型闭合 `>>`**（`Cap<Mmio<u32>>` 不再被词法 `Shr` 卡住）：
  新增 `eat_gt()`，遇到 `>>` 吃掉一个、余下一个记 `pending_gt` 供外层类型闭合。
- ✅ 运行级 `cap_mmio_access_runs`：数组地址 → 铸能力 → 写 index 1 = 7 → 读回 7 → 退出码 0；
  IR 有 `inttoptr` 与 `volatile`。负例 `cap_mmio_rules_are_enforced`（缺 unsafe / 类型不是能力 / 铸能力无上下文）。
- 门：`check.cmd` exit 0 / **991**。
- **D57 语言原语清单已齐**：原子/内存序、`fence`、函数指针、`Volatile<T>`/`Mmio<T>`、`repr(packed)`、
  `Cap<Mmio<T>>`；剩"更多 ARM 目标"属构建矩阵（L7d），不是新语言特性。
- 下一步建议：回到 **L9b 非捕获闭包**（UI 回调），或按 UI 库 MU-REQ 补能力。
### 6.44 L9b：不捕获环境的闭包 = 函数指针（2026-12-13）

- ✅ 语法：`|x: i64, y: i64| -> i64 { ... }`，零参写 `|| -> () { ... }`；
  v1 要求**参数类型和返回类型都写**（语义层要立刻得到 `fn(...) -> R`），否则 `E-PARSE-TYPE`。
- ✅ 实现方式：**resolver 反糖成匿名 HirFn + FnRef**（不新增 HIR 节点）：
  - 闭包 FnId = `closure_base + 序号`（base = 顶层函数个数），解析完顶层函数后按序追加到 `hir.fns`；
  - body 在**全新作用域**解析 → 引用外层局部 = 捕获；
  - 捕获检测：`lookup_scoped` 返回声明所在作用域下标，小于闭包 floor 就报
    `E-UNSUPPORTED`「闭包捕获环境（变量 `x`）v1 还没实现」+ 明确替代方案。
- ✅ checker/MIR **零改动**：闭包已经不是新表达式，而是普通 `FnRef` → `FnAddr` → 函数指针。
- ✅ 运行级 `non_capturing_closures_are_function_pointers`：`|x| x+1` 存进 `fn(i64)->i64`、当实参传、
  零参闭包调用 → 退出码 0；负例 `capturing_closures_are_rejected`（捕获 → E-UNSUPPORTED）。
- 门：`check.cmd` exit 0 / **993**。
- L9b 完成；L9 剩 `dyn Trait`（需要 trait 系统；等 UI 库 U2/U3 实际 MU-REQ 再做，不阻塞 U1）。
### 6.45 `Vec` 常用操作补全：pop / set / clear（2026-12-13）

- ✅ `vec_pop(v) -> T`：**空 Vec panic**；长度减一后返回最后一个元素（位置语义，第一参要 `let mut`）。
- ✅ `vec_set(v, index, value)`：**越界 panic**；按 stride 写回（align 1）。
- ✅ `vec_clear(v)`：长度归零、**保留容量**（不释放内存）。
- ✅ codegen：按元素 TyId 生成 `@__man_vec_pop_{id}` / `@__man_vec_set_{id}`（边界检查 → `@l.panic`）；
  `vec_clear` 直接 `store i64 0` 到 len 字段。
- ✅ 运行级 `vec_pop_set_clear_runs`（push ×3 → set(1,22) → pop==30 → len==2 → clear → len==0）→ 退出码 0；
  失败语义 `vec_pop_on_empty_traps`（2 秒不退出 = trap）。
- 门：`check.cmd` exit 0 / **995**。
- Vec 现有 API：`vec_new/vec_len/vec_free/vec_push/vec_get/vec_pop/vec_set/vec_clear`（迭代可用 `while` + `vec_len`/`vec_get`；`vec_free` 自第 173 轮起需 `unsafe`）。
- UI 库 U1 需要的容器能力已够用；下一步可做 `String` 拼接/比较（文本布局用），或按 MU-REQ 补。
### 6.46 `String` 追加 + 按字节比较（2026-12-13）

- ✅ `string_push_str(s, &str)`：追加 + 倍增增长（位置语义，第一参 `let mut`）。
- ✅ `string_eq(a, b)`、`string_eq_str(s, &str)`、`str_eq(a, b)`：**按字节比较**（长度不同直接 false）。
- ✅ codegen：`@__man_str_eq` / `@__man_string_push_str` helper，**只在被用到时发射**
  （它们引用 `malloc`/`memcpy`/`free`，freestanding 下多发定义会链接失败——boot 测试踩到）。
- ✅ 运行级 `string_push_and_eq_runs`：3 段拼接 → len 11 → 与字面量/另一个 String 比较相等/不等；
  再追加 20 次（倍增边界）→ len 31 → 退出码 0。
- 门：`check.cmd` exit 0 / **996**。
- String API：`string_new/from/len/free/push_str/eq/eq_str` + `str_eq`。
- 下一步：`format`/`print`（L5-format B–E），或 UI MU-REQ。
### 6.47 L5-format 阶段 D：`format(fmt) -> String`（2026-12-13）

- ✅ `format("x=@x ok=@{true} n=@{3i32} neg=@{(-7i64)}")`：**编译期把格式串展开**成
  `string_push_str` / `push_i64` / `push_u64` / `push_bool` 写入序列，**运行期不解析格式串**。
- ✅ `@name` 在 resolver 统一改成 `Interp(Local)`：checker 现在**真的做类型检查**（之前 `Named` 逃过检查），
  并把它算作"读取"（不再误报 `W-UNUSED-VARIABLE`）。
- ✅ 支持的内插：整数（符号/零扩展到 i64 后转十进制，i64::MIN 也正确）、`bool`（true/false）、`&str`。
- ✅ codegen helper 只在用到时发射：`__man_string_push_i64` / `_u64` / `_bool`（+ 复用 push_str）。
- ✅ 运行级 `format_builds_string_from_interpolation`：`x=@x ok=@{true} name=@{3i32} neg=@{(-7i64)}`
  生成 `"x=42 ok=true name=3 neg=-7"` → 退出码 0；负例 `format_rejects_plain_string_argument`（普通串 → E-FORMAT）。
- 门：`check.cmd` exit 0 / **998**。
- 阶段 D 剩余：`print`（stdout sink）、`format_into`（无堆 sink）、浮点格式化；阶段 E（trait 统一）仍等待 trait 系统。
### 6.48 L5-format D：`print(fmt)`（stdout sink）（2026-12-13）

- ✅ `print("hello n=@n ok=@{true}\n")`：**编译期展开**成 String 写入序列，最后 `\@__man_print_str(data, len)` 写 stdout
  （**不建中间 String**，规划规则 5）。
- ✅ 按平台选 stdout：Windows → `__acrt_iob_func(1)`；其它 CRT → 读 `@stdout` 全局；`fwrite` + `fflush`。
- ✅ helper 只在用到时发射（freestanding 无 libc/CRT：用 print 会链接失败，属预期；内核输出走以后 `kprint`）。
- ✅ 运行级 `print_writes_formatted_output`：stdout 出现 `hello n=7 ok=true`、退出码 0；
  负例 `print_rejects_plain_string_argument`（普通串 → E-FORMAT）。
- 门：`check.cmd` exit 0 / **1000**（里程碑：测试数破千）。
- 阶段 D 剩余：`format_into`（无堆 sink）；阶段 E（trait 统一）等 trait 系统。
---

### 6.49 L5-format D：浮点格式化（2026-12-13）

- ✅ `@{expr}` 接受 `f32`/`f64`：checker 放行 `TyData::Float`；MIR 新增 `FormatPart::Float`，
  borrow/dce/verify/print 四个 match 点同步补臂。
- ✅ codegen：`@__man_string_push_f64` + `@__man_push_fixed6`，**纯整数/浮点指令展开、不走 `snprintf`**；
  `f32` 先 `fpext` 成 `f64`。规则：最多 6 位小数、四舍五入、去尾零；`|x|≥2^64` 指数形式；
  `NaN`/`inf`/`-inf`；`-0.0` → `-0`（写进 `docs/l5/formatting-design.md` 阶段 D）。
- ✅ 运行级 `format_interpolates_floats`、打印特殊值/大数 `print_float_special_and_large_values`。
- **坑（已记录 HANDOFF §6-12）**：负号必须先取 `|x|` 再拆位数；`select` 成 `-abs` 会让 `fptoui` 吃到负数 → poison
  （实测 `-0.5` 打成 `-0.051617`、`-1e20` 打垃圾）。
- 门：`check.cmd` exit 0 / **1002**。

### 6.51 L5-format D 阶段 B：`format_into`（2026-12-13 第 99 轮）

- ✅ 签名 `format_into(buf: &mut [u8], fmt) -> Result<usize, usize>`（D59）：`Ok(写入字节数)` /
  `Err(所需字节数)`；容量不足**不越界写**（`Err` 时缓冲区内容未定义）。
  `&mut 数组` 实参走 L8 unsizing 强转；`&mut [u8]` 形参直接可用。
- ✅ 实现：MIR `Rvalue::FormatInto { buf, parts, ret }`；片段 helper
  `@__man_fmt_copy` / `@__man_fmt_{i64,u64,bool,f64}`（「放得下才写」+ 累计 pos），
  `pos <= cap` 造 `Ok`/`Err`（tag 0/1 + payload@`enum_payload_field_offset`）。
  浮点/整数数字逻辑与阶段 D 共用 `__man_fmt_digits` / `__man_fmt_fixed6_buf`（无 CRT、无堆）。
- ✅ 运行级 `format_into_writes_bytes_and_reports_size`（逐字节 + 23 字节 + 小缓冲区 Err(5) 不写 + 正好 5 字节 Ok(5)）；
  负例 `format_into_rejects_non_buffer_argument`（E-TYPE-MISMATCH）、
  `format_into_rejects_plain_string_argument`（E-FORMAT）。
- ✅ 顺带重构：`format`/`print` 的片段降级抽成 `lower_format_parts()`；浮点 helper 拆成
  `fmt_*_buf` 核心 + String/into 两个薄包装（一份实现，两个 sink）。
- 门：`check.cmd` exit 0 / **1005**。
- ⚠️ **环境坑**：`%TEMP%` 被测试产物（`manc-*`/`lanc-*`/`l-types-*`/`man-dap-*`）堆到约 7 万项时，
  Windows 起新 exe 报 `os error 5（拒绝访问）`，一批 `run_in` 测试假红；清理 3 万项 + 重启后恢复
  （已记 HANDOFF §6-13）。

### 6.52 L5-format D 阶段 C：`kprint`（2026-12-13 第 100 轮）

- ✅ `kprint(fmt)`：UART sink（COM1 `0x3F8`，`outb` 逐字节）；**只在 x86 `--freestanding` 可用**
  （D60）：`Target` 新增 `arch`/`freestanding`，checker 拒绝其它目标（E-UNSUPPORTED）。
- ✅ codegen：`@__man_kprint_byte`（inline asm `movw $0x3F8,%dx; outb %al,%dx`）+
  `@__man_kprint_bytes`；整数/浮点/布尔复用 `fmt_*` 缓冲 helper（无堆、无 CRT）。
- ✅ **P0 级坑（顺手修）**：helper 函数体原先排在用户函数前面 → `.text` 顺序 = IR 定义顺序 →
  `_start` 偏移镜像基址，`ld.lld` 契约断言失败。改成 `helper_tail` 在所有用户函数之后追加。
- ✅ 运行级 `kprint_writes_formatted_text_to_uart`（QEMU 串口 `BLx=42 ok=true f=1.5`）；
  负例 `kprint_rejected_outside_x86_freestanding`（E-UNSUPPORTED）。
- 门：`check.cmd` exit 0 / **1007**。

## 6.53 交接快照（2026-12-13 第 100 轮）

- **HEAD `adf702f`；`check.cmd` exit 0 / 1007 测试；工作树干净；已推 `main`。**
- 最近提交（旧→新）：…`bf81b9e`(print)、`01f9aba`(交接重写)、`b406d78`(浮点格式化)、
  `44881a5`(状态源同步)、`5cbd209`(format_into)、`75e92ba`(状态源同步)、`adf702f`(kprint)。
- **本轮已完成（不用重做）**：`adf702f` `kprint` + 清单 §6.52；实测在 `21-实测记录（第5轮）.md` §86；
  决策 D60 记在 19 章。
- **下一步优先级**（HANDOFF §5 有锚点）：
  1. UI 库 MU-REQ（按 `Man应用ui库\docs\Man应用ui库-开发规划清单.md`）
  2. `dyn Trait`（L9c）等 trait 系统；更多 ARM 目标属 L7d
- **新窗口第一件事**：读仓库根 `HANDOFF.md` → 跑 `scripts\check.cmd` 确认 exit 0 / 1007 → 从上面第 1 项开始。
- **停止规则不变**：缓存 >900M token → 顶部写 `⛔ STOPPED` 并收尾；未超则自动继续下一轮。

---

## 长期路线（非当前 Gate-L）：Man 语言族平台（MLF）

> 用户 2026-12-18 明确：**Man 是地基；以后其他语言作为 Man 的衍生语言**。本计划只作长期路线，不改变当前 Gate-L/编辑器/Pure 顺序。

- 计划正文：仓库 `docs/strategy/man-language-family-platform-plan.md`（桌面副本已归档）。
- **Gate-L 前（当前）**：不实现语言族/宏/GC/UI/游戏平台；只在做 GL-11/GL-08/GL-11e 等时记录平台就绪约束（公共 MIR/IR、C ABI、WASM、调试/source map、FFI、编译器平台）。
- **Gate-L 后**：MLF-0 设计门（只设计、ADR、选试点）；MLF-1 平台契约（公共 IR/ABI、编译器平台、前端 SDK、宏/DSL 可选）；MLF-2 第一个衍生语言 + 宿主运行时；MLF-3/4 生态与稳定。
- **建议**：Gate-L → 编辑器 Gate-E 按 D72 开工；MLF-0 设计可并行；MLF 实现放独立实验仓库/分支，不破坏核心、不阻塞编辑器/Pure；每阶段由用户裁决。
- 成功标准不是“语言数量”，是真实可维护、可调试、可安全运行的衍生语言/宿主运行时与共享契约证据。
