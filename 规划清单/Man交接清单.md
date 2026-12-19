# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-60，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-19 主线 40 轮 · R28/40（P0 GAP-07 `user_copy_in`/`user_copy_out` 显式安全拷贝边界——内核缓冲 ↔ 用户内存）完成**：提交 **`3cd7a51`**（+状态提交）；官方门 **1453 / 442.7s / 门后孤儿 0**；R1–R27、273–293 系列 CI 均 success（R27 `16c4a41` ci `50481410295`/release `50481410276`；291 `5515ee9`/292 `7acaf0e` ci/release success；293 `67d21a2` ci `50481732605` success/release `50481732524` in_progress；`742752d` ci `50481948123` success；R28 CI pending）；**诊断码 100** 不变；测试 **1453**（R27 1449 + `user_copy` 2 + 修复 AI 293 dap 2）；下一轮 R29（GAP-07 第三刀 `user_validate`/范围校验或 Cap 撤销/派生 OQ；或 GAP-25；或 GL-11c 剩余 HashMap/async/TLS；或 GL-11a 剩余；或 GAP-03 剩余）自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像；已列入 `workspace/restore/workspace-manifest.json` 检查）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `规划清单\Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R28/40 完成**；自动下一轮 = **R29/40**（GAP-07 第三刀 / GAP-25 / GL-11c 剩余 / GL-11a 剩余 / GAP-03 剩余）。
  - **R28：P0 GAP-07 `user_copy_in`/`user_copy_out` 显式安全拷贝边界**（R27 类型层第一刀后内核仍无合法方式搬用户数据；R28 补显式安全拷贝边界）。改动面：`l-hir`（`Callee::{UserCopyIn,UserCopyOut}`；resolve；check 两臂（unsafe 检查 `E-UNSAFE-REQUIRED` + 元素判据 `user_copy_elem_ok` + 期望类型/`coerce_ref_array_to_slice` + usize 结果））；`l-mir`（`Rvalue::{UserCopyIn,UserCopyOut}{dst,src,elem,ret}`；lower `elem` 从 `UserSlice<T>` 取；print；verify；dce mark 两操作数 + `is_pure=false`）；`l-borrow`（collect_operands/collect_refs/move_check 读）；`l-codegen-llvm`（`uses_user_copy` 按需发 `@__man_user_copy(ptr dst, ptr src, i64 ulen, i64 klen, i64 esz) -> i64`：`n=min(ulen,klen)`、`bytes=n*esz`、逐字节 `load/store i8`、返回 n；`emit_rvalue` 两端 `extractvalue { i8*, i64 }` 取 ptr/len 再 call）；无新诊断码（100）/关键字/EBNF（65）/样本；BI-09 扩展（条数仍 29）；无 std crate。
    - **语义**：`user_copy_in(buf: &mut [T], s: UserSlice<T>) -> usize`（用户内存 → 内核缓冲）、`user_copy_out(s: UserSlice<T>, src: &[T]) -> usize`（内核缓冲 → 用户内存）；缓冲数组自动切片 `user_copy_in(&mut buf, s)`（`&mut [T; N]`→`&mut [T]`）/`user_copy_out(s, &src)`（`&[T; N]`→`&[T]`）。
    - **元素判据** `user_copy_elem_ok` = 可复制纯数据（标量/Unit/数组/元组/纯数据 struct·enum 递归）；拒 `String`/`Vec`/`Box`/`UserPtr`/`UserSlice`/引用/裸指针/函数指针/切片/`str`/`Format`/闭包/`dyn`/`Cap`/`Shared`/`Atomic`/`Volatile`/`Mmio`/`CriticalSection` → `E-UNSUPPORTED`「元素只支持可复制纯数据（不含 String/Vec/Box/UserPtr/引用/指针/函数指针/令牌）」。
    - **运行期长度夹取**：`n = min(用户 len, 内核 len)`（`icmp ult` + `select`）；只拷 `n * size_of::<T>()` 字节（逐字节，按元素 stride）；返回 n（usize）。用户短 → 只拷用户长度；缓冲短 → 只拷缓冲长度（内核缓冲不越界）；用户 len 超出真实用户内存仍属 `unsafe` 调用方责任。
    - **必须 `unsafe`**：不在 `unsafe` 块 → `E-UNSAFE-REQUIRED`「`user_copy_in` 必须在 `unsafe` 块内调用（当前没有页表/故障处理校验，用户地址合法性未验证；GAP-07 后续轮补 validate）」（out 同；help 写 `unsafe { let n = user_copy_in(&mut buf, s) }`）；**当前无 validate/页表/故障/范围校验，坏地址仍 UB**；`#[no_alloc]`/ISR 允许（纯拷贝不分配；`dce` 有副作用不可删）。
    - **类型/arity**：in 第二参非 `UserSlice<T>` → `E-TYPE-MISMATCH`「第二个参数必须是 `UserSlice<T>`」；in 缓冲非 `&mut [T]`（传值/不可变/元素不一致）→「缓冲区需要 `&mut [T]`，却得到 …」；out 首参非 `UserSlice<T>`；out 源非 `&[T]` →「源需要 `&[T]`，却得到 …」；结果必须 usize；arity → `E-CALL-ARITY`。
    - **借用/move**：两端按读、不产生借用、不 move；写内核缓冲经普通 `&mut buf` 借用（与既有 `&mut` 冲突规则一致）。
    - **仍不做（GAP-07 剩余）**：`validate`/用户地址范围校验（`addr+len` 溢出/上限/映射）、页表隔离/CR3/独立地址空间、故障处理（坏地址仍 UB）、Copy-on-write/在途 DMA、**Cap 撤销/派生**/epoch/`E-CAP-REVOKED`、MMIO 解映射、跨包域检查/链接分节、syscall 边界自动转换、`read_checked/write_checked`、`user_slice_addr`、32 位目标、重叠检测。
  - **测试**：新 `crates/lanc/tests/user_copy.rs` **2 项**（5.58s）：`user_copy_in_out_roundtrip_and_clamp`（正向 8 组、`--check`+`--run` 0：i64 往返；用户 2/缓冲 4 夹到 2；内核 3/用户 2 夹到 2；`Pair` stride 16 往返；u8 用户 5/缓冲 4 夹到 4；`#[no_alloc]` 纯拷贝）；`user_copy_requires_unsafe_and_type_rules`（13 负例）；`user_copy` **2/2**；`user_ptr` 3/3、`box_heap` 5/5 回归；tests 1449→**1451**（+修复 AI 293 dap 2 = **1453**）；precheck 315.7s：`l-frontend` 66、`l-types` 50、`l-hir`+`l-borrow` 143、`clippy` 0、`checks` 364 + `nll` 2 + `nll_driver` 3 + `borrow_soundness` 42 + `box_heap` 5 + `user_ptr` 3 + `user_copy` 2 + 18 系 57 = 478/1 ignored → **737/1 ignored**（55 行）；官方门 **exit 0 / 1453 passed / 0 failed / 6 ignored / 116 行 / 442.7s / `QUALITY GATE PASSED` / 门后孤儿 0**（`742752d`+R28+293；门期间无其他提交、代码/测试树一致；1453 = 1451 + 293 dap 2）；提交 `3cd7a51`（+状态提交）；R28 CI 推送后触发（pending）。
  - **GAP-07 / GL-04d 现状（R28 后）**：🟡（R27 类型层 + R28 拷贝边界：`UserPtr`/`UserSlice` 可构造/取地址/`.len`/Copy；`user_copy_in/out` 显式安全拷贝——`min` 夹取、纯数据元素、必须 `unsafe`；`*p`/索引/字段/遍历/隐式转换仍全拒）；**仍缺** validate/范围校验/页表/故障处理/Cap 撤销/派生/MMIO 解映射/在途 DMA/跨包域/syscall 边界/`read_checked`/32 位目标/重叠检测（证据 `gap-07-userptr-2026-12-19.md`、`gap-07-user-copy-2026-12-19.md`、21 §277/§278、P-43/P-44、03 BI-09、10 章 §3.6.3）。
  - **GL-11c / GAP-30 现状（R26 后）**：🟡（`Box` 可装 owned 类型；`box_new`/`Box::new`/`box_take`；`*b` 读写；`&*b`/`&mut *b`；`b.field`（Copy 字段）；元素 drop glue + 外壳 free；struct 字段/数组/参数/返回；`#[no_alloc]`/ISR 计分配）；**仍缺** `box_set`/非 Copy `*b=`、`Box<dyn Trait>`、模式解构、`HashMap`、完整 std、async/事件循环、TLS/threads、core/alloc/std crate。
  - **GL-11b/GAP-29 现状（R24 后）**：🟡 主体可用（NLL 第一刀 + 驱动风格回归/引用绑定重赋值）；仍缺返回借用传播、Index·Deref 精确路径、真实内核/硬件跑测、GL-11d。
  - **GL-11a/GAP-28 现状（R22 后未变）**：const 读取/运算/浮点/`as`/静态聚合/枚举/数组长度/断言/布局内建/寄存器布局/内建泛型长度；`const fn` 最小+循环/赋值+有界递归+数组下标读/数组 for-each+结构体字段读+`match` 表达式；**仍缺**位域（OQ-U-05）、const 泛型（OQ-U-06，依赖 GL-04b）、`const fn` 长度位置、字符串/非零指针静态初值、枚举 `==`、`const fn` `unsafe`。
  - **P0 GAP-03 现状（R18 后未变）**：R14–R18 已落字段级/部分 move、for-each 所有权、`Shared<T>` 纯数据枚举、纯数据元素复制、`vec_retain`；OQ-U-07/08/09 未决；仍 🟡。
  - 门/孤儿：**官方门 exit 0 / 1453 passed / 0 failed / 6 ignored / 116 行 / 442.7s / `QUALITY GATE PASSED` / 门后孤儿 0**；提交：**`3cd7a51`**（15 文件 +666；+状态提交）；CI 推送后触发（pending；R29 回填）。**Gate-L 未过、无发布**；P0 = GAP-03/07/25。
- **修复支线（均已提交，main）**：273–293 已提交（…291 `5515ee9`+回填 `78b59cd`；292 `7acaf0e` DAP 多帧栈回溯 + 调用者帧，dap 57→59 + 回填 `04df285`；293 `67d21a2` DAP stepOut 返回地址 PE 展开，dap 59→61；Lead 复核 `742752d`）；294 WIP 观察中，不碰。Lead 另有 ED-54..ED-60 等文档提交。
- **待修清单**：277 条已由 281 核对删除；287–293 回填；R28 无新增待修项；新路径 `规划清单/Man语言-待修清单.md`。
- **当前工作树**：主线 R28 已提交（`3cd7a51` + 状态提交）；修复 AI 294 WIP 与 Lead 文档 WIP 观察中，不碰；未跟踪缓存 `dist/linux/__pycache__/` 非本主线文件，未提交/未删。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28/29/30/07 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R29/40**——**GAP-07 第三刀**（`user_validate`/范围校验：地址算术溢出 + 上限/对齐，纯算术先做；或 **Cap 撤销/派生 OQ + 最小可验证** `E-CAP-REVOKED`/epoch/`cap_derive`）；或 **GAP-25**（conformance 错编译/H2 stdout 差分/CI 证据）；或 **GL-11c 剩余**（HashMap 评估/第一刀、async/事件循环、TLS/threads）；或 GL-11a 剩余（字符串静态初值/长度位置/位域 OQ-U-05/const 泛型 OQ-U-06）；或 GAP-03 剩余；之后 P0 GAP-07 → GAP-25 → GL-11c → GL-11d/GL-11f–k → GL-08/09/10/手册/契约；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单；只修支线，不碰主线 core；293 已提交（`67d21a2`）。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）；precheck 清单要含 `checks`/`nll`/`nll_driver`/`borrow_soundness`/`box_heap`/`user_ptr`/`user_copy`/`l-types`；`dap` 由门覆盖（并发时可能抖动，单独复跑确认）。

## 三、本轮（主线 R28）新增/改动文件

- 代码：`crates/l-hir/src/{hir,resolve,check}.rs`；`crates/l-mir/src/{mir,lower,print,verify,dce}.rs`；`crates/l-borrow/src/{check,move_check}.rs`；`crates/l-codegen-llvm/src/emit.rs`。
- 测试：新 `crates/lanc/tests/user_copy.rs`（2 项）。
- 文档：`docs/l9.5/gap-07-user-copy-2026-12-19.md`（新）、03 BI-09、10 章 §3.6.3/状态、17 GL-04d/进度、22 GAP-07、三环 GL-04d/GL-11g、手册类型表、21 §278、`KNOWN_PITFALLS` P-44；台账、`HANDOFF.md`、`status/manifest.json`、交接。
