# 待修专项第 400 轮：`lanc new` 同时生成 `mans.lock`（新项目 doctor 绿）（`cli` 51→52）（2026-12-20）

> 修复 AI 新窗口（383–422）第 18 轮；项目 **258/280**；goal 轮次头 17/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/cli.rs`（+12/−2）、`crates/lanc/tests/cli.rs`（+1 端到端，+75）；提交 `993f38d`（基于 `d91b40b`）。

## 1. 真 bug ㉒：`lanc new` 出厂项目 `doctor` 不绿（缺 `mans.lock`）
旧实测：
- `lanc new fresh` → exit 0，只生成 `mans.toml` + `src/main.man`（**无 `mans.lock`**）；
- 进 `fresh/` 跑 `lanc doctor` → **exit 1**：`[FAIL] D12 (E-DOCTOR-PKG) pkg verify 失败：error[E-PKG-LOCK]: .\mans.lock 与当前依赖树不一致，请重跑 lanc pkg lock`；
- `lanc build` 成功也不改变；手动 `lanc pkg lock` 后 `doctor` 才 exit 0（`[ok] D12 mans.toml / mans.lock 一致`）。
即 `new` 生成的项目**出厂就不自洽**（D12 是 doctor 的唯一 error）。

## 2. 修（`cli.rs` `new_project` + help）

- 写完 `src/main.man` 后同时写 0 依赖 `mans.lock` = `crate::pkg::render_lock(&[])`（与 `lanc pkg lock` 输出**逐字节一致**，含 lock 头、无 `[[package]]`）；
- `new` 输出多列 `  mans.lock`；main help 与 `new --help` 的「生成 mans.toml + src/main.man」→「生成 mans.toml + mans.lock + src/main.man」；
- 副作用检查：`lanc new` 原有测试（`lanc_new_project_build_run_end_to_end`、`lanc_new_env_lsp_reject_bad_args`）不依赖「无 mans.lock」→ 通过。

## 3. 新增端到端（`cli` 51→**52**）

`lanc_new_project_is_doctor_green_and_locked`：
1. `lanc new probe` → exit 0、输出含 `mans.lock`、`probe/mans.lock` 存在且含 lock 头、无 `[[package]]`；
2. 新项目 `doctor` → **exit 0** + `[ok]` D12「mans.toml / mans.lock 一致」、无 `E-PKG-LOCK`/`E-DOCTOR-PKG`（旧代码 exit 1 + D12 FAIL）；
3. `pkg verify` → 0；`pkg lock` → 0「0 个依赖」且 `mans.lock` 逐字节不变（幂等）；再 `verify` → 0。

## 4. 验证（快照 `C:\tmp\man-origin-400` = `d91b40b` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧 `new` 输出无 `mans.lock`、无 lock 文件（2.64s；touch mtime 重编）→ 新代码 PASS。
- 全量 `cli` **51→52（7.96s）**；`checks help` 2/2；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `993f38d`（`cli.rs` +12/−2、`tests/cli.rs` +75；仅 own 2 文件；base=`d91b40b`）。

## 5. 主线 / 发布 / 计数（12:08）

- **主线**：R4–R8 已落/收口（R8 门 1585/最终 1589；诊断码 102）；**R9 WIP 进行中**：`crates/l-mir/src/lower.rs` + `crates/lanc/tests/replace_drop.rs` 有未提交改动（未触碰；最近无锁、无 R9 commit → 预检/门动向见下轮）。
- **dev-latest 仍中间态**（最近 `03:57:12Z`：linux 已更新；`SHA256SUMS`/win `03:50:03/00`）；release 队列积压（`0362c45` in_progress、`d8bc7e0` pending）→ 下轮核终态。
- **计数**：当前 **1589**（R8 最终）；396 `checks` +1、397 `cli` +1、398 `checks` +1、399 `cli` +1、400 `cli` +1 → **下一门预期 1594**；`cli` **52**、`checks` 374/1 ignored、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_drop` 2、`init_flow` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（400=258/280；计数 1594；本轮 400 说明）；保持 ~42 KB。
- 下一步（401）：核 **R9 收口/门**与 dev-latest/CI 终态；继续发现型修复/待修（避开 R9 WIP）；修完即删。
