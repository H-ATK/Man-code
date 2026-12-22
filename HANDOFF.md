# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理（17:56 再次去重，IR-14 REOPENED）：**只保留一份当前内容**；旧历史/重复副本/旧 Lead 留言已删（git 历史可查）。**规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；source-available，非 OSI 开源/FSF 自由软件；排除 Anthropic。
> ⚠️ **IR-14 二次复现**：主线 B4-R4 收口（`d78d3c94`）把 4 份 17:31 旧副本又追加进 HANDOFF（8 份→去重→5 份）。**更新 HANDOFF 必须整份替换当前内容，禁止追加/复制旧副本；脚本更新先截断再写**；Lead 已再次去重（5 份→1 份）。历史在 git。

## ▶ 用户恢复（2026-12-22 17:20）

- 暂停结束，恢复工作；不再自动暂停；下次暂停由用户指示。
- **主线**：B4-R4 已收口；**B4-R5 继续**（`d78d3c94` 记录）；按 GAP-25/GL-11/P0/证据重生成/Linux full 继续。
- **修复 AI**：**F-01 正在修**（用户 17:48 确认；17:55:58 接管锁，owner `repair-ai pid=32732 round=463 F-01`）；WIP：`dist/sbom.ps1`、`dist/linux/make-rpm.py`、`dist/windows/install-smoke.ps1`、`docs/l7/acceptance-18.8.md`、`docs/l6/repair-463-*`；**未提交/未验证，F-01 仍开放**；验证/独立评审通过前不关闭。
- **并行/评审**：`task-7`（verify Linux/发布线）、`task-8`（docs D0/QEMU/HTML）、`task-9`（独立评审响应矩阵/复评）；均在等锁/收尾；不抢门。
- **Lead**：协调/评审；NPU 设计已补（D104/25/GAP-32）；独立评审 L2 已出（`bf31096b`）。

## 1. 当前状态（2026-12-22 17:56）

- **Gate-L 未过；无已发布版本；1.0 未完成**（D103：1.0 = Gate-L + 全部设计清单项、无排除项；主线先/其他后；BOMB-01 既有清单不变）。
- **主线 B4**（`docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）：
  - R1 `0f19c1d7`（lower 快速路径；tests 1747；门 914.2s）
  - R2 `a76930d7`+`008a7da8`（resolve 快路径；tests 1749；门 913.2s）
  - R3 `66f84b78`+`e7249d7e`+`45c11e59`（R-06 最小 CI 接入 + M-02 manifest 刷新；tests 1749；门 996.5s；14:00 暂停后停止）
  - **R4 完成** `afd2f32f` + `d78d3c94`（**Linux full v1 CI job 观察期 + A-02/A-03/A-04/A-06 测试适配**；Windows 门 1749/0/6/146/912.6s；**Linux 首跑 run `51025163299` 失败在 Preflight**，缺 `qemu-system-riscv64/32`，未进测试阶段；`d78d3c94` 追加 `qemu-system-riscv` 修复并触发新 run 待回填；**未绿前不计 GAP-25/L-01/1.0**；`linux-full` 仍 `continue-on-error` 观察期）。
  - **B4-R5**：`d78d3c94` 记录继续；当前无主线 WIP/构建在跑；等它下一轮/台账回填。
- **独立评审 L2（`bf31096b`，task-6）**：**Gate-L NOT PASSED / 1.0 NOT COMPLETE / NOT READY TO RELEASE**；13 项发现（P0×3：GAP-03/07/25 未关、29/29 故障注入未执行；P1×6：证据过期、Linux full、真机/环境、F-01、F-03、L2 限制；P2×4）；**0 项关闭**；独立复核 verify/docs 声明属实、无把计划写成完成。
  - **IR-05**：Linux full 首跑失败在 preflight → 保持 OPEN；新 run 待回填；观察期不计通过。
  - **IR-07**：F-01 WIP 已见（sbom/rpm/install-smoke fixture → MITNC），未提交/未验证，保持 OPEN。
  - **IR-13**：桌面 HTML 已在 docs 工作树重建（303,194 B，与独立重建一致）；**未提交** → `FIXED_AWAITING_REVIEW`。
  - **IR-14**：HANDOFF 又被追加 4 份旧副本 → REOPENED；Lead 已再次去重（本文件）；待复核。
  - `task-9` 4 个文件就绪（response-matrix/rereview-plan/recheck/response-status），等锁空闲提交；**锁当前是 repair-ai F-01（17:55:58 接管，非 stale），不要清/不要抢**。
- **修复（F）**：F-01 正在修（`repair-ai` 持锁；`dist/*` WIP；未提交）；F-03 资产重建、F-02/F-05..F-07 待后；F-01 以提交+verify+independent 复评后才能关闭。
- **并行**：
  - docs `task-8`：D0 扩展（selection/search/command_history/file_tree/lsp_msg）、QEMU 示例与 `manual-qemu-verify.ps1`、教程/HTML/证据均在 WIP；待提交/复评（HTML 即 IR-13）。
  - verify `task-7`：Linux 可移植性 spike 已交；A-02..A-06 适配方案/补丁建议、GHA 配置草案、F-01 后审计、晚间 JSON/事实索引；待锁窗口提交/复核。
- **NPU**：D104/25/GAP-32（`06970eb3`）；仅设计 v0.1；无实现/真实硬件/性能/认证；**不得宣称已支持 NPU**；OQ-NPU-01 待用户。
- **环境/CI**：Linux 全量 = GHA Linux full + 主线可移植性 spike（用户批准）；R-06 最小接入已落、CI 实跑待回填；本机无 WSL/Docker/Linux VM；QEMU 在 `C:\Program Files\qemu`；真机/干净 VM/Fedora/RHEL/离线/arm64 ENV_BLOCKED。
- **锁/工作树（17:56）**：锁 `owner=repair-ai F-01`（17:55:58）；docs/verify/reviewer 有各自 WIP（未提交）；主线无 WIP/构建；**只 add 自己文件，勿带他人 WIP**。

## 2. 下一步

1. **修复 AI**：完成 F-01（sbom/rpm/stage/许可元数据 + 重生成 + 验证证据）；提交后由 verify 只读复核 + independent 复评；F-03/F-02/F-05..F-07 随后。
2. **主线**：B4-R5；Linux full 新 run 回填（首跑 preflight 失败 → 修复后待绿）；M-01 证据重生成；后续 GAP-25/GL-11/P0；**HANDOFF 更新不得追加旧副本**。
3. **docs**：提交 D0/QEMU/HTML/教程/证据（IR-13 复评）；task-8 收尾。
4. **verify**：A-02..A-06 补丁建议/GHA 配置；F-01 后 `install-verify-artifacts`/`verify-release-readiness` 只读复核；F/M/L/E 更新。
5. **independent-review**：锁空闲即提交 4 文件；复核 IR-14 去重、IR-13/F-01/F-03/Linux 首跑；响应矩阵/复评计划；**L2 保持，L3 由用户定**。
6. **Lead**：HANDOFF 去重（完成）；22/manifest/release notes 刷新；候选 C 冻结/复评编排；**P0 不 waiver**；L-09..L-11、R-09 签核待用户/Lead。
7. **用户待定**：L2/L3 定级；真机/NPU 硬件；CI/环境；候选 C 时点。

## 3. 关键索引

- 规则：`AGENTS.md`｜Gate/阶段：`规划清单/Man三环Gate清单.md`｜待修：`规划清单/Man语言-待修清单.md`
- 决策/规范：`设计文档/19`、17、22、24、25（NPU）；历史：21、`docs/l6`、`docs/l7`、`docs/l9.5`
- 计划：`BOMB-01全栈首发清单`、`全栈炸弹首发与野蛮生长`、`Man-App应用版路线`、`Man语言暴力测试规划`
- 技术坑位：`KNOWN_PITFALLS.md`；并行：`规划清单/Man并行AI分工与协作.md`
- 评审：`docs/l9.5/independent-review-*`；验证：`docs/l9.5/verify-*`、`release-*`、`linux-test-portability-*`；文档：`docs/l9.5/gl-05/06/07-*`、`docs/manual/**`
- 兼容：`compat/README.md`；编辑器/Pure/UI/驱动：各仓 AGENTS/README/设计文档

> 历史详情见 git 历史；旧逐轮日志/重复 Lead 留言/重复副本已删；**更新请整份替换，不要追加旧副本**。
