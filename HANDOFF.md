# Man 交接（2026-12-23 17:35 开工；清单冻结）

> **当前：17:35 用户“暂时就先这样。开始动工”——清单冻结、工程恢复（HOLD 解除）。** D112/D113 已定案；**暂不再加功能/改清单**（除收口/错误）。**恢复顺序**：①repair FI-FIND-01（P0）/02（P1）→verify clean VM 复测→C+3；②主线 B5-R25+（主线会话恢复）；③H3 8h 今晚 22:00（C+2 worktree）；④verify 29 FI 剩余（Windows/C03/E01-E02）；⑤independent P10 定稿→P11；⑥docs 手册索引；⑦F-03/F-02。**AIs 恢复；mainline/repair 外部 AI 需恢复会话。** 本文件为当前唯一交接；总入口 `规划清单/Man计划总览-2026-12-23.md`。
>
> **不写通过/发布**：Gate-L NOT PASSED；1.0 未完成；**D121–D124：整个 Man 语言设计彻底完成前不发布；不向 GitHub Release 发布任何产物（主线停 release.yml 的 Release publish；其他 GitHub/源码/提交/CI 正常）；内部测试包仅本地；已有 dev-latest=R27 历史不新增**；无发布；C+2 保留缺陷候选；C+3 冻结候选**非 release-ready/未发布**（发布由用户；当前不建议）；P0 不 waiver；L2。

## 1. 当前状态（以实测/证据为准）

- **主线**：**B5-R27 完成（17:35 恢复后第 3 轮）**——**GAP-03（P0）续：共享重借用自 `&mut` 的根排他读**：`let a=&mut x; let b=&*a; let y=x`（及 `let s:&i64=a`、`c=&*b`、`c=b`）旧允许 → 现 `E-BORROW-CONFLICT`（Rust E0502 对照）；`RefBase.base_mut` + `Borrow.soft_shared`（有效 kind=Mut、渲染 `&`、按共享多持有者）+ 经源/派生读豁免（读 `*a`/`*b`/`*c` 允许）+ soft-soft 同源共存（`[r,r]`/`s1=&*r; s2=&*r`/`s2=&*s1`）；`borrow_soundness` 45→46（+1 测试：6 冲突+5 正例）；测试 **1773**；`checks` 401/0/1；`method_receiver` 9；无新诊断码（102）；GAP-03 仍 OPEN（参数重借/match 来源/多来源歧义边界）；**全量门尝试1 通过 19:53:11–20:06:57（826.3s；1773/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0）**；**R27 ci success + release success（dev-latest=R27）**；IR-36（D118）C+2 归档/fixtures 还原+P12 复核；P11 `b831db43` 关 FI-FIND-01/02；**C+3 已冻结为候选（D119，用户接受；E4 9b504a93/归档 candidate-c3-9b504a93；非 release-ready/未发布；发布由用户，当前不建议）**；P13 `f8811bdb` 核实冻结/Windows FI 审阅；**IR-38 [P2] OPEN**（D03 诊断缺口；携带）；verify `c0979857` 归并 29FI **22/7/0/0**；**H3 22:00**。
- **R26 摘要**：**B5-R26 完成（17:35 恢复后第 2 轮）**——**GAP-03（P0）重借用链的根贷款**：`let a=&mut Vec=&mut v; let b=&Vec=&*a; vec_push(v,2); use b` 旧允许（R23 边界）→ 现 `E-BORROW-CONFLICT`；`Borrow.ancestors` + `ref_bases`（最终根/路径/祖先链）+ 事实改挂最终根 + 创建/经派生访问排除祖先持有者事实；`&*a`/`&mut *a`/共享链/三级链/写·移·析构根/源写均拒绝；正例（NLL 交替、读源/读派生、写后源）保留；`borrow_soundness` 44→45；测试 **1772**；`checks` 401/0/1 ignored；无新诊断码（102）；GAP-03 仍 OPEN；**全量门尝试2 通过 19:07:35–19:23:09（934s；1772/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0）**（尝试1 18:58:53–19:04:27 仅 2 测试受并发 E4 `checks` 共享 `%TEMP%` 固定目录影响 → 测试临时目录 pid 化；test-only）；**R26 ci success + release success（dev-latest=R26）**；E4（`9b504a9`）CI success；修复 491/verify 492（E4 归档 `candidate-c3-9b504a93`/clean VM 进行中）。**R25 完成**（E01/E02 证据；见下）；**B5-R28+ 待续**（R27 见上）。
- **R25 摘要**：**B5-R25 已启动（17:35 恢复后首轮）**——29FI **E01/E02 P0** 候选 C+2（E2 `be292d70`）证据重生成：E01 conformance **15/0**（108+118=226；groups 226/226；target 15；H2 diff 8/12/6；opt_levels 5；wall 194.74s）、linux_elf equal/smoke OK、probes 8/0（regression 10）、grammar 5/0（69/17/11/95）；E02 `cargo test` **1747/0/6**（=E2 gate cargo-passed；+2 reruns=1749）、H1 **120 PASS**、H2 **30 PASS**（seed 2026122301）、fuzz smoke 2000/1000/500；C+2 worktree clean；**E01/E02 仍 OPEN（H3 8h 待 22:00；P10 定稿 `59b643d5`；29FI 16/11/2/0；D114 C+3 无 B5；不写 29/29）**；**联动 repair-485**：`checks.rs` install 夹具（payload `files`/sha256 + Windows git-bash sha256 stub/POSIX PATH；`install*` 5/5；仅 tests 夹具，crates 生产代码 0 改动；测试仍 **1771**）；**全量门尝试2 通过 18:18:43–18:32:07（803.9s；1771/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0）**（尝试1 17:58:57–18:04:26 仅 `install_sh_installs_and_uninstalls`：repair-485 新校验 vs 旧夹具 → 修夹具后绿）；**R25（`b7ed0596`）ci success + release success（dev-latest=R25）**；**B5-R26–R40 待续**；B5 不入候选；B4-R24 收口 `c5f02341`（1771；门 1163.8s + QEMU 8/8）不变。
- **候选**：**C+2 冻结 E2=`be292d70`**（源 F2b=`dee27428`；base C+1 E=`6881e9a3`）；载体 `Man大文件\candidate-c2-be292d70`；C/C+1 归档保留；release `51250121568` success、9 项/Strict/audit/WSL rpm 23/clean-SDK/clean Win11/P8 `dcc6f47f`/verify `33c65cbb`；**非 release-ready、未发布**。
- **F-04**：**`CLOSED_WITH_LIMITATIONS`**（用户签核；independent P9 `8c4550f3`；**非全过**）：限物理/真机、arm64 clean VM、Inno 内部、硬断电/磁盘满（Linux 子集已做含 2 gaps；Windows/物理/后期未做）、同 clean Win11 VM/无 checkpoint、RHEL/Rocky 9 不支持、C 历史无 SBOM/审计 self-consistency。记录：`docs/l9.5/f04-closure-with-limitations-2026-12-23.md`。
- **F-03/F-02**：**F-03 OPEN**；**F-02 余项 OPEN**；F-03 不跟随 F-04 关闭。
- **29 FI**（verify `b680d0de`/`bf066a1a`）：EXECUTED_VERIFY **15** / PARTIAL **11** / NEEDS_MAINLINE **2**（E01/E02，P0）/ NEEDS_DRILL **1**（C03）；A 组 7/7；Linux 子集；B07 Rocky10 dnf PASS（SELinux Enforcing/AVC=0）；**不是 29/29**；**B5-R25 已在候选 C+2 重生成 E01/E02 证据（conformance 15/0、probes 8/0、cargo test 1747/0/6、H1 120/H2 30 PASS）；P10 定稿 `59b643d5`（FI-FIND-01 P0/IR-31、-02 P1/IR-32；IR-30 关）；29FI 现 16/11/2/0（C03 限定 PASS；E01/E02 仍 NEEDS_MAINLINE：2）；repair-485 `28cecbb6` + verify 19/19 PASS（`6f169526`）；D114：C+3=C+2 E2+repair-485（无 B5；install.sh 第 10 资产；未构建/未发布）；H3 8h 待 22:00；**verify `66659c02` 回填 29FI：E01 EXECUTED / E02 PARTIAL（H3 待）→ 17/12/0/0**；verify `66659c02` 回填 **E01 EXECUTED / E02 PARTIAL（H3 待）→ 17/12/0/0**；E01/E02 仍 OPEN 待 H3/P11**。
- **新 gap（待修；repair 未交付；independent P10 初步：FI-FIND-01 P0 / FI-FIND-02 P1；P10 未定稿/未提交，HOLD）**：
  - **FI-FIND-01（D01，阻断；independent P10 初步定级 P0；待 P10 定稿）**：`install.sh` 升级/回滚不校验 payload；旧包 `bin/lanc` 截 0 字节仍 `--force` rc0；`lanc --version`/doctor 无输出 rc0 → 静默损坏安装；有效包重装恢复；tar 级损坏已捕获。
  - **FI-FIND-02（B08，F-02；P10 初步 P1）**：Linux fresh 安装 ENOSPC 留半装（无 manifest）；`--uninstall`/`--force` 拒绝；恢复=手工 rm -rf。
- **readiness c2**：**EVIDENCE 4 / PARTIAL 22 / MISSING 0 / ENV 4 / BLOCKED 1 / DEFECT 0**；REL-07 PARTIAL；`release_gate_ready=false`；P10 草案（未定稿/未提交）：**33 发现；CLOSED_BY_REVIEW 15（含 IR-30）；CLOSED_WITH_LIMITATIONS 1；FIXED 4；PARTIAL 4；OPEN 9（P0 4：IR-01/02/03/31；P1：IR-32；P2：IR-24/28/29/33）**；IR-30 → CLOSED_BY_REVIEW（文档已补；待定稿落库）；readiness 未反映 2 gaps；F-01 closed；IR-26/27/25 closed。
- **H3/IR-24**：**已重排今晚 22:00**（C+2 worktree 8h 后台 job；`C:\ManVM\h3-overnight-c2.log`；非 Windows 定时任务，会话/主机重启需重排）；IR-24 OPEN。
- **C+2/C+3**：**C+2 含 install.sh 缺陷 → 不可 release-ready/发布阻断**；修复→clean VM 复测→**C+3 待 Lead/用户定**→verify/independent P11；C+2 E2 保留为缺陷/证据候选，不静默改；**无发布**。
- **P10 初步（未定稿/未提交）**：FI-FIND-01 **P0**；FI-FIND-02 **P1**；F-04 `CLOSED_WITH_LIMITATIONS` 不变（§3 已同步 15/11/2/1；FI-FIND P0/P1）；IR-30 → CLOSED_BY_REVIEW（P10 草案；文档已补；待定稿落库）；IR-29 仍开；readiness 4/22/0/4/1/0 未反映 2 gaps（待 P10/verify）。
- **C+3/E4（D114–D117；Lead/repair/verify）**：E3 `f989ef49` CI 红（install 夹具，同 R25 尝试1）→ **D115**：E4=E3+仅 `checks.rs` test-only install 夹具（来自 B5-R25 `b7ed0596`；无 B5 产品）；**D116** 本地重打 fallback；**D117** E4 head `9b504a93` 固定/不新增 E5；E4 CI 绿前提；install.sh 仍 `38645def`；10 项；clean VM/P11 待；由 Lead/repair/verify 推进（主线不参与/不入候选）。**历史提醒（18:4x）**：C+3 CI 提醒（18:4x 核对）：candidate-c3 `E3 f989ef49` CI 失败 = Linux-full `cargo test` + windows Tests 均在 `install_sh_installs_and_uninstalls`（`checks.rs:2357`；`manifest.json has no verifiable files/bytes/sha256 list`）——与 R25 尝试1 同根因（repair-485 新 install.sh 需 `files` sha256，C+2/C+3 测试树仍是旧夹具）。主线 R25 已在 main 修 `crates/lanc/tests/checks.rs` 夹具（test-only；R25 CI 绿）；**C+3 仅重打原树则 CI 仍红** → 需把该 test-only 夹具修复纳入 candidate-c3（新 E/F；会改 candidate 树/资产 hash；需 Lead/verify/repair 定），或由 Lead/verify/repair 另定方案；C+3 当前非 release-ready/未发布。
- **AI 状态（17:35 恢复）**：verify 恢复（FI 复测/29 FI 剩余/Windows/C03/readiness）；independent 恢复（**P10 定稿→P11**）；docs 恢复（手册索引/QEMU CI/R-05）；repair（外部，**请恢复并领 FI-FIND-01/02**）；mainline（外部，**已恢复：B5-R25 E01/E02 证据重生成完成；B5-R26 GAP-03 重借用链根贷款完成；B5-R27+ 待续**）；Lead 统筹/Windows FI/F-04-F-03/收口。
- **D113 用户确认（17:3x，“都按你的建议来”）**：第一遍上限默认 **8s**/硬上限 **30s**（加载未完成不切断；加载完成且第一遍超 8s/放不完→强切锁屏）；菜单 **≤60% 屏高**、内部滚动；Alt+Tab **每窗口一图标**（多窗口计数/多图标；视觉仅图标）；D113 作为 **BOMB-UI6/7 新增 Must**（既有 Must 不删）；加载完成且已完整≥1遍→锁屏；默认不循环/可循环到加载完成；失败回退静态/不阻断。
- **D113 用户要求（17:2x）**：垃圾桶（用户命名/桌面图标可删/文件管理器打开）；底部任务栏（菜单按钮固定最左不可移除；运行应用居中）；Win 键菜单（应用+设置/顶部左按钮/右侧列表/限高/下→上）；Alt+Tab 图标-only；紫色彼岸花系统图标；Lottie 彼岸花开机动画（默认一次不循环；可替换/可循环；加载并发；至少完整一遍；加载完成且第一遍过长→强制切断→锁屏；失败回退）；Pure 25；BOMB-UI6/7 新 Must；设计稿未实现；HOLD。
- **D112 用户确认（17:1x）**：接受 Firefox 隔离 Linux VM/PCK（非原生；自研浏览器后置/不进 1.0）与目录/构建白名单归安全中心→文件与执行保护（非网络安全组）；**BOMB-01 追加 BOMB-APP6..8 新增 Must（既有 Must 不删）**；D112 定案、设计稿未实现；HOLD。
- **战略/Pure**：服务器线删除（D108）；聚焦嵌入式+独立生态（D109）；Xtensa Tier3 规划+spike（不入 Gate-L/1.0 must；语言零改动）；8/16 仍不做；Pure 设计 **D110**（CLI/凭据/改密）、**D111**（文件索引 DB/安全组/可疑痕迹/IP 国家风险）、**D112**（默认 Firefox via 隔离 Linux VM/PCK、图片查看/编辑、视频、目录/构建白名单；用户 17:1x 确认）均设计稿未实现/不新增 Gate。NPU 实机延后（D106）。

## 2. 决策摘要（详细 `设计文档/19`）

- **D103**：1.0 = Gate-L + 全部设计清单项；**D108**：服务器线从设计文档/1.0/路线图删除（保留 std/Pure 内部基础；GAP-27/服务器 profile 删除）；**D109**：Xtensa Tier3/嵌入式 32 位优先/独立生态开放/Pure 安全口径/F-04 带限制关闭/F-03 OPEN/恢复优先级；**D110**：Pure CLI/每窗口 step-up/凭据不写内核（TPM 密封、Argon2id）/不映射密文/改密多因子+带外确认/IP 仅风险信号/禁自定义加密；**D111**：文件索引 DB/安全组/可疑痕迹/IP 国家风险；**D112**：默认 Firefox（隔离 Linux VM/PCK，非原生；自研浏览器后置/不进 1.0）、图片/视频、目录/构建白名单（非网络安全组）；禁自定义加密；**D111**：文件索引 DB 默认关（元数据默认/内容 opt-in）、安全组（本地 Security Group，原防火墙）、可疑痕迹必记、IP 国家风险（跨国家+敏感操作 step-up+详细事件+通知+冷却，不自动封禁/不云查 GeoIP）。
- **D104–D106**：NPU 模拟/华为 Ascend/真实卡延后；**D107**：候选资产集；**F-01**：CLOSED_BY_REVIEW（元数据；C 历史无 SBOM 限制保留）；RHEL/Rocky **10+ 支持、9 不支持**（用户已接受；README/§18.8/release notes 已补）。
- **1.0 定义**：Gate-L + 其余设计清单项（服务器除外，其余无排除项）；硬边界保留（8/16、XT/AT、macOS host/target、Windows 内核驱动/反作弊、WebView/Electron、C++ ABI/动态加载、通用 Web/后端/云原生）；Xtensa Tier3 不入 1.0 must。

## 3. 清单/文档（整理中；总入口 `Man计划总览-2026-12-23.md`）

- 规则：`AGENTS.md`；Gate：`规划清单/Man三环Gate清单.md`；待修：`规划清单/Man语言-待修清单.md`；分工：`规划清单/Man并行AI分工与协作.md`；发射/战略/应用/暴力测试：`BOMB-01全栈首发清单.md`、`全栈炸弹首发与野蛮生长.md`、`Man-App应用版路线.md`、`Man语言暴力测试规划.md`；交接索引：`Man交接清单.md`。
- 设计：`设计文档/README.md`、`19`（D108–D112）、Pure `14 §12`（CLI/凭据/改密）、`22`（安全架构/文件索引/安全组/IP 风险/目录白名单）、`13 §8.1`（文件索引）、`12`（凭据/远程注记）、`23`（默认浏览器）、`24`（图片/视频）；spike：`docs/l9.5/xtensa-tier3-spike-plan-2026-12-23.md`。
- 当前值：`status/manifest.json`（已对齐 C+2 冻结/F-04/HOLD/P10；`worktree_clean=false` 含 verify/independent WIP 说明）；readiness `docs/l9.5/verify-release-readiness-2026-12-23-c2.*`；F-04 记录 `f04-closure-with-limitations-2026-12-23.md`。
- 本次整理改动：AGENTS/HANDOFF/并行分工/三环/待修/交接/BOMB/全栈/Man-App/暴力测试/README/manifest/Pure AGENTS/README + 总览；**HOLD 期间只核对，不开始工作；清单仍会继续改。**

## 4. 待用户/Lead 决策/动作

1. **清单整理完成确认**：Lead 完成精修 → 各 AI 核对 → 用户/Lead 宣布“开始”；**当前 HOLD**。
2. **修复 FI-FIND-01/02**：repair AI（用户已开；Lead 不派修复子智能体）；修后 verify clean VM 复测；F-02/F-03；P0/P1 定级 independent P10。
3. **主线 B5-R27+ 继续**（R25/R26/R27 已完成；E01/E02 P0 仍待 H3/P11；B5-R28+ 待续）。
4. **H3 8h overnight 重排**（清单/开工后；C+2 worktree；IR-24）；**Windows clean VM FI**（B01/B02/B03/B04/B05/B08/B09/D01/D03/D04/E03；Lead/用户）；**C03 抓包**；Linux 后期中断补测（可选）；物理/arm64/真实断电逐项用户签。
5. **F-03/F-02 关闭**（F-02 余项、FI 修复/复测、H3、P0、IR-22/29/33（+IR-24/28）、independent/Lead）；**C+2 发布/C+3 决策**（用户；当前非 release-ready/未发布）。
6. **Pure/嵌入式/独立生态**：D109–D111 设计；嵌入式 32 位先便宜 MCU；Xtensa Tier3 spike；Pure 安全/CLI/文件索引/安全组/IP；均不抢主线（Gate-L 后发力）；设计/需求稿未实现。
7. **独立评审 P10**：FI-FIND-01/02 定级、F-04/F-03 口径、IR-29/33/28、IR-30 落库、readiness；**草稿已交/未定稿/未提交；HOLD 只读/待命**。
8. **不收尾/不发布**：Gate-L NOT PASSED；1.0 未完成；无发布；P0 不 waiver；L2；C+2 非 release-ready；F-04 带限制关闭；F-03/F-02/FI/H3/29 FI/P0 OPEN。

## 5. 给各 AI 的开工指令（17:35）

- **已解除 HOLD、清单冻结**；按 §4 恢复工作：repair 领 FI-FIND-01/02；verify FI 复测/29 FI 剩余/Windows/C03/readiness；independent P10 定稿→P11；docs 手册索引/QEMU CI/R-05；mainline B5-R25+；Lead 统筹/Windows FI/F-04-F-03；**不默认 waiver、P0 不 waiver、不写 29/29/F-04 全过/C+2 release-ready、不宣告 Gate-L/1.0/发布**。
- 各范围：verify（29 FI/FI-FIND/F-04/F-03/readiness/Windows FI 准备）；independent（P10/FI 定级/F-04-F-03/IR）；docs（BOMB/Man-App/暴力测试/手册索引）；repair（待修 FI-FIND；暂缓）；mainline（B5-R24→R25+；HOLD；待恢复；不入候选）；Pure/UI/编辑器/驱动/嵌入式（只读设计/清单；不实现；等 Gate）。
