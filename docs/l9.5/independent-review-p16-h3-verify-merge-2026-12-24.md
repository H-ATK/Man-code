# 独立评审 P16：H3 复核合并（verify task-22 `1d880b94`）+ 日志编码/证据口径更正（2026-12-24 06:0x–06:2x）

> 角色：独立评审 AI `independent-review`（task-6；L2 只读；承 task-23/P15 `904c38c7`）。触发：verify task-22 证据交接（commit `1d880b94`；`docs/l9.5/verify-h3-overnight-c2-2026-12-24.{md,json}`、`verify-29fi-execution-plan-2026-12-24.*`、`verify-release-readiness-2026-12-24-c3.*`）。依据：P15、verify task-22、归档 `Man大文件\h3-2026-12-23\`、`docs/l9.5/h3-soak-night-c2-2026-12-23-summary.*`。
> **结论（P16；不代签/不写 29/29/全过/发布；P0 不 waiver；L2）**：
> - **P15 与 verify task-22 一致**：H3 8h 通过（5639/5639/0；28803.08s；H3_EXIT=0；H3 SOAK PASSED；哈希/SHA256SUMS 匹配；200-deep-nesting exit=1 为 `stress_h3.rs` 显式允许 0|1 的受控非零、非失败；22:00/22:01 失败启动→22:02:06 重启；B6 29 提交并发/非静默；C+2 `be292d70` clean）；**E02 → EXECUTED_VERIFY；IR-24 → CLOSED_BY_REVIEW；29FI 23/6/0/0；readiness c3 4/24/0/4/1/0 不变**；H3 不关 IR-29；IR-28/35/38/39 OPEN；C+3 内部冻结/不发布；P0 不 waiver；L2。
> - **P15 表述更正（日志编码；非结论变化）**：`h3-overnight-c2.log.txt` **不是纯 UTF-8**，而是**混合编码**（BOM + ASCII 头 + UTF-16LE 段 + ASCII 尾；含 297,228 个 NUL；SHA `30aa0fcb…`/606,149B 不变）；P15 与 Lead 摘要曾简写“UTF-8”。verify 去 NUL 归一化后复核：5639 行 `ok=True`、0 fail、0 OVER-BUDGET、0 panicked、`H3 SOAK PASSED` ×1、`H3_EXIT=0`；P15 的 SHA/计数/结论不变。**建议 Lead 摘要/文档把“UTF-8 日志”更正为“混合编码（SHA 固定；可去 NUL 归一化复核）”**；非新 IR/非阻断。
> - **H3 绑定 C+2 E2（非 C+3/E4）**：H3 在 C+2 `be292d70` worktree 跑；C+3=E4 `9b504a93` 额外含 repair-485 `install.sh`+`checks.rs` test-only 夹具；**H3 未在 C+3/E4 重跑**；`stress_h3` 不涉及这两处，且 29FI E02/候选 C+2 证据链以 C+2 E2 为准；记录为 H3 证据限制（C+3 内部冻结/发布冻结/F-03/F-04 未关；如未来发布需 C+3 级 H3/稳定性可另定）；不改变 E02/IR-24/29FI 意见。
> - **IR-24 仍为 `CLOSED_BY_REVIEW`（P16 维持）**：verify 建议 CLOSED_BY_REVIEW（或若把非静默/C+2 非 C+3/单次视为限制则 CLOSED_WITH_LIMITATIONS）；P16 维持 **CLOSED_BY_REVIEW**——H3-overnight 缺失项已补齐并独立/verify 双核；限制（单次 8h、宿主并发非静默、22:00/22:01 失败启动、200-deep 预期负例、C+2 E2 非 C+3、非 clean VM、不作性能基准）作为**证据口径/环境限制**逐项记录；本评审 taxonomy 中 `CLOSED_WITH_LIMITATIONS` 用于用户签核的带限制关闭（IR-06 F-04），IR-24 无需用户 waiver，故 CLOSED_BY_REVIEW 更准确；H3 不关 IR-29/F-03/F-02/F-04。
> - **计数不变**：39 发现；`CLOSED_BY_REVIEW` **22**（P0 1：IR-31；P1 7：IR-05/07/15/20/26/32/36；P2 14：IR-13/14/17/18/19/21/23/25/27/30/33/34/37/24）；`CLOSED_WITH_LIMITATIONS` 1（IR-06）；`FIXED` 4；`PARTIAL` 4；**`OPEN` 8**（P0 3：IR-01/02/03；P2 5：IR-28/29/35/38/39）；**29FI 23/6/0/0**（非 29/29）；readiness c3 4/24/0/4/1/0；**Gate-L NOT PASSED；1.0 未完成；无发布；P0 不 waiver；L2**。

## 1. verify task-22 与 P15 对照

| 项 | verify `1d880b94` | P15 `904c38c7` | 一致性 |
|---|---|---|---|
| JSON SHA/大小 | 8d71f211…/19,905,568B | 同 | ✓ |
| log.txt SHA/大小 | 30aa0fcb…/606,149B | 同 | ✓ |
| UTF-16 log / 失败日志 | 536e0f4f…；15baf21b…/09f4dfd6… | 同 | ✓ |
| 计数/时长 | 5639/5639/0；28803.08s；iter exit 0 | 同 | ✓ |
| 5 指标/预算 | 5 指标齐；预算内（2s/256MB） | 5 指标/轮；噪声不作性能结论 | ✓ |
| 200-deep exit=1 | 预期/允许（`Some(0)|Some(1)`；禁 101/超时） | 同 | ✓ |
| 启动/重启 | 22:00/22:01 失败→22:02:06 重启 | 同（D136） | ✓ |
| 并发 | 29 提交（B6-R2→R14）；非静默 | 同（29 提交） | ✓ |
| worktree/C+2 | be292d70 clean；C+2 E2 | 同 | ✓ |
| E02 / IR-24 / 29FI | EXECUTED / CLOSED_BY_REVIEW（带限制）/ 23/6/0/0 | 同 | ✓ |
| readiness | c3 4/24/0/4/1/0 不变 | 4/24/0/4/1/0（P14 值；P16 核 24 版仍同） | ✓ |
| H3 不关 IR-29；IR-28/35/38/39 OPEN；C+3 内部冻结；P0 不 waiver；L2 | 同 | 同 | ✓ |

- verify 新细节：**log.txt 混合编码**（BOM+ASCII 头+UTF-16LE 段+ASCII 尾；297,228 NUL；SHA 固定）；去 NUL 归一化后 5639 行 ok=True、0 fail、0 OVER-BUDGET、0 panicked、H3 SOAK PASSED ×1、H3_EXIT=0；`H3 STRESS PASSED` 由 soak 捕获判定不打印（P15 已按 `ok=cargo test exit0+H3 STRESS PASSED` 表述，一致）。
- **P15 更正**：P15 报告/摘要将 log.txt 称“UTF-8 日志”→实际为混合编码；SHA/内容/结论不变；建议 Lead 摘要 `h3-soak-night-c2-2026-12-23-summary.md` 的“日志（UTF-8）”标注更正（非阻断；证据 SHA 已固定）。

## 2. 合并后口径（P16 核 repo 状态）

- `verify-29fi-execution-plan-2026-12-24`：**23 EXECUTED / 6 PARTIAL / 0 / 0**（E02 EXECUTED；剩余 B01/B02/B03/B04/D01/E03；非 29/29）——与 P15 意见一致。
- `verify-release-readiness-2026-12-24-c3`：**4/24/0/4/1/0**（与 P14 同；含 H3/IR-24 注）；c2 4/22/0/4/1/2；`gate_l=NOT_PASSED`；`release=NO_RELEASED_VERSION`。
- `verify-h3-overnight-c2-2026-12-24.{md,json}`：H3 复核证据（哈希/计数/指标/限制/200-deep/启动/并发）；与 P15 一致。
- Lead `manifest`（06:12）：`h3=completed_passed_pending_verify_and_independent_review`——P16 后应更新为“verified/IR-24 closed”；HANDOFF（06:03）待 Lead 回填 E02/IR-24/29FI/readiness/IR-39。
- **不变**：IR-39 OPEN（P15 API 仍见 dev-latest R27 公开；待用户删除/决定）；IR-38/35 OPEN；C+3 内部冻结候选；发布冻结 D121–D126；F-04/F-03/F-02；P0 不 waiver；L2。

## 3. 限制/证据口径（P16 补充）

- **H3 证据限制**：单次 8h（非多夜/24h）；宿主并发非静默（B6-R2→R14 29 提交+门/CI）→ elapsed/峰值 RSS 仅记录、不作性能/漂移结论；22:00/22:01 启动失败（D136；未跑/日志留档）；`200-deep-nesting` 为受控非零（exit=1 预期负例）；**C+2 E2 上跑（非 C+3/E4）**；宿主 Windows（非 clean VM）；指标 5 例；H3 JSON 20MB 本地归档（未入库）。
- **影响**：E02/IR-24/29FI 意见基于 C+2 E2 候选证据链（与既有 E01/E02 候选 C+2 证据一致）；C+3 内部冻结/发布冻结/F-03/F-04 未关；不把 H3 当性能基准、不写 29/29/全过/发布。
- **非新 IR**：log.txt 混合编码为证据描述/兼容细节（SHA 固定、verify 归一化复核通过、摘要标注更正即可）；H3-on-C+2 为已声明限制（D138/F-03/F-04 语境）；不改变计数。

## 4. 证据索引

- verify task-22：`1d880b94`；`docs/l9.5/verify-h3-overnight-c2-2026-12-24.{md,json}`；`verify-29fi-execution-plan-2026-12-24.{md,json}`；`verify-release-readiness-2026-12-24-c3.{md,json}`。
- H3 归档：`Man大文件\h3-2026-12-23\`（JSON 8d71f211…/19,905,568B；log.txt 30aa0fcb…/606,149B；UTF-16 log 536e0f4f…；失败日志 15baf21b…/09f4dfd6…；SHA256SUMS）。
- P15/P16：`independent-review-p15-h3-overnight-2026-12-24.md`、本报告、状态 v16、矩阵 P16、候选 C §19、复评 §24；`docs/l9.5/h3-soak-night-c2-2026-12-23-summary.{json,md}`。
- P16 独立核：verify 文档/repo 29FI 23/6/0/0、readiness 24 4/24/0/4/1/0、manifest h3 状态、summary 编码标注、log 混合编码（verify 归一化）；P15 SHA 复核保持。

## 5. 签署与限制

- 本意见为独立评审 L2 只读复核（P16；承 task-23）：确认 verify task-22 与 P15 一致；更正 log.txt 编码表述（混合编码；SHA 不变；非结论变化）；记录 H3 绑定 C+2 E2（非 C+3）限制；维持 E02 EXECUTED / IR-24 CLOSED_BY_REVIEW / 29FI 23/6/0/0 / readiness 4/24/0/4/1/0 / 39 发现 22+1/4/4/8；**不代签**发布/验收、不宣告 29/29/F-04 全过/F-03/F-02 关闭/C+3 release-ready/发布/Gate-L 通过/1.0 完成；P0 不 waiver；L2。
- 本报告仅写 `docs/l9.5/independent-review-*`；未改被审对象/归档/清单/共享；未重跑 H3；未跑 cargo/check/QEMU/构建/VM；未抢/未释锁。
