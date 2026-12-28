# B17-R23（B17 第二十三轮；GAP-25 / GL-11j 批 112）——**多参数函数（8/9 参、混合类型）4 O 级**（9 形状：`sum8(1..8)`、`sum9` 加权 285→exit 29、`mix(Pt,(i64,i64),bool,char,f64,i64)` 混合 6 参×3、嵌套 `sum8`→`sum9` %100、while 内 `sum8`、负数 mix、`sum8(…,5)`）；`miscompile_probes` 128/128；tests 2054；B17 23/40——2026-12-29

> **状态（B17-R23，2026-12-29）**：**B17 第二十三轮**（用户 21:45/21:51 新开 40 轮；goal `goal-eba768f9…` active）；**D423/D428：B17 40/40 收口后主线停手、不自动开 B18（Lead 派新 AI 接 B18；自动交接检查 00:00 起每 30 分钟）**；**B16 6/40（暂停时；CI 6/6 success）**；**B15 40/40 收口（clean 0/40）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。
> **⚠ 未决（待 Lead；见 B17-R9/P-462）**：`v[s.n]`/`v[tt.0]` 裸字段作 Vec 下标 → clang invalid IR（缺陷候选；未新开 IR/P0、未修复）；本轮未触碰相关路径。

## 1. 本轮增量（GAP-25/GL-11j 批 112：多参数/混合类型调用 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r23/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r23_many_args_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | M1_sum8 | `sum8(1..8)` 8 个 i64 参数 → 36 | **36** |
  | M2_sum9w | `sum9(1..9)` 加权 = 285 → 低 8 位 29 | **29** |
  | M3_mix | `mix(Pt(1,2),(3,4),true,'a',5.0,6)`=21+1+2 | **24** |
  | M4_mix2 | `mix(Pt(10,20),(30,40),false,'b',1.0,2)`=102+1 | **103** |
  | M5_mix_flag_false | `mix(Pt(0,0),(0,0),false,'z',0.0,7)` | **7** |
  | M6_nested_call | `sum8`→8 再 `sum9(8×9)`=360 → %100 | **60** |
  | M7_loop_many | while i=1..3 累加 `sum8(i×8)` → 8+16+24 | **48** |
  | M8_mix_ret_neg | `mix(Pt(-1,-2),(-3,-4),true,'a',0,0)+100` = -7+100 | **93** |
  | M9_sum8_zero | `sum8(0,…,0,5)` → 5 | **5** |
- **可用**：8 个 i64 参数、9 个 i64 参数（加权）调用；**混合参数**（struct + tuple + bool + char + f64 + i64，共 6 参）；嵌套调用（`sum8` 结果传 `sum9`）；循环内多参调用；负数结果（-7）；helper 函数定义在 `main` 之后可用。
- **注意**：**exit code=返回值低 8 位**（M2 285 → 29）；函数内局部累加 `base` 须 `let mut`（否则 **E-ASSIGN-IMMUTABLE**）。
- **矩阵**：JSON `summary.r183` + MD `批 112`；**行数 129 不变**；**`miscompile_probes` 127→128/128**（新测试通过）；tests 2053→**2054**；evidence OK（**131/2058/6/2052/2054**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 23:21:49–23:23:51`（Asia/Shanghai）。**本轮无新完成结果**。
- **已确认**：**B17 success 11 轮（R1、R3、R5、R6、R7、R8、R9、R10、R13、R14、R11-att2）**；**B16 6/6 success（R1–R6）**；**B15 success 33 轮**；failure 保留 B15-R25/R26/R27 att1（Windows QEMU choco；非代码）、历史 R10–R14、R35 主 `1336f02f`。
- **B17-R12 att2**（52318707964；att1 failure 保留：Windows QEMU choco `QEMU not found at C:\Program Files\qemu after choco install`；Linux 3 job success）→ **in_progress att=2**（22:56 起 ~27min）。
- **in_progress**：**B17-R12 att2**（52318707964）、**B17-R15 `e514b464`**（52320580673；23:00 起 ~23min）、**B17-R16 `15bc6cc7`**（52321195219）、**B17-R17 `f8984819`**（52321794196）、**B17-R18 `c5c1e2d8`**（52322346513）、**B17-R19 `d1602875`**（52323101149）、**B17-R20 `cbfaa564`**（52323677104）、**B17-R21 `d6a08211`**（52324377129）、**B17-R22 `da05e6cc`**（52324908979）；**B17-R23 提交后 queued**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **B17-R4 `7ba9dc54` 无独立 run**（push-head 为 `[skip ci]` 的 D427 `52b62b09`）→ 其测试改动随 R5 `1997e1fa` run 覆盖；**D427/D428 docs-only `[skip ci]`** 无 run。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/23；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10；B18 接棒简报 `b18-handoff-brief-2026-12-29.md`；自动交接检查 00:00 起每 30 分钟（D428）。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 112 边界：8/9 个 i64 与混合 6 参、嵌套调用；>10 参、变长参数、跨 ABI 验证未测；未新增语言特性。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r23_many_args_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r23/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r183/批112）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R24+）**：**等 Lead 对 P-462 缺陷候选定级/归族**；回填 CI（**R12 att2**、R15–R23）；**锁窗口全量门**；GL-11j 批 113+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。**B17 40/40 后停手交 Lead（D423）**。
