# HANDOFF — 当前状态（D516/D517：core-2 接位域 S2–S6；b29 退役；并行车道；2027-01-01）

> **D514** 清单优先：逐项写→轻量自检→问题入 open-issues 交 fixer→继续；全清单写完后统一全量检查/性能/优化/审计/Gate 收口（D91 最终验证阶段恢复；期间不称 clean）。
> **D515** 能并行全部并行：写域隔离/小读集/grep/无全量门-probes/短报告。
> **D516** b29 退役（上下文/时间近极限）；**core-2** 接唯一 compiler core writer，做 OQ-U-05 位域 S2–S6。
> **D517** 共享 git index 混提交事故：`aecc0794e` 带入 std-host Pool 分片（内容未丢/不重写）；**提交必须 `git add -- own` + `git commit --only -- own` 并核对 stat**。
> **D518（用户“直接开”）**：D398 按推荐边界定案；启动 B7 外部试用准备、auditor 独立预审（非外部人工审计）、verify-runtime 无遥测观察；COMMON-01-4 ⬜；D514 大验证不变。
> 计划 `docs/l9.5/gate-l-closure-mainline-plan-2027-01-01.md`；19 D513–D517。

## 一句话
**core-2 正在写 OQ-U-05 位域 S2–S6；b29 已退役（GL-04b v1、OQ-U-06 v1 已交但不收口）；并行文档/DAP/std 线在跑；Gate-L NOT_PASSED、1.0 未完成、不称 clean。**

## 当前状态（截至 2027-01-01 14:17）
- 最新：core-2 位域 S2 `d26385267` 已推（S3/S4 WIP）；dap-debug 切片3 `93f67a816` 已推（ISS-05/06；ISS-06 emit-only 小切片进行中）；manual-writer GL-05 B5 `f2c86000f`/`a2a991ef0` + COMMON-01 B6 `51ae12fad` 完成；std-host 切片1–4 完成停等接入；fixer ISS-01/03 FIXED；b29 退役。
- B39 停于 R10/40（`8657396f4`；checkpoint 回填 `47cbfcc77`；991/991，2010.83s）；R11–R40/B40 不跑。tests 2917；miscompile 991/991；探针 730 目录/6570；clean 0/10。
- **b29 已交（不写 closed）**：GL-04b 用户泛型 v1 S1–S6（`af11c4165`/`910e46061`/`b746f7f52`/`db5f56283`/`6bc60d69d`/`1042ce592`；已知缺口：隐式推断、方法级泛型、泛型 trait 声明、用户 trait bound/coherence、Vec/Map 级 dogfood、未实例化泛型体检查、LSP）；OQ-U-06 const 泛型 v1（`aaae9bd36`；仅 usize/有限 const 表达式/无默认/无推断）。GAP-05/GL-11a 仍 OPEN。
- **OQ-U-05 位域**：S1 语法/校验 `516ed13f8`（4/4）；S2 布局/常量宽度/`offset_of` 拒绝/`%struct` 物理单元 `d26385267`（7/7）；**S3/S4 WIP，读写/构造仍显式 `E-UNSUPPORTED`**；S5/S6 待做；**core-2** 推进；GAP-28/GL-11a 未关。
- **dap-debug**：panic 故障帧 `4110fd85e`（ISS-03 已修）；调用者帧 `$reg`/Registers `97c272771`；词法块隐藏 `93f67a816`；全局 DWARF DIE `6d2ac69a4`（emit-only；codegen 43 + DAP 111 回归）；现做 **DAP Globals 显示端到端**（dap.rs+测试；不碰 emit/core-2 WIP）；ISS-06 子项1/3 仍待；ISS-05 待排期；GL-11e/GAP-24 未关。
- **manual-writer**：GL-05 B0–B5 完成（教程 v0.3.5、完整清单 104 码、参考手册 01–13 草稿；34/34、17/17 等）；**B6 COMMON-01 `51ae12fad` 完成**：10/10 LICENSE 一致（MITNC，SHA `9d9ca130…`）；源码级无遥测/账号/收费；SHA256 3/3；COMMON-01-4 外部用户 ⬜；**5 项未签核、COMMON-01 未关**；GL-05 未关，待 core-2 S3/S4 落库后同步。
- **COMMON-01**（B6 证据 `docs/l9.5/common-01-evidence-2027-01-01.md`）：1/2/3/5 证据部分（运行态抓包、完整复跑、外部审计/用户、Ubuntu strict air-gap 等待）；**COMMON-01-4 未达成**（需用户安排外部试用/反馈，dogfood 不算）；Gate COMMON-01-1 已按 D505 补 Pure 例外措辞（当前 LICENSE 不改）。
- **std-host**：G8-0/G8-1/G8-5前置/Pool 独立运行时参考切片1–4完成（`std/` 55/55；Windows 实跑；Linux musl 仅编译）；**非 Man 端到端、GL-08/GAP-17/20 未关**；停等 ISS-20270101-02 接入（GL-04b 后由 core writer）；切片4落在 `aecc0794e`（D517）。
- **fixer**：ISS-20270101-01（grammar_contract，`add72c116`，Lead 复核 5/5）、ISS-20270101-03（panic 调试行号，`3376fbaae`，Lead 复核 panic_debug_loc 1/1）**FIXED**；fixer 退役待命。
- **open-issues**：ISS-02（std 接入排期，OPEN）、ISS-04（Once/SpinLock source-only BI WARN，P2 OPEN，待 Lead/GL-07）、ISS-05（GL-11e 剩余 CFI/跨平台/裸机/panic 载荷，P2 OPEN）、ISS-06（DWARF 完整变量：Box/HashMap/全局/print 行，P2 OPEN，dap-debug 做 emit-only 切片）；ISS-01/03 FIXED。
- **锁**：过期 `ai-write.lock` 已回收（13:47，D407 先例）。

## 门况（不变）
- Gate-L NOT_PASSED；Gate-E BLOCKED_BY_GATE_L；Gate-S（Pure 最后阶段、当前搁置）未开始；1.0 未完成；无 Release/tag。
- GL-05/06/07 = 1/3（仅 GL-07 CLOSED F1）；GL-04a/GL-04c 未完成；GAP-03/07/25、FP 2、FP-STRUCT 1、FN-DIFF 3 仍开；IR-83 [P0] OPEN；P0 不 waiver；L2。
- GL-01 glibc 边界（D398 已按用户“直接开”定案，19 D518；GL-01/GL-10 未过）：lanc=musl static-pie；完整工具链最低 glibc ≥2.38；Rocky 9.9 整体不通过；Rocky 10.3 当前 bundle PASS；Ubuntu 24.04/Fedora 43 通过；Debian 12 占位；旧 glibc 独立工具链不做；GL-01 未关；GL-10 未过。

## 并行车道（D515/D516）
| 车道 | 写域/任务 | 当前 |
|---|---|---|
| core-2 | compiler core；OQ-U-05 位域 S2–S6 | S2 已推；S3/S4 WIP |
| manual-writer | GL-05 文档、COMMON-01 证据/外部试用准备；`docs/manual/**`、`docs/l9.5/common-01-*`、`.github/ISSUE_TEMPLATE/` 等 | B5+B6 完成；B7 外部试用说明+反馈表单进行中 |
| dap-debug | GL-11e DAP + ISS-06 emit-only 切片；`dap.rs`/测试/`emit.rs`+测试 | 切片3 已推；ISS-06 进行中 |
| std-host | GL-08 独立运行时参考；`std/**` | 切片1–4 完成，停等接入 |
| auditor | 独立预审（非外部人工审计）；`docs/l9.5/independent-preaudit-*` | 已启动（有界） |
| verify-runtime | 运行态无遥测/无网络观察；`docs/l9.5/common-01-runtime-network-observation-*` | 已启动（有界） |
| fixer | open-issues 修复 | ISS-01/03 完成；按需 |
| Lead | 状态/决策/队列/验收/协调；不写 Man 代码 | 运行中 |

**不并写**：core compiler 文件只 core-2 写；dap.rs 只 dap-debug；`std/**` 只 std-host（除非 core 接入另行指派）；写域越界→报告 Lead/写 open-issues。提交协议 D517 立即生效：`git add -- 自己文件` + `git commit --only -- 自己文件 -m ...`；提交后核对 stat；禁 `git add -A`/reset/clean；混入报告 Lead。

## 下一步
0. **core-2**：OQ-U-05 S2→S3→S4→S5→S6；每切片轻量自检后 commit+push，不等 Lead；上下文不足干净停报；之后按 D90（OQ-U-05/08/09、GAP-03 等）继续或由 Lead 新排程。
1. **manual-writer**：B7 外部试用说明+`trial-feedback.yml`（不发布/不对外发帖；COMMON-01-4 仍 ⬜）；待 core-2 S3/S4 落库后同步 GL-05（OQ-U-05 S2–S6）；GL-05/COMMON-01 不关闭。
2. **dap-debug**：ISS-06 的 emit-only 小切片（emit.rs+测试，不碰 core-2 WIP）；若只剩前端/MIR 依赖则停报；ISS-05 CFI/跨平台/裸机待排期。
3. **auditor / verify-runtime**：独立预审与有界运行态无遥测观察；只写各自报告/open-issues，不改源码/状态/Gate；结果由 Lead 汇总。**不是外部人工审计、不等于完全证明无遥测**。
4. **Lead**：维护状态/决策/队列；ISS-02 排 core 接入；ISS-04/05/06 待裁定/排期；D398 已定案（D518）；外部人工审计/真实外部用户反馈仍需实际安排；后续视 core-2 进度评估第二核心写者/接力。
4. **最终验证阶段（全部清单写完后）**：恢复 D91 全量门/完整 conformance/QEMU/全量 probes/CI/性能/优化/真机/安装/独立审计/Gate-L 收口；D514 是时点后移，不是取消。
5. **成本**：无付费；D514 停止探针/重复 checkpoint/中期大检查；后续按清单项报进度。

## 历史/决策
- `设计文档/19`（D513–D517）、`docs/l9.5/gate-l-closure-mainline-plan-2027-01-01.md`、`docs/l9.5/open-issues-2027-01-01.md`、`docs/l9.5/oq-u-05-bitfields-plan-2027-01-01.md`、`docs/manual/`、`std/`、`docs/l9.5/gl-05-*`、`gl-08-*`、`gl-11e-*`、git。
