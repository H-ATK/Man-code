# B15-R28（B15 第二十八轮；GAP-25 / GL-11j 批 74）——**String 所有权/容器 4 O 级**（9 形状：`Shelf{Vec<String>}` `&mut self` add+count、`Book{String,i64}` 方法、`Option<String>` Some/None、`(String,i64)` 解构、返回 String 的 fn、push_str 累加 eq、`Vec<String>` len/pop；**记录：`for x in Vec<String>` / `vec_get` on `Vec<String>` → E-UNSUPPORTED**）；`miscompile_probes` 90/90；tests 2016；B15 28/40——2026-12-29

> **状态（B15-R28，2026-12-29 20:xx 起）**：**B15 第二十八轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；§9-2 QEMU 单核 4 O ✅ R7；§9-4 asm ✅ R8；R6 审计；R10/R22 盘点）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 74：String 所有权/容器 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b15r28/`**（9 `.man` + README）；新测试 `miscompile_probes::b15_r28_string_ownership_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | S4_shelf | Shelf Vec<String> add×2 → 2*10+2 | **22** |
  | S5_book | Book("abc",10).size()=3+10 | **13** |
  | S6_option_string | Option::Some("abcd") match→4+10 | **14** |
  | S7_tuple_string | (String,i64) 解构 3+4 | **7** |
  | S8_return_string | greet()="hello" len | **5** |
  | S9_string_concat_var | "ab"+"cde"+"f" == "abcdef" → 6+10 | **16** |
  | S10_vec_string_len | Vec<String> 3 元素 → 3*10+1 | **31** |
  | S11_vec_string_pop | Vec<String> pop → "abc" len 3+10 | **13** |
  | S14_option_string_none | Option<String>::None → 7 | **7** |
- **可用**：`Shelf{Vec<String>}` 字段 + `&mut self` `vec_push`；`Book{String,i64}` `&self` 方法；`Option<String>` match（限定 Some/None）；`(String,i64)` 元组解构；返回 String 的 fn；String 变量 push_str + `str_eq`；`Vec<String>` `vec_len`/`vec_push`/`vec_pop`；`Book` 按值传参（move；S12=14 额外）、`Rec{t:(String,i64)}` 字段访问（S13=17 额外）、`Vec<String>` pop 后 len（S15=12 额外）。
- **不支持/限制（记录；未入套件）**：**`for x in Vec<String>` → E-UNSUPPORTED**（「for-each 是元素复制；元素类型 String 不是 Copy（也不是无所有权的纯数据枚举/结构体）」）；**`vec_get(v, i)` on `Vec<String>` → E-UNSUPPORTED**（「Vec<String> 的元素不是 Copy；vec_get 会复制 owned 元素（双 free）」）。
- **矩阵**：JSON `summary.r145` + MD `批 74`；**行数 129 不变**；**`miscompile_probes` 89→90/90**（新测试通过）；tests 2015→**2016**；evidence OK（**131/2020/6/2014/2016**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1：§9-2 QEMU 单核 4 O ✅（R7）；§9-4 asm ✅（R8）；**仅剩 §9-7 verify + independent + 全量门 + CI 4/4**（全量门未跑锁被占；CI 未全绿）；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 74 边界：`Vec<String>` 不能 for 遍历/vec_get（只能 push/len/pop）；未新增语言特性。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B15 不称 clean（B14 终 clean 0/40；B15 0/28）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **新确认 success：B15-R20 `d05d3c55`**（B15 成功轮：R2–R5、R7–R9、R11–R20）；**success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R38 `9bd2a952`**、**R39 `bc359746`**、**B15-R2–R5/R7–R9/R11–R20**；**failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；不追溯）、**B15-R25 `1b384509` att1**（Windows job step「LLVM 23.1.7 + QEMU (Windows test oracle)」failure：annotation `QEMU not found at C:\Program Files\qemu after choco install`——同 B13 R35 att1 的 choco/QEMU 安装失败；三 Linux job success；**非代码**；**已 rerun-failed-jobs → run 52295739609 att=2 queued**；att1 failure 保留、不称成功）；**仍 in_progress**：R27 `cd032b6d`、R29 `207cfcb8`、B15-R21 `db5084da`、R23 `4dbf1bf2`、R24 `fa0605b9`、R26 `31711dcc`、R27 `6799493c`、**B15-R28 `83a5691f`**（R25 att2 queued）；R37/R40/B15-R1/R6/R10/R22 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **失败调查（本轮）**：B15-R25 run jobs = linux-full success、test(ubuntu-latest) success、test(ubuntu-24.04-arm) success、**test(windows-latest) failure**；annotations：`Process completed with exit code 1.` + `QEMU not found at C:\Program Files\qemu after choco install`。→ **infra failure（非错编译/非测试失败）**；本地 `b15_r25` 测试 44.70s 通过；按 B13 R35 先例免费 rerun（不付费；D367）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b15_r28_string_ownership_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b15r28/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r145/批74）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B15-R29+）**：回填 CI；**锁窗口全量门**（若锁可用按 D407 核后回收）；GL-11j 批 75+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
