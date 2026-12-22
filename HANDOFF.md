# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理（18:5x）：**只保留一份当前内容**；旧历史/重复副本已删（git 历史可查）。**规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**；source-available，非 OSI 开源/FSF 自由软件；排除 Anthropic。
> ⚠️ 更新 HANDOFF 必须**整份替换**，禁止追加旧副本（IR-14）；历史在 git。

## ▶ 用户恢复（2026-12-22 18:50；重启后）

- **Hyper-V/WHPX/WSL 功能 Enabled**；HypervisorPresent=True；**WSL 3.0.5 + Ubuntu 2 已装并 Running**（首次启动/用户名初始化待用户打开 Ubuntu 确认；WSL 报 localhost 代理未镜像/NAT 网络提示，必要时 `.wslconfig` mirrored 或配置代理）；QEMU **TCG 58.9s / WHPX 37.9s 探针均 PASS**（仅 Alpine 探针；串口正常；WHPX 有非致命 MSI warning；TCG 回退）。
- **主线**：**B4-R6**；**IR-15 P1**：Linux full 第 2–4 跑 preflight 通过、`cargo test --workspace` 仍 **exit 101**；**TAIL 注解从未出现**。静态根因候选（未实跑验证）：GHA `shell: bash` 默认 `-e`，step 只 `set -uo pipefail`，cargo 101 立即终止 → `code=$?`/tail/`::error::`/`exit` 不可达。**修法**：`set +e` 或 `cargo ... || code=$?`；加 `GITHUB_STEP_SUMMARY`（tail/failures/skip）；不重定向/分 crate；本地 WSL/glibc VM 取完整日志；**未绿前不计 GAP-25/L-01/1.0**。
- **修复**：F-01 `0ad68c9d`、F-07 `3a46d68e`、F-05/F-06 `20b3299e`、DAP `d34a9985`、F-02 两片 `c79e4db3`/`0c7224aa` 已提交；**F-03 候选资产重建 + Strict 为下一优先**（F-01 关闭前置）；F-02 余项/F-04/F-05 release.yml 挂接待做。
- **docs**：**task-13 七期**（GL-05 片段逐例口径/模板、QEMU CI Stage1、F8/GAP-33、D0.8 可选不堆行、IR-13 增量）；task-11 `2b11e209` 已验收（D0.7 16/81/4,631；QEMU 8/8；HTML 306,698/`10f743b9…`；F8）。
- **verify**：**task-14 P5**（`5323b7a9`：重启后 env/WHPX 实测 37.9s、Linux 第4跑事实/诊断、F-03/F-04 未做写清、P5 审计；readiness/EV 仍 stale 12/drift 8；F-03 未做说明）；WSL 装好后复扫；F-03 后 clean VM/F-04。
- **independent**：**task-15 P3**（`594a34cd`）：delta 复核；**IR-15 P1**（Linux exit 101/TAIL 链失效）、**IR-16 P2**（VM/ENV 口径混合）、**IR-17 P2**（F1/F2/F4/F8 未入 22）；IR-13/14 关闭；IR-07 仍 FIXED_AWAITING_REVIEW；P0 全 OPEN；0 项 P1 关闭；L2；候选 C 未就绪。
- **Lead 决策（18:5x）**：
  - **IR-15**：主线按上述修 CI 诊断并定位 exit 101；WSL Ubuntu 可用于本地复现。
  - **IR-16**：VM/GHA clean runner 可作 clean VM/VM-offline **部分**证据（标虚拟、待实跑）；WSL 非 clean OS；真机/物理 UEFI/板卡/NPU/arm64/物理 air-gap 仍 ENV_BLOCKED；已更新 AGENTS/env-audit/17/release-notes/HANDOFF；verify/independent 复核。
  - **IR-17**：**F1/F2/F4/F8 登记 GAP-33**（已知语言边界，非 Gate-L 阻塞，D1/GL-04f 设计输入）；F3→GL-04f、F5→已文档化、F6/F7 正面；不改行为；docs 更新路由/请求；independent 复评。
  - F-01 默认等 F-03+Strict；L2 保持；R-09/GAP-31 不签核；P0 不 waiver；候选 C 待 F-03/Linux/证据/复评。
- **NPU（D104/D105/D106）**：1.0 NPU 按 D105 模拟/契约基线（GAP-32a，不要求硬件）；真实卡只做**华为 Ascend**（D106；其他品牌不承诺/不实现/不测试；首选 **PCIe 推理卡 Atlas 300I 系列**，开发板非必需；Linux+PCIe 槽/供电/散热+CANN；硬件数月后）；CANN 2025-08 起开源，但卡/驱动/固件厂商专有；当前仅设计 v0.1；**不得宣称已支持华为/任何 NPU**。
- **环境/VM 待资源**：Linux cloud image（Debian/Ubuntu ~0.3–0.7GB，Fedora/Rocky）需用户批准；Windows ISO/许可；gh/token（E-11）；F-03 后 clean VM 安装/升级/回滚/离线。
- **锁/工作树**：见 `git status`；docs task-13 WIP；只 add 自己 / `git commit --only`；不夹带他人 staged/WIP；门/锁规则不变。

## 下一步（按优先级）

1. **主线 B4-R6**：修 IR-15 CI（`set +e`/summary/分 crate）→ 完整日志/exit 101 定位 → 连续绿 + skip 审计 + 观察期退出；R-06 CI 回填；QEMU CI Stage1（观察）。
2. **修复**：F-03 重建 `dist/out`+sums+Inno+stage → `install-verify-artifacts -Strict` → F-01 关闭；F-02 余项/F-04/F-05 hook。
3. **docs**：GL-05 片段逐例（已验/未验/需上下文）；QEMU CI Stage1 跟进；F8/GAP-33 路由；GL-06 D0.8 仅在有意义时；IR-13 增量待复评。
4. **verify**：WSL/Ubuntu 首次启动后复扫；Linux 第4跑/新 run 日志+skip；F-03 clean VM 审计/证据刷新；VM 证据口径（IR-16）。
5. **independent**：待 F-03/Linux/证据后候选 C 复评；IR-15/16/17 复核；L2 限制；P0 不 waiver。
6. **用户**：打开 Ubuntu 完成首次用户名/密码（WSL 可用）；批准 cloud image/Windows ISO；gh/token；L2/L3、R-09/GAP-31、候选 C 时点。

## 关键索引

- 规则/阶段/待修：`AGENTS.md`、`规划清单/Man三环Gate清单.md`、`规划清单/Man语言-待修清单.md`
- 决策/规范：`设计文档/19`、17、22（GAP-33）、24、25（NPU）；历史：21、`docs/l6`、`docs/l7`、`docs/l9.5`
- 评审：`docs/l9.5/independent-review-*`；验证：`docs/l9.5/verify-*`、`release-*`、`linux-test-portability-*`；文档：`docs/l9.5/gl-05/06/07-*`、`docs/manual/**`
- 环境：`docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`（§6 重启后实况）
- 兼容/产品仓：`compat/README.md`；各产品仓 AGENTS/README/设计文档

> 历史详情见 git 历史；旧逐轮日志/重复 Lead 留言/重复副本已删；**更新请整份替换，不要追加旧副本**。
