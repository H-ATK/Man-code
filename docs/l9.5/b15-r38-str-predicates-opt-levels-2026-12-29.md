# B15-R38（B15 第三十八轮；GAP-25 / GL-11j 批 83）——**`str_*` 谓词 + String/Vec 容量操作 4 O 级**（9 形状：`str_contains`/`str_starts_with`/`str_ends_with` 真与假共 6、`string_push_char`+len、`string_reserve`+`string_push_str`、`vec_drain` 后 len）；`miscompile_probes` 99/99；tests 2025；**CI 回填：B15-R29 `753e608a`、B15-R30 `1ac59bde` → success（另 R25/R26 att2、R28 已 success）**；B15 38/40——2026-12-29

> **状态（B15-R38，2026-12-29）**：**B15 第三十八轮**（B14 40/40 收口后 D413 连续制；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**GL-04c M1：§9-2 ✅ R7；§9-4 ✅ R8；仅剩 §9-7 verify+independent+全量门+CI 4/4**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 83：str 谓词 + String/Vec 容量操作 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r38/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r38_str_predicates_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_str_contains | "hello world" 含 "wor" → 1 | **1** |
  | T2_str_starts | "hello" 以 "he" 开头 → 1 | **1** |
  | T3_str_ends | "hello" 以 "lo" 结尾 → 1 | **1** |
  | T4_str_contains_false | "hello" 不含 "xyz" → 1 | **1** |
  | T5_str_starts_false | "hello" 不以 "lo" 开头 → 1 | **1** |
  | T6_str_ends_false | "hello" 不以 "he" 结尾 → 1 | **1** |
  | T7c_push_char | "abc" push_char 'd' → len 4 | **4** |
  | T8b_string_reserve | reserve(10u64) + push_str "de" → len 5 | **5** |
  | T9c_vec_drain | [1,2,3] drain(0usize,2usize) → len 1 | **1** |
- **可用**：`str_contains`/`str_starts_with`/`str_ends_with`（返回 bool）；`string_push_char(s, 'd')`（**返回 `()`**）；`string_reserve(s, u64)`；`vec_drain(v, usize, usize)`（**start/end 需 usize**；返回 `()`；len 3→1）；`string_try_reserve(s, 10u64)` → **bool**（另验 1；未入 9 形）。
- **签名/类型记录（探针实测）**：`string_len` 返回 **u64**（需 `as i64`）；`string_reserve`/`string_try_reserve` 第二参 **u64**；`vec_drain` 的 start/end 需 **usize**（用 i64 → E-TYPE-MISMATCH：`vec_drain 的起始下标需要 u64`）；`string_push_char` 返回 `()`；`string_try_reserve` 返回值必须使用（否则 E-UNUSED-RESULT；返回 bool）。
- **矩阵**：JSON `summary.r154` + MD `批 83`；**行数 129 不变**；**`miscompile_probes` 98→99/99**（新测试通过）；tests 2024→**2025**；evidence OK（**131/2029/6/2023/2025**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 21:20:52`（Asia/Shanghai）。
- **新确认 success**：**B15-R29 `753e608a` → success**（run 52298117500）；**B15-R30 `1ac59bde` → success**（run 52298831231）。（B15-R25 `1b384509` att2 success、B15-R26 `31711dcc` att2 success、B15-R28 `83a5691f` success — 已在前轮确认。）
- **success 合计**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R38 `9bd2a952`**、**R39 `bc359746`**、**B15-R2–R5/R7–R9/R11–R21/R23–R26/R28/R29/R30**；**failure 保留**：**R10–R14**（BI 漂移）、**R35 主 `1336f02f`**（探针缺失；不追溯）、**B15-R25 `1b384509` att1**、**B15-R26 `31711dcc` att1**、**B15-R27 `6799493c` att1**（均 Windows QEMU choco failure：`QEMU not found at C:\Program Files\qemu after choco install`；非代码）；
- **仍 in_progress（正常等待）**：R27 `cd032b6d`、R29 `207cfcb8`（历史 run）、**R27 att2（52296740147 att=2；21:07:44 本地起）**、**B15-R31 `4269cec7`**、**B15-R32 `67a57a7b`**、**B15-R33 `f01cec7e`**、**B15-R34 `ec65837a`**、**B15-R35 `69cf325b`**、**B15-R37 `2ff46224`**；**B15-R38 提交后 queued**；R37/R40/B15-R1/R6/R10/R22 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 3. 未做 / 边界
- GL-04c M1：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**仅剩 §9-7 verify + independent + 全量门 + CI 4/4**（全量门未跑锁被占；CI 未全绿）；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 83 边界：str 谓词仅 ASCII 字面量；Unicode 边界、空串、`str_contains("", "")`、大小写未测。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/38）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r38_str_predicates_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r38/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r154/批83）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R39+）**：回填 CI（**R27 att2；R31–R35、R37、R38**）；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 84+；B15 末段盘点；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
