# 待修专项第 464 轮（修复 AI 新窗口 463–502 第 2 轮）：F-07 发布说明重写 —— 旧草案（2026-12-12）按 D90/D92/D103 与 2026-12-22 实况更正（2026-12-22）

> 修复 AI 新窗口（463–502）第 2 轮；项目 **464**；goal 轮次头 2/40。
> 来源：待修 **F-07 发布说明/公告更新**：修正 `release-notes-1.0.md` 历史草案（MITNC、D48 不做签名、Gate-L/真机/平台实况、哈希、回滚）；不写“已发布/可用/真机全验”。
> 范围：`docs/l7/release-notes-1.0.md`（对外说明底稿）；**不碰语言核心/CI/主线 WIP**；不改其他共享文档/台账。

## 1. 旧草案的问题（2026-12-12 第 57 轮；已多处过期）

- 许可证仍写 **MIT**（现 D92=**MITNC-1.0**，`b59fb3d`/2026-12-21）。
- 把 **1.0 冻结**写成既有事实（`§10`「冻结记录」「带 waiver 的 1.0 冻结」；现口径：**Gate-L 未过/无发布/1.0 未完成**，不另设冻结门，D90/D103）。
- 把 **L8/L9 列为 1.x**（D88/D90/D103 起属当前 1.0 本体；D103 1.0 含全部设计清单项、无排除项）。
- **slim-only** 口径（`§11`「dist/package.ps1 仍只打 slim…缺 full 包体」已过期：full 自包含已落，D53 默认 full；slim 仅 developer preview）。
- 测试/性能/产物数字（935 条、1.002 中位、portable+deb 分发）为 12-12 快照；平台实况（CI 未实跑、无 rpm/Inno、Linux 仅 QEMU+Alpine）已过期。
- 缺：D103 全范围与当前 P0 状态、真实负载基准口径与 `shifts` waiver 现状、独立评审 L2 结论、F 组发布线缺口（F-02/F-03/F-05/F-06）、回滚现状、SBOM/许可元数据（F-01 修后）。

## 2. 修（重写 `docs/l7/release-notes-1.0.md`；保持“草案/非发布公告”定位）

结构（10 节）：① 许可证 MITNC-1.0（SPDX `LicenseRef-MITNC-1.0`、source-available 非 OSI、排除 Anthropic、F-01 元数据已修、旧资产待 F-03 重建）；② 1.0 范围（D103 无排除项；主线先/其他后；硬平台边界与非目标；Android 已删；版本口径无已发布）；③ 发布形态与资产（dev-latest 滚动预发布：full/portable zip、linux tar.gz、deb、rpm、Inno exe、SHA256SUMS(+linux)；**候选资产不自洽（portable 旧/Inno 未列）→ F-03**；哈希以发布页/候选审计为准不手写；**D48 不签名**；SBOM SPDX 2.3 非签名）；④ 平台与验收实况（Windows 门最近通过（数值以 manifest/HANDOFF 为准）；Linux full 观察期未绿不计 GAP-25/L-01/1.0；真机/干净 VM/Fedora/RHEL/离线/arm64 ENV_BLOCKED；独立评审 L2 NOT PASSED/13 项/0 关闭）；⑤ 性能（真实负载 6 项 + `bench/real/`；仍缺项；`shifts` <0.95 为 OQ-17-01 waiver 非修复）；⑥ 四条要求摘要与安全红线（GAP-03/07 未关不得宣称安全子集无 UB）；⑦ 已知限制与缺口（P0、GL-11、GAP-24、GAP-21、`lanc test` 非目标、F 组发布线缺口、回滚、平台）；⑧ 兼容性与迁移（edition "1" 唯一；迁移未实现；无已发布不承诺跨版本兼容）；⑨ 回滚（**未定义/未演练（R-11/F-02）**；未演练不得宣称可回滚）；⑩ 修订记录（2026-12-22 F-07 更正点）。
- **不写**“已发布/可用/真机全验/1.0 完成”；不手写当前测试数/诊断码/哈希（引 manifest/HANDOFF/发布页）；保留 `shifts` waiver 与 D48 不签名；对已知/未验项如实。

## 3. 验证（只读核对 + 对照）

- **旧稿核对**：`git show HEAD:docs/l7/release-notes-1.0.md` 含 `MIT` 多处、`§10 冻结`、`L8/L9 的 1.x 内容`、`dig`/`935 条`、`slim` 结论 → 均为过期口径（对照 D92/D103/manifest/HANDOFF）。
- **新稿静态检查**：① 关键口径齐全——`MITNC-1.0`/`LicenseRef-MITNC-1.0`、`D48`/不签名、`Gate-L 未过`、`无任何已发布版本`、`1.0 未完成`、`Linux full` 观察期、`ENV_BLOCKED`、`shifts` waiver、`回滚`/`R-11`、`F-02/F-03/F-05/F-06`、`哈希`；② 禁用句检查：无“已发布/可用/真机全验/1.0 完成”正向断言（仅以否定/禁止形式出现）；③ 无手写当前测试数/诊断码/哈希；④ UTF-8 无 BOM、LF、无控制字符。
- **事实来源**：`HANDOFF.md`（17:31 去重版 + 17:5x 更新）、`status/manifest.json`、`docs/l9.5/release-checklist-2026-12-22.md`（R-10 要求）、`docs/l9.5/verify-release-readiness-*.json`、`docs/l9.5/release-fault-injection-2026-12-22.md`、dev-latest 资产快照（2026-12-22 09:55Z 核对：portable zip 为 12-12 旧产物、Inno 未列 SHA256SUMS 等）。
- 未执行：打包/安装/回滚演练（F-02/F-03/F-04 范围）；本文件只改对外说明底稿。

## 4. 待修清单同步

- 删除 **F-07** 行；F-02/F-03/F-04/F-05/F-06 保留；不在本轮加新条目。

## 5. 主线 / 发布 / 计数（2026-12-22 18:5x）

- 主线 **B4-R5** 进行中（以 HANDOFF/台账为准）；B4-R4 收口 `d78d3c94`（Windows 门 1749/0/6/146/912.6s；Linux full 首跑 preflight 已修，新 run 待回填）；**Gate-L 未过、无发布、1.0 未完成**。
- 发布：dev-latest 最近一次成功 `afd2f32f`（09:55:40Z）；`0ad68c9d`（F-01）release in_progress（09:56:27Z 起）→ 后续回填；portable zip 仍 12-12 旧产物（F-03）。
- 计数：本轮不改测试数；以 `status/manifest.json` 为准。
- 边界：F-07 只修发布说明草案；不宣称发布/可用/真机全验/1.0 完成；实际打包/干净环境/回滚演练仍由 F-02/F-03/F-04 与 verify-release 完成。
