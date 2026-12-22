# Man 语言开发 · 交接文档（新窗口第一读）

> 2026-12-22 Lead 整理（17:56 再次去重，IR-14 REOPENED）：**只保留一份当前内容**；旧历史/重复副本/旧 Lead 留言已删（git 历史可查）。**规则看 `AGENTS.md`；决策看 `设计文档/19`；当前值看 `status/manifest.json`。**
> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**，见根目录 `LICENSE`；source-available，非 OSI 开源/FSF 自由软件；排除 Anthropic。
> ⚠️ **IR-14 二次复现**：主线 B4-R4 收口（`d78d3c94`）把 4 份 17:31 旧副本又追加进 HANDOFF（8 份→去重→5 份）。**更新 HANDOFF 必须整份替换当前内容，禁止追加/复制旧副本；脚本更新先截断再写**；Lead 已再次去重（5 份→1 份）。历史在 git。

## ▶ 用户恢复（2026-12-22 17:20）

- 暂停结束，恢复工作；不再自动暂停；下次暂停由用户指示。
- **主线**：B4-R4 已收口；**B4-R5 继续**（`d78d3c94` 记录）；按 GAP-25/GL-11/P0/证据重生成/Linux full 继续。
- **修复 AI**：**F-01 `0ad68c9d`、F-07 `3a46d68e` 已提交**；F-05/F-06 正在做（`dist/provenance.ps1`、`docs/l6/repair-465-*`、`docs/l7/release-candidate-audit.md` WIP）；F-02/F-03/F-04 待做（F-04 需环境）。**F-01 暂不关闭**：Lead 默认等 F-03 候选资产重建 + `install-verify-artifacts -Strict` 审计后再关（用户可改）；F-07 release notes 已独立核对、不写已发布。
- **并行/评审**：`task-8` 完成 `604a927f`（D0.5 8 模块/2,287 行/42 tests；QEMU 3/3；HTML 303,194）；`task-10` 五期进行中（D0.6 `undo_redo`、QEMU `interrupt/user_uart` WIP）；`task-7` verify **完成**（`3d902d7c` 交接包/postf01 审计）；`task-9` independent **完成**（`afbceb14`/`dc8b5415` 矩阵/复评计划）；不抢门。
- **Lead**：协调/评审；NPU 设计已补（D104/25/GAP-32）；独立评审 L2 已出（`bf31096b`）。

## 1. 当前状态（2026-12-22 18:01）

- **Gate-L 未过；无已发布版本；1.0 未完成**（D103：1.0 = Gate-L + 全部设计清单项、无排除项；主线先/其他后；BOMB-01 既有清单不变）。
- **主线 B4**（`docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`）：
  - R1 `0f19c1d7`（lower 快速路径；tests 1747；门 914.2s）
  - R2 `a76930d7`+`008a7da8`（resolve 快路径；tests 1749；门 913.2s）
  - R3 `66f84b78`+`e7249d7e`+`45c11e59`（R-06 最小 CI 接入 + M-02 manifest 刷新；tests 1749；门 996.5s；14:00 暂停后停止）
  - **R4 完成** `afd2f32f` + `d78d3c94`（**Linux full v1 CI job 观察期 + A-02/A-03/A-04/A-06 测试适配**；Windows 门 1749/0/6/146/912.6s；**Linux 首跑 run `51025163299` 失败在 Preflight**，缺 `qemu-system-riscv64/32`，未进测试阶段；`d78d3c94` 追加 `qemu-system-riscv` 修复并触发新 run 待回填；**未绿前不计 GAP-25/L-01/1.0**；`linux-full` 仍 `continue-on-error` 观察期）。
  - **B4-R5**：`d78d3c94` 记录继续；当前无主线 WIP/构建在跑；等它下一轮/台账回填。
- **独立评审 L2（`bf31096b` task-6 + `afbceb14`/`dc8b5415` task-9）**：**Gate-L NOT PASSED / 1.0 NOT COMPLETE / NOT READY TO RELEASE**；**P0 全 OPEN**（IR-01 Gate-L/1.0；IR-02 GAP-03/07/25 仍 PARTIAL 无关闭证据；IR-03 29/29 故障注入 executed=0、P0 损失无安装级证据）；P1：IR-04 PARTIAL（regen stale 12/ok 0/missing 2/drift 8；候选 C 未冻结；原始门日志未归档）、IR-05 OPEN（Linux 首跑 preflight 失败/新 run 待）、IR-06 OPEN/ENV_BLOCKED、IR-07 `FIXED_AWAITING_REVIEW`、IR-08 OPEN（F-03/F-02/F-05/F-06）、IR-09 PARTIAL（L2 受限/无 L3）；P2：IR-10/11/12 PARTIAL；**IR-13 CLOSED_BY_REVIEW**（docs `604a927f` HTML 303,194/`fa3dd66f…`、26/26、19/19、QEMU 3/3）；**IR-14 CLOSED_BY_REVIEW**（HANDOFF 单份 57 行；再追加即重开）。
  - **IR-05**：Linux full 首跑 `51025163299` 失败在 preflight（缺 `qemu-system-riscv64/32`，未进测试）；`d78d3c94` 加 `qemu-system-riscv` 修复、新 run 待回填；观察期不计通过。
  - **IR-07**：F-01 `0ad68c9d` 已提交；verify postf01（`license_sbom.mismatch=False`、REL-01→EVIDENCE_PRESENT、DEFECT 5→4）；独立核对 sbom/rpm/夹具/stage LICENSE/SBOM→MITNC，stage 仅剩 file-hash-mismatch LICENSE/sbom + commit-mismatch（属 F-03）；**仍待 F-03 重建+Strict 后关闭（Lead 默认）；F-03 开放**。
  - **IR-13**：**CLOSED_BY_REVIEW**（docs `604a927f`；HTML 303,194/`fa3dd66f…`；md 重建一致；26/26、19/19；QEMU 3/3；GL-05/06 仍未完成）。
  - **IR-14**：**CLOSED_BY_REVIEW**（Lead `60742ee8`/`cd285e26` 去重单份；现 57 行/1 H1；再追加旧副本即重开）。
  - `task-9` 已提交 `afbceb14`/`dc8b5415`（response-matrix/rereview-plan/recheck/response-status）；矩阵/复评计划/待决项见文件；**L2 保持，L3 由用户定**；候选 C 冻结后复评。
- **修复（F）**：F-01 `0ad68c9d`、F-07 `3a46d68e` 已提交；**F-05/F-06 WIP**（`dist/provenance.ps1`、`docs/l7/release-candidate-audit.md`、`docs/l6/repair-465-*`）；**F-02/F-03/F-04 待做**（F-04 需环境）；F-01 默认等 F-03 重建+Strict 审计后关闭；F-03 开放。
- **并行**：
  - docs `task-8` 已验收 `604a927f`（D0.5 2,287 行/42 tests；QEMU 3/3；18 §7 BI PASS）；`task-10` 五期 WIP（D0.6 `undo_redo.man`、QEMU `interrupt/user_uart`、脚本/示例更新）；IR-13 已关闭。
  - verify `task-7` **完成**（`3d902d7c`：Linux full v1 交接包/补丁建议/GHA 草案/preflight+skip audit；F-01 postf01 审计；事实索引；待 Linux 新 run 日志/F-03 后再审计）。
- **NPU**：D104/25/GAP-32（`06970eb3`）；仅设计 v0.1；无实现/真实硬件/性能/认证；**不得宣称已支持 NPU**；OQ-NPU-01 待用户。
- **环境/CI**：Linux 全量 = GHA Linux full + 主线可移植性 spike（用户批准）；R-06 最小接入已落、CI 实跑待回填；本机无 WSL/Docker/Linux VM；QEMU 在 `C:\Program Files\qemu`；真机/干净 VM/Fedora/RHEL/离线/arm64 ENV_BLOCKED。
- **锁/工作树（18:01）**：**锁空闲、无 cargo/check/QEMU**；docs `task-10` 与修复 F-05/F-06 有 WIP（未提交，勿动）；independent/verify 已停；主线 B4-R5 待继续；**只 add 自己文件 / `git commit --only`，勿带他人 staged/WIP**。

## 2. 下一步

1. **修复/验证**：F-05/F-06 收尾提交；F-03 候选资产重建 + `-Strict` 审计（F-01 关闭前置）；F-02/F-04；verify 在 F-03/Linux 新 run 后复核；F-01 暂不关。
2. **主线**：B4-R5；Linux full 新 run 回填（首跑 preflight 失败 → 修复后待绿）；M-01 证据重生成；后续 GAP-25/GL-11/P0；**HANDOFF 更新不得追加旧副本**。
3. **docs**：task-10 五期（D0.6/GL-05 余项/QEMU CI 提案/F1–F6 路由）；IR-13 已关；不宣称 GL-05/06/07 关闭/≥5k。
4. **verify**：A-02..A-06 补丁建议/GHA 配置；F-01 后 `install-verify-artifacts`/`verify-release-readiness` 只读复核；F/M/L/E 更新。
5. **independent-review**：task-9 已完成（矩阵/复评计划；IR-13/14 关闭；F-01 待 F-03）；**候选 C 冻结后再派复评**；L2 保持、L3 由用户定；P0 不 waiver。
6. **Lead**：HANDOFF 去重（完成）；22/manifest/release notes 刷新；候选 C 冻结/复评编排；**P0 不 waiver**；L-09..L-11、R-09 签核待用户/Lead。
7. **用户待定**：L2/L3 定级；F-01 关闭范围（默认等 F-03）；真机/NPU 硬件；CI/环境；候选 C 时点；R-09/GAP-31 签核。

## 3. 关键索引

- 规则：`AGENTS.md`｜Gate/阶段：`规划清单/Man三环Gate清单.md`｜待修：`规划清单/Man语言-待修清单.md`
- 决策/规范：`设计文档/19`、17、22、24、25（NPU）；历史：21、`docs/l6`、`docs/l7`、`docs/l9.5`
- 计划：`BOMB-01全栈首发清单`、`全栈炸弹首发与野蛮生长`、`Man-App应用版路线`、`Man语言暴力测试规划`
- 技术坑位：`KNOWN_PITFALLS.md`；并行：`规划清单/Man并行AI分工与协作.md`
- 评审：`docs/l9.5/independent-review-*`；验证：`docs/l9.5/verify-*`、`release-*`、`linux-test-portability-*`；文档：`docs/l9.5/gl-05/06/07-*`、`docs/manual/**`
- 兼容：`compat/README.md`；编辑器/Pure/UI/驱动：各仓 AGENTS/README/设计文档

> 历史详情见 git 历史；旧逐轮日志/重复 Lead 留言/重复副本已删；**更新请整份替换，不要追加旧副本**。
