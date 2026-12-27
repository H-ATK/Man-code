# AGENTS.md — 开工须知（AI 规则唯一入口；2026-12-25 瘦身版）

> 许可证：**MITNC-1.0（MIT + NO CLAUDE，SPDX `LicenseRef-MITNC-1.0`）**；source-available，非 OSI/FSF；排除 Anthropic。见 `LICENSE`。
> **当前阶段（2026-12-27 10:2x）**：**工作中（D292；goal active/armed；B9 R1–R40；Gitee 私有镜像已建）**；**B9 24/40（R1–R24 收口；R24 clean：门 871.4s/1886；CI `52039860571` success 4/4；borrow 154；P35d `7e682e8f`；verify R24 `3135f624` 58/58；R25 WIP）**；**IR-83 [P0] OPEN（v56 不变：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）——R24 clean；容器 API FN（`vec_push(vv,w2); w2` 源再用 E0382）+ 字段路径线性/复杂路径 + R21 4 FP + `return t.0`/`return w`→R25+；IR-83 保持 OPEN、不新开 IR**；**R25 WIP（不写 R25 结果）；P35=R21–R30（R21/R22/R23/R24 clean；P35e/verify R25 待）；R26–R40 待**；**Gitee 私有镜像 `CopperCoin/man-lang`（显示名 `Man语言`；SHA-1 转换；HEAD `33ee2db7`；2765 commits；快照 `7e682e8f`；仅 main；无 tag/无 Release；origin GitHub 不变；PAT 请撤销；D291）**；**docs task-105 完成/task-108**；**B8 归档 29/40**；repair 待命；C+4 冻结/C+5=A；GAP-35 OPEN；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。**
> **决策全文在 `设计文档/19`；历史/长报告在 19/台账/`docs/l9.5`/git；旧版归档 `Man大文件\token-slim-2026-12-25\`。本文件只留规则/当前阶段。**


## 0. 先读什么
1. `HANDOFF.md`（当前状态/下一步/待用户决定；≤8KB）
2. `status/manifest.json`（当前值；≤30KB；只读需要的字段）
3. 本文件
4. `规划清单/Man三环Gate清单.md`（Gate/阶段；只读当前相关段）
5. `规划清单/Man语言-待修清单.md`
6. `设计文档/19`（决策；按需查 §，不整篇读；本文件未列的历史决策以 19 为准）→ 对应规范章（01–25）
- 当前值只认 `manifest.json` + `HANDOFF.md`；21/`docs/l6`/`docs/l7`/`docs/l9.5` 是历史/证据；不要从历史数字猜。
- B7 台账：`docs/l9.5/mainline-40-rounds-2026-12-24-b7.md`；IR 报告 `docs/l9.5/ir-*-2026-12-25.md`；P27 `independent-review-p27-*`。

## 1. 当前口径（D103 + D108–D113 + D171–D191；全文 19）
- **1.0 = Gate-L 语言核心 + 其余全部设计清单项**（D103；D171 A：BOMB-01 = 1.0 全清单；W2/P5/完整U5/GAP-26/长尾等前置；硬平台/未来新项/服务器 D108/Xtensa Tier3 D109/GAP-32b 除外）。**缺一项不算 1.0；不发布**；发布仅用户决定，D121–D125 冻结（无 GitHub Release/dev-latest；内部包仅本地）；其他 GitHub 源码/提交/CI 正常。
- **D108/D109**：服务器线删除；聚焦嵌入式（32/64；8/16、XT/AT 硬边界；Cortex-M0+/M3/M4/M7/M33、RV32/RV64 优先）+ 独立生态；Xtensa（ESP32/S3）Tier3 规划、不入 Gate-L/1.0 must。
- **顺序/范围**：Gate-L → Gate-E → Gate-S；Gate-L 未过不写编辑器/UI/驱动/Pure 实现；Gate-E 未过不写驱动/嵌入式 UI/Pure/ISO B0；主线核心先，其他线后；D179 当前主攻=语言+编辑器；D183 Pure 保留 1.0/BOMB、慢速（不永久移除）；其他线暂缓；D170 恢复审计已完成；不新增 Gate/语法/第六模式/方言；BOMB Must 不删，不静默加 Must。
- **D112/D113**：Pure 默认应用 Firefox（隔离 Linux VM/PCK）/图片/视频 + 目录/构建白名单；桌面外壳/垃圾桶/任务栏/菜单/Alt+Tab/开机动画；**未实现**；D108 安全/可追踪硬 NFR；不夸大绝对安全。
- **D174**：ZRG-01/GAP-34 删除、优化停止、不实施/不合并；默认 release/兼容不变；D173 0-risk 保留；不恢复。
- **D178**：C+4（pinned `7539ff37`）冻结留档/不验收/不重打/不发布/final DEFERRED；**C+5=A 不做**；下一内部候选等 B7 40/40 或 Gate-L；C+3/C+2 不动；**R23–R28/B7 R1–R18 不进 C+4**。
- **D180**：更新安装=**先卸载旧版再安装新版**（语言+编辑器；禁止覆盖安装/新旧混放；保留用户工程/配置；旧卸载失败中止；Inno/tar/deb/rpm）；**GAP-35 OPEN/未实现/未验收**；不宣称已支持；repair task-62 待窗口。
- **D185/D186**：白帽/安全工具并入 Pure 统一系统可选组件（默认不装；安装时可选/默认不勾；可后加/卸；不做独立白帽 OS；不进 TCB/默认启动/默认网络）；工具未来应做扫描/渗透/CTF/逆向/审计取证/漏洞研究/PoC/授权凭据测试/隔离靶场等；**仅明确不做 DDoS/CC/DoS 直接拒绝服务攻击工具/服务**；不做未授权攻击/攻击型黑产/破坏性投放；合法授权/隔离/合规；**用户选 A：不列入 1.0/BOMB、不阻塞**；白帽工具待 Pure 系统开发（Gate-S+）再写；当前未设计/未实现/未排期；Kali 动机：不是另一个 Kali，日常可用性优先，工具来源可混合（Man 原生/隔离 Linux VM·PCK/兼容层，待评估）；D184r 工具范围；不写攻击操作细节/教程/“已支持/已纳入 1.0”。
- **D196**：按用户「按你推荐来」：**Ethernet/WiFi/蓝牙列入 1.0 Must（有限 HCL；Ethernet 先、WiFi/蓝牙后；芯片清单 Lead 提案，用户 2026-12-25「先这样」按提案先行）**；**2D Canvas/软件基线必做、GPU U4 可选、60fps 不承诺所有硬件**；BOMB 新增 BOMB-DRV5/BOMB-UI8、SYS2 网络；设计章 Pure 26/27 v0.1（`7ceef88`/`576576b`；未实现/未冻结；评审/冻结待安排）；其他 AI 已由 D197 恢复；不新增 Gate；不宣称已实现。
- **D195**：设计先行——驱动/连接与渲染/动画/视效**先设计冻结契约/接口/验收，再实现**；清单 `docs/l9.5/pure-design-freeze-drivers-render-2026-12-25.md`；不实现/不宣称已支持；**1.0/BOMB 范围已由 D196 确认**；其他 AI 已由 D197 恢复；设计 26/27 评审/冻结待安排。
- **D194**：Pure 日常可用驱动要求——网络/以太网、WiFi、蓝牙必须适配；**D196 已按用户批准纳入 1.0/BOMB（BOMB-DRV5；有限 HCL；Ethernet 先）**；需补驱动路线/芯片支持列表/固件/栈/真机验收；不宣称已支持；驱动库 post-Gate-E；Pure 慢速。
- **D292**：R24 verify `3135f624` + **R24 clean 由 Lead 记**（门 871.4s/1886；CI `52039860571` 4/4；borrow 154；P35d `7e682e8f`；58/58；Rust 29=11+18；C 5 + CFG 6）；容器 API FN→R25+；IR-83 保持 OPEN；v56 不变；R25 WIP；不预判 v57。
- **D291**：Gitee 私有镜像 `CopperCoin/man-lang`（显示名 `Man语言`；SHA-1 转换；`33ee2db7`；2765 commits；仅 main；无 tag/无 Release；origin GitHub 不变；PAT 已用于建仓、请撤销；后续需重跑转换；D291）。
- **D290**：B9-R24 收口 24/40（`7948b14d`/回填 `425bf856`；门 871.4s/1886 PASS；CI `52039860571` success 4/4；borrow 154；测试 1886；R24 未 clean）；P35d 新 FP (a)(b)(c)→R25+；IR-83 保持 OPEN、不新开 IR；v56 不变；R25 WIP；不预判 v57。
- **D289**：R23 verify `18a2c67c` + **R23 clean 由 Lead 记**；容器 API FN（`vec_push(vv,w2); w2` 源再用 E0382）→R25+；P35c 更正核实；R24 修 `7948b14d`（C + CFG 路径敏感；测试 1886/borrow 154；R24 未 clean）；IR-83 保持 OPEN、不新开 IR；v56 不变；不预判 v57。
- **D288**：docs task-105 验收 `4338af84`（16 文件 docs-only；R20/P34 批次；D280–D281；未写 R21+/IR-83/v56；未碰教程/HTML/核心；residual 0）；task-105 complete；task-108 建（P35 docs：R21/R22/R23+P35a–c+verify R21–R23+IR-83 残留→R24+）；R23 未 clean；R24 WIP；v56 不变；不预判 v57。
- **D287**：B9-R23 收口 23/40（`650a1863`→门尝试1 失败 `sort_heap`→`622dd121` 修→门尝试2 905.1s/1885 PASS；CI 尝试1 `52035541707` 失败→`52037024022` success 4/4；回填 `6c0454e1`；borrow 153；测试 1885；R23 未 clean）；P35c 新残留 C（元素目标←字段来源源再用 E0382）→R24+；残留 5/5→6/6；FP→R24+；IR-83 保持 OPEN、不新开 IR；v56 不变；R24 WIP；不预判 v57。
- **D286**：R22 verify `9b5dc63a` + P35b 2A `f771757f`；**R22 clean 由 Lead 记**（门 850.7s/1884；CI `52032601148` 4/4；P35b `ebe12520`；verify R22 58/58；Rust 29=20+9；11 收口/更正；残留①③ 4 + A 3 + B 2→R23+；路径 FP）；IR-83 保持 OPEN、不新开 IR；v56 不变；R23 WIP；不预判 v57。
- **D285**：B9-R22 收口 22/40（`57d4ac22`/回填 `9bc74c9f`；门 850.7s/1884 PASS；CI `52032601148` success 4/4 attempt1；borrow 152；测试 1884；IR-83 残留 2/5 + `sa.w=w`/`sa.arr[0]=w`/`sa.w.inner=w` 已修；更正 R22 残留②；P35b 新 FN A/B→R23+；IR-83 保持 OPEN、不新开 IR；R22 未 clean；v56 不变；R23 WIP；不预判 v57）。
- **D284**：R21 verify `8532d40b` + **R21 clean 由 Lead 记**；6 真 FN 收口；4 保守 FP（`sa.w.inner`/`sa.w`/`w2.inner`/`let h=t.0`→R22+）；5 残留 FN→R22+；**更正 `sa.w=t.0` 非 FP**（P35a/D283 误记；R21/Rust 均允）；IR-83 保持 OPEN、不新开 IR；v56 不变；R22 WIP；不预判 v57。
- **D283**：B9-R21 收口 21/40（`968b7b7c`/回填 `70a53ce5`；门 905.3s/1883 PASS；CI `52029651798` success 4/4 attempt1；borrow 151；测试 1883；**IR-83 保守部分收口**；R21 未 clean；P35a 追加残留→IR-83 保持 OPEN、不新开 IR；v56 不变；R22 WIP；不预判 v57）。
- **D282**：**IR-83 [P0] OPEN**（v56：83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41）——含 `&mut` 嵌套聚合按值复制出地点→双独占别名（Rust E0508/E0507/E0382）；R21 WIP 保守部分收口（元素/字段/元组/数组/实参投影）；残留裸局部 FN + 保守 FP→R22+；R21 未提交/未 clean；IR-83 不关闭；P35=R21–R30（task-106/107）；docs task-105 在途；不预判 v57；不发布/P0 不 waiver/L2。
- **D281**：**P34 收口（B9 R11–R20 10/10）**——P34 终稿 `c2c632e2`；verify R11–R20 10/10（354 checks；R16–R19 `3bb9b12a`；R20 `28b211a5`）；P34a–P34j；R17 更正保持；无新 IR/FN；**R20 clean 由 Lead 记**（门 814.9s/1882；CI `52026559901` success 4/4；回填 `ee41d1e5`；P34j `04cba34e`；verify R20 `28b211a5`）；B9 20/40；**B9-R21 WIP**（`crates/l-borrow/src/check.rs`；lock 07:57:25）；P35=B9 R21–R30（task-106/107）；task-99/100 完成；docs task-105 在途；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D280**：B9-R20 收口 20/40（`76c4cb33`/回填 `ee41d1e5`；AGENTS fix `0d66d3e2`；门 814.9s/1882/0/6/146+QEMU 8/8 PASS；CI `52026559901` success 4/4 attempt1；borrow 150；测试 1882；仅测试/无代码改动；17 允+2 拒；深层兄弟/写兄弟矩阵；同叶/跨元素同叶写仍拒；无新 FP/FN/IR；R20 曾停顿后恢复；R20 未 clean）；P34 R11–R20 全 20 轮收口；P34j/verify R20 待 → P34 终稿（10/10）；B9-R21 WIP；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D279**：goal round 2/45；R20 WIP 只读观察——`borrow_soundness.rs` +85 行测试库 `nested_sibling_probe_bank_r20`（未提交；注释称无代码改动；深读/自读/跨元素/跨数组/w×arr+写兄弟区；同叶/跨元素同叶写仍拒；无新 FP）；R20 仍未收口；block 需第 3 轮；B9 19/40；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D278**：goal round 1/45；R20 仍停顿（06:38:37；lock 05:51:37 无进程；不写结果）；block 被拒（需 3 连续 goal round）；Lead 出 `docs/l9.5/b9-r20-r40-continuation-plan-2026-12-27.md`（R20 恢复检查表 + P34/P35/P36 批次）；B9 19/40；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D277**：P34g 2A `686afbcb`（R17 过宽更正）；docs `8240b81c`；R20 仍停顿；goal block 被拒（需 human turn/goal round），下一 goal round 若仍停则标 blocked；task-105 hold；B9 19/40；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D276**：docs interim 批次 `8240b81c`（16 docs-only；verify R16–R19/R17 更正/P34 interim 2A/R20 停顿；未写 R20 结果）；task-105 保持 in_progress/hold、不另建 task-106；R20 仍未收口；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D275**：P34 interim 2A `10f41ab7`（含 verify R16–R19 `3bb9b12a` 与 R17 过宽更正；仍 9/10、非终稿）；R20 仍未收口；P34 终稿等 R20；docs task-105；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D274**：verify R16–R19 批次 `3bb9b12a`（R16 26/26、R17 26/26、R18 26/26、R19 24/24；borrow 146–149；R-12 11/11；无新 IR/FN）；**R17 过宽更正**（arr→w/w→w.s/arr→arr.s R16 已允；R17 实际仅 w→arr/w→arr.s）；R20 未收口；P34 interim `b0f8b535`（9/10，非终稿）；P34 终稿等 R20+verify；docs task-105；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D273**：P34 中期汇总 `b0f8b535`（interim，非终稿；R11–R19 9/10；verify R16–R19 待/进行中；R20 未收口）；verify R16–R19 进行中（06:26 rust results；无最终报告）；R20 仍停顿；docs task-105 hold；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D272**：P34 终稿口径：等 R20+verify（10/10）；允许 interim R11–R19（9/10，非终稿）；R20 未收口；verify 先做 R16–R19；docs task-105 hold；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D271**：R20 停顿核查（06:22–06:23）：R20 自 05:53:43 后无 fix/报告/回填/门产物；lock 05:51:37 无进程；**R20 未收口；B9 保持 19/40**；verify 先做 R16–R19 批次；docs task-105 hold；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D270**：B9-R19 收口 19/40（`3686ad55`/回填 `838578dc`；门 789.4s/1881；CI `52012068123` success 4/4；borrow 149；**下标后嵌套兄弟字段 `&mut` 放行**（同叶/跨索引同叶/借根仍拒；B7-R3 容器整体借用保持）；本轮未发现新 FP；无新 IR/FN；P34i `ba16b2ed`；verify R16–R19 待）；B9-R20 WIP；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D269**：B9-R18 收口 18/40（`a4a37aea`/回填 `ae57ff22`；门 800.9s/1880；CI `52009625686` success 4/4；borrow 148；**嵌套结构兄弟字段放行**（同字段/同元素/跨索引/借根仍拒；B7-R3 容器整体借用保持）；本轮未发现新 FP；无新 IR/FN；Rust 对照探针初版 p3 复用致 E0499 已更正；P34h `a220f38e`；verify R16/R17/R18 待）；B9-R19 WIP；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D268**：B9-R17 收口 17/40（`7b9c9458`/回填 `525485c7`；门 771.4s/1879；CI `52007057496` success 4/4；borrow 147；**字段引用链兄弟区 `&mut` 放行**（同字段/同元素/跨索引/借根仍拒；B7-R3 容器整体借用保持）；本轮未发现新 FP；无新 IR/FN；P34g `5a9f3712`；verify R16/R17 待）；B9-R18 WIP；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D267**：B9-R16 收口 16/40（`8abe93ea`/回填 `d7e364e7`；门 779.8s/1878；CI `52004571143` success 4/4；borrow 146；**Vec 死亡可变持有者放行**（逃逸/被借/后续使用/容器别名仍拒）；w→arr `&mut` FP→R17+；无新 IR/FN；P34f `4e0f1542`；verify R16 待）；B9-R17 WIP；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D264**：B9-R15 收口 15/40（`f2757418`/回填 `fce62e43`；门 809.0s/1877；CI `52001846488` success 4/4；borrow 145；verify `2f67a01a` 44/44；**同字段名跨数组字段互斥借用放行**；w→arr &mut、Vec 死亡/循环可变持有者 FP→R16+；无新 IR/FN；R14 1 diff 预期；R13–R1/B8/B7 0 diff；探针更正）；B9-R16 WIP；P34e 待；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D262**：B9-R14 收口 14/40（`6d6c3e4a`/回填 `e8efee58`；门 828.0s/1876；CI `51999215688` success 4/4；borrow 144；verify `5aac0be2` 48/48；**结构兄弟字段互斥借用放行**；w→arr &mut、Vec 死亡/循环可变持有者 FP→R16+；无新 IR/FN；R13 22/R12..R1/B8/B7 0 diff）；B9-R16 WIP；P34d 待；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D261**：**B9-R13 clean**（CI 重跑 `51996376635` success 4/4，head `7e1d62b9`，11m22s；回填 `e512e303`/台账 `b0ab2876`；attempt1 仅 windows-latest DAP 偶发；verify `9b46b21c`；P34c `f15168af`/1A `983b508e`；门 808.3s/1875；borrow 143）；B9 13/40；B9-R16 WIP；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D256**：B9-R12 收口 12/40（`f0b5d74c`/回填 `05202acf`；门 825.2s/1874；CI `51991914221` success；borrow 142；verify `ded1f5f6` 40/40；**活跃共享借用+只读访问放行**；活跃可变/共享+`&mut` 仍拒；**Vec 共享+读 R13 已修；Vec 死亡可变持有者/循环可变持有者 FP→R15+**；无新 IR/FN；R11 1 diff 预期；R10–R1/B8/B7 0 diff；Rust base 更正 p3/q3）；B9-R13 WIP；P34b 待；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D254**：B9-R11 收口 11/40（`25d6e991`/回填 `59f09965`；门约 807s/1873；CI `51987157446` success；borrow 141；verify `930e2388` 38/38；死亡持有者借用 F_FN2/F_FN3/dead shared/dead method 放行；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；Vec 死亡可变持有者/循环可变持有者 FP→R15+；无新 IR/FN；探针更正；R10 2 diff 预期；R1–R9/B8/B7 0 diff）；B9-R12 WIP；P34a 待；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D253**：**P33（B9 R1–R10）收口归档 10/10 PASS**（verify `6a0d9dcd`；independent P33j/终稿 `965e2fb8`；IR-80/81/82 CLOSED；无 B9 遗留 OPEN P0；残留 NLL 死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；Vec 死亡可变持有者/循环可变持有者 FP→R15+；task-92/93 完成；P33j 全量重扫未完成、0 diff=verify）；B9 10/40；B9-R11 WIP；**P34=B9 R11–R20 启动（task-99/100/101）**；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D252**：B9-R10 收口 10/40（`9131995e`/回填 `50c6e1aa`；门 799.3s/1872；CI `51984219172` success；borrow 140；verify `6a0d9dcd` R10 44/44；**P33 终稿 10/10 PASS**；G1/G4/G5/G8b/G9b/G10/G11 放行；NLL 死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；Vec 死亡可变持有者/循环可变持有者 FP→R15+；R10 无新 IR/FN；0 diff）；B9-R11 WIP；P33j 待；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D251**：B9-R9 收口 9/40（`034556fa`/回填 `9c3a72df`；门 781.0s/1870；CI `51981052868` success；borrow 138；verify `85e8d379` 44/44；P33i `099a12b6`；**字段读下标无关根 G2/G3/G6 放行**；**D13 更正非 FP=E0503 对齐；G7 R8 已允**；**无关根实参 G1/G4/G5/G8b/G9b R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；Vec 死亡可变持有者/循环可变持有者 FP→R15+**；R9 放宽实参新 FN 已回退 P-261；无新 IR；0 diff）；B9-R10 WIP；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D249**：B9-R8 收口 8/40（`7910c7d4`/回填 `e14aa219`；门 773.0s/1869；CI `51977521469` success；borrow 137；verify `1711b54c` 38/38；P33h `a3b1eb37`；**RB4 动态下标 FP 收口**；无新 IR；**D13 更正非 FP（E0503 对齐）；无关根实参 R10 已修；死亡借用根 R11 已修；活跃共享借用 R12 已修；Vec 共享+读 R13 已修；Vec 死亡可变持有者/循环可变持有者 FP→R15+**；R7 RB4 探针更正；R1–R7/B8/B7 0 diff）；B9-R9 WIP；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D248**：B9-R7 收口 7/40（`91b62647`/回填 `4f240ea0`；门 786.4s/1868；CI `51975097287` success；borrow 136；verify `44316d4b` 40/40；P33g `7b114354`；**array X3/X4 FP 收口**；无新 IR；**RB4 动态下标已收口（B9-R8；字段读下标：无关根放行（R9）；D13 更正非 FP；无关根实参 R10 已修；死亡借用根 FP）**；R1–R6 各 2 diff 预期；B8/B7 0 diff；B7 66 R7 0 diff）；B9-R8 WIP；v55 不变；不预判 v56；不发布/P0 不 waiver/L2。
- **D246**：**IR-82 → CLOSED_BY_REVIEW [P0]**（B9-R6 `0ca19b69`/回填 `25e428a3` 保守收口；verify `bdf438a5`；independent P33f `9376e426`；H1/H2/H3/H5/H11/I6 改拒；I2 R5 已拒更正；array X3/X4 FP→B9-R7+；B7 66 诊断变化分类不变）；**v55 82/CLOSED 66/OPEN 7（P0 3；P2 4；closed 67；P0 44/41）**；B9-R6 收口 6/40（门 810.9s/1867；CI `51972248274` success；borrow 135）；B9-R7 WIP；R8–R40 待；docs task-96；不预判 v56；不发布/P0 不 waiver/L2。
- **D245**：B9-R6 收口 6/40（`0ca19b69`/回填 `25e428a3`；门 810.9s/1867；CI `51972248274` success；borrow 135；verify `bdf438a5` 48/48；I2 更正确认；B7 66 诊断变化 E-BORROW-CONFLICT→E-ASSIGN-IMMUTABLE 分类不变）；B9-R7 WIP；IR-82 仍 OPEN（P33f 待）；array X3/X4 FP→B9-R7+；v54 不变；不预判 v55；不发布/P0 不 waiver/L2。
- **D244**：**IR-82 [P0] OPEN**（B9-R6 经共享引用字段显式 `&mut *s.r`/`*s.r = …` FN；H1/H2/H3/H5/H11/I6 B9-R5 允→R6 改拒；Rust E0596/E0594；I2 R5 已拒更正；`deref_behind_shared` 保守收口；R7+ 根解析；未关闭）；**v54 82/OPEN 8（P0 4：IR-01/02/03/82；P2 4；closed 66；P0 44/40）**；B9-R6 WIP `0ca19b69` 门运行中；B9 5/40；array X3/X4 FP→B9-R7+；不预判 v55；不发布/P0 不 waiver/L2。
- **D243**：**IR-81 → CLOSED_BY_REVIEW [P0]**（B9-R5 `8275f102`/回填 `33bed442` 保守收口；verify `33b3cd11`；independent P33e `a9aada7b`；D1/E1/E3b/F6/F1/E2/E3 改拒；array X3/X4 FP→B9-R6+）；**v53 81/CLOSED 65/OPEN 7（P0 3；P2 4；closed 66；P0 43/40）**；B9-R5 收口 5/40（门 791.0s/1866；CI `51969817624` success；borrow 134）；B9-R6 WIP；R7–R40 待；docs task-96；不预判 v54；不发布/P0 不 waiver/L2。
- **D242**：**IR-81 [P0] OPEN**（B9-R5 发现经共享引用调 `&mut self`/写 `&mut` 字段 FN；D1/E1/E3b/F1/F6/E2/E3 B9-R4 允→R5 改拒；Rust E0596/E0594；`behind_shared_ref`/`vec_index_immutable` 保守收口；R6+ 根解析；未关闭）；**v52 81/OPEN 8（P0 4：IR-01/02/03/81；P2 4；closed 65；P0 43/39）**；B9-R5 WIP `8275f102` 门运行中；B9 4/40；array X3/X4 FP→B9-R6+；不预判 v53；不发布/P0 不 waiver/L2。
- **D241**：B9-R4 复核/verify 完成（P33d 通过；verify `67f53b0e`；38/38；Rust 19=6 拒+13 允；0 diff；无新 IR）；**B3/B6 R3 已允（R4 报告已更正）**；array X3/X4 FP→B9-R5+；B9 4/40；B9-R5 WIP；P33 R1–R4 复核/verify；docs task-96；v51 不变；不预判 v52；不发布/P0 不 waiver/L2。
- **D240**：B9-R4 收口 4/40（`22bf0702`/回填 `14d14947`；门 825.4s/1865；CI `51967012510` success；borrow 133；经 `&mut` 引用字段赋值不再要求 `let mut w` FP 修复；R21 S4 报告更正；无新 IR；array X3/X4 FP→B9-R5+）；**B9-R5 WIP**；docs task-95 `f07acda7` 完成/task-96；v51 不变；不预判 v52；不发布/P0 不 waiver/L2。
- **D239**：**IR-80 → CLOSED_BY_REVIEW [P0]**（B9-R3 `b127669d`/回填 `1c54e2e1` 保守收口；verify `6c31c0c9`；independent P33c `b1ff8601`；M4/N4/N8/P1/P2/P3/P4 改拒；array X3/X4 FP→B9-R5+）；**v51 80/CLOSED 64/OPEN 7（P0 3；P2 4；closed 65；P0 42/39）**；B9-R3 收口 3/40（门 862.9s/1864；CI `51964280244` success；borrow 132）；B9-R4 WIP；R5–R40 待；docs task-95；不预判 v52；不发布/P0 不 waiver/L2。
- **D238**：**IR-80 [P0] OPEN**（B9-R3 发现循环回边字段引用读+根 FN；M4/N4/N8/P1/P2/P3/P4 B9-R2 允→R3 改拒；Rust E0503；`loop_uses_any` 可达表保守收口；R4+ 根解析；未关闭）；**v50 80/OPEN 8（P0 4：IR-01/02/03/80；P2 4；closed 64；P0 42/38）**；B9-R3 WIP `b127669d` 门运行中；B9 2/40；array X3/X4 FP→B9-R5+；docs task-94/95；不预判 v51；不发布/P0 不 waiver/L2。
- **D237**：**B9-R2 收口 2/40**（`7fa90759`/回填 `e958ce17`；门 827.5s/1863；CI `51961728155` success；borrow 131；S7/S7b/S7c R1 拒→R2 允；S7e/S7f R1 已允（报告更正）；S7d/S7g 拒；array X3/X4 FP→B9-R5+（B9-R3 修循环回边 FN/IR-80 候选）；无新 IR；P33b `36116c04`）；**B9-R3 WIP**；docs task-94 `33e72048` 完成；task-95；verify R2 待；v49 不变；不预判 v50；不发布/P0 不 waiver/L2。
- **D236**：B8/P32 归档收尾完成（task-90 `91d2d834`/task-91 `f1df908c`；P32 最终 R22–R29；R30–R31 未跑）；**B9-R1 复核/verify 通过**（P33a `b0933123`/verify `680605c7`；44/44；Rust 22=8 拒+14 允；S4/S5/S6 修；S7 嵌套+array X3/X4→B9-R2+；无新 IR；0 diff）；B9 1/40；**B9-R2 WIP**；P33 R2–R10 待；v49 不变；不预判 v50；不发布/P0 不 waiver/L2。
- **D235**：用户 21:55「恢复」；新 goal `goal-84f6ab9d-6827-4038-bbb1-7589d818721e` active/armed（B9 R1–R40 自动续跑；max 45）；**B9 1/40（B9-R1 收口 `f2b1c0c0`/回填 `ed41b771`；门 943.3s/1862；CI `51953235872` success；borrow 130；B9-R2 WIP）**；B8 归档 29/40（R30–R40 未跑）；P32 归档 R22–R29（R29 verify 待）；P33（task-92/93/94）启动；array X3/X4 + S7→B9-R2+；v49 不变；不预判 v50；不发布/P0 不 waiver/L2。
- **D233**：**暂停（用户 2026-12-26 21:0x「本轮结束后先暂停」「先暂停」）**；B8 在 R29 收口后暂停（R1–R29 已收口 29/40=72.5%；R29 `78d71113`/回填 `00fd1cdf`；门 928.0s/1861；CI `51950369896` success；borrow 129；**R30–R40 未开始；恢复需用户明确指令**）；P32 R22–R29 已复核（P32g `3fc06e4c`）；R29 verify 待补；docs `1c62c5d4`（至 R29 WIP）；暂停后 TEMP 曾见 b9r1-probe（无提交/无进程；不视为 B9/R30）；v49 不变；array X3/X4 FP→R30+；不发布/P0 不 waiver/L2。
- **D232**：B8 R28 收口（`298aac98`/回填 `ba536795`；门 941.6s/1860；CI `51947287062` success；borrow 128；28/40=70%；R29 WIP）；R28 元素接收者+纯标量/字面量实参（Z3/Z4 FP 收口）；array X3/X4 FP→R29+；Vec X3/X4 非 FP；R28 无新 IR；P32f `8a39e30a`；v49 不变；不预判 v50；不发布/P0 不 waiver/L2。
- **D231**：B8 R27 收口（`eae13d3c`/回填 `cccdeabd`；门 1110.5s/1859；CI `51944234368` success；borrow 127；27/40=67.5%；R28 WIP）；R27 无新 IR；P32e `b86b0f0f`/verify `ac7b6276`；**X3/X4 区分：Vec X3/X4 非 FP（Rust E0502/E0499）；array X3/X4 FP；Z3/Z4 FP→R28+**；IR-79 不重开；v49 不变；不预判 v50；不发布/P0 不 waiver/L2。
- **D230**：**IR-79 → CLOSED_BY_REVIEW [P0]**（R26 `31282152` 保守收口；verify `28220d81`；independent P32d `4bafb40d`；X1/X2/X5/X6/X7 改拒；X3/X4/Z3/Z4 保守 FP→R27+）；**v49 79/CLOSED 63/OPEN 7（P0 3；P2 4；closed 64；P0 41/38）**；A10 更正（R25/R26 均允；实际变化 A1–A4/A10b）；B8 26/40；R27 WIP；P32 终稿待 R27–R31；不预判 v50；不发布/P0 不 waiver/L2。
- **D229**：B8 R26 收口（`31282152`/回填 `1976aece`；门 1010.6s/1858；CI `51941099709` success；borrow 126；26/40=65%；R27 WIP）；IR-79 仍 OPEN；docs `501eb257`（IR-79/v48、R26 WIP、R24/R25、IR-78/v47、task-89/GAP-35）；R26 无其它新 P0；v48 不变；不预判 v49；不发布/P0 不 waiver/L2。
- **D228**：**IR-79 [P0] OPEN**（R26 发现数组元素接收者 FN；R25 允→R26 保守收口 X1/X2/X5/X6/X7 改拒；X3/X4/Z3/Z4 保守 FP→R27+；R27+ 根解析；**v48 79/OPEN 8（P0 4；P2 4；closed 63；P0 41/37）**）；R26 WIP `31282152` 门运行中；R27–R31 待；P32；docs 下一批 IR-79/v48、R26；不预判 v49；不发布/P0 不 waiver/L2。
- **D227**：**IR-78 → CLOSED_BY_REVIEW [P0]**（R25 `bfcb0c29` 保守收口；verify `55b2040d`；independent P32c `80b1e129`；X1–X7 改拒；Z3/Z4 保守 FP→R26+；P31 覆盖缺口记录；P31/v45 不变）；**v47 78/CLOSED 62/OPEN 7（P0 3；P2 4；closed 63；P0 40/37）**；R25 收口（B8 25/40=62.5%；`78a162c4`；门 1059.0s/1856；CI `51937899340` success；borrow 124）；R26 WIP；P32 终稿待 R26–R31；不预判 v48；不发布/P0 不 waiver/L2。
- **D226**：**W1/W2/B4 Rust E0503 拒**（independent P32c + verify 06c64e2c 一致；R24 报告 §4“rustc 允”不成立；已加 Lead correction）；**R25 不应改允 W1/W2/B4**（否则新 FN）；D5 待 R25；R25 正确方向=仅修 IR-78（X1–X7 改拒/X8 保持）+更正报告；R25 WIP；IR-78 仍 OPEN；v46 不变；不预判 v47；不发布/P0 不 waiver/L2。
- **D225**：B8 R24 收口（`61d953a9`/回填 `d66a1d90`；门 975.6s/1855；CI `51935210961` success；borrow 123；24/40=60%）；R25 WIP（IR-78 + W1/W2/B4/D5 预期修）；verify `06c64e2c`（P32 R23/R24 + IR-78；D5 待 R25）；docs `327933c8`（IR-78/v46、R23、R24 在途、task-89/GAP-35；next R24/verify/P32）；IR-78 仍 OPEN；v46；不预判 v47；不发布/P0 不 waiver/L2。
- **D224**：**IR-78 [P0] OPEN**（R24 发现；Vec 元素接收者 `v[0].r.bump(p.b)` X1–X7 R21–R24 允 vs Rust 拒；R25 预期修；P31 未覆盖记录）；**v46 78/OPEN 8（P0 4；P2 4；closed 62；P0 40/36）**；R23 收口（B8 23/40）；R24 WIP 61d953a9 门运行中；R25 WIP；P32 R22–R31；docs 下一批 IR-78/v46、R23/R24、task-89/GAP-35；不预判 v47；不发布/P0 不 waiver/L2。
- **D223**：D180 便携 zip 独立 verify 通过（task-89 `d89db2aa`；157/0、25/0、19/0；F2P 58/99；manual 5/5；task-88 `0a999265`+`58256df1`）；**GAP-35 仍 OPEN**（真实 zip/clean VM/编辑器/运行时边界）；docs task-87 `cb7ee5da` 已提交；下一批补 task-89/GAP-35 矩阵；B8 R23 WIP；v45 不变；不发布/P0 不 waiver/L2。
- **D222**：B8 R22 收口（`0b2b508c`/回填 `0cc293a6`；门尝试1 flake→尝试2 1086.1s/1853；CI `51927171521` success；borrow 121；22/40；R23 WIP）；**P32=B8 R22–R31**；**repair task-88 便携 zip D180 已实现**（`0a999265`+`58256df1`；157/0、25/0、19/0；旧 F2P 58/99；GAP-35 OPEN；真实 zip/clean VM/编辑器未验；verify task-89）；不发布/P0 不 waiver/L2。
- **D221**：P31 收口——B8 R1–R21/IR-73..77；IR-73..77 CLOSED_BY_REVIEW；**v45 77/CLOSED_BY_REVIEW 61/CWL 1/FIXED 4/PARTIAL 4/OPEN 7（P0 3；P2 4；closed 62；P0 39/36）**；independent `39d51f37`/verify `8af31022`；R21 S6→R22 `0b2b508c`；B8 21/40；P32=B8 R22–R31；docs P31/v45；repair task-88；不预判 v46；不发布/P0 不 waiver/L2。
- **D219/D220**：用户 17:03「全部开始干活」→ **恢复全部 AI**；**P30 收口**：IR-68..72 CLOSED_BY_REVIEW；v44 72/OPEN 7（P0 3；P2 4；closed 57；P0 34/31）；B7 归档 29/40；B8 21/40，R22–R40 恢复；P31 B8 R1–R21 复核/verify；docs P30/v44/v0.3.2；repair 待命；不发布/P0 不 waiver/L2。
- **D218**：`#[panic_handler]` 不是 C 式头文件/语言声明/用户要求；是当前 host 链接限制（host std 默认 handler 未完成）；教程 v0.3.2 `76e09be5` 去掉普通示例开头样板（P.5/3.2.1/5.1/5.4/6.2/6.3/8.1–8.3），集中附录 H；11.1 裸机保留；HTML 254,082/`6f814e0a`；校验 11/11、39 片段、28/28、34/34；D216 暂停；不发布/P0 不 waiver/L2。
- **D217**：教程 v0.3.1（`f1236c71`）——按用户意见 **`@` 只在 3.2–3.3 专讲/FAQ/附录**；第1–2章不打印最小示例、移除 2.3.4；第4–9章去 print/@；HTML 259,078/`bdb48928`；校验 18/18、31 片段、30 模板、34/34；P30 verify `ed765d6a` 完成（1116/1116；IR-68..72 待 Lead 登记）；D216 仍暂停；不发布/P0 不 waiver/L2。
- **D216**：用户 2026-12-26 16:16「让所有ai本轮结束后先暂停」：**全部 AI 完成当前轮/单元后暂停**；mainline B8 R21 收尾后停（不启 R22–R40）；P30 R24–R29 复核/verify 收尾后停；docs WIP 不提交；repair 待命；恢复需明确指令；当前 B8 20/40、R21 WIP；B7 归档 29/40；v43 67/OPEN 7；教程 v0.3.0；无发布/P0 不 waiver/L2。
- **D215**：并行线路——**P30（B7 R24–R29）已启动**（independent task-82/verify task-83/docs task-84 WIP；R24–R29 含 R29 无新 IR FP；通过且 Lead 登记 IR-68..72 后按实际 v44）；**B8 主线并行**（R19 收口/R20 WIP）；Gate-L 其他非借还块需另派 disjoint writer；编辑器/Pure/驱动实现仍被 Gate-L/Gate-E 阻塞；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2。
- **D214**：P29 `bfd6d234` 落库（fast-forward）；**IR-63/64/65/66/67 → CLOSED_BY_REVIEW**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4：IR-28/29/35/38）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；B7 23/40=57.5%；`independent_commit`=P29；task-77 完成；**R24–R28 → P30**（task-82/83/84；R24 WIP 未审）；docs R24 批更新 v43；不预判 v44；不发布/P0 不 waiver/L2。
- **D212**：P29 现在收口 R19–R23（五轮批）；**IR-63/64/65/66/67 → CLOSED_BY_REVIEW**；**v43 67/OPEN 7（P0 3：IR-01/02/03；P2 4）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；B7 23/40=57.5%；**R24–R28 另派 P30**（R24 仅 check.rs WIP；不预判 v44）；docs R23 批 fa028816 为 v42 快照，R24 批更新 v43；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2。
- **D211**：R23 CI `51768314744` **success（4/4）**；**回填 `1866879a`；R23 CI/回填完成**；R23 未 clean/未独立复核；R24 仅 check.rs WIP（未提交/无报告）；**Lead 决策：docs 先交 R23 批（24 文件；不写 R24+/关闭/v43）**，R24 另批；IR-63/64/65/66/67 OPEN/v42；B7 23/40=57.5%；不预判 v43；不发布/P0 不 waiver/L2。
- **D210**：verify task-78 `ab50b797` 加入 R23/IR-67：真新 FN 3=R1f/R2c/R2d；R2b 回归；**R9/R10 保持拒**（R10 Rust rc0 隐式重借用，Man 保守）；Rust 5 拒+5 允；矩阵 55×R18–R23=**330/330**；R23 门 969.2s/1825；**CI `51768314744` in_progress/回填待；R24 待**；R23 未 clean/未复核；IR-63/64/65/66/67 OPEN/v42；不预判 v43；docs 等 R23 CI/回填+R24；不发布/P0 不 waiver/L2。
- **D208**：R23 `2f5aae87`/IR-67 登记 OPEN（P0）；**v42 67/CLOSED 46/OPEN 12（P0 8：IR-01/02/03/63/64/65/66/67；P2 4；P0 29/21 闭）**；**B7 23/40=57.5%**；R23 门 969.2s/1825；**CI `51768314744` in_progress/回填待**；R24 待；P29 R23/IR-67 复核通过（未 commit）；**repair task-63 `202c1efe` 完成**（D180 干净树六套全 PASS；clean-env ENV_BLOCKED；GAP-35 残项矩阵；自复验非独立；GAP-35 OPEN）；docs task-81 `8b9cb851`；不预判 v43；不发布/P0 不 waiver/L2。
- **D207**：verify task-78 `2a6682b5`：R22 CI 最终（attempt1 `51735550568` P-18 failure；重跑 `78ec2668` run `51736958315` success 4/4；回填 `97328c74` docs-only 8 文件）；R22 未 clean/未复核；R19–R22 已核；矩阵 225/225；R23–R24 待（R23 未提交/无报告）；IR-63/64/65/66 OPEN/v41；不预判 v42；不发布/P0 不 waiver/L2。
- **D206**：用户 2026-12-25 17:40「全部开始干活」：**D205 暂停解除；全部 AI 恢复**（mainline R23–R40；P29/verify；docs task-81 先交 R21–R22；repair task-63）；R22 CI/回填完成（attempt1 P-18 failure；重跑 78ec2668 run 51736958315 success；回填 97328c74）；R22 未 clean/未复核；IR-63/64/65/66 OPEN/v41；不预判 v42；不发布/P0 不 waiver/L2。
- **D205**：用户 2026-12-25 14:12「让所有ai本轮结束后先暂停」：**全部 AI 完成当前轮/单元后暂停**；不启动 R23–R40；不接新任务；不提交部分 WIP；释放锁/清理进程；恢复需用户明确指令；当前 B7 22/40=55%；R22 CI `51735550568` P-18 偶发 failure、重跑/回填待；R23 未开始；IR-63/64/65/66 OPEN/v41；docs task-81 WIP 未提交；verify `c3159d0f`；P29 未 commit；task-62 完成；无发布/P0 不 waiver/L2。
- **D204**：R22 CI `51735550568` = **completed/failure（attempt1；P-18 偶发：`manc/tests/audit.rs:1103 u64_values_are_compared_as_unsigned`；R20/R21 同测试绿；R22 仅 l-borrow+borrow_soundness；非 R22 回归证据；重跑/回填待）**；verify task-78 `c3159d0f`；R21 回填 `78ec2668`；R23–R24 待；IR-63/64/65/66 OPEN/v41；B7 22/40=55%；不预判 v42；不发布/P0 不 waiver/L2。
- **D203**：R22 CI `51735550568` = **偶发失败（P-18 族；重跑待/回填待）**（不写 in_progress）；**R21 回填 `78ec2668`**；R22 回填待；R23–R24 待；docs task-81 WIP 23 文件/HTML 341,700/`83dbe034…`/归档 22；IR-63/64/65/66 OPEN/v41；B7 22/40=55%；不预判 v42；不发布/P0 不 waiver/L2。
- **D202**：verify task-78 `e7b5dd40`：R19 YD + R20–R22 已核；R21/IR-65 真新 FN 4、额外 N6/N7 修、N5 R20/R21 拒、**M5 Rust E0502 vs 报告“rustc 允”更正**；R22/IR-66 Q2g/Q2k 新、Q2b/Q2o 回归、**Q2j or-pattern Man 解析不支持**、**Q2o Rust E0506 vs 报告 E0502 更正**；矩阵 45×R18–R22=225/225；R-12 11/11；B7 54/54；**R22 CI 51735550568 in_progress/回填待；R23–R24 待**；IR-63/64/65/66 OPEN/v41；B7 22/40=55%；不预判 v42；docs task-81 WIP 同步更正；不发布/P0 不 waiver/L2。
- **D201**：R21 `52274c2c`/IR-65、R22 `f5dea3b0`/IR-66 登记 OPEN（P0）；**v41 66/CLOSED 46/OPEN 11（P0 7：IR-01/02/03/63/64/65/66；P2 4；P0 28/21 闭）**；**B7 22/40=55%**；R21 门 902.3s/1823、CI 51727863991 success（回填并入 R22）；R22 门 1088.0s/1824、**CI 51735550568 in_progress/回填待**；P29 R21/R22 复核通过（未 commit；等 R23–R24）；R22 报告 Q2g/Q2j/Q2k 口径可细化；R23–R24 待；**IR-63/64/65/66 OPEN；不预判 v42**；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2。
- **D200**：P29 进展/更正——R19 YD 已修（R20）；IR-64 复核通过；**R20 测试实际 10 拒+5 允（非 9+5；含 G5+YD×3；G7 补测拒）**；**G5 回归非新 FN；IR-64 真新 FN=F1/F3/F4/G4/G6/G7/G8**；R20 CI **`51723172241` success**；**R20 backfill + R21–R24 待**；**IR-63/IR-64 保持 OPEN；不预判 v41**；P29 未 commit；R20 报告/verify/docs 需更正 10+5/G5/G7；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2。
- **D199**：R20 `e59bfca9`/门 991.7s/1822/0/6/146+QEMU 8/8（IR-64 候选 + D198 YD 修复）；**IR-64 OPEN（P0）**；**IR-63 保持 OPEN**；**v40 64/CLOSED 46/OPEN 9（P0 5：IR-01/02/03/63/64；P2 4；P0 26/21 闭）**；R20 CI/回填待；R19/R20 未独立复核；P29/verify R19 YD+R20–R24；docs task-79；**task-62 完成 `1f793719`（D180；Inno 105P/0F、tar 57/0·91/0、deb/rpm 53/0；GAP-35 OPEN；clean VM 未跑；portable zip 未改）**；C+4 冻结/C+5=A；无发布/P0 不 waiver/L2。
- **D198**：P28 `92502d10`：R19 部分修复；**IR-63 保持 OPEN [P0]**（YD 残留 FN：R18/R19 允 vs Rust E0506/R1 K4 拒；R19 报告“YD 安全顺序写”不成立，需更正）；**不给 v40**；v39 63/CLOSED 46/OPEN 8；**R20 必做 YD**（常量/动态/非直线块；与 R1 K4/Rust/YC 对齐）；verify task-75/docs task-76 对齐；R20 WIP 未审；P29 R20–R24 待派；不发布/P0 不 waiver/L2。
- **D197**：用户 2026-12-25「先这样；整理清单；全部开始干活」：26/27 v0.1/芯片提案按现状；清单审计 `docs/l9.5/checklist-audit-2026-12-25.md`；**其他 AI 全部恢复**（P28/verify/docs/repair；B7 R20–R40）；R19 收口；R20 WIP 未审；设计评审/冻结待安排；不实现/不发布/P0 不 waiver/L2。
- **D193**：Pure + Windows **双启动双模式**（两内核画线；不同时双内核/不在 Pure 内加载 Windows；默认 Pure；Windows 模式=真实 Windows，跑 Windows 软件/单机游戏；Pure 原生为主；网游 Pure 原生只留厂商接口/20 章受保护会话，厂商适配才支持，否则 Pure 原生不支持；Windows 模式完整 Windows，用户自装网游不属 Pure 兼容承诺；**磁盘需两套系统独立系统分区**：ESP 共用 + OS-A/OS-B + Recovery + Data + Windows 分区不写/BitLocker 不碰；推荐第二块盘；**设计口径/未实现/不改 1.0/BOMB**；Pure 慢速）。
- **D192**：Pure 内存访问控制式锁定（设计口径；只允许拥有进程自身读写私有内存；其他进程/脚本 raw 访问禁止；脚本沙箱/显式共享/调试需授权；不承诺进程内/透视/自瞄/内核/hypervisor/DMA；厂商/服务器负责反作弊；**未实现/不启动/不自动入 1.0/BOMB**；Pure 慢速）。**与 20 章《受保护会话与厂商反作弊》对齐**：20 章已有官方签名/度量/远程证明/受保护会话/厂商用户态 Guard/服务器权威/开放可审计（未实现）；D192 是内存访问控制基线，不替代 20 章；不称“Pure 无反作弊设计”。
- **D189/D190/D191/D197**：B7 R1–R18 复核通过，IR-48..62 CLOSED，v38；R19 `aa2cdc55`/门过/CI `51700005618`/回填 `6ae72c4c`，IR-63 OPEN/v39；B7 19/40=47.5%；R19 未独立复核；R20 WIP；**D191 暂停令已由 D197 解除：其他 AI 全部恢复；R20–R40 恢复**；B6 中止 28/40；**B7 轮次≠GAP-03/Gate-L 完成**；GAP-03/GL-11c/GAP-07/25 仍 OPEN。
- **待用户决定（夜间/当前均搁置；不发起 UAC）**：C+4/C+5/下一候选、发布、编辑器提前、白帽启动、Pure 范围调整、任何 waiver/范围变更。**无用户明确同意不发布/不 waiver/不改 1.0/BOMB 全清单**。
- 其他：NPU/GPU D104–D106（模拟/契约基线；真实 Ascend 后置 GAP-32b）；D93/D94 兼容；D95 烧录 post-Gate-E；D98/D99 `.manpkg`；D108 安全；D112/D113；F-04 带限制关闭；F-03/F-02 OPEN；29FI 28/1；readiness 4/24；C+4 独立 4/24；R20 HOLD。

## 2. 角色与写入规则
- **Lead**：计划/设计/评审/验收/文档/状态；**不写 Man 代码**；只写 Lead 文件（19/AGENTS/HANDOFF/manifest/Gate/BOMB/README/docs 索引等）；不代签、不发布。
- **主线 AI（external）**：唯一 core writer（l-borrow 热区）；B7 R1–R40；每轮修复/测试/门/CI/回填；新 P0 先报候选，不自行关闭；门/锁中其他线只读；B7 R19 已收口/CI/回填；R20 WIP；R20–R40 恢复。
- **并行 1 `docs-delivery`**：GL-05/06/07 + 手册/交付；只写 `docs/manual/**`、`docs/l7/dogfood-*`、`docs/l9.5/gl-05/06/07/common-01/parallel-docs-*`、HTML/local、scripts/manual-*；只 add 自己文件；批量/里程碑同步。
- **并行 2 `verify-release`**：GL-09/10/11d + 安装/CI/Linux/真机；只写 `docs/l9.5/gl-09/10/11d/verify/release/parallel-verify-*`、`scripts/verify-*`/`linux-verify-*`/`install-verify-*`；独立复现；不代签/不关闭。
- **独立 `independent-review`**：Gate-L/1.0 就绪度/证据 L2/L3 独立审计；只读，只写 `docs/l9.5/independent-review-*`；不实现/不改被审对象；P27 已收；B7 R19+/P28 待派。
- **修复 `repair`**：只修；task-62（D180 语言安装器更新/GAP-35）待窗口；不碰核心/WIP/候选树。
- **锁**：共享文件/提交/全量门前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock`；释放后再离开；门中只读、不跑 cargo/check.cmd、不抢全量门。
- **只提交自己的文件**：禁止 `git add -A`/`git add .`/整目录盲加；不提交他人 WIP；不 force/reset/clean；push 只推 main；不改 remote；失败即停报告。
- **全量门**：同一时间只允许一个 `scripts\check.cmd`；轮末只清自己启动的进程/孤儿；禁止全局按名杀。
- **Token/上下文规则（2026-12-25 起）**：AGENTS ≤14KB、HANDOFF ≤8KB、manifest ≤30KB；历史/长报告不塞状态文件，放 19/台账/报告/`Man大文件\token-slim-2026-12-25\`与 git；**复核/verify 每 5–10 轮或批次**（不逐轮）；docs 每 5–10 轮/里程碑同步（不逐轮重建）；Lead 状态同步只在批次/里程碑（不为每轮改 6 个文件）；agent 最终消息 ≤12 行（commit/门/CI/计数/风险/更正/待办/文件路径），长内容只放文件；不 fork 长上下文（新 subagent 短 brief+文件）；docs/格式/同步可用便宜模型，主线/independent 用强模型；读文件只取需要的段/字段，不整篇 dump 大幅历史；报告/19 新决策 ≤10 行、细节链接报告；**不得为省 token 删证据/降质量/P0 waiver**。
- **恢复节奏（当前；D197）**：用户 2026-12-25 恢复全部工作；mainline B7 R20–R40；docs task-76；verify task-75；independent P28 task-74；repair task-62；B7 R19 已收口/CI/回填；R20 WIP 未审；设计 26/27 v0.1 评审/冻结待安排；不实现/不发布/P0 不 waiver/L2。

## 3. 门/顺序（D72/D103/D170/D179/D183/D185）
- Gate-L → Gate-E → Gate-S；Gate-L 未过不写编辑器/UI/驱动/Pure；Gate-E 未过不写驱动/嵌入式 UI/Pure/ISO B0；主线核心先；其他线后；B7 借还/内存属 Gate-L/GAP-03 主线。
- 恢复审计 D170 已完成；不新增 Gate；BOMB Must 不删；不静默加 Must；不写“1.0 已发布/可用/已采用”。
- 1.0 清单含语言/工具链/GL/GAP、编辑器、Pure/PC、UI 三库、四驱动库、嵌入式、Man-App、N/MR/CC/UX、宏/L10、GPU/NPU、W2/P5/W3/完整 U5/GAP-26/长尾等（D103/D171）；当前未开始线多，B7 45% 不是 1.0 完成度。

## 4. 四条要求与红线（D73–D75/D90）
1. **性能=可预测**：无 GC/异常/RTTI/隐藏分配；与 C/Rust 同量级；真实负载证据，不用微基准充数。
2. **安全=默认安全**：越界/溢出/未初始化/悬垂/数据竞争=编译错或有定义失败；不静默错值；性能出口显式 `unchecked`/`unsafe`+理由+审计。
3. **简洁**：27 关键字；无分号/`->`/`pub`/宏(v1)/隐式转换；缺能力登记 GAP，不砍内核/驱动必需能力；L10 宏 1.0 交付但不塞核心。
4. **易用**：`@` 插值、表达式导向、模式糖、强诊断；RAII；易用糖编译期去糖、零成本、无隐藏分配；每 edition 新糖 ≤5。
- 红线：不得把 GAP 写成已实现；不得“产品级/不是玩具/1.0 完成”自评；不得手写当前测试/诊断数字；安全 > 性能 > 简洁 > 易用；**P0 不 waiver**；L2；证据/独立复核不可省。

## 5. 工程/提交/构建
- 规范 `01–25`；权威=真实行为+实测 > 规范 > 20/21；当前值只认 manifest+HANDOFF；改文档改新目录；新决策写 19；同步摘要到 AGENTS/HANDOFF/Gate/相关章（只摘要，不复制全文）。
- 工具链：D53 full 自包含；D61 安装/卸载零残留；D54 产物/大文件不入库（大文件 `Man大文件`）；D55 官方=stage0；见 14/19。
- 开发期：不 tag/不发 Release/不 bump；产物只留本地/内部；不上传 GitHub Release/dev-latest；不提交 target/dist/out/日志/临时/密钥；CI/源码/提交正常。
- 提交：功能/文档/状态分开；中文 commit；只 add 明确拥有文件；push main；失败停报。
- 测试：`scripts\check.cmd` 绿；H0 smoke 每次；H1/H2/H3 按 D66/门；QEMU/超时回收；孤儿清理；证据计数 `evidence-counts` 与 manifest.tests 对齐（当前 1821（R19 后）；以门/回填为准）。
- 发布红线：D121–D125；无 Release/dev-latest；不恢复 release.yml；正式发布需全清单+全门+全测试+用户同意。

## 6. 仓库/平台边界
- **UI 三仓**：应用+编辑器 UI=`Man应用ui库`（U0–U5，Gate-E；需求 `docs/editor-ui-requirements.md`）；系统 UI=`pure系统ui库`（U3/U4，Gate-S 后/P1–P4）；嵌入式 UI=`embedded系统ui库`（post-Gate-E；EM-0..4；不依赖 Pure）；不混用/不复制。
- **四驱动库**：驱动核心/通用/iso/embedded；post-Gate-E；BSP 不进库；不按驱动改语言；D57/D58。
- **编辑器**：Gate-E；五模式；E0 起全 Man；D95 烧录 post-Gate-E；D97/D98/D99；无 Android/JNI/NDK/`.so`/`cdylib`；Android Studio 风格仅视觉参照。
- **Pure**：Gate-S；PC/桌面（D108 删服务器）；`.pck`/`.gm` 非库；Man-App/UI/驱动/默认应用按 19；安全/可追踪硬 NFR，不夸大绝对安全；白帽可选组件按 D185/D186。
- **库/驱动/UI 发布**：D98 `.manpkg`（源码/IR+可选对象+manifest/签名/SBOM）；静态链接；非文件夹/`.so`；D99 整包验证；编辑器非唯一防线；当前无 `.manpkg`/验证器/registry。
- **兼容**：D93 `compat/<item>/` 隔离/可选/非 TCB/可卸载；D94 AOT/胖包；不新增语法/设备特判。

## 7. 文档索引/维护
- 状态：`HANDOFF.md`、`status/manifest.json`、B7 台账、`docs/l9.5/mainline-40-rounds-*`、`docs/l9.5/gap-*`。
- Gate：`规划清单/Man三环Gate清单.md`；待修：`规划清单/Man语言-待修清单.md`；计划：`BOMB-01全栈首发清单`、`全栈炸弹首发与野蛮生长`、`Man-App应用版路线`、`Man语言暴力测试规划`；兼容：`compat/README.md`。
- 规范 `01–25`；决策/开放问题 `19`/`22`；历史证据 `21`、`docs/l6`、`docs/l7`、`docs/l9.5`；技术坑位 `KNOWN_PITFALLS.md`（参考，非规则）。
- 编辑器/Pure/UI/驱动：各仓 AGENTS/README/设计/规划。
- **维护**：HANDOFF 整份替换当前内容（禁追加旧副本）；历史在 git/archive；新决策写 19；摘要同步；**AGENTS 只规则/当前阶段，决策表不再复制**；旧版归档 `Man大文件\token-slim-2026-12-25\`；本文件定期瘦身，目标 ≤14KB。
