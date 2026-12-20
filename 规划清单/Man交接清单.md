# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-60，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> **D90（2026-12-20；用户 10:34「D90 已批：全部功能不后置」）**：**1.0/Gate-L 功能完整性裁决——全部功能必须实现、不后置/不省略**（OQ-U-05/06/07/08/09、GL-04b、UEFI、GL-11、GL-08/09/10、手册/dogfood/契约/COMMON-01；完成度约 60–65%）；本清单/GAP 的“仍缺”均为 1.0 必做项，不再以后续版本边界关闭 GAP-03/07/25。
> 当前更新：**2026-12-20 主线新一批 40 轮 · R8/40 完成（GAP-03 第六刀/GL-04a+GL-10：初始化分析第二刀——跨分支/循环 may-init 保守化 + 未初始化读取/方法接收者/字段/下标/match/for-each 拒绝 + 循环内首次初始化 owned `E-UNSUPPORTED`）**：提交 **`bd72ae6`**（+状态提交）；CI：R7 `0cbbe15` ci success；R8 推送后 pending（R9 回填）；官方门 **exit 0 / 1585 passed / 0 failed / 6 ignored / 130 行 / 561.6s / 门后孤儿 0**（开跑 `d98ecce`（391 证据；含修复 AI 387–391）+ R8；窗内 392–394 → 门末/最终 `89d5505`；P-51：`89d5505` 先 build 再跑 bin 63 + cli 48 + test_cmd 25；**最终 1588**）；precheck 197.4s（62 行/881 passed/0 failed/1 ignored；`checks` 372/1 ignored、`cli` 44、`test_cmd` 25、`init_flow` 2、`field_moves` 3；musl 0、clippy 0、fmt 0）；测试 **1588**；诊断码 **102**（R8 无新码）；**Gate-L 未过、无发布**（P0 = GAP-03/07/25 仍 🟡）；R9 自动开始（候选：GAP-03 字段级部分初始化跟踪 / 循环携带初始化或 `*r` replace·swap / FnMut·FnOnce / 按 arm Drop / 下标移出 / Box 字段部分移动；GAP-07 第七刀；GL-11c 剩余；GL-04b 用户泛型；手册契约；按 D90 全部进 1.0）。新批台账：`docs/l9.5/mainline-40-rounds-2026-12-20.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；主线把“需要修”的功能写进待修清单原位置（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除（**383 起「修复即删」+ 清单彻底瘦身**）；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线新一批 40 轮（用户 2026-12-20 08:14：“继续。每轮结束后自动下一轮。直接开40轮”）**：**R1–R8 完成**；自动下一轮 = **R9/40**。上批 R1–R40 已收口（`mainline-40-rounds-2026-12-19.md` + `mainline-40-rounds-final-audit-2026-12-20.md`）；修复 AI goal 40/40 已收口（341=199/200；最终门 1521），**旧窗口 342–382 已收口（240/240）**，**新窗口 383–422 进行中**（383–394 已落；395+ 观察，不碰）。
  - **R8（2026-12-20）：GAP-03 第六刀/GL-04a+GL-10——初始化分析第二刀：跨分支/循环 may-init 保守化 + 未初始化读取/方法接收者拒绝**。改动面：`l-mir/src/lower.rs`（`lower_if` 落空分支交集 + `else` 块线性；`while`/`for`/`for-each`（切片+索引式）/`loop` 循环后 `reset_init(before)` + `loop_local_marks`；`reset_init` 对齐；循环内首次初始化 owned → `E-UNSUPPORTED`；`lower_operand`/`lower_expr` Local/Field/Index/切片/match/for-each/`drop`/方法接收者读守卫）；测试 `crates/lanc/tests/init_flow.rs` 2 项；证据 `docs/l9.5/gap-03-init-flow-2026-12-20.md`、21 §298、22 GAP-03、17、三环、10、P-65；诊断码仍 102（无新码）。
    - **旧代码实测（R7 后；非旧 FAILED 测试）**：`let mut s: String; let c: bool = true; if c { s = string_from("abc") }; let r: &mut String = &mut s; *r = string_from("zz")` → `--check` 0 / `--run` **116**（析构未初始化旧值）；同形读 `return string_len(s)` → run **116**；`p.get()`（p 未初始化）→ check 0 / run **1**；`h.k` → run **248**；`x + 1` → run **249**；`useit(x)` → run **248**；`drop(s)`/`s = s`/`return s`/`if c`/`let g = s`/`for x in v`/`match e` → check 0；`while` 内赋 s 后 `&s`（0 次路径）/嵌套 if 单路径赋值后读 → check 0。
    - **修**：`if` 两分支各从 before 开始、按**落空分支**（末块 `term.is_none()`）取交集（`return`/`break`/`continue` 不参与；无 else 时 else=before）；`else { ... }`（parser 包成 `If{cond:true}`）按块线性；循环体从 before 开始、循环后恢复 before（可 0 次；`break` 路径赋值不计入）；分支/循环内新建局部补 false（`reset_init` resize；合并长度 `max(各分支 end, locals.len())`）。循环内首次初始化循环外声明的 owned 局部 → `E-UNSUPPORTED`（先循环外初始化，或循环体内 `let` 新局部）。读取拒绝：操作数/实参/条件/返回/`let` 移值/字段/下标/切片/match/for-each/`drop`/自赋值 →「读取未初始化的局部 `x`」；方法接收者 →「不能调用未初始化的局部 `p` 的方法」；`&x`/`&mut x`/`*p` 沿用 R7 守卫。
    - **测试**：`init_flow.rs` 2 项（10 负 + 8 正；15 负 + 2 正）；定向 2/2（10.74s）；R8 代码回归 precheck 879 passed（既有测试无回归；`else { }` 改为无 switch 块降级）。
    - **边界**：字段级部分初始化跟踪未做（`let mut h: H; h.s = a;` 仅写允许；读/借用 `h.s` 保守 `E-UNINIT-USE`；作用域末不自动 drop → 保守泄漏）；循环携带初始化 → `E-UNSUPPORTED`；循环后读要求循环前已初始化；`match` arm 无赋值语句；raw 指针 `*p`（unsafe）仍 GAP-04；`for` 变量借用、`*r` replace/swap、按 arm 结束 Drop、下标移出/部分 move、`Box` 字段部分移动、FnMut/FnOnce、线程/锁/SMP/litmus、OQ-U-07/08/09 仍缺（D90：全部 1.0 必做）；**GAP-03 仍 🟡**。
  - **R7（2026-12-20）：GAP-03 第五刀/GL-04a——赋值/替换旧值析构 + `*b=new` 非 Copy 写回 + 未初始化使用拒绝 `E-UNINIT-USE`=102**（`f7d416c`；`replace_drop.rs` 2 项；P-64）。
  - **R6（2026-12-20）：GAP-03 第四刀——引用装进聚合/容器后的借用跟踪 + 返回含引用聚合拒绝**（`27ffe06`；`ref_container_borrow.rs` 2 项；P-63）。
  - **R5（2026-12-20）：GAP-03 第三刀——闭包捕获 owned + `&dyn Fn`/`&dyn Trait` data 借用跟踪**（`043d5fd`；`closure_owned_capture.rs` 3 项；P-62）。
  - **R4（2026-12-20）：GAP-03 第二刀——禁止从引用/解引用后移出/释放 owned 值**（`E-MOVE-OUT-OF-REF`=101；`move_out_of_ref.rs` 2 项；P-61）。
  - **R3（2026-12-20）：GAP-25 第四刀——三套 H2 差分十路 + `h2_diff_opt_levels=5`**（`b0cad23`；P-60）。
  - **R2（2026-12-20）：GAP-07 第六刀——`user_read_checked`/`user_write_checked`**（`58b0e8b`；P-59）。
  - **R1（2026-12-20）：GAP-03 细化第一刀——owned enum `match` 静态 move + 未绑定载荷析构**（`f65c10a`；P-58）。
  - **测试/门**：**门 1585**（= 门快照 `d98ecce` 基线 1583 + R8 2；cargo workspace 1583 + 2 显式 ignored）→ **最终 1588**（+窗内 392 `cli` 1 + 393 `cli` 1 + 394 `cli` 1）；precheck 197.4s（62 行/881 passed/0 failed/1 ignored；`checks` 372/1 ignored、`cli` 44、`test_cmd` 25、`init_flow` 2、`field_moves` 3；musl 0、clippy 0、fmt 0）；**官方门 11:39:56–11:49:18**（开跑 `d98ecce`（391 证据；含修复 AI 387–391）+R8；窗内 392–394 → 门末/最终 `89d5505`；P-51：`89d5505` 先 `cargo build -p lanc` 再 touch `tests/cli.rs`/`tests/test_cmd.rs` 跑 `--bin lanc` 63/63 + `--test cli` 48/48 + `--test test_cmd` 25/25）：**exit 0 / 1585 passed / 0 failed / 6 ignored / 130 行 / 561.6s / QUALITY GATE PASSED / 门后孤儿 0**；`checks` 372/1 ignored、`cli` 45、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`init_flow` 2、`field_moves` 3；conformance 14/14；**最终 1588 = 门 1585 + 392 cli 1 + 393 cli 1 + 394 cli 1**。
  - **GAP-03 / GL-09**：🟡（R30/R31/新批 R1/R4/R5/R6/R7/R8）；**仍缺** 字段级部分初始化跟踪、循环携带初始化 drop 标志、FnMut/FnOnce、`Box` 字段部分移动、按 arm 结束 Drop、下标移出/部分 move、多 owned 字段/变体细化、`*r` 显式 replace/swap、`for` 借用、OQ-U-07/08/09、线程/锁/SMP/litmus（D90：全部 1.0 必做）。
  - **GAP-07 / GL-04d**：🟡（R27/R28/R29/R32/R34/R37/新批 R2）；**仍缺** 页表/CR3/映射权限、`validate`/硬件 EFAULT/故障处理、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/任务重启、跨包域/链接分节、syscall 边界、`user_slice_addr`、32 位/重叠、`cap_revoke_all(domain)`、字节级/批量 `read_checked`/`write_checked`。
  - **GAP-25 / GL-11j**：🟡（R33/R35/R39/R3）；**仍缺** H2 全量随机常驻、QEMU 五档、独立评审、真机、Linux 宿主原生全量、parser 完整等价性、真实负载基准（GAP-13）。
  - **GL-11c / GAP-30**：🟡（`Vec`/`String`/`Box`/`HashMap<i64,i64>` 12 内建；R7 起 `*b = new` 非 Copy 写回）；仍缺 HashMap 其他键值/`Entry`/`for`/`try_reserve`/`shrink_to_fit`、Box 剩余、完整 std、async/TLS/threads、core/alloc/std crate。
  - **GL-11a/GAP-28、GL-11b/GAP-29、GL-11d/11f–k、GL-08/09/10、GL-04b**：🟡/⬜ 见三环与 22 章；**D90：全部 1.0 必做，不后置**。
  - 门/孤儿：**门后孤儿 0**；提交：**`bd72ae6`**（+状态提交）；CI：R4 `c747555` ci success；R5 `5347fba` ci success；R6 `618f8ce`/`68b5866` ci success；R7 `0cbbe15` ci success（release cancelled）；R8 推送后 pending（R9 回填）；修复 387–394 由修复 AI 跟踪；**Gate-L 未过、无发布**；P0 = GAP-03/07/25。
- **修复支线（均已提交，main）**：342–394 已提交（387 `edit` 二选一/缺值/`-O9`（cli 41→43）；388 `audit unsafe` 未知选项（cli 43→44）；389 LSP 状态机（lsp 7→8）；390 DAP 状态机（dap 102→103）；391 `mans.toml` 包名路径穿越（cli 44→45）；392 `target list` 损坏项告警（cli 45→46）；393 `edit` 非 UTF-8/读错误（cli 46→47）；394 `doc --out` 缺值/`md+out` 冲突（cli 47→48））；**新窗口 383–422 进行中**（395+ 观察，不碰）；Lead 另有 D90（`e878a7d`）、342–382 独立复核（`5e615ae`）等文档提交。
- **待修清单**：383 彻底瘦身（539,389 B/1,294 行 → 40,659 B/300 行，−92.5%；删除逐轮历史 + 「修复即删」）；395+ 回填继续；新批 R1–R8 无新增待修；新路径 `规划清单/Man语言-待修清单.md`（修复 AI 维护）。
- **当前工作树**：主线 R8 提交（待回填 hash + 状态提交）；修复 AI 新窗口 383–422 WIP 观察中，不碰。
- **边界**：**Gate-L 未过、无发布**；P0 = GAP-03/07/25；诊断码 **102**（R8 无新码）；**D90：全部功能不后置**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R9/40**——① **GAP-03 继续**：字段级部分初始化跟踪（`let mut h: H; h.s = a;` 后读/借用 `h.s`；作用域末按已初始化字段 drop）；循环携带初始化（drop 标志）或 `*r` replace/swap 原语；FnMut/FnOnce；按 arm 结束 Drop；下标移出/部分 move；`Box` 字段部分移动；`for` 借用；② **GAP-07 第七刀**：`user_slice_addr`、`cap_revoke_all`、validate/页表最小评估；③ **GL-11c 剩余**（HashMap 其他键值/`Entry`/`for`/`try_reserve`/`shrink_to_fit`；`Box` 剩余；std/async/TLS/threads）；④ **GAP-25 余项**（H2 随机常驻、QEMU 五档、parser 等价性、真实负载基准）；⑤ **GL-04b 用户泛型**、GL-11a/b/d、GL-11f–k、GL-08/09/10、OQ-U-05/06/07/08/09、手册/dogfood/契约/COMMON-01。按台账 `docs/l9.5/mainline-40-rounds-2026-12-20.md` 路线图推进；**D90：全部 1.0 必做、不后置**；**Gate-L 未过前不得宣称完成/发布**。
- **修复 AI**：新窗口 383–422 继续待修清单（修复即删）；只修支线，不碰主线 core；395+ 观察，不碰。
- **Lead/用户**：**D90 已批（2026-12-20：「全部功能不后置」）**；合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”；GAP-07 其余项仍 P0。
- **注意**：同一时间只一个全量门；修复 AI 快速提交按 **P-51**（门开跑快照；窗内产品/测试提交 → **先 `cargo build -p lanc`** 再 touch 后定向复跑；如实记账——R8 窗内 392–394 → 定向 bin 63 + cli 48 + test_cmd 25）；**P-48**（mtime 假 fresh）；**P-52**（Cap）；**P-53**（差分）；**P-54/56**（HashMap）；**P-55**（用户拷贝）；**P-57**（库存求和/标签/BOM/CI 工件）；**P-58**（R1）；**P-59**（R2）；**P-60**（R3）；**P-61**（R4）；**P-62**（R5）；**P-63**（R6）；**P-64**（R7）；**P-65**（R8：may-init 交集/`else` 块必须线性/循环后恢复 before/`reset_init` 对齐/循环内首次初始化 owned 拒绝/读取守卫放 read 路径别全局改 `lower_place`/字段级部分初始化与循环携带初始化边界）；**先全仓 `cargo fmt --check` 再开 gate**；修复 AI 改 Linux 产品代码可能破坏 musl check（359 事故）→ **precheck 含 `cargo check -p lanc --target x86_64-unknown-linux-musl`**；新诊断码 → `diag.rs` + `docs/l2/diagnostics.md` + `gen-diag-list.ps1`（18 CRLF→LF 归一）+ 18 计数。

## 三、本轮（新批 R8）新增/改动文件

- 代码：`crates/l-mir/src/lower.rs`（may-init 流合并 + 循环标记/恢复 + 循环内首次初始化 owned 规则 + 未初始化读取/方法接收者/字段/下标/match/for-each/`drop` 守卫）。
- 测试：`crates/lanc/tests/init_flow.rs`（新，2 项）。
- 文档：`docs/l9.5/gap-03-init-flow-2026-12-20.md`（新）、22 GAP-03、17、三环、10（两行）、21 §298、`KNOWN_PITFALLS` P-65、台账、`HANDOFF.md`、`status/manifest.json`、交接。
- 上七轮：R7（`replace_drop.rs`/P-64/18 重生成 102）、R6（`ref_container_borrow.rs`/P-63）、R5（`closure_owned_capture.rs`/P-62）、R4（`move_out_of_ref.rs`/P-61/新码 101）、R3（conformance 十路/P-60）、R2（`user_rw_checked.rs`/P-59）、R1（`enum_drop.rs`/P-58）。
