# B17-R4（B17 第四轮；GAP-25 / GL-11j 批 93）——**struct 持 `String` 字段 + 方法操作 4 O 级**（9 形状：add_char×3、add_str×2、rev+eq、starts、while 内 add_char、trunc、pop+eq、`self.add_char()`×2、`has(&str)`）；`miscompile_probes` 109/109；tests 2035；**CI 回填：B16-R2 `33dfffb0` → success**；B17 4/40——2026-12-29

> **状态（B17-R4，2026-12-29）**：**B17 第四轮**（用户 21:45/21:51 新开 40 轮；goal `goal-eba768f9…` active）；**D423/D425/D426：B17 40/40 收口后主线停手、不自动开 B18（Lead 派新 AI 接 B18；自动交接检查已设）**；**B16 6/40（暂停时）**；**B15 40/40 收口（clean 0/40）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 93：struct 持 String 字段 + 方法操作 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r4/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r4_string_field_methods_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | W1_chars | add_char a,b,c → len 3 | **3** |
  | W2_add_str | add_str "ab"×2 → len 4 | **4** |
  | W3_rev_eq | 构建 "ab"；`rev()` 返回 "ba"；string_eq → 1 | **1** |
  | W4_starts | "ab"+"x"；`starts()` → str_starts_with("ab") → 1 | **1** |
  | W5_loop_chars | while 4× add_char 'x' → len 4 | **4** |
  | W6_trunc | "abcd"；trunc(2u64) → len 2 | **2** |
  | W7_pop | "abc"；pop→'c'；len 2+10 | **12** |
  | W8_add_twice | `self.add_char(c)`×2；两次 → len 4 | **4** |
  | W9_has_method | 构建 "abc"；`has("bc")`（`&str` 参数）→ str_contains → 1 | **1** |
- **可用**：`struct Word { s: String }`；`impl` 方法内 `string_push_char(self.s, c)`、`string_push_str(self.s, "ab")`、`string_len(self.s) as i64`、`string_reverse(&self.s)`（返回 String）、`string_truncate(self.s, u64)`、`string_pop(self.s)`（返回 char）；**方法参数 `t: &str` 传给 `str_contains(&self.s, t)` / `str_starts_with` / `str_ends_with`**；方法内调 `self.add_char(c)`；`string_eq(String, String)`。
- **签名/类型记录**：方法参数可用 `t: &str`；`string_reverse(&self.s)` 参需 `&str`；`string_truncate` 新长度 u64；`string_pop` 返回 char（须使用）；W10（`ends(&self,t:&str)` → str_ends_with；1）另验。
- **矩阵**：JSON `summary.r164` + MD `批 93`；**行数 129 不变**；**`miscompile_probes` 108→109/109**（新测试通过）；tests 2034→**2035**；evidence OK（**131/2039/6/2033/2035**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 22:02:21–22:04:20`（Asia/Shanghai）。
- **🎉 新确认 success：B16-R2 `33dfffb0` → success**（run 52305582001）→ **B16 success 2 轮**（R1、R2）。
- **B15 success 33 轮**；failure 保留 B15-R25/R26/R27 att1（Windows QEMU choco；非代码）、历史 R10–R14、R35 主 `1336f02f`。
- **仍 in_progress（正常等待）**：**B16-R3 `64f34d1e`**（21:35 本地起 ~29min）、**B16-R4 `20785ea8`**、**B16-R5 `b362234d`**、**B16-R6 `ce6a66e5`**、**B17-R1 `b6ad95f6`**、**B17-R3 `b5e744fa`**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；**B17-R4 提交后 queued**；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/4；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10；B18 接棒简报 `b18-handoff-brief-2026-12-29.md`（Lead 准备）；**D426 自动交接检查（schedule 每 15 分钟）**。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 93 边界：`String` 字段 + ASCII；Unicode/空串/大字符串未测；未新增语言特性。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r4_string_field_methods_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r4/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r164/批93）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R5+）**：回填 CI（B16-R3–R6、B17-R1/R3–R4）；**锁窗口全量门**；GL-11j 批 94+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。**B17 40/40 后停手交 Lead（D423）**。
