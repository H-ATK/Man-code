# B24-R37（B24 第三十七轮；GAP-25 / GL-11j 批 401）——**格里历复活节日期（Anonymous Gregorian computus 的 Meeus/Jones/Butcher 算法；输出月/日 → 年内第几天 day-of-year，含闰年修正）4 O 级**（9 形状）；`miscompile_probes` 418/418；tests 2344；**B24 37/40**——2026-12-30

> **状态（B24-R37，2026-12-30）**：**B24 第三十七轮**（外部主线 AI 唯一 core writer，D459/D460；B23 40/40 收口 `a57d379b`/终稿 `b23-final-2026-12-29.md` 后不停自动开 B24）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B22 40/40 收口 `6303063d`；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；CI 查询（~23:10）：B23 R1–R13、R15–R21、R23–R25 success 23；R26、R27、R29–R39 in_progress 13；**R22、R28 failure（windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；保留不 rerun）**；R14 无独立 run；R40 待跑；clean 0/37（B24；锁 busy 全量门未跑）；B23 clean 0/40；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 401：格里历复活节 computus）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b24r37/`（9 `.man` + README）；新测试 `miscompile_probes::b24_r37_easter_computus_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_doy_1900 | 105 | **105** |
  | T2_doy_1954 | 108 | **108** |
  | T3_doy_2000 | 114 | **114** |
  | T4_doy_2024 | 91 | **91** |
  | T5_doy_2025 | 110 | **110** |
  | T6_doy_2026 | 95 | **95** |
  | T7_doy_2027 | 87 | **87** |
  | T8_doy_2028 | 107 | **107** |
  | T9_doy_2038 | 115 | **115** |
- **可用**：`easter_doy(y)`：a=y%19、b=y/100、c=y%100、d=b/4、e=b%4、f=(b+8)/25、g=(b−f+1)/3、h=(19a+b−d−g+15)%30、i=c/4、k=c%4、l=(32+2e+2i−h−k)%7、m=(a+11h+22l)/451、mo=(h+l−7m+114)/31、da=(h+l−7m+114)%31+1；doy 月累加（31/28/31/30）+ 闰年（y%4==0 && (y%100!=0 || y%400==0)）且 mo>2 时 +1；data：1900-04-15→105、1954-04-18→108、2000-04-23→114、2024-03-31→91、2025-04-20→110、2026-04-05→95、2027-03-28→87、2028-04-16→107、2038-04-25→115。
- **注意**：仅格里历 9 个年份（含 1900 非闰/2000 闰）；未测东正教算法/儒略历/其他历法；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r472` + MD `批 401`；行数 129 不变；`miscompile_probes` 417→**418/418**；tests 2343→**2344**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~23:10 查询）/ 门 / 锁
- **CI 查询（~23:10）**：B23 R1–R13、R15–R21、R23–R25 success（23）；R26、R27、R29–R39 in_progress（13）；**R22、R28 failure**（均 windows-latest LLVM/QEMU 设置步失败；另 3 job success；tests skipped；非测试断言；**failure 保留、不 rerun**）；R14 无独立 run（Lead D461 [skip ci]）；R40 待跑。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B24 clean 0/37（B23 clean 0/40）；不称 clean**。
- **下一步**：B24-R38（批 402）起直至 40/40；之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
