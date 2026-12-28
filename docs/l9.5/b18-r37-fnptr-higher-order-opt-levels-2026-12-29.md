# B18-R37（B18 第三十七轮；GAP-25 / GL-11j 批 164）——**函数指针/高阶回调（双参 fnptr/struct 字段/Vec 元素/数组表/谓词/fold/pick/三层链）4 O 级**（9 形状：N1、N2、N3、N4、N5、N6、N7、N8、N9）；`miscompile_probes` 181/181；tests 2107；B18 37/40——2026-12-29

> **状态（B18-R37，2026-12-29）**：**B18 第三十七轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：success 22 轮（R5–R23、R25、R28、R29）；R1–R4 failure @ Format 保留；R24 基础设施、R27 windows audit flake att2 rerun in_progress（D438/task-177 授权）；R26、R30–R35 in_progress；R37 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 164：函数指针/高阶回调（双参 fnptr/struct 字段/Vec 元素/数组表/谓词/fold/pick/三层链））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r37/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r37_fnptr_higher_order_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | N1_fnptr_two_args | `fn(i64,i64)->i64` 参数；apply2(add,20,22) | **42** |
  | N2_fnptr_struct_method | struct 字段 `f` 经 `&self` 方法调用：inc(5)+10 | **16** |
  | N3_fnptr_field_assign | 字段重赋值 `o.f = dbl`；dbl(3) | **6** |
  | N4_fnptr_vec_dispatch | `Vec<fn(i64)->i64>` 取元素赋局部变量调用：6+10 | **16** |
  | N5_fnptr_array_table | `[fn(i64)->i64;3]` 函数表：5+8+16 | **29** |
  | N6_fnptr_predicate | 谓词 `fn(i64)->bool` + `&[i64]` 过滤求和 2+4+6 | **12** |
  | N7_fnptr_fold | 高阶 fold：add 和 10 + mul 积 24 | **34** |
  | N8_fnptr_pick | `pick(bool) -> fn(i64)->i64`：11+9 | **20** |
  | N9_fnptr_chain3 | 三层链 `sq(dbl(inc(2)))`=36 | **36** |
- **可用**：`fn(...) -> ...` 作参数/返回值；双参 `fn(i64,i64)->i64`；struct 字段 `f: fn(i64)->i64` + `&self` 方法里 `let g= self.f; g(x)`；**`Vec<fn(i64)->i64>` 元素**（取元素赋局部变量后调用）；**`[fn(i64)->i64;3]` 数组函数表**；谓词 `fn(i64)->bool` + `&[i64]` 过滤；高阶 fold（`fn(i64,i64)->i64`）；`pick(bool) -> fn(i64)->i64`；三层链 `chain(sq,dbl,inc,2)`
- **注意**：**数组元素直接调用 `ops[i](x)` → E-RESOLVE-NOT-CALLABLE「只能调用函数名」**；须先 `let f: fn(...) = ops[i]` 再 `f(x)`（本批 N5 首版实测）；fn 指针字段经 `&self` 读出需先赋局部变量；未测闭包转 fn 指针/higher-order generic
- **负例（--check，未入套件）**：`ops[0usize](4i64)` 数组元素直接调用 → **E-RESOLVE-NOT-CALLABLE**（「只能调用函数名」/「函数指针调用还没支持」）；改为 `let f0 = ops[0]; f0(4)` 后 4 O 级一致（29）。
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r37` → 1 passed（180 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2111/6/2105/2107。
- **矩阵**：JSON `summary.r235` + MD `批 164`；**行数 129 不变**；**`miscompile_probes` **181/181**（180→181）（新测试 1 passed；`--list` 计数 181）；tests 2106→**2107**；evidence OK（**131/2111/6/2105/2107**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 03:01–03:03`（Asia/Shanghai）。
- **B18 CI**：success 22 轮（R5–R23、R25、R28、R29）；R1–R4 failure @ Format 保留；**R24、R27 → att2 rerun in_progress**（D438 授权；task-177）；R26、R30–R35 in_progress；R37 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/37；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：success 22 轮（R5–R23、R25、R28、R29）；R1–R4 failure @ Format 保留；R24/R27 att2 rerun in_progress（D438/task-177；att1 failure 保留）；R26、R30–R35 in_progress；R37 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/37 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 164 边界：函数指针/高阶回调（双参/struct 字段/Vec/数组表/谓词/fold/pick/chain3）；记录 ops[i](x) → E-RESOLVE-NOT-CALLABLE 限制；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r37_fnptr_higher_order_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r37/`（9 `.man` + README）、矩阵（r235/批 164）、B18 台账、报告、P-529、21 §764、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R38+）**：GL-11j 批 165+（错误处理组合：Result 链/`?` 传播/Option/Result 方法）；跟踪 B18-R24/R27 att2 rerun 与 R26–R37 CI；R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
