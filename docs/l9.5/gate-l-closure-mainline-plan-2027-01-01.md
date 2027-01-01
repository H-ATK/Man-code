# Gate-L 收口主线计划（D513 切换 + D514 清单优先；2027-01-01）

> **D514 覆盖（用户 2027-01-01 ~13:50：“先推整个语言设计清单，全部推完再做性能测试和大检查以及优化”）**：停止无限探针与中期大检查；逐项写清单 → 轻量自检 → 有问题交 fixer AI → 继续；**全清单写完后统一做全量检查/性能测试/优化/独立审计/Gate 收口**。本文件 §2 的 D91 中期节拍由 D514 取代，**最终验证阶段恢复 D91**；期间不称 clean/Gate 通过。详见 19 D514。
> **D515 并行车道（用户 2027-01-01 ~13:57：“能并行的全部并行；省 token 最大化进度”）**：b29=GL-04b 核心；manual-writer=GL-05 文档；dap-debug=GL-11e DAP；std-host=GL-08 新文件基础；fixer 按 open-issues 按需。共享核心文件不并写；写域隔离/小读集/grep/无全量门-probes-性能/短报告；详见 19 D515。

> **状态**：用户 2027-01-01 约 13:35 在“R10 检查点后是否切换主线”中选择 **“R10 后立即切换（推荐）”**。B39 停于 R10/40（R11–R40 不跑、B40 不开）；主线改为 **Gate-L 清单收口**。
> **权威**：1.0/Gate-L 清单以 `设计文档/17-路线图、里程碑与验收.md` §3.7.2 + `规划清单/Man三环Gate清单.md` 为准；本文件只是执行计划，不改变 Gate-L 定义，不称 Gate 通过/clean/已发布。
> **门况（不变）**：Gate-L **NOT_PASSED**；Gate-E BLOCKED_BY_GATE_L；1.0 未完成；IR-83 [P0] **OPEN**；无 Release/tag；无付费；P0 不 waiver；L2/独立复核/verify 不可省。

## 0. 切换界线

| 项 | 切换前 | 切换后 |
|---|---|---|
| 主线 | B39 40 轮 GAP-25/GL-11j 合成 Σ 探针（每 10 轮全量 checkpoint；自动续 B40…） | **Gate-L 清单收口**；以 GL 项/切片为单位，不再自动生成 40 轮 Σ 探针批次 |
| B39 | 10/40（R10 已提交 `8657396f4`） | **停于 R10/40**；R11–R40 不跑，B40 不开（用户批准的策略切换，不是失败；B39 不按 40/40 收口） |
| 已有资产 | tests 2917；miscompile 991/991；探针 730 目录/6570 `.man`；B38 40/40；报告/证据 | **全部保留**；不删测试/探针/证据；不降覆盖 |
| 首项 | — | **GL-04b 用户泛型**：先 S0 规范/切片计划，再 S1 第一刀实现 |

> R10 全量 `miscompile_probes` checkpoint：**991 passed / 0 failed，2010.83s**（回填提交 `47cbfcc77`；详见 R10 轮报告、`status/manifest.json`、`设计文档/21`；R10 树含 b39r1–b39r10）。B39 clean 为 0/10（未跑全量 `scripts\check.cmd`），如实保留，不追溯、不称 clean。

## 1. 收口顺序（Lead 初版；按依赖和证据可调整）

| 序 | Gate-L 项 | 当前状态（2027-01-01） | 收口首步/口径 |
|---|---|---|---|
| 1 | **GL-04b 用户泛型** | 未做：parser 仅接受 struct/enum 类型参数；fn 泛型语法未接受；resolve 拒绝；无通用单态化/mangling/预算/去重 | S0 盘点+D26/D31/06/22 GAP-05 规范与切片计划；S1 最小闭环（泛型函数或 struct）→ 单态化/去重/预算 `E-MONO-BUDGET`/mangling；正负例、O 级一致、dogfood 目标；不能只支持 prelude |
| 2 | **GL-04e 包可见性** | 未做：`#[internal]` 只记录不强制；跨包编译/包系统尚缺 | 先盘点包/工作区现状；跨包 `#[internal]` 发射点 `E-ITEM-INTERNAL` + 同包正例/跨包负例；依赖项先报 Lead |
| 3 | **GL-04f 语法人体工程学** | 部分：元组等已落；`@`/表达式导向/模式糖/`fmt` 折行等按 Gate 清单余项 | 逐项收口 GAP-19 剩余；每项正负例/回归；不新增语法糖超 edition 预算 |
| 4 | **GL-08 平台契约/host std** | 仅 G8-0（OOM→panic）/G8-3（启动契约）；core/alloc/std、allocator/Region/OOM、host std 最小 API、PlatformSpec/`E-PLATFORM-*`、FFI/原生链接未做 | 按 `gl-08-platform-contract-plan.md` + 24 章切层落地；先 allocator/PlatformSpec 最小层，再 host API；编辑器/UI host 侧验收后置到 Gate-E |
| 5 | **GL-11f SMP/内存模型；GL-11h FFI/ABI/host std；GL-11k 稳定/ABI/edition** | 未完成/部分（GL-04c M1 非竞争切片已落；多核/QEMU/性能/SL-2 一般边界/OC-5 未完成） | 先 GL-04c M1 余项/v2 规范（task-152）→ GL-11f；GL-11h 与 GL-08 合并推进；GL-11k edition/ABI 在功能稳定后收口 |
| 6 | **GL-09 地基硬化门；GL-10 稳定性门** | 未过 | 上游项齐备后逐条审计：全量门/完整 conformance/CI/证据/独立评审；不把自审当通过 |
| 7 | **GL-05 手册/教程；GL-06 dogfood** | 手册 v0.2.1 草稿未达“只读能写代码”；dogfood 基本未做（≥5k 行） | 手册随功能同步+逐例验证；dogfood 依赖 GL-08（host std）后做 ≥5k 行非平凡程序；不得伪造 |
| 8 | **COMMON-01** | 未完成；外部人工审计/外部用户待安排 | 证据清单/复现/许可/不变量逐项签核；外部审计与外部用户需用户安排 |

**其余未收口项按依赖穿插**：GL-04a RAII/Drop（Drop trait/pattern binding/泛型 move/panic=abort）、GL-04c（Send/Sync、线程/SMP、23 章、GAP-03）、GL-04d（Cap 撤销/UserPtr）、GL-11a/b/c/d/e/g/i/j、P0 GAP-03/07/25、GL-01（安装/干净 VM/Linux/CI/真机；D398 glibc 边界待用户）、IR-83 OPEN、FP/FN-DIFF 残留、外部人工审计。它们不因本顺序被删除/降级/后置出 1.0。

## 2. 阶段与质量边界（D514 清单优先模式；D91 在最终验证阶段恢复）

1. **不删覆盖**：保留现有 tests 2917、miscompile_probes 991、探针 730 目录/6570 `.man`、全部报告/证据；不删测试/探针、不 waiver P0、不关 IR-83/Gate/GL。现有探针留到最终验证阶段全量跑；**不再自动新增大批探针**。
2. **实现阶段（现在）**：逐项写清单——读规范/现状 → 实现功能代码+必要文档 → **轻量自查**（能编译、`cargo fmt`/`fmt --check`、本项定向测试/相关回归、diff 自审）→ 无问题直接单提交+push → 继续下一项；**不等 Lead 逐步确认**；只有明确设计决策/新 P0/真阻塞才停报 Lead。新功能保留必要定向测试（正例/负例/回归），但不追加大批探针。
3. **问题分流**：当前项新写代码自查失败，由 b29 直接改到能编译/通过；既有代码问题/超范围 bug 写入 `docs/l9.5/open-issues-2027-01-01.md`（repro/期望/实际/文件/严重度/是否阻塞），由 Lead 派另一个 AI（fixer）修；b29 继续下一项；fixer 与 b29 避免同文件冲突（Lead 定写范围/必要时串行）；不删失败测试、不掩盖、不 waiver P0。
4. **中期不做（D514 停止）**：全量 `scripts\check.cmd`、完整 conformance/QEMU、全量 `miscompile_probes` checkpoint、等待 CI 回填、性能测试、优化、真机/安装/干净 VM、独立复核/verify/L2、外部审计；不再刷 Σ 探针批次。保留编译、fmt、定向测试/相关回归。
5. **最终验证阶段（全部清单写完后）**：统一恢复 D91——全量门 + 完整 conformance + 全量 probes + CI + 性能测试/优化 + 真机/安装/干净 VM + 独立复核/verify/L2 + GL-09/10/11d/11e + COMMON-01/外部审计 + Gate-L 收口评估。**D514 是时点后移，不是取消/waiver**；最终验证通过前不称 clean/Gate 通过/1.0 完成。
6. **进度口径**：按 Gate 清单逐项收口/证据报告，不用轮次或测试数线性外推；Gate-L 当前保守估计约 60%（55%–65%），唯一权威状态是 NOT_PASSED。
7. **边界**：不写编辑器/三 UI/四驱动/嵌入式内核/Pure/Man-App 实现；不新增 Gate/语法/第六模式/方言；不发布/tag；无付费；不改 17/19 历史（只追加 D）；只推 main；不 `git add -A`/reset/clean；不动 29 项旧 WIP 与不明改动。
8. **异常**：新 P0 候选/真阻塞 → b29 停报 Lead；不自行关 IR/GL/Gate；不新开 IR/P0 族；由 Lead 按 19/IR 流程处理。

## 3. 当前任务（b29-takeover 唯一 core writer）

**GL-04b 用户泛型 —— S0 规范/切片计划**
- 读：06 章 §3.4（泛型/单态化/mangling/D26/D31）、22 章 GAP-05、07/12 相关、现有 `l-frontend`/`l-hir`/`l-types`/`l-mir`/`l-codegen` 中泛型/内建泛型实现、Gate 清单 GL-04b。
- 产出：`docs/l9.5/gl-04b-user-generics-plan-2027-01-01.md`（或带日期后缀）：现状盘点、v1 范围与非目标、单态化/去重/预算（`E-MONO-BUDGET`）/mangling 方案、语法/类型规则、约束与 `Send`/`Sync`/生命周期最小集、与 OQ-U-06 const 泛型/GL-04c 的衔接、切片 S1..Sn 及每片验收（正负例/回归/O 级/差分）、dogfood 目标。
- 完成后报 Lead（≤12 行）；Lead 评审后按切片实现。

**S1 第一刀（最低可验收闭环；以 S0 计划为准）**
- 优先选择可独立验证的最小闭环（建议先泛型函数 `fn id<T>(x: T) -> T`，或泛型 struct/enum；由盘点决定并写明理由）；
- 覆盖 parser→AST→HIR/解析→类型检查→单态化→MIR/codegen→mangling→预算/去重（最小可用）→测试（正例/负例/O 级一致）；只支持简单形态也可，但不得只支持 prelude/硬编码；
- 每切片完成报 Lead；未收口不写 GL-04b closed。

## 4. 分工与并行

- **b29-takeover**：唯一 core writer；Gate-L 收口切片。旧主线/b25-takeover 不写。
- **Lead**：计划/评审/验收/文档/状态/决策；不写 Man 代码。
- **docs-delivery / verify-release / independent-review**：当前 inactive；按需由 Lead 恢复（GL-05/06、GL-01/09/10、独立审计等），只开必要 1–2 条线并控制 token/成本；不代签、不关 IR/Gate。任何可能计费/较大成本动作先报用户。
- **锁**：b29 停手后由 Lead 核无 cargo/lanc/qemu/check 进程，按 D407 先例回收过期 `ai-write.lock`（mtime 2026-12-28 12:19），供收口全量门；记录在案。全量门期间其他线只读/待命。

## 5. 待用户决定/待办

- **D398**：GL-01 glibc 边界（lanc=musl static-pie；完整工具链最低 glibc≥2.38；Rocky 9.9 整体不通过；Rocky 10.3 当前 bundle PASS；Ubuntu 24.04/Fedora 43 通过；Debian 12 占位）；影响 GL-01/GL-10 收口。
- **外部人工审计**、**COMMON-01 外部用户**：需用户安排。
- **Pure 非商用许可正式文本**：Pure 恢复前定稿；当前 LICENSE 不改。
- **二进制/alpha/Release**：默认不发布；需用户明确批准（1.0 全清单+全门+全测试/验收+用户同意）。
- **并行线 token 成本**：恢复 docs/verify/independent 前报备，用户同意后开。

## 6. 不做什么（D513 重申）

- 不继续把 B39 R11–R40/B40 合成 Σ 探针轮当主线；不把测试数/探针数增长当清单完成度；不用轮次线性外推完成度。
- 不跳 Gate、不删覆盖、不把预期写成通过、不称 clean/Gate 通过/1.0 完成。
- 不在 Gate-L 未过前开编辑器/三 UI/四驱动/嵌入式内核/Pure/Man-App 实现；不做 Hi3322V（D511 搁置）；不新增 Gate/语法/第六模式/方言。

---

> 证据/记录：本计划落在 D513（`设计文档/19`）；执行状态只认 `status/manifest.json` + `HANDOFF.md`；Gate-L 唯一权威清单仍是 17 §3.7.2 + Gate 清单。后续每项收口按 Gate 证据与独立复核另行记录；本文件不是验收/通过声明。
