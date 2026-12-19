# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-60，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-19 主线 40 轮 · R25/40（GL-11c `Box<T>` 第一刀——堆上单值：分配/读写/移动/析构）完成**：提交 **`456bfa3`**（+状态提交）；官方门 **1438 / 689.3s / 门后孤儿 0**；R1–R24、273–290 系列 CI 均 success（R24 `50bd788` ci `50473886620`/release `50473886658`；290 `a3ed0f0` ci/release success；290c `75597f4` ci/release success；290b release cancelled；290 收尾 `4f36bfb` ci in_progress；R25 CI pending）；**诊断码 100** 不变；测试 **1438**；下一轮 R26（Box 收尾：非 Copy/带析构元素 + 字段自动解引用 + `box_take`/`Box::new`；或 HashMap 评估/第一刀；或 GL-11a 剩余/GAP-07/GAP-25）自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像；已列入 `workspace/restore/workspace-manifest.json` 检查）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `规划清单\Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R25/40 完成**；自动下一轮 = **R26/40**（Box 收尾 / HashMap 评估 / GL-11a 剩余 / GAP-07/GAP-25）。
  - **R25：GL-11c `Box<T>` 第一刀——堆上单值**（R24 后转 GL-11c，D88 当前 1.0 / GAP-30；R25 前 `core`/`alloc`/`std` crate 仍不存在，`Box` 只在 BI-11 列为“目标库类型”）。改动面：`l-types`（`TyData::Box(TyId)`/`TyKind::Box`（`TyKind::ALL` 26→27）/布局 `{ptr}`/needs_drop/is_copy/send-sync/`box_ty` + 矩阵/覆盖测试）；`l-hir`（resolve `Box` 1 参 + `box_new` → `Callee::BoxNew`；check `box_elem_ok`/Deref Box/`place_mutability` 写 `*b` 需 `let mut b`/display_type）；`l-mir`（`Rvalue::BoxNew{value,elem,ty}`；lower；print；verify rvalue_ty/used_locals/alloc_usage/drop_glue_allocs；dce mark/read + is_pure false；borrow collect_operands/collect_refs；move_check 读 value）；`l-codegen-llvm`（ty Box=ptr、is_aggregate false、`BoxNew`=`malloc`+`store`、drop helper Box=`free`、collect_drop_types）；无新诊断码（100）/关键字/EBNF（65）/样本；无 std crate。
    - **语义**：`box_new(x) -> Box<T>`（**新内建名 BI-29**；03/18 表 28→29）；元素判据 = **可复制纯数据**（标量/纯数据 struct/enum/数组/元组递归）；拒 `Box<String>`/`Box<Vec>`/`Box<Box>`（`E-UNSUPPORTED`「有析构/堆资源」）、拒 `Box<&T>`/`Box<*const T>`/`Box<fn>`/`Box<Cap>`（「含引用/裸指针/函数指针/切片/令牌」——`Box<&T>` 会把生命周期藏进堆里）、拒对齐 >16（malloc 只保证 16）；arity 1（`E-CALL-ARITY`）；类型不符 `E-TYPE-MISMATCH`。`*b` 读按值复制；`*b = …` 写要求 `let mut b`（否则 `E-ASSIGN-IMMUTABLE`「Box 绑定没有用 `let mut` 声明」）；`&*b`/`&mut *b` 借用事实（root=b、path `[Deref]`）与 `drop(b)`/move 冲突照旧（`无法析构 b：它正被 &b.* 借用`）；`let c=b`/传参/返回/进 struct 字段或数组都是 move（再用 `E-USE-AFTER-MOVE`；重复 drop `E-DOUBLE-DROP`）；析构 = 取堆指针 → `free`（struct 字段/`[Box<T>;N]` 由聚合 drop glue 递归）；`#[no_alloc]`/ISR：`box_new` 计分配、Box 的 Drop 计 alloc 效果 → `E-UNSUPPORTED`「不能用分配器」。
    - **第一刀不做**：`Box<String>`/`Box<Vec<T>>`/`Box<Box<T>>`（元素 drop glue + 所有权）、`Box<&T>`/`Box<*T>`/`Box<fn>`（生命周期/别名）、`b.field` 自动解引用（`p.a` 仍「这个类型没有字段」；用 `(*b).field`/`let v=*b`）、`box_take`/`unbox`/`box_set`/`Box::new`、`Box<dyn Trait>`、`Box` 的 `as`、对齐>16、`no_alloc` 专门文案、`HashMap`/完整 std/async/事件循环/TLS/threads。
  - **测试**：新 `crates/lanc/tests/box_heap.rs` **3 项**（6.09s）：`box_allocates_reads_writes_moves_and_drops`（`BOX_POSITIVE_SRC`、`--check`+`--run` 0；12 组：`box_new`+`*b` 读；`*mb=9` 写；`Box<Pair>` 复制后字段；`Box<Msg>` match；`make()->Box<i64>`；显式 drop；`Box<[i64;3]>`；`&*leaf`；`Holder` 字段；`take(c)` 传参；`[Box<i64>;2]`；`&mut *wb`）；`box_element_restrictions_are_diagnostics`（6 例 `E-UNSUPPORTED`+needle）；`box_move_borrow_and_write_rules`（11 例：use-after-move/double-drop/write-immut/borrow-then-drop/arity0/arity2/type-mismatch/field-no-autoderef/deref-non-box/`#[no_alloc]`）；`l-types` 矩阵/覆盖测试同步后全过；tests 1435→**1438**；precheck 320.8s：`l-frontend` 66、`l-types` 50、`l-hir`+`l-borrow` 143、`clippy` 0、`checks` 364 + `nll` 2 + `nll_driver` 3 + `borrow_soundness` 42 + `box_heap` 3 + 18 系 57 = 471/1 ignored → **730/1 ignored**（53 行）；官方门 **exit 0 / 1438 passed / 0 failed / 6 ignored / 114 行 / 689.3s / `QUALITY GATE PASSED` / 门后孤儿 0**（`75597f4`+R25；门中 `4f36bfb` 290 收尾文档（无 Cargo）；代码/测试树一致；1438 = 1435 + box_heap 3）；提交 `456bfa3`（+状态提交）；R25 CI 推送后触发（pending）。
  - **GL-11c / GAP-30 现状（R25 后）**：🟡 第一刀（`Box<T>` 堆上可复制纯数据单值）；**仍缺** Box 收尾（非 Copy/带析构元素 + 字段自动解引用 + `box_take`/`box_set`/`Box::new`）、`HashMap`、完整 std 系统子集、async/事件循环、TLS/threads、core/alloc/std crate（证据 `docs/l9.5/gl-11c-box-2026-12-19.md`、21 §275、P-41、03/18 BI-29）。
  - **GL-11b/GAP-29 现状（R24 后）**：🟡 主体可用（NLL 第一刀 + 驱动风格回归/引用绑定重赋值）；仍缺返回借用传播、Index·Deref 精确路径、真实内核/硬件跑测、GL-11d（证据 `gl-11b-nll-2026-12-19.md`、`gl-11b-nll-driver-2026-12-19.md`、21 §273/§274、P-39/P-40）。
  - **GL-11a/GAP-28 现状（R22 后未变）**：const 读取/运算/浮点/`as`/静态聚合/枚举/数组长度/断言/布局内建/寄存器布局/内建泛型长度；`const fn` 最小+循环/赋值+有界递归+数组下标读/数组 for-each+结构体字段读+`match` 表达式；**仍缺**位域（OQ-U-05）、const 泛型（OQ-U-06，依赖 GL-04b）、`const fn` 长度位置、字符串/非零指针静态初值、枚举 `==`、`const fn` `unsafe` → GAP-28 🟡。
  - **P0 GAP-03 现状（R18 后未变）**：R14 字段级/部分 move；R15 for-each 含所有权元素；R16 `Shared<T>` 纯数据枚举；R17 纯数据元素复制；R18 `vec_retain` 纯数据放行 + **OQ-U-07/08/09**；关闭口径审计→仍 🟡。
  - 门/孤儿：**官方门 exit 0 / 1438 passed / 0 failed / 6 ignored / 114 行 / 689.3s / `QUALITY GATE PASSED` / 门后孤儿 0**；提交：**`456bfa3`**（19 文件 +557/−11；+状态提交）；CI 推送后触发（pending；R26 回填）。**Gate-L 未过、无发布**；P0 = GAP-03/07/25。
- **修复支线（均已提交，main）**：273–290 已提交（288 `aa2d02b` DAP 词法块隐藏/调试 stdio、288b `fa411ed` fmt、288 收尾 `0ef6a02`；289 `8162577` DAP 运行中 pause（dap 52→53）、289 回填 `8b39c5d`；290 `a3ed0f0` Linux full rpm、290b `2bdfb9b`、290c `75597f4`、290 收尾 `4f36bfb`）；291 WIP 观察中，不碰。Lead 另有 ED-54..ED-60 等文档提交。
- **待修清单**：277 条已由 281 核对删除；287/288/289/290 回填；R25 无新增待修项；新路径 `规划清单/Man语言-待修清单.md`。
- **当前工作树**：主线 R25 已提交（`456bfa3` + 状态提交）；修复 AI 291 WIP 与 Lead 文档 WIP 观察中，不碰。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28/29/30 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R26/40**——**Box 收尾**（`Box<String>`/`Box<Vec<T>>`/`Box<Box<T>>` 元素 drop glue + 所有权；`b.field` 自动解引用；`box_take`/`unbox`/`box_set`/`Box::new`；`Box<dyn Trait>` 评估）；或 **HashMap 评估/第一刀**（需泛型/哈希/分配器评估）；或 GL-11a 剩余（字符串静态初值/长度位置/位域 OQ-U-05/const 泛型 OQ-U-06）；或 **GAP-07**（Cap 撤销/派生/UserPtr → OQ + 最小可验证）、**GAP-25**；之后 P0 GAP-07 → GAP-25 → GL-11c 收尾 → GL-11d/GL-11f–k → GL-08/09/10/手册/契约；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单；只修支线，不碰主线 core；290 已收尾（`a3ed0f0`）。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）；precheck 清单要含 `checks`/`nll`/`nll_driver`/`borrow_soundness`/`box_heap`/`l-types`（R25 起加 `l-types` 与 `box_heap`）。

## 三、本轮（主线 R25）新增/改动文件

- 代码：`crates/l-types/src/lib.rs`（TyData::Box/TyKind::Box/ALL/layout/needs_drop/is_copy/send-sync/box_ty/display）、`crates/l-types/tests/layout.rs`、`crates/l-types/tests/matrix.rs`；`crates/l-hir/src/hir.rs`（Callee::BoxNew）、`resolve.rs`（Box/box_new）、`check.rs`（box_elem_ok/BoxNew/Deref Box/place_mutability/display_type）；`crates/l-mir/src/mir.rs`（Rvalue::BoxNew）、`lower.rs`、`print.rs`、`verify.rs`、`dce.rs`；`crates/l-borrow/src/check.rs`、`move_check.rs`；`crates/l-codegen-llvm/src/ty.rs`、`emit.rs`。
- 测试：新 `crates/lanc/tests/box_heap.rs`（3 项）。
- 文档：`docs/l9.5/gl-11c-box-2026-12-19.md`（新）、03/18（BI-29，28→29）、13 章、17 GL-11c、22 GAP-30、三环 GL-11c、手册类型表/Box、21 §275、`KNOWN_PITFALLS` P-41；台账、`HANDOFF.md`、`status/manifest.json`、交接。
