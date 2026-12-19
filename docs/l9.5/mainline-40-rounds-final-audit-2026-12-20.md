# 主线 40 轮（R1–R40，2026-12-19 → 2026-12-20）最终审计与收口（R40）

> **用户指示（2026-12-19）**：“继续。每轮结束后自动下一轮。直接开40轮” → 主线 40 轮（R1..R40），每轮一个可验证 Gate-L 主线增量；轮末自动进入下一轮。台账 `docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> **本文件 = R40 收口审计**：汇总 40 轮（重点本会话 R33–R40）、P0/Gate-L 现状、测试/诊断码/门禁/CI/工件证据、诚实边界与遗留。
> **结论先行**：**40 轮主线增量已全部完成并验证**（R1–R32 见台账/前序 evidence；R33–R39 本会话 7 个增量 + R40 收口）；**Gate-L 未过、无发布**（P0 = GAP-03/07/25 仍 🟡）；对外只能写“开发中 / Gate-L 未过 / 未发布”。

## 1. 范围与口径

- **轮次**：R1–R40（台账 40 行）；本会话执行 **R33–R40**（R33 起“剩余 8 轮”）。R1–R32 的交付/证据见台账与 `docs/l9.5/gap-*`、21 章对应小节（R1–R32 的提交与测试基线：R32 末 1475 测试、诊断码 100；R33 起 1478 → R40 1497）。
- **每轮定义**：一个可验证 Gate-L 主线增量（实现 + 测试 + 证据/文档 + 状态/交接 + 提交推送 + 孤儿清理）；**不把“预期”写成“通过”**；共享文件写前抢 `Man本地文件\ai-write.lock`；只 `git add` 自己文件；不碰修复 AI 支线/WIP；同一时间只一个全量门；不用 `github-sync.ps1`；不拆 worktree。
- **修复支线并行**：本会话期间修复 AI 落 309–314（见 §5）；主线每轮门按 **P-51** 如实处理“门期间其他提交”（R36 一次 P-51；R37 窗内 312 docs-only 无 Cargo；R38 无其他提交；R39 无其他提交）。

## 2. 40 轮总览

### 2.1 R1–R32（前序，台账/证据为准；摘要）

R1–R22：GL-11a 首刀（const/static/浮点常量运算/`const` 数组长度）、`Box` R25/R26、`UserPtr` R27、`user_copy_in/out` R28、范围算术 + fail-closed R29、GL-11b NLL R23/R24、`dyn`/闭包（第 112–123 轮）等；R30 移动即写（GAP-02 补漏）、R31 含堆载荷 enum 的 needs_drop/move/drop（GAP-03 部分）、R32 审计账本 + OQ-U-10 设计稿（GAP-07 第四刀）。**R32 末：tests 1475、诊断码 100**；GAP-01/02/18 已关闭；GAP-03/07/25 仍 🟡；Gate-L 未过。

### 2.2 R33–R39（本会话 7 个增量）

| 轮 | 主题（P0/GAP/GL） | 交付要点 | 测试（全仓） | 官方门 | 提交 |
|---|---|---|---|---|---|
| R33 | GAP-25 H2 stdout 差分扩量 | `man_vs_c_stdout_differential_smoke` 2→8 例（循环/分支/数组/位运算/嵌套循环/gcd/除法取余/递归），Man/clang 四路 stdout+退出码 + 手算期望；报告 `h2_stdout_diff_cases=8` | 1478 | 通过（R33 gate） | `5a0f4e7`（+状态提交） |
| R34 | GAP-07 Cap 生命周期“最小但完整”（OQ-U-10） | Cap=i64 句柄（slot+epoch）、256 槽状态表、`cap_derive`（权限/范围 ⊆ 父）、`cap_revoke`（子树失效）、作用域退出自动撤销（Drop glue）、访问前校验 → 运行期 `E-CAP-REVOKED`（有定义失败）、`cap_valid`、审计覆盖 derive/revoke；`cap_lifecycle.rs` 3 项 + `cap_qemu.rs` 1 项（QEMU `BLBV`） | 1482 | 通过（R34 gate） | `21882d2`/`8b3e472` |
| R35 | GAP-25 退出码差分 + 生成式差分 | `man_vs_c_differential_smoke` 6→12 例；新 `man_vs_c_generated_differential_small_seeds`（LCG 6 seeds 同参数 Man/C 四路）；报告 `h2_diff_exit_cases=12`/`h2_generated_diff_cases=6`；conformance 13→14 | 1487 | 通过（R35 gate） | `0f597ad`/`3ca50ca`/`4cafc2e` |
| R36 | GL-11c `HashMap<i64,i64>` 第一刀 | `TyData::HashMap`（全部 30 种）、`{ptr,len,cap}` 24B、非 Copy/needs_drop/Send+Sync；开放寻址（表项 24B、哈希混合、线性探测、负载 ≤3/4 倍增、墓碑）；7 内建（new/insert/get/contains/remove/len/clear）；缺键 get panic、remove 返回 bool；自动 Drop 释放表；`hashmap.rs` 3 项 | 1491 门 → 1493 终（+310 cli 2） | 通过（1491；P-51 重跑 → 1493） | `f45bf32`/`5af7b17`/`1a562ca` |
| R37 | GAP-07 用户内存拷贝 EFAULT 可区分 | `user_copy_in_checked`/`user_copy_out_checked` → i64（`-1`=算术 EFAULT/空指针且不触碰内存、`>=0`=元素数、`0`=空拷贝；同两端类型/纯数据/`unsafe` 要求）；`@__man_user_copy` 算术非法 `ret -1`，旧 `user_copy_in/out` codegen `-1→0` 保 fail-closed 契约；`*_checked` 计入 audit `user_copy_sites`；`user_copy.rs` 2→3 项 | 1495 | 通过（1495；窗内 312 docs-only） | `d4612ba`/`74d8779` |
| R38 | GL-11c `HashMap` 第二刀 | 容量 API `hashmap_with_capacity`（n=0 不分配；cap=最小 2 的幂 ≥8、`cap*3≥n*4`；2^60 守卫）/`hashmap_capacity`（只读不分配）/`hashmap_reserve`（循环 grow；2^60 守卫）；`hashmap_keys`/`hashmap_values` → owned `Vec<i64>` 快照（空表不分配；顺序未定义）；12 内建；新分配点计 no_alloc/ISR/CS；`hashmap.rs` 3→4 项 | 1496 | 通过（1496） | `8a994c5`/`c77cff1`/`c6588b8` |
| R39 | GAP-25 `-Os` 六路差分 + 证据进 CI | 三套差分（退出码 12/stdout 8/生成式 6）扩 `-O0/-O2/-Os` 六路；`CONFORMANCE_INVENTORY diff_opt_levels=3`；报告 `h2_diff_opt_levels=3` 并重生成（`commit=26ff805`）；`ci.yml` Windows job Tests 后加 `Conformance report (GAP-25 evidence)` + `upload-artifact@v4`（`conformance-report-windows`）；无新测试函数；conformance 14 项不变；`user_copy`/`hashmap`/`cap_*` 等回归 | 1497（+314 cli 1） | 通过（1497；含 `-Os` 六路） | `ec7a730`/`a95207f`/`353afe9` |

> 注：R33 官方门经 P-51 定向复跑（bin 63/cli 15/dap 71）后最终 1478；R34–R39 门结果见各 evidence。

### 2.3 R40（收口，本轮）

- **稳定树全量官方门**：**exit 0 / 1497 passed / 0 failed / 6 ignored / 123 行 / 406.0s / `QUALITY GATE PASSED` / 门后孤儿 0**（开跑 HEAD `51685da`（314 待修回填，docs-only）+ 无新代码；**窗内修复 AI 315 `8e20dff` 落盘**（`test_runner.rs`/`tests/test_cmd.rs`；扩展既有测试、无新增测试函数）→ 门末 HEAD `b746ff0`；**P-51**：最终 HEAD `b746ff0` touch 315 两文件定向复跑 `--bin lanc` 63 + `--test cli` 21 + `--test test_cmd` 22 = **106 passed / 0 failed**；最终测试 **1497**）。
- **最终审计**：本文件；文档回填：22/17/三环/21 §290/台账 R40/HANDOFF/manifest/交接。
- **CI 回填**：R39 CI `50511910229`（`a95207f`）**success**——windows job `Tests`/`Conformance report (GAP-25 evidence)`/`Upload conformance report artifact` 全 success；`conformance-report-windows` 工件已产出（4 个：run `50511910229`/`50511931058`/`50511956409`/`50512260727`；1599B/1598B）；R38–R39 事实见 §4；**R40 `50a938f` ci `50513824217` success**（3 job + 工件 1601B；累计 6 个工件）；315 failure 已由 316 根因修复（测试隔离 temp 根；见 §5）。
- **发布前核对**：**Gate-L 未过 → 不发布、不打 tag、不 bump 版本**；`dev-latest` 发布物仍为既有 CI release 流程（非 1.0 发布）。
- **收尾**：锁已释放（`mainline R40`）、门后孤儿 0、工作树干净、HEAD = `e885ad1`（+状态提交）；目标（40 轮）达成。

## 3. 最终状态（以 status/manifest.json 为准）

- **测试**：**1497**（官方门 1497 / 0 failed / 6 ignored；窗内 315 扩展既有测试、无新增函数；P-51 定向 106 passed）；`1497 = R33 1478 + cap_lifecycle 3 + cap_qemu 1 + 306 dap 1 + 307 dap 2 + 生成式 1 + 308 cli 1 + 309 cli 1 + 310 cli 2 + 311 cli 1 + 314 cli 1 + hashmap 4 + user_copy 1`；R33–R40 净增 22（含并行修复支线 309–314 的 7 个 CLI/DAP 测试）。
- **诊断码**：**100**（R33–R40 无新增诊断码；`E-CAP-REVOKED` 运行期码另记）；EBNF 65 规则 / 38 样本；conformance 14 tests：正 108 × 5 档 + 负 118（226 组）、target_runs 6（QEMU `-O0/-O2`）、H2 差分 12 退出码 + 8 stdout + 6 生成式（均 `-O0/-O2/-Os` 六路）、归档 10、探针 8 测试、Linux/ELF 可复现 + smoke。
- **官方门（R40 稳定树）**：**exit 0 / 1497 / 0 failed / 6 ignored / 123 行 / 406.0s**（开跑 `51685da`；窗内 315 → 门末 `b746ff0`；P-51 定向 106 passed）。
- **CI**：R38–R40 成功；R39/R40 工件步骤实跑通过（累计 6 个 `conformance-report-windows` 工件）；315 `8e20dff` 单独 ci failure（windows Tests）已由 316 根因修复（`doctor_handshake_cleans_lsp_temp_dir` 与并行 lsp 死 PID 目录测试在全局 `%TEMP%` 互踩 → 隔离 temp 根；`7715955`；见 §5）。
- **收尾**：门后孤儿 **0**；工作树干净；锁已释放（`mainline R40`）；R40 提交 `e885ad1`/`50a938f`（门 1497；CI `50513824217` success）；R40 之后修复支线 316/317 继续落盘（`7715955`/`0261d34`；非主线轮；下一门 1498 预期）。
- **对外口径**：开发中；**Gate-L 未过；未发布**；不宣称“1.0 已发布/可用/已采用”。

## 4. R40 收口验证

- **稳定树官方门**：**exit 0 / 1497 passed / 0 failed / 6 ignored / 123 行 / 406.0s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt/clippy 0、Linux musl 过、QEMU boot smoke 1 + H1 fuzz 1（1.83s）；conformance 14/14（含 `-Os` 六路差分）；开跑 `51685da`（314 待修回填，docs-only）+ R40 仅文档；**窗内 315 落盘** → 门末 `b746ff0`；**P-51 定向复跑**（最终 HEAD `b746ff0` touch `test_runner.rs`/`tests/test_cmd.rs`）：`--bin lanc` 63 + `--test cli` 21 + `--test test_cmd` 22 = **106 passed / 0 failed**；最终 tests 1497（= R39 1497；315 只扩展既有测试）。
- **R39 CI 工件核验**：run `50511910229`（`a95207f`）**completed/success**（3 job 全 success）；windows steps：`Tests: success`、`Conformance report (GAP-25 evidence): success`、`Upload conformance report artifact: success`；`actions/artifacts` 实测 `conformance-report-windows`（1599B，run `50511910229`；另有 `50511931058`/`50511956409`/`50512260727` 共 4 个，1599/1598B）→ **“证据进 CI”实跑验证通过**。
- **R38–R39 CI**：R38 `c77cff1` ci `50509844320` success / release `50509844350` success、`c6588b8` ci `50509868421` success；R39 `ec7a730` 随 `a95207f` 推送（`50511910229` success）；`353afe9` ci `50511931058` success；`51685da` ci `50511956409` success；`a95207f` release `50511910185` cancelled（并发，非失败）；315 `8e20dff` ci `50512192186` **failure**（windows Tests；同代码树 `b746ff0` ci `50512260727` **success**（3 job + 工件 1598B）；日志 403 无法取；本地 P-51 定向 106 passed；疑 flaky/CI 环境；如实记录，待 Lead/修复 AI 复核）、release `50512192302` success；`b746ff0` ci `50512260727` success。
- **R40 CI**：**R40 `50a938f` ci `50513824217` success**（3 job 全 success；windows `Tests`/`Conformance report (GAP-25 evidence)`/`Upload conformance report artifact` 全 success；工件 `conformance-report-windows` 1601B；累计 **6 个**工件（`50511910229`/`50511931058`/`50511956409`/`50512260727`/`50513846789`/`50513824217`））；315 `8e20dff` failure 已由 316 定位并修复（见 §5）；R40 之后修复支线继续（317 dap 74→75、`0261d34`；下一门 1498 预期），非 R40 主线轮。

## 5. 并行修复支线（本会话窗口 309–315；非主线交付，仅记录事实）

- 309 `88dde87` 子命令 `--help/-h` 统一（cli 16→17）；310 `99a1117` doctor D10 lsp 优雅收尾（`man_lsp-<pid>` 泄漏）+ dap TempDir 重试（cli 17→19）；311 `5f6819e` lsp 启动清扫死 PID `man_lsp-<pid>` 目录（cli 19→20）；313 `46812ea` 加固 `dap_disconnect_keep_debuggee_runs_free` 时序（定位并修复 `9538a0b` CI windows flaky；`tests/dap.rs`）；314 `e7a2495` 子命令 `--help/-h` 任意位置（cli 20→21）；各收尾 docs 提交（`6b44e0d`/`1b7ee4e`/`9538a0b`/`6d53877`/`26ff805`/`51685da` 等）。修复 AI 待修回填：312=170/200、313=171/200、314=172/200、窗口 15/40。
- **315**：`8e20dff`（`test_runner.rs` + `tests/test_cmd.rs`：`lanc test --help` 断言/规则/退出码说明补全；扩展既有 `lanc_test_help_flag_prints_usage` +8 needles、无新增测试函数）+ `b746ff0` 收尾。`8e20dff` 单独 ci `50512192186` failure（windows Tests）；同代码树 `b746ff0` ci `50512260727` success（3 job + 工件）；本地 test_cmd 22/22、cli 21/21、bin 63/63；**疑 CI flaky/环境，待 Lead/修复 AI 复核**（日志 403 取不到）。
- **316**：`7715955`（`crates/lanc/tests/cli.rs`：doctor/LSP 临时目录三测试改隔离 temp 根 `IsoTemp`；根因 = `doctor_handshake_cleans_lsp_temp_dir` 对全局 `%TEMP%\man_lsp-*` 快照与并行 `lsp_sweeps_dead_man_lsp_dirs_on_start` 故意造的死 PID 目录互踩；churn 并发复现旧失败/新 PASS；cli 5 连跑 21/21、checks lsp 3/3、bin 63/63）+ `6af6f15` 证据 + `65aa006` 待修回填（316=174/200）；**解释并修复 `8e20dff` 的 CI windows Tests failure**。
- **317**：`0261d34`（`crates/lanc/tests/dap.rs`：新增 `dap_disconnect_keep_debuggee_after_pause_runs_free`——pause 后 `disconnect(terminateDebuggee=false)` 保活+解冻端到端；dap 74→75；去掉 `release_paused` 实测新测试 FAILED）+ `d04c6ba` 证据 + `720dc01` 待修回填（317=175/200、窗口 18/40；下一门 1498 预期）。
- **教训**：`9538a0b`（docs-only）CI windows Tests 失败 = `dap_disconnect_keep_debuggee_runs_free` 时序 flaky（非 Drop kill），由 313 修复；`8e20dff`（315）failure = `doctor_handshake_cleans_lsp_temp_dir` 与并行 lsp 死 PID 目录测试在全局 `%TEMP%` 互踩，由 316 改隔离 temp 根根因修复（不是 315 的 `--help` 断言本身）；两次都如实记录 failure、不写 success，再以修复证据回填。

## 6. P0 / Gate-L 现状（R40 末）

| P0/门 | 状态 | 已落（R33–R40 增补） | 仍缺（关键） |
|---|---|---|---|
| GAP-03 安全子集/并发 | 🟡 | R30 移动即写、R31 含堆载荷 enum needs_drop/move/drop、R34 Cap 生命周期 | 多 owned 字段/变体**部分绑定泄漏**细化、`*r` 移动、闭包捕获 owned、`Box` 字段部分移动、线程/锁/SMP/litmus、R14–R18 既有项、OQ-U-07/08/09 |
| GAP-07 能力/地址空间 | 🟡 | R34 Cap derive/revoke/epoch/访问校验/`E-CAP-REVOKED`/`cap_valid`/审计；R37 `user_copy_*_checked` EFAULT 可区分（算术层）+ 审计计入 | 页表/CR3/映射权限/独立地址空间、`validate`/硬件 EFAULT/故障处理、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/设备复位/任务重启、跨包域/链接分节、syscall 边界、`read_checked`/`write_checked`/`user_slice_addr`、32 位/重叠检测、`cap_revoke_all(domain)` |
| GAP-25 编译器正确性 | 🟡 | R33 stdout 差分 8 例；R35 退出码 12 例 + 生成式 6 seeds；R39 六路 `-Os` + 报告 + CI 工件步骤 | H2 全量随机常驻、`-O1/-O3` 差分、CI 工件实跑验证、独立评审、真机运行、Linux 宿主原生全量构建/测试、parser 与文法完整等价性、真实负载基准（GAP-13）、H2 夜间扩量 |
| GL-11c/GAP-30 系统 std | 🟡 | R36 `HashMap<i64,i64>` 第一刀（7 内建）；R38 第二刀（容量 API + keys/values 快照；12 内建） | HashMap 其他键值/`Entry`/`for` 迭代/`try_reserve`/`shrink_to_fit`、`Box` 剩余（`box_set`/非 Copy `*b=`/`Box<dyn Trait>`/模式解构）、完整 std、async/事件循环、TLS/threads、core/alloc/std crate、host std/allocator/PlatformSpec |
| GL-11a/GAP-28、GL-11b/GAP-29 | 🟡 | （R33–R40 未新增；既有 R22/R24 基座） | 位域/const 泛型/`const fn` 长度位置等；返回借用传播、Index·Deref 精确路径、真实内核/硬件跑测 |
| GL-09 / GL-10 / GL-08 / GL-04a..f / GL-11d/11f–k / GL-05–07 | 🟡/⬜ | 安全子集、Cap、NLL、Drop/枚举、审计、诊断、conformance、CI 矩阵 | 见 22 章/三环清单；**Gate-L 未过**；P0 GAP-03/07/25 未关 |

- **Gate-L 结论**：**未过**（P0 GAP-03/07/25 仍 🟡；GL 其他项未全过；真实负载基准/真机/独立评审/Linux 原生全量/手册 dogfood 契约等未完成）。
- **发布**：**无发布**（无 1.0 发布、无版本 tag；`dev-latest` 为开发期滚动预发布，不等同发布）。
- **对外材料**：只写“开发中 / Gate-L 未过 / 未发布”。

## 7. R33–R40 证据索引

- R33：`docs/l9.5/gap-25-differential-2026-12-19.md`、21 §283；
- R34：`docs/l9.5/gap-07-cap-lifecycle-2026-12-19.md`、21 §284；
- R35：`docs/l9.5/gap-25-diff2-2026-12-19.md`、21 §285；
- R36：`docs/l9.5/gap-30-hashmap-2026-12-19.md`、21 §286、`KNOWN_PITFALLS` P-54；
- R37：`docs/l9.5/gap-07-efault-2026-12-19.md`、21 §287、P-55；
- R38：`docs/l9.5/gap-30-hashmap-cap-2026-12-19.md`、21 §288、P-56；
- R39：`docs/l9.5/gap-25-os-ci-2026-12-19.md`、21 §289、P-57、`docs/l9.5/conformance-report.json`、`.github/workflows/ci.yml`；
- R40：本文件、21 §290、台账 R40 行、`HANDOFF.md`、`status/manifest.json`、`规划清单/Man交接清单.md`；
- 40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`；门禁脚本 `scripts/check.cmd`；报告脚本 `scripts/conformance-report.ps1`。

## 8. 遗留（R40 之后建议顺序；不改变 Gate-L 未过结论）

1. **P0 GAP-03 细化**：多 owned 字段/变体部分绑定泄漏（enum match 未绑定 owned 字段的析构）；`*r` 移动、闭包捕获 owned、`Box` 字段部分移动；线程/锁/SMP/litmus。
2. **P0 GAP-07 第六刀起**：页表/CR3/映射权限与独立地址空间、`validate`/硬件 EFAULT/故障处理、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/设备复位/任务重启、跨包域/链接分节、syscall 边界、`read_checked`/`write_checked`/`user_slice_addr`、32 位/重叠检测、`cap_revoke_all(domain)`。
3. **P0 GAP-25**：H2 全量随机常驻/夜间扩量、`-O1/-O3` 差分、CI 工件实跑验证（本轮）、独立评审、真机运行、Linux 宿主原生全量构建/测试、parser 完整等价性、真实负载基准（GAP-13）。
4. **GL-11c**：HashMap 其余键值/`Entry`/`for` 迭代/`try_reserve`/`shrink_to_fit`、`Box` 剩余、完整 std/async/TLS/threads、core/alloc/std crate、host std/allocator/PlatformSpec。
5. **其他**：GL-11a 剩余（位域/const 泛型）、GL-11b 返回借用传播/真实内核、GL-11d/11f–k（真机/性能/独立验证/调试/测试/工具链）、GL-08/09/10、手册/dogfood/契约（GL-05–07）、COMMON-01。
6. **发布前置**：P0 清零 + Gate-L 全部通过 + 真实负载基准/独立评审/真机等证据；**在此之前只写“开发中 / Gate-L 未过 / 未发布”**。

## 9. 审计签署（事实清单）

- 40 轮台账 R1–R40 齐全（本会话 R33–R40）；R40 收口门/CI/孤儿/锁/工作树：见 §3–§4；
- R33–R39 每轮均有：实现/测试/证据/文档/状态/交接/提交推送/孤儿清理记录（见各 evidence 与台账）；
- 未把“预期”写成“通过”；未把 Gate-L 写成已过；未宣称发布；
- 未触碰修复 AI 的待修支线/WIP（只读其提交事实并在状态中如实记录）；未 `git add -A`；未 force push；未改 remote。
