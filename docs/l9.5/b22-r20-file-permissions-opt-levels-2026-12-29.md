# B22-R20（B22 第二十轮 / **20/40 里程碑**；GAP-25 / GL-11j 批 304）——**文件权限位运算（rwx/八进制/owner/group/other/umask/chmod 符号）4 O 级**（9 形状）；`miscompile_probes` 321/321；tests 2247；**B22 20/40**——2026-12-29

> **状态（B22-R20，2026-12-29）**：**B22 第二十轮 / 20/40 里程碑**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI 查询（约 19:12，runs 2617–2645）：B21 R1–R40 success（40）；B22 R1–R10 success（10）；B22 R11–R19 in_progress（9）；R20 新 run 待跑；未见 failure；不 rerun**；clean 0/20（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 304：文件权限位运算）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r20/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r20_file_permissions_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_owner_exec_755 | 755 属主 x | **1** |
  | T2_other_write_644 | 644 other w | **0** |
  | T3_group_read_640 | 640 组读 | **1** |
  | T4_owner_digit_755 | (493>>6)&7 | **7** |
  | T5_group_digit_755 | (493>>3)&7 | **5** |
  | T6_other_digit_755 | 493&7 | **5** |
  | T7_umask_022 | 438 & 493 → group | **4** |
  | T8_symbolic_ux | 420 \| 64 → owner | **7** |
  | T9_add_gw_644 | 420 \| 16 → group | **6** |
- **可用**：八进制/十进制常量（755=493、644=420、640=416、666=438、掩码 493）；位字段 `(m>>6)&7`/`(m>>3)&7`/`m&7`；r=4、w=2、x=1；用 `m & 493` 代替 `~umask`；`|` 加权限位（u+x=64、g+w=16、g+x=8）。
- **注意**：仅 9 位 rwx（未含 setuid/sticky/ACL）；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r375` + MD `批 304`；行数 129 不变；`miscompile_probes` 320→**321/321**；tests 2246→**2247**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. 里程碑（B22 20/40）与 CI
- **B22 20/40**：批 285–304；探针 20 目录/180 `.man`；矩阵 r356–r375；P-653–P-672；21 §889–§908；tests 2227→**2247**（+20）；miscompile 301→**321**（+20）；clean 0/20（锁 busy 全量门未跑）。
- **CI 查询（约 19:12）**：**B21 R1–R40 success（40）**；**B22 R1–R10 success（10）**；**B22 R11–R19 in_progress（9）**；R20 新 run 待跑；未见 failure；不 rerun；未全绿 → 不称 clean。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ 全量门未跑；B22 clean 0/20；不称 clean。
- **下一步**：B22-R21（批 305）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
