# 待修专项第 312 轮：§18.8 安装验收五次复核回填（R36 收口/dev-latest/CI；未重跑打包安装器）（2026-12-19）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339）。
> 轮次：第 312 轮 = 项目 **170/200**（窗口 13/40）。
> 来源：待修 §3.2「§18.8 安装验收（仍开放项）」——`docs/l7/acceptance-18.8.md` 状态停在 290 轮（四次复核）；R33–R36 收口、310/311 修复、dev-latest/CI 事实需回填（文档修复）。
> 范围：`docs/l7/acceptance-18.8.md`（状态头 + 新增 §0.4）；提交 `9ce1587`（基于 `9538a0b`；R37 WIP 未触碰）。

## 1. 更新内容（`docs/l7/acceptance-18.8.md`，+23 行）

- **状态头**：在 280/285/287/290 四次复核后新增 **2026-12-19 五次复核（修复 AI 312 轮）**：R36 收口 `5af7b17`（官方门 1491；P-51 最终测试 **1493**）；23:41 核对 dev-latest 一致（5/5、3/3；= 310 `1b7ee4e` release）；R36 收口 release 随后覆盖（23:51 中间态，以最终为准）；R35 release `3ca50ca` 为并发取消（非失败）；开放项不变 → §0.4。**修正**：编辑时误把四次复核行前缀替换（行被拼坏），已按 `git show HEAD` 原文恢复四次复核行并另起五次复核行。
- **新增 §0.4 五次复核**：
  - **口径**：只核对发布/CI/测试/清单状态；**不重跑** `dist/package.ps1`/`inno-smoke`/`make-deb`/`make-rpm`/QEMU 安装往返 → **§1 的 PASS/PARTIAL/SKIP 结论不变**（270–290 实测沿用）。
  - 主线/测试：R36 `f45bf32`+`5af7b17`（门 1491；P-51 最终 1493）；R37 进行中（GAP-07 第五刀/HashMap 第二刀/Box）；Gate-L 未过、无发布。
  - dev-latest：23:41 一致（`SHA256SUMS` 514 B/5 行 5/5、`SHA256SUMS-linux` 291 B/3 行 3/3；updated 15:37:31Z；310 `1b7ee4e` release）；23:51 起 R36 收口 release 覆盖中（linux 15:46:57；windows/`SHA256SUMS` 15:37:31）→ 以最终为准（下一轮复核）；release 并发取消≠失败（R35 `3ca50ca` CI success/release cancelled；`1a562ca` 更正；R34 `8b3e472` CI/release success）。
  - 近期修复对重复运行稳定性的支撑（308 D11 pid 隔离、310 D10 优雅收尾、311 LSP 启动清扫死 PID 目录、309 子命令 `--help` 统一含 `new --help` 不再建目录与 doctor `D1–D16`）——不改 §18.8 判据/包内容。
  - 仍开放（未变）：干净 Windows VM 端到端；rpm 的 Fedora/RHEL 实机；Windows arm64；Android（可选）；网络隔离；target 包 §18.4b；干净 Linux full 独立 VM；1.0 冻结前须全绿或 waiver。

## 2. 验证 / 诚实边界

- 本轮为**文档复核**：未运行打包/安装器/QEMU 安装往返；`acceptance-18.8` 的 §1 表、§0.1–§0.3 实测数据未改；新增信息全部来自本轮实际查询/记录（R36 收口 commit 说明、GitHub API 认证查询 dev-latest/资产 digest、各轮证据）。
- `git diff --stat`：`docs/l7/acceptance-18.8.md` +23/−0；`git show 9ce1587 --stat` 仅该文件；base=`9538a0b`；只 `git add` 自己的 1 文件；R37 WIP 未触碰。
- 未在此文件写死「当前测试数」为永久值：标注为 R36 收口 P-51 最终 1493（时点快照），并注明以 `status/manifest.json` 为准。

## 3. 计数 / CI / 发布

- **计数**：当前 **1493**（R36 收口 P-51 最终；门 1491 + 310 cli 2）；311 cli +1（`5f6819e`）→ **下一门预期 1494**（R37 另计）；312 仅文档、不增测试；`dap` 74、`cli` **20**、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **CI/发布（23:41–23:52）**：23:41 dev-latest 一致（15:37:31Z；5/5+3/3 OK）；23:51–23:52 中间态（R36 收口 `5af7b17` release in_progress：linux 15:46:57 已更新；windows/`SHA256SUMS` 15:37:31）→ 下轮核最终；`1a562ca`/`6d4d4ce` CI success；`5f6819e` CI in_progress/release pending；`9538a0b`/`9ce1587` CI 触发。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 4. 待修 / 边界

- **待修回填暂挂**：311 与 312 待修条目因 R37 持锁（23:41:17 起）合并下轮回填（脚本已备：311=169/200、312=170/200、窗口 12–13/40、最近更新 48/49、计数 1493→1494、§18.8 五次复核、LSP 清扫、临时目录卫生条更新）。
- `acceptance-18.8` 的 §0.4 中「R36 收口 release 最终态」为 23:51 中间态记录，下一轮（313）核对最终后如需可在 §0.4 追加一行/或由后续轮更新；本轮不预写未验证结论。
- 其它：R37 WIP 未触碰；`lanc-tests`/`lanc-checks` 静态目录未清；子命令帮助只认紧跟子命令首个参数；其余 DAP/`lanc test`/§18.8 开放项不变。
