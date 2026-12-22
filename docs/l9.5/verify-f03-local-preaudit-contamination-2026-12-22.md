# F-03 本地 Windows 候选集污染事件（verify-release 只读发现；2026-12-22 20:2x）

> 角色：并行 AI-2 `verify-release`（task-14 续）。**只读发现**（未改 dist/资产/CI/核心）。Lead：观察期未退/B4-R7；skip/count 审计未做；F-01 保持；不重下资产；不改 CI/核心；只 add 自己范围；不写通过。
> 背景：`verify-release-readiness` p11（HEAD `404c0fe9`/`32309a41`，20:17–20:18 采样）出现 **REL-02=DEFECT、GL10-S4=DEFECT**（DEFECT 4：GL10-S4/GL11D-06/REL-02/REL-06）；经查为**本地 `dist/out` 被 F-02 Inno smoke 夹具替换**，非瞬时/非采样误报（20:23 复查仍在）。

## 1. 事实（20:17–20:24 只读核对）

- **`dist/out` 当前内容**（20:23）：
  - `man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip` 143.03MB（19:30:05；manifest commit=`0c7224aa`；与 SHA256SUMS 一致）
  - `man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip` 1.69MB（19:23:14；commit=`0c7224aa`；与 sums 一致）
  - **`ManLang-Setup-0.1.0-x64.exe` 2.01MB（2,104,308B，20:17:02）**、**`ManLang-Setup-0.1.1-x64.exe` 2.01MB（2,104,309B，20:17:05）** ← **F-02 Inno smoke 夹具 Exe**（不是候选安装器）
  - `SHA256SUMS` 327B（19:32:37；仍列旧真候选 Inno `788f5538…` 85.56MB 的 hash）
  - → **真候选 Inno（85.56MB，`788f5538…`，19:32:34）已不在 `dist/out`**；0.1.0 夹具 hash 不匹配 sums；0.1.1 未列入 sums。
- **`C:\Users\20823\Desktop\Man大文件\构建产物\Man语言开发\dist-out`** 同步为夹具（0.1.0/0.1.1 2.01MB）→ 备份副本也已污染。
- **全盘搜索 >50MB 的 `ManLang-Setup-*.exe`（Man大文件/dist/%TEMP%）**：**未找到** → 真候选 Inno 本地无备份（`dist/out` 旧 85.56MB 被覆盖/移走；修复 AI 475 消息只提 `dist/stage` 事故修复，未提 Inno/`dist/out` 恢复）。
- **`dist/stage` 已恢复**（修复 AI 475；`81cdbc9a`）：449 文件（448 清单文件 + manifest）、manifest commit=`0c7224aa`、kind=`portable-zip-full`、files=448；本线 `install-verify-artifacts -PackageDir dist\stage -ExpectCommit 0c7224aa -Strict` → **exit 0 / OK**（`verify-f03-stage-recheck-2026-12-22.json`）。
- **修复 AI 475 已修脚本根因**：旧 `inno-upgrade-smoke.ps1` 移动真实 `dist\stage`（遇 clang.exe 占用失败→stage 残缺）；新脚本改 **TEMP 布局**（`$T\layout\{windows,stage,out}`），"永不触碰真实 stage"；但 **20:17–20:19 的夹具 Exe 已在真实 `dist/out`/Man大文件副本**（旧版或本次运行残留），**真候选 Inno 未恢复**。
- **时间线**：19:32:34 真候选 Inno 写入 → 19:32:37 SHA256SUMS → 20:17:02/05 真 Inno 位置被 2.01MB 夹具替换 → 20:17–20:18 p11 采样 → 20:19:54/56 夹具再次写入（mtime）→ 20:23 仍为夹具。
- **修复 AI 可能仍在跑**（powershell 进程；未触碰）。

## 2. 影响

- **本地 F-03 候选 Windows 集（pre-audit）失效**：`dist/out` 不再与 `SHA256SUMS` 一致；真候选 Inno 缺失 → `REL-02=DEFECT`；`GL10-S4=DEFECT`（本地产物不一致/无稳定可回滚候选）；`verify-release-readiness-2026-12-22-p11.json`：**EVIDENCE_PRESENT 1 / PARTIAL 19 / MISSING 2 / ENV_BLOCKED 4 / BLOCKED 1 / DEFECT 4**（与 p10 的 PARTIAL 21/DEFECT 2 差异完全由此引起）。
- **p10→p11 差异说明**：p10（20:15 采样）时 dist/out 仍一致（PARTIAL 21/DEFECT 2）；p11（20:17–20:18）命中污染（DEFECT 4）；**p11 是对当前真实状态的正确反映，非误报**。
- **不影响**：`dist/stage`（已恢复；Strict OK）；Linux 预审（8a7c77e5 快照，pre-audit only）；skip/count 审计；候选 C/IR-19（本来候选须一致 CI/dev-latest 集，本地重建仅 pre-audit；候选未冻结）；F-01 仍 OPEN；F-04 待。
- **对 F-01/F-03**：F-01 最小关闭条件（本地 pre-audit 已满足）所指的本地候选集**当前被破坏** → 在恢复前不应作 F-01 关闭依据（F-01 本已保持 OPEN）。

## 3. 建议（交 Lead/修复 AI；本线不改 dist）

1. **恢复/重建真候选 Inno**：`dist/stage` 已恢复（448/0，0c7224aa；Strict OK）→ 用修复 AI 的 Inno 构建脚本从 stage 重建 `ManLang-Setup-0.1.0-x64.exe`（期望 85.56MB/`788f5538…`；若构建可复现则同 hash，否则需重新记录 hash/SHA256SUMS 并重跑 `-Strict`/provenance/安装 smoke）；或从 CI/备份找回（本机全盘未找到 >50MB 备份）。
2. **清理夹具 + 防回归**：`dist/out`/`Man大文件 dist-out` 移除 `ManLang-Setup-0.1.1-x64.exe` 与 2.01MB 夹具；确认 Inno smoke 夹具只写 TEMP（`81cdbc9a` 已改），并断言真实 `dist/out` 不被写入（hash/mtime 守卫）。
3. **恢复后本线复审**：`install-verify-artifacts -ArtifactsDir dist\out -ExpectCommit 0c7224aa -Strict` + provenance + stage；readiness 重跑；p11 保留为污染事件证据。
4. 候选 C 仍须 >`a7ae78bf` 且含 `f32dc2ca`（IR-19）；一致集重发（F-05/CI）优先；本地重建仅 pre-audit。

## 5. 恢复与复审（20:46–20:50；只读）

- **修复 AI 已恢复（20:46）**：从已恢复的 `dist/stage`（448/0；`0c7224aa`）重建真 Inno → `ManLang-Setup-0.1.0-x64.exe` **85.56MB / 89,712,234B / `788f5538…`**（20:46:12；**与污染前 hash 完全一致 → 可复现**）；**夹具 0.1.1 已清除**；`SHA256SUMS` 20:46:16 重算（Inno `788f5538…`、portable `a377b477…`、full `c0c73c49…`）；`Man大文件\构建产物\...\dist-out` 副本同步恢复（真 Inno 85.56MB；无 0.1.1）。
- **本线复审（20:50）**：
  - `install-verify-artifacts -ArtifactsDir dist\out -ExpectCommit 0c7224aa -Strict` → **exit 0 / OK（findings 0）**（`verify-f03-artifacts-recheck-2026-12-22.json`）；
  - `dist\provenance.ps1 -ArtifactsDir dist\out -Commit 0c7224aa -Strict` → **exit 0（assets=4、sums_ok=True、unlisted=0）**（`verify-f03-provenance-recheck-2026-12-22.json`）；
  - stage 复审 OK（`verify-f03-stage-recheck-2026-12-22.json`）；full/portable hash 未变（`c0c73c49…`/`a377b477…`）。
  - readiness p13（20:49）：**EVIDENCE_PRESENT 1 / PARTIAL 21 / MISSING 2 / ENV_BLOCKED 4 / BLOCKED 1 / DEFECT 2**（DEFECT=GL11D-06、REL-06；REL-02=PARTIAL、GL10-S4=PARTIAL）——污染已消；p11/p12 保留为事件证据。
- **结论**：**本地 F-03 候选 Windows 集（pre-audit）已恢复并复审 OK**；但仍 **pre-audit only**（D107：候选 C 须一致 CI/dev-latest 集；>a7ae78bf 含 f32dc2ca/404c0fe9/34ce4f98；未冻结）；**F-01 仍保持 OPEN**（待 F-03 余项 + independent + F-04 + IR-20/事件记录）；F-03 未全关；F-04 待；**事件记录保留**（IR-20 本地 pre-audit 曾标废）；**smoke 永不写真实 dist/out 的守卫**与修复 AI 事件记录待确认（475 已改 TEMP 布局；本次污染源为旧版/残留）。
- **边界**：本线仅只读复审；未改 dist/Man大文件/CI/核心；未重跑安装器/Inno；不替 Lead/independent 关闭事件/IR；不写通过；候选 C 未冻结。

## 4. 边界

- 只读发现：未改 `dist/**`/Man大文件/CI/核心/他线 WIP；未跑 cargo/构建/安装器；未删夹具；未替修复 AI/Lead 修复；不写通过；VM≠真机；候选 C 未冻结；F-01 保持 OPEN；F-03 未全关；F-04 待；IR 结论归 independent/Lead。
- 关联：`verify-release-readiness-2026-12-22-p11.json`/`p12`、`verify-f03-stage-recheck-2026-12-22.json`、`docs/l6/repair-475-*`（修复 AI 事故说明）、`docs/l7/release-fault-injection-smoke-inno.md`、`parallel-verify-requests-p5-2026-12-22.md` §12、`verify-evidence-package-index-2026-12-22.md` §5.10。
