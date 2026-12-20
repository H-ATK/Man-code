# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-60，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-20 主线新一批 40 轮 · R4/40 完成（GAP-03 第二刀：禁止从引用/解引用后移出/释放 owned 值；新码 `E-MOVE-OUT-OF-REF`=101；修 double-free/UAF）**：提交 **`122c1c6`**（+状态提交）；官方门 **exit 0 / 1540 passed / 0 failed / 6 ignored / 126 行 / 494.5s / 门后孤儿 0**（开跑 `e9cf812`（修复 AI 355 证据：inlayHint range，lsp 2→3）+ R4；窗内修复 AI 356/357 落盘 → 门末 `9f91f29`；P-51 定向 bin 63 + cli 28 + lsp 3 + test_cmd 24；**最终 1542**）；**门尝试 1 失败**（09:24:29–09:24:36，HEAD `afb7488`：contract `every_implemented_code_is_documented` 缺 `docs/l2/diagnostics.md` 行；precheck 漏 `-p l-frontend`；修后 `l-frontend` 31 passed）；precheck 208.3s（49 行/778 passed/0 failed/1 ignored；`cli` 27；clippy 首轮 101 修 test doc 后复跑 0；fmt 0）；测试 **1542**；诊断码 **101**；CI：R1/R2/R3 已核验（R1 ci+release success；R2/R3 ci success、release cancelled；R3 工件 1602B=run 50565157541）；R4 推送后 pending（R5 回填）；**Gate-L 未过、无发布**（P0 = GAP-03/07/25 仍 🟡）；R5 自动开始（候选：GAP-03 闭包捕获 owned / `Box` 非 Copy `*b=`/`box_set` / 按 arm Drop；GAP-07 第七刀；GL-11c 剩余；GL-11a）。新批台账：`docs/l9.5/mainline-40-rounds-2026-12-20.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；主线把“需要修”的功能写进待修清单原位置（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线新一批 40 轮（用户 2026-12-20 08:14：“继续。每轮结束后自动下一轮。直接开40轮”）**：**R1–R4 完成**；自动下一轮 = **R5/40**。上批 R1–R40 已收口（`mainline-40-rounds-2026-12-19.md` + `mainline-40-rounds-final-audit-2026-12-20.md`）；修复 AI goal 40/40 已收口（341=199/200；最终门 1521），**新窗口 342–381 进行中**（342–357 已落；358+ 观察，不碰）。
  - **R4（2026-12-20）：GAP-03 第二刀——禁止从引用/解引用后移出/释放 owned 值（`*r`、`h.s` 经 `&`/`&mut`、`match *e`、`return h.s`、`consume(h.s)`、`W(r.s)`、`vec_push/set/insert(v, …, r.s)`、`string_free(r.s)`、`vec_free(r.v)`、`box_take(r.b)`、`box_new(r.s)`、`cap_revoke(r.c)`）——新诊断码 `E-MOVE-OUT-OF-REF`（101，Rust E0507）；修 double-free/UAF**。改动面：`l-frontend/src/diag.rs`（新码）、`docs/l2/diagnostics.md`（新码行）、`l-borrow/src/move_check.rs`（`derefs_place` + `move_out_of_ref` + 10 处 move 点守卫；拒绝不标移走）、`docs/l9.5/gap-03-move-out-of-ref-2026-12-20.md`、`crates/lanc/tests/move_out_of_ref.rs`（新，2 项）、22/17/三环/08/09/10/18（§3.0 重生成 101）/21 §294/P-61。
    - **旧代码实测 P0**：`--check` 0；host 探针 **`--run` exit 116**（`m4_uaf` UAF/堆破坏；`m15b` `string_free(r.s)`；`m17` `vec_push(v, r.s)`）；`m1` MIR/IR 同一缓冲两处 drop（`main` `drop(h)`→`free(h.s)` 与返回值 `t`→`free`）。
    - **允许（不误伤）**：引用只读（`r.k`、`*rx`、`b.k`、`match *re` Copy 载荷、`string_len(r.s)`/`string_len(*p)`）；owned 局部字段 move（`let t = h.s`/`consume(h.s)`；`--run` 0、IR 仅一处 free）；`box_take(b)` 局部 Box。
    - **边界**：`arr[i]`/下标移出 owned 仍保守整根 move（未移走元素泄漏、不 double free）；`Box` 非 Copy `*b`/`b.s` 仍 `E-UNSUPPORTED`；闭包捕获 owned 仍 `E-CAP-COPY`；owned 局部部分 move 剩余 owned 字段泄漏仍存；`&mut T` 替换/`swap`/`replace` 未做；线程/锁/SMP/litmus 仍缺；**GAP-03 仍 🟡**。
  - **R3（2026-12-20）：GAP-25 第四刀——三套 H2 差分扩 `-O0/-O1/-O2/-O3/-Os` 十路 + `h2_diff_opt_levels=5`**（`b0cad23`；报告重生成 155.4s、conformance 14/14 146.76s；无新测试函数；QEMU 目标机仍 `-O0/-O2`；R3 工件 1602B 已核验）。
  - **R2（2026-12-20）：GAP-07 第六刀——`user_read_checked`/`user_write_checked` 单元素 checked 读/写**（`58b0e8b`；`0`/`-1`；`user_rw_checked.rs` 2 项；P-59）。
  - **R1（2026-12-20）：GAP-03 细化第一刀——owned enum `match` 静态 move 追踪 + 未绑定 owned 载荷析构**（`f65c10a`；`enum_drop.rs` 2→3 项；P-58）。
  - **测试/门**：基线 **1538**（R3 最终 1533 + 351/352/353 `cli` 3 + 354 `dap` 1 + 355 `lsp` 1）→ **门 1540**（+`move_out_of_ref` 2；cargo workspace 1538 + 2 显式 ignored）→ **最终 1542**（+窗内 356 `lsp` 1 + 357 `cli` 1）；precheck 208.3s（49 行/778 passed/0 failed/1 ignored；`cli` 27；clippy 首轮 101→修 test doc 后 0；fmt 0）；**门尝试 1 失败**（contract 缺 `docs/l2/diagnostics.md` 行；修后 `l-frontend` 31 passed）；**官方门（尝试 2）09:30:53–09:39:07**（开跑 `e9cf812`（355 证据）+R4；窗内 356/357 落盘 → 门末 `9f91f29`）：**exit 0 / 1540 passed / 0 failed / 6 ignored / 126 行 / 494.5s / QUALITY GATE PASSED / 门后孤儿 0**；conformance 14/14（147s，十路）；**P-51**：最终 HEAD `9f91f29` touch `tests/cli.rs`/`tests/lsp.rs`/`tests/test_cmd.rs` 定向 `--bin lanc` 63/63 + `--test cli` 28/28 + `--test lsp` 3/3 + `--test test_cmd` 24/24。
  - **GAP-03 / GL-09**：🟡（R30/R31/新批 R1/R4）；**仍缺** 闭包捕获 owned、`Box` 字段部分移动、按 arm 结束 Drop、下标移出/部分 move、多 owned 字段/变体细化、`*r` 显式 replace/swap 原语、R14–R18 既有项、OQ-U-07/08/09、线程/锁/SMP/litmus。
  - **GAP-07 / GL-04d**：🟡（R27/R28/R29/R32/R34/R37/新批 R2）；**仍缺** 页表/CR3/映射权限、`validate`/硬件 EFAULT/故障处理、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/任务重启、跨包域/链接分节、syscall 边界、`user_slice_addr`、32 位/重叠、`cap_revoke_all(domain)`、字节级/批量 `read_checked`/`write_checked`。
  - **GAP-25 / GL-11j**：🟡（R33/R35/R39/R3；三套差分十路、`h2_diff_opt_levels=5`、CI 工件步骤 R39–R3 实跑；R3 工件 1602B 已核验）；**仍缺** H2 全量随机常驻、QEMU 五档、独立评审、真机、Linux 宿主原生全量、parser 完整等价性、真实负载基准（GAP-13）。
  - **GL-11c / GAP-30**：🟡（`Vec`/`String`/`Box`/`HashMap<i64,i64>` 12 内建）；仍缺 HashMap 其他键值/`Entry`/`for`/`try_reserve`/`shrink_to_fit`、Box 剩余、完整 std、async/TLS/threads、core/alloc/std crate。
  - **GL-11a/GAP-28、GL-11b/GAP-29、GL-11d/11f–k、GL-08/09/10**：🟡/⬜ 见三环与 22 章。
  - 门/孤儿：**门后孤儿 0**；提交：**`122c1c6`**（+状态提交）；CI：R1/R2/R3 已核验；R4 推送后 pending（R5 回填）；修复 352–357 由修复 AI 跟踪；**Gate-L 未过、无发布**；P0 = GAP-03/07/25。
- **修复支线（均已提交，main）**：273–357 已提交（342 能力位（dap 92→93）；343 断点拒绝（93→94）；344 stepIn 间接返回行（94→95）；345 stackTrace 分页（95→96）；346 畸形/未知请求（96→97）；347 stepOut 返回地址有断点（97→98）；348 运行中 scopes/variables 立即 failure（98→99）；349 env/--version 契约（cli 23→24）；350 新 `lsp` 协议测试（+1）；351 doctor D8 漏 push（cli 24→25）；352 doctor --target 缺值（cli 25→26）；353 new/env/lsp 坏参数（cli 26→27）；354 DAP 无效 variablesReference（dap 99→100）；355 inlayHint range（lsp 2→3）；356 didClose（lsp 2→3）；357 target/pkg 多余参数（cli 27→28））；**新窗口 342–381 进行中**（358+ 观察，不碰）；Lead 另有 ED-54..ED-60 与 OQ-U-10 裁决等文档提交。
- **待修清单**：277 条已由 281 核对删除；287–357 回填；R34 D11 已由 308 修复；R35–R40 无新增主线待修；新批 R1–R4 无新增待修；新路径 `规划清单/Man语言-待修清单.md`（修复 AI 维护）。
- **当前工作树**：主线 R4 已提交（`122c1c6` + 状态提交）；修复 AI 新窗口 358+ WIP 观察中，不碰。
- **边界**：**Gate-L 未过、无发布**；P0 = GAP-03/07/25；诊断码 **101**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R5/40**——① **GAP-03 继续**：闭包捕获 owned（move 捕获 + 闭包体 `&T` 只读 + env Drop）/ `Box` 非 Copy `*b=`/`box_set` / binding 按 arm 结束 Drop / 下标移出与部分 move；② **GAP-07 第七刀**：`user_slice_addr`、`cap_revoke_all(domain)`、validate/页表最小设计评估；③ **GL-11c 剩余**（HashMap 其他键值/`Entry`/`for`/`try_reserve`/`shrink_to_fit`；`Box` 剩余；std/async/TLS/threads）；④ **GAP-25 余项**（H2 随机常驻、QEMU 五档、parser 等价性、真实负载基准）；⑤ GL-11a/b、GL-11d/11f–k、GL-08/09/10、手册/dogfood/契约。按台账 `docs/l9.5/mainline-40-rounds-2026-12-20.md` 路线图推进；**Gate-L 未过前不得宣称完成/发布**。
- **修复 AI**：新窗口 342–381 继续待修清单；只修支线，不碰主线 core。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”；OQ-U-10 已裁决并 R34 实现（19 §4.12）；GAP-07 其余项仍 P0。
- **注意**：同一时间只一个全量门；修复 AI 快速提交按 **P-51**（门开跑快照；窗内产品/测试提交 → touch 后定向复跑；如实记账——R4 窗内 356/357 改产品+测试 → 定向 bin 63 + cli 28 + lsp 3 + test_cmd 24）；**P-48**（mtime 假 fresh）；**P-52**（Cap）；**P-53**（差分）；**P-54/56**（HashMap）；**P-55**（用户拷贝）；**P-57**（库存求和/标签/BOM/CI 工件）；**P-58**（GAP-03 R1）；**P-59**（R2）；**P-60**（R3）；**P-61**（R4：`Deref` 后 owned move 全拦 10 处；拒绝不标移走；别误伤引用只读/owned 局部 move；下标移出仍只泄漏；新码必须写 `docs/l2/diagnostics.md`+重生成 18；**precheck 加 `-p l-frontend`**；test 模块 doc 列表续行要空行）；先全仓 `cargo fmt --check` 再开 gate。

## 三、本轮（新批 R4）新增/改动文件

- 代码：`crates/l-frontend/src/diag.rs`（新码 `E-MOVE-OUT-OF-REF`，101）；`crates/l-borrow/src/move_check.rs`（`derefs_place`/`move_out_of_ref`/10 处守卫）。
- 测试：`crates/lanc/tests/move_out_of_ref.rs`（新，2 项）。
- 文档：`docs/l9.5/gap-03-move-out-of-ref-2026-12-20.md`（新）、`docs/l2/diagnostics.md`（新码行）、22 GAP-03、17、三环、08/09/10、18（§3.0 重生成 101 + 口径）、21 §294、`KNOWN_PITFALLS` P-61、台账、`HANDOFF.md`、`status/manifest.json`、交接。
- 上三轮：R3（conformance 十路 + 报告 + P-60）、R2（`user_rw_checked.rs` + P-59）、R1（`enum_drop.rs` + P-58）。
