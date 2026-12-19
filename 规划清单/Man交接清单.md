# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-60，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-19 主线 40 轮 · R37/40（GAP-07 第五刀：用户内存拷贝 EFAULT 可区分——`user_copy_in_checked`/`user_copy_out_checked`，i64 状态 `-1`/计数 + 审计计入）完成**：提交 **`d4612ba`**（+状态提交）；官方门 **exit 0 / 1495 passed / 457.7s / 门后孤儿 0**（开跑 `9538a0b`（311 收尾）+R37；窗内 312 docs-only `9ce1587`/`da81cd0`，测试树一致、无需定向复跑；最终 1495）；R1–R36、273–311 系列 CI 基本 success（R36 `f45bf32`/`5af7b17`/`1a562ca` 核对/回填；311 `5f6819e` lsp 启动清扫死 PID man_lsp 目录（cli 19→20）+ 收尾 `9538a0b`；R37 核对/回填）；**诊断码 100** 不变；测试 **1495**（R36 1493 + `user_copy` 1 + 311 `cli` 1）；下一轮 R38（GAP-03 细化 / HashMap 第二刀 / Box 补齐 / GL-11a / GL-11d/11f–k / GAP-25 再下一刀 / GAP-07 第六刀）自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像；已列入 `workspace/restore/workspace-manifest.json` 检查）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `规划清单\Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R37/40 完成**；自动下一轮 = **R38/40**（GAP-03 细化 / HashMap 第二刀 / Box 补齐 / GL-11a / GL-11d/11f–k / GAP-25 再下一刀 / GAP-07 第六刀）。
  - **R37：GAP-07 第五刀——用户内存拷贝 EFAULT 可区分（`user_copy_in_checked`/`user_copy_out_checked`，i64 状态 `-1`/计数）+ 审计计入**（R28 的 `user_copy_in/out` fail-closed 0 无法区分 EFAULT 与空拷贝；R37 补算术层 EFAULT 区分；仍无页表/映射/硬件故障校验）。改动面：`l-hir/src/{hir,resolve,check}.rs`（`Callee::{UserCopyInChecked,UserCopyOutChecked}`、2 内建名、`check_user_copy_checked` + 2 臂）、`l-mir/src/{mir,lower,print}.rs`（`UserCopyIn/Out` 加 `checked: bool`；2 新 lower 臂；MIR 显示 `*_checked(..) : i64`）、`lanc/src/audit.rs`（`*_checked` 计入 `user_copy_sites`）、`l-codegen-llvm/src/emit.rs`（helper `invalid: ret i64 -1`；checked 直接返回；非 checked `icmp slt`+`select` 把 `-1→0`）；`crates/lanc/tests/user_copy.rs` 第 3 项。**无新诊断码（100）/关键字/EBNF/样本**。
    - **2 新内建**：`user_copy_in_checked(buf: &mut [T], s: UserSlice<T>) -> i64` / `user_copy_out_checked(s: UserSlice<T>, src: &[T]) -> i64`——`-1`=**算术**范围非法/空指针（空指针、`n*esz` 溢出、`addr+bytes` 回绕、`end>USER_ADDR_LIMIT`；fail-closed、**不触碰内存**）、`>=0`=实际拷贝元素数（`0`=空拷贝成功，与 EFAULT 可区分）；与 `user_copy_in/out` 同两端类型/元素判据（可复制纯数据）/必须 `unsafe`/`#[no_alloc]` 允许；返回非 unit 被丢弃 → 既有 `E-UNUSED-RESULT`。
    - **helper/旧 API 契约**：`@__man_user_copy` 算术非法改为 `ret i64 -1`；旧 `user_copy_in/out` 在 codegen 侧 `-1→0`（`icmp slt`+`select`），**保持 R28/R29 fail-closed 0 契约**；checked 直接返回。IR 证据：`ret i64 -1`+`icmp slt i64`+`select i1`+`call i64 @__man_user_copy`。
    - **审计**：`*_checked` 与 `user_copy_in/out` 同计入 `lanc audit unsafe` 的「用户拷贝」（`user_copy_sites`）；缺 `#[unsafe(reason)]` → `E-UNSAFE-REASON`。
    - **仍不做/边界**：无页表/CR3/映射权限；无硬件 EFAULT/故障处理/`validate`（`-1` 只代表**算术**非法，不是 CPU 缺页/权限故障）；TOCTOU；算术合法范围内的坏地址仍 UB；不区分具体错误码（只有 `-1`）；`read_checked`/`write_checked`/`user_slice_addr`；32 位；重叠/别名；Cap 撤销与拷贝联动。**GAP-07 仍 🟡**（其余 P0 未关）。
  - **测试**：`crates/lanc/tests/user_copy.rs` 第 3 项 **`user_copy_checked_distinguishes_efault_from_empty`**（2→**3 项**，1.67s）：正向 15 断言（有效/夹取/空拷贝=0/空指针=-1 且缓冲不触碰/end>LIMIT=-1/地址过大=-1/copy_out 有效与非法/no_alloc/旧 API fail-closed 0）；IR/MIR 证据；7 负例（unsafe×2、arity、slice 类型×2、非纯数据元素 `UserSlice<UserPtr<u8>>`、结果类型 `E-TYPE-MISMATCH`「结果需要 u64」）；审计 bad/good（`用户拷贝 1`×2、`[OK]`/`[缺理由]`、`E-UNSAFE-REASON`）。回归：`user_copy` 3/3、`user_range`/`user_ptr`/`audit_cap`/`checks` 等；tests 1493→**1494**（+user_copy 1；+311 cli 1 = **1495**）；precheck 238.3s（47 行 / 761 passed / 0 failed / 1 ignored；clippy 7 crate 0；fmt 全仓 0）；**官方门/全仓 （待回填）**。
  - **GAP-03 / GL-09 现状（R31 后）**：🟡（R31 owned enum needs_drop/move/drop；R30 移动即写）；**仍缺** 多 owned 字段部分绑定泄漏细化、`*r` 移动、闭包捕获 owned、`Box` 字段部分移动、R14–R18 既有项、OQ-U-07/08/09、线程/锁/SMP/litmus。
  - **GAP-07 / GL-04d 现状（R37 后）**：🟡（R27 类型层 + R28 拷贝边界 + R29 范围算术/fail-closed + R32 审计账本 + R34 Cap 生命周期“最小但完整”（OQ-U-10）+ **R37 EFAULT 可区分（`*_checked` i64 `-1`/计数）**）；**仍缺** 页表/CR3/映射权限、`validate`/硬件 EFAULT/故障处理、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/设备复位/任务重启、跨包域/链接分节、syscall 边界、`read_checked`/`write_checked`/`user_slice_addr`、32 位/重叠检测、`cap_revoke_all(domain)`。
  - **GAP-25 现状（R35 后）**：🟡（退出码差分 12 例 + stdout 差分 8 例 + H2 生成式差分常驻 6 seeds；报告 `h2_diff_exit_cases=12`/`h2_generated_diff_cases=6`；108 正/118 负、226 组、65 规则/38 样本、QEMU 6、归档 10；仍缺 H2 全量随机常驻、`-Os` 差分、证据进 CI、独立评审、真实负载基准）。
  - **GL-11c / GAP-30 现状（R36 后）**：🟡（`Vec`/`String` 已落；`Box<T>` R25/R26；**`HashMap<i64,i64>` R36 第一刀**；仍缺 HashMap 其他键值/迭代/Entry/容量 API、Box 剩余（`box_set`/非 Copy `*b=`/`Box<dyn Trait>`/模式解构）、完整 std 系统子集、async/事件循环、TLS/threads、core/alloc/std crate、host std/allocator/PlatformSpec）。
  - **GL-11b/GAP-29 现状（R24 后）**：🟡 主体可用；仍缺返回借用传播、Index·Deref 精确路径、真实内核/硬件跑测、GL-11d。
  - **GL-11a/GAP-28 现状（R22 后未变）**：仍缺位域（OQ-U-05）、const 泛型（OQ-U-06）、`const fn` 长度位置、字符串/非零指针静态初值、枚举 `==`、`const fn` `unsafe`。
  - 门/孤儿：**门后孤儿 0**（门 exit 0 / 1495 / 0 failed / 6 ignored / 457.7s；窗内 312 docs-only → 最终 HEAD `da81cd0` 测试树一致、最终 1495）；提交：**`d4612ba`**（17 文件 +522/−27；+状态提交）；CI：R11–R36、280–311 基本 success（R36 `5af7b17` ci/release success；311 `5f6819e` ci success/release in_progress；**311 收尾 `9538a0b`（docs-only）ci failure（windows Tests 步；其余 job success；日志 403；待复核）**；312 in_progress）；R37 推送后触发（pending；R38 回填）。**Gate-L 未过、无发布**；P0 = GAP-03/07/25。
- **修复支线（均已提交，main）**：273–311 已提交（…308 `44c04ae` doctor D11 pid 隔离；309 `88dde87` 子命令 `--help/-h` 统一（cli 16→17）；310 `99a1117` doctor D10 lsp 优雅收尾 + dap TempDir 重试（cli 17→19）；311 `5f6819e` lsp 启动清扫死 PID man_lsp 目录（cli 19→20）+ 收尾 `9538a0b`）；312 WIP 观察中，不碰。Lead 另有 ED-54..ED-60 与 OQ-U-10 裁决 `f7f5034` 等文档提交。
- **待修清单**：277 条已由 281 核对删除；287–311 回填；R34 发现的 doctor D11 固定目录并发竞态已由 308 修复；R35/R36/R37 无新增待修项；新路径 `规划清单/Man语言-待修清单.md`。
- **当前工作树**：主线 R37 已提交（`d4612ba` + 状态提交；最终 HEAD 含 312 docs-only `da81cd0`）；修复 AI 313 WIP 与 Lead 文档 WIP 观察中，不碰。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28/29/30/07 🟡 部分；诊断码 **100**（`E-CAP-REVOKED` 运行期码另记）。

## 二、下一步

- **主线 AI（自动下一轮）**：**R38/40**——**GAP-03 细化**（多 owned 字段/变体部分绑定泄漏）；或 **GL-11c HashMap 第二刀**（`String` 键/迭代/`Entry`/容量 API）；或 **GL-11c `Box` 补齐**（`box_set`/非 Copy `*b=`/模式解构）；或 **GL-11a 剩余**（位域/const 泛型）；或 **GL-11d/11f–k**；或 **GAP-25 再下一刀**（证据进 CI/`-Os` 差分）；或 **GAP-07 第六刀**（页表/validate 最小设计——需任务/地址空间模型，评估）；之后 P0 GAP-03/07/25 → GL-11c → GL-11d/GL-11f–k → GL-08/09/10/手册/契约；按台账推进。
- **修复 AI**：续期窗口 300–339 继续待修清单；只修支线，不碰主线 core；311 已提交（`5f6819e`+`9538a0b`）。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”；OQ-U-10 已裁决并 R34 实现（19 §4.12）；GAP-07 其余项仍 P0。
- **注意**：同一时间只一个全量门；修复 AI 快速提交按 **P-51**（门跑开跑快照；门末 `touch` 新 Cargo 提交做定向复跑；如实记账）；**P-48**（mtime 假 fresh）；**P-52**（Cap 句柄/revoke 标移走/unsafe fn 体/QEMU `BL` 前缀）；**P-53**（退出码差分模板/生成式只验四路一致/报告新字段/别宣称 H2 随机常驻）；**P-54**（HashMap `{ptr,len,cap}` 偏移 ptr@0/len@8/cap@16；缺键 get 探针要 exit(9) handler；`remove` 返回 bool 触发 E-UNUSED-RESULT；加 TyData 变体同步）；**P-55**（用户拷贝 `-1→0` 映射保旧契约；`-1` 只算术 EFAULT；host 别碰算术合法的未映射地址；`unsafe` 是语句；usize 诊断显 u64；audit 加 checked）；**先全仓 `cargo fmt --check` 再开 gate**；precheck 清单含 `checks`/`nll`/`nll_driver`/`borrow_soundness`/`move_borrow`/`enum_drop`/`audit_cap`/`cap_lifecycle`/`cap_qemu`/`hashmap`/`user_copy`/`user_ptr`/`user_range`/`box_heap`/`test_cmd`/`conformance`/`cli`/`dap`/`l-types`/`--bin lanc`。

## 三、本轮（主线 R37）新增/改动文件

- 代码：`crates/l-hir/src/{hir,resolve,check}.rs`；`crates/l-mir/src/{mir,lower,print}.rs`；`crates/lanc/src/audit.rs`；`crates/l-codegen-llvm/src/emit.rs`。
- 测试：`crates/lanc/tests/user_copy.rs`（+第 3 项 `user_copy_checked_distinguishes_efault_from_empty`）。
- 文档：`docs/l9.5/gap-07-efault-2026-12-19.md`（新）、22 GAP-07、17（GL-04d/§3.7 表）、三环（L111/L192）、03 BI-09、10 §3.6.3、手册、21 §287、`KNOWN_PITFALLS` P-55；台账、`HANDOFF.md`、`status/manifest.json`、交接。
