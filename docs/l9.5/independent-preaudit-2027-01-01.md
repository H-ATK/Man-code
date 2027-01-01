# 独立 AI 预审报告（2027-01-01；D513–D520；清单优先 + 并行阶段）

> **性质声明（必须前置）**：本报告是 **Lead 派出的独立 AI（auditor）预审**，**不是外部人工审计、不是第三方审计、不是签核**；**不代签、不关闭 Gate/IR/GL、不改源码/status/Gate 清单/HANDOFF/AGENTS、不预判 clean/Gate 通过/Gate-L 通过/1.0 完成**。只读为主，仅有界定向验证（见 §4）；不跑全量门、完整 conformance、全量 QEMU、全量 probes、性能、CI 等待；不做外部发帖/邀请/发布。
>
> **快照（含写定后修订）**：2027-01-01 约 14:30–14:43 +08；定向测试运行于 **HEAD `2725a829d`**（S6）的干净源码树；报告初稿提交 `3defa8add` 的父提交已含 `65c48f803`（D520 同步）、`5224c77f0`（B8 位域文档同步）、`39efed859`（fixer 独立复核 ISS-07→FIXED）；本次修订计入上述写定后进展（见 §7）。预审期间 HEAD 从 `d3aaeefa5` 依次推进到 `6d2ac69a4` → `8abf5aed4` → `7919f8d69` → `a3318be78` → `b06e31aaa` → `8e1c9c6ee` → `38b2b6c75` → `2725a829d` → `65c48f803` → `5224c77f0` → `39efed859` → `3defa8add`；**本报告是移动目标上的时点快照**，后续提交以 git 为准。写定时工作区另有：`docs/l9.5/gl-05-qemu-verify-2026-12-22.json` 脏修改、`open-issues` 的修复回填 WIP、verify-runtime 观察文档/JSON 未跟踪、若干历史未跟踪证据/缓存；本报告不评价未提交内容。
>
> **写作用域**：仅本文件（`docs/l9.5/independent-preaudit-2027-01-01.md`）。**未追加 open-issues**：本次未发现未被队列覆盖的既有/超范围 bug（ISS-07 已由 core-2 登记）；本报告发现均为声明/证据/状态/流程/协调类，直接报 Lead。**未改源码/status/AGENTS/HANDOFF/Gate/Gate 清单/他人 WIP**。
>
> **读集与方法**：`设计文档/19` D513–D519（grep/定段）、`19-当前有效决策速查`、`HANDOFF.md`、`status/manifest.json`、`规划清单/Man三环Gate清单.md` 相关段、`docs/l9.5/open-issues-2027-01-01.md`、计划与报告（GL-04b/OQ-U-05/GL-08/GL-11e/GL-05/COMMON-01）；`git show --stat/--name-only/--format` 核对 D513–D520 相关提交；对 `git show <commit>:<file>` 做测试函数静态计数；定向运行小型测试（§4）；对 10 仓 LICENSE 与 `dist/out/SHA256SUMS` 重算哈希；GitHub 公共 API 查询 releases/tags/actions runs；本地 `git tag` / `git ls-remote --tags`。未做：全量门/完整 conformance/QEMU/probes/性能/CI 等待/外部发帖/外部审计/源码修复。

## 1. 结论摘要

- **未发现严重过度声明或新 P0 候选**。Gate-L **NOT_PASSED**、Gate-E BLOCKED_BY_GATE_L、Gate-S 未开始、1.0 未完成、IR-83 OPEN、P0 不 waiver、不称 clean：在 AGENTS/HANDOFF/manifest/Gate 清单/COMMON-01 证据/试用稿中的口径一致且明确；GitHub API 查得 **releases=[]、远端 tags=[]**，无发布迹象。
- **已独立复跑的核心声明成立**（HEAD `2725a829d`，源码树干净时）：`lanc` bin 单测 75/75、DAP 112/112、bitfields 14/14、generics 8/8、const_generics 3/3、volatile_field 2/2、`std/` 55 tests 通过（连续 5 次；首次异常见 R-09）。提交范围与“各自写域、路径限定”在观察窗口内一致，未再发现 `aecc0794e` 式混提交。
- **需要 Lead 在最终验证前重点处理的 3 件事**：
  1. **CI 无 D514+ 绿**：截至 14:45 +08，所有 D514+ 代码/修复提交的 `ci` 运行仍是 `queued`（29 个 in_progress；最新完成 run #3294 为 failure：Windows Tests，提交是 D514 前的 B38-R28 `72f3eeffd`）；**D517 混提交 `aecc0794e` 因 `[skip ci]` 未触发 CI，其中 Pool 代码从未经 CI**（R-02）。
  2. **ISS-07（P1，既有 Volatile/Mmio 结构体字段静默错值）已由 fixer 独立复核通过→FIXED（`39efed859`，新增 `volatile_layout_review` 3 tests；本次实跑 3/3）**；core-2 修复 `b06e31aaa` 的定向 `volatile_field` 2/2 也通过；残余风险（fixer 报告 §4：debug/static/packed 等）与 **manifest/HANDOFF 尚未同步 FIXED**（14:41 仍写“FIXED-待复核/复核中”）见 R-01。
  3. **“tests 2917”仍是 B39-R10 基线**：D514 后根 `crates/` 测试函数 3032→3075（+43），另加独立 `std/` 55 tests；`manifest.tests`/证据计数未重基线；这在 D514 下是时点后移、不是造假，但应在入口明确标“R10 基线，未含 D514+ 新增”，最终验证统一重算（R-03）。

**总评**：当前阶段“声明 > 证据”的严重过度声明**未发现**；主要风险是 **CI/全量门/独立复核/性能等被 D514 后置后尚未收回**，加上快速并行导致的**状态与证据口径漂移**。本预审不构成 clean/Gate 通过/收口意见。

## 2. 确认项（声明 ↔ 证据）

### 2.1 Gate 与状态口径（确认）

- `status/manifest.json`（写定 `updated_at=2027-01-01T14:38:55+08:00`，D520 同步后）：`tests=2917`、`gates.gate_l=NOT_PASSED`、`gate_e=BLOCKED_BY_GATE_L`、`gate_s` 未开始、`open_ir=IR-83 [P0] OPEN`、`release_status=NO_RELEASED_VERSION`、`common01.status=NOT CLOSED; all 5 items unsigned; COMMON-01-4 unmet`；`open_issues` 已列 ISS-01..07（其中 **ISS-07 在 manifest 仍 `FIXED-待复核`，而 `39efed859` 已将 open-issues 标 FIXED——待 Lead 同步**）；`state` 已写 D519“语言设计未完不搞试用”、core-2 下一项 GL-04e、ISS-07 交 fixer 复核（写定后已复核通过、待同步）、不称 clean。
- `规划清单/Man三环Gate清单.md` 当前结论（Gate-L = NOT PASSED；GL-04b/e/f、GL-05/06/07/08/09/10、GL-11 未完成；GL-01 部分红；P0 GAP-03/07/25 未关闭）**方向正确**；但该文件 GL-04b/GL-05/GL-08 的明细仍停留在旧时点（见 R-05），**明细不能当当前进度台账**，顶层结论与 manifest 一致。
- B39 停于 R10/40（`8657396f4`、回填 `47cbfcc77`；991/991、2010.83s；R11–R40/B40 不跑）；`B39 clean 0/10`、`GL-05/06/07=1/3` 在 AGENTS/HANDOFF/manifest 一致；无“clean/1.0/Gate 通过”声明。
- **D514 后置边界**：预审期间未发现 D514 后的全量门/完整 conformance/QEMU/probes/性能回填证据；各代码提交信息/计划明确写“未跑全量门按 D514 后置”“不写收口”；符合 D514/D91 最终验证恢复的约定（不是 waiver）。

### 2.2 提交范围与测试计数（确认；静态计数 + 摘录 commit message；定向实跑见 §4）

| 项 | 提交（观察窗口内） | 范围/测试核对 |
|---|---|---|
| GL-04b 用户泛型 v1 | S1 `af11c4165`、S2 `910e46061`、S3 `b746f7f52`、S4 `db5f56283`、S5 `6bc60d69d`、S6 `1042ce592` | `generics.rs` 的 `#[test]` 数 3→5→6→7→8，与各提交信息一致（HEAD 实跑 8/8）；S6 为 docs-only 规范回填（`[skip ci]`）。**S1–S5 是代码，S6 是规范回填；不写收口**。已知缺口（隐式推断、方法级泛型、泛型 trait 声明、用户 trait bound/coherence、Vec/Map dogfood、未实例化泛型体检查、LSP）在 HANDOFF/06/22/教程明确保留；`GAP-05` 仍 OPEN。 |
| OQ-U-06 const 泛型 v1 | `aaae9bd36` | 12 文件（frontend AST/parser/dump、l-hir mono/resolve、lanc doc、`const_generics.rs`、docs 05/06/22、计划）；`const_generics.rs` 3 tests，HEAD 实跑 3/3；限制（仅 usize、显式实参、有限 const 表达式、无默认/推断）在 HANDOFF/计划 §8/教程标注；不写收口。 |
| OQ-U-05 位域 S1–S6 | S1 `516ed13f8`、S2 `d26385267`、S3/S4 `7919f8d69`、S5 `b06e31aaa`、S6 `2725a829d` | `bitfields.rs` 静态 `#[test]`：4→7→11→13→14；S3/S4 提交 5 文件（check/resolve/lower/bitfields/plan），S5 5 文件（ty.rs/bitfields/volatile_field/open-issues/plan），S6 7 文件（mono.rs/bitfields/plan/05/06/19/22）；HEAD 实跑 bitfields 14/14、volatile_field 2/2。S6 规范回填 + const 泛型位宽补丁（`mono.rs` 13 行）**仍是“已落不写收口”**：`GAP-28/GL-11a` 仍开；v1 限制（const/static/const fn 构造位域拒绝、Volatile/Mmio/Cap<Mmio> 含位域拒绝、未初始化 RMW 拒绝、无 C 位域交叉验证等）在计划 §5 保留。 |
| GL-11e DAP 切片 1–3 + 全局 DWARF + Globals | `4110fd85e`、`97c272771`、`93f67a816`、`6d2ac69a4`、`38b2b6c75` | 每提交 `dap.rs`/DAP 测试/报告/必要时 open-issues；`crates/lanc/tests/dap.rs` 的 `#[test]` 110→110→111→112（HEAD 实跑 112/112）；`cargo test -p lanc --bin lanc` 实跑 75/75（与报告“bin 75”一致；`--list` 75）。`6d2ac69a4` 仅 `emit.rs`+`global_debug_info.rs`(3 tests)+报告+open-issues，**未混 core-2 WIP**；codegen 测试静态 40→43。**边界**：DAP 后端仍是 Windows x64 PE `.pdata`/`.xdata` 启发式非 DWARF CFI、Linux/裸机/panic 载荷未做（ISS-05）；DAP Globals 在 `38b2b6c75` 完成子项 2 的 DAP 端，但 `Box/HashMap`、`print` 行、decl_line 等子项 1/3 仍待（ISS-06 OPEN）；**GL-11e/GAP-24 未关**。 |
| GL-08 独立运行时参考（std-host） | 分片 1 `18a0f7f80`、分片 2 `6fa6a8aff`、分片 3 `df50971c2`、分片 4 落入 `aecc0794e`（D517） | `std/` 独立 Cargo 工程，静态 `#[test]` 55；本次实跑 `cargo test --manifest-path std/Cargo.toml` 5 次通过（55 tests；含子进程打印 56 行；首次异常见 R-09）。报告明确：**非 Man 端到端、未接 `lanc`/根工作区**、Linux musl 仅 `cargo check` 未实跑、PlatformSpec 能力矩阵未进编译器诊断；`GL-08/GAP-17/GAP-20` 未关（ISS-02 OPEN）。**不能当作“Man 标准库已可用”**。 |
| GL-05 手册/教程/完整清单 + COMMON-01 | B0 `98c59e792`、B1 `776b242ba`、B2 `a71746f3e`、B3 `aecc0794e`、B4 `dfb5852b8`、B5-1 `f2c86000f`、B5-2 `a2a991ef0`、B6 `51ae12fad`/`d3aaeefa5`、B7 `1dd94f18f`、同步 `a3318be78`；**B8 `5224c77f0`**（教程 v0.3.6/03/12/13/15 §15.9/19 §7 同步位域 S1–S6；15/15·34/34·18/18；S1–S6 已落未收口；GAP-28/GL-11a 仍开、GL-05 未关） | GL-05 证据 JSON（本机）：完整清单 27 关键字/30 属性行/32 BI/19 CLI/104 诊断码/23 概念，checks PASS、`manual-index` PASS；参考手册 13 章 17/17 个 man 块 `lanc --run`；示例 34/34；教程完整块 14/14；片段 28/28（8 个 N/A，需最终验证）。**边界**：`GL-05` 未关；B6 证据文件是 2027-01-01 快照，写定时已落后于 S3–S6/D518/D519（R-05/R-13）；B8 前教程 v0.3.5 的位域是 S1 快照（明确标“语义未实现 ⬜”，不是过度声明），B8 已同步至 S1–S6 但仍标未收口。 |
| fixer ISS-01/ISS-03 | `add72c116`（grammar_contract）、`3376fbaae`（panic 行号）+ Lead 复核回填 `2ed62d219`/`ccc64e725` | 范围与 open-issues 记录一致：`add72c116` 仅改契约测试（保留 EBNF 逐字断言）；`3376fbaae` 仅 `emit.rs` + `panic_debug_loc.rs`(1 test)；`panic_debug_loc` 静态=1；Lead 复核记录在案。**ISS-01/ISS-03 FIXED 成立**。 |
| D517 混提交事故 | `aecc0794e`（manual-writer B3，14:15:42） | `git show --stat` 确认 27 文件：docs/manual 01–13、README/15/examples、手册校验脚本/证据、**以及 `std/crates/man-alloc/src/pool.rs`、`pool_contract.rs`、`pool_no_alloc.rs`、slice4 报告、`std/README.md`/lib 等**；commit message 为 docs 且带 `[skip ci]`；`pool.rs` 历史只有这一提交——**切片 4 没有独立代码提交/CI**。内容存在且本次 `std` 测试通过；不重写历史/不 reset 的处理符合 D517。**D517 后观察窗口内的提交**（`d26385267`、`93f67a816`、`6d2ac69a4`、`7919f8d69`、`b06e31aaa`、`38b2b6c75`、`2725a829d` 等）均为单车道范围，未再见混入；`open-issues` 被多车道追加但 ISS-01..07 均保留（未见丢失）。 |
| COMMON-01（B6）与 B7 试用稿 | `51ae12fad`、`d3aaeefa5`、`1dd94f18f`、`a3318be78`、D519 `8e1c9c6ee` | 独立复核：桌面 10 个产品仓 `LICENSE` 均 5,165 B、SHA256 `9d9ca1304a6dc11c92d4df7ad0c38c2575bfc911d98ba864a9e81f170292f2bc`（10/10 一致）；`dist/out/SHA256SUMS` 3 项与本机资产 3/3 匹配（内部产物，非发布）。证据文档明确 5 项**均未签核**、COMMON-01-4 **⬜ 未达成**、无运行态抓包/无外部审计/无外部用户；源码级无遥测/账号/收费仅为静态结论。B7 trial kit + `.github/ISSUE_TEMPLATE/trial-feedback.yml` 为**准备稿**；**D519 用户“整个语言设计全部写完再搞试用”后已后置，仅草稿、不公开/不邀请/不计证据**；未见外发/发布/招募。Gate COMMON-01-1 已补 D505 Pure 例外措辞，复选框仍 `[ ]`。**未发现把 COMMON-01 写成已签核/已满足/已关闭**。 |

### 2.3 D517 协议执行与写域（确认）

- 观察窗口内未再发现“提交带入他人 staged 文件”的混提交：`d26385267`（core-2 6 文件）、`93f67a816`（dap 4 文件）、`6d2ac69a4`（emit-only 4 文件）、`7919f8d69`（core-2 5 文件）、`b06e31aaa`（core-2 5 文件）、`38b2b6c75`（dap 4 文件）、`2725a829d`（core-2 7 文件）各自只含本车道文件；Lead 文档提交只改状态/决策文件（`d3aaeefa5`、`8abf5aed4`、`8e1c9c6ee` 等）。
- 两次 `dap-debug` 写 `emit.rs` 的 emit-only 提交（`6d2ac69a4`、及 fixer 的 `3376fbaae`）与 core-2 的 S3–S6 无缝冲突：core-2 明确“不改 emit.rs”（S5 改的是 `ty.rs`/`lower.rs` 等）；**观察窗口内没有证据显示二者同时改同一文件造成覆盖**。写域仍存在潜在重叠，见 R-07。

## 3. 风险、过度声明、缺证据与建议

> 级别是预审建议，不是 Gate/IR 结论；不新开 IR/P0。P0 候选：**无**。

### R-01（已独立复核通过→FIXED；残余风险/状态同步待最终验证）ISS-07：P1 既有 Volatile/Mmio 结构体错值

- **事实**：`b06e31aaa`（S5）顺带修 `crates/l-codegen-llvm/src/ty.rs`：`Volatile<T>`/`Mmio<T>` 的 LLVM 类型原先与 `SpinLock/Once` 合并为 `{ i64, T }`，与 `layout_of`（=T 布局）不一致，导致含 `Volatile/Mmio` 字段的结构体（含嵌套/数组）字段错位、`volatile_read`/`mmio_read` 读不到构造值；修复为 `llvm_ty(inner)`，新增 `crates/lanc/tests/volatile_field.rs`（2 tests），顺带 `bitfields.rs` 13 tests。
- **核对**：修复 diff 仅 15 行（ty.rs 分支拆分），方向与现象一致；定向 `cargo test -p lanc --test volatile_field` 实跑 **2/2 passed**，`bitfields` 14/14（含 S6 新增）；S5 当时 open-issues 状态为 `FIXED-待复核`（写定后 `39efed859` 已改 FIXED，见下），来源标注既有缺陷自 `6744b442e`（GL-04c M1）起，**非位域引入**。
- **独立复核进展（写定后）**：`39efed859`（14:40:33，fixer）**独立复核通过→FIXED**：根因 `6744b442e`；修复 `b06e31aaa` 与 `layout_of`/`is_aggregate`/volatile 读写一致；新增 `crates/lanc/tests/volatile_layout_review.rs` 3 tests（真实 MMIO 寄存器块/数组/按值 ABI/聚合/元组/枚举）；报告 `docs/l9.5/iss-20270101-07-verification-2027-01-01.md` §4 记录调试/static/packed 等残余风险；open-issues 状态已 `FIXED（Lead/fixer 复核）`。本次 `cargo test -p lanc --test volatile_layout_review` 实跑 **3/3 passed**。
- **风险/缺口**：① **状态同步滞后**：写定时 manifest（14:38:55）仍写 `ISS-07: FIXED-待复核 (fixer independent review in progress)`、HANDOFF 仍写“交 fixer 复核/复核中”，而 open-issues/提交已 FIXED——需 Lead 同步 manifest/HANDOFF；② fixer 报告 §4 的残余风险（调试/static/packed 组合等）需最终验证覆盖；③ 该 P1 自 `6744b442e` 起存在，发现/修复同车道后在 S5 自修，独立复核已补上流程；④ D514 后全量门/CI 仍未跑（R-02）。
- **建议**：Lead 把 manifest/HANDOFF 的 ISS-07 同步为 FIXED（保留残余风险注）；最终验证覆盖真实 MMIO/volatile 写/debug/static/packed 组合；复核通过不等于 Gate/IR 可关，不关 Gate/IR。

### R-02（中；CI/最终验证证据缺口）D514+ 无 CI 绿；D517 混提交代码绕过 CI；最新完成 run 为 failure

- **事实（GitHub Actions API，~14:45 +08）**：`ci` total_count=3881；最新完成 run #3294（commit `72f3eeffd`，B38-R28/40，创建 10:46 +08，完成 14:06 +08）**failure**，失败 job=`test (windows-latest)`/step=`Tests`，linux-full/ubuntu/arm 均 success；#3293/#3291/#3290/#3289/#3288 success，均为 10:37–10:45 创建的旧提交。**D514+ 的 run #3317–#3335（对应 `af11c4165`…`b06e31aaa`）全部 `queued`；另有 29 个 in_progress（含更早的 B39 轮次）**。`aecc0794e`（14:15，D517 混提交）因 `[skip ci]` 无 run。
- **风险**：① **当前没有任何 D514+ 代码/修复提交经 CI 验证**；不能把“CI 每次 push 全量”当既有事实引用，也不能说 D514+ 已 CI green；② Pool 切片 4 代码（`aecc0794e` 内）从未经 CI，D517 已记录，最终验证须补；③ 最新完成 CI 是 failure（虽然是 D514 前 B38-R28；#3247/#3241 也同为 Windows Tests failure，说明存在连续/反复的 Windows CI 失败，HANDOFF 未记录）；④ 队列堆积可能影响最终验证阶段“全量门/CI”的可执行性。
- **建议**：最终验证前先查 runner/队列健康与 `72f3eeffd` 等 Windows Tests 失败根因（是否环境 flake/已知问题），并在报告中如实记为 D514 前遗留；对 D514+ 全部代码（含 S1–S6、DAP、std 接入后、Pool 混提交）统一跑全量门/完整 conformance/CI；在 `HANDOFF`/证据中记录 run 号与结论；不把 `[skip ci]` 的 docs 提交等同于代码 CI。

### R-03（中；状态/证据计数口径）“tests 2917”仍是 B39-R10 基线，与 D514+ 新增测试未对齐

- **事实**：`manifest.tests=2917`、`evidence_counts` 仍写 `B39-R10 aligned; totals 131/2921/6/2915/2917`；HANDOFF line 14 同写 `tests 2917`。按 `git show` 静态统计，根 `crates/` 的 `#[test]` 数由 R10 的 3032 增至 HEAD 的 3075（**+43**），另有独立 `std/` 工程 55 tests 不在根 workspace；新增测试文件/bin 包括 `generics`、`const_generics`、`bitfields`、`volatile_field`、`panic_debug_loc`、`global_debug_info` 等。D514 明确不跑全量门、不刷计数，故未刷新是**时点后移**，不是伪造证据。
- **风险**：入口当前值“tests 2917”未标注“R10 基线、未含 D514+ 新增”，读者可能误以为是当前全部测试数；AGENTS §5 又要求“证据计数与 manifest.tests 对齐”；最终验证需重新生成 `evidence-counts` 与快照。
- **建议**：在 manifest/HANDOFF 明确写“tests 2917 = B39-R10 基线（D514 前）；D514–D520 新增根测试 +43、std 独立 55 未计入；最终验证统一重算”；最终验证重跑 `scripts/evidence-counts.ps1` 并对齐 131→新 bin 数；本预审不修改计数。

### R-04（低-中；声明精度）S6 提交信息把 generics/const_generics 计数写反；S3/S4 “定向回归 231”无明细；S6 夹带代码补丁

- **事实**：`2725a829d` 提交信息写“`bitfields 14 tests+generics 3+const_generics 8`”，而 HEAD 源文件/实跑为 **generics 8、const_generics 3**（测试文件在 S6 未改）；`7919f8d69` 写“`bitfields 11 tests+定向回归 231`”，未给 231 的组成/报告；S6 计划为规范回填，实际同提交含 `crates/l-hir/src/mono.rs` 13 行 const 泛型位宽补丁 + bitfields 新增 3 个测试（13→14），未单独报告/未在计划 §5 列明该代码补丁的验证范围。
- **评估**：均**不构成功能过度声明**（S6 信息仍写“GAP-28/GL-11a 仍开不写收口”；实跑证明 bitfields 14、generics 8、const_generics 3 正确）；但影响证据精度/可审计性。
- **建议**：在 S6 报告或下一次同步中更正计数表述（generics 8 / const_generics 3）；把 231 的回归范围列成清单或由最终验证全量覆盖；S6 的 mono 补丁补充最小验证说明/回归用例（或确认 bitfields 已覆盖），并标明其为 S6 附带代码修复。提交信息已入历史，不重写，只在后续文档/报告更正。

### R-05（低-中；文档/状态漂移）入口与证据文档在快速并行下多处滞后（顶层结论不变）

- **写定时观察**（多为 Lead/manual-writer 正在同步，报 Lead 供收尾；D520 同步 `65c48f803` 已提交后仍有下列遗留）：
  1. `HANDOFF.md`（`65c48f803` 后）：内容已更新为 S2–S6 完成、DAP Globals、ISS-07 交 fixer 复核、D519 试用后置，但标题/“当前状态（截至 2027-01-01 14:17）”时间戳仍未更新，“下一步”仍有**两个 `4.`**；`manifest`（14:38:55）已同步 D520/ISS-07，但 `tests 2917` 仍未标 R10 基线；**写定后 `39efed859` 已复核 ISS-07→FIXED、`5224c77f0` 已提交 B8**，而 manifest/HANDOFF 仍写“FIXED-待复核/复核中”和“B8 进行中”。
  2. `规划清单/Man三环Gate清单.md`：GL-04b 仅标题无进度；GL-05 状态仍“v0.2.1 草稿已起”；GL-08 仍“仅 G8-0 与 G8-3 落地”，未反映 B5–B8 手册、G8-1/G8-5 前置、std 55 tests；**顶层 Gate-L NOT PASSED 结论仍准确**，但明细行已不能作为进度来源。
3. `common-01-evidence-2027-01-01.md`：写“D398 待用户”“Gate 措辞待补 Pure 例外”“S2 已落、S3–S6 待做”“B5 文档按 S1 快照”；写定时 D398 已由 D518 定案、Gate 措辞已在 `d3aaeefa5` 补、S3–S6 已落、B8 已提交（`5224c77f0`）；文件自标“2027-01-01 只读复核”快照，故非造假，但作为当前审计证据需刷新/标注版本。
  4. `docs/l9.5/gl-05-manual-inventory-2027-01-01.md`、教程/19 的旧版按 S1 快照；B8 `5224c77f0` 已同步位域 S1–S6（教程 v0.3.6；GL-05 未关）；`trial-kit` 快照 HEAD `7919f8d69`，已落后于 S6/D520/D519 后置语境（D519 已在文件/状态补“仅草稿”）。
- **建议**：最终验证/任何对外材料前做一次**权威源同步**（manifest ↔ HANDOFF ↔ Gate 清单 ↔ 19 速查/19 ↔ 证据文档快照标签），修掉重复编号/旧时点；明细旧状态保留可用“截至某时点/历史”标注而不是当作当前进度；本报告不修改这些文件。

### R-06（低；措辞精度）“无 Release/tag”与本地历史 tag 事实不符

- **事实**：`HANDOFF.md` 写“无 Release/tag”，AGENTS 写“不 tag”，trial kit 写“不 tag”；但本地 `git tag` 有 **6 个历史 tag**：`v0.1.0`（2026-12-08）、`v0.2.0`–`v0.5.0`（2026-12-09）、`dev-latest`（2026-12-12），均早于 D121–D125（2026-12-23）发布冻结；`git ls-remote --tags origin` **0 行**（未推远端）；GitHub API `releases=[]`、`tags=[]`。D126 记录用户已删除既有 Releases。
- **评估**：无发布/无新 tag 的实质成立；字面“无 tag”对检查 `git tag` 的人不准确，也可能让外部试用者/审计者困惑。
- **建议**：统一改为“**无正式 Release；无远端 tag；本地保留 6 个 D121 前历史 tag（v0.1.0–v0.5.0、dev-latest），未推远端、不用于发布**”；AGENTS/trial kit/HANDOFF 同步措辞；不删除历史 tag（证据保留）。

### R-07（低-中；协调/写域）`emit.rs`/codegen 与共享 `open-issues` 存在双写者风险（窗口内未发生混入）

- **事实**：D515/D516 写域“compiler core 只 core-2 写”，但 Lead 为 ISS-06 给 dap-debug 扩了 **emit-only 写域**（`emit.rs`+测试，`6d2ac69a4`）；随后 core-2 在 S5 改 `ty.rs`（ISS-07）、S6 改 `mono.rs`；写定时 `emit.rs` 未被 core-2 改，`6d2ac69a4` 也未含 core-2 文件，**观察到的是“先后分片、无冲突”**。`docs/l9.5/open-issues-2027-01-01.md` 被 dap-debug/manual-writer/std-host/core-2 多车道追加并各自提交（`93f67a816`、`6d2ac69a4`、`7919f8d69`、`b06e31aaa`、`38b2b6c75` 等），`--only` 能防 index 混入但**不能防同文件并发覆盖**；窗口内 ISS-01..07 均完整，未见丢失。
- **建议**：若 core-2/DAP 再次触碰 `emit.rs`/`ty.rs` 等 codegen 共享文件，Lead 明确串行/写锁（或只由 core-2 代提交）；`open-issues` 保持追加写、提交前 `git diff` 核对既有条目，Lead 在最终收口前做一次全文对账；D517 协议继续执行。

### R-08（低；仓库/证据卫生）工作区有脏的已跟踪证据与大量未跟踪证据/缓存

- **事实**（写定时）：已跟踪的 `docs/l9.5/gl-05-qemu-verify-2026-12-22.json` 被修改（HEAD 版本 generated_at 2026-12-24T12:13、git_head 70f38784；工作区版本 generated_at 2026-12-28T00:24、git_head 58d1fc4b；内容为旧 QEMU 证据重生成，未提交）；`open-issues` 有修复回填/状态 WIP（`39efed859` 后另有未提交修改）；`docs/manual/**`/GL-05 证据的 B8 已于 `5224c77f0` 提交（不再是 WIP）；未跟踪项包括 verify-runtime 的 `common-01-runtime-network-observation-2027-01-01.{json,md}`、`docs/l9.5/gl-05-fragments-*d201/d202/d209/d215*.json`、`gl-05-manual-verify-*`、`gl-05-tutorial-blocks-*`、`verify-*clean-vm-2026-12-27/28.json`、`zrg-gap34-*`、`scripts/zrg-gap34-*.py`、`dist/linux/__pycache__/`、`scripts/__pycache__/` 等。本预审提交使用 D517 `--only` 只提交本报告，不触碰这些 staged/未跟踪项。
- **风险**：证据文件与 HEAD/当前提交不对应；`git add -A` 误入风险（D517 禁止）；缓存/未跟踪证据影响最终审计的可复现性；B8 文档与证据未提交时，基于它们的结论只能算 WIP。
- **建议**：最终验证/审计前清理或归档未跟踪项、恢复/有意提交脏证据 JSON（由对应写域决定，不在本预审范围）；`manual-writer`/Lead 在 B8 完成后确认证据与 HEAD 对齐；本预审未动这些文件。

### R-09（低；证据可复现）`std/` 测试首次调用 exit 1 未复现；Linux musl 仅编译

- **事实**：第一次 `cargo test --manifest-path std/Cargo.toml` 返回 exit 1（当时只保留尾部输出，未捕获失败测试名）；随后 1 次完整复跑 + 3 次重复运行均 exit 0，55 tests passed（含 `process_env` 子进程打印的 1 条“1 passed/3 filtered out”输出，不重复计入 55）；10 个测试二进制/ doctest 均 0 failed。`gl-08-host-std-slice4` 报告声称“55 tests passed/0 failed”，与后续 5 次实跑一致。
- **评估**：可能是一次性环境/并发/构建锁/测试竞态；**未捕获首错，不作 flaky 定论，也不称 clean**。
- **建议**：最终验证时在干净环境重跑并保存完整日志（`-- --test-threads=1` 可作对照）；若复现再入 open-issues 交 fixer；Linux musl 仅 `cargo check`，最终验证需 Linux 实跑/双宿主证据（当前报告已如实标注）。

### R-10（低；决策假设）D398 由 D518“直接开”按推荐边界定案，属 Lead 解读、可被用户纠正

- **事实**：D518 记录用户“直接开”后按推荐边界定案 D398（lanc=musl static-pie；完整工具链最低 glibc≥2.38；Rocky 9.9/RHEL9 不支持；Rocky 10.3 当前 bundle PASS；Ubuntu 24.04/Fedora 43 通过；Debian 12 占位；旧 glibc 独立工具链不做），并明示“如用户原意不同可纠正”；D519 用户只补充“整个语言设计全部写完再搞试用”，未提 D398；`GL-01/GL-10` 仍未过、最终验证仍需跑。AGENTS/19 速查/HANDOFF 按 D518 口径；B6 证据仍写“D398 待用户”（旧快照）。
- **建议**：将 D398 视为**已定案但可纠正的 Lead 解读**，在最终验收/对外材料中保留“用户可纠正、GL-01/GL-10 未过”的注；若用户后续未反对可按现口径推进；不要写成“GL-01 已过/全平台支持”。

### R-11（低；过度声明检查）位域/泛型/DAP “已落/已尽”表述边界基本清楚，但需避免把切片完成读成 Gate 收口

- **事实**：HANDOFF 写“GL-04b v1 S1–S6 已交但**不写 closed**”“OQ-U-05 S1–S6 已落…GAP-28/GL-11a 未关”；教程/06/22 明列 GL-04b 未完成项与 OQ-U-05 S1–S6 限制；S6 提交信息写“GAP-28/GL-11a 仍开不写收口”。**因此未发现把 GAP 写成已实现/把未证写成已证**。但“S1–S6 全部落地”“DAP-only 已尽”是**切片/车道口径**，不是 Gate-L 项收口（GL-04b/GL-11a/GAP-28/GL-11e/GAP-24 仍开）；MANIFEST 首页若只读“S2–S6 已落”可能误读，需始终伴随“未关/GAP 未收口/不称 clean”。
- **建议**：统一用“**切片已交付（不写收口）**”措辞；最终验证时把“切片测试通过”与“Gate-L 项验收/独立复核/全量门”分列；DAP Globals 子项 2 完成不等于 ISS-06 关闭（子项 1/3/decl_line 仍待）。

### R-12（低；D519 试用后置与 B7 草稿）B7 材料仅草稿；COMMON-01-4 仍 ⬜

- **事实**：D519 用户“整个语言设计全部写完再搞试用”；B7 trial kit/反馈表单已提交为草稿，文件自身/COMMON-01 证据/AGENTS/HANDOFF/manifest 均写“未外发/未邀请/未发布/不计外部证据；COMMON-01-4 仍 ⬜”；GitHub Releases/Tags 为空，未见外发。trial kit 快照 HEAD `7919f8d69` 已落后于 S6/D520，且含“无 tag”措辞（R-06）；若保留作草稿，建议标“历史快照/草稿，D519 后置，不激活”。
- **建议**：D519 后置期间不激活/不发布/不邀请；后续如重启试用，先刷新 kit 的 HEAD/进度/限制/平台口径，并由 Lead/用户确认。

## 4. 定向验证记录（独立实跑/只读核对；均为 HEAD `2725a829d` 源码树干净时）

| 验证（代码树 = `2725a829d`；`65c48f803`/`5224c77f0` 为 docs-only；`39efed859` 仅新增测试/报告/open-issues，不改产品源码） | 结果 | 备注 |
|---|---|---|
| `cargo test -p lanc --bin lanc` | **75 passed; 0 failed**（0.09s） | 与 DAP 报告“bin 75”一致；`-- --list` 列出 75（含 dap 26、edit 11、lsp 4 等）。静态 `crates/lanc/src` `#[test]` 为 90，其中 15 个不在 `--bin lanc` 列表（cli/main/test_runner 等口径），**报告计数正确**。 |
| `cargo test -p lanc --test dap` | **112 passed; 0 failed**（23.10s） | 与 `38b2b6c75` 提交信息“DAP 112”一致；包含 slice1–3、全局 DWARF/Globals 端到端。 |
| `cargo test -p lanc --test bitfields` | **14 passed; 0 failed**（1.23s） | 与 S6 提交信息 bitfields 14 一致（S1 4→S2 7→S3/S4 11→S5 13→S6 14）。 |
| `cargo test -p lanc --test generics` | **8 passed; 0 failed**（0.87s） | 与 GL-04b S5 `generics 8` 一致。 |
| `cargo test -p lanc --test const_generics` | **3 passed; 0 failed**（1.79s） | 与 OQ-U-06 v1 `3 tests` 一致。 |
| `cargo test -p lanc --test volatile_field` | **2 passed; 0 failed**（0.42s） | ISS-07 回归；fixer 独立复核见下一行（R-01）。 |
| `cargo test -p lanc --test volatile_layout_review` | **3 passed; 0 failed**（1.00s） | fixer ISS-07 独立复核测试（真实 MMIO 寄存器块/数组/按值 ABI/聚合/元组/枚举）；与 `volatile_field` 2/2 共同支持 FIXED。 |
| `cargo test --manifest-path std/Cargo.toml` | **55 tests passed** ×5（首次 exit 1 未复现，见 R-09） | 独立 Cargo 工程，不是 Man 端到端；Windows 实跑；Linux musl 仅编译。 |
| `git show` 静态计数 | `generics` 3/5/6/7/8；`const_generics` 3；`bitfields` 4/7/11/13/14；`dap.rs` 110/110/111/112；`l-codegen-llvm` 40→43；`panic_debug_loc` 1；`global_debug_info` 3 | 与各提交信息逐项对齐；S6 信息 generics/const_generics 写反见 R-04。 |
| 10 仓 LICENSE | 10/10 存在、5,165 B、SHA256 `9d9ca130…` 全同 | 与 B6 证据一致。 |
| `dist/out/SHA256SUMS` | 3/3 MATCH | 内部产物；非发布；未做来源/构建一致性复核。 |
| GitHub API | releases=[]；tags=[]；最近完成 run #3294 failure（Windows Tests，`72f3eeffd`）；D514+ runs #3317–#3335 queued；29 in_progress | 详见 R-02；外部 API 查询时点 ~14:45 +08。 |
| 本地 tags / 远端 | 本地 6 个历史 tag（2026-12-08–12）；`git ls-remote --tags origin` 0 行 | 详见 R-06。 |
| `git show --stat aecc0794e` | 27 文件，含 `std/crates/man-alloc/src/pool.rs` 等 Pool 代码；`[skip ci]` | D517 事故证据；内容完整；切片 4 无独立 CI。 |

**未复跑/未验证**：`l-codegen-llvm` 43 tests（单独）、`global_debug_info` 3 tests（单独；DAP 112 已间接经端到端）、`panic_debug_loc`（fixer/Lead 已复核记录）、完整 DAP/全部 crates 回归、全量 `scripts\check.cmd`、完整 conformance/QEMU/probes/性能/CI 结果、真实外部审计、外部用户/试用、运行态无遥测观察（由 verify-runtime 并行负责；本报告不预判其结果）。本报告不对未复跑项目作“通过”结论。

## 5. 给 Lead 的建议处置清单（不代签/不关 Gate/IR）

1. **先收口状态**：D520/HANDOFF/19 已提交、`ISS-07` 已入 manifest、open-issues 已 FIXED；剩余：把 manifest/HANDOFF 的 ISS-07 从 `FIXED-待复核/复核中` 同步为 FIXED（并保留 fixer 残余风险注）；把 `tests 2917` 标为 R10 基线并注明新增数量；统一“无 Release/tag”措辞；修 HANDOFF 过时时间戳（14:17）/标题与重复 `4.`（R-03/R-05/R-06）。
2. **ISS-07 独立复核已由 fixer 完成（`39efed859`；3 tests 本次复跑通过）**：Lead 同步状态；最终验证覆盖 fixer 报告 §4 的残余风险（真实 MMIO/volatile 写/debug/static/packed 组合）；复核通过不等于可关 Gate/IR（R-01）。
3. **最终验证前检查 CI 队列与 Windows Tests 失败**：确认 `72f3eeffd`（#3294）等 failure 的原因与处置；对 D514+ 全部代码（含 `aecc0794e` 的 Pool 切片 4）统一跑全量门/完整 conformance/CI 并回填；不把 queued/`[skip ci]` 当绿（R-02）。
4. **写域协调**：后续若 core-2/DAP 再碰 `emit.rs`/`ty.rs`，Lead 明确串行或只由 core-2 代交；`open-issues` 多写者保持追加/对账；继续 D517 路径限定（R-07）。
5. **证据卫生**：B8/证据 JSON 完成并提交；处理脏 `gl-05-qemu-verify-2026-12-22.json` 与未跟踪证据/缓存；最终审计前保存 `std` 完整测试日志（含首次异常说明，若复现再开 issue）；刷新 B6 证据/Gate 清单明细/试用稿快照（R-05/R-08/R-09）。
6. **口径**：D398 作为“D518 Lead 解读、可纠正、GL-01/GL-10 未过”保留；D519 试用后置不激活 B7；不预判 clean/Gate 通过/1.0（R-10/R-12）。

## 6. 本预审不宣称与边界

不宣称：本报告是外部人工审计/第三方审计/签核；COMMON-01 已签核/关闭；任何 Gate/GL/IR 通过或关闭；Gate-L 通过；1.0 完成；clean/clean VM；已发布/已签名；D398 最终用户确认；D514+ 已全量门/CI 验证；运行态无遥测已证；外部用户/市场证据存在；DAP CFI/跨平台/裸机完成；GL-08 Man 端到端；GL-04b/OQ-U-06/OQ-U-05 已收口。本预审只对上述快照范围内的声明/证据/风险作独立 AI 预审，供 Lead 与用户参考；最终验收、独立复核、verify、外部审计与 Gate 收口仍按 D514/D91 在最终验证阶段执行。

## 7. 写定后进展与本报告修订记录

- `65c48f803`（Lead，D520）：OQ-U-05 S2–S6 完成（不写收口；下一项 GL-04e）；DAP Globals `38b2b6c75`；DAP-only 已尽停等；ISS-07 交 fixer 复核；manifest/HANDOFF 同步 D520。
- `5224c77f0`（manual-writer，B8）：教程 v0.3.6/03/12/13/15 §15.9/19 §7 同步位域 S1–S6（15/15·34/34·18/18；S1–S6 已落未收口；GAP-28/GL-11a 仍开、GL-05 未关）。
- `39efed859`（fixer，14:40:33）：ISS-07 独立复核通过→FIXED；新增 `volatile_layout_review` 3 tests；报告 `iss-20270101-07-verification-2027-01-01.md` 记录残余风险；open-issues 状态更新。
- 本报告初稿提交 `3defa8add`（仅本文件，`[skip ci]`；`git show --stat` 核对只含本报告；远端 main 已含该提交）；本次修订并入上述写定后进展，并更正 R-01/R-05 中“待独立复核/B8 进行中”等已过时表述。预审性质不变：**独立 AI 预审，不是外部人工审计；不代签；不关 Gate/IR/GL；不预判 clean/Gate 通过/Gate-L 通过**。
- 写定后仍待 Lead 同步：manifest/HANDOFF 的 ISS-07 仍为 `FIXED-待复核/复核中`（14:41 观察；open-issues 与提交已 FIXED）；manifest `tests 2917` 仍为 R10 基线；其余见 R-03/R-05/R-06。
