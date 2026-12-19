# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-60，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-19 主线 40 轮 · R27/40（P0 GAP-07 `UserPtr<T>`/`UserSlice<T>` 类型层第一刀——内核侧用户地址句柄）完成**：提交 **`a655dc8`**（+状态提交）；官方门 **1449 / 523.1s / 门后孤儿 0**（第一次门 1447 期间修复 AI 292 落盘 → 在其上复跑第二次门，`a655dc8`+292，门期间无其他提交）；R1–R26、273–292 系列 CI 均 success（R26 `1433057` ci `50478148471`/release `50478148466`；291 `5515ee9` ci/release success；292 `7acaf0e` ci `50479716196`/release `50479716217`；R27 CI pending）；**诊断码 100** 不变；测试 **1447**（R26 1444 + `user_ptr` 3）；下一轮 R28（GAP-07 第二刀 `user_copy_in`/`user_copy_out`/校验或 Cap 撤销/派生 OQ；或 GAP-25；或 GL-11c 剩余 HashMap/async/TLS；或 GL-11a 剩余；或 GAP-03 剩余）自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像；已列入 `workspace/restore/workspace-manifest.json` 检查）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `规划清单\Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R27/40 完成**；自动下一轮 = **R28/40**（GAP-07 第二刀 / GAP-25 / GL-11c 剩余 / GL-11a 剩余 / GAP-03 剩余）。
  - **R27：P0 GAP-07 `UserPtr<T>`/`UserSlice<T>` 类型层第一刀**（R26 完成 GL-11c `Box<T>` 收尾后按优先级转 P0 GAP-07/GL-04d；R27 前 10 章 §3.6.3 规划了 `UserPtr`/`UserSlice`，03 BI-09 标 🟡 目标形态，`l-types`/`l-hir` 里搜不到）。改动面：`l-types`（`TyData::UserPtr`/`UserSlice`；`TyKind::UserPtr`/`UserSlice`（`ALL` 27→29）；layout `{ptr}`/`{ptr,len}`；is_copy true、needs_drop false、send_sync false；field_offset UserSlice `.len`；`user_ptr_ty`/`user_slice_ty`；matrix 29 行/layout 测试）；`l-hir`（resolve 泛型 `UserPtr`/`UserSlice` 各 1 参 + `user_ptr_from`/`user_ptr_addr`/`user_slice_from` → `Callee::{...}`；check 3 臂 + Unary Deref 拒 + Field（UserSlice `.len`、UserPtr 拒）+ display_type）；`l-mir`（`Rvalue::{UserPtrFrom,UserPtrAddr,UserSliceFrom}`；lower 3 臂 + Field slice_ty 含 UserSlice；print；verify；dce）；`l-borrow`（collect_operands/collect_refs；move_check 读操作数）；`l-codegen-llvm`（ty：`ptr`/`{ i8*, i64 }`；is_aggregate；emit `inttoptr`/`ptrtoint`/`insertvalue`）；无新诊断码（100）/关键字/EBNF（65）/样本；BI-09 文案扩展（条数仍 29）；无 std crate。
    - **语义**：`UserPtr<T>`（{ptr}）/`UserSlice<T>`（{ptr,len}）为 **Copy、无析构、非 Send/非 Sync**（同裸指针）的用户地址句柄；`user_ptr_from(addr)`（`T` 由期望类型推断，缺上下文 `E-INFER-AMBIGUOUS`）/`user_ptr_addr(p) -> usize`（非 `UserPtr<T>` → `E-TYPE-MISMATCH`）/`user_slice_from(addr, len)`（`T` 由期望类型推断；arity 2）；`UserSlice` 只有 `.len` 内建字段（写 `.len` → `E-NOT-A-PLACE`；其他字段 `E-UNSUPPORTED`「切片没有字段…」）。
    - **不能直接使用**：`*p`（读/写）→ `E-UNSUPPORTED`「`UserPtr`/`UserSlice` 不能直接解引用（内核侧用户地址必须先 copy_in/validate 或建立页表映射；GAP-07 后续轮）」；`p[i]`/`s[i]` → `E-TYPE-MISMATCH`「只有数组、切片和 `Vec` 能下标访问」；`p.foo` → `E-UNSUPPORTED`「`UserPtr<T>` 没有字段；用户地址不能直接取字段」；`for x in s` → `E-UNSUPPORTED`；**不能隐式转换**（`UserPtr` 当 `*const T`/`usize`、`usize`/`&[u8]` 当句柄、元素不匹配全 `E-TYPE-MISMATCH`；`p as usize` → `E-CAST-INVALID`）；`Box<UserPtr<T>>` → `E-UNSUPPORTED`。
    - **Copy/无分配**：`let q=p; user_ptr_addr(p)` 两者可用；结构体字段 `Req{buf:UserPtr<u8>, len:usize}`/传参/返回按 Copy；`#[no_alloc]`/ISR 下纯地址转换允许（不记分配、dce 纯计算）。
    - **仍不做（GAP-07 剩余）**：`copy_in`/`copy_out`/`validate`、范围校验、页表隔离/CR3/独立地址空间、`read_checked`/`write_checked`、**Cap 撤销/派生**/epoch/`E-CAP-REVOKED`、MMIO 解映射、在途 DMA、跨包域检查/链接分节、syscall 边界自动转换、`user_slice_addr`、32 位目标。
  - **测试**：新 `crates/lanc/tests/user_ptr.rs` **3 项**（3.17s）：`user_ptr_construct_addr_len_copy_and_roundtrip`（正向 9 组、`--check`+`--run` 0：`user_ptr_from(4096)`→`user_ptr_addr` 往返；Copy；传参/返回；`user_slice_from(addr,16)`+`.len`；UserSlice Copy；空地址/零长度；结构体字段 `Req`+传参 `req_addr`；`#[no_alloc]` 纯转换 `addr_roundtrip`）；`user_ptr_deref_index_and_type_rules`（16 负例）；`user_ptr_does_not_implicitly_convert`（5 负例）；`user_ptr` **3/3**；`l-types` 全过（matrix 29 行）；`box_heap` 5/5；tests 1444→**1447**（+292 dap 2 = **1449**）；precheck 282.4s：`l-frontend` 66、`l-types` 50、`l-hir`+`l-borrow` 143、`clippy` 0、`checks` 364 + `nll` 2 + `nll_driver` 3 + `borrow_soundness` 42 + `box_heap` 5 + `user_ptr` 3 + 18 系 57 = 476/1 ignored → **735/1 ignored**（54 行）；第一次官方门（`78b59cd`+R27）exit 0 / 1447 / 6 ignored / 115 行 / 633.8s，但门期间修复 AI 292 `7acaf0e`（dap.rs+tests/dap.rs，dap 57→59）落盘 → 在其上复跑官方门（第二次 19:12–19:23，`a655dc8`+292）：**exit 0 / 1449 passed / 0 failed / 6 ignored / 115 行 / 523.1s / `QUALITY GATE PASSED` / 门后孤儿 0**（门期间无其他提交、代码/测试树一致；1449 = 1447 + 292 dap 2）；提交 `a655dc8`（+状态提交）；R27 CI 推送后触发（pending）。
  - **GAP-07 / GL-04d 现状（R27 后）**：🟡（R27 类型层第一刀：`UserPtr`/`UserSlice` 可构造/取地址/取长度/Copy/字段；不能解引用/索引/取字段/遍历/隐式转换；`Box<UserPtr>` 拒；`#[no_alloc]` 纯转换允许）；**仍缺** copy_in/out/校验/页表隔离/范围校验/Cap 撤销/派生/MMIO 解映射/在途 DMA/跨包域/syscall 边界/`read_checked`/32 位目标（证据 `gap-07-userptr-2026-12-19.md`、21 §277、P-43、03 BI-09、10 章 §3.6.3）。
  - **GL-11c / GAP-30 现状（R26 后）**：🟡（`Box` 可装 owned 类型；`box_new`/`Box::new`/`box_take`；`*b` 读写；`&*b`/`&mut *b`；`b.field`（Copy 字段）；元素 drop glue + 外壳 free；struct 字段/数组/参数/返回；`#[no_alloc]`/ISR 计分配）；**仍缺** `box_set`/非 Copy `*b=`、`Box<dyn Trait>`、模式解构、`HashMap`、完整 std、async/事件循环、TLS/threads、core/alloc/std crate（证据 `gl-11c-box-2026-12-19.md`、`gl-11c-box-owned-2026-12-19.md`、21 §275/§276、P-41/P-42）。
  - **GL-11b/GAP-29 现状（R24 后）**：🟡 主体可用（NLL 第一刀 + 驱动风格回归/引用绑定重赋值）；仍缺返回借用传播、Index·Deref 精确路径、真实内核/硬件跑测、GL-11d。
  - **GL-11a/GAP-28 现状（R22 后未变）**：const 读取/运算/浮点/`as`/静态聚合/枚举/数组长度/断言/布局内建/寄存器布局/内建泛型长度；`const fn` 最小+循环/赋值+有界递归+数组下标读/数组 for-each+结构体字段读+`match` 表达式；**仍缺**位域（OQ-U-05）、const 泛型（OQ-U-06，依赖 GL-04b）、`const fn` 长度位置、字符串/非零指针静态初值、枚举 `==`、`const fn` `unsafe`。
  - **P0 GAP-03 现状（R18 后未变）**：R14–R18 已落字段级/部分 move、for-each 所有权、`Shared<T>` 纯数据枚举、纯数据元素复制、`vec_retain`；OQ-U-07/08/09 未决；仍 🟡。
  - 门/孤儿：**第二次官方门 exit 0 / 1449 passed / 0 failed / 6 ignored / 115 行 / 523.1s / `QUALITY GATE PASSED` / 门后孤儿 0**（第一次门 1447 期间 292 落盘 → 复跑）；提交：**`a655dc8`**（19 文件 +690/−7；+状态提交）；CI 推送后触发（pending；R28 回填）。**Gate-L 未过、无发布**；P0 = GAP-03/07/25。
- **修复支线（均已提交，main）**：273–291 已提交（…290 `a3ed0f0`/290b `2bdfb9b`/290c `75597f4`/290 收尾 `4f36bfb`；291 `5515ee9` DAP next-at-call + pause 边界测试，dap 53→57）；292 WIP 观察中，不碰。Lead 另有 ED-54..ED-60 等文档提交。
- **待修清单**：277 条已由 281 核对删除；287–291 回填；R27 无新增待修项；新路径 `规划清单/Man语言-待修清单.md`。
- **当前工作树**：主线 R27 已提交（`a655dc8` + 状态提交）；修复 AI 293 WIP 与 Lead 文档 WIP 观察中，不碰。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28/29/30/07 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R28/40**——**GAP-07 第二刀**（`user_copy_in`/`user_copy_out` 显式安全 copy 原语 + `#[no_alloc]`/审计记账；或范围校验/`validate`；或 Cap 撤销/派生 OQ + 最小可验证 `E-CAP-REVOKED`/epoch）；或 **GAP-25**（conformance 错编译/H2 stdout 差分/CI 证据）；或 **GL-11c 剩余**（HashMap 评估/第一刀、async/事件循环、TLS/threads）；或 GL-11a 剩余（字符串静态初值/长度位置/位域 OQ-U-05/const 泛型 OQ-U-06）；或 GAP-03 剩余；之后 P0 GAP-07 → GAP-25 → GL-11c → GL-11d/GL-11f–k → GL-08/09/10/手册/契约；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单；只修支线，不碰主线 core；291 已提交（`5515ee9`）。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）；precheck 清单要含 `checks`/`nll`/`nll_driver`/`borrow_soundness`/`box_heap`/`user_ptr`/`l-types`；`dap` 由门覆盖（并发时可能抖动，单独复跑确认）。

## 三、本轮（主线 R27）新增/改动文件

- 代码：`crates/l-types/src/lib.rs`、`crates/l-types/tests/{layout,matrix}.rs`；`crates/l-hir/src/{hir,resolve,check}.rs`；`crates/l-mir/src/{mir,lower,print,verify,dce}.rs`；`crates/l-borrow/src/{check,move_check}.rs`；`crates/l-codegen-llvm/src/{ty,emit}.rs`。
- 测试：新 `crates/lanc/tests/user_ptr.rs`（3 项）。
- 文档：`docs/l9.5/gap-07-userptr-2026-12-19.md`（新）、03 BI-09、06 类型表、10 章 §3.6.3/状态/P1-10-7、17 GL-04d/进度、22 GAP-07、三环 GL-04d/GL-11g、手册类型表、21 §277、`KNOWN_PITFALLS` P-43；台账、`HANDOFF.md`、`status/manifest.json`、交接。
