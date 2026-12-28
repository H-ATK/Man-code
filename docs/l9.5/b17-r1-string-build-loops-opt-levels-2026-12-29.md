# B17-R1（**B17 首轮**；GAP-25 / GL-11j 批 90）——**String 循环构建 + 变更 4 O 级**（9 形状：循环 push_str、循环 push_char、构建后 reverse+eq、构建后 eq、truncate、remove+len、insert+len、pop+char eq、交替 0/1 构建+eq；**首次运行瞬态 lld-link permission denied（lanc-30152；同 R18/R34/R4）重跑全过**）；`miscompile_probes` 106/106；tests 2032；**CI 回填：B15-R35 `69cf325b`、B15-R37 `2ff46224` → success（B15 success 32 轮）**；B17 1/40——2026-12-29

> **状态（B17-R1，2026-12-29）**：**B17 首轮**（用户 21:45 指示：“继续。先清空后台剩余的待发送目标消息。然后重新开40轮从第一轮开始继续推进度”）——**新批 B17 R1 起**；**B16 6/40（R1–R6 后按用户 21:43 指示暂停）**；**B15 40/40 收口（clean 0/40；CI 未 4/4 → M1 未达退出标准）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。**goal：工具报告“the model cannot resume a paused goal; the user must resume it”——本轮 B17-R1 按用户直接指示执行；goal 仍 paused（需用户在 goal 面板恢复才能自动续轮）。**

## 1. 清空后台待发送消息 / 环境核对（用户 21:45 指示）
- `schedule_list` → **items [] / total 0**（无待发送定时目标消息）；`job_list` → **无 running 后台任务**（仅旧 completed pwsh）；**无待清空项**（已确认清空/为空）。
- `ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19）**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → 全量门未跑。

## 2. 本轮增量（GAP-25/GL-11j 批 90：String 循环构建 + 变更 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r1/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r1_string_build_loops_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | S1_loop_pushstr | 循环 4× push_str "ab" → len 8 | **8** |
  | S2_loop_pushchar | 循环 5× push_char 'x' → len 5 | **5** |
  | S3b_reverse_built | 构建 "aaaaa"；`string_reverse(&s)`；`string_eq(r, string_from("aaaaa"))` → 1 | **1** |
  | S4b_eq_built | 循环 3× "ab" → "ababab"；`string_eq(s, string_from("ababab"))` → 1 | **1** |
  | S5b_truncate_built | 4×'z' → `string_truncate(s, 2u64)` → len 2 | **2** |
  | S6b_remove_built | "abcd" → `let _d: char = string_remove(s, 1usize)` → len 3 | **3** |
  | S7b_insert_built | "abcd" → `string_insert(s, 1u64, 'X')` → len 5 | **5** |
  | S8b_pop_built | "abc" → `let c: char = string_pop(s)`；c=='c' → len 2 + 10 | **12** |
  | S9b_alternate_build | 循环交替 push '0'/'1' → "010101" → eq → 1 | **1** |
- **可用**：循环 `string_push_str`/`string_push_char` 构建；`string_eq(a, b)`（两参均 **String**；需 `string_from`）；`string_reverse(&s)`（参 **&str**；返回 String）；`string_truncate(s, u64)`；`string_remove(s, usize)` 返回 **char**（须绑定）；`string_insert(s, u64, char)`；`string_pop` 返回 char（须使用/比较）。
- **签名/类型记录（探针实测）**：`string_eq` 参必须 String（传 &str → E-TYPE-MISMATCH）；`string_reverse` 参需 `&str`（传 String → E-TYPE-MISMATCH）；`string_truncate` 新长度 u64；`string_remove` 位置 u64/usize（字节下标）且**返回值必须使用**（否则 E-UNUSED-RESULT）；`string_insert` 位置 u64、第三参 char。
- **⚠ 瞬态构建失败（第 3 次同路径；非错编译；不登记 FN/P0）**：首次运行 `b17_r1` 遇 `lld-link: error: failed to write output '…\Temp\lanc-30152\a.out': permission denied`（**同一 `lanc-30152`**，同 R18、R34、R4）→ 重跑 19.21s 全过。累计瞬态：R2、R18、R19-C9、R34、B16-R4、B17-R1。
- **矩阵**：JSON `summary.r161` + MD `批 90`；**行数 129 不变**；**`miscompile_probes` 105→106/106**（新测试通过）；tests 2031→**2032**；evidence OK（**131/2036/6/2030/2032**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。
- **B17 台账**：新 `docs/l9.5/mainline-40-rounds-2026-12-29-b17.md`（B17-R1 起）。

## 3. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 21:49:05`（Asia/Shanghai）。
- **🎉 新确认 success：B15-R35 `69cf325b` → success**（run 52302247923）；**B15-R37 `2ff46224` → success**（run 52303129197）。
- **B15 success 32 轮**：R2–R5、R7–R9、R11–R21、R23–R27、**R28–R35**、**R37**；**failure 保留**：B15-R25/R26/R27 att1（Windows QEMU choco；非代码）、历史 R10–R14、R35 主 `1336f02f`。
- **仍 in_progress（正常等待）**：**B15-R38 `5206020b`**（21:22 本地起 ~27min）、**B16-R1 `663a30df`**、**B16-R2 `33dfffb0`**、**B16-R3 `64f34d1e`**、**B16-R4 `20785ea8`**、**B16-R5 `b362234d`**、**B16-R6 `ce6a66e5`**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；**B17-R1 提交后 queued**；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/1；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 90 边界：ASCII 字符循环构建；Unicode/空串/大字符串/容量未测；未新增语言特性。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 5. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r1_string_build_loops_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r1/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r161/批90）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R2+，需先解决 goal 恢复）**：用户指示继续——**goal 工具拒绝模型 resume（需用户恢复）**；如用户已恢复/再说“继续”，则从 B17-R2（批 91+）起：回填 CI（B15-R38、B16-R1–R6、B17-R1）；**锁窗口全量门**；GL-11j 批 91+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
