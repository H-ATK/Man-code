# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-60，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-19 主线 40 轮 · R33/40（GAP-25 H2 Man↔C stdout 差分常驻扩量 2→8 例 + 报告字段）完成**：提交 **`5a0f4e7`**（+状态提交）；官方门 **1475 / 408.0s / 门后孤儿 0**（开跑 `c0ab0e6`+R33；窗内 304 dap+1、305 dap+2 落盘 → 门末 touch 后定向复跑 bin 63/cli 15/dap 71；**最终 1478**）；R1–R32、273–305 系列 CI 以 GitHub 为准（300–305 修复 AI 快速提交）；**诊断码 100** 不变；测试 **1478**；**R34 自动开始：GAP-07 Cap 生命周期“最小但完整”协议（OQ-U-10 已裁决 `f7f5034`）**；之后 GAP-25 下一刀 / GL-11c 剩余 / GAP-03 细化 / GL-11a 剩余。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像；已列入 `workspace/restore/workspace-manifest.json` 检查）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `规划清单\Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R33/40 完成**；自动下一轮 = **R34/40**（GAP-25 下一刀 / GAP-07 第五刀 / GL-11c 剩余 / GAP-03 细化 / GL-11a 剩余）。
  - **R33：GAP-25 H2 Man↔C stdout 差分常驻扩量 2→8 例 + 报告字段**（R32 收 GAP-07 审计账本/撤销设计后回到 P0 GAP-25；R33 前常驻差分：语义 108 正 × 五档 + 118 负 + 退出码差分 6 例 + **stdout 差分仅 2 例** + IR/MIR 确定性 + 可复现 + QEMU 6 次 + 回归归档 10 例 + 文法/样本；H2 全量随机差分 `#[ignore]` 夜间 30 例；stdout 是"静默错值"最易漏出口）。改动面：仅 `crates/lanc/tests/conformance.rs`（`man_vs_c_stdout_differential_smoke` 2→8 例 + 注释 + `CONFORMANCE_INVENTORY stdout_diff=8`）、`scripts/conformance-report.ps1`（`$stdoutDiff` + `conformance.h2_stdout_diff_cases` + 打印 `stdout_diff={7}`）、`docs/l9.5/conformance-report.json`（重生成）；**编译器源码未改**；无新诊断码（100）/关键字/EBNF（65）/样本；无 std crate。
    - **8 例**：既有 `sum_loop_stdout`（`sum=4950 mod=1 ok=true`）、`recursion_stdout`（`fact_sum=873 ok=true`）；新增 `branches_stdout`（`a=20 b=12 c=252`）、`array_loop_stdout`（`[i64; 8]` 读写/`as usize`，`sum=90`）、`bit_ops_stdout`（`x=233`）、`nested_loop_stdout`（`s=684`）、`gcd_stdout`（`gcd_sum=241`）、`division_stdout`（`q=837 r=269`）。每例 Man+C+手算期望；**四路**（Man `-O0/-O2`、clang `-O0/-O2`）stdout 完全一致 + 退出码 0 + 等于期望。
    - **报告**：重生成 `docs/l9.5/conformance-report.json`（`commit=18a75ca`+R33 工作树；`wall_seconds=92.17`；`conformance` **13/13（86.06s）**、`positive=108`、`negative=118`、`h2_stdout_diff_cases=8`、`target_machine_runs=6`；`conformance_groups` **226/226 ok**（9 类）；`miscompile_probes` 8/8、`regression_archive_cases=10`；`grammar_contract` 4/4、**65 规则/38 样本（accept 32/reject 6）**；`linux_elf_repro` present/equal/smoke_ok）。
    - **仍缺（GAP-25 🟡）**：H2 全量随机差分仍 `#[ignore]` 夜间（30 例不进 gate）；stdout 差分为手写确定性 8 例（非随机生成）；退出码差分 6 例未扩；parser 与文法完整等价性（38 条代表样本非证明）；Linux 宿主原生全量；真机；**证据进 CI**（报告脚本/JSON 仍本地跑）；独立评审；真实负载基准（GAP-13）。
  - **测试**：`cargo test -p lanc --test conformance man_vs_c_stdout -- --nocapture` → **1 passed / 0 failed**（31.59s；`CONFORMANCE_INVENTORY stdout_diff=8`）；`conformance` **13 项**（含 5 档语义、108 正/118 负、退出码差分 6、stdout 差分 8、QEMU 6 次、确定性/可复现、回归归档）；`dap` 65/65；**总测试数 1467 不变**（扩既有测试内用例；+修复 AI 299 `dap` 1 = **1468**）；precheck 95.9s：`conformance` 13/13（79.01s）、`dap` 65/65（8.00s）、`clippy -p lanc --all-targets -- -D warnings` 0、`fmt --check` 0 → **78 passed / 0 failed / 0 ignored**；官方门/全仓 **（待回填）**。
  - **GAP-03 / GL-09 现状（R31 后）**：🟡（R31 后 owned enum 的 needs_drop/drop glue/move/borrow/match 绑定/`#[no_alloc]` 与 struct/Vec/Box 对齐；纯数据 enum 复制不变；R30 移动即写自动覆盖 enum 移动点）；**仍缺** 多 owned 字段部分绑定泄漏细化、`*r` 通过引用移动、闭包捕获 owned、`Box` 字段部分移动、R14–R18 既有项、OQ-U-07/08/09、线程/锁/SMP/litmus（内存模型侧 GL-04c）。
  - **GAP-02 / 借用健全性现状（R30 后）**：GAP-02 已关闭（R138 42 例）+ R30 移动点补漏（5 个绕过关闭；`tests/move_borrow.rs` 2 项）。
  - **GAP-07 / GL-04d 现状（R32 后）**：🟡（R27 类型层 + R28 拷贝边界 + R29 范围算术/fail-closed + R32 审计账本/OQ-U-10 设计稿；`UserPtr`/`UserSlice`、`user_copy_in/out`（`min` 夹取 + 纯数据 + `unsafe` + 范围 fail-closed）、`user_ptr_in_range`/`user_slice_in_range`）；**仍缺** Cap 撤销/派生/epoch/`E-CAP-REVOKED`（OQ-U-10 待裁决）、页表/CR3/映射权限、`validate`/EFAULT/故障处理、TOCTOU、在途 DMA、MMIO 解映射、跨包域/链接分节、syscall 边界、`read_checked`/`write_checked`/`user_slice_addr`、32 位目标、重叠检测。
  - **GL-11c / GAP-30 现状（R26 后）**：🟡（`Box` 可装 owned 类型；`box_new`/`Box::new`/`box_take`；`*b` 读写；`&*b`/`&mut *b`；`b.field`（Copy 字段）；元素 drop glue + 外壳 free；struct 字段/数组/参数/返回；`#[no_alloc]`/ISR 计分配）；**仍缺** `box_set`/非 Copy `*b=`、`Box<dyn Trait>`、模式解构、`HashMap`、完整 std、async/事件循环、TLS/threads、core/alloc/std crate。
  - **GL-11b/GAP-29 现状（R24 后）**：🟡 主体可用（NLL 第一刀 + 驱动风格回归/引用绑定重赋值）；仍缺返回借用传播、Index·Deref 精确路径、真实内核/硬件跑测、GL-11d。
  - **GL-11a/GAP-28 现状（R22 后未变）**：const 读取/运算/浮点/`as`/静态聚合/枚举/数组长度/断言/布局内建/寄存器布局/内建泛型长度；`const fn` 最小+循环/赋值+有界递归+数组下标读/数组 for-each+结构体字段读+`match` 表达式；**仍缺**位域（OQ-U-05）、const 泛型（OQ-U-06，依赖 GL-04b）、`const fn` 长度位置、字符串/非零指针静态初值、枚举 `==`、`const fn` `unsafe`。
  - **P0 项现状**：GAP-03 🟡（R31）；GAP-07 🟡（R32）；GAP-25 🟡（R33）；**P0 均未关闭**。
  - 门/孤儿：**门后孤儿 0**（门 exit 0 / 1475 / 408.0s；最终 HEAD `bd333f4` 定向复跑 bin 63/cli 15/dap 71；最终 1478）；提交：**`5a0f4e7`**（5 文件 +122/−17；+状态提交）；CI 推送后触发（pending；R34 回填）。**Gate-L 未过、无发布**；P0 = GAP-03/07/25。
- **修复支线（均已提交，main）**：273–299 已提交（…291 `5515ee9`+回填 `78b59cd`；292 `7acaf0e`+回填 `04df285`；293 `67d21a2`+回填 `0ea1275`；294 `07b65c2` 设计稿 + 批准 `4a9018e`（A1 已由 296 实现；A2 已由 297 实现）；295 `2586e1c`+回填 `94c35a6`；296 `b99b585`+296b `44925c3`+收尾 `4de596c`；297 `5d02d93` A2 标量元素断言 + `Rvalue::AssertSeq` + 收尾 `0759155`；298 `4705db6` DAP 运行中 pause 清理未决步进 + 收尾 `2202efa`；299 `e84e54c` DAP/镜像临时目录回收 + dap TempDir 守卫（dap 64→65）+ 收尾 `01c7182`）；300 WIP 观察中，不碰。Lead 另有 ED-54..ED-60 等文档提交。
- **待修清单**：277 条已由 281 核对删除；287–299 回填；R33 无新增待修项；新路径 `规划清单/Man语言-待修清单.md`。
- **当前工作树**：主线 R33 已提交（`5a0f4e7` + 状态提交）；修复 AI 306 WIP 与 Lead 文档 WIP 观察中，不碰。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28/29/30/07 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R34/40**——**GAP-25 下一刀**（退出码差分 6→12 + H2 生成式差分常驻小规模确定性种子；或证据进 CI 工件）；或 **GAP-07 第五刀**（`user_validate`/EFAULT 返回协议；或等 OQ-U-10 裁决后 `cap_derive` 最小静态部分）；或 **GL-11c 剩余**（HashMap 评估/第一刀、async/事件循环、TLS/threads）；或 **GAP-03 细化**（多 owned 字段部分绑定）；或 GL-11a 剩余；之后 P0 GAP-03/07/25 → GL-11c → GL-11d/GL-11f–k → GL-08/09/10/手册/契约；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单；只修支线，不碰主线 core；299 已提交（`e84e54c`+`01c7182`）；待修 299=157/160（剩 `main.rs` lanc-<pid> 泄漏等）。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”；**OQ-U-10（Cap 撤销/派生/epoch）待裁决**。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）；**修复 AI 若在 precheck/门期间提交 Cargo 改动（P-48：cargo 按 mtime 假 fresh→旧 exe），须 touch 其改过的文件或 `cargo clean -p` 后复跑 precheck/门**（R32/R33 均实测到 297/298/299 落盘；门结果以稳定树重跑为准）；precheck 清单要含 `checks`/`nll`/`nll_driver`/`borrow_soundness`/`move_borrow`/`enum_drop`/`audit_cap`/`box_heap`/`user_ptr`/`user_copy`/`user_range`/`test_cmd`/`conformance`/`dap`/`l-types`/`--bin lanc`；报告脚本改后要重跑（约 92s）；`dap` 由门覆盖（并发时可能抖动，单独复跑确认）。

## 三、本轮（主线 R33）新增/改动文件

- 测试：`crates/lanc/tests/conformance.rs`（`man_vs_c_stdout_differential_smoke` 2→8 例 + 注释 + `CONFORMANCE_INVENTORY stdout_diff=8`）。
- 脚本/证据：`scripts/conformance-report.ps1`（`h2_stdout_diff_cases`/打印）、`docs/l9.5/conformance-report.json`（重生成）、`docs/l9.5/gap-25-differential-2026-12-19.md`（新）。
- 文档：22 GAP-25、17 编译器正确性/稳定性行、三环 GL-09/GL-11j、21 §283、`KNOWN_PITFALLS` P-50；台账、`HANDOFF.md`、`status/manifest.json`、交接。
