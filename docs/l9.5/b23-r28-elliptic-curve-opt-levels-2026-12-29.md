# B23-R28（B23 第二十八轮；GAP-25 / GL-11j 批 352）——**椭圆曲线点加/倍点/标量乘（y²=x³+x+1 mod 23；G=(0,1)；Fermat 求逆）4 O 级**（9 形状）；`miscompile_probes` 369/369；tests 2295；**B23 28/40**——2026-12-29

> **状态（B23-R28，2026-12-29）**：**B23 第二十八轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~22:00，runs 2645–2684）：B23 R1–R8 success（8）；B23 R9–R13、R15–R19 in_progress（10）；R14 无独立 run（Lead D461 [skip ci]）；R20 待跑；B22 R19–R40 success（22，窗口）；B21 R1–R40 success（40，前次）；未见 failure；不 rerun**；clean 0/28（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 352：椭圆曲线点加/倍点/标量乘）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r28/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r28_elliptic_curve_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；曲线 y²=x³+x+1 mod 23，G=(0,1)：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_2G_x | 6 | **6** |
  | T2_2G_y | 19 | **19** |
  | T3_3G_x | 3 | **3** |
  | T4_3G_y | 13 | **13** |
  | T5_order | 28 | **28** |
  | T6_7G_x | 11 | **11** |
  | T7_7G_y | 3 | **3** |
  | T8_G_plus_2G_x | 3 | **3** |
  | T9_negG_y | 22 | **22** |
- **可用**：`norm(x,p)`（负余归正）；`pw(base,e,m)`（Fermat 逆 `pw(den,p−2,p)`）；`padd(x1,y1,x2,y2,p,a)` 返回 `[x,y]`，无穷远用 x=−1 表示：空操作/负点抵消 (x1==x2 且 (y1+y2)%p==0) → [−1,−1]；倍点 lam=(3x²+a)/(2y)；异点 lam=(y2−y1)/(x2−x1)；x3=lam²−x1−x2、y3=lam(x1−x3)−y1 均 norm；主程序：2G..7G 连加；沿 G 累加至无穷远 count 得阶 28；G+2G x；−G 的 y=norm(−y,p)。
- **注意**：仅 p=23 曲线 y²=x³+x+1；未测其他曲线/大素数/常数时间侧信道/点压缩；非 ECDSA；教学用；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r423` + MD `批 352`；行数 129 不变；`miscompile_probes` 368→**369/369**；tests 2294→**2295**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **CI 查询（~22:00，runs 2645–2684）**：B23 R1–R8 success（8）；R9–R13、R15–R19 in_progress（10）；R14 无独立 run（Lead D461 `[skip ci]`）；R20 待跑；B22 R19–R40 success（22，窗口内）；B21 R1–R40 success（40，前次）；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/28（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R29（批 353）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
