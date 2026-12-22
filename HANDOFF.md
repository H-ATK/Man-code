# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理（19:0x）：**只保留一份当前内容**；旧历史/重复副本已删。**规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**；source-available，非 OSI 开源/FSF 自由软件；排除 Anthropic。
> ⚠️ 更新 HANDOFF 必须**整份替换**，禁止追加旧副本（IR-14）；历史在 git。

## ⚠ 紧急事件（2026-12-22 20:3x）：本地 F-03 候选 Windows 集被 F-02 Inno smoke 夹具污染

- **已恢复（20:46）**：修复 AI 从已恢复 stage（448/0；`0c7224aa`）重建真 Inno → **85.56MB/89,712,234B/`788f5538…`（与污染前同 hash，可复现）**；夹具 0.1.1 清除；`SHA256SUMS` 20:46:16 重算；Man大文件副本恢复。verify **20:50 复审 OK**：`dist/out -Strict` findings 0、provenance assets=4/sums_ok、stage Strict OK；readiness p13/p14 回 **EVIDENCE 1/PARTIAL 21/MISSING 2/ENV_BLOCKED 4/BLOCKED 1/DEFECT 2**；**p11/p12 DEFECT 4（20:17–20:18）保留为事件证据**。本地集仍 **pre-audit only**；F-01 保持 OPEN；F-03 未全关；IR-20 由 independent/Lead 复核；修复 476 WIP（smoke 守卫/事件/CI hook request）。
- **根因**：旧 `inno-upgrade-smoke.ps1` 移动真实 stage、写真实 `dist/out`；修复 475 `81cdbc9a` 已改 TEMP 布局 + 恢复 `dist/stage`（448/0，commit 0c7224aa；verify `-Strict` OK），但**真 Inno 未恢复、夹具仍在**；修复 476 WIP。
- **处置**：**本地 F-03 pre-audit 立即失效，不得作 F-01/F-03 关闭依据；F-01 保持 `FIXED_AWAITING_REVIEW`/OPEN**。已通知修复 AI：① 从已恢复 stage 重建真 Inno（核对 85.56MB/`788f5538…`；若不可复现则重记 hash/SHA/provenance 并重跑 Strict/安装 smoke）；② 清理 `dist/out` + Man大文件副本夹具；③ smoke 永不写真实 dist/out（475 已改，加守卫/断言）；④ 记录事件；⑤ verify 复审。候选 C 以**重发一致 CI/dev-latest 集**为准；本地恢复仍需做以清账。
- **verify** 有 7 文件待门后提交（污染 MD/stage recheck/readiness p12/P5 §12/事实索引/preaudit §3.2/readiness script）；**independent task-18 P5** 文件就绪、等锁提交（独立核对：run 51055034344 success/12 步/audit notice；artifact 匿名 401；dist/out Strict FINDINGS(1)、stage OK；dev-latest 20:38 仍无 provenance/portable 旧）。
- **Lead 决策**：**IR-05/IR-15 = FIXED_AWAITING_REVIEW**（接受 run 3 绿/check-run notice/skip 对账/源码审计/API；artifact 401 限制记录；最终关闭待 C 绑定+日志归档/限制接受+independent 签核；GAP-25 整体不关）；**IR-20 本地 pre-audit 标废**（不得作 F-01/F-03 依据；修复重建/清理/守卫=卫生与证据修复；最终以候选 C 一致 CI 集为准）；F-01 保持 OPEN；F-05/候选 C 条件不变；L2、P0 不 waiver。

## ▶ 用户恢复（2026-12-22 18:50；重启后）

- Hyper-V/WHPX/WSL Enabled；WSL 3.0.5 + **Ubuntu 2 已装并初始化**（用户 `gumeng`；仓库/外网 200；localhost 代理 warning 未阻断；**Linux 工具链 Rust 1.100.1/clang/lld/llvm/QEMU 后台安装中**）；QEMU TCG 58.9s / WHPX 37.9s 探针 PASS（仅 Alpine 探针；非 clean/真机）。
- **主线 B4-R8（完成；M-01 证据刷新）**：主线段 8 项在当前代码树 `34ce4f98` 重生成（期间 docs 提交 `88c78972`/`f4b61818`，代码树不变）：conformance `34ce4f98`（15/0；正 108/负 118/总 226；target 15；H2 差分 8/12/6/4；grammar 69/17/11/5/95=85+10；probes 8/0；wall 243.3s）；real-bench debug/release（git_head 34ce4f98；reps 5；all_checksum_match=true；median_c_over_man 0.915/0.916）；H3 soak 5×scale1=5/0（30.5s）+ 3×scale2=3/0（33.01s）；linux-elf-repro -RunSmoke（commit f4b61818；2 次 clean rebuild equal；hash `de2842ba…`/4,334,976；smoke ok=true）；evidence-counts（bins 129 / tests 1753 / ignored 6 / cargo-passed 1747 / gate_expected 1749）；H2 nightly 单批 30 例新种子基；manifest↔报告旧 drift（grammar 69/95 vs 65/77）消除；**候选 C 未冻结 → IR-04 仍待 C（C 后按 `docs/l9.5/m01-evidence-refresh-2026-12-22.md` §3 重跑）**；不写 IR-04 CLOSED/候选证据包冻结；未跑：H3 8h overnight、H2 多批、verify 项、F-01/F-03 资产/SBOM。B4-R7（Linux full 转 blocking）见证据 §2.4；**B4-R9 继续**。第 8 跑 `51052629058`（`f32dc2ca`）**第 2 绿**（四 job 全 success）；`Skip/count audit` notice：**passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0**（无跳过；6 ignored 同 Windows；差额 113=DAP 107+6 Windows 条件；行 146→144）；`ci.yml` 移除 `continue-on-error`、`linux-full` 转 **blocking**；**blocking 首跑 run `51055034344`（`404c0fe9`）全绿（第 3 绿；审计同 1636/0/6/144/0 跳过）**；计 GAP-25 Linux 宿主全量子项（不关 GAP-25 整体）；IR-05 主线 RESOLVED 待 Lead/独立评审；R6 首绿 `51049235501`（`a7ae78bf`）见证据 §2.3–2.4；**B4-R8 继续**。第 7 跑 `51049235501`（`a7ae78bf`）**全绿**（compile check + cargo test + ignored QEMU/H1 + upload；ci 四 job + release success）；本机全量门 19:46:42–20:02:17（935s；1749/0/6/146；docs Step PASS；evidence OK）；修复：`shell: bash` `-e` 注解失效（`set +e`）、`find_tool_tests`、manc audit 不可写路径、target host triple、宿主 ELF `-lm`；`ci.yml` 加 `Skip/count audit` notice；**观察期未退出**（需第 2 绿 + skip 审计 + 归档 + 评审）；**R7 继续**。IR-15 进展——第 6 跑首因：`find_tool_tests` + `manc/audit` + `const_eval_float_cast` + `lanc/checks`；`8a7c77e5` 修 find_tool_tests；**`a7ae78bf`** 修剩余 3 项（宿主 ELF 链接补 `-lm`、manc audit 不可写输出路径按平台、checks host triple/FAILNAMES 精确匹配）；**第 7/8 跑待回填**；skip/覆盖审计未做；未绿前不计 GAP-25/L-01/1.0。WSL Rust 仍缺（不重装；非关键路径）。
- **修复/F-03**：**本地 F-03 集被 F-02 Inno smoke 夹具污染（见顶部紧急事件）；本地 pre-audit 失效；F-01 保持 OPEN**。修复 473/474/475（Linux install.sh 全量载荷/多版本升级回滚、deb 无 root 生命周期、Inno 卸载器损坏/恢复、smoke TEMP 布局）；`dist/stage` 已恢复 448/0；真 Inno 待从 stage 重建/清理夹具；F-02 余项仍在。**dev-latest 20:14Z 又变动/仍非一致集**（portable 旧/无 provenance）；D107 不变；候选 C 须 >a7ae78bf 含 f32dc2ca、404c0fe9/34ce4f98；**F-05 头号卡点**；F-04 未做。
- **docs**：**task-16 验收 `71e69cb9`**（`docs/l7/dogfood-report.md`：18 模块/91 tests/5,355 行/91 pass/借用误报 0/F1–F10；**GL-06 未完成**：缺文件 I/O/LSP stdio/双端/性能内存/DAP/最终报告，D1/D4 等 GL-08；GL-05 33 片段 22+1+1+9、0 未验；教程 19/19；QEMU 8/8；F9/F10；QEMU CI Stage1 **仍未接入**；HTML 307,605/`c32f8156…` 增量）；**docs 暂时待命**（等 GL-08/QEMU CI/IR-13 P4/候选 C，不再硬堆模块）。
- **verify**：task-14 继续（`4d3d0af0`：F-03 Linux 资产下载 **BLOCKED**——API/sums 摘要核对 OK，但 454MB≈2.08MB/min→3.6–3.8h；未下载；dev-latest 非候选一致集事实；F-01/F-04/F-05 保持）；Lead 已用 Windows 代理后台重下 C Linux 3 资产（~1h；`Man大文件03-linux-0c7224aa`）供预审；7th run 待；F-03/F-04 写清；不写通过。
- **independent**：task-17 完成（`88df7975`/`f347aba5`；19 发现；IR-13/14/17 关闭；IR-16 FIXED_AWAITING_REVIEW；IR-18/19 OPEN；P0 全 OPEN；L2）；**task-18 P5 进行中**（F-03 污染/F-01 保持；B4-R7 3 绿/观察期退出/skip 审计；IR-05/IR-15；候选 C 条件；F-02 473–475；F-05/B4-R8）。F-01 关闭：**本地 preaudit 已失效**；须 F-05 一致集 + 候选 C + Linux 3 在 C 重审 + independent/Lead；F-04 非 F-01 单独必要条件但阻碍 F-03 全关/候选 C。
- **Lead 决策**：**GAP-33**（F1/F2/F4/F8/**F10 mod 未实现**；非 Gate-L 阻塞；F3→GL-04f、F5 文档化、F6/F7 正面）；**IR-16** VM/GHA clean runner 作 clean VM/VM-offline 部分证据（标虚拟、待实跑），真机/物理 UEFI/板卡/NPU/arm64/物理 air-gap ENV_BLOCKED；**IR-15** 交主线修 CI；F-01 等 F-03+Strict；L2 保持；R-09/GAP-31 不签核；P0 不 waiver；候选 C 待 F-03/Linux/证据/复评。
- **NPU（D104/D105/D106）**：1.0 NPU 按 D105 模拟/契约基线（GAP-32a，不要求硬件）；真实卡只做**华为 Ascend**（其他品牌不承诺/不实现/不测试；首选 **PCIe 推理卡 Atlas 300I 系列**，开发板非必需；Linux+PCIe 槽/供电/散热+CANN；硬件数月后）；CANN 2025-08 起开源但卡/驱动/固件专有；当前仅设计 v0.1；**用户 2026-12-22 晚：无卡，NPU 实机测试先不做/GAP-32b 延后；D105 模拟基线继续**；**不得宣称已支持华为/任何 NPU**。
- **环境待资源**：Linux cloud image（Debian/Ubuntu/Fedora/Rocky）需用户批准；Windows ISO/许可；gh/token（E-11）；F-03 后 clean VM 安装/升级/回滚/离线。
- **锁/工作树（20:0x）**：主线 R6 已收口（门/锁已释放）；repair AI 持锁（F-02）后已由主线释放？以当前 lock owner 为准；docs/verify/independent 有 WIP；**只 add 自己 / `git commit --only`；勿夹带他人 WIP**；HANDOFF 单份。**lock 由 repair AI F-02 持有（19:39）**；无 Windows gate；verify/independent 有 WIP（未提交）；docs 已停；**只 add 自己 / `git commit --only`；勿夹带他人 WIP**；HANDOFF 单份。

## 下一步（优先级）

1. **主线 B4-R9**：① 回主线核心：GAP-25 parse/verify1/moves 等性能、GAP-03/07 增量的下一刀、GL-11c/GAP-28；② M-01：候选 C 冻结后按 `m01-evidence-refresh-2026-12-22.md` §3 重跑并更新 report commit（IR-04 待 C）；H3 8h/H2 多批另约窗口；③ R-06 CI 回填、QEMU CI Stage1（观察）；④ 等独立评审对 IR-05/Linux full blocking 的核对。① 看 blocking 第 3 绿（含 `linux-full (ubuntu; full workspace v1)` 阻塞）→ 回填观察期退出；② 回主线核心：M-01 证据重生成（候选 commit 冻结后）/ GAP-25 parse/verify1/moves / QEMU CI Stage1 / R-06 CI 回填；③ 并行/评审：IR-05 核对、L-01/M-03。Linux 观察期收口——等含 `Skip/count audit` 的新 run → 核对 skip 仅 expected + 连续第 2 绿 → 归档 → 移除 `continue-on-error` 计 L-01/M-03/IR-05；随后回主线核心（GAP-25 parse/verify1/moves、M-01 证据重生成、QEMU CI Stage1、R-06 回填）。第 7 跑日志 → 余下失败（manc/audit、const_eval_float_cast、checks）→ 连续绿 + skip 审计 + 观察期退出；R-06 CI 回填；QEMU CI Stage1（观察）。
2. **F-05/候选 C（当前最高优先；Lead 决定）**：**owner = 主线（release.yml 改动）+ Lead 评审；时点 = B4-R7/下一次 release run**（当前 release.yml 只 build full/Inno，不 build portable、不生成/上传 provenance）；需挂 **portable + release-provenance.json** 并重发一致 dev-latest；**候选 C >a7ae78bf 且含 f32dc2ca**；在 C 上第 2 次 Linux full 绿 + skip/count 审计 + 日志归档 + 观察期退出；之后 F-03 Linux 在 C 重审/F-04/F-01；F-02 余项。
3. **docs**：task-16 已完成；待命（GL-08→D1/D4/最终报告；QEMU CI Stage1 待主线；IR-13 增量 P4/候选 C）；不堆模块；不宣称 GL-05/06 关闭/≥5k 达标。
4. **verify**：Linux full **首绿（`51049235501`/`a7ae78bf`）**——skip 审计/连续绿/观察期退出核对；F-03 Linux 资产预审（后台下载完成）；F-05/dev-latest 一致集由主线/Lead；F-04 clean VM；readiness 分层。Linux 第7跑日志/skip；F-03 Linux 资产预审（后台下载完成）；F-05/dev-latest 一致集由主线/Lead；F-04 clean VM；readiness 分层。
5. **independent**：待 F-03/Linux/证据后候选 C 复评；IR-15/16/17 复核；L2；P0 不 waiver。
6. **用户**：完成 Ubuntu 首次用户名/密码；批准 cloud image/Windows ISO；gh/token；L2/L3、R-09/GAP-31、候选 C 时点。

## 关键索引

- 规则/阶段/待修：`AGENTS.md`、`规划清单/Man三环Gate清单.md`、`规划清单/Man语言-待修清单.md`
- 决策/规范：`设计文档/19`、17、22（GAP-33）、24、25；历史：21、`docs/l6`、`docs/l7`、`docs/l9.5`
- 评审/验证/文档：`docs/l9.5/independent-review-*`、`verify-*`、`release-*`、`linux-test-portability-*`、`gl-05/06/07-*`、`docs/manual/**`
- 环境：`docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`（§6）
- 兼容/产品仓：`compat/README.md`；各产品仓 AGENTS/README/设计文档

> 历史详情见 git 历史；旧逐轮日志/重复 Lead 留言/重复副本已删；**更新请整份替换，不要追加旧副本**。
