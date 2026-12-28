# B18-R13（B18 第十三轮；GAP-25 / GL-11j 批 140）——**struct 数组字段/嵌套 struct/数组元素 struct 4 O 级**（9 形状：P1、P2、P3、P4、P5、P6、P7、P8、P9）；`miscompile_probes` 157/157；tests 2083；B18 13/40——2026-12-29

> **状态（B18-R13，2026-12-29）**：**B18 第十三轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：R1–R4 → failure @ Format 步（保留）；R5 3/4 job success（linux-full/ubuntu/arm），windows-latest in_progress（慢 runner）；R6–R12 in_progress；R13 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 140：struct 数组字段/嵌套 struct/数组元素 struct）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r13/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r13_struct_array_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | P1_array_field_rw | `Bag { a: [i64;3] }` 写 b.a[1]=20；求和 | **24** |
  | P2_array_field_for | `for x in b.a` 数组字段 for-in 求和 4+5+6 | **15** |
  | P3_nested_struct | `Outer { i: Inner, k }`：o.i.v*10+o.k | **73** |
  | P4_struct_array | `[Pt; 2]` 数组 for-in：sum (x+y) 1+2+3+4 | **10** |
  | P5_nested_array_field | `rows: [[i64;2];2]` 写 `m.rows[1][0]=9` → 1*100+9*10+4 | **194** |
  | P6_array_of_structs | `Outer { ps: [Pair;2] }`：ps[1].b*10+ps[0].a | **41** |
  | P7_nested_field_method | `&mut self` bump 经 `o.i.bump(3)`、`bump(4)` → 8+12+2 | **22** |
  | P8_array_from_fn | 数组 `[make(2),make(5)]`（函数返回 struct）：arr[0].x*10+arr[1].y | **26** |
  | P9_array_elem_copy | 数组元素 struct 拷贝 c=arr[0]；改 c.x=9；原 arr[0].x 不变 | **19** |
- **可用**：struct 字段 `[i64; 3]` / `[[i64; 2]; 2]` / `[Pair; 2]`；`b.a[i] = v` 写；`for x in b.a` 数组字段 for-in 可用；嵌套 struct 字段链 `o.i.v` 读写；`&mut self` 方法经 `o.i.bump(d)`；数组字面量含 struct `[Pt(1,2), Pt(3,4)]`；`for p in pts` 可用；数组元素 struct 值拷贝语义（改副本不影响原元素）；函数返回 struct 作数组元素 `[make(2), make(5)]`
- **注意**：数组长度固定 `[T; N]`；未测动态长度字段（Vec 已另行覆盖）；struct 字段数组元素写需 `let mut` 绑定；嵌套访问链长度有限（本批 2 层）
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r13` → 1 passed（156 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2087/6/2081/2083。
- **CI 诊断（R5 job 级）**：linux-full success、ubuntu-latest success、ubuntu-24.04-arm success；**windows-latest in_progress**（17:05Z 起 ~24min；慢 runner，非失败）；R5 尚未出结论。
- **矩阵**：JSON `summary.r211` + MD `批 140`；**行数 129 不变**；**`miscompile_probes` **157/157**（156→157）（新测试 1 passed；`--list` 计数 157）；tests 2082→**2083**；evidence OK（**131/2087/6/2081/2083**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 01:27–01:30`（Asia/Shanghai）。
- **B18 CI**：R1–R4 failure @ Format 步（保留）；**R5 `f1df03ff`：linux-full / ubuntu-latest / ubuntu-24.04-arm → success，windows-latest in_progress**（17:05Z 起 ~24min；慢 runner，非失败）；**R6 `4653229c`、R7 `f4f26920`、R8 `1ad39c1c`、R9 `694d8893`、R10 `b1199c4c`、R11 `002e38b4`、R12 `ae8ea489` in_progress**；R13 提交后 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/13；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：R1–R4 failure @ Format（保留；已 fmt 于 R5）；R5 3/4 job success（windows in_progress）；R6–R12 in_progress；R13 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/13 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 140 边界：struct 数组字段/嵌套 struct/数组元素 struct/嵌套字段 &mut self 方法/值拷贝；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r13_struct_array_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r13/`（9 `.man` + README）、矩阵（r211/批 140）、B18 台账、报告、P-505、21 §740、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R14+）**：GL-11j 批 141+（enum 载荷 + match + Result 综合）；跟踪 B18-R5–R13 CI（慢 runner）；R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
