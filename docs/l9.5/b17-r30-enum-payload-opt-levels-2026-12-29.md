# B17-R30（B17 第三十轮；GAP-25 / GL-11j 批 119）——**enum 携带 String/Vec/struct/tuple 载荷 4 O 级**（9 形状：`Val::S`、`Val::V`、`Val::N`、`EP::P(Pt)`、`Pair::Two(String,String)`、struct 持 `Val::S`、`EP::T((i64,i64))`、match 返回 String、`Mix::M(i64,String)`）；**记录：Vec<Val> for-in → E-UNSUPPORTED；for &v + match *x → E-MOVE-OUT-OF-REF；嵌套模式 → E-PARSE-TOKEN；match 臂 `{}` 块 → E-PARSE-EXPR**；`miscompile_probes` 135/135；tests 2061；B17 30/40——2026-12-29

> **状态（B17-R30，2026-12-29）**：**B17 第三十轮**（用户 21:45/21:51 新开 40 轮；goal `goal-eba768f9…` active）；**D423/D428：B17 40/40 收口后主线停手、不自动开 B18（Lead 派新 AI 接 B18；自动交接检查 00:00 起每 30 分钟）**；**B16 6/40（暂停时；CI 6/6 success）**；**B15 40/40 收口（clean 0/40）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。
> **⚠ 未决（待 Lead；见 B17-R9/P-462）**：`v[s.n]`/`v[tt.0]` 裸字段作 Vec 下标 → clang invalid IR（缺陷候选；未新开 IR/P0、未修复）；本轮未触碰相关路径。

## 1. 本轮增量（GAP-25/GL-11j 批 119：enum 复杂载荷 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b17r30/`**（9 `.man` + README）；新测试 `miscompile_probes::b17_r30_enum_payload_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | E1_enum_string | `Val::S("abc")` → `string_len` | **3** |
  | E2_enum_vec | `Val::V([1,2])` → `vec_len+10` | **12** |
  | E3_enum_n | `Val::N(7)` → n*2 | **14** |
  | E4_enum_struct | `EP::P(Pt(3,4))` → p.x*10+p.y | **34** |
  | E5_pair_strings | `Pair::Two("abc","de")` → len 和 | **5** |
  | E6_holder_val | `Holder(Val::S("wxyz"))` → `string_len+10` | **14** |
  | E7_ep_tuple | `EP::T((5,6))` → t.0*10+t.1 | **56** |
  | E8_match_string_ret | match 返回 String：`Val::S(t)=>t` → string_len | **4** |
  | E9_mix | `Mix::M(2,"hello")` → k*10 + len | **25** |
- **可用**：enum 载荷为 `String`/`Vec<i64>`/struct(`Pt`)/tuple/多字段（`A(i64,i64)`、`M(i64,String)`）；`match` 绑定并移出载荷（`string_len(s)`/`vec_len(w)`）；match 表达式各臂统一返回 String；enum 作为 struct 字段（`h.v`）；enum 作为函数返回值。另验：`Q::A(3,4)`→34；`EP::Z`→7；fn 返回 `Val` 后 match→5。
- **限制记录**（探针实测；未入 9 形）：`Vec<Val>`（Val 非 Copy）`for x in v` → **E-UNSUPPORTED**（for-each 是元素复制；含所有权/引用元素暂不支持；建议 `for x in &v`）；`for x in &v` + `match *x` → **E-MOVE-OUT-OF-REF**（不能通过引用解引用移出 owned 值）；**嵌套模式** `Option::Some(Val::N(n))` → **E-PARSE-TOKEN**（match 模式不支持嵌套 enum 模式）；**match 臂块** `Val::N(n) => { s = … }` → **E-PARSE-EXPR**（臂体须表达式，不支持 `{}` 块）。
- **矩阵**：JSON `summary.r190` + MD `批 119`；**行数 129 不变**；**`miscompile_probes` 134→135/135**（新测试通过）；tests 2060→**2061**；evidence OK（**131/2065/6/2059/2061**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 23:43:29–23:45:24`（Asia/Shanghai）。**本轮无新完成结果**。
- **已确认**：**B17 success 16 轮（R1、R3、R5、R6、R7、R8、R9、R10、R11-att2、R12-att2、R13、R14、R15、R16、R17、R18）**；**B16 6/6 success（R1–R6）**；**B15 success 33 轮**；failure 保留 B15-R25/R26/R27 att1（QEMU choco）、历史 R10–R14、R35 主 `1336f02f`。
- **in_progress**：**B17-R19 `d1602875`**（52323101149；23:05 起 ~40min）、**B17-R20 `cbfaa564`**（52323677104）、**B17-R21 `d6a08211`**（52324377129）、**B17-R22 `da05e6cc`**（52324908979）、**B17-R23 `d5ec377d`**（52325476313）、**B17-R24 `682a6e10`**（52326074866）、**B17-R25 `edfb58e3`**（52326657846）、**B17-R26 `514b6639`**（52327167362）、**B17-R27 `bf73f9d9`**（52327700871）、**B17-R28 `ae2e6877`**（52328197081）、**B17-R29 `29ab6d0f`**（52328803766）；**B17-R30 提交后 queued**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **B17-R4 `7ba9dc54` 无独立 run**（push-head 为 `[skip ci]` 的 D427 `52b62b09`）→ 其测试改动随 R5 `1997e1fa` run 覆盖；**D427/D428 docs-only `[skip ci]`** 无 run。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/6、B17 0/30；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10；B18 接棒简报 `b18-handoff-brief-2026-12-29.md`；自动交接检查 00:00 起每 30 分钟（D428）。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 119 边界：enum 复杂载荷；`Vec<Val>` 遍历/嵌套模式/臂块限制已记录；未新增语言特性。
- 全量门未跑 → **B17 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b17_r30_enum_payload_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b17r30/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r190/批119）、B17 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B17-R31+）**：**等 Lead 对 P-462 缺陷候选定级/归族**；回填 CI（R19–R30）；**锁窗口全量门**；GL-11j 批 120+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。**B17 40/40 后停手交 Lead（D423）**。
