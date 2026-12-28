# B17-R3（B17 第三轮；GAP-25 / GL-11j 批 92）——**struct 持 `Vec` 字段 + 方法操作 4 O 级**（9 形状：add×3+total、len、first+10、has、while 内 add、vec_sort 后 first、`self.add()`×2、方法内 `vec_pop`、`vec_truncate(…,0)` 清空）；`miscompile_probes` 108/108；tests 2034；**CI 回填：B16-R1 `663a30df` → success**；B17 3/40——2026-12-29

> **状态（B17-R3，2026-12-29）**：**B17 第三轮**（用户 21:45/21:51 新开 40 轮；goal `goal-eba768f9…` active）；**D423/D424：B17 40/40 收口后主线停手、不自动开 B18（Lead 派新 AI 接 B18；B18 接棒简报已准备）**；**B16 6/40（暂停时）**；**B15 40/40 收口（clean 0/40）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 92：struct 持 Vec 字段 + 方法操作 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r3/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r3_vec_field_methods_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | B1_add_total | add 1,2,3 → total 6 | **6** |
  | B2_len | add 5,6 → len 2 | **2** |
  | B3_first | add 7,8 → first+10 | **17** |
  | B4_has | add 4,9 → has(9) → 1 | **1** |
  | B5_loop_add | while 内 add(0..4) → total 10 | **10** |
  | B6_sort_first | add 3,1,2；vec_sort(items)；first=1 | **1** |
  | B8_add_twice | `self.add(x)`×2；4,4,1,1 → 10 | **10** |
  | B9_pop_val | 方法内 `vec_pop(items)` 返回 8；+10 | **18** |
  | B10_clear | `vec_truncate(items, 0u64)` → total 0 + 5 | **5** |
- **可用**：`struct Bag { items: Vec<i64> }`；`impl` 方法内 `vec_push(self.items, x)`、`vec_len(self.items) as i64`、`for x in self.items`、`self.items[0]` 索引、`vec_contains(self.items, x)`、`vec_sort(self.items)`、`vec_truncate(self.items, 0u64)`；**方法内调另一 `self` 方法（`self.add(x)`）**。
- **签名/类型记录（探针实测）**：**`vec_pop(v)` 返回元素类型 `T`**（`Vec<i64>` → i64；此前 W3 的 `Vec<Option<i64>>` 得到 `Option<i64>` 也是元素类型，不是 Option 包装）→ 写 `let x: i64 = vec_pop(self.items)`；`vec_truncate(v, u64)`。
- **矩阵**：JSON `summary.r163` + MD `批 92`；**行数 129 不变**；**`miscompile_probes` 107→108/108**（新测试通过）；tests 2033→**2034**；evidence OK（**131/2038/6/2032/2034**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 21:58:24–22:00:26`（Asia/Shanghai）。
- **🎉 新确认 success：B16-R1 `663a30df` → success**（run 52305040587；updated 13:58:29Z；~29min）→ **B16 success 1 轮**。
- **B15 success 33 轮**（R2–R5、R7–R9、R11–R21、R23–R27、R28–R35、R37、R38）；failure 保留 B15-R25/R26/R27 att1（Windows QEMU choco；非代码）、历史 R10–R14、R35 主 `1336f02f`。
- **仍 in_progress（正常等待）**：**B16-R2 `33dfffb0`**、**B16-R3 `64f34d1e`**、**B16-R4 `20785ea8`**、**B16-R5 `b362234d`**、**B16-R6 `ce6a66e5`**、**B17-R1 `b6ad95f6`**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；**B17-R2（`838c725a`/`9ad4d08a`）与 D424 `2a351e47` 暂未见 workflow run（head_sha 查询为空；GitHub 尚未为这些 push 建 run）**——待回填；**B17-R3 提交后 queued**；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/3；不称 clean。
- **Git**：本轮 HEAD 由 Lead 的 D424 `2a351e47`（B17 2/40 监控 + B18 接棒简报，未派新 AI）在 `9ad4d08a` 之上推进；本地在 HEAD 上提交，无需 rebase。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10；B18 接棒简报 `b18-handoff-brief-2026-12-29.md`（Lead 准备）。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 92 边界：`Vec<i64>` 字段；`Vec<String>`/嵌套 Vec 字段未测；未新增语言特性。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r3_vec_field_methods_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r3/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r163/批92）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R4+）**：回填 CI（B16-R2–R6、B17-R1、B17-R2、B17-R3）；**锁窗口全量门**；GL-11j 批 93+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。**B17 40/40 后停手交 Lead（D423）**。
