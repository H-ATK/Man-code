# HANDOFF — 当前状态 / 下一步 / 待用户决定（2026-12-27 10:2x；D293）

> 当前值只认 `status/manifest.json` + 本文件；历史在 19/台账/`docs/l9.5`/git。瘦身前副本：`C:\Users\20823\Desktop\Man大文件\token-slim-2026-12-27\`。

## 当前状态
- **命名决定（D310）**：终端应用 **`ManTerm`**（`manterm`；可选短别名 `mterm`；中文“Man 终端”）；Shell **`ManShell`**（`mansh`）；**`CLI` 仅通用术语**（Command-Line Interface），不作产品/可执行名；**未实现/未冻结**（Pure/Gate-S、编辑器 Gate-E 未过，不写实现）；不新增 Gate/不改 1.0/BOMB。
- **CI 清盘修复已验证（D308）**：`2f97fb82` 清盘后 CI run `52055687562`（`41b8d0ff`）**success 4/4**（linux-full 绿；对照 `b8b8ea4f` 未清盘仍失败）；保持全部私有；**R28 已回填（未 clean 待 P35h 2A/verify R28）；R29 已回填（未 clean 待 P35i/verify R29）；R30 WIP**；CI API 需认证。
- **GitHub 可见性（D302）**：`H-ATK` 13 仓中 **11 个非 fork 已转私有**（Man-code/editor/Pure/驱动/UI/dsh-memory-store）；`dsh-usage` 按用户要求保持公开；**fork `awesome-dsh-plugin` 仍公开**（GitHub 422“Public forks can't be made private”）；fork `awesome-dsh-plugin` 按用户决定保留公开（D303）；无 Pages、无删除；Gitee 镜像不变。
- **B9 29/40**：R1–R29 已收口（R21–R27 clean；R25 `c91b5f27`/回填 `5325e630`；R26 `58bb550b`/回填 `0dbc5d5b`；R27 `5037e4ca`/回填 `e91b498e`；R28 `f0c8a803`/回填 `5ffd80d2`；**R29 已收口** `9f29ef6b`/回填 `7cad988a`；门 928.6s/1891；CI attempt1 windows DAP 偶发→attempt2 `52059086531` 4/4；后续 `f1c06c70` run `52060732333` 4/4；borrow 159；P35h 2A/verify R28、P35i 预报告/verify R29 待）；R30–R40 待。
- **P35=R21–R30**：R21–R27 clean（D301/D307；verify R27 `da260a35`）；R28/R29 已收口待复核；**P35h 2A/verify R28、P35i 预报告 `1a26b2d8`/verify R29 待**；R30 待。
- **IR-83 [P0] OPEN**（v56 不变：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）；R24 收口 C + CFG 路径敏感；**R25 已修 R21 4 FP + 容器 API 裸局部移动 + P35d a/b/c 字段路径 CFG 敏感**；**R26 已修 P35e A–E 容器字段/元素来源 + R21 ① 实参/聚合字段部分移动**（R26 clean D301）；**R27 已修 `vec_get` 值聚合元素复制出（E0507）+ Format/Print 字段读取（E0382）**（R27 clean D307；verify `da260a35`）；**R28 已修 `vec_extend` 聚合切片复制出（E0507/E0508）+ 闭包 env 字段读取边界**（门 929.2s/1890；CI 4/4；待复核/verify）；**R29 已修 `vec_get` 值聚合共享标量读链（P35g FP；`vec_get(vv,0).inner.r.a` 读/格式化读允；绑定/整体/传参/可变借用仍拒）**（门 928.6s/1891；CI attempt2 4/4；待复核/verify）；残留→R30+ 观察：闭包整根 env 捕获部分移动后目标/兄弟读 FP、`vec_get(vv,0).arr[0]` Index 读 FP、`return t.0`/`return w`（v1 无生命周期 GAP）、Vec-of-agg/`HashMapGet`、复杂重初始化；不新开 IR、不关闭。
- **Gate-L NOT_PASSED**（GL-11 未完成；GL-04a 部分/GL-04b–f 未做；GL-08 仅 G8-0/G8-3；GL-09/GL-10 未过；GL-05/06/07、GL-01、COMMON-01 未完成；spec_gaps 31/3）；Gate-E `BLOCKED_BY_GATE_L`；Gate-S `BLOCKED_BY_GATE_E`；**1.0 未完成**；无发布。
- **P34** 终稿 `c2c632e2`；verify R11–R20 10/10（354 checks）；P33+P34 10/10 归档；verify R24 完成。
- **Gitee 镜像**：`CopperCoin/man-lang`（显示名 `Man语言`；私有；默认 main；SHA-1 转换；HEAD `33ee2db7`；2765 commits；快照本地 `7e682e8f`；仅 main；无 tag/Release/candidate/WIP；origin GitHub 不变；镜像目录 `Man大文件\gitee-sha1-mirror`；后续同步需重跑转换）。**Gitee PAT 已撤销/删除**（仅建仓用；未落盘；后续仅 SSH）；**`dsh-usage` 公开镜像已完成**：`https://gitee.com/CopperCoin/dsh-usage`（公开；main `ebb28a0`+6 tags+**6 releases/11 assets**；HTTPS 200；11/11 附件校验匹配；**临时 PAT 已由用户撤销/删除**；origin GitHub 不变；D297/D298/D299）。

## 活跃线 / 任务
- **mainline**：R29 已收口（`9f29ef6b`/回填 `7cad988a`；CI attempt2 4/4；linux-full 清盘绿）→ **R30 WIP**；新加速规则：门前定向预检（`real_bench`/`sort_heap`、`borrow_soundness`、l-borrow/l-mir/l-hir、clippy）+ 定向通过后先 push 使 CI 与全量门并行；两者都成功才算 clean；每轮全量门/CI/回填/L2 不变；同族 IR-83 残留/FP 直接入 IR-83/台账并带下一轮（不关 IR）；新 P0 族/新 IR 报 Lead。
- **independent task-106（P35）**：R21–R24 已核；**R25–R26 批次**；P0/新 FP 即时报；同族 IR-83 可直记；不碰 WIP/锁/门；不自行关 IR。
- **verify task-107（P35）**：R24 已核；**R25 待**；批次每 2 轮；独立探针/Rust/回归/borrow/R-12；不代签。
- **docs task-108**：**完成/验收** `3c170f08`（3 文件 docs-only；R21–R26/P35a–P35f/verify R21–R26；残余 0；不含 R27+；教程/HTML/Gitee/GitHub 不在本批）；**task-109 建**（R27–R30 批次；等 verify/clean；减小批次）。
- **repair**：待命；GAP-35 OPEN；task-62 待窗口。
- task-105 完成（`4338af84`）；task-99/100 完成；P35 task-106/107；docs task-108 pending。

## 下一步
1. R29 回填完成 → P35i + verify R29 → Lead 记 R28/R29 clean → R30 WIP。
2. R28 观察重点：`return t.0`/`return w`（v1 无生命周期 GAP）、未覆盖 Rvalue 变体、`VecExtend`/Vec-of-agg/`HashMapGet`、复杂重初始化、闭包 env 字段捕获；新 P0 族才登记。
3. docs task-108 按 R21–R25 批次（等 R25 clean/verify R25；减少文件数）。
4. Gitee 镜像更新：在下一批次后重跑 SHA-256→SHA-1 转换（含 D290–D293）；当前快照 `7e682e8f`。
5. 新节奏（D293）：D 记录每 2–3 轮/批一条（≤10 行）；AGENTS/HANDOFF 每 5 轮/里程碑；manifest 仅当前字段；Lead 事件驱动（约 15 分钟/消息）；Agent 报告 ≤12 行；docs 每 5–10 轮、减小批次。

## 待用户决定（未明确同意前不做）
- Gitee 后续同步节奏/是否公开。
- C+4/C+5/下一候选、正式发布、编辑器提前、白帽启动、Pure 范围调整、任何 waiver/范围变更。
- 无用户明确同意：不发布/不 waiver/不改 1.0/BOMB 全清单。

## 红线 / 口径
- P0 不 waiver；L2；全量门/CI/独立复核/verify 不可省；不删证据；不宣称 Gate-L/1.0 完成；发布冻结 D121–D125；C+4 冻结/C+5=A；GAP-35 OPEN。
- 当前 B9 收口 29/40（R21–R27 clean；R28/R29 待复核）；R30 WIP；Goal active/armed；不阻塞。
