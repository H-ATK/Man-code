# Linux full 第4跑（run 51033858287）事实与诊断建议（2026-12-22；task-14 P5；**不写通过**）

> 角色：并行 AI-2 `verify-release`（task-14）。**本机无 gh/token**：无法读取 GitHub Actions job 日志/artifact（`linux-full-logs` 需鉴权）；以下事实来自仓库记录（`docs/l9.5/linux-full-ci-job-2026-12-22.md`、`docs/l9.5/mainline-40-rounds-2026-12-22-b4.md`、`git log`）与只读检查；**未声称验证过日志**。
> 关联：`parallel-verify-requests-p5-2026-12-22.md`、`verify-vm-whpx-probe-2026-12-22.md`（WHPX/TCG 探针）、`scripts/linux-verify-skip-audit.sh`（待日志）、`ci-linux-full-job-draft-2026-12-22.yml`（原草案）。

## 1. 事实（来自主线回填；未独立核验日志）

| 跑 | run id | commit/head | Preflight | `cargo test --workspace --no-fail-fast` | 备注 |
|---|---|---|---|---|---|
| 1 | `51025163299` | `afd2f32f` | **失败**：缺 `qemu-system-riscv64/32` | 未进测试 | `d78d3c94` apt 追加 `qemu-system-riscv` |
| 2 | `51027014642` | `d78d3c94` | 通过（13 工具 + LLVM 23.1.7 + QEMU + OVMF） | **exit 101**（≈7min） | 失败行 `::error::` grep 无命中；job 日志需鉴权 |
| 3 | `51030744259` | `23a6f005`（含 `efe1b0f0` 注解） | 通过 | **exit 101**（≈6.7min） | 注解仍只有 exit 101 |
| 4 | `51033858287` | `6aa0b1c`（含 `027fb10f` TAIL 注解） | **通过** | **exit 101** | check-run 注解仍仅 2 条：Node 弃用 warning + `Process completed with exit code 101`；**TAIL 注解未出现** |

- 观察期：`continue-on-error: true`；`cargo test` 失败不阻塞 Windows oracle/其他 job；`linux-full` job 自身失败；**未绿、不计 GAP-25/L-01/1.0**。
- 可能原因（**未定位，仅假设，勿当结论**）：① 测试失败（Linux 专属断言/时序/QEMU TCG/工具差异/`bin/lanc.exe` 等）→ cargo 正常以 exit 101 结束；② 编译失败/链接/OOM/被杀 → 通常 exit 101 且日志含 error；③ `--no-fail-fast` + 某些测试 panic/超时。**TAIL 注解未出现在 check-run** 说明注解链路可能未生效（例如 job 因 `continue-on-error` 被判定、步骤输出未发注解、或注解被 check-run 截断/丢失）；不能据此推断"没有失败行"。
- 无 `gh`/token：artifact `linux-full-logs`（含 `linux-full-test.log`）与 job 日志本机不可读；`linux-full-ci-job` 记录与主线台账是当前唯一事实来源。

## 2. 诊断建议（交主线/Lead；本线不替主线修核心/不改 CI）

按优先级（任选/并行；均为**只读/诊断**，不是通过）：
1. **本地可读日志（推荐；需用户批准镜像或 WSL 就绪）**：
   - **WSL**：当前 `wsl --version` 报未安装、发行版未装（更新进程进行中，用户定继续/取消/换 MSI）；装好后按 Lead 窗口在 Ubuntu 跑 `cargo test --workspace --no-fail-fast`（或先 `--no-run` + 分 crate/单测），完整日志落盘；**不抢门/不跑全量门**（`cargo test --workspace` = 测试集；如 Lead 要求不跑全量门，先跑 `cargo test --workspace --no-run` 再按失败 crate 单跑）。
   - **本地 QEMU glibc VM**：WHPX 已实测可用（`verify-vm-whpx-probe`）；需用户/Lead 批准下载 Debian/Ubuntu cloud image（~0.3–0.7GB，未下载）→ QEMU WHPX + `-nic none` 或用户态网络；clone 仓库/挂共享或打包源码进去；跑 `cargo test --workspace --no-fail-fast`（需 rust/LLVM/QEMU；可只跑失败 crate）→ 完整日志。
   - 注意：Alpine live 为 musl，**不能**作为 glibc full/`cargo test` 的替代（Alpine 里没有 rust/clang；见探针）。
2. **CI 诊断改进（主线/Lead；本线不改 CI）**：
   - 失败时把**关键失败块**写进 `$GITHUB_STEP_SUMMARY`（可匿名/无需 token 在 run 页面看？仍需访问 run 页面；本机无 token 仍读不到，但主线程/Lead 可读）；或**不重定向**直接输出（日志在 job 页面）；或**分 crate/分文件**跑（先 `--no-run` 或按 `--test` 拆分），缩小范围；或失败时 `cargo test ... ; echo EXIT=$?; grep -nE 'error|FAILED|panicked|failures:' log | head -100` 并保证注解在**步骤本身**可见（`continue-on-error` 下 `::error::` 可能不显示在 check-run，可考虑在 PR 评论/step summary/`GITHUB_STEP_SUMMARY` 输出）。
   - 注意 `continue-on-error: true` 观察期 + exit 101 的组合会让 check-run 只显示"exit code 101"；**不要据此判断失败形态**。
3. **skip audit**：`scripts/linux-verify-skip-audit.sh` 需 `linux-full-test.log`（artifact）；无日志无法做跳过/覆盖审计；当前**未做**。拿到日志后：`--log linux-full-test.log --counts docs/l9.5/evidence-counts.json`（expected skip：DAP 107 cfg、`-g` 1、A-04 PE、UEFI 缺 OVMF/lld-link 等）；注意默认 capture 下 `跳过` 行不可见（需 `--nocapture` 或覆盖差额）。

## 3. 不能写什么 / 未做

- **不能写**：Linux full 通过、GAP-25/L-01 关闭、Linux 宿主全量已验、IR-05 关闭、1.0/发布/真机；不能把"Preflight 通过"或"exit 101"写成通过/失败原因已定位。
- **未做**：本地 WSL（未装）；glibc VM（需镜像同意）；CI 日志/artifact 读取（无 gh/token）；skip 审计（无日志）；Linux 专属修复（主线范围）；未跑 cargo/check/构建/全量门（本线仅只读 + WHPX/TCG 探针）。
- **待 Lead/用户**：WSL 更新/发行版（继续/取消/换 MSI）；cloud image 下载批准；CI 诊断改动（主线/Lead）；新 run 回填；`linux-full` 观察期退出判据。
- **边界**：VM≠真机；WHPX/TCG 探针 ≠ Linux full；本文件是事实记录+建议，不是通过声明；IR 结论归 independent/Lead。

## 4. 19:0x 更新：IR-15 根因候选 + WSL 复现准备（事实；未跑）

- **IR-15 静态根因候选（评审/Lead；未实跑验证）**：GHA `shell: bash` 默认 `-e`，step 只 `set -uo pipefail` → `cargo test` exit 101 时 shell 立即终止，`code=$?` 与后续 TAIL/error 注解代码**不可达** → 第 2/3/4 跑 check-run 只有 exit 101 / 无 TAIL。主线 B4-R6 修 CI（`set +e`/`$GITHUB_STEP_SUMMARY`/分 crate/不重定向）；**ci.yml 截至 19:0x 仍未见对应改动（在途）**；新 run/日志待。
- **WSL 已初始化**（Lead + 本线只读复扫）：Ubuntu 26.04.1 LTS、`Ubuntu Running 2`、仓库挂载 OK；后台装 clang/ld.lld/llvm-* 21.1.8、gcc/make、QEMU x86_64 10.2.1、Rust 1.100.1（19:05 时 rustc/cargo 仍未齐）；**LLVM 21.1.8 ≠ CI 23.1.7**。
- **复现脚本已备**：`scripts/verify-wsl-linux-diag.sh`（`--no-run` → `--full` → `--crate`；target 放 WSL ext4；日志 `$HOME/man-wsl-logs/*.txt`；不跑 check.cmd/fmt/clippy/conformance/H1/H2/H3；不改源码/CI/核心）；**待工具链就绪 + Lead 窗口/与主线协调**（避免与主线重复；已向 Lead 请示执行归属）。
- **skip/覆盖审计**：仍**未做**（无新 run 日志/artifact；无 gh/token）；WSL 完整日志取到后可用 `scripts/linux-verify-skip-audit.sh` 做覆盖差额/跳过核对；不写通过；WSL 结果需标注"Ubuntu 26.04 + LLVM 21.1.8（非 CI 23.1.7）"。

## 5. 19:3x 更新：第 6 跑首因已定位（`8a7c77e5`；未修完/未绿）

> 来源：主线提交 `8a7c77e5` 提交信息（本机无 gh/token，未独立核 job 日志/artifact）；`run 51041842451`（head `35110f54`，含 `set +e` + `--no-run` + 注解修复）。

- **第 6 跑结果（主线回填）**：Preflight 通过；**`cargo test --workspace --no-run` 通过**（Linux 编译/链接 OK）；`cargo test` 失败 **exit 101**；**注解生效**：
  - `find_tool_tests::{d53_search_dirs_order..., d53_exe_relative_dir...}` FAILED（`main.rs:2415/2445`：硬编码 `C:\` 路径在 Unix `parent()` 语义不同）；
  - token 显示失败二进制含 **`-p manc --test audit`、`-p lanc --test const_eval_float_cast`、`-p lanc --test checks`**（具体失败名/消息待下一跑注解）。
- **`8a7c77e5` 已修**：`crates/lanc/src/main.rs` 2 个 d53 测试改平台无关（`llvm-private`/`man-home`/`pkg.join("bin")`/`man.join("bin")`）；本机 `cargo test -p lanc --bin lanc find_tool_tests` → 5 passed；CI 注解升级（summary：exit+failed_tests 数+失败二进制；FAILNAMES 全部失败名；`panicked at`+断言消息 7 对；≤9 条）→ 下一跑可定位 `checks`/`const_eval_float_cast` 失败名与消息。`crates` 语义/Windows 测试数 1749 未变。
- **仍未绿**：`linux-full` 观察期；`manc/audit`、`lanc/const_eval_float_cast`、`lanc/checks` 仍失败/待定位（未修或未验证）；**第 7 跑待回填**；**skip/覆盖审计仍未做**（无新 run 日志/artifact；无 gh/token）；IR-15 仍 OPEN（直到 Linux full 绿 + skip 审计 + 观察期退出）；不计 GAP-25/L-01/1.0。
- **WSL 复现**：Lead 决定暂不重装/换镜像折腾 WSL Rust（两路并发 + static 慢；无 toolchain；partials ~54MB）；`--no-run` 等工具链就绪后由 Lead 通知；当前最快日志来源 = 主线新 CI run（已定位首因）。

## 7. 20:0x–20:1x 更新：第 7 跑首绿（`51049235501`/`a7ae78bf`）+ 第 8 跑绿（`51052629058`/`f32dc2ca`）+ Skip/count 审计（本线）

> 来源：Lead 消息 + 公开 GitHub API/check-run 注解/步骤结论（anonymous；无 gh/token；**artifact/日志 401/403 不可读**）；证据 `verify-linux-full-run8-skip-audit-2026-12-22.{md,json}` + `verify-linux-full-run{7,8}-*-snapshot-*.json`。

- **第 7 跑（首绿）`51049235501`（`a7ae78bf`）**：Preflight → `--no-run` → `cargo test --workspace --no-fail-fast` → Ignored gate tests → Upload 全成功；linux-full 观察 job **completed/success**（11:46:23Z–11:54:04Z）；ci 四 job + release `51049235290` success。**Linux 全量首绿**。
- **B4-R6 收口 `f32dc2ca`**：加 **Skip/count audit notice**（`::notice::LINUX-FULL AUDIT: passed/failed/ignored/rows + failed_lines + skip_lines`）；观察期**未退出**（B4-R7）；**不计 GAP-25/L-01/1.0**；不写“Linux 全量通过”。
- **第 8 跑 `51052629058`（`f32dc2ca`）**：ci 四 job 全 success（linux-full 12:03:49Z–12:10:39Z；步骤 1–12 全 success，含 Ignored gate tests、Skip/count audit、Upload；windows test 注解 `doctor: 0 errors, 0 warnings`）；run completed/success（12:14:04Z）。**AUDIT notice：`passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0`**；无 `SKIP:` 注解；无 lld-link/OVMF 缺失告警（UEFI 测试实跑）。**第 7+8 跑连续 2 绿**。
- **本线 Skip/count 审计（对账）**：Windows oracle（同 `a7ae78bf`，R6 门）1749/0/6/146 = 工作区 1747/6/144 + 2 个 ignored 复跑行（check.ps1 L67/L71）；Linux 工作区 1636/0/6/144；**1747−1636 = 111 = 107 DAP（`tests/dap.rs` `#![cfg(windows)]`，行仍在但 0 tests）+ 4 个 `checks.rs` `#[cfg(windows)]` 测试**；ignored 6=6、failed 0=0、rows 144=144 ✓；ignored gate tests 步骤单独 PASS；`skip_lines=0`（无 `跳过` 行）与捕获输出/早退一致；**无未解释差额 → count/skip 对账通过**（基于 notice/注解/步骤/源码；**非日志逐行**）。
- **观察期退出清单**：① 连续 2 绿 **✓**；② skip/count 审计 **✓（本线）**；③ 日志/artifact 归档 **✗ 本线未取得**（`linux-full-logs` artifact zip 401、job logs 403；需 Lead/主线 token）；④ Lead/independent 核对 + 移除 `continue-on-error` + 计 L-01/M-03/IR-05 **待 Lead/independent** → **观察期未退出；IR-15 仍 OPEN；不计 GAP-25/L-01/1.0**。
- **候选/资产（IR-19/D107）**：候选 C 须 >`a7ae78bf` 且含 `f32dc2ca`；**候选 C 未冻结**；`8a7c77e5` 预审快照过时（pre-audit only）；dev-latest 经 `a7ae78bf` release 更新（20:06：Linux `596f18d0…`/`16d0475a…`/`80432b9d…`、full `c16bbe2a…`、Inno `14a0f63f…`、portable 旧 `baee3aba…`、无 provenance），20:14:48Z 又在变动（assets=5；release `51053611357`@`35f94e98` in_progress、`51054349749`@`7f994150` pending）→ **仍非一致集**；**不重下资产**；**F-05/CI 挂 portable+provenance 一致重发=头号卡点**；**F-01 保持 OPEN**；**F-04 待一致集**。

## 8. 20:1x 更新：主线 B4-R7 `404c0fe9` 观察期退出（linux-full 转 blocking；IR-05 待评审）

- **主线 `404c0fe9`（B4-R7/40）**：依据第 8 跑 `51052629058`（`f32dc2ca`）第 2 绿 + Skip/count audit（`passed=1636 failed=0 ignored=6 rows=144 failed_lines=0 skip_lines=0`；差额 113=DAP 107+6 Windows 条件；无异常）→ **移除 `continue-on-error`、`linux-full` 转 blocking 并更名 `linux-full (ubuntu; full workspace v1)`**；计 **GAP-25 Linux 宿主全量子项**（不关 GAP-25 整体）；**IR-05 主线 RESOLVED 待评审**；B4-R8 看 blocking 第 3 绿（run `51055034344` head `404c0fe9` in_progress）。
- **本线 skip/count 审计（独立；`verify-linux-full-run8-skip-audit-2026-12-22.*`）**：与主线结论一致；细化：Windows gate 1749 = 工作区 1747 + 2 ignored 复跑行；1747−1636=111=107 DAP+4 checks.rs `cfg(windows)`；余 2=ignored 复跑行（Linux 单独步骤 PASS）；ignored 6=6、failed 0=0、rows 144=144；`skip_lines=0`；无 lld-link/OVMF 缺失告警（UEFI 实跑）。
- **仍未**：日志/artifact 归档本线未取得（`linux-full-logs` 29,827B：zip 401、jobs logs 403；需 Lead/主线 token）；**IR-15/IR-05 关闭、观察期退出复核、L-01/M-03 计入归 Lead/independent**；**不写“Linux 全量通过”/不计 1.0**；Linux ELF `-g` 复现/fmt/clippy/H2/H3/真机/clean VM/Fedora/离线仍待。
- **候选/资产（IR-19/D107；不重下）**：候选 C 须 >`a7ae78bf` 且含 `f32dc2ca`，**未冻结**；`8a7c77e5` 预审快照过时；dev-latest 20:14:48Z 在变动（assets=5；release `51053611357`@`35f94e98` in_progress、`51054349749`@`7f994150` pending；`a7ae78bf` 更新快照见 20:06 API）→ 仍非一致集；**F-05/CI 挂 portable+provenance=头号卡点**；**F-01 保持 OPEN**；**F-04 待一致集**。

## 6. 19:4x 更新：剩余 3 项失败已修（`a7ae78bf`）；第 7 跑待回填（未绿）

> 来源：主线提交 `a7ae78bf`（`fix(gap-25)`）+ `e6456fa6`/`7b038ba0`（F-02 余项）；本机无 gh/token，未核 job 日志。

- **`a7ae78bf` 修复**：(1) `crates/lanc/src/main.rs` 宿主 ELF 链接补 `-lm`（`frem→fmod`；clang 默认不链 libm；对应 `const_eval_float_cast`）；(2) `manc audit` 不可写输出路径按平台（Windows `Z:\` vs Unix `/no-such-drive-manc/out`）；(3) `checks` target 删 host 用例按平台取 host triple；CI `FAILNAMES` 精确匹配 `test ... FAILED`。
- **状态**：第 6 跑失败项（`find_tool_tests` 2 + `manc/audit` + `const_eval_float_cast` + `checks`）均已有修复提交；**第 7 跑待回填/待验证**；`linux-full` 仍观察期**未绿**；**skip/覆盖审计仍未做**（需第 7 跑日志/artifact；无 gh/token）；**IR-15 仍 OPEN**（直到绿 + skip 审计 + 观察期退出）；不计 GAP-25/L-01/1.0。
- **F-02 余项进展（供参考）**：`e6456fa6`（install-manifest 损坏 fail-closed + 部分旧安装卸载）、`7b038ba0`（D61 升级事务化：备份→失败回滚）已提交；余项（硬断电/强杀无 journal、磁盘不足回滚路径、Inno 卸载器损坏/离线/Linux/clean VM）仍待。
- **候选资产口径（D107）**：候选 C 必须一致 CI/dev-latest 发布集（同 C full/portable/Inno + Linux + sums + provenance）；本地重建仅 pre-audit；dev-latest 当前不合格（portable 旧 + provenance 缺）→ F-05/CI 重发（主线/Lead）；**F-01 保持 FIXED_AWAITING_REVIEW/OPEN；F-03 未全关；F-04 用一致集待做**。
