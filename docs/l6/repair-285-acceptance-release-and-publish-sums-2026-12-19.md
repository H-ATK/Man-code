# 待修专项第 285 轮：§18.8 验收回填（发布流程已补齐）+ `publish-artifacts -UpdateSums`（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 285 轮 = 项目 **143/160**（续期窗口 13/30）。
> 范围：`docs/l7/acceptance-18.8.md`（二次复核）、`scripts/publish-artifacts.ps1`（`-UpdateSums` + BOM）、本证据、待修清单；不改编译器/测试/发布工作流（284 已改并已验）。
> 证据来源：284 release 实跑（`50455598540`/`50456358839`/`50456898785`）+ dev-latest API 查询 + 本机快照新 full 干净 PATH 实测 + `-UpdateSums` 实跑。

## 1. §18.8 二次复核（`docs/l7/acceptance-18.8.md`）

- 状态头更新：280 复核（当时 tests 1406）→ **285 二次复核**（R16 门 1421；当前值以 `status/manifest.json` 为准）。
- 新增 **§0.3 发布流程补齐**：`release.yml` `windows-full` + `linux-full`；release run 表（`50455598540`/`50456358839`/`50456898785` 双绿）；dev-latest 当前资产（R16 构建：Windows full **153,097,601 B** / digest `ac758e5f…`；Linux full **173,713,357 B** / `262d904e…`；`SHA256SUMS` 324 B 3 行；`SHA256SUMS-linux` 106 B）；本机新 full（`ddd33e7`）449 文件 bad=0、干净 PATH 通过。
- 15 条表更新：**#12 → PASS**（full 干净 PATH 由 release 每轮 sanity + slim 可行动错误；边界：installer/deb 仍 slim）；**#14 → PASS**（`SHA256SUMS` 3 行覆盖 deb+full+portable 且与资产 digest 一致；签名按 D48 不做）；#2/#13/#15/#16 文案按现状更新。
- §2 CI 矩阵：加入**发布矩阵**（`linux-full` + `windows-full`，run 证据）。
- §3 结论：PASS = #7/#8/#10/#12/#13/#14；PARTIAL = #1/#2/#3/#5/#15/#16；SKIP = #4/#6/#9/#11；**发布/打包缺口**：①④⑤ 已修（284）；② 更正（`package.ps1 -Full` 已有）；③ Inno/deb slim **仍开放**；仍开放平台/宿主类（干净 Windows VM、Debian dpkg、rpm、Windows arm64、Android、网络隔离、target 包 §18.4b、干净 Linux full E2E）。
- 诚实口径：full 现由 release 构建并随 dev-latest 发布，**不是 1.0/发布**（滚动预发布）；**Gate-L 未过**；installer/deb 仍 slim；干净 Windows VM 等未做；不把“命令层/发布层能跑”写成“安装验收全过”。

## 2. `scripts/publish-artifacts.ps1`：`-UpdateSums`（285）

- 新增 `-UpdateSums`：**只**由 dev-latest 资产 digest 重建并上传 `SHA256SUMS`（Windows 资产：full/portable/deb/Inno；跳过 `SHA256SUMS*`/linux）；普通上传后也自动刷新 sums（使本地 `publish-artifacts` 上传 portable/deb/Inno 后 `SHA256SUMS` 仍完整）。
- 修复编码：文件含中文提示，本机 Windows PowerShell 5.1 读无 BOM UTF-8 会把中文按 ANSI 错位并吞引号 → 恢复 **UTF-8 BOM**（`EF BB BF`；`pwsh` 7 兼容）。
- 实测：`powershell -File scripts/publish-artifacts.ps1 -UpdateSums` → exit 0；`SHA256SUMS refreshed (3 lines)`（`ce80dae4…` deb、`ac758e5f…` full、`baee3aba…` portable）；`uploaded: SHA256SUMS (324 bytes)`；dev-latest 资产仍 324 B（内容一致，无副作用）。

## 3. 当前状态核对（2026-12-19 15:01–15:03）

- HEAD = origin = `1113001`（R16 收口）；**R16**：`6ec6da9`（P0 GAP-03 第三刀：`Shared<T>` 纯数据枚举；`shared_enum.rs` 3 项；QEMU `BLE`；官方门 **1421/398.2s**；`1421 = 1418 + shared_enum 3`；precheck 623/1 ignored、clippy 0）。
- R17 WIP 进行中（`crates/l-hir/src/check.rs`、`lanc/tests/foreach_ownership.rs`、`shared_enum.rs`、`docs/l9.5/gap-03-*` 等；无锁；未触碰）。
- release：`50456898785`（`1113001`）success → dev-latest R16 构建；`50456358839`（`60d8a7d`）success；`50455598540`（`505805c`）success。
- 待修：280 发现 ①④⑤ 已修、② 更正、③ 仍开放；§18.8 条回填为“发布流程已补齐；剩余 ③/平台/宿主类”。

## 4. 仍待修（下一轮起，待修清单 §3.2）

- **Inno/deb 默认 full（D53）或 waiver**：Inno 打 `dist\stage`（slim）、deb 无私有 LLVM；需 full 安装器（Inno 打 full stage / deb 带私有 LLVM）或书面 waiver；
- §18.8 平台/宿主类：干净 Windows VM 双击/免 UAC/升级、Debian/Ubuntu `dpkg -i`、rpm、Windows arm64、Android（可选）、网络隔离、target 包 §18.4b、干净 Linux full 端到端；
- DAP：CFI/多帧、pause、跨平台/裸机、词法块隐藏、move 状态不显示（观察用边界）、已知调试信息限制、`jmp` 链；
- `lanc test` 设计门（`String`/聚合断言 OQ-22；断言宏/参数化/跨文件 fixture）；
- Vec/String/str 小缺口（`vec_iter`/`vec_concat`、`str_split`/`str_replace`、`i64 as char`）；
- 性能 GAP-13、签名（D48 1.0 不做）、UEFI；
- 主线 GL-11a §6.2/GL-11b、P0 GAP-03（R17 进行中）/07/25、§18.4b。
