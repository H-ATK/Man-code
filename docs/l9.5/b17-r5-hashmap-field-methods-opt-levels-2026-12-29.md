# B17-R5（B17 第五轮；GAP-25 / GL-11j 批 94）——**struct 持 `HashMap` 字段 + 方法操作 4 O 级**（9 形状：put/get、len、has、**has 守护缺键后 get**、覆盖写、while 内 put、remove、get_or_insert、has 缺键；**记录：`hashmap_get` 缺键 = panic（有定义失败）→ panic_handler loop 下 TIMEOUT 观测；非错编译**）；`miscompile_probes` 110/110；tests 2036；**CI 回填：B16-R3–R6 + B17-R1 → success → B16 6/6 success**；B17 5/40——2026-12-29

> **状态（B17-R5，2026-12-29）**：**B17 第五轮**（用户 21:45/21:51 新开 40 轮；goal `goal-eba768f9…` active）；**D423/D428：B17 40/40 收口后主线停手、不自动开 B18（Lead 派新 AI 接 B18；自动交接检查 00:00 起每 30 分钟）**；**B16 6/40（暂停时；CI 6/6 success）**；**B15 40/40 收口（clean 0/40）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 94：struct 持 HashMap 字段 + 方法操作 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r5/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r5_hashmap_field_methods_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | H1_put_get | put(1,10),(2,20) → get(2) | **20** |
  | H2_len | put×3 → len | **3** |
  | H3_has | put(5,50) → has(5) → 1 | **1** |
  | H4_guard_missing | has(9) 假 → else `get(1)+7` | **17** |
  | H5_overwrite | put(1,10) 后 put(1,99) → get(1) | **99** |
  | H6_loop_put | while 1..=5 put(i,i*10) → get(4)+len | **45** |
  | H7_remove | `let _r: bool = hashmap_remove(m,1)` → len+get(2) | **21** |
  | H8_get_or_insert | 存在→10；缺→7；a+b | **17** |
  | H9_has_missing | put(4,40)；has(7) 假 → 0 | **0** |
- **可用**：`struct Store { m: HashMap<i64, i64> }`；`impl` 方法内 `hashmap_insert(self.m,k,v)`、`hashmap_get(self.m,k)`（返回 **i64**，非 Option）、`hashmap_len(self.m) as i64`、`hashmap_contains(self.m,k)`、`hashmap_remove(self.m,k)`（返回 **bool**）、`hashmap_get_or_insert(self.m,k,default)`。
- **⚠ 记录（重要语义；非错编译/非挂起 bug）**：**`hashmap_get` 缺键 = panic（有定义失败；GAP-30 规范）**——探针 H4_missing（不查 contains 直接 `get(m,9)`）在 4 O 级全部 **TIMEOUT**（panic handler `loop {}` 使 panic 表现为挂起）；正确用法：`hashmap_contains` 守护（H4_guard=17）或 `hashmap_get_or_insert`（H8=17）。**不登记 FN/P0；不新开 IR**。
- **类型记录**：`hashmap_get(m,k) -> i64`；`hashmap_remove(m,k) -> bool`（须绑定/使用）；`hashmap_get_or_insert(m,k,default) -> i64`（`m` 须 `let mut`）；`hashmap_insert` 首参必须可变。
- **矩阵**：JSON `summary.r165` + MD `批 94`；**行数 129 不变**；**`miscompile_probes` 109→110/110**（新测试通过）；tests 2035→**2036**；evidence OK（**131/2040/6/2034/2036**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。
- **孤儿清理**：清理 2 个旧 `a.out` 孤儿（PID 28864 `lanc-30004`、30008 `lanc-30152`；19:05/19:08 起，各 ~11k CPU 秒）——**仅按 PID 精确 kill**（非全局按名杀）；另有本轮 H4_missing 探针的 a.out（`taskkill /T` 已清）。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 22:06:13–22:21:56`（Asia/Shanghai）。
- **🎉 大批新 success**：**B16-R3 `64f34d1e`、B16-R4 `20785ea8`、B16-R5 `b362234d`、B16-R6 `ce6a66e5`、B17-R1 `b6ad95f6` → success** → **B16 success 6/6（R1–R6 全部 success）**；**B17 success 1 轮（R1）**；**B15 success 33 轮**。
- **failure 保留**：B15-R25/R26/R27 att1（Windows QEMU choco；非代码）、历史 R10–R14、R35 主 `1336f02f`。
- **仍 in_progress**：**B17-R3 `b5e744fa`**（run 52310594206）；B17-R4 `7ba9dc54` / B17-R5 提交后待建 run；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/5；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10；B18 接棒简报 `b18-handoff-brief-2026-12-29.md`（Lead 准备）；**D428：自动交接检查 00:00 起每 30 分钟（schedule-85a871a4）**。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 94 边界：`HashMap<i64,i64>` 字段 + ASCII；String 键/嵌套 HashMap 未测；缺键 get 不测（规范 panic）。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r5_hashmap_field_methods_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r5/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r165/批94）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R6+）**：回填 CI（B17-R3/R4/R5）；**锁窗口全量门**；GL-11j 批 95+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。**B17 40/40 后停手交 Lead（D423）**。
