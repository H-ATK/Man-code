# KNOWN_PITFALLS 滚动归档（旧 P 条目原文）

> 来源：`KNOWN_PITFALLS.md`；原样滚动归档（D509，证据不删）。新内容追加在末尾。

## P-1328（B38-R36，GAP-25/GL-11j 批 960：Σ (n^1 mod 100)（n≤N） 4 O 级；B38 36/40）
- **报告** `docs/l9.5/b38-r36-mod-100-power-1-sums-opt-levels-2026-12-31.md`；探针 `docs/l9.5/p36-rust-diff-probes/b38r36/`（9 `.man` + README）；新 `miscompile_probes::b38_r36_mod_100_power_1_sums_opt_levels`。
- **实测（9 形×4 O 级；逐次 stderr 空）**：T1→55；T2→210；T3→251；T4→86；T5→172；T6→174；T7→92；T8→184；T9→204。
- **可用**：Σ (n^1 mod 100)（n≤N）：N=10→55、N=20→210、N=50→251、N=100→86、N=200→172、N=500→174、N=1000→92、N=2000→184、N=5000→204 可用。
- **注意**：仅列值域内（i64 内）；未测更大输入；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r1031` + MD `批 960`；行数 129 不变；`miscompile_probes` 976→**977/977**；tests 2902→**2903**；clippy 0；contract-bi PASS（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **门**：锁旧未回收 → 全量门未跑；B38 clean 0/36（B28 clean 0/40）；不称 clean。
- **B38 进度**：**B38 36/40**（b29-takeover 接管唯一 core writer，D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；P-462 FIXED 限定（D434）；不发布/P0 不 waiver/L2；不预判 v57。
- **位置/证据**：`crates/lanc/tests/miscompile_probes.rs`、`docs/l9.5/p36-rust-diff-probes/b38r36/`、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`、`docs/l9.5/b38-r36-mod-100-power-1-sums-opt-levels-2026-12-31.md`、B38 台账 R36、P-1328、21 §1564。

## P-1329（B38-R37，GAP-25/GL-11j 批 961：Σ (n^2 mod 100)（n≤N） 4 O 级；B38 37/40）
- **报告** `docs/l9.5/b38-r37-mod-100-power-2-sums-opt-levels-2026-12-31.md`；探针 `docs/l9.5/p36-rust-diff-probes/b38r37/`（9 `.man` + README）；新 `miscompile_probes::b38_r37_mod_100_power_2_sums_opt_levels`。
- **实测（9 形×4 O 级；逐次 stderr 空）**：T1→29；T2→2；T3→233；T4→210；T5→164；T6→26；T7→52；T8→104；T9→4。
- **可用**：Σ (n^2 mod 100)（n≤N）：N=10→29、N=20→2、N=50→233、N=100→210、N=200→164、N=500→26、N=1000→52、N=2000→104、N=5000→4 可用。
- **注意**：仅列值域内（i64 内）；未测更大输入；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r1032` + MD `批 961`；行数 129 不变；`miscompile_probes` 977→**978/978**；tests 2903→**2904**；clippy 0；contract-bi PASS（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **门**：锁旧未回收 → 全量门未跑；B38 clean 0/37（B28 clean 0/40）；不称 clean。
- **B38 进度**：**B38 37/40**（b29-takeover 接管唯一 core writer，D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；P-462 FIXED 限定（D434）；不发布/P0 不 waiver/L2；不预判 v57。
- **位置/证据**：`crates/lanc/tests/miscompile_probes.rs`、`docs/l9.5/p36-rust-diff-probes/b38r37/`、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`、`docs/l9.5/b38-r37-mod-100-power-2-sums-opt-levels-2026-12-31.md`、B38 台账 R37、P-1329、21 §1565。

## P-1330（B38-R38，GAP-25/GL-11j 批 962：Σ (n^3 mod 100)（n≤N） 4 O 级；B38 38/40）
- **报告** `docs/l9.5/b38-r38-mod-100-power-3-sums-opt-levels-2026-12-31.md`；探针 `docs/l9.5/p36-rust-diff-probes/b38r38/`（9 `.man` + README）；新 `miscompile_probes::b38_r38_mod_100_power_3_sums_opt_levels`。
- **实测（9 形×4 O 级；逐次 stderr 空）**：T1→225；T2→188；T3→77；T4→148；T5→40；T6→228；T7→200；T8→144；T9→232。
- **可用**：Σ (n^3 mod 100)（n≤N）：N=10→225、N=20→188、N=50→77、N=100→148、N=200→40、N=500→228、N=1000→200、N=2000→144、N=5000→232 可用。
- **注意**：仅列值域内（i64 内）；未测更大输入；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r1033` + MD `批 962`；行数 129 不变；`miscompile_probes` 978→**979/979**；tests 2904→**2905**；clippy 0；contract-bi PASS（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **门**：锁旧未回收 → 全量门未跑；B38 clean 0/38（B28 clean 0/40）；不称 clean。
- **B38 进度**：**B38 38/40**（b29-takeover 接管唯一 core writer，D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；P-462 FIXED 限定（D434）；不发布/P0 不 waiver/L2；不预判 v57。
- **位置/证据**：`crates/lanc/tests/miscompile_probes.rs`、`docs/l9.5/p36-rust-diff-probes/b38r38/`、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`、`docs/l9.5/b38-r38-mod-100-power-3-sums-opt-levels-2026-12-31.md`、B38 台账 R38、P-1330、21 §1566。

## P-1331（B38-R39，GAP-25/GL-11j 批 963：Σ (n^4 mod 100)（n≤N） 4 O 级；B38 39/40）
- **报告** `docs/l9.5/b38-r39-mod-100-power-4-sums-opt-levels-2026-12-31.md`；探针 `docs/l9.5/p36-rust-diff-probes/b38r39/`（9 `.man` + README）；新 `miscompile_probes::b38_r39_mod_100_power_4_sums_opt_levels`。
- **实测（9 形×4 O 级；逐次 stderr 空）**：T1→177；T2→254；T3→17；T4→34；T5→68；T6→170；T7→84；T8→168；T9→164。
- **可用**：Σ (n^4 mod 100)（n≤N）：N=10→177、N=20→254、N=50→17、N=100→34、N=200→68、N=500→170、N=1000→84、N=2000→168、N=5000→164 可用。
- **注意**：仅列值域内（i64 内）；未测更大输入；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r1034` + MD `批 963`；行数 129 不变；`miscompile_probes` 979→**980/980**；tests 2905→**2906**；clippy 0；contract-bi PASS（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **门**：锁旧未回收 → 全量门未跑；B38 clean 0/39（B28 clean 0/40）；不称 clean。
- **B38 进度**：**B38 39/40**（b29-takeover 接管唯一 core writer，D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；P-462 FIXED 限定（D434）；不发布/P0 不 waiver/L2；不预判 v57。
- **位置/证据**：`crates/lanc/tests/miscompile_probes.rs`、`docs/l9.5/p36-rust-diff-probes/b38r39/`、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`、`docs/l9.5/b38-r39-mod-100-power-4-sums-opt-levels-2026-12-31.md`、B38 台账 R39、P-1331、21 §1567。

## P-1332（B38-R40，GAP-25/GL-11j 批 964：Σ (n^5 mod 100)（n≤N） 4 O 级；B38 40/40）
- **报告** `docs/l9.5/b38-r40-mod-100-power-5-sums-opt-levels-2026-12-31.md`；探针 `docs/l9.5/p36-rust-diff-probes/b38r40/`（9 `.man` + README）；新 `miscompile_probes::b38_r40_mod_100_power_5_sums_opt_levels`。
- **实测（9 形×4 O 级；逐次 stderr 空）**：T1→69；T2→132；T3→77；T4→148；T5→40；T6→228；T7→200；T8→144；T9→232。
- **可用**：Σ (n^5 mod 100)（n≤N）：N=10→69、N=20→132、N=50→77、N=100→148、N=200→40、N=500→228、N=1000→200、N=2000→144、N=5000→232 可用。
- **注意**：仅列值域内（i64 内）；未测更大输入；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r1035` + MD `批 964`；行数 129 不变；`miscompile_probes` 980→**981/981**；tests 2906→**2907**；clippy 0；contract-bi PASS（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。
- **CI 查询（~00:00）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 40 run：success 29（R1–R2、R4–R30）；failure 1（R3 linux-full，其余 3 job success；保留不 rerun）；in_progress 10（R31–R40）；B28 40 run：success 29（R1–R21、R23–R30）；failure 1（R22 windows-latest；保留不 rerun）；in_progress 10（R31–R40）；B28 未全绿（全量门未跑）→ 不称 clean。
- **门**：锁旧未回收 → 全量门未跑；B38 clean 0/40（B28 clean 0/40）；不称 clean。
- **R40 全量 checkpoint**：`cargo test -p lanc --test miscompile_probes`（默认并行）→ **981 passed / 0 failed**（2137.77s）；R10/R20/R30/R40 检查点（按里程碑）。
- **B38 进度**：**B38 40/40**（b29-takeover 接管唯一 core writer，D473；旧主线停手不写；b25-takeover 暂停）；IR-83 OPEN；GL-04c 未关闭；P-462 FIXED 限定（D434）；不发布/P0 不 waiver/L2；不预判 v57。
- **位置/证据**：`crates/lanc/tests/miscompile_probes.rs`、`docs/l9.5/p36-rust-diff-probes/b38r40/`、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`、`docs/l9.5/b38-r40-mod-100-power-5-sums-opt-levels-2026-12-31.md`、B38 台账 R40、P-1332、21 §1568。

