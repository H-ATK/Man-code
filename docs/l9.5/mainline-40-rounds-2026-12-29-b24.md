# 主线 40 轮台账 —— B24（2026-12-29 起；外部主线 AI 唯一 core writer 连续制；B23 40/40 收口后不停直接开 B24）

> B24 R1–R40（GL-11j/GAP-25 批 365 起）；**B23 40/40 收口 `a57d379b`（终稿 `b23-final-2026-12-29.md`；tests 2307；miscompile 381/381；clean 0/40）**；B22 40/40 收口 `6303063d`（终稿 `b22-final-2026-12-29.md`；tests 2267；miscompile 341/341）；B21 40/40 收口 `a4bbe524`（终稿 `b21-final-2026-12-29.md`）；B20 40/40 收口 `c933bed3`（D452）；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口 `cfc68bc3`；B16 6/40（暂停时）；B15/B14/B13 40/40；B9 clean 36/40 不变；**B24 40/40 后不停、自动开 B25 40 轮，之后每 40 轮自动续下一批（用户 12:10 指令），直至用户明确叫停/真阻塞/需用户决策**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**不改 19/B17–B23 已收口历史**。

> 台账双写：本文件 + 同内容备份 `docs/l9.5/mainline-40-rounds-2026-12-29-b24.backup.md`（每轮同写）+ 仓外 `Man本地文件24-work\ledger-backup.md`（防丢失）。

| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门-CI） | 报告/探针 |
|---|---|---|---|---|
| B24-R1 | 2026-12-29 | **GAP-25/GL-11j 批 365：Myers diff 4 O 级**：`b24-r1-myers-diff-opt-levels-2026-12-29.md`——9 形：5、7、6、4、4、1、2、5、3；矩阵 r436/批 365；`miscompile_probes` **382/382**；tests **2308**；evidence OK（131/2312/6/2306/2308）；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~23:10）B23 success 23；in_progress 13；R22、R28 failure（环境设置步，保留不 rerun）；R14 无独立 run；clean 0/1；B24 1/40 | miscompile 382/382；clippy 0；tests 2308；evidence 131/2312/6/2306/2308；borrow 179；矩阵 129；R-12 11/11 | **CI：B23 success 23；in_progress 13；R22、R28 failure（环境设置步，非测试断言）；failure 保留不 rerun**；全量门未跑 | `b24-r1-myers-diff-opt-levels-2026-12-29.md`；`b24r1/` |
