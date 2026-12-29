# B23-R20（B23 第二十轮；GAP-25 / GL-11j 批 344；**20/40 里程碑**）——**Merkle 树（叶子哈希/内部哈希/根/证明路径验证/篡改检测）4 O 级**（9 形状）；`miscompile_probes` 361/361；tests 2287；**B23 20/40**——2026-12-29

> **状态（B23-R20，2026-12-29）**：**B23 第二十轮（20/40 里程碑）**（外部主线 AI 唯一 core writer，D459/D460；B22 40/40 收口 `6303063d` 后不停自动开 B23）；**用户指令 2026-12-29“重开40轮然后继续推。每轮结束后自动继续下一轮”→ R14 起恢复自动续轮**；B21 40/40 收口 `a4bbe524`；B20 40/40 收口 `c933bed3`；**CI 查询（~22:00，runs 2645–2684）：B23 R1–R8 success（8）；B23 R9–R13、R15–R19 in_progress（10）；B23 R14 无独立 run（R14 `a687a60a` 之上为 Lead D461 docs 提交 `fb9a47b9` `[skip ci]`）；R20 待跑；B22 R19–R40 success（22，窗口内；B22 全 40 success）；B21 R1–R40 success（40；前次查询）；未见 failure；不 rerun**；clean 0/20（B23；锁 busy、全量门未跑）；B22 clean 0/40；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 344：Merkle 树）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b23r20/`（9 `.man` + README）；新测试 `miscompile_probes::b23_r20_merkle_tree_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；叶子 [10,20,30,40]，`h(x)=(31x+17)%251`，`H(a,b)=(131a+17b+3)%251`：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_leaf0 | 76 | **76** |
  | T2_leaf1 | 135 | **135** |
  | T3_internal0 | 206 | **206** |
  | T4_root | 75 | **75** |
  | T5_verify_proof | 1 | **1** |
  | T6_tamper_detect | 1 | **1** |
  | T7_tampered_root | 87 | **87** |
  | T8_num_leaves | 4 | **4** |
  | T9_leaf3 | 2 | **2** |
- **可用**：`h(x)` 叶哈希；`hh(a,b)` 父哈希；4 叶→i0=hh(l0,l1)、i1=hh(l2,l3)、root=hh(i0,i1)；叶 2 证明 = 兄弟 l3 + i0 → `hh(i0,hh(l2,l3))` 重算 == root；篡改 `h(31)` 重算得 87 ≠ 75 → 检测 1；值域 %251 便于 exit 0..250。
- **注意**：玩具哈希（非密码学安全、无域分隔/长度前缀/第二原像保护）；仅 4 叶平衡树；证明只验叶 2；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r415` + MD `批 344`；行数 129 不变；`miscompile_probes` 360→**361/361**；tests 2286→**2287**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI（~22:00 里程碑查询）/ 门 / 锁
- **CI 查询（~22:00，runs 2645–2684）**：B23 **R1–R8 success（8）**；B23 **R9–R13、R15–R19 in_progress（10）**；**R14 无独立 run**（R14 `a687a60a` 顶部已有 Lead D461 docs 提交 `fb9a47b9` `[skip ci]`，推时 remote=fb9a47b9）；R20 待跑；B22 **R19–R40 success（22，窗口内）**、B22 全 40 success；B21 R1–R40 success（40；前次查询）；**未见 failure；不 rerun**。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B23 clean 0/20（B22 clean 0/40）；不称 clean**。
- **下一步**：B23-R21（批 345）起直至 40/40；B23 40/40 后不停、自动开 B24 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
