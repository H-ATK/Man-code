# B17-R36（B17 第三十六轮；GAP-25 / GL-11j 批 124）——**字符串数字解析（`&str` 参数 + pop/char 转换 + 位权累加）4 O 级**（9 形状：`parse("123")`、`parse("42")`、`parse("9")`、digits sum、pop 反序、`parse("12")+parse("34")`、`parse("100")`、`parse("250")`、`parse("42") > parse("7")`）；`miscompile_probes` 141/141；tests 2067；B17 36/40——2026-12-29

> **状态（B17-R36，2026-12-29）**：**B17 第三十六轮**（用户 21:45/21:51 新开 40 轮；goal `goal-eba768f9…` active）；**D429（00:00）：P-462 定级 GAP-25/GL-11j P1 codegen bug 必修 → B17-R35 已修 l-mir + V1–V7 回归（`c2f4d960`；FIXED-待独立复核；未关 IR-83/未 waiver）**；**D423/D428 不变：B17 40/40 收口后主线停手、不自动开 B18（00:00 自动检查 B17 34/40 未到 40/40→未派新 AI；00:30 再查）**；**B16 6/40（暂停时；CI 6/6 success）**；**B15 40/40 收口（clean 0/40）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 124：字符串数字解析 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r36/`**（9 `.man` + README；*本批原定 R35，因 D429 P-462 修复轮顺延至 R36；探针内容不变*）；新测试 `miscompile_probes::b17_r36_string_parse_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | N1_parse123 | `parse("123")`（pop + 位权累加） | **123** |
  | N2_parse42 | `parse("42")` | **42** |
  | N3_parse9 | `parse("9")` | **9** |
  | N4_digit_sum | "12345" pop 数字和 | **15** |
  | N5_reverse | "123" pop `n=n*10+d` → 321 %100 | **21** |
  | N6_sum_parsed | `parse("12") + parse("34")` | **46** |
  | N7_parse100 | `parse("100")` | **100** |
  | N8_parse250 | `parse("250")` | **250** |
  | N9_compare | `parse("42") > parse("7")` → 1 | **1** |
- **可用**：`fn parse(s: &str) i64`（**函数返回类型不写 `->`**；参数 `&str` 接受 `string_from(...)` 的 `&s` 与字面量 `"42"`）；`string_from(s)` 从 `&str` 新建 String；`string_pop` 逐字符取（含 char→i64 `-'0'`）；位权累加 `n + d*place`；反序累加 `n*10+d`；`parse` 结果参与算术/比较。
- **矩阵**：JSON `summary.r195` + MD `批 124`；**行数 129 不变**；**`miscompile_probes` 140→141/141**（新测试通过）；tests 2066→**2067**；evidence OK（**131/2071/6/2065/2067**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 00:10:22–00:11:28`（Asia/Shanghai）。**本轮无新完成结果**。
- **已确认**：**B17 success 25 轮（R1、R3、R5、R6、R7、R8、R9、R10、R11-att2、R12-att2、R13、R14、R15、R16、17、R18、R19、R20、R21、R22-att2、R23、R24、R25、R26、R28）**｜**B17-R22 att1 failure 保留**（linux-full `lanc` cli `Text file busy` ETXTBSY 测试竞态；本地复跑通过；非代码；**att2 → success**）；**B17-R11/R12 att1 failure 保留**（R11 旧 manc audit P-18 同族；R12 Windows QEMU choco；均 att2 success）；**B16 6/6 success**；**B15 success 33 轮**（R25–R27 att1 failure 保留）；历史 R10–R14/R35 主 `1336f02f` failure 保留。
- **in_progress**：**B17-R27 `bf73f9d9`**（52327700871；23:31 起 ~40min）、**B17-R29 `29ab6d0f`**（52328803766）、**B17-R30 `d02539e2`**（52329373808）、**B17-R31 `644de459`**（52329864755）、**B17-R32 `e4f2c1e1`**（52330426802）、**B17-R33 `0b28e5a9`**（52331057272）、**B17-R34 `2e1356b9`**（52331586934）、**B17-R35 `c2f4d960`**（52333617145）；**B17-R36 提交后 queued**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **B17-R4 `7ba9dc54` 无独立 run**（push-head 为 `[skip ci]` 的 D427 `52b62b09`）→ 其测试改动随 R5 `1997e1fa` run 覆盖；**D427/D428/D429 docs-only `[skip ci]`** 无 run。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/36；不称 clean。
- **并行 Lead**：D429（00:00 自动检查；未派新 AI；00:30 再查）；task-173 verify；task-174 independent；D398 待用户；不关 GL-01/GL-10；B18 接棒简报 `b18-handoff-brief-2026-12-29.md`。

## 3. 未做 / 边界
- **P-462 修复已提交（R35；`c2f4d960`）但全量门未跑、完整 workspace 未跑、独立复核/verify 未做 → 标 FIXED-待独立复核**；不关 IR-83、不关 GAP-25/GL-11j、未 waiver。
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 124 边界：`&str` 参数/string_pop/char→i64 数字解析；空串/非数字/溢出未测；未新增语言特性。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r36_string_parse_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r36/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r195/批124）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R37+）**：**等 Lead/独立复核确认 P-462 修复**；回填 CI（R27、R29–R36）；**锁窗口全量门**；GL-11j 批 125+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。**B17 40/40 后停手交 Lead（D423）**。
