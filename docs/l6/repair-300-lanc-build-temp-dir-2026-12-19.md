# 待修专项第 300 轮：`lanc` 构建临时目录 `%TEMP%\lanc-<pid>` 回收（`main.rs`）+ 历史清理（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19“继续。每轮结束后自动下一轮。直接开40轮”→ 项目额度 **160→200**，本轮 = 第 300 轮，窗口 40 轮：300–339）。
> 轮次：第 300 轮 = 项目 **158/200**（窗口 1/40）。**用户 21:32 曾要求暂停、299 后已暂停；恢复后按“直接开40轮”继续。**
> 来源：待修「临时目录卫生」剩余项（299 已修 `lanc-dap-<pid>`/`lanc-boot-image-<pid>`/`man-dap-*`；剩 `main.rs:1268` 的 `lanc-<pid>`，旧行为累积 8,267 个 / 约 1.3 GB）。
> 范围：`crates/lanc/src/main.rs`（`TempDirGuard` + 使用点）、`crates/lanc/tests/cli.rs`（+4 回归）、本证据、待修清单；提交 `a39c73c`（基于 `01c7182`；R32 GAP-25 WIP 未触碰）。

## 1. 修复

**根因**：`run_main` 在非 `--emit-ir/--emit-mir/--check/--boot-image` 路径建 `%TEMP%\lanc-<pid>`（`out.ll`；宿主编译时 `a.out`；freestanding 时 `out.o`/`link.ld`；`--emit-asm` 时 `<exe>.s`），之后无论 `-o` 构建、`--run`、`--emit-asm` 还是错误返回都从不删除 → 每次调用泄漏一个目录（旧实测 8,267 个）。`checks.rs` 大量 `lanc --run` / `lanc -o` 测试是主要来源。

**修复（`main.rs`）**：
- 新增模块级 `TempDirGuard { dir, remove }`（`Drop` 时 `remove` 则 `remove_dir_all`）；
- 在 `dir` 创建后立即挂上：`remove = output.is_some() || run`。于是：
  - `-o <path>` 编译（含 `--emit-asm -o`、`--freestanding --kernel-only -o`）：函数返回（成功/错误/提前 `return`）时回收临时目录，产物在用户路径不受影响；
  - `--run`（无论有无 `-o`）：运行结束（退出码已转发）后函数返回时回收；无 `-o` 时默认 `a.out` 在临时目录内，运行结束后才删；
  - **无 `-o` 且不 `--run`**：默认产物本来就在该目录（`a.out` / `--emit-asm` 的 `a.out.s`），`remove=false` 保留旧行为（边界，不删）。
- 注释说明；不改其它逻辑/退出码/产物路径。

**回归（`crates/lanc/tests/cli.rs`，`cli` 11→15）**：`run_lanc_capture_pid`（`spawn` 取 child pid → `wait_with_output`）核对 `%TEMP%\lanc-<pid>`：
1. `output_flag_cleans_temp_build_dir`：`-o out.exe` → 成功、产物存在、临时目录不存在；
2. `run_flag_cleans_temp_build_dir`：`--run src` → 退出码 7 转发、临时目录不存在；
3. `emit_asm_with_output_cleans_temp_build_dir`：`--emit-asm -o x.s` → 成功、汇编存在、临时目录不存在；
4. `no_output_no_run_keeps_default_artifact_in_temp`：`lanc src`（无 `-o`/`--run`）→ 退出 0、`%TEMP%\lanc-<pid>\a.out` 存在（旧行为保留），测试自己清理该目录。

## 2. 验证

- 快照 `C:\tmp\man-origin-300` = `git archive HEAD`@`01c7182` + `main.rs` + `cli.rs`；`CARGO_TARGET_DIR=C:\tmp\target-283`：
  - `cargo test -p lanc --test cli` → **15 passed / 0 failed（0.94s）**；
  - `cargo test -p lanc --test checks` → **363 passed / 0 failed / 1 ignored（159.70s）**（覆盖 `--run`、`--emit-asm`、`--freestanding`、QEMU/boot 等；`main.rs` 回收不影响产物/退出码/无 `-o` 语义）；
  - `cargo fmt --all --check` 0；`cargo clippy -p lanc --tests -- -D warnings` 0（修了测试里 `let mut child` 的 `unused_mut`）。
- 落盘 `a39c73c`（`crates/lanc/src/main.rs` +22、`crates/lanc/tests/cli.rs` +109）；提交前两文件在 repo clean；`01c7182..HEAD` 无 R32 提交（base = HEAD = `01c7182`）；只 `git add` 自己的 2 文件；R32 的 GAP-25 WIP（`tests/conformance.rs`、`docs/l9.5/conformance-report.json`、`scripts/conformance-report.ps1`、`docs/l9.5/mainline-40-rounds-2026-12-19.md` 等）未触碰。
- 历史清理（本轮）：按「死 PID 且 >2 分钟」再删 `lanc-\d+`/`lanc-boot-image-\d+`/`lanc-dap-\d+`/`man-dap-*` **515 个目录 / 58.4 MB**（跳过 349 活 PID + 472 近期目录）。21:40–21:44 曾出现大量新 `lanc-<pid>`（主线测试用旧二进制跑；我的修复未落盘时产生），修复落盘后新运行不再泄漏；残留 824 个为活 PID/近期，待后续死 PID 再扫。

## 3. 计数 / CI / 发布（诚实）

- **计数**：R32 门 1467（= 1461 + `audit_cap` 2 + audit 单测 1 + 297 `test_cmd` 1 + 298 `dap` 2）；299 +1（`dap` 65）；本轮 `cli` 11→**15**（+4）→ 下一门预期 **1472 passed**（1467 + 299 dap 1 + 300 cli 4；`test_cmd` 22、`checks` 363/1 ignored、`dap` 65、`enum_drop` 2、bin 63、audit_cap 2）。
- **CI/发布**：298 `4705db6` CI/release success；`e84e54c`（299）CI 进行中、release `50494504352` **cancelled**（被后续发布/队列取代；`e84e54c` 已在 R32/后续构建中）；`01c7182` CI 进行中；R32 `fb3ca46` CI success、release `50493980819` **in progress**（dev-latest 21:47 处于「linux 资产/`SHA256SUMS-linux` 已更新、windows/`SHA256SUMS` 待更新」的**发布中间态**：`SHA256SUMS` 13:40:27 与 deb/rpm 新摘要不一致属预期；`SHA256SUMS-linux` 13:47:11 与最新 linux 资产一致）；`18a75ca` CI success；`a39c73c`（300）CI `50495200227` 进行中 / release `50495200181` pending。
- 恢复后核对：等 R32/a39c73c release 完成，再按最终 dev-latest 逐行核对 `SHA256SUMS` 5/5、`SHA256SUMS-linux` 3/3（不把中间态当故障）。

## 4. 边界 / 仍未做

- 无 `-o` 且不 `--run`（含 `--emit-asm` 无 `-o`）：默认产物在 `%TEMP%\lanc-<pid>`，按旧行为**保留**（`remove=false`）；这是刻意边界（不删用户唯一产物），非常规用法。
- `--emit-asm` 无 `-o` 打印的临时路径仍指向保留目录（旧行为）；如后续要改成默认落当前目录需单独设计（不改本轮）。
- `man_lsp` 的 `%TEMP%\man_lsp`、`lanc-doctor-smoke` 未排查（非泄漏重点）；残留 824 个 dir 为活 PID/近期，待再扫。
- R32 的 GAP-25 WIP（`conformance.rs`/报告/脚本）未提交，未触碰；`main.rs` 已重新 clean 并被本轮提交（若 R32 后续改 `main.rs` 需基于 `a39c73c`）。
- 其它 DAP/`lanc test`/§18.8/打包文档边界不变。
