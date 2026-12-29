# B23-R9（B23 第九轮；GAP-25 / GL-11j 批 333）——**DNS 缓存（TTL 过期/命中/未命中/LRU 淘汰）4 O 级**（9 形状）；`miscompile_probes` 350/350；tests 2276；**B23 9/40**——2026-12-29

> **状态（B23-R9，2026-12-29）**：**B23 第九轮**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~20:35）：B21 R1–R40 success（40）；B22 R1–R29 success（29）；B22 R30–R39 in_progress（10）；R40 新 run 待跑；未见 failure；不 rerun**；clean 0/9（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 333：DNS 缓存 TTL+LRU）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r9/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r9_dns_cache_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；容量 3、TTL 5、12 次查询 (t,name) A..E：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_hits | 命中 3 | **3** |
  | T2_misses | 未命中 9 | **9** |
  | T3_evictions | 淘汰 5 | **5** |
  | T4_expired | 过期 1 | **1** |
  | T5_final_count | 末缓存 3 | **3** |
  | T6_final_ip_sum | IP 和 9 | **9** |
  | T7_final_has_A | 有 A 1 | **1** |
  | T8_final_has_B | 有 B 0 | **0** |
  | T9_first_evicted_ip | 首次淘汰 IP 2 | **2** |
- **可用**：槽数组 `sn/sip/sexp/slast[3]`；名字→ip 同行；查询：找同 name 槽 → `sexp>t` 则 hit（更新 slast）否则 miss（若存在则 expired++ 清槽）；满 3 时扫最小 slast 淘汰（记录 firstev）；找空槽插入 `exp=t+5`；末计数/ip 和/含 A/B 判定。
- **注意**：固定 12 次查询/5 个名字/容量 3/TTL 5；无负缓存/并发/真实 IP 文本；LRU 仅按 slast；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r404` + MD `批 333`；行数 129 不变；`miscompile_probes` 349→**350/350**；tests 2275→**2276**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 21:10`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~20:35）**：**B21 R1–R40 success（40）**；**B22 R1–R29 success（29）**；**B22 R30–R39 in_progress（10）**；R40 新 run 待跑；未见 failure；不 rerun。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/9（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R10（批 334）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
