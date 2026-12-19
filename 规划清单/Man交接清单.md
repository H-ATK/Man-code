# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-60，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-19 主线 40 轮 · R39/40（GAP-25 第三刀：H2 差分 `-O0/-O2/-Os` 六路 + `h2_diff_opt_levels=3` + 证据进 CI（conformance 报告工件））完成**：提交 **`ec7a730`**（+状态提交）；官方门 **exit 0 / 1497 passed / 426.6s / 门后孤儿 0**（开跑 `26ff805`（314 收尾）+R39；门末 HEAD 仍 `26ff805`、门期间无其他提交；conformance 14/14 含 `-Os` 六路）；R1–R38、273–314 系列 CI 基本 success（R38 `c77cff1`/`c6588b8` ci success；314 `e7a2495` 子命令 `--help/-h` 任意位置（cli 20→21）+ 收尾 `26ff805`；R39 核对/回填）；**诊断码 100** 不变；测试 **1497**（R38 1496 + 314 `cli` 1）；下一轮 **R40（收口）**：稳定树全量门 + 最终审计报告 + 收口文档 + 发布前核对（**Gate-L 未过、无发布**）。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像；已列入 `workspace/restore/workspace-manifest.json` 检查）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `规划清单\Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R39/40 完成**；自动下一轮 = **R40（收口）**（稳定树全量官方门 + 最终审计报告 + 收口文档 + 发布前核对）。
  - **R39：GAP-25 第三刀——H2 差分扩到 `-O0/-O2/-Os` 六路 + `h2_diff_opt_levels=3` + 证据进 CI（conformance 报告工件）**（R33 stdout 8 例、R35 退出码 12 例 + 生成式 6 seeds 原为 `-O0/-O2` 四路；R39 扩 `-Os`；`scripts\conformance-report.ps1` 接进 CI Windows oracle job 上传工件）。改动面：`crates/lanc/tests/conformance.rs`（三套差分 `-O0/-O2/-Os` 六路；标签 `match`；「四路」→「六路」；`CONFORMANCE_INVENTORY diff_opt_levels=3` 只印一次）、`scripts/conformance-report.ps1`（`h2_diff_opt_levels=3`；打印 `opt_levels=3`）、`docs/l9.5/conformance-report.json`（重生成）、`.github/workflows/ci.yml`（Windows job Tests 后 `Conformance report (GAP-25 evidence)` + `Upload conformance report artifact`：`actions/upload-artifact@v4`、`name: conformance-report-windows`、`if-no-files-found: error`）。**无新诊断码（100）/关键字/EBNF/样本/无新测试函数**（conformance 14 项不变）。
    - **报告重生成**：`commit=26ff805`（生成时 HEAD，含 314）、`wall=105.27s`；conformance `ok/14/96.41s`：positive 108、negative 118、total 226、target_runs 6、stdout_diff 8、diff_exit 12、generated_diff 6、**opt_levels 3**；probes `ok/8/reg 10`；grammar `ok/65/12/11/38/32/6`；groups 226/226；linux_elf equal+smoke。
    - **CI 证据**：本地已验证 YAML 可解析（`yaml.safe_load`）、脚本本地 exit 0、报告字段正确；**CI 实跑 pending（R40 回填；含工件是否产出）**；报告步会在 Tests 后再跑一次 conformance（约 +100s；CI Windows job 变长）。
    - **仍不做/边界**：`-O1`/`-O3` 不在 H2 差分（正例矩阵 108 例覆盖 `-O0/-O1/-O2/-O3/-Os` 五档）；QEMU 目标机仍 `-O0/-O2`（`target_machine_scope` 未变）；`fuzz_h2.rs` 夜间 30 例仍 `-O0/-O2`；H2 全量随机非常驻；生成式常驻仍 6 seeds；报告 `commit`=生成时 HEAD（`26ff805`），R39 提交后未再重生成；CI 工件只加 Windows job（Linux/arm64 不跑 conformance，OQ-U-01 边界）；**CI 工件 ≠ 独立评审**；真机运行、Linux 宿主原生全量构建/测试、parser 与文法完整等价性、真实负载基准（GAP-13）、H2 夜间扩量仍缺；**GAP-25 仍 🟡**。
  - **测试**：无新测试函数（conformance 14 项不变）；tests 1496→**1497**（+修复 AI 314 `cli` 1：`subcommand_help_is_recognized_anywhere_after_command`，cli 20→21）；定向报告脚本 exit 0（六路差分全过）；回归：`checks`/`cli`（含 314）/`hashmap`/`user_*`/`cap_lifecycle`/`move_borrow`/`enum_drop`/`box_heap`/`test_cmd` 等；precheck 187.9s（47 行 / 763 passed / 0 failed / 1 ignored；clippy 7 crate 0；fmt 全仓 0）；**官方门 exit 0 / 1497 passed / 426.6s / 门后孤儿 0**（开跑 `26ff805`（314 收尾）+R39；门末 HEAD 仍 `26ff805`、门期间无其他提交；conformance 14/14 含 `-Os` 六路）；提交 `ec7a730`（+状态提交 `a95207f`）；CI：R11–R38、280–314 基本 success（R38 `c77cff1` ci/release success、`c6588b8` ci success；314 `e7a2495` ci success、`26ff805` ci success）；R39 推送后触发（pending；含新工件步骤，R40 回填）。
  - **GAP-03 / GL-09 现状（R31 后）**：🟡（R31 owned enum needs_drop/move/drop；R30 移动即写）；**仍缺** 多 owned 字段部分绑定泄漏细化、`*r` 移动、闭包捕获 owned、`Box` 字段部分移动、R14–R18 既有项、OQ-U-07/08/09、线程/锁/SMP/litmus。
  - **GAP-07 / GL-04d 现状（R37 后）**：🟡（R27 类型层 + R28 拷贝边界 + R29 范围算术/fail-closed + R32 审计账本 + R34 Cap 生命周期“最小但完整”（OQ-U-10）+ R37 EFAULT 可区分（`*_checked` i64 `-1`/计数））；**仍缺** 页表/CR3/映射权限、`validate`/硬件 EFAULT/故障处理、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/设备复位/任务重启、跨包域/链接分节、syscall 边界、`read_checked`/`write_checked`/`user_slice_addr`、32 位/重叠检测、`cap_revoke_all(domain)`。
  - **GAP-25 现状（R39 后）**：🟡（退出码差分 12 例 + stdout 差分 8 例 + 生成式 6 seeds，均 **`-O0/-O2/-Os` 六路**；报告 `h2_diff_opt_levels=3`/`h2_diff_exit_cases=12`/`h2_generated_diff_cases=6`；正例 108×5 档/负例 118/226 组；探针 8 测试 + 归档 10；文法 65 规则/12 决策/11 优先级/38 样本；QEMU 6（`-O0/-O2`）；Linux/ELF 可复现+smoke；CI 工件步骤已加（待实跑）；仍缺 H2 全量随机常驻、`-O1/-O3` 差分、CI 工件实跑、独立评审、真机运行、Linux 宿主原生全量、parser 完整等价性、真实负载基准）。
  - **GL-11c / GAP-30 现状（R38 后）**：🟡（`Vec`/`String` 已落；`Box<T>` R25/R26；`HashMap<i64,i64>` R36 第一刀 + R38 第二刀（12 内建：7+5）；仍缺 HashMap 其他键值/`Entry`/`for` 迭代/`try_reserve`/`shrink_to_fit`、Box 剩余（`box_set`/非 Copy `*b=`/`Box<dyn Trait>`/模式解构）、完整 std 系统子集、async/事件循环、TLS/threads、core/alloc/std crate、host std/allocator/PlatformSpec）。
  - **GL-11b/GAP-29 现状（R24 后）**：🟡 主体可用；仍缺返回借用传播、Index·Deref 精确路径、真实内核/硬件跑测、GL-11d。
  - **GL-11a/GAP-28 现状（R22 后未变）**：仍缺位域（OQ-U-05）、const 泛型（OQ-U-06）、`const fn` 长度位置、字符串/非零指针静态初值、枚举 `==`、`const fn` `unsafe`。
  - 门/孤儿：**门后孤儿 0**（门 exit 0 / 1497 / 0 failed / 6 ignored / 426.6s；门期间无其他提交）；提交：**`ec7a730`**（9 文件 +139/−45；+状态提交）；CI：R11–R38、280–314 基本 success（R38 `c77cff1` ci/release success、`c6588b8` ci success；314 `e7a2495` ci success、`26ff805` ci success）；R39 推送后触发（pending；含新工件步骤，R40 回填）。**Gate-L 未过、无发布**；P0 = GAP-03/07/25。
- **修复支线（均已提交，main）**：273–314 已提交（…309 `88dde87` 子命令 `--help/-h` 统一（cli 16→17）；310 `99a1117` doctor D10 lsp 优雅收尾 + dap TempDir 重试（cli 17→19）；311 `5f6819e` lsp 启动清扫死 PID man_lsp 目录（cli 19→20）；313 `46812ea` 加固 `dap_disconnect_keep_debuggee_runs_free` 时序（修 9538a0b CI windows flaky）；314 `e7a2495` 子命令 `--help/-h` 任意位置（cli 20→21）+ 收尾 `26ff805`）；315 WIP 观察中，不碰。Lead 另有 ED-54..ED-60 与 OQ-U-10 裁决 `f7f5034` 等文档提交。
- **待修清单**：277 条已由 281 核对删除；287–314 回填；R34 发现的 doctor D11 固定目录并发竞态已由 308 修复；R35–R39 无新增待修项；新路径 `规划清单/Man语言-待修清单.md`。
- **当前工作树**：主线 R39 已提交（`ec7a730` + 状态提交 `a95207f`；门末 HEAD `26ff805` 含 314）；修复 AI 315 WIP 与 Lead 文档 WIP 观察中，不碰。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28/29/30/07/25 🟡 部分；诊断码 **100**（`E-CAP-REVOKED` 运行期码另记）。

## 二、下一步

- **主线 AI（下一轮）**：**R40（收口）**——稳定树全量官方门（含 R39 的 `-Os` 六路 conformance；回填 R38–R39 CI 与 R39 CI 工件实跑结果）；最终审计报告（R33–R39 增量、P0/Gate-L/测试 1497/诊断码 100/CI/工件/遗留/边界）；22/17/三环/21 §290/台账 R40/HANDOFF/manifest/交接；发布前核对（**Gate-L 未过、无发布**；对外只写“开发中 / Gate-L 未过 / 未发布”）。
- **修复 AI**：续期窗口 300–339 继续待修清单；只修支线，不碰主线 core；314 已提交（`e7a2495`+`26ff805`）。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”；OQ-U-10 已裁决并 R34 实现（19 §4.12）；GAP-07 其余项仍 P0。
- **注意**：同一时间只一个全量门；修复 AI 快速提交按 **P-51**（门跑开跑快照；门末 `touch` 新 Cargo 提交做定向复跑；如实记账）；**P-48**（mtime 假 fresh）；**P-52**（Cap 句柄/revoke 标移走/unsafe fn 体/QEMU `BL` 前缀）；**P-53**（退出码差分模板/生成式只验四路一致/报告新字段/别宣称 H2 随机常驻）；**P-54**（HashMap 偏移/缺键 get 探针/`remove` bool 触发 E-UNUSED-RESULT/加 TyData 变体同步）；**P-55**（用户拷贝 `-1→0` 映射保旧契约；`-1` 只算术 EFAULT；host 别碰算术合法的未映射地址；`unsafe` 是语句；usize 诊断显 u64；audit 加 checked）；**P-56**（HashMap 第二刀：容量判据 `cap*3≥需求*4` 与 2^60 守卫；snapshot 循环 `%j` phi 支配；`&HashMap` 要 `*m`；`E-UNUSED-RESULT` 只拦非尾；keys/values 绑定 `let` 才自动 Drop）；**P-57**（`CONFORMANCE_INVENTORY` 求和：`diff_opt_levels` 只印一次；差分标签 `match`；`.ps1` 保留 BOM；CI 工件步骤本地只能验证 YAML/脚本，实跑 pending）；**先全仓 `cargo fmt --check` 再开 gate**；precheck 清单含 `checks`/`nll`/`nll_driver`/`borrow_soundness`/`move_borrow`/`enum_drop`/`audit_cap`/`cap_lifecycle`/`cap_qemu`/`hashmap`/`user_copy`/`user_ptr`/`user_range`/`box_heap`/`test_cmd`/`conformance`/`cli`/`dap`/`l-types`/`--bin lanc`。

## 三、本轮（主线 R39）新增/改动文件

- 测试：`crates/lanc/tests/conformance.rs`（三套差分 `-O0/-O2/-Os` 六路 + `diff_opt_levels=3` 库存行）。
- 脚本/CI：`scripts/conformance-report.ps1`（`h2_diff_opt_levels`）；`.github/workflows/ci.yml`（Windows job：conformance 报告 + artifact 上传步骤）。
- 报告：`docs/l9.5/conformance-report.json`（重生成，`commit=26ff805`、`h2_diff_opt_levels=3`）。
- 文档：`docs/l9.5/gap-25-os-ci-2026-12-19.md`（新）、22 GAP-25、17（L366/L384）、三环（L163/L175/L195）、21 §289、`KNOWN_PITFALLS` P-57；台账、`HANDOFF.md`、`status/manifest.json`、交接。
