# Linux full v1：GHA `linux-full` job（`ci.yml`）+ 测试可移植性适配 A-02/A-03/A-04/A-06（B4-R4，2026-12-22）

> 性质：**非 P0 / CI+测试可移植性轮**（用户 2026-12-22 批准：Linux 全量走 **GitHub Actions Linux full + 主线可移植性 spike**；独立评审 IR-05；verify-release `linux-test-portability-spike-2026-12-22.md` A-01..A-14；M-03/L-01/M-08）。**不改语言/编译器语义**；测试仅按平台取宿主产物名/PE 门控/OVMF 路径；**Windows 测试数不变 1749**。
> 台账：**B4** `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md` R4；起点 HEAD `a98a3839`（Lead 17:31 HANDOFF 去重；17:20 用户恢复，暂停结束）；恢复后首轮。
> **v1 观察期**：`linux-full` job 带 **`continue-on-error: true`**；首跑尚无 Linux 实跑记录；**在 Linux full 连续绿 + 跳过审计 + 日志归档 + Lead/独立评审核对前，不计入 GAP-25/L-01/1.0，不写“Linux 全量通过”**。本文件只记录首跑与适配事实。

## 1. 改动（`crates/lanc/tests/{cli,checks}.rs` 小改 + `.github/workflows/ci.yml` 新 job；无核心语义改动）

### 1.1 测试适配（A-02/A-03/A-04/A-06；Windows 行为/测试数不变）
- **A-02** `crates/lanc/tests/cli.rs`（`lanc new`+项目内 `build` 用例）：宿主产物名按平台——`let exe_name = if cfg!(windows) { "demo.exe" } else { "demo" };`；断言 `proj/target/{exe_name}` 存在与输出包含该名（旧硬编码 `demo.exe`）。Windows：同旧（`demo.exe`）。
- **A-03** `crates/lanc/tests/checks.rs`（BOM `mans.toml` 的 build 用例）：`proj.join("target").join(host_exe)`，`host_exe = if cfg!(windows) { "demo.exe" } else { "demo" }`；Windows：同旧。
- **A-04** `crates/lanc/tests/checks.rs::link_section_survives_host_pe`：加 **`#[cfg(windows)]`**（PE 语义：`link_section_pe.exe` + `llvm-readobj` 的 PE `.mydata`；Linux 宿主 ELF 由既有 `link_section_survives_freestanding_elf` 覆盖）。Windows 仍计 1 项；Linux 预期排除 1 项。
- **A-06** `crates/lanc/tests/checks.rs::tier2_uefi_boots_in_ovmf`：OVMF 固件路径按平台探测——Windows 仍 `C:\Program Files\qemu\share\edk2-x86_64-code.fd` + `edk2-i386-vars.fd`；Linux 候选 `/usr/share/OVMF/OVMF_CODE_4M.fd`+`OVMF_VARS_4M.fd`、`/usr/share/OVMF/OVMF_CODE.fd`+`OVMF_VARS.fd`、`/usr/share/edk2/x64/OVMF_CODE.4m.fd`+`OVMF_VARS.4m.fd`；`-drive if=pflash,...file={ovmf}` 改用探测到的变量；找不到 → `跳过：没有 OVMF 固件`（不假通过）。Windows：候选与旧硬编码一致。
- **未改**（按 spike 留首跑验证/已门控）：A-01（`dap.rs` 已 `#![cfg(windows)]`）、A-05（`lld-link` 缺则测试自跳过）、A-07（`-g` 宿主可复现已非 Windows 跳过）、A-08/A-10/A-11/A-12（Linux 首跑实测：ELF 可复现/`bin/lanc.exe` 执行/非 Windows 宿主 `ld.lld`/`install.sh`）、A-09（Windows 专属测试已门控）、A-13（ignored 门测试由 job 显式复跑）、A-14（preflight + skip 审计在 job 内）。

### 1.2 `.github/workflows/ci.yml` 新 job `linux-full`（`runs-on: ubuntu-latest`；`continue-on-error: true` 观察期）
1. checkout@v6.0.3 + Rust 1.100.1（固定+断言）+ **LLVM 23.1.7 Linux x64 官方 tar.xz**（与 `release.yml` 同 URL/同大小 `2014889512`；解包后 `llvm-as` 路径入 `GITHUB_PATH`，`MAN_LLVM`/`LLVM_BIN` 入 `GITHUB_ENV`；打印版本）。
2. `apt-get install -y qemu-system-x86 qemu-system-arm qemu-system-misc ovmf`（x86_64/aarch64/riscv64/riscv32 + OVMF）。
3. **Preflight（fail-fast，A-14）**：`command -v` 断言 `clang ld.lld llvm-as llvm-dwarfdump llvm-readobj llvm-readelf llvm-nm llvm-objcopy llvm-objdump qemu-system-x86_64 qemu-system-aarch64 qemu-system-riscv64 qemu-system-riscv32`；缺任一 → `::error::` 失败（不静默跳过）；`lld-link` 缺失只告警（UEFI PE-link 测试自跳过）；OVMF 缺失告警（UEFI 启动测试自跳过）；打印 clang/qemu 版本。
4. **`cargo test --workspace --no-fail-fast`** → `linux-full-test.log`；打印 tail、`FAILED|panicked at|^failures:|^error` 行、`grep -c '跳过'` 跳过计数；按退出码结束（红/绿可见）。
5. **ignored 门测试**（对齐 Windows gate 最小集）：`checks::global_address_is_valid_at_runtime -- --ignored --test-threads=1`（QEMU 串行）+ `MAN_H1_CASES=120 fuzz_h1 fuzz_h1_structural_smoke -- --ignored --test-threads=1`（串行）；汇总退出码。
6. `actions/upload-artifact@v4`（`if: always()`）：`linux-full-logs`（test log + ignored log）。
7. **不改**既有 `test` matrix（Windows oracle / Linux build-smoke / arm64 build-smoke）、`release.yml`、权限/触发/concurrency；`ci.yml` 仅在 `jobs` 下新增 `linux-full`。

## 2. 验证

### 2.1 本机（Windows；可做的）
- **定向**：`cargo test -p lanc --test cli --test checks` → **449 passed / 0 failed / 1 ignored**（cli 65 + checks 384；A-02/A-03/A-04/A-06 改动后 Windows 行为不变）。
- **全量门（Windows oracle，含 R-06 docs Step）**：**2026-12-22 17:26:11–17:41:24（≈912.6s；exit 0 / 1749 passed / 0 failed / 6 ignored / 146 行 / `QUALITY GATE PASSED` / `EVIDENCE COUNTS OK` / 门后孤儿 0）**；`docs contracts + manual examples (GL-05/07)` PASS（contract-all **fail=0 warn=2 info=5**；manual-verify 26/26；manual-tutorial-check PASS）；fmt/clippy 0、musl 过；cargo test 全过；QEMU smoke + H1 120。**Windows 测试数 1749 不变**（A-02/A-03/A-06 不改测试数；A-04 仅 Windows 计 1，Linux 排除）。
- **门期间 Lead 文档提交（诚实说明）**：开跑 HEAD `d965d547`（17:20 恢复 docs）；门中（17:26–17:41）Lead 提交 `a98a3839`（HANDOFF 去重 IR-14：472→~90 行；记录恢复/B4-R4）；`git diff d965d547..HEAD -- crates scripts Cargo.toml Cargo.lock` **为空**（本轮 `cli.rs`/`checks.rs`/`ci.yml` WIP 门中未变）→ 门所测代码/测试/脚本树 = 当前树；P-51 无需；最终 1749 = 门 1749 + 0。
- **YAML 校验**：`yaml.safe_load(ci.yml)` → `jobs=['test','linux-full']`（本机 PyYAML 解析通过）。
- **不能本机做的**：Linux 实跑（本机无 WSL/Docker/Linux VM，用户已定走 GHA）；Linux 首跑结果只能由 GitHub Actions 提供（见 §2.2）。

### 2.2 GHA 首跑（观察期；推送后回填）
- `ci` workflow 在 push 后运行：Windows `test`（oracle，含 R-06 docs step）+ `linux-full`（观察期，continue-on-error）。
- **首跑（run `51025163299`，commit `afd2f32f`，2026-12-22 17:42 推送）**：`linux-full` **失败在 Preflight（fail-fast 生效）**——check-run 注解：`preflight missing required tools: qemu-system-riscv64 qemu-system-riscv32`；此前步骤全过（checkout / Rust 1.100.1 / **LLVM 23.1.7 下载+解包+版本** / apt qemu-system-x86+arm+misc+ovmf）；`cargo test`/ignored/上传均 skipped（未跑测试）。**根因**：新版 Ubuntu/QEMU 把 RISC-V 系统模拟器从 `qemu-system-misc` 拆到独立包 `qemu-system-riscv`。**修复**：`ci.yml` apt 步骤在缺 `qemu-system-riscv64/32` 时追加 `apt-get install -y qemu-system-riscv || true`（旧发行版无此包名忽略；可用性仍由 preflight fail-fast 判定）+ 打印 `/usr/bin/qemu-system-*`；已推送触发下一 run。**首跑未进入测试阶段；windows/ubuntu/arm matrix 首跑均绿（除 linux-full 观察期）**。
- **第二跑（run `51027014642`，commit `d78d3c94`）**：**Preflight 通过**（LLVM 23.1.7 / QEMU x86+arm+riscv（`qemu-system-riscv` 修复生效）/ OVMF / 13 工具齐）；**`cargo test --workspace` 失败（exit 101，job 09:52:38–09:59:36 UTC ≈7min）**；ignored/QEMU/H1 步骤 skipped（前置失败）；`linux-full-logs` artifact 已上传（27,028 B）。**失败细节不可匿名读取**：job logs API 403、artifact 下载 401（需 GH token）；check-run 注解只有 `Process completed with exit code 101`。
- **第三跑（run `51030744259`，HEAD `23a6f005`，含 `efe1b0f0` 失败注解）**：Preflight 通过；**`cargo test --workspace` 仍 exit 101**（job 10:11:27–10:18:09 UTC ≈6.7min）；注解仍只有 exit 101（`::error::` 失败行 grep 无命中 → 失败形态不是常见 `error[..]/FAILED/panicked` 行，或输出形态与预期不同；**原因待下一跑 TAIL 注解确认**）。
- **诊断改进（`ci.yml`，本轮末提交）**：失败时除 `error/FAILED/-->` 行外**固定把日志最后 15 行发成 `::error::TAIL:` 注解**（每行 ≤260 字符）→ 下一跑可直接从 check-run 注解看到结尾（区分编译/链接/OOM/被杀/测试挂/构建脚本失败）；完整日志仍在 artifact。
- **第四跑（run `51033858287`，head `6aa0b1c`，已含 `027fb10f` 的 TAIL 注解改动）**：Preflight 通过；**`cargo test --workspace` 仍 exit 101**；check-run 注解仍只有 2 条（Node 弃用 warning + `Process completed with exit code 101`）——**`::error::TAIL:` 未出现在注解里**；`cargo test` 步骤内 `exit $code` 确被执行（101），说明尾注解代码已执行但未被 runner 收录（或注解数量/管道输出被抑制；机制待查）。**日志/artifact 仍需 GH token（403/401）**。
- **下一步（恢复后）**：① **用户重启启用 Hyper-V/WSL 后，优先在本地 WSL/Linux VM 跑 `cargo test --workspace`（或只跑失败 crate/测试）取完整日志**——比盲推 CI 快且可读；或 ② 改 CI 诊断：把 tail 写进 `$GITHUB_STEP_SUMMARY` / 不重定向直接输出（job 日志仍需 token）、或拆分 `cargo test -p ...` 逐步定位（先 `--no-run` 编译、再分 crate 测试）；看新 run 的 `TAIL` 注解定位首因 → 修复（若为 Linux 专属编译/cfg 问题改测试；若为 QEMU TCG/工具差异按 spike §4；若为 A-08/A-10/A-11 按实测分支）→ 重复至 `linux-full` job conclusion=success 且 `跳过` 仅 expected → 再移除 `continue-on-error` 并计 L-01/M-03。**当前未绿：不计 GAP-25/L-01/1.0、不写 Linux 全量通过**；**2026-12-22 18:17 用户暂停（重启前）→ 本轮收口后停、不自动开新轮，恢复后继续**。

- **判读规则（先定，避免“绿掩盖失败”）**：观察期 workflow 绿色 ≠ Linux full 通过；必须看 `linux-full` job 自身 conclusion=`success` + 无 `FAILED`/`panicked` + `跳过` 仅 expected（DAP 107 cfg 排除、`-g` 1、A-04 PE 1、缺 OVMF/lld-link 时 UEFI）→ 才可进入“连续绿”观察；随后移除 `continue-on-error` 并回填 L-01/M-03。

## 3. 边界与后续（如实）
- **未做/未验证**：Linux 实跑、Linux 专属修复（A-05/A-08/A-10/A-11/A-12）、Linux ELF `-g` 可复现（Phase 2）、Linux `fmt`/`clippy` 对齐、conformance/H2/H3 在 Linux（nightly/发布前）、`linux-verify-preflight.sh`/`linux-verify-skip-audit.sh`（verify-release 的 WIP 脚本；本轮未采用——本 job 用内联 preflight/skip 计数；其入库后可收敛）、`ci-linux-full-job-draft`（verify 草案独立 workflow 方案；本轮并入 `ci.yml` 方案 B）。
- **不计入**：GAP-25/L-01/1.0/GL-11d 关闭；真机/clean VM/Fedora/离线/arm64 仍 `ENV_BLOCKED`；DAP Linux 后端不在 v1（107 tests cfg 排除，属独立项目）。
- **风险**：Linux 首跑可能编译失败（cfg/未用符号）、QEMU TCG 时序、LLVM 工具名差异（lld-link/OVMF 路径）、`bin/lanc.exe` 执行、宿主 `ld.lld` 链接等（spike §4）；观察期不阻塞 Windows oracle；按首跑日志逐项修（R5+）。
- **未改**：`crates/` 语义/诊断码（102）/测试数（1749 Windows）；并行 AI/修复 AI WIP；Lead 文档（HANDOFF 已由 Lead 去重；主线只更新当前内容，不追加副本）。

## 4. 落点/经验
- 测试跨平台：宿主产物名用 `if cfg!(windows) { "x.exe" } else { "x" }`；**PE 专属断言** `#[cfg(windows)]`；固件/工具路径做平台候选探测且找不到→显式跳过（不假通过）；不做未跑先改的“猜适配”（A-08/A-10/A-11 留 Linux 首跑）。
- GHA 新 job：先 **观察期 continue-on-error** + preflight fail-fast + skip 计数 + 日志 artifact；明确“workflow 绿 ≠ 该 job 绿 ≠ GAP-25 关闭”；待连续绿再转 blocking。
- 复用 `release.yml` 的 LLVM 23.1.7 Linux 安装（同 URL/大小/工具断言），避免版差；QEMU/OVMF 用 apt。
- 门中 Lead 提交 docs：核对 `git diff <gate-start>..HEAD -- crates scripts Cargo.*` 为空并记录；不重做已绿门。
- 恢复（17:20）/暂停规则：HANDOFF 去重后只改当前内容，不追加旧副本（IR-14）。

## 2.3 Linux full 首跑迭代（B4-R5 → B4-R6，2026-12-22 晚；观察期未退出）

> 触发：R4 落地后 GHA `linux-full` 连续失败（exit 101），但 logs API 403 / artifact 401 不可匿名读、TAIL 注解又没出现。R6 定位并修复「注解不生效」根因 + 3 个 Linux 专属测试失败。

| # | run | head | Preflight | `--no-run` | `cargo test` | 要点 |
|---|---|---|---|---|---|---|
| 1 | 51025163299 | `afd2f32f` | **FAIL** | — | skipped | 缺 `qemu-system-riscv64/32`（新版 Ubuntu/QEMU 拆包）→ apt 追加 `qemu-system-riscv` |
| 2 | 51027014642 | `d78d3c94` | PASS | — | exit 101 | 进测试；logs 不可读、注解仅 exit 101 |
| 3 | 51030744259 | `23a6f005` | PASS | — | exit 101 | 同上（含 `efe1b0f0` 注解改动仍无 TAIL） |
| 4 | 51033858287 | `6aa0b1c` | PASS | — | exit 101 | 同上（`027fb10f` TAIL 改动仍无 TAIL） |
| 5 | 51041842451 | `35110f54` | PASS | **PASS** | exit 101 | **注解生效**（`set +e` 修复）：`find_tool_tests` 2 项硬编码 `C:\`；失败二进制 `manc/audit`、`lanc/const_eval_float_cast`、`lanc/checks` |
| 6 | 51047261782 | `8a7c77e5` | PASS | PASS | exit 101 | 余 3 项：`manc/audit.rs::unwritable_output_path_fails_cleanly`（`Z:\` 路径在 Linux 可写）、`lanc/checks.rs::target_add_list_remove_roundtrip`（删 Windows host triple）、`lanc/const_eval_float_cast.rs::float_const_ops_match_runtime`（`--run` 宿主链接 `clang 失败`：`frem`→`fmod` 无 `-lm`） |
| 7 | `51049235501` | `a7ae78bf` | PASS | PASS | **PASS** | **首次全绿**：cargo test 全过 + ignored QEMU 串行/H1 120 过 + artifact；`ci` run 全绿（windows/ubuntu/arm/linux-full）；`release` run `51049235290` success |

### 根因与修复（R6）
1. **注解一直不生效的根因**：GitHub `shell: bash` 默认 `bash --noprofile --norc -eo pipefail`，脚本里 `set -uo pipefail` 没关 `-e` → `cargo test` 一失败立刻退出，后面的 tail/`::error::` 注解/ignored 聚合从未执行（所以 2/3/4 跑永远只有 `Process completed with exit code 101`）。修复：`cargo test` 步与 ignored 步显式 `set +e`，失败后汇总再 `exit $code`（`35110f54`）。另拆 `cargo test --workspace --no-run` 编译检查步，把编译/链接失败与运行期失败分开。
2. **`find_tool_tests` 2 项**（`crates/lanc/src/main.rs`）：测试硬编码 `C:\llvm-private` / `C:\man-home` / `C:\pkg\bin` / `C:\man\bin`；Unix 上 `"C:\pkg\bin".parent()` 为空 → 与期望不符。修：改用平台无关相对根（`llvm-private`、`man-home`、`pkg.join("bin")`、`man.join("bin")`）验证同一顺序/布局（`8a7c77e5`）。
3. **`manc/tests/audit.rs::unwritable_output_path_fails_cleanly`**：硬编码 `Z:\no-such-drive\out.exe`（Windows 不存在盘符）；Linux 上只是当前目录下一个合法可写文件名 → manc 成功 exit 0。修：按平台取必然写不进去的路径（Unix `/no-such-drive-manc/out`，父目录不存在）（`a7ae78bf`）。
4. **`lanc/tests/checks.rs::target_add_list_remove_roundtrip`**：删 `x86_64-pc-windows-msvc` 期望「host 不能删」；Linux host 是 `x86_64-unknown-linux-gnu` → 报「没装过」而非 host。修：host triple 按平台取（`a7ae78bf`）。
5. **`lanc/tests/const_eval_float_cast.rs::float_const_ops_match_runtime`**：`--run` 宿主 ELF 链接失败（`clang 失败`）——FLOAT_SRC 运行期 `f64 %` 的 LLVM `frem` 在 x86 降级为 libm `fmod`；**clang 默认不链 libm**（Windows msvcrt 自带 fmod 故未暴露；CAST_SRC 无 `frem` 故通过）。修：`crates/lanc/src/main.rs` 宿主链接 `if !cfg!(windows) { cmd.arg("-lm"); }`（`a7ae78bf`；Windows 行为不变；freestanding 路径不动；登记为 Linux 宿主链接 A-11 实测补漏）。
- 附带：CI `FAILNAMES`/计数 grep 改 `^test .* \.\.\. FAILED`（旧 `^test .* FAILED` 把 `test result: FAILED.` 也算进去 → 6 vs 3）。

### 验证
- 本机 Windows（行为保持）：`cargo test -p lanc --bin lanc find_tool_tests` → 5 passed；`cargo test -p manc --test audit unwritable_output_path_fails_cleanly` → 1 passed；`cargo test -p lanc --test checks target_add_list_remove_roundtrip` → 1 passed；`cargo test -p lanc --test const_eval_float_cast` → 3 passed；`cargo fmt` 干净；YAML OK；Window 测试数 1749 不变。
- **Linux 第 7 跑（`51049235501`，head `a7ae78bf`，2026-12-22 19:45:50 UTC 触发）**：**全绿**——Preflight PASS → `--no-run` PASS → `cargo test --workspace --no-fail-fast` **PASS** → Ignored gate tests（QEMU 全局地址串行 + H1 120 串行）**PASS** → Skip/count audit/Upload 完成；`ci` run **completed/success**（windows-latest / ubuntu-latest / ubuntu-24.04-arm / linux-full 四 job 全绿）；`release` run `51049235290` success。**这是 Linux 全量首绿**。另：`ci` run `51050338478`（head `56cf527a`，Lead docs-only）与本次审计步加入后的 run 作为「连续绿」观察（第 8+ 跑）。
- **观察期退出条件（R7 起）**：① 再获 1 次 `linux-full` 绿（连续 ≥2 绿）；② `Skip/count audit` 注解核对——passed/failed/ignored 行数、`跳过` 仅 expected（预期：`host_debug_executable_build_is_reproducible` 非 Windows 跳过 1；`tier2_uefi_pe_link`/`tier2_uefi_boots_in_ovmf` 若工具/OVMF 命中应实跑；DAP 107 为 `#![cfg(windows)]` 排除非跳过；A-04 PE 1 项 Windows-only 排除）；③ 日志/artifact 归档；④ Lead/独立评审核对。满足后**移除 `continue-on-error`** 并计 L-01/M-03/IR-05（GAP-25 的 Linux 宿主全量项；GAP-25 其他项不因此关闭）。
- **R6 本机全量门（Windows oracle，同 `a7ae78bf`）**：`19:46:42–20:02:17`（**935s**；exit 0 / **1749 passed / 0 failed / 6 ignored / 146 行**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=1 info=5、manual-verify 26/26、manual-tutorial PASS；QEMU smoke + H1 120；门后孤儿 0）；门期间 Lead `56cf527a`（docs）仅 docs、`crates`/`scripts`/`Cargo.*` 零改动。
- **仍未关闭/待办**：Linux ELF `-g` 可复现（Phase 2）、Linux fmt/clippy 对齐、Linux H2/H3（nightly/发布前）、真机/clean VM/Fedora/离线/arm64（ENV_BLOCKED/VM 部分证据）、DAP Linux 后端（非 v1）；GAP-25 其余项（parse/verify1/moves、night soak、multi-machine、entry_alloca 等）不因本绿关闭。
- **仍未绿/未关闭**：不计 GAP-25/L-01/1.0；不写“Linux 全量通过”；忽略测试（QEMU 全局地址 + H1 120）尚未在 Linux 完整跑到（需第 7 跑测试全过才执行）；Linux ELF `-g` 可复现（Phase 2）、Linux fmt/clippy、Linux conformance/H2/H3 仍待。

## 2.4 观察期退出（B4-R7，2026-12-22 晚）：连续 2 绿 + skip 审计 → `linux-full` 转 blocking

| # | run | head | 结果 | 审计（`Skip/count audit` notice） |
|---|---|---|---|---|
| 7 | 51049235501 | `a7ae78bf` | **全绿**（compile check + cargo test + ignored + upload；ci 四 job + release success） | 尚未加 audit 步 |
| 8 | 51052629058 | `f32dc2ca` | **全绿**（四 job 全 success；audit 步 success） | **`passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0`** |
| 9 | `51055034344` | `404c0fe9` | **blocking 首跑全绿**（`linux-full (ubuntu; full workspace v1)`，无 continue-on-error；audit 步 success） | `passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0`（一致） |

- **连续 2 绿**：run `51049235501` + run `51052629058`；`ci` 四 job（windows / ubuntu / ubuntu-24.04-arm / linux-full）均 success；`release` 亦 success。
- **skip 审计结论（expected）**：`skip_lines=0`（无任何「跳过：…」——preflight 保证工具齐，OVMF/`lld-link` 命中，UEFI/工具类测试实跑）；`failed=0` / `failed_lines=0`；`ignored=6` 与 Windows 相同（`global_address_is_valid_at_runtime` QEMU + `fuzz_h1` 2 + `fuzz_h2` 2 + `stress_h3` 1；其中 QEMU 与 H1 120 由 ignored 步显式复跑并 success）。
- **覆盖差额核对**：Windows `1749 passed + 6 ignored = 1755`（146 行）vs Linux `1636 + 6 = 1642`（144 行）= **少 113**：DAP 107（`tests/dap.rs` `#![cfg(windows)]`）+ 6 项 Windows 条件测试（`checks.rs` 4：`link_section_survives_host_pe`、`doctor_d16_accepts_backslash_manifest_paths`、`doctor_d16_accepts_case_variant_manifest_paths`、`dap_shows_scalar_locals_and_params_at_breakpoint`（cfg windows 块）+ 2 项平台条件）；test-result 行 146→144（少 2 个测试二进制）。**无异常覆盖差额**。
- **R7 动作**：`ci.yml` 移除 `continue-on-error: true`；job 更名 `linux-full (ubuntu; full workspace v1)`；**转 blocking**（失败即 CI 红）；注释记录 2 绿 + 审计 + 历史。**blocking 首跑验证（第 3 绿）**：run `51055034344`（head `404c0fe9`）`linux-full (ubuntu; full workspace v1)` **completed/success**（全步 success；审计 notice 同：passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0）；即 **连续 3 绿、blocking 下绿**。
- **计入口径（R7）**：Linux 宿主原生全量构建/测试（GAP-25 子项 / L-01 / M-03 / IR-05 的主线证据）= **连续 2 绿 + skip 审计通过 + 转 blocking**；**不**关闭 GAP-25 整体（parse/verify1/moves、night soak、multi-machine、entry_alloca 等仍开放）；**不**写“1.0/Linux 全量通过”；IR-05 → 主线 RESOLVED，待 Lead/独立评审核对；Linux ELF `-g` 可复现（Phase 2）、fmt/clippy、H2/H3、真机/clean VM/Fedora/离线/arm64 仍待。
