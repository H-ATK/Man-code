# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理（18:0x）：**只保留一份当前内容**；旧历史/重复副本/旧 Lead 留言已删（git 历史可查）。**规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；source-available，非 OSI 开源/FSF 自由软件；排除 Anthropic。
> ⚠️ **维护约定**：更新 HANDOFF 必须**整份替换当前内容**，禁止追加/复制旧副本（IR-14 已两次复现；ROI）；历史在 git；脚本更新先截断再写。

## ⏸ 用户暂停（2026-12-22 18:17）——为启用 Hyper-V/WSL 重启

> 用户：**重启前先让各 AI 本轮结束后暂停**。各线完成当前在途/本轮并提交、释放锁、清自己进程后**停**；不自动开新轮/新任务；不自动重启；等用户重启后恢复。
- **主线**：完成 B4-R5 当前轮/当前门 → 提交/状态/证据/孤儿清理后停；**不自动开 B4-R6**；不启动新门。
- **修复 AI**：当前 F 项（F-02 Inno 等）提交/证据后停；F-03/F-04 下一轮；不新开。
- **docs**：task-11 当前 WIP 收口到可提交边界并提交后停；不再开新阶段/新任务。
- **verify**：task-12 当前探针/矩阵/审计提交后停；不再跑新 QEMU/VM；释放锁。
- **independent**：待命，不新审；等候选 C 恢复。
- **重启准备**：各线已停（mainline `027fb10f`、docs `2b11e209`、repair `0c7224aa`、verify `6042dd14`/`5d3b88f3`）；锁空闲、无 cargo/check/QEMU；**Hyper-V/WSL 尚未启用**（UAC 未点/日志未出现，features Disabled）；用户点 UAC/管理员运行 `C:\Users\20823\Desktop\Man本地文件\enable-hyperv-wsl.ps1` 后重启；不自动重启。
- **Lead**：协调停点；确认无锁/无 cargo/check/QEMU 后通知用户可重启；**不自动重启**。

## ▶ 用户恢复（2026-12-22 17:20；18:17 起暂停）

- 17:20 恢复；**18:17 起按用户指令暂停（重启前）**；恢复时间由用户定；重启后继续。
- 主line **B4-R5** 继续；修复 AI 正在收尾发布线 F 项；并行/评审任务继续；不抢门。

## 1. 当前状态（2026-12-22 18:08）

- **Gate-L 未过；无已发布版本；1.0 未完成**（D103：1.0 = Gate-L + 全部设计清单项、无排除项；主线先/其他后；BOMB-01 既有清单不变）。
- **主线 B4**（`docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）：
  - R1 `0f19c1d7`、R2 `a76930d7`+`008a7da8`、R3 `66f84b78`+`e7249d7e`+`45c11e59`（R-06 最小 CI + M-02 manifest）、**R4 `afd2f32f`+`d78d3c94`**（Linux full v1 观察期 + A-02/A-03/A-04/A-06；Windows 门 1749/0/6/146/912.6s）。
  - **Linux 首跑迭代（R4/R5，观察期未绿）**：四跑：`51025163299` Preflight 失败（缺 riscv qemu→修 `qemu-system-riscv`）；`51027014642`/`51030744259`/`51033858287` **Preflight 通过**、`cargo test --workspace` **exit 101**（≈7min；第四跑含 TAIL 注解改动但 **TAIL 未出现在 check-run，仍只 exit 101**；logs 403/artifact 401 需 token）；**恢复后优先用本地 WSL/Linux VM 拿完整日志（用户重启启用 Hyper-V/WSL）或 step summary/不重定向/分 crate 定位**；未绿不计 GAP-25/L-01/1.0。：run `51025163299` 失败在 Preflight（缺 riscv qemu→修 `qemu-system-riscv`）；run `51027014642` / `51030744259` **Preflight 通过**、`cargo test --workspace` **exit 101**（≈7min；细节需 GH token 不可匿名读）；`efe1b0f0` 加失败注解；**本轮末再加 `::error::TAIL:` 末 15 行注解 → 恢复后先看新 run 注解定位**；未绿不计 GAP-25/L-01/1.0。（缺 `qemu-system-riscv64/32`，未进测试）；`d78d3c94` 加 `qemu-system-riscv` 修复并触发新 run（**待回填**）；`efe1b0f0` 加失败注解；观察期 `continue-on-error`，**未绿前不计 GAP-25/L-01/1.0**。
  - **B4-R5** 暂停收口（Linux 首跑迭代未完成；不自动开 R6；**18:17 用户暂停（重启前）**；恢复后继续 Linux full 首跑修复 → 连续绿后移除 `continue-on-error`）。（`efe1b0f0` 等；以主线台账为准）；R-06 CI 实跑回填待。
- **独立评审 L2（`bf31096b` task-6 + `afbceb14`/`dc8b5415` task-9）**：**Gate-L NOT PASSED / 1.0 NOT COMPLETE / NOT READY TO RELEASE；P0 不 waiver**。
  - P0 全 OPEN：IR-01/02/03（GAP-03/07/25 仍 PARTIAL、无关闭证据；29/29 故障注入未执行；P0 损失无安装级证据）。
  - P1：IR-04 PARTIAL（regen stale 12/ok 0/missing 2/drift 8；候选 C 未冻结；原始门日志未归档）；IR-05 OPEN（Linux 首跑 preflight 失败/新 run 待）；IR-06 OPEN/ENV_BLOCKED；**IR-07 FIXED_AWAITING_REVIEW**（F-01 已修，待 F-03 重建+Strict）；IR-08 OPEN（F-03/F-02/F-05/F-06）；IR-09 PARTIAL（L2 受限，无候选 C 复评/L3）。
  - P2：IR-10/11/12 PARTIAL；**IR-13 CLOSED_BY_REVIEW**（四期 303,194/`fa3dd66f…`）；**IR-14 CLOSED_BY_REVIEW**（HANDOFF 单份；再追加即重开）。
  - **IR-13 增量**：五期 `cf7d149e` 又重建 HTML **305,529/`323069ea…`**（对应新 md）；标“待 independent/候选 C 复评”，不自行重开/关闭。
  - **L2/L3**：L2 只读接受（限制已记录）；L3 由用户定；R-09/GAP-31 暂不签核；P0 不 waiver；候选 C 冻结后复评。
- **修复（F）**：F-01 `0ad68c9d`、F-07 `3a46d68e`、F-05/F-06 `20b3299e`、DAP flake `d34a9985` 已提交；**F-02 WIP**（`dist/windows/install*.ps1`、`install-upgrade-smoke.ps1`）；**F-03 候选资产重建、F-04 环境回填待做**。**F-01 默认等 F-03 重建+Strict 后关**；F-05 留 release.yml 挂接（Lead/verify）。
- **并行**：
  - docs：task-8 `604a927f`、task-10 `cf7d149e` 已验收；**D0.6 = 12 模块/61 tests/3,464 行**；**QEMU 6/6**（BLM/BLASM/BLBV/BLSOD/BLGUTPKUTPK + `lanc new`→QEMU）；教程/HTML；QEMU CI 提案（Lead **原则批准**：先观察/一轮绿后 blocking；owner 主线；docs 不改 CI）；F1–F7 路由（**暂不改 22 章**）；**task-11 六期进行中**（`nested_irq`/`timer_irq` WIP）。
  - verify：task-7 完成（`3d902d7c`）；**task-12 四期进行中**（VM/clean-env 矩阵：GHA clean runners + 本地 QEMU Linux/Windows VM；不冒充实机；F-03 后 clean VM 安装/升级/回滚；不改 CI）。
  - independent：task-9 完成（矩阵/复评计划）；待候选 C 复评。
- **NPU（D104/D105/D106）**：`25` + GAP-32a/32b；**1.0 NPU 项按模拟/契约基线验收（D105；不要求真实硬件）**；**真实硬件目标收窄为华为 Ascend 系列（D106；其他品牌不承诺/不实现/不测试；硬件数月后；**首选 PCIe 推理卡（Atlas 300I 系列），开发板非必需/仅可选；宿主需 Linux+PCIe 槽/供电/散热+CANN**；具体型号/CANN/Linux 主机待定；**CANN 软件栈 2025-08 起全面开源，但卡硬件/驱动/固件仍为厂商专有，开源≠硬件开源/其他品牌可用**）**；到卡前推进 D105 mock/契约；GAP-32a/32b 均开放；**不得宣称已支持华为/任何 NPU**；OQ-NPU-01 只保留华为型号/CANN/主机待定。
- **环境/CI**：Linux 全量 = GHA Linux full + 主线可移植性 spike；R4 已加 `linux-full` job（观察期）；**首跑 preflight 已修；二/三跑 preflight 过但 `cargo test` exit 101，诊断待 TAIL 注解**；CI 实跑/回填待续；本机无 WSL/Docker/Linux VM（18:17 用户重启启用 Hyper-V/WSL 后可用 VM）；真机/clean VM/Fedora/离线/arm64 仍 ENV_BLOCKED。Linux 全量 = GHA Linux full + 主线可移植性 spike；**VM 可用于 clean OS/安装/升级/回滚/离线/Linux full（标 VM；不冒充实机）**；GHA clean runners + 本地 QEMU Linux（需镜像同意）/Windows VM（需 ISO/许可或 Hyper-V/WSL 提权重启）；真机/物理 UEFI/板卡/NPU 仍 ENV_BLOCKED；CI 回填缺 gh/token（E-11）；verify task-12 出 VM 矩阵。
- **锁/工作树（18:2x）**：锁空闲；无 cargo/check/QEMU；主线 R4 收口、R5 暂停收口、工作树主线干净；docs/verify/independent/修复 均已停；**只 add 自己文件 / `git commit --only`，勿带他人 staged/WIP**。锁空闲；无 cargo/check/QEMU；docs/verify/independent 均已停；修复/主line可能有后续 WIP；**只 add 自己文件 / `git commit --only`，勿带他人 staged/WIP**。

## 2. 下一步

0. **主线（恢复后第一件事）**：定位 Linux full `cargo test --workspace` exit 101 首因——**优先本地 WSL/Linux VM 完整日志**（用户重启启用 Hyper-V/WSL 后可用；或 `lanc` 测试按 crate/单测二分），次选 CI 诊断（`$GITHUB_STEP_SUMMARY`/不重定向/分 crate）；修复 → 连续绿后移除 `continue-on-error` 再计 L-01/M-03；然后 B4-R6（GAP-25 parse/verify1/moves 或 M-01 证据重生成）。
1. **修复**：F-03 候选资产重建（dist/out、SHA、Inno、stage）→ `install-verify-artifacts -Strict` → F-01 关闭；F-02/F-04；F-05 release.yml 挂接（Lead/verify）；F-06 审计步骤应用。
2. **主线**：B4-R5；Linux 新 run 回填（首跑 preflight 失败已修）；R-06 CI 实跑；M-01 证据重生成；后续 GAP-25/GL-11/P0；QEMU CI step 集成（先观察后 blocking）。
3. **docs**：task-11（D0.7、GL-05 `#[naked]`/PIT/PIC/顶层片段、QEMU CI 提案、F1–F7 路由、IR-13 增量）。
4. **verify**：Linux 新 run 日志/skip-audit；F-03 后只读审计/证据刷新；F/M/L/E 更新。
5. **independent**：候选 C 冻结后按 rereview-plan 复评；F-01/F-03/IR-13 增量/证据重生成/Linux 首跑；**L2 保持，L3 由用户定**；P0 不 waiver。
6. **Lead**：D105 模拟基线/VM 口径已定；22/manifest 陈旧项/IR-12 刷新；候选 C 冻结编排；R-09/GAP-31 签核；F1–F7 是否入 22；环境/硬件。
7. **用户待定**：L2/L3；真机/NPU 硬件；CI/环境；候选 C 时点；F-01 默认等 F-03（可改）。

## 3. 关键索引

- 规则：`AGENTS.md`｜Gate/阶段：`规划清单/Man三环Gate清单.md`｜待修：`规划清单/Man语言-待修清单.md`
- 决策/规范：`设计文档/19`、17、22、24、25（NPU）；历史：21、`docs/l6`、`docs/l7`、`docs/l9.5`
- 计划：`BOMB-01全栈首发清单`、`全栈炸弹首发与野蛮生长`、`Man-App应用版路线`、`Man语言暴力测试规划`
- 技术坑位：`KNOWN_PITFALLS.md`；并行：`规划清单/Man并行AI分工与协作.md`
- 评审：`docs/l9.5/independent-review-*`；验证：`docs/l9.5/verify-*`、`release-*`、`linux-test-portability-*`；文档：`docs/l9.5/gl-05/06/07-*`、`docs/manual/**`
- 兼容：`compat/README.md`；编辑器/Pure/UI/驱动：各仓 AGENTS/README/设计文档

> 历史详情见 git 历史；旧逐轮日志/重复 Lead 留言/重复副本已删；**更新请整份替换，不要追加旧副本**。
