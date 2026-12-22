# 并行 AI-1 `docs-delivery` 请求清单（2026-12-22）

> 用途：GL-05/06/07 + COMMON-01 首期发现的、**不在我写范围**或需 Lead/主线/CI/环境决定的事项。
> 原则：不自行修改 `crates/**`、`status/**`、共享规则/规划、`设计文档/**`、`.github/**`、主线 WIP；本文件只提请求 + 证据 + 建议。
> 关联：`docs/l9.5/gl-05-06-07-common-01-plan-2026-12-22.md`、`gl-07-contract-review-2026-12-22.md`、`common-01-evidence-2026-12-22.md`。

## 摘要（按优先级）

| ID | 请求 | 归属 | 阻塞什么 | 优先级 |
|---|---|---|---|---|
| R-01 | 修 18 章属性/CLI 表（或授权我改 18 + Lead 评审） | Lead | GL-07 闭环、`contract-all -CheckOnly` 转绿 | P0（最小改动即可清 9 fail） |
| R-02 | 28 个“18 多出”诊断码分诊（前缀/工具级/运行期/占位） | Lead/主线 | 诊断码“双向一致”口径 | P1 |
| R-03 | `termcheck` 是否补进 `--help`（或明确“内部探针、不进契约”） | 主线/Lead | CLI 契约 warn 关闭 | P2 |
| R-04 | BI-01..32 单一源（契约化） | 主线/Lead | GL-07 BI 自动对照；GL-05 完整清单 | P2 |
| R-05 | QEMU/干净 Windows VM/Linux 宿主验证窗口 | Lead/环境 | GL-05 UART 示例、GL-06 后续、COMMON-01 复现 | P1（GL-05 出口） |
| R-06 | `check.ps1`/CI 接入 `contract-all -CheckOnly`、`manual-verify` | 主线/Lead | GL-07 CI 校验、GL-05 回归 | P1（18 修完后） |
| R-07 | COMMON-01-1 “最终 MIT” vs D92 `MITNC-1.0` 口径统一 | Lead/用户 | COMMON-01-1 签核 | P1（决策） |
| R-08 | `docs/README`、`设计文档/README` 等旧状态/旧标签统一 | Lead | COMMON-01-5 诚实性 | P2 |
| R-09 | GL-08 host std 排期（文件/进程/stdio） | 主线/Lead | GL-06 D1/D4、GL-05 工具链场景 | P1（GL-06 解锁） |

## R-01（P0）：18 章属性/CLI 表修复（或授权我改）

- **现象**（证据：`gl-07-contract-diff-2026-12-22.md`，`-CheckOnly` exit 1）：
  - 属性：`KNOWN_ATTRS`=27，18 §5 写 25/26；表 30 行 vs 标题 31 条；`#[test]`（AT-30）标“⛔ v1 不做”，但 `test` 在 `KNOWN_ATTRS` 且 `lanc test` 实测可用（`docs/manual/examples/16-tests.man` → 2 passed）。
  - CLI：`main.rs` 派发 15 个子命令（含 `test`），18 §8.1 只列 14 个；`lanc test --help` + 主 help 中 11 个长选项未进 18（`--exact --fail-fast --file --filter --format --jobs --list --out --retry --shuffle --timeout`）。
- **候选改法**：`gl-07-contract-review-2026-12-22.md` §1.2/§2.2（已写逐条改法/候选表；A1–A5、C1–C4）。
- **请求**：Lead 直接修 `设计文档/18-附录…md`，**或**授权我改 18 的 §5/§8（只改这两节，提交后由 Lead 评审/回退）；我不单方面改。
- **验证**：修完 `contract-all -CheckOnly` → 0 fail；`gl-07-contract-diff-*` 重新生成应显示 0 fail（warn/info 可保留）。
- **注意**：不要为了消 fail 改 `KNOWN_ATTRS`/CLI 行为来迁就文档；以源码/真实 `--help` 为准改文档（`#[test]` 是已实现功能）。

## R-02（P1）：诊断码 28 个 extras 分诊

- **证据**：`gen-diag-list.ps1 -CheckOnly` → `OK: all 102 codes present in 18` + `EXTRA codes in 18 not in codes::ALL (28)`；清单见 review §3（10 前缀/11 工具级/7 运行期·规划·占位）。
- **请求**：Lead/主线确认分类；建议在 18 §4.2/§4.4 明确“工具级/运行期/不存在/占位”，并决定是否给 `gen-diag-list.ps1` 加白名单（既有脚本属共享，本轮未改）。
- **不要**：为消 extras 塞进 `codes::ALL`（会改诊断码契约，需主线/Lead 决策）。

## R-03（P2）：`termcheck` 与 `--help`

- **现象**：`termcheck` 在 `main.rs` 出厂但 `--help` 不含（18 §8.1 已标“未写 usage”）；`contract-cli.ps1` 记 warn。
- **请求**：二选一：① 主线把 `termcheck` 补进 `cli::usage_text()`（+ `checks.rs::help_lists_every_shipped_command` 列表），② 明确“内部探针，不进 help/不进契约”，我在脚本加白名单/文档注明。

## R-04（P2）：BI-01..32 单一源

- **现状**：BI 表在 18 §7/教程附录 C 手写；内建名分散在 `crates/l-hir/src/{resolve,hir}.rs`/`check.rs`/`lower.rs` 等（本轮未找到单一可 diff 的 BI 列表）；GL-07 的“生成式对照”目前覆盖诊断码/属性/关键字/CLI，未覆盖 BI。
- **请求**：主线确认是否存在/愿否提供 BI 名称的单一源（如 `const BUILTINS` 或从 `Callee` 枚举/`resolve` 映射导出）；否则第二阶段只能人工逐项核对 18 §7 与教程附录 C（可作为 GL-05 完整清单的人工证据，但非生成化）。

## R-05（P1）：验证环境/窗口

- **需要**：① QEMU 窗口跑 UART/asm/Cap 类教程示例（`manual-qemu-*`，第二阶段做）；② 干净 Windows VM + Linux 宿主各跑一次教程/示例（GL-05 验收）；③ COMMON-01 复现/SBOM/SHA256/安装复跑（与 AI-2/发布线合并）。
- **本轮**：未跑 QEMU/clean VM/Linux；仅在门结束后用现有 `target/debug/lanc.exe` 做宿主 `--check/--run/test/audit`（不跑 cargo/check.cmd）。
- **请求**：Lead 给窗口/环境；如与主线 B4-R2 冲突，优先主线。

## R-06（P1）：CI/`check.ps1` 接入（18 修完后）

- **建议步骤**（属共享脚本/CI，我未改）：
  1. `scripts/check.ps1` 的 `evidence counts` 附近加：`contract-all.ps1 -CheckOnly`（18 修完、0 fail 后再接；当前会红）；`gen-diag-list.ps1 -CheckOnly` 可保留/加入（已 0）；
  2. `manual-verify` 需要已构建 `lanc` 与 clang；建议在 `cargo test` 之后（`check.ps1` 里 `cargo test` 后、QEMU/H1 前）加 `manual-verify.ps1 -CheckOnly`（只跑宿主示例；约 30–40s）；若担心时间可放 CI 单独 job；
  3. CI `ci.yml` 加对应步骤/工件（`gl-07-contract-diff-*.json`、`gl-05-manual-verify-*.json`）——需主线/Lead 改 `.github`。
- **注意**：`contract-cli.ps1` 依赖 `target/debug/lanc`（`cargo test` 会构建）；Linux 宿主需 `lanc` 无 `.exe`（脚本已兼容 `target/debug/lanc`）；CI 若跑 Linux 需确认 `powershell`/`pwsh` 可用（workflow 现有 Windows job 最稳）。

## R-07（P1，决策）：COMMON-01-1 许可证口径

- **冲突**：`规划清单/Man三环Gate清单.md` §0.1 COMMON-01-1：“最终 MIT；发布前落地”；`AGENTS.md`/D92：**MITNC-1.0**（MIT + NO CLAUDE；`LicenseRef-MITNC-1.0`；source-available，非 OSI 开源）。
- **事实**：10 个仓库 LICENSE 已一致（SHA256 `9D9CA130…92F2BC`），内容为 MITNC-1.0。
- **请求**：Lead/用户裁决并在三环/COMMON-01 统一措辞（例如：“各仓有 LICENSE；当前按 D92 = MITNC-1.0；不称 OSI 开源”）；是否保留“最终 MIT”作为未来目标请明示。此项不阻塞代码，但阻塞 COMMON-01-1 签核。

## R-08（P2）：旧状态/旧标签统一（Lead 文档）

- **已做**（我范围内）：`docs/manual/00-零基础教程.md`（`#` 注释、`static`、`const assert`、`Wrapping<T>` 1.x 措辞、`E-FORMAT` → `E-FORMAT-MISUSE`）；`docs/manual/README.md`（本轮更新章节/现状）。
- **待 Lead**：`docs/README.md`/`设计文档/README.md` 等“手册仅 52 行骨架”等旧状态；`1.x` 标签残留（Lead 已清大部分）；`docs/l7/contract-generation-plan.md`（写 99 条/未做属性 CLI 等，可更新为当前 102 + 脚本链接）；`docs/l7/dogfood-plan.md` 我已更新；`docs/l7/release-notes-1.0.md` 等历史文档按需。
- **请求**：Lead 统一；我可在第二阶段按 Lead 指定范围更新 `docs/l7/contract-generation-plan.md` 等（不在当前写范围？`docs/l7/dogfood-*` 可写；`contract-generation-plan.md` 不在我写范围，需授权）。

## R-09（P1）：GL-08 host std 排期（GL-06 解锁）

- **事实**：`docs/l9.5/gl-08-platform-contract-plan.md`：host std 最小 API（fs/process/env/thread/time/stdio）全 ⬜；`File`/`Thread` 关闭语义依赖 GL-04a/GL-11i；D1 文件 I/O 排 G8-1；D4 LSP 客户端需进程/stdio。
- **影响**：GL-06 dogfood 的 D1/D4 与“Win/Linux 跑通 LSP 闭环”被阻塞；`docs/l7/dogfood-plan.md` 已按依赖重排 D0→D5。
- **请求**：主线在 B4 后续轮次安排 GL-08（至少 G8-1/G8-2）；在此之前我们只做 D0 内存核心，不把 dogfood 标为进行中/完成。

## 附：本轮未触碰/未做的确认

- 未改：`crates/**`、`status/**`、`AGENTS.md`、`HANDOFF.md`、`规划清单/**`、`设计文档/**`、`.github/**`、`KNOWN_PITFALLS.md`、主线 `mainline-*`/`gap-*`、`docs/l7/acceptance-18.8.md`、AI-2 的 `gl-09/10/11d/verify-*`。
- 未跑：cargo、`scripts/check.cmd`、QEMU、clean VM、Linux 宿主全量、重建 `lanc`、HTML 重建、SBOM/SHA256/复现构建。
- 未做：dogfood 代码、COMMON-01 实际使用证据、CI 接入、18 章直接修改。
