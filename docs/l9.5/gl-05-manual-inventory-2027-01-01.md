# GL-05 手册/清单/教程缺口盘点与补齐记录（2027-01-01；D514/D515 并行车道 manual-writer；只写文档；GL-05 未关闭）

> 角色：manual-writer（D515 并行车道，仅 GL-05 文档；写域 `docs/manual/**`、`docs/l9.5/gl-05*`、`docs/l9.5/parallel-docs-*`、`docs/l9.5/open-issues-2027-01-01.md` 追加、必要时 `scripts/manual-*`）。**只写文档，不改 Man 编译器代码，不勾 Gate 清单、不自行关闭 GL-05/Gate/IR、不代签**。
> 阶段：D514/D515 清单优先（逐项补文档 → 轻量自检 → 提交；不跑全量 `scripts\check.cmd` / 完整 conformance / QEMU / 探针 / 性能 / CI 等待）。
> 时点：2027-01-01 14:0x（Asia/Shanghai；执行更新见 §6）。初始快照 HEAD `910e46061`（GL-04b S2）；撰写期间 b29 连续提交 S3 `b746f7f52`、S4 `db5f56283`、S5 `6bc60d69d`、S6 `1042ce592`（`target/debug/lanc.exe` 14:05:50 实测含 S1–S5；以 b29 最新提交为准）。**GL-05 当前未关闭（GL-05/06/07 = 1/3，仅 GL-07 CLOSED F1）；Gate-L NOT_PASSED；1.0 未完成。**

## 0. 一句话结论

GL-05 的“教程 + 示例集 + 不变量 + UART（QEMU 目标机）”已有较厚基础（教程 v0.3.3 / 12A、示例 34/34、完整块 11/11、片段 39、QEMU 8/8）；**最大缺口是“参考手册 01–13 仍只在 README 目录里”**（README §2 表 01–13 全部标 ⬜ 骨架）、**完整清单没有一份用户可见的源码对照生成页**（27 关键字/属性/BI/CLI/诊断码散落设计 18 + 教程附录 A–E，且附录 B/C 落后于当前源码）、**教程对 GL-04b 用户泛型仍写“尚未实现”**（S1 `af11c4165` 已落泛型函数；S2 `910e46061` 已落泛型 struct；S3+ 未落）、**布局（size_of/align_of/offset_of/repr）无专节**。本批按此顺序补：①自动生成完整清单；②教程 v0.3.4（GL-04b 当前/规划、布局专节、附录修正）；③参考手册 01–13；④不变量状态注；⑤逐例校验证据。

## 1. GL-05 清单逐项（`规划清单/Man三环Gate清单.md` L133–L142；本线不勾选，只列现状）

| # | 判据 | 已有证据（2027-01-01 复核） | 缺口（本批可补/不可补） | 本批 |
|---|---|---|---|---|
| 1 | 只读文档能写代码：语法/类型/布局/失败语义/unsafe/能力/工具链 | 教程 00（v0.3.3）覆盖主线；14–18 章 | **01–13 参考手册章节缺失**（README 仅目录，均 ⬜）；无“只读文档→可写代码”独立试用；布局无专节 | **补 01–13 参考手册（草稿，标 ✅/🟡/⬜）**；不宣称“只读能写代码”已证 |
| 2 | 完整清单：27 关键字、属性、BI-01..32、概念/术语、工具命令、诊断码；与源码对照、不手写第二份 | 设计 18 §3.0（生成；撰写期间 103→**104** 随 S5 增 `E-TRAIT-BOUND`）、§5 属性、§6 关键字、§7 BI-INDEX（生成）、§8 CLI；`contract-all` 0 fail；`contract-bi` 0 fail/1 warn；教程附录 A/B/C/D 为手写摘要 | 手册侧无“完整清单”；教程附录 B 把 `#[test]` 标 ⬜、附录 C 缺 BI-31/32 与 2026-12 后新增内建；BI 是 32 项概念索引（源码 131 函数/33 类型，`Once`/`SpinLock` source-only WARN） | **新增 `docs/manual/19-complete-list.md` + `scripts/manual-index.ps1`（生成/校验；104 码）；重生成不改源码/设计 18** |
| 3 | 零基础教程（HTML/维护源/生成器）+ 每节“概念→例子→预期/错误→常见坑”+ ✅/⬜ + 可校验 | 教程 v0.3.3（113,419 B）；HTML 263,565/`ae773781…`@2026-12-27 19:25:08；归档 28/28（历史）；示例 34/34、完整块 11/11、片段 39（28/28） | GL-04b S1/S2 未进教程（§8.4/§12 仍写“未实现”）；附录 B/C/D 滞后；布局无专节；B10–B13 未进教程（仅 12A B9） | **教程 v0.3.4 小增量**（不重写全文）；重建 HTML、记录新大小/SHA；旧归档不删 |
| 4 | 教程覆盖：变量…所有权/借用/unsafe/asm/Cap/MMIO/中断/包/工具链/UART | 教程 §1–§11 覆盖清单全部；§12 未完成能力；QEMU 8/8 | 布局专节缺；用户泛型当前状态过时；`mod` 仍整体未实现（教程已如实写 ⬜） | **已补 §2.8 布局；§8.4/§12 用户泛型按最终 S1–S5 已落地更新（见 §6）** |
| 5 | 每个关键字/内建/概念在教程或附录至少一个解释 + 例子 | 教程附录 A（27 关键字解释）、附录 C（常用内建）、附录 D（概念）、§1–§9 例子；示例集 34 例 | 无逐项“解释+例子”的机器可查映射；部分关键字（`extern`/`mod`/`asm`）例子分散且部分为 ⬜/受限 | **19 完整清单**给关键字→教程附录 A 解释 + 示例文件/章节指针；BI→教程/03；概念→附录 D；不伪造未实现例子 |
| 6 | 第一个 UART 驱动教程（x86 freestanding/QEMU；空目录到串口输出） | 教程 §11 + `examples/qemu/uart.man`→`BLM`；`lanc new`→`build --freestanding`→QEMU `BLM`；QEMU 8/8；CI blocking（历史）；真机/arm64/干净 VM ENV_BLOCKED | 本批未发现内容缺口；不重跑 QEMU（D514 禁止）；真机/干净 VM 非文档可解 | **核指针即可；不改**；边界如实 |
| 7 | 不变量清单 | 15 章 INV-01..10 + 四条红线 + §15.6 B9 边界；权威 01/22；GAP-03/07/25 OPEN | 缺 2027-01-01 当前状态注（D514/D515、B10–B13/GL-04b 未覆盖说明、新参考手册指针） | **15 §15.7 小增量注**（不加新不变量、不写已证明） |

**不在本线范围/不可解**：P0 GAP-03/07/25 收口、GL-04a/04c/04b 实现、GL-08/GL-11、clean VM/真机/arm64、独立“只读能写代码”验证、Lead 签核；B10–B13 语义逐条进教程（仅 12A/B9 已入；本批不追未收口批次）；`Once`/`SpinLock` 是否进 BI 表（设计 03/18 属 Lead/GL-07，见 §4 请求）。

## 2. 本批轻量自检基线（2027-01-01；只读脚本；不跑全量门/CI/QEMU）

| 检查 | 结果 | 说明 |
|---|---|---|
| `scripts/contract-all.ps1 -CheckOnly` | `fail=0 warn=1 info=5 -> PASS`；diagnostics 103 codes/27 extras/0 missing；attrs/keywords/cli PASS | 只读；GL-07 既有状态，非本线关闭 |
| `scripts/contract-bi.ps1 -CheckOnly` | `0 fail, 1 warn, 2 info -> PASS`；03 32/85; 18 §7 32/85；source funcs 131/types 33；source-missing 9（planned）；source-only types `Once`/`SpinLock`（WARN） | 同上；本线不改 03/18 |
| `scripts/manual-verify.ps1 -CheckOnly` | **34 passed / 0 failed** | 19 正例 + 15 负例；宿主 |
| `scripts/manual-tutorial-check.ps1 -CheckOnly` | **PASS**（11 完整 `fn main` 块） | 教程 v0.3.3；改教程后重跑 |
| `scripts/manual-fragments-check.ps1 -CheckOnly` | **0 failed invariants**（fences 126；complete-main 11；blocks 63；fragments 39） | 脚本会写 `gl-05-fragments-2026-12-22.json`；本线不提交该旧名证据 |

## 3. 本批提交计划（逐块 commit+push，小增量，docs-only `[skip ci]`）

1. **B0 盘点**：本文件（`docs/l9.5/gl-05-manual-inventory-2027-01-01.md`）。
2. **B1 完整清单（生成）**：`docs/manual/19-完整清单（源码对照）.md` + `docs/manual/19-完整清单.template.md` + `scripts/manual-index.ps1`（`-Sync`/`-CheckOnly`/`-JsonOut`；只读提取设计 18 §3.0/§5/§6/§7/§8 + 教程附录 A/D，对照 `token.rs::KEYWORDS`/`diag.rs::codes::ALL` 计数）+ 生成证据 `docs/l9.5/gl-05-manual-index-2027-01-01.json`。
3. **B2 教程 v0.3.4**：`00-零基础教程.md` 小增量（§2.9 布局；§8.4/§12 用户泛型当前/规划；附录 B/C/D 以当前源码为准；文首版本注）；重建桌面 HTML、记录大小/SHA；更新校验证据（manual-verify / tutorial-blocks / fragments / fragments-check）；不删旧归档/旧证据。
4. **B3 参考手册 01–13**：13 个新章节（草稿；✅/🟡/⬜；每章概念→最小例子→预期/错误→常见坑；引用教程/14–18/19）；`scripts/manual-reference-check.ps1` 校验 `man` 完整块 + 证据 JSON。
5. **B4 不变量/README/请求**：15 §15.7 状态注；README §2 章节表与当前版本/证据/指针；`docs/l9.5/parallel-docs-requests-2027-01-01.md` 记录请求/剩余；如发现文档-源码不一致追加 `open-issues-2027-01-01.md`（只追加）。

## 4. 需要 Lead/其他线确认的事项（本线不自行改）

- **教程附录 B/C/D 与源码不一致**：附录 B `#[test]` 标 ⬜ 规划、缺 `#[blocking]`；附录 C 缺 BI-31/32 与 `spin_*`/`once_*` 等；附录 D 用户泛型写 ⬜。本批在教程内直接修正（文档写域内），并在 19 生成清单标明以 18/源码为准；HTML 随之重建（旧归档保留）。
- **`Once`/`SpinLock`（源码 builtin types）不在 03 §5 BI 表**：`contract-bi` WARN `source_only_types`；属 GL-07/设计 03 的 BI 单一源决定（本线不改 03/18/BI 表；可在 19 中注明 source-only 存在、不写成 BI 条目）。
- **B10–B13 语义已进教程/15（B5）**：教程 §12B + 15 §15.8 按台账逐轮同步（非 B9；未重跑/未 verify/未独立复核；B10 28/40 停、B11 6/40 停、B12 1/40 停、B13 40/40 收口 clean 0/40；不称 clean）；是否重跑/独立验证待 Lead 后置窗口。
- **“只读文档能写代码”独立验证、clean VM/真机/arm64**：非文档可解，留独立/用户/环境窗口；本批不宣称。
- **GL-05 关闭/Gate 勾选**：Lead 验收；本线不勾、不关、不代签。

## 5. 不宣称

不宣称 GL-05 关闭、Gate-L 通过、1.0 完成、clean、已发布、`只读文档能写代码` 已独立验证、真机/干净 VM/arm64 已跑、GL-04b 收口（由 Lead/验收决定）、B10–B13 已进教程、P0 已收口。所有新增内容为文档草稿/生成对照/轻量校验；未落形态（推演式/用户 trait bound/coherence/方法级泛型等）按 ⬜ 规划标注。

## 6. 执行更新（2027-01-01 14:10；B0–B2 完成，B2b 待提交）

- **B0**：`98c59e792` 本盘点报告。
- **B1**：`776b242ba` 完整清单生成页（首版 103 码）+ `scripts/manual-index.ps1` + 模板 + 证据；**14:08 随 S5 重生成 104 码**（`E-TRAIT-BOUND` 入表；19 为 19,196 chars、`md_sha256=569c2c15d5e791e45413aad479723f8910f23907ea4ad9beba52f212438e6981`；`manual-index -CheckOnly` PASS；`doc_budget` PASS）。
- **B2 / B2b**：教程 v0.3.4 最终 **123,826 B**；HTML **284,494 B / SHA256 `053880d1e0b76a7ad576e38448d942de1067327e859da3d4787494a027eb557c` @14:08:15**；S1–S5 已落地（`af11c4165`→`6bc60d69d`；S6 规范回填 `1042ce592`；是否收口由 Lead/验收决定）；本地 14:05:50 `lanc` 实测：S1/S2 `a=41 sz=16`、S3/S4 `first=40 sum=42 maybe=38`、S5 `a=7 b=true`、`dup::<String>` → `E-TRAIT-BOUND`、布局 `size=12 align=4 len_off=4 flag_off=8`；4 份 `-v034` 证据：manual-verify 34/34、tutorial-check 13/13 PASS、fragments-check 0 failed（fences 128；complete-main 13；blocks 64；fragments 39）、fragments-verify 28/28。
- **漂移已处理**：14:05 观察到 S5 WIP 未提交时 `diag.rs` 104 vs 18 §3.0 103，`manual-index` 失败；S5 `6bc60d69d` 提交 + 18 同步 104 后，14:08 重生成并通过 `104/104` 双向对照；脚本/模板已由 103 改 104。`Once`/`SpinLock` source-only WARN 仍属 GL-07/03（本线不改 03/18/源码）。
- **B3**：`aecc0794e` 参考手册 01–13（13 文件，草稿 v0.1）+ `scripts/manual-reference-check.ps1` + `gl-05-reference-check-2027-01-01.json`（13 章 / 16 `man` 块 / **16 passed**；宿主 `lanc --run`）+ README §2 表（01–13/15/19 状态）+ §46 + `15` §15.7 + `examples/09` 头注释 `formatted_len 20→34` + `parallel-docs-requests-2027-01-01.md`。**不勾 Gate、不关 GL-05、不自称只读能写代码已证**。
- **B3 共享 index 事件（如实）**：`aecc0794e` 因并发 git index 同时带入了 std-host 已 staged 的 G8-0 Pool 分片 4 文件（`docs/l9.5/gl-08-host-std-slice4-2027-01-01.md`、`std/README.md`、`std/crates/man-alloc/src/{lib.rs,pool.rs}`、`std/crates/man-alloc/tests/{pool_contract.rs,pool_no_alloc.rs}`、`std/crates/man-std/src/lib.rs`）。内容未改、未丢失；本线只 `git add` 自己的文件但无法控制共享 index 的并发暂存；未 reset/force；已告知 std-host；记录以 `aecc0794e` 为实际 commit，不重复提交/不删证据。
- **open-issues ISS-20270101-04**：已追加到工作树（`Once`/`SpinLock` source-only BI WARN；P2/OPEN；待 Lead/GL-07）；该共享文件有其他线未提交编辑（ISS-02/ISS-05），本线不整文件抢占提交，待其提交后核对；不阻塞本报告结论。
- **B5-1**：`f2c86000f` 教程 v0.3.5（§8.4.1 const 泛型 v1、§2.8/§6.1 位域 S1、§12B B10–B13 逐轮、GL-04b S6、附录 D）+ 参考手册 03/09/12/13（`09` 加 const 泛型示例）+ 15 §15.8 + 证据（manual-verify 34/34、tutorial 14/14、fragments-check 0 failed [fences 130；complete-main 14；blocks 65；fragments 39]、fragments-verify 28/28、reference-check 17/17）；HTML **315,055 B / SHA256 `8514dc627730de24a6a96794f6588044a7957a6ce312fbb32b38ca57e569780f` @14:21:56**（md 141,746 B；v0.3.4 284,494/`053880d1…` 保留历史；v0.3.5 未归档/未独立复核）；提交按 D517 `--only`，`show --stat` 仅 11 个本线文件。
- **B5-2（B5 提交）**：19 重生成（104 码；27 关键字/30 属性行/32 BI/19 CLI 行/23 概念 + §7 特性快照；`manual-index -CheckOnly` PASS；证据 `gl-05-manual-index-2027-01-01.json` 更新）+ README §2/§47 + 盘点/请求更新；`git commit --only --` 只含本线文件。
- **B8（2027-01-01 14:38；本次）**：GL-05 文档同步 OQ-U-05 位域 **S1–S6 已落、未收口**（执行期间 core-2 落 S5 `b06e31aaa`、S6 `2725a829d`；规范回填 + const 泛型位宽；`bitfields` 14 tests；GAP-28/GL-11a 仍开、GL-05 未关）。教程 **v0.3.6**（§2.8/§6.1 S1–S6 + 完整示例实测 `a=2 b=31 c=12 d=2748 ga=7 gb=31 size=4 wz=1`；§12/§13.10/附录 D；md 148,034 B / SHA `7606bea7…`）；参考 03（位域行/§3.3 示例/失败语义/常见坑）、12、13（reference **18/18**）；**15 §15.9**；**19 重生成 22,159 chars / `699a89dd…`**（104 码；§7 S1–S6 未收口；`-CheckOnly` PASS）；README §2/§48；证据 `-v036`：tutorial **15/15**、fragments 0 failed（fences 132/complete-main 15/blocks 66/fragments 39/planned 3）、fragments-verify **28/28**、manual-verify **34/34**、reference **18/18**、index PASS、doc_budget PASS；HTML **328,928 B / `b86f93cc…`@14:38:17**（v0.3.5 315,055/`8514dc62…` 保留历史；v0.3.6 未归档/未独立复核）；**未改源码/状态/Gate/许可/CI；未删证据；`--only` 仅本线文件**；未改动他人 `gl-05-qemu-verify-2026-12-22.json`。
- **B5 时点/边界**：快照 HEAD `97c272771`（Lead D516/D517 文档 `7096ba166` 不改变语义）；OQ-U-06 `aaae9bd36` 已落（仅 usize/显式实参/`+ - * / %`）；OQ-U-05 仅 S1 `516ed13f8`（语义未实现；S2–S6 由 core-2 推进中，后续以最新提交/计划为准）；B10–B13 仅台账同步未重跑；B14+ 不在本批；GL-04b 是否收口由 Lead；B10–B13 clean 0/未 clean，不称 clean；**不勾 Gate、不关 GL-05、不自称只读能写代码已证**。
- **未做/阻塞（B8 时点）**：clean VM/真机/arm64 教程实跑；独立“只读能写代码”验证；教程 v0.3.6 归档/独立复核；OQ-U-05 剩余（与 C 位域布局交叉验证、真实 MMIO 驱动回归、`const fn` 中位域读写、最终验证/独立复核；S1–S6 已落、未收口，GAP-28/GL-11a 仍开）；B14+ 进教程；B10–B13 重跑/verify/独立复核；GL-05 关闭/Gate 勾选（Lead）；P0 GAP-03/07/25 收口；GL-04a/04c、GL-08、GL-11 实现；性能/全量门/完整 conformance/审计/发布（D514 后置）；B6 evidence/B7 trial kit 中“GL-05 文档仍 S1 快照”过时（需 Lead 授权同步；本线未改 common-01）。
