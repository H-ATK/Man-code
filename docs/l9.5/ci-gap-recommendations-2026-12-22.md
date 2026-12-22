# CI 缺口建议（最小增项；2026-12-22 草案）

> 角色：并行 AI-2 `verify-release`（task-3 二期）。**建议书；不修改 `.github/**`**；交 Lead/主线批准与实施。
> 目的：给出**最小、可落地、可评估成本**的 CI 增项，覆盖 GL-09/GL-10/GL-11d 与 §18.8 的证据缺口；**不新增 Gate**、不扩 D103 范围、不把 CI 增项当作 Gate 通过条件本身（CI 是证据机制；GAP-25 的 Linux 全量等是实质要求）。
> 现状依据：`.github/workflows/ci.yml`、`.github/workflows/release.yml`、`docs/l9.5/linux-host-audit.json`、`verify-release-readiness-2026-12-22.json`（`ci`/`release_workflow`）、`docs/l9.5/ci-runs-2026-12-16.md`（历史实跑记录）。
> 关联：`release-checklist-2026-12-22.md`（R-08/R-13）、`evidence-regeneration-plan-2026-12-22.md`、`parallel-verify-requests-p2-2026-12-22.md`（L-05/L-11、M-07/M-08、F-05/F-06、E-04/E-05/E-11）。

## 0. 当前 CI / release 基线（只读事实）

| 项 | 现状 | 证据 |
|---|---|---|
| CI matrix | `windows-latest`（oracle：fmt/clippy/全量测试/conformance 报告工件/打包/smoke）、`ubuntu-latest`（fmt/build/CLI/build/install smoke）、`ubuntu-24.04-arm`（fmt/build/CLI/check/emit-ir/fmt；不 `lanc build`） | `ci.yml`；`verify-release-readiness.ci.matrix` |
| 全量测试 | `cargo test --workspace` **仅 Windows**（`ci.yml:159`，`if: runner.os == 'Windows'`）；Linux 无全量 | `verify-release-readiness.ci.cargo_test_workspace`；`linux-host-audit.json` |
| 证据进 CI | 仅 `conformance-report.json` 工件（Windows job）；real-bench / H3 soak / H2 nightly / linux-audit / install 审计**未进 CI** | `ci.yml`；首期 `REL-03` |
| 定时/nightly | **无** `schedule`；H2/H3 夜间靠人工窗口 | `ci.yml`（无 schedule） |
| release | `linux-full`（full tar + deb + rpm + runner 安装/卸载 sanity + 上传 dev-latest）、`windows-full`（full zip + Inno + `inno-smoke -Full` + 干净 PATH sanity + `SHA256SUMS` 重建）；`needs: linux-full` + `concurrency` 串行 | `release.yml`；`verify-release-readiness.release_workflow` |
| 无覆盖 | 无 clean VM / Fedora / rollback / downgrade / offline / Windows arm64 / target 包 §18.4b 步骤；无 nightly；无 release provenance 工件 | 首期 `GL11D-08`/`REL-03`/`REL-04`/`GL10-S4` |
| live 状态 | 本环境无 `gh`/token → 候选 run 状态无法在线核验；仓库历史证据至 2026-12-20（`ci-runs-2026-12-16.md`、`acceptance-18.8`） | E-11 |

### 0.1 Lead 决策更新（2026-12-22；详见 `docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`，gate 后提交）

- **CI 增项已批准**：**R-06 最小接入先做**；Linux full / nightly / clean / rollback / arm64 **分阶段**推进；`.github/**` 由主线/Lead 实施（本线不改）。
- **GAP-25 Linux 全量已决策**：**GitHub Actions Linux full + 主线测试可移植性 spike**（本机无 WSL/Docker/Linux VM；远端 `10.88.0.1` 需扫码、不能自动化；本机 QEMU 可用）→ CI-R3 走 GitHub Actions Linux full（非 Linux VM 路线）；需主线 spike/适配（本文件 §3）。
- 独立评审 AI 已派（L2/L3，只读）；修复 AI 已放行（F-01 优先，门后开工）；真机/clean VM/Fedora/RHEL/离线/arm64 等仍 `ENV_BLOCKED`。
- 因此本建议书优先级调整为：**R-06 最小接入 → CI-R1/R2（nightly/候选证据）→ CI-R4（升级回滚离线，依赖 F-02）→ CI-R7/R8（provenance/commit 绑定）→ CI-R3（Linux full，主线 spike 后）→ CI-R5/R9/R10（环境/范围项，仍待 L-11/E）**。

## 1. 原则

1. **最小增项、先证据后门**：只加能直接支撑 GL-09/10/11d/§18.8 证据的步骤；不新增 Gate、不改 D91 门策略（同一时间只允许一个全量门；nightly 不与主线门并发）。
2. **复用现有脚本**：优先调用 `scripts/conformance-report.ps1`、`real-bench.ps1`、`stress-h3-soak.ps1`、`fuzz-long.ps1`、`linux-elf-repro.ps1`、`linux-host-audit.ps1`、`evidence-counts.ps1 -CheckOnly`、`install-verify-artifacts.ps1`、`verify-release-readiness.ps1`，不重写逻辑。
3. **失败要响**：证据步骤失败即 job 失败并上传日志/工件；不静默 `|| true`。
4. **成本透明**：标注新增 runner 分钟/下载/时长；需要基础设施（self-hosted VM/arm64/Fedora）的项先定环境再做，不用 GitHub-hosted 假装干净 VM。
5. **不把未执行环境 CI 化当通过**：CI 里跑不了的真机/干净 VM/Fedora 仍按人工 playbook + 证据回填；CI 增项不能替代。
6. **不破坏主线**：`ci.yml` 的 Windows oracle job 不加长到不可接受；新增长任务放独立 workflow（nightly / release 辅助），或 opt-in job。

## 2. 建议增项（按优先级）

> **Gate-L 必需**列 = 该缺口是否 Gate-L/1.0 门必过证据的一条路径（"是"= 不做则相应项无法关闭；"部分"= 可由人工/独立评审替代但需清晰记录；"否"= 改进项）。

| ID | 增项 | 对应缺口 | 建议实现（不直接改，供主线/Lead 落地） | 成本（估算，非实测） | Owner | 阻塞/前置 | Gate-L 必需 | 优先级 |
|---|---|---|---|---|---|---|---|---|
| **CI-R1** | **Nightly evidence workflow**（`schedule` + `workflow_dispatch`，独立 workflow） | H2 连续夜间/H3 过夜/soak/证据持续；`GL11D-05/06`、`GL10-S3/S5`、`GL09-09` | 新 workflow：Windows runner；装 Rust 1.100.1 + LLVM 23.1.7 + QEMU（复用 `ci.yml` 步骤）；`cargo build -p lanc` + `cargo build --release -p lanc`；依次跑 `real-bench.ps1 -Reps 5`（debug/release）、`stress-h3-soak.ps1 -Hours 1`（或 `-Iterations`）/`-Hours 8` 放长夜/周末、`fuzz-long.ps1`（H2 多批/新种子基）、`linux-elf-repro.ps1 -RunSmoke`、`linux-host-audit.ps1`、`verify-release-readiness.ps1`；上传 JSON+日志工件（`nightly-evidence-<date>`）；失败即失败并通知 | 每次约 **1–1.5h**（LLVM 下载/解压 ~5min + QEMU ~2min + real-bench ~2min + H3 1h + H2 单批 ~11min + 其它）；若 `-Hours 8` 则 ~9h（放周末/独立机器）；不占主线门 | 主线实施 + Lead 批准 `.github` | `.github/**` 改动需批准；runner 时长/额度；`-Hours 8` 是否放 CI 由 L-05 定（可先 `-Hours 1` + 周末 8h） | 是（持续证据/H2/H3/过夜；也可人工执行替代，但需记录窗口与证据） | **P0** |
| **CI-R2** | **候选/发布证据重生成 gate**（`workflow_dispatch` 或 release 前手动 job） | 证据过期/漂移；`GL11D-06`、`REL-06` | 独立 workflow/job：检出候选 commit → 运行 `conformance-report.ps1`、`real-bench.ps1`（debug+release）、`evidence-counts.ps1 -Update`、`linux-elf-repro.ps1 -RunSmoke`、`linux-host-audit.ps1` → 校验报告 commit==C（M-07）→ 上传证据工件 + `verify-release-readiness.ps1` 输出；不自动提交（或仅工件/PR 附件，由主线提交） | 每次 **~15–20min**（conformance 旧实测 ~285s + real-bench + build + elf-repro；不含 H3/H2） | 主线 + Lead | 需 M-07（`-ExpectCommit`/clean-tree 断言）；候选冻结；与主线门串行；不并发全量门 | 部分（可由人工窗口执行；CI 化降低漂移） | P1 |
| **CI-R3** | **Linux 全量测试**（`ubuntu-latest` / GitHub Actions Linux full 跑 `cargo test --workspace`） | GAP-25 余项/Linux 全量；§18.8「Linux 全量测试」；GL-11D-07 | **不是 workflow-only**：先由主线做测试驱动/平台假设适配（见 §3 初步盘点；**Lead 已定：GitHub Actions Linux full + 主线测试可移植性 spike**），再加 job：`apt install clang lld llvm qemu-system-x86` + 构建 + `cargo test --workspace`（或分片）；失败即失败；超时/并发控制 | 前置代码工作 **中–大**（见 §3；21 文件 `.exe`/PE 假设、7 文件 clang、12 文件 QEMU、2 文件 cmd/powershell、`host_triple`）；CI 每次 **~10–15min**（Linux 全量） | 主线（spike/适配）+ Lead/主线（workflow） | **L-01 已决策**（GitHub Actions Linux full + 主线 spike）；先 spike → 适配；GAP-25 P0 不得 waiver | **是**（P0 关闭路径） | **P0（已决策，待 spike/实施）** |
| **CI-R4** | **release 增补：Inno 升级/回滚 + D61 升级/回滚 + 离线（Linux `unshare -n`）** | `REL-04`、GL-10 S-4/S-5、§18.8 #3/#11、`GL11D-08` | release.yml：`windows-full` 增加旧/新两个 build 的 Inno 升级 smoke（需 F-02 脚本；旧 build 可下载上一 dev-latest 或 workflow 内构建两次）；`linux-full` 增加 `install-smoke.sh` 升级/回滚与 `unshare -n` 离线 smoke；离线 Windows 较难（需防火墙/VM），可留 clean VM 人工；失败即失败 | 每次 release **+10–20min**（构建旧/新/升级回滚；Linux 离线快）；需要 F-02 脚本与旧资产 | 修复/发布线（脚本）+ 主线/Lead（workflow） | F-02；`.github` 批准；旧候选 build 资产/两次构建方案；GitHub runner 权限（`unshare -n` 需 sudo，runner 有）；Windows 离线建议人工 clean VM | 是（回滚/离线证据路径之一；可人工替代） | P1 |
| **CI-R5** | **clean Windows VM / Fedora-RHEL 实跑** | §18.8 #1/#2/#3/#6/#16；`GL11D-08`；GL-10 S-4 | **不建议用 GitHub-hosted 假装**：需 self-hosted runner（Hyper-V/KVM/VirtualBox 快照）或人工/定期外部 VM；可建 self-hosted label（如 `[self-hosted, windows, vm-inno]` / `[self-hosted, linux, fedora]`）跑 playbook 的自动化子集（F-02/F-04 脚本）；或按 playbook 人工执行+证据回填 | 基础设施/维护成本高（自托管 VM/快照/镜像更新/凭据）；人工每次约 **1–2h/平台** | 修复/发布线执行 + Lead/用户提供环境（E-01..E-03/E-13） | 无 VM/宿主（本机无 Hyper-V/VMware/VBox 工具；无 Fedora/clean Linux）；F-02/F-04；L-10 | 是（§18.8 环境项；建议人工 playbook 优先，CI 化后置） | P1 |
| **CI-R6** | **证据工件扩面（push/PR 快速只读审计）** | 元数据漂移/发布准备度可见；`REL-06`、`GL11D-06` | 在 CI Windows job 末尾（或独立轻量 job，无需 LLVM 全量）：跑 `verify-release-readiness.ps1 -NoWrite`? 需要写 JSON 工件；上传 `verify-release-readiness.json` + `verify-install-artifacts`?（后者需资产）；`verify-evidence-regen-plan.ps1`；`install-verify-artifacts.ps1` 对 `dist/out`? 产物不在仓库；至少上传 readiness/regen-plan 工件；可选 fail-on-drift（警告/工单，不阻断主线门直到候选） | 每次 **<30s**（只读文件/哈希）+ 工件；可加在现有 Windows job 或独立 ubuntu job（只读脚本需 PS7/pwsh；Windows runner 最稳） | 主线 + Lead | `.github` 批准；首期/二期脚本已在仓库（`scripts/verify-*`）；`-NoWrite` 需写工件路径 | 否（改进项；帮助持续可见） | P2 |
| **CI-R7** | **release provenance 工件 + 资产审计步骤** | `REL-02`/`REL-06`、clean VM 资产来源、GL-10 S-4 | release.yml：每次 dev-latest 发布生成 `release-provenance.json`（commit/run id/LLVM/各资产 digest/`SHA256SUMS` 校验/大小）；上传 dev-latest；可选 `install-verify-artifacts -Strict` 审计上传前资产 | 每次 **+1–3min**（哈希/审计） | 修复/发布线 + 主线/Lead | F-05/F-06；`.github` 批准；`dist/out` 资产审计；候选资产重建 | 部分（支持 §18.8/证据可复现；可人工记录替代） | P1 |
| **CI-R8** | **报告绑定候选 commit（脚本断言）** | 报告 commit 漂移（M-01/M-07） | 现有脚本加可选 `-ExpectCommit <sha>`（与 `git rev-parse HEAD`/clean-tree 比对；不符即非 0）或报告写 `candidate=true`；CI 传入 `$GITHUB_SHA`；`verify-evidence-regen-plan` 检查报告 commit==候选 | 代码小改（主线脚本）；CI 参数传递 | 主线 | M-07；脚本属主线/修复（不在本线写范围） | 是（候选证据可信性） | P1 |
| **CI-R9** | **Windows arm64 runner** | §18.8 #4；CI 矩阵 | 无 GitHub-hosted Windows arm64 → need self-hosted/外部；另需 host triple/CRT 支持（arm64 宿主交叉/本地构建能力，§18.4b 相关）；建议先由 L-11 决定是否 1.0 阻断 | 基础设施高 | Lead/用户 + 主线 | 无宿主；§18.4b；L-11 | 是（若 §18.8 #4 按 1.0 要求；否则需用户明确记录未验） | P2（需决策） |
| **CI-R10** | **target 包 §18.4b 构建/验证** | §18.8 #15；GL-11D | 需先交付 target 包设计/构建（交叉 CRT/目标包），再加 CI/release 产出与目标机/仿真验证；当前未交付 | 代码/设计 + CI | 主线 + Lead | §18.4b 未交付；L-11 | 是（若按 1.0 要求；如不做需 L-11 明确记录） | P2（需决策） |
| **CI-R11** | **release notes/honesty 检查（发布前人工/脚本）** | 防"1.0 已发布/真机全验"误写；`REL-07` | 发布前由 Lead/用户按 `release-checklist` §6 核对；可选只读脚本 grep 状态/发布说明中的禁用声明（不自动判语义） | 人工 + 轻量 | Lead | F-07；不属 CI 必须 | 是（发布门纪律；人工即可） | P0（人工） |

> **优先级建议**：先做 **CI-R1（nightly 证据）+ CI-R2（候选证据重生成）** 与 **F-01/F-03/F-05/F-06**（发布线）；**CI-R3（Linux 全量）**需 L-01 决策后立项（P0 实质项，不是"加个 job"）；**CI-R4** 依赖 F-02；**CI-R5/R9/R10** 受环境/范围决策约束（L-11/E-01..E-05/E-13），不建议在决策前投入 CI 化；**CI-R6/R7/R8** 低成本改进，可顺手做。

## 3. Linux 全量测试可行性初步盘点（供 L-01 决策；只读粗计）

> 方法：对 `crates/lanc/tests/**/*.rs`（76 文件）做正则粗计，**含注释/字符串**，仅量级参考，非门计数；以主线实际移植评估为准。证据来源：`scripts/linux-host-audit.ps1`/`linux-host-audit.json`、`crates/lanc/src/*`、本线只读扫描。

| 假设/依赖 | 粗计 | 影响 |
|---|---|---|
| 测试通过 `CARGO_BIN_EXE_lanc` 调 `lanc` | 76/76 文件（184 处） | 入口统一，利于移植（同一 binary 在不同 OS 跑） |
| `.exe` 路径/产物名假设 | 300 处 / 21 文件（`dap.rs` 148、`cli.rs` 54、`checks.rs` 39、`conformance.rs` 11、`real_bench.rs` 6 等） | 需抽象产物扩展名/PE 预期；DAP/CLI 测试重点 |
| `clang` 直接调用/PE 链接假设 | 114 处 / 7 文件 | Linux 上改为 ELF/系统 clang；`-Brepro`/`/debug:dwarf` 等 Windows 链接参数需条件化 |
| `qemu-system-x86_64` | 61 处 / 12 文件 | Linux 宿主可装 QEMU；路径/调用（`C:\Program Files\qemu`）需参数化/探测 |
| `cmd.exe`/`powershell` 调用 | 5 处 / 2 文件 | 需平台分支/替换 |
| `cfg(windows)` 测试门控 | 6 处 / 2 文件 | 其余测试无平台门控；需逐类处理 |
| `std::os::windows` | 0 处 | 无直接 WinAPI 依赖（好消息） |
| `lanc build` 调用 | 29 处 / 2 文件 | Linux 上 `host_triple()` 返回 `x86_64-unknown-linux-gnu`；产物/CRT 依赖 clang/lld + glibc（apt 可装） |
| `host_triple()` 实现 | `crates/lanc/src/main.rs`：Windows→`x86_64-pc-windows-msvc`；macOS→`x86_64-apple-darwin`；其它→`x86_64-unknown-linux-gnu` | **arm64 宿主**固定返回 x86_64 → arm64 job 不跑 build（现状）；Linux x64 可望按 host 构建；需实测 |
| `-g`/DAP/DWARF | `dap.rs` 148 处 `.exe`；`llvm-dwarfdump`/DWARF 路径假设 | 需 Linux DWARF/调试器实测；Windows 专有细节需分支 |
| 测试驱动特征 | 单进程测试 + 临时目录 + `lanc` 子进程 | 可在 Linux `cargo test` 运行（若上述分支处理）；预期需 **主线 spike**（估：数天–1 周级，非一行开关；本线不做代码） |

**结论（供 L-01）**：Linux 全量**不是"加一个 CI job"即可**：需主线做测试驱动/平台假设适配（重点：`.exe`/PE、clang 链接参数、QEMU 路径、DAP 调试、`lanc build` 产物/CRT、少量 Windows 命令）；`std::os::windows`=0、入口统一 `CARGO_BIN_EXE_lanc` 是利好。建议：① 主线先做 **spike 估算/最小适配**（优先 `checks`/`conformance`/`cli` 等核心测试子集），② Lead/用户决定是否在 1.0 前完成全量移植；③ 若暂不做，GAP-25 P0 不得 waiver，需在状态明确"Linux 宿主全量未执行"并承担 Gate-L 未过后果。

## 4. 落地顺序与草图（建议；不由本线改 `.github`）

**顺序**：F-01/F-03/F-05/F-06（发布线）→ M-07（报告 commit 断言）→ CI-R1（nightly）→ CI-R2（候选证据）→ CI-R4（升级/回滚/离线，依赖 F-02）→ CI-R7（provenance）→ CI-R6（轻量审计工件）→ L-01 决策后 CI-R3；CI-R5/R9/R10 按环境/范围决策。

**草图（示意，非最终 YAML；仅说明可复用现有步骤）**：

```yaml
# 建议新增 .github/workflows/nightly-evidence.yml（示意；由主线/Lead 落地）
name: nightly-evidence
on:
  schedule:
    - cron: "30 18 * * *"     # 每日 02:30 +08（UTC 18:30）；时区/时刻由 Lead 定
  workflow_dispatch: {}
jobs:
  evidence:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v6.0.3
      - uses: dtolnay/rust-toolchain@1.100.1
      # 复用 ci.yml 的 LLVM 23.1.7 + QEMU 安装步骤
      - run: cargo build -p lanc; cargo build --release -p lanc
      - run: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\real-bench.ps1 -Reps 5 -Json docs\l9.5\real-bench-report.json
      - run: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\real-bench.ps1 -Reps 5 -Json docs\l9.5\real-bench-report-release.json
      - run: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\stress-h3-soak.ps1 -Hours 1 -Scale 1.0 -OutJson docs\l9.5\h3-soak-night.json
      - run: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\fuzz-long.ps1 -H2SeedBase ${{ github.run_number }}
      - run: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\linux-elf-repro.ps1 -RunSmoke
      - run: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\linux-host-audit.ps1
      - uses: actions/upload-artifact@v4
        with: { name: nightly-evidence, path: "docs/l9.5/*.json", if-no-files-found: error }
```
> 注意：nightly 的 `real-bench` 两份报告都写同一 repo 路径会覆盖/或需不同 `-Json`；实际落地需由主线处理（如 `-Json docs\l9.5\real-bench-report.json` / `-release.json` 与 `MAN_LANC` 控制）；`stress-h3-soak -Hours 1` 与 `-Hours 8` 分频；H2 多批/种子基记录。草图不保证可直接运行（需按现有脚本参数核对）。

## 5. 与 Gate-L 必需性的关系（重要）

- **CI 不是新 Gate**；但 **17 §3.6.2 第 6 条 Tier 1 含 Linux 完整；GL-01 含"CI 实跑"；GAP-25 含 Linux 宿主原生全量；GL-11d 含真机/性能/独立验证；§18.8 含 clean VM/Fedora/离线**。这些是实质要求，不能只靠"加 CI job"或"记录未验"关闭。
- 可替代路径：部分项可由**人工/独立环境按 playbook 实跑 + 证据回填**（CI-R4/R5 的人工路线），但需记录环境/commit/命令/输出，且不得把未跑写成通过。
- **P0 GAP-25 不得 waiver**：Linux 全量（CI-R3 或 Linux 宿主人工路线）+ H2/H3 长期 + parser 等价 + 真机 + 独立评审，必须有真实关闭路径；仅靠 CI 增项不自动关闭。
- **不建议**：把 Fedora/clean VM/arm64/真机做成 GitHub-hosted 假验收；把 nightly 当主线门；用 CI 成功替代独立评审/干净环境证据。

## 6. 依赖、成本、请求与诚实边界

- **请求（更新）**：**L-05 已批准**（R-06 最小接入先做；Linux full/nightly/clean/rollback/arm64 分阶段）；**L-01 已决策**（GitHub Actions Linux full + 主线 spike）；**L-02 独立评审 AI 已派**；F 组已放行（F-01 优先）；**仍待**：L-11（Windows arm64/target 包/§18.8 平台项范围）、L-10（破坏性窗口）、E-05/E-11/E-13/E-14；M-07（`-ExpectCommit`）；M-08（Linux spike/盘点）；F-02/F-05/F-06/F-07。
- **成本**：均为数量级估算（非实测）；nightly 主要成本是 runner 时长（尤其 `-Hours 8`）与 LLVM 下载；clean VM/Fedora/arm64/target 包主要是基础设施/人工；建议先做低成本高收益项（CI-R1/R2/R6/R7/R8）。
- **本线不做**：不改 `.github/**`、不写 `/workflow`、不跑 cargo/构建/CI；只给建议与只读事实；落地由主线/Lead（+修复/发布线脚本）负责。
- **诚实边界**：本建议书**未实施**任何 CI 改动；成本为估算；Linux 可行性为粗计（含注释/字符串、非门计数），需主线 spike 确认；不宣称 Gate-L 通过/1.0 完成/发布。
- 关联：`release-checklist-2026-12-22.md`、`evidence-regeneration-plan-2026-12-22.md`、`parallel-verify-requests-p2-2026-12-22.md`。
