# GL-07 / R-04：BI 单一源 + 生成化 + `git diff --exit-code` 防漂移（task-132；D375/D376；2026-12-27；GL-07 仍未关闭）

> 角色：并行 AI-1 `docs-delivery`（task-132）。Lead 决定（D375，task-131 验收 D376）：**R-04 不 waiver**；由 docs 实现 BI 单一源/生成化 + `git diff --exit-code` 校验；保留 **9 source-missing planned/未实现**；不关闭 GL-07；仅 docs/scripts；无付费（本地/公开）；`[skip ci]`（未改核心/CI）。**不代签/不预判 v57；不写 Gate-L/1.0/发布。**
> **结论**：**R-04 单一源/生成化已实现并本地验证**（03 §5 = 权威源；18 §7 生成块 + 索引 JSON；`-CheckOnly` 0 fail/0 warn/2 info PASS；`-VerifyDrift` `git diff --exit-code` exit 0；正/负漂移测试均按预期）；**GL-07 仍未关闭**（R-04 实现待独立/verify 复核；`contract-all` 当前 `warn=binary_stale` 因 B10 R22 WIP，非本改动；9 source-missing 仍 planned/未实现；GL-05/06/07 仍 0/3 可签核）。

## 1. 方案（单一源选择与边界）

- **权威源**：`设计文档/03-关键词、属性、内建名与语法总表.md` **§5 BI 表**（32 行 BI-01..BI-32；含全部 85 个可解析名、类别、规则、状态）。**03 不修改**（Lead-owned；本线只读）。
- **生成目标 1**：`设计文档/18-附录：诊断码、属性、关键字、CLI总表.md` **§7** 的 `BI-INDEX` 生成块（`<!-- BI-INDEX:BEGIN ... -->` … `<!-- BI-INDEX:END -->`）；表含 **BI 编号 / 形式·名称（全部）/ 类别 / 状态（据 03 §5）**；旧分类表被替换为生成块（历史保留在 git/旧归档）；§7 标题/计数（32 条/BI-01..32）、§1 声明、R-11/history 注保持。
- **生成目标 2**：`docs/l9.5/gl-07-bi-index-2026-12-27.json`（确定性；无时间戳/git_head；含 authority（03 §5 ids/names）、target（18 §7 生成块 SHA256）、counts、source_missing、9 planned、32 行 BI 明细、policy/verify）。
- **源码集只用于归类**：9 source-missing（`Arc` `Cell` `CStr` `c-str` `fmt::write` `log` `MaybeUninit` `Rc` `RefCell`）在生成块里显式标 **planned/未实现（source-missing）**，**不写成已支持、不补 BI、不伪造**；BI 仍是 32 项概念索引（源码另有 83 个内建函数名不在 BI 表；不因此扩 BI）。
- **防漂移**：`scripts/contract-bi.ps1` 扩展（不改 03/核心/CI/教程/HTML/18 其他）：
  - `-Sync`：从 03 §5 重新生成 18 §7 生成块 + 索引 JSON（保留 18 的 BOM/EOL；JSON UTF-8 无 BOM/LF）；
  - `-CheckOnly`（CI 既有 task-124 步骤调用）：**只读**；新增 `bi_single_source_block_drift` / `bi_single_source_json_drift` / `bi_single_source_block_missing` / `bi_single_source_json_missing`（**fail**）与 9 planned 集合 warn；现有 fail/warn/info 逻辑保持；
  - `-VerifyDrift`：只读校验 + `git diff --exit-code -- <18> <索引 JSON>`（0 = 无漂移；非 0 退出 1）；
  - 既有 `-OutDir/-Label` 报告保留（scope/口径更新为单一源；旧 `gl-07-bi-contract-2026-12-27.*` 为 R-04 前历史保留）。
- **CI**：未改 `.github/**`/`check.ps1`；task-124 已把 `contract-bi -CheckOnly` 接入 CI（run `52097317089` 4/4）；本改动后该既有步骤即会校验生成块/JSON 漂移（下一次全量 CI 实跑验证）。

## 2. 改动文件（4 文件；未改 03/核心/CI/教程/HTML/18 其他）

| 文件 | 改动 |
|---|---|
| `scripts/contract-bi.ps1` | +单一源生成/Sync/VerifyDrift/漂移校验与报告更新（向后兼容 `-CheckOnly`/`-OutDir`） |
| `设计文档/18-附录：诊断码、属性、关键字、CLI总表.md` | **仅 §7**：旧分类表 → `BI-INDEX` 生成块（生成 SHA256 `f79ac4e1b23c680ab8901ba5d54c86c01395e10871b4d2876bf73bd9b8df3319`）；新增 R-04 说明（9 planned、不关 GL-07）；其余不动 |
| `docs/l9.5/gl-07-bi-index-2026-12-27.json` | 生成的 BI 单一源索引（25,249 B；32 行/85 名/9 planned） |
| `docs/l9.5/gl-07-r04-bi-single-source-2026-12-27.md` | 本报告 |

## 3. 验证结果（2026-12-27 19:4x；本地；无付费；B10 R22 WIP 期间）

1. **`contract-bi -Sync`**：`SYNC: wrote 18 §7 BI-INDEX block (sha256=f79ac4e1...)+ docs\l9.5\gl-07-bi-index-2026-12-27.json`；重跑 `-Sync` 幂等（同 SHA、无新增改动）。
2. **`contract-bi -CheckOnly`**：`03 rows=32 ids=1..32 names=85 | 18 §7 ids=32 names=85 | source funcs=126 types=31 forms=3`；`single-source: 03 §5 -> 18 §7 block + JSON: PASS (block_sha256=f79ac4e1...; planned=9)`；**`RESULT: 0 fail, 0 warn, 2 info -> PASS`**（2 INFO：9 source-missing、source_only_functions；与 R-04 前一致）。`-CheckOnly` exit 0。
3. **`contract-bi -VerifyDrift`（staged 后）**：`DRIFT: git diff --exit-code -- 18 + index JSON -> exit=0`；exit 0。
4. **负向漂移测试（已恢复）**：①改 18 生成块 1 处 → `1 fail bi_single_source_block_drift`、exit 1；恢复 → 0/0/2；②改索引 JSON 1 处 → `1 fail bi_single_source_json_drift`、exit 1；恢复 → 0/0/2。证明 `-CheckOnly` 能拦截手改/漂移。
5. **`contract-all -CheckOnly`（当前树）**：`fail=0 warn=1 info=5 PASS`；WARN=`binary_stale`（lanc 19:45:31 旧于源码 19:46:53；B10 R22 构建中；**非 18 §7/本改动**，contract-all 不读 §7；task-127 fresh 0/0/5 @19:41 仍为最新正式 fresh）。未改 diagnostics/attrs/keywords/cli。
6. **9 source-missing**：仍为 `Arc, Cell, CStr, c-str, fmt::write, log, MaybeUninit, Rc, RefCell`；生成块与 JSON 均标 planned/未实现；未补 BI、未写成已支持。

## 4. 残余/边界（不写成已关闭）

- **GL-07 仍未关闭**：R-04 实现完成**待 independent/verify 复核**（本线不自行关闭/不代签）；`contract-all` 当前 `binary_stale` 需 B10 最新构建后复跑（非 R-04）；生成化仅覆盖 **BI 索引**（18 §7 生成块 + JSON）；属性/CLI/诊断码仍为只读对照（`contract-all`），非全量生成化；18 的 §7 之外内容与 03 仍人工维护。
- **生成块维护规则**：改 03 §5 后运行 `scripts/contract-bi.ps1 -Sync` → `git add` → `-VerifyDrift` 应为 0 → 提交；**勿手改 18 §7 生成块**（CI `-CheckOnly` 会 fail）。
- **旧证据**：`gl-07-bi-contract-2026-12-27.*`（R-04 前）保留为历史；本次未另写新的 contract-bi OutDir 归档（结果见本报告；需要时可复跑 `-OutDir docs\l9.5 -Label gl-07-bi-contract-2026-12-27-r04`）。
- **B10 非 B9**：B10 21/40；R15–R19 CI 待回填；R20 全量门未跑；R22+ GAP-03；A57（D372 FN；R14 收紧；task-129/133 verify 待）；不写 R22+ 结果；不混入 B9 clean。
- **不宣称**：GL-07/GL-05/GL-06 关闭；Gate-L 通过；1.0 完成；已发布/已 tag；R-04 已由独立复核接受；9 source-missing 已支持；clean 40/40/P36 clean/IR-83 关闭；B10 结果混入 B9；不代签/不预判 v57；P0 不 waiver；L2。
