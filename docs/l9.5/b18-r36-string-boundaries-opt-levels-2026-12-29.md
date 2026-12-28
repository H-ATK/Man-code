# B18-R36（B18 第三十六轮；GAP-25 / GL-11j 批 163）——**字符串/字符边界（空串/100 长串/insert-remove 序列/replace/truncate-clear/端切片/reverse/比较）4 O 级**（9 形状：M1、M2、M3、M4、M5、M6、M7、M8、M9）；`miscompile_probes` 180/180；tests 2106；B18 36/40——2026-12-29

> **状态（B18-R36，2026-12-29）**：**B18 第三十六轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：success 22 轮（R5–R23、R25、R28、R29）；R1–R4 failure @ Format 保留；R24 基础设施、R27 windows audit flake att2 rerun in_progress（D438/task-177 授权）；R26、R30–R35 in_progress；R36 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 163：字符串/字符边界（空串/100 长串/insert-remove 序列/replace/truncate-clear/端切片/reverse/比较））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r36/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r36_string_boundaries_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | M1_empty_string | 空串 len 0 / eq "" / push 'x' → score 1+2+3 | **6** |
  | M2_long_string | 100 个 'a' 长串（len、首尾切片）→ 100 | **100** |
  | M3_insert_remove_seq | "ac"→insert b→insert d→remove(1)=b→insert(0,'x')="xacd" → 41 | **41** |
  | M4_replace_multiple | `string_replace("-","+")` → len 5 | **5** |
  | M5_replace_no_match | replace 未命中保留原串 len 3 | **3** |
  | M6_truncate_clear | truncate 3 + clear + push 'z' → 3*10+1 | **31** |
  | M7_slice_bounds | 端切片 `[0..1]` `[5..6]` `[2..4]` `[0..6]` 全真 → 4 | **4** |
  | M8_reverse | `string_reverse("abcde")`→"edcba" → 51 | **51** |
  | M9_string_compare | `string_eq_str` 5+2 + `string_eq` 10 → 17 | **17** |
- **可用**：空串 `string_from("")`：`string_len==0`、`string_eq_str(s,"")`、`string_push_char` 后 len 1；100 字符长串循环 push；`&s[99..100usize]` 端切片；`string_insert(s, usize, char)` / `string_remove(s, usize)->char` / `string_truncate(s, usize)` / `string_clear` 复合序列；`string_replace(&s, from, to)` 全量/未命中原串；`string_reverse(&s)`；`string_eq_str`（&str 比较）、`string_eq(String,String)`；切片 `&s[2..4usize]` 比较
- **注意**：ASCII/字节级：未测多字节 UTF-8 字符；`string_insert` 仅 char（非 &str）；长串 100 字符（未测 MB 级）；未测切片越界（trap）
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r36` → 1 passed（179 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2110/6/2104/2106。
- **矩阵**：JSON `summary.r234` + MD `批 163`；**行数 129 不变**；**`miscompile_probes` **180/180**（179→180）（新测试 1 passed；`--list` 计数 180）；tests 2105→**2106**；evidence OK（**131/2110/6/2104/2106**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 02:58–03:00`（Asia/Shanghai）。
- **B18 CI**：**success 22 轮（R5–R23、R25、R28、R29；R28/R29 本轮新 success）**；R1–R4 failure @ Format 保留；**R24、R27 → att2 rerun in_progress**（D438 授权；task-177）；R26、R30–R35 in_progress；R36 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/36；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：success 22 轮（R5–R23、R25、R28、R29）；R1–R4 failure @ Format 保留；R24/R27 att2 rerun in_progress（D438/task-177；att1 failure 保留）；R26、R30–R35 in_progress；R36 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/36 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 163 边界：字符串/字符边界（空串/100 长串/insert-remove 序列/replace/truncate-clear/端切片/reverse/比较）；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r36_string_boundaries_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r36/`（9 `.man` + README）、矩阵（r234/批 163）、B18 台账、报告、P-528、21 §763、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R37+）**：GL-11j 批 164+（函数指针/高阶回调）；跟踪 B18-R24/R27 att2 rerun 与 R26–R36 CI；R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
