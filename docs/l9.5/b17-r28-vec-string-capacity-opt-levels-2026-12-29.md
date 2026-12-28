# B17-R28（B17 第二十八轮；GAP-25 / GL-11j 批 117）——**Vec/String 容量·保留·交换删除 4 O 级**（9 形状：`vec_retain` 闭包、`vec_swap_remove`、`vec_truncate`、`vec_with_capacity`、`vec_reserve`、`vec_clear`、`vec_shrink_to_fit`、`vec_try_reserve`、`string_reserve`/`string_capacity`）；**记录：`vec_retain` 闭包须写 `|x: i64| -> bool { … }`（不写返回类型 → E-PARSE-TYPE）**；`miscompile_probes` 133/133；tests 2059；B17 28/40——2026-12-29

> **状态（B17-R28，2026-12-29）**：**B17 第二十八轮**（用户 21:45/21:51 新开 40 轮；goal `goal-eba768f9…` active）；**D423/D428：B17 40/40 收口后主线停手、不自动开 B18（Lead 派新 AI 接 B18；自动交接检查 00:00 起每 30 分钟）**；**B16 6/40（暂停时；CI 6/6 success）**；**B15 40/40 收口（clean 0/40）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。
> **⚠ 未决（待 Lead；见 B17-R9/P-462）**：`v[s.n]`/`v[tt.0]` 裸字段作 Vec 下标 → clang invalid IR（缺陷候选；未新开 IR/P0、未修复）；本轮未触碰相关路径。

## 1. 本轮增量（GAP-25/GL-11j 批 117：Vec/String 容量·保留·交换删除 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r28/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r28_vec_string_capacity_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | R1_retain | `vec_retain` 保留偶数（2+4） | **6** |
  | R2_swap_remove | `vec_swap_remove(v,1)`=2；len=4 → 2*10+4 | **24** |
  | R3_truncate | `vec_truncate(v,2)`；len*10+v[1] | **22** |
  | R4_with_capacity | `vec_with_capacity(8)` → capacity>=8 | **1** |
  | R5_reserve | `vec_reserve(v,100)` → capacity>=100 | **1** |
  | R6_clear | `vec_clear` → len | **0** |
  | R7_shrink | truncate(1)+`vec_shrink_to_fit` → len | **1** |
  | R8_try_reserve | `vec_try_reserve(v,10)` → bool | **1** |
  | R9_str_capacity | `string_reserve(s,50)` → `string_capacity>=50` | **1** |
- **可用**：`vec_retain(v, |x: i64| -> bool { return … })`（**闭包须写返回类型 `-> bool`**）；`vec_swap_remove(v, i)` 返回被删元素（末元素移入）；`vec_truncate`；`vec_with_capacity`/`vec_capacity`/`vec_reserve`/`vec_try_reserve`；`vec_clear`；`vec_shrink_to_fit`；`string_reserve`/`string_capacity`/`string_clear`/`string_truncate`/`string_shrink_to_fit`。另验：`string_clear`→0；`string_truncate(2)+string_shrink_to_fit`→2；`vec_retain` 保留 `x>1` len=4。
- **限制记录**（探针实测；未入 9 形）：闭包不写返回类型（`|x: i64| x % 2i64 == 0i64`）→ **E-PARSE-TYPE**（「闭包必须写返回类型：`|x: i64| -> i64 { ... }`」）。
- **矩阵**：JSON `summary.r188` + MD `批 117`；**行数 129 不变**；**`miscompile_probes` 132→133/133**（新测试通过）；tests 2058→**2059**；evidence OK（**131/2063/6/2057/2059**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 23:37:10–23:38:54`（Asia/Shanghai）。**本轮无新完成结果**。
- **已确认**：**B17 success 14 轮（R1、R3、R5、R6、R7、R8、R9、R10、R11-att2、R12-att2、R13、R14、R15、R16）**；**B16 6/6 success（R1–R6）**；**B15 success 33 轮**；failure 保留 B15-R25/R26/R27 att1（QEMU choco）、历史 R10–R14、R35 主 `1336f02f`。
- **in_progress**：**B17-R17 `f8984819`**（52321794196；22:57 起 ~41min）、**B17-R18 `c5c1e2d8`**（52322346513）、**B17-R19 `d1602875`**（52323101149）、**B17-R20 `cbfaa564`**（52323677104）、**B17-R21 `d6a08211`**（52324377129）、**B17-R22 `da05e6cc`**（52324908979）、**B17-R23 `d5ec377d`**（52325476313）、**B17-R24 `682a6e10`**（52326074866）、**B17-R25 `edfb58e3`**（52326657846）、**B17-R26 `514b6639`**（52327167362）、**B17-R27 `bf73f9d9`**（52327700871）；**B17-R28 提交后 queued**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **B17-R4 `7ba9dc54` 无独立 run**（push-head 为 `[skip ci]` 的 D427 `52b62b09`）→ 其测试改动随 R5 `1997e1fa` run 覆盖；**D427/D428 docs-only `[skip ci]`** 无 run。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/28；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10；B18 接棒简报 `b18-handoff-brief-2026-12-29.md`；自动交接检查 00:00 起每 30 分钟（D428）。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 117 边界：Vec/String 容量/保留/交换删除；OOM 路径（`vec_try_reserve` 失败）未测；未新增语言特性。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r28_vec_string_capacity_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r28/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r188/批117）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R29+）**：**等 Lead 对 P-462 缺陷候选定级/归族**；回填 CI（R17–R28）；**锁窗口全量门**；GL-11j 批 118+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。**B17 40/40 后停手交 Lead（D423）**。
