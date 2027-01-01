# 21 实测记录滚动归档（旧 section 原文）

> 来源：`设计文档/21-实测记录（第5轮）.md`；原样滚动归档（D509，证据不删）。新内容追加在末尾。

## 1564. 主线 B38-R36/40（2026-12-31；B38 三十六轮；GAP-25/GL-11j 批 960：Σ (n^1 mod 100)（n≤N） 4 O 级）：**9 形×4 O 级（55/210/251/86/172/174/92/184/204）；探针 b38r36/；miscompile_probes 977/977；矩阵 r1031/批960（行 129 不变）；tests 2903；B38 36/40**
- 报告 `b38-r36-mod-100-power-1-sums-opt-levels-2026-12-31.md`。
- 记录：Σ (n^1 mod 100)（n≤N）：N=10→55、N=20→210、N=50→251、N=100→86、N=200→172、N=500→174、N=1000→92、N=2000→184、N=5000→204 可用。
- 结果：miscompile_probes **977/977**；clippy 0；contract-bi PASS（sha 58cd568f…）；tests **2903**；borrow 179；矩阵 129 行不变；R-12 11/11。
- 状态：**B38 36/40**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 文档：`docs/l9.5/b38-r36-mod-100-power-1-sums-opt-levels-2026-12-31.md`、`b38r36/`、B38 台账 R36、P-1328、21 §1564、17/三环 B38-R36、HANDOFF、AGENTS、manifest。

## 1565. 主线 B38-R37/40（2026-12-31；B38 三十七轮；GAP-25/GL-11j 批 961：Σ (n^2 mod 100)（n≤N） 4 O 级）：**9 形×4 O 级（29/2/233/210/164/26/52/104/4）；探针 b38r37/；miscompile_probes 978/978；矩阵 r1032/批961（行 129 不变）；tests 2904；B38 37/40**
- 报告 `b38-r37-mod-100-power-2-sums-opt-levels-2026-12-31.md`。
- 记录：Σ (n^2 mod 100)（n≤N）：N=10→29、N=20→2、N=50→233、N=100→210、N=200→164、N=500→26、N=1000→52、N=2000→104、N=5000→4 可用。
- 结果：miscompile_probes **978/978**；clippy 0；contract-bi PASS（sha 58cd568f…）；tests **2904**；borrow 179；矩阵 129 行不变；R-12 11/11。
- 状态：**B38 37/40**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 文档：`docs/l9.5/b38-r37-mod-100-power-2-sums-opt-levels-2026-12-31.md`、`b38r37/`、B38 台账 R37、P-1329、21 §1565、17/三环 B38-R37、HANDOFF、AGENTS、manifest。

## 1566. 主线 B38-R38/40（2026-12-31；B38 三十八轮；GAP-25/GL-11j 批 962：Σ (n^3 mod 100)（n≤N） 4 O 级）：**9 形×4 O 级（225/188/77/148/40/228/200/144/232）；探针 b38r38/；miscompile_probes 979/979；矩阵 r1033/批962（行 129 不变）；tests 2905；B38 38/40**
- 报告 `b38-r38-mod-100-power-3-sums-opt-levels-2026-12-31.md`。
- 记录：Σ (n^3 mod 100)（n≤N）：N=10→225、N=20→188、N=50→77、N=100→148、N=200→40、N=500→228、N=1000→200、N=2000→144、N=5000→232 可用。
- 结果：miscompile_probes **979/979**；clippy 0；contract-bi PASS（sha 58cd568f…）；tests **2905**；borrow 179；矩阵 129 行不变；R-12 11/11。
- 状态：**B38 38/40**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 文档：`docs/l9.5/b38-r38-mod-100-power-3-sums-opt-levels-2026-12-31.md`、`b38r38/`、B38 台账 R38、P-1330、21 §1566、17/三环 B38-R38、HANDOFF、AGENTS、manifest。

## 1567. 主线 B38-R39/40（2026-12-31；B38 三十九轮；GAP-25/GL-11j 批 963：Σ (n^4 mod 100)（n≤N） 4 O 级）：**9 形×4 O 级（177/254/17/34/68/170/84/168/164）；探针 b38r39/；miscompile_probes 980/980；矩阵 r1034/批963（行 129 不变）；tests 2906；B38 39/40**
- 报告 `b38-r39-mod-100-power-4-sums-opt-levels-2026-12-31.md`。
- 记录：Σ (n^4 mod 100)（n≤N）：N=10→177、N=20→254、N=50→17、N=100→34、N=200→68、N=500→170、N=1000→84、N=2000→168、N=5000→164 可用。
- 结果：miscompile_probes **980/980**；clippy 0；contract-bi PASS（sha 58cd568f…）；tests **2906**；borrow 179；矩阵 129 行不变；R-12 11/11。
- 状态：**B38 39/40**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 文档：`docs/l9.5/b38-r39-mod-100-power-4-sums-opt-levels-2026-12-31.md`、`b38r39/`、B38 台账 R39、P-1331、21 §1567、17/三环 B38-R39、HANDOFF、AGENTS、manifest。

## 1568. 主线 B38-R40/40（2026-12-31；B38 四十轮；GAP-25/GL-11j 批 964：Σ (n^5 mod 100)（n≤N） 4 O 级）：**9 形×4 O 级（69/132/77/148/40/228/200/144/232）；探针 b38r40/；miscompile_probes 981/981；矩阵 r1035/批964（行 129 不变）；tests 2907；B38 40/40**
- 报告 `b38-r40-mod-100-power-5-sums-opt-levels-2026-12-31.md`。
- 记录：Σ (n^5 mod 100)（n≤N）：N=10→69、N=20→132、N=50→77、N=100→148、N=200→40、N=500→228、N=1000→200、N=2000→144、N=5000→232 可用。
- 结果：miscompile_probes **981/981**；clippy 0；contract-bi PASS（sha 58cd568f…）；tests **2907**；borrow 179；矩阵 129 行不变；R-12 11/11。
- 状态：**B38 40/40**；B28 40/40 收口 `0f0e1d30`；B27 40/40 收口 `5022c177`；B26 40/40 收口 `4f5e452c`；b29-takeover 接管唯一 core writer（D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 文档：`docs/l9.5/b38-r40-mod-100-power-5-sums-opt-levels-2026-12-31.md`、`b38r40/`、B38 台账 R40、P-1332、21 §1568、17/三环 B38-R40、HANDOFF、AGENTS、manifest。
- **B38-R40 全量 checkpoint**：`cargo test -p lanc --test miscompile_probes`（默认并行）→ **981 passed / 0 failed**（2137.77s）。

