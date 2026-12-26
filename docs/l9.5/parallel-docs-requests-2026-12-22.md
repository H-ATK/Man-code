# 并行 AI-1 `docs-delivery` 请求清单（2026-12-22）

> 用途：GL-05/06/07 + COMMON-01 首期发现的、**不在我写范围**或需 Lead/主线/CI/环境决定的事项。
> 原则：不自行修改 `crates/**`、`status/**`、共享规则/规划、`设计文档/**`、`.github/**`、主线 WIP；本文件只提请求 + 证据 + 建议。
> 关联：`docs/l9.5/gl-05-06-07-common-01-plan-2026-12-22.md`、`gl-07-contract-review-2026-12-22.md`、`common-01-evidence-2026-12-22.md`。
> **2026-12-23 17:35 恢复（九期）**：清单冻结、HOLD 解除；Lead 指示 docs 线恢复（docs 手册/交付索引、QEMU CI、R-05/F-04 clean VM 口径）。**最新状态见本页 `## 九期结果（2026-12-23 17:35 后恢复）`**：QEMU CI Stage 2 blocking 已由主线 B5-R1 落地（R-06 收敛）；R-05/F-04 口径已同步（F-04 带限制关闭）；IR-13 已由 independent P8/P10 复核 CLOSED_BY_REVIEW；D112/D113 设计稿未实现（手册 16 章）。**八期及之前“待主线/19:03 仍未接/待复评”均为历史记录**，以九期与最新 independent/Lead 为准；不写 29/29、F-04 全过、C+2 release-ready、通过/发布。
> **D185/D186：白帽/安全工具并入 Pure 可选组件（默认不装；不做独立白帽 OS）；D186 用户选 A：不列入 1.0/BOMB、不阻塞；BOMB/1.0 全清单不变；白帽工具待 Pure 系统开发时再写；当前未设计/未实施/未排期；扫描/渗透/CTF/逆向未来应做；仅不做 DDoS/CC/DoS；D186 动机（Kali/不是另一个 Kali/日常可用性优先）；暂停（B6-R28 收口后；R29–R40 未启动；恢复需用户明确指令）（2026-12-24 21:3x；task-67）**：**D185**：白帽/安全工具并入 Pure 统一系统、作为可选组件（默认不装；安装时可选、默认不勾；可后加/可卸；不做独立白帽 OS；不进入 TCB/默认启动/默认网络）；**D186**：可选白帽组件不列入 1.0/BOMB、不阻塞；BOMB/1.0 全清单不变；白帽工具待 Pure 系统开发阶段再写；当前未设计/未实施/未排期；不写“1.0/BOMB 已含白帽/已排期/已实现/已支持白帽/不做扫描渗透/已计划攻击工具”；不写攻击工具操作细节/教程；**暂停**：B6-R28 clean 收口后暂停（R29–R40 未启动；B6 28/40；余 12 轮）；**本轮不写 R28/IR-47 结论**；C+4 冻结/D178 C+5=A；HTML 330,796/`ccd964af…`；归档 15；见本页 `### D185/D186（task-67）`。
> **D183/D184r：Pure 不永久移除/保留 1.0/BOMB/慢速 + 白帽转向工具范围澄清（扫描/渗透/CTF/逆向应做；仅不做 DDoS/CC/DoS；条件性、未实施）（2026-12-24 21:1x；task-66）**：**D183**：Pure 不永久移除、保留 1.0/BOMB-01 全清单、慢速开发（低优先级、不抢语言+编辑器主线；Gate-L→Gate-E→Gate-S 不变；Gate-S 前不写实现）；当前主攻=语言+编辑器；**D184/D184r**：仅低采用率时条件性白帽/安全测试转向（未实施、非当前定位、不自动转向、需用户批准、不新增 Gate、不改变通用 Pure/1.0/BOMB）；**扫描/渗透/CTF/逆向等应做；仅不做 DDoS/CC/DoS 直接拒绝服务攻击工具/服务**；不做未授权攻击/攻击型黑产/破坏性投放；合法授权/隔离/靶场/合规伦理；不写“已支持白帽/已纳入 1.0/不做扫描渗透/已计划攻击工具”；不写攻击工具操作细节/教程；C+4 冻结/D178 C+5=A；R28/IR-47 已收口（D188/v36；IR-47 CLOSED_BY_REVIEW；R28 clean；P26 更正）；HTML 326,565/`4b3efa5d…`；归档 14；见本页 `### D183/D184r（task-66）`。
> **D182/v34：R27/IR-46 收口 + R27 测试更正 + C+4 冻结/C+5=A（2026-12-24 21:0x；task-65）**：R27 `a45b1880` 收口（门 905.9s/1801/0/6/146+QEMU 8/8；CI `51585696897` success+回填 `7b9f5275`；R27 clean）；**IR-46 → CLOSED_BY_REVIEW（P0；P25 `4147f146`；fix=R27；verify `9c0c12e6`+`6f808132`；task-64 最终 `acf35049`）**；R26 基线 FN 5 类（M0/M1/M1b/M2/M3）→ R27 5/5 拒（Rust E0506）；**R27 测试更正：6 拒+5 允（11 例）非 9+4；M1c 不在测试内（R26/Rust 允→R27 保守拒）；q-live R26/R27 拒、Rust 允（报告“rustc 亦拒”不准确）；历史保留并更正**；**v34 46/CLOSED 30/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4）；P0 8（5 闭含 IR-46）**；**C+4 仍含旧 IR-43/IR-45/IR-46/IR-47、不含 R23–R28；R23–R28 不进 C+4；C+4 冻结/DEFERRED；D178 C+5=A**；**R28/IR-47 已收口（D188/v36；IR-47 CLOSED_BY_REVIEW；R28 clean；P26 更正）；R27 遗留 Gate/17/21 WIP 由 Lead 同步**；HTML 324,899/`fe49d4d0…`；归档 13；见本页 `### D182/v34（task-65）`。
> **D179/D180：范围=语言设计清单+编辑器开发清单（Pure 保留/慢速（D183））+ 更新先卸载旧版再安装新版（GAP-35 待实现）（2026-12-24 20:1x；task-61）**：当前范围=**语言设计清单+编辑器开发清单**；**Pure 保留 1.0/BOMB、慢速开发（D183）**（不启动/不排期/不作为当前交付/验收；不删除设计/1.0；BOMB/1.0 全清单暂不修改；恢复需用户明确）；Gate-L→Gate-E 不变；编辑器纳入范围但 Gate-L 未过不写实现；**更新安装统一“先卸载旧版，再安装新版”（语言+编辑器；禁止覆盖安装/新旧混放；保留用户工程/配置；旧卸载失败中止；deb/rpm/tar/Windows Inno；GAP-35 待实现/OPEN；当前安装器未改造；不写更新已实现/已验收）**；C+4 冻结留档/不发布；D178 暂不做 C+5；**R27/IR-46 已收口（D182/v34）**；HTML 322,076/`fecc39f1…`；归档 12；见本页 `### D179/D180（task-61）`。
> **D178/v32：R25/R26/IR-45 收口 + R24 基线更正 + C+4 冻结留档/暂不做 C+5（2026-12-24 20:1x；task-59）**：R25 `57e69437`（部分；A/B/G1–G5 9/9 拒；N5 族仍 FN）+ R26 `f646277b`（N5/N5a/N5b/N5c 4/4 拒；borrow 68/68；总 1800；门 829.1s/1800/0/6/146+QEMU 8/8；CI `51578632026` success+回填 `d8a5bb22`；**R26 clean**）；**IR-45 → CLOSED_BY_REVIEW（P0；P24 `ba71e6aa`；verify `cb409986`）**；**R24 基线更正**（FN 7 类；A c3/G3 g 已拒；R25 测试 8 拒+4 允；R26 测试 4 拒+4 允）；**C+4 冻结留档（含旧 IR-43/IR-45；不验收/不重打/不发布/final DEFERRED）；D178 用户选 A：暂不做 C+5；下一内部候选等 B6 40/40 或 Gate-L；R23–R26 不进 C+4**；**v32 45/CLOSED 29/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38）**；R27/IR-46 已收口（D182/v34）；HTML 320,483/`a847bc45…`；归档 11；见本页 `### D178/v32（task-59）`。
> **D177/v30：R23 收口 + IR-43 CLOSED_BY_REVIEW + verify C+4 final（Linux 43/0/1；证据齐但 C+4 冻结/DEFERRED）+ L1 修正（2026-12-24 18:5x；task-55）**：R23 `304ff0ab`（门 912.5s/1797/0/6/146+QEMU 8/8；CI `51559858554` success+回填 `dfe2f010`）；**IR-43 → CLOSED_BY_REVIEW（P0；P22c `7086ab0e`；C1–C3 修复后拒；L1 = 正确保守拒（exit1 `E-BORROW-CONFLICT`；与 rustc E0499 一致；非 FP））**；**C+4 pinned `7539ff37` 仍含旧 IR-43 → 冻结/不可验收/不重打/不发布/final DEFERRED；R23/R24 不进 C+4；C+5 待用户决定（未定）**；**R24 `eb2fd0d2` 扩展回归：门 `818.1s/1798/0/6/146+QEMU 8/8` 通过、CI/回填 `97328c74` 已完成**；**v30 44/CLOSED 28/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38）**；HTML 319,864/`f84b4e17…`；归档 10；见本页 `### D177/v30（task-55）`。
> **D176（历史；D177 见上）：IR-43 [P0] + IR-44 [P2] + C+4 受影响/不验收（2026-12-24 17:3x；task-54；v29）**：**IR-43 [P0] OPEN（D176 时点；D177 已 CLOSED_BY_REVIEW）**（条件分支多候选 `vec_push` + 重借用 → unsound FN；R22 代码；主线审计 `3f0c90e2` + P22 独立确认）→ **C+4 pinned `7539ff37` 含 IR-43 → C+4 受影响、不可验收/非 release-ready/不关闭；C+4 final DEFERRED（R23 修复+重建/复评或 Lead/用户处置；P0 不 waiver）；R23 授权为 IR-43 修复轮（不进 C+4）；不重打 C+4、不发布**；**IR-44 [P2] → CLOSED_BY_REVIEW（P22b `23045dbe`；D176 `629920c1` 修复复检通过；残留 2 项非阻断）**（Lead 修设计侧；docs 修 manual/README/HTML 的 D175/D176 横幅、GAP 01..33、IR-43 说明）；**v29 44/CLOSED 27/OPEN 8（P0 4：IR-01/02/03/43；P1 0；P2 4：IR-28/29/35/38；IR-44 CLOSED_BY_REVIEW）**；Linux clean VM/final pending；HTML 319,864/`f84b4e17…`；见本页 `### D176（IR-43/IR-44/C+4 不验收；task-54）`。
> **C+4 文档同步 + D171/D174（2026-12-24 17:1x–17:2x；D175；task-50）**：C+4 内部候选（pinned `7539ff37`；archive `candidate-c4-7539ff37`；Windows clean VM P20b+图标 4/4；audit 24/24；29FI 28/1；readiness 4/24；installer `9fd24720…`；**Linux clean VM/final pending**；未完成验收/非 release-ready/未发布）；BOMB-01 = 1.0 全清单（D171 A）；优化线删除/停止（D174；不优化；默认/兼容性不变；审查报告仅历史）；v27 42/CLOSED 27/OPEN 7（P0 3）；R22 clean 收口（CI `51517506048` success+回填 `fee5bfc9`）；R23 未启动（D170/D175 主线先审计）；C+3 冻结/C+2 未动；R20 HOLD；HTML 318,127/`11eaa764…`；见本页 `### C+4 文档同步 / D171/D174 / D175（task-50）`。
> **task-45 同步（2026-12-24 13:4x；P21b `0693c4c3`；v26）**：**IR-42 → CLOSED_BY_REVIEW（P0）**；**IR-41 → CLOSED_BY_REVIEW（P1）/FI-FIND-05 关闭**；**B04 fixed-build EXECUTED_VERIFY（限定；非 C+3）/C+3 旧 B04-PARTIAL**；**29FI 28/1/0/0（非 29/29）**；**v26 42/CLOSED 27/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4）**；R22 `a62031e6`（门 910.1s/1796；CI 待回填；R23 待续）；R20 HOLD；C+3 冻结/C+4 未定；HTML 317,442/`3e1ec92a…`；R-03/R-11/binary_stale 现状；GL-05/06/07 不关闭；见本页 `### 十二期更正 3 / task-45`。
> **十二期（2026-12-24 12:1x–12:4x；D154/task-33；B6-R16–R19 手册/HTML + GL-06/GL-07 + 状态 v22/v23）**：示例 19+15=**34/34**；教程 **19/19**；片段 33/66；HTML **314,704 B/`90db3fa1…`**（已归档；IR-42 更正后当前 316,467/`c3b87491…`）；GL-06 **18/91/5355（未完成、未新增模块）**；GL-07 **contract-all 0 fail/2 warn/5 info、contract-bi 0 fail/1 warn/3 info**（R-03；R-11；binary_stale 瞬态）；**R-12 新观察**（跨轮同函数保守误报待主线分诊）；状态 **v22/v23：41 发现/CLOSED 24/OPEN 8（P0 3；P1 1：IR-41；P2 4）**、**29FI 28/1**、**B04=PARTIAL+候选/IR-41 P1**、R19 完成/R20 已提交（CI 待回填）、C+3 冻结/无发布、IR-39/40 CLOSED/dev-latest 已删、D153 图标仅资产；见 `## 十二期结果`、`docs/l9.5/gl-05-b6-manual-sync-r16-r19-2026-12-24.md`、README §9。
> **十一期（2026-12-24 07:2x–08:0x；D142/task-26；B6-R9–R15 手册/HTML + GL-06/GL-07 收口）**：示例 18+11=**29/29**；教程 **19/19**；片段 33/66；HTML **312,043 B/`0d46e05d…`**；GL-06 **18/91/5355（未完成、未新增模块）**；GL-07 **contract-all 0 fail/2 warn/5 info、contract-bi 0 fail/1 warn/3 info**（R-03；**R-11 新增 `hashmap_entries`**；binary_stale 瞬态）；当前 v18（40 发现/OPEN 8、29FI 23/6、E02/IR-24 已收、B6-R15 完成/R16 门过）；**C+3 内部冻结/未发布；IR-39 dev-latest R27 仍存在（未删）**；见 `## 十一期结果`、`docs/l9.5/gl-05-b6-manual-sync-2026-12-24.md`、README §8。
> **十期（C+3/E4；2026-12-23 19:5x）**：C+3/E4 `9b504a93` 已本地重打（D116）+ verify（clean VM 19/19；10 项；`install.sh` 第 10 项 `38645def…`）+ readiness c3（4/24/0/4/1/0；C+2 保留 DEFECT 2）；**D126 release.yml 已停（`56b9f52b`）；D127 IR-38 跨平台复现（仍 OPEN P2；P14 诊断/恢复 UX+文档）；P13 已出（`f8811bdb`）：IR-38 [P2] OPEN（D03 诊断缺口）；IR-35 OPEN；计数 38/CLOSED_BY_REVIEW 21+CWL 1+FIXED 4+PARTIAL 4/OPEN 8（P0 3；P2 5：IR-24/28/29/35/38）；verify `c0979857`：Windows FI 复核+29FI 22/7/0/0（非 29/29）；readiness c3 4/24/0/4/1/0 不变；D119/D120：C+3 仅内部冻结候选（用户接受）；D121–D126 发布/上传冻结（不向 GitHub Release/dev-latest/pre-release/Assets 上传任何包；内部测试包仅本地；其他 GitHub 正常；停 release.yml 上传/停 dev-latest 自动上传；dev-latest=R27 历史不新增；正式发布待全清单+全测试+用户同意；不对外宣告可用）；非 release-ready/未发布/当前不建议发布；dev-latest=R27（B5）历史不新增≠C+3；内部包仅本地；不向 GitHub Release 上传；Windows clean Win11 FI 已跑并审阅（限定）；C+2 保留（已还原；IR-36 曾污染；不写“全程未动”）**；**详见本页 `## 十期结果`、`docs/manual/17-C+3候选获取与安装校验（未发布）.md`、`docs/manual/README.md` §7**；不写 29/29、F-04 全过、C+2/C+3 release-ready、通过/发布。

## 摘要（按优先级；2026-12-22 二期更新）

| ID | 请求 | 归属 | 状态（二期） |
|---|---|---|---|
| R-01 | 修 18 章属性/CLI 表（Lead 特批我改 18 + Lead 评审） | Lead | ✅ **已改**：18 §5/§8/§9/§10/§11 + §4.5；`contract-all -CheckOnly` **0 fail**；待 Lead 评审 diff 后合并 |
| R-02 | 28 个“18 多出”诊断码分诊 | Lead/主线 | ✅ **已分诊**：写入 18 §4.5（10 前缀/11 工具级/1 运行期/6 规划·占位）；不改 `codes::ALL` |
| R-03 | `termcheck` 是否补进 `--help`（或明确“内部探针、不进契约”） | 主线/Lead | ⬜ 未决（`contract-cli` 仅 warn；不影响 `-CheckOnly` 0 fail；**2026-12-24 07:38/12:18 两次复核 warn 仍在**） |
| R-04 | BI-01..32 单一源（契约化） | 主线/Lead | ✅ **2026-12-22 清零**：Lead 修 18 §1 25→32；本线补 18 §7 的 6 个 `user_*` 索引 → `contract-bi` 0 fail/0 warn/3 info；**2026-12-24 复核：0 fail / 1 warn / 3 info（`hashmap_entries` 仅在 03 不在 18 §7 → 见 R-11；不再称“清零”）**；BI 单一源按“只读对照 + 人工维护 03/18” |
| R-11 | **03 BI 表与 18 §7 的 `hashmap_entries` 不一致**（`contract-bi` warn，2026-12-24 新增） | Lead/设计 owner | 18 §7 补一行或 03 调整；本线不改 18/03；不阻断 `-CheckOnly`（0 fail）；**12:18 复核 0 fail/1 warn/3 info，warn 仍在** |
| **IR-42 (P0) → CLOSED_BY_REVIEW（P21b `0693c4c3`；原 R-12）** | 同函数先 Vec 元素借用（`q=&mut *v[0]`，甚至未读；或 R16 `v=w`+q）再做 R18 `sa.v=sb.v; q3=&mut *sa.v[0]` → **FP** 写旧 a3 误报 `E-BORROW-CONFLICT` + **FN/unsound** 写新 b3 被接受（exit0）；对照正常；独立 P20 `a78dbcee` 复现（lanc 11:53:00） | 主线（分诊/hotfix）+ independent | ****非 R20 回归（P21 定论；R5+R1 既有；R18 依赖；R18/R19/R20 受影响；P20 原判撤回）****；**R20 CI success 仍 HOLD/不 backfill/不 clean 收口（含既有 IR-42 缺陷；R20 非引入者）**；**R21 `4c6c80c2`（门 805.9s/1795；CI success+回填 `dd410ec0`）（verify 11/11 正确仅临时观察、非验收；未提交/无门/CI）**；**不得写 R18 同函数保证**；示例 19 按轮分函数；不写修复完成/不自行关闭 | 疑 R20 改动回归或 R18/R20 既有交互；请主线在 R20 CI/后续轮分诊；本线不改核心；示例 19 按轮分函数（已验证）；**不写入 R19 保证**；详见 `gl-05-b6-manual-sync-r16-r19-2026-12-24.md` §1/§7 |
| R-05 | QEMU/干净 Windows VM/Linux 宿主验证窗口 | Lead/环境 | 🟡 **QEMU 目标机 8/8 已实测**（7 示例 + `lanc new`；保留自六期，九期未重跑）；**33 片段逐例（22+1+1+9；0 失败）**；教程 19/19；**QEMU CI Stage 2 blocking 已接**（B5-R1；`check.ps1` L67-68/`ci.yml` L210-227）；**F-04 = CLOSED_WITH_LIMITATIONS（非全过）**：clean Win11/clean Linux VM/Fedora 43/Rocky 10 已跑（安装/FI）；**真机/arm64/物理/UEFI/air-gap 仍 ENV_BLOCKED**；**GL-05 干净 VM 教程实跑仍未做**（F-04 不可替代）；D112/D113 设计稿未实现（手册 16 章） |
| R-06 | `check.ps1`/CI 接入 `contract-all -CheckOnly`、`manual-verify`、`manual-tutorial-check`、`contract-bi`、**QEMU 示例** | 主线/Lead | ✅ **第一批已落地**（B4-R3 `66f84b78`）；✅ **QEMU 示例 Stage 2 blocking 已落地**（主线 B5-R1；`ci.yml` L210-227 + `check.ps1` L67-68；Stage 1 run `51066915785` → Stage 2 run `51082097182` success；B5 门 QEMU 8/8；回滚=删两步+Step）；`contract-all` 0 fail；BI 0 fail/0 warn（可开 `-StrictBi`）；Linux full 属第二批 |
| R-07 | COMMON-01-1 “最终 MIT” vs D92 `MITNC-1.0` | Lead/用户 | ✅ **Lead 已处理**：三环 COMMON-01-1 改为 MITNC-1.0/source-available；common-01 evidence 已同步；发布前最终确认 |
| R-08 | 旧状态对齐：`设计文档/README.md` + `docs/l7/contract-generation-plan.md` | docs-delivery（Lead 授权） | ✅ **本线已改**（2026-12-22 三期；仅这两文件；Lead 评审 diff）；其他 Lead 文档旧标签仍列请求 |
| R-09 | GL-08 host std 排期（文件/进程/stdio） | 主线/Lead | ⬜ 未决（GL-06 D1/D4 仍阻塞；D0–D0.8 已做：18 模块/91 测试/5,355 行；**行数数值已过 5k 但 GL-06 未完成**；**收口报告已落盘 `docs/l7/dogfood-report.md`**；不再加模块等 GL-08） |
| R-10 | GL-06 D0–D0.8 + GL-05 文档发现（F1–F10） | 主线/Lead | ✅ **已裁决（IR-17 + F10 补充）**：**F1/F2/F4/F8/F10 → GAP-33**（22 L74；非 Gate-L 阻塞；D1/GL-04f 设计输入；不改行为）；**F3 → GL-04f**；**F5 → 已文档化**；**F6/F7 正面**；**F9 教程已修**；**F10 已登记 GAP-33**（Lead `4ae932a4`）；见 §R-10 与 `gl-06-d0-findings-routing-2026-12-22.md`；**本线未改 22/核心/待修** |

## 二期结果速览（2026-12-22 下午；详见各节历史 + 新证据）

- **R-01 已落地**：仅改 `设计文档/18-附录…md`（+57/−31 行；Lead 特批 + 待评审）：§5 属性 30 行/27 项/`#[test]` 可用；§8 CLI 15 子命令/`test`/11 长选项/`termcheck` 现状/未知 flag exit 2；§4.5 extras 分诊；§9/§10/§11 同步。**`contract-all -CheckOnly`：fail 9→0**（warn=1 `termcheck`、info=5）；证据 `gl-07-contract-diff-2026-12-22.*`（`git_head=711d8f2a`）。**未改核心/CLI 源码**。
- **R-02 已分诊**：28 extras → 18 §4.5；不需改 `codes::ALL`。
- **R-07 已由 Lead 处理**：三环 COMMON-01-1 改 MITNC-1.0（D92）；`common-01-evidence-2026-12-22.md` 已同步。
- **GL-06 D0 已做**（5 模块 / 23 测试；见 `gl-06-dogfood-d0-2026-12-22.md`）；**未做 ≥5k/文件/LSP**；D0 发现见 R-10。
- **GL-05 收尾**：教程旧 `print "..."` 代码块已迁移（27→0）；19 个完整 `fn main` 代码块 `--check` 全过（`gl-05-tutorial-blocks-2026-12-22.json`）；桌面 HTML 已重建（2026-12-22 13:16，292,608 B）；QEMU/asm/Cap 未自动验证（R-05）。
- **仍待**：R-03/R-04/R-05/R-06/R-08/R-09/R-10。

## 三期结果速览（2026-12-22 傍晚；task-5；详见各节与独立文档）

- **R-08 已改（本线；Lead 授权仅两文件；待 Lead 评审）**：`设计文档/README.md`（校准日 2026-12-22；D103 指针；诊断码 102；参考手册/GL-05 现状；CLI/未知 flag；CI/安装；GL-06 D0；GL-07 契约；1.x 旧计数；范围/决策未改）+ `docs/l7/contract-generation-plan.md`（102、属性/CLI 0 fail、BI 1 fail 待修、CI 未接；不再写 99/未做）。其他 Lead 文档旧标签仍列 R-08。
- **R-04 BI 只读对照已落地**：`scripts/contract-bi.ps1` + `docs/l9.5/gl-07-bi-contract-2026-12-22.md/.json`；**1 fail**（18 §1 “内建名索引（25）” vs §7 32；Lead 修 18 §1 即可）+ **1 warn**（6 个 `user_*` 未列 18 §7）+ 3 info（BI-30 缺状态列；9 个规划/未实现；源码-only 函数清单）。**不改 03/18/源码**；BI 单一源仍缺。
- **R-10 F1–F5 已分诊**：最小复现/分类（GAP/设计/文档）/影响/归属见 §R-10；**不改核心**；待 Lead 路由。
- **R-06 CI 提案 + runner 已备**：`docs/l9.5/ci-integration-proposal-2026-12-22.md` + `scripts/contract-ci.ps1`（不改 `check.ps1`/`.github`）；BI 默认非阻塞，18 §1 修后 `-StrictBi`。
- **仍待**：R-03（termcheck help）、R-04 的 18 §1 修复与 BI 单一源、R-05（环境）、R-06（Lead/主线批准并改共享/CI）、R-08 其他 Lead 文档、R-09（GL-08）。

## 四期结果 / 停点（2026-12-22；14:00–17:20 暂停；17:20 恢复后完成 task-8）

> 14:00 暂停期间按“可提交边界”停（`33489e7d`：18 §7 + BI + 停点文档）；17:20 恢复后门/锁空窗口（17:2x）用现有 `lanc`/QEMU 完成 D0/QEMU 实测与教程/HTML；**未重做已绿项**。本次未跑 cargo/check.cmd/构建；主线 B4-R4 门于 17:26 左右启动，本线验证在门启动前完成，门中只读/文档。

- **已完成并实测**：
  1. **GL-06 D0.5**：`selection.man`/`search.man`/`command_history.man`（新）+ `file_tree.man`（可见行/expand_all +2 测试）+ `lsp_msg.man`（typed 帧/body 查询 +2 测试）→ **8 模块 / 42 测试 / 2,287 行**（测试 1,197 / 代码+注释 ~935 / 空行 155）；`lanc test` **42 passed / 0 failed**（53.76s）；**一次通过、未改代码**；D0.5 未新增阻塞发现（F6 为正面证据：纯值结构体可返回、`Vec<i64>` 可返回、`Vec<&str>` 可 get）；借用误报 0。证据 `gl-06-dogfood-d0-2026-12-22.{md,json}`（`git_head=d965d547`）。
  2. **GL-05 QEMU**：`scripts/manual-qemu-verify.ps1` + `examples/qemu/{uart,asm,cap_mmio}.man` + `examples.json` → **3/3 PASS**（`uart` `--boot-image`→`BLM`；`asm` `--freestanding`→`BLASM`；`cap_mmio` `--freestanding`→`BLBV` 且 QEMU 存活）；QEMU 9.2.94；`lanc` mtime 13:12:11；证据 `gl-05-qemu-verify-2026-12-22.{md,json}`（`git_head=d965d547`）。**仅 QEMU x86_64 目标机**。
  3. **教程/HTML（IR-13）**：教程 §9.2/§9.4/§11/§12 + `14`/README 更新（§11.2 预期改 `BLM`；§11.3 换为已实测 Cap 生命周期；§9.4 清旧“撤销/派生 ⬜”）；**桌面 HTML 重建 17:26:28 / 303,194 B / SHA256 `fa3dd66f…`**（与 IR-13 从 md 128,466 B@17:25:23 重建一致，旧 292,608 B@13:16 已替换）→ **IR-13 修复**；复测：教程完整块 **19/19**、宿主示例 **26/26**（JSON 刷新，`git_head=d965d547`）。
  4. **BI（R-04）**：18 §7 6 个 `user_*`（`33489e7d`）+ Lead §1 → `contract-bi` **0 fail / 0 warn / 3 info（PASS）**；BI warn 清零。
  5. **CI（R-06）**：主线 B4-R3 已接入第一批（`66f84b78`；`check.ps1` blocking Step + `ci.yml` Windows step；全量门含新步骤通过）。
- **未完成 / 仍待**：干净 Windows VM、Linux 宿主（CI 第二批）、真机/UEFI、中断/定时器/`#[naked]` 示例、`lanc new`→QEMU 全流程、顶层片段逐例、QEMU 示例进 CI（需 QEMU 窗口，Lead 决定）、GL-08（D1/D4）、R-10 F1–F6 路由、18 §7 Lead 评审；**GL-05/06/07 未关闭**、≥5k 未达、Gate-L 未过。
- **请求**：Lead 评审 18 §7 与教程 §11/§14 更新；QEMU/真机/干净 VM 窗口（R-05 剩余）；GL-08 排期（R-09）；R-10 路由。

## 五期结果（2026-12-22 18:0x；task-10；门/锁空窗口）

- **GL-06 D0.6**：新增 `undo_redo`（多级 undo/redo，5 测试）、`range_edit`（整行范围编辑，5）、`json_scan`（JSON 子集校验/根类型，5）、`dispatch`（LSP/消息分派，4）→ **12 模块 / 61 测试 / 3,464 行**（测试 1,757 / 代码+注释 ~1,484 / 空行 223）；`lanc test` **61 passed / 0 failed**（28.42s；一次通过、未改代码）；D0.6 无新增阻塞发现；F7 正面证据（自递归/`&str` 字段可变结构体等）；借用误报 0；**仍 <5k、GL-06 未完成**。证据 `gl-06-dogfood-d0-2026-12-22.{md,json}`（`git_head=6b40e066`）。
- **GL-05 QEMU 余项**：`manual-qemu-verify.ps1` 扩展 + `examples/qemu/interrupt.man`（←`tests/isr_shared.rs`）、`user_uart.man`（←`tests/fixtures/uart_driver.man`）→ **6/6**（5 示例 + `new_flow`：`BLM`/`BLASM`/`BLBV`/`BLSOD`/`BLGUTPKUTPK` + `lanc new`→`lanc build --freestanding`→QEMU `BLM`）；证据 `gl-05-qemu-verify-2026-12-22.{md,json}`（`git_head=afbceb14`）；**仅 QEMU x86_64 目标机**。
- **CI QEMU 提案**：`docs/l9.5/ci-qemu-examples-proposal-2026-12-22.md`（最小接入/成本≈45s/失败策略/`-FailOnBlocked`/artifact/Linux 第二批/风险/owner；**未改 CI/check.ps1**）。
- **F1–F7 路由**：`docs/l9.5/gl-06-d0-findings-routing-2026-12-22.md`（分类/最小复现/建议路由/请求；F1/F2 GAP、F3 设计、F4 GAP、F5 文档、F6/F7 正面证据；不改核心；待 Lead 路由）。
- **教程/HTML**：教程 §9.3 中断/§9.2 asm/§9.4 Cap/§11.2 `BLM`+`lanc new` 流程/§11.3 Cap/§11.4 驱动/§12；`14` §14.3.1（5 例+new_flow）/§14.6/§14.7/§14.8；README；**桌面 HTML 18:06:10 / 305,529 B / SHA256 `323069ea…`**（对应 md 130,135 B@18:04:58）；教程完整块 **19/19**（`gl-05-tutorial-blocks` 刷新）。
- **仍待**：干净 Windows VM / Linux 宿主 / 真机 / UEFI / `#[naked]`/PIT/PIC 异步中断示例 / 顶层片段逐例 / QEMU 示例进 CI（Lead 批准）/ GL-08（D1/D4）/ F 路由；GL-05/06/07 未关闭、≥5k 未达、Gate-L 未过。

## 六期结果（2026-12-22 18:1x；task-11；门/锁空窗口）

- **GL-06 D0.7**：新增 `search_replace`（单行查找替换，5 测试）、`command_palette`（命令面板过滤/排序，5）、`lsp_session`（LSP 会话状态机+pending 表，5）、`outline`（顶层符号大纲，5）→ **16 模块 / 81 测试 / 4,631 行**（测试 2,364 / 代码+注释 ~1,973 / 空行 294）；`lanc test` **81 passed / 0 failed**（20.42s；首次 80/81 为测试断言写反，修正后 81/81）；**F8**（开区间切片 `s[i..]` 报 `E-PARSE-EXPR`，需显式终点）；借用误报 0；**仍差约 369 行达 5k 且缺文件/LSP/双端闭环——不为凑行数继续堆模块**。证据 `gl-06-dogfood-d0-2026-12-22.{md,json}`（`git_head=c79e4db3`）。
- **GL-05 余项**：`examples/qemu/{timer_irq,nested_irq}.man`（←`tests/isr_async.rs` `TIMER_KERNEL`/`NESTED_KERNEL`）+ `examples/qemu/user_uart.man` 覆盖 **`#[naked]`** → **8/8**（7 示例 + `new_flow`；`BLM`/`BLASM`/`BLBV`/`BLSOD`/`BLSACNRD`/`BLIOD`/`BLGUTPKUTPK` + `BLM`）；证据 `gl-05-qemu-verify-2026-12-22.{md,json}`（`git_head=b526ddb1`）；**仅 QEMU x86_64 目标机**。
- **顶层片段**：`scripts/manual-fragments-check.ps1` + `gl-05-fragments-2026-12-22.{json,md}`：66 块（19 完整 `fn main`、2 entry/QEMU、7 命令、4 规划、34 片段）；**不变量 6/6 PASS**；**34 片段逐例 `--check` 未做**（缺上下文/模板；不把清点当逐例验证）。
- **QEMU CI 跟进**：Lead **原则批准**（先观察/一轮绿后 blocking；owner 主线；本线不改 CI）；`ci-qemu-examples-proposal-2026-12-22.md` §10 更新两阶段精确 diff/成本（8/8 ≈55–60s）/回滚/判据；当前 `check.ps1`/`ci.yml` **尚未接入**（待主线）。
- **F1–F7/F8 路由**：Lead 决定 **F1–F7 暂不改 22 章**；F8（D0.7 新）待路由；`gl-06-d0-findings-routing-2026-12-22.md` 更新（F1–F8+决定记录）。
- **教程/HTML/IR-13**：教程 §9.2 `#[naked]`、§9.3 PIT/PIC+嵌套、§11.2 8/8、§11.4 驱动；`14` §14.3.1（7 例+new_flow）/§14.6/§14.7；README；**桌面 HTML 18:16:54 / 306,698 B / SHA256 `10f743b9…`**（md 130,992 B@18:15:05）；**IR-13 增量标注**：四期 303,194 已关；五期 305,529 与六期 306,698 待 independent/候选 C 复评（不自行关闭）；教程块 19/19 复测。
- **仍待**：干净 Windows VM / Linux 宿主 / 真机/UEFI / 34 顶层片段逐例 / QEMU CI 落地（Stage 1 观察→Stage 2 blocking；主线）/ GL-08（D1/D4）/ F8 及 F1/F2/F4 登记决定 / IR-13 增量复评 / R-03 / R-09；GL-05/06/07 未关闭、≥5k 未达、Gate-L 未过。

## 七期结果（2026-12-22 18:5x；task-13；门/锁空窗口；18:50 恢复后）

- **GL-05 顶层片段逐例（模板口径）**：`scripts/manual-fragments-verify.ps1` + `docs/manual/fragments-templates.json` → `gl-05-fragments-check-2026-12-22.json`：33 片段中 **22 自包含 + 1 上下文模板（#64）+ 1 反例（#12）+ 9 非代码；0 失败**；模板只补 `#[panic_handler]`/`main`/上下文，不改正文；清点 66 块（19 完整 `fn main`、2 entry、7 命令、5 规划、33 片段），不变量 6/6 PASS。
- **片段发现（已修教程；不改核心）**：**F9** §6.5 `Result::Err(1)` → 未后缀 i32 致 `E-TYPE-MISMATCH`，改 `1i64`；**F10** §10.1 称 inline `mod` 可用但实现/07 章为整体未实现（`E-PARSE-ITEM`），标 ⬜/改说明（与 07 §3.2 一致）；#57 转 planned。
- **GL-06 D0.8**：新增 `multi_cursor`（多光标，5 测试）、`path_util`（纯字符串路径，5）→ **18 模块 / 91 测试 / 5,355 行**（测试 2,667 / 代码+注释 ~2,359 / 空行 329）；`lanc test` **91 passed / 0 failed**（21.38s；首次 89/91 为测试期望写错→修正）；**行数数值已过 5k，但 GL-06 未完成**（缺文件/LSP/双端/报告；D1/D4 等 GL-08；**不再为行数加模块**）；D0.8 无新语言边界；借用误报 0。证据 `gl-06-dogfood-d0-2026-12-22.{md,json}`（`git_head=3879f705`）。
- **QEMU CI Stage 1 跟进**：Lead 原则批准；**18:58 复核 `check.ps1`/`ci.yml` 仍无 `manual-qemu`（主线未接入）**；提案 §10 已写明 Stage 1（`continue-on-error` 观察一轮+artifact）→ Stage 2（blocking/`check.ps1`）、成本 8/8 ≈55–60s、判据/回滚；本线不改 CI；等主线（B4-R6）。
- **F8/GAP-33/IR-13**：**IR-17（Lead，19:0x）**：F1/F2/F4/F8 登记 **GAP-33**（22 L74；非 Gate-L 阻塞；D1/GL-04f 设计输入；不改行为），F3→GL-04f、F5→已文档化、F6/F7 正面；F8 含在 GAP-33；本线已更新路由/请求引用，**未改 22/核心**。IR-13：四期 303,194 已关；六期 306,698/`10f743b9…`：independent P3（`594a34cd`）已核 MATCH（五期随六期覆盖；IR-13 CLOSED_BY_REVIEW，不重开），**Lead 19:0x 口径仍列 306,698 增量待复评（以最新 independent/Lead 为准）**；七期新 HTML **307,605/`c32f8156…` @18:59:01**（md 131,694 B@18:52:28；含 F9/F10 修正）为**最新增量待 independent/候选 C 复评**，本线不自行关闭。
- **仍待（七期当时；后由八期落定部分）**：QEMU CI Stage 1（主线）；干净 Windows VM/Linux/真机；~~F8 路由与 F9/F10 登记~~ → **八期：F1/F2/F4/F8/F10→GAP-33；F9 教程已修**；IR-13 增量复评；GL-08（D1/D4）；R-03/R-09；GL-05/06/07 未关闭、Gate-L 未过、1.0 未完成。

## 八期结果（2026-12-22 19:0x；task-16；锁空闲/无 gate）

- **GL-06 收口报告**：**`docs/l7/dogfood-report.md` 已落盘**（阶段收口；明确 **GL-06 未完成**）：D0–D0.8 范围/18 模块/91 测试/5,355 行/91-0/21.38s/借用误报 0/F1–F10 路由/已知限制/Gate-L 判定对照（仅“借用误报量化”“缺口回流”“阶段收口报告落盘”满足；行数数值 5,355 但整项未达；文件/LSP/双端/性能/DAP/fmt/pkg 缺）；D1/D4 等 GL-08；**行数过 5k ≠ GL-06 完成**；不再加模块。`dogfood-plan`（D5/判定/勾选项）、`dogfood/README`、`editor-core/README` 同步。
- **F10 → GAP-33**：Lead `4ae932a4` 将 **F10 `mod` 整体未实现**（07 §3.2/OQ-25；`E-PARSE-ITEM`；→GL-04f）纳入 GAP-33（22 L74：F1/F2/F4/F8/F10；非 Gate-L 阻塞；不改行为）；F9 教程已修（GAP-33 注）；F3→GL-04f、F5→文档化、F6/F7 正面；本线更新 `gl-06-d0-findings-routing`/requests/plan/`gl-05-fragments`/`gl-06` 引用；**未改 22/核心**；教程 §10.1 与 07 §3.2/OQ-25 一致（`mod` 整体未实现）。
- **GL-05 最终一致**：QEMU **8/8**（7 示例 + `new_flow`；保留六期 18:1x 结果，八期未重跑）；33 片段 **22 自包含+1 上下文+1 反例+9 非代码（0 未验/失败）**；教程 19/19；宿主 26/26；**HTML 307,605/`c32f8156…` @18:59:01**（md 131,694 B@18:52:28；八期未改教程、未重建）；文档扫描无残留旧数（34 片段/6/6/“未逐例”等已清）；**IR-13 增量**：四期 303,194 已关；六期 306,698（P3 已核 MATCH；Lead 仍列待复评）；七期 307,605 为最新增量，**待 P4/候选 C 复评**（independent P4 尚未出；不自行关闭）。
- **QEMU CI Stage 1**：**19:03 复核 `check.ps1`/`ci.yml` 仍无 `manual-qemu`**；HANDOFF 主线下一轮列“QEMU CI Stage1（观察）”；本线不改 CI；提案 §10 待主线落地（Stage1 `continue-on-error` + artifact → 一轮绿后 blocking）。
- **八期未做/未跑**：cargo/check/`lanc` 重建/QEMU 重跑（8/8 保留自六期）/VM/Linux/真机；不修改教程/HTML；不宣告候选 C/Gate-L/1.0；GL-05/06/07 未关闭。
- **仍待**：QEMU CI Stage 1（主线）；GL-08 → D1/D4 → GL-06 最终版；F9 是否单列（现 GAP-33 注）；IR-13 增量 P4/候选 C 复评；R-03/R-09；干净 VM/Linux/真机。

## 九期结果（2026-12-23 17:35 后恢复；清单冻结、HOLD 解除；docs 索引同步）

> 授权：用户 17:35“暂时就先这样。开始动工”；Lead 指示 docs 线恢复：更新 docs 手册/交付索引（D112/D113 设计稿未实现）、同步 QEMU CI 与 R-05/F-04 clean VM 口径。**本轮只改文档/索引，未跑 cargo/check/QEMU/VM/构建**；未改教程/HTML（八期结果保留）；未改核心/CI/状态/共享。

- **状态**：清单冻结（D112/D113 已定案）；HOLD 解除；恢复顺序：repair FI-FIND-01/02→verify 复测→C+3；主线 B5-R25+；H3 今晚 22:00；verify 29 FI 剩余（Windows/E01–E02 等；C03 已执行·限定 PASS）；independent P10 定稿→P11；docs 手册索引；F-03/F-02。**不写 29/29、F-04 全过、C+2 release-ready、Gate-L/1.0/发布通过。**
- **QEMU CI（R-06 收敛）**：Stage 2 blocking 已接（主线 B5-R1；`ci.yml` L210-227 + `check.ps1` L67-68；Stage 1 观察 run `51066915785`/`3b28db3e` → Stage 2 CI run `51082097182`/`8e24c6b7` success；门 22:07–22:25 1749/0/6/146 + QEMU 8/8；B5-R24 门 1771/0/6/146/1163.8s + QEMU 8/8；回滚=删两步+Step；本线未改 CI）。文档侧已把“Stage 1 待主线/19:03 未接”标为历史并回填：`ci-qemu-examples-proposal` §11、`gl-05-qemu-verify` §2/§8、`docs/manual/README` §6、`14`、`qemu-ci-stage1` §3。
- **R-05/F-04 clean VM 口径（收敛）**：**F-04 = CLOSED_WITH_LIMITATIONS（用户签核 + independent P9 `8c4550f3`；非全过）**：C+2 clean Win11/持久重启/升级回滚、clean Linux VM 59/0/2、Fedora 43 28/0、Rocky 10.3 33/0/1；限制：物理/真机、arm64 clean VM、Inno 内部、硬断电/磁盘满（Linux 子集已做含 2 gaps；Windows/物理/后期未做）、同 clean Win11 VM/无 checkpoint、RHEL/Rocky 9 不支持、C 历史无 SBOM/审计 self-consistency；**真机/物理 UEFI/arm64/物理 air-gap 仍 ENV_BLOCKED**。**29 FI = 22/7/0/0（verify `c0979857` 归并；非 29/29）（E01 EXECUTED/E02 PARTIAL；C03 已执行；非 29/29；P10 定稿时 16/11/2/0）**；**C+2 含 install.sh 缺陷（FI-FIND-01 P0/FI-FIND-02 P1；P10 定稿）→ 不可 release-ready；C+3/E4 已构建+verify（clean VM 19/19；P11 待 independent；未冻结/未发布）**。**QEMU ≠ 干净 VM**；F-04 clean VM 为安装/FI 证据，**GL-05 教程/示例在干净 VM 的实跑仍未做**（R-05 剩余）；`docs/manual/README` §6、`14`、`gl-05-qemu-verify` §4/§8 已同步。
- **P10 定稿（independent `59b643d5`；17:56 更新；docs 口径）**：33 发现；CLOSED_BY_REVIEW 15（含 IR-30）；F-04 CLOSED_WITH_LIMITATIONS；FI-FIND-01 P0/IR-31 OPEN、FI-FIND-02 P1/IR-32 OPEN；IR-33 收窄（verify 17:56 readiness c2 **4/22/0/4/1/2 已反映 2 gaps**；残余 F-04 记录）；**29 FI = 16/11/2/0（P10 定稿时；现 22/7/0/0（verify `c0979857` 归并；非 29/29），见十期；非 29/29）**；F-03 OPEN；C+2 不可 release-ready；C+3/E4 已构建+verify（clean VM 19/19；P11 待 independent；未冻结/未发布）；P11 待命；不写 29/29/F-04 全过/C+2 release-ready。
- **IR-13**：independent P8 终审/P10 定稿 **CLOSED_BY_REVIEW**（HTML 307,605/`c32f8156…` 未变）；本线不自行关闭；`docs/manual/README`/`14`、`gl-05-qemu-verify` §5/§8 已更新。
- **D112/D113 文档索引（新增手册 16 章；设计稿未实现）**：`docs/manual/16-Pure默认应用与桌面外壳（D112-D113，设计稿未实现）.md`（D112：Firefox 隔离 Linux VM/PCK 非原生/自研浏览器后置不进 1.0；图片查看/编辑；视频；目录/构建白名单=文件与执行保护、非网络安全组；D113：垃圾桶/任务栏/菜单/Alt+Tab 图标-only/紫色彼岸花/Lottie 开机动画 8s/30s/≤60%/每窗口一图标；BOMB-APP6..8/UI6/7 新 Must；未实现）；`docs/manual/README`（章表/§5/§6）、`14`（不属可运行示例）、`15`（边界）同步；不写已实现/通过/发布。
- **l7 索引同步**：`docs/l7/dogfood-plan.md`（修正“现状未开始/无代码/无报告”旧句→D0–D0.8/报告已落盘/GL-06 未完成；+D112/D113 设计稿不属 GL-06、QEMU CI、F-04）、`docs/l7/dogfood-report.md`（2026-12-23 同步注：GL-06 未完成/阶段收口不变；D112/D113 不属 GL-06；未重跑）、`dogfood/README.md`（修“当前无代码”旧句+同步注）、`gl-06-dogfood-d0-2026-12-22.md`（§6/§8 同步）；GL-06 仍按 D1–D4 等 GL-08；GL-07 不变（BI 0/0、契约 0 fail）。
- **仍待/未做**：R-03（termcheck help）、R-09（GL-08→D1/D4→GL-06 最终版）、真机/arm64/物理/UEFI/air-gap、GL-05 干净 VM 教程实跑、1.0 手册 01–13 章与完整清单、D112/D113 实现/验收（非 docs 线）；本轮未跑 cargo/check/QEMU/VM/构建/真机。

## 十期结果（2026-12-23 19:5x；C+3/E4 候选交付面与安装校验；未发布）

> 触发：D114–D117（`19` §4.37–§4.40；`docs/l9.5/candidate-c3-decision-2026-12-23.md`）；repair 本地重打（D116）→ verify `27d0d355` → **P11 已出（`b831db43`）；P12 已出（`7cb9debe`）；D118（IR-36 还原）；D119（`61876013`；C+3 冻结候选 + Windows FI）**；Lead 指示 docs 线小批更新交付/安装索引（新建手册 17 章 + README + 本页 + plan）。**只改文档；未跑 cargo/check/QEMU/VM；未改教程/HTML/证据 JSON/归档/候选/核心/CI/共享；不写通过/发布/C+3 release-ready/IR-31/IR-32 已闭合；P0 不 waiver；L2。**

- **C+3 = E4 `9b504a93`**（全 `9b504a935b7b12dfb8260fbba82ce7a59e1523e8d29595639352f2fa1a4263c2`）：C+2 E2 `be292d70` + repair-485 `28cecbb6` + E4 仅 `crates/lanc/tests/checks.rs` test-only install 夹具（93 行；来自 B5-R25 `b7ed0596`）；**E3 `f989ef49` 作废**；无 B5 产品/其他 crates/CI；**E4 head 固定、不新增 E5**（D117）；E4 CI run **`51314533415` success**（独立证据）。**D116 本地重打**：非 GHA、`run_id=local`、`run_url=""`、未上传 dev-latest、未发 Release；Linux 为 Windows 上 musl 交叉 + C+2 捆绑 LLVM 23.1.7；E4 分支 manifest/gate 仍 E3 期 → 身份/计数以 E4 CI/归档 README/logs/ARCHIVE-SHA256/local provenance/main D115–D117/verify E4 gate/P11 IR-34 覆盖；tar manifest.commit=E4；不冒充 GHA/B5 1771。
- **交付 10 项**（归档 `Man大文件\candidate-c3-9b504a93`）：6 包（Windows full/portable/Inno + Linux tar/deb/rpm）+ **`install.sh`（第 10 项；`38645def…`，33,373 B；= repair-485 交付 = verify 19/19 快照）** + `SHA256SUMS`（6 行）/`SHA256SUMS-linux`（4 行）+ `release-provenance.json`（local-build；`assets=9`；`items_total=10`；`is_signed/is_release=false`）；**tar `dc6e629c…`（174,092,736 B）保持原结构、不含 installer**；**获取 = tar + install.sh 一起取**；clean VM 用交付 tar+installer（非 worktree/GHA 9 项中间态/E3）；详见 **`docs/manual/17-C+3候选获取与安装校验（未发布）.md`**、归档 `ARCHIVE-README.md`/`LOCAL-BUILD.md`。
- **verify `27d0d355`**：10 项一致集 **PASS 14/0**；Strict `-ExpectCommit 9b504a93` **OK/0**；audit-packages **OK/0**；WSL rpm **23/0/0**；clean-SDK **PASS**；**clean VM 19/19 PASS**（E4 tar `dc6e629c…` + 交付 `install.sh` `38645def…`；离线；tar 内 installer=0；D4 user-keep 闭环）；readiness c3 **4/24/0/4/1/0**（DEFECT **0**；**C+2 保留 DEFECT 2**）；29 FI **22/7/0/0（verify `c0979857` 归并；非 29/29）**（E01 EXECUTED/E02 PARTIAL；C03 已执行·限定 PASS；E02-H3 22:00；Windows FI 待）；**非 29/29**。
- **C+2 保留 / IR-36（已还原）**：E2 `be292d70`（旧 installer `bd6cdfae…`，20,840 B；原 9 项不含 install.sh；tar `b5d58f0d…`）为缺陷/证据候选（已还原）；**C+2 不可 release-ready/发布阻断**；C+2 readiness DEFECT 2 保留。**IR-36 [P1]（P11 发现）**：C+2 归档/audit + F-02 fixtures a01/a02 `SHA256SUMS` 被 repair-487 干跑（`c3sim2`）**NTFS 硬链接**污染为 592B/6 行（18:23:25）→ **D118 已还原 514B/5 行 `88ff6f05…`、解链、清 temp、存证**；**C+2 ARCHIVE 9/9 bad=0**；C+2 其余/C+1/C 未变；**C+3 不受影响**；**不写“C+2 归档全程未动”**（准确：IR-36 曾污染、已还原解链、verify 复核 `bfae16b8` + P12 → `CLOSED_BY_REVIEW`）；C+2 仅作回滚/损坏基线。
- **P11 定稿（`b831db43`）**：独立确认 E4/CI/10 项/clean VM 19/19 与 P11 抽核一致；**FI-FIND-01 P0/IR-31、FI-FIND-02 P1/IR-32 → `CLOSED_BY_REVIEW`**（残余限制逐项；非全过/非 waiver）；**IR-33/IR-34 关闭**；**IR-36/IR-37 → `CLOSED_BY_REVIEW`（P12）；IR-35 [P2] OPEN**（本地重打边界：C+3 未在 Rocky/RHEL/Fedora 复测；非 GHA/同机构建；Linux musl 交叉+C+2 LLVM；clean VM 仅 Ubuntu 24.04.5；Windows clean Win11 FI 已跑（限定；本轮非全新快照/在线未抓包）；B02/B03/B04/D01/E03 注入未做等）；IR-28/24/29 OPEN；F-03/F-02 仍 OPEN。
- **状态**：**C+3 仅内部冻结候选（D119/D120；用户接受）；D121–D126 发布/上传冻结（不向 GitHub Release/dev-latest/pre-release/Assets 上传任何包；内部测试包仅本地；其他 GitHub 正常；停 release.yml 上传/停 dev-latest 自动上传；dev-latest=R27 历史不新增；正式发布待全清单+全测试+用户同意；不对外宣告可用）；非 release-ready、未发布；发布由用户、当前不建议发布**；**P12（`7cb9debe`）：IR-36/IR-37 → `CLOSED_BY_REVIEW`；P13（`f8811bdb`）：IR-38 [P2] OPEN（D03 诊断缺口）；IR-35 OPEN**；计数 **39 发现 / CLOSED_BY_REVIEW 21 + CLOSED_WITH_LIMITATIONS 1 + FIXED 4 + PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；P2 6：IR-24/28/29/35/38/39）**；**verify `c0979857`：Windows FI 复核 + 29 FI 22/7/0/0（非 29/29）；readiness c3 4/24/0/4/1/0 不变（C+2 DEFECT 2 + IR-36 注）**；**Windows clean Win11 FI 已跑并审阅（限定；见下）**；F-04 带限制关闭不变；F-03/F-02 OPEN；H3 22:00；P0 不 waiver；L2。**不写 C+3 release-ready/已发布/通过/全过。**
- **P12/D119/Windows clean Win11 FI（2026-12-23 20:2x–20:3x；P13/D120–D127 见下条）**：**P12 `7cb9debe`**（`independent-review-p12-ir36-ir37-ir35-2026-12-23.md`）：IR-36/IR-37 → `CLOSED_BY_REVIEW`；IR-35 保持 OPEN；P11 FI 闭合不变；计数如上；建议冻结候选。**D119 `61876013`**（`candidate-c3-freeze-2026-12-23.md`）：C+3 冻结为候选（E4 `9b504a93`；归档 `candidate-c3-9b504a93`；10 项；D116 本地重打/`run_id=local`/非 GHA/未上 dev-latest/无签名）；**非 release-ready、未发布、当前不建议发布**；C+2 保留；B5 不入；dev-latest=R27（B5）≠C+3。**Windows clean Win11 FI**（`winfi-c3-windows-2026-12-23.md`）：C+3 full/portable/Inno；C+2↔C+3 同版本升级/回滚；B05/D03/B08/B09/D04 限定 PASS；B01/B02/B03/E03 PARTIAL；D01/B04 未跑；同一 VM/在线未抓包；**IR-35 仍 OPEN**（C+3 Rocky/RHEL/Fedora 未复测等）；verify `c0979857` 已复核 Windows FI 并归并 29FI 22/7/0/0（readiness c3 4/24/0/4/1/0 不变；C+2 DEFECT 2 + IR-36 注）。
- **P13/verify 归并（2026-12-23 20:2x–20:4x；最终）**：**P13 `f8811bdb`**（`independent-review-p13-c3-freeze-winfi-2026-12-23.md`）：C+3 冻结（D119）核实成立；Windows clean Win11 FI 审阅通过（限定）；**IR-38 [P2] OPEN**（D03：损坏已装 manifest→`lanc --version`/doctor 0/0 未告警；Inno 卸载安全；Linux fail-closed；诊断/完整性检出缺口、非 P0/P1、不阻断）；**IR-35 OPEN**；计数 **39 发现 / CLOSED_BY_REVIEW 21 + CLOSED_WITH_LIMITATIONS 1 + FIXED 4 + PARTIAL 4 / OPEN 7（P0 3：IR-01/02/03；P2 6：IR-24/28/29/35/38/39）**；P11 FI 闭合不变。**verify `c0979857`**：Windows FI 复核 + **29 FI 22/7/0/0（22 EXECUTED_VERIFY / 7 PARTIAL / 0 / 0；非 29/29）**；readiness c3 **4/24/0/4/1/0 不变**（C+2 DEFECT 2 + IR-36 注）。**D120 `0a1f5733`**：用户接受 C+3 冻结；冻结携带 IR-35/IR-38/F-03/F-02/F-04/H3/29FI/P0；C+2 保留只读。**D121–D126（`26503c21`/`44ae1aca`/`2c48e3f0`/`245baab2`/`c11aa3a3`；19 §4.44–§4.48；`release.yml` 停用 `56b9f52b`）**：**不向 GitHub Release 发布/上传任何包**（不建/不更新 dev-latest、pre-release、正式 Release、Release Assets）；**内部测试包仅本地/内部**；**其他 GitHub（源码/提交/CI/Actions artifacts/日志）正常**；`release.yml` Release 上传已停（仅 workflow_dispatch 构建/自检）；dev-latest=R27 历史不新增、未删/未私有化；C+3 仅内部冻结候选；不因发布冻结停止收口；**正式发布 = 1.0 全部设计清单+全部门+全部测试/验收+用户明确同意**。**D126 `eb6a3cc5`：`release.yml` 自动发布已停并核对（`56b9f52b`；移除 `on.push`、仅 `workflow_dispatch` 构建/自检、3 处上传 `if:false`、`contents: read`；用户将删除已上传 Releases（**P14 20:4x 核对 `dev-latest` 仍存在（R27 9 资产；非 C+3）→ IR-39 [P2] OPEN；D128：待用户删除 Release+tag 并复核；未删前按历史存在、不新增、不宣传；不得写“已删”**）；CI/源码正常）。D127/verify `1b3074a7`：IR-38 跨平台复现（Linux/C+3 clean VM 损坏已装 manifest→version/doctor 0/0 不告警；Linux plain/`--force`/升级/重装 fail-closed rc1；Windows Inno 卸载安全；IR-38 仍 OPEN P2、非 P0/P1、不阻断；建议 P14 诊断/恢复 UX+文档+测试）。**P14（`df364ff5`）：29FI 22/7/0/0 归并；IR-38 跨平台确认（仍 OPEN）；发布冻结 D121–D126 核实；IR-39 [P2] OPEN（`dev-latest` R27 prerelease 仍公开、非 C+3；D128：待用户删除 Release+tag 并复核；未删前按历史存在、不新增、不宣传；不得写“已删”）；39 发现 / OPEN 7（P0 3；P2 6：IR-24/28/29/35/38/39）；IR-35 余项 OPEN；IR-38 不阻断冻结/FI。**
- **文档**：新增 `docs/manual/17-*.md`；`docs/manual/README`（v0.2.4；章表/§7）；本页十期；`gl-05-06-07-common-01-plan` §16；同步 `gl-05-qemu-verify`/`ci-qemu-examples-proposal`/`gl-06-dogfood-d0` 当前计数（22/7/0/0（verify `c0979857` 归并；非 29/29）；P10 快照 16/11/2/0 注明）与 C+3/P11/P12/P13/C+2 状态；**本轮并入 P13（`f8811bdb`）、verify `c0979857`、D120–D127（内部冻结候选/发布冻结）、IR-38 与 29FI 22/7/0/0**；**GL-06/GL-07 不变**（GL-06 未完成；BI 0/0；C+3 非语言契约）。
- **仍待**：**IR-38 跨平台已复现（P14 诊断/恢复 UX+文档+测试）**；**IR-35 余项 OPEN**；Windows FI/29FI 收尾（H3 22:00/E02）；F-02 余项/F-03；P0 IR-01/02/03；**D121–D126 发布/上传冻结（不向 GitHub Release/dev-latest/pre-release/Assets 上传；内部测试包仅本地；其他 GitHub 正常；dev-latest=R27 历史不新增；解除需全清单+全门+全测试/验收+用户明确同意）**；P14 按需；不改候选/归档；**不写“C+2 归档全程未动”**（IR-36 曾污染、已还原解链、P12 闭环）。

## 十二期结果（2026-12-24 12:1x–12:4x；D154/task-33；B6-R16–R19 手册/HTML + GL-06/GL-07 + 状态 v22/v23；未发布）

> 触发：用户 12:1x“开始干活”→D154 解除暂停、全线恢复；主线 R19 完成（`94fd5592`）、R20 已提交（`ff6bc1b3`；门 976.5s/1794；CI 待回填）；B04 v4 A/B 确证 P1（D156）。**只改 docs 范围**；未改核心/测试/CI/状态/HANDOFF/19/AGENTS/主线 WIP；未跑 cargo/check.cmd/QEMU/VM；用现有 `lanc`（11:53:00）验证；不发布。

- **GL-05（R16–R19；R20 不写入）**：教程 §7.2 扩展 R16 移动/字段移动重挂、R17 多级移动链只当前值、R18 字段到字段 Vec、R19 字段到字段数组/聚合（旧值可写；新值在 q/目标仍用时拒；目标最后使用后可用；逐项边界）；15 章 §15.3 同步；**示例 19 正例 + 15 负例 = 34/34**（`19-gap03-move-rehome.man` + 4 负例；`gl-05-manual-verify-2026-12-24-r16-r19.json`）；教程 **19/19**；片段 66/19/33 + 逐例 33/33；QEMU 8/8（R20 门 12:13:39；目标机）；**HTML 314,704 B / `90db3fa1899d591d01983a4e5a3f3bf102fded6a120d9ae83e2989a90d8bbcde` @12:19:05（md 137,136 B@12:16:12）**；新一期增量待复评；**GL-05 未关闭**。
- **GL-06**：只读核对 + 复跑 verify → **18/91/5,355 PASS**（`gl-06-dogfood-d0-2026-12-24-r16-r19.json`）；**未新增模块/测试（不堆行；D0.8 已停；GL-08 未落）**；**GL-06 未完成**（D1/D4/10k/双端/DAP/最终报告；R-09）。
- **GL-07**：`contract-all` **0 fail / 2 warn / 5 info**（R-03 termcheck；binary_stale=lanc 11:53:00 < crate 源 11:54:48，瞬态）；`contract-bi` **0 fail / 1 warn / 3 info**（R-11 hashmap_entries）；证据 `gl-07-*-2026-12-24-r16-r19.*`；不改 18/03/核心。
- **IR-42 [P0]（原 R-12；已升级）**：同函数先 Vec 元素借用再做 R18 → **FP** 写旧 a3 误报 + **FN/unsound** 写新 b3 被接受（exit0）；**非 R20 回归（P21 定论；R5+R1 既有；R18 依赖；R18/R19/R20 受影响；P20 原判撤回）**；**R20 CI success 仍 HOLD/不 backfill/不 clean 收口（含既有 IR-42 缺陷；R20 非引入者）**；**R21 `4c6c80c2` 修复已验证（verify 11/11 + P21 24/24；CI 待回填）**；**不得写 R18 同函数保证**；示例 19 按轮分函数（34/34 保留）；不写修复完成/不自行关闭。
- **状态 v26（以 19/AGENTS 为准）**：**29FI 28/1/0/0**（B04、E03 PARTIAL；非 29/29）；**42 发现/CLOSED 27/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38）**；**B04=PARTIAL+候选；IR-41 CLOSED_BY_REVIEW（P1）；FI-FIND-05 关闭**（v4 A/B 真实注册表/Start Menu 路径 exit0 但残留陈旧 unins000*+prefix；fresh clean；P0 不成立；repair task-36；P19e 已复核（P1 确证））；**IR-39/40 CLOSED；dev-latest 已删/无 Release**；R19 完成/R20 已提交（CI 待回填；R22 `a62031e6`（门 910.1s/1796/0/6/146+QEMU 8/8；borrow 64；CI run `51517506048` 待回填；R23 待续））；readiness 4/24；F-03/F-02 OPEN；F-04 CWL；**C+3 内部冻结/未发布；发布冻结**；无发布；P0 不 waiver；L2。
- **D153 Man 图标（仅品牌资产）**：彼岸花种子（`assets/brand/man-icon/`；`man-icon.ico` 16–256 透明紧裁 + 各尺寸 PNG + 白底母版 + preview + `make_icon.py`；旧 D129 归档）；**C+3/安装器/exe/快捷方式/编辑器/Pure 均未重打包/改资源/接入**；不夸大“已接入”；C+3 冻结；不发布。
- **改/新**：`docs/manual/{00,14,15,README}`、`examples/examples.json` + 5 新示例、本页、`gl-05-b6-manual-sync-r16-r19-2026-12-24.md`、7 个 2026-12-24-r16-r19 证据、`gl-07-contract-review` §0.2、`gl-06-dogfood-d0`、`gl-05-qemu-verify`、`docs/l7/dogfood-report.md`、plan §18。
- **未做/待**：R-03、R-11、**IR-42（分诊/hotfix；R20 CI success 仍 HOLD/不 backfill/不 clean；R21 `4c6c80c2`（CI 待回填））**、binary_stale（重建后复跑）、R-05、R-09、HTML 增量复评、B04/IR-41 P1 修复+P20 复测、C+3 冻结/发布口径；**不写 29/29/GL-05/06/07 关闭/发布**。

## 十一期结果（2026-12-24 07:2x–08:0x；D142/task-26；B6-R9–R15 手册/HTML + GL-06/GL-07 收口；未发布）

> 触发：用户 07:2x“能并行的直接并行”（D142）；主线 B6-R15 完成、R16 在途；H3/D140–D146 已收。**只改 docs 范围**（含 `docs/manual/examples/**`）；未改核心/测试/CI/状态/HANDOFF/19/AGENTS/主线 WIP；未跑 cargo/check.cmd/QEMU/VM；用现有 `lanc`（07:19:09）跑示例/教程/契约/dogfood；不发布。

- **GL-05 手册/教程/HTML（B6-R9–R15）**：教程 §6.6 更新 Vec 排序（bool/String/f64/f32；NaN 最大、-0/+0 相等、稳定）与查找（String；浮点 IEEE 相等 vs bsearch 总序）；§7.2 新增 **GAP-03 R1–R15 边界**（R14 运行时下标多基聚合保守化；R15 聚合/字段/Vec 重赋值清旧映射/结束旧贷款/保留新贷款；R16 在途不写入）；15 章 §15.3 同步 GAP-03/GL-11c。**示例 18 正例 + 11 负例 = 29/29**（`18-vec-sort-search.man`、`negative/neg-borrow-runtime-index.man`、`negative/neg-borrow-reassign.man`；`gl-05-manual-verify-2026-12-24.json`）；教程 **19/19**（`gl-05-tutorial-blocks-2026-12-24.json`）；片段 66 块/19/33 + 逐例 33/33（`gl-05-fragments-2026-12-24.json`/`gl-05-fragments-check-2026-12-24.json`）；QEMU **8/8**（R16 门 07:34:35；目标机）。**HTML 312,043 B / SHA256 `0d46e05d603468b6d253c4a0f219e38bd570423253e48dfecdfe2cb91314e8c4` @2026-12-24 07:37:40**；md 134,926 B@07:37:12；新一期增量待 independent/Lead 复评（IR-13 原关闭覆盖旧 307,605/`c32f8156…`）。**GL-05 未关闭**（干净 VM 教程实跑缺、01–13 章骨架、D112/D113 设计稿、真机/arm64/物理）。
- **GL-06**：只读核对 + 复跑 verify → **18 模块 / 91 tests / 5,355 行 PASS**（`gl-06-dogfood-d0-2026-12-24.json`）；**未新增模块/测试（不堆行；D0.8 已停；GL-08 未落）**；**GL-06 未完成**（D1/D4/10k 性能/双端/DAP/最终报告；R-09）；报告/证据已同步。
- **GL-07**：`contract-all -CheckOnly` **0 fail / 2 warn / 5 info**（warn：`termcheck` 不在 `--help`=R-03；`binary_stale` = lanc 07:19:09 < R16 源 07:20:27，待重建自消、非漂移；areas 全 PASS）；`contract-bi -CheckOnly` **0 fail / 1 warn / 3 info**（warn：`hashmap_entries` 仅在 03 不在 18 §7 → **R-11**；2026-12-22 曾 0 fail/0 warn）；证据 `gl-07-contract-diff-2026-12-24.*`/`gl-07-bi-contract-2026-12-24.*`；不改 18/03/核心；`gl-07-contract-review-2026-12-22.md` 增 §0.1 复核。
- **当前状态同步**：H3 双复核 → **E02 EXECUTED_VERIFY；IR-24 CLOSED_BY_REVIEW；29FI 23/6/0/0（非 29/29；余 B01/B02/B03/B04/D01/E03）；readiness c3 4/24/0/4/1/0**；**40 发现 v18：CLOSED 23 / OPEN 8（P0 3：IR-01/02/03；P2 5：IR-28/29/35/38/39）；IR-40 已 CLOSED（P18c `adb4a4a3`）**；B6-R15 完成（`83e45f74`；1789）；**R16 门尝试1 通过（`688ca501`；1790；CI 待回填；R17 待续）**；**C+3 仅内部冻结/未发布；发布冻结（`release.yml` 已停 `56b9f52b`）；IR-39 dev-latest R27 仍存在（未删；非 C+3）**；F-03/F-02 OPEN；F-04 带限制关闭；无发布；P0 不 waiver；L2。
- **改/新（本轮）**：`00-零基础教程.md`、`14-可运行示例集.md`、`15-不变量清单.md`、`README.md`（v0.2.5；§8）、`examples/examples.json` + 3 个新示例、`gl-05-b6-manual-sync-2026-12-24.md`（新）、7 个新证据（`gl-05-manual-verify/tutorial-blocks/fragments/fragments-check/gl-06-dogfood/gl-07-contract-diff/gl-07-bi-contract` 2026-12-24）、`gl-05-qemu-verify`、`gl-06-dogfood-d0`、`gl-07-contract-review`、`docs/l7/dogfood-report.md`、本页、plan §17。
- **未改**：`crates/**`、`scripts/**`、`.github/**`、`status/**`、`AGENTS.md`、`HANDOFF.md`、`规划清单/**`、`设计文档/**`、`docs/l6/**`、mainline/gap/independent/verify 其他线、候选归档。
- **未做/待**：R-03（termcheck）、**R-11（hashmap_entries）**、binary_stale（待重建）、R-05（干净 VM 教程实跑）、R-09（GL-08→D1/D4→GL-06 最终版）、HTML 新一期增量复评、IR-39（用户删/留）、C+3 冻结/发布口径；**不写 29/29/F-04 全过/C+3 release-ready/已发布/通过**。

## R-01（P0）：18 章属性/CLI 表修复（或授权我改）

- **现象**（证据：`gl-07-contract-diff-2026-12-22.md`，`-CheckOnly` exit 1）：
  - 属性：`KNOWN_ATTRS`=27，18 §5 写 25/26；表 30 行 vs 标题 31 条；`#[test]`（AT-30）标“⛔ v1 不做”，但 `test` 在 `KNOWN_ATTRS` 且 `lanc test` 实测可用（`docs/manual/examples/16-tests.man` → 2 passed）。
  - CLI：`main.rs` 派发 15 个子命令（含 `test`），18 §8.1 只列 14 个；`lanc test --help` + 主 help 中 11 个长选项未进 18（`--exact --fail-fast --file --filter --format --jobs --list --out --retry --shuffle --timeout`）。
- **候选改法**：`gl-07-contract-review-2026-12-22.md` §1.2/§2.2（已写逐条改法/候选表；A1–A5、C1–C4）。
- **请求**：Lead 直接修 `设计文档/18-附录…md`，**或**授权我改 18 的 §5/§8（只改这两节，提交后由 Lead 评审/回退）；我不单方面改。
- **验证**：修完 `contract-all -CheckOnly` → 0 fail；`gl-07-contract-diff-*` 重新生成应显示 0 fail（warn/info 可保留）。
- **注意**：不要为了消 fail 改 `KNOWN_ATTRS`/CLI 行为来迁就文档；以源码/真实 `--help` 为准改文档（`#[test]` 是已实现功能）。

## R-02（P1）：诊断码 28 个 extras 分诊

- **证据**：`gen-diag-list.ps1 -CheckOnly` → `OK: all 102 codes present in 18` + `EXTRA codes in 18 not in codes::ALL (28)`；清单见 review §3（10 前缀/11 工具级/7 运行期·规划·占位）。
- **请求**：Lead/主线确认分类；建议在 18 §4.2/§4.4 明确“工具级/运行期/不存在/占位”，并决定是否给 `gen-diag-list.ps1` 加白名单（既有脚本属共享，本轮未改）。
- **不要**：为消 extras 塞进 `codes::ALL`（会改诊断码契约，需主线/Lead 决策）。

## R-03（P2）：`termcheck` 与 `--help`

- **现象**：`termcheck` 在 `main.rs` 出厂但 `--help` 不含（18 §8.1 已标“未写 usage”）；`contract-cli.ps1` 记 warn。
- **请求**：二选一：① 主线把 `termcheck` 补进 `cli::usage_text()`（+ `checks.rs::help_lists_every_shipped_command` 列表），② 明确“内部探针，不进 help/不进契约”，我在脚本加白名单/文档注明。

## R-04（P2）：BI-01..32 单一源

- **现状**：BI 表在 03 §5/18 §7/教程附录 C 手写；内建名分散在 `crates/l-hir/src/{resolve,hir}.rs`/`check.rs`/`parser.rs`/`crates/l-frontend/src/ast.rs`/`crates/l-types` 等；无单一“BI 列表”。
- **三期结果（2026-12-22）**：新增只读 `scripts/contract-bi.ps1`（03 §5 ↔ 18 §7/§1 ↔ 源码内建表）；证据 `docs/l9.5/gl-07-bi-contract-2026-12-22.md/.json`。
  - **FAIL（1）**：18 §1 写“内建名索引（**25**）”，而 18 §7 为“**32 条：BI-01..BI-32**”，03/18 §7 与源码一致；**请 Lead 把 18 §1 的 25 改 32**（18 属 Lead；本轮未改）；修后 `contract-bi -CheckOnly` → 0 fail。
  - **WARN（1）**：03 的 6 个 `user_*`（`user_ptr_from`/`user_ptr_addr`/`user_slice_from`/`user_slice_addr`/`user_read_bytes_checked`/`user_write_bytes_checked`）未列 18 §7（18 是压缩索引）；可补到 18 §7 或注明“以 03 为准”。
  - **INFO（3）**：03 BI-30 行只有 4 列（缺状态列）；源码覆盖 75/84（9 个规划/未实现：`Arc/Cell/CStr/c-str/fmt::write/log/MaybeUninit/Rc/RefCell`，与 03 状态一致）；源码有 121 个内建函数名、BI 是 32 条概念索引（`vec_*`/`string_*`/`str_*`/`atomic_*`/`volatile_*`/`mmio_*` 等不在 BI 表，非 drift）。
- **四期结果（2026-12-22，14:00 停点前）**：Lead 已修 18 §1（25→32，提交 `fd97a71b`）；本线补 18 §7 的 6 个 `user_*` 函数名（仅 §7 两行：计数注 + 复合/特殊类型行；BI 行数仍 32）→ 重跑 `contract-bi`：**0 fail / 0 warn / 3 info → PASS**（`gl-07-bi-contract-2026-12-22.{md,json}` 已更新）。BI 单一源仍按“只读对照 + 人工维护 03/18”；生成化/并入 `contract-ci -StrictBi` 留 Lead/晚间决定。
- **请求**：① Lead 评审 18 §7 两行；② 是否把 `contract-bi -CheckOnly` 纳入 `contract-ci -StrictBi`/CI（当前已 0 fail/0 warn）；③ BI 单一源生成化仍待决策。

## R-05（P1）：验证环境/窗口

- **Lead 环境决定（2026-12-22，`docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`）**：本机 **QEMU 可用**（`C:\Program Files\qemu\qemu-system-*.exe`；`scripts/boot-m3.ps1` 已查该路径）→ 可继续做 QEMU 目标机/UEFI 冒烟；**无 WSL/Docker/Linux VM**（Linux 宿主全量走 GitHub Actions Linux full + 主线测试可移植性 spike）；**无外接板/真机**；干净 Windows VM/Fedora/arm64/回滚/离线等 = **ENV_BLOCKED**（不写通过）；远端服务器需扫码不可自动化。
- **本线仍需要**：① **QEMU 窗口**跑 UART/asm/Cap 教程示例（`manual-qemu-*`；门后/非主线门窗口；QEMU 路径已知）；② **干净 Windows VM + Linux 宿主**各跑一次教程/示例（GL-05 验收；Linux 可随 CI Linux full 第二批；干净 Windows VM 仍 ENV_BLOCKED）；③ COMMON-01 复现/SBOM/SHA256/安装复跑（与 AI-2/发布线合并）。
- **本轮**：未跑 QEMU/clean VM/Linux；仅在门结束后用现有 `target/debug/lanc.exe` 做宿主 `--check/--run/test/audit`（不跑 cargo/check.cmd）。
- **四期结果（17:2x，门/锁空窗口）**：`scripts/manual-qemu-verify.ps1` + `examples/qemu/{uart,asm,cap_mmio}.man` + `examples.json` 实测 **3/3 PASS**（`BLM`/`BLASM`/`BLBV`；QEMU x86_64 目标机；QEMU 9.2.94；`lanc` mtime 13:12:11）；证据 `gl-05-qemu-verify-2026-12-22.{md,json}`（`git_head=d965d547`）。教程 §11.2 预期改 `BLM`、§11.3 换已实测 Cap、§14.3.1/§14.6/§14.7 更新；桌面 HTML 重建（IR-13 修复）。**仅目标机**；干净 VM/Linux/真机/中断驱动示例仍 ENV_BLOCKED（见下）。
- **五期结果（18:0x）**：QEMU 扩到 **6/6**（+`interrupt`→`BLSOD`、`user_uart`→`BLGUTPKUTPK`、`new_flow`=`lanc new`→`lanc build --freestanding`→QEMU `BLM`）；`examples/qemu/` 5 例 + `new_flow`；证据 `gl-05-qemu-verify-2026-12-22.*`；CI 接入提案 `ci-qemu-examples-proposal-2026-12-22.md`（未改 CI）。**仅目标机**；干净 VM/Linux/真机/`#[naked]`/PIT/PIC 异步中断示例仍 ENV_BLOCKED/未做。
- **六期结果（18:1x）**：QEMU 扩到 **8/8**（+`timer_irq`→`BLSACNRD`、`nested_irq`→`BLIOD`；`user_uart` 覆盖 `#[naked]`）；顶层片段清点/不变量 PASS（66 块；34 片段未逐例 `--check`）；QEMU CI 跟进（Lead 原则批准；先观察/一轮绿后 blocking；owner 主线；未改 CI；≈55–60s；提案 §10）；**18:17 暂停**：本轮提交后停。
- **七期结果（18:5x）**：顶层片段**逐例（模板口径）完成**：22 自包含 + 1 上下文模板 + 1 反例 + 9 非代码；0 失败（33 片段；F9/F10 已修教程）；QEMU 8/8 保持；QEMU CI Stage 1 仍未接入（18:58 复核）；干净 VM/Linux/真机仍 ENV_BLOCKED（WHPX/TCG 探针由 verify-release 做；WSL 待初始化）。
- **请求**：Lead/verify-release 给 QEMU 窗口与 Linux/VM 排期；主线按提案 §10 落 QEMU CI（Stage 1 观察→Stage 2 blocking；B4-R6）；保持“未跑不写通过”。
- **九期更新（2026-12-23 17:35 后）**：**QEMU CI 已接**（B5-R1；Stage 2 blocking）；**F-04 = CLOSED_WITH_LIMITATIONS（非全过）**：clean Win11/clean Linux VM/Fedora 43/Rocky 10 已跑安装/FI；**真机/arm64/物理/UEFI/air-gap 仍 ENV_BLOCKED**；**29 FI = 22/7/0/0（verify `c0979857` 归并；非 29/29）（E01 EXECUTED/E02 PARTIAL；C03 已执行；非 29/29；P10 定稿时 16/11/2/0）**；C+2 含 install.sh 缺陷 → 不可 release-ready；C+3/E4 已构建+verify（clean VM 19/19）→ **C+3 已冻结为候选（D119 `61876013`）；非 release-ready/未发布/当前不建议发布**；**P11/P12：FI-FIND-01/02、IR-36/37 → `CLOSED_BY_REVIEW`；IR-35 OPEN**；Windows clean Win11 FI 已跑（Lead；限定）；**QEMU ≠ 干净 VM**；**GL-05 教程/示例在干净 VM 的实跑仍未做**（R-05 剩余、非 F-04 可替代）；D112/D113 设计稿未实现（手册 16 章），不属本请求；不写 F-04 全过/C+2 release-ready。
- **十期更新（2026-12-23 19:5x；C+3/E4）**：C+3/E4 `9b504a93` 本地重打（D116）+ verify `27d0d355` 完成：**clean VM 19/19 PASS**（E4 tar `dc6e629c…` + **交付 `install.sh` `38645def…`**；离线；D4 user-keep 闭环）、10 项一致集 14/0、Strict/audit 0、WSL rpm 23/0/0、clean-SDK PASS、readiness c3 4/24/0/4/1/0（DEFECT 0；C+2 保留 DEFECT 2）；**29 FI 22/7/0/0（verify `c0979857` 归并；非 29/29）**（E01/E02；E02-H3 22:00；Windows FI 待）；**D126 release.yml 已停（`56b9f52b`）；D127 IR-38 跨平台复现（仍 OPEN P2；P14 诊断/恢复 UX+文档）；P13 已出（`f8811bdb`）：IR-38 [P2] OPEN（D03 诊断缺口）；IR-35 OPEN；verify `c0979857`：Windows FI 复核 + 29 FI 22/7/0/0（非 29/29）；readiness c3 4/24/0/4/1/0 不变；D119/D120：C+3 仅内部冻结候选（用户接受）；D121–D126：用户发布冻结（设计彻底完成前不发布/不上传 C+3 到 dev-latest/GitHub Releases/不对外宣告可用）；非 release-ready/未发布/当前不建议发布；dev-latest=R27（B5）历史不新增≠C+3；内部包仅本地；不向 GitHub Release 上传；Windows clean Win11 FI 已跑并审阅（限定）；P11 FI 闭合不变**；C+2 保留缺陷候选（已还原；不写“全程未动”）；**GL-05 干净 VM 教程实跑仍未做**（F-04/C+3 clean VM 为安装/FI，不可替代）；详见十期/手册 17。

## R-06（P1）：CI/`check.ps1` 接入（**用户已批准；第一批已落；QEMU Stage 2 已由 B5-R1 落地**）

- **授权/路线**：用户 2026-12-22 批准 CI 增项；Lead 路线（`env-audit-and-ci-decision-2026-12-22.md`）：**第一批** = `contract-all -CheckOnly` + `manual-verify` + `manual-tutorial-check` 进 `check.ps1`/CI（owner 主线）；第二批 = Linux full job/nightly；第三批 = 干净 runner/安装回滚/arm64。**本线只写提案 + runner，不改 `check.ps1`/`.github`**。
- **提案**：`docs/l9.5/ci-integration-proposal-2026-12-22.md`（最小第一批成本/owner/失败策略/插入点/YAML 片段/回滚/边界）；**runner**：`scripts/contract-ci.ps1`（单入口；`contract-all -CheckOnly` → `contract-bi -CheckOnly`（默认非阻塞，`-StrictBi` 阻塞）→ `manual-verify` → `manual-tutorial-check`；`-SkipRun` 仅契约；`-OutDir` 聚合 JSON）。
- **失败策略**：三项 **blocking**（失败即 job/门失败）；`contract-bi` 默认非阻塞（当前 1 fail = 18 §1 25 vs 32；Lead 修后 `-StrictBi` 转 blocking）；clang 缺失不静默通过（CI Windows job 已装 LLVM 23.1.7）。
- **放置建议**：`check.ps1` 在 `Step 'cargo test'` 之后加 1 个 Step 调 `contract-ci.ps1`；`ci.yml` Windows `test` job 在 `Conformance report` 之后加一步 + artifact 上传（JSON 证据）；**BI 不进第一批 blocking**。
- **成本（门后实测，`gl-07-ci-gate-2026-12-22.json`，`git_head=8951e5c3`）**：contracts 7.44s + BI 1.47s + manual-verify 12.61s + tutorial 4.17s ≈ **25.7s**（4 步；含 clang；不跑 cargo/QEMU/网络；冷/热与负载有波动）；远低于 `cargo test` 量级；若 CI 时长有压力，可把 `manual-verify` 放 nightly（需 Lead 决策）。
- **八期跟进（19:0x）**：**19:03 复核仍未接入**（`check.ps1`/`ci.yml` 无 `manual-qemu`）；HANDOFF 主线下一轮列“**QEMU CI Stage1（观察）**”；本线不改 CI/check.ps1；提案 §10 的 Stage 1（`ci.yml` Windows step `continue-on-error: true` + artifact；仍 `-FailOnBlocked`）与 Stage 2（blocking/`check.ps1`）可直接交主线；若主线先做 1 轮观察，请把 step 结论/artifact 回填本文件/证据；`manual-fragments-*` 仍不建议进门禁。
- **七期跟进（18:5x）**：**QEMU 示例 Stage 1 仍未接入**（18:58 复核 `check.ps1`/`ci.yml` 无 `manual-qemu`）；Lead 原则批准、owner 主线；`ci-qemu-examples-proposal` §10 已给两阶段精确 diff/判据/回滚/成本（8/8 ≈55–60s）；本线不改 CI；等主线（B4-R6）；`manual-fragments-*` 仅文档检查，不建议进门禁；`contract-bi -StrictBi` 可选（BI 0/0）。
- **四期更新**：主线 B4-R3（`66f84b78`）已按提案/等价方式落地第一批：`check.ps1` 新 blocking Step（`contract-all -CheckOnly` + `manual-verify` + `manual-tutorial-check`）+ `ci.yml` Windows step；全量门含新步骤通过（996.5s）；`contract-ci.ps1` 仍作为本线单入口/证据聚合。Linux full 与 `contract-bi -StrictBi` 可留第二批（BI 已 0 fail/0 warn）。
- **需 Lead/主线**：评审 `contract-ci.ps1`（可选）；把 `contract-bi -CheckOnly -StrictBi` 纳入 CI（可选）；Linux full 第二批按环境决定排期（verify-release + 主线）。
- **注意**：`contract-cli.ps1` 依赖 `target/debug/lanc`（`cargo test` 会构建）；Linux 宿主脚本已兼容无 `.exe`，但第二批需确认 `pwsh`/clang/LLVM；`check.ps1` ASCII-only、新 `.ps1` BOM 约定。
- **九期更新（2026-12-23）**：**QEMU 示例 Stage 2 blocking 已落地**（主线 B5-R1；`ci.yml` L210-227 + `check.ps1` L67-68；Stage 1 run `51066915785` → Stage 2 CI run `51082097182` success；B5 门 1749/0/6/146 + QEMU 8/8；B5-R24 门 1771/0/6/146 + QEMU 8/8；回滚=删两步+Step）；**本项不再待主线**；本线未改 CI；其余同前（`contract-all` 0 fail；BI 0/0 可 `-StrictBi`；`manual-fragments-*` 不进门；Linux full 同脚本待第二批；R-03 仍待）。

## R-07（P1，决策）：COMMON-01-1 许可证口径

- **已解决（Lead，2026-12-22）**：`规划清单/Man三环Gate清单.md` §0.1 已把 COMMON-01-1 从“最终 MIT”改为 **MITNC-1.0 / source-available（D92；非 OSI 开源）**，并写明“10 仓 LICENSE 已一致；发布前最终确认”；同段“全部开放源码（MITNC-1.0 / source-available）”已同步。`common-01-evidence-2026-12-22.md` §0/§1/§7 已更新。
- **事实**：10 个仓库 LICENSE 已一致（SHA256 `9D9CA130…92F2BC`），内容为 MITNC-1.0。
- **剩余**：发布前最终确认（逐仓 LICENSE/依赖许可/SBOM）；无需再决策“MIT vs MITNC”（已按 D92 定）。

## R-08（P2）：旧状态/旧标签统一（Lead 授权仅两文件；**本线已改，待 Lead 评审**）

- **本线三期已改（仅这两文件；范围/决策未改）**：
  - `设计文档/README.md`：校准日 2026-12-22；D103 指针（1.0 范围按 D103，替换旧“宏/应用/服务器…非当前/可选或非目标”句）；LICENSE 10 仓已一致（D92）；诊断码 99→**102**（E 99 + W 3，以 status/diag 为准）；`Wrapping<T>` 标“规划中，未实现”；安全子集加“历史摘要”提示；Drop/并发 GL-04c 🟡 部分；平台契约 GL-08 未过；性能 GAP-13 真实负载已落地；CLI 未知 flag exit 2/未知 target 仍接受/help F-4 已修；安装/CI 实跑记录+干净 VM/Linux 未做；参考手册 → v0.2.2+14/15+19/19+26/26；新增 **GL-07/GL-06** 行；`87 码/21 内建名`→ BI-01..32/诊断码表；D1–D81→D1–D103；手册交叉引用；版本表加 2026-12-22 行。
  - `docs/l7/contract-generation-plan.md`：重写为当前状态（102、属性/关键字/CLI 0 fail、BI 1 fail 待修、extras 已分诊、CI 未接、BI 单一源仍缺、生成式对照另线、exit 清单/证据/限制）。
- **仍未改（其他 Lead/文档；列请求）**：`docs/l7/release-notes-1.0.md`、`docs/l7/acceptance-18.8.md` 历史数字（历史证据快照，建议只加日期/commit 指针或标注历史）；`设计文档/17/22/24` 状态行/`1.x` 残留按 Lead 口径（Lead 已清大部分）；`docs/l7/contract-generation-plan.md` 已由本线更新；`设计文档/README.md` 旧 `1.x` 已按 D92/D103 修正。
- **请求**：Lead 评审本线两文件 diff；其他旧标签按 Lead 节奏统一。

## R-09（P1）：GL-08 host std 排期（GL-06 解锁）

- **事实**：`docs/l9.5/gl-08-platform-contract-plan.md`：host std 最小 API（fs/process/env/thread/time/stdio）全 ⬜；`File`/`Thread` 关闭语义依赖 GL-04a/GL-11i；D1 文件 I/O 排 G8-1；D4 LSP 客户端需进程/stdio。
- **影响**：GL-06 dogfood 的 D1/D4 与“Win/Linux 跑通 LSP 闭环”被阻塞；`docs/l7/dogfood-plan.md` 已按依赖重排 D0→D5。
- **请求**：主线在 B4 后续轮次安排 GL-08（至少 G8-1/G8-2）；在此之前我们只做 D0 内存核心，不把 dogfood 标为进行中/完成。
- **九期更新（2026-12-23 17:35 后恢复）**：HOLD 解除/清单冻结；**GL-08 仍为 GL-06 解锁前置**（D1/D4 未动）；**D112/D113 为 Pure 1.0 设计稿（未实现），不改变 GL-08/GL-06 依赖**；QEMU CI 已接（B5-R1）不改变 GL-08 缺口；docs 线本轮不跑 cargo/构建/VM；**GL-06 仍未完成**（阶段收口报告 `docs/l7/dogfood-report.md`；最终版待 D1–D4）；请求不变。

## R-10（已分诊，P2/记录）：GL-06 D0 发现 F1–F5

> 来源：`docs/l9.5/gl-06-dogfood-d0-2026-12-22.md` §4；D0 实测（`dogfood/editor-core/src/*.man`；23 tests）；**未改核心/测试**；D0 未发现借用检查**误报**（0 例）。
> 分类：**bug**=与规范/预期不符；**GAP**=已知缺口/边界；**设计**=需决策/新能力；**文档**=现状正确但易误用/文档已修。**均非本轮阻塞**；请 Lead 决定是否登记 22 章/待修/后续 GL。

| ID | 最小复现（实测） | 实际结果 | 分类 | 影响 / 建议归属 | 本轮动作 |
|---|---|---|---|---|---|
| **F1** | `struct T { names: Vec<&str> }`（`file_tree.man`/`command.man`）；`fn make() T { let mut v: Vec<&str> = vec_new(); vec_push(v, "src"); return T(v) }` | `E-BORROW-ESCAPE`：函数不能返回引用（含结构体/枚举/容器/闭包里的引用） | **GAP**（v1 无生命周期；GAP-01/GL-04b 边界） | 工厂函数不能返回带借用字段的模型；D1 要返回/持久化树需 owned `String` 或等生命周期/GL-04b；**主线/22 章记录** | D0 测试内联构造 `T(vec_new(), ...)`；**不改** |
| **F2** | `let mut v: Vec<String> = vec_new(); vec_push(v, string_from("a")); let s: String = vec_get(v, 0usize)`（或 `v[0]`） | `E-UNSUPPORTED`：`Vec<String>` 元素非 Copy，`vec_get`/下标会复制 owned 元素 | **GAP**（GAP-03/GL-11c 边界） | 编辑器“读一行不销毁”无安全接口；D0 `take_line`/`pop`（移出）；GL-11c 可考虑只读借用/owned-string 容器 API | D0 按边界设计；**不改** |
| **F3** | `vec_push(&mut self.lines, x)`；`vec_len(&self.lines)`；`vec_get(&v, i)` | `E-TYPE-MISMATCH`：“第一个参数必须是 `Vec<T>`”/“需要 `Vec<T>`，这里是 `&Vec<…>`” | **设计/人体工学**（GL-04f/GAP-19；非安全错） | 直观 `&mut`/`&` 写法被拒；教程/`14` §14.5 已写清 place 写法；是否放宽内建接收者需决策 | 文档化；**不改** |
| **F4** | `string_push_char(s, 65 as char)` | `E-CAST-INVALID`：`i32` 不能 `as` 成 `char` | **GAP/设计**（GL-11c/GL-04f） | 动态构造字符需字面量/其他路径；D0 未依赖；低优先 | 记录；**不改** |
| **F5** | `print("@@\n")`（`@@` 单独；或 `format("@@")`） | `E-FORMAT-MISUSE`：`print`/`format` 参数必须是含 `@`（真插值）的格式字面量 | **文档/格式规范**（GL-05 已修；GL-11c 格式化后续） | 纯 `@` 文本需再加一个真插值（`@@x, n=@n`）；教程 §3.2/§2.3.4 与 `14` §14.5 已改；是否放宽“纯字面量可 print”留 GL-11c | 已修教程/示例；**不改** |

**D0.5 更新（2026-12-22 四期）**：F1–F5 不变；**未新增阻塞发现**；新增正面证据 **F6**：仅含 `i64`/`bool` 字段的结构体可从函数返回（`selection_at`）、`Vec<i64>` 可作方法返回值（`visible_rows`/`find_all`）、`Vec<&str>` 可 `vec_get`、`&str` 切片/索引 + `str_find`/`str_contains`/`str_starts_with` 正常；D0+D0.5 共 2,287 行借用误报 **0**；8 模块/42 测试一次通过（未改代码）。可把 F6 记为“F1 仅限含引用字段结构体”的边界说明。

**D0.6 更新（2026-12-22 五期）**：新增 **F7 正面证据**（自递归 `json_scan` 递归下降、深层嵌套、`&str` 字段可变结构体 `UndoRedo.current`、D0.6 四模块一次通过）；F1–F6 不变；D0–D0.6 共 3,464 行借用误报 0。**完整路由表/最小复现/请求动作见 `docs/l9.5/gl-06-d0-findings-routing-2026-12-22.md`**（F1/F2 GAP→22 章/GL-04b/GL-11c；F3 设计→GL-04f/GAP-19；F4 GAP；F5 文档；F6/F7 正面证据）。

**D0.7 / Lead 决定更新（2026-12-22 晚）**：新增 **F8**（开区间切片 `s[i..]` → `E-PARSE-EXPR`，需显式终点 `s[i..n]`；路由 GL-04f/GAP-19 候选；D0.7 两模块遇到并改显式终点）；**Lead 决定：F1–F7 暂不改 22 章**（保留路由文档；F1/F2/F4 后续再定）；F8 待 Lead 路由；D0–D0.7 共 4,631 行借用误报 0。**完整表见 `gl-06-d0-findings-routing-2026-12-22.md`（F1–F8 + 决定记录）**。

**D0.8 / 七期更新（2026-12-22 18:5x）**：D0.8 新增 `multi_cursor`/`path_util` → 18 模块/91 测试/5,355 行（行数过 5k 但 GL-06 未完成）；**D0.8 无新语言边界**，借用误报 0。**GL-05 片段检查新增 F9/F10（文档类，已修教程）**：**F9** §6.5 `Result::Err(1)` 未后缀 i32 → `E-TYPE-MISMATCH`，改 `1i64`；**F10** §10.1 称 inline `mod` 可用但实际整体未实现（07 §3.2；`E-PARSE-ITEM`），标 ⬜/改说明；均不改核心。完整见 `gl-06-d0-findings-routing` 与 `gl-05-fragments-2026-12-22.md`。

**IR-17 / Lead 决定（2026-12-22 19:0x）**：**F1/F2/F4/F8 → GAP-33**（`设计文档/22-规范缺口与冻结条件.md` L74：已知语言边界、**非 Gate-L 阻塞**、D1/GL-04f 设计输入、**不改行为**）；**F3 → GL-04f**；**F5 → 已文档化**；**F6/F7 正面**；F8 含在 GAP-33（→GL-04f/GAP-19）；22 由 Lead 登记，本线**不改 22/核心/待修**，仅更新路由/请求引用。F9/F10 已修教程。

**F10 补充 / Lead 决定（`4ae932a4`，2026-12-22 19:0x）**：**F10 `mod` 整体未实现**（07 §3.2/OQ-25；`E-PARSE-ITEM`；→GL-04f）已纳入 **GAP-33**（22 L74 现为 F1/F2/F4/F8/**F10**；非 Gate-L 阻塞；不改行为）；F9 教程已修（GAP-33 注“F9 教程已修”）；F3→GL-04f、F5→文档化、F6/F7 正面不动。本线已更新 routing/requests/plan/`gl-05-fragments`/`gl-06`；教程 §10.1 与 07 §3.2/OQ-25 一致；**未改 22/核心**。

**路由结果（IR-17 已裁决）**：F1/F2/F4/F8 → **GAP-33**（22 L74；非 Gate-L 阻塞；D1/GL-04f 设计输入；不改行为）；F3 → GL-04f；F5 → 已文档化（GL-05/GL-11c）；F6/F7 → 正面证据/设计参考；F9/F10 → 已修教程、待定登记。**D0–D0.8 不因此阻塞**；D1 仍需 GL-08。

## 附：本轮未触碰/未做的确认（八期更新，2026-12-22）

- **已改（授权范围内）**：
  - 二期：`设计文档/18-附录…md`（R-01，Lead 特批，已评审/合并 `7a4fc56e`）；`docs/manual/**`、`docs/l9.5/gl-05/06/07/common-01/parallel-docs-*`、`dogfood/**`、`scripts/manual-*`、`scripts/contract-*`。
  - 三期：`设计文档/README.md` + `docs/l7/contract-generation-plan.md`（R-08，已提交 `e83d78a7`）；`scripts/contract-bi.ps1`、`scripts/contract-ci.ps1`；`gl-07-bi-contract-*`、`ci-integration-proposal-*`、`gl-07-ci-gate-*`；本文件。
  - 四期：**18 §7** 补 6 个 `user_*`（`33489e7d`）；`gl-07-bi-contract-*`（0 fail/0 warn）；`selection/search/command_history` + `file_tree`/`lsp_msg` 扩展；`examples/qemu/{uart,asm,cap_mmio}.man` + `examples.json` + `manual-qemu-verify.ps1`；`gl-05-qemu-verify-*`、`gl-06-dogfood-d0-*`；`docs/manual/00`/`14`/`README`；`dogfood/README`、`editor-core/README`、`docs/l7/dogfood-plan`；`gl-05-tutorial-blocks`/`gl-05-manual-verify`；本文件与 plan §10。
  - 五期：`dogfood/editor-core/src/{undo_redo,range_edit,json_scan,dispatch}.man`（新）；`examples/qemu/{interrupt,user_uart}.man` + `examples.json`（5 例 + new_flow）；`scripts/manual-qemu-verify.ps1`（counts/order/boot_seconds/new_flow/`-FailOnBlocked`）；`gl-05-qemu-verify-*`（6/6 重跑）；`gl-06-dogfood-d0-*`（12/61/3,464 更新）；`ci-qemu-examples-proposal-2026-12-22.md`；`gl-06-d0-findings-routing-2026-12-22.md`；`docs/manual/00`/`14`/`README`；`dogfood/README`、`editor-core/README`、`docs/l7/dogfood-plan`；`gl-05-tutorial-blocks`；本文件与 plan §11。
  - 六期（`2b11e209`）：`dogfood/editor-core/src/{search_replace,command_palette,lsp_session,outline}.man`（新）；`examples/qemu/{timer_irq,nested_irq}.man` + `examples.json`（8/8）；`scripts/manual-fragments-check.ps1`；`gl-05-fragments-*`、`gl-05-fragments-check-*`；`gl-06-dogfood-d0-*`（16/81/4,631 更新）；`gl-06-d0-findings-routing`（F1–F8）；`ci-qemu-examples-proposal` §10；`docs/manual/00`/`14`/`README`；`dogfood/README`、`editor-core/README`、`docs/l7/dogfood-plan`；`gl-05-tutorial-blocks`/`gl-05-qemu-verify-*`；本文件与 plan §12。
  - 七期：`docs/manual/fragments-templates.json`（新）；`scripts/manual-fragments-verify.ps1`（新）；`gl-05-fragments-check-2026-12-22.json`（新）；`gl-05-fragments-2026-12-22.{md,json}` 更新；`docs/manual/00` §6.5/§10.1（F9/F10 修正）；`dogfood/editor-core/src/{multi_cursor,path_util}.man`（新）；`gl-06-dogfood-d0-*`（18/91/5,355 更新）；`gl-06-d0-findings-routing`（F9/F10 + D0.8）；`ci-qemu-examples-proposal` §10 复核；`docs/manual/README`/`14`/`gl-05-qemu-verify-*`（HTML/片段/QEMU CI 状态）；`dogfood/README`、`editor-core/README`、`docs/l7/dogfood-plan`；本文件与 plan §13。
  - 八期：**`docs/l7/dogfood-report.md`（新；GL-06 阶段收口报告，明确未完成）**；`docs/l7/dogfood-plan.md`（D5/判定/勾选/状态）；`dogfood/README`、`editor-core/README`（报告/未完成指针）；`gl-06-d0-findings-routing`（F10→GAP-33、IR-17/F10 补充）；`gl-05-fragments-2026-12-22.md`（F10→GAP-33）；`gl-06-dogfood-d0-2026-12-22.md`（报告已落盘/F10 GAP-33）；`ci-qemu-examples-proposal` §10 八期复核；`docs/l9.5/parallel-docs-requests-2026-12-22.md` 八期结果/R-05/R-06/R-09/R-10/附录；`gl-05-06-07-common-01-plan` §14；GL-05 最终一致扫描（未改教程/HTML）。
- **未改**：`crates/**`、`status/**`、`AGENTS.md`、`HANDOFF.md`、`规划清单/**`、其他 `设计文档/**`、`.github/**`、`scripts/check.ps1`、`KNOWN_PITFALLS.md`、主线 `mainline-*`/`gap-*`、`docs/l7/acceptance-18.8.md`、AI-2 的 `gl-09/10/11d/verify-*`/`parallel-verify-*`/`linux-*`/`verify-*`、`independent-review-*`（均他人）；`docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`（Lead 文件）；18 §7/BI 未重做（0 fail/0 warn 保持）。
- **已跑（八期 19:0x；只读核对；未跑 cargo/check/QEMU/构建）**：`git`/grep 核对 GAP-33（22 L74 含 F10）、07 §3.2/OQ-25 与教程 §10.1 一致、`check.ps1`/`ci.yml` 无 `manual-qemu`（19:03）、independent-review 无 P4/307,605；GL-05 一致性扫描（GL-05 文档 8/8、33 片段、19/19、HTML 307,605 记录一致；无残留 34/6/6/“未逐例”）。**七期实测保留**：`lanc test` 91/91（21.38s）+ `verify.ps1`（18/91/5,355）；片段 33/33；教程 19/19；HTML 307,605/`c32f8156…` @18:59:01；QEMU 8/8（六期 18:1x）；`manual-verify` 26/26。
- **未跑**：cargo、`scripts/check.cmd`、`lanc` 重建、QEMU 重跑、clean VM、Linux 宿主全量、真机/UEFI、SBOM/复现构建；主线门启动后未再跑验证（门中只读/文档）。
- **未做（八期当时；九期更新见下）**：QEMU CI Stage 1（主线；本线不改 CI；19:03 仍未接）；文件 I/O/LSP stdio（GL-08 D1/D4）；**GL-06 最终版报告**（阶段收口已落盘；D1–D4 后出）；COMMON-01 实际使用证据；BI 单一源生成；F10→GAP-33 已由 Lead 登记（本线未改 22/核心）；F9 单列登记（现 GAP-33 注）；IR-13 增量复评（六期 306,698：P3 已核 MATCH、Lead 仍列待复评；七期 307,605 待 P4/候选 C；本线不自行关闭）；9 非代码块不适用 `--check`；真机/干净 VM/Linux；GL-05/06/07 未关闭、Gate-L 未过、1.0 未完成。

### 九期（2026-12-23 17:35 后恢复；清单冻结、HOLD 解除；docs 索引同步）

- **已改（本轮；仅自己范围 + docs 索引）**：
  - `docs/manual/README.md`（v0.2.3；章表加 16；§5 更新 QEMU CI/F-04/IR-13/D112-D113；新增 §6 九期同步）；**新增 `docs/manual/16-Pure默认应用与桌面外壳（D112-D113，设计稿未实现）.md`**；`docs/manual/14-可运行示例集.md`（QEMU CI；F-04/clean VM；IR-13；`#[naked]`/PIT/PIC 旧句修正；D112/D113 不属示例）；`docs/manual/15-不变量清单.md`（D112/D113 设计稿未实现边界）。
  - `docs/l9.5/gl-05-qemu-verify-2026-12-22.md`（九期同步；CI Stage 2；R-05/F-04；IR-13；§8）；`ci-qemu-examples-proposal-2026-12-22.md`（§11 已落地；§8/§10 标历史）；`parallel-docs-requests-2026-12-22.md`（R-05/R-06/九期/附）；`gl-05-06-07-common-01-plan-2026-12-22.md`（§15）；`gl-06-dogfood-d0-2026-12-22.md`（§8 同步）。
  - `docs/l7/dogfood-plan.md`（修正“现状未开始/无代码/无报告”旧句；D112/D113/CI/F-04 同步）；`docs/l7/dogfood-report.md`（九期同步注）；`dogfood/README.md`（修“当前无代码”旧句 + 九期同步）。
- **未改**：`crates/**`、`scripts/**`、`.github/**`、`status/**`、`AGENTS.md`、`HANDOFF.md`、`规划清单/**`、`设计文档/**`、`docs/l7/acceptance-18.8.md`/`release-notes-1.0.md`/`contract-generation-plan.md`、`docs/manual/00-零基础教程.md`（未改教程/未重建 HTML）、`docs/manual/examples/**`、证据 JSON、其他线文件。
- **已跑**：只读核对（git/文件/`check.ps1`/`ci.yml` 证据）；无 cargo/check/QEMU/构建/VM/真机；未重跑宿主示例/教程校验/片段校验（八期结果保留：宿主 26/26、QEMU 8/8、教程 19/19、片段 33/33、HTML 307,605）。
- **未跑/未做**：QEMU/VM/真机/干净 VM 教程实跑；D112/D113 实现；GL-05/06/07 关闭；1.0 手册 01–13 章/完整清单；`IR-13` 本线关闭（已由 independent P8/P10 复核 CLOSED_BY_REVIEW，以独立台账为准）；R-03/R-09 仍待；GL-06 最终版仍待 D1–D4/GL-08；不写 29/29/F-04 全过/C+2 release-ready/通过/发布。

### 十期（2026-12-23 19:5x；C+3/E4 候选交付面与安装校验；未发布）

- **已改（本轮；仅自己范围 + docs 交付/安装索引）**：
  - **新增 `docs/manual/17-C+3候选获取与安装校验（未发布）.md`**（C+3=E4 `9b504a93`；10 项=6 包+`install.sh` 第 10 项+`SHA256SUMS`/`SHA256SUMS-linux`+provenance；tar `dc6e629c…`/installer `38645def…`；获取/校验/安装步骤；D116 本地重打声明；D117 身份/计数；verify 27d0d355；C+2 保留（IR-36 曾污染、D118 已还原解链；不写“全程未动”）；已并 **P11 `b831db43`/D118**（FI-FIND-01/02 → CLOSED_BY_REVIEW；IR-33/34 关；IR-36/37/35 见 17.9；不写通过/发布/C+3 release-ready/全过）。
  - `docs/manual/README.md`（v0.2.4；章表 17；§6 计数/状态更新；新增 §7 十期同步）。
  - 本页（顶注/十期/R-05 十期/附）；`docs/l9.5/gl-05-06-07-common-01-plan-2026-12-22.md` §16；同步 `gl-05-qemu-verify`/`ci-qemu-examples-proposal`/`gl-06-dogfood-d0` 当前 29 FI 计数（22/7/0/0（verify `c0979857` 归并；非 29/29））与 C+3 状态。
- **未改**：`crates/**`、`scripts/**`、`.github/**`、`status/**`、`AGENTS.md`、`HANDOFF.md`、`规划清单/**`、`设计文档/**`、候选归档 `Man大文件\candidate-c3-9b504a93`（只读）、`docs/l6/**`、`docs/l7/acceptance-18.8.md`/`release-notes-1.0.md`、教程/HTML/示例/证据 JSON、其他线文件。
- **已跑**：只读核对（git/归档 `SHA256SUMS`/`ARCHIVE-SHA256.json`/`release-provenance.json`/`verify-c3-*`/readiness c3/decision/E4 gate）；无 cargo/check/QEMU/VM/构建/安装；未重跑证据。
- **P11/D118 补充（2026-12-23 20:0x；P12 前快照；现状见 L113–L116）**：P11 `b831db43`——E4/CI/10 项/clean VM 19/19 抽核一致；**FI-FIND-01 P0/IR-31、FI-FIND-02 P1/IR-32 → `CLOSED_BY_REVIEW`**（残余限制逐项；非全过/非 waiver）；**IR-33/IR-34 关闭**；**IR-36 [P1]**（C+2 归档/audit/F-02 fixtures a01/a02 `SHA256SUMS` 被干跑硬链污染 592B/6 行）→ **D118 已还原 514B/5 行 `88ff6f05…`、解链、清 temp、存证；C+2 ARCHIVE 9/9 bad=0；C+2 其余/C+1/C 未变；C+3 不受影响；待 verify 复核+P12**；**IR-37 [P2] OPEN**（verify C+3 证据 E3 元数据残留；交付为 E4 `9b504a93`；待更正）；**IR-35 [P2] OPEN**（本地重打边界：Windows C+3 资产未 clean Win11 复测、C+3 未在 Rocky/RHEL/Fedora 复测、clean VM 仅 Ubuntu 24.04.5、非 GHA/同机构建）；IR-28/24/29 OPEN；**C+3 已冻结为候选（D119 `61876013`）；非 release-ready/未发布/当前不建议发布**；**不写“C+2 归档全程未动”**（准确：IR-36 曾污染、已还原解链、待 verify/P12）；**不写 C+3 release-ready/已冻结/已发布/通过/全过**。详见 `docs/manual/17-*.md` §17.7–17.9、`docs/manual/README.md` §7、P11/D118。
- **未做/待**：**IR-38 跨平台已复现（P14 诊断/恢复 UX+文档+测试）**；**IR-35 余项 OPEN**；Windows FI/29FI 收尾（H3 22:00/E02）；F-02 余项/F-03；P0 IR-01/02/03；**D121–D126 发布/上传冻结（不向 GitHub Release/dev-latest/pre-release/Assets 上传；内部测试包仅本地；其他 GitHub 正常；dev-latest=R27 历史不新增；解除需全清单+全门+全测试/验收+用户明确同意）**；P14 按需；**不写 29/29/F-04 全过/C+2/C+3 release-ready/已发布/通过/发布；不写“C+2 归档全程未动”**（IR-36 曾污染、已还原解链、P12 闭环）。

### 十一期（2026-12-24 07:2x–08:0x；B6-R9–R15 手册/HTML + GL-06/GL-07 收口；未发布）

- **触发**：用户 07:2x“能并行的直接并行”（D142/task-26）；主线 B6-R15 完成、R16 在途；H3/D140–D146 已收。**只改 docs 范围**；未改核心/测试/CI/状态/HANDOFF/19/AGENTS/主线 WIP；用现有 `lanc`（07:19:09）跑示例/教程/契约/dogfood；未跑 cargo/check.cmd/QEMU/VM；不发布。
- **GL-05**：教程 §6.6（Vec 排序 bool/String/f64/f32 + NaN；查找 String；浮点 IEEE 相等 vs bsearch 总序）、§7.2（GAP-03 R1–R15 边界；R16 在途不写入）、15 章 §15.3 同步；**示例 18 正例 + 11 负例 = 29/29**（`18-vec-sort-search.man` + 2 个 GAP-03 负例；`gl-05-manual-verify-2026-12-24.json`）；教程 **19/19**；片段 66 块/19/33 + 逐例 33/33；QEMU 8/8（R16 门 07:34:35）；**HTML 312,043 B / `0d46e05d…` @07:37:40（md 134,926 B@07:37:12）**；新一期增量待复评；**GL-05 未关闭**。
- **GL-06**：只读核对 + 复跑 verify → **18/91/5,355 PASS**（`gl-06-dogfood-d0-2026-12-24.json`）；**未新增模块/测试（不堆行；D0.8 已停；GL-08 未落）**；**GL-06 未完成**（D1/D4/10k/双端/DAP/最终报告；R-09）。
- **GL-07**：`contract-all` **0 fail / 2 warn / 5 info**（termcheck=R-03；binary_stale=lanc 07:19:09<R16 源 07:20:27，待重建自消）；`contract-bi` **0 fail / 1 warn / 3 info**（`hashmap_entries` 03↔18 §7 → **R-11**；2026-12-22 曾 0/0）；证据 `gl-07-contract-diff-2026-12-24.*`/`gl-07-bi-contract-2026-12-24.*`；不改 18/03/核心。
- **当前状态**：v18 **40 发现 / CLOSED 23 / OPEN 8**（P0 3：IR-01/02/03；P2 5：IR-28/29/35/38/39；IR-40 CLOSED）；**29FI 23/6/0/0**（非 29/29）；**E02 EXECUTED_VERIFY、IR-24 CLOSED**；readiness c3 4/24/0/4/1/0；B6-R15 完成（1789）；R16 门尝试1 通过（688ca501；1790；CI 待回填）；**C+3 内部冻结/未发布；发布冻结；IR-39 dev-latest R27 仍存在（未删）**；F-03/F-02/F-04 不变；P0 不 waiver；L2。
- **改/新**：`docs/manual/{00,14,15,README,examples/*}`（3 新示例）；`gl-05-b6-manual-sync-2026-12-24.md`；7 个 2026-12-24 证据；`gl-05-qemu-verify`/`gl-06-dogfood-d0`/`gl-07-contract-review`/`docs/l7/dogfood-report.md`；本页；plan §17。
- **未做/待**：R-03、R-11、binary_stale（重建后复跑）、R-05、R-09、HTML 增量复评、IR-39（用户删/留）、C+3 冻结/发布口径；**不写 29/29/F-04 全过/C+3 release-ready/已发布/通过**。

### 十二期（2026-12-24 12:1x–12:4x；D154/task-33；B6-R16–R19 手册/HTML + GL-06/GL-07 + 状态 v22/v23；未发布）

- **触发**：用户 12:1x“开始干活”→D154 恢复全线；主线 R19 完成、R20 已提交（CI 待回填）；B04 v4 A/B 确证 P1。**只改 docs 范围**；未改核心/测试/CI/状态/HANDOFF/19/AGENTS/主线 WIP；用现有 `lanc`（11:53:00）验证；未跑 cargo/check/QEMU/VM；不发布。
- **GL-05（R16–R19）**：教程 §7.2 扩展（R16 移动/字段移动重挂；R17 多级移动链只当前值；R18 字段到字段 Vec；R19 字段到字段数组/聚合；边界逐项）；15 §15.3 同步；**示例 19+15=34/34**（`19-gap03-move-rehome.man` + 4 负例；`gl-05-manual-verify-2026-12-24-r16-r19.json`）；教程 19/19；片段 66/19/33 + 33/33；QEMU 8/8（R20 门）；**HTML 314,704 B/`90db3fa1…`@12:19:05（md 137,136 B@12:16:12）**；新一期增量待复评；**GL-05 未关闭**；R20 已提交但不写入本页。
- **GL-06**：只读核对 + verify → **18/91/5,355 PASS**（`gl-06-dogfood-d0-2026-12-24-r16-r19.json`）；未新增模块/测试（不堆行；D0.8 已停；GL-08 未落）；**GL-06 未完成**（D1/D4/10k/双端/DAP/最终报告；R-09）。
- **GL-07**：`contract-all` **0 fail/2 warn/5 info**（R-03 termcheck；binary_stale=lanc 11:53:00<源 11:54:48）；`contract-bi` **0 fail/1 warn/3 info**（R-11 hashmap_entries）；证据 `gl-07-*-2026-12-24-r16-r19.*`；不改 18/03/核心。
- **IR-42 [P0]（原 R-12；已升级）**：同函数先 Vec 元素借用再做 R18 → FP 旧 a3 误报 + FN 新 b3 被接受/unsound；**非 R20 回归（P21 定论；R5+R1 既有；R18 依赖；R18/R19/R20 受影响；P20 原判撤回）**；**R20 CI success 仍 HOLD/不 backfill/不 clean；R21 `4c6c80c2` 修复已验证（verify 11/11 + P21 24/24；CI 待回填）**；**不得写 R18 同函数保证**；示例按轮分函数；不写入 R19 保证；不写修复完成/不自行关闭。
- **状态 v26**：**29FI 28/1/0/0**（B04、E03 PARTIAL；非 29/29）；**42 发现/CLOSED 27/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38）**；**B04=PARTIAL+候选；IR-41 CLOSED_BY_REVIEW（P1）；FI-FIND-05 关闭**（v4 A/B 真实路径 exit0 但残留陈旧 unins000*+prefix；P0 不成立；repair task-36；P19e 已复核（P1 确证））；**IR-39/40 CLOSED；dev-latest 已删/无 Release**；R19 完成（94fd5592）/R20 已提交（ff6bc1b3；CI 待回填；R22 `a62031e6`（门 910.1s/1796/0/6/146+QEMU 8/8；borrow 64；CI run `51517506048` 待回填；R23 待续））；**C+3 内部冻结/未发布；发布冻结**；无发布；P0 不 waiver；L2。
- **D153 图标**：彼岸花种子（`assets/brand/man-icon/`）；**仅品牌资产；C+3/安装器/exe/快捷方式/编辑器/Pure 未接入/未重打包**；不夸大；不发布。
- **未做/待**：R-03、R-11、**IR-42（分诊/hotfix；R20 CI success 仍 HOLD/不 backfill/不 clean；R21 `4c6c80c2`（CI 待回填））**、binary_stale（重建后复跑）、R-05、R-09、HTML 增量复评、B04/IR-41 P1 修复+P20 复测、C+3 冻结/发布口径；**不写 29/29/GL-05/06/07 关闭/发布**。

### 十二期更正 / task-40（2026-12-24 12:5x；IR-42 [P0] + 旧 HTML 归档；v26）

- **IR-42 [P0] CLOSED_BY_REVIEW（P21b）（原 R-12；independent P20 `a78dbcee`）**：同函数先 Vec 元素借用（`q=&mut *pv[0]`，甚至未读；或 R16 `v=w`+q）再做 R18 `sa.v=sb.v; q3=&mut *sa.v[0]` → **FP** 写旧 a3 误报 + **FN/unsound** 写新 b3 被接受（exit0）；对照（R18 单独/拆函数/官方负例/标量/仅 push/R19 后/R18 后 R16）正确；****非 R20 回归（P21 定论；R5+R1 既有；R18 依赖；R18/R19/R20 受影响；P20 原判撤回）****；**R20 CI run `51507322840` success 但仍 HOLD/不 backfill/不 clean 收口（含既有 IR-42 缺陷；R20 非引入者）**；**R21 `4c6c80c2`（门 805.9s/1795；CI success+回填 `dd410ec0`）（verify 11/11 正确仅临时观察、非验收；未提交/无门/CI；需正式提交+FP/FN 回归测试落库+门/CI+independent/Lead）**；**不得写 R18 同函数保证**；示例 19 仅按轮分函数（34/34 保留）；**不写修复完成/不自行关闭**；R20 不写入保证。
- **旧 HTML 归档（已恢复/SHA 匹配）**：`Man大文件\manual-html-archive-2026-12-24\`：306,698/`10f743b9…`、307,605/`c32f8156…`、312,043/`0d46e05d…`、314,704/`90db3fa1…`、**316,467/`c3b87491…`（当前）** + `SHA256SUMS.txt`；旧桌面副本未保留，按 git md + `build_html.py` 确定性重建且 SHA 与历史一致；大文件不入库。当前桌面 HTML=316,467/`c3b87491…`@12:27:58（md 138,533 B@12:27:54）；新一期增量待复评；不改变 IR-13 旧覆盖。
- **v26**：42 发现/CLOSED 27/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4）；29FI 28/1；B04 fixed-build EXECUTED_VERIFY（限定；非 C+3）/C+3 旧 B04-PARTIAL；IR-41 CLOSED；R19 完成；R20 已提交但 CI success 仍 HOLD/不 backfill/不 clean；R21 `4c6c80c2`（CI 待回填）；C+3 冻结/未发布；IR-39/40 CLOSED；dev-latest 已删/无 Release；GL-05/06/07 未关闭；无发布；P0 不 waiver；L2。
- **证据**：`gl-05-r18-ir42-correction-2026-12-24.md`、`gl-05-html-archive-2026-12-24.md`；重跑 `gl-05-*-2026-12-24-ir42.json`（34/34、19/19、33/33；lanc 12:26:41=R21 `4c6c80c2`（CI 待回填） 快照；不构成修复/关闭）；`gl-05-*-2026-12-24-r16-r19.json` 为 P20 取证时点记录（lanc 11:53:00）。

### 十二期更正 2 / task-42（2026-12-24 13:2x；P21 归因=非 R20；R21 修复已验证；IR-42 已 CLOSED_BY_REVIEW（P21b `0693c4c3`）；v26）

- **归因（P21 `60cdf009` 定论）**：**非 R20 回归**；P20“R20 回归高置信”**撤回**；根因 **R5 `c318feaa`**（非入口块 `vec_push` 仅入口映射）+ **R1 `4eec1911`**（静态 `holder_base` 回退）既有；**R18 `681d8c10` 引入依赖**；**R18/R19/R20 均受影响，R20 非引入者**；R16 不触发。机理：直线块 `bb2` 的 `vec_push` 丢映射→R18 传播缺失→`q3` 回退静态 `holder_base[sa]`=旧 a3 → FP 旧 a3 + FN 新 b3。
- **IR-42 已 CLOSED_BY_REVIEW（P21b `0693c4c3`）（P0；不写修复完成/不自行关闭）**：**R21 `4c6c80c2` 修复已验证**（直线块+`vec_push` 门控；borrow 63；测试 1795；新测试 2允+2拒；门 805.9s/1795/0/6/146+QEMU 8/8；verify R21 12:29:00 构建 11/11 + P21 24/24）；待 R21 CI run `51512273795` success+backfill、R18/R19 复现确认或代码链接受、P21b/Lead；R22 `a62031e6`（门 910.1s/1796/0/6/146+QEMU 8/8；borrow 64；CI run `51517506048` 待回填；R23 待续）。**R20 CI run `51507322840` success 仍 HOLD/不 backfill/不 clean（非引入者）**。
- **docs**：教程 §7.2/15 章/14 章/README §9–§11/sync/plan/本页/`gl-05-r18-ir42-correction` 全部改为非 R20 归因；**不写 R18 同函数保证**；示例 19 按轮分函数 34/34（R21 12:29 构建重跑 `-p21` 证据；仅新快照，非关闭）；GL-05/06/07 不关闭。
- **HTML**：当前 **318,122/`254477a1…`@13:02:51**（md 142,025 B@13:02:51）；归档 `Man大文件\manual-html-archive-2026-12-24\` 7 份（含 316,467/`c3b87491…`、318,122/`254477a1…`）+ SHA256SUMS；新一期增量待 P21b/Lead；IR-13 旧覆盖不变。
- **v26**：42 发现/CLOSED 27/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38）；29FI 28/1；B04 fixed-build EXECUTED_VERIFY（限定；非 C+3）/C+3 旧 B04-PARTIAL；IR-41 CLOSED（repair task-36 修复 TEMP 零残留；P20b clean VM 待跑；full-fix docs 待；不关闭）；R20 HOLD；R21 CI success + 回填 `dd410ec0`；C+3 冻结/未发布；IR-39/40 CLOSED；dev-latest 已删/无 Release；无发布；P0 不 waiver；L2。
- **仍待**：IR-42 关闭条件（R21 CI/backfill、R18/R19 确认或代码链接受、P21b/Lead）；R-03、R-11、binary_stale（R21 重建后复跑）、R-05、R-09、HTML 增量复评、B04/IR-41 P1 修复+P20b、C+3 冻结/发布口径；**不写 29/29/GL-05/06/07 关闭/修复完成/发布**。

### 十二期更正 3 / task-45（2026-12-24 13:4x；P21b：IR-42/IR-41 CLOSED、B04 fixed-build、29FI 28/1、v26、R22）

- **IR-42 → CLOSED_BY_REVIEW（P0；P21b `0693c4c3`）**：非 R20（R5 `c318feaa`+R1 `4eec1911` 既有；R18 依赖；R18/R19/R20 受影响；R20 非引入者）；R21 `4c6c80c2` 修复（verify 11/11+P21 24/24；门 805.9s/1795；borrow 63）；R21 CI run `51512273795` success+回填 `dd410ec0`；docs `d83dba06` 非 R20；R22 `a62031e6` 矩阵（R18/R19/R20 各 5/11；R21 11/11；R20 `*r0` 边界；borrow 64；测试 1796；门 910.1s/1796/0/6/146+QEMU 8/8；CI run `51517506048` 待回填；R23 待续）；GAP-03/GL-11c 仍 OPEN/P0 不 waiver；R21 后残余风险（条件/循环 `vec_push` FP、R1 其它非直线块 FP、直线块顺序假设）→ R22+ 探针（非阻断）。
- **IR-41 → CLOSED_BY_REVIEW（P1）/FI-FIND-05 关闭**：P20b clean Win11 VM Fresh/A/B/L 4/4；verify `8aeed473` 复核；**B04 fixed-build EXECUTED_VERIFY（限定；非 C+3）**；C+3/E4 旧构建 B04 仍 PARTIAL；full-fix `feb2fe1d…`；full-fix docs `297df6c0`。
- **29FI → 采纳 `28/1/0/0`**（B04 fixed-build PASS 非 C+3；E03 PARTIAL；C+3/E4 旧 B04-PARTIAL；**非 29/29**）；readiness c3 4/24 保持；**C+4 未定/待用户决定**（13:4x 历史；现 C+4 内部候选见本页 C+4 段）；C+3 冻结；发布冻结；无发布；P0 不 waiver；L2。
- **v26**：42 发现/CLOSED 27/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38）；R20 HOLD/不 backfill/不 clean；IR-39/40 CLOSED；dev-latest 已删/无 Release。
- **GL-07 现状（13:27 复跑）**：contract-all 0 fail/2 warn/5 info（R-03 termcheck；binary_stale=lanc 12:29:00 < crate 源 13:07:25，瞬态）；contract-bi 0 fail/1 warn/3 info（R-11 `hashmap_entries`）；证据 `gl-07-*-2026-12-24-p21b.*`；**R-03/R-11 仍待 Lead/设计 owner**；不改 18/03/核心。
- **HTML/证据（13:4x 历史；当前见本页 C+4 段）**：**317,442/`3e1ec92a…`@13:27:44**（md 141,460 B）；归档 `Man大文件\manual-html-archive-2026-12-24\` 7 份 HTML（含 318,122、317,442）+ README/SHA256SUMS；示例 34/34、教程 19/19、片段 33/33（`-p21b` 重跑；仅快照）；**GL-05/06/07 不关闭**。
- **仍待**：C+4（用户/Lead 决定）；R-03、R-11、binary_stale（R22/R23 重建后复跑）、R-05、R-09、HTML 增量复评、IR-28/29/35/38、F-03/F-02、C+3 冻结/发布口径；**不写 GL-05/06/07 关闭/29/29/29FI 全过/R20 clean/发布**。

### C+4 文档同步 / D171/D174 / D175（task-50；2026-12-24 17:1x–17:2x）

- **C+4 内部候选（未完成验收/非 release-ready/未发布）**：pinned `7539ff37ec5d92394510af6412a2b72883ec8d0b038bd9e731165bb5af0e5866`；archive `Man大文件\candidate-c4-7539ff37`（35 文件 ≈724 MB；10 items + provenance/SHA/audit/smoke/icon extras；`R22-CI-BACKFILL-POSTPIN.md` post-pin 追加）；local build（`is_release=false`/`is_signed=false`/`run_id=local`；非 GHA/未签名）；installer `ManLang-Setup-0.1.0-x64.exe` **`9fd24720…`**（91,416,132 B）；tar `3482de67…`；`install.sh` `38645def…`（=C+3 交付）；**`install.sh` 不在 tar 内**；C+3/C+2 未动（C+3 冻结/不重打；C+3 旧 B04 PARTIAL 保留）；R20 HOLD；R23 未启动。
- **范围**：B6 R1–R22（R21/R22；GAP-03/GL-11c OPEN）+ D153 图标（安装器/快捷方式/man.ico/Setup/unins；`lanc.exe` PE 图标仍未嵌入）+ B04 修（`[InstallDelete]`/`[UninstallDelete]`；旧 C3 中断→C+4 新装→单一 `unins000`）；**不含 R23+/R20 回填/R-03/R-11/E03**；C+4 不是 C+3 重打、不是 release。
- **验证状态（截至 17:2x）**：Windows clean VM P20b+图标 **PASS 4/4**（Fresh/A/B/L；`failed_checks=[]`；单次/VM；B shortcut silent；图标程序断言；`verify-c4-p20b-2026-12-24.*`）；audit **PASS 24/24**（pinned/10 items/无 R23/C+3+C+2 未动/无 Release/图标/Linux 静态；`verify-c4-audit-2026-12-24.*`）；**29FI 28/1/0/0**（B04 C+4 fixed-build；E03 PARTIAL；非 29/29；`verify-c4-29fi-readiness-*`）；readiness c3 **4/24** 保持、C+4 独立 **4/24**；**Linux clean VM/final PENDING**（verify task-48 D175 后跑 phase2；未报前不写通过）；**最终验收待 verify final + independent P22 + Lead/用户**；不代签。
- **R22 clean 收口**：R22 `a62031e6` 门 910.1s/1796/0/6/146+QEMU 8/8；CI run `51517506048` success（4 job 全绿；仅 ci；release 未触发）+ 回填 `fee5bfc9`（docs-only，post-pin；archive pin 时 pending 保留、不重打）。
- **v27**：42 发现/CLOSED 27/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38）；IR-42/IR-41 CLOSED；FI-FIND-05 关闭；F-03/F-02 OPEN；F-04 CWL；发布冻结；无 Release/dev-latest；Gate-L 未过；1.0 未完成；P0 不 waiver；L2。
- **D171**：BOMB-01 = 1.0 全清单（A；W2/P5/完整 U5/GAP-26/长尾等 1.0 项前置；硬边界/未来新项/服务器/Xtensa Tier3/GAP-32b 除外）；不改语言/不新增 Gate；1.0 未完成。
- **D174**：优化要求已从设计清单删除、停止优化线；不优化；默认 release/兼容性不变；当前设计清单/手册/建议中不把优化列为要求；历史优化/审查材料仅存档（19/review）；设计清单审查报告已标历史（`design-list-review-2026-12-24.md`）。
- **GL-07 现状（17:19 复跑）**：contract-all **0 fail/2 warn/5 info**（R-03 termcheck；binary_stale=lanc 12:29:00 < crate 源 13:07:25，瞬态）；contract-bi **0 fail/1 warn/3 info**（R-11）；证据 `gl-07-*-2026-12-24-c4.*`；**R-03/R-11 延后/不纳入 C+4**；binary_stale 待重建后复跑；不改 18/03/核心；不宣称 0 warn。
- **文档/HTML**：新增手册第 18 章；README v0.3.2/§13；第 17 章指针；教程维护注；HTML **318,127/`11eaa764…`@17:22:38**（md 142,012 B）；归档 8 份 HTML + README/SHA256SUMS（MATCH）；示例 34/34、教程 19/19、片段 33/33（`-c4` 快照；lanc 12:29）；`gl-05-c4-docs-sync-2026-12-24.md`；GL-05/06/07 不关闭。
- **仍待/请求**：**verify Linux clean VM/final（task-48）→ 29FI/readiness 定稿**；**independent P22（task-51）**；**C+4 最终验收（Lead/用户）**；R-03、R-11；binary_stale；R-05；R-09；IR-28/29/35/38；F-03/F-02；C+3 冻结/发布口径；R23 待 Lead 审计确认后再启；**不写 C+4 已验收/release-ready/已发布、GL-05/06/07 关闭、29/29、R20 clean、优化为当前要求**。

### D176（IR-43 [P0] / IR-44 [P2] / C+4 不验收；task-54；2026-12-24 17:3x；v29）

- **IR-43 [P0]（D176 时点 OPEN；D177 已 CLOSED_BY_REVIEW）**：条件分支多候选 `vec_push` + 重借用 → unsound FN；`struct SV{v:Vec<&mut i64>}`；`if flag { vec_push(sv.v,&mut a3) } else { vec_push(sv.v,&mut b3) }`；`q=&mut *sv.v[0]`；写 `b3`（C1）/`a3`（C2）/两者（C3）→ Man **R22 代码 exit0（接受）** = unsound FN；循环单候选 L1 → 拒（exit1 `E-BORROW-CONFLICT`；与 rustc E0499 一致；正确保守拒，非 FP）。机理：非直线块 `vec_push` 记 `vec_ambig` 且不登记 `field_base`；两候选基 → `holder_base[sv]` 歧义 None → q 重借用映射缺失 → root 回退聚合根 `sv` → 写 a3/b3 不冲突。**与 IR-42/R-12 不同**（直线块 vs 条件/循环块）；更早构建/C+3 未测，不声称起于何轮；**未修；R23 授权为修复轮（B6-R23/40；C1–C3 拒/L1/R-12 对照/门/CI；不进 C+4）；P0 不 waiver**。
- **C+4 更新（D177 更新：R23 已修 IR-43 并 CLOSED_BY_REVIEW，但 C+4 仍含旧 IR-43 → 冻结/不可验收/不可关闭/final DEFERRED；Linux clean VM PASS 43/0/1；C+5 待用户）**：pinned `7539ff37`（含 R22 代码）**受 IR-43 影响 → 不可验收/不可 release-ready/不可关闭；C+4 final 验收 DEFERRED**（待 Lead/用户决定是否新候选 C+5）；**不重打 C+4、不发布**；C+4 archive 未动；C+3 冻结/C+2 未动；R20 HOLD；**Linux clean VM/final pending**（verify task-48）；Windows clean VM 4/4、audit 24/24、29FI 28/1、readiness c3 4/24 / C+4 4/24 仍为限定已验记录（不改变不验收结论）。
- **IR-44 [P2] 文档一致性（非产品/非阻断）**：P22 发现 Gate 残留/D175 横幅/设计 README GAP 索引/review F-05+BOMB §6；**Lead 修设计侧（D176 `629920c1`；P22 `2223913e`）**；**docs 线修 manual/README/HTML 的 D175/D176 横幅、GAP 01..33、IR-43 说明**（第 18 章/README §14/17 章注/教程 §7.2+维护注/15 章/14 章）；不改设计规范正文/共享状态/OQ/AGENTS/HANDOFF/manifest；审查报告仅历史；修复后 independent 复检关闭；**不阻断 C+4 Linux/final 本身，但 C+4 验收仍受 IR-43 阻断**。
- **v29**：44 发现/CLOSED_BY_REVIEW 27/CWL 1/FIXED 4/PARTIAL 4/OPEN 8（P0 4：IR-01/02/03/43；P1 0；P2 4：IR-28/29/35/38）；IR-42/IR-41 CLOSED；FI-FIND-05 关闭；R22 clean 收口（CI `51517506048` success+回填 `fee5bfc9`）；**R23 授权修复 IR-43（未启动/未完成/不进 C+4）**；R20 HOLD；C+3 冻结；C+2 未动；发布冻结；无 Release/dev-latest；F-03/F-02 OPEN；F-04 CWL；Gate-L 未过；1.0 未完成；P0 不 waiver；L2；GL-05/06/07 未关闭。
- **D175/D176/审查报告**：D175 恢复（17:17）；D176 接受主线审计；**GAP 编号当前 01..33**（含 32a/32b；27 已删除；优化项撤销后不新增；历史见 19/review）；审查报告已按 D174 标历史（Lead）；**不把已删除优化项列为当前要求**。
- **HTML/证据（D176 时点）**：**319,864/`f84b4e17…`@18:38:36**（md 143,519 B）；归档当时 10 份 HTML + README/SHA256SUMS（MATCH）；示例 34/34、教程 19/19、片段 33/33（`-d176` 快照）；GL-07 仍 0 fail/2 warn/5 info（R-03/binary_stale）+BI 0 fail/1 warn/3 info（R-11）。
- **仍待**：**R23 修复 IR-43 → 重建/复评 C+4 或新候选（Lead/用户处置）**；verify Linux clean VM/final；IR-44 已由 P22b 复检关闭（CLOSED_BY_REVIEW；残留 2 项非阻断）；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02；C+3 冻结/发布口径；**不写 C+4 已验收/已通过/release-ready/已关闭/已发布、GL-05/06/07 关闭、29/29、R20 clean、优化为当前要求**。

### D177/v30（task-55；2026-12-24 18:5x；**D177 时点；当前见 D178/v32**）

- **R23 收口**：`304ff0ab`（B6-R23/40；仅 `check.rs`+`borrow_soundness.rs`；无其它 crates/Cargo/CI/C+4/C+3/C+2）；门 **912.5s/1797/0/6/146+QEMU 8/8**；CI **`51559858554` success**（4 job；仅 ci；release 未触发）；回填 **`dfe2f010`**（docs-only）；**IR-43 → CLOSED_BY_REVIEW（P0；P22c `7086ab0e`）**：C1–C3 拒（exit1）、**L1 拒（exit1；正确保守拒，非 FP）**、A/B 对照、R-12 11/11、测试落库、范围仅 2 文件；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；不宣称全部条件/循环/GAP-03 关闭（3+ 候选/嵌套字段条件 push/条件 push+R18/动态下标混合未穷举；R1 静态回退非直线块仍可能 FP）。
- **L1 事实修正（P22c/task-55）**：此前 manual 14/18 把 **L1 循环单候选**写作“FP”有误；**L1 = Man exit1 `E-BORROW-CONFLICT`，与 rustc E0499 一致 → 正确保守拒，非 FP**；**C1–C3 才是 FN**（R23 已修，修复后拒）；已修正 manual 14/18、README §14/§15、教程 §7.2/维护注、15/17 章、本页/plan/sync/gl-06/gl-07/c4 sync（不新开 IR）。
- **verify `f84899ee`（C+4 final 证据）**：**Linux clean VM PASS 43/0/1**（QEMU TCG/Ubuntu 24.04.5；phase1 staging→phase2 `-nic none` 离线；tar/deb/install.sh/零残留/SBOM/C+4 sums/doctor 0/0/manifest `7539ff37`/`lanc new hello`；rpm NOTE/ENV；E03 build NOTE；`verify-c4-linux-2026-12-24.*`；raw `Man大文件\c4-linux-results\`）；**IR-43 独立复现**（C+4 pinned portable `377eba05…`：C1–C3 rc=0 UNSOUND_FN；L1 rc=1 E-BORROW-CONFLICT 正确拒；rustc C1–C3 E0506、L1 E0499+E0506；`verify-ir43-repro-2026-12-24.*`）；Windows 4/4；audit 24/24；R22 CI success+回填 `fee5bfc9`；29FI 28/1；readiness c3 4/24、C+4 独立 4/24；`verify-c4-final-2026-12-24.*`。
- **C+4 最终口径**：**证据齐，但 pinned `7539ff37` 仍含旧 IR-43（R22 代码）→ 冻结/不可验收/非 release-ready/不可关闭/不重打/不发布/final DEFERRED；R23/R24 不进 C+4；C+5 待用户决定（未定）；P0 不 waiver**；不写 C+4 已验收/已通过/已关闭/已发布。
- **R24（扩展回归；不进 C+4）**：`eb2fd0d2` 已提交（仅测试+文档；无核心代码改动；`conditional_multi_candidate_vec_push_extended_coverage` 7 拒+3 允；`borrow_soundness` 65→66；总测试 1797→1798）；门 **`818.1s/1798/0/6/146+QEMU 8/8` 通过（18:14:41–18:28:20）**；**CI/回填 `97328c74` 已完成**；不修 IR-43；不是新候选；不进 C+4；**不写 R24 已修/已验收/R24 CI 已过**。
- **v30**：44 发现/CLOSED_BY_REVIEW 28/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38）；IR-42/IR-41/IR-43/IR-44 CLOSED；R22 clean 收口；R23 clean 收口；R24 门过/CI 待回填；C+4 冻结/DEFERRED；R20 HOLD；C+3 冻结/C+2 未动；发布冻结；无 Release/dev-latest；F-03/F-02 OPEN；F-04 CWL；GAP-03/GL-11c/GAP-07/25 OPEN；Gate-L 未过；1.0 未完成；P0 不 waiver；L2；GL-05/06/07 未关闭。
- **HTML/证据（D177 时点）**：**319,864/`f84b4e17…`@18:38:36**（md 143,519 B@18:38:35）；归档当时 **10 份 HTML** + README/SHA256SUMS（MATCH）；示例 34/34、教程 19/19、片段 33/33（`-d177` 快照）；GL-07 仍 0 fail/2 warn/5 info（R-03/binary_stale）+BI 0 fail/1 warn/3 info（R-11）。
- **仍待/请求**：**R24 CI/回填**；**C+5 待 Lead/用户决定**（C+4 冻结/DEFERRED）；verify/independent/Lead 对 C+4 final 证据复核；R-03/R-11；binary_stale（重建后复跑）；R-05/R-09；IR-28/29/35/38；F-03/F-02；C+3 冻结/发布口径；**不写 R24 已修/已验收/CI 已过、C+4 已验收/已发布/C+5 已定、GL-05/06/07 关闭、29/29、R20 clean、优化为当前要求**。

### D178/v32（task-59；2026-12-24 20:1x）

- **R25/R26/IR-45**：R25 `57e69437`（部分修复；`mandatory_blocks` + 非必经块字段/Vec/聚合移动“旧目标∪RHS”候选；A/B/G1–G5 9/9 拒；测试 8 拒+4 允；N5/N5a/N5b/N5c 仍 FN；门 848.2s/1799；CI `51573236079` success+回填 `1eac7c22`）；R26 `f646277b`（N5 族修复；4/4 拒；测试 4 拒+4 允；borrow 68/68；总 1800；门 829.1s/1800/0/6/146+QEMU 8/8；CI `51578632026` success+回填 `d8a5bb22`；**R26 clean；B6 26/40**）；**P24 `ba71e6aa` → IR-45 CLOSED_BY_REVIEW（P0；fix=R25+R26）**；verify `cb409986`（N5 4/4 拒、R25 9/9、13 对照、R24 回归、R-12 11/11、R26 68/68、Rust N5 4/4 E0506）。
- **R24 基线更正**：R24 FN 7 类（A b3、B b3、G1 d3、G2 y1、G3 x、G4 z、G5 z；A c3/G3 g 在 R24 已拒）；R25 报告/commit 原“9 类/10+5”为历史文案（P23/D177 更正）；R24 回填“IR-43 待复核”为 P22c 前历史文案；历史保留、不改写。
- **D178/C+4**：用户选 A **暂不做 C+5**；**C+4 冻结留档（不验收/不重打/不发布/final DEFERRED）**；主线继续 R26–R40；**下一内部候选等 B6 40/40 或 Gate-L**；C+4 pinned `7539ff37` 含旧 IR-43/IR-45、不含 R23–R26；C+3/C+2 不动；29FI 28/1；readiness 4/24；E03 PARTIAL；rpm/E03 NOTE；无 Release/dev-latest；不写 C+4 已验收/已发布/C+5 已定。
- **v32 / R27**：45/CLOSED 29/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38）；GAP-03/GL-11c/GAP-07/25 OPEN；R20 HOLD；**R27/IR-46 已收口（D182/v34）**；R27–R40 余 14 轮；不发布/P0 不 waiver/L2；GL-05/06/07 未关闭。
- **HTML/证据（D178 时点）**：**320,483/`a847bc45…`@20:10:55**（md 144,172 B@20:10:54）；归档当时 **11 份 HTML** + README/SHA256SUMS（MATCH）；示例 34/34、教程 19/19、片段 33/33（`-d178` 快照）；GL-07 0 fail/2 warn/5 info（R-03/binary_stale）；当前见 D179/D180 节+BI 0 fail/1 warn/3 info（R-11）。
- **仍待**：R27–R40；下一内部候选（B6 40/40 或 Gate-L 后）；verify/independent 复核；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02；**不写 R27 结果/已修/已验收、C+4 已验收/已发布、C+5 已定、29/29、R20 clean、GAP-03 关闭**。

### D179/D180（task-61；2026-12-24 20:1x）

- **D179**：当前范围=**语言设计清单+编辑器开发清单**；**Pure 保留 1.0/BOMB、慢速开发（D183）**（不启动/不排期/不作为当前交付/验收；不删除设计/1.0；BOMB/1.0 全清单暂不修改；恢复需用户明确）；Gate-L→Gate-E 不变；编辑器纳入范围但 Gate-L 未过不写实现；其他线暂缓；1.0 未完成、发布冻结。
- **D180**：语言+编辑器更新统一“**先卸载旧版，再安装新版**”；禁止覆盖安装/新旧混放；保留用户工程/配置；旧卸载失败中止；deb/rpm/tar/Windows Inno 各自路径；编辑器与语言各自更新；**GAP-35 待实现/OPEN；当前安装器尚未改造；不写更新已实现/已支持/已验收**；手动做法见第 14 章 §14.8、第 17 章 §17.4、README §17。
- **C+4**：冻结留档/不发布/final DEFERRED；D178 用户选 A 暂不做 C+5；R23–R26 不进 C+4；C+4 不涉及对外更新；C+3/C+2 不动；29FI 28/1；readiness 4/24；E03 PARTIAL；rpm/E03 NOTE。
- **R27/IR-46**：另行同步（**本轮不写 R27/IR-46 结论**）；Lead 另同步 v33/AGENTS/HANDOFF/manifest/Gate/BOMB；不发布/P0 不 waiver/L2；GL-05/06/07 未关闭。
- **HTML/证据（D179/D180 时点）**：**322,076/`fecc39f1…`@20:48:12**（md 145,613 B@20:48:12）；归档当时 **12 份 HTML** + README/SHA256SUMS（MATCH）；示例 34/34、教程 19/19、片段 33/33（`-d180` 快照）；GL-07 0 fail/2 warn/5 info（R-03/binary_stale）+BI 0 fail/1 warn/3 info（R-11）。

### D182/v34（task-65；2026-12-24 21:0x）

- **R27 `a45b1880` 收口**：IR-46 修复（`check.rs`+`borrow_soundness.rs`；+197/-47；`ref_candidates` + 创建期多基；M0/M1/M1b/M2/M3 5/5 拒；`borrow_soundness` 69/69；总 1801）；门 905.9s/1801/0/6/146+QEMU 8/8；CI `51585696897` success+回填 `7b9f5275`；**R27 clean（B6 27/40）**；**IR-46 → CLOSED_BY_REVIEW（P0；P25 `4147f146`；verify `9c0c12e6`+`6f808132`；task-64 最终 `acf35049`）**；GAP-03/GL-11c/GAP-07/25 OPEN；不宣称全部引用重赋值/GAP-03 关闭。
- **R27 测试/报告更正（非产品；不新开 IR；历史保留）**：测试实际 **6 拒+5 允（11 例）**，非“9 拒+4 允”；**M1c 不在测试内**（R26/Rust 允→R27 保守拒，保守 FP）；**q 活跃重赋 `r=&mut w`**：R26/R27 拒、**Rust 允**（报告“rustc 亦拒”不准确）；M0/M1/M1b/M2/M3 修复有效。
- **v34**：46/CLOSED 30/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38）；P0 8（5 闭含 IR-46）；B6 27/40；**R28/IR-47 已收口（D188/v36；IR-47 CLOSED_BY_REVIEW；R28 clean；P26 更正）**；**R27 遗留 Gate/17/21 WIP 由 Lead 同步**；R20 HOLD；C+3 冻结/C+2 未动；发布冻结；无 Release/dev-latest；P0 不 waiver；L2；GL-05/06/07 未关闭。
- **C+4/D178/D179/D180**：C+4 冻结留档/不发布/final DEFERRED；pinned `7539ff37` 含旧 IR-43/IR-45/IR-46/IR-47、**不含 R23–R28**；R23–R28 不进 C+4；D178 C+5=A；D179/D180/GAP-35 不变（未实现/未验收）；C+3/C+2 不动；29FI 28/1；readiness 4/24；E03 PARTIAL。
- **HTML/证据**：当前 **324,899/`fe49d4d0…`@20:54:55**（md 147,957 B@20:54:55）；归档 **13 份 HTML** + README/SHA256SUMS（MATCH）；示例 34/34、教程 19/19、片段 33/33（`-d182` 快照）；GL-07 0 fail/2 warn/5 info（R-03/binary_stale）+BI 0 fail/1 warn/3 info（R-11）。
- **仍待/不写**：R28–R40；R27 遗留 Gate/17/21 WIP（Lead）；C+4 冻结/DEFERRED；下一内部候选（B6 40/40 或 Gate-L 后）；D180/GAP-35（repair task-62 待）；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02；**不写 R28 结果/已修/已验收、C+4 已验收/已发布、C+5 已定、更新已实现、29/29、R20 clean、GAP-03 关闭**。

### D183/D184r（task-66；2026-12-24 21:1x）

- **D183**：**Pure 不永久移除**、**保留 1.0/BOMB-01 全清单**、**慢速开发**（低优先级、不抢语言+编辑器主线）；当前主攻仍=语言设计清单+编辑器开发清单；其他非语言/编辑器线仍暂缓；Gate-L→Gate-E→Gate-S 不变；Gate-S 前不写实现；**旧问法已废止**；BOMB/1.0 全清单（D171 A）不变；1.0 未完成、不发布。
- **D184/D184r**：仅低采用率时**条件性**考虑白帽/安全测试转向（当前未实施、不是当前定位、不自动转向、需用户批准、不新增 Gate、不改变当前通用 Pure/1.0/BOMB）；**转向时扫描、渗透测试、CTF、逆向工程等应做**；**仅明确不做 DDoS/CC（及 DoS）等直接拒绝服务攻击工具/攻击服务**；不做未授权攻击/攻击型黑产/破坏性投放；合法授权/隔离实验/靶场/合规伦理；具体工具清单/优先度届时确认；不写“已支持白帽/已纳入 1.0/已计划攻击工具/不做扫描渗透”；不写攻击工具操作细节/教程。
- **C+4/D178/D179/D180**：C+4 冻结留档/不发布/final DEFERRED（含旧 IR-43/IR-45/IR-46/IR-47；不含 R23–R28；D178 C+5=A）；D179/D180 更新安装/GAP-35 保留（未实现/未验收）；C+3/C+2 不动；29FI 28/1；readiness 4/24；E03 PARTIAL；rpm/E03 NOTE。
- **R28/IR-47**：另行同步（**本轮不写 R28/IR-47 结论**）；R27 clean（B6 27/40）；R27 遗留 Gate/17/21 WIP 由 Lead 同步；不发布/P0 不 waiver/L2；GL-05/06/07 未关闭。
- **HTML/证据**：当前 **326,565/`4b3efa5d…`@21:14:50**（md 149,499 B@21:14:35）；归档 **14 份 HTML** + README/SHA256SUMS（MATCH）；示例 34/34、教程 19/19、片段 33/33（`-d184` 快照）；GL-07 0 fail/2 warn/5 info（R-03/binary_stale）+BI 0 fail/1 warn/3 info（R-11）。

### D185/D186（task-67；2026-12-24 21:3x）

- **D185**：**白帽/安全工具并入 Pure 统一系统、作为可选组件**（默认不安装；安装时可选、默认不勾；可后加/可卸；**不做独立白帽 OS**；不进入 TCB/默认启动/默认网络）；默认系统=日常/办公/通用桌面；扫描/渗透/CTF/逆向/审计取证/漏洞研究/PoC/授权凭据测试/隔离靶场等（清单/优先度待定）；**仅不做 DDoS/CC/DoS 直接拒绝服务攻击工具/服务**；不做未授权攻击/攻击型黑产/破坏性投放；合法授权/隔离/合规。
- **D186（用户选 A）**：可选白帽组件**不列入 1.0/BOMB-01 必须交付、不作为阻塞项**；**BOMB/1.0 全清单不变**；**白帽工具待 Pure 系统开发阶段（Gate-S 及之后）再写**；当前不设计/不实现/不排期；1.0/BOMB 当前不含白帽工具 Must；未来若纳入需用户明确再改；不写“1.0/BOMB 已含白帽/已排期/已实现/已支持白帽/不做扫描渗透/已计划攻击工具”；不写攻击工具操作细节/教程。
- **D186 动机（`de091a15`）**：用户 Kali 经历——工具好用但 Linux 不适合日常；并入 Pure 可选组件以弥补日常短板；**不是做“另一个 Kali”**；日常可用性优先；工具来源可混合（Man 原生/隔离 Linux VM·PCK/兼容层，待系统开发时评估）；默认不装/不进 TCB；不宣称“已支持白帽/已包含 Kali 工具/已纳入 1.0/BOMB”。
- - **B7 批次重启（21:5x）**：用户「清除待发送目标→重新开 40 轮从 R1 跑」——B6 中止于 R28/40（历史保留）；新批 B7 R1–R40（现 20/40=50%；R19 WIP） 启动（R19 收口（`aa2cdc55`；CI `51700005618` success+回填 `6ae72c4c`；IR-63 OPEN/P0；未独立复核；P28 已复核（R19 部分修复；IR-63 保持 OPEN；YD 残留 FN；v42 不变、不给 v42）；verify task-75 待）；R20 WIP 未审（`check.rs`+`borrow_soundness.rs`；必做 YD；不写 R20+））；另行同步（**本轮不写 B7/R28/IR-47 结论**）。
- **C+4/D178**：C+4 冻结留档/不发布/final DEFERRED（含旧 IR-43/IR-45/IR-46/IR-47；不含 R23–R28；D178 C+5=A）；D179/D180 更新安装/GAP-35 保留；C+3/C+2 不动；29FI 28/1；readiness 4/24；E03 PARTIAL；rpm/E03 NOTE；不发布/P0 不 waiver/L2；GL-05/06/07 未关闭。
- **HTML/证据**：当前 **330,796/`ccd964af…`@21:37:30**（md 153,192 B@21:37:30）；归档 **15 份 HTML** + README/SHA256SUMS（MATCH）；示例 34/34、教程 19/19、片段 33/33（`-d186` 快照）；GL-07 0 fail/2 warn/5 info（R-03/binary_stale）+BI 0 fail/1 warn/3 info（R-11）。

### D188/v36（task-70；2026-12-24 21:3x）

- **R28 clean + IR-47 → CLOSED_BY_REVIEW（P0；fix=R28 `110b9d2b`；P26 `80d14220`；**verify task-69 最终 `cbe92808`+措辞补充 `bc8be7b6`（D188 `08779060` 对齐）**）**：R27 基线 FN 8 例（R1 写 x；Q4b 写 x/else y；R2b 写 x；R3b 写 else y；R5b/R6 写 x；Q5b 写 else y）+ 额外 2 例 → R28 10/10 拒（Rust 8/8 E0506+4 rc0）；Q4b q only/q 死后允；R23–R27 回归、R-12 11/11；R28 范围 2 文件（`check.rs`+`borrow_soundness.rs`；+263/-1）；R28 测试 **7 拒+3 允**；`borrow_soundness` 70/70；总 1802；门 834.9s/1802/0/6/146+QEMU 8/8+TOTAL 34/0；CI `51592276033` success（4 job）+回填 `2876e8a7`；**R28 clean**；**R28 不进 C+4**。
- **P26 更正（非阻断；不新开 IR；历史保留）**：R1 旧 z（带 q）R27 拒/R28 允/Rust 带 q E0506 拒（无 q 三者允）→ R28 语义安全但与 rustc 带 q 不一致（宽松方向）；**不能断言 R27 旧 z 为 rustc FP**；Q5b/条件元素旧 z 三者均拒（对齐）；Q4b else y 补测 R27=0→R28=1（不在测试内）；R28 测试 7+3 准确；IR-47 核心 P0 修复有效。
- **v36**：47/CLOSED 46/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38）；P0 总 9（6 闭含 IR-47）；P1 12；P2 26（17/2/3/4）；31+1+4+4+7=47；IR-39/40/41/42/44/45/46/47 CLOSED；29FI 28/1；readiness 4/24；C+4 独立 4/24；R20 HOLD；C+3/C+2 不变；F-03/F-02 OPEN；F-04 CWL；发布冻结；无 Release/dev-latest；P0 不 waiver；L2；GL-05/06/07 未关闭；Gate-L NOT PASSED；1.0 未完成。
- **B6→B7**：B6 中止于 R28/40（历史保留；R29–R40(B6) 未启）；B7 R1–R18 已完成（20/40=50%；R19 WIP）；**B7 R19 WIP（D188 时点；后已完成 R1–R18）**；**不写 B7 R19+ 结果**；B7 R19+ 另行同步、复核另派。
- **C+4/D178/D185–D186**：C+4 冻结留档/不发布/final DEFERRED；pinned `7539ff37` 含旧 IR-43/IR-45/IR-46/IR-47、**不含 R23–R28**；**R23–R28 不进 C+4**；下一内部候选等 B7 40/40 或 Gate-L；D178 C+5=A；D185/D186/D183/D184r、D179/D180/GAP-35 保留；C+3/C+2 不动。
- **HTML/证据**：当前 **330,796/`ccd964af…`@21:37:30**（md 153,192 B@21:37:30）；归档 **15 份 HTML** + README/SHA256SUMS（MATCH）；示例 34/34、教程 19/19、片段 33/33（`-d188` 快照）；GL-07 0 fail/2 warn/5 info（R-03/binary_stale）+BI 0 fail/1 warn/3 info（R-11）。
- **不写/仍待**：不写 B7 R19+ 结果；C+4 已验收/已发布；C+5 已定；白帽已实施；更新已实现；29/29；R20 clean；GAP-03 关闭。仍待：**verify task-69 最终 `cbe92808`+措辞补充 `bc8be7b6`（D188 `08779060` 对齐）**；B7 R19+ 复核另派；D180/GAP-35（repair task-62 待）；C+4 冻结/DEFERRED；下一内部候选；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02；C+3 冻结/发布口径。

### D189→D190/P27/v42（task-73；2026-12-25 08:5x）

- **B7 R1–R18（20/40=50%；P27 已复核通过；verify task-72 待）**：已提交/门/CI/回填；R5/R6/R9 无新 P0；其余 15 轮 = P0 候选 **IR-48..62 → CLOSED_BY_REVIEW（P0；15/15；P27 `b4dd78e5`）**（R1=48、R2=49、R3=50、R4=51、R7=52、R8=53、R10=54、R11=55、R12=56、R13=57、R14=58、R15=59、R16=60、R17=61、R18=62）；P27 已复核关闭；verify task-72 待；**均未复核/未关闭；P0 不 waiver**；R18 `9cc3add2`；门 786.7s/1820/0/6/146+QEMU 8/8；CI `51694150486` success（4 job）+回填 `79509520`；`borrow_soundness` 88/88；总 1820。
- **v42**：67/CLOSED 46/OPEN 12（P0 8：IR-01/02/03/63/64/65/66/67；P2 4；P1 0）；P0 总 29（21 闭 + 8 开）；P1 12；P2 26（17/2/3/4）；46+1+4+4+12=67；`independent_commit=b4dd78e5`；verify 待；IR-39/40/41/42/44/45/46/47 CLOSED；29FI 28/1；readiness 4/24；C+4 独立 4/24；R20 HOLD；C+3/C+2 不变；F-03/F-02 OPEN；F-04 CWL；**GAP-03/GL-11c/GAP-07/25 仍 OPEN；B7 轮次≠GAP-03/Gate-L 完成；Gate-L NOT PASSED；1.0 未完成**。
- **B6→B7**：B6 中止 R28/40（历史保留；R29–R40(B6) 未启）；B7 R1–R18 收口 20/40=50%；**B7 R19 WIP（lock 08:41；cargo 08:49；未审；不写 B7 R19+ 结果）**；余 18 轮；P27 已复核关闭；verify task-72 待；R28 clean/IR-47 CLOSED/v36。
- **C+4/D178/D185–D186**：C+4 冻结留档/不发布/final DEFERRED；pinned `7539ff37` 含旧 IR-43/IR-45/IR-46/IR-47、**不含 R23–R28/B7 R1–R19**；**R23–R28/B7 R1–R19 不进 C+4**；下一内部候选等 B7 40/40 或 Gate-L；D178 C+5=A；D185/D186/D183/D184r、D179/D180/GAP-35 保留；C+3/C+2 不动；不发布/P0 不 waiver/L2；GL-05/06/07 未关闭。
- **HTML/证据**：当前 **334,243/`7af8e3d7…`@09:00:19**（md 156,314 B@09:00:14）；归档 **16 份 HTML** + README/SHA256SUMS（MATCH）；示例 34/34、教程 19/19、片段 33/33（`-d189` 快照）；GL-07 0 fail/2 warn/5 info（R-03/binary_stale）+BI 0 fail/1 warn/3 info（R-11）。
- **不写/仍待**：不写 B7 R19+ 结果；15 个 P0 已关闭/已复核；B7 轮次=GAP-03/Gate-L 完成；C+4 已验收/已发布；C+5 已定；白帽已实施；更新已实现；29/29；R20 clean；GAP-03 关闭。仍待：P27 已独立复核关闭；verify task-72 待；B7 R19+；D180/GAP-35（repair task-62 待）；C+4 冻结/DEFERRED；下一内部候选；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02；C+3 冻结/发布口径。

### D191/D197：R19 收口 / IR-63 OPEN / v42 + D193–D198（task-76；2026-12-25 下午）

- **R19 收口**：`aa2cdc55`；门 1144.4s/1821/0/6/146+QEMU 8/8；CI `51700005618` success（4 job）+回填 `6ae72c4c`；`borrow_soundness` 89/89；总 1821；`checks` 406；新测试 3 拒+3 允；**IR-63 OPEN/P0**（动态下标 `&mut *vec_get(v, i)` 重借用未挂容器事实；未关闭；**P28 `92502d10` 已复核：R19 部分修复；**IR-63 保持 OPEN（YD 残留 FN）**；v42 不变、不给 v42；verify task-75 待**）
- **v42**：67/CLOSED 46/OPEN 12（P0 8：IR-01/02/03/63/64/65/66/67；P2 4；P1 0；P0 29/21 闭）；P1 12；P2 26；46+1+4+4+12=67；IR-39/40/41/42/44/45/46/47/48..62 CLOSED；IR-63 OPEN；IR-64 OPEN；verify task-75/72 待；29FI 28/1；readiness 4/24；C+4 独立 4/24；R20 HOLD；C+3/C+2 不变；F-03/F-02 OPEN；F-04 CWL；**GAP-03/GL-11c/GAP-07/25 仍 OPEN；B7 轮次≠GAP-03/Gate-L 完成**。
- **B7 23/40=57.5%**；R1–R18 收口（P27 `b4dd78e5`；verify task-72 待）；B6 中止 R28/40；**R20 WIP 未审（`check.rs`+`borrow_soundness.rs`；必做 YD；不写 R20+）**；D197 恢复 R20–R40；余 18 轮；P28 已复核（R19 部分修复；IR-63 保持 OPEN；YD 残留 FN；v42 不变、不给 v42）；verify task-75 待。
- **D193–D198（设计口径/未实现/未冻结）**：Pure+Windows 双启动双模式（不额外限制 Windows 模式网游；Pure 原生网游仅厂商接口/20 章）；Ethernet/WiFi/蓝牙列入 1.0 Must（有限 HCL；BOMB-DRV5/UI8/SYS2 网络）；2D Canvas/软件基线必做、GPU U4 可选、60fps 不承诺所有硬件；设计 26/27 v0.1（`7ceef88`/`576576b`；评审/冻结待安排）；芯片提案待用户审；D197 清单审计（`checklist-audit-2026-12-25.md`）/其他 AI 全部恢复；不宣称已支持/已实现/已冻结。
- **C+4/D178/D185–D186**：C+4 冻结（含旧 IR-43/IR-45/IR-46/IR-47；不含 R23–R28/B7 R1–R19；D178 C+5=A）；D185/D186、D183/D184r、D179/D180/GAP-35 保留；C+3/C+2 不动；不发布/P0 不 waiver/L2；GL-05/06/07 未关闭。
- **HTML/证据**：见 README §23.3；`-d197` 仅快照：示例 34/34、教程 19/19、片段 33/33；归档 17 份 HTML + README/SHA256SUMS（MATCH）；GL-07 0 fail/2 warn/5 info + BI 0 fail/1 warn/3 info。
- **不写/仍待**：不写 R19 已复核/已关闭；IR-63 已关闭；R20+ 结果；C+4 已验收/C+5 已定/白帽已实施/更新已实现/29/29；D193–D198 已实现/已支持/已冻结。仍待：P28/verify；R20+；D180/GAP-35（repair task-62 待）；C+4 冻结/DEFERRED；设计 26/27 评审/冻结；D196 芯片清单；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02。

### D198/P28（task-76；2026-12-25 12:0x）

- **P28 `92502d10`：IR-63 保持 OPEN [P0]；不给 v42；v42 67/CLOSED 46/OPEN 12 不变**；R19 部分修复/未 clean/未关闭；**YD 残留 FN**（R18/R19 允 vs Rust E0506/R1 K4/R19 YC 拒；R19“YD 安全顺序写”不成立、需更正；`allow4` 仅 R19 行为；YD 未入 R19 测试 3+3）；**R20 必做 YD**；**verify task-75 `f9cf3a64` 对齐**：R18 FN 3（YA/YB/YC）+YD2 → R19 3/3+YD2 拒；**YD（const idx 0）R18/R19 均允=残留 FN**（Rust E0506；R1 K4 拒；YC 拒）；YL/YM/YN 允；Rust 9=6 拒+3 允；R-12 11/11；B7 R1–R18 54/54 on R19；borrow 89/总 1821；R19 范围 2 文件（`check.rs`+`borrow_soundness.rs`；+136/-2）；verify 不代签；**IR-63 保持 OPEN；不给 v42；v42 不变；R20 必做 YD**。 R20 WIP 未审（不写 R20+）；D193–D198；C+4 冻结/C+5=A；D185/D186；D180/GAP-35；不发布/P0 不 waiver/L2。

### D199：R20/IR-64/v42 + R19 YD 修复 + D180 `1f793719`（task-79；2026-12-25 下午）

- **R20 收口**：`e59bfca9`；门 991.7s/1822/0/6/146+QEMU 8/8；R20 CI **`51723172241` success（12:28）**；R20 backfill `cfa85843` 已落；IR-64 复核通过（P29）；R20 未 clean/未复核关闭；B7 23/40=57.5%；R21–R24 待（未到齐；不写 R21+）（**不写 R21+**）。
- **IR-64 OPEN/P0**（`&mut` 容器参数元素借用漏挂容器事实；IR-64 真新 FN F1/F3/F4/G4/G6/G7/G8；G5 回归非新 FN；YD 属 IR-63；10 拒+5 允（含 G5+YD×3；G7 补测拒、不在测试）；borrow 90/总 1822；R-12 11/11；未关闭/未复核）；**IR-63 保持 OPEN**（R19 部分修复；R20 补 YD；R19/IR-64 复核通过（P29）；R20 未 clean/未复核关闭；P29 复核通过（IR-64 未关闭）；R20 backfill `cfa85843` 已落；R21–R24 待）。
- **v42**：67/CLOSED 46/OPEN 12（P0 8：IR-01/02/03/63/64/65/66/67；P2 4；P1 0；P0 29/21 闭）；P1 12；P2 26；46+1+4+4+12=67；IR-39/40/41/42/44/45/46/47/48..62 CLOSED；IR-63/64/65/66/67 OPEN；verify task-78 待；29FI 28/1；readiness 4/24；C+4 独立 4/24；R20 HOLD；C+3/C+2 不变；F-03/F-02 OPEN；F-04 CWL；**GAP-03/GL-11c/GAP-07/25 仍 OPEN；B7 轮次≠GAP-03/Gate-L 完成**。
- **D180/task-62 `1f793719`**：语言侧安装器更新流程；Inno 105P/0F；tar 57/0·91/0；deb/rpm 53/0（包管理器事务）；**GAP-35 OPEN；clean VM 未跑；便携 zip 未改；语言侧 `1f793719` 已实现（D209）；clean VM/编辑器/独立复核未完成；便携 zip 代码已实现（task-88 `0a999265`+`58256df1`；本机 fixture 157/0、25/0、19/0；旧 F2P 58/99；独立 verify task-89 通过（`d89db2aa`）；真实 zip/clean VM/编辑器未验）；GAP-35 OPEN；不写已验收/已支持/已发布**；D193–D198 保留（设计 26/27 v0.1 未实现/未冻结）。
- **C+4/D178/D185–D186**：C+4 冻结（含旧 IR-43/IR-45/IR-46/IR-47；不含 R23–R28/B7 R1–R20；D178 C+5=A）；D185/D186、D183/D184r、D179/D180 保留；C+3/C+2 不动；不发布/P0 不 waiver/L2；GL-05/06/07 未关闭。
- **HTML/证据**：见 README §24.4；`-d199` 仅快照：示例 34/34、教程 19/19、片段 33/33；归档 18 份 HTML + README/SHA256SUMS（MATCH）；GL-07 0 fail/2 warn/5 info + BI 0 fail/1 warn/3 info。
- **不写/仍待**：不写 IR-63/64 已复核/已关闭；v42；R21+ 结果；R19/R20 已 clean；C+4 已验收/C+5 已定/更新已实现/白帽已实施/29/29；D193–D196 已实现/已冻结。仍待：R20 CI/回填；P29 复核通过（R19 YD+R20）；R20 backfill `cfa85843` 已落；R21–R24 待；R21–R24（到齐后批）；task-62 clean VM（GAP-35 OPEN）；C+4 冻结/DEFERRED；设计 26/27 评审/冻结；D196 芯片清单；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02。

### D200/P29 R20 更正（task-80；2026-12-25 12:3x）

- **R20 测试实际 10 拒+5 允**（非 9+5；含 G5+YD×3；G7 补测拒、不在测试）；**G5 回归非新 FN**（R18/R19/R20 均拒）；**IR-64 真新 FN=F1/F3/F4/G4/G6/G7/G8**；**YD 属 IR-63**；R19 YD 已修（R19=0→R20=1；R1 K4/YC R20=1；YL/YM/YN 允）；**IR-64 复核通过（P29；未关闭）**；**IR-63/IR-64/IR-65/IR-66/IR-67 保持 OPEN；不预判 v42**；**R20 CI `51723172241` success（12:28）**；**R20 backfill `cfa85843` 已落；R21–R24 待**；**R20 未 clean/未复核关闭**；**v42 不变**；R20 报告/verify 需更正 10+5/G5/G7（docs 已更正）；P29 未 commit；R21–R24 未到齐（不写 R21+）；D199/task-62、D193–D198、C+4 冻结/C+5=A、D185/D186 保留；不发布/P0 不 waiver/L2；不代签。

### D201：R21/R22/IR-65/IR-66/v42（task-81；2026-12-25 14:0x；R23–R24 未到前不提交）

- **R21 `52274c2c`/IR-65 OPEN/P0（未关闭）**：`&mut` 参数字段/嵌套容器写/替换漏挂元素借用事实；N3/M1/M4/M3 R20=0→R21=1；M5/M7/M10/M11 允；测试 4+4；borrow 91/1823；门 902.3s/1823/0/6/146+QEMU 8/8；CI `51727863991` success；回填已落（`78ec2668`）；R-12 11/11；R23–R28 回归。
- **R22 `f5dea3b0`/IR-66 OPEN/P0（未关闭）**：`match` 枚举 payload 移动取出的 `&mut` 绑定别名漏挂事实；Q2g/Q2k R21=0→R22=1；Q2b/Q2o 保持拒；4 允；测试 4+4（2 新 FN+2 回归）；borrow 92/1824；门 1088.0s/1824/0/6/146+QEMU 8/8；R22 CI `51735550568` R22 CI attempt1 `51735550568` P-18 偶发 failure；重跑 `78ec2668` run `51736958315` success（4/4；linux-full 绿）；回填 `97328c74`；R22 CI/回填完成；R22 未 clean/未独立复核；R-12 11/11；R23–R28 保持；r22_direct_* 6 探针一致。
- **R22 报告 Q2g/Q2j/Q2k 口径细化**：Q2g/Q2k 新 FN；Q2b/Q2o 回归；Q2j 额外探针（旧 FN，未入测试）；不新开 IR；报告/verify/docs 后续更正（docs 已注明）。
- **P29**：R21/R22 复核通过；未 commit；等 R23–R24；通过且 batch 到齐才关闭 IR-63/64/65/66；不预判 v42；R23 收口（IR-67 OPEN；未 clean/未复核）；R24 待（不写 R24+）。
- **v42**：67/CLOSED 46/OPEN 12（P0 7；P2 4；P0 29/21 闭）；46+1+4+4+12=67；IR-63/64/65/66/67 OPEN；B7 23/40=57.5%；GAP-03/GL-11c/GAP-07/25 仍 OPEN；B7 轮次≠GAP-03/Gate-L 完成。
- **保留**：D200（R20 10+5/G5 回归/G7 补测/IR-64 真新 FN 7/R20 CI `51723172241`+回填 `cfa85843`/R20 未 clean/未复核收口）；D199/task-62（D180 `1f793719`；GAP-35 OPEN）；D193–D198/设计 26/27；C+4 冻结（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R20；D178 C+5=A）；D185/D186、D183/D184r、D179/D180；C+3/C+2 不动；不发布/P0 不 waiver/L2；GL-05/06/07 未关闭。
- **HTML/证据**：见 README §25.3；`-d201` 仅快照：示例 34/34、教程 19/19、片段 33/33；归档 20 份 HTML + README/SHA256SUMS（MATCH）；GL-07 0 fail/2 warn/5 info + BI 0 fail/1 warn/3 info。
- **不写/仍待**：不写 IR-63/64/65/66 已复核/已关闭；v42；R23+ 结果；R19–R22 已 clean/已复核关闭；C+4 已验收/C+5 已定/更新已实现/白帽已实施/29/29；D193–D196 已实现/已冻结。仍待：R22 CI/回填；R23–R24（不写 R23+；到齐后批）；P29 commit；verify；task-62 clean VM（GAP-35 OPEN）；C+4 冻结/DEFERRED；设计 26/27 评审/冻结；D196 芯片清单；R-03/R-11；binary_stale；R-05/R-09；IR-28/29/35/38；F-03/F-02。

### D202 / verify `e7b5dd40`（task-81 WIP；2026-12-25 14:0x；仍不提交）

- R21/IR-65 真新 FN 4=N3/M1/M4/M3；额外 N6/N7 亦修；N5 R18/R19 允→R20/R21 拒；M5/M7/M10/M11 允；Rust 9 拒+3 允；M5 Rust E0502 vs 报告“rustc 允”更正；R22/IR-66 Q2g/Q2k 新；Q2b/Q2o 回归；Q2e/Q2p/Q2n/Q2 允；Q2j or-pattern Man 解析不支持（`|` E-PARSE-TOKEN）；Rust 4 拒+4 允；Q2o Rust E0506 vs 报告 E0502 更正；矩阵 45×R18–R22=225/225；R-12 11/11；B7 54/54；P29 R21/R22 复核通过（未 commit）；IR-63/64/65/66 保持 OPEN；v42；R22 CI `51735550568` R22 CI attempt1 `51735550568` P-18 偶发 failure；重跑 `78ec2668` run `51736958315` success（4/4；linux-full 绿）；回填 `97328c74`；R22 CI/回填完成；R22 未 clean/未独立复核；R23 收口（IR-67 OPEN；未 clean/未复核）；R24 待（不写 R24+）；不预判 v42；不写关闭/R23+；不发布/P0 不 waiver/L2。

### D206 恢复 / R22 CI 回填完成（task-81；2026-12-25 17:4x）

- R22 CI/回填完成：attempt1 `51735550568` P-18 偶发 failure；重跑 `78ec2668` run `51736958315` success（4/4；linux-full 绿）；回填 `97328c74`；R22 未 clean/未独立复核；R21 回填 `78ec2668`；R22 门 1088.0s/1824；IR-63/64/65/66/67 OPEN；v42；B7 23/40=57.5%；R23 收口（IR-67 OPEN；未 clean/未复核）；R24 待（不写 R24+）；verify `c3159d0f` 记录 attempt1（D206 后对齐）；不预判 v42；不发布/P0 不 waiver/L2。

### D208/D209（task-81 后续批；2026-12-25 18:0x；WIP 等 R23 CI/回填 + R24）

- R23 `2f5aae87`/IR-67 OPEN/P0（枚举 payload 聚合含 `&mut` 经 `match` 取出后别名事实丢失；R1f/R2c/R2d R22=0→R23=1；R2b 保持拒；R1b/R2e/R2f/R7 允；测试 4+4；borrow 93/1825；门 969.2s/1825/0/6/146+QEMU 8/8；CI `51768314744` success（4/4；仅 ci）；回填 `1866879a`/回填 `1866879a` 已完成；R23 未 clean/未独立复核；P29 复核通过未 commit）；v42 67/CLOSED 46/OPEN 12（P0 8：IR-01/02/03/63/64/65/66/67；P2 4；P0 29/21 闭）；IR-63/64/65/66/67 保持 OPEN；不预判 v43；B7 23/40=57.5%；R24 待（不写 R24+）；D208/D209：task-63 `202c1efe`/`db5c04d3` 干净树六套 PASS（Inno 104P/0F、inno-smoke 36/0、interrupt 31/0、tar 57/0、upgrade 91/0、deb/rpm 53/0；自复验非独立）；clean-env ENV_BLOCKED；D180 语言侧 `1f793719` 已实现（D209）；clean VM/编辑器/独立复核未完成；便携 zip 代码已实现（task-88 `0a999265`+`58256df1`；本机 fixture 157/0、25/0、19/0；旧 F2P 58/99；独立 verify task-89 通过（`d89db2aa`）；真实 zip/clean VM/编辑器未验）；GAP-35 OPEN；不写已验收/已支持/已发布；D208/D207/D206/D202/D201/D200/D199/task-62、D193–D198、C+4/C+5、D185/D186 保留；不发布/P0 不 waiver/L2。

### D210 / verify `ab50b797`（task-81 后续批 WIP；2026-12-25 18:3x）

- R23 真新 FN 3=R1f/R2c/R2d；R2b 回归；R9/R10 保持拒（R10 Rust rc0 隐式重借用，Man 保守）；R1b/R2e/R2f/R7 允；Rust 5 拒+5 允；矩阵 55×R18–R23=330/330；R-12 11/11；R23–R28 回归；B7 54/54；borrow 93/1825；R23 门 969.2s/1825；R23 CI `51768314744` success（4/4；仅 ci）；回填 `1866879a`；R23 CI/回填完成；R24 待；R23 未 clean/未复核；IR-63/64/65/66/67 OPEN/v42；不预判 v43；不发布/P0 不 waiver/L2。

## 24. task-84：D212/D213/D214 P29 收口 R19–R23；IR-63/64/65/66/67 → CLOSED_BY_REVIEW；v43 67/OPEN 7；R24–R28 另派 P30（2026-12-25 18:4x；WIP 等 R24–R28）

- **D214**：P29 `bfd6d234` 已落库（fast-forward）；`independent_commit`=P29；task-77 完成；**IR-63/64/65/66/67 → CLOSED_BY_REVIEW**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；B7 23/40=57.5%；R23 未 clean/未独立复核；不预判 v44；R24–R28 另派 P30（**R24 仅 `check.rs`+`borrow_soundness` WIP；未提交/无报告/未审**；不写 R24 结果/v44/R29+）。
- **D212/D213**：P29 收口 R19–R23；P29 独立复核 `bfd6d234`；verify task-78 `7190cbfe`（R19–R23；矩阵 330/330；R-12 11/11；B7 54/54）；R23 批 docs `fa028816` 为 v42 快照（HTML 344,296/`5556026d…`/归档 25）；本批更新 v43/P29 关闭/D214。
- **保留**：D208–D214、task-63 `202c1efe`/`db5c04d3`（干净树六套 PASS；自复验非独立）、**D180 语言侧 `1f793719` 已实现（D209）；clean VM/编辑器/独立复核未完成；便携 zip 代码已实现（task-88 `0a999265`+`58256df1`；本机 fixture 157/0、25/0、19/0；旧 F2P 58/99；独立 verify task-89 通过（`d89db2aa`）；真实 zip/clean VM/编辑器未验）；GAP-35 OPEN；不写已验收/已支持/已发布**；D207/D206/D202/D201/D200/D199/task-62、D193–D198/设计 26/27（未实现/未冻结）、C+4 冻结/DEFERRED（含旧 IR-43/45/46/47；不含 R23–R28/B7 R1–R20；C+5=A）、D185/D186、D183/D184r、D179/D180；不发布/P0 不 waiver/L2。
- **HTML/证据**：`-d214` 重跑（仅快照）：示例 34/34、教程 19/19、片段 33/33；GL-07 0 fail/2 warn/5 info + BI 0 fail/1 warn/3 info；归档 26 份 HTML + README/SHA256SUMS（MATCH）；HTML 见 README §27.4。
- **不写**：R24 候选关闭；v44；R29+ 结果（R24 未到）；R19–R23 clean；B7 轮次=GAP-03/Gate-L 完成；C+4 已验收/已发布；C+5 已定；白帽已实施；更新已验收/已支持/已发布（语言侧 `1f793719` 已实现仅按 D209）；29/29；GAP-03 关闭；D193–D196 已实现/已支持/已冻结；设计 26/27 已冻结；D196 芯片已确认。

### D215：P30（B7 R24–R29）（task-84；2026-12-26 16:0x；WIP）

- P30（B7 R24–R29）并行启动（D215）：R24 `b5a4e039`/IR-68 候选、R25 `d8245cf9`/IR-69 候选、R26 `f2c2bc48`/IR-70 候选、R27 `3ac30fc1`/IR-71 候选、R28 `16162997`/IR-72 候选（P0 候选；待 Lead 登记/P30 复核；未关闭）；R29 `8275d8d7` 为 R27/IR-71 近似修正（FP；不新增 IR；R30 残留 R1/P16；R30–R40 未跑）；测试各 4+4；borrow 94→99/总 1826→1831；门 982.7/819.1/865.8/974.5/939.2/906.3s；CI `51773760666`/`51778422827`/`51782728167`/`51788558705`/`51794124338`/`51799130362` success；回填 `ecf36a01`/`d3a95651`、`599c05a4`、`7a6c7436`、`ca367533`、`5e81e9d2`、`2acacf4b`；**B7 归档 29/40=72.5%（R30–R40 未跑）**；R24–R29 未 clean/未独立复核；**v43 不变（67/OPEN 7；P0 3；P2 4；closed 52；P0 29/26 闭）；不预判 v44**；P30 independent task-82/verify task-83 进行中；**B8 主线并行（R20 WIP 未审；不碰；B8 结果/候选不属本批）**；D208–D215、task-63、D180（语言侧 `1f793719` 已实现；clean VM/编辑器/独立复核未完成；便携 zip 代码已实现（task-88 `0a999265`+`58256df1`；本机 fixture 157/0、25/0、19/0；旧 F2P 58/99；独立 verify task-89 通过（`d89db2aa`）；真实 zip/clean VM/编辑器未验）；GAP-35 OPEN；不写已验收/已支持/已发布）、D207/D206/D202/D201/D200/D199/task-62、D193–D198、C+4/C+5、D185/D186 保留；不发布/P0 不 waiver/L2。

### task-87：D219/D220 P30 收口/v44 + B8/P31 + 教程 v0.3.2（2026-12-26 17:0x；WIP）

- task-87：D219/D220 恢复；P30 收口（IR-68..72 → CLOSED_BY_REVIEW；v44 72/OPEN 7（P0 3；P2 4）；closed 57（56+CWL 1）；P0 34/31 闭；B7 归档 29/40）；B8 22/40=55%（R22 收口；P31 时点 21/40）（R1–R21 收口；R21 `0215873d`/回填 `e53004f3`/门 859.8s/1852/CI `51921479878` success/borrow 120；R22–R40 恢复）；P31 = B8 R1–R21 复核/verify（独立 `39d51f37`/verify `8af31022` 复核通过；IR-73..77 候选 P0 待 Lead 登记/收口；v44 不变；R22+ 不入批；不预判 v45）；教程 v0.3.2（Lead `76e09be5`；`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头；附录 H；旧 v0.3.0/v0.3.1 作废）；HTML 254,082/`6f814e0a…`@16:32:30；归档 27；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）；D180 语言侧 `1f793719` 已实现（GAP-35 OPEN；不写已验收/已支持/已发布）；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。

### D221 P31 收口/v45（task-87；2026-12-26 17:5x）

- D221 P31 收口：B8 R1–R21；IR-73..77 → CLOSED_BY_REVIEW（P0；fix R1–R5）；v45 77/OPEN 7（P0 3；P2 4）；closed 62（61+CWL 1）；P0 39/36 闭；independent `39d51f37`/verify `8af31022`（3762/3762；R-12 11/11×21；borrow 100–120；Rust 54=29 拒+25 允；21/21 CI success；R8 rerun `51887151721`）；R21 S6→R22 `0b2b508c`（不入 P31；R22 回填 `0cc293a6`；P32 继续）；B7 归档 29/40；B8 22/40=55%（R22 收口；P31 时点 21/40）；P32=B8 R22–R31（另批；不预判 v46）；证据 `p31-closure-b8-r1-r21-v45-2026-12-26.md`；教程 v0.3.2（Lead `76e09be5`；HTML 254,082/`6f814e0a…`@16:32:30；归档 27；本批不改教程/桌面 HTML）；D180 语言侧 `1f793719` 已实现（GAP-35 OPEN；不写已验收/已支持/已发布）；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。

### task-87 后续：D223/D224（IR-78/v46 + R23/R24 + task-89/GAP-35）（2026-12-26 18:4x；WIP）

- D223/D224：IR-78 [P0] OPEN（R24 发现：`v: Vec<&mut T>` 元素字段接收者 `v[0].r.bump(p.b)` X1–X7 R21–R24 允 vs Rust 拒；R21 lowering 自动重借用对 Vec 元素字段未解析到元素根；P31 未覆盖 Vec 元素接收者（覆盖缺口记录；P31/v45 结论不变）；R25 预期修；不预判 v47）；v46 78/OPEN 8（P0 4：IR-01/02/03/78；P2 4；closed 62（61+CWL 1）；P0 40/36 闭）；R23 收口（`57fa1a0d`/回填 `14d14073`；门 884.0s/1854；CI `51931952350` success；borrow 122；B8 23/40=57.5%）；R24 WIP `61d953a9`（Vec 元素字段读后读根 FP；发现 IR-78；R25 残留；borrow 123/1855；门/回填在途（本批不写 R24 结果）；不写结果）；R25 WIP 预期修 IR-78+W1/W2/B4/D5；P32=B8 R22–R31（R22/R23 已复核；R24 复核中）；task-89 独立 verify 通过（`d89db2aa`：157/0、25/0、19/0；旧 F2P 58/99；manual 5/5）；GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/`6f814e0a…`/归档 27/27 MATCH；D180 语言侧 `1f793719` 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。

### task-87 后续：D225–D227（R24/R25 收口；IR-78 CLOSED；v47；R26 WIP）（2026-12-26 19:3x；WIP）

- D225–D227：R24 收口（61d953a9/d66a1d90；门 975.6s/1855；CI 51935210961 success；borrow 123；B8 24/40=60%；Vec 元素字段读后读根 FP；发现 IR-78）+ D226 更正（W1/W2/B4 Rust E0503 拒；R25 不改允）；R25 收口（bfcb0c29/回填 78a162c4；门 1059.0s/1856；CI 51937899340 success；borrow 124；l-mir/lower.rs+borrow；B8 25/40=62.5%）；IR-78 → CLOSED_BY_REVIEW [P0]（D227；X1–X7 改拒；X8 保持；Z11 保守；Z3/Z4 保守 FP→R26+；W1/W2/B4/D5 保持拒；无新 FN；verify 55b2040d 125/125；P32c 80b1e129；P31 覆盖缺口记录/P31/v45 不变）；v47 78/OPEN 7（P0 3：IR-01/02/03；P2 4；closed 63；P0 40/37 闭）；R26 WIP（不写结果）；R27–R31 待；P32=B8 R22–R31（R22–R25 已复核/verify）；不预判 v48；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。

### task-87 后续：D228（IR-79/v48；R26 WIP；P32）（2026-12-26 19:5x；WIP）

- D228：IR-79 [P0] OPEN（R26 发现数组元素接收者 FN：a[0].r.bump(p.b) X1/X2/X5/X6/X7 R25 允→R26 保守收口改拒；X3/X4 Rust 允但 R26 拒（保守 FP）；Z3/Z4 仍保守 FP→R27+；R27+ 根解析；R26 无其它新 P0；不预判 v49）；v48 79/OPEN 8（P0 4：IR-01/02/03/79；P2 4；closed 63；P0 41/37 闭）；R26 WIP 31282152（门运行中；不写结果；B8 25/40；R27–R31 待）；R25 收口 bfcb0c29/回填 78a162c4（门 1059.0s/1856；CI 51937899340 success；borrow 124；B8 25/40=62.5%）；R24 收口 61d953a9/回填 d66a1d90（门 975.6s/1855；CI 51935210961 success；borrow 123；B8 24/40）；IR-78 → CLOSED_BY_REVIEW [P0]（D227；verify 55b2040d；P32c 80b1e129；Z3/Z4 保守 FP→R26+；P31 覆盖缺口）；v47 78/OPEN 7（D227 时点）；P32=B8 R22–R31（R22–R25 已复核/verify；R26 复核待；R27–R31 待）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。

### task-87 后续：D229/D230（R26 收口；IR-79 CLOSED/v49；A10 更正；R27 WIP）（2026-12-26 20:0x；WIP）

- D229/D230：R26 收口（31282152/回填 1976aece；门 1010.6s/1858；CI 51941099709 success；borrow 126；B8 26/40=65%；数组元素字段引用读 FP 修复 A1–A4/A10b；发现 IR-79 并保守收口；R26 无其它新 P0）；IR-79 → CLOSED_BY_REVIEW [P0]（D230；X1/X2/X5/X6/X7 R25 允→R26 拒；X8/Z6 保持拒；Z1/Z2/Z5 允；结构体保持；X3/X4/Z3/Z4 保守 FP→R27+；verify 28220d81（50/50；R-12 11/11；borrow 126/126；Rust 25=9 拒+16 允）；independent P32d 4bafb40d；P31/v45、P32c/v47 不变）；A10 更正（A10 if 形态 R25/R26 均允（0→0）；实际变化=A1–A4+array_plain_field（A10b）；A8/A9/A11 保持拒；R26 报告已加 Lead correction）；v49 79/OPEN 7（P0 3：IR-01/02/03；P2 4；closed 64（63+CWL 1）；P0 41/38 闭）；R27 WIP（不写结果）；R28–R31 待；P32=B8 R22–R31（R22–R26 已复核/verify）；不预判 v50；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。

### task-87 后续：D231/D232（R27/R28 收口；X3/X4 更正；R29 WIP）（2026-12-26 20:5x；WIP）

- D231/D232：R27 收口（eae13d3c/回填 cccdeabd；门 1110.5s/1859；CI 51944234368 success；borrow 127；B8 27/40=67.5%；结构体/元组字段 Vec 元素字段读 FP 修复；R27 无新 IR；P32e b86b0f0f/verify ac7b6276）；X3/X4 区分（Vec X3/X4 拒且 Rust E0502/E0499 拒，一致非 FP；array X3/X4 才保守 FP；Z3/Z4 保守 FP→R28+；IR-79 不重开）；R28 收口（298aac98/回填 ba536795；门 941.6s/1860；CI 51947287062 success；borrow 128；元素接收者+纯标量/字面量实参 Z3/Z4 FP 收口；VZ1–VZ7/AZ1–AZ3 R27 拒→R28 允；X1/X2/X5/X6/X7 保持拒；array X3/X4 保守 FP→R29+；零实参/结构体保持；R28 无新 IR；P32f 8a39e30a；R28 verify 完成 `32a30c62`（54/54；Rust 27=14 拒+13 允；borrow 128/128；B8 171/B7 175 0 diff）；B8 28/40=70%）；R29 WIP（不写结果）；R30–R31 待；P32=B8 R22–R31（R22–R28 已复核）；v49 不变（79/OPEN 7；P0 3；P2 4；closed 64；P0 41/38 闭）；不预判 v50；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。

### task-94：D233–D235（B8 归档；P32 归档；B9 重启；B9-R1；B9-R2 WIP）（2026-12-26 22:0x；WIP）

- D233–D235：D233 暂停（用户 21:0x；B8 在 R29 收口后暂停）；D234 重启 40 轮（用户 21:1x；scheduled tasks 0；旧 B8 goal paused；B8 归档 29/40；新批 B9 R1–R40；台账 mainline-40-rounds-2026-12-26-b9.md）；D235 恢复（用户 21:55；新 goal active/armed 自动续跑 B9 R1–R40）；R29 收口 78d71113/回填 00fd1cdf（门 928.0s/1861；CI 51950369896 success；borrow 129；重借用局部 r=&mut *w.r 后二元/调用/聚合读根 FP；R1/R5/R6/Q7 允；R2/R3/R4/R7 拒；array X3/X4 FP→R30+；Vec X3/X4 非 FP；Z3/Z4 已允；R29 无新 IR；P32g 3fc06e4c）；P32 归档：R22–R29 已复核（P32a–P32g）；R29 verify 完成（`f1df908c`）；R30–R31 未跑；**P32 终稿/归档完成（independent `91d2d834`/verify `f1df908c`；R22–R29 归档复核通过；task-90/91 完成）**；R30–R31 未跑；独立 P32 暂停注记 0b2e94d0；B9-R1 收口 f2b1c0c0/回填 ed41b771（门 943.3s/1862；CI 51953235872 success；borrow 130；重借用局部跨根祖先事实 FP：S4/S5/S6 允；T1–T5 拒；S1/S2/S3/S8/S9 允；S7 嵌套重借用+array X3/X4 仍 FP→B9-R2+；无新 IR；B9 1/40）；B9-R2 WIP（不写结果）；B9-R3–R40 待；P33=B9 R1–R10（independent task-92；verify task-93）；v49 不变（79/OPEN 7；P0 3；P2 4；closed 64；P0 41/38 闭）；不预判 v50；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。
