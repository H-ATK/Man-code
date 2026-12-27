# task-124：`contract-bi -CheckOnly` 进 `scripts/check.ps1` + `.github/workflows/ci.yml`（D369）— 已实现并经本地 + 全量 CI 验证

> 角色：verify-release（task-124；D369 Lead 批准）。**范围**：仅 CI/脚本/证据；**未改**语言/核心/教程/HTML/设计文档 18/03；**不关闭 GL-07**；**不宣称 Gate-L/1.0**；不代签/不预判 v57；P0 不 waiver；IR-83 OPEN；B10 非 B9。
> **成本（D367）**：Man-code 公开仓标准 runner 免费、预算 $0、无支付方式；本次改动仅在既有 Windows test job 增加约 2s step，无新 job/付费 runner；**预计与实际均为 $0，无任何付费动作**；如出现付费需求即停报（未触发）。全量 CI 走既有 4-job（不 skip），标准 runner 分钟：windows 14m05s + linux-full 8m19s + ubuntu 0m44s + arm 0m43s。

## 1. 改动（代码提交 `b8fed8d6`；父 `c4c2f4ad`；已 push 且在全量 CI 通过）

| 文件 | SHA-256 | 改动 |
|---|---|---|
| `scripts/check.ps1` | `de925b1d4ebf7e34ca3384949cbe83d7e8dd5f1fdde13978f6699afec69e353b` | Step `docs contracts + manual examples (GL-05/07)` 在 `contract-all -CheckOnly` 之后新增 `powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'contract-bi.ps1') -CheckOnly`；失败码并入 `$code`（fail-only：warn/info 不失败）；注释改为四步/BI blocking 依据（R-11/BI-30 已处理：B4/task-118、B6 `de8c5a45`；基线 0 fail/0 warn/2 info）。**Step 名与原有三步不变；BOM 保留（PS5.1 parse OK）**。 |
| `.github/workflows/ci.yml` | `72d7335e2fc9778fcefa0ed24b0b50c3ae586716b5c0acbdbf22b5a6cc4db47f` | Windows `test` job 的 `Docs contracts + manual examples (GL-05/07)` step 同步新增 `powershell ... scripts\contract-bi.ps1 -CheckOnly` + 失败码聚合（与 `check.ps1` 同脚本/同参数/同顺序）；注释更新四步与成本（D367）。**无新 job；`linux-full` 与其他 job 不变**。 |

- 改动量：2 文件，+15/−5（`check.ps1` +8/−3；`ci.yml` +7/−2）。**未改**：`contract-bi.ps1`/`contract-ci.ps1`/`contract-all.ps1`/manual 脚本、`check.cmd`、crates、教程/HTML、18/03、`release.yml`、其他 CI job。
- 全量 CI 由该代码/CI 提交触发（**未 skip**）；证据 docs 提交为 docs-only（`[skip ci]`，D363）。

## 2. CI 验证（run `52097317089`，head `b8fed8d6`，att1，**success 4/4**）

| job | 结果 | 时间（UTC） |
|---|---|---|
| `test (windows-latest)` | **success** | 10:49:30–11:03:35（14m05s）；step 13 `Docs contracts + manual examples (GL-05/07)` **success** |
| `linux-full (ubuntu; full workspace v1)` | success | 10:49:33–10:57:52（8m19s） |
| `test (ubuntu-latest)` | success | 10:49:34–10:50:18（0m44s） |
| `test (ubuntu-24.04-arm)` | success | 10:49:32–10:50:15（0m43s） |

- **Windows job 日志实证（独立拉取并 grep）**：命令列表含 `scripts\contract-bi.ps1 -CheckOnly`；输出 `== contract-bi (R-04 / GL-07) ==` → **`RESULT: 0 fail, 0 warn, 2 info -> PASS`**；同 step `contract-all` 0 fail/1 warn/4 info PASS（warn=R-03 termcheck，R-13/task-125 已单独修复）；`manual-verify`/`manual-tutorial-check` 均运行并 PASS；step/job success。
- 失败记录：无失败 attempts（att1 即绿）；未伪造/未删记录。

## 3. 本地验证

- 基线：`contract-bi -CheckOnly` → **0 fail/0 warn/2 info PASS**（1.6s）；`ci.yml` PyYAML 解析 OK（jobs: test, linux-full）；`check.ps1` PS5.1 parser OK（UTF-8 BOM 保留）。
- 四步本地模拟（B10 构建）：`contract-all` rc0（0 fail/1 warn/5 info；9.7s）、`contract-bi` rc0（0/0/2；1.6s）、`manual-verify` rc0（34 pass；31.6s）、`manual-tutorial-check` rc0（7.9s）——全通过。**注**：首次 manual 两步运行时 `target/debug/lanc.exe` 正被 B10 并发重建而瞬时缺失（setup error rc=2），重建完成后重跑通过；非代码/CI 缺陷，CI 已独立验证。
- 报告时 `git diff b8fed8d6 -- scripts/check.ps1 .github/workflows/ci.yml` 为空（工作区与提交一致）。

## 4. 残余 / 边界（不写成已解决）

1. **GL-07 未关闭**（task-124 只做 BI 进 CI）：R-03 已由 B10-R13 `d145d184`（task-125，待 Lead 验收）；**R-04 BI 单一源/生成化**、证据复跑、独立复核/verify 仍待；B6 0/3 可签核不变；**不关 GL-07、不宣称 Gate-L/1.0**。
2. **BI 2 INFO**：`source-missing` 9 名（`Arc, Cell, CStr, c-str, fmt::write, log, MaybeUninit, Rc, RefCell`，planned/未实现/提取缺口）与 `source_only_functions`；`contract-bi` 为 **fail-only**（warn/info 不失败），当前 blocking 仅对 FAIL 生效。
3. `linux-full` 仍不跑 contract 步骤（原设计；contract 组在 Windows test job）；如需 Linux 侧 BI 需装 pwsh + 增加 runner 时间，本轮不做。
4. `contract-ci.ps1`（提案工件）注释仍称 BI 默认非阻塞（`-StrictBi`）；`check.ps1`/CI 现为 FAIL 阻塞——可另行对齐/清理（本轮未改，保持最小范围）。
5. `docs/l9.5/gl-05-06-07-closure-readiness-matrix-2026-12-27.md` 的“CI 已接 contract-all”可由 docs/Lead 补记 BI 已接；非本线文件，未改。
6. 该 CI run 在 B10-R11–R13 之前（非 B9；不混入 B9 clean）；B10 后续 CI 另计。

## 5. 证据

- 代码提交 `b8fed8d6`（2 文件；全量 CI 绿）；本报告 + `verify-task-124-contract-bi-ci-2026-12-27.json`。
- 归档 `Man大文件\task-124-contract-bi-ci-2026-12-27\`：`commit-b8fed8d6.diff`、`win-job-161089891153.log`（全 75KB）、`win-log-bi-excerpt.txt`、`run-52097317089.json`、`jobs-52097317089.json`、`baseline-contract-bi-checkonly.txt`、`local-step-validation.log`、`SHA256SUMS`。
- 复现：`powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-bi.ps1 -CheckOnly`（应 0 fail/0 warn/2 info → exit 0）；CI 侧看 `test (windows-latest)` 的 `Docs contracts + manual examples (GL-05/07)` step 日志。
