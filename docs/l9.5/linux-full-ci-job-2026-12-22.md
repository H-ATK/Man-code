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
