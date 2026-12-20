# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-60，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> **D90（2026-12-20；用户 10:34「D90 已批：全部功能不后置」）**：**1.0/Gate-L 功能完整性裁决——全部功能必须实现、不后置/不省略**（OQ-U-05/06/07/08/09、GL-04b、UEFI、GL-11、GL-08/09/10、手册/dogfood/契约/COMMON-01；完成度约 60–65%）；本清单/GAP 的“仍缺”均为 1.0 必做项，不再以后续版本边界关闭 GAP-03/07/25。
> **D91（2026-12-20 用户批准：质量不降提速）**：**P0/安全/ABI/借用/codegen 轮仍全量 `scripts\check.cmd` + 完整 conformance**；非 P0 轮 precheck+定向、每 2 轮/里程碑全量；完整 conformance 在 CI 每次 push + 里程碑/Gate 强制；**主线开始 precheck/全量门前在待修/锁标「门中」→ 修复 AI 只读/待命：不跑 Cargo 测试、不提交、不改共享文件；门结束主线提交/释放锁后恢复**；一轮只跑一次稳定树门；CI/release 异步；详见 19 §4.14。
> 当前更新：**2026-12-20 主线新一批 40 轮 · R12/40 完成（GAP-03 第九刀/GL-04a：数组元素级部分初始化 + 常量下标元素级 move/drop；修旧 `arr[0]` move 后整根 Drop 双 free P0）**：提交 **`ecb0805`**（+状态提交）；官方门尝试 1 **1633 passed / 0 failed / 6 ignored / 133 行 / 749.4s / QUALITY GATE PASSED**（15:16:48–15:29:17，开跑 `0ebfbd7`（D91 docs；含 433 收口）+R12；D91 门中修复 AI 只读/待命 → 窗内无提交；窗内无提交 → 无 P-51）；测试 **1633**；诊断码 **102**；CI：R11 `6f29d15`/`73a93da` ci success（`73a93da` release success）；`0ebfbd7` ci success；R12 推送后 pending（R13 回填）；**Gate-L 未过、无发布**（P0 = GAP-03/07/25 仍 🟡）；R13 自动开始（候选：GAP-03 继续——FnMut/FnOnce、`Box` 字段部分移动、`for` 借用、循环携带初始化、动态下标移出、`*r` 引用 T；GAP-07 第七刀 `user_slice_addr`/`cap_revoke_all`/validate；GL-11c 剩余；GL-04b 用户泛型；GL-11d·f–k；手册契约；按 D90 全部进 1.0）。新批台账：`docs/l9.5/mainline-40-rounds-2026-12-20.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；主线把“需要修”的功能写进待修清单原位置（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除（**383 起「修复即删」+ 清单彻底瘦身**）；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线新一批 40 轮（用户 2026-12-20 08:14：“继续。每轮结束后自动下一轮。直接开40轮”）**：**R1–R12 完成**；自动下一轮 = **R13/40**。上批 R1–R40 已收口（`mainline-40-rounds-2026-12-19.md` + `mainline-40-rounds-final-audit-2026-12-20.md`）；修复 AI goal 40/40 已收口（341=199/200；最终门 1521），**旧窗口 342–382 收口（240/240）、383–422 收口（40 轮；项目 280/280）**，**新窗口 423–462 进行中**（423–433 已落；434/435 门后草稿未提交为 untracked；436 观察，不碰）。
  - **R12（2026-12-20）：GAP-03 第九刀/GL-04a——数组元素级部分初始化 + 常量下标元素级 move/drop（修旧 `arr[0]` 元素 move 后整根 Drop 双 free P0）**。改动面：`l-mir/src/mir.rs`（`Projection::Index` 增 `const_index: Option<u64>`）；`l-mir/src/lower.rs`（`move_key` 支持 `#i`；`ty_at_field_path`/`child_segments`/`upgrade_init` 按 `#0..#len-1` 合并；`emit_init_drops_at`/`emit_field_drops` 数组元素 + `array_elem_place`；`emit_init_field_drops` 整根 moved 守卫；`uninit_field_note` 元素后缀；`lower_expr` 数组读守卫后移；`AssignOp` 未初始化守卫）；`l-borrow/src/move_check.rs`（`place_key` 支持 `#i`）；测试 `crates/lanc/tests/array_init.rs` 2 项；证据 `docs/l9.5/gap-03-array-element-init-2026-12-20.md`、21 §302、22 GAP-03、17、三环、10、P-69；诊断码仍 102。
    - **旧行为（R11 后实测）**：`let mut arr:[String;2]; arr[0]=a; arr[1]=b` 赋值静默不计初始化（`mark_place_initialized` 非 Field no-op）→ 读 `arr[0]` `E-UNINIT-USE`、重赋值不 drop 旧元素、作用域末不 drop（泄漏）；嵌套 `h.arr[0]` 同；**旧 P0 双 free**：`let s=arr[0]; arr[1]="ccc"` 旧 `--run` **116**（`move_key` Index→根；`arr[1]=new` 的 unmark 清整根 moved → 整根 Drop 连已移走元素一起 free）；`let s=arr[0]; let t=arr[1]` 旧 `E-USE-AFTER-MOVE`；`arr[0] += 1` 未初始化旧静默读垃圾 exit 0（`h.k += 1` 同）；元组源语法不支持（`(A,B)`/`t.0` → E-PARSE-TOKEN）。
    - **语义**：常量下标 `arr[0]`/`h.arr[0]`/`arr[0][1]` 元素级初始化/读/借用/重赋值/移出/析构；全元素齐 → 父路径/整根（`h.arr`/`arr`）；`if` 两分支同元素合并保留、全齐升级整根；动态下标（循环变量/局部）写未整体初始化根保守不计入（读仍拒）、move 按整根；`arr[0] += 1` 未初始化 → `E-UNINIT-USE`；元素 move 后另一元素可读、可重赋值（旧双 free 修复）；整根赋值先只 drop 旧已初始化/未移走元素。
    - **测试**：`crates/lanc/tests/array_init.rs` **2 项**（20 正例 + 15 负例 + 1 回归；定向 2/2，28.74s）；定向回归 partial_init 2、replace_drop 3、replace_swap 2、init_flow 2、enum_drop 2、field_moves 3、move_out_of_ref 2。
    - **门（D91 生效）**：precheck 1 359s（66 行/930 passed/0 failed/1 ignored；开跑 `0ebfbd7`（D91 docs；含 433 收口）；`--bin lanc` 68、`checks` 383/1 ignored、`cli` 64、`test_cmd` 26、`array_init` 2、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5；musl/clippy/fmt 0）；**官方门尝试 1：2026-12-20 15:16:48–15:29:17（≈749.4s；开跑 `0ebfbd7` +R12；D91 门中修复 AI 只读/待命 → 窗内无提交；434/435 草稿未提交）：exit 0 / 1633 passed / 0 failed / 6 ignored / 133 行 / QUALITY GATE PASSED / 门后孤儿 0**（`checks` 383/1 ignored、`cli` 64、`bin` 68、`dap` 107、`lsp` 8、`fmt` 7、`test_cmd` 26、`conformance` 15 完整（QEMU 五档 15 次 + 随机种子 4）、`array_init` 2、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5）；**最终 1633 = 门 1633 + 0**；**D91 实测**：precheck 1 次 + 门 1 次、无重试/无并发 flake（R11 为 4 次重试 ~70min）。
    - **边界**：仅常量下标（动态下标保守）；元组源语法不支持（只做数组）；`drop(arr[0])` 仍 `E-DROP-REF`；部分初始化整根的 `&arr`/`let g=arr`/传参/for 拒绝；`h.arr` 全齐而其他字段未初始化可整字段 drop；仍缺 FnMut/FnOnce、`Box` 字段部分移动、`for` 借用、循环携带初始化、线程/锁/SMP/litmus、OQ-U-07/08/09（D90：全部 1.0 必做）；**GAP-03 仍 🟡**。
  - **R11（2026-12-20）：GAP-25 第五刀/GL-11j——目标机 QEMU 五档 15 次 + H2 随机种子常驻 + 夜间 `MAN_H2_SEED_BASE`（修 `fuzz-long.ps1` H2 段）**（`7c4921b`+`73a93da`+`6f29d15`；`conformance` 15 tests/360s；门 1631→最终 1631；P-68）。
  - **R10（2026-12-20）：GAP-03 第八刀/GL-04a+GL-11c——`mem_replace`/`mem_swap` 不析构替换/交换原语（BI-31/BI-32）**（`f43fc14`；`replace_swap.rs` 2 项；门 1615→最终 1618；P-67）。
  - **R9（2026-12-20）：GAP-03 第七刀/GL-04a+GL-10——字段级部分初始化跟踪 + 条件 `return` 状态修复 + match arm 作用域收口**（`eaf0087` + `a46faaa`；`partial_init.rs` 2 项；门 1603→最终 1608；P-66）。
  - **R8（2026-12-20）：GAP-03 第六刀/GL-04a+GL-10——初始化分析第二刀**（`bd72ae6`；`init_flow.rs` 2 项；P-65）。
  - **R7（2026-12-20）：GAP-03 第五刀/GL-04a——赋值/替换旧值析构 + `*b=new` 非 Copy 写回 + `E-UNINIT-USE`=102**（`f7d416c`；`replace_drop.rs` 2 项；P-64）。
  - **R6（2026-12-20）：GAP-03 第四刀——引用装进聚合/容器后的借用跟踪**（`27ffe06`；`ref_container_borrow.rs` 2 项；P-63）。
  - **R5（2026-12-20）：GAP-03 第三刀——闭包捕获 owned + `&dyn Fn`/`&dyn Trait` data 借用跟踪**（`043d5fd`；`closure_owned_capture.rs` 3 项；P-62）。
  - **R4（2026-12-20）：GAP-03 第二刀——禁止从引用/解引用后移出/释放 owned 值**（`E-MOVE-OUT-OF-REF`=101；`move_out_of_ref.rs` 2 项；P-61）。
  - **R3（2026-12-20）：GAP-25 第四刀——三套 H2 差分十路 + `h2_diff_opt_levels=5`**（`b0cad23`；P-60）。
  - **R2（2026-12-20）：GAP-07 第六刀——`user_read_checked`/`user_write_checked`**（`58b0e8b`；P-59）。
  - **R1（2026-12-20）：GAP-03 细化第一刀——owned enum `match` 静态 move + 未绑定载荷析构**（`f65c10a`；P-58）。
  - **测试/门**：precheck 1 359s（66 行 / 930 passed / 0 failed / 1 ignored）；**官方门尝试 1 1633 passed / 0 failed / 6 ignored / 133 行 / 749.4s / QUALITY GATE PASSED / 门后孤儿 0**；最终 **1633**；诊断码 **102**；conformance 15 tests；内建名 **32**（BI-31/32）。
  - **GAP-03 / GL-09**：🟡（R30/R31/新批 R1/R4/R5/R6/R7/R8/R9/R10/R12）；**仍缺** 循环携带初始化 drop 标志、FnMut/FnOnce、`Box` 字段部分移动、`for` 借用、动态下标元素移出/部分 move、`*r` 引用 T/更广自别名、元组（源语法不支持）、多 owned 字段/变体细化、OQ-U-07/08/09、线程/锁/SMP/litmus（D90：全部 1.0 必做）。
  - **GAP-07 / GL-04d**：🟡（R27/R28/R29/R32/R34/R37/新批 R2）；**仍缺** 页表/CR3/映射权限、`validate`/硬件 EFAULT/故障处理、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/任务重启、跨包域/链接分节、syscall 边界、`user_slice_addr`、32 位/重叠、`cap_revoke_all(domain)`、字节级/批量 `read_checked`/`write_checked`。
  - **GAP-25 / GL-11j**：🟡（R33/R35/R39/R3/R11）；**仍缺** H2 全量随机重跑（夜间 30/200 例未本轮全量）、独立评审、真机、Linux 宿主原生全量、parser 完整等价性、真实负载基准（GAP-13）。
  - **GL-11c / GAP-30**：🟡（`Vec`/`String`/`Box`/`HashMap<i64,i64>` 12 内建；R7 `*b = new` 非 Copy 写回；R10 `mem_replace`/`mem_swap`）；仍缺 HashMap 其他键值/`Entry`/`for`/`try_reserve`/`shrink_to_fit`、Box 剩余、完整 std、async/TLS/threads、core/alloc/std crate。
  - **GL-11a/GAP-28、GL-11b/GAP-29、GL-11d/11f–k、GL-08/09/10、GL-04b**：🟡/⬜ 见三环与 22 章；**D90：全部 1.0 必做，不后置**。
  - 门/孤儿：**门后孤儿 0**；提交：**`ecb0805`**（+状态提交）；CI：R7 `0cbbe15` success；R8 `7b6a86e`/`c491cc5` success；R9 `a46faaa`/`eaf0087` success；R10 `9b99434` success + release success；R11 `6f29d15`/`73a93da` success（`73a93da` release success）；`0ebfbd7`（D91 docs）success；423–433 in_progress（修复 AI 跟踪）；R12 推送后 pending（R13 回填）；**Gate-L 未过、无发布**；P0 = GAP-03/07/25。
- **修复支线（均已提交，main）**：342–433 已提交（…423 DAP output 事件（dap 105）、424 stepIn+pause（106）、425 跨命令 TEMP 清扫（checks 383）、426 stepOut 返回地址守护（107）、427 待命、428 `lanc edit` CRLF（bin 66、cli 62）、429 `lanc edit` BOM（bin 67、cli 63）、430 `edit --script` BOM（bin 68、cli 64）、431 DAP stepIn+pause 门满载测试硬化（主线待修→修复）、432 待命 docs、433 R11 收口核对）；**新窗口 423–462 进行中**（**434/435 门后草稿未提交（untracked）**；436 观察，不碰）。
- **待修清单**：383 彻底瘦身（修复即删）；新批 R1–R11 无新增待修；R12 曾写「DAP stepIn+pause 门满载偶发」→ 修复 AI 431 已硬化并删；新路径 `规划清单/Man语言-待修清单.md`（修复 AI 维护）；D91 门中标记已加已撤。
- **当前工作树**：主线 R12 已提交（`ecb0805` + 状态提交）；修复 AI 434/435 草稿 untracked（不碰）。
- **边界**：**Gate-L 未过、无发布**；P0 = GAP-03/07/25；诊断码 **102**（R12 无新码）；内建名 **32**（BI-31/32）；**D90：全部功能不后置**；**D91：质量不降提速**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R13/40**——① **GAP-03 继续**：FnMut/FnOnce；`Box` 字段部分移动；`for` 借用（`&Vec`/`&mut Vec` 元素引用）；循环携带初始化（drop 标志）；动态下标元素移出/部分 move；`*r` 引用 T/更广自别名（可选）；② **GAP-07 第七刀**：`user_slice_addr`、`cap_revoke_all`（域/任务模型）、validate/页表最小评估；③ **GL-11c 剩余**（HashMap 其他键值/`Entry`/`for`/`try_reserve`/`shrink_to_fit`；`Box` 剩余；std/async/TLS/threads）；④ **GAP-25 余项**（H2 夜间全量随机重跑、独立评审、Linux 宿主原生全量、parser 等价性、真实负载基准）；⑤ **GL-04b 用户泛型**、GL-11a/b/d、GL-11f–k、GL-08/09/10、OQ-U-05/06/07/08/09、手册/dogfood/契约/COMMON-01。按台账 `docs/l9.5/mainline-40-rounds-2026-12-20.md` 路线图推进；**D90：全部 1.0 必做、不后置**；**D91**：P0 轮全量门+完整 conformance、非 P0 轮快速门（每 2 轮/里程碑必全量）、门中修复 AI 只读/待命、一轮一次稳定树门；**Gate-L 未过前不得宣称完成/发布**。
- **修复 AI**：新窗口 423–462 继续待修清单（修复即删；423–433 已落；434/435 门后草稿；436 观察）；只修支线，不碰主线 core；**D91：主线门中只读/待命**。
- **Lead/用户**：**D90 已批（全部功能不后置）**、**D91 已批（质量不降提速）**；合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”；GAP-07 其余项仍 P0。
- **注意**：同一时间只一个全量门；**D91**：P0/安全/ABI/借用/codegen → 全量门+完整 conformance；非 P0 → precheck+定向，每 2 轮/里程碑全量；门中在待修/锁标「门中」，修复 AI 只读/待命；一轮一次稳定树门；CI/release 异步（每 2–3 轮核资产）；**P-48**（mtime 假 fresh）；**P-52**（Cap）；**P-53**（差分）；**P-54/56**（HashMap）；**P-55**（用户拷贝）；**P-57**（库存求和/标签/BOM/CI 工件）；**P-58..P-68**（R1–R11）；**P-69**（R12：`Projection::Index.const_index` 构造点只在 lower；`move_key`/`place_key` `#i` 段；读守卫必须放 Index 之后；`emit_init_drops_at`+`emit_field_drops` 都支持 Array；`emit_init_field_drops` 整根 moved 守卫；`AssignOp` 补未初始化守卫；`drop(arr[0])` 仍 E-DROP-REF；元组源语法不支持）；**先全仓 `cargo fmt --check` 再开 gate**；修复 AI 改 Linux 产品代码可能破坏 musl check → **precheck 含 `cargo check -p lanc --target x86_64-unknown-linux-musl`**；新诊断码 → `diag.rs` + `docs/l2/diagnostics.md` + `gen-diag-list.ps1`（18 CRLF→LF 归一）+ 18 计数；新内建名 → 03/18 BI 表 + 计数（R10：30→32）；**并发文档风险**：未提交的共享文档可能被并发进程覆盖（R11 曾 22/17/三环 未落盘 → 重放并核对）→ 关键文档改完尽快提交/核对。

## 三、本轮（新批 R12）新增/改动文件

- 代码：`crates/l-mir/src/mir.rs`、`crates/l-mir/src/lower.rs`、`crates/l-borrow/src/move_check.rs`。
- 测试：`crates/lanc/tests/array_init.rs`（新，2 项）。
- 文档：`docs/l9.5/gap-03-array-element-init-2026-12-20.md`（新）、10（1 行）、17、22 GAP-03、三环、21 §302、`KNOWN_PITFALLS` P-69、台账、`HANDOFF.md`、`status/manifest.json`、交接。
- 上十一轮：R11（conformance QEMU 五档 + 随机种子/P-68）、R10（`replace_swap.rs`/P-67/BI 32）、R9（`partial_init.rs`/P-66）、R8（`init_flow.rs`/P-65）、R7（`replace_drop.rs`/P-64/18 重生成 102）、R6（`ref_container_borrow.rs`/P-63）、R5（`closure_owned_capture.rs`/P-62）、R4（`move_out_of_ref.rs`/P-61/新码 101）、R3（conformance 十路/P-60）、R2（`user_rw_checked.rs`/P-59）、R1（`enum_drop.rs`/P-58）。
