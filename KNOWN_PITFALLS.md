# KNOWN_PITFALLS（AI 开工先读；精简索引，D508）

> 目的：把 21 章里“已经踩过、还会再踩”的坑压成索引。
> **2027-01-01 D508 token 瘦身**：完整历史（P-01..P-1332，约 3.3MB）已原样归档到 `docs/l9.5/archive/token-slim-2027-01-01/KNOWN_PITFALLS-full-history.md`；本文件只保留 **P-01..P-24 标题摘要 + 最近 10 条 P 条目**；更早见 `docs/l9.5/archive/round-logs/known-pitfalls.md`（默认不整读）（查旧坑用 `grep -n "P-123" docs/l9.5/archive/token-slim-2027-01-01/KNOWN_PITFALLS-full-history.md`，默认不整读归档）。
> 规则：每条修复必须有 **失败用例先入库 → 修复 → 回归测试名 → 端到端验证**。只跑 `--check` 不算。

## 通用铁律摘要（P-01..P-24；完整原文在 archive）
- **P-01** P-01 parser 循环必须每轮前进
- **P-02** P-02 `repr(packed)` 不能只改 layout
- **P-03** P-03 DCE 不能删间接调用
- **P-04** P-04 `unchecked` 条件不能漏深度
- **P-05** P-05 bench 的 `main` 返回宽度会改变结论
- **P-06** P-06 `drop(v)` 还没实现（D68 延后）
- **P-07** P-07 文档状态不要从 21 章猜
- **P-08** P-08 行号换算不能每次从头数换行（O(n²)）
- **P-09** P-09 递归深度要“报错”而不是“栈溢出”
- **P-10** P-10 F-4 已撤销：默认全检查，代码待 P0-26
- **P-11** P-11 Drop helper 引用了未定义的 `done` 标签（非法 IR，只在标量元素 Vec 上暴露）
- **P-12** P-12 PS5.1 读无 BOM 的 UTF-8 `.ps1`：中文注释行会吞掉下一行（脚本"少执行一行"且不报错）
- **P-13** P-13 Windows `-g` 构建：lld-link 的 `/debug:none` 必须先于 `/debug:dwarf`
- **P-14** P-14 写 `.man` fixture 时误把 `#` 当行注释：Man 行注释是 `//`
- **P-15** P-15 DAP 是 Windows-only：cfg 外的 helper 不能用 `BTreeMap`；`check.ps1` 必须保留 BOM
- **P-16** P-16 Windows Defender 误报 Man 生成的测试 `a.out`（`Trojan:Win64/OfferLoader.DA!MTB`，os error 225）
- **P-17** P-17 改 EBNF 时 `workspace/` 设计文档镜像必须与 EBNF 同 commit（否则 CI `grammar_contract` 失败）
- **P-18** P-18 CI 偶发：旧 `manc` crate 的 `audit.rs::deref_reads_the_value_behind_the_pointer`（stdout 非 `"42"`）
- **P-19** P-19 LLVM 文本 IR 的浮点十六进制常量：必须 64 位双精度位模式、不能带前导 `-`；`float` 也不接受 8 位模式（2026-12-19 主线 R2）
- **P-20** P-20 数组长度在 resolve 阶段求值：const 收集必须先于 struct 布局；常量方言要与 l-mir 共用（2026-12-19 主线 R3/R4）
- **P-21** P-21 嵌套聚合 `const` 读：`ConstValue` 只有标量，内层聚合必须物化到临时局部（2026-12-19 主线 R5）
- **P-22** P-22 枚举 LLVM 类型必须与 `layout_of` 严格一致；枚举全局初值 = tag + payload 字节 + 对齐标记（2026-12-19 主线 R6）
- **P-23** P-23 编译期断言 `const _: () = assert(cond)`：`const _` 匿名常量要跳过名字表；断言失败用专用码（2026-12-19 主线 R7）
- **P-24** P-24 布局内建（size_of/align_of/offset_of）：上下文内建词 + 唯一布局来源；数组长度上下文要等 resolve 布局稳定（2026-12-19 主线 R8）

## 最近条目（保留最近 5 条与最新 P 锚点；更早见 archive）

## P-1337（B39-R5，GAP-25/GL-11j 批 969：Σ (二进制位数 − 十进制位数)（n≤N） 4 O 级 4 O 级；B39 5/40）
- 报告 `b39-r5-binary-minus-decimal-length-sums-opt-levels-2026-12-31.md`；探针 `b39r5/`；新 `miscompile_probes::b39_r5_binary_minus_decimal_length_sums_opt_levels`；T1→18；T2→43；T3→152；T4→132；T5→93；T6→46；T7→206；T8→15；T9→41。
- 可用：Σ (二进制位数 − 十进制位数)（n≤N）：N=10→18、N=20→43、N=50→152、N=100→132、N=200→93、N=500→46、N=1000→206、N=2000→15、N=5000→41 可用。
- **B39 进度**：**B39 5/40**；矩阵 r1040/批 969；`miscompile_probes` 985→**986/986**；tests 2911→**2912**；clean 0/5；不称 clean；IR-83 OPEN；GL-04c 未关闭；P-462 FIXED 限定（D434）。

## P-1336（B39-R4，GAP-25/GL-11j 批 968：Σ floor(cbrt(n))²（n≤N） 4 O 级 4 O 级；B39 4/40）
- 报告 `b39-r4-floor-cube-root-squared-sums-opt-levels-2026-12-31.md`；探针 `b39r4/`；新 `miscompile_probes::b39_r4_floor_cube_root_squared_sums_opt_levels`；T1→19；T2→59；T3→43；T4→240；T5→220；T6→109；T7→235；T8→8；T9→136。
- 可用：Σ floor(cbrt(n))²（n≤N）：N=10→19、N=20→59、N=50→43、N=100→240、N=200→220、N=500→109、N=1000→235、N=2000→8、N=5000→136 可用。
- **B39 进度**：**B39 4/40**；矩阵 r1039/批 968；`miscompile_probes` 984→**985/985**；tests 2910→**2911**；clean 0/4；不称 clean；IR-83 OPEN；GL-04c 未关闭；P-462 FIXED 限定（D434）。

## P-1335（B39-R3，GAP-25/GL-11j 批 967：Σ floor(sqrt(n))²（n≤N） 4 O 级 4 O 级；B39 3/40）
- 报告 `b39-r3-floor-square-root-squared-sums-opt-levels-2026-12-31.md`；探针 `b39r3/`；新 `miscompile_probes::b39_r3_floor_square_root_squared_sums_opt_levels`；T1→41；T2→166；T3→47；T4→83；T5→185；T6→245；T7→89；T8→66；T9→141。
- 可用：Σ floor(sqrt(n))²（n≤N）：N=10→41、N=20→166、N=50→47、N=100→83、N=200→185、N=500→245、N=1000→89、N=2000→66、N=5000→141 可用。
- **B39 进度**：**B39 3/40**；矩阵 r1038/批 967；`miscompile_probes` 983→**984/984**；tests 2909→**2910**；clean 0/3；不称 clean；IR-83 OPEN；GL-04c 未关闭；P-462 FIXED 限定（D434）。

## P-1334（B39-R2，GAP-25/GL-11j 批 966：Σ 首位×末位数字之和（≤N） 4 O 级 4 O 级；B39 2/40）
- 报告 `b39-r2-leading-times-last-digit-sums-opt-levels-2026-12-31.md`；探针 `b39r2/`；新 `miscompile_probes::b39_r2_leading_times_last_digit_sums_opt_levels`；T1→29；T2→74；T3→223；T4→6；T5→200；T6→154；T7→32；T8→180；T9→232。
- 可用：Σ 首位×末位数字之和（≤N）：N=10→29、N=20→74、N=50→223、N=100→6、N=200→200、N=500→154、N=1000→32、N=2000→180、N=5000→232 可用。
- **B39 进度**：**B39 2/40**；矩阵 r1037/批 966；`miscompile_probes` 982→**983/983**；tests 2908→**2909**；clean 0/2；不称 clean；IR-83 OPEN；GL-04c 未关闭；P-462 FIXED 限定（D434）。

## P-1333（B39-R1，GAP-25/GL-11j 批 965：Σ 首位数字之和（≤N） 4 O 级 4 O 级；B39 1/40）
- 报告 `b39-r1-leading-digit-sums-opt-levels-2026-12-31.md`；探针 `b39r1/`；新 `miscompile_probes::b39_r1_leading_digit_sums_opt_levels`；T1→46；T2→57；T3→150；T4→240；T5→85；T6→220；T7→132；T8→109；T9→152。
- 可用：Σ 首位数字之和（≤N）：N=10→46、N=20→57、N=50→150、N=100→240、N=200→85、N=500→220、N=1000→132、N=2000→109、N=5000→152 可用。
- 矩阵 JSON `summary.r1036` + MD 批 965；`miscompile_probes` 981→**982/982**；tests 2907→**2908**；clean 0/1；不称 clean。
- **B39 进度**：**B39 1/40**；IR-83 OPEN；GL-04c 未关闭；P-462 FIXED 限定（D434）；不发布/P0 不 waiver/L2。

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

## 使用方式

1. 开工先读本文件 + `HANDOFF.md` + `status/manifest.json`；
2. 修 P0/P1 时先写失败用例；
3. 修完把回归测试名补到对应条目；
4. 端到端证据写进 21 章（带日期/commit）或 `docs/l7/`；
5. 不把“本地绿”当“CI 绿”。

> 归档路径：`docs/l9.5/archive/token-slim-2027-01-01/KNOWN_PITFALLS-full-history.md`；备份：`C:\Users\20823\Desktop\Man大文件\token-slim-2027-01-01\`。
