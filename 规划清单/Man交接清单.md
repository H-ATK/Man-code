# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-60，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> **D90（2026-12-20；用户 10:34「D90 已批：全部功能不后置」）**：**1.0/Gate-L 功能完整性裁决——全部功能必须实现、不后置/不省略**（OQ-U-05/06/07/08/09、GL-04b、UEFI、GL-11、GL-08/09/10、手册/dogfood/契约/COMMON-01；完成度约 60–65%）；本清单/GAP 的“仍缺”均为 1.0 必做项，不再以后续版本边界关闭 GAP-03/07/25。
> 当前更新：**2026-12-20 主线新一批 40 轮 · R10/40 完成（GAP-03 第八刀/GL-04a+GL-11c：`mem_replace`/`mem_swap` 不析构替换/交换原语；BI-31/BI-32）**：提交 **`f43fc14`**（+状态提交）；官方门 **1615 passed / 0 failed / 6 ignored / 591.3s / QUALITY GATE PASSED**（尝试 1：13:34:57–13:44:48，开跑 `0158b1f`（418 索引；含修复 AI 416–418）+R10；窗内 419–420 及 421 docs → 门末/最终 `f81e46c`（420 证据；421 docs）；P-51c：`f81e46c` 先 build 再跑 bin 64 + checks 382/1 ignored + cli 61 + test_cmd 26）；测试 **1618**；诊断码 **102**（R10 无新码）；内建名 **32**（BI-31/32）；CI：R9 `a46faaa`/`eaf0087` ci success；R10 推送后 pending（R11 回填）；**Gate-L 未过、无发布**（P0 = GAP-03/07/25 仍 🟡）；R11 自动开始（候选：GAP-03 继续——FnMut/FnOnce、下标移出/部分 move、`Box` 字段部分移动、`for` 借用、循环携带初始化、数组/元组字段级；GAP-07 第七刀 `user_slice_addr`/`cap_revoke_all`/validate；GL-11c 剩余；GL-04b 用户泛型；GL-11d·f–k；手册契约；按 D90 全部进 1.0）。新批台账：`docs/l9.5/mainline-40-rounds-2026-12-20.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；主线把“需要修”的功能写进待修清单原位置（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除（**383 起「修复即删」+ 清单彻底瘦身**）；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线新一批 40 轮（用户 2026-12-20 08:14：“继续。每轮结束后自动下一轮。直接开40轮”）**：**R1–R10 完成**；自动下一轮 = **R11/40**。上批 R1–R40 已收口（`mainline-40-rounds-2026-12-19.md` + `mainline-40-rounds-final-audit-2026-12-20.md`）；修复 AI goal 40/40 已收口（341=199/200；最终门 1521），**旧窗口 342–382 已收口（240/240）**，**新窗口 383–422 进行中**（383–421 已落；422 观察，不碰）。
  - **R10（2026-12-20）：GAP-03 第八刀/GL-04a+GL-11c——`mem_replace`/`mem_swap` 不析构替换/交换原语（BI-31/BI-32）**。改动面：`l-hir`（`Callee::MemReplace`/`MemSwap`、resolve、check：类型/arity/`T` 不含引用 `E-UNSUPPORTED`/owned 自别名 `E-BORROW-CONFLICT`；Copy 自别名 replace 允许）；`l-mir`（`Rvalue::MemReplace{place,value,ty}`、`MemSwap{a,b,ty,ret}`；lower 取 `lowered[0].*` 为 place、value move、ret 临时；verify used_locals/ret_ty；dce；print）；`l-codegen-llvm`（`MemReplace`：load old→store new；`MemSwap`：两处 load→交叉 store）；`l-borrow`（move_check：`&mut` 根按 move 消费 + 新值 owned 移动 + `*r` 来源 R4；check：经引用写 `check_write_place` + `check_move_or_read_operand`（R30 移动即写）+ 两处写 + 数据引用事实/操作数收集）；文档 03/18（BI 31/32、内建名 32）、10、17、22、三环、21 §300、P-67、R7 证据 R10 附注。
    - **旧代码（R9 后；非旧 FAILED 测试）**：`mem_replace`/`mem_swap` 未定义为内建（`--check` 报未定义）；R7 `*r = new` 先 drop 旧值、取回旧值/交换 owned 值无原语；经 `&mut`（`&mut h.s`/`&mut *r`）时 R4 禁止 `*r` move-out。
    - **语义**：`mem_replace(&mut place, value) -> T`：旧值移出到结果（不析构）、新值 move 进 `*place`（不复制）；`*place` 保持已初始化；`mem_swap(&mut a, &mut b)`：交换两处值、不析构/不复制；目标 = 局部/字段/嵌套字段/`arr[i]`/`*r`；`T` 任意不含引用类型（String/Vec/Box/结构体/数组/Copy）；移动来源标 moved（`mem_replace(&mut s, g)` 两次 → `E-USE-AFTER-MOVE`；`*r` owned 来源 → `E-MOVE-OUT-OF-REF`）；`let old = mem_replace(...); let m = old; use old` → `E-USE-AFTER-MOVE`。
    - **自别名**：owned `mem_replace(&mut x, x)`/`mem_replace(&mut h.s, h.s)`、`mem_swap(&mut x, &mut x)`/`mem_swap(&mut h.s, &mut h.s)` → `E-BORROW-CONFLICT`（共享堆缓冲悬垂 / 同址两 `&mut` + no-op）；Copy `mem_replace(&mut x, x)` 允许；静态只判 Local/Field 链（`&mut *r`/下标保守不判）。
    - **测试**：`crates/lanc/tests/replace_swap.rs` 2 项（16 正例 + 17 负例 + 1 回归；定向 12.28s；`--run` 0 + MIR/IR drop 计数；replace 早于首个 drop）；`checks`/`cli`/`test_cmd` 等回归。
    - **门**：precheck 1 279s（65 行/916 passed/0 failed/1 ignored；`checks` 381/1 ignored、`cli` 60、`test_cmd` 25、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5；musl 0/clippy 0/fmt 0；开跑 `fb0e2e3`（417 证据；含 416/417）、结束 `0158b1f`（418 索引））；**官方门尝试 1：13:34:57–13:44:48（开跑 `0158b1f`（418 索引；含修复 AI 416–418）+R10；窗内 419–420 及 421 docs → 门末/最终 `f81e46c`（420 证据；421 docs）；P-51c：`f81e46c` 先 build 再跑 bin 64 + checks 382/1 ignored + cli 61 + test_cmd 26）：exit 0 / 1615 passed / 0 failed / 6 ignored / 132 行 / 591.3s / QUALITY GATE PASSED / 门后孤儿 0**（`checks` 382/1 ignored、`cli` 60、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5；conformance 14/14）；**最终 1618 = 门 1615 + 419 `bin` 1 + 419 `cli` 1 + 420 `test_cmd` 1**（421 仅 docs）。
    - **边界**：`T` 暂不含引用（`E-UNSUPPORTED`）；自别名静态只判 Local/Field 链；`&mut` 临时实参/不可变绑定沿用既有语义（`take2(&mut s,&mut s)`、`take2(&mut s,s)`、`&mut s` 于 `let s` 仍不报）；`mem_replace`/`mem_swap` 不分配不释放；旧值不 Drop 是语义；仍缺 FnMut/FnOnce、下标移出/部分 move、`Box` 字段部分移动、`for` 借用、循环携带初始化、数组/元组字段级、线程/锁/SMP/litmus、OQ-U-07/08/09（D90：全部 1.0 必做）；**GAP-03 仍 🟡**。
  - **R9（2026-12-20）：GAP-03 第七刀/GL-04a+GL-10——字段级部分初始化跟踪 + 条件 `return` 状态修复 + match arm 作用域收口**（`eaf0087` + `a46faaa`；`partial_init.rs` 2 项；门 1603→最终 1608；P-66）。
  - **R8（2026-12-20）：GAP-03 第六刀/GL-04a+GL-10——初始化分析第二刀（跨分支/循环 may-init + 未初始化读取/方法接收者拒绝 + 循环内首次初始化 owned `E-UNSUPPORTED`）**（`bd72ae6`；`init_flow.rs` 2 项；P-65）。
  - **R7（2026-12-20）：GAP-03 第五刀/GL-04a——赋值/替换旧值析构 + `*b=new` 非 Copy 写回 + 未初始化使用拒绝 `E-UNINIT-USE`=102**（`f7d416c`；`replace_drop.rs` 2 项；P-64）。
  - **R6（2026-12-20）：GAP-03 第四刀——引用装进聚合/容器后的借用跟踪 + 返回含引用聚合拒绝**（`27ffe06`；`ref_container_borrow.rs` 2 项；P-63）。
  - **R5（2026-12-20）：GAP-03 第三刀——闭包捕获 owned + `&dyn Fn`/`&dyn Trait` data 借用跟踪**（`043d5fd`；`closure_owned_capture.rs` 3 项；P-62）。
  - **R4（2026-12-20）：GAP-03 第二刀——禁止从引用/解引用后移出/释放 owned 值**（`E-MOVE-OUT-OF-REF`=101；`move_out_of_ref.rs` 2 项；P-61）。
  - **R3（2026-12-20）：GAP-25 第四刀——三套 H2 差分十路 + `h2_diff_opt_levels=5`**（`b0cad23`；P-60）。
  - **R2（2026-12-20）：GAP-07 第六刀——`user_read_checked`/`user_write_checked`**（`58b0e8b`；P-59）。
  - **R1（2026-12-20）：GAP-03 细化第一刀——owned enum `match` 静态 move + 未绑定载荷析构**（`f65c10a`；P-58）。
  - **测试/门**：precheck 1 279s（65 行 / 916 passed / 0 failed / 1 ignored）；**官方门尝试 1 1615 passed / 0 failed / 6 ignored / 132 行 / 591.3s / QUALITY GATE PASSED / 门后孤儿 0**；最终 **1618**；诊断码 **102**；内建名 **32**。
  - **GAP-03 / GL-09**：🟡（R30/R31/新批 R1/R4/R5/R6/R7/R8/R9/R10）；**仍缺** 循环携带初始化 drop 标志、FnMut/FnOnce、`Box` 字段部分移动、下标移出/部分 move、`for` 借用、数组/元组字段级、`*r` 引用 T/更广自别名、多 owned 字段/变体细化、OQ-U-07/08/09、线程/锁/SMP/litmus（D90：全部 1.0 必做）。
  - **GAP-07 / GL-04d**：🟡（R27/R28/R29/R32/R34/R37/新批 R2）；**仍缺** 页表/CR3/映射权限、`validate`/硬件 EFAULT/故障处理、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/任务重启、跨包域/链接分节、syscall 边界、`user_slice_addr`、32 位/重叠、`cap_revoke_all(domain)`、字节级/批量 `read_checked`/`write_checked`。
  - **GAP-25 / GL-11j**：🟡（R33/R35/R39/R3）；**仍缺** H2 全量随机常驻、QEMU 五档、独立评审、真机、Linux 宿主原生全量、parser 完整等价性、真实负载基准（GAP-13）。
  - **GL-11c / GAP-30**：🟡（`Vec`/`String`/`Box`/`HashMap<i64,i64>` 12 内建；R7 `*b = new` 非 Copy 写回；R10 `mem_replace`/`mem_swap`）；仍缺 HashMap 其他键值/`Entry`/`for`/`try_reserve`/`shrink_to_fit`、Box 剩余、完整 std、async/TLS/threads、core/alloc/std crate。
  - **GL-11a/GAP-28、GL-11b/GAP-29、GL-11d/11f–k、GL-08/09/10、GL-04b**：🟡/⬜ 见三环与 22 章；**D90：全部 1.0 必做，不后置**。
  - 门/孤儿：**门后孤儿 0**；提交：**`f43fc14`**（+状态提交）；CI：R7 `0cbbe15` success；R8 `7b6a86e`/`c491cc5` success；R9 `a46faaa`/`eaf0087` success；416–418 success；419–421 in_progress（修复 AI 跟踪）；R10 推送后 pending（R11 回填）；**Gate-L 未过、无发布**；P0 = GAP-03/07/25。
- **修复支线（均已提交，main）**：342–421 已提交（387–388 cli、389 lsp 8、390 dap 103、391 pkg 路径穿越、392 `target list` 损坏项、393 `edit` 非 UTF-8、394 `doc --out`、395 `run --freestanding`、396 doctor D16、397 `--emit-ir/--emit-mir -o`、398 D16 rooted 路径、399 build/run 参数校验、400 `lanc new` 写 `mans.lock`、401 mans.toml 重复键/表、402 `target add host`、403 死 PID 临时目录清扫、404 D16 安装器文件排除、405 Windows 保留设备名、406 陈旧临时目录清扫、407 tar 顶层目录、409 tar 长路径、410 D16 反斜杠 manifest 路径、411 `--hover --at` 无符号 exit 1+说明、412 `target add` 空白/结尾点 triple 拒绝 + 回滚、413 tar 同名条目拒绝、414 `edit --keys` CRLF 归一、415 清单清理 docs、416 BOM token 偏移、417 `doc` 解析错 exit 1、418 D16 大小写变体、419 `build --freestanding` 产物 `.elf`（cli 61、bin 64）、420 `test --filter/--exact` 多文件标签（test_cmd 26）、421 清单措辞 docs）；**新窗口 383–422 进行中**（422 观察，不碰）。
- **待修清单**：383 彻底瘦身（修复即删）；新批 R1–R10 无新增待修；新路径 `规划清单/Man语言-待修清单.md`（修复 AI 维护）。
- **当前工作树**：主线 R10 已提交（`f43fc14` + 状态提交）；修复 AI 新窗口 383–422 WIP 观察中，不碰。
- **边界**：**Gate-L 未过、无发布**；P0 = GAP-03/07/25；诊断码 **102**（R10 无新码）；内建名 **32**（BI-31/32）；**D90：全部功能不后置**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R11/40**——① **GAP-03 继续**：FnMut/FnOnce；下标移出/部分 move；`Box` 字段部分移动；`for` 借用；循环携带初始化（drop 标志）；数组/元组字段级；`mem_replace`/`mem_swap` 引用 T/更广自别名（可选）；② **GAP-07 第七刀**：`user_slice_addr`、`cap_revoke_all`、validate/页表最小评估；③ **GL-11c 剩余**（HashMap 其他键值/`Entry`/`for`/`try_reserve`/`shrink_to_fit`；`Box` 剩余；std/async/TLS/threads）；④ **GAP-25 余项**（H2 随机常驻、QEMU 五档、parser 等价性、真实负载基准）；⑤ **GL-04b 用户泛型**、GL-11a/b/d、GL-11f–k、GL-08/09/10、OQ-U-05/06/07/08/09、手册/dogfood/契约/COMMON-01。按台账 `docs/l9.5/mainline-40-rounds-2026-12-20.md` 路线图推进；**D90：全部 1.0 必做、不后置**；**Gate-L 未过前不得宣称完成/发布**。
- **修复 AI**：新窗口 383–422 继续待修清单（修复即删）；只修支线，不碰主线 core；422 观察，不碰。
- **Lead/用户**：**D90 已批（2026-12-20：「全部功能不后置」）**；合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”；GAP-07 其余项仍 P0。
- **注意**：同一时间只一个全量门；修复 AI 快速提交按 **P-51**（门开跑快照；窗内产品/测试提交 → **先 `cargo build -p lanc`** 再 touch 后定向复跑；如实记账）；**P-48**（mtime 假 fresh）；**P-52**（Cap）；**P-53**（差分）；**P-54/56**（HashMap）；**P-55**（用户拷贝）；**P-57**（库存求和/标签/BOM/CI 工件）；**P-58..P-66**（R1–R9）；**P-67**（R10：新 MIR Rvalue 全链同步 6+ 处；lower 不 mark pointee moved/不 unmark 根、value 源 `mark_operand_moved`；move_check `&mut` 根消费 + 新值移动；borrow check 经引用写 + 移动冲突；自别名 guard；`assert`/`assert_eq` 测 drop 计数避免 early-return 复制；MIR `_t.*` 编号不写死；修复 AI 416–421 并发期间 P-51 前确认 bin 新鲜）；**先全仓 `cargo fmt --check` 再开 gate**；修复 AI 改 Linux 产品代码可能破坏 musl check（359 事故）→ **precheck 含 `cargo check -p lanc --target x86_64-unknown-linux-musl`**；新诊断码 → `diag.rs` + `docs/l2/diagnostics.md` + `gen-diag-list.ps1`（18 CRLF→LF 归一）+ 18 计数；新内建名 → 03/18 BI 表 + 计数（R10：30→32）。

## 三、本轮（新批 R10）新增/改动文件

- 代码：`crates/l-hir/src/{hir,resolve,check}.rs`、`crates/l-mir/src/{mir,lower,verify,dce,print}.rs`、`crates/l-codegen-llvm/src/emit.rs`、`crates/l-borrow/src/{move_check,check}.rs`。
- 测试：`crates/lanc/tests/replace_swap.rs`（新，2 项）。
- 文档：`docs/l9.5/gap-03-mem-replace-swap-2026-12-20.md`（新）、R7 证据 R10 附注、03/18（BI 31/32、内建名 32）、10（2 行）、17、22 GAP-03、三环、21 §300、`KNOWN_PITFALLS` P-67、台账、`HANDOFF.md`、`status/manifest.json`、交接。
- 上九轮：R9（`partial_init.rs`/P-66）、R8（`init_flow.rs`/P-65）、R7（`replace_drop.rs`/P-64/18 重生成 102）、R6（`ref_container_borrow.rs`/P-63）、R5（`closure_owned_capture.rs`/P-62）、R4（`move_out_of_ref.rs`/P-61/新码 101）、R3（conformance 十路/P-60）、R2（`user_rw_checked.rs`/P-59）、R1（`enum_drop.rs`/P-58）。
