# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> **位置（2026-12-19）**：本清单在 `Man语言开发\规划清单\Man交接清单.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。设计文档在 `Man语言开发\设计文档\`；`workspace/` 只留恢复清单/脚本/README；恢复时随项目仓 clone。
> **战略（ED-54..ED-60，2026-12-19）**：全栈自持+开源开放 → 全栈产品线全部开发完、初具雏形且稳定后 → BOMB-01 全栈炸弹 → 野蛮生长；**Man System（系统版）+ Man-App（应用版，Pure 系统应用）双版本**；保留 MIT/不锁定、Gate-L→Gate-E→Gate-S 开工前置（Gate 压缩执行）、安全红线、ED-53 顺序；见 `规划清单\全栈炸弹首发与野蛮生长.md`、`BOMB-01全栈首发清单.md`、`Man-App应用版路线.md`。**Gate-L 仍未过、无发布**。
> 当前更新：**2026-12-19 主线 40 轮 · R26/40（GL-11c `Box<T>` 收尾——非 Copy/带析构元素 + `box_take` + 字段自动解引用）完成**：提交 **`17c3ffb`**（+状态提交）；官方门 **1444 / 494.7s / 门后孤儿 0**；R1–R25、273–291 系列 CI 均 success（R25 `969ccc9` ci `50476506487`/release `50476524898`；291 `5515ee9` ci `50476952304` success/release in_progress；R26 CI pending）；**诊断码 100** 不变；测试 **1444**（R25 1438 + box_heap 2 + 291 dap 4）；下一轮 R27（HashMap 评估/第一刀；或 Box 剩余 `box_set`/非 Copy `*b=`/`Box<dyn Trait>`/模式解构；或 GL-11a 剩余/GAP-07/GAP-25）自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 文件名：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man交接清单.md`（已入项目仓；无 workspace 镜像；已列入 `workspace/restore/workspace-manifest.json` 检查）。
> **双 AI 协作（用户 2026-12-19；`规划清单\Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `规划清单\Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R26/40 完成**；自动下一轮 = **R27/40**（HashMap 评估/第一刀；或 Box 剩余；或 GL-11a 剩余；或 GAP-07/GAP-25）。
  - **R26：GL-11c `Box<T>` 收尾**（R25 第一刀只放行可复制纯数据；R26 扩到 owned：`Box<String>`/`Box<Vec<T>>`/`Box<Box<T>>`/`Box<Holder{String}>`）。改动面：`l-hir`（check/resolve/hir）、`l-mir`（mir/lower/print/verify/dce）、`l-borrow`（check/move_check）、`l-codegen-llvm`（emit）；`l-types` 未动；无新诊断码（100）/关键字/EBNF（65）/样本；BI-29 文案扩展（条数仍 29）。
    - **元素判据** `box_elem_ok` = owned（标量/Unit/String/`Vec<owned>`/`Box<owned>`/struct·enum·数组·元组递归）；仍拒引用/裸指针/fn/切片/`str`/`Format`/闭包/`dyn`/`Cap`/`Shared`/`Atomic`/`Volatile`/`Mmio`/`CriticalSection`（`Box<Vec<&i64>>` 递归拒）；对齐 >16 仍拒。
    - **`box_new`**：Copy/纯数据元素保持**复制**（源可用）；**有析构元素（String/Vec/Box/含堆聚合）move 进堆**（lower `mark_operand_moved` + move_check 标源 moved；源再用 `E-USE-AFTER-MOVE`；源不再析构 → 不双 free）。**`Box::new(x)` 是 `box_new(x)` 别名**（resolve `Expr::Variant` 路径）。
    - **`*b` 读**：只允许 Copy/纯数据；非 Copy 有析构元素在值上下文由 lower Unary Deref 报 `E-UNSUPPORTED`「不能把 `Box<...>` 里的非 Copy 值移出来（`*b` 只能读 Copy/纯数据元素）」（`&*b`/`&mut *b` 走 place 路径放行）。
    - **`*b = …` 写**：Copy/纯数据仍要求 `let mut b`；非 Copy 有析构 → `E-ASSIGN-IMMUTABLE`「Box 元素是非 Copy 有析构值：`*b = …` 写回暂不支持（用 `box_take` 取回后重新 `box_new`）」。
    - **`box_take(b) -> T`**（`Callee::BoxTake`；load T 按值移出 → free 外壳；消费 b）：再用 `E-USE-AFTER-MOVE`（重复 take/移动后 take）；借用检查当**写 b**（`check_reads_in_rvalue` 提前 return `check_write_place`）→ `let r=&*b; box_take(b)` = `E-BORROW-CONFLICT`「无法写入 `b`：它正被 `&b.*` 借用」；`alloc_usage` 加 `BoxTake`（`#[no_alloc]`/ISR 计分配）；arity/类型错误照常。
    - **`b.field` 自动解引用**（`Box<Struct>`）：checker Field + lower `lower_place`/`try_place` 两处加 Box 臂（push `Deref`）；读/写（写需 `let mut b`）支持；字段仅 `element_copyable`（Copy/纯数据）→ `b.s`（String）报 `E-UNSUPPORTED`「`Box` 字段访问只支持可复制纯数据字段」；未知字段 `E-FIELD-UNKNOWN`「`Box` 指向的类型没有字段」。
    - **元素 drop glue**：`collect_drop_types` Box(elem) needs_drop push；`emit_drop_helpers` Box 臂 `load ptr` →（元素 needs_drop：`call @__man_drop_<elem>(ptr %d)`）→ `free %d`。
    - **仍不做**：`box_set`/非 Copy `*b=` 写回（先析构旧值）、`Box<dyn Trait>`、Box 模式解构、`Box<&T>`/`Box<*T>`/fn/切片、对齐>16、`Box` 的 `as`、`Box` 在 const/static、`HashMap`/完整 std/async/事件循环/TLS/threads/core·alloc·std crate、`Box` 字段的非 Copy 字段借用读便利。
  - **测试**：`crates/lanc/tests/box_heap.rs` **5 项**（1.61s）：R25 三项保持（`box_element_restrictions` 改 8 例 `&T/*const T/fn/Vec<&T>/Cap/Shared/CriticalSection/Mmio`；`box_move_borrow_and_write_rules` 移除字段自动解引用负例）；新 `box_owned_elements_move_take_and_drop`（`BOX_OWNED_SRC`、`--check`+`--run` 0；9 组）；新 `box_owned_element_rules`（14 负例）；tests 1438→**1440**（+修复 AI 291 dap 4 = **1444** 门总数）；precheck 215.2s：`l-frontend` 66、`l-types` 50、`l-hir`+`l-borrow` 143、`clippy` 0、`checks` 364 + `nll` 2 + `nll_driver` 3 + `borrow_soundness` 42 + `box_heap` 5 + 18 系 57 = 473/1 ignored → **732/1 ignored**（53 行）；官方门 **exit 0 / 1444 passed / 0 failed / 6 ignored / 114 行 / 494.7s / `QUALITY GATE PASSED` / 门后孤儿 0**（`5515ee9`+R26；门期间无其他提交、代码/测试树一致；1444 = 1440 + 291 dap 4）；提交 `17c3ffb`（+状态提交）；R26 CI 推送后触发（pending）。
  - **GL-11c / GAP-30 现状（R26 后）**：🟡（R25 第一刀 + R26 收尾：`Box` 可装 owned 类型；`box_new`/`Box::new`/`box_take`；`*b` 读写；`&*b`/`&mut *b`；`b.field`（Copy 字段）；元素 drop glue + 外壳 free；struct 字段/数组/参数/返回；`#[no_alloc]`/ISR 计分配）；**仍缺** `box_set`/非 Copy `*b=`、`Box<dyn Trait>`、模式解构、`HashMap`、完整 std、async/事件循环、TLS/threads、core/alloc/std crate（证据 `gl-11c-box-2026-12-19.md`、`gl-11c-box-owned-2026-12-19.md`、21 §275/§276、P-41/P-42、03/18 BI-29）。
  - **GL-11b/GAP-29 现状（R24 后）**：🟡 主体可用（NLL 第一刀 + 驱动风格回归/引用绑定重赋值）；仍缺返回借用传播、Index·Deref 精确路径、真实内核/硬件跑测、GL-11d。
  - **GL-11a/GAP-28 现状（R22 后未变）**：const 读取/运算/浮点/`as`/静态聚合/枚举/数组长度/断言/布局内建/寄存器布局/内建泛型长度；`const fn` 最小+循环/赋值+有界递归+数组下标读/数组 for-each+结构体字段读+`match` 表达式；**仍缺**位域（OQ-U-05）、const 泛型（OQ-U-06，依赖 GL-04b）、`const fn` 长度位置、字符串/非零指针静态初值、枚举 `==`、`const fn` `unsafe`。
  - **P0 GAP-03 现状（R18 后未变）**：R14–R18 已落字段级/部分 move、for-each 所有权、`Shared<T>` 纯数据枚举、纯数据元素复制、`vec_retain`；OQ-U-07/08/09 未决；仍 🟡。
  - 门/孤儿：**官方门 exit 0 / 1444 passed / 0 failed / 6 ignored / 114 行 / 494.7s / `QUALITY GATE PASSED` / 门后孤儿 0**；提交：**`17c3ffb`**（15 文件 +570/−83；+状态提交）；CI 推送后触发（pending；R27 回填）。**Gate-L 未过、无发布**；P0 = GAP-03/07/25。
- **修复支线（均已提交，main）**：273–291 已提交（…290 `a3ed0f0`/290b `2bdfb9b`/290c `75597f4`/290 收尾 `4f36bfb`；291 `5515ee9` DAP next-at-call + pause 边界测试，dap 53→57）；292 WIP 观察中，不碰。Lead 另有 ED-54..ED-60 等文档提交。
- **待修清单**：277 条已由 281 核对删除；287–291 回填；R26 无新增待修项；新路径 `规划清单/Man语言-待修清单.md`。
- **当前工作树**：主线 R26 已提交（`17c3ffb` + 状态提交）；修复 AI 292 WIP 与 Lead 文档 WIP 观察中，不碰。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28/29/30 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R27/40**——**HashMap 评估/第一刀**（先看 GL-04b 用户泛型现状；若泛型不足则做内置 `HashMap<K,V>` 子集——如 i64/String 键 + `vec`-式内建；需哈希/分配器/键比较评估）；或 **Box 剩余**（`box_set`/非 Copy `*b=` 写回先析构旧值、`Box<dyn Trait>`、Box 模式解构）；或 GL-11a 剩余（字符串静态初值/长度位置/位域 OQ-U-05/const 泛型 OQ-U-06）；或 **GAP-07**（Cap 撤销/派生/UserPtr → OQ + 最小可验证）、**GAP-25**；之后 P0 GAP-07 → GAP-25 → GL-11c 收尾 → GL-11d/GL-11f–k → GL-08/09/10/手册/契约；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单；只修支线，不碰主线 core；291 已提交（`5515ee9`）。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）；precheck 清单要含 `checks`/`nll`/`nll_driver`/`borrow_soundness`/`box_heap`/`l-types`；`dap` 由门覆盖（并发时可能抖动，单独复跑确认）。

## 三、本轮（主线 R26）新增/改动文件

- 代码：`crates/l-hir/src/{hir,resolve,check}.rs`；`crates/l-mir/src/{mir,lower,print,verify,dce}.rs`；`crates/l-borrow/src/{check,move_check}.rs`；`crates/l-codegen-llvm/src/emit.rs`。
- 测试：`crates/lanc/tests/box_heap.rs`（+2 项、改 2 项）。
- 文档：`docs/l9.5/gl-11c-box-owned-2026-12-19.md`（新）、03/18（BI-29 文案）、13 章、17 GL-11c、22 GAP-30、三环 GL-11c、手册 Box、21 §276、`KNOWN_PITFALLS` P-42；台账、`HANDOFF.md`、`status/manifest.json`、交接。
