# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-60，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-19 主线 40 轮 · R35/40（GAP-25 第二刀：Man↔C 退出码差分 6→12 + H2 生成式差分常驻 6 确定性种子 + 报告字段）完成**：提交 **`0f597ad`**（+状态提交）；官方门 **exit 0 / 1487 passed / 460.4s / 门后孤儿 0**（开跑 `aadb6d0`；门期间无其他提交）；R1–R34、273–308 系列 CI 基本 success（R34 `21882d2`/`8b3e472` 核对/回填；308 `44c04ae` doctor D11 冒烟目录 pid 隔离（修 304 并发竞态，R34 门第 2 次偶发根因；cli 15→16）+ 收尾 `aadb6d0`；R35 核对/回填）；**诊断码 100** 不变；测试 **1487**（R34 1485 + 生成式测试 1 + 308 cli 1）；下一轮 R36（**GL-11c 剩余：HashMap 评估/第一刀**；或 GAP-07 第五刀；或 GAP-03 细化；或 GAP-25 再下一刀；或 GL-11a 剩余）自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像；已列入 `workspace/restore/workspace-manifest.json` 检查）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `规划清单\Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R35/40 完成**；自动下一轮 = **R36/40**（GL-11c HashMap / GAP-07 第五刀 / GAP-03 细化 / GAP-25 再下一刀 / GL-11a 剩余）。
  - **R35：GAP-25 第二刀——退出码差分 6→12 + H2 生成式差分常驻（6 确定性种子）+ 报告字段**（R33 stdout 2→8 后补另两个差分面；R35 前退出码差分仅 6 例、生成式 H2 仅夜间 `#[ignore]` 30 例、报告只有 `h2_stdout_diff_cases`）。改动面：仅 `crates/lanc/tests/conformance.rs`（`man_vs_c_differential_smoke` 6 新例 + 新 `man_vs_c_generated_differential_small_seeds` + inventory）、`scripts/conformance-report.ps1`（`$diffExit`/`$genDiff` + `h2_diff_exit_cases`/`h2_generated_diff_cases` + 打印）、`docs/l9.5/conformance-report.json`（重生成）；**编译器源码未改**；无新诊断码（100）/关键字/EBNF（65）/样本。
    - **退出码差分 12 例**：既有 `sum_loop`/`bit_mix`/`branches`/`division_modulo`/`recursion`/`shift_mask` + 新 `gcd_mix`（嵌套 while 欧几里得）、`array_checksum`（`[i64; 8]` 循环读写）、`nested_loops`、`bit_rotate`、`division_chain`、`even_odd_branch`；每例 Man+C 主体同算 `v0`，模板 `return v0 & 255`；四路（Man `-O0/-O2`、clang `-O0/-O2`）退出码一致；全掩码 `&1023`、除/模非零、移位合法、非负、C `long long`。
    - **生成式差分 6 seeds**：确定性 LCG（`6364136223846793005`/`1442695040888963407`，`>>33`），种子 `[1,7,42,99,1234,0xBEEF]` → 同参数 Man/C 程序（`v0=init; while i<n { v0=(v0*mult+add+i)&1023; if i%m==0 { v0=(v0+q)&1023 }; v0=((v0<<sh1)^(v0>>sh2)^k)&1023 }`；`init<1024,n∈[8,19],mult∈[3,9],add<97,k<1024,m∈[2,6],q<53,sh1∈[1,4],sh2∈[1,3]`）；四路退出码一致；**期望由差分给出（非手算）**。
    - **报告**：`CONFORMANCE_INVENTORY diff_exit=12 generated_diff=6`；`conformance-report.ps1` 增字段/打印；重生成 `conformance-report.json`（`commit=aadb6d0`+R35 工作树；wall 127.24s；conformance **14/14（118.49s）**、positive=108/negative=118、h2_stdout_diff_cases=8、h2_diff_exit_cases=12、h2_generated_diff_cases=6、target_machine_runs=6；groups 226/226 ok；probes 8/8 归档 10；grammar 4/4 65 规则/38 样本；linux_elf_repro ok）。
    - **仍缺（GAP-25 🟡）**：`fuzz_h2.rs` 全量随机差分仍 `#[ignore]` 夜间（30 例不进 gate）；生成式常驻仅 6 例小模板（不宣称 H2 随机覆盖达标）；parser/文法完整等价性（38 条代表样本非证明）；Linux 宿主原生全量；真机；证据进 CI（报告脚本/JSON 仍本地跑）；独立评审；真实负载基准（GAP-13）；差分仅 `-O0/-O2`。
  - **测试**：exit-diff 1 项/12 例（65.97s，`diff_exit=12`）；generated 1 项/6 例（42.39s，`generated_diff=6`）；`conformance` 13→**14 项**；总测试 1485→**1486**（+308 `cli` 1 = **1487**）；precheck 334s（`conformance`+`cli`+`checks`+`test_cmd` = 415 passed/0 failed/1 ignored；`clippy` 0、`fmt --check` 0）；**官方门（22:59–23:07，开跑 `aadb6d0`（308 收尾）+R35；门末 HEAD 仍 `aadb6d0`）**：**exit 0 / 1487 passed / 0 failed / 6 ignored / 122 行 / 460.4s / `QUALITY GATE PASSED` / 门后孤儿 0**（1487 = R34 门 1485 + 生成式测试 1 + 308 cli 1）。
  - **GAP-03 / GL-09 现状（R31 后）**：🟡（R31 owned enum needs_drop/move/drop；R30 移动即写）；**仍缺** 多 owned 字段部分绑定泄漏细化、`*r` 移动、闭包捕获 owned、`Box` 字段部分移动、R14–R18 既有项、OQ-U-07/08/09、线程/锁/SMP/litmus。
  - **GAP-07 / GL-04d 现状（R34 后）**：🟡（R27 类型层 + R28 拷贝边界 + R29 范围算术/fail-closed + R32 审计账本 + **R34 Cap 生命周期“最小但完整”（OQ-U-10 裁决实现）**：`cap_derive` 权限/范围⊆父、`cap_revoke` 自身+派生子树、作用域退出自动撤销（Drop glue）、epoch 句柄+访问前校验→有定义失败（运行期 `E-CAP-REVOKED`）、`cap_valid`、audit 覆盖 derive/revoke；`cap_lifecycle` 3 + `cap_qemu` 1（QEMU `BLBV`））；**仍缺** 页表/CR3/映射权限、`validate`/EFAULT/故障处理、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/设备复位/任务重启、跨包域/链接分节、syscall 边界、`read_checked`/`write_checked`/`user_slice_addr`、32 位/重叠检测、`cap_revoke_all(domain)`。
  - **GL-11c / GAP-30 现状（R26 后）**：🟡（`Box` 可装 owned 类型；`box_new`/`box_take`；`*b` 读写；`&*b`/`&mut *b`；`b.field`（Copy 字段）；元素 drop glue + 外壳 free；struct 字段/数组/参数/返回；`#[no_alloc]`/ISR 计分配）；**仍缺** `box_set`/非 Copy `*b=`、`Box<dyn Trait>`、模式解构、**`HashMap`**、完整 std、async/事件循环、TLS/threads、core/alloc/std crate。
  - **GL-11b/GAP-29 现状（R24 后）**：🟡 主体可用；仍缺返回借用传播、Index·Deref 精确路径、真实内核/硬件跑测、GL-11d。
  - **GL-11a/GAP-28 现状（R22 后未变）**：仍缺位域（OQ-U-05）、const 泛型（OQ-U-06）、`const fn` 长度位置、字符串/非零指针静态初值、枚举 `==`、`const fn` `unsafe`。
  - 门/孤儿：**门后孤儿 0**（门 exit 0 / 1487 / 0 failed / 6 ignored / 460.4s）；提交：**`0f597ad`**（9 文件 +228/−19；+状态提交）；CI：R11–R34、280–308 基本 success；R35 推送后触发（pending；R36 回填）。**Gate-L 未过、无发布**；P0 = GAP-03/07/25。
- **修复支线（均已提交，main）**：273–308 已提交（…306 `1c88454` dap 72；307 `1620f41` dap 72→74 + 收尾 `0c480bc`/`98ac9f4`；308 `44c04ae` doctor D11 冒烟目录 pid 隔离（修 304 并发竞态；cli 15→16）+ 收尾 `aadb6d0`；306+307 待修合并 `c18b8db`）；309 WIP 观察中，不碰。Lead 另有 ED-54..ED-60 与 OQ-U-10 裁决 `f7f5034` 等文档提交。
- **待修清单**：277 条已由 281 核对删除；287–308 回填；**R34 发现的 doctor D11 固定目录并发竞态已由修复 AI 308 修复**（`44c04ae`）；R35 无新增待修项；新路径 `规划清单/Man语言-待修清单.md`。
- **当前工作树**：主线 R35 已提交（`0f597ad` + 状态提交）；修复 AI 309 WIP 与 Lead 文档 WIP 观察中，不碰。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28/29/30/07 🟡 部分；诊断码 **100**（`E-CAP-REVOKED` 运行期码另记）。

## 二、下一步

- **主线 AI（自动下一轮）**：**R36/40**——**GL-11c 剩余：HashMap 评估/第一刀**（`HashMap<K,V>` 类型+helper+基本操作；1.0 必需）；或 **GAP-07 第五刀**（`user_validate`/EFAULT 返回协议；或 `cap_revoke_all`/域模型最小设计）；或 **GAP-03 细化**（多 owned 字段部分绑定）；或 **GAP-25 再下一刀**（证据进 CI 工件 / `-Os` 差分）；或 GL-11a 剩余；之后 P0 GAP-03/07/25 → GL-11c → GL-11d/GL-11f–k → GL-08/09/10/手册/契约；按台账推进。
- **修复 AI**：续期窗口 300–339 继续待修清单；只修支线，不碰主线 core；308 已提交（`44c04ae`+`aadb6d0`）。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”；OQ-U-10 已裁决并 R34 实现（19 §4.12）；GAP-07 其余项仍 P0。
- **注意**：同一时间只一个全量门；修复 AI 快速提交按 **P-51**（门跑开跑快照；门末 `touch` 新 Cargo 提交做定向复跑；如实记账）；**P-48**（mtime 假 fresh）；**P-52**（Cap 句柄/revoke 标移走/unsafe fn 体/QEMU `BL` 前缀）；**P-53**（退出码差分模板/生成式只验四路一致/报告新字段/别宣称 H2 随机常驻）；**先全仓 `cargo fmt --check` 再开 gate**；precheck 清单含 `checks`/`nll`/`nll_driver`/`borrow_soundness`/`move_borrow`/`enum_drop`/`audit_cap`/`cap_lifecycle`/`cap_qemu`/`box_heap`/`user_ptr`/`user_copy`/`user_range`/`test_cmd`/`conformance`/`cli`/`dap`/`l-types`/`--bin lanc`。

## 三、本轮（主线 R35）新增/改动文件

- 测试：`crates/lanc/tests/conformance.rs`（退出码差分 6 新例 → 12；新 `man_vs_c_generated_differential_small_seeds`；inventory `diff_exit`/`generated_diff`）。
- 脚本/报告：`scripts/conformance-report.ps1`（`h2_diff_exit_cases`/`h2_generated_diff_cases`）、`docs/l9.5/conformance-report.json`（重生成）、`docs/l9.5/gap-25-diff2-2026-12-19.md`（新）。
- 文档：22 GAP-25、17 编译器正确性/稳定性行、三环 GL-09/GL-11j、21 §285、`KNOWN_PITFALLS` P-53；台账、`HANDOFF.md`、`status/manifest.json`、交接。
