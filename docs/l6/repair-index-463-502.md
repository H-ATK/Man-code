# 待修专项证据索引（修复 AI · 新窗口 463–502；2026-12-22 起）

> 本文件是**新窗口 463–502** 的逐轮导航索引（修复 AI）；上一窗口 423–462 索引见 `docs/l6/repair-index-423-462.md`。
> 权威状态以 `规划清单/Man语言-待修清单.md`（精简版：修复 AI 范围/当前待修）与 `docs/l7/acceptance-18.8.md` §0.4 为准；本轮为 F-01 优先的发布线修复。
> 规则：`AGENTS.md`；当前：`HANDOFF.md`；决策：`设计文档/19`（D91/D92/D103）。

## 逐轮索引

| 轮 | 证据文件 | 内容 |
|---|---|---|
| 463 | [`repair-463-f01-release-license-mitnc-2026-12-22.md`](repair-463-f01-release-license-mitnc-2026-12-22.md) | **F-01 发布元数据 D92 修复**：`dist/sbom.ps1`、`dist/linux/make-rpm.py`、`dist/windows/install-smoke.ps1` 夹具、本地 `dist/stage/{LICENSE,sbom.spdx.json}` 的许可统一为 **`LicenseRef-MITNC-1.0`**；旧代码对照 MIT→新 MITNC；`install-verify-artifacts.ps1` 旧 MIT findings 清零（残余仅旧 stage 的 hash/commit mismatch→F-03）；删 F-01 行；不碰核心/CI |
