# B17-R34（B17 第三十四轮；GAP-25 / GL-11j 批 123）——**char→i64 转换 + 字符分类 4 O 级**（9 形状：`'a' as i64`、`'z'-'a'` 差值、`'7'-'0'` 数字值、char 比较、`'A' as i64`、`'0' as i64`、pop 求和、数小写、数数字）；**记录：`i64 as char` → E-CAST-INVALID（无整数→char 转换）**；`miscompile_probes` 139/139；tests 2065；**CI 回填：B17-R23 `d5ec377d` → success（B17 success 20 轮）**；B17 34/40——2026-12-29

> **状态（B17-R34，2026-12-29）**：**B17 第三十四轮**（用户 21:45/21:51 新开 40 轮；goal `goal-eba768f9…` active）；**D423/D428：B17 40/40 收口后主线停手、不自动开 B18（Lead 派新 AI 接 B18；自动交接检查 00:00 起每 30 分钟）**；**B16 6/40（暂停时；CI 6/6 success）**；**B15 40/40 收口（clean 0/40）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。
> **⚠ 未决（待 Lead；见 B17-R9/P-462）**：`v[s.n]`/`v[tt.0]` 裸字段作 Vec 下标 → clang invalid IR（缺陷候选；未新开 IR/P0、未修复）；本轮未触碰相关路径。

## 1. 本轮增量（GAP-25/GL-11j 批 123：char→i64/字符分类 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r34/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r34_char_cast_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | C1_char_i64 | `'a' as i64 - 90` | **7** |
  | C2_delta | `'z' as i64 - 'a' as i64` | **25** |
  | C3_digit | `'7' as i64 - '0' as i64` | **7** |
  | C4_char_cmp | `c>='a'` + `c<='z'` → 2 | **2** |
  | C5_upper_val | `'A' as i64` | **65** |
  | C6_zero | `'0' as i64 - 40` | **8** |
  | C7_pop_sum | "abcde" pop 求和 495 → %100 | **95** |
  | C8_count_lower | "hello" pop 数小写字母 | **5** |
  | C9_count_digits | "a1b2c3" pop 数数字 | **3** |
- **可用**：`char as i64`（'a'→97、'A'→65、'0'→48）；char 与字面量比较（`>=`/`<=`/`==`）；`c >= 'a' && c <= 'z'` 字符分类（在 `string_pop` 循环中）；数字字符转值 `'7' as i64 - '0' as i64`。
- **限制记录**（探针实测；未入 9 形）：**`i64 as char` → E-CAST-INVALID**（「`i64` 不能 `as` 成 `char`」；`as` 允许：整数→整数、整数→浮点、浮点→浮点/指针→整数、指针→指针、bool/char→整数）——**无整数→char 转换**。
- **矩阵**：JSON `summary.r194` + MD `批 123`；**行数 129 不变**；**`miscompile_probes` 138→139/139**（新测试通过）；tests 2064→**2065**；evidence OK（**131/2069/6/2063/2065**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 23:56:06–23:57:58`（Asia/Shanghai）。
- **🎉 新确认 success：B17-R23 `d5ec377d` → success**（run 52325476313；23:18 起 ~40min）→ **B17 success 20 轮（R1、R3、R5、R6、R7、R8、R9、R10、R11-att2、R12-att2、R13、R14、R15、R16、R17、R18、R19、R20、R21、R23）**。
- **B17-R22 att2**（52324908979；att1 failure 保留：linux-full `lanc` cli `Text file busy` ETXTBSY 测试侧竞态；本地复跑通过；非代码）→ **in_progress att=2**。
- **已确认**：**B16 6/6 success（R1–R6）**；**B15 success 33 轮**；failure 保留 B15-R25/R26/R27 att1（QEMU choco）、历史 R10–R14、R35 主 `1336f02f`。
- **in_progress**：**B17-R22 att2**（52324908979）、**B17-R24 `682a6e10`**（52326074866；23:22 起 ~36min）、**B17-R25 `edfb58e3`**（52326657846）、**B17-R26 `514b6639`**（52327167362）、**B17-R27 `bf73f9d9`**（52327700871）、**B17-R28 `ae2e6877`**（52328197081）、**B17-R29 `29ab6d0f`**（52328803766）、**B17-R30 `d02539e2`**（52329373808）、**B17-R31 `644de459`**（52329864755）、**B17-R32 `e4f2c1e1`**（52330426802）、**B17-R33 `0b28e5a9`**（52331057272）；**B17-R34 提交后 queued**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **B17-R4 `7ba9dc54` 无独立 run**（push-head 为 `[skip ci]` 的 D427 `52b62b09`）→ 其测试改动随 R5 `1997e1fa` run 覆盖；**D427/D428 docs-only `[skip ci]`** 无 run。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/34；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10；B18 接棒简报 `b18-handoff-brief-2026-12-29.md`；自动交接检查 00:00 起每 30 分钟（D428）。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 123 边界：char→i64/字符分类；整数→char 不支持已记录；未新增语言特性。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r34_char_cast_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r34/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r194/批123）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R35+）**：**等 Lead 对 P-462 缺陷候选定级/归族**；回填 CI（**R22 att2**、R24–R34）；**锁窗口全量门**；GL-11j 批 124+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。**B17 40/40 后停手交 Lead（D423）**。
