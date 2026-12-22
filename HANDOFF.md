# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理（19:0x）：**只保留一份当前内容**；旧历史/重复副本已删。**规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**；source-available，非 OSI 开源/FSF 自由软件；排除 Anthropic。
> ⚠️ 更新 HANDOFF 必须**整份替换**，禁止追加旧副本（IR-14）；历史在 git。

## ▶ 用户恢复（2026-12-22 18:50；重启后）

- Hyper-V/WHPX/WSL Enabled；WSL 3.0.5 + **Ubuntu 2 已装并初始化**（用户 `gumeng`；仓库/外网 200；localhost 代理 warning 未阻断；**Linux 工具链 Rust 1.100.1/clang/lld/llvm/QEMU 后台安装中**）；QEMU TCG 58.9s / WHPX 37.9s 探针 PASS（仅 Alpine 探针；非 clean/真机）。
- **主线 B4-R6**：IR-15 进展——第 6 跑 `51041842451`（head `35110f54`）preflight 过、`--no-run` 过、注解生效；首因 `find_tool_tests` 2 项硬编码 `C:\` + 失败二进制 `manc/audit`、`lanc/const_eval_float_cast`、`lanc/checks`；主线 **`8a7c77e5`** 修 `find_tool_tests` 平台无关 + 注解升级（summary+FAILNAMES+panicked 对）；**第 7 跑待回填**；skip/覆盖审计未做；未绿前不计 GAP-25/L-01/1.0。WSL Rust 工具链仍缺（slow/partials 54MB；不重装）；WSL 非当前关键路径。
- **修复**：**F-03 `cbd5d1b1`**（C=`0c7224aa`）本地重建 Windows 4 资产+stage Strict OK（pre-audit）；**余项**：Linux 3 资产未本地 Strict、dev-latest portable 旧 12-12/provenance 未上传、F-04 未做；**F-02 `e6456fa6`**（manifest 损坏 fail-closed/部分旧安装卸载；余项仍在）；**F-01 仍 `FIXED_AWAITING_REVIEW`/OPEN**；**D107**：候选必须是**一致 CI/dev-latest 发布集**（同 C full/portable/Inno+Linux+SHA+provenance）；本地重建只作 pre-audit，不得与 CI Linux 混用；dev-latest 当前不合格，需 **F-05/CI 挂接 portable+provenance 重发**（主线/Lead）；F-03 Linux 本机 Strict 454MB~2MB/min→Lead 已起后台代理下载（~1h，`Man大文件`）；candidate C 未冻结。
- **docs**：**task-16 验收 `71e69cb9`**（`docs/l7/dogfood-report.md`：18 模块/91 tests/5,355 行/91 pass/借用误报 0/F1–F10；**GL-06 未完成**：缺文件 I/O/LSP stdio/双端/性能内存/DAP/最终报告，D1/D4 等 GL-08；GL-05 33 片段 22+1+1+9、0 未验；教程 19/19；QEMU 8/8；F9/F10；QEMU CI Stage1 **仍未接入**；HTML 307,605/`c32f8156…` 增量）；**docs 暂时待命**（等 GL-08/QEMU CI/IR-13 P4/候选 C，不再硬堆模块）。
- **verify**：task-14 继续（`4d3d0af0`：F-03 Linux 资产下载 **BLOCKED**——API/sums 摘要核对 OK，但 454MB≈2.08MB/min→3.6–3.8h；未下载；dev-latest 非候选一致集事实；F-01/F-04/F-05 保持）；Lead 已用 Windows 代理后台重下 C Linux 3 资产（~1h；`Man大文件03-linux-0c7224aa`）供预审；7th run 待；F-03/F-04 写清；不写通过。
- **independent**：task-15 已验收；**task-17 P4 targeted 进行中**（F-03/F-01 本地候选证据、Linux 第6跑/`8a7c77e5`、readiness p7、GAP-33/HTML、F-01 关闭条件；需按 **D107** 审候选口径；L2 只读；候选 C 未冻结）；P0 全 OPEN、IR-07 待；不宣告候选 C/Gate-L。
- **Lead 决策**：**GAP-33**（F1/F2/F4/F8/**F10 mod 未实现**；非 Gate-L 阻塞；F3→GL-04f、F5 文档化、F6/F7 正面）；**IR-16** VM/GHA clean runner 作 clean VM/VM-offline 部分证据（标虚拟、待实跑），真机/物理 UEFI/板卡/NPU/arm64/物理 air-gap ENV_BLOCKED；**IR-15** 交主线修 CI；F-01 等 F-03+Strict；L2 保持；R-09/GAP-31 不签核；P0 不 waiver；候选 C 待 F-03/Linux/证据/复评。
- **NPU（D104/D105/D106）**：1.0 NPU 按 D105 模拟/契约基线（GAP-32a，不要求硬件）；真实卡只做**华为 Ascend**（其他品牌不承诺/不实现/不测试；首选 **PCIe 推理卡 Atlas 300I 系列**，开发板非必需；Linux+PCIe 槽/供电/散热+CANN；硬件数月后）；CANN 2025-08 起开源但卡/驱动/固件专有；当前仅设计 v0.1；**用户 2026-12-22 晚：无卡，NPU 实机测试先不做/GAP-32b 延后；D105 模拟基线继续**；**不得宣称已支持华为/任何 NPU**。
- **环境待资源**：Linux cloud image（Debian/Ubuntu/Fedora/Rocky）需用户批准；Windows ISO/许可；gh/token（E-11）；F-03 后 clean VM 安装/升级/回滚/离线。
- **锁/工作树**：**lock 由 repair AI F-02 持有（19:39）**；无 Windows gate；verify/independent 有 WIP（未提交）；docs 已停；**只 add 自己 / `git commit --only`；勿夹带他人 WIP**；HANDOFF 单份。

## 下一步（优先级）

1. **主线 B4-R6**：第 7 跑日志 → 余下失败（manc/audit、const_eval_float_cast、checks）→ 连续绿 + skip 审计 + 观察期退出；R-06 CI 回填；QEMU CI Stage1（观察）。
2. **修复**：F-03 余项（Linux 3 资产 Strict、dev-latest portable/provenance）→ F-01 关闭；F-02 余项/F-04/F-05 release.yml hook。
3. **docs**：task-16 已完成；待命（GL-08→D1/D4/最终报告；QEMU CI Stage1 待主线；IR-13 增量 P4/候选 C）；不堆模块；不宣称 GL-05/06 关闭/≥5k 达标。
4. **verify**：Linux 第7跑日志/skip；F-03 Linux 资产预审（后台下载完成）；F-05/dev-latest 一致集由主线/Lead；F-04 clean VM；readiness 分层。
5. **independent**：待 F-03/Linux/证据后候选 C 复评；IR-15/16/17 复核；L2；P0 不 waiver。
6. **用户**：完成 Ubuntu 首次用户名/密码；批准 cloud image/Windows ISO；gh/token；L2/L3、R-09/GAP-31、候选 C 时点。

## 关键索引

- 规则/阶段/待修：`AGENTS.md`、`规划清单/Man三环Gate清单.md`、`规划清单/Man语言-待修清单.md`
- 决策/规范：`设计文档/19`、17、22（GAP-33）、24、25；历史：21、`docs/l6`、`docs/l7`、`docs/l9.5`
- 评审/验证/文档：`docs/l9.5/independent-review-*`、`verify-*`、`release-*`、`linux-test-portability-*`、`gl-05/06/07-*`、`docs/manual/**`
- 环境：`docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`（§6）
- 兼容/产品仓：`compat/README.md`；各产品仓 AGENTS/README/设计文档

> 历史详情见 git 历史；旧逐轮日志/重复 Lead 留言/重复副本已删；**更新请整份替换，不要追加旧副本**。
