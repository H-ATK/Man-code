# 清单文件整理/审计（2026-12-25，D197）

> 用户：「先这样吧。先整理一下清单文件看看有没有问题。然后全部开始干活。」
> 范围：`规划清单/BOMB-01全栈首发清单.md`、`规划清单/Man三环Gate清单.md`、`README.md`、`AGENTS.md`、`HANDOFF.md`、`status/manifest.json`、`设计文档/19`（D192–D197）、`docs/l9.5/pure-design-freeze-drivers-render-2026-12-25.md`、Pure 26/27 与 Pure 02/04/07/25/README/AGENTS。

## 发现并修复
1. **HANDOFF 自相矛盾**：R19 同时写“CI/回填完成”与“CI/回填待”→ 重写为 R19 收口（`aa2cdc55` 门 + CI `51700005618` + 回填 `6ae72c4c`；IR-63 OPEN；R19 未独立复核；R20 WIP 未审）。
2. **暂停状态残留**：AGENTS/HANDOFF/manifest/B7 台账/README/BOMB/三环/Pure 26/27 仍写暂停/待恢复 → 统一为 **D197 恢复工作**；mainline R20–R40、docs/verify/independent/repair 恢复。
3. **D194/D195/D196 交叉不一致**：D194 写“不自动改 1.0/BOMB”、D195 写“范围待确认”，D196 已批准纳入 → 交叉注明：D196 已纳入（BOMB-DRV5/UI8/SYS2）；芯片清单按用户“先这样”按提案先行；设计 26/27 v0.1 未冻结/未实现。
4. **BOMB-UI 顺序**：BOMB-UI8 插在 UI7 前 → 调回 UI7 → UI8；新增 DRV5/UI8/SYS2 网络；BOMB-DRV3 不承诺未列 HCL；§2 6/7/4 同步。
5. **README/三环 top banner 过期**（README 12-24/D185；三环 D176）→ 更新至 D197：B7 19/40、R19 收口/IR-63 OPEN/v39、R20 WIP、D193-D196、恢复；三环 §0.4 BOMB 范围补 D193-D196。
6. **Pure 26/27 状态与排序**：README 27/26 顺序 → 26/27；26/27 状态“待用户审/暂停” → “用户先这样按提案先行；其他 AI 已恢复；设计 v0.1/未冻结”；Pure AGENTS 同步。
7. **状态文件**：manifest pause→resume、tasks（P28/verify/docs/repair/mainline）、b7 R19 收口/R20 WIP、open_ir v39、d197；AGENTS/HANDOFF 重写/更新为恢复态（HANDOFF ≤8KB）。

## 核查后保留（有意）
- 设计 26/27 仍 **v0.1 未冻结/未实现**；芯片清单/固件许可/监管/真机验收/OQ 待评审；不写“已支持”。
- B7 R20 WIP 未审/未写结论；R20–R40 继续；P28/verify/docs 只做 R19/IR-63；P29 R20–R24 批待 R20 起。
- D185/D186 白帽可选组件不列入 1.0/BOMB；D192/20 反作弊；D193 双启动；C+4 冻结/C+5=A；D180/GAP-35；无发布/P0 不 waiver/L2；Gate-L 未过；1.0 未完成。
- 工作树残留 5 个旧 docs WIP + 无关 untracked 未触碰；B7 R20 WIP 未触碰。

## 结论
- 清单/状态文件已对齐 D197；无新增 Must/门/范围变更（D196 的 1.0/BOMB 变更为用户已批准）。
- 其他 AI 已恢复；B7 R20 继续；R19 P28/verify/docs 已派；repair task-62 恢复；设计评审/冻结待安排。
