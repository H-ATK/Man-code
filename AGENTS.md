# AGENTS.md — 开工须知（AI 规则唯一入口）

> 2026-12-22 Lead 整理：只保留当前有效规则；旧进度、重复 D 通知、旧 Lead 留言已删（历史见 git 历史）。**决策全文以 `设计文档/19` 为准**，本文只做当前口径索引。
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；属 source-available，不是 OSI 开源/FSF 自由软件；排除 Anthropic。
> ▶ **2026-12-24 15:5x 当前（D140–D182；历史见 git/19）**：**工作中（D179/D180/D181）；当前主攻=语言+编辑器；Pure 保留 1.0/BOMB、慢速开发（不永久移除）；D184/D184r/D185 白帽/安全工具并入 Pure 统一系统可选组件（默认不装；安装可选；不做独立白帽 OS；扫描/渗透/CTF/逆向等应做；仅不做 DDoS/CC/DoS；合法授权/合规；用户选 A：不列入 1.0/BOMB、不阻塞；白帽工具待 Pure 系统开发时再写；当前未设计/未实施）；BOMB/1.0 全清单不变；D180 更新=先卸载旧版再安装新版（语言+编辑器；GAP-35 OPEN）；R27 a45b1880 IR-46 CLOSED/v34；R28 clean/IR-47 CLOSED（P26+verify）；**B7 18/40=45%；B7 R1–R18 提交/门/CI（主线自测）；新 P0 候选 IR-48..62 OPEN/v37（62/CLOSED 31/OPEN 22；P0 18）；B7 R19 WIP 未审；B6 中止 R28/40**；docs task-67 2e98da8b + task-70 cba8bb0d/HTML 330,796/归档 15；B7 R1 另同步；C+4 冻结/C+5=A；优化线仍按 D174 删除/停止、不恢复**；**D174：按用户要求删除设计清单中的优化要求并停止优化；不实施/不合并；默认 release/兼容性不变**；主线停 **B6-R22 clean 收口**（`a62031e6`；门 910.1s/1796；CI `51517506048` success + 回填 `fee5bfc9`；R23–R40 未启）；IR-42/IR-41 CLOSED_BY_REVIEW；B04 fixed-build/C+4；29FI 28/1；readiness 4/24；**v32 45/CLOSED 29/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38；IR-43/44/45 CLOSED）**；**C+4 内部候选：pinned `7539ff37`；archive `candidate-c4-7539ff37`（audit/provenance OK）；Windows clean VM P20b+图标 PASS 4/4；Linux clean VM/final acceptance/docs 同步 pending；非 release-ready；不发布**；**D170：设计清单审查/恢复后主线先审计（`docs/l9.5/design-list-review-2026-12-24.md`；ZRG 部分历史）；D171：OQ-SCOPE-01 裁决 A——BOMB-01 = 1.0 全清单（W2/P5/完整U5/GAP-26/长尾等前置；硬边界/未来新项/服务器/Xtensa Tier3/GAP-32b 除外）+ 恢复后主线先审计已写完的、不推 R23**；C+3/C+2 未动/C+3 冻结；R20 HOLD；发布冻结；无 Release/dev-latest；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。


## 0. 先读什么

1. `HANDOFF.md`（当前状态/下一步/Lead 留言）
2. `status/manifest.json`（当前值；与 HANDOFF 冲突时以实测/CI 为准）
3. 本文件
4. `规划清单/Man三环Gate清单.md`（Gate/三环/阶段）
5. `规划清单/Man语言-待修清单.md`（修复 AI 范围/待修）
6. `设计文档/19`（决策）→ 对应规范章（01–25）

当前值只认 `status/manifest.json` + `HANDOFF.md`；不要从 21 章历史数字里猜。21 章/`docs/l6`/`docs/l7` 是历史证据；`docs/l9.5` 是主线轮次台账/技术记录。

## 1. 当前口径（D103 + D108–D113，最高优先）

- **1.0 完整交付 = Gate-L 语言核心 + 其余全部设计清单项（服务器线路已删除 D108；其余无排除项）**：语言/编译器/工具链/GL/GAP；兼容 D93/D94；包/验证 D97/D98/D99；嵌入式；编辑器；Pure/PC（**含 D112 默认应用：Firefox via 隔离 Linux VM/PCK 默认浏览器、图片查看/编辑器、视频播放器；目录/构建白名单**；**D113 桌面外壳/垃圾桶/任务栏/菜单/Alt+Tab/紫色彼岸花/Lottie 开机动画**）；UI 三库；四驱动库；Man-App；N/MR/CC/UX；H4；**宏/L10、GPU/NPU/加速器、原生游戏/W2、P5/W3、完整 U5、GAP-26 认证、原后-BOMB 长尾/非产品线**。**缺一项不算 1.0 完成；不再以 1.x/后-BOMB/可选关闭。**（D112 自研浏览器/原生 Firefox/DRM/专业剪辑/高级修图=后续新项，不属既有清单排除）
- **顺序**：先完成主线核心；其他线路在主线上线后按 D72 阶段推进；不抢主线 P0/资源；**BOMB-01 既有 Must 不删；D112 默认应用/白名单（BOMB-APP6..8）与 D113 桌面外壳/品牌开机（BOMB-UI6/7）作为新 Must 追加（用户 2026-12-23 新增）**。 **D171（A）：BOMB-01 = 1.0 全清单（W2/P5/完整 U5/GAP-26/长尾等 1.0 项前置；硬边界/未来新项/服务器/Xtensa Tier3/GAP-32b 除外）。**
- **硬平台/硬件边界保留**：8/16 位、XT/AT、macOS host/target、Windows 内核驱动/反作弊、WebView/Electron、C++ ABI/动态加载、通用 Web/后端/云原生；**Xtensa 由 D109 改为 Tier 3 规划（厂商工具链/MIR→C 优先、先 spike、不入 Gate-L/1.0 must、语言零改动；ESP32/S3 先、S2/ESP8266 另列；不承诺全部 Xtensa）**；通用宏/L10 纳入 1.0 但不塞入语言核心。**服务器产品线/服务器完整栈/服务器 profile 已由 D108 从设计文档与 1.0 删除**；只保留 std/Pure 内部必需系统基础；**1.0 = Gate-L + 其余设计清单项（服务器除外，其余无排除项）**；聚焦嵌入式+独立生态。
- **Android 相关设计/清单已彻底删除**：不再有 Android native/`.so`/JNI/NDK/`cdylib`/JNI 属性/Android 工程/测试/验收条目；不得恢复/写回。编辑器文档中的 Android Studio 风格/主题仅指 IDE 视觉交互参照，不是 Android 目标。
- **当前阶段（2026-12-25 09:0x）**：**工作中（D189；B7 18/40=45%；R19 WIP；IR-48..62 [P0] OPEN/v37）**；**当前主攻=语言设计清单+编辑器开发清单；Pure 保留 1.0/BOMB、慢速开发（不永久移除；低优先级；Gate-L→Gate-E→Gate-S 不变；Gate-S 前不写实现）；其他线暂缓**；**D185/D186：白帽/安全工具并入 Pure 可选组件（默认不装；安装可选；不做独立白帽 OS；扫描/渗透/CTF/逆向未来应做；仅不做 DDoS/CC/DoS；合法授权/隔离/合规）；用户选 A：不列入 1.0/BOMB、不阻塞；白帽工具待 Pure 系统开发时再写；当前未设计/未实施**；**R27/R28 clean；IR-47 CLOSED/v36；B7 R1–R18 提交/门/CI/回填（主线自测；独立复核未做）；15 个 P0 候选 IR-48..62 OPEN（v37 62/CLOSED 31/OPEN 22；P0 18；P2 4；P0 总 24/6 闭）；R5/R6/R9 无新 P0；GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**B7 R19 WIP（cargo 08:49；lock 08:41；未审）；B6 中止 R28/40；B7 18/40=45%**；docs task-67/70 已收；task-73 待；P27/verify 待；C+4 冻结/C+5=A；D185/D186；D179/D180/GAP-35；repair task-62 待；不发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。
- **战略聚焦（D108，2026-12-23 用户）**：**服务器线路已从设计文档/1.0/路线图删除**（服务器应用/Web/后端/云原生、服务器完整栈 GAP-27、服务器 profile、服务器系统软件产品线）；只保留 std/Pure 内部必需系统基础；**聚焦嵌入式 + 独立生态**；**嵌入式仍不支持 8/16**，32/64 为主，优先便宜 32 位 MCU（Cortex-M0+/M3/M4/M7/M33、RISC-V RV32）与 64 位；**Xtensa 纳入 Tier 3 规划**（D109；厂商工具链/MIR→C 优先、先 spike、不入 Gate-L/1.0 must；ESP32/S3 先、S2/ESP8266 另列；不承诺全部；语言零改动）；**XT/AT 仍硬边界**；详见 19 D108/D109。

### 关键决策索引（全文 19 章）

| 决策 | 一句话 | 位置 |
|---|---|---|
| D90 | 1.0 全部功能必做，不后置/不省略 | 19 §4.12 |
| D91 | 质量不降提速 | 19 §4.14 |
| D92 | MITNC-1.0 许可证 | 19 §4.15 |
| D93/D94 | 兼容隔离；32/64 位 AOT/胖包；8/16 非目标 | 19 §4.16/§4.17 |
| D95 | 编辑器嵌入式烧录助手；先只读 probe；post-Gate-E | 19 §4.18 |
| D96/D108 | 一套语言核心 + PC/嵌入式两平台；服务器线路已删除（D108） | 19 §4.19/§4.31 |
| D97 | 五模式/目标能力/库矩阵 + 负例 | 19 §4.20 |
| D98/D99 | 单文件 `.manpkg` + 全量验证/模式强制 | 19 §4.21/§4.22 |
| D101–D103 | 1.0 纳入全部设计清单项；主线先、其他后；无排除项 | 19 §4.24–§4.26 |
| D108/D109 | 服务器删除；聚焦嵌入式+独立生态；Xtensa Tier 3 规划；Pure 安全口径；F-04 带限制关闭；恢复优先级；开放生态 | 19 §4.31–§4.32 |
| D110/D111 | Pure CLI/凭据/改密（每窗口 step-up/TPM 密封/Argon2id/改密带外）；文件索引 DB（默认关）、安全组（本地）、可疑痕迹、IP 国家风险 | 19 §4.33–§4.34；Pure 14/22/13 |
| D112 | Pure 默认应用：Firefox（隔离 Linux VM/PCK，非原生；原生移植不承诺；自研浏览器后置/不进 1.0=后续新项、非既有清单排除）、图片查看/编辑、视频播放；目录/构建白名单（文件与执行保护，不是网络安全组）**（用户 17:1x 已确认两项口径）；BOMB-APP6..8 追加 Must** | 19 §4.35；Pure 23/24/22 §13.4；BOMB-APP6..8 |
| D144 | **IR-40 残留 R1–R5 修复**（P18 复核 `58308012` 不关闭）：R2–R5 已修（HANDOFF L3/L49/L81 历史、L46 C+3 冻结；AGENTS L5 40 发现 v17；manifest gates/install/ci/candidate_c2）；**R1 未生效（匹配错）——P18b 发现，D145 修复**；**IR-40 仍 OPEN 待 P18c**；不产品/不改 F-04 结论；不发布；P0 不 waiver；L2 | 19 §4.67 |
| D182 | **IR-46 关闭/v34 + R27 测试更正（2026-12-24 20:5x）**：P25 4147f146：IR-46 → CLOSED_BY_REVIEW（R27 a45b1880）；R26 FN 5 类→R27 拒；Rust E0506；R27 测试实际 6 拒+5 允（非 9+4）；M1c 保守 FP、q-live 保守拒（Rust 允；报告“rustc 拒”不准确）；v34 46/CLOSED 30/OPEN 7（P0 3；P2 4）；R28 WIP；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2 | 19 §5.5 |
| D181 | **R27/IR-46 [P0] 登记（2026-12-24）**：R27 a45b1880 新 P0 IR-46（引用局部重赋值直写/条件写 FN）；门 905.9s/1801+QEMU 8/8；CI 51585696897 success+回填 7b9f5275；**IR-46 OPEN；v33 46/CLOSED 29/OPEN 8（P0 4：IR-01/02/03/46；P2 4）**；P25/verify 待；C+4 冻结/C+5=A；R27 遗留 Gate/17/21 WIP；不发布/P0 不 waiver/L2 | 19 §5.4 |
| D180 | **更新安装：先卸载旧版，再安装新版（用户 2026-12-24；语言+编辑器）**：禁止覆盖安装/新旧混放；保留用户工程/配置；旧卸载失败中止；Inno/tar/deb/rpm；GAP-35 OPEN（待实现/clean VM 验收）；14 §3.9.10/15/22/README 6a3ceaac；编辑器 16/24 b4965c1；task-62 待；不宣称已实现/已验收；不发布/P0 不 waiver/L2 | 19 §5.3 |
| D179 | **当前范围=语言设计清单+编辑器开发清单；Pure 系统暂缓（用户 2026-12-24）**：Pure 不启动/不排期（不删设计/1.0；BOMB/1.0 全清单暂不修改；恢复需用户明确）；Gate-L→Gate-E 不变；编辑器纳入（Gate-L 未过不写实现）；其他线暂缓；不发布/1.0 未完成 | 19 §5.2 |
| D177 | **R23–R26 收口 + IR-43/44/45 关闭 + v32（2026-12-24 17:5x–20:0x）**：R23 304ff0ab（IR-43 修复；P22c 7086ab0e CLOSED）；R24 eb2fd0d2（扩展回归；基线更正 7 FN/8+4）；R25 57e69437（IR-45 部分；N5 residual）；R26 f646277b（N5 族；clean；门 829.1s/1800；CI 51578632026+回填 d8a5bb22）；**IR-45 → CLOSED_BY_REVIEW（P24 ba71e6aa；verify cb409986）**；v32 45/CLOSED 29/OPEN 7（P0 3 IR-01/02/03；P2 4）；29FI 28/1；readiness 4/24；C+4 冻结/D178；R27–R40 继续；不发布/P0 不 waiver/L2 | 19 §5.1 |
| D178 | **用户选 A：暂不做 C+5（用户 2026-12-24 20:0x）**：不新建 C+5；C+4 冻结留档（不验收/不重打/不发布/final DEFERRED）；主线继续 R26–R40；下一内部候选等 B6 40/40 或 Gate-L 里程碑；C+3/C+2 不动；不发布/P0 不 waiver/L2 | 19 §5.0 |
| D176 | **主线审计接受 + IR-43 [P0] / IR-44 [P2] + R23 授权 + C+4 受 IR-43 影响（2026-12-24）**：主线审计 `3f0c90e2` 接受；**IR-43 P0 OPEN（条件多候选 vec_push FN；independent P22 确认）**；C+4 含 IR-43 → 不验收/不重打/不发布/非 release-ready；**R23 授权为 IR-43 修复轮（B6-R23/40；C1–C3 拒/L1/R-12 对照/门/CI；不进 C+4）**；IR-44 P2 → CLOSED_BY_REVIEW（P22b 23045dbe/v29；Lead 修复 629920c1+残留清理）；independent P22/P22b；docs task-54/verify 跟进；repair 待命；不恢复优化；不发布；P0 不 waiver；L2 | 19 §4.99 |
| D175 | **恢复工作（用户 2026-12-24 17:17「开工干活」）**：主线**先审计已写完的、不推 R23**（D170；审计/修复经 Lead 确认后再 R23）；verify C+4 Linux clean VM/final（task-48）；docs C+4 同步（task-50）；independent P22/审计（task-51）；repair 待命；**D174 优化仍删除/停止、不恢复；默认 release/兼容性不变**；C+3/C+2 不动；C+4 非 release-ready；不发布；P0 不 waiver；L2 | 19 §4.98 |
| D174 | **撤销 ZRG-01/GAP-34、停止优化（用户 2026-12-24「把设计清单里的优化给删掉吧。先不优化了」）**：从设计清单/规范删除 ZRG-01/GAP-34；停止优化线；不实施/不合并；默认 release/兼容性不变；D170 审查/恢复审计（ZRG 部分历史）、D171 A、D173 0-risk 保留；其他线暂停；不发布；P0 不 waiver；L2；恢复需用户明确指令 | 19 §4.97 |
| D173 | **用户要求0风险 → 默认产物不做优化合并（用户 2026-12-24）**：默认 release/兼容性保持现状（hello ~115KB；静态 CRT/KERNEL32/ABI/FFI/OS 支持/D53 不变）；优化线只隔离实验+报告；不实施/不合并 DCE/internalize、custom-min、dynamic、`/Gy`、dev `-g`；任何实际优化非0风险；custom-min/dynamic 仅未来 opt-in 候选，需用户批准+完整验证；其他线暂停；不发布；P0 不 waiver；L2；GAP-34 OPEN | 19 §4.96 |
| D172 | **仅恢复优化测试线（用户 2026-12-24 16:22「现在先测试优化这条线。其他先不动」）**：仅 ZRG-01/GAP-34 基线+隔离实验（task-49 repair + Lead）；其他全部暂停（主线 R23–R40、C+4 Linux/final/docs、verify/docs/independent、release、C+3/C+2）；不改语言/ABI/默认 release；不新增 Gate；不推 R23；不重打/不动 C+4/C+3/C+2；不发布；GAP-34 OPEN；不写已达成；广泛恢复需用户明确指令 | 19 §4.95 |
| D171 | **OQ-SCOPE-01 裁决 A（用户 2026-12-24）：BOMB-01 = 1.0 全清单**：W2/P5、完整 U5、GAP-26、原后-BOMB 长尾/非产品线等 1.0 设计清单项全部 BOMB-01 前置；D103/D125 不变；B 不采用；硬平台/硬件边界、服务器（D108）、Xtensa Tier3（D109）、D112 后续新项（自研浏览器/原生 Firefox/DRM/专业剪辑/高级修图）、GAP-32b 真实 Ascend 硬件、Windows 内核反作弊/受保护会话/DRM 除外；BOMB §1/§2/§3/§3.13/CORE-8/P1–P5 + Gate §0 + README/计划总览/审查报告同步；用户重申 ZRG“可以不用但有用留；完全无作用才删”；不改语言；不新增 Gate；D169 暂停继续；C+3/C+2 不动；不发布；P0 不 waiver；L2 | 19 §4.94 |
| D170 | **ZRG-01 零多余生成写入设计清单 + 设计清单审查 + 恢复后主线先审计（用户 2026-12-24）**：只删任何情况下都不会用到的字节；可达冷/错/panic/检查/FFI/导出/ABI/loader 必留；不改语言；不新增 Gate；GAP-34（1.0/Gate-L 横切硬约束，未关闭不得签核）；落点 01 §4.4/12 §12.3.11/13 §13.3.11/14 §3.9/15 §3.11/17 §3.6.4/22 GAP-34/BOMB-L6/STAB7；审查报告 `docs/l9.5/design-list-review-2026-12-24.md`；**OQ-SCOPE-01（后由 D171 裁决 A：BOMB-01 = 1.0 全清单）**；**恢复后主线先审计已写完的、不推 R23**；C+3/C+2 不动；不发布；P0 不 waiver；L2；D169 暂停继续 | 19 §4.93 |
| D169 | **全体 AI 本轮结束后暂停（用户 13:53/13:5x「让所有ai本轮结束后先暂停。shell跑完了」）**：主线停 **B6-R22 clean 收口**（`a62031e6`；门 910.1s/1796；CI run 51517506048 success + 回填 `fee5bfc9`；R23–R40 未启动）；repair task-47 completed（C+4 archive 已落）；verify task-48 in_progress（Windows P20b+图标 PASS 4/4、audit 24/24、29FI 28/1、readiness 4/24；Linux clean VM phase2 pending）；independent P21c `734bc8d6` completed；**C+4 内部候选：pinned 7539ff37；archive candidate-c4-7539ff37（35 文件/724,215,396B；10 items；audit/provenance OK；installer 9fd24720…）；Windows clean VM P20b+图标 PASS 4/4；C+4 29FI 28/1；非 release-ready；Linux clean VM/final acceptance/docs C+4 sync pending**；C+3/C+2 未动/C+3 冻结；R20 HOLD；发布冻结；无 Release/dev-latest；P0 不 waiver；L2；v27 42/CLOSED 26/OPEN 7（P0 3）；**恢复需用户明确指令** | 19 §4.92 |
| D167 | **启动 C+4 内部候选（用户 13:3x“按你的建议来”）**：不发布、不重打 C+3、发布冻结；C+3 E4 9b504a93 冻结；C+4 非 release-ready；范围=当前主线 B6 R1–R22（R21/R22；GAP-03 OPEN）+ D153 图标（安装器/快捷方式/打包；lanc.exe PE 图标已知限制）+ B04 installer fix；R20 HOLD；不含 R23+；R-03/R-11 延后；**pinned base=R22 `a62031e6` + R22 CI/backfill（run 51517506048；待回填；Lead 公布 head）**；`docs/l9.5/candidate-c4-decision-2026-12-24.md`；repair task-47、verify task-48、independent task-44 P21c；docs 后续；C+3/C+2 不动；无 Release/dev-latest；P0 不 waiver；L2 | 19 §4.90 |
| D166 | **P21b 后 docs/verify 同步（task-45/46）**：verify `197b3a70`（IR-42/IR-41 CLOSED、B04 fixed-build、29FI 28/1、readiness 4/24；R22 CI 待；R20 HOLD）；docs `11fb1112`（20 文件；IR-42/IR-41 CLOSED、B04 fixed-build、29FI 28/1、v26、R22/R23 同步；GL-05/06/07 未关闭；R-03/R-11 仍在；binary_stale 瞬态）；**当前 HTML 317,442/`3e1ec92a…`**（Lead 核；md 141,460；归档 7 份全 MATCH；增量待 P21c/Lead）；示例 34/34、教程 19/19、片段 33/33（-p21b 快照）；R22 CI run 51517506048 待回填、R23 待续；**C+4 待用户决定**；C+3 冻结；不发布；P0 不 waiver；L2 | 19 §4.89 |
| D165 | **P21b 采纳（v26）：IR-42/IR-41 CLOSED、B04 fixed-build、29FI 28/1**（`0693c4c3`）：IR-42 CLOSED_BY_REVIEW（P0；R21+R22 归因闭环、CI/回填、docs、verify 11/11、P21 24/24）；IR-41 CLOSED_BY_REVIEW（P1；P20b clean VM 4/4、verify、P21b）；FI-FIND-05 关闭；B04 fixed-build EXECUTED_VERIFY（限定；非 C+3）；C+3/E4 旧构建 B04 PARTIAL 保留；**29FI 28/1/0/0**（E03 PARTIAL；非 29/29；非 C+3）；readiness c3 4/24；**v26 42/CLOSED 26/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38）**；R22 `a62031e6` 门 910.1s/1796/0/6/146+QEMU 8/8、CI run 51517506048 待回填；R20 HOLD；R23 待续；**C+4 待用户决定**；C+3 冻结；不发布；P0 不 waiver；L2 | 19 §4.88 |
| D164 | **P20b clean-VM 全 PASS + R21 CI/回填 + docs 更正**：B04 P20b（用户 13:03 运行；Fresh/A/B/L 四 mode **PASS**，failed_checks=[]；full `feb2fe1d…`；old C3 `fb79f43c…`；raw `C:\ManVM\winfi-b04-p20b\` + 归档 `b04-p20b-results\` 26 文件+SHA）；verify 复核 + independent P21b 评 IR-41/B04（**不提前关闭**；B04 暂 PARTIAL；29FI 27/2 暂不变）；R21 CI run 51512273795 **success** + 回填 `dd410ec0`（仅 ci）；R20 HOLD；docs R-12 更正 `d83dba06`（非 R20；34/34 等；HTML 318,122/`254477a1…`；旧 HTML 7 份归档；Lead 核 SHA）；repair task-36 completed/full-fix docs `297df6c0`；**IR-42 仍 OPEN**（待 R18/R19 确认或代码链接受 + P21b/Lead）；v25 不变；C+4 未定；不发布；P0 不 waiver；L2 | 19 §4.87 |
| D163 | **P21 `60cdf009`：IR-42 归因更正为非 R20 + R21 修复验证 + P20b 准备**：P20“R20 回归高置信”**撤回**；根因 R5 `c318feaa`（非入口块 vec_push 映射）+ R1 `4eec1911`（静态 holder_base 回退）既有；R18 依赖；**R18/R19/R20 均受影响、R20 非引入者**；R21 `4c6c80c2` 修复（verify R21 构建 11/11 `c6048f18`；P21 24/24；门 805.9s/1795；borrow 63）；**IR-42 仍 OPEN**（R21 CI run 51512273795/回填、R18/R19 复现确认或代码链接受、docs R-12 更正、P21b）；R20 HOLD/不 backfill/不 clean；B04 repair task-36 修复；P20b clean VM 待跑（verify 脚本+full `feb2fe1d…`）；full-fix docs 待；B04 PARTIAL/P1；docs task-42；v25 42/CLOSED 24/OPEN 9（P0 4）；29FI 27/2；C+3 冻结；不发布；P0 不 waiver；L2 | 19 §4.86 |
| D162 | **R21 IR-42 hotfix `4c6c80c2` + 归因冲突 + B04 修复提交**：R21 直线块 vec_push 映射（FP+FN；borrow 63；测试 1795；门 `12:35:12–12:48:38` 805.9s/1795/0/6/146+QEMU 8/8；CI 待回填）；**P20 判 R20 回归高置信 vs R21 分诊非 R20**（R5 非入口块 vec_push 缺失 + R1 静态回退；R18/R19 应同复现）→ **independent P21/verify 统一**；R20 CI run 实测 success 但仍 **HOLD/不 backfill/不 clean 收口**；**IR-42 仍 OPEN**（等 verify R21 构建 11 用例 + independent P21/Lead）；B04 repair task-36 `89e7dfbe`/`4c014919`（`[InstallDelete]`+`[UninstallDelete]`；31 ALL PASS；full TEMP `feb2fe1d…` A/B/fresh 零残留；full-fix docs/P20b 待）；B04 PARTIAL、IR-41 P1 不关闭；v24 不变；不发布；P0 不 waiver；L2 | 19 §4.85 |
| D161 | **docs task-40 完成（`6abc3b72`）**：R-12/IR-42 记录更正（FP+FN/P0/R20 回归嫌疑；不写 R18 同函数保证；34/34、教程 19/19、片段 33/33 用 12:26:41 R21 WIP lanc 重跑——仅临时、不构成修复/关闭）；旧 HTML 已确定性重建归档（`Man大文件\manual-html-archive-2026-12-24\`；306,698/`10f743b9…`、307,605/`c32f8156…`、312,043/`0d46e05d…`、314,704/`90db3fa1…`、316,467/`c3b87491…`；Lead 核 SHA 匹配）；当前 HTML 316,467/`c3b87491…`；增量待 independent/Lead P21；GL-05/06/07 未关闭；R21 仍 WIP 未提交/无门/CI；R20 HOLD；B04 P1/repair task-36；v24 不变；不发布；P0 不 waiver；L2 | 19 §4.84 |
| D160 | **IR-42 verify 复核 + R21 WIP 快照**（verify `dade1d0c`）：R20 **无 backfill/CI HOLD** 核实（不得 clean 收口；若回填须标 IR-42）；R20 二进制已被 WIP 覆盖→P20 矩阵为准；**R21 WIP 12:26:41 在 11 用例 11/11 正确**（FP K/B Allow；FN P2/P4/P7/P11 Reject；对照正确）——**仅临时观察、非验收**；R21 需正式提交 + FP/FN 回归测试落库 + 门/CI + independent/Lead；B04 task-36 WIP `[UninstallDelete] unins???` 未提交/无构建；docs task-40 WIP；v24 不变；不发布；P0 不 waiver；L2 | 19 §4.83 |
| D159 | **R-12 → IR-42 [P0] OPEN（R20 回归；FP+FN）**（independent P20 `a78dbcee`）：同函数 Vec 元素借用 + R18 字段到字段 Vec → 写旧 a3 误报（FP）+ **写新 b3 被接受 exit0（unsound FN）**；对照均正确；R20 回归高置信（待 R19 vs R20 重建/二分）；**R20 CI/回填暂缓/带缺陷；R21 hotfix 优先；GAP-03/GL-11c OPEN/P0 不 waiver；C+3 不受影响**；v24 **42 发现/CLOSED 24/OPEN 9（P0 4：IR-01/02/03/42；P1 1：IR-41；P2 4：IR-28/29/35/38）**；B04 PARTIAL/P1；29FI 27/2；docs task-33/图标 task-35 限定通过；R-12 记录待 docs 更新；P20b；不发布；L2 | 19 §4.82 |
| D158 | **docs task-33 + repair task-35 + R-12 路由**：docs `7a9103c8`（GL-05 R16–R19；34/34；教程 19/19；HTML 314,704/`90db3fa1…`；GL-06 18/91/5355；GL-07 0 fail/2 warn（R-03/binary_stale）+BI 0 fail/1 warn（R-11）；GL-05/06/07 未关闭；R20 不写入）；**R-12 新观察**（lanc 11:53 含 R20：同函数 Vec 元素借用后 R18 字段到字段 Vec → 旧 a3 保守误报 E-BORROW-CONFLICT；对照 R18 单独/拆函数/仅 v=w/R19 后/R18 后 R16 不触发；疑 R20 回归或 R18/R20 交互）→ **待主线分诊**、independent P20 审；不写 R19 保证；GAP-03 OPEN/P0 不 waiver；repair `f4668ab7`/`f128acfb` 图标接入（TEMP ALL PASS；C+3/C+2 未动；lanc.exe 无图标→主线请求；真实 full Inno/C+4 待）；P20 task-38；v23 不变；不发布；P0 不 waiver；L2 | 19 §4.81 |
| D157 | **P19e 采纳（v23：B04 P1 确证；无新 IR）**（independent `1005ba4f`）：v4 A/B 独立复核与 verify `5e6fece9` §7 一致（raw/归档 SHA 匹配；A 注册表 unins001 + B Start Menu target 均 exit0/20s，但残留陈旧 unins000.dat(0B)/unins000.exe+prefix；fresh clean；145×3/Removed all? Yes）；**FI-FIND-05/IR-41 P1 OPEN（不关闭）；B04 PARTIAL；P0 不成立**；R20 ff6bc1b3 门 976.5s/1794、CI 待回填（不计收口）；**v23 41/CLOSED 24/OPEN 8（P0 3；P1 1 IR-41；P2 4：IR-28/29/35/38）**；29FI 27/2；repair task-36 修复、docs task-33、R21 WIP 不计；P19e 无 task（Lead 直接指令；已补登）；P20 待修复复测；不发布；P0 不 waiver；L2 | 19 §4.80 |
| D156 | **B04 v4 A/B 实跑：P1 确证**（用户 12:15 重启 VM 运行；A 33s/B 25s，无挂起）：A 中断→重装（unins000+unins001；注册表 unins001）→陈旧 unins000 对照 exit1/8s/全残留→真实注册表 unins001 exit0/20s/prefix true/残留 unins000.dat+exe；B Start Menu target=unins001（silent）exit0/20s/prefix true/残留 unins000.dat+exe；fresh clean；`Failed to delete directory (145)`；**真实路径均满足 P1**；B04 PARTIAL；P0 不成立；FI-FIND-05/IR-41 P1 OPEN；repair task-36 修复；P19e | 19 §4.79 |
| D155 | **P19d/P20 采纳（v22：IR-41 P1、FI-FIND-05 P1）**（independent c43e4b7b）：R18/R19 通过（限定）；R20 已提交 ff6bc1b3/门 976.5s/1794/CI 待回填（不计收口）；R21 待续；D153 图标资产核验、C+3/C+2 未变；**B04 A 真实路径残留→P1 建议**；**v22：41 发现/CLOSED 24/OPEN 8（P0 3；P1 1：IR-41；P2 4：IR-28/29/35/38）**；29FI 27/2；readiness 4/24；F-03/F-02 OPEN；C+3 冻结/不发布；P0 不 waiver；L2；P19e | 19 §4.78 |
| D154 | **恢复全线工作**（用户 12:1x“开始干活”；主线 11:0x 已恢复）：主线 R19 完成（94fd5592；门 927.9s/1793/QEMU 8/8；CI 70f38784）+ R20 WIP（1794/borrow 62）；verify task-24 B04 repro 修复/P19d；independent P19d/P20；docs GL-05/06/07 R16–R19；repair 图标接入准备；D153 图标资产定稿（C+3/安装器/exe 未接入）；29FI 27/2、v21 41/CLOSED 24/OPEN 8 不变；C+3 冻结/不发布；F-03/F-02 OPEN；P0 不 waiver；L2 | 19 §4.77 |
| D153 | **Man 语言图标定稿：彼岸花种子**（用户 11:2x“就这个。当作 man 语言的图标”）：`assets/brand/man-icon/` 图标集（`man-icon.ico` 16–256 透明紧裁 + 各尺寸 PNG + 白底母版 + preview + make_icon.py）；源 `seed-lycoris`；旧 D129“Man+花瓣”归档 `archive/d129-text-petals/`；根 README 加图标；**仅品牌资产**；C+3/安装器/exe/快捷方式/编辑器/Pure 未重打包/改资源；C+3 冻结；不发布；P0 不 waiver；L2 | 19 §4.76 |
| D152 | **B04 v3.1 暂停时点结果**：09:05:01–09:11:03 经 helper 运行，外层 360s 超时结束（非正常完成）；fresh install rc0 → 注册表 fresh uninstall exit0/1s/prefix false clean；随后在 fresh_uninstall 之后挂起，Scenario A/B 未执行；partial `progress.log`/`partial.json`/`unins-fresh.log` 已回传 `C:\ManVM\winfi-b04-repro-v31\`；**B04 保持 PARTIAL+候选/29FI 27/2/v21 不变；不定级、不写通过；D151 暂停继续；P19d 挂起**；不发布；P0 不 waiver；L2 | 19 §4.75 |
| D151 | **全体 AI 暂停**（用户 09:0x“让所有 AI 本轮结束后先暂停”）：主线 **R18 完成并暂停（681d8c10；门 1134.3s/1792/0/6/146+QEMU 8/8；CI `6a657255` 仅 ci；R19–R40 待恢复）**；verify/docs/independent/repair 均 inactive/当前交付完成；**task-24 B04 v3.1/P19d 挂起**；无 scheduled tasks；**不启动 R19/新任务/新轮/P19d/repro/发布**；B04 保持 PARTIAL+候选（partial 已见注册表真实路径残留 unins000* → P1 条件证据，定级待 P19d）；29FI 27/2、v21 41/CLOSED 24/OPEN 8 不变；F-03/F-02 OPEN；C+3 冻结；无发布；P0 不 waiver；L2；恢复待用户明确指令 | 19 §4.74 |
| D150 | **FI-FIND-05 / IR-41 登记 + B04 验证更正**（P19c `9cb4c11f`）：B04 中断遗留陈旧 `unins000`；重装已建 `unins001` 并更新注册表；verify/repro 硬编码 `unins000` → 跑的是陈旧路径，真实用户路径（注册表/开始菜单 `unins001`）未测；**FI-FIND-05 候选 P2（真实路径失败或残留 unins* → P1；P0 不成立）**；**IR-41 [P2] 候选 OPEN**；B04 保持 PARTIAL；verify 更正归因+改进 repro（枚举 unins*；按注册表/快捷方式卸载）→ P19d；**v21：41 发现/CLOSED 24/OPEN 8（P0 3；P2 5：IR-28/29/35/38/41）**；不关 F-03/F-02；不发布；P0 不 waiver；L2 | 19 §4.73 |
| D149 | **P19c Windows round2 复核/29FI 27-2**（independent `9cb4c11f`）：**29FI 27 EXECUTED/2 PARTIAL（B04、E03）/0/0**（非 29/29）；B01 手工非管理员/未弹 UAC；B02/B03/D01 EXECUTED；E03 PARTIAL；readiness 4/24 不变；F-03/F-02 OPEN；**B04 根因=陈旧 unins000 vs 新 unins001/注册表路径未测**；R16 CI `8e0cb7e4`；R17 `08ff3d6b`+`15999906`（门 764.5s/1791/QEMU 8/8；仅 ci；TOTAL 29/29=docs 示例）；R18 WIP；B6 不入 C+3；P0 不 waiver；L2 | 19 §4.72 |
| D148 | **IR-39 关闭 + P19b**（independent `8f559061`）：用户删 dev-latest Release+tag；独立 API releases=[]/tags=[]；**IR-39 → CLOSED_BY_REVIEW**；**v20：40 发现 / CLOSED 24 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）**；docs task-26 `94303964` 复核通过（HTML 312,043/`0d46e05d…`；GL-05 未关/GL-06 未完成/GL-07 0 fail/2 warn/R-11）；R16 CI 待回填；verify `5b9e0304` 待 P19c；Windows round2 进行中；**dev-latest 不再公开；无发布；发布冻结；不恢复 release.yml/不新建 Release**；P0 不 waiver；L2 | 19 §4.71 |
| D147 | **P19 并行线复核**（independent `3bc9ba27`；无新 IR；**v19 计数不变：40 发现/CLOSED 23/OPEN 8（P0 3 + P2 5：IR-28/29/35/38/39）**；R16 `688ca501` 门尝试1 通过/CI 待回填；docs task-26/verify task-24 尚未 commit、内容审阅通过；F-03/F-02 OPEN、29FI 23/6、readiness 4/24、C+3 冻结、IR-39 仍公开；**Windows round2 窗口就绪（约 3–6 分钟 + B01 手工双击/UAC）**；P19b 待 docs/verify/R16 CI/Windows/IR-39；不产品/不代签/不发布；P0 不 waiver；L2 | 19 §4.70 |
| D146 | **IR-40 关闭**（P18c `adb4a4a3`）：IR-40 → CLOSED_BY_REVIEW；**v18 最终：40 发现 / CLOSED_BY_REVIEW 23 / CWL 1 / FIXED 4 / PARTIAL 4 / OPEN 8（P0 3：IR-01/02/03；P2 5：IR-28/29/35/38/39）；29FI 23/6；readiness 4/24/0/4/1/0**；Lead 同步 manifest open_ir v18/ir40 CLOSED/AGENTS/HANDOFF；不产品/不改 F-04 结论/不发布；P0 不 waiver；L2；P19 触发（verify/docs/R16/IR-39） | 19 §4.69 |
| D145 | **IR-40 R1/R6/R7 修复**（P18b `c9ca2ed3` 发现）：HANDOFF L7 晨间改 **40 发现 v17/OPEN 9（P2 6 含 IR-40；IR-40 待 P18c）**、L44/L77 待 P18c；manifest `public_status` 去 HOLD/C+3 冻结、`open_ir.ir40` 更新/待 P18c、R16 状态同步；D144 R1 陈述更正；**IR-40 仍 OPEN 待 P18c**（通过则关闭 v18：CLOSED 23/OPEN 8）；不产品/不改 F-04 结论；不发布；P0 不 waiver；L2 | 19 §4.68 |
| D143 | **IR-40 状态滞后修复**（independent P17 `2413164a`，P2 非产品/非阻断）：Lead 同步 manifest（stage→B6-R16、verify_commit→1d880b94、independent→2413164a、B6/40 批次、open_ir v17/40 发现/OPEN 9+IR-40）、AGENTS 横幅/当前阶段/角色/HOLD、HANDOFF v17+历史段、F-04 状态行；不产品/不改 F-04 结论；IR-40 待 P18 复核；不发布；P0 不 waiver；L2 | 19 §4.66 |
| D142 | **并行推进启动**（用户 07:2x）：主线唯一 core writer（B6-R16/l-borrow 热区，不开第二条）；并行 verify task-24（29FI 6 PARTIAL/F-03/F-02/C03）、independent task-25（P17 只读审计）、docs task-26（GL-05/06/07/文档）；repair 待命；Gate-E/S/编辑器/Pure/UI/驱动/Man-App 不并行开工（门序）；各线只写自己范围、不发布/C+3 冻结/P0 不 waiver/L2 | 19 §4.65 |
| D141 | **P16 合并复核/日志编码更正**（independent `712f0d79`，承 verify `1d880b94` + P15 `904c38c7`）：结论/计数不变（E02 EXECUTED；IR-24 CLOSED；29FI 23/6；OPEN 8；readiness 4/24/0/4/1/0）；`.log.txt` 为**混合编码**非纯 UTF-8（SHA 30aa0fcb…不变；去 NUL 归一化复核）；H3 在 C+2 E2 非 C+3；不新增 IR/功能；不发布；P0 不 waiver；L2 | 19 §4.64 |
| D140 | **H3 验收（双复核）**：verify `1d880b94` + independent P15 `904c38c7`；**E02 → EXECUTED_VERIFY；29FI 23/6/0/0（非 29/29；余 B01/B02/B03/B04/D01/E03）；IR-24 → CLOSED_BY_REVIEW；39 发现 v15：CLOSED 22 / OPEN 8（P0 3：IR-01/02/03；P2 5：IR-28/29/35/38/39）；readiness c3 4/24/0/4/1/0**；H3 限制（单次 8h/C+2 基线/并发非静默/200-deep 预期/启动失败）；H3 不关 IR-29；F-03/F-02/F-04 不变；C+3 冻结/未发布；不发布；P0 不 waiver；L2 | 19 §4.63 |
| D139 | **H3 8h 完成**（H3 SOAK PASSED；06:02:11；28803.08s；**5639/5639/0**；iteration exit 全 0）；全量 JSON 20MB 归档 `Man大文件\h3-2026-12-23\`（SHA256 8d71f211…）；`.log.txt` 混合编码 SHA 30aa0fcb…（P16）；摘要 `docs/l9.5/h3-soak-night-c2-2026-12-23-summary.*`；并发噪声/非静默基准；启动失败 D136；**已派 verify task-22 + independent task-23；复核前 E02 PARTIAL/IR-24 OPEN/29FI 22/7/0/0 不变**；H3 不关 IR-29；C+2/C+3 不动；不发布；P0 不 waiver；L2 | 19 §4.62 |
| D138 | **夜间主线持续推送/H3 并发口径**：主线照常推，Lead 不干预；H3 在 C+2 独立 worktree、不受提交影响，但与主线门/CI 并发→elapsed/峰值带噪声；H3 证据注明非静默基准，稳定性看 exit/PASSED/失败数，不拿漂移当性能结论；未复核不更新 E02/IR-24/29FI；明早一起核主线+H3；不发布/C+3 不动/不新增/P0 不 waiver/L2 | 19 §4.61 |
| D137 | **夜间授权与搁置项**（用户睡前）：按 Lead 建议或搁置明早；H3 跑完先核对/必要时复核、未复核不更新 E02/IR-24/29FI；图标用户自理不接入；IR-39 待用户删；IR-38/35 非阻断搁置；发布/C+3/不新增/不接安装器/P0 不 waiver/L2 不变；发布等用户拍板搁置 | 19 §4.60 |
| D136 | **H3 启动失败与重启**：22:00 首启被 PowerShell 执行策略阻止（未跑）；22:01 `pwsh` 不存在；**22:02:06 用 `powershell.exe -ExecutionPolicy Bypass`（仅本次进程）启动 8h**；约 06:02 结束；H3 **尚未完成**，E02 PARTIAL/IR-24 OPEN/29FI 22/7/0/0 不变；不写 H3 通过；不改机器策略/C+2/C+3；不发布；P0 不 waiver；L2 | 19 §4.59 |
| D135 | **Q 版铁色双头扳手**（用户纠正：无脸/双头拧螺母/无星星反光/铁色）：`wrench-iron-combination.png`（A 主推：梅花+开口）/`wrench-iron-double-open.png`（B）/`wrench-iron-double-ring.png`（C）/`wrench-iron.ico`/`wrench-iron-sheet.png`；45°、白底、Q 比例、平滑金属反光；概念稿/可选终稿，未接入/不发布；P0 不 waiver；L2 | 19 §4.58 |
| D134 | **Q 版扳手图标**（用户：Q版/斜45°/顶部反光）：`wrench-q-purple-face.png`（主推带脸）/`wrench-q-purple.png`/`wrench-q-silver-face.png`/`wrench-q.ico`/`wrench-sheet.png`；白底、紫色金属、4角星+高光、悬挂孔；概念稿/可选终稿，未接入/不发布；P0 不 waiver；L2 | 19 §4.57 |
| D133 | **水墨风紫色彼岸花**（单朵、侧视；参考 OIP-C.webp）：`ink-purple-spiderlily.png`/`ink-sheet.png`；水彩晕+墨线+飞溅；花瓣与花芯分开；长花丝+清楚花药点；白底无字；概念稿待确认，未接入/不发布；P0 不 waiver；L2 | 19 §4.56 |
| D132 | **动漫风格彼岸花概念稿**：`anime-bloom.png`（盛开）/`anime-bud.png`（初绽）/`anime-sheet.png`；6 高拱反卷花瓣+6 长花丝发光+花心+星芒+柔光；白底无字；Man=anime-bud、Pure=anime-bloom；概念稿待确认，未接入/不发布；P0 不 waiver；L2 | 19 §4.55 |
| D131 | **B 方案彼岸花修订**：旧 B 不像彼岸花→按 Lycoris 特征重画（6 窄瓣反卷波边 + 6 长花丝花药 + 无叶短葶）；B2 盛开/B3 初绽（推荐 Man=B3 初绽，Pure=盛开/开机终点）；`make_spiderlily.py`/`concepts-b-sheet.png`；概念稿待选，未接入/不发布；P0 不 waiver；L2 | 19 §4.54 |
| D130 | **无文字图标概念稿**（`assets/brand/man-icon/concepts/`）：A 三瓣成 M / B 含苞+花丝 / C 花中负形 M / Pure 五瓣参考；白底+紫色彼岸花同源；**待用户选**；未替换文字版/未接入/不发布；P0 不 waiver；L2 | 19 §4.53 |
| D129 | **Man 品牌图标**（用户要求白底 + 文字上方花瓣）：`assets/brand/man-icon/`（1024/各尺寸 PNG + 多尺寸 ICO + 生成脚本/README）；Georgia Bold `Man` 深墨紫 + 5 片紫色花瓣仅在上方；**仅设计资产、未接入 C+3/安装器/快捷方式/编辑器**；不发布、不改 C+3；P0 不 waiver；L2 | 19 §4.52；`assets/brand/man-icon/README.md` |
| D128 | **P14/IR-39**：dev-latest 仍存在（R27；非 C+3）；D126/AGENTS“用户删”措辞不一致→**待用户删除 Release+tag 并复核**；未删前写“将删除/尚未删/历史不新增”；C+3 永不上传；release.yml 保持停用；39 发现/OPEN 9（P0 3；P2 6：IR-24/28/29/35/38/39）；29FI 22/7/0/0；P0 不 waiver；L2 | 19 §4.51 |
| D127 | **IR-38 跨平台复现**（verify `1b3074a7`）：Linux/C+3 clean VM 损坏已装 manifest → version/doctor 0/0 不告警；Linux plain/force uninstall rc1 安全；Windows Inno 卸载安全；IR-38 仍 OPEN P2、不阻断冻结/FI；建议 P14 诊断/恢复 UX+文档；29FI 22/7/0/0；IR-35 OPEN；F-02/F-03；不发布；P0 不 waiver；L2 | 19 §4.50 |
| D126 | **发布 workflow 已停**（主线 `56b9f52b`；Lead 核对）：release.yml 移除 push 触发/仅 workflow_dispatch 构建自检、3 处上传 `if: false`、contents: read；无自动 Release；CI/源码/提交正常；**用户将删除已上传 Releases（P14 20:4x 时 dev-latest 仍存在；IR-39 待删/复核；未删前按历史存在、不新增、不宣传；不得写已删）**；dev-latest=R27 历史不新增；D125 设计清单已写；正式发布再恢复；P0 不 waiver；L2 | 19 §4.49 |
| D125 | **设计清单写入：Man 语言彻底弄完前不上传 Release 包**（用户 2026-12-23）——彻底弄完=1.0 全部设计清单+全部门+全部测试/验收+用户明确同意；不建/不更新 GitHub Release/dev-latest/pre-release/Assets；内部包仅本地；其他 GitHub 正常；release.yml 的 Release 上传须停（主线/CI）；设计清单/README/AGENTS 已改；P0 不 waiver；L2 | 19 §4.48 |
| D124 | **用户澄清：只停 GitHub Release；其他 GitHub 正常上传**（源码/提交/CI/Actions artifacts 等正常）；不建/不更新 dev-latest/pre-release/正式/Release Assets；主线/CI 停 release.yml 的 Release publish；内部测试包仅本地；正式发布待全清单+全测试+用户同意；已有 dev-latest=R27 历史不新增；不删/不私有化（未要求）；P0 不 waiver；L2 | 19 §4.47 |
| D123 | **用户：不要发布到 GitHub Release**（2026-12-23）——不向 GitHub Release 发布任何产物（dev-latest/pre-release/正式/Assets）；内部测试仅本地；**主线须停用 release.yml 的 push 自动上传**（Lead 不改 CI/无 token；停用前勿 push main）；已有 Releases 历史产物不新增/不宣传，清理待用户明确；正式发布待全清单+全测试+用户同意；P0 不 waiver；L2 | 19 §4.46 |
| D122 | **用户：内部测试包也不上传 GitHub**（用户 2026-12-23）；所有包仅本地/内部；不上传 GitHub Releases/dev-latest/pre-release/Assets；**停 dev-latest 自动上传**（主线/CI；Lead 不改 CI/无 token）；已有 GitHub Releases 清理/私有待用户确认；正式发布仅在整个 Man 语言设计清单全部完成+各种测试+用户同意后；C+3 内部冻结；P0 不 waiver；L2 | 19 §4.45 |
| D121 | **用户发布冻结（2026-12-23）**：整个 Man 语言设计彻底完成前**不发布**（不发正式/pre-release/候选包；不上传 C+3 到 dev-latest/GitHub Releases；不对外宣告可用）；C+3 仅内部冻结候选；dev-latest 仅内部开发产物（是否停更待确认）；不因发布冻结停止收口；发布解除需完成+用户同意；P0 不 waiver；L2 | 19 §4.44 |
| D120 | P13：C+3 冻结核实；IR-38 [P2] OPEN（D03：损坏已装 manifest 后 doctor 0/0 未告警；Inno 卸载安全；Linux fail-closed；非阻断）；IR-35 OPEN；29FI 22/7/0/0（非 29/29）；C+3 冻结携带 IR-38；用户接受冻结；不发布；P0 不 waiver；L2 | 19 §4.43；P13 `f8811bdb`；verify `c0979857` |
| D119 | C+3 冻结为候选（E4 9b504a93/归档 candidate-c3-9b504a93；D116 本地重打/run_id=local/未上 dev-latest/无签名）；**非 release-ready/未发布**；发布由用户；IR-35 OPEN；Windows clean Win11 FI 已跑（B05/D03/D08/D09/D04 等限定；B01/B02/B03/E03 partial；D01/B04 未跑）；F-03/F-02/F-04 不变；P0 不 waiver；L2 | 19 §4.42；`docs/l9.5/candidate-c3-freeze-2026-12-23.md`；`docs/l9.5/winfi-c3-windows-2026-12-23.md` |
| D118 | IR-36 事件：C+2 归档/audit/F-02 fixtures `SHA256SUMS` 被干跑硬链接污染（592B/6 行）→ 还原 514B/5 行 `88ff6f05…`、解链、清 temp、存证；C+2 ARCHIVE 9/9 bad=0；C+3 不受影响；verify 复核/P12；C+3 冻结待 IR-37/P12；F-02/F-03 OPEN；不写全过/发布 | 19 §4.41；`docs/l9.5/ir36-c2-archive-restore-2026-12-23.md` |
| D117 | C+3/E4 身份/计数证据口径：E4 head 9b504a93 固定、不新增 E5；branch manifest/gate 仍 E3 期→以 E4 CI/归档 README/logs/local provenance/main D115–D117/verify E4 gate/P11 IR-34 覆盖；tar commit=E4；计数 E4 实测；E4 CI 绿前提；不冒充 GHA | 19 §4.40；C+3 决策 §7 |
| D116 | C+3/E4 本地重打 fallback 授权（无 gh/token；E4 CI 绿前提；repair 本地构建 6 包+install.sh 第 10 项；local provenance 不冒充 GHA；归档 candidate-c3-9b504a93；P11 声明；clean VM E4 tar+交付 installer） | 19 §4.39；C+3 决策 §6 |
| D115 | C+3/E4：E3 CI 红（install 夹具）→ E4=E3+仅 checks.rs test-only install 夹具（来自 B5-R25 b7ed0596；无 B5 产品/其他 crates/CI）；E3 作废；E4 须 CI 绿；install.sh 仍 38645def；10 项/clean VM/P11 | 19 §4.38；C+3 决策 §5 |
| D114 | C+3 候选 = C+2 E2 + repair-485（无 B5）；`install.sh` 作为第 10 个资产（9→10；SHA256SUMS/provenance/归档/audit 覆盖；tar 不含 installer；clean VM 用交付 installer）；P11 待 C+3；不写 release-ready/发布 | 19 §4.37；`docs/l9.5/candidate-c3-decision-2026-12-23.md` |
| D113 | Pure 桌面外壳：垃圾桶（用户命名，桌面图标可删）、底部任务栏/菜单按钮固定最左/运行应用居中、Win 菜单（应用+设置/顶部左按钮/右侧列表/限高/下→上）、Alt+Tab 图标-only；紫色彼岸花系统图标；Lottie 彼岸花开机动画（默认一次/可替换/可循环/加载并发/至少一遍/加载完成且第一遍过长→强切锁屏）；BOMB-UI6/7 新 Must；**用户 17:3x 确认：第一遍上限 8s/硬上限 30s、菜单≤60% 屏高、Alt+Tab 每窗口一图标、BOMB-UI6/7 新 Must** | 19 §4.36；Pure 25 |

## 2. 角色与写入规则

- **Lead**：计划/设计/评审/验收/文档；**不写 Man 代码**。当前 Lead 负责 AI 规则/交接/规划文档整理与 D93–D170 文档落地。
- **主线 AI**：Gate-L 主线代码/测试/证据；当前 **B6-R22 clean 收口（a62031e6；门 910.1s/1796；CI 51517506048 success + 回填 fee5bfc9；R23–R40 暂停；恢复后先审计已写完的、不推 R23）**；见 `docs/l9.5/mainline-40-rounds-2026-12-23-b6.md`/HANDOFF；**主线优先、唯一 core writer（D142）**；全量门/锁中其他线只读。**修复 AI**：只修；当前无待修 bug/待命；FI-FIND-01/02 已由 P11 CLOSED_BY_REVIEW；候选 C+3=`9b504a93` 已冻结（内部候选/非 release-ready）；B6 不入候选；F-04 带限制关闭；门中只读。
- **并行 AI-1 `docs-delivery`**（用户 2026-12-22 批准；`task-1`）：GL-05/06/07 + COMMON-01 文档/交付；只写 `docs/manual/**`、`docs/l7/dogfood-*`、`dogfood/**`、`docs/l9.5/gl-05/06/07/common-01/parallel-docs-*`、`scripts/manual-*`/`contract-*`；不碰核心/共享/主线 WIP；需要核心/CI 改动写请求给 Lead。
- **并行 AI-2 `verify-release`**（`task-2`）：GL-09/10/11d + 安装/CI/Linux/真机验证；只写 `docs/l9.5/gl-09/10/11d/verify/release/parallel-verify-*`、`scripts/verify-*`/`linux-verify-*`/`install-verify-*`；不碰核心/共享/CI workflow；需要核心/CI 改动写请求给 Lead。
- **独立评审 AI `independent-review`**（用户 2026-12-22 批准；`task-6`）：Gate-L/1.0 就绪度与证据 L2/L3 独立审计；**只读**，只写 `docs/l9.5/independent-review-*`；不实现、不改被审对象；独立于主线/docs/verify；向 Lead 汇报。
- **并行 AI 共同规则**：主线优先；主线全量门/锁中只读、不跑 cargo/check.cmd、不抢全量门；只 add 自己文件、不碰主线 WIP；不修改共享文档/状态/台账；只清自己启动的进程；分工/写范围/任务见 `规划清单/Man并行AI分工与协作.md`；**D151 暂停已由 D154 解除（用户 12:1x“开始干活”）；全线恢复**；当前并行 AI 为 `docs-delivery`（task-26）、`verify-release`（task-24）、`independent-review`（task-25：P17–P19c 完成；P19d 暂停）**；D142 起按任务并行（只读/自己范围）；**Gate-E/S/编辑器/Pure/UI/驱动/Man-App 不并行开工**（门序）；旧 inactive 子智能体不属于团队。
- **源码边界**：只写本目录 `Man语言开发`；UI/编辑器/Pure/驱动各在自己仓库，不混放、不复制、不用路径依赖互相编译。
- **锁**：共享文件/提交/全量门前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock`；释放后再离开。
- **只提交自己的文件**：禁止 `git add -A`/`git add .`/整目录盲加；提交前核对 staged；不提交他人 WIP；不 force push/不改 remote/不 reset --hard/clean；push 只推 `main`。**不要把主线 WIP 代码/文档夹带进文档提交**。
- **全量门**：同一时间只允许一个 `scripts\check.cmd`；主线门中修复 AI 只读/待命；D91。
- **NPU 口径（2026-12-22 D104）**：D103 把 GPU/NPU/加速器列入 1.0（阶段后置）；**D104 已补最小设计 `设计文档/25-NPU、GPU与加速器设计.md` + GAP-32**；语言不加 AI/NPU 关键字/张量类型，模型/加速走 C ABI/FFI+驱动/系统服务；**D105（用户 2026-12-22 问模拟/你看着来）**：1.0 NPU 项按**模拟/契约基线**验收（设计+C ABI+mock/simulated backend+契约/安全负例/回退；不要求真实硬件，GAP-32a 仍开放）；真实硬件/性能/认证另列 **GAP-32b**（不宣称）；**D106（用户 2026-12-22）：真实卡目标收窄为华为 Ascend 系列（Ascend 310P/910B、Atlas 300I 等），其他品牌不承诺/不实现/不测试；硬件数月后；**首选 PCIe 推理卡（Atlas 300I 系列），开发板非必需/仅可选；宿主需 Linux+PCIe 槽/供电/散热+CANN**；当前仅设计 v0.1，无实现/硬件证据**；**用户 2026-12-22 晚：无卡，实机测试先不做，GAP-32b 延后；D105 模拟基线继续**；**不得宣称已支持华为/任何 NPU/1.0 NPU 项完成**；旧冲突已清。
- **环境/CI（2026-12-24 更新；D142 并行）**：Linux 全量走 GitHub Actions；QEMU TCG/WHPX 可用；clean Win11/Fedora 43/Rocky 10/clean Linux VM 已跑（F-04 带限制关闭）；真机/物理 UEFI/板卡/NPU/arm64/物理 air-gap 仍 ENV_BLOCKED；C+2/C+3 非 release-ready；B6 仅 CI（release 未触发）；verify task-24 走 C03/E03-Linux VM + Windows runbook；详见 HANDOFF/总览/F-04 记录。
- **轮末清孤儿**：只清本轮/自己启动的测试进程；先查 PID/命令行/父进程，禁止全局按名杀；具体规则见旧版 AGENTS（git 历史）与 HANDOFF；清不掉报告并阻塞下一轮。

## 3. 顺序与门（D72/D103）

- **Gate-L（语言）→ Gate-E（编辑器）→ Gate-S（Pure）**；Gate-L 未过不写编辑器/UI/驱动/Pure 实现；Gate-E 未过不写驱动/嵌入式 UI/Pure/ISO B0 实现。
- **主线核心先**（P0 GAP-03/07/25、GL-11、真机/性能/手册/dogfood/契约等）；**其他线路后**（嵌入式 post-Gate-E、编辑器 Gate-E、Pure Gate-S、兼容/包验证等；服务器线路已删除 D108）；**聚焦嵌入式（32/64；仍不支持 8/16）+ 独立生态（Pure/Man-App/编辑器/UI/驱动/工具链/包）**；全部在 1.0 内完成。
- **不新增 Gate、不新增语言语法/第六模式/方言**；**BOMB-01 既有 Must 不删；D112（BOMB-APP6..8）/D113（BOMB-UI6/7）新增 Must（用户要求）；其他不静默加 must**；对外不写“1.0 已发布/可用/已采用”。
- **恢复后先审计再推轮（D170；用户 2026-12-24）**：恢复后**主线先不推 R23–R40**；先审计已写完的设计清单/设计文档/实现与证据（D171 A 落地、过期状态、GAP、C+4 pending 等），审计报告/修复经 Lead 确认后再推 R23。**不改语言方向/特性/语义；ZRG-01/GAP-34 已由 D174 撤销，不再要求；不新增 Gate。**

## 4. 四条要求与红线（D73–D75/D90）

1. **性能 = 可预测**：无 GC/异常/RTTI/隐藏分配；与 C/Rust 同量级；真实负载证据，不拿微基准/改基准充数。
2. **安全 = 默认安全**：越界/溢出/未初始化/悬垂/数据竞争 = 编译错或有定义失败；不静默错值；性能出口显式 `unchecked`/`unsafe` + 理由 + 审计。
3. **简洁**：27 关键字；无分号/`->`/`pub`/宏(v1)/隐式转换；缺能力登记 GAP，不砍内核/驱动必需能力；L10 宏为 1.0 交付但不塞入核心。
4. **易用**：`@` 插值、表达式导向、模式糖、强诊断；RAII 自动析构；易用糖必须编译期去糖、零成本、无隐藏分配；每个 edition 新糖 ≤5。
- **红线**：不得把 GAP 写成已实现；不得用“产品级/不是玩具/v1 完成”自评；不得手写当前测试/诊断数字；安全 > 性能 > 简洁 > 易用。

## 5. 工程/提交/构建

- **规范来源**：`设计文档/01–25`；权威顺序 = 真实行为+实测 > 规范 > 20/21 台账。改文档改新目录；新增 OQ 登记 19；当前值同步 `status/manifest.json`。
- **工具链/安装**：D53 默认 full 自包含、用户零依赖；`MAN_LLVM`→`MAN_HOME/lib/man/llvm/bin`→PATH；D61 可安装可卸载零残留；D54 产物/大文件不入库，大文件在 `Man大文件`；D55 官方编译器=stage0；详见 14/19。
- **开发期**：不打版本 tag、不发正式 Release、不 bump 版本；**产物只留本地/内部归档，不上传 GitHub Release/dev-latest**（D124/D125；其他 GitHub 源码/提交/CI/Actions artifacts 正常）；不提交 `target/`、`dist/out/`、日志、临时文件、密钥。
- **提交**：功能/文档/状态分开；中文提交信息；只 add 明确拥有的文件；push 失败即停报告（不改 remote/不强推）。
- **测试**：`scripts\check.cmd` 必须绿；H0 smoke 每次；H1/H2/H3 按 D66/门；QEMU/测试进程超时回收；轮末孤儿清理。

## 6. 仓库/平台边界

- **UI 三仓**：应用+编辑器 UI=`Man应用ui库`（U0–U5，Gate-E；编辑器 UI 需求在 `docs/editor-ui-requirements.md`）；系统 UI=`pure系统ui库`（U3/U4，Gate-S 后/P1–P4；D103 纳入 1.0）；嵌入式 UI=`embedded系统ui库`（post-Gate-E；EM-0..4；不依赖 Pure）。**三仓不混用、不复制**。
- **四驱动库**：`驱动核心库`/`通用驱动库`/`iso驱动库`/`embedded驱动库`；全部 **post-Gate-E**；BSP 不进库；Pure 专用驱动进 iso；common/embedded 与 Pure 并行；不按驱动改语言；D57/D58。
- **编辑器**：Gate-E；五模式 ISO/应用/嵌入式/驱动/库；库模式无 driver；E0 起全部 Man；D95 烧录 post-Gate-E；D97/D98/D99；Android 目标/JNI 已删除；Android Studio 风格仅参考。
- **Pure**：Gate-S；**PC/桌面（D108 删除服务器 profile/GAP-27）**；`.pck`/`.gm` 不是库；W2/P5/W3/完整 U5/GAP-26 等按 D103 纳入 1.0；仍不进 Gate-L。**Pure 安全与可追踪为独立生态硬 NFR（D108）；D110 CLI/凭据/改密、D111 文件索引/安全组/可疑痕迹/IP 风险、D112 默认 Firefox（隔离 Linux VM/PCK）/图片查看编辑/视频/目录白名单已入设计稿（未实现/不新增 Gate）；Pure 23/24/22；不夸大绝对安全。**
- **库/驱动/UI 发布**：D98 单文件 `.manpkg`（源码/IR + 可选目标静态对象 + manifest/签名/SBOM），**不是文件夹、不是 `.so`**；静态链接；源码仓不存构建产物；发 Releases/registry。D99 整包验证/模式/目标/符号/ABI/依赖/签名；编辑器不是唯一防线；跑测试只补充。当前无 `.manpkg`/验证器/registry。
- **兼容**：D93 `compat/<item>/` 隔离、可选、非 TCB、可卸载；D94 AOT/胖包，不默认运行时翻译/VM；不新增语法/设备特判。

## 7. 文档索引

- 状态/下一步：`HANDOFF.md`、`status/manifest.json`、主线 `docs/l9.5/mainline-40-rounds-*`、`docs/l9.5/gap-*`
- Gate/阶段：`规划清单/Man三环Gate清单.md`；待修：`规划清单/Man语言-待修清单.md`
- 规范：`设计文档/01–25`；决策/开放问题：`19`/`22`；历史证据：`21`、`docs/l6`、`docs/l7`、`docs/l9.5`
- 技术坑位：`KNOWN_PITFALLS.md`（**技术参考，不是规则**；规则以本文件/19 为准；当前由主线 WIP 更新）
- 计划：`BOMB-01全栈首发清单`、`全栈炸弹首发与野蛮生长`、`Man-App应用版路线`、`Man语言暴力测试规划`；兼容：`compat/README.md`
- 编辑器/Pure/UI/驱动：各仓 `AGENTS.md`、README、设计/规划文档

## 8. 维护约定

- **HANDOFF/交接更新**：必须**整份替换当前内容**，禁止追加/复制旧副本（IR-14 曾 8 份、R4 收口又追加 4 份）；保留一份；历史在 git；脚本更新先截断再写。

- 新决策写 `设计文档/19` 并更新 17/22/24/三环/AGENTS 相关摘要；**不要把整段决策复制到每个仓 AGENTS/HANDOFF/README**；重复通知/旧 Lead 留言直接删除，历史留在 git。
- 每个仓库 `AGENTS.md` 只保留：本仓职责/边界/阶段/专属规则 + 指向本文件/19 的链接；全局规则不重复。
