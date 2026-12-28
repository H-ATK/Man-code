# B17-R29（B17 第二十九轮；GAP-25 / GL-11j 批 118）——**`str_*` 搜索/裁剪 4 O 级**（9 形状：`str_find`、`str_rfind`、`str_contains`、`str_starts_with`、`str_ends_with`、未找到 -1、find/rfind 组合、`str_trim`+`str_eq`、`!str_contains`）；**记录：`str_len` 不存在 → E-RESOLVE-UNDEFINED**；`miscompile_probes` 134/134；tests 2060；**CI 回填：B17-R17 `f8984819` → success（B17 success 15 轮）**；B17 29/40——2026-12-29

> **状态（B17-R29，2026-12-29）**：**B17 第二十九轮**（用户 21:45/21:51 新开 40 轮；goal `goal-eba768f9…` active）；**D423/D428：B17 40/40 收口后主线停手、不自动开 B18（Lead 派新 AI 接 B18；自动交接检查 00:00 起每 30 分钟）**；**B16 6/40（暂停时；CI 6/6 success）**；**B15 40/40 收口（clean 0/40）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。
> **⚠ 未决（待 Lead；见 B17-R9/P-462）**：`v[s.n]`/`v[tt.0]` 裸字段作 Vec 下标 → clang invalid IR（缺陷候选；未新开 IR/P0、未修复）；本轮未触碰相关路径。

## 1. 本轮增量（GAP-25/GL-11j 批 118：`str_*` 搜索/裁剪 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r29/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r29_str_search_trim_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | F1_find | `str_find("hello world", "wor")` | **6** |
  | F2_rfind | `str_rfind("ababa", "ba")` | **3** |
  | F3_contains | `str_contains("hello", "ell")` → 1 | **1** |
  | F4_starts | `str_starts_with("hello", "he")` → 1 | **1** |
  | F5_ends | `str_ends_with("hello", "lo")` → 1 | **1** |
  | F6_neg | `str_find("abc", "z")` = -1 → +10 | **9** |
  | F8_find2 | `find("abcabc","bc")*10 + rfind` = 1*10+4 | **14** |
  | F9_trim_eq | `str_eq(str_trim("  xy  "), "xy")` → 1 | **1** |
  | F10_not_contains | `!str_contains("abc", "z")` → 5 | **5** |
- **可用**：`str_find(hay, needle) -> i64`（未找到 -1）；`str_rfind`（最后一次匹配的字节下标）；`str_contains`/`str_starts_with`/`str_ends_with`（bool）；`str_trim(&str) -> &str`（去两端 ASCII 空白）；`str_eq(&str, &str) -> bool`；`!` 对 bool 取反。另验：`str_trim(" \t ab \n")` 去空白后 `str_eq(...,"ab")`→1；`str_rfind("abc","z")+10`→9。
- **限制记录**（探针实测；未入 9 形）：**`str_len` 函数不存在** → **E-RESOLVE-UNDEFINED**（「找不到函数 `str_len`」；String 用 `string_len`，&str 比较用 `str_eq`；&str 长度未测到可用 builtin）。
- **矩阵**：JSON `summary.r189` + MD `批 118`；**行数 129 不变**；**`miscompile_probes` 133→134/134**（新测试通过）；tests 2059→**2060**；evidence OK（**131/2064/6/2058/2060**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 23:40:02–23:42:15`（Asia/Shanghai）。
- **🎉 新确认 success：B17-R17 `f8984819` → success**（run 52321794196；22:57 起 ~43min）→ **B17 success 15 轮（R1、R3、R5、R6、R7、R8、R9、R10、R11-att2、R12-att2、R13、R14、R15、R16、R17）**。
- **已确认**：**B16 6/6 success（R1–R6）**；**B15 success 33 轮**；failure 保留 B15-R25/R26/R27 att1（QEMU choco）、历史 R10–R14、R35 主 `1336f02f`。
- **in_progress**：**B17-R18 `c5c1e2d8`**（52322346513；23:03 起 ~39min）、**B17-R19 `d1602875`**（52323101149）、**B17-R20 `cbfaa564`**（52323677104）、**B17-R21 `d6a08211`**（52324377129）、**B17-R22 `da05e6cc`**（52324908979）、**B17-R23 `d5ec377d`**（52325476313）、**B17-R24 `682a6e10`**（52326074866）、**B17-R25 `edfb58e3`**（52326657846）、**B17-R26 `514b6639`**（52327167362）、**B17-R27 `bf73f9d9`**（52327700871）、**B17-R28 `ae2e6877`**（52328197081）；**B17-R29 提交后 queued**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **B17-R4 `7ba9dc54` 无独立 run**（push-head 为 `[skip ci]` 的 D427 `52b62b09`）→ 其测试改动随 R5 `1997e1fa` run 覆盖；**D427/D428 docs-only `[skip ci]`** 无 run。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/29；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10；B18 接棒简报 `b18-handoff-brief-2026-12-29.md`；自动交接检查 00:00 起每 30 分钟（D428）。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 118 边界：`str_*` 只读搜索/裁剪；&str 长度/切片（B13-R18 覆盖 slices）未在本批；未新增语言特性。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r29_str_search_trim_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r29/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r189/批118）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R30+）**：**等 Lead 对 P-462 缺陷候选定级/归族**；回填 CI（R18–R29）；**锁窗口全量门**；GL-11j 批 119+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。**B17 40/40 后停手交 Lead（D423）**。
