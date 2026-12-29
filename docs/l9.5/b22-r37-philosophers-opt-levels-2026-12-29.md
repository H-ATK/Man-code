# B22-R37（B22 第三十七轮；GAP-25 / GL-11j 批 321）——**哲学家进餐（死锁/资源有序/容量）4 O 级**（9 形状）；`miscompile_probes` 338/338；tests 2264；**B22 37/40**——2026-12-29

> **状态（B22-R37，2026-12-29）**：**B22 第三十七轮**（外部主线 AI 唯一 core writer，D459/D460；暂停后 R11 恢复；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；**CI 查询（~19:47）：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；未见 failure；不 rerun**；clean 0/37（B22；锁 busy、全量门未跑）；B21 clean 0/40；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 321：哲学家进餐）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b22r37/`（9 `.man` + README）；新测试 `miscompile_probes::b22_r37_philosophers_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；5 哲学家 5 叉：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_naive_held | 朴素：持左叉 5 | **5** |
  | T2_naive_wait | 朴素：等右叉 5 | **5** |
  | T3_naive_eat | 朴素：吃 0 | **0** |
  | T4_ordered_eat | 有序：吃 5 | **5** |
  | T5_ordered_held | 有序：结束持叉 0 | **0** |
  | T6_ordered_wait | 有序：等待 0 | **0** |
  | T7_naive_deadlock | wait==5 → 1 | **1** |
  | T8_ordered_deadlock | 0 | **0** |
  | T9_capacity | ⌊5/2⌋ | **2** |
- **可用**：`hf[5]`/`of[5]` 叉状态；朴素先持左叉 `hf[i]=1` 再试 `(i+1)%5` → 全阻塞；有序 `lo=min(p,(p+1)%5), hi=max(...)` 按 lo→hi 取叉，成功吃并释放；死锁判定 `wait==5`；容量 `5/2`；guard 读全计数。
- **注意**：顺序模拟（非并发线程/无随机调度/无公平性）；固定 5 人 5 叉；固定两种策略；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r392` + MD `批 321`；行数 129 不变；`miscompile_probes` 337→**338/338**；tests 2263→**2264**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 20:19`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**CI 查询（~19:47）**：**B21 R1–R40 success（40）**；**B22 R1–R14 success（14）**；**B22 R15–R27 in_progress（13）**；R28 新 run 待跑；未见 failure；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B22 clean 0/37（B21 clean 0/40）；不称 clean**。
- **下一步**：B22-R38（批 322）起直至 40/40；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
