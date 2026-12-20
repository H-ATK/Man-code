# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-60，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-20 主线新一批 40 轮 · R1/40 完成（GAP-03 细化第一刀：owned enum `match` 静态 move 追踪 + 未绑定 owned 载荷析构；修 double-free）**：提交 **`f65c10a`**（+状态提交）；官方门 **exit 0 / 1523 passed / 0 failed / 6 ignored / 123 行 / 511.7s / 门后孤儿 0**（开跑 `ba507ca`（修复 AI 342 证据：DAP `supportsExceptionInfoRequest=true`，dap 92→93）+ R1；门末 HEAD 仍 `ba507ca` → 门期间无其他提交）；precheck 223.8s（47 行/770 passed/0 failed/1 ignored；clippy 7 crate 0；fmt 全仓 0）；测试 **1523**（= 基线 1521 + R1 `enum_drop` 1 + 342 `dap` 1）；诊断码 **100**；CI：R1 推送后触发 pending（R2 回填）；**Gate-L 未过、无发布**（P0 = GAP-03/07/25 仍 🟡）；R2 自动开始（候选：GAP-03 `*r` 移动/闭包捕获 owned/`Box` 字段部分移动；或 GAP-07 第六刀 `read_checked`/`write_checked`；或 GAP-25 `-O1/-O3` 差分）。新批台账：`docs/l9.5/mainline-40-rounds-2026-12-20.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；主线把“需要修”的功能写进待修清单原位置（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线新一批 40 轮（用户 2026-12-20 08:14：“继续。每轮结束后自动下一轮。直接开40轮”）**：**R1/40 完成**；自动下一轮 = **R2/40**。上批 R1–R40 已收口（`mainline-40-rounds-2026-12-19.md` + `mainline-40-rounds-final-audit-2026-12-20.md`）；修复 AI goal 40/40 已收口（341=199/200；最终门 1521），**新窗口 342–381 已启动**（342 `4cc8e73` DAP 能力位 + `ba507ca` 证据；不碰）。
  - **R1：GAP-03 细化第一刀——owned enum `match` 的静态 move 追踪（修 double-free）+ 未绑定 owned 载荷析构**。改动面：`crates/l-borrow/src/move_check.rs`、`crates/l-mir/src/lower.rs`、`crates/lanc/tests/enum_drop.rs`；证据 `docs/l9.5/gap-03-enum-match-move-2026-12-20.md`、21 §291、22 GAP-03、17、三环、P-58。
    - **旧代码实测 P0**：`match m { Msg::Text(s) => ... }` 后 `drop(m)`/再 `match m`/`take(m)` → `--check` 0、`--run` **exit 116**（双 free；lowering 的 moved 只抑制自动 Drop，move_check 对 `EnumPayload` 不标移走）。
    - **修**：`move_check` `EnumPayload` owned 字段 → `mark_place_moved`（同地点精确同路径已移走 → 放行多次拆取；Copy 载荷不标）→ `drop(m)`=`E-DOUBLE-DROP`、复用/再匹配/传参=`E-USE-AFTER-MOVE`、`match h.p {...}; drop(h)`=`E-USE-AFTER-MOVE`；`lower_match` 消费判定 `consuming = enum.needs_drop && (arms_bind_owned || scrutinee_is_temp)`：未绑定 owned 字段→隐藏 `unbound`、wildcard 兜底→隐藏 `unbound_enum`（整 enum 移入）、temp scrutinee 一律消费；非消费（`Text(_)`/Copy 绑定）语义不变；纯数据 enum 不变。MIR/IR 证据：隐藏 `payload` 拆取、`_N=_M`、`drop(_N)`、`@__man_drop_*`/`free`。
    - **测试**：`enum_drop.rs` 2→**3** 项 `owned_match_moves_scrutinee_and_drops_unbound_payloads`（正例 9 场景 run 0 + MIR/IR 证据 + 5 负例：E-DOUBLE-DROP×2、E-USE-AFTER-MOVE×3）；旧探针 p1/p2 run=116 → 修复后 check=1。
    - **边界**：无按 arm 路径敏感 move（并集保守）；binding 仍函数末 Drop；arm body 语法仅单表达式（`return`/`break`/`if` 块不可作 arm body；提前退出不可达；隐藏局部随函数返回/外层作用域 Drop）；`match` 按引用绑定仍不支持；`*r` 移动、闭包捕获 owned、`Box` 字段部分移动、线程/锁/SMP/litmus 仍缺；**GAP-03 仍 🟡**。
  - **测试/门**：基线 1521（修复 AI 341 最终门：cargo 1519 + 2 显式 ignored）→ **1523**（+R1 `enum_drop` 1 + 342 `dap` 1；cargo workspace 1521 + 2 显式 ignored）；precheck 223.8s（crates/bin/lanc 全过；47 行/770 passed/0 failed/1 ignored；clippy 7 crate 0；fmt 0）；**官方门 08:23:21–08:31:53**（开跑 `ba507ca`（342 证据）+ R1；门末 HEAD 仍 `ba507ca`）：**exit 0 / 1523 passed / 0 failed / 6 ignored / 123 行 / 511.7s / QUALITY GATE PASSED / 门后孤儿 0**；conformance 14/14；fmt/clippy 0、Linux musl 过、QEMU boot smoke + H1 fuzz 过；**无 P-51 窗内落盘**（开跑即含 342）。
  - **GAP-03 / GL-09**：🟡（R30 移动即写、R31 enum needs_drop/move/drop、**新批 R1 owned match 静态 move + 未绑定载荷析构**）；**仍缺** `*r` 移动、闭包捕获 owned、`Box` 字段部分移动、按 arm Drop/多 owned 细化、R14–R18 既有项、OQ-U-07/08/09、线程/锁/SMP/litmus。
  - **GAP-07 / GL-04d**：🟡（R27 类型层 + R28 拷贝边界 + R29 范围算术/fail-closed + R32 审计账本 + R34 Cap 生命周期 + R37 EFAULT 可区分）；**仍缺** 页表/CR3/映射权限、`validate`/硬件 EFAULT/故障处理、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/任务重启、跨包域/链接分节、syscall 边界、`read_checked`/`write_checked`/`user_slice_addr`、32 位/重叠、`cap_revoke_all(domain)`。
  - **GAP-25 / GL-11j**：🟡（R33/R35/R39；差分 12/8/6 均 `-O0/-O2/-Os` 六路、`h2_diff_opt_levels=3`、CI 工件实跑通过（6 个 `conformance-report-windows`）；正例 108×5/负例 118/226 组；QEMU 6；Linux/ELF 可复现+smoke）；**仍缺** H2 全量随机常驻、`-O1/-O3` 差分、独立评审、真机、Linux 宿主原生全量、parser 完整等价性、真实负载基准（GAP-13）。
  - **GL-11c / GAP-30**：🟡（`Vec`/`String`/`Box R25-R26`/`HashMap<i64,i64>` R36+R38 12 内建）；仍缺 HashMap 其他键值/`Entry`/`for`/`try_reserve`/`shrink_to_fit`、Box 剩余、完整 std、async/TLS/threads、core/alloc/std crate。
  - **GL-11a/GAP-28、GL-11b/GAP-29、GL-11d/11f–k、GL-08/09/10**：🟡/⬜ 见三环与 22 章。
  - 门/孤儿：**门后孤儿 0**（门 exit 0 / 1523 / 0 failed / 6 ignored / 511.7s；门期间无其他提交）；提交：**`f65c10a`**（+状态提交）；CI：R1 推送后触发 pending（R2 回填）；342 由修复 AI 跟踪。**Gate-L 未过、无发布**；P0 = GAP-03/07/25。
- **修复支线（均已提交，main）**：273–341 已提交（…314 `e7a2495` 子命令 `--help/-h` 任意位置（cli 20→21）；315 `8e20dff` `lanc test --help` 断言说明（扩展既有测试）；316 `7715955` doctor/LSP 临时目录隔离 temp 根（根因修复 315 CI flaky）；317 `0261d34` pause 后 `disconnect(false)` 保活（dap 74→75）；334 exceptionInfo + 第一/二次机会；337 doctor 探针 pid 隔离；338–341 exception 步进端到端（dap 90→92）；**342 `4cc8e73` DAP 能力位 `supportsExceptionInfoRequest=true`（dap 92→93）**）；**新窗口 342–381 进行中**（343+ 观察，不碰）；Lead 另有 ED-54..ED-60 与 OQ-U-10 裁决等文档提交。
- **待修清单**：277 条已由 281 核对删除；287–341 回填；R34 发现的 doctor D11 已由 308 修复；R35–R40 无新增主线待修项；新批 R1 无新增待修；新路径 `规划清单/Man语言-待修清单.md`（修复 AI 维护）。
- **当前工作树**：主线 R1 已提交（`f65c10a` + 状态提交）；修复 AI 新窗口 342+ WIP 观察中，不碰。
- **边界**：**Gate-L 未过、无发布**；P0 = GAP-03/07/25；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R2/40**——① **GAP-03 继续**：`*r` 通过引用移动 / 闭包捕获 owned / `Box` 字段部分移动 / binding 按 arm 结束 Drop；② **GAP-07 第六刀**：`read_checked`/`write_checked`/`user_slice_addr`、`cap_revoke_all(domain)`、validate/页表最小设计评估；③ **GAP-25**：`-O1/-O3` 差分（10 路）、H2 随机常驻/扩量、parser 等价性、真实负载基准（GAP-13）；④ **GL-11c 剩余**（HashMap 其他键值/`Entry`/`for`/`try_reserve`/`shrink_to_fit`；`Box` 剩余；std/async/TLS/threads）；⑤ GL-11a/b、GL-11d/11f–k、GL-08/09/10、手册/dogfood/契约。按台账 `docs/l9.5/mainline-40-rounds-2026-12-20.md` 路线图推进；**Gate-L 未过前不得宣称完成/发布**。
- **修复 AI**：新窗口 342–381 继续待修清单；只修支线，不碰主线 core。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”；OQ-U-10 已裁决并 R34 实现（19 §4.12）；GAP-07 其余项仍 P0。
- **注意**：同一时间只一个全量门；修复 AI 快速提交按 **P-51**（门开跑快照；窗内 Cargo 提交 → touch 后定向复跑；如实记账）；**P-48**（mtime 假 fresh）；**P-52**（Cap 句柄/revoke/unsafe fn/QEMU `BL`）；**P-53**（差分模板/生成式/报告字段/别宣称 H2 随机常驻）；**P-54**（HashMap 偏移/缺键 get/`remove` bool/加 TyData 变体同步）；**P-55**（用户拷贝 `-1→0` 映射/`-1` 只算术 EFAULT/host 别碰未映射地址/`unsafe` 是语句/usize 显 u64/audit 加 checked）；**P-56**（HashMap 第二刀：容量判据/2^60 守卫/`%j` phi/`&HashMap` 要 `*m`/`E-UNUSED-RESULT` 只拦非尾/keys 绑定 `let` 才 Drop）；**P-57**（`CONFORMANCE_INVENTORY` 求和：`diff_opt_levels` 只印一次；标签 `match`；`.ps1` 保留 BOM；CI 工件实跑为准）；**P-58**（GAP-03 R1：`EnumPayload` owned 在 move_check 标移走；同地点多次拆取放行；隐藏 `unbound`/`unbound_enum` 不能叫 `tmp`；`Rvalue::Use` 收 `Place`；`--emit-mir` 不打印局部名；PowerShell 函数别叫 `R`；arm body 仅单表达式）；**先全仓 `cargo fmt --check` 再开 gate**；precheck 清单见 HANDOFF §4。

## 三、本轮（新批 R1）新增/改动文件

- 代码：`crates/l-borrow/src/move_check.rs`、`crates/l-mir/src/lower.rs`。
- 测试：`crates/lanc/tests/enum_drop.rs`（+第 3 项 `owned_match_moves_scrutinee_and_drops_unbound_payloads`）。
- 文档：`docs/l9.5/gap-03-enum-match-move-2026-12-20.md`（新）、`docs/l9.5/mainline-40-rounds-2026-12-20.md`（新台账）、22 GAP-03、17、三环、21 §291、`KNOWN_PITFALLS` P-58、`HANDOFF.md`（重写为当前）、`status/manifest.json`、交接。
