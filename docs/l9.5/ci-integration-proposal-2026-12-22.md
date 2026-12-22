# CI 增项提案：第一批（GL-05/GL-07 只读契约与手册校验）— 2026-12-22

> 角色：并行 AI-1 `docs-delivery`（task-5 / R-06）｜**仅提案，未改 `scripts/check.ps1` / `.github/workflows/*`**（共享/CI 属主线/Lead）。
> 授权：用户 2026-12-22 已批准 CI 增项；Lead 路线决定见 `docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`（第一批：`contract-all -CheckOnly`、`manual-verify`、`manual-tutorial-check`；第二批 Linux full/nightly；第三批干净 runner/安装回滚/arm64；本机无 WSL/Docker/Linux VM；QEMU 在 `C:\Program Files\qemu`）。
> 状态：**待 Lead/主线批准并落地**；本文件不改任何 CI/共享/核心文件。**Gate-L 未过；CI 增项不等于 Gate-L/GL-05/GL-07/1.0 通过。**

## 1. 提案摘要（最小第一批）

| 项 | 建议 |
|---|---|
| 范围 | ① `scripts/contract-all.ps1 -CheckOnly`（诊断码/属性/关键字/CLI 契约）；② `scripts/manual-verify.ps1`（GL-05 示例 17 正例 + 9 负例）；③ `scripts/manual-tutorial-check.ps1`（教程 19 个完整 `fn main` 块 `--check`）；可选：`scripts/contract-ci.ps1` 作为单入口 runner |
| 不包含（本轮） | `contract-bi.ps1`（当前 1 fail：18 §1“内建名索引（25）”vs §7 32；**修完再纳入**，见 §5）；QEMU/裸机/asm 类教程验证；Linux full job；nightly；安装/回滚/arm64（第二/三批，按 Lead 决策） |
| 放置 | `scripts/check.ps1`：在 `Step 'cargo test'` 之后（`lanc` 已由 cargo test 构建；clang/LLVM 已在环境）；`ci.yml`：Windows `test` job 的 `Conformance report` 之后、`Upload conformance report artifact` 附近；**artifact 上传**（JSON 证据） |
| Owner | 改 `check.ps1`/`ci.yml`：**主线**（共享/CI）；契约与手册脚本：docs-delivery（本线）；评审/批准：Lead；Linux full/环境：verify-release + 主线 |
| 失败策略 | 三个步骤均 **blocking**（失败即 job/门失败；不静默）；`contract-bi` 修 18 §1 后由 `-StrictBi` 转 blocking；`clang` 缺失时不静默通过（见 §3.3） |
| 成本（实测） | 见 §3.2（`contract-ci` 聚合；`gl-07-ci-gate-2026-12-22.json`）；预计 ≤1 分钟级，不跑 cargo/QEMU/网络 |
| 回滚 | 删除对应 `Step`/YAML step 即可；脚本独立、无核心/状态改动；不改变现有 gate 语义 |

## 2. 为什么现在可接（已具备条件）

- `contract-all -CheckOnly` 已 **0 fail**（R-01 对齐 18 后：fail=0/warn=1 `termcheck`/info=5；`warn/info` 不失败）；证据 `docs/l9.5/gl-07-contract-diff-2026-12-22.md/.json`（`git_head=711d8f2a`）。
- `manual-verify` **26/26**（`docs/l9.5/gl-05-manual-verify-2026-12-22.json`）；`manual-tutorial-check` **19/19**（`docs/l9.5/gl-05-tutorial-blocks-2026-12-22.json`）；均为只读源码/临时构建，不写仓库（`--run` 产物在 lanc 临时目录并清理）。
- 脚本已用 PS 5.1 兼容写法；含中文的 `.ps1` 均 UTF-8 BOM；`contract-ci.ps1` 为 ASCII-only 单入口。
- GL-07 出口要求“CI diff/校验”；GL-05 要求“代码块与当前 lanc 一致/教程在干净环境跑”——CI 接入补“自动回归”一环，但**不替代**干净 Windows VM/Linux 实跑与 QEMU 验证（见 §6）。

## 3. 最小第一批：详细设计

### 3.1 方案 A（推荐）：`scripts/check.ps1` 加 1 个 Step（调用 `contract-ci.ps1`）

```powershell
# scripts/check.ps1（建议插入位置：Step 'cargo test' 之后；ASCII-only 保持）
# GL-05/GL-07：只读契约 + 手册示例/教程完整块（需已构建 lanc + clang；不跑 cargo/QEMU）
Step 'docs contracts + manual examples (GL-05/07)' {
    powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'contract-ci.ps1')
}
```

- `contract-ci.ps1` 顺序执行：`contract-all -CheckOnly` → `contract-bi -CheckOnly`（**默认非阻塞**，仅当 `-StrictBi` 阻塞）→ `manual-verify` → `manual-tutorial-check`；失败返回 1；输出各步 exit/耗时/结果；`-OutDir docs\l9.5 -Label gl-07-ci-gate-2026-12-22` 写聚合 JSON（CI 可上传）。
- `check.ps1` 现有 `Step` 失败即 `QUALITY GATE FAILED`；本 Step 同样；`-SkipRun` 可跳过 manual 两步（仅当无 clang 的本地场景，CI 不应使用）。

**方案 B（无新 runner）**：在 `check.ps1` 放 3 个 `Step` 直接调三个脚本；CI 也写 3 条命令。更直白但与 `contract-ci` 顺序/BI 开关重复。

### 3.2 成本/时长（2026-12-22 实测，主机 Windows；不含 cargo/QEMU/网络）

| 步骤 | 实测耗时 | 结果 | 说明 |
|---|---:|---|---|
| `contract-all -CheckOnly` | **7.44s** | PASS（fail=0/warn=1/info=5） | 含 `lanc --help`/`test --help` 与 18 文本解析 |
| `contract-bi -CheckOnly` | **1.47s** | WARN（非阻塞；1 fail = 18 §1 25 vs 32） | 纯文本/源码解析；修 18 §1 后 `-StrictBi` |
| `manual-verify` | **12.61s** | PASS 26/26 | 16 次 `--run` + 1 次 `lanc test` + 9 次 `--check`/audit（含 clang） |
| `manual-tutorial-check` | **4.17s** | PASS 19/19 | 19 次 `--check`（无 clang） |
| **合计（4 步）** | **≈25.7s** | PASS（BI 非阻塞） | 冷/热、机器负载不同会有波动；以 JSON `steps[].elapsed` 为准 |

> 实测命令：`powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-ci.ps1 -OutDir docs\l9.5 -Label gl-07-ci-gate-2026-12-22`（2026-12-22 门后、`git_head=8951e5c3`；结果落盘 `docs/l9.5/gl-07-ci-gate-2026-12-22.json`，含逐步骤 exit/耗时/输出尾；**不手写耗时**——本轮实测约 26s，远低于 `cargo test` 量级）。
> 另：`contract-ci.ps1 -SkipRun`（仅 contracts+BI）实测 13.16s + 2.06s（B4-R2 门期间，含 `-SkipRun` 的旧读数；以最新 JSON 为准）。
> 备注：`manual-verify` 的 `--run` 每个示例都会调 clang 链接+执行；Windows CI 已有 LLVM 23.1.7（`ci.yml`），成本可控；若后续发现 CI 时长压力，可只保留 `contract-all -CheckOnly` + `manual-tutorial-check`（纯 `--check`），`manual-verify` 放 nightly/单独 job（需 Lead 决策）。

### 3.3 失败策略（建议）

1. **blocking**：`contract-all -CheckOnly`（exit 1 on fail）、`manual-verify`（任一示例失败/负例未命中错误码 → exit 1）、`manual-tutorial-check`（任一完整块 `--check` 失败 → exit 1）。理由：它们是“文档↔实现/教程↔当前编译器”回归，失败即说明文档漂移或示例失效。
2. **非 blocking（默认）→ blocking（18 修后）**：`contract-bi -CheckOnly`。当前唯一 fail 是 18 §1 的“内建名索引（25）”应为 **32**（Lead 修 18 后即 0 fail；可选再补 6 个 `user_*` 到 18 §7）。修完把 `contract-ci.ps1 -StrictBi` 或单独步骤设为 blocking。
3. **工具缺失**：`manual-verify`/`manual-tutorial-check` 需要 `lanc` + `clang`。CI Windows job 已装 LLVM 23.1.7（`ci.yml`），应正常运行；若某环境无 clang：
   - 推荐：**显式失败或显式 skip 并标注**（不得静默通过）。可选写法：`if (-not (Get-Command clang -ErrorAction SilentlyContinue)) { Write-Host '::warning:: clang missing: skip manual-verify/manual-tutorial-check'; exit 0 }` —— 但 CI 不应走该分支；本地 dev 可选。
   - `contract-all` 的 `contract-cli` 需要已构建 `lanc`：放在 `cargo test` 之后（或 `cargo build -p lanc` 之后）即可。
4. **无网络/无 QEMU/无 cargo**：本批不跑 QEMU/VM/安装；`manual-verify` 只跑宿主示例。
5. **warn/info 不失败**：`contract-all` 的 `warn=1`（`termcheck` 未进 help，R-03）与 `info=5` 不失败；脚本只对 fail 退出 1。

### 3.4 CI（`.github/workflows/ci.yml`）建议改法（Windows `test` job）

在 `Tests` 之后、`Conformance report` 附近插入（或紧随 `Conformance report`）：

```yaml
      # 用户 2026-12-22 批准 CI 增项（第一批）：GL-05/GL-07 只读契约 + 手册示例/教程完整块。
      # 不跑 cargo/QEMU/网络；需要已构建 lanc（Tests 已构建）+ LLVM/clang（本 job 已装）。
      - name: Docs contracts + manual examples (GL-05/GL-07)
        if: runner.os == 'Windows'
        shell: pwsh
        run: |
          powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-ci.ps1 -OutDir docs\l9.5 -Label gl-07-ci-gate-2026-12-22
        # 失败即 job 失败；BI 默认非阻塞（18 §1 修后改 -StrictBi）

      - name: Upload docs/contracts evidence artifacts
        if: runner.os == 'Windows'
        uses: actions/upload-artifact@v4
        with:
          name: docs-contracts-evidence
          path: |
            docs/l9.5/gl-07-ci-gate-2026-12-22.json
            docs/l9.5/gl-07-contract-diff-2026-12-22.json
            docs/l9.5/gl-05-manual-verify-2026-12-22.json
            docs/l9.5/gl-05-tutorial-blocks-2026-12-22.json
            docs/l9.5/gl-07-bi-contract-2026-12-22.json
          if-no-files-found: warn
```

> 注：上述 YAML 是**提案**，未写入 `.github/`；若走方案 B，把 `contract-ci` 换成三条脚本命令；`-OutDir` 会把 JSON 写到工作区（仅作 artifact，不提交）；若不想写工作区，可改为 `${{ runner.temp }}`（脚本 `-OutDir`/`-JsonOut` 支持绝对路径）再上传。`gl-07-bi-contract` 仅在手动/后续步骤生成时上传（`if-no-files-found: warn`）。

**CI Linux job**：本批不加入（Linux 宿主无 Windows `lanc` 二进制/LLVM 布局差异；`manual-verify` 的 `--run` 需要 clang；且 `cargo test --workspace` 现为 Windows oracle）。**第二批**：Linux full job（Ubuntu）跑 `cargo test --workspace`/smoke + 契约/手册检查（需主线测试可移植性 spike；owner 主线/verify-release；见 `env-audit-and-ci-decision`）。`contract-all` 的 `contract-cli` 已兼容 `target/debug/lanc`（无 `.exe`），但需 `pwsh`/clang 与已构建二进制；留第二批评估。

### 3.5 `check.ps1` 兼容性注意

- `scripts/check.ps1` **ASCII-only**（Windows PowerShell 5.1 读 BOM-less 按 ANSI）；新增 Step 行必须 ASCII；`contract-ci.ps1` 输出为英文/ASCII（子脚本输出可含中文，属正常）。
- 新 `.ps1` 用 UTF-8 BOM（含中文的 `contract-*`/`manual-*` 已是；`contract-ci.ps1` ASCII-only 无需 BOM）。
- `check.ps1` 的 `Step` 用 `& $script` 调用脚本块；调用 `powershell -NoProfile -ExecutionPolicy Bypass -File ...` 与现有 `evidence-counts` 风格一致。
- `cargo test` 会构建 `target/debug/lanc.exe`（`checks.rs` 等用它）；如未来调整测试结构导致未构建，可在 Step 前用 `Build lanc`（CI 已有）或把 Step 放到 `Build lanc` 之后；`check.ps1` 本地无单独 `Build lanc` 步骤（`cargo test` 负责），现顺序可行。

## 4. 需要 Lead/主线做的（本提案不自行改）

1. 批准/排期：把 `contract-ci.ps1`（或 3 个 Step）加入 `scripts/check.ps1`；把 YAML 步骤加入 `.github/workflows/ci.yml`（Windows job）；`owner=主线`；Lead 评审。
2. 修 **18 §1**“内建名索引（25）→ 32”（+可选把 6 个 `user_*` 补到 18 §7）→ `contract-bi -CheckOnly` 0 fail → 把 BI 纳入 `-StrictBi`/CI（第二批亦可）。
3. 决定 `manual-verify` 是否在任何环境跳过 clang 缺失（建议 CI 上必须跑；本地可 `-SkipRun`）。
4. Linux full job/nightly/rollback/arm64：按 `env-audit-and-ci-decision` 第二/三批（verify-release + 主线）；本文件不排期、不宣称。
5. R-03（`termcheck` help）由主线/Lead 决定后，`contract-cli` 的 warn 才可清零（不影响 `-CheckOnly` 0 fail）。

## 5. 与 R-04（BI）的顺序

- 现在：`contract-all -CheckOnly` 0 fail（可接 CI）；`contract-bi -CheckOnly` 1 fail（18 §1 25 vs 32）+ 1 warn（6 `user_*`）+ 3 info。**BI 不进第一批 blocking**；`contract-ci` 已把它标为非阻塞（`WARN`）并记录。
- Lead 修 18 §1 后：`contract-bi -CheckOnly` → 0 fail；把 `-StrictBi` 打开（或把 BI 加入 `contract-all`/CI 第二批），BI 仅剩 warn/info（不影响 0 fail）。

## 6. 不宣称 / 边界

- 本提案**未落地**：未改 `check.ps1`/`.github`；CI 尚未跑本批步骤。
- CI 通过 ≠ Gate-L/GL-05/GL-07 通过；CI Windows 通过不替代 **干净 Windows VM / Linux 宿主原生 / QEMU / 真机**（GL-05/GL-11d 仍需 R-05 环境；本机无 WSL/Docker/Linux VM；QEMU 在 `C:\Program Files\qemu`）。
- 本批只读验证；不跑 cargo/QEMU/VM/安装/网络；不改变 `scripts/check.cmd` 现有门语义（只是新增 Step）。
- 证据 JSON 的 `git_head`/耗时随运行更新；以 JSON 为准，不手写。

## 7. 复现（本机验证提案可行）

```powershell
# 单入口（等建 lanc + clang；不跑 cargo/QEMU；总耗时见 JSON）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-ci.ps1 -OutDir docs\l9.5 -Label gl-07-ci-gate-2026-12-22
# 仅契约（不需要 clang；需要 lanc）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-ci.ps1 -SkipRun
# 单独步骤
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-all.ps1 -CheckOnly
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-verify.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-tutorial-check.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-bi.ps1 -CheckOnly
```
