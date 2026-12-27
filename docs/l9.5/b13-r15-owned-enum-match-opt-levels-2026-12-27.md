# B13-R15（B13 第十五轮；GAP-25/GL-11j 批 20）——owned enum 的 `match` 绑定 / `_` / Num 变体 / 结构体字段 `h.m` / `Vec<Msg>` / `Box<Msg>` / 显式 drop / 嵌套 enum：4 形状 × 4 O 级运行值（0/2/5/1）；B13 15/40；并登记 **B13-R9 CI 首跑 failure（linux-full：`u64_values_are_compared_as_unsigned`，已知 P-18 偶发族；非 R9 改动面；免费 rerun 一次 → att2 queued）**——2026-12-27

> **状态（B13-R15，2026-12-27 23:5x）**：B13 第十五轮（新批 40 轮；新 goal `goal-822e53f0…`）；**B13 非 B12/B11/B10/B9**；**B12 停 1/40、B11 停 6/40、B10 停 28/40（保留、不续、不混入）**；基线：**B9 40/40 收口、clean 36/40（D355）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1 限定；Gate-L 仍 NOT_PASSED）**；**GL-04a / GL-04c 🟡 未完成**；**D363/D365**：每轮**单次推送**；**D366/D367**：public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 20：owned enum match/drop 4 O 级；R90）
- **背景**：`enum_drop.rs::owned_enum_payloads_are_dropped_and_moved` 覆盖 R31 owned enum 正向 12 项（match 绑定移出 / `_` / Num 变体 / 结构体字段 / Vec / Box / 显式 drop / 嵌套 enum / 绑定后使用 / take(m) / 字段拆分+借用），此前仅默认 `--run`；本轮锁定 **4 O 级**（防 enum drop glue / match 绑定移出代码生成在优化级出错）。
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b13_r12_owned_enum_match_opt_levels`；归档 `b13r11/` E1–E4 + README）：
  - E1（精简 12 项正向，去掉未用参数 `x` 的 `no_alloc_flag` 以避免 W-UNUSED-VARIABLE）→ **0**；
  - E2 `match Msg::Text("xy") { Text(x) => string_len(x), Num(_) => 0usize }` → **2**；
  - E3 `match Msg::Num(5) { Text(_) => 0i64, Num(k) => k }` → **5**；
  - E4 `match h.m { Text(x) => x, .. }` → `string_len(x) + h.k − 7` → **1**；
  - **4 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 16 运行、全部 exit 0、stderr 空**。
- 结果：`miscompile_probes` 35→**36/36**；探针 `b13r11/`；矩阵 129 行不变；`summary.r90`；矩阵 MD 批 20 记录。

## 2. CI 发现（B13-R9 首跑 failure；重要、如实登记）
- **B13-R9 `5cb876a2` run `52124207761` att1**：`completed/failure`。**仅 `linux-full (ubuntu; full workspace v1)` job `161175855918` failure**（step `cargo test --workspace (linux full v1)`）；`test (windows-latest)`、`test (ubuntu-latest)`、`test (ubuntu-24.04-arm)` 3 job **success**。
- **失败点**：`crates/manc/tests/audit.rs:1103 u64_values_are_compared_as_unsigned`（`assert_eq!(stdout.trim_end(), "1\n2\n3")`；`manc` 旧编译器 + clang 的 u64 比较测试）——唯一失败（`failed_tests=1`；35 passed；1 failed）。
- **判读**：**已知 P-18 偶发族**（`KNOWN_PITFALLS.md`：2026-12-25 R22 CI 同测试 linux-full failure → 重跑 `78ec2668` run 51736958315 success 4/4 → 确认偶发；D204）；**非 R9 改动面**（R9 diff 仅 `l-hir/src/check.rs`、`l-mir/src/lower.rs`、`miscompile_probes.rs` + 文档；`manc` 使用独立 `man-frontend`/`man-sema`/`man-codegen-llvm`，不依赖 l-hir/l-mir；**非产品回归证据**）；R9 本地回归（init_flow/field_moves/drop_frontend/borrow_soundness/real_bench/checks/l-hir/l-mir/l-codegen-llvm）全绿。
- **处置**：按 P-18/D204 先例、public 免费，**仅重跑 failed job 一次**（`POST /actions/runs/52124207761/rerun-failed-jobs`）→ **attempt=2 已建、linux-full job `161182173060` queued（started 14:55:56Z）**；**att1 failure 保留**；att2 结果下轮回填；**不称 clean**（B13 仍无 clean：全量门未跑 + 多轮 CI 未回填）；不改 `manc`/不掩失败。

## 3. 验证（B13-R15；binary sha `AADCC60594F1B8FA` 沿用——无编译器改动）
- `miscompile_probes` **36/36**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA`）；示例 19 正确；总测试 1942→**1943**；evidence OK（129/1947/6/1941/1943；B2 179/checks 406 不变）。
- **CI 回填（本轮前查询）**：**B13-R8 `ff669477` 4/4 success**；**B13-R9 `5cb876a2` att1 failure（如上；att2 queued）**；**B13-R10 `a1219a36`、B13-R12 `f40470cb`、B13-R13 `7c38edae`、B13-R14 `baaca54b` in_progress**；B13-R6 `aea72f2a` 4/4；`c7bdeca7` 4/4；R28、B11-R1..R6、B12-R1、B13-R1/R2/R4/R5 4/4；B13-R3/R7 docs-only skip；B13-R15 本轮 push 触发（下轮回填）；`241cd7dd` failure 如实。

## 4. 矩阵/探针
- 矩阵 **129 行不变**（`CLOSED 92 / FIXED 27 / FP 2 / FP-STRUCT 1 / N/A 2 / GAP-03 2 / FN-DIFF 3`；UNVERIFIED 0）；`summary.r90`；探针 `p36-rust-diff-probes/b13r11/`；矩阵 MD 批 20 记录。
- 未变：C12 CLOSED（对齐）；A68/A67/A66/A65/A64/A63/A62 FIXED；A61/A60/A59/A55/A57 FIXED；A58 CLOSED；A40 族/A47/A16-D10/A13/A14/A17/A15/B7/A18/A53/R-03；FP 2（B6/B13）+FP-STRUCT 1（B14）；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 5. 边界（诚实）
- **B13-R15**：只增 4 O 级运行探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（exit code 无法观察内存泄漏；仅覆盖不崩/值正确/无警告）；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B13 15/40；非 B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **全量门**：`ai-write.lock` 仍被其他 agent 持有 → 未跑 `scripts\check.cmd`；B13 clean 待全量门+CI+verify（不预判）。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）；R9 免费 rerun 1 次（非计费；D367 允许）；下轮回填 B13-R15 哈希、R9 att2、R10/R12/R13/R14 CI。
- **后续（B13-R16+）**：GL-11j 批 21（如 `if`/`match` 表达式值 + drop 4 O 级 / `String`/`Vec` 操作）→ GAP-07/GL-04d → GL-04c M1（task-147；spec v2 `eefb0cbb`；待排期）→ GL-11j；全量门锁窗口；CI 回填 B13-R9 att2/R10/R12/R13/R14/R15。
