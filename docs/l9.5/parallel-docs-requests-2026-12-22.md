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
| R-04 | BI-01..32 单一源（契约化） | 主线/Lead | ⬜ 未决（本轮未做 BI 自动对照） |
| R-05 | QEMU/干净 Windows VM/Linux 宿主验证窗口 | Lead/环境 | ⬜ 未做（本轮未跑 QEMU/VM/Linux；教程 19 个完整块仅 `--check`） |
| R-06 | `check.ps1`/CI 接入 `contract-all -CheckOnly`、`manual-verify`、`manual-tutorial-check` | 主线/Lead | ⬜ 待接（现在 `contract-all -CheckOnly` 已可 0 fail；脚本属共享/CI，我未改） |
| R-07 | COMMON-01-1 “最终 MIT” vs D92 `MITNC-1.0` | Lead/用户 | ✅ **Lead 已处理**：三环 COMMON-01-1 改为 MITNC-1.0/source-available；common-01 evidence 已同步；发布前最终确认 |
| R-08 | `设计文档/README.md:99/159`、`docs/l7/contract-generation-plan.md` 等旧状态统一 | Lead | 🟡 我范围内已做（教程/手册 README/dogfood-plan/HTML）；`设计文档/README.md` 与 `contract-generation-plan.md` 待 Lead 改或授权 |
| R-09 | GL-08 host std 排期（文件/进程/stdio） | 主线/Lead | ⬜ 未决（GL-06 D1/D4 仍阻塞；D0 已做） |
| R-10 | GL-06 D0 发现的语言/人体工学边界（供主线/待修/22 章登记） | 主线/Lead | 🆕 见文末 §R-10（不要求本轮改核心） |

## 二期结果速览（2026-12-22 下午；详见各节历史 + 新证据）

- **R-01 已落地**：仅改 `设计文档/18-附录…md`（+57/−31 行；Lead 特批 + 待评审）：§5 属性 30 行/27 项/`#[test]` 可用；§8 CLI 15 子命令/`test`/11 长选项/`termcheck` 现状/未知 flag exit 2；§4.5 extras 分诊；§9/§10/§11 同步。**`contract-all -CheckOnly`：fail 9→0**（warn=1 `termcheck`、info=5）；证据 `gl-07-contract-diff-2026-12-22.*`（`git_head=711d8f2a`）。**未改核心/CLI 源码**。
- **R-02 已分诊**：28 extras → 18 §4.5；不需改 `codes::ALL`。
- **R-07 已由 Lead 处理**：三环 COMMON-01-1 改 MITNC-1.0（D92）；`common-01-evidence-2026-12-22.md` 已同步。
- **GL-06 D0 已做**（5 模块 / 23 测试；见 `gl-06-dogfood-d0-2026-12-22.md`）；**未做 ≥5k/文件/LSP**；D0 发现见 R-10。
- **GL-05 收尾**：教程旧 `print "..."` 代码块已迁移（27→0）；19 个完整 `fn main` 代码块 `--check` 全过（`gl-05-tutorial-blocks-2026-12-22.json`）；桌面 HTML 已重建（2026-12-22 13:16，292,608 B）；QEMU/asm/Cap 未自动验证（R-05）。
- **仍待**：R-03/R-04/R-05/R-06/R-08/R-09/R-10。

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

## R-08（P2）：旧状态/旧标签统一（Lead 文档；精确位置）

- **已做（我范围内，二期）**：`docs/manual/00-零基础教程.md`（`#` 注释、旧 `print "..."`、`static`、`const assert`、`@@`、`unsafe` 写法、`Wrapping<T>` 1.x 措辞、`E-FORMAT` → `E-FORMAT-MISUSE`、补 `#[panic_handler]`）；`docs/manual/README.md`（v0.2.2/章节/HTML 重建）；`docs/l7/dogfood-plan.md`（D0 状态）；`docs/l7/contract-generation-plan.md` **不在我写范围**，未改。
- **待 Lead（精确位置；`设计文档/**` 除 18 外不在我范围）**：
  - `设计文档/README.md:99`：`| 参考手册 | docs/manual 仅 52 行骨架（GL-05 未做） |` → 已过时（现 00 教程 v0.2.2 + 14/15 章 + examples + 脚本；01–13 仍骨架）。
  - `设计文档/README.md:159`：`手册（未完成）：…docs/manual/README.md（GL-05 骨架）` → 可更新为“v0.2.2 草稿；GL-05 未达标”。
  - `docs/l7/contract-generation-plan.md`：写“99 条”“属性/CLI/生成式/CI 未做”“状态 🟡”——现 102 条 + `scripts/contract-*` 只读对照 + 18 已对齐（R-01）；可更新为当前状态/链接（**需 Lead 授权我改或 Lead 自改**）。
  - `docs/l7/release-notes-1.0.md`、`设计文档/17/22/24` 等历史/状态行按 Lead 口径；`1.x` 标签 Lead 已清大部分。
- **请求**：Lead 统一；如授权我改 `docs/l7/contract-generation-plan.md` + `设计文档/README.md` 两处旧状态，可在下一轮一并处理（不改其他设计文档）。

## R-09（P1）：GL-08 host std 排期（GL-06 解锁）

- **事实**：`docs/l9.5/gl-08-platform-contract-plan.md`：host std 最小 API（fs/process/env/thread/time/stdio）全 ⬜；`File`/`Thread` 关闭语义依赖 GL-04a/GL-11i；D1 文件 I/O 排 G8-1；D4 LSP 客户端需进程/stdio。
- **影响**：GL-06 dogfood 的 D1/D4 与“Win/Linux 跑通 LSP 闭环”被阻塞；`docs/l7/dogfood-plan.md` 已按依赖重排 D0→D5。
- **请求**：主线在 B4 后续轮次安排 GL-08（至少 G8-1/G8-2）；在此之前我们只做 D0 内存核心，不把 dogfood 标为进行中/完成。

## R-10（新，P2/记录）：GL-06 D0 发现的语言/人体工学边界

D0 用当前语言写 5 个内存模块时遇到（不是本轮要改核心；请 Lead 决定是否登记到 22 章/待修或作为 GL-04b/GL-11c 输入）：

| # | 现象（最小复现/证据） | 影响 | 建议归类 |
|---|---|---|---|
| D0-F1 | 含 `&str` 字段的结构体**不能从函数返回**：`fn file_tree_new() FileTree` → `E-BORROW-ESCAPE`（v1 无生命周期）；`command_table_new` 同。测试改为内联构造 `FileTree(vec_new(), ...)` | 构造器/工厂函数无法返回带借用字段的模型；D1 要返回/持久化树需改 owned `String` 或等生命周期/GL-04b | 已知 v1 限制（22 章 GAP-01/GL-04b）；D0 记录，不阻塞 |
| D0-F2 | `Vec<String>` 元素非 Copy：`vec_get(v, i)` / `v[i]` → `E-UNSUPPORTED`；只能 `vec_pop`/`vec_remove` **移出**读取 | 行缓冲“读一行不销毁”没有安全接口；D0 用 `take_line`（移除返回）或 pop；编辑器显示需 take+insert 回写 | GAP-03/GL-11c 边界；D1 前若要更好用可考虑只读借用接口或 owned-string 容器 API |
| D0-F3 | Vec 内建对字段/借用语法敏感：`vec_push(&mut self.lines, x)` → “第一个参数必须是 Vec<T>”，必须写 `vec_push(self.lines, x)`；`vec_len(&self.lines)` 同样要 `vec_len(self.lines)`（`vec_get(&v, i)` 也要 `vec_get(v, i)`） | 直观的 `&mut`/`&` 写法被拒，学习成本/人体工学问题（不影响安全） | GL-04f/GAP-19 语法人体工学候选；教程/示例应写清 place 形式（`14` 章已列同类） |
| D0-F4 | `string_push_char(s, 65 as char)` → `E-CAST-INVALID`（`i32` 不能 `as char`） | 动态构造字符需字面量/其他路径；D0 未用到 | 已记录；GL-11c/GL-04f 输入 |
| D0-F5 | `print`/`format` 必须含真插值 `@`；`@@` 单独不满足（`print("@@\n")` → `E-FORMAT-MISUSE`）；要输出纯 `@` 文本需再加一个真插值 | 教程已修（§3.2/§2.3.4 示例带 `n=@n`；§14.5 已列）；可考虑后续放宽（GL-11c 格式化） | 已在 GL-05 教程/示例处理；是否改语言=后续 |

> 以上均为 **D0 实测**（`dogfood/editor-core/src/*.man` + `docs/l9.5/gl-06-dogfood-d0-2026-12-22.md`）；**未改任何核心/测试**。D0 未发现借用检查**误报**（0 例）；F1/F2 属 v1 已知边界，F3/F4/F5 属人体工学/格式化限制。

## 附：本轮未触碰/未做的确认（二期更新）

- **已改（授权范围内）**：`设计文档/18-附录…md`（R-01，Lead 特批，待评审）；`docs/manual/**`、`docs/l9.5/gl-05/06/07/common-01/parallel-docs-*`、`dogfood/**`、`scripts/manual-*`、`scripts/contract-*`。
- **未改**：`crates/**`、`status/**`、`AGENTS.md`、`HANDOFF.md`、`规划清单/**`、其他 `设计文档/**`、`.github/**`、`KNOWN_PITFALLS.md`、主线 `mainline-*`/`gap-*`、`docs/l7/acceptance-18.8.md`、AI-2 的 `gl-09/10/11d/verify-*`/`parallel-verify-*`。
- **未跑**：cargo、`scripts/check.cmd`、QEMU、clean VM、Linux 宿主全量、重建 `lanc`、SBOM/SHA256/复现构建；`lanc test`/`--check`/`--run` 仅用现有 `target/debug/lanc` 做定向验证（门后/无 gate 时）。
- **未做**：≥5k 行 dogfood、文件 I/O/LSP stdio、COMMON-01 实际使用证据、CI 接入、QEMU/asm/Cap 自动验证。
