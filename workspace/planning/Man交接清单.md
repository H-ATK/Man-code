# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-19 主线 40 轮 · R9/40（布局内建进数组长度/长度上下文 + 寄存器布局证据）完成**：提交 **`74c5935`**；官方门 **1394 / 425.8s / 门后孤儿 0**（含修复 AI 275 dap +1；门树=最终树）；R1–R7、273、274 CI 均 success（R8 核对/回填）；**诊断码 100** 不变；下一轮 R10 自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。HANDOFF 只保留当前（旧稿归档 `Man本地文件\HANDOFF-archive-20261219.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> **双 AI 协作（用户 2026-12-19；`Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R9/40 完成**；自动下一轮 = **R10/40**。
  - **R9：布局内建进数组长度/长度上下文 + 寄存器布局证据**：`[u8; size_of::<S>()]`、`[u8; align_of::<S>()]`、`[u8; offset_of(S, f)]`、`[u8; size_of::<S>() + 1]`、`const N: usize = size_of::<S>(); [u8; N]`、`[u8; N + 1]` 可用（结构体字段/static/参数/局部/const 数组）；resolve 按需先填目标（含按值包含的 struct/enum）并刷新布局 → **前向引用可用**（`struct Fwd { data: [u8; size_of::<After>()] }` 写在 `After` 前）；**自引用/互相依赖 → `E-UNSUPPORTED`「无法确定」**（绝不返回未填完的 0 布局）；值来源仍只走 `layout_of`/`field_by_name`；`offset_of` 非结构体/未知字段在长度上下文 → `E-UNSUPPORTED`；未知类型/`Format` → `E-TYPE-UNKNOWN`；寄存器布局证据：`#[repr(C)]`/packed/align16/组合结构 26 个 const 断言（偏移 0/4/8/16、size 12/24/5/16/40/88、`offset_of(regs)=size_of::<RegFile>()`）。**无新诊断码（100 不变）/关键字/BI 编号/EBNF 规则（仍 65）**；样本 G-S-35 新增。
  - **边界**：自引用/循环依赖 → 报错；`offset_of` 非结构体/未知字段在长度上下文用 `E-UNSUPPORTED`（非长度路径仍 `E-TYPE-MISMATCH`/`E-FIELD-UNKNOWN`）；长度里的比较/逻辑/浮点常量求值、字符串/非零指针初值、const 泛型、位域、`const fn`/fuel 仍未做；旧 `size_of(T)` 仍 `E-RESOLVE-UNDEFINED`。
  - 测试：新 `crates/lanc/tests/layout_in_len.rs` **3 项**（数组长度/前向引用/const 长度/static/参数/局部；寄存器布局 26 断言；6 负例）；`layout_builtins.rs` 2 个旧负例迁正（剩 9 边界）；定向 `layout_in_len` + `layout_builtins` **3/3 + 3/3**；`l-frontend` **66 passed**（`grammar_contract` 4/4 含 G-S-35、`contract` 6/6）；precheck `checks` 363+1 ignored + 10 个 const/layout 系 = **396 passed / 1 ignored**（+ l-frontend 66 → 462/1 ignored，19 行）；`clippy` **0**；全仓 **（待回填）**（1390 + R9 3 = 1393 预期）。
  - 证据：`docs/l9.5/gl-11a-layout-in-length-2026-12-19.md`、21 §259、台账；`KNOWN_PITFALLS` P-25。
  - 门/孤儿：**官方门 exit 0 / 1394 passed / 0 failed / 6 ignored / 104 result 行 / 425.8s / `QUALITY GATE PASSED`**（fmt/clippy/Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1）；**门后孤儿 0**；并发：修复 AI 275 于 12:20 提交 `060b2d6`（`dap 44→45`、`emit.rs` debug、`bin` 仍 61）；门内晚编译 dap 45 编入其 +1 与 emit 改动 → **门树 = `060b2d6` + R9 `74c5935` = 最终树**；1394 = 1390 + R9 3 + 275 1。
  - 提交：**`74c5935`**（feature/docs；状态提交紧随其后）；CI 推送后触发（pending；R10 回填）。**R1 CI** `50427510466` success；**R2 CI** `50429056611` success；**R3 CI** `50431475477` success；**R4 CI** `50433842462` success；**R5 CI** `50436053284` success；**R6 CI** `50438014326` success；**R7 CI** `50440025701` success；**R8 CI** `50441624129`（核对/回填）；**273 CI** `50439617482` success；**274 CI** `50441258349` success；**275 CI** 推送后触发（待核对）。
- **修复支线（均已提交，main）**：
  - 266–272 全部提交；**用户续期 130→160**，续期窗口 273 `6b914b1`、**274 `0cdb580`**（`-g` 调试类型 fn 指针/数组引用·指针；`dap 42→44`、`bin 60→61`；+3）、**275 `060b2d6`**（闭包/`&dyn`/胖引用调试类型；`dap 44→45`；+1）已提交；续期窗口 30 轮继续待修清单。
  - Lead 另有文档/工作区提交（UI 拆分、五仓库恢复清单等：`135624a`/`d70abe2` 等），不要覆盖。
- **待修清单**：主线继续项（长度里的比较·逻辑·浮点求值、字符串/非零指针初值、const fn/fuel/const 泛型/位域等）留 evidence，**不写待修清单**。镜像与桌面一致（`sync-workspace -Check` 通过）。
- **当前工作树**：主线 R9 已提交（`74c5935` + 状态提交）；修复 AI 275 已提交（`060b2d6`）；工作树干净；无 worktree、无 `feature/gate-l` 分支。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R10/40**——GL-11a 剩余收口：位域（字段级位宽）设计文档无细则（05/06/12/D88 只列为能力，未定语法/布局/读写），先核对再定最小可用形态（或改做 `const` 泛型/寄存器布局剩余收口）；之后 R11 `const fn`/fuel、R12 GL-11a 收口审计（GAP-28 逐项对照）……；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单（DAP 剩余、LLVM 常量物化行表回跳新发现等）；只修支线，不碰主线 core。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）。

## 三、本轮（主线 R9）新增/改动文件

- 代码：`crates/l-hir/src/resolve.rs`（`struct_asts`/`enum_asts`/`filling_types`；`predeclare_*` 保留 AST；`fill_*` 维护 filling；`ensure_nominal_ready`/`nominal_name`/`layout_in_len_value`；`infer_len_expr_ty`/`eval_len_value` 的 `Expr::Layout` 求值）。
- 测试：`crates/lanc/tests/layout_in_len.rs`（新，3 项）；`crates/lanc/tests/layout_builtins.rs`（2 旧负例迁正，9 边界）。
- 文档：`docs/l9.5/gl-11a-layout-in-length-2026-12-19.md`（新）、`docs/l9.5/mainline-40-rounds-2026-12-19.md`；`docs/spec/grammar-samples.json`（G-S-35）；`KNOWN_PITFALLS.md` P-25；设计文档 05/06/08/17/21/22、三环、手册 §2.7（+桌面 HTML）；`HANDOFF.md`、`status/manifest.json`、`workspace/` 镜像。
