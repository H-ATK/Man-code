# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理（19:0x）：**只保留一份当前内容**；旧历史/重复副本已删。**规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**；source-available，非 OSI 开源/FSF 自由软件；排除 Anthropic。
> ⚠️ 更新 HANDOFF 必须**整份替换**，禁止追加旧副本（IR-14）；历史在 git。

## ▶ 用户恢复（2026-12-22 18:50；重启后）

- Hyper-V/WHPX/WSL Enabled；WSL 3.0.5 + **Ubuntu 2 已装并初始化**（用户 `gumeng`；仓库/外网 200；localhost 代理 warning 未阻断；**Linux 工具链 Rust 1.100.1/clang/lld/llvm/QEMU 后台安装中**）；QEMU TCG 58.9s / WHPX 37.9s 探针 PASS（仅 Alpine 探针；非 clean/真机）。
- **主线 B4-R6**：**IR-15 修复已提交 `35110f54`**——`set +e` + 拆 `--no-run` 编译检查步 + ≤9 条 `::error::` 注解 + build log artifact（四跑只有 exit 101 的根因：`shell: bash` 默认 `-e`，tail/注解不可达）；新 CI run 待回填；WSL 工具链就绪后 verify 先 `--no-run` 编译定向→`--full`/`--crate`；未绿前不计 GAP-25/L-01/1.0。
- **修复**：F-01/F-07/F-05/F-06/DAP、F-02 两片已提交；**F-03 候选资产重建+Strict 为下一优先**（F-01 关闭前置）；F-02 余项/F-04/F-05 release.yml 挂接待做。
- **docs**：**task-16 验收 `71e69cb9`**（`docs/l7/dogfood-report.md`：18 模块/91 tests/5,355 行/91 pass/借用误报 0/F1–F10；**GL-06 未完成**：缺文件 I/O/LSP stdio/双端/性能内存/DAP/最终报告，D1/D4 等 GL-08；GL-05 33 片段 22+1+1+9、0 未验；教程 19/19；QEMU 8/8；F9/F10；QEMU CI Stage1 **仍未接入**；HTML 307,605/`c32f8156…` 增量）；**docs 暂时待命**（等 GL-08/QEMU CI/IR-13 P4/候选 C，不再硬堆模块）。
- **verify**：task-14 继续（WSL 复扫完成：WSL 3.0.5.0/kernel 6.18.58.1/Ubuntu 26.04.1；WHPX post-WSL **37.0s PASS**；readiness p6：EVIDENCE 1/PARTIAL 19/MISSING 2/ENV_BLOCKED 4/BLOCKED 1/DEFECT 4；F-03 未做）；apt 工具链已装（clang/lld/LLVM 21.1.8/QEMU 10.2.1），Rust 1.100.1 安装中；就绪后 verify 先 `--no-run` 编译定向→`--full`/`--crate`（抢锁、WSL 独立 target/log、不改源码、不跑 Windows gate）；F-03 clean VM/F-04 待。
- **independent**：task-15 `594a34cd` 已验收、**待命**（候选 C 前不新审）；IR-15/16/17；IR-13/14 关闭；IR-07 FIXED_AWAITING_REVIEW；P0 全 OPEN、0 项 P1 关闭；L2；候选 C 未就绪。
- **Lead 决策**：**GAP-33**（F1/F2/F4/F8/**F10 mod 未实现**；非 Gate-L 阻塞；F3→GL-04f、F5 文档化、F6/F7 正面）；**IR-16** VM/GHA clean runner 作 clean VM/VM-offline 部分证据（标虚拟、待实跑），真机/物理 UEFI/板卡/NPU/arm64/物理 air-gap ENV_BLOCKED；**IR-15** 交主线修 CI；F-01 等 F-03+Strict；L2 保持；R-09/GAP-31 不签核；P0 不 waiver；候选 C 待 F-03/Linux/证据/复评。
- **NPU（D104/D105/D106）**：1.0 NPU 按 D105 模拟/契约基线（GAP-32a，不要求硬件）；真实卡只做**华为 Ascend**（其他品牌不承诺/不实现/不测试；首选 **PCIe 推理卡 Atlas 300I 系列**，开发板非必需；Linux+PCIe 槽/供电/散热+CANN；硬件数月后）；CANN 2025-08 起开源但卡/驱动/固件专有；当前仅设计 v0.1；**用户 2026-12-22 晚：无卡，NPU 实机测试先不做/GAP-32b 延后；D105 模拟基线继续**；**不得宣称已支持华为/任何 NPU**。
- **环境待资源**：Linux cloud image（Debian/Ubuntu/Fedora/Rocky）需用户批准；Windows ISO/许可；gh/token（E-11）；F-03 后 clean VM 安装/升级/回滚/离线。
- **锁/工作树**：锁空闲、无 gate；verify task-14 有 WIP（`scripts/verify-*`、`docs/l9.5/verify-*`，未提交）；docs/independent 已停；**只 add 自己 / `git commit --only`；勿夹带他人 WIP**；HANDOFF 单份。

## 下一步（优先级）

1. **主线 B4-R6**：修 IR-15 CI 诊断 → 完整日志/exit 101 定位 → 连续绿 + skip 审计 + 观察期退出；R-06 CI 回填；QEMU CI Stage1（观察）。
2. **修复**：F-03 重建 `dist/out`+sums+Inno+stage → `install-verify-artifacts -Strict` → F-01 关闭；F-02 余项/F-04/F-05 hook。
3. **docs**：task-16 已完成；待命（GL-08→D1/D4/最终报告；QEMU CI Stage1 待主线；IR-13 增量 P4/候选 C）；不堆模块；不宣称 GL-05/06 关闭/≥5k 达标。
4. **verify**：WSL/Ubuntu 首次启动后复扫；Linux 第4跑/新 run 日志+skip；F-03 后 clean VM 审计；readiness ENV_BLOCKED 分层。
5. **independent**：待 F-03/Linux/证据后候选 C 复评；IR-15/16/17 复核；L2；P0 不 waiver。
6. **用户**：完成 Ubuntu 首次用户名/密码；批准 cloud image/Windows ISO；gh/token；L2/L3、R-09/GAP-31、候选 C 时点。

## 关键索引

- 规则/阶段/待修：`AGENTS.md`、`规划清单/Man三环Gate清单.md`、`规划清单/Man语言-待修清单.md`
- 决策/规范：`设计文档/19`、17、22（GAP-33）、24、25；历史：21、`docs/l6`、`docs/l7`、`docs/l9.5`
- 评审/验证/文档：`docs/l9.5/independent-review-*`、`verify-*`、`release-*`、`linux-test-portability-*`、`gl-05/06/07-*`、`docs/manual/**`
- 环境：`docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`（§6）
- 兼容/产品仓：`compat/README.md`；各产品仓 AGENTS/README/设计文档

> 历史详情见 git 历史；旧逐轮日志/重复 Lead 留言/重复副本已删；**更新请整份替换，不要追加旧副本**。
