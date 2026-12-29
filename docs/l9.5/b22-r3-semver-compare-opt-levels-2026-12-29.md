# B22-R3（B22 第三轮；GAP-25 / GL-11j 批 287）——**语义化版本比较（semver：major.minor.patch + 预发布 alpha/beta/rc）4 O 级**（9 形状）；`miscompile_probes` 304/304；tests 2230；**B22 3/40**——2026-12-29

> **状态（B22-R3，2026-12-29）**：**B22 第三轮**（外部主线 AI 唯一 core writer，D459/D460；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI：B21 查询（13:21）R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑**；clean 0/3（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 287：semver 比较）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r3/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r3_semver_compare_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_cmp_major | 1.2.3 vs 2.0.0 → cmp+1 | **0** |
  | T2_cmp_minor_numeric | 1.10.0 > 1.2.0 | **2** |
  | T3_cmp_equal | 相等 | **1** |
  | T4_cmp_zero | 0.9.9 < 1.0.0 | **0** |
  | T5_cmp_patch | 1.2.10 > 1.2.9 | **2** |
  | T6_pre_lt_release | 1.0.0-alpha < 1.0.0 | **0** |
  | T7_pre_order | alpha < beta | **0** |
  | T8_pre_gt | rc > beta | **2** |
  | T9_max_minor | 最大者 minor | **10** |
- **可用**：**`fn parse(s: &str) [i64; 4]` 数组返回可用**；`fn cmp(a: &str, b: &str) i64`；逐字符解析 major/minor/patch（遇 '.' 切段、累加 `(ch as i64)-48`）、`-` 后收预发布串；`string_eq(pre, string_from("alpha"))`；pre 空=4（release）> rc=3 > beta=2 > alpha=1；**Man 函数返回类型不能写 `->`**（`fn f() T {`）。
- **注意**：仅单标识符预发布（alpha/beta/rc/其他=0）；未测 build metadata / 多段 prerelease / 排序稳定性；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r358` + MD `批 287`；行数 129 不变；`miscompile_probes` 303→**304/304**；tests 2229→**2230**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 13:38`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 CI 查询（13:21，runs 2587–2625）**：R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/3（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R4（批 288）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
