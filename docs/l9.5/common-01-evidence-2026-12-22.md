# COMMON-01 开源/可信/实际使用 证据清单与缺口（2026-12-22）

> **2027-01-01 刷新（B6）**：本文件为 2026-12-22 时点记录（历史证据，保留不删）；当前只读复核与证据刷新见 `docs/l9.5/common-01-evidence-2027-01-01.md`（10/10 LICENSE 一致=MITNC `9d9ca130…`；D505 Pure 例外为恢复计划/当前 LICENSE 不改；9 公开 + Pure 私有 + Man-App 未建；源码/脚本扫描；`dist/out/SHA256SUMS` 3/3 MATCH；task-168/170 离线/ENV；COMMON-01-4 仍 ⬜；**5 项均未签核、COMMON-01 未关闭**）。旧正文中的时点/指针（如 `docs/README.md`）不再代表 2027-01-01 现状。

> 口径：三环共同门 `规划清单/Man三环Gate清单.md` §0.1（COMMON-01-1..5）；**Gate-L 未过、1.0 未完成、无发布**；五项**均未签核**。
> 本轮只做**只读事实核对**（源码/仓库/既有证据）；**未跑构建/复现/SBOM/安装**（主线门窗口 + 不跑 cargo）；标“历史证据”的代表本轮未复跑。
> 角色：并行 AI-1 `docs-delivery`；本文件不修改共享/设计/状态文件，只登记证据与缺口（见 `parallel-docs-requests-2026-12-22.md`）。

## 0. 总览

| 项 | 结论 | 一句话 |
|---|---|---|
| COMMON-01-1 开源许可证 | 🟡 LICENSE 10 仓一致；**口径已由 Lead 统一为 D92 MITNC-1.0**（2026-12-22） | 10 个仓库均有同一 `MITNC-1.0` LICENSE；三环 COMMON-01-1 已由 Lead 改为“MITNC-1.0 / source-available（非 OSI 开源）”；签核待发布前最终确认 |
| COMMON-01-2 不圈钱/不锁定 | 🟡 源码级证据齐；无发布物可审 | 无网络/遥测/账号/收费/广告代码；唯一非 workspace 依赖是原型 `man-lsp` 的 `serde_json`；无发布物/服务端/第三方审计 |
| COMMON-01-3 可自持/可复现 | 🟡 有历史证据；本轮未复跑 | 离线可用；`linux-elf-repro.json` 两次构建同 SHA256；`dist/sbom.ps1`、`SHA256SUMS`、SPDX-2.3 有历史验收记录；干净环境复现/签名/哈希覆盖需复核 |
| COMMON-01-4 实际使用 | ⬜ 未达成 | 无已发布版本、无外部用户、dogfood 未开始；无“市场用户按文档可复现/可用”证据链 |
| COMMON-01-5 诚实状态 | 🟡 基本诚实，但有陈旧内容 | AGENTS/HANDOFF/三环明确“Gate-L 未过/无发布”；18 章计数/CLI 漂移、教程旧片段等正在修；`docs/README` 等旧状态未全清 |

## 1. COMMON-01-1 开源许可证

**事实（2026-12-22 只读核对）**
- `C:\Users\20823\Desktop\` 下 10 个仓库均存在 `LICENSE`，SHA256 **完全相同**：`9D9CA1304A6DC11C92D4DF7AD0C38C2575BFC911D98BA864A9E81F170292F2BC`（各 5,165 B，2026-12-22 读取）：
  `Man语言开发`、`Man编辑器开发`、`Man应用ui库`、`pure系统ui库`、`Pure系统开发`、`embedded系统ui库`、`驱动核心库`、`通用驱动库`、`iso驱动库`、`embedded驱动库`。
- 内容为 **MIT + NO CLAUDE License (MITNC-1.0)**，SPDX `LicenseRef-MITNC-1.0`，含“Excluded Party（Anthropic 等）”排除条款；AGENTS/19 D92 已明确：**source-available，不是 OSI 开源/FSF 自由软件**。
- 源码可构建/可分支：仓库公开在 `origin git@gh-man-code:H-ATK/Man-code.git`（本轮未联网核对远端可见性）；CI/安装/构建文档见 `docs/l7/`、`README`。

**缺口/冲突**
1. ~~三环 COMMON-01-1 写“最终 MIT”，与 D92 的 `MITNC-1.0` 不一致~~ → **2026-12-22 Lead 已改**：`规划清单/Man三环Gate清单.md` §0.1 现写 “COMMON-01-1 许可证（MITNC-1.0 / source-available）… D92：MITNC-1.0；10 仓 LICENSE 已一致；发布前最终确认”，同段“全部开放源码（MITNC-1.0 / source-available；除 Anthropic 外 MIT 风格，不是 OSI 开源）”。**R-07 由 Lead 处理完毕**（仍需发布前最终确认）。
2. 其余 9 仓的 LICENSE 只核对了“存在且一致”；各仓 README/第三方依赖许可清单（SBOM）本轮未逐仓核对。
3. 发布前是否要求逐仓 LICENSE 一致/是否允许 MITNC：已按 D92 落定（MITNC-1.0）；若用户改回纯 MIT 属决策变更。

**建议**：按当前口径写签核：“各仓有 LICENSE（D92 = MITNC-1.0，source-available，非 OSI 开源）；10 仓 LICENSE 哈希一致；发布前最终确认”。

## 2. COMMON-01-2 不圈钱/不锁定

**事实（源码级）**
- workspace `Cargo.toml` 成员 12 个；逐 crate 依赖均为 workspace 内 crate，唯一外部依赖是原型 `crates/man-lsp` 的 `serde_json`（`crates/*/Cargo.toml` 扫描）；无 HTTP/遥测/分析 SDK 依赖。
- `crates/**/*.rs` 搜索 `TcpStream|UdpSocket|std::net|reqwest|hyper|telemetry|analytics|sentry|api_key|https?://`：**0 命中**。
- 无账号/登录/付费/商店抽成/广告/捆绑逻辑（源码中未见对应模块；无服务端组件）。
- `lanc doctor` 默认不联网（文档/CLI 口径；`crates/lanc` 无网络调用）；`target add` 为本地登记/离线包；无强制自动更新（`docs/l7/release-design.md` 口径）。

**缺口**
- 无发布物/安装器可审计（`dist/out/` 本轮无产物；历史验收见 `docs/l7/acceptance-18.8.md`）；无第三方审计/可复现构建证明；
- “更新检查是否唯一外连、是否默认关闭”需在发布说明中明确（D48/发布线）；
- 未核对依赖树（`cargo tree` 需构建/锁；本轮未跑）——仅按 `Cargo.toml` 直接依赖与源码扫描。

**建议**：发布前补“发布物 + 依赖树 + 网络行为”三项证据；发布说明如实写“无遥测/无账号/无收费墙/无抽成”。

## 3. COMMON-01-3 可自持/可复现

**已有证据（历史；本轮未复跑）**
- **可复现 ELF**：`docs/l9.5/linux-elf-repro.json`（`scripts/linux-elf-repro.ps1`，commit `cde047e`，target `x86_64-unknown-linux-musl`）：两次构建 SHA256 均为 `7534855f…`（2,790,192 B）；`docs/l9.5/linux-elf-repro.json` 原文件可查完整值。
- **SBOM**：`dist/sbom.ps1`（SPDX-2.3 生成）；`docs/l7/acceptance-18.8.md` 记录历史便携包含 `sbom.spdx.json`（如 portable zip 内容：`bin/lanc.exe`、README、`mans.toml`、`manifest.json`、`sbom.spdx.json`；license=NOASSERTION 的历史记录）；后续复核/补齐见同文件 §0.3（284–285 轮）。
- **SHA256**：`dist/out/SHA256SUMS` / `scripts/publish-artifacts.ps1 -UpdateSums` 历史记录；`docs/l7/acceptance-18.8.md` 记录过“`SHA256SUMS` 曾只列 portable zip（full/deb/Inno 未列）”的缺口及后续更新；本轮未核对当前资产。
- **离线/可固定**：D53 full 自包含（LLVM 随包）；`target add --file` 离线装目标包；无强制更新；`docs/l7/release-design.md` 设计。
- **签名策略（D48）**：见 `设计文档/19`、`docs/l7/release-design.md`；本轮未核对实际签名/waiver 状态（不宣称已签名）。

**缺口**
- 本轮**未复跑**：`linux-elf-repro.ps1`、`dist/package.ps1`、`dist/sbom.ps1`、`SHA256SUMS`、安装/卸载零残留（D61）——需要构建窗口/干净环境；
- 复现证据只覆盖 Linux musl ELF（单一 target/单一 commit 时点）；未覆盖 Windows 二进制/安装包复现、多机/多时间点；
- 历史 `SHA256SUMS` 覆盖范围/`commit unknown`/full 包等问题以 `acceptance-18.8.md` 最新复核为准（属 `verify-release` 线/发布线，本轮不重复判定）；
- `sbom.spdx.json` 曾出现 `license=NOASSERTION`，需与 D92 的 MITNC 对齐（发布线）。

**建议**：与 AI-2 `verify-release` 的证据合并；发布前在干净环境复跑“构建→复现→SBOM→SHA256→安装→卸载→回滚”，并落盘带 `git_head` 的证据。

## 4. COMMON-01-4 实际使用

**事实**
- 无任何已发布版本（AGENTS/HANDOFF/三环；`git tag` 有历史标签，但无正式 Release/1.0 发布——以 Lead/发布线口径为准）。
- 无外部用户/无“市场用户按文档可复现/可用”的证据链；无第三方采用证据。
- GL-06 dogfood **未开始**：`dogfood/` 无代码；`docs/l7/dogfood-plan.md` 明确 host std（GL-08）阻塞文件/进程/LSP 客户端；本文件/计划均不把“计划”写成“已完成”。
- 三环明确：“内部 dogfood 不是发射前置/不替代市场用户证据”。

**结论**：⬜ **未达成**；本阶段不可能完成（需发布 + 外部用户按文档复现/使用）；不得以 Demo/跑分/内部 dogfood 替代。

**建议**：GL-05/06 完成后，先做“文档 + 示例 + clean VM 可复现”的内部证据链，再随发布积累外部使用证据；COMMON-01 签核时如实写“未达/进行中”。

## 5. COMMON-01-5 诚实状态

**做得好**
- `AGENTS.md`/`HANDOFF.md`/三环明确：Gate-L 未过、无发布、1.0 未完成；GAP 不得写成已实现；不手写测试数字（`scripts/evidence-counts.ps1` 自动核对）。
- 各轮 `docs/l9.5/gap-*`/`gl-*` 记录边界与“仍未做”；`docs/l9.5/design-docs-reconcile-2026-12-22.md` 已列 Lead 文档遗留。

**仍有的不诚实风险/陈旧内容**
1. **18 章计数漂移**：属性 `KNOWN_ATTRS` 25/26 vs 27；CLI 14 子命令 vs 15、缺 `test`/11 长选项；`#[test]` 标“v1 不做”但可用（详见 `gl-07-contract-review-2026-12-22.md`）。
2. **教程旧片段**：代码块内约 27 行旧式 `print "..."`；本轮已修 `#` 注释（51 行）与 `static`/`assert` 等关键错误，但旧片段未全迁移；`docs/l9.5`/`docs/l7` 历史文档保留旧写法属“历史证据”，不应当现行教程。
3. **`docs/manual/README.md`** 本轮已更新为 v0.2.2 现状（原写 v0.1 骨架/00–13 章）；`docs/README.md`、`设计文档/README.md` 等仍可能写“手册仅 52 行骨架”等旧状态（Lead 文档，不在写范围；见 R-08）。
4. **1.x 旧标签**：Lead 已清大部分；`docs/manual/00` 本轮清了一处 `Wrapping<T>` 的 1.x 表述；其他文件由 Lead/主线统一。
5. **测试/诊断数字**：以 `status/manifest.json` + evidence-counts 为准；本文件不引用手写测试数字。

**建议**：本文件/plan/review 的“未做/未复跑”列表作为 COMMON-01-5 的诚实性抽查样本；签核前由 Lead 统一复核。

## 6. 签核建议（给 Lead）

- **COMMON-01-1**：先裁决“MITNC-1.0 是否为 COMMON-01-1 的合格许可证”；更新三环措辞（R-07）；10 仓 LICENSE 一致已满足“各仓有 LICENSE”。
- **COMMON-01-2**：源码级证据已足够做“设计/实现层面无锁定”的说明；发布前补发布物/依赖树/网络行为审计。
- **COMMON-01-3**：本轮只做事实登记；需与 `verify-release` 线/发布线在干净环境复跑后再签。
- **COMMON-01-4**：明确标 ⬜，待发布与外部使用；不以 dogfood 替代。
- **COMMON-01-5**：随 18 章修复、教程迁移、README/Lead 文档更新后复核；本清单可作为“已知不实/陈旧项”台账。

## 7. 二期更新（2026-12-22 下午；R-07 / R-02 / R-01）

- **R-07（许可证口径）**：Lead 已把三环 COMMON-01-1 从“最终 MIT”改为 **MITNC-1.0（D92；source-available，非 OSI 开源）**；本文件 §0/§1 已同步。无剩余冲突；发布前仍按“逐仓 LICENSE/依赖许可/SBOM 最终确认”。
- **R-02（诊断码 extras 分诊）**：28 个 extras 已分诊并写入 18 §4.5（10 前缀 / 11 工具级 / 1 运行期 `E-CAP-REVOKED` / 6 规划·占位）；`codes::ALL` 仍 102，未改源码；`gen-diag-list.ps1 -CheckOnly` 仍 0（extras 作为 info 记录）。
- **R-01（18 章对齐）**：18 §5/§8/§9/§10/§11 已由 `docs-delivery`（Lead 授权）对齐；`contract-all -CheckOnly` 0 fail；证据 `gl-07-contract-diff-2026-12-22.*`（`git_head=711d8f2a`）；待 Lead 评审 18 diff 后合并。
- **COMMON-01-1..5 状态未变**：1 🟡（LICENSE 一致+口径已统一，待发布前确认）；2 🟡（源码级证据；无发布物审计）；3 🟡（历史证据；未复跑）；4 ⬜（无发布/无外部用户）；5 🟡（18 漂移已修；教程/README 已更新；仍待 Lead 文档统一）。

## 8. 复现/核对命令（只读）

```powershell
# LICENSE 一致性（10 仓）
Get-ChildItem 'C:\Users\20823\Desktop' -Directory | ForEach-Object { $l = Join-Path $_.FullName 'LICENSE'; if (Test-Path $l) { "{0} {1}" -f (Get-FileHash $l -Algorithm SHA256).Hash, $_.Name } }

# 源码级网络/遥测扫描 + crate 直接依赖
Select-String -Path 'crates\**\*.rs' -Pattern 'TcpStream|UdpSocket|std::net|reqwest|hyper|telemetry|analytics|sentry|api_key|https?://'
Get-ChildItem crates -Directory | ForEach-Object { $c = Join-Path $_.FullName 'Cargo.toml'; if (Test-Path $c) { $_.Name; Get-Content $c -Encoding UTF8 | Select-String -Pattern '^\[dependencies\]' -Context 0,12 } }

# 历史复现/SBOM/验收证据（只读）
Get-Content docs\l9.5\linux-elf-repro.json -Encoding UTF8
Select-String -Path docs\l7\acceptance-18.8.md -Pattern 'SBOM|SHA256|sbom|可复现' | Select-Object -First 20
Get-Content dist\sbom.ps1 -Encoding UTF8 | Select-Object -First 40
```
