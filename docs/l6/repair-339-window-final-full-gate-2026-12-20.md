# 待修专项第 339 轮（窗口 300–339 末轮）：全量稳定树门 **1520 passed / 0 failed / 6 ignored** + CI/发布最终核对（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 339 轮 = 项目 **197/200**（窗口 **40/40 末轮**；goal 轮次 38/40，若续至 340/341 则项目 198/199，额度 200 未满——见 §5）。
> 来源：待修 §3「验收/复核」——第 337 轮做过分套件全量自检（checks/dap/cli/test_cmd/enum_drop/bin/audit_cap），但**未跑全 workspace 门**；且 317–338 累计 +23 测试后应核「下一门预期 1520」。本轮在窗口末轮跑全量门并核 CI/发布。
> 范围：只读验证 + 证据/清单回填；提交 `ad0e4ec`（证据）、`待修回填`（见 git log）。

## 1. 全量稳定树门（快照 `C:\tmp\man-origin-339` = HEAD `04c0621` + `设计文档`/`规划清单` 副本）

- **`cargo test --workspace`**：**1518 passed / 0 failed / 6 ignored**（121 个测试二进制；总耗时约 7min，02:40→02:48；`gate_exit=0`）。
  - 关键套件：`checks` **365 passed / 1 ignored（159.14s）**、`conformance` **14 passed（102.34s）**、`dap` **91**（14.07s）、`cli` **23**（1.22s）、`test_cmd` **24**（6.26s）、`bin` **63**、`enum_drop` **2**、`audit_cap` **2**、`grammar_contract` 4/4。
  - 注：`git archive` 对中文目录名解包乱码（`设计文档`→`璁捐鏂囨。`），`grammar_contract::grammar_doc_copy_is_in_sync_with_machine_readable_copy` 首次在快照因读不到 `设计文档/05-语法完整文法.md` 失败；从仓库复制 `设计文档/`+`规划清单/`（同 HEAD）后重跑通过——**非产品/测试缺陷**（真实 worktree 不受影响）。
- **显式 `#[ignore]` 门测试**（`scripts/check.ps1` 同款命令）：
  - `checks::global_address_is_valid_at_runtime --ignored --test-threads=1` → **PASS（4.22s）**；
  - `fuzz_h1::fuzz_h1_structural_smoke --ignored --test-threads=1` → **PASS（1.83s）**。
- **合计：1520 passed / 0 failed / 6 ignored = 预期 1520 ✓**（R40 稳定树门 1497 + 317–338 共 +23：`checks` +2、`dap` +12、`cli` +3、`test_cmd` +2、`enum_drop` 0、bin 0、audit_cap 0；317–338 明细见各轮证据）。
- 验证方式说明：快照只读测试（不改源码）；`CARGO_TARGET_DIR=C:\tmp\target-283`；`PATH` 含 LLVM 23.1.7；本机无其它重进程（跑前查 `cargo/rustc/lanc/clang/qemu` 为空）。

## 2. 最终清理（gate 后）

- 临时目录：`lanc-*` **仅 3 个新**（02:41–02:42；02:30 的 7 个旧目录已不在 → 330 清扫生效）；`lanc-checks` 855 文件/0.67MB、`lanc-tests` 22 文件/0.13MB；无 `man-dap-*`/`lanc-dap-*`/`lanc-cli-help-*`/`lanc-doctor-smoke-*`/`man-doctor-probe-churn-*`/`man_lsp-*`/`man-lanc-test-*` 残留。
- 进程：无 `lanc`/`a.out`/`qemu-system`/`clang`/`ld.lld` 测试孤儿（仅 DSH 与自身 PowerShell）。
- 仓库：`git status` 干净；**无锁**；无主线 WIP/新主线轮（R1–R40 收口，`e96c0b6` 回填）。

## 3. CI / 发布（02:48 认证查询）

- **CI 验证**：`201dd47`（337 doctor 探针修复）CI `50524449830` **success** ✓；`143f07a`（337 待修）CI `50524535231` success；`c02e22b`（337 证据）CI `50524521555` success；`8f8ef0f`/`fde9464`/`a570de5`/`ebbd418`/`2c38be7`/`56c449e`/`4149dbf` CI success；`16aa6c2`（336）CI `50523592396` failure = 修复前 doctor 竞态（历史）。
- **dev-latest 一致**（updated `18:44:33Z`）：`SHA256SUMS` 5/5 **OK**、`SHA256SUMS-linux` 3/3 **OK**；= **336 `16aa6c2` release `50523592383` success**（linux sums 18:40:52；`SHA256SUMS` 18:44:33）。
- 337 `201dd47` release `50524449955` cancelled；338 `7cc48d8` release `50524741262` in_progress；339 CI/发布触发（`50524802382` 等 in_progress）。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）；§1 结论/开放项不变。

## 4. 窗口 300–339 收敛（修复 AI 43 轮小结，本轮为第 40/40 轮）

- **真实 bug 修复（旧代码实测 FAILED）**：326 `next` 越调用命中被调函数断点后 continue 假停；328 `stepIn` 落到被调入口断点报 reason=step；329 运行中 `terminate`/`disconnect` 无响应（preempt）；331 运行中 `setBreakpoints` 无响应/丢失；333 运行中查询（`threads`/`stackTrace`/`evaluate`）挂起；334 异常停住缺 `exceptionInfo` + 第一次/第二次机会不区分；337 `doctor` 探针固定名并发互踩（CI 50523152361/50523592396 失败根因）；另 327 同源 line/same-line 边界、328② bp 更新、332/335 覆盖、336 主帮助（F-4 撤销后 overflow 默认纠正）、325/330 静态/旧构建目录清扫、321/322 `lanc test` 选项校验。
- **测试/稳定性**：`checks` 364→365、`dap` ~78→91、`cli` ~19→23、`test_cmd` 22→24；临时目录从 18MB→0.66MB 级稳定；doctor 并发竞态消除。
- **未做/边界（如实）**：`stepOut` 返回地址已有用户断点守护仍未加（未复现危害）；异常停住后 `stepIn` 未单测；多线程/CFI/内联/行表回跳/间接返回行 `stepIn` 等长期边界；§18.8 外部开放项（干净 Windows VM、Fedora/RHEL rpm、arm64/Android/网络隔离、干净 Linux 全 VM）仍依赖外部环境；`lanc test` 剩余项（参数化/失败消息/shuffle 全量等）与 `Wrapping`/`Box` 等属主线/1.x。

## 5. 计数 / 额度 / 下一步

- **计数**：**当前 1520**（本轮全量稳定树门；1518 cargo + 2 显式 ignored）；下一门预期 = **1520**（无待入新测试；主线新轮另计）；`dap` 91、`cli` 23、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **额度**：第 339 轮 = 项目 **197/200**；窗口 300–339 已满 40 轮。goal 轮次当前 38/40（若按 300→339 对齐则窗口已尽；若 goal 续到 340/341，则轮次 = 198/199，**200 额度未用尽**）——剩余轮次只做待修/收尾，不越界。
- **下一步**：核 338/339 release 最终 dev-latest 与 CI；待修回填；如 goal 继续则以复核/收尾为主，直到 goal 40/40 或真实阻塞。
