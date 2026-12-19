# 待修专项第 337 轮：doctor 并发探针竞态修复（CI `50523152361` 失败根因：D2/D9 假失败）+ 全量自检与临时目录复核（`cli` 22→23）（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 337 轮 = 项目 **195/200**（窗口 38/40）。
> 来源：CI 运行 `50523152361`（`7ccb5db` = 334 证据提交，docs-only 却 failure）→ windows job `155892773617` 失败步骤 `Tests`：`doctor_concurrent_runs_use_isolated_temp_dirs` panic at `crates/lanc/tests/cli.rs:438`（某 doctor 退出非 0）。排查：`lanc doctor` 的 `dir_writable()` 探针用**固定文件名 `.lanc-doctor-probe`** 写在共享目录（MAN_HOME / 包缓存）——并发 doctor 互相 write/remove 同名探针：一方删除进入 delete-pending 时另一方 create 失败 → **D2（E-DOCTOR-HOME）/D9 假失败、doctor 退出 1**。
> 范围：`crates/lanc/src/cli.rs`（`dir_writable` 探针按 pid 隔离）、`crates/lanc/tests/cli.rs`（+1 回归）；提交 `201dd47`（基于 `ebbd418`）。

## 1. 复现（旧代码）

- 本地并发压测：`lanc doctor` ×12 并发 ×20 轮（240 次）→ **1 次 `[FAIL] D2 (E-DOCTOR-HOME) MAN_HOME 不可写`、exit=1**（其余 239 次 ok）。
- 新回归测试 `doctor_concurrent_runs_ignore_legacy_shared_probe_churn`（旧 `cli.rs` 代码 + 新测试）：**4 次里 2 次 FAILED**（`doctor(pid …) 应退出 0（旧固定探针并发假失败 D2/D9）`）——竞态窗口小、旧代码间歇失败；CI 32 次并发 doctor（6×多轮）命中。
- 与 CI 失败现象一致（该测试断言 doctor exit 0 / `0 errors`；其它 21 个 cli 测试通过）。

## 2. 修复（`cli.rs::dir_writable`）

```rust
let probe = dir.join(format!(".lanc-doctor-probe-{}", std::process::id()));
let ok = std::fs::write(&probe, b"x").is_ok();
let _ = std::fs::remove_file(&probe);
```
- 与 304/308 对 `lanc-doctor-smoke-<pid>` 的隔离同理；**只写/删自己的探针**，不再互踩；D2/D9 恢复真实判定。
- 新回归 `doctor_concurrent_runs_ignore_legacy_shared_probe_churn`：`MAN_HOME=<临时目录>`，同伴线程不停建/删旧固定名 `.lanc-doctor-probe`；并发 12 个 `lanc doctor` 全部 exit 0 + `0 errors`；结束无 `.lanc-doctor-probe*` 残留（新探针用完即删）。
- 该测试对旧实现**概率性**暴露（2/4）、对新实现确定性通过（churn 只碰旧名）。

## 3. 全量自检（快照 `C:\tmp\man-origin-337` = `ebbd418` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`；本机无其它重进程）

| 套件 | 结果 |
|---|---|
| `checks` | **365 passed / 0 failed / 1 ignored**（160.44s） |
| `dap` | **90 / 90**（13.19s） |
| `cli` | 修前 22/22（0.95s）→ 修后 **23 / 23**（2.48s） |
| `test_cmd` | **24 / 24**（6.32s） |
| `enum_drop` | **2 / 2**（1.33s） |
| `bin lanc` | **63 / 63** |
| `audit_cap` | **2 / 2**（0.04s） |
| fmt / clippy | 0 |
- 合计数 = 1497 + 21 + 1（337 cli 回归）= **下一门预期 1519**（主线新轮另计）。

**临时目录/清理复核**：
- 全量 checks 前 `lanc-*` **7 个陈旧**（02:08，应清）；跑完后旧 7 个 **全被 330 清扫**（`old-8-still-present=0`），仅本轮 **7 个新鲜**（02:30）保留 → 330 `sweep_stale_lanc_build_dirs` 在真实全量 run 中生效；
- `lanc-checks` 853 文件/0.66MB、`lanc-tests` 22 文件/0.13MB 稳定；清 `lanc-cli-help-*` 2 个（旧帮助实验遗留）、`man-doctor-probe-churn-*` 2 个（旧代码失败测试遗留）；无 `man-dap-*`/`lanc-dap-*`/`lanc-doctor-smoke-*` 残留；无测试孤儿进程（仅 DSH/自身 PowerShell）。

## 4. CI / 发布（02:36 认证查询）

- **dev-latest 一致**（updated `18:33:54Z`）：5/5 + 3/3 OK；= **333 `a79991f` release `50522681513` success**（linux sums 18:28:57；windows full 18:33:51；release 更新 18:33:59）。
- 334/335 release **cancelled**（并发）；336 `16aa6c2` release in_progress；337 `201dd47` release pending。
- CI：`50523152361`（`7ccb5db`）failure（=本轮修复的 doctor 探针竞态，与 334 代码无关）；`50523443912`（`fde9464`）success；`50523224608`（`56c449e`）success；`50523077518`（`4149dbf`）success；`50523656047`/`50523643720`/`50523592396`/`50523458650`/`50523395488` 仍 in_progress → **下轮（338）核 336 release 最终与 `201dd47` CI**。
- `docs/l7/acceptance-18.8.md` §0.4 追加「02:36 最终核对」（含 CI 事故与修复）；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 主线 / 边界

- **计数**：当前 1497（R40 稳定树门）；317–320 各 `dap` +1、321/322 各 `test_cmd` +1、325 `checks`/`cli` 各 +1、326 `dap` +1、327 `dap` +2、328 `dap` +2、329 `dap` +2、330 `checks` +1、331 `dap` +1、332 `dap` +1、333 `dap` +1、334 `dap` +1、335 `dap` +1、337 `cli` +1 → **下一门预期 1519**（=1497+22；主线新轮另计）；`dap` **90**、`cli` **23**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 收口；`e96c0b6` 回填；当前无新主线轮/无锁。
- 边界：doctor 探针残留仅在 `remove_file` 失败时可能留 `.lanc-doctor-probe-<pid>`（极小、可忽略）；D11 `lanc-doctor-smoke-<pid>` 不变；`stepOut` 返回地址已有用户断点守护仍未加（未复现危害）；多线程/CFI/内联/行表回跳/间接返回行 `stepIn` 等不变；§18.8 开放项不变。
