# 修复 AI 新窗口（480–519）逐轮证据索引

> 用户 2026-12-22 22:05：清除后台准备好的带发送目标 → 重开 40 轮；无待修即停。
> 新窗口 40 轮 = 项目 480–519（goal 轮次 1/40 起；新 goal `goal-abc2e9f2-956b-49e7-bf07-ca12c8953254`）。
> 每轮证据 `docs/l6/repair-<项目>-*.md`（+ JSON）；验收同步 `docs/l7/acceptance-18.8.md` §0.4；待修同步 `规划清单/Man语言-待修清单.md`。
> 口径：**Gate-L 未过、无发布、1.0 未完成**；候选 C 冻结/复评属 verify/independent/Lead。

| 项目 | 证据 | 摘要 |
|---|---|---|
| 480 | [`repair-480-f05-consistent-set-verification-2026-12-22.md`](repair-480-f05-consistent-set-verification-2026-12-22.md) | **F-05 修复侧关闭 + F-03 一致集复核**：主线 `a2443e97` 接入 portable+审计+provenance（采纳 476 请求）；run 51068716346@`b1d569b8` 成功；dev-latest 9 资产一致（full `71f1f384`/portable 新 `cb3280e8`/Inno `94a8c480`/tar `802addbf`/deb `9eeb81ae`/rpm `e4415cf1`/sums `15f87f0d`/sums-linux `15cb9514`/provenance `3ed9c0e0`）；provenance commit/run/sums_ok/audit findings=0/is_signed=false/is_release=false；portable 包 Strict findings=[]、LICENSE MITNC、SBOM SPDX、slim；lanc commit `b1d569b8`+LLVM 23.1.7、doctor 0/0、hello build+run 0；祖先含 `f32dc2ca`/`a7ae78bf`；F-05 删、F-03 更新为 owner/verify 待办；大件未本机重下（三方 digest 一致+CI Strict）；F-04/离线/CSV/arm64 未做 |
