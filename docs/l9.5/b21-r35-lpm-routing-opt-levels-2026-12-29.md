# B21-R35（B21 第三十五轮；GAP-25 / GL-11j 批 279）——**路由表最长前缀匹配（LPM）4 O 级**（9 形状：7 条路由 × 9 目的地址）；`miscompile_probes` 296/296；tests 2222；B21 35/40——2026-12-29

> **状态（B21-R35，2026-12-29）**：**B21 第三十五轮**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/35（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 279：LPM 路由表）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r35/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r35_lpm_routing_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；路由表：/0→1、10/8→2、10.1/16→3、10.1.2/24→4、192.168/16→5、172.16/12→6、192.168.1/24→7：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_lpm_10_1_2_3 | 命中 /24 → nh 4 | **4** |
  | T2_lpm_10_1_9_9 | 命中 /16 → nh 3 | **3** |
  | T3_lpm_10_9_9_9 | 命中 /8 → nh 2 | **2** |
  | T4_lpm_default | 默认 /0 → nh 1 | **1** |
  | T5_lpm_192_168_1_5 | /24 胜过 /16 → nh 7 | **7** |
  | T6_lpm_192_168_2_5 | /16 → nh 5 | **5** |
  | T7_lpm_172_20_0_1 | /12 → nh 6 | **6** |
  | T8_lpm_172_32_0_1 | 默认 → nh 1 | **1** |
  | T9_lpm_172_31_255_1 | /12 边界 → nh 6 | **6** |
- **可用**：IPv4 压成 i64（`a<<24|b<<16|c<<8|d`）；`lookup`：`sh=32-plen`，`(addr>>sh)==(pfx>>sh)` → 匹配，取最大 `plen`；默认路由 `pfx=0, plen=0`（`>>32` 得 0 恒匹配）；`>>` 位移量用 i64 可用。
- **注意**：仅 7 条固定路由/非负地址；未测前缀树/路由更新/并列；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r350` + MD `批 279`；行数 129 不变；`miscompile_probes` 295→**296/296**；tests 2221→**2222**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 13:14`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 success 14 轮（R1–R14）**；R15–R34 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/35；不称 clean**。
- **下一步**：B21-R36（批 280）起继续；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
