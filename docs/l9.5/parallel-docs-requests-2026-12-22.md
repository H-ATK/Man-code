# 并行 AI-1 `docs-delivery` 请求清单（2026-12-22）

> 用途：GL-05/06/07 + COMMON-01 首期发现的、**不在我写范围**或需 Lead/主线/CI/环境决定的事项。
> 原则：不自行修改 `crates/**`、`status/**`、共享规则/规划、`设计文档/**`、`.github/**`、主线 WIP；本文件只提请求 + 证据 + 建议。
> 关联：`docs/l9.5/gl-05-06-07-common-01-plan-2026-12-22.md`、`gl-07-contract-review-2026-12-22.md`、`common-01-evidence-2026-12-22.md`。

## 摘要（按优先级；2026-12-22 二期更新）

| ID | 请求 | 归属 | 状态（二期） |
|---|---|---|---|
| R-01 | 修 18 章属性/CLI 表（Lead 特批我改 18 + Lead 评审） | Lead | ✅ **已改**：18 §5/§8/§9/§10/§11 + §4.5；`contract-all -CheckOnly` **0 fail**；待 Lead 评审 diff 后合并 |
| R-02 | 28 个“18 多出”诊断码分诊 | Lead/主线 | ✅ **已分诊**：写入 18 §4.5（10 前缀/11 工具级/1 运行期/6 规划·占位）；不改 `codes::ALL` |
| R-03 | `termcheck` 是否补进 `--help`（或明确“内部探针、不进契约”） | 主线/Lead | ⬜ 未决（`contract-cli` 仅 warn；不影响 `-CheckOnly` 0 fail） |
| R-04 | BI-01..32 单一源（契约化） | 主线/Lead | ✅ **清零**：Lead 修 18 §1 25→32；本线补 18 §7 的 6 个 `user_*` 索引（2026-12-22 四期）→ `contract-bi` **0 fail / 0 warn / 3 info（PASS）**；BI 单一源按“只读对照 + 人工维护 03/18” |
| R-05 | QEMU/干净 Windows VM/Linux 宿主验证窗口 | Lead/环境 | 🟡 **QEMU 示例/脚本已写入工作树、未运行**（门占用 + 14:00 暂停）；本机 QEMU `C:\Program Files\qemu` 可用；干净 VM/Linux/真机仍 ENV_BLOCKED（14:00 停点，晚间验证） |
| R-06 | `check.ps1`/CI 接入 `contract-all -CheckOnly`、`manual-verify`、`manual-tutorial-check`、`contract-bi` | 主线/Lead | 🟡 **提案 + `scripts/contract-ci.ps1` 已备**（不改 check.ps1/.github）；`contract-all -CheckOnly` 0 fail；BI 已 0 fail/0 warn（可开 `-StrictBi`）；主线正在落地（R06 CI）；见 `ci-integration-proposal-2026-12-22.md` |
| R-07 | COMMON-01-1 “最终 MIT” vs D92 `MITNC-1.0` | Lead/用户 | ✅ **Lead 已处理**：三环 COMMON-01-1 改为 MITNC-1.0/source-available；common-01 evidence 已同步；发布前最终确认 |
| R-08 | 旧状态对齐：`设计文档/README.md` + `docs/l7/contract-generation-plan.md` | docs-delivery（Lead 授权） | ✅ **本线已改**（2026-12-22 三期；仅这两文件；Lead 评审 diff）；其他 Lead 文档旧标签仍列请求 |
| R-09 | GL-08 host std 排期（文件/进程/stdio） | 主线/Lead | ⬜ 未决（GL-06 D1/D4 仍阻塞；D0 已做） |
| R-10 | GL-06 D0 发现的语言/人体工学边界（F1–F5） | 主线/Lead | ✅ **已分诊**（见文末 §R-10：最小复现/分类/归属/建议）；不改核心；待 Lead 路由 |

## 二期结果速览（2026-12-22 下午；详见各节历史 + 新证据）

- **R-01 已落地**：仅改 `设计文档/18-附录…md`（+57/−31 行；Lead 特批 + 待评审）：§5 属性 30 行/27 项/`#[test]` 可用；§8 CLI 15 子命令/`test`/11 长选项/`termcheck` 现状/未知 flag exit 2；§4.5 extras 分诊；§9/§10/§11 同步。**`contract-all -CheckOnly`：fail 9→0**（warn=1 `termcheck`、info=5）；证据 `gl-07-contract-diff-2026-12-22.*`（`git_head=711d8f2a`）。**未改核心/CLI 源码**。
- **R-02 已分诊**：28 extras → 18 §4.5；不需改 `codes::ALL`。
- **R-07 已由 Lead 处理**：三环 COMMON-01-1 改 MITNC-1.0（D92）；`common-01-evidence-2026-12-22.md` 已同步。
- **GL-06 D0 已做**（5 模块 / 23 测试；见 `gl-06-dogfood-d0-2026-12-22.md`）；**未做 ≥5k/文件/LSP**；D0 发现见 R-10。
- **GL-05 收尾**：教程旧 `print "..."` 代码块已迁移（27→0）；19 个完整 `fn main` 代码块 `--check` 全过（`gl-05-tutorial-blocks-2026-12-22.json`）；桌面 HTML 已重建（2026-12-22 13:16，292,608 B）；QEMU/asm/Cap 未自动验证（R-05）。
- **仍待**：R-03/R-04/R-05/R-06/R-08/R-09/R-10。

## 三期结果速览（2026-12-22 傍晚；task-5；详见各节与独立文档）

- **R-08 已改（本线；Lead 授权仅两文件；待 Lead 评审）**：`设计文档/README.md`（校准日 2026-12-22；D103 指针；诊断码 102；参考手册/GL-05 现状；CLI/未知 flag；CI/安装；GL-06 D0；GL-07 契约；1.x 旧计数；范围/决策未改）+ `docs/l7/contract-generation-plan.md`（102、属性/CLI 0 fail、BI 1 fail 待修、CI 未接；不再写 99/未做）。其他 Lead 文档旧标签仍列 R-08。
- **R-04 BI 只读对照已落地**：`scripts/contract-bi.ps1` + `docs/l9.5/gl-07-bi-contract-2026-12-22.md/.json`；**1 fail**（18 §1 “内建名索引（25）” vs §7 32；Lead 修 18 §1 即可）+ **1 warn**（6 个 `user_*` 未列 18 §7）+ 3 info（BI-30 缺状态列；9 个规划/未实现；源码-only 函数清单）。**不改 03/18/源码**；BI 单一源仍缺。
- **R-10 F1–F5 已分诊**：最小复现/分类（GAP/设计/文档）/影响/归属见 §R-10；**不改核心**；待 Lead 路由。
- **R-06 CI 提案 + runner 已备**：`docs/l9.5/ci-integration-proposal-2026-12-22.md` + `scripts/contract-ci.ps1`（不改 `check.ps1`/`.github`）；BI 默认非阻塞，18 §1 修后 `-StrictBi`。
- **仍待**：R-03（termcheck help）、R-04 的 18 §1 修复与 BI 单一源、R-05（环境）、R-06（Lead/主线批准并改共享/CI）、R-08 其他 Lead 文档、R-09（GL-08）。

## 四期停点（2026-12-22 14:00 暂停；task-8 在途）

> 用户指示 14:00 起暂停 AI 轮次/任务、晚上恢复；Lead：在途小步做到可提交边界即停、14:00 后不再开新验证/新任务。以下为停点状态（晚间继续）。

- **已提交（可验证边界）**：
  1. **18 §7 补 6 个 `user_*` 索引**（`user_ptr_from`/`user_ptr_addr`/`user_slice_from`/`user_slice_addr`/`user_read_bytes_checked`/`user_write_bytes_checked`，与 03 §5 BI-09 一致；行数仍 32；Lead §1 25→32 已由 Lead 提交 `fd97a71b`）→ `scripts/contract-bi.ps1` 重跑：**0 fail / 0 warn / 3 info → PASS**；`gl-07-bi-contract-2026-12-22.{md,json}` 已更新（BI warn 清零）。
  2. 本文件与 `gl-05-06-07-common-01-plan` 的停点更新。
- **已写入工作树、尚未运行验证（未提交；按 14:00 停点未开新验证）**：
  - **GL-06 D0 扩展**：`dogfood/editor-core/src/selection.man`（选区/光标模型）、`search.man`（行搜索）、`command_history.man`（命令历史/前缀匹配）新模块；`file_tree.man` 加 `visible_rows`/`visible_count`/`expand_all`（+2 测试）；`lsp_msg.man` 加 `frame_typed`/`header_has`/`content_type_is_json`/`body_eq`（+2 测试）。**未跑 `lanc test`**；行数/测试数待实测（预计 8 模块、约 1,9xx 行、约 42 测试；**不得引用为已验**）。
  - **GL-05 QEMU 示例**：`docs/manual/examples/qemu/{uart,asm,cap_mmio}.man` + `examples.json`（UART `BLM`、asm `BLASM`、Cap MMIO `BLBV`；`--boot-image`/`--freestanding`）；`scripts/manual-qemu-verify.ps1`（只读构建临时镜像 + QEMU 串口断言 + JSON 证据；ENV_BLOCKED 语义）。**未运行**；QEMU 目标机 ≠ 真机/干净 VM/Linux。
- **未完成（晚间）**：D0 `lanc test` 实测与 `gl-06` 证据/README/行数；QEMU `manual-qemu-verify.ps1` 实跑与 `gl-05-qemu-verify-*` 证据；教程 §11/§14/README 更新 + HTML 重建；R-05/R-10 收尾；task-8 完成。
- **请求**：晚间恢复后给门后窗口（`lanc test` + QEMU 仅本机目标机；不抢门）；保留工作树中上述未跟踪文件，勿清；18 §7 请 Lead 评审。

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

- **现状**：BI 表在 03 §5/18 §7/教程附录 C 手写；内建名分散在 `crates/l-hir/src/{resolve,hir}.rs`/`check.rs`/`parser.rs`/`crates/l-frontend/src/ast.rs`/`crates/l-types` 等；无单一“BI 列表”。
- **三期结果（2026-12-22）**：新增只读 `scripts/contract-bi.ps1`（03 §5 ↔ 18 §7/§1 ↔ 源码内建表）；证据 `docs/l9.5/gl-07-bi-contract-2026-12-22.md/.json`。
  - **FAIL（1）**：18 §1 写“内建名索引（**25**）”，而 18 §7 为“**32 条：BI-01..BI-32**”，03/18 §7 与源码一致；**请 Lead 把 18 §1 的 25 改 32**（18 属 Lead；本轮未改）；修后 `contract-bi -CheckOnly` → 0 fail。
  - **WARN（1）**：03 的 6 个 `user_*`（`user_ptr_from`/`user_ptr_addr`/`user_slice_from`/`user_slice_addr`/`user_read_bytes_checked`/`user_write_bytes_checked`）未列 18 §7（18 是压缩索引）；可补到 18 §7 或注明“以 03 为准”。
  - **INFO（3）**：03 BI-30 行只有 4 列（缺状态列）；源码覆盖 75/84（9 个规划/未实现：`Arc/Cell/CStr/c-str/fmt::write/log/MaybeUninit/Rc/RefCell`，与 03 状态一致）；源码有 121 个内建函数名、BI 是 32 条概念索引（`vec_*`/`string_*`/`str_*`/`atomic_*`/`volatile_*`/`mmio_*` 等不在 BI 表，非 drift）。
- **四期结果（2026-12-22，14:00 停点前）**：Lead 已修 18 §1（25→32，提交 `fd97a71b`）；本线补 18 §7 的 6 个 `user_*` 函数名（仅 §7 两行：计数注 + 复合/特殊类型行；BI 行数仍 32）→ 重跑 `contract-bi`：**0 fail / 0 warn / 3 info → PASS**（`gl-07-bi-contract-2026-12-22.{md,json}` 已更新）。BI 单一源仍按“只读对照 + 人工维护 03/18”；生成化/并入 `contract-ci -StrictBi` 留 Lead/晚间决定。
- **请求**：① Lead 评审 18 §7 两行；② 是否把 `contract-bi -CheckOnly` 纳入 `contract-ci -StrictBi`/CI（当前已 0 fail/0 warn）；③ BI 单一源生成化仍待决策。

## R-05（P1）：验证环境/窗口

- **Lead 环境决定（2026-12-22，`docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`）**：本机 **QEMU 可用**（`C:\Program Files\qemu\qemu-system-*.exe`；`scripts/boot-m3.ps1` 已查该路径）→ 可继续做 QEMU 目标机/UEFI 冒烟；**无 WSL/Docker/Linux VM**（Linux 宿主全量走 GitHub Actions Linux full + 主线测试可移植性 spike）；**无外接板/真机**；干净 Windows VM/Fedora/arm64/回滚/离线等 = **ENV_BLOCKED**（不写通过）；远端服务器需扫码不可自动化。
- **本线仍需要**：① **QEMU 窗口**跑 UART/asm/Cap 教程示例（`manual-qemu-*`；门后/非主线门窗口；QEMU 路径已知）；② **干净 Windows VM + Linux 宿主**各跑一次教程/示例（GL-05 验收；Linux 可随 CI Linux full 第二批；干净 Windows VM 仍 ENV_BLOCKED）；③ COMMON-01 复现/SBOM/SHA256/安装复跑（与 AI-2/发布线合并）。
- **本轮**：未跑 QEMU/clean VM/Linux；仅在门结束后用现有 `target/debug/lanc.exe` 做宿主 `--check/--run/test/audit`（不跑 cargo/check.cmd）。
- **四期停点（14:00）**：QEMU/asm/Cap/UART 示例与自动验证脚本已写入工作树（`docs/manual/examples/qemu/{uart,asm,cap_mmio}.man` + `examples.json`、`scripts/manual-qemu-verify.ps1`）但**未运行**（门占用 + 停点；14:00 后未开新验证）；不改写“已通过”。晚间门后窗口跑本机 QEMU（仅目标机）并归档 `gl-05-qemu-verify-*`；干净 VM/Linux/真机仍 ENV_BLOCKED。
- **请求**：Lead/verify-release 给 QEMU 窗口与 Linux full 排期；保持“未跑不写通过”。

## R-06（P1）：CI/`check.ps1` 接入（**用户已批准；提案已备；仅提案，未改 CI/共享**）

- **授权/路线**：用户 2026-12-22 批准 CI 增项；Lead 路线（`env-audit-and-ci-decision-2026-12-22.md`）：**第一批** = `contract-all -CheckOnly` + `manual-verify` + `manual-tutorial-check` 进 `check.ps1`/CI（owner 主线）；第二批 = Linux full job/nightly；第三批 = 干净 runner/安装回滚/arm64。**本线只写提案 + runner，不改 `check.ps1`/`.github`**。
- **提案**：`docs/l9.5/ci-integration-proposal-2026-12-22.md`（最小第一批成本/owner/失败策略/插入点/YAML 片段/回滚/边界）；**runner**：`scripts/contract-ci.ps1`（单入口；`contract-all -CheckOnly` → `contract-bi -CheckOnly`（默认非阻塞，`-StrictBi` 阻塞）→ `manual-verify` → `manual-tutorial-check`；`-SkipRun` 仅契约；`-OutDir` 聚合 JSON）。
- **失败策略**：三项 **blocking**（失败即 job/门失败）；`contract-bi` 默认非阻塞（当前 1 fail = 18 §1 25 vs 32；Lead 修后 `-StrictBi` 转 blocking）；clang 缺失不静默通过（CI Windows job 已装 LLVM 23.1.7）。
- **放置建议**：`check.ps1` 在 `Step 'cargo test'` 之后加 1 个 Step 调 `contract-ci.ps1`；`ci.yml` Windows `test` job 在 `Conformance report` 之后加一步 + artifact 上传（JSON 证据）；**BI 不进第一批 blocking**。
- **成本（门后实测，`gl-07-ci-gate-2026-12-22.json`，`git_head=8951e5c3`）**：contracts 7.44s + BI 1.47s + manual-verify 12.61s + tutorial 4.17s ≈ **25.7s**（4 步；含 clang；不跑 cargo/QEMU/网络；冷/热与负载有波动）；远低于 `cargo test` 量级；若 CI 时长有压力，可把 `manual-verify` 放 nightly（需 Lead 决策）。
- **需 Lead/主线**：批准并改 `check.ps1`/`ci.yml`（owner 主线）；评审 `contract-ci.ps1`；修 18 §1 后开 `-StrictBi`；Linux full 第二批按环境决定排期（verify-release + 主线）。
- **注意**：`contract-cli.ps1` 依赖 `target/debug/lanc`（`cargo test` 会构建）；Linux 宿主脚本已兼容无 `.exe`，但第二批需确认 `pwsh`/clang/LLVM；`check.ps1` ASCII-only、新 `.ps1` BOM 约定。

## R-07（P1，决策）：COMMON-01-1 许可证口径

- **已解决（Lead，2026-12-22）**：`规划清单/Man三环Gate清单.md` §0.1 已把 COMMON-01-1 从“最终 MIT”改为 **MITNC-1.0 / source-available（D92；非 OSI 开源）**，并写明“10 仓 LICENSE 已一致；发布前最终确认”；同段“全部开放源码（MITNC-1.0 / source-available）”已同步。`common-01-evidence-2026-12-22.md` §0/§1/§7 已更新。
- **事实**：10 个仓库 LICENSE 已一致（SHA256 `9D9CA130…92F2BC`），内容为 MITNC-1.0。
- **剩余**：发布前最终确认（逐仓 LICENSE/依赖许可/SBOM）；无需再决策“MIT vs MITNC”（已按 D92 定）。

## R-08（P2）：旧状态/旧标签统一（Lead 授权仅两文件；**本线已改，待 Lead 评审**）

- **本线三期已改（仅这两文件；范围/决策未改）**：
  - `设计文档/README.md`：校准日 2026-12-22；D103 指针（1.0 范围按 D103，替换旧“宏/应用/服务器…非当前/可选或非目标”句）；LICENSE 10 仓已一致（D92）；诊断码 99→**102**（E 99 + W 3，以 status/diag 为准）；`Wrapping<T>` 标“规划中，未实现”；安全子集加“历史摘要”提示；Drop/并发 GL-04c 🟡 部分；平台契约 GL-08 未过；性能 GAP-13 真实负载已落地；CLI 未知 flag exit 2/未知 target 仍接受/help F-4 已修；安装/CI 实跑记录+干净 VM/Linux 未做；参考手册 → v0.2.2+14/15+19/19+26/26；新增 **GL-07/GL-06** 行；`87 码/21 内建名`→ BI-01..32/诊断码表；D1–D81→D1–D103；手册交叉引用；版本表加 2026-12-22 行。
  - `docs/l7/contract-generation-plan.md`：重写为当前状态（102、属性/关键字/CLI 0 fail、BI 1 fail 待修、extras 已分诊、CI 未接、BI 单一源仍缺、生成式对照另线、exit 清单/证据/限制）。
- **仍未改（其他 Lead/文档；列请求）**：`docs/l7/release-notes-1.0.md`、`docs/l7/acceptance-18.8.md` 历史数字（历史证据快照，建议只加日期/commit 指针或标注历史）；`设计文档/17/22/24` 状态行/`1.x` 残留按 Lead 口径（Lead 已清大部分）；`docs/l7/contract-generation-plan.md` 已由本线更新；`设计文档/README.md` 旧 `1.x` 已按 D92/D103 修正。
- **请求**：Lead 评审本线两文件 diff；其他旧标签按 Lead 节奏统一。

## R-09（P1）：GL-08 host std 排期（GL-06 解锁）

- **事实**：`docs/l9.5/gl-08-platform-contract-plan.md`：host std 最小 API（fs/process/env/thread/time/stdio）全 ⬜；`File`/`Thread` 关闭语义依赖 GL-04a/GL-11i；D1 文件 I/O 排 G8-1；D4 LSP 客户端需进程/stdio。
- **影响**：GL-06 dogfood 的 D1/D4 与“Win/Linux 跑通 LSP 闭环”被阻塞；`docs/l7/dogfood-plan.md` 已按依赖重排 D0→D5。
- **请求**：主线在 B4 后续轮次安排 GL-08（至少 G8-1/G8-2）；在此之前我们只做 D0 内存核心，不把 dogfood 标为进行中/完成。

## R-10（已分诊，P2/记录）：GL-06 D0 发现 F1–F5

> 来源：`docs/l9.5/gl-06-dogfood-d0-2026-12-22.md` §4；D0 实测（`dogfood/editor-core/src/*.man`；23 tests）；**未改核心/测试**；D0 未发现借用检查**误报**（0 例）。
> 分类：**bug**=与规范/预期不符；**GAP**=已知缺口/边界；**设计**=需决策/新能力；**文档**=现状正确但易误用/文档已修。**均非本轮阻塞**；请 Lead 决定是否登记 22 章/待修/后续 GL。

| ID | 最小复现（实测） | 实际结果 | 分类 | 影响 / 建议归属 | 本轮动作 |
|---|---|---|---|---|---|
| **F1** | `struct T { names: Vec<&str> }`（`file_tree.man`/`command.man`）；`fn make() T { let mut v: Vec<&str> = vec_new(); vec_push(v, "src"); return T(v) }` | `E-BORROW-ESCAPE`：函数不能返回引用（含结构体/枚举/容器/闭包里的引用） | **GAP**（v1 无生命周期；GAP-01/GL-04b 边界） | 工厂函数不能返回带借用字段的模型；D1 要返回/持久化树需 owned `String` 或等生命周期/GL-04b；**主线/22 章记录** | D0 测试内联构造 `T(vec_new(), ...)`；**不改** |
| **F2** | `let mut v: Vec<String> = vec_new(); vec_push(v, string_from("a")); let s: String = vec_get(v, 0usize)`（或 `v[0]`） | `E-UNSUPPORTED`：`Vec<String>` 元素非 Copy，`vec_get`/下标会复制 owned 元素 | **GAP**（GAP-03/GL-11c 边界） | 编辑器“读一行不销毁”无安全接口；D0 `take_line`/`pop`（移出）；GL-11c 可考虑只读借用/owned-string 容器 API | D0 按边界设计；**不改** |
| **F3** | `vec_push(&mut self.lines, x)`；`vec_len(&self.lines)`；`vec_get(&v, i)` | `E-TYPE-MISMATCH`：“第一个参数必须是 `Vec<T>`”/“需要 `Vec<T>`，这里是 `&Vec<…>`” | **设计/人体工学**（GL-04f/GAP-19；非安全错） | 直观 `&mut`/`&` 写法被拒；教程/`14` §14.5 已写清 place 写法；是否放宽内建接收者需决策 | 文档化；**不改** |
| **F4** | `string_push_char(s, 65 as char)` | `E-CAST-INVALID`：`i32` 不能 `as` 成 `char` | **GAP/设计**（GL-11c/GL-04f） | 动态构造字符需字面量/其他路径；D0 未依赖；低优先 | 记录；**不改** |
| **F5** | `print("@@\n")`（`@@` 单独；或 `format("@@")`） | `E-FORMAT-MISUSE`：`print`/`format` 参数必须是含 `@`（真插值）的格式字面量 | **文档/格式规范**（GL-05 已修；GL-11c 格式化后续） | 纯 `@` 文本需再加一个真插值（`@@x, n=@n`）；教程 §3.2/§2.3.4 与 `14` §14.5 已改；是否放宽“纯字面量可 print”留 GL-11c | 已修教程/示例；**不改** |

**建议路由**：F1/F2 → 主线/Lead 决定是否写入 22 章（GAP-01/03/GL-11c 备注；不改行为）；F3/F4 → GL-04f/GL-11c 输入（可选）；F5 → 已文档化，放宽与否留 GL-11c。**D0 不因此阻塞**；D1 仍需 GL-08。

## 附：本轮未触碰/未做的确认（三期更新，2026-12-22）

- **已改（授权范围内）**：
  - 二期：`设计文档/18-附录…md`（R-01，Lead 特批，已评审/合并 `7a4fc56e`）；`docs/manual/**`、`docs/l9.5/gl-05/06/07/common-01/parallel-docs-*`、`dogfood/**`、`scripts/manual-*`、`scripts/contract-*`。
  - 三期：`设计文档/README.md` + `docs/l7/contract-generation-plan.md`（R-08，Lead 授权仅两文件，待评审）；`scripts/contract-bi.ps1`、`scripts/contract-ci.ps1`；`docs/l9.5/gl-07-bi-contract-2026-12-22.*`、`ci-integration-proposal-2026-12-22.md`、`gl-07-ci-gate-2026-12-22.json`（门后生成）；`docs/l9.5/parallel-docs-requests-2026-12-22.md`。
- **未改**：`crates/**`、`status/**`、`AGENTS.md`、`HANDOFF.md`、`规划清单/**`、其他 `设计文档/**`、`.github/**`、`scripts/check.ps1`、`KNOWN_PITFALLS.md`、主线 `mainline-*`/`gap-*`、`docs/l7/acceptance-18.8.md`、AI-2 的 `gl-09/10/11d/verify-*`/`parallel-verify-*`、`docs/l9.5/env-audit-and-ci-decision-2026-12-22.md`（Lead 文件）。
- **未跑**：cargo、`scripts/check.cmd`、QEMU、clean VM、Linux 宿主全量、重建 `lanc`、SBOM/SHA256/复现构建；`lanc test`/`--check`/`--run` 仅用现有 `target/debug/lanc` 做定向验证（门后/无 gate 时）；`contract-ci` 全量仅在门后跑一次（记录见 JSON）。
- **未做**：≥5k 行 dogfood、文件 I/O/LSP stdio、COMMON-01 实际使用证据、CI 落地（仅提案 + runner；未改 check.ps1/.github）、QEMU/asm/Cap 自动验证、BI 单一源生成、18 §1 修复（Lead）。
