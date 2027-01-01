# COMMON-01 开源/可信/实际使用 证据刷新与盘点（2027-01-01）

> 口径：`规划清单/Man三环Gate清单.md` §0.1 **COMMON-01-1..5**（L74–L82）；**COMMON-01 与三环 Gate 一起验收，本文件不关闭 COMMON-01、不勾 Gate、不代签**；5 项**均未签核**。
> 角色/边界：manual-writer（B6，docs-only，仅写本文件与既有证据指针；不改源码/许可/状态/Gate/CI；不跑全量门/性能/CI/发布/构建；无付费；不删证据）。
> 时点：2027-01-01（D516/D517 阶段；Asia/Shanghai；采样 HEAD `93f67a816`，14:25；**编写期间 core-2 落 OQ-U-05 S2 `d26385267`**（位域布局/常量宽度/`offset_of` 拒绝；读写/构造 S3/S4 仍显式未实现）；**本文件只作 2027-01-01 证据快照，不预判后续**，最新 HEAD 以 `git log` 为准；**当前状态见文首 B9 更新**）。
> **14:31 更新（B7）**：core-2 落 **OQ-U-05 S3/S4 `7919f8d69`**（位域读写/构造/方法/嵌套/数组/引用/Box/模式读取；S5/S6 待做）；本快照“S3–S6 待做/读写构造未实现”以本条与最新提交为准；外部试用准备稿见 `docs/l9.5/common-01-external-trial-kit-2027-01-01.md`（B7；未外发/未发布；COMMON-01-4 仍 ⬜；尚无真实外部反馈）。（历史时点；当前状态见下条 B9 更新。）
> **B9 更新（2027-01-01；本次）**：**B8 `5224c77f0` 已把 GL-05 文档同步到 OQ-U-05 位域 S1–S6**（教程 **v0.3.6**；参考 03/12/13、15 §15.9、19 §7；S5 `b06e31aaa`、S6 `2725a829d` 已落；`bitfields` 14 tests + `volatile_field` 2 tests；**GAP-28/GL-11a 仍 OPEN、GL-05 未关、位域未收口**）；本文件下方“S1 快照/读写构造未实现/S3–S6 待做/待同步”等旧表述以本条与 B8 文档为准；**COMMON-01 仍未关、5 项未签核、COMMON-01-4 仍 ⬜**；B7 试用材料按 **D519** 仅草稿保留（不激活/不公开/不邀请/不填外部用户证据）。
> 方法：只读文件哈希、`Cargo.toml`/源码/脚本静态 grep、既有证据文件核对；**本轮未复跑**构建/可复现/SBOM/安装/clean VM/抓包/外部测试/外部审计；标“历史/既有”均未复跑；未联网核对远端仓库可见性（D507 记录 + 各仓 README 为依据）。
> 关联：旧版 `docs/l9.5/common-01-evidence-2026-12-22.md`（历史；已加指针）；`docs/l9.5/gl-05-06-common-01-night-prep-2026-12-27.md` §5（可准备清单）；`docs/l9.5/gate-l-closure-mainline-plan-2027-01-01.md`；`docs/l9.5/parallel-docs-requests-2027-01-01.md`。

## 0. 总览（2027-01-01 只读复核；5 项均未签核）

| 项 | 现状 | 一句话（证据见对应节） | 签核/阻塞 |
|---|---|---|---|
| COMMON-01-1 许可证 | 🟡 | **当前 10/10 仓 `LICENSE` 完全一致**（5,165 B；SHA256 `9d9ca130…`；MITNC-1.0，SPDX `LicenseRef-MITNC-1.0`，source-available 非 OSI）；**D505 Pure 例外为计划**（当前 LICENSE 未改；恢复时计划 PolyForm NC+反 Anthropic/Claude；`Pure系统开发` 私有）；9 公开 + Pure 私有 + Man-App 未建（D507；未联网复核）；仅语言仓有完整可构建源码，其余仓当前多为文档/契约；发布前最终确认未做 | D505 Pure 例外需 Lead 在签核口径/Gate 措辞注明；发布前最终确认；外部不可验项 |
| COMMON-01-2 不圈钱/不锁定 | 🟡 | 产品源码 `crates/`、`std/` 静态扫描**未见网络/遥测/账号/登录/付费/订阅/广告/抽成代码**；Cargo 直接依赖仅 `crates/man-lsp` 的 `serde_json`（原型）；**release/verify 脚本**有 GitHub API/curl/wget（开发/发布工具，非产品运行）；**无运行态抓包/断网观察、无发布物审计、无第三方审计**；FI-C02/C03 未执行 | 发布前运行态/发布物审计；无发布物可审 |
| COMMON-01-3 可自持/可复现 | 🟡 | 历史 ELF 复现 2 次同 SHA（`linux-elf-repro.json`，2026-12-22；仅 musl/Windows 宿主交叉，未复跑）；SBOM/许可 C+1 审计（SPDX-2.3 MITNC/哈希一致；`is_signed=false`/`is_release=false`；C 限制保留）；`dist/out/SHA256SUMS` 3 行与 3 个 Windows 内部产物**本轮 3/3 MATCH**；既有离线/干净 VM：Fedora 43/Rocky 10.3 strict air-gap 62/0/3、Rocky 9.9 52/10/3、Ubuntu 24.04 非 air-gap 32/0/2；**Ubuntu strict air-gap 未完成；Debian 12/Windows 当前 bundle/arm64 ENV**；无正式发布、无签名（D48 PE 签名 1.0 不做）；D398/GL-01/GL-10 未关 | 最终验证阶段复跑（构建/SBOM/SHA/安装/离线/回滚）；发布前；D398；Ubuntu strict air-gap/Debian/Windows/arm64；不称 clean |
| COMMON-01-4 实际使用 | ⬜ **未达成** | 无已发布版本、无外部用户/市场用户“按文档可复现/可用”证据链；内部 dogfood 仅 D0（18 模块/5,355 行/91 tests/41.94s，纯内存；2026-12-27）且明确不算市场证据；D1–D4 等 GL-08；无发布/无 registry；不能用 Demo/跑分/内部 dogfood 替代 | 需用户安排外部用户/试用/反馈；发布后；当前不可完成 |
| COMMON-01-5 诚实状态 | 🟡 | 入口文档（AGENTS/HANDOFF/manifest）与手册当前均明确 Gate-L NOT_PASSED/1.0 未完成/无发布/未 clean；GAP/IR/OPEN 项、边界（OQ-U-05 位域 S1–S6 已落、未收口（GAP-28/GL-11a 仍开）；B8 已同步 GL-05 文档；OQ-U-06 v1 限制、GL-04b 未收口、B10–B13 未重跑）均有标注；仍存陈旧指针、contract WARN、Pure 例外口径、外部审计/外部用户缺失等；见 §5 | Lead 最终核对；外部审计待；旧文档/入口口径统一 |

**结论**：COMMON-01-1 🟡、-2 🟡、-3 🟡、-4 ⬜、-5 🟡；**5 项均未签核**；**COMMON-01 不关闭**；Gate-L NOT_PASSED、1.0 未完成、无发布；P0 不 waiver。

## 1. COMMON-01-1 许可证（MITNC-1.0 / source-available；D505 Pure 例外）

### 1.1 本轮只读核对（2027-01-01）

10 个仓库（`C:\Users\20823\Desktop\` 下，排除 `Man大文件`/`Man本地文件` 非产品仓）均存在 `LICENSE`，**大小 5,165 B、SHA256 全部相同**：

`9d9ca1304a6dc11c92d4df7ad0c38c2575bfc911d98ba864a9e81f170292f2bc`

| 本地目录 | D507 发布名 | D507 可见性（未联网复核） | LICENSE 当前 | SHA256 |
|---|---|---|---|---|
| `Man语言开发` | Man-code | 公开（原本公开） | MITNC-1.0 | `9d9ca130…` |
| `Man编辑器开发` | Man-code-editor | 公开 | MITNC-1.0 | `9d9ca130…` |
| `Man应用ui库` | Man-ui-application | 公开 | MITNC-1.0 | `9d9ca130…` |
| `pure系统ui库` | Man-ui-pure-system | 公开 | MITNC-1.0 | `9d9ca130…` |
| `Pure系统开发` | Man-pure-system | **私有** | MITNC-1.0（当前不改；恢复时计划替换） | `9d9ca130…` |
| `embedded系统ui库` | Man-ui-embedded | 公开 | MITNC-1.0 | `9d9ca130…` |
| `驱动核心库` | Man-driver-core | 公开 | MITNC-1.0 | `9d9ca130…` |
| `通用驱动库` | Man-driver-common | 公开 | MITNC-1.0 | `9d9ca130…` |
| `iso驱动库` | Man-driver-iso | 公开 | MITNC-1.0 | `9d9ca130…` |
| `embedded驱动库` | Man-driver-embedded | 公开 | MITNC-1.0 | `9d9ca130…` |

- 内容头两行：`MIT + NO CLAUDE License (MITNC-1.0)` / `SPDX-License-Identifier: LicenseRef-MITNC-1.0`；**source-available，不是 OSI 开源/FSF 自由软件**（与 AGENTS/19 D92、D505 一致）。
- `dist/stage/LICENSE` 同为 `9d9ca130…`（5,165 B）——打包 staging 当前含同一 LICENSE；`dist/out` 内资产内的 LICENSE 本轮未逐包解包（历史 C+1 审计见 §3）。
- README 口径（grep，非整读）：语言仓 README L5/L115–124 写 D505/D507 与 MITNC；编辑器/应用 UI/系统 UI/嵌入式 UI/四驱动 README 均写 MITNC-1.0 + D505/D507；`Pure系统开发` README 写“当前私有；当前 `LICENSE` 不改；恢复时计划 PolyForm Noncommercial 1.0.0+反 Anthropic/Claude；当前 MITNC-1.0”；`pure系统ui库` README 写“当前 LICENSE 仍 MITNC-1.0、不改、新许可未生效”。**README 与当前 LICENSE 一致**（当前均为 MITNC；Pure 例外仅为恢复计划）。
- **D505 口径**：除 Pure 外全部 MITNC-1.0（可商用+公开源码；反 Anthropic/Claude；非 OSI）；Pure 恢复时源码公开但禁止商用（计划 PolyForm NC 1.0.0 + 反 Anthropic/Claude；恢复前定稿；**当前 LICENSE 不改**；非 OSI）；Man-App 暂搁置、MITNC、私有、未建仓。
- **D507 可见性**：公开 9 仓（Man-code、编辑器、三 UI、四驱动）；**Pure 系统与 Man-App 私有**（Man-App 未建仓）；LICENSE 均未改。`pure系统ui库`（公开）≠ `Pure系统开发`（私有），不要混。
- **可构建/可分支**：9 个公开仓按 D507 可被公开查看/分支（未联网复核 remote）；**当前只有 `Man语言开发` 有完整编译器/工具链/CI 源码与构建证据**；编辑器/三 UI/四驱动当前以文档/契约为主（Gate-E 前 HOLD；post-Gate-E 实现），Pure 当前文档/设计、私有且暂搁置，Man-App 未建仓。因此“源码可构建”当前只在语言仓得到历史构建/CI 证据；“10 仓均可构建出产品”不成立，**不写成已满足**。

### 1.2 缺口/待办

1. **Gate 措辞与 D505 Pure 例外**：`规划清单/Man三环Gate清单.md` COMMON-01-1 仍按 D92 写“MITNC-1.0；10 仓 LICENSE 已一致；发布前最终确认”，未写 D505 Pure 例外/恢复时 PolyForm 计划；签核前由 Lead 决定是否在 Gate/签核记录注明“当前 10 仓 MITNC；Pure 恢复时按 D505 计划替换；当前 LICENSE 未改”。本线不改 Gate/许可。
2. **发布前最终确认**：10 仓 LICENSE 与打包 LICENSE/SBOM 的最终一致（含未来 Pure 替换、Man-App 建仓）待发布前确认；C+4 冻结、无发布，不存在正式发布物。
3. **逐仓 README/SBOM/第三方依赖许可**：本轮只核 LICENSE + README grep；各仓 README 版本/第三方依赖/许可证清单未逐仓审计；SBOM 仅见语言仓内部候选审计（§3）。
4. **远端可见性**：D507 记录为本轮依据；未联网核对 GitHub/Gitee 私有/公开、分支可访问性、镜像可见性。
5. **其他仓可构建性**：编辑器/UI/驱动/Pure 尚无产品实现（Gate-E/post-Gate-E/Pure 阶段），不能拿“语言仓可构建”替代全栈可构建；属后续阶段/门。

**签核建议（COMMON-01-1）**：当前可如实写“**当前 10/10 仓 LICENSE 一致 = MITNC-1.0（source-available 非 OSI）；D505 Pure 例外为恢复计划（当前不改）；公开/私有按 D507；发布前最终确认待做**”；是否签“满足”由 Lead/验收决定（本线不签）。

## 2. COMMON-01-2 不圈钱/不锁定（无收费墙/账号/遥测/广告/捆绑/抽成）

### 2.1 本轮只读扫描（源码级；非运行态证明）

- **产品源码**：`crates/**/*.rs` 扫描 `TcpStream|UdpSocket|std::net|reqwest|hyper|telemetry|analytics|sentry|api_key|tracking|advert|paywall|subscription|login|password|https?://`：命中仅测试函数名/测试注释（`dap_initialize_advertises_exception_info_capability`、`initialize_advertises_full_sync`、探针测试标题/注释中的示例 URL）——**产品 `src` 无网络/遥测/账号/付费/广告实现**；`std/**/*.rs` **0 命中**。
- **更新/遥测关键词**：`crates/`+`std/` 对 `telemetry|auto.?update|self.?update|update.?check|遥测|自动更新|付费|收费墙|订阅|账号|登录|广告|抽成` 扫描 **0 命中**（无自动更新/遥测/收费/账号/广告代码）。
- **依赖**：根 `Cargo.toml` 12 个成员；依赖表扫描共 31 条，**唯一外部依赖 = `crates/man-lsp` 的 `serde_json = "1"`**（其余均为 path 内部 crate；`std` 4 个 crate 仅 path 依赖）；未见 HTTP/遥测/分析 SDK/支付/广告依赖。`serde_json`/传递依赖属 JSON 解析，不是网络/遥测。
- **无账号/付费/抽成/商店/广告/捆绑/数据变现模块**：源码中未见对应服务端或客户端模块；无服务端组件；无应用商店/registry；无“登录/购买/订阅”入口；无遥测/分析 SDK 依赖。
- **静态脚本/工具（不是产品运行）**：
  - `scripts/publish-artifacts.ps1`（GitHub Releases API）、`scripts/verify-f05-devlatest-audit.ps1`（curl）、`scripts/linux-*-smoke.ps1`（QEMU 内 `wget http://10.0.2.2:...` 取测试包）、CI workflow 的 actions：均为**发布/验证/CI 工具**，需人工/CI 显式运行；不是 `lanc` 用户运行时代码；本轮未执行它们。
  - 编辑器/应用 UI/Pure 仓的 `scripts/publish-artifacts.ps1` 也含 GitHub API 调用（发布工具）；`pure系统ui库`、`embedded系统ui库` 与四驱动（共 6 仓）脚本扫描 0 命中；这些仓当前无产品运行时。
- **离线/更新口径**：`lanc` 产品源码无自动更新/网络代码；`target add` 本地登记/离线包；`lanc doctor` 设计离线；更新为显式流程（D180 先卸载旧版再装新版；GAP-35 OPEN；更新安装脚本属发布线，非自动更新）。**D180/GAP-35 与更新体验仍开放**；不要写“更新已完成/已无问题”。

### 2.2 未做/缺口（必须如实）

1. **无运行态验证**：未做抓包（tcpdump/Wireshark/网络隔离下的外连观察）、未在断网 VM 上对**安装器/IDE/LSP 客户端**做“无遥测/无强制更新/无账号”的运行时观察；`scripts/verify-fault-injection-cases.ps1` 的 FI-C02/FI-C03 为 `MANUAL_PLAYBOOK_ONLY（未执行）`；`verify-release-readiness-2026-12-24-c3.md/json` 记录无“无强制自动更新/遥测”的正式审计记录。**本轮未补做**。
2. **无发布物/安装器/服务端/第三方审计**：无正式发布物可审；历史 C+1 SBOM/许可审计是自一致性审计，不是第三方代码/网络行为审计；无外部安全/隐私审计；无“用户数据不变现”的独立证据（源码级“无遥测”只能说明没有相关实现，不等于运行态/供应链证明）。
3. **依赖树**：仅按 Cargo.toml 直接依赖与源码扫描；未跑 `cargo tree`/完整锁文件审计（不跑构建/门）；未逐仓第三方依赖许可清单。
4. **工具脚本的联网行为**：发布/验证/CI 脚本显式联网（GitHub API/curl/wget）；staging 脚本不作为产品运行时，但需在发布说明/审计中明确区分；本轮未审计其凭据/令牌使用（发布未执行、PAT 已撤销等按发布线记录）。
5. **非产品网络服务**：状态/审计/证据文件中的 URL/域名（如发布 GitHub、官方来源 the-shop/mitnc）不是运行时联网；不构成遥测/账号/付费。

**签核建议（COMMON-01-2）**：源码级证据支持“产品无遥测/无账号/无收费墙/无广告/无抽成/无捆绑”；**发布前**补“运行态网络观察（抓包/断网）+ 发布物审计 + 依赖树”三项；当前不写运行态无遥测已证、不写 COMMON-01-2 已签。

## 3. COMMON-01-3 可自持/可复现（离线/构建可复现/SHA256/SBOM/签名）

### 3.1 既有证据（历史；本轮未复跑）

| 证据 | 内容（既有记录） | 限制/本轮 |
|---|---|---|
| `docs/l9.5/linux-elf-repro.json`（2026-12-22 20:45；commit `f4b61818`；脚本 `scripts/linux-elf-repro.ps1`） | `x86_64-unknown-linux-musl` 的 `lanc`：两次构建均 `de2842ba04dc7dbb519ecad271a6c1e4cfcda59cc929f5099673b02f499a13c1`（4,334,976 B）；`clean_before/clean_between=true`；`equal=true`；`linux-smoke Quick` exit0/ok | Windows 宿主交叉构建；**不是原生 Linux 宿主构建/完整测试**；单 target/单 commit；**本轮未复跑** |
| `docs/l9.5/verify-sbom-license-audit-6881e9a3-2026-12-23.md`（C+1；源 `1f0e715c`） | Windows full/portable zip + Linux tar/deb/rpm 的 `sbom.spdx.json`（SPDX-2.3 / `LicenseRef-MITNC-1.0`；逐文件 sha256/bytes 对 payload；rpm `%{LICENSE}=LicenseRef-MITNC-1.0`）；provenance `is_signed=false`/`is_release=false`；`SHA256SUMS` 5 行 + `SHA256SUMS-linux` 3 行匹配；**Inno 内部未读**；**C 冻结的 Linux 无 SBOM 限制保留** | 自一致性审计（非构建来源/签名/clean-VM）；C+1 历史，不是当前终稿；本轮未复跑 |
| `dist/out/SHA256SUMS`（本机；mtime 2026-12-22 20:46:16） | 3 行：`ManLang-Setup-0.1.0-x64.exe` `788f5538…`（89,712,234 B）、`man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip` `a377b477…`（1,772,132 B）、`man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip` `c0c73c49…`（149,973,531 B）；**本轮只读重算 3/3 MATCH** | 本机内部产物（非发布、非提交）；不是正式 Release；未做来源/构建一致性复核；`acceptance-18.8.md` 的旧尺寸为历史不同构建，不混用 |
| `dist/stage/`（mtime 2026-12-23） | `dist/stage/LICENSE` = `9d9ca130…`（5,165 B）；`dist/stage/sbom.spdx.json`（523,549 B；SPDX-2.3；`man-lang-0.1.0-x86_64-pc-windows-msvc-portable`；`documentNamespace` 含 `6881e9a3…`；created 2026-12-23T03:41:29Z） | staging/内部候选；本轮未重生成/未逐项审计 |
| `docs/l9.5/verify-release-readiness-2026-12-24-c3.md`/`.json`（C+3 `9b504a93`） | `release_gate_ready=false`；`Gate-L NOT_PASSED`；`1.0 未完成`；无发布；C+3 非 release-ready；`is_signed=false`；记录“PE 签名 D48 1.0 不做”；clean Win11/Linux 等历史项带限制 | 历史 C+3 时点（2026-12-24）；**本轮未复跑**；C+4 冻结/DEFERRED（D182 等） |
| 离线/干净环境（最新既有） | **task-168（2026-12-28）Rocky 10.3 strict air-gap 62 PASS/0 FAIL/3 NOTE**（当前终稿 bundle，构建 `a000dd5f`；LLVM 23.1.7/doctor 0/0/`--check` PASS；tar/rpm/D180 回滚/残留/sbom MITNC；两阶段 `-nic none`）；**task-170 汇总矩阵**：Fedora 43 strict air-gap 62/0/3；Rocky 10.3 62/0/3；Rocky 9.9 52/10/3（缺 GLIBC_2.38，完整工具链不支持）；Ubuntu 24.04 非 air-gap deb 32/0/2（task-154）；**Ubuntu 24.04 strict air-gap 未取得 PASS**（task-170 三次：attempt2 26/6/2 占位符误报不计 PASS；attempt3 phase1 通过、phase2 no-net cloud-init 卡住无结果）；**Debian 12 仅 28,672 B 占位 ENV**；Windows 当前 bundle clean VM/arm64 ENV | **本轮未复跑**；不称 clean；D398 待用户；GL-01/GL-10 未关；不把历史 F-04 带限制关闭当当前全验 |
| `scripts/verify-fault-injection-cases.ps1` / `docs/l9.5/release-fault-injection-2026-12-22.md` | 29 例草案 `execution_status=NOT_EXECUTED`；含 FI-C02（断网/无网启动）/FI-C03（无强制更新/遥测运行态观察） | 历史草案/目录；**未执行**；后续 clean VM/air-gap 覆盖了“离线安装/运行”子集，不等于抓包/遥测审计；P0 损失故障注入（断电/磁盘满/回滚失败等）未完成 |

### 3.2 本轮只读核对结论（2027-01-01）

- **可复现**：仅有 Linux musl ELF 的两次同哈希历史证据（2026-12-22；Windows 宿主交叉，非原生 Linux 全测试）；**未覆盖** Windows 二进制/安装包、多机/多时点、原生 Linux 宿主全量；**本轮未复跑**。
- **SHA256/SBOM**：`dist/out` 3 个内部 Windows 产物与 `SHA256SUMS` 3/3 MATCH（本轮只读重算）；`dist/stage` 有 SPDX-2.3 SBOM 与同 LICENSE；历史 C+1 审计显示 Windows full/portable 与 Linux tar/deb/rpm SBOM/许可统一 MITNC、逐文件哈希一致；**但不是正式发布物**，C+1 的 Inno 内部未读、C 冻结限制保留；**当前终稿/C+4 的 SBOM/SHA 未在本轮全量复核**。
- **离线**：Fedora 43/Rocky 10.3 **strict air-gap** 62/0/3（当前 bundle）是当前最有力的既有离线安装/运行证据；Rocky 9.9 完整工具链不支持；Ubuntu 24.04 非 air-gap deb 32/0/2；**Ubuntu strict air-gap 未完成、Debian 12 ENV、Windows 当前 bundle/arm64 ENV**；D398（最低 glibc/旧 glibc LLVM）待用户；不称 clean。
- **签名/发布**：无正式发布；按 C+3 readiness 记录 **PE 签名 D48 1.0 不做**、`is_signed=false`；`is_release=false`；不宣称已签名/已发布；发布红线 D121–D125 有效；C+4 冻结/DEFERRED。
- **可自持**：D53 full 自包含、`target add --file` 离线装目标包、无强制自动更新（源码无 auto-update）；更新安装按 D180“先卸载旧版再装新版”（GAP-35 OPEN）；更新/卸载/回滚/零残留历史证据见 task-168 与 readiness（C+2/C+3；未复跑）。

### 3.3 缺口/待最终验证

1. 干净环境复跑“构建→复现→SBOM→SHA256→安装→卸载/回滚”：ELF 复现、SBOM 生成/审计、`SHA256SUMS`/`SHA256SUMS-linux` 全资产核对（当前仅 `dist/out` 3 Windows 手工核；Linux 资产未复核）；签名策略/不做签名的发布说明；多 target（Windows/Linux/安装包）复现。
2. 环境：Ubuntu 24.04 strict air-gap（phase2 cloud-init 卡住）、Debian 12（占位镜像）、Windows 当前终稿 bundle clean VM、arm64/物理；F-04 带限制关闭的历史证据不替代当前全验；D398 待用户；GL-01/GL-10 未关、不称 clean。
3. 故障注入/P0 损失：断电/中断/磁盘满/权限失败/回滚失败/安装器或 manifest 损坏等未执行（29 例草案未执行；后续 clean VM 只覆盖部分安装/回滚）；P0 不 waiver。
4. 外部审计/第三方：无；C+1 审计为自一致性；Inno 内部未读；C 冻结限制保留。

**签核建议（COMMON-01-3）**：当前为“历史证据 + 部分离线/clean VM 最新证据 + 内部 SHA256/SBOM 核对；未完整复跑、无正式发布/签名、Ubuntu strict air-gap/Debian/Windows/arm64 未完成”；**不在当前签‘已满足’**；待最终验证阶段/发布前复跑并由 Lead/verify 判定。

## 4. COMMON-01-4 实际使用（⬜ 未达成）

**事实（2027-01-01）**：
- **无正式发布版本**：`status/manifest.json` `release_status = NO_RELEASED_VERSION；Gate-L NOT_PASSED；1.0 未完成；发布仅用户决定`；发布/上传冻结；无 `.manpkg`/验证器/registry；无公开安装包/Release 下载。
- **无外部用户/市场证据**：未发现“外部用户按文档复现/使用”的证据链（无外部试用记录、无第三方采用/反馈、无公开 issue/PR/讨论/社区采用证据、无下载量/安装量/使用统计——产品无遥测，不能从遥测得出；本轮未联网也未做用户调研）。公开 9 仓仅为源码；Pure 私有；Man-App 未建。
- **内部 dogfood 不是市场证据**：GL-06 目前仅 D0（`docs/l9.5/gl-06-dogfood-d0-2026-12-27.json`：18 模块 / **5,355 行**（含测试 2,667；空行 329；代码+注释≈2,359）/ **91 tests PASS / 41.94s**；2026-12-27 18:43；B10-R9 树 `7d14524a`；纯内存切片；不覆盖 GL-08 文件/进程 I/O、不覆盖端到端/LSP stdio/DAP/fmt/pkg）；D1–D4 依赖 GL-08（未完成；ISS-20270101-02 OPEN）；GL-06 未关闭；**内部 dogfood 不替代外部用户/市场证据**（三环/旧证据口径一致）。
- **GL-05/教程**：教程 v0.3.6（B8 `5224c77f0` 已同步位域 S1–S6）、参考手册 01–13、示例 34/34 与 QEMU 8/8 等为**内部/自有证据**；clean VM 教程实跑/独立“只读文档能写代码”试用/外部用户实际使用均未做；“用户按文档可复现”的外部证据链不存在。
- **不可用 Demo/跑分替代**：本轮不把 B10–B13 运行值探针、B39 miscompile 991/991、QEMU 8/8、教程示例通过等写成“实际使用”；它们不是市场用户证据。

**结论**：COMMON-01-4 **⬜ 未达成**；在当前阶段（无发布、Gate-L 未过、无外部用户）**不可能完成**；需用户安排外部用户/试用/反馈/采用证据（发布后/用户批准）。**不得伪造、不得以内部 dogfood/自测替代**。

**建议路径（非承诺、不设工期）**：Gate-L/GL-05/06 等就绪 → 用户决定发布/试用范围 → 按文档在干净环境/外部用户环境复现 → 收集真实反馈/采用证据 → Lead 签核 COMMON-01-4。此前如实保持 ⬜。

**B7（2027-01-01；D518“直接开”）**：外部试用准备已启动（docs-only）：`docs/l9.5/common-01-external-trial-kit-2027-01-01.md` + `.github/ISSUE_TEMPLATE/trial-feedback.yml`（现状/边界、试用步骤、已知限制、反馈清单、隐私/无遥测说明、D398 口径）。**未对外发帖/邀请/发布二进制/tag/Release；不改许可/源码/CI；尚无真实外部试用者反馈；COMMON-01-4 仍 ⬜**；准备稿不构成外部用户/市场证据，不关 COMMON-01。

## 5. COMMON-01-5 诚实状态（🟡 基本诚实；仍存缺口/陈旧点）

### 5.1 做得好/本轮可核对

- **入口状态一致**：`AGENTS.md`（D516/D517：Gate-L NOT_PASSED、1.0 未完成、不称 clean、P0 不 waiver）；`HANDOFF.md`（b29 退役/core-2 接 OQ-U-05 S2–S6；GL-04b/OQ-U-06 不写 closed；B39 停 R10/40；tests 2917/miscompile 991/991/探针 730/6570/clean 0/10）；`status/manifest.json`（`updated_at 2027-01-01T14:18:19+08:00`；`release_status=NO_RELEASED_VERSION`；`gate_l.status=NOT_PASSED`；`gates` 列 GL-05/06/07、GL-01、COMMON-01 未完成）——三者一致，不把 GAP 写已实现、无发布/不称 clean。
- **手册/清单当前状态**：**教程 v0.3.6**（B8 `5224c77f0`；md 148,034 B；§12B B10–B13 非 B9/未重跑/不称 clean；§8.4.1 OQ-U-06 v1 限制；§2.8/§6.1 OQ-U-05 **S1–S6 已落、未收口**（S6 `2725a829d` 规范回填 + const 泛型位宽；GAP-28/GL-11a 仍 OPEN、GL-05 未关）；GL-04b S6 状态）；参考手册 01–13 草稿；[19-complete-list.md](19-complete-list.md) 104 码 + §7 特性快照（手工摘要、非源码枚举）；README §45–§48 记录 B0–B8/证据/未做；`manual-index -CheckOnly` PASS；B8 提交按路径限定协议、`show --stat` 仅本线 16 文件。
- **契约/差异如实**：`contract-all -CheckOnly` 2027-01-01 只读：`fail=0 warn=1 info=5 -> PASS`（diagnostics 104 codes/27 extras/0 missing；attrs/keywords/cli PASS）；`contract-bi -CheckOnly`：`0 fail/1 warn/2 info -> PASS`（03 32/85；18 §7 32/85；source funcs 131/types 33；**source_only_types: Once/SpinLock（WARN）**；9 planned/source-missing；83 source-only 函数名）；**ISS-20270101-04 OPEN**（Once/SpinLock BI 归类待 Lead/GL-07；本线不改 03/18）；`code` 未改。
- **未收口/未完成显式**：GL-04b S1–S6（S1–S5 已落、S6 规范回填 `1042ce592`；GAP-05 仍 OPEN；未完成：隐式推断/方法级泛型/泛型 trait 声明/用户 trait bound/coherence/Vec·Map 级 dogfood/未实例化泛型体检查/LSP 展示）；OQ-U-06 v1 限制（仅 usize/显式实参/`+ - * / %`）；OQ-U-05 S1–S6 已落、未收口（S1 `516ed13f8`、S2 `d26385267`、S3/S4 `7919f8d69`、S5 `b06e31aaa`、S6 `2725a829d` 规范回填 + const 泛型参数作位宽；`bitfields` 14 tests + `volatile_field` 2 tests；**GAP-28/GL-11a 仍 OPEN、GL-05 未关**；B8 `5224c77f0` 已同步 GL-05 文档至 S1–S6/教程 v0.3.6；未做：C 布局交叉验证、真实 MMIO 回归、`const fn` 位域读写、`const`/`static` 位域初始化 v1 拒绝、最终验证/独立复核）；B10–B13 只按台账同步、未重跑/未 verify/未独立复核（B10 28/40 停、B11 6/40 停、B12 1/40 停、B13 40/40 收口 clean 0/40）；B14+ 未进本批；P0 GAP-03/07/25、IR-83、GL-04a/04c、GL-08、GL-11 未完成；GL-05/06 未关、GL-07 CLOSED F1（1/3）；外部人工审计待；D398/GAP-35 OPEN。
- **open-issues**：ISS-01/03 FIXED（fixer/Lead 复核）；ISS-02/04/05/06 OPEN（std 接入排期/Once·SpinLock BI/DAP 剩余/完整变量）；不删失败/不 waiver；无新 P0/IR。
- **旧证据指针已标**：旧 `common-01-evidence-2026-12-22.md` 已加“历史 + 2027-01-01 刷新指针”；`gl-05-06-common-01-night-prep-2026-12-27.md` §5 为可准备清单（外部用户仍需用户）；本文件为当前刷新。

### 5.2 仍存不实风险/缺口（Lead 复核重点）

1. **COMMON-01-1 Gate 措辞 vs D505 Pure 例外**：Gate 仍写 D92 MITNC-1.0/10 仓一致；D505 Pure 恢复时计划 PolyForm NC，当前 LICENSE 不改；签核口径需补“当前 MITNC/未来 Pure 例外计划”；本线不改 Gate。
2. **旧/缺失指针**：旧 evidence（2026-12-22）中“`docs/README.md` 等仍可能旧状态”所指 `docs/README.md` 当前不存在（历史指针）；旧 evidence/plan/night-prep 的 December 状态不应作为当前；`common-01-evidence-2026-12-22.md` 历史正文未重写（只加指针）；请以本文件 + AGENTS/HANDOFF/manifest 为准。
3. **合约 WARN/未实现**：`contract-all` warn=1（具体以该脚本输出为准；本线未改）；`contract-bi` source_only_types `Once`/`SpinLock` WARN（ISS-04 OPEN）；9 planned/83 source-only 概念索引差如实保留；不能写“全量内建已单源/已支持”。
4. **社区/贡献文件缺失**：主仓 `.github/` 仅 `workflows/`；根目录未见 `CONTRIBUTING.md`/`SECURITY.md`/`CODE_OF_CONDUCT.md`/Issue·PR 模板（night-prep §5 曾列“可准备”；未做）；与 COMMON-01 签核非硬阻塞但影响开源/可信呈现；需 Lead 决定范围/写域。
5. **运行态/外部证据缺失**：COMMON-01-2 无抓包/运行态；COMMON-01-3 未复跑、无发布/签名、Ubuntu strict air-gap/Debian/Windows/arm64 未完成、P0 损失故障注入未执行；COMMON-01-4 无外部用户/市场证据；外部人工审计/第三方审计待（Gate-L 级）；这些不能靠文档补齐，**不写已满足**。
6. **数值/快照漂移**：core-2 **OQ-U-05 S1–S6 已落**（S6 `2725a829d` 规范回填 + const 泛型位宽；`bitfields` 14 tests；GAP-28/GL-11a 仍 OPEN、GL-05 未关）；**B8 `5224c77f0` 已把 GL-05 文档（教程 v0.3.6/03/12/13/15 §15.9/19 §7）同步到 S1–S6**；本文件为 2027-01-01 快照（采样 HEAD `93f67a816`；后续 B7/B8 更新见文首；tests 2917/miscompile 991/991/探针 730/6570 来自 manifest/AGENTS 当时值），不预判；后续以 core-2 最新提交/计划与最终验证为准。
7. **发布线**：C+4 冻结/DEFERRED；C+5=A；发布/上传冻结；无 release-ready；PE 签名 D48 1.0 不做；`is_signed=false`；不要写已签名/已发布/`release_gate_ready=true`。

### 5.3 诚实性结论

COMMON-01-5 **🟡 基本诚实**：入口/手册/证据明确目标 vs 现状 vs 缺口（GAP/IR/未实现/未收口/未重跑均有标注）；仍存 Gate 措辞（Pure 例外）、旧指针、contract WARN、社区文件缺失、外部/运行态证据缺失、快照漂移等风险；**不称 clean/已证明/已签核**。需 Lead 在最终验证/签核前统一 Gate/旧文档口径并确认外部审计与用户项。

## 6. 签核建议（给 Lead；本线不签、不关 COMMON-01）

- **COMMON-01-1**：可确认“当前 10/10 仓 LICENSE 一致 = MITNC-1.0；D505 Pure 例外为恢复计划（当前不改）；D507 9 公开/Pure 私有/Man-App 未建；仅语言仓当前可构建”；**发布前最终确认**；建议同步 Gate COMMON-01-1 措辞（D505 Pure 例外）。**当前未签**。
- **COMMON-01-2**：源码级静态证据可作为“产品无网络/遥测/账号/收费/广告/抽成”的说明；**发布前补运行态抓包/断网观察 + 发布物/依赖树审计**；当前不签“已满足”。
- **COMMON-01-3**：当前 🟡（历史复现/SBOM/SHA + 部分离线 clean VM 最新证据；未完整复跑）；最终验证阶段复跑 ELF 复现、SBOM/SHA 全资产、安装/卸载/回滚/离线；解决 Ubuntu strict air-gap、Debian 12、Windows 当前 bundle、arm64/D398；发布前签；不称 clean。
- **COMMON-01-4**：⬜ 未达成；需用户安排外部用户/试用/反馈（发布后）；不得以 Demo/跑分/内部 dogfood 替代；当前不签。
- **COMMON-01-5**：🟡 基本诚实；Lead 复核 §5.2 风险；统一 Gate/旧文档口径；外部审计待；不写“已诚实满足/已签核”。
- **总体**：COMMON-01 五项均未签核、未关闭；随三环 Gate 一起验收；Gate-L NOT_PASSED；1.0 未完成；无发布；P0 不 waiver；L2；不代签。

## 7. 本轮只读复核命令/来源（不执行构建/门/发布）

- 10 仓 LICENSE 哈希/大小/头两行：`Get-ChildItem C:\Users\20823\Desktop -Directory`（排除 `Man大文件`/`Man本地文件`）→ `Get-FileHash LICENSE -Algorithm SHA256`；结果见 §1.1。
- README 许可/D505/D507 grep：各仓 `README.md` 关键词 `MITNC|PolyForm|许可|source-available|公开|私有|D505|D507`（片段见 §1.1）。
- 源码/依赖扫描：`crates/**/*.rs`、`std/**/*.rs`、`crates/**/Cargo.toml`、`std/**/Cargo.toml`、`scripts/*.ps1`、`dist/*.ps1`；命中见 §2.1（测试名/注释与发布/验证脚本分别列出）。
- 哈希：`dist/out/SHA256SUMS` 3 行 → 重算 `Get-FileHash`；`dist/stage/LICENSE`/`dist/stage/sbom.spdx.json`；见 §3.1。
- 证据只读：`linux-elf-repro.json`；`verify-sbom-license-audit-6881e9a3-2026-12-23.md`；`verify-task-168-rocky10-clean-vm-2026-12-28.md`；`verify-task-170-ubuntu-airgap-attempts-2026-12-28.md`；`verify-release-readiness-2026-12-24-c3.{md,json}`；`release-fault-injection-2026-12-22.md`；`verify-fault-injection-cases-2026-12-22.json`；`gl-06-dogfood-d0-2026-12-27.json`；`status/manifest.json`/`HANDOFF.md`/`AGENTS.md`；`contract-all.ps1 -CheckOnly`/`contract-bi.ps1 -CheckOnly`（只读）。
- 本轮未跑：`scripts\check.cmd`、cargo/构建、QEMU/VM、SBOM 重生成、安装包/签名/发布、网络抓包、外部用户/审计；无付费；未改源码/许可/状态/Gate/CI；未删证据。

## 8. 不宣称/边界

不宣称 COMMON-01 关闭/已签核、任何单项“已满足/已证明”、Gate-L 通过、1.0 完成、已发布/已签名、外部审计完成、外部用户/市场证据存在、运行态无遥测已证、可复现/SBOM/离线已完整复跑、clean/clean VM 全绿、Pure 许可已替换、Man-App 已建、D398/GAP-35 已解决。COMMON-01-4 明确 ⬜；其余 🟡；5 项均未签核；本文件仅 2027-01-01 只读证据刷新与缺口盘点，供最终验证/Lead 决定。
