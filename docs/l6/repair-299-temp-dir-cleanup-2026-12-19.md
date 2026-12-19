# 待修专项第 299 轮：临时目录泄漏修复（DAP 源码编译 / 镜像构建 / dap 测试守卫）+ 历史清理（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 299 轮 = 项目 **157/160**（续期窗口 27/30）。**用户 21:32 指示“本轮结束后先暂停”→ 本轮结束后暂停，不自动开始第 300 轮**（主线 R32 也于 21:32 暂停、R33 不自动开始）。
> 来源：298 轮收尾时发现 `%TEMP%` 累积 **5,659 个 `man-dap-*` 目录 / 6.86 GB**（已清），进一步排查发现 `lanc` 自身还有 3 类临时目录泄漏：`lanc-dap-<pid>`（207）、`lanc-<pid>`（8,267）、`lanc-boot-image-<pid>`（5,059），合计约 1.37 GB。
> 范围：`crates/lanc/src/dap.rs`（DAP 源码启动临时目录回收 + `Adapter::drop`）、`crates/lanc/tests/dap.rs`（`TempDir` 守卫 64 处 + `Dap` 已有 Drop + 新测试 1）、`crates/lanc/src/image.rs`（`TempDirGuard`）；提交 `e84e54c`（基于 R32 收口 `18a75ca`）；**`main.rs` 的 `lanc-<pid>` 泄漏本轮未改（见 §4）**。

## 1. 交付

### ① `lanc dap` 源码启动临时目录（`dap.rs`，207 个历史目录）
- 现象：`launch` 传 `.man` 源文件时，DAP 自己调 `lanc -g -o %TEMP%\lanc-dap-<pid>\<file>.exe <src>`；旧实现从不删除该目录：每次源码启动泄漏一个（207 个实测）。
- 修复：
  - `Adapter` 新增 `temp_program_dir: Option<PathBuf>`；`launch` 编译成功后记录；**`impl Drop for Adapter`**：`kill` 调试目标 → 删除该目录（**重试最多约 2s**，防 `TerminateProcess` 后 exe 仍被系统短暂占用导致一次 `remove_dir_all` 失败）；会话结束（`terminate`/`disconnect`/`exit`/异常退出）都会走 Drop。
  - `compile_source`：编译失败（或起不了 `lanc`/建目录失败）时**立即**回收临时目录；成功由 Drop 回收。
  - 模块文档头补 299 边界。
- 新端到端 `dap_launch_source_file_compiles_and_cleans_temp_dir`（`dap` 64→**65**）：
  - `launch` 直接传 `.man` 源文件 → `success=true`；断言 `%TEMP%\lanc-dap-<dap pid>` 在会话中存在；断点命中 + `evaluate x == 3`；`terminate` 后轮询目录被删除（≤3s）；
  - 再起 DAP 传**编译失败**源文件：`launch` 返回 `success=false`，临时目录**立即**回收；`drop(dap2)` 结束（不阻塞等待）。
  - 结果：`0.81s` 通过；`dap` 全量 **65 passed / 0 failed（9.43s）**。

### ② 镜像构建临时目录（`image.rs`，5,059 个历史目录）
- 现象：`--freestanding`/`--boot-image` 的 `image::build` 建 `%TEMP%\lanc-boot-image-<pid>`（kernel.ll/.o/elf/bin、loader.*），构建成功/失败都从不删除；实测 5,059 个目录。
- 修复：`TempDirGuard`（Drop 时 `remove_dir_all`）放在 `build` 的目录创建后——成功、错误 `?`、提前返回都会回收；最终产物仍写到 `-o` 指定路径（临时目录只作中间文件）。
- 验证：快照中 `--freestanding -o fs3.elf fs2.man` → exit 0；构建前后 `lanc-boot-image-*` 计数不增加（before 5065 → after 5064，并发旧目录波动；第二次 before 5028 → after 5027）；`checks` 全量 **363 passed / 0 failed / 1 ignored（159.48s）**（覆盖 QEMU/boot/`--freestanding` 测试）。

### ③ dap 测试临时目录守卫（`tests/dap.rs`，6.86 GB 泄漏根因之一）
- 现象：64 个测试各自 `let dir = %TEMP%\man-dap-<tag>-<pid>`，只在测试**成功结尾** `remove_dir_all`；panic/提前返回/运行被中断都留下目录（前一轮清理实测 5,659 个 / 6.86 GB）。
- 修复：新增 `TempDir` 守卫（`Deref<Target=Path>` + `AsRef<Path>` + `Drop` 删除），64 处声明统一改 `let dir = TempDir::new("man-dap-<tag>");`（`new` 先清旧再建）；`Dap` 已有 `Drop`（kill+wait 子进程）保留。
- 效果：失败/中断的测试运行也会在 unwind 时删目录；新测试共用该守卫。

### ④ 历史残留清理（本轮实测，仅删死 PID 且 >2 分钟目录）
- `lanc-\d+`、`lanc-boot-image-\d+`、`lanc-dap-\d+`、`man-dap-*`：**删除 13,061 个目录，释放 1,402.9 MB**（死 PID 判定；跳过 350 个 PID 仍存活目录 + 158 个近期目录）；清理前 `lanc-*` 13,581 个（`lanc-<n>` 8,267、`lanc-boot-image-<n>` 5,059、`lanc-dap-<n>` 207）。
- 298 轮已清 `man-dap-*` 5,659 个 / 6.86 GB；两轮合计清理约 **8.26 GB**。

## 2. 验证汇总

- 快照 `C:\tmp\man-origin-299` = `git archive HEAD`@`2202efa` + 本轮 3 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`：
  - 新测试 `dap_launch_source_file_compiles_and_cleans_temp_dir`：1 passed（0.81s）；
  - `dap` 全量：**65 passed / 0 failed（9.43s）**；
  - `checks` 全量：**363 passed / 0 failed / 1 ignored（159.48s）**；
  - `cargo fmt --all --check` 0；`cargo clippy -p lanc --tests -- -D warnings` 0；`image::tests` 5 passed。
  - 调试过程：新测试初版断点设在 `let x = add(...)`（x 尚未入作用域 → evaluate 未知变量）→ 改断点在 `let y = x + 3i64`；初版第二会话 `dap2.child.wait()` 未先结束会话导致测试挂起（已 kill 自己的测试进程 33676/32404）→ 改 `drop(dap2)`。
- 落盘 `e84e54c`（`crates/lanc/src/dap.rs` +75/−、`crates/lanc/tests/dap.rs`、`crates/lanc/src/image.rs` +10；+302/−212）；提交前 3 文件在 repo clean；**R32 在 `2202efa..18a75ca` 未触碰这 3 文件**（`git diff 2202efa 18a75ca -- <3 files>` 为空）；只 `git add` 自己的 3 文件；R32 的 GAP-25 WIP（`tests/conformance.rs`、`docs/l9.5/conformance-report.json`、`scripts/conformance-report.ps1`、untracked `docs/l9.5/gap-25-differential-2026-12-19.md`）未触碰。

## 3. 计数 / CI / 发布

- **R32 收口 `18a75ca`**：门 **1467 passed**（= R31 1461 + `audit_cap` 2 + audit 单测 1 + 297 `test_cmd` 1 + 298 `dap` 2）；R32 CI pending；298 `4705db6` CI success / release in_progress；297 `5d02d93` CI success、release success；R31 `3203e52` release success。
- 本轮 `e84e54c`：`dap` 64→**65**；下一门预期 **1468 passed**（1467 + 299 dap 1）；`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63（R32 后）。
- `e84e54c` CI/release 触发；待恢复后回填并核对 dev-latest 资产（A2/R32/299 各轮 release 可能覆盖，按最新 run 核对 `SHA256SUMS` 5/5、`SHA256SUMS-linux` 3/3）。

## 4. 仍未做 / 边界（诚实）

- **`main.rs` 的 `lanc-<pid>` 泄漏仍未修**：`crates/lanc/src/main.rs:1268`（本轮读时点）每次非 `--freestanding` 构建（含 `--run` 无 `-o`、以及带 `-o` 的宿主构建）都建 `%TEMP%\lanc-<pid>`（out.ll / a.out / out.o），从不清理 → 8,267 个历史目录（约 1.3 GB 的大头）。本轮因 R32 正在改 `main.rs`（WIP）未触碰；清理旧目录已做。**恢复后优先修**：在 `main.rs` 该处加 `TempDirGuard`（`--run` 场景须在运行结束/函数返回后 Drop；带 `-o` 可直接在链接后清）并加回归（`lanc -o`/`lanc --run` 后无新 `lanc-<pid>` 目录）。届时 `main.rs` 应在 clean 窗口（当前 R32 已暂停、`main.rs` 工作树 clean）。
- 残留 508 个 `lanc-*`/`man-dap-*` 目录为「PID 仍存活」或「2 分钟内新建」而被保守跳过；非本轮测试孤儿（无对应活进程时下轮可再扫）。
- `lanc-test` 的 `man-test-<pid>` 已有清理（test_runner.rs 618/724）；`lsp` 的 `man_lsp`、`cli` 的 `lanc-doctor-smoke` 未排查（非泄漏重点）。
- DAP 既有边界（多线程目标、`stepIn` 长调用期间 pause、`pending_reinsert` 竞态、CFI/内联帧、跨平台等）不变；本轮未改 DAP 调试语义（只加临时目录回收 + Drop kill）。
- 并行 dap 全量偶发失败（298 观察 1 次）本轮全量 9.43s 绿，未复现；仍留作测试稳健观察项。
- **暂停**：按用户 21:32 指示，本轮（299）结束即暂停，不自动开始 300；目标保持 active。恢复后顺序：回填 299 CI/release + dev-latest 资产 → 修 `main.rs` `lanc-<pid>` 泄漏（clean 窗口）→ 继续待修（DAP 剩余/打包验收/§18.8/文档）。
