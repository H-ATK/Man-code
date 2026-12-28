# B18-R17（B18 第十七轮；GAP-25 / GL-11j 批 144）——**`&mut` 参数/借用方法组合 4 O 级**（9 形状：U1、U2、U3、U4、U5、U6、U7、U8、U9）；`miscompile_probes` 161/161；tests 2087；B18 17/40——2026-12-29

> **状态（B18-R17，2026-12-29）**：**B18 第十七轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：R1–R4 → failure @ Format 步（保留）；R5 3/4 job success，windows-latest 到 Conformance report 步 ~7min（17:32Z 起；慢 runner）；R6–R16 in_progress；R17 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 144：`&mut` 参数/借用方法组合）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r17/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r17_mut_params_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | U1_mut_i64_inc | `fn inc(p: &mut i64) { *p = *p + 1 }` 两次 → 7 | **7** |
  | U2_mut_struct_bump | `fn bump(s: &mut S, d)` 两次 10+3+4 | **17** |
  | U3_swap2 | `swap2(&mut x, &mut y)`：3↔8 → 8*10+3 | **83** |
  | U4_mut_vec_push | `fn push2(v: &mut Vec<i64>, x)` 两次；len*10+last | **27** |
  | U5_mut_string_push | `fn append(s: &mut String, c: char)` 两次；len | **4** |
  | U6_mut_vec_set | `fn set(v: &mut Vec<i64>, i: usize, x)` 写 v[1]=9；和 13 | **13** |
  | U7_mut_method_via_ref | `fn twice(s: &mut S, d)` 调 `s.add(d)` 两次；r+n | **10** |
  | U8_mut_array_param | `fn fill(a: &mut [i64], x)` 写 2,4,6；和 12 | **12** |
  | U9_mut_two_params | `addboth(x: &mut i64, y: &mut i64, d)`：6*10+15 | **75** |
- **可用**：`&mut i64` 解引用写 `*p = *p + 1i64`；`&i64` 读 `*p`；`&mut S` 字段写 `s.n = s.n + d`；`&mut Vec<i64>`：`vec_push(v, x)`、`v[i] = x`；`&mut String`：`string_push_char(s, c)`；`&mut [i64]` 切片参数下标写；`&mut self` 方法经 `&mut S` 参数调用；两个 `&mut` 参数同调；`swap2(&mut x, &mut y)` 交换
- **注意**：`fn fill(a: &mut [i64; 3])` 直接 `a[i]` → **E-TYPE-MISMATCH**（改 `&mut [i64]` 切片参数或 `(*a)[i]` 可用）；`&mut` 参数写须 `*p =` 或字段/下标；不可变借用别名冲突由 borrow 检查（未在正例触发）；调用处需显式 `&mut x`
- **负例（--check，未入套件）**：`&mut [i64; 3]` 参数直接下标 → E-TYPE-MISMATCH；改 `&mut [i64]` 后 4 O 级一致（12）。
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r17` → 1 passed（160 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2091/6/2085/2087。
- **矩阵**：JSON `summary.r215` + MD `批 144`；**行数 129 不变**；**`miscompile_probes` **161/161**（160→161）（新测试 1 passed；`--list` 计数 161）；tests 2086→**2087**；evidence OK（**131/2091/6/2085/2087**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 01:37–01:40`（Asia/Shanghai）。
- **B18 CI**：R1–R4 failure @ Format 步（保留）；**R5 `f1df03ff`：3/4 job success，windows-latest 在 step 11「Conformance report」**（17:32:15Z 起 ~7min；慢 runner）；**R6–R16 in_progress**；R17 提交后 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/17；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：R1–R4 failure @ Format（保留；已 fmt 于 R5）；R5 3/4 job success（windows Conformance 步）；R6–R16 in_progress；R17 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/17 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 144 边界：`&mut` 参数/借用方法组合（i64/S/Vec/String/[i64]/&mut self/双 &mut）；记录 &mut [i64;3] 限制；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r17_mut_params_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r17/`（9 `.man` + README）、矩阵（r215/批 144）、B18 台账、报告、P-509、21 §744、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R18+）**：GL-11j 批 145+（const/static 组合）；R20 全量 checkpoint（`miscompile_probes` 全量 + 阶段盘点）；跟踪 B18-R5–R17 CI；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
