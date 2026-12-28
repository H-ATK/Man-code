# B17-R39（B17 第三十九轮；GAP-25 / GL-11j 批 127）——**HashMap 算法（频次统计/更新/删除/keys/entries/长度/包含/get_or_insert）4 O 级**（9 形状：频次统计、len+contains、remove→bool、keys 和、entries 和、get_or_insert、两键计数、remove 后 keys、distinct）；**记录：`hashmap_remove` 返回 bool（非被删值）**；`miscompile_probes` 144/144；tests 2070；B17 39/40——2026-12-29

> **状态（B17-R39，2026-12-29）**：**B17 第三十九轮**（用户 21:45/21:51 新开 40 轮；goal `goal-eba768f9…` active）；**D429（00:00）：P-462 定级 GAP-25/GL-11j P1 codegen bug 必修 → B17-R35 已修 l-mir + V1–V7 回归（`c2f4d960`；FIXED-待独立复核；未关 IR-83/未 waiver）**；**D423/D428 不变：B17 40/40 收口后主线停手、不自动开 B18（00:00 自动检查 B17 34/40 未到 40/40→未派新 AI；00:30 再查）**；**B16 6/40（暂停时；CI 6/6 success）**；**B15 40/40 收口（clean 0/40）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 127：HashMap 算法 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r39/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r39_hashmap_algorithms_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | H1_freq_count | for-in Vec 计数：contains→get+1 else insert 1；get(2)*10+get(3) | **23** |
  | H2_len_contains | len*10 + 命中 1 + 未命中 0 | **21** |
  | H3_remove_bool | `hashmap_remove(m,1)` 返回 **bool**；true → 10+len(1) | **11** |
  | H4_keys_sum | `hashmap_keys(m)` → Vec<i64> 求和 1+2 | **3** |
  | H5_entries_sum | `hashmap_entries(m)` → Vec<(i64,i64)>；e.0+e.1 | **33** |
  | H6_get_or_insert | 第一次插入返回 10；第二次返回已有 10（不覆盖 99） | **20** |
  | H7_counts_two_keys | [5,5,7] 计数 → get(5)*10+get(7) | **21** |
  | H8_remove_then_keys | 插 1/2/3 删 2 → keys 和 4 → 4*10+len(2) | **42** |
  | H9_distinct | [1,1,2,2,2,3] insert（覆盖）→ len | **3** |
- **可用**：`hashmap_new()`；`hashmap_insert(m,k,v)`；`hashmap_get(m,k)`；`hashmap_contains(m,k)`；`hashmap_len(m) as i64`；**`hashmap_remove(m,k)` 返回 `bool`**（非被删值；命中 true）；`hashmap_keys(m)` → `Vec<i64>`（for-in）；`hashmap_entries(m)` → **`Vec<(i64,i64)>`**（for-in `e.0`/`e.1`）；`hashmap_get_or_insert(m,k,default)` 返回已有值或插入 default。
- **注意**：`hashmap_remove` 结果当 `i64` 用 → **E-TYPE-MISMATCH**（「hashmap_remove 的结果需要 i64，却得到 bool」）。
- **矩阵**：JSON `summary.r198` + MD `批 127`；**行数 129 不变**；**`miscompile_probes` 143→144/144**（新测试通过）；tests 2069→**2070**；evidence OK（**131/2074/6/2068/2070**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 00:18:52–00:21:17`（Asia/Shanghai）。**本轮无新完成结果**。
- **已确认**：**B17 success 26 轮（R1、R3、R5–R10、R11-att2、R12-att2、R13–R22、R23–R28）**｜att1 failure 保留：**R11**（旧 manc audit P-18 同族）、**R12**（Windows QEMU choco）、**R22**（linux-full `lanc` cli `Text file busy` ETXTBSY 测试竞态；本地通过；非代码）；**R22 att2 → success**；**B16 6/6 success**；**B15 success 33 轮**（R25–R27 att1 failure 保留）；历史 R10–R14/R35 主 `1336f02f` failure 保留。
- **in_progress**：**B17-R29 `29ab6d0f`**（52328803766；23:35 起 ~46min —— 慢 runner，非挂起）、**B17-R30 `d02539e2`**（52329373808）、**B17-R31 `644de459`**（52329864755）、**B17-R32 `e4f2c1e1`**（52330426802）、**B17-R33 `0b28e5a9`**（52331057272）、**B17-R34 `2e1356b9`**（52331586934）、**B17-R35 `c2f4d960`**（52333617145；P-462 修复）、**B17-R36 `edcb1681`**（52334072503）、**B17-R37 `69d99147`**（52334621999）、**B17-R38 `26bbf7df`**（52335188213）；**B17-R39 提交后 queued**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **B17-R4 `7ba9dc54` 无独立 run**（push-head 为 `[skip ci]` 的 D427 `52b62b09`）→ 其测试改动随 R5 `1997e1fa` run 覆盖；**D427/D428/D429 docs-only `[skip ci]`** 无 run。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/39；不称 clean。
- **并行 Lead**：D429（00:00 自动检查；未派新 AI；00:30 再查）；task-173 verify；task-174 independent；D398 待用户；不关 GL-01/GL-10；B18 接棒简报 `b18-handoff-brief-2026-12-29.md`。

## 3. 未做 / 边界
- **P-462 修复已提交（R35；`c2f4d960`）但全量门未跑、完整 workspace 未跑、独立复核/verify 未做 → 标 FIXED-待独立复核**；不关 IR-83、不关 GAP-25/GL-11j、未 waiver。
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 127 边界：HashMap 频次/更新/删除/keys/entries；缺键 `hashmap_get` = panic（旧已知）；未新增语言特性。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r39_hashmap_algorithms_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r39/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r198/批127）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R40 收口轮）**：B17 40/40 终稿（**B17 终稿报告 + 终稿审计/收口**；D423：B17 40/40 后主线停手交 Lead、不自动开 B18）；回填 CI；锁窗口全量门；P-462 等独立复核；GL-11j 批 128+ 留给 B18；SL-2；§9-7 verify；23 章同步。**B17 40/40 后停手交 Lead（D423）**。
