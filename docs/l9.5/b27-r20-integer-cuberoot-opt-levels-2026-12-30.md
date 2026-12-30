# B27-R20（B27 第二十轮；GAP-25 / GL-11j 批 504）——**整数立方根 icbrt（二分、溢出安全比较；icbrt(26/27/999/1000/1000000)、大数 mod256：10^9/10^12/8e18/2^63−1）4 O 级**（9 形状）；`miscompile_probes` 521/521；tests 2447；**B27 20/40**——2026-12-30

> **状态（B27-R20，2026-12-30）**：**B27 第二十轮**（**外部主线 AI 唯一 core writer（D470）；`b25-takeover` 暂停、不再推主线（不双写）**；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ 自动续轮**；B27 40/40 后不停、自动开 B28 40 轮；B26 40/40 收口 `4f5e452c`；B25 40/40 收口 `b7673852`；B24 40/40 收口 `17a52a76`；B23 40/40 收口 `a57d379b`；B22 40/40 收口 `6303063d`；CI 查询（~12:15）：B25 success 40；B26 success 40；B27 success 9；failure 1（R3 linux-full）；clean 0/20（锁 busy 全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 504：整数立方根 icbrt）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b27r20/`（9 `.man` + README）；新测试 `miscompile_probes::b27_r20_icbrt_opt_levels`（9 形×4 O 级；逐次 stderr 记录均空）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_cbrt_26 | icbrt(26)=2 | **2** |
  | T2_cbrt_27 | icbrt(27)=3 | **3** |
  | T3_cbrt_999 | icbrt(999)=9 | **9** |
  | T4_cbrt_1000 | icbrt(1000)=10 | **10** |
  | T5_cbrt_1e6 | icbrt(10^6)=100 | **100** |
  | T6_cbrt_1e9_mod256 | icbrt(10^9)=1000→232 | **232** |
  | T7_cbrt_1e12_mod256 | icbrt(10^12)=10000→16 | **16** |
  | T8_cbrt_8e18_mod256 | icbrt(8e18)=2000000→128 | **128** |
  | T9_cbrt_i64max_mod256 | icbrt(2^63−1)=2097151→255 | **255** |
- **可用**：整数立方根 icbrt（floor∛n）：icbrt(26)=2、icbrt(27)=3、icbrt(999)=9、icbrt(1000)=10、icbrt(10^6)=100；icbrt(10^9)=1000→232、icbrt(10^12)=10000→16、icbrt(8·10^18)=2000000→128、icbrt(2^63−1)=2097151→255（mod256）；icbrt(0)=0、icbrt(1)=1。
- **注意**：仅所列 n（含 2^63−1）；二分区间 hi=2100000（上界 ∛2^63≈2097152）；用 mid<=n/mid/mid 避免 mid³ 溢出；不证明立方根性质；输入写死；exit code 低 8 位（>255 取 mod）。
- **矩阵**：JSON `summary.r575` + MD `批 504`；行数 129 不变；`miscompile_probes` 520→**521/521**；tests 2446→**2447**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~12:15 查询）/ 门 / 锁
- **CI 查询（~12:15）**：B25 success 40（全绿）；B26 success 40（全绿）；B27 success 9（R1、R2、R4–R10）；in_progress 0；failure 1（R3 linux-full，其余 3 job success；日志需 auth 未查；保留不 rerun）；B27 未全绿（全量门未跑）→ 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B27 clean 0/20（B24 clean 0/40）；不称 clean**。
- **下一步**：B27-R21（批 505）起直至 40/40；B27 40/40 后不停、自动开 B28 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。

## 3. 全量 checkpoint（R20）
- `cargo test -p lanc --test miscompile_probes`（默认并行）→ **521 passed / 0 failed**（1619.39s）；R20 树（含 b27r1–b27r20 新测）；逐次 stderr 空。
- **clean 仍 0/20**（全量门未跑）→ 不称 clean。
