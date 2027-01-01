# HANDOFF — 当前状态（D516–D524：主线 AI 接手 + 自动续轮；2027-01-01）

> **D514** 清单优先：逐项写→轻量自检→问题入 open-issues 交 fixer→继续；全清单写完后统一全量检查/性能/优化/审计/Gate 收口（D91 最终验证阶段恢复；期间不称 clean）。
> **D515** 能并行全部并行：写域隔离/小读集/grep/无全量门-probes/短报告。
> **D516** b29 退役；**core-2** 接 compiler core writer（位域 S2–S6，后暂停）。
> **D517** 共享 git index 混提交事故：`aecc0794e` 带入 std-host Pool 分片（内容未丢/不重写）；**提交必须 `git add -- own` + `git commit --only -- own` 并核对 stat**。
> **D518** D398 定案；auditor 预审/verify-runtime 观察（已完成，非外部人工审计）。
> **D519（用户）**：整个语言设计写完再搞试用；B7 仅草稿；COMMON-01-4 ⬜。
> **D522（用户）**：core-2 暂停（`552e4a6fa`；GL-04e S1–S2；无 WIP）；其他 AI inactive。
> **D523（主线 AI 接手，2027-01-01 14:51）**：GL-04e S3–S4 已交；**GL-08 G8-5a 已交（`b5f632d18`）**；下一步 GL-08 余项 → GL-04f；D514 清单优先；不称 clean。
> **D524（用户 15:08）**：压缩每点非开发文档；主线每轮自动下一轮直到整个 Gate-L 清单全部推完（含最终验证/性能/优化）；详见 19 D524 + `docs/l9.5/mainline-auto-loop-2027-01-01.md`。

## 一句话
**主线 AI 已接手（GL-04e S1–S4、GL-08 G8-5a 已交）；下一步 GL-08 余项 → GL-04f；Gate-L NOT_PASSED、1.0 未完成、不称 clean。**

## 当前状态（截至 2027-01-01 14:51）
- 最新：主线 AI 接手（D523）；GL-04e S1–S4（S3 `3cedef04f`/S4 `d967f474b`）+ GL-08 G8-5a（`b5f632d18`）；ISS-07 FIXED；其他 AI 停等。
- **GL-04e S3/S4**：`package_visibility` 14/14；l-hir visibility 13 等回归过；fmt 0；07/22 回填（GAP 不关）。**GL-08 G8-5a**：`PlatformSpec` + `use std` 门（`E-PLATFORM-STD-UNAVAILABLE`；codes 105；platform 7+8）；下一步 GL-08 余项 → GL-04f 余项。
- B39 停于 R10/40（`8657396f4`；checkpoint 回填 `47cbfcc77`；991/991，2010.83s）；R11–R40/B40 不跑。tests 2917（B39-R10 基线；D514+ 未重算，最终验证重算）；miscompile 991/991；探针 730 目录/6570；clean 0/10。
- **b29 已交（不写 closed）**：GL-04b v1 S1–S6、OQ-U-06 const 泛型 v1（已知缺口保留）；GAP-05/GL-11a 仍 OPEN。
- **OQ-U-05 位域**：S1–S6 已落（`516ed13f8`/`d26385267`/`7919f8d69`/`b06e31aaa`/`2725a829d`；bitfields 14/14）；**GAP-28/GL-11a 未关**；已知限制保留。
- **dap-debug**：panic 帧 `4110fd85e`；调用者帧 `97c272771`；词法块 `93f67a816`；全局 DWARF `6d2ac69a4`；**DAP Globals `38b2b6c75`（DAP 112 + bin 75）**；DAP-only 已尽，停等；ISS-06 子项1/3、ISS-05 跨域待排期；GL-11e/GAP-24 未关。
- **manual-writer**：GL-05 B0–B5、COMMON-01 B6（`51ae12fad`；10/10 LICENSE 一致 MITNC，SHA `9d9ca130…`；COMMON-01-4 ⬜，5 项未签核）、B7 外部试用材料（`1dd94f18f`；**D519 后置，仅草稿，未外发**）完成；**B8 `5224c77f0`（GL-05 位域 S1–S6/v0.3.6）与 B9 `528b02f0e` 完成，暂歇**；GL-05/COMMON-01 未关。
- **COMMON-01**（B6 证据；B9 同步）：1/2/3/5 证据部分（**运行态观察 `3692da63c`：Windows 有界轮询 0 目标 socket；非抓包/断网，ISS-08 OPEN**；完整复跑/外部审计/用户、Ubuntu strict air-gap 等待）；**COMMON-01-4 未达成**（D519 后置，dogfood 不算）；Gate COMMON-01-1 已按 D505 补 Pure 例外（当前 LICENSE 不改）。
- **std-host**：G8-0/G8-1/G8-5前置/Pool 独立运行时参考切片1–4完成（`std/` 55/55；Windows 实跑；Linux musl 仅编译）；**非 Man 端到端、GL-08/GAP-17/20 未关**；停等 ISS-20270101-02 接入（GL-04b 后由 core writer）；切片4落在 `aecc0794e`（D517）。
- **fixer**：ISS-01（grammar_contract）、ISS-03（panic 调试行号）、**ISS-07（P1 Volatile/Mmio 字段错位，`b06e31aaa` + 复核 `39efed859`）FIXED**；fixer 退役待命。
- **open-issues**：ISS-02 std 接入、ISS-04 Once/SpinLock BI、ISS-05 GL-11e CFI/跨平台/裸机、ISS-06 DWARF 完整变量、ISS-08 运行态观测缺口 OPEN；ISS-01/03/07 FIXED（ISS-07 已 fixer 独立复核）。
- **独立预审（auditor `3defa8add`）**：无严重过度声明/新 P0；R-02 CI 后置、R-03 计数基线、R-04 提交信息计数等列最终验证清单；详见 19 D521。
- **锁**：过期 `ai-write.lock` 已回收（13:47，D407 先例）。

## 门况（不变）
- Gate-L NOT_PASSED；Gate-E BLOCKED_BY_GATE_L；Gate-S（Pure 最后阶段、当前搁置）未开始；1.0 未完成；无正式 Release；无远端 tag（本地 6 个历史 tag 保留）。
- GL-05/06/07 = 1/3（仅 GL-07 CLOSED F1）；GL-04a/GL-04c 未完成；GAP-03/07/25、FP 2、FP-STRUCT 1、FN-DIFF 3 仍开；IR-83 [P0] OPEN；P0 不 waiver；L2。
- GL-01 glibc 边界（D398；19 D518）：lanc=musl static-pie；完整工具链 glibc≥2.38；Rocky 9.9 不过；Rocky 10.3 PASS；Ubuntu 24.04/Fedora 43 通过；Debian 12 占位；旧 glibc 工具链不做；GL-01/GL-10 未过。

## 并行车道（D515/D516）
| 车道 | 写域/任务 | 当前 |
|---|---|---|
| 主线 AI（接手 core-2） | compiler core；GL-08 | G8-5a 已交（`b5f632d18`）；下一步 GL-08 余项 |
| manual-writer | GL-05 文档、COMMON-01 证据/外部试用准备；`docs/manual/**`、`docs/l9.5/common-01-*`、`.github/ISSUE_TEMPLATE/` 等 | B5–B9 完成；暂歇（D519 试用草稿） |
| dap-debug | GL-11e DAP + ISS-06/DAP Globals；`dap.rs`/测试/`emit.rs`+测试 | DAP-only 已尽；停等跨域排期 |
| std-host | GL-08 独立运行时参考；`std/**` | 切片1–4 完成，停等接入 |
| auditor | 独立预审（非外部人工审计）；`docs/l9.5/independent-preaudit-*` | 已完成 `3defa8add`；无严重过度声明/新 P0 |
| verify-runtime | 运行态无遥测/无网络观察；`docs/l9.5/common-01-runtime-network-observation-*` | 已完成 `3692da63c`；有界观察；ISS-08 OPEN |
| fixer | open-issues 修复 | ISS-01/03/07 完成；按需 |
| Lead | 状态/决策/队列/验收/协调；不写 Man 代码 | 运行中 |

**不并写**：core compiler 文件只 core-2 写；dap.rs 只 dap-debug；`std/**` 只 std-host（除非 core 接入另行指派）；写域越界→报告 Lead/写 open-issues。提交协议 D517 立即生效：`git add -- 自己文件` + `git commit --only -- 自己文件 -m ...`；提交后核对 stat；禁 `git add -A`/reset/clean；混入报告 Lead。

## 下一步
0. **主线 AI 已接手（D523）**：**GL-08 核心接入进行中**（G8-5a 已落 `b5f632d18`；余项：Man std 模块、其余 `E-PLATFORM-*`、`try_*`/OOM 注入、ISS-02）；之后 GL-04f 余项；D514 清单优先、轻量自检、提交即继续；问题入 open-issues。
1. **manual-writer**：B8/B9 完成、暂歇；B7 试用材料仅草稿（D519 后置：不公开/不邀请；COMMON-01-4 ⬜）；GL-05/COMMON-01 不关闭。
2. **dap-debug**：DAP-only 已尽，停等；ISS-06 子项1/3、ISS-05 跨域待排期（待 core-2 释放核心/Lead 指派）。
3. **auditor / verify-runtime**：auditor 预审完成（`3defa8add`/`3aad59442`；R-01–R-12 列最终验证清单）；verify-runtime 观察 `3692da63c` 完成（有界、非抓包/断网）；**非外部人工审计/不等于完全证明无遥测**。
4. **Lead**：维护状态/决策/队列；外部人工审计/试用按 D519 后置。
5. **最终验证阶段（全部清单写完后）**：恢复 D91 全量门/完整 conformance/QEMU/全量 probes/CI/性能/优化/真机/安装/独立审计/Gate-L 收口；D514 是时点后移，不是取消。
6. **成本**：无付费；D514 停止探针/重复 checkpoint/中期大检查；后续按清单项报进度。

## 历史/决策
- `设计文档/19`（D513–D517）、`docs/l9.5/gate-l-closure-mainline-plan-2027-01-01.md`、`docs/l9.5/open-issues-2027-01-01.md`、`docs/l9.5/oq-u-05-bitfields-plan-2027-01-01.md`、`docs/manual/`、`std/`、`docs/l9.5/gl-05-*`、`gl-08-*`、`gl-11e-*`、git。
