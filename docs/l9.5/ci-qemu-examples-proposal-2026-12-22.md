# CI 提案：GL-05 QEMU 示例与 `lanc new` 流程进 CI（第二批候选）— 2026-12-22

> 角色：并行 AI-1 `docs-delivery`（task-10 / R-05/R-06 延伸）｜**仅提案，未改 `scripts/check.ps1` / `.github/workflows/*`**（共享/CI 属主线/Lead）。
> 依据：`scripts/manual-qemu-verify.ps1` + `docs/manual/examples/qemu/` 已实测 **6/6**（2026-12-22；5 示例 + `lanc new` 流程；`gl-05-qemu-verify-2026-12-22.json`）；R-06 第一批（`contract-all`/`manual-verify`/`manual-tutorial-check`）已由主线 B4-R3 落地（`66f84b78`，Windows job 新 step）。
> 边界：**QEMU 目标机 ≠ 真机/干净 VM/Linux/arm64**；本提案不宣称 GL-05 关闭、不宣称 CI=真机/干净环境。**未改 CI/check.ps1**；交 Lead/主线批准。
>
> **2026-12-23 九期更新**：本提案 §10 的阶段 2 已由主线 **B5-R1 落地为 blocking**（`ci.yml` L210-227 + `check.ps1` L67-68；Stage 1 观察 run `51066915785` → Stage 2 run `51082097182` success；B5 门 QEMU 8/8；详见 **§11**）。§8/§10 中“未改 CI/待主线/尚未接入”均为 2026-12-22 历史记录；**当前状态以 §11 为准**。本线未改 CI/`check.ps1`，仅回填状态。

## 1. 提案摘要

| 项 | 建议 |
|---|---|
| 内容 | 把 `scripts/manual-qemu-verify.ps1`（5 个 QEMU 示例 + `lanc new` 流程 + `-FailOnBlocked`）作为 **Windows `test` job** 的 blocking step（先观察 1–2 次可在 `check.ps1` 先非阻塞/独立 job，再转 blocking） |
| 依赖 | 已构建 `target/debug/lanc.exe`（`Tests` 已构建）+ QEMU（CI Windows job 已装 LLVM 23.1.7 + QEMU，见 `ci.yml` `LLVM 23.1.7 + QEMU (Windows test oracle)`）+ `powershell`/`pwsh`；**不需 cargo/网络** |
| 成本（本机实测） | 6/6 ≈ **45s**（build 合计 ~2.5s + boot 33s + `new_flow` ~5.5s + 进程/收尾）；Windows CI 约 40–60s；当前门 912–996s → +~5%；串行执行（不与 QEMU boot smoke/H1 并发） |
| 失败策略 | **blocking**（构建/串口/存活/断言失败即失败）；`-FailOnBlocked` 使“无 QEMU/lanc”也失败（不静默通过）；ENV_BLOCKED exit 2 → 加 `-FailOnBlocked` 后 exit 1 |
| 放置 | `check.ps1`：`Step 'docs contracts + manual examples (GL-05/07)'` 之后、QEMU boot smoke 之前（串行）；`ci.yml` Windows job：`Docs contracts + manual examples` step 之后 + artifact 上传；**不加入 `linux-full` job 第一版**（见 §5） |
| Owner | 改 `check.ps1`/`ci.yml`：**主线**（共享/CI）；脚本/示例/证据：docs-delivery；批准：Lead；Linux/runner 环境：verify-release |
| 回滚 | 删除对应 `Step`/YAML step 即可；脚本独立、无核心/状态改动 |

## 2. 为什么可以接（现状）

- **QEMU 已在 Windows CI**：`ci.yml` 的 Windows oracle job 安装 LLVM 23.1.7 + QEMU，并已有 QEMU boot smoke（`check.ps1` `Step 'QEMU boot smoke (serial: global address)'`）；`manual-qemu-verify.ps1` 只复用既有 `lanc` + `qemu-system-x86_64.exe`，不改构建。
- **6/6 实测**（2026-12-22 18:0x，本机 QEMU 9.2.94、`lanc` mtime 13:12:11）：`uart` `BLM`、`asm` `BLASM`、`cap_mmio` `BLBV`、`interrupt` `BLSOD`、`user_uart` `BLGUTPKUTPK`（含 `UT`×2/`P`×2/`K`×2 + 顺序 + 存活）、`new_flow` `BLM`；脚本 exit 0。
- 脚本只读：临时目录构建（`%TEMP%\man-manual-qemu-*`，运行后清理）；不写仓库源码；不跑 cargo/check/网络；`-OutDir` 只写证据 JSON。
- 既有 `check.ps1` 已有 blocking docs step（mainline 已接）；本项是同一模式的自然扩展。

## 3. 最小接入（建议）

### 3.1 `scripts/check.ps1`（建议步骤；未改）

```powershell
# 在 Step 'docs contracts + manual examples (GL-05/07)' 之后、QEMU boot smoke 之前
# GL-05：QEMU 示例（UART/asm/Cap/中断/ring3 驱动）+ lanc new 流程；需 QEMU（Windows oracle 已装）
Step 'manual QEMU examples + lanc new flow (GL-05)' {
    powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'manual-qemu-verify.ps1') -FailOnBlocked
}
```

- 说明：`check.ps1` 为 ASCII-only；本行 ASCII；`-FailOnBlocked` 确保无 QEMU 时失败而不是 exit 2 被忽略。若希望先观察：先不 `-FailOnBlocked` 或 `Step` 内 `Write-Host` 警告不失败（**不推荐长期**）。
- 建议同时加 `-OutDir docs\l9.5 -Label gl-05-qemu-verify-2026-12-22` 以产出证据 JSON（CI 中写工作区仅作 artifact；不提交）。

### 3.2 `.github/workflows/ci.yml`（Windows `test` job；未改）

```yaml
      - name: Manual QEMU examples + lanc new flow (GL-05)
        if: runner.os == 'Windows'
        shell: pwsh
        run: |
          powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-qemu-verify.ps1 -FailOnBlocked -OutDir docs\l9.5 -Label gl-05-qemu-verify-2026-12-22

      - name: Upload QEMU examples evidence artifact
        if: runner.os == 'Windows'
        uses: actions/upload-artifact@v4
        with:
          name: gl-05-qemu-verify
          path: docs/l9.5/gl-05-qemu-verify-2026-12-22.json
          if-no-files-found: error
```

- 放置：`Docs contracts + manual examples (GL-05/07)` 之后、`Smoke` 之前或之后均可；**串行**，不要与 `QEMU boot smoke`/H1 并行（QEMU 计时敏感；`check.ps1` 本身串行；ci.yml 各 step 串行）。
- 可选：与 `contract-bi -CheckOnly -StrictBi`（BI 已 0 fail/0 warn）一起作为“第二批 docs 证据”；`contract-ci.ps1` 已含 BI 非阻塞/`-StrictBi`。
- `if-no-files-found: error`：脚本失败时 job 已失败；若脚本成功但未写 JSON，应显式失败（避免空 artifact）。

## 4. 成本/时长（本机实测，6/6）

| 项 | 耗时 |
|---|---:|
| 构建（6 次：5 示例 + new_flow 项目） | ~2.5s（0.36–0.54s/次） |
| QEMU 启动等待（5+5+5+6+7+5 秒，固定窗口） | 33s |
| new_flow（`lanc new` + build + QEMU） | ~5.5s（含在构建/启动内） |
| 脚本/进程/收尾 | ~8–10s |
| **合计** | **≈45s**（本机；CI 约 40–60s） |

- 当前门（B4-R3/B4-R4）912–996s；+45s ≈ +5%；若担心时间：① 只跑 `-Only uart`/`cap_mmio`（10–15s）作为冒烟、全量放 nightly；② 或先非阻塞观察；**建议**先全量 blocking 1–2 次，若 flake/时长超预期再拆。**不要静默跳过**。
- 启动窗口固定（5–7s）；`alive` 断言只对 `cap_mmio`/`interrupt`/`user_uart`/`new_flow` 要求（与现有 QEMU 测试一致）；`uart`/`asm` 仅串口断言。

## 5. Linux / 干净环境 / 真机（不在本提案第一批）

- **Windows job**：QEMU 已装，第一批可接。
- **`linux-full` job**（B4-R4 新增，观察期）：已装 QEMU/OVMF；但 `manual-qemu-verify.ps1` 是 PowerShell + 需要构建 `lanc`（`cargo test` 后已有 `target/debug/lanc`）；Linux 上 QEMU x86_64 需 `qemu-system-x86_64` + BIOS/OVMF（`-kernel` 方式一般不需要 OVMF；但需确认）；建议**第二批/观察稳定后**再加，且先 `-FailOnBlocked` 观察；**不在第一版塞入**。
- **干净 Windows VM / Linux 宿主原生 / 真机/UEFI / arm64 / Fedora / 离线 / 回滚**：仍 ENV_BLOCKED（R-05）；本提案不改变。QEMU 结果不等于这些环境。
- **QEMU 版本差异**：本机 9.2.94；CI Windows QEMU 版本可能不同（choco/安装包）；COM1 0x3F8/`-kernel` 行为应稳定；首次接入建议观察一次实际串口日志（artifact/step log）；若异常按“QEMU/环境差异”排查，不要改示例断言去迁就。

## 6. 风险与缓解

| 风险 | 缓解 |
|---|---|
| QEMU 启动慢/负载高导致串口未及时输出（固定 5–7s） | 与其它 QEMU/H1 串行；必要时提高 `boot_seconds`（manifest 按例配置）；失败日志含 `serial_text`；可设 1 次重试（需 Lead 决策） |
| CI QEMU 不在 `C:\Program Files\qemu`/PATH | 脚本已查 PATH + 两处标准路径；CI 安装步骤应确保 PATH 或标准路径；`-Qemu` 可显式指定；`-FailOnBlocked` 保证不静默 |
| `lanc new`/build 写 `%TEMP%` 权限/路径 | 已在本机验证；脚本用 `$env:TEMP`；CI runner 正常；失败日志含输出 |
| 把 QEMU 当“真机/干净 VM”证据 | 本提案/脚本/证据/教程/README 均写明 QEMU 目标机≠真机/干净 VM/Linux；不据此宣称 GL-05 关闭 |
| 拉长门时间 | 实测 +45s（~5%）；可按 §4 降级为 `-Only`/nightly；先 1–2 次观察 |
| 未接 CI 的 `contract-bi`/其他 | BI 已 0/0；`contract-ci -StrictBi` 可选；本提案只加 QEMU；其余按 Lead 排期 |

## 7. 需要 Lead/主线做的

1. 批准并改 `scripts/check.ps1` + `.github/workflows/ci.yml`（owner 主线；建议 blocking；与现有 docs step 串行）。
2. 决定是否先观察（非阻塞/仅 `-Only uart`）再转 blocking；决定是否给 `new_flow`（`lanc new`）单独开关（`-SkipNewFlow` 已有）。
3. Linux full/arm64/真机/干净 VM 仍按环境决定（verify-release + 主线；R-05/第二批）；本提案不覆盖。
4. 可选：把 `contract-bi -CheckOnly -StrictBi`（已 0 fail/0 warn）一起接 CI；BI 单一源仍按只读对照+人工维护。
5. 评审 `gl-05-qemu-verify-2026-12-22` 证据与示例来源（`interrupt.man`←`tests/isr_shared.rs`、`user_uart.man`←`tests/fixtures/uart_driver.man`；夹具为准）。

## 8. 不宣称 / 边界（2026-12-22 历史；落地见 §11）

- **未改 CI/check.ps1**（2026-12-22 当时）；本提案当时未落地；`QEMU 6/6` 仅本机目标机实测（`git_head=afbceb14`；`lanc` mtime 13:12:11；QEMU 9.2.94）。**2026-12-23 九期：B5-R1 已落地 Stage 2 blocking，见 §11；当前 QEMU 8/8 已由主线条目验证。**
- 不宣称 GL-05 关闭、Gate-L 通过、1.0 完成/发布、QEMU=真机/干净 VM/Linux；不把 QEMU 示例当“只读文档能写代码”达标证据。
- 证据/成本以 `gl-05-qemu-verify-2026-12-22.json` 与当次运行日志为准；本文件不手写“CI 已通过”。

## 9. 复现（本机）

```powershell
# 全量 6/6（≈45s；不跑 cargo/check）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-qemu-verify.ps1 -FailOnBlocked -OutDir docs\l9.5 -Label gl-05-qemu-verify-2026-12-22
# 只跑示例（不跑 new flow）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-qemu-verify.ps1 -SkipNewFlow
# 单例
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-qemu-verify.ps1 -Only interrupt -BootSeconds 6
```

## 10. 跟进（2026-12-22 18:1x；Lead 原则批准；**历史记录，落地见 §11**）

**Lead 决定（2026-12-22 晚）**：① **原则批准** QEMU 示例进 Windows CI/`check.ps1`（`manual-qemu-verify.ps1 -FailOnBlocked`；**先观察/一轮绿后再转 blocking**；owner 主线；docs-delivery 不改 CI/check.ps1）；② `contract-bi -StrictBi` 可选；③ Linux/真机/干净 VM 仍 ENV_BLOCKED/第二批。

**当前状态（本线核对，18:1x；七期 18:5x 复核仍同）**
- `scripts/check.ps1` / `.github/workflows/ci.yml` **尚未包含** `manual-qemu-verify`（18:58 复核 grep 仍无命中；R-06 第一批仍为 `contract-all`/`manual-verify`/`manual-tutorial-check` + `contract-bi`）；主线尚未接入本项；B4-R6/F-03 恢复中，QEMU CI Stage 1 仍**待主线**。
- 七期状态：本线**不改 CI/check.ps1**；已把 Stage 1/Stage 2 精确 diff、观察判据、回滚、成本（8/8 ≈55–60s）写入本文件 §10；请主线在 B4-R6 或下一轮安排 Stage 1（`ci.yml` Windows step `continue-on-error: true` + artifact；一轮绿后转 blocking/`check.ps1`）。若主线希望直接以 blocking 接入，也可（本机 8/8 已绿、QEMU 9.2.94；建议至少观察 1 轮）；观察轮后把结论回填到本文件/证据。
- `manual-qemu-verify.ps1` 当前 8/8（含 PIT/PIC、嵌套、ring3 驱动+`#[naked]`、`lanc new`）；`manual-fragments-*` 不进 CI（片段为文档检查，非门禁）；`contract-bi -StrictBi` 可选（BI 0/0）。
- **八期复核（19:03）**：`check.ps1`/`ci.yml` 仍无 `manual-qemu`；HANDOFF 主线下一轮列“**QEMU CI Stage1（观察）**”；本线不改 CI；请求主线按 §10 Stage 1 落地（观察一轮 + artifact；仍 `-FailOnBlocked`）后转 Stage 2 blocking；观察结论回填本文件/`gl-05-qemu-verify-*`。另：GL-05 片段逐例（33：22+1+1+9）与教程 19/19 已完成但**不建议进 CI 门禁**（文档检查）；`manual-verify`/`manual-tutorial-check` 已在第一批。
- 本线脚本已扩到 **8/8**（7 示例 + `new_flow`；新增 `timer_irq`→`BLSACNRD`、`nested_irq`→`BLIOD`；`user_uart` 覆盖 `#[naked]`；`-FailOnBlocked`/`-SkipNewFlow`/`-Only` 可用）；成本由 ≈45s 更新为 **≈55–60s**（boot 45s + build ~3s + new_flow ~5.5s + 收尾；当前门 912–996s → +~6%）。
- 示例来源/边界不变：`interrupt.man`←`tests/isr_shared.rs`、`timer_irq.man`/`nested_irq.man`←`tests/isr_async.rs`、`user_uart.man`←`tests/fixtures/uart_driver.man`；**QEMU 仅 x86_64 目标机**，夹具为准。

**建议两阶段落地（精确 diff；未改 CI/check.ps1）**

阶段 1（观察一轮；`ci.yml` Windows job，不阻塞 job）：
```yaml
      - name: Manual QEMU examples + lanc new flow (GL-05) [observe]
        if: runner.os == 'Windows'
        continue-on-error: true          # 第一轮观察；失败可见但不阻塞 job
        shell: pwsh
        run: |
          powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-qemu-verify.ps1 -FailOnBlocked -OutDir docs\l9.5 -Label gl-05-qemu-verify-2026-12-22

      - name: Upload QEMU examples evidence artifact
        if: runner.os == 'Windows'
        uses: actions/upload-artifact@v4
        with:
          name: gl-05-qemu-verify
          path: docs/l9.5/gl-05-qemu-verify-2026-12-22.json
          if-no-files-found: warn
```
- 观察判据：step 结论为 success（artifact `summary.passed=8, failed=0, new_flow=PASS`）；若失败，看 step log 的 `serial=`/`err=` 与 artifact（serial 文本已记录）。
- 仍用 `-FailOnBlocked`：无 QEMU/lanc 时 step 失败（可见），只是 `continue-on-error` 不阻塞 job；**不可**改成 exit 2 被忽略。

阶段 2（一轮绿后转 blocking；`check.ps1` + 保留 `ci.yml` step）：
```powershell
# scripts/check.ps1：Step 'docs contracts + manual examples (GL-05/07)' 之后、QEMU boot smoke 之前（串行）
Step 'manual QEMU examples + lanc new flow (GL-05)' {
    powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'manual-qemu-verify.ps1') -FailOnBlocked
}
```
```yaml
      - name: Manual QEMU examples + lanc new flow (GL-05)
        if: runner.os == 'Windows'
        shell: pwsh
        run: |
          powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-qemu-verify.ps1 -FailOnBlocked -OutDir docs\l9.5 -Label gl-05-qemu-verify-2026-12-22
      - name: Upload QEMU examples evidence artifact
        if: runner.os == 'Windows'
        uses: actions/upload-artifact@v4
        with:
          name: gl-05-qemu-verify
          path: docs/l9.5/gl-05-qemu-verify-2026-12-22.json
          if-no-files-found: error
```
- 观察轮数：建议 1 轮 Windows CI 绿（或 Lead 指定 1–2 轮）；之后去掉 `continue-on-error` 并把 Step 放进 `check.ps1`（blocking）；CI 与本地门同脚本。
- 回滚：删 `ci.yml` 两 step（+ `check.ps1` Step）；无核心/状态改动；脚本独立。
- 若门时长压力：先 `-Only uart`（约 8–10s）作为 smoke、全量放 nightly；或暂时 `-SkipNewFlow`（省 ~11s）；**不要静默跳过**（`-FailOnBlocked`）。
- Linux full：`linux-full` 观察期已装 QEMU/OVMF；待 Windows 稳定后评估在 Ubuntu 加 `qemu-system-x86_64` + `pwsh` 跑同一脚本（第二批；`-FailOnBlocked`；先 `continue-on-error`）；不改变“QEMU≠真机/干净 VM”。
- 需主线/Lead：按上表落地（或告知希望我提供 patch 文本给主线）；在 HANDOFF M 项记录“QEMU CI 接入：阶段 1 观察/阶段 2 blocking”；观察轮结果回填本文件/证据。

> 本节为跟进建议（2026-12-22 历史）；**当时未改 CI/check.ps1**；8/8 仅本机 QEMU 目标机实测（`gl-05-qemu-verify-2026-12-22.*`）；**落地结果见 §11**（B5-R1 已接）。

## 11. 已落地（Stage 2 blocking；主线 B5-R1；2026-12-23 九期回填）

> 结论：**QEMU 示例 + `lanc new` 流程已进 Windows CI 与本地全量门（blocking）**；本线未改 CI/`check.ps1`（owner 主线），仅回填状态/证据；**8/8 仅 QEMU x86_64 目标机**，非真机/干净 VM/Linux。

| 项 | 落地内容 | 证据 |
|---|---|---|
| `ci.yml` | `Manual QEMU examples + lanc new flow (GL-05)`（Windows job；**无 `continue-on-error`**；`-FailOnBlocked -OutDir docs\l9.5 -Label gl-05-qemu-verify-2026-12-22`）+ `Upload QEMU examples evidence artifact`（`if-no-files-found: error`；artifact `gl-05-qemu-verify`）；注释记录 Stage 1→Stage 2 与回滚 | `.github/workflows/ci.yml` L210-227 |
| `check.ps1` | 新增阻塞 `Step 'manual QEMU examples + lanc new flow (GL-05)'`（docs contracts Step 之后、QEMU boot smoke 之前；与 CI 同脚本/同参数；`-FailOnBlocked`） | `scripts/check.ps1` L67-68 |
| Stage 1 观察 | CI run `51066915785`（head `3b28db3e`）：QEMU step success + artifact `gl-05-qemu-verify` 1,841 B；四 job success | `docs/l9.5/qemu-ci-stage1-2026-12-22.md` §1 |
| Stage 2 CI 实跑 | CI run `51082097182`（head `8e24c6b7`；B5-R1）：completed/success；Windows QEMU step `completed/success`（blocking）；artifact 上传 success（`gl-05-qemu-verify` 1,841 B）；四 job 全 success | `qemu-ci-stage1-2026-12-22.md` §3 |
| 全量门（含新 Step） | 2026-12-22 22:07:57–22:25:50（1072.6s；exit 0；1749/0/6/146；QEMU 8/8；`QUALITY GATE PASSED`；门刷新 `gl-05-qemu-verify-2026-12-22.json`，`git_head=f0c1d330`）；B5-R24 门 1771/0/6/146/1163.8s + QEMU 8/8 | `qemu-ci-stage1-2026-12-22.md` §3；`HANDOFF.md` |
| 回滚 | 删 `ci.yml` 两步 + `check.ps1` Step；无核心/状态/脚本契约改动 | `qemu-ci-stage1-2026-12-22.md` §3 |
| 成本 | 8/8 ≈55–60s（门 1072.6s → 约 +5–6%）；B5-R24 门 1163.8s 含 QEMU 8/8 | 同上 |

- **R-05/F-04 口径（2026-12-23 同步）**：**F-04 = CLOSED_WITH_LIMITATIONS（非全过）**——clean Win11/clean Linux VM/Fedora 43/Rocky 10 已由 verify 线跑安装/FI；**真机/arm64/物理/UEFI/air-gap 仍 ENV_BLOCKED**；**QEMU ≠ 干净 VM**；**GL-05 教程/示例在干净 VM 的实跑仍未做**（R-05 剩余）；**29 FI = 22/7/0/0（verify `c0979857` 归并；非 29/29）（E01 EXECUTED/E02 PARTIAL；C03 已执行；非 29/29；P10 定稿时 16/11/2/0）**；C+2 含 install.sh 缺陷 → 不可 release-ready/C+3/E4 已构建+verify（clean VM 19/19；P11 已出（`b831db43`）；IR-36 已还原（D118）；P12：IR-36/37→CLOSED_BY_REVIEW；IR-38/IR-35 OPEN；D121–D126 发布/上传冻结（不向 GitHub Release/dev-latest/pre-release/Assets 上传；内部包仅本地；其他 GitHub 正常；release.yml 已停 `56b9f52b`）；D127 IR-38 跨平台复现（仍 OPEN/P14 建议）；C+3 已冻结为候选（D119）；非 release-ready/未发布/当前不建议发布）；不写 F-04 全过/C+2 release-ready。
- **IR-13**：independent P8 终审/P10 定稿 **CLOSED_BY_REVIEW**（HTML 307,605/`c32f8156…` 未变）；本线不自行关闭。
- **D112/D113**：Pure 默认应用/桌面外壳为 1.0 设计稿未实现（`docs/manual/16-*.md`）；与 QEMU/GL-05 无关；不写已实现。
- **本线未改**：`crates/**`、`scripts/check.ps1`、`.github/**`、`status/**`、共享/规划/19/Pure/BOMB；只改 docs/manual、docs/l7/dogfood-*、docs/l9.5/gl-05/06/07/parallel-docs-*、dogfood/README。
