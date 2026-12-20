# 待修专项第 425 轮：跨命令统一清扫 `%TEMP%` 残留（`checks` 382→383）（2026-12-20）

> 修复 AI 新窗口（423–462）第 3 轮；项目 **283/320**；goal 轮次头 3/40。
> 来源：待修 §3.2「临时目录卫生」开放子项「长期不再跑对应命令的残留仍可能留（下次同类启动才清）」。
> 范围：`crates/lanc/src/main.rs`（+79）、`crates/lanc/tests/checks.rs`（+73，新端到端）、`crates/lanc/tests/cli.rs`（403 测试更新到新语义 +19/−3）；提交 `ba8068c`（基于 `4b521cc`，R11 WIP 未触碰）。

## 1. 旧行为（真缺口）

各命令只清**自己**的模式：`lanc lsp` 清 `man_lsp-<pid>`（311）、`lanc dap` 清 `lanc-dap-<pid>`/`man-dap-*-<pid>`（403）、`lanc doctor` 清 `lanc-doctor-smoke-<pid>`（403）、编译清 `lanc-<pid>` >15min（406）、`lanc test` 清 `man-test-<pid>`（406）、boot-image 清 `lanc-boot-image-<pid>`（406）。
→ 某个命令**很久不再运行**时，它当年崩溃/强杀留下的目录会一直留着（例如只跑 `lanc build` 的用户永远不会触发 `man_lsp-*`/`man-test-*`/`lanc-dap-*` 的清扫）。旧实测：跑 `lanc --check` 后，死 PID 的 `man_lsp-4294967000` 等全部仍在（2.44s，FAILED）。

## 2. 修（`main.rs`：统一清扫，任一真实子命令启动即触发）

- 新增 `sweep_stale_temp_dirs(my_pid)`（`main.rs`，紧邻既有 `sweep_stale_lanc_dirs`），并在 `run_main` 里 `--version` 之后、全部真实子命令分派之前调用（`lsp`/`dap`/`test`/`doctor`/`build`/`run`/`fmt`/`pkg`/… 都覆盖；`--help`/`help`/`--version` 不触发清扫）；
- 覆盖模式（只删**已死 PID**，跳过 `my_pid` 与活 PID；`man-dap-<tag>-<pid>` 取末段 pid）：
  - 目录：`lanc-<pid>`（**另要求目录内最新文件 >15min**，15 分钟保护保留）、`lanc-dap-<pid>`、`man-dap-<pid>`/`man-dap-<tag>-<pid>`、`man_lsp-<pid>`、`man-test-<pid>`、`lanc-boot-image-<pid>`、`lanc-doctor-smoke-<pid>`；
  - 文件：`lanc-dap-<pid>.{stdout,stderr}.log`（423 输出捕获日志）；
  - 前缀顺序：`lanc-dap-*`/`lanc-boot-image-*`/`lanc-doctor-smoke-*` 先于泛化 `lanc-`（否则 `lanc-dap-...` 会被 `lanc-` 前缀吃掉、pid 解析失败漏掉）；
  - 无关目录/文件不碰（`other-<dead>` 等）。
- 各命令原有同类清扫保留（幂等；在本命令路径上可能更早执行）；`--version`/`--help` 不扫描（无副作用）。
- 说明：`lanc-<pid>` 的 15 分钟保护用于「父 lanc 已退出但子编译进程仍在用父目录」的窗口；其余模式（dap/lsp/test/boot-image/doctor/man-dap）死 PID 即删（与各命令原语义一致；`keepDebuggee` 占用中的 exe 目录 remove 失败会自然保留）。

## 3. 新端到端（`checks` 382→**383**）：`cross_command_sweep_clears_stale_temp_dirs_of_all_patterns`

- 造死 PID（`4294967000`）的 `man_lsp-*`、`lanc-boot-image-*`、`man-test-*`、`lanc-doctor-smoke-*`、`lanc-dap-*`、`man-dap-x-*` 目录 + `lanc-dap-*.stdout.log`/`.stderr.log`；另造**新鲜** `lanc-<dead>` 与**活 PID** `man_lsp-<test-pid>`；
- 跑一次 `lanc --check <temp .man>`（一个「只做编译、不跑 dap/lsp/test/doctor」的命令）→ 死 PID 六目录 + 两日志**全被清**；新鲜 `lanc-<dead>`、活 `man_lsp-<live>` 保留；结束清理自建目录。
- 旧代码：`man_lsp-4294967000` 仍在 → FAILED（2.44s）；新代码 PASS（3.08s）。

## 4. 既有测试更新（403：`lanc_dap_and_doctor_sweep_dead_temp_dirs`）

新语义下 doctor 也会清死 PID 的 `lanc-dap-*`/`man-dap-*`（不再「doctor 不动 dap 目录」）：① doctor 段断言改为「死 dap/man-dap 也被清；活 PID/无关目录不动」；② dap 段先重建死 dap/man-dap 目录，再验证 dap 自身清扫 + 活目录保留。更新后 `cli` 61/61 全过（14.74s）。

## 5. 验证（快照 `C:\tmp\man-origin-425` = `4b521cc` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`man_lsp-4294967000` 仍在（2.44s）→ 新 PASS（3.08s）。
- 全量 `checks` **382→383（383 passed / 1 ignored，169.11s）**；`cli` 61/61（14.74s）；`bin` 64/64；fmt/clippy 0；`musl` 跨目标 check 0；清自建临时目录。
- 落盘 `ba8068c`（`main.rs` +79、`tests/checks.rs` +73、`tests/cli.rs` +19/−3；仅 own 3 文件；base=`4b521cc`）。

## 6. 待修清单同步

§3.2「临时目录卫生」：删已修子项「长期不再跑对应命令的残留仍可能留（下次同类启动才清）」；标题注明 425 跨命令统一清扫；仍开放：非 Windows/Linux 平台 `pid_alive` 保守不删、`--emit-asm` 无 `-o` 产物 >15min 可能被清（既有语义）。

## 7. 主线 / 发布 / 计数（14:18）

- **主线**：**R10 已落+收口**（门 1615/最终 1618；P-67；BI 32；诊断码 102）；**R11 WIP 进行中**（`conformance.rs`/`fuzz_h2.rs`/`scripts/conformance-report.ps1`/`fuzz-long.ps1`/`conformance-report.json`/新 `gap-25-qemu-five-levels-random-seeds-2026-12-20.md`/`mainline-40-rounds`/`KNOWN_PITFALLS`/21 等；**未触碰**；无锁）。
- **发布**：`f89e8a9`（423 测试清理）**success**（06:18:15）→ **dev-latest 一致于 `f89e8a9`**（`06:18:09Z`：SHA256SUMS 06:18:09、win 06:18:06、linux 06:13:34）；`604a97b`（424）in_progress（06:18:21 起）；`ba8068c`（425）queued（06:18:26 起）→ 下轮核。
- **计数**：当前 **1618**（R10 收口口径）；423 +2、424 +1、425 +1 → **下一门预期 1622**；`checks` **383（1 ignored；384 总）**、`dap` **106**、`cli` 61、`bin` 64、`test_cmd` 26、`l-frontend` 67、`replace_swap` 2、`partial_init` 2、`field_moves` 3、`const_static_repair` 5、`init_flow` 2、`replace_drop` 2、`lsp` 8、`fmt` 7；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：425=283/320；保持 ~40 KB。
