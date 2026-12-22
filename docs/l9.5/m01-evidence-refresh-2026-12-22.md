# M-01 证据刷新（2026-12-22 晚，B4-R8）：主线段旧报告在当前代码树重生成

> 性质：**证据轮**（非功能/非 P0；用户 18:50 恢复后第 3 轮；IR-04/REV 证据陈旧；verify `verify-evidence-regen-plan-2026-12-22-p7.json`：14 项中 stale 11 / missing 2 / ok 1）。**候选 C 尚未冻结**：本刷新在**当前代码树**（HEAD `f4b61818`；`crates/`、`scripts/`、`Cargo.*` 自 `34ce4f98` 起零改动 = 文档提交 `88c78972`/`f4b61818`）重生成主线段证据；报告记录生成时 git commit。**C 冻结后若代码树再变，须按本文件命令重跑**（IR-04 最终判据仍是「报告 commit == C」）。
> 归属：主线 = EV-CONFORMANCE / EV-REALBENCH-DEBUG/RELEASE / EV-H3-SOAK-1/2 / EV-H3-OVERNIGHT / EV-H2-NIGHTLY / EV-ELF-REPRO / EV-COUNTS / EV-MANIFEST；verify = EV-LINUX-AUDIT / EV-VERIFY-AUDIT；fix/release = EV-ARTIFACTS / EV-SBOM-LICENSE。**本文件只含主线段**；不伪造/不覆盖 verify、fix 的项。

## 1. 刷新结果（2026-12-22 20:25–20:45；工具链 Rust 1.100.1 + clang/LLVM 23.1.7 + QEMU；lock 持有；无并行全量门）

| 项 | 证据文件 | 生成 commit | 结果 |
|---|---|---|---|
| EV-COUNTS | `docs/l9.5/evidence-counts.json` | `34ce4f98`（20:25:41） | bins=129；tests=**1753**；ignored=**6**；cargo-passed=**1747**；gate_expected=**1749**；explicit_ignored_reruns=2（与 R6 门 1749/0/6/146 一致） |
| EV-CONFORMANCE | `docs/l9.5/conformance-report.json` | `34ce4f98`（20:29:46） | **status=ok**；conformance **15 passed / 0 failed**（231.14s）；正例 **108** + 负例 **118** = **226**；target_machine_runs **15**（aarch64/riscv64/riscv32 × 5 优化级）；H2 差分：stdout **8** / 退出码 **12** / 生成式 **6** / 随机种子 **4**；`h2_diff_opt_levels=5`；miscompile_probes **8/0**（regression_cases=10）；grammar_contract **5/0**（rules **69** / decisions **17** / precedence **11** / samples **95** = accept 85 + reject 10）；conformance_groups total **226** = expected 226 / min_total_met=true；wall **243.3s** |
| EV-REALBENCH-DEBUG | `docs/l9.5/real-bench-report.json` | `34ce4f98`（20:33:32） | reps=5；`all_checksum_match=true`；**median_c_over_man=0.915**（6 workload：sort_heap / hashmap_kv / bytes_parse / text_build / matmul / alloc_churn；Man RSS 3.5–12.7MB） |
| EV-REALBENCH-RELEASE | `docs/l9.5/real-bench-report-release.json` | `34ce4f98`（20:33:53） | reps=5；`all_checksum_match=true`；**median_c_over_man=0.916**；RSS 3.5–12.7MB |
| EV-H3-SOAK-1 | `docs/l9.5/h3-soak-report.json` | 无 git 字段（generated_at 20:34:25） | scale 1.0 × **5** 轮：**5 passed / 0 failed**；total 30.5s；5 workloads（10k-fields-struct/10k-functions/...） |
| EV-H3-SOAK-2 | `docs/l9.5/h3-soak-report-scale2.json` | 无 git 字段（20:34:59） | scale 2.0 × **3** 轮：**3 passed / 0 failed**；total 33.01s |
| EV-ELF-REPRO | `docs/l9.5/linux-elf-repro.json` | `f4b61818`（20:45:02；代码树=34ce4f98） | x86_64-unknown-linux-musl；两次 clean rebuild：**equal=true**；hash `de2842ba04dc7dbb519ecad271a6c1e4cfcda59cc929f5099673b02f499a13c1`；size **4,334,976**；build1/2 = 32.52s/24.53s；**smoke ok=true**（`linux-smoke.ps1 -Quick`：QEMU Alpine；exit 0）；**诚实：Windows 宿主交叉构建，不是 Linux 宿主原生全量** |
| EV-H2-NIGHTLY | `docs/l9.5/h2-nightly-2026-12-22.json` | 无 git 字段（20:45:32–20:56:22） | `fuzz-long.ps1 -H2SeedBase 2026122201`：FUZZ SMOKE 50000+20000+10000 通过；**H1 2000 例 2/2 通过（307.02s）**；**H2 差分 30 例 2/2 通过（295.65s，seed base 2026122201）**；总 650s；exit 0；**单批，非多晚/多批** |
| EV-H3-OVERNIGHT | `docs/l9.5/h3-soak-night.json` | — | **未跑**（需 8h 夜间窗口；不写通过） |

**未在主线段（保持 verify/fix 归属）**：EV-LINUX-AUDIT（verify：`linux-host-audit.ps1`；本机 Linux 宿主全量已有 GHA blocking 证据，见 `linux-full-ci-job-2026-12-22.md`）、EV-VERIFY-AUDIT（verify：`verify-release-readiness.ps1`；其工作树脚本有 WIP，主线不代跑）、EV-ARTIFACTS / EV-SBOM-LICENSE（F-03/F-01）。

## 2. 对齐/漂移核对（manifest ↔ 报告）
- `grammar_contract`：manifest 69/17/11/5/95/85/10 == conformance-report（旧 drift「manifest 69/95 vs report 65/77」**消除**）。
- `conformance_groups.total=226` == report（min_total_met=true）；`conformance` 15/108/118/target 15/h2 opt 5 == report 的 conformance 块。
- `evidence-counts.totals`：tests 1753 / ignored 6 / cargo_passed 1747 / gate_expected 1749 == manifest.tests 1749（门预期）一致。
- `linux_elf_repro`：manifest hash/size/equal/smoke_ok 已更新为新报告（旧 `7534855f…`/2,790,192 → 新 `de2842ba…`/4,334,976；样本增大因新代码/序列化变化；equal/smoke 均 true）。
- **commit 口径**：报告 commit = 生成时 git HEAD（`34ce4f98` 或 `f4b61818`；两者间仅 docs 提交）；**候选 C 未冻结** → IR-04 仍为「fresh at 2026-12-22 code tree；C 冻结后须重跑」；不写「IR-04 CLOSED」。
- 旧结论保持：Gate-L 未过 / 无发布 / 1.0 未完成；H3 8h、H2 多批、真机/clean VM/Fedora/离线/arm64 等未跑项如实保留；SBOM/资产仍由 F-01/F-03 线负责。

## 3. 复现命令（本机 Windows；`C:\Users\20823\Desktop\Man语言开发`）
```
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\evidence-counts.ps1 -Update
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\conformance-report.ps1 -Output docs\l9.5\conformance-report.json
cargo build --release -p lanc
$env:MAN_LANC = "$PWD\target\debug\lanc.exe"; powershell -NoProfile -ExecutionPolicy Bypass -File scripts\real-bench.ps1 -Reps 5 -Json docs\l9.5\real-bench-report.json
Remove-Item Env:MAN_LANC; powershell -NoProfile -ExecutionPolicy Bypass -File scripts\real-bench.ps1 -Reps 5 -Json docs\l9.5\real-bench-report-release.json
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\stress-h3-soak.ps1 -Iterations 5 -Scale 1.0 -OutJson docs\l9.5\h3-soak-report.json
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\stress-h3-soak.ps1 -Iterations 3 -Scale 2.0 -OutJson docs\l9.5\h3-soak-report-scale2.json
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\linux-elf-repro.ps1 -RunSmoke
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\fuzz-long.ps1 -H2SeedBase 2026122201   # H2 nightly（~10min）
```
- 实测耗时：evidence-counts ≈1min；conformance ≈4min（wall 243.3s）；release build+real-bench×2 ≈2min；H3 soak×2 ≈1.5min；elf-repro -RunSmoke ≈10min（2 次 musl 构建 + QEMU Alpine smoke）；fuzz-long H1 2000 + H2 30 ≈10.8min（650s）。
- 经验：`real-bench` 要 debug 报告必须显式 `MAN_LANC=target\debug\lanc.exe`（否则缺省 release）；`linux-elf-repro` 的 smoke 走 QEMU Alpine（`%TEMP%\alpine-virt.iso` + `alpine-boot\boot`），约 5–8min；PowerShell 生成的 JSON 可能带 BOM（读取用 `utf-8-sig`）。

## 4. 边界/剩余（如实）
- **未重生成/未跑**：H3 overnight 8h（未跑）；H2 多批/多晚（本文件单批 30 例、新种子基 2026122201；连续多晚仍缺）；EV-LINUX-AUDIT / EV-VERIFY-AUDIT（verify）；EV-ARTIFACTS / EV-SBOM-LICENSE（F-01/F-03）；`verify-release-readiness` 的 drift 清零留 verify 复跑。
- **候选 C 未冻结**：本刷新不构成「候选证据包冻结」；C 冻结后按 §3 重跑并更新 manifest/report commit；IR-04 仍待 C。
- **不改判**：GAP-25/L-01 等状态已由 R6/R7 处理（Linux full 转 blocking）；本文件不改变 GAP-25 整体未关闭；H3 8h/H2 多批/真机/clean VM/Fedora/离线/arm64 仍开放。
- 并行/修复 AI WIP 未动；lock 本轮由主线持有（证据运行期间）；无并行全量门。
