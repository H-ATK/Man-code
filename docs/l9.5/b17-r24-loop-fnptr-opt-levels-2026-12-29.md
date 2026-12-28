# B17-R24（B17 第二十四轮；GAP-25 / GL-11j 批 113）——**`loop` + 函数指针（`fn(i64) -> i64`）4 O 级**（9 形状：`loop`+break、`loop`+continue、嵌套 `loop`、`loop` 内调函数、局部函数指针变量、函数指针传参、返回函数指针、两函数指针参数 `apply`×2）；**记录：`for ..=` / match guard / `Box<List>` 递归 enum / struct 字段函数指针 / 数组元素函数指针 不支持（各自诊断）**；`miscompile_probes` 129/129；tests 2055；B17 24/40——2026-12-29

> **状态（B17-R24，2026-12-29）**：**B17 第二十四轮**（用户 21:45/21:51 新开 40 轮；goal `goal-eba768f9…` active）；**D423/D428：B17 40/40 收口后主线停手、不自动开 B18（Lead 派新 AI 接 B18；自动交接检查 00:00 起每 30 分钟）**；**B16 6/40（暂停时；CI 6/6 success）**；**B15 40/40 收口（clean 0/40）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。
> **⚠ 未决（待 Lead；见 B17-R9/P-462）**：`v[s.n]`/`v[tt.0]` 裸字段作 Vec 下标 → clang invalid IR（缺陷候选；未新开 IR/P0、未修复）；本轮未触碰相关路径。

## 1. 本轮增量（GAP-25/GL-11j 批 113：`loop` + 函数指针 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r24/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r24_loop_fnptr_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | L1_loop_break | `loop { if i>=4 break; s+=i }` | **6** |
  | L2_loop_continue | `loop` + `continue` 跳过偶数（1+3+5） | **9** |
  | L7_loop_nested | 嵌套 `loop`（3×2 次 s+1） | **6** |
  | L9_loop_fnptr | `loop` 内 `add3(i)`（i=1..3）→ 4+5+6 | **15** |
  | L4_fnptr_var | `let f: fn(i64) -> i64 = add3` → f(4) | **7** |
  | L5_fnptr_param | `twice(add3, 1)` → 4 → 7 | **7** |
  | L10_fnptr_ret | `fn mk() fn(i64) -> i64`；`let f = mk()` → f(2) | **5** |
  | L12_apply2 | `apply(mul2, add3, 1)` → 2*(1+3) | **8** |
  | L13_fnptr_arg_second | `apply(add3, mul2, 5)` → 2*5+3 | **13** |
- **可用**：`loop { … break … continue … }`；嵌套 `loop`；`loop` 内调函数；**`fn(i64) -> i64` 函数指针**（类型须写 `->`）：局部变量、函数参数、作为返回值、两个函数指针参数、间接调用。
- **限制记录**（探针实测；未入 9 形）：`for i in 1..=4`（闭区间）→ **E-PARSE-EXPR / E-PARSE-TOKEN**（`..=` 不支持）；`match` guard（`n if n > 3i64 => …`）→ **E-PARSE-TOKEN**（不支持）；`enum List { Cons(i64, Box<List>), Nil }` 递归 enum → **E-UNSUPPORTED**（`Box<T>` 暂不支持元素 `List`：元素不能含引用/裸指针/函数指针/切片/闭包/令牌/原子/共享单元）；struct 字段函数指针 `o.f(1i64)` → **E-METHOD-NOT-FOUND**；数组元素函数指针 `fs[i](3i64)` → **E-RESOLVE-NOT-CALLABLE**（函数指针调用还没支持）；类型写 `fn(i64) i64`（缺 `->`）→ **E-PARSE-TOKEN**。
- **矩阵**：JSON `summary.r184` + MD `批 113`；**行数 129 不变**；**`miscompile_probes` 128→129/129**（新测试通过）；tests 2054→**2055**；evidence OK（**131/2059/6/2053/2055**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 23:24:59–23:27:09`（Asia/Shanghai）。**本轮无新完成结果**。
- **已确认**：**B17 success 11 轮（R1、R3、R5、R6、R7、R8、R9、R10、R13、R14、R11-att2）**；**B16 6/6 success（R1–R6）**；**B15 success 33 轮**；failure 保留 B15-R25/R26/R27 att1（Windows QEMU choco；非代码）、历史 R10–R14、R35 主 `1336f02f`。
- **B17-R12 att2**（52318707964；att1 failure 保留：Windows QEMU choco `QEMU not found at C:\Program Files\qemu after choco install`；Linux 3 job success）→ **in_progress att=2**（22:56 起 ~31min）。
- **in_progress**：**B17-R12 att2**（52318707964）、**B17-R15 `e514b464`**（52320580673；23:00 起 ~27min）、**B17-R16 `15bc6cc7`**（52321195219）、**B17-R17 `f8984819`**（52321794196）、**B17-R18 `c5c1e2d8`**（52322346513）、**B17-R19 `d1602875`**（52323101149）、**B17-R20 `cbfaa564`**（52323677104）、**B17-R21 `d6a08211`**（52324377129）、**B17-R22 `da05e6cc`**（52324908979）、**B17-R23 `d5ec377d`**（52325476313）；**B17-R24 提交后 queued**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **B17-R4 `7ba9dc54` 无独立 run**（push-head 为 `[skip ci]` 的 D427 `52b62b09`）→ 其测试改动随 R5 `1997e1fa` run 覆盖；**D427/D428 docs-only `[skip ci]`** 无 run。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/24；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10；B18 接棒简报 `b18-handoff-brief-2026-12-29.md`；自动交接检查 00:00 起每 30 分钟（D428）。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 113 边界：`loop`/函数指针基础；未新增语言特性；限制项已记录为实测行为（非缺陷候选；不新开 IR/P0）。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r24_loop_fnptr_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r24/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r184/批113）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R25+）**：**等 Lead 对 P-462 缺陷候选定级/归族**；回填 CI（**R12 att2**、R15–R24）；**锁窗口全量门**；GL-11j 批 114+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。**B17 40/40 后停手交 Lead（D423）**。
