# 独立评审 P19d/P20：R18/R19/R20 + B04 A 路径复核（P1 建议）+ D153 图标 + 状态（v22）（2026-12-24 12:13–12:5x）

> 角色：独立评审 AI `independent-review`（task-6；本任务 task-34，L2 只读）。触发：用户 12:1x “开始干活”→恢复 independent 线（D154）；Lead “P19d/P20…B04 等 verify v3.1 挂起修复/A/B 结果…P19d 可先审 R18/R19/状态，B04 结果后补”。范围：R18/R19/R20 WIP、B04 A 证据（v2 partial：注册表 unins001 + 陈旧对照；B 未跑）、D151/D152/D153/D154、D153 图标资产、C+3/发布/IR 状态；不代签/不发布/P0 不 waiver/L2。
> **结论（P19d/P20；不代签/不发布/P0 不 waiver/L2）**：
> - **B04（重点）→ 建议 P1（P2→P1）**：v2 partial 已给出 **A 真实用户路径证据**（`unins-A-registry.log` SHA `225b1826…`；脚本日志 `b04-repro-v2.log` SHA `b9d21cbd…`）：中断→重装后**注册表 `UninstallString`=`unins001.exe` → 卸载 `exit=0`（Inno：`Uninstallation process succeeded` / `Removed all? Yes`），但 `Failed to delete directory (145)` ×2，`prefix=True`，残留陈旧 `unins000.exe/.dat`**；陈旧对照 `unins000.exe` → `exit=1`/15s/残留全在（`unins000.dat,unins000.exe,unins001.dat,unins001.exe`）；fresh 对照 `exit=0/1s/全清`；**B（Start Menu）未执行**（v2 在 B 处因 `unins001.dat` 被占用导致 `Get-FileHash` 崩溃；v3.1 09:05–09:11 在 fresh 后挂起，外层 360s 超时，A/B 未跑；D152）；**A 已满足 P1 条件**（真实注册表路径成功退出却**静默残留 `unins000*`+目录**；违反零残留 D61；clean VM；非环境/脚本；失败点=重装/卸载未清理陈旧部分卸载器）→ **建议 FI-FIND-05 由 P2 候选升 P1；IR-41 由 P2 升 P1 OPEN**（仍**不关闭**；B/Start Menu 与 v3.1 修复复跑后 P19e 复核；若 B 更严重/数据丢失再评；**P0 不成立**：应用可卸/无数据丢失/安全/启动阻断）；**B04 保持 PARTIAL+候选**；29FI 27/2；readiness 4/24；F-03/F-02 OPEN；P0 不 waiver。
> - **R18/R19（已提交/回填；通过）**：R18 `681d8c10`（GAP-03 字段到字段 Vec 移动；borrow 59→**60**；测试 1791→**1792**；门 1134.3s/1792/0/6/146+QEMU 8/8；CI `6a657255` 仅 ci；release 未触发）；R19 `94fd5592`（GAP-03 字段到字段数组/聚合移动；borrow 60→**61**；测试 1792→**1793**；门 927.9s/1793/0/6/146+QEMU 8/8；CI `70f38784` 仅 ci；release 未触发；11:0x 恢复后）；**GAP-03 仍 OPEN；B6 不入 C+3；H3 非性能基准；仅 ci；dev-latest 已删；无 Release**。
> - **R20（已提交；门通过；CI/回填待）**：P19d 窗口内 12:1x 已提交 **`ff6bc1b3`**（双重/多重引用链；borrow 61→**62**；测试 1793→**1794**；`check.rs`/`borrow_soundness`/gap 文档/rounds/evidence/KNOWN_PITFALLS/HANDOFF）；manifest：**门尝试1 通过 11:57:44–12:14:00/976.5s/1794/0/6/146+QEMU 8/8**；**CI 待回填/提交回填进行中**；R21 待续；**门/CI 未回填前不按已收口/已核计**；P19e 核 CI（仅 ci/release 未触发）/回填。
> - **D153 图标（已核）**：`assets/brand/man-icon/man-icon.ico` **70,332 B、7 个尺寸 16/24/32/48/64/128/256**（SHA `7b72b228…`）；`man-icon-16..1024.png`、`man-icon-white-1024/512.png`、`preview.png`、`make_icon.py`、README；旧 D129 归档 `archive/d129-text-petals/`；源 `seed-sprout/seed-lycoris*`；**仅品牌资产**：C+3 归档未变（10/10、`98d3fd81…`）、C+2 9/9（`88ff6f05…`）；C+3/安装器/exe/快捷方式/编辑器/Pure 未接入/未重打包；manifest `icon`/AGENTS/HANDOFF/19 D153 已记；不发布；无新 IR。
> - **状态**：D151/D152 暂停→**D154 恢复**；IR-39/40 CLOSED；IR-28/29/35/38 OPEN；F-03/F-02 OPEN；F-04 CWL；C+3 内部冻结/未发布；发布冻结；dev-latest 已删/无 Release；无发布；29FI 27/2；readiness 4/24；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。**AGENTS/HANDOFF/manifest 待主线 R20 落库同步**（Lead 口径；R20 WIP 占 Dirty；AGENTS 12:1x 已记 D153/D154；HANDOFF/manifest WIP）；verify repro v3.1 修复/B 结果待落库 → P19e。
> - **v22 计数（无新 IR；IR-41 P2→P1）**：**41 发现；CLOSED_BY_REVIEW 24；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 3：IR-01/02/03；P1 1：IR-41；P2 4：IR-28/29/35/38）**；校验 24+1+4+4+8=41；P0 4（1/3）；P1 12（7/2/1/1/1）；P2 25（16/2/3/4）。

## 1. B04 A 路径独立审（v2 partial + 归档日志）

### 1.1 证据/哈希（P19d 独立复算）
| 文件 | 大小 | SHA256 | 位置 |
|---|---|---|---|
| `b04-repro-v2.log`（= docs `verify-winfi-b04-repro-v2-partial-log.txt`） | 4,922 B | `b9d21cbd5a6bf9a568afe87ee631a3ecea85cddc0a1476ee098d4e34dc29cd8e` | `Man大文件\winfi-round2-2026-12-24\b04-repro-v2-partial\` + docs |
| `unins-A-registry.log` | 61,491 B | `225b182662f7ecafa4146237315924cb23dde1c81f20d865d92a26d5221b3a48` | 同上归档（`SHA256SUMS` 匹配；docs 未入库） |
| `unins-fresh.log` | 61,591 B | `37c466115b2fad9ec5052e08d7e96dc2aa2e3744f5479791fb3dc20f2f4d8cd2` | 同上归档 |
| v3.1 partial（fresh clean；A/B 未跑） | — | — | `C:\ManVM\winfi-b04-repro-v31\`（progress/partial/unins-fresh/console） |

### 1.2 逐步事实（v2 partial 08:45:47–08:51:40；admin=true；Win11 VM）
- **fresh 对照**：`unins000.exe` → `exit=0 waited=1s prefix=False uninsFiles=`（clean）。
- **Scenario A**：C3 安装→等 `unins000` 出现后强杀→重装 rc0 →
  - **A-stale（陈旧 unins000 对照）**：`unins000.exe` → **exit=1、waited 15s、prefix=True、uninsFiles=unins000.dat,unins000.exe,unins001.dat,unins001.exe**（陈旧半卸载器失败，全残留）。
  - **A-registry（真实注册表 `UninstallString` → `unins001.exe`）**：**exit=0**；脚本 `waited=90s`（残留循环等满）→ **`prefix=True`、`uninsFiles=unins000.dat,unins000.exe`**。`unins-A-registry.log` 实证：`Original Uninstall EXE: unins001.exe`；删除文件/目录、清注册表/菜单；**`Failed to delete directory (145). Will retry later.`**（Start Menu 目录，随后重试成功；以及 `...\Programs\Man` 两次 `Failed to delete directory (145)`）；末尾 **`Uninstallation process succeeded.` / `Removed all? Yes` / `Log closed`**（08:46:46.835）→ **卸载器报告成功，但 `%LOCALAPPDATA%\Programs\Man` 及陈旧 `unins000.exe/.dat` 仍在**；随后脚本把 prefix 移到 `Man-b04-leftover-084818`。
- **Scenario B（Start Menu Uninstall target）**：未完成——在 B 重装后枚举 `unins*.dat` 时 `Get-FileHash unins001.dat` 报“being used by another process”崩溃（08:51:40 ERROR），B 未执行（v2 脚本 hash 锁缺口；v3.1 已修但 09:05–09:11 在 fresh 后挂起、A/B 未执行，D152）。
- **当前（12:2x）**：verify `5b8a4c64`（12:14）复盘 v3.1 挂起（停点=fresh uninstall 后/Save-State 前后；根因未定案）+ **v4 分段短版**（Mode A/B；无 fresh/log_tail/大状态；每步+Save 前后日志；安全 hash；硬超时；预算 120s；已备待跑）；**v4 已于 12:15:28 启动、12:16:00 mode A 开始**（`C:\ManVM\winfi-b04-repro-v4-run.log`），结果未回 → **P19e/补审**；A 证据仍为 v2 partial；B（Start Menu）待 v4。

### 1.3 独立判断/定级
- **真实路径失败/残留成立（A）**：注册表 `UninstallString`（Windows“应用和功能”/设置卸载路径）→ `unins001.exe` **exit0**，但**静默残留陈旧 unins000.exe/.dat + 目录**（`Failed to delete directory (145)`；卸载器自报成功）；**违反 D61 零残留**；clean VM；同环境 fresh exit0/1s/全清；陈旧对照 exit1；非环境/脚本（v2 脚本 A 段按注册表运行；exit0 由 unins001 返回）。
- **根因**：中断安装遗留部分 `unins000.exe/.dat`；重装新建 `unins001` 并更新注册表，但**未清理/未接管陈旧 unins000**；`unins001` 卸载日志不含陈旧 unins000 文件 → 删除目录失败（145）→ 残留；恢复/卸载路径未处理半卸载器状态。
- **定级建议**：**P1**（真实用户路径 + 静默残留 + 零残留违背 + clean VM 可复现 + fresh 对照通过；release-blocking for F-02/B04；非 P0：应用可卸载/无数据丢失/安全/启动阻断；非 P2：真实路径静默残留、非仅边角陈旧路径）。**FI-FIND-05 → P1**（由 P2 候选升级）；**IR-41 → P1 OPEN**（不关闭；B 未测、v3.1 修复/复跑未完成；若 B 更严重/数据丢失再评；**P0 不成立**）。**B04 保持 PARTIAL+候选**；29FI 27/2；readiness 4/24（notes 加 IR-41 P1；DEFECT 计数不变；verify/Lead 定）。
- **需 verify**：在 v2 review/29FI 中并入 A 结果与 P1 建议（B 仍待）；修 v3.1 挂起（fresh 后；查 PSDirect/进程/日志；非产品）；补 B（Start Menu）并复跑；归档 `unins-A-registry.log` 到 docs 或引用归档 SHA；`unins001`/`unins000` 日志证据与 SHA 保持；不写 29/29/不关 F-03/F-02。
- **需 repair/Lead**：登记 FI-FIND-05 P1（B04：中断→重装后用户路径卸载残留陈旧 unins000*；修：重装/卸载清理陈旧部分卸载器、确保零残留）；IR-41 P1；修复后复测 A/B + fresh 对照；B04 保持 PARTIAL 至修复验证；不发布。

## 2. R18/R19/R20 抽样

| 轮次 | 提交 | 增量 | 测试/门 | CI | 判定 |
|---|---|---|---|---|---|
| R18 | `681d8c10` | GAP-03 字段到字段 Vec 移动 `sa.v=sb.v`（+嵌套）；`check.rs` target_is_vec 字段源复制/静态重挂/字段杀 hp 空兜底 | borrow 59→**60**；测试 1791→**1792**；门 1134.3s/1792/0/6/146+QEMU 8/8 | `6a657255` 仅 ci；release 未触发 | 通过（限定；D151 暂停前收口） |
| R19 | `94fd5592` | GAP-03 字段到字段数组/聚合移动 `sa.a=sb.a`（+嵌套）；字段目标 RHS 字段地点复制/重挂/new_roots/聚合临时扩展 | borrow 60→**61**；测试 1792→**1793**；门 927.9s/1793/0/6/146+QEMU 8/8（11:12:27–11:27:55） | `70f38784` 仅 ci；release 未触发 | 通过（限定；11:0x 恢复后） |
| R20 | `ff6bc1b3`（P19d 窗口内提交） | GAP-03 双重/多重引用链 `&mut **r`/`&mut ***r2`；ref_bases 链式解析/R26 重写/直接重借用拒绝/祖先别名 | borrow **62**/测试 **1794**；门 976.5s/1794/0/6/146+QEMU 8/8（11:57:44–12:14:00） | **待回填**（CI 待） | 已提交/门通过；**CI/回填待 → 不计已核收口**（R21 待续；P19e） |

- 口径：GAP-03/GL-11c **仍 OPEN**；P0 不 waiver；H3 非性能基准；**B6 不入 C+3**；仅 core writer；R18/R19 CI 仅 `ci`/release 未触发；dev-latest 已删；无 Release；R20 WIP 不计；R18/R19 边界/未覆盖项已如实列（`s=S(v2)`/多级链/Holder 聚合/`*r` 双重引用等）。
- R20 已提交 `ff6bc1b3`、门通过（976.5s/1794/0/6/146+QEMU 8/8）；**CI/回填待**（manifest “CI 待回填；提交/回填进行中”）；R20 不计已核收口；P19e 核 CI（仅 ci/release 未触发）/回填/台账后审；R21 待续。

## 3. D153 图标资产 / D154 恢复 / 状态面

- **D153**：见上；ICO 7 尺寸（16–256；70,332B；`7b72b228…`）；PNG/白底母版/preview/make_icon/README；旧 D129 `archive/d129-text-petals/`；源 `seed-sprout/seed-lycoris*`；manifest `icon` 字段（chosen/design/assets/source/old archive/integration=not wired/note）；AGENTS/HANDOFF/19 D153；**C+3/C+2 归档未变**（10/10 `98d3fd81`；9/9 `88ff6f05`）；C+3/安装器/exe/快捷方式/编辑器/Pure 未重打包/改资源；不发布；repair task-35 仅“下一次构建准备”（未接入）；P0 不 waiver；L2。
- **D154**：用户 12:1x “开始干活”→解除 D151；主线 11:0x 已恢复（R19/R20）；verify B04 repro；docs GL-05/06/07 R16–R19；independent P19d/P20；repair 图标接入准备；C+3/发布冻结不变；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。
- **状态**：IR-39/40 CLOSED（P19b；dev-latest 已删/releases=[]/tags=[]；release.yml 停用；C+3 未上传）；IR-28/29/35/38 OPEN；F-03/F-02 OPEN；F-04 CWL；29FI 27/2；readiness 4/24；C+3 内部冻结；发布冻结；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。
- **待同步**：AGENTS/HANDOFF/manifest 待主线 R20 落库同步（R20 WIP Dirty；AGENTS 12:1x 已记 D153/D154；HANDOFF/manifest WIP）；manifest `open_ir` v21→v22（IR-41 P1；`open_p1=["IR-41"]`；`open_p2` 4）；`ir41.severity=P1`；`fi29` 27/2；readiness notes；19 **D155/D156**（P19d：B04 A/P1；IR-41 P1；R18/R19；R20 WIP；D153；v22）；verify 并入 A/P1、v3.1 修/B、归档；docs 下轮；R20 回填/CI；R21+；F-04 不动；发布冻结；无发布；P0 不 waiver；L2。

## 4. 计数（v22）

- **41 发现**：`CLOSED_BY_REVIEW` **24**（P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 16：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24/40/39）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4；`PARTIAL` 4；**`OPEN` 8**（**P0 3**：IR-01/02/03；**P1 1**：**IR-41**；**P2 4**：IR-28/29/35/38）。
- 校验：24+1+4+4+8=41；P0 4（1/3）；P1 12（7/2/1/1/1）；P2 25（16/2/3/4）。**无新 IR**；IR-41 P2→P1（A 真实路径残留证据）。
- **总判定**：**Gate-L NOT PASSED；1.0 未完成；C+3 内部冻结候选（非 release-ready/未发布）；发布冻结（D121–D126）；dev-latest 已删/无 Release；无发布；P0 不 waiver；L2**；29FI 27/2；readiness 4/24；F-03/F-02 OPEN；F-04 CWL；R18/R19 通过；R20 WIP；B04 PARTIAL+候选；IR-41 P1 OPEN（不关闭）。

## 5. 已核/待核/需 Lead·verify·用户

- **已核**：R18/R19 evidence/门/CI/边界；R20 已提交 `ff6bc1b3`/门通过（CI/回填待，不计已核收口）；B04 A raw/日志/归档哈希/fresh 对照/A-stale；D153 图标资产/ICO/归档/C+3 未变；D154 恢复；IR-39/40；C+3/C+2 归档；发布冻结；29FI 27/2；readiness 4/24；19 D151-D154。
- **待核（P19e/补审）**：B04 v4 分段（Mode A/B）结果、B（Start Menu）、A 复现/修复验证；R20 CI/回填（门 976.5s/1794/0/6/146+QEMU 8/8；已提交 `ff6bc1b3`）；R21+；IR-28/29/35/38；F-03/F-02；docs R16–R19 下轮；AGENTS/HANDOFF/manifest R20 同步；`unins-A-registry.log` docs 引用/归档；v3.1/VM 清理。
- **需 Lead/verify/用户**：
  1. **Lead**：IR-41 **P1**（升级）；FI-FIND-05 **P1**；manifest `open_ir` v22/`ir41`/`independent_commit`=P19d；19 **D155/D156**；AGENTS/HANDOFF（B04 A/P1；R18/R19 CI；R20 WIP；D153；v22）；R20 落库同步；发布冻结/无发布；P0 不 waiver；L2。
  2. **verify**：B04 A 并入 review/29FI（P1）；修 v3.1 挂起；补 B（Start Menu）+ 复跑；归档 `unins-A-registry.log`（已在 `Man大文件\...\b04-repro-v2-partial\`，SHA256SUMS 匹配）；B04 保持 PARTIAL；不写 29/29/不关 F-03/F-02。
  3. **repair**：FI-FIND-05（P1）修复（重装/卸载清理陈旧 unins000*；零残留）；修复后 A/B/fresh 复测；不发布/C+3 冻结。
  4. **用户**：B04 B/Start Menu 窗口（若需）；其余无新增。
  5. **不动**：F-04 结论/限制/签核；29FI 27/2；readiness 计数；C+2/C+3/归档；F-03/F-02；发布冻结；P0 不 waiver；L2；Gate-L/1.0 不宣称。

## 6. 证据

- B04：`docs/l9.5/verify-winfi-b04-repro-v2-partial-log.txt`（= `b04-repro-v2.log`；`b9d21cbd…`）；归档 `Man大文件\winfi-round2-2026-12-24\b04-repro-v2-partial\{b04-repro-v2.log,unins-A-registry.log(225b1826…),unins-fresh.log(37c46611…),SHA256SUMS}`；`C:\ManVM\winfi-b04-repro-v31\*`（v3.1 partial；fresh clean；A/B 未跑）；`docs/l9.5/verify-winfi-round2-v2-review-2026-12-24.*`（P19c 更正；9:04）；19 D150/D151/D152；`C:\ManVM\winfi-b04-repro-v31-run.log`（09:05–09:11 超时）。
- R18/R19/R20：`681d8c10`/`6a657255`；`94fd5592`/`70f38784`；`gap-03-field-to-field-vec-move-2026-12-24.md`；`gap-03-field-to-field-array-move-2026-12-24.md`；WIP `gap-03-double-ref-chain-2026-12-24.md`（untracked）；`mainline-40-rounds-2026-12-23-b6.md`（R18/R19/R20）；manifest stage B6-R20/fi29 27/2/open_ir v21。
- D153：`assets/brand/man-icon/`（ICO/PNG/白底/预览/make_icon/README；旧 D129 归档）；`29851d4a`、`3161b016`；manifest `icon`；AGENTS/HANDOFF/19 D153；C+3 10/10（`98d3fd81`）、C+2 9/9（`88ff6f05`）。
- 状态：19 D151–D154；AGENTS 12:1x；IR-39/40 CLOSED；release.yml 停用；dev-latest 已删/无 Release；无发布；P0 不 waiver；L2。
- 范围：只读；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+2/C+3；未跑门/构建/VM；未干扰 VM/repro；锁 11:54:58 未抢/未释。

## 7. 签署与限制

- 本意见为独立评审 L2 只读复核（P19d/P20；task-34）：R18/R19 通过（限定）；R20 已提交 `ff6bc1b3`/门通过、CI/回填待（不计已核收口）；**B04 A 真实路径证据成立 → 建议 P1（FI-FIND-05/IR-41 由 P2 升 P1；仍 OPEN/不关闭；B/Start Menu 与 v3.1 修复复跑待 P19e）；B04 保持 PARTIAL；P0 不成立**；D153 图标资产定稿/未接入；D154 恢复；**v22：41 发现；CLOSED_BY_REVIEW 24；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 3：IR-01/02/03；P1 1：IR-41；P2 4：IR-28/29/35/38）**；29FI 27/2；readiness 4/24；F-03/F-02 OPEN；F-04 CWL；C+3 冻结；发布冻结；无发布；P0 不 waiver；L2；**不代签**发布/验收、不宣告 29/29/F-04 全过/F-03/F-02 关闭/C+3 release-ready/发布/Gate-L 通过/1.0 完成。
- 仅写 `docs/l9.5/independent-review-*`。
