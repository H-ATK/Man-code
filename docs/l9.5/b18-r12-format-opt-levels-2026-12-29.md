# B18-R12（B18 第十二轮；GAP-25 / GL-11j 批 139）——**format/format_into 字符串构建 4 O 级**（9 形状：F1、F2、F3、F4、F5、F6、F7、F8、F9）；`miscompile_probes` 156/156；tests 2082；B18 12/40——2026-12-29

> **状态（B18-R12，2026-12-29）**：**B18 第十二轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：R1–R4 → failure @ Format 步（保留）；R5 `f1df03ff`、R6 `4653229c`、R7 `f4f26920`、R8 `1ad39c1c`、R9 `694d8893`、R10 `b1199c4c`、R11 `002e38b4` in_progress；R12 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 139：format/format_into 字符串构建）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r12/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r12_format_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | F1_format_i64 | `format("v=@{n}")` → eq "v=42"；len*10+1 | **41** |
  | F2_format_multi | `@{n}/@{t}/@{w}` → "7/true/xy"；len*10+1 | **91** |
  | F3_format_neg | `format("n=@{n}")` n=-12 → "n=-12"；len | **5** |
  | F4_format_float | f64 1.5 → "1.5"；len*10+1 | **31** |
  | F5_format_bool | bool false → "b=false"；len | **7** |
  | F6_format_into_len | `format_into(&mut [u8;32], "x=@x")` → Ok(4) | **4** |
  | F7_format_into_err | `[u8;2]` 缓冲不足 → Err(need=4) | **4** |
  | F8_format_into_bytes | Ok(4) 且 `buf[0]`='x'(120)+`buf[2]`='4'(52) | **172** |
  | F9_format_then_push | format 后 `string_push_str(out,"!")` → "v=42!" len | **5** |
- **可用**：`format("…@{x}…") -> String`（i64/f64/bool/&str）；`format_into(buf, fmt) -> Result<usize, usize>`：buf `&mut [u8]`（`[u8; 32] = [0u8; 32]` + `&mut buf`）；format_into Ok(n)=写入字节数；Err(need)=所需长度（探针 F7 得 4）；成功后可读 `buf[i] as i64` 验证字节（'x'=120、'4'=52）；format 结果可继续 string_push_str/string_eq_str；`@{n}` 负数/浮点/布尔可用
- **注意**：**`@{c}` char 格式化 → E-FORMAT-TYPE**（「`@{...}` 里只能是整数 / 浮点 / `str` / `&str` / `bool`」）；`format_into` 第二参必须是含 `@` 的格式字面量；format 返回 String；未测格式宽度/精度对齐（未声称）
- **负例（--check，未入套件）**：`format("c=@{c}")`（char）→ `E-FORMAT-TYPE`；help：@{...} 仅整数/浮点/str/&str/bool。
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r12` → 1 passed（155 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2086/6/2080/2082。
- **矩阵**：JSON `summary.r210` + MD `批 139`；**行数 129 不变**；**`miscompile_probes` **156/156**（155→156）（新测试 1 passed；`--list` 计数 156）；tests 2081→**2082**；evidence OK（**131/2086/6/2080/2082**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 01:25–01:28`（Asia/Shanghai）。
- **B18 CI**：R1–R4 failure @ Format 步（保留；R5 起 fmt 修复）；**R5 `f1df03ff`、R6 `4653229c`、R7 `f4f26920`、R8 `1ad39c1c`、R9 `694d8893`、R10 `b1199c4c`、R11 `002e38b4` in_progress**（R5 17:04:57Z 起 ~22min；慢 runner / 并发队列）；R12 提交后 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/12；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：R1–R4 failure @ Format（保留；已 fmt 于 R5）；R5–R11 in_progress（17:04Z 起最长 ~22min）；R12 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/12 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 139 边界：format/format_into（i64/f64/bool/&str；Ok 字节/Err need；u8 缓冲/字节读取）；char→E-FORMAT-TYPE 负例；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r12_format_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r12/`（9 `.man` + README）、矩阵（r210/批 139）、B18 台账、报告、P-504、21 §739、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R13+）**：GL-11j 批 140+（struct 数组字段/嵌套 struct 组合）；确认 B18-R5–R12 CI（慢 runner 但应逐步 success）；R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
