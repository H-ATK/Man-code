# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-60，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-20 主线新一批 40 轮 · R3/40 完成（GAP-25 第四刀：H2 差分扩 `-O0/-O1/-O2/-O3/-Os` 十路 + `h2_diff_opt_levels=5`）**：提交 **`b0cad23`**（+状态提交）；官方门 **exit 0 / 1531 passed / 0 failed / 6 ignored / 124 行 / 531.7s / 门后孤儿 0**（开跑 `657cce6`（修复 AI 348 证据：`dap` 98→99）+ R3；窗内修复 AI 349/350 仅 `tests/cli.rs` + 新 `tests/lsp.rs` → 门末 `2b04894`；P-51 定向 cli 24/24 + lsp 1/1；**最终 1533**）；precheck 178.6s（48 行/772 passed/0 failed/1 ignored；clippy 7 crate 0；fmt 全仓 0）；报告重生成 155.4s（conformance 14/14、146.76s、`h2_diff_opt_levels=5`）；测试 **1533**；诊断码 **100**；CI：R3 推送后触发 pending（R4 回填/核验新工件）；**Gate-L 未过、无发布**（P0 = GAP-03/07/25 仍 🟡）；R4 自动开始（候选：GAP-03 继续；GAP-07 第七刀；GL-11c 剩余；GL-11a）。新批台账：`docs/l9.5/mainline-40-rounds-2026-12-20.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；主线把“需要修”的功能写进待修清单原位置（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线新一批 40 轮（用户 2026-12-20 08:14：“继续。每轮结束后自动下一轮。直接开40轮”）**：**R1、R2、R3 完成**；自动下一轮 = **R4/40**。上批 R1–R40 已收口（`mainline-40-rounds-2026-12-19.md` + `mainline-40-rounds-final-audit-2026-12-20.md`）；修复 AI goal 40/40 已收口（341=199/200；最终门 1521），**新窗口 342–381 进行中**（342–350 已落；351+ 观察，不碰）。
  - **R3（2026-12-20）：GAP-25 第四刀——三套 H2 差分扩 `-O0/-O1/-O2/-O3/-Os` 十路（Man/clang 各 5 档）+ 报告 `h2_diff_opt_levels=5`**（`-O1/-O3` 进 H2 差分；退出码 12/stdout 8/生成式 6；`match opt` 标签增 `-O1/-O3`；「六路」→「十路」；`CONFORMANCE_INVENTORY diff_opt_levels=5`；断言不变；QEMU 目标机仍 `-O0/-O2`；无新测试函数；无新诊断码/关键字/EBNF/样本）。改动面：`crates/lanc/tests/conformance.rs`、`scripts/conformance-report.ps1`（头注；动态读库存）、`docs/l9.5/conformance-report.json`（重生成）；证据 `docs/l9.5/gap-25-o1-o3-diff-2026-12-20.md`、21 §293、22 GAP-25、17、三环、P-60。
    - **报告重生成**（155.4s；生成时 HEAD `d46be08` 含 348）：`commit=d46be08`、`wall=154.15`；conformance `ok/14/146.76s`（10 路 vs 6 路 +50.35s）、positive 108、negative 118、target_runs 6、stdout_diff 8、diff_exit 12、generated_diff 6、**`h2_diff_opt_levels=5`**；probes `ok/8/reg 10`；grammar `65/12/11/38/32/6`；groups 226/226；linux_elf equal+smoke。
    - **边界**：QEMU 目标机仍 `-O0/-O2`；`fuzz_h2.rs` 夜间 30 例仍 `-O0/-O2`；H2 全量随机非常驻；生成式常驻 6 seeds；报告 `commit`=生成时 HEAD；CI 工件步骤不变（R3 推送后需核验新工件，R4 回填）；**CI 工件 ≠ 独立评审**；真机/Linux 宿主原生全量/parser 完整等价性/真实负载基准（GAP-13）/H2 夜间扩量仍缺；**GAP-25 仍 🟡**。
  - **R2（2026-12-20）：GAP-07 第六刀——checked 单元素用户内存读/写 `user_read_checked`/`user_write_checked`**（`0`=成功、`-1`=算术非法/空指针/`index >= s.len` 越界；失败不触碰内存；元素纯数据非零大小含聚合；`unsafe`+审计计入；`#[no_alloc]` 允许；逐元素 helper；`user_rw_checked.rs` 2 项；`58b0e8b`；证据 `gap-07-user-rw-checked-2026-12-20.md`、21 §292、P-59）。
  - **R1（2026-12-20）：GAP-03 细化第一刀——owned enum `match` 静态 move 追踪（修 double-free）+ 未绑定 owned 载荷析构**（`f65c10a`；`E-DOUBLE-DROP`/`E-USE-AFTER-MOVE`；隐藏 `unbound`/`unbound_enum`；`enum_drop.rs` 2→3 项；证据 `gap-03-enum-match-move-2026-12-20.md`、21 §291、P-58）。
  - **测试/门**：基线 1531（R2 最终 1530 + 348 `dap` 1）→ **门 1531**（cargo workspace 1529 + 2 显式 ignored；R3 无新测试函数）→ **最终 1533**（+窗内 349 `cli` 1 + 350 新 `lsp` 1）；precheck 178.6s（48 行/772 passed/0 failed/1 ignored；clippy 7 crate 0；fmt 0）；**官方门 09:00:44–09:09:36**（开跑 `657cce6`（348 证据）+R3；窗内 349/350 仅测试 → 门末 `2b04894`）：**exit 0 / 1531 passed / 0 failed / 6 ignored / 124 行 / 531.7s / QUALITY GATE PASSED / 门后孤儿 0**；conformance 14/14（146.76s，十路）；**P-51**：最终 HEAD `2b04894` touch `tests/cli.rs`/`tests/lsp.rs` 定向 `--test cli` 24/24 + `--test lsp` 1/1。
  - **GAP-03 / GL-09**：🟡（R30/R31/新批 R1）；**仍缺** `*r` 移动、闭包捕获 owned、`Box` 字段部分移动、按 arm Drop/多 owned 细化、R14–R18 既有项、OQ-U-07/08/09、线程/锁/SMP/litmus。
  - **GAP-07 / GL-04d**：🟡（R27/R28/R29/R32/R34/R37/新批 R2）；**仍缺** 页表/CR3/映射权限、`validate`/硬件 EFAULT/故障处理、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/任务重启、跨包域/链接分节、syscall 边界、`user_slice_addr`、32 位/重叠、`cap_revoke_all(domain)`、字节级/批量 `read_checked`/`write_checked`。
  - **GAP-25 / GL-11j**：🟡（R33/R35/R39/R3；三套差分十路、`h2_diff_opt_levels=5`、CI 工件步骤 R39/R40 实跑通过（6 个工件））；**仍缺** H2 全量随机常驻、QEMU 五档、独立评审、真机、Linux 宿主原生全量、parser 完整等价性、真实负载基准（GAP-13）、R3 新工件核验。
  - **GL-11c / GAP-30**：🟡（`Vec`/`String`/`Box R25-R26`/`HashMap<i64,i64>` R36+R38 12 内建）；仍缺 HashMap 其他键值/`Entry`/`for`/`try_reserve`/`shrink_to_fit`、Box 剩余（`box_set`/非 Copy `*b=`/`Box<dyn Trait>`/模式解构）、完整 std、async/TLS/threads、core/alloc/std crate。
  - **GL-11a/GAP-28、GL-11b/GAP-29、GL-11d/11f–k、GL-08/09/10**：🟡/⬜ 见三环与 22 章。
  - 门/孤儿：**门后孤儿 0**；提交：**`b0cad23`**（+状态提交）；CI：R3 推送后触发 pending（R4 回填/核验新工件）；修复 348–350 由修复 AI 跟踪（R2 `9906d77` CI 写稿时 in_progress）；**Gate-L 未过、无发布**；P0 = GAP-03/07/25。
- **修复支线（均已提交，main）**：273–350 已提交（…342 能力位（dap 92→93）；343 断点拒绝（93→94）；344 stepIn 间接返回行（94→95）；345 stackTrace 分页（95→96）；346 畸形/未知请求（96→97）；347 stepOut 返回地址有断点（97→98）；**348 运行中 scopes/variables 立即 failure（dap 98→99）；349 env/--version 契约（cli 23→24，`a753ea0`）；350 新 `lsp` 协议测试（新测试目标 `crates/lanc/tests/lsp.rs` +1，`db617e3`）**）；**新窗口 342–381 进行中**（351+ 观察，不碰）；Lead 另有 ED-54..ED-60 与 OQ-U-10 裁决等文档提交。
- **待修清单**：277 条已由 281 核对删除；287–350 回填；R34 D11 已由 308 修复；R35–R40 无新增主线待修；新批 R1–R3 无新增待修；新路径 `规划清单/Man语言-待修清单.md`（修复 AI 维护）。
- **当前工作树**：主线 R3 已提交（`b0cad23` + 状态提交）；修复 AI 新窗口 351+ WIP 观察中，不碰。
- **边界**：**Gate-L 未过、无发布**；P0 = GAP-03/07/25；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R4/40**——① **GAP-03 继续**：`*r` 通过引用移动 / 闭包捕获 owned / `Box` 字段部分移动 / binding 按 arm 结束 Drop；② **GAP-07 第七刀**：`user_slice_addr`、`cap_revoke_all(domain)`、validate/页表最小设计评估；③ **GL-11c 剩余**（`Box` 非 Copy `*b=`/`box_set`；HashMap 其他键值/`Entry`/`for`/`try_reserve`/`shrink_to_fit`；std/async/TLS/threads）；④ **GAP-25 余项**（H2 随机常驻、QEMU 五档、parser 等价性、真实负载基准）；⑤ GL-11a/b、GL-11d/11f–k、GL-08/09/10、手册/dogfood/契约。按台账 `docs/l9.5/mainline-40-rounds-2026-12-20.md` 路线图推进；**Gate-L 未过前不得宣称完成/发布**。
- **修复 AI**：新窗口 342–381 继续待修清单；只修支线，不碰主线 core。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”；OQ-U-10 已裁决并 R34 实现（19 §4.12）；GAP-07 其余项仍 P0。
- **注意**：同一时间只一个全量门；修复 AI 快速提交按 **P-51**（门开跑快照；窗内 Cargo 提交 → touch 后定向复跑；如实记账——R3 窗内 349/350 仅测试 → 定向 cli 24/24 + lsp 1/1）；**P-48**（mtime 假 fresh）；**P-52**（Cap 句柄/revoke/unsafe fn/QEMU `BL`）；**P-53**（差分模板/生成式/报告字段/别宣称 H2 随机常驻）；**P-54**（HashMap 偏移/缺键 get/`remove` bool/加 TyData 变体同步）；**P-55**（用户拷贝 `-1→0` 映射/`-1` 只算术 EFAULT/host 别碰未映射地址/`unsafe` 是语句/usize 显 u64/audit 加 checked）；**P-56**（HashMap 第二刀：容量判据/2^60 守卫/`%j` phi/`&HashMap` 要 `*m`/`E-UNUSED-RESULT` 只拦非尾/keys 绑定 `let` 才 Drop）；**P-57**（`CONFORMANCE_INVENTORY` 求和：`diff_opt_levels` 只印一次；标签 `match`；`.ps1` 保留 BOM；CI 工件实跑为准）；**P-58**（GAP-03 R1：`EnumPayload` owned 在 move_check 标移走；同地点多次拆取放行；隐藏 `unbound`/`unbound_enum` 不能叫 `tmp`；`Rvalue::Use` 收 `Place`；`--emit-mir` 不打印局部名；PowerShell 函数别叫 `R`；arm body 仅单表达式）；**P-59**（R2：范围校验含 `base ≤ LIMIT` 与 `addr ≥ base`；`out` 是 `&mut T` 操作数；零大小元素拒；`unsafe` 块尾不报 E-UNUSED-RESULT；usize 显 u64；审计计入 `user_copy_sites`）；**P-60**（R3：三套差分各两处 `for opt` + 两处 `match opt`；别全局替换 `["-O0","-O2"]`（QEMU 仍两档）；`diff_opt_levels=5` 只印一次；报告动态读库存只需重生成+头注；`.ps1` 保留 BOM；conformance 10 路 +50s、门变长；失败 assert 别放在写入前）；**先全仓 `cargo fmt --check` 再开 gate**；precheck 清单见 HANDOFF §4。

## 三、本轮（新批 R3）新增/改动文件

- 测试：`crates/lanc/tests/conformance.rs`（三套差分十路 + `diff_opt_levels=5`）。
- 脚本/报告：`scripts/conformance-report.ps1`（头注；动态读库存）；`docs/l9.5/conformance-report.json`（重生成；`h2_diff_opt_levels=5`）。
- 文档：`docs/l9.5/gap-25-o1-o3-diff-2026-12-20.md`（新）、22 GAP-25、17、三环、21 §293、`KNOWN_PITFALLS` P-60、台账、`HANDOFF.md`、`status/manifest.json`、交接。
- 上两轮：R2（`user_rw_checked.rs`、`gap-07-user-rw-checked`、P-59）、R1（`enum_drop.rs`、`gap-03-enum-match-move`、P-58）。
