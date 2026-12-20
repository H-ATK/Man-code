# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-60，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-20 主线新一批 40 轮 · R2/40 完成（GAP-07 第六刀：checked 单元素用户内存读/写 `user_read_checked`/`user_write_checked`）**：提交 **`58b0e8b`**（+状态提交）；官方门 **exit 0 / 1528 passed / 0 failed / 6 ignored / 124 行 / 503.4s / 门后孤儿 0**（开跑 `6b1af90`（修复 AI 345 证据：`stackTrace` 分页，dap 95→96）+ R2；窗内修复 AI 346/347 仅 `tests/dap.rs`（dap 96→98）→ 门末 `e29e424`；P-51 定向 dap 98/98；**最终 1530**）；precheck 225.9s（48 行/772 passed/0 failed/1 ignored；clippy 7 crate 0；fmt 全仓 0）；测试 **1530**；诊断码 **100**；CI：R2 推送后触发 pending（R3 回填）；**Gate-L 未过、无发布**（P0 = GAP-03/07/25 仍 🟡）；R3 自动开始（候选：GAP-03 `*r` 移动/闭包捕获 owned/`Box` 字段部分移动；或 GAP-25 `-O1/-O3` 差分；或 GAP-07 第七刀；或 GL-11c 剩余）。新批台账：`docs/l9.5/mainline-40-rounds-2026-12-20.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；主线把“需要修”的功能写进待修清单原位置（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线新一批 40 轮（用户 2026-12-20 08:14：“继续。每轮结束后自动下一轮。直接开40轮”）**：**R1、R2 完成**；自动下一轮 = **R3/40**。上批 R1–R40 已收口（`mainline-40-rounds-2026-12-19.md` + `mainline-40-rounds-final-audit-2026-12-20.md`）；修复 AI goal 40/40 已收口（341=199/200；最终门 1521），**新窗口 342–381 进行中**（342–347 已落；348+ 观察，不碰）。
  - **R2（2026-12-20）：GAP-07 第六刀——checked 单元素用户内存读/写 `user_read_checked`/`user_write_checked`**（`0`=成功、`-1`=算术非法/空指针/`index >= s.len` 越界；失败不触碰内存；元素纯数据非零大小含聚合；`unsafe`+审计计入；`#[no_alloc]` 允许；逐元素 helper `@__man_user_read_chk_*`/`@__man_user_write_chk_*`；无新诊断码/关键字/EBNF/样本）。改动面：`l-hir/src/{hir,resolve,check}.rs`、`l-mir/src/{mir,lower,print,verify,dce}.rs`、`l-borrow/src/{check,move_check}.rs`、`lanc/src/audit.rs`、`l-codegen-llvm/src/emit.rs`、新测试 `crates/lanc/tests/user_rw_checked.rs`（2 项）；证据 `docs/l9.5/gap-07-user-rw-checked-2026-12-20.md`、21 §292、22 GAP-07、17、三环、03 BI-09、10 §3.6.3、手册、P-59。
    - `-1` 条件（全部读写前判定）：空指针、`index >= s.len`、`index > USER_ADDR_LIMIT/esz`（乘溢出）、`base > USER_ADDR_LIMIT`、`base+idx*esz` 回绕、`end=addr+esz` 回绕或 `> USER_ADDR_LIMIT`（`LIMIT=140737488351232`）。用户内存 `load/store` 用 `align 1`；`*out` 自然对齐。
    - **仍不做/边界**：无页表/CR3/映射权限/硬件 EFAULT/故障处理/validate（`-1` 只算术非法/空指针/越界；算术合法坏地址仍 UB）；TOCTOU；仅单元素（非批量/字节级/非纯数据）；`UserSlice.len` 是调用方声称长度；`index` 是元素索引；`align 1` 只 x86_64 宿主验过；`user_slice_addr`/32 位/重叠/`cap_revoke_all`/跨包域/syscall 边界仍缺；**GAP-07 仍 🟡**。
  - **R1（2026-12-20）：GAP-03 细化第一刀——owned enum `match` 静态 move 追踪（修 double-free）+ 未绑定 owned 载荷析构**（`f65c10a`；旧代码 `match` 绑定 owned 后 `drop(m)`/复用 `--check` 0、`--run` 116 → 修后 `E-DOUBLE-DROP`/`E-USE-AFTER-MOVE`；未绑定/兜底/temp 隐藏 `unbound`/`unbound_enum`；`enum_drop.rs` 2→3 项；证据 `gap-03-enum-match-move-2026-12-20.md`、21 §291、P-58）。
  - **测试/门**：基线 1525 → **门 1528**（= 基线 1525 + 343/344/345 dap 3 + R2 2；cargo workspace 1526 + 2 显式 ignored）→ **最终 1530**（+窗内 346/347 dap 2）；precheck 225.9s（48 行/772 passed/0 failed/1 ignored；clippy 7 crate 0；fmt 0）；**官方门 08:41:29–08:50:12**（开跑 `6b1af90`（345 证据）+R2；窗内 346/347 仅 `tests/dap.rs` → 门末 `e29e424`）：**exit 0 / 1528 passed / 0 failed / 6 ignored / 124 行 / 503.4s / QUALITY GATE PASSED / 门后孤儿 0**；conformance 14/14；**P-51**：最终 HEAD `e29e424` touch `tests/dap.rs` 定向 `--test dap` **98/98**（18.37s）。
  - **GAP-03 / GL-09**：🟡（R30 移动即写、R31 enum needs_drop/move/drop、新批 R1 owned match 静态 move + 未绑定载荷析构）；**仍缺** `*r` 移动、闭包捕获 owned、`Box` 字段部分移动、按 arm Drop/多 owned 细化、R14–R18 既有项、OQ-U-07/08/09、线程/锁/SMP/litmus。
  - **GAP-07 / GL-04d**：🟡（R27 类型层 + R28 拷贝边界 + R29 范围算术/fail-closed + R32 审计账本 + R34 Cap 生命周期 + R37 EFAULT 可区分 + **R2 单元素 checked 读/写**）；**仍缺** 页表/CR3/映射权限、`validate`/硬件 EFAULT/故障处理、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/任务重启、跨包域/链接分节、syscall 边界、`user_slice_addr`、32 位/重叠、`cap_revoke_all(domain)`、字节级/批量 `read_checked`/`write_checked`。
  - **GAP-25 / GL-11j**：🟡（R33/R35/R39；差分 12/8/6 均 `-O0/-O2/-Os` 六路、`h2_diff_opt_levels=3`、CI 工件实跑通过（6 个 `conformance-report-windows`）；正例 108×5/负例 118/226 组；QEMU 6；Linux/ELF 可复现+smoke）；**仍缺** H2 全量随机常驻、`-O1/-O3` 差分、独立评审、真机、Linux 宿主原生全量、parser 完整等价性、真实负载基准（GAP-13）。
  - **GL-11c / GAP-30**：🟡（`Vec`/`String`/`Box R25-R26`/`HashMap<i64,i64>` R36+R38 12 内建）；仍缺 HashMap 其他键值/`Entry`/`for`/`try_reserve`/`shrink_to_fit`、Box 剩余、完整 std、async/TLS/threads、core/alloc/std crate。
  - **GL-11a/GAP-28、GL-11b/GAP-29、GL-11d/11f–k、GL-08/09/10**：🟡/⬜ 见三环与 22 章。
  - 门/孤儿：**门后孤儿 0**；提交：**`58b0e8b`**（+状态提交）；CI：R2 推送后触发 pending（R3 回填）；修复 342–347 由修复 AI 跟踪（R1 `1b6694b` CI 写稿时 in_progress）；**Gate-L 未过、无发布**；P0 = GAP-03/07/25。
- **修复支线（均已提交，main）**：273–347 已提交（…334 exceptionInfo+第一/二次机会；337 doctor 探针 pid 隔离；338–341 exception 步进端到端；**342 `4cc8e73` 能力位 `supportsExceptionInfoRequest=true`（dap 92→93）；343 `dcf800f` 条件/命中/日志断点拒绝（dap 93→94）；344 `98bee1c` stepIn 间接返回行（dap 94→95）；345 `e3ca80b` stackTrace 分页（dap 95→96）；346 `0e41072` 畸形/未知请求健壮性（dap 96→97）；347 `9716411` stepOut 返回地址有断点（dap 97→98）**）；**新窗口 342–381 进行中**（348+ 观察，不碰）；Lead 另有 ED-54..ED-60 与 OQ-U-10 裁决等文档提交。
- **待修清单**：277 条已由 281 核对删除；287–347 回填；R34 D11 已由 308 修复；R35–R40 无新增主线待修；新批 R1/R2 无新增待修；新路径 `规划清单/Man语言-待修清单.md`（修复 AI 维护）。
- **当前工作树**：主线 R2 已提交（`58b0e8b` + 状态提交）；修复 AI 新窗口 348+ WIP 观察中，不碰。
- **边界**：**Gate-L 未过、无发布**；P0 = GAP-03/07/25；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R3/40**——① **GAP-03 继续**：`*r` 通过引用移动 / 闭包捕获 owned / `Box` 字段部分移动 / binding 按 arm 结束 Drop；② **GAP-25**：`-O1/-O3` 差分（10 路）、H2 随机常驻/扩量、parser 等价性、真实负载基准（GAP-13）；③ **GAP-07 第七刀**：`user_slice_addr`、`cap_revoke_all(domain)`、validate/页表最小设计评估；④ **GL-11c 剩余**（HashMap 其他键值/`Entry`/`for`/`try_reserve`/`shrink_to_fit`；`Box` 剩余；std/async/TLS/threads）；⑤ GL-11a/b、GL-11d/11f–k、GL-08/09/10、手册/dogfood/契约。按台账 `docs/l9.5/mainline-40-rounds-2026-12-20.md` 路线图推进；**Gate-L 未过前不得宣称完成/发布**。
- **修复 AI**：新窗口 342–381 继续待修清单；只修支线，不碰主线 core。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”；OQ-U-10 已裁决并 R34 实现（19 §4.12）；GAP-07 其余项仍 P0。
- **注意**：同一时间只一个全量门；修复 AI 快速提交按 **P-51**（门开跑快照；窗内 Cargo 提交 → touch 后定向复跑；如实记账——R2 窗内 346/347 仅 tests/dap.rs → 定向 dap 98/98）；**P-48**（mtime 假 fresh）；**P-52**（Cap 句柄/revoke/unsafe fn/QEMU `BL`）；**P-53**（差分模板/生成式/报告字段/别宣称 H2 随机常驻）；**P-54**（HashMap 偏移/缺键 get/`remove` bool/加 TyData 变体同步）；**P-55**（用户拷贝 `-1→0` 映射/`-1` 只算术 EFAULT/host 别碰未映射地址/`unsafe` 是语句/usize 显 u64/audit 加 checked）；**P-56**（HashMap 第二刀：容量判据/2^60 守卫/`%j` phi/`&HashMap` 要 `*m`/`E-UNUSED-RESULT` 只拦非尾/keys 绑定 `let` 才 Drop）；**P-57**（`CONFORMANCE_INVENTORY` 求和：`diff_opt_levels` 只印一次；标签 `match`；`.ps1` 保留 BOM；CI 工件实跑为准）；**P-58**（GAP-03 R1：`EnumPayload` owned 在 move_check 标移走；同地点多次拆取放行；隐藏 `unbound`/`unbound_enum` 不能叫 `tmp`；`Rvalue::Use` 收 `Place`；`--emit-mir` 不打印局部名；PowerShell 函数别叫 `R`；arm body 仅单表达式）；**P-59**（R2：范围校验含 `base ≤ LIMIT` 与 `addr ≥ base`；`out` 是 `&mut T` 操作数；零大小元素拒；`unsafe` 块尾不报 E-UNUSED-RESULT；usize 显 u64；审计计入 `user_copy_sites`）；**先全仓 `cargo fmt --check` 再开 gate**；precheck 清单见 HANDOFF §4（含 `user_rw_checked`）。

## 三、本轮（新批 R2）新增/改动文件

- 代码：`crates/l-hir/src/{hir,resolve,check}.rs`；`crates/l-mir/src/{mir,lower,print,verify,dce}.rs`；`crates/l-borrow/src/{check,move_check}.rs`；`crates/lanc/src/audit.rs`；`crates/l-codegen-llvm/src/emit.rs`。
- 测试：`crates/lanc/tests/user_rw_checked.rs`（新，2 项）。
- 文档：`docs/l9.5/gap-07-user-rw-checked-2026-12-20.md`（新）、22 GAP-07、17、三环、03 BI-09、10 §3.6.3、手册、21 §292、`KNOWN_PITFALLS` P-59、台账、`HANDOFF.md`、`status/manifest.json`、交接。
- 上轮（R1）：`crates/l-borrow/src/{move_check}.rs`、`crates/l-mir/src/lower.rs`、`crates/lanc/tests/enum_drop.rs`、`gap-03-enum-match-move-2026-12-20.md`、新台账、P-58。
