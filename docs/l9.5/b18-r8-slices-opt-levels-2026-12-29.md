# B18-R8（B18 第八轮；GAP-25 / GL-11j 批 135）——**切片（数组/Vec/String/&str）+ &[T] 参数 4 O 级**（9 形状：A1、A2、A3、A4、A5、A6、A7、A8、A9）；`miscompile_probes` 152/152；tests 2078；B18 8/40——2026-12-29

> **状态（B18-R8，2026-12-29）**：**B18 第八轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：R1/R2/R3 failure @ Format（保留；已 fmt 于 R5）；R4 `df58ffb7`、R5 `f1df03ff`（fmt 修复）、R6 `4653229c` in_progress；R7 `f4f26920` queued；R8 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 135：切片（数组/Vec/String/&str）+ &[T] 参数）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r8/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r8_slice_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | A1_array_slice_sum | `let s: &[i64] = &a[1..3]`；for-in 求和 20+30 | **50** |
  | A2_slice_param | `fn sum(xs: &[i64]) i64`；`sum(&a[0..3])` | **60** |
  | A3_str_slice | `let s = "hello"; let t = s[1..4]`；str_eq → len*10+1 | **31** |
  | A4_string_slice | `let t: &str = &s[1..4]`；str_eq("bcd") | **4** |
  | A5_vec_slice | `let s: &[i64] = &v[1..3]`；for-in 求和 | **50** |
  | A6_extend_slice | `vec_extend(v, &a[0..2])` 后求和 1+2+3 | **6** |
  | A7_str_slice_find | `"hello world"[6..11]` eq world；str_find("r")+2 | **4** |
  | A8_slice_for_count | `&a[2..5]` for 计数 n*10 + 求和 12 | **42** |
  | A9_two_slices | `sum(&a[0..2])*10 + sum(&a[2..5])` | **42** |
- **可用**：数组切片 `&a[start..end]` → `&[i64]`；for-in / `s[0usize]` 下标；`fn sum(xs: &[i64]) i64` 参数 + for-in；`&str` 切片 `s[1..4]` 与 String 切片 `&s[1..4]` → `&str`；`&v[1..3]` Vec 切片 → `&[i64]`；`vec_extend(v, &a[0..2])` 以切片为源；str 切片后 `str_eq`/`str_find` 可用
- **注意**：for-in 变量未读 → **W-UNUSED-VARIABLE**（须使用 x，否则 stderr 非空）；切片范围须在界内（越界 = trap，未在正例中触发）；切片类型写 `&[i64]` / `&str`（无 `[T]` 值所有权）
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r8` → 1 passed（151 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2082/6/2076/2078。
- **矩阵**：JSON `summary.r206` + MD `批 135`；**行数 129 不变**；**`miscompile_probes` **152/152**（151→152）（新测试 1 passed；`--list` 计数 152）；tests 2077→**2078**；evidence OK（**131/2082/6/2076/2078**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 01:10–01:13`（Asia/Shanghai）。
- **B18 CI**：R1 `2ca02c61`、R2 `8f55245b`、R3 `ed81dbd9` → failure @ Format 步（保留；已 fmt 于 R5）；**R4 `df58ffb7`、R5 `f1df03ff`（含 fmt 修复）、R6 `4653229c` in_progress**（R4 16:56Z 起 ~16min）；R7 `f4f26920` queued；R8 提交后 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 in_progress（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/8；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：R1–R3 failure @ Format（保留；已 fmt 于 R5）；R4–R6 in_progress；R7/R8 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/8 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 135 边界：切片（数组/Vec/String/&str）+ `&[T]` 参数/切片源 vec_extend；记录 W-UNUSED-VARIABLE 限制；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r8_slice_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r8/`（9 `.man` + README）、矩阵（r206/批 135）、B18 台账、报告、P-500、21 §735、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R9+）**：GL-11j 批 136+（关联函数/构造器/方法链）；确认 B18-R4–R8 CI（fmt 修复后）；R10 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
