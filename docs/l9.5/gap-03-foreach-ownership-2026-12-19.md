# P0 GAP-03 主线 R15（2026-12-19）：for-each 元素所有权收口（非 Copy 元素拒绝 + Copy 形态回归）

> **R17 后续更新（2026-12-19）**：R17 把元素复制判据从 `is_copy` 放宽为 `element_copyable`（Copy 或无所有权纯数据聚合）；纯数据枚举/结构体（`Color`/`Msg`/`Option`/`Wrap` 等）的 for-each/`Vec` 下标/切片/`vec_get` **自 R17 起放行**，含所有权/引用的元素仍拒。本文「枚举恒非 Copy 故 for-each 被拒」的表述仅对含所有权元素成立；见 `docs/l9.5/gap-03-pure-data-elements-2026-12-19.md`、21 §267、P-33。

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R15/40**（台账 R15–R17 = P0 GAP-03 剩余；R14 已落字段级/部分 move）。台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。
> 21 章 §2384/§2399 GAP-03 剩余项含「`Vec` 元素级 move 全建模」；D63 `for x in xs` 的语义是**元素复制、容器不消费**——对 Copy 元素正确；对非 Copy 元素复制所有权不安全。R15 收口该边界。

## 1. 问题（R15 前实测）

| 形态（非 Copy 元素） | R15 前行为 |
|---|---|
| `for s in v`（`v: Vec<String>`）只读 | 偶然可跑（`vec_get` 路径），但 `let t = s`/`drop(s)` → `E-USE-AFTER-MOVE: <for-elem>`（误导；复制所有权本身不安全） |
| `for s in a`（`a: [String; 2]`）只读 | ❌ `E-USE-AFTER-MOVE: tmp`（for-each 把数组拷进临时，再把元素拷贝当 move 标根） |
| `for s in xs`（`xs: &[String]`）只读 | ❌ `E-USE-AFTER-MOVE: <for-iter>`（元素拷贝被当 move 标根） |
| `for s in xs`（`xs: &[String; 2]`）/ 参数数组 `g(a: [String;2])` | ❌ `E-USE-AFTER-MOVE: tmp` / **`E-DOUBLE-DROP: a`**（参数数组假阳性） |
| `for s in a { drop(s) }`（数组） | ❌ `E-USE-AFTER-MOVE: <for-elem>`（旧错误码）；`Vec<String> { drop(s) }` 同 |

根因：for-each 语义是「元素复制」；非 Copy 元素没有可复制的值语义——数组/切片路径 `Assign elem = Use(index place)` 在 move_check 里按「owned 值 move」把根（`tmp`/`<for-iter>`/数组参数）标 moved → 假阳性/双 drop 误报；Vec 路径虽走 `VecGet` 不标根，但 `for-elem` 拷贝仍是「别名复制」，若允许 move/drop 会双 free。

## 2. R15 语义（明确边界）

- **检查点**：`l-hir` checker 在 `HirStmt::ForEach` 求元素类型后：`!is_copy(element)` → **`E-UNSUPPORTED`**：
  > `` `for x in xs` 的元素类型 `String` 不是 Copy；v1 的 for-each 是元素复制，暂不支持非 Copy 元素 ``
  > help：改为 `for i in 0..len` 用下标/`vec_pop`/`vec_remove` 处理 owned 元素；或遍历 Copy 元素（标量、`&T`/`&str`/`&dyn Trait`、Copy 结构体/数组/元组）
- **非 Copy 元素**（`String`、`Vec<T>`、含 owned 字段的结构体、**枚举**（v1 枚举恒非 Copy））在 `Vec`/数组/`&[T]`/`&[T;N]` 上的 for-each 一律在检查期拒绝——不再落到 move_check 产生 `tmp`/`<for-iter>`/`<for-elem>` 假阳性或 `E-DOUBLE-DROP`；对照：`v[i]` 非 Copy 下标本就 `E-UNSUPPORTED`（「下标暂只支持 Copy 元素」，既有）。
- **Copy 元素全部保留**：`Vec<i64>`、`[i64; 3]`、`&[i64]`、`&[i64; 3]`、Copy 结构体数组 `[P; 2]`、`Vec<&str>`、`Vec<&dyn Trait>`（引用/胖引用是 Copy；只读遍历 + 动态分派正常）；遍历不消费容器、`continue`/`break`/只读绑定/未使用告警等 D63 语义不变。
- **owned 元素替代路径**（已回归）：`for i in 0..len` + `vec_pop`/`vec_remove` 显式转移所有权（`let s = vec_pop(v); use(s); drop(s)`）；或遍历 Copy 字段/引用（`&T`/`&str`）。
- **无新诊断码（仍 100）**、无新关键字/BI/EBNF（65）/样本；未改 lower/move_check（Copy 路径的 MIR 不变；非 Copy 在 checker 即止，不再进入 lower/borrow）。
- **设计一致性**：D63「元素复制、容器不消费」只对 Copy 元素成立（06/13/22 章补记）；非 Copy 的借用式/消费式 for-each（`for &s in …`/`for s in v` 消费）留后续设计（属 GL-11b/c 或 D63 扩展，不猜语法）。

## 3. 实现落点

- **`crates/l-hir/src/check.rs`**：`HirStmt::ForEach` 的 `Some(e)` 分支新增 `is_copy(element)` 检查 → `E-UNSUPPORTED` + 清晰文案/帮助；仍绑定循环变量（避免连带 unknown-local 噪声）。
- 未改：`l-mir` lower_for_each*（Copy 形态 MIR 不变；非 Copy 已被检查拦截）、`l-borrow`、codegen、EBNF/样本/诊断码表。
- **迁移兼容修复（R15 顺带，Lead 迁移 `9fd38e3` 后质量门需要）**：`crates/l-frontend/tests/grammar_contract.rs` 的 05 文档一致性测试改读仓内 `设计文档/05-语法完整文法.md`（旧 `workspace/design/language/...` 镜像已随迁移删除）；定向 `grammar_contract` 4/4。
- **测试**：新 `crates/lanc/tests/foreach_ownership.rs` **3 项**：
  1. `copy_element_for_each_forms_run`：Vec<i64>、数组值、`&[i64]`、`&[i64;3]`、Copy 结构体数组、`Vec<&str>`、`Vec<&dyn Trait>` 只读遍历；`--run` 0；
  2. `non_copy_element_for_each_is_rejected_cleanly`：9 个非 Copy 形态（Vec<String> 只读、数组 String 只读、`&[String]`、`&[String;2]`、Vec<String> drop、数组 String drop、`Vec<Vec<i64>>`、`Vec<Color>`（枚举非 Copy）、`Vec<Pair{String}>`）→ `E-UNSUPPORTED` + 类型名 + 「不是 Copy」+「for-each 是元素复制」；并断言**不再出现** `E-USE-AFTER-MOVE`/`E-DOUBLE-DROP`；
  3. `owned_element_alternatives_work`：`for i in 0..len` + `vec_pop` 逐个消费 String、`vec_remove` 移出指定元素；`--run` 0。
- **迁移兼容修复**：`crates/l-frontend/tests/grammar_contract.rs` 的 05 文档一致性测试改读仓内 `设计文档/05-语法完整文法.md`（旧 workspace 镜像已删）；定向 4/4。另：Lead 迁移 `9fd38e3` 给 `status/manifest.json` 写入 29 处单反斜杠路径（`C:\...\规划清单\...` → 非法 JSON 转义 `\规`），R15 修复为 `/`（JSON 校验通过；`handoff_doc` 文案同步为“无 workspace 镜像”），并在 `evidence`/21/HANDOFF 记录。
- 定向（2026-12-19 14:xx）：`foreach_ownership` **3/3**；`l-hir`/`l-borrow` 既有回归全过。
- precheck（2026-12-19 14:07–14:16，308.3s）：`l-frontend` **66 passed**（含 `grammar_contract` 4/4、`contract` 6/6）；`l-hir` + `l-borrow` 回归全过（含 `l-borrow` 6/6）；`checks` 363 passed + 1 ignored + 16 个 const/layout/dyn/field/foreach 系（`foreach_ownership` **3**、`field_moves` 3、`dyn_storage` 3、`const_fn` 4、layout_* 3×3、const_* 其余）= **410 passed / 0 failed / 1 ignored**；合计 **619 passed / 1 ignored**（41 result 行）。
  - **clippy 首跑 4 个 `doc list item without indentation`**（新 `foreach_ownership.rs` 模块文档的嵌套列表）→ 改为纯段落文档 → 重跑 `clippy -p l-frontend -p l-hir -p l-mir -p l-borrow -p lanc --all-targets -- -D warnings` → **0**。
- **环境变更（如实记录）**：2026-12-19 14:19–14:26 用户/Lead 把语言设计文档与共享规划清单迁入项目仓（`设计文档/`、`规划清单/`；`workspace/design|gates|planning` 镜像删除；`sync-workspace.ps1` 的 `mirrors=[]`）；R15 对 05/17/21/22/三环/交接的改动随 Lead 迁移提交 **`9fd38e3`** 入库（`docs/l9.5` 证据/台账/手册/`KNOWN_PITFALLS`/`HANDOFF`/`manifest` 仍由 R15 提交）。
- **官方本地全量门（首跑失败，非 R15 缺陷）**：2026-12-19 14:17–14:26（main `94cbf05` + R15 + 进行中的 283/迁移）：**exit 1 / FAILED**：唯一失败 `lanc_test_help_flag_prints_usage`（`crates/lanc/tests/test_cmd.rs:1536`，断言 `lanc test --help` exit 0，实际 stderr「`lanc test` 暂不支持选项 `--help`」exit 2）——修复 AI 283 在门运行中提交 `acbc2b2`（`test_runner.rs` + `test_cmd.rs`，`test_cmd 19→20`），门内 `test_cmd` 二进制编入新测试、而 `lanc` 二进制仍是 283 前的旧构建；**283 提交后 `lanc test --help` 已 exit 0**（14:26 复核）；与 R15（`l-hir` checker）无关；同时 Lead 迁移 `9fd38e3` 也在门中落地。→ 在 283/迁移落定后的树（`9fd38e3` + R15）**重跑**（14:26–14:27，13.3s）**又暴露迁移遗留**：`grammar_doc_copy_is_in_sync_with_machine_readable_copy` 读旧 `workspace/design/language/05-语法完整文法.md` 失败（Lead 迁移已删该镜像）→ **R15 迁移兼容修复**：`crates/l-frontend/tests/grammar_contract.rs` 改读仓内 **`设计文档/05-语法完整文法.md`**（`CARGO_MANIFEST_DIR/../../设计文档/…`；文案「05 镜像」→「05 文档」）；定向 `grammar_contract` **4/4**；→ **最终门（`9fd38e3` + R15 + 该修复，14:27:32–14:36:13）**：**exit 0 / 1418 passed / 0 failed / 6 ignored / 109 result 行 / 520.7s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1；**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程）。
  - **并发/窗口如实记录**：门启动于 `9fd38e3`（Lead 迁移）+ R15 + 迁移修复；门中 Lead 提交 `fcf432d`/`4e66088`（跨轨道顺序/ED-53 文档，**仅文档**）；R15 提交在其上，**代码/测试树与门树一致**（`dist/package.ps1` 有另一 AI 未提交 WIP，未入树、未触碰）；**1418 = 1413（R14 门）+ `foreach_ownership` 3 + 282 `dap` +1 + 283 `test_cmd` +1**。
- **CI**：R11 `50446948545` success；R12 `50448743495` success；R13 `50450364170` **success**；278 `50447105407` success；279 `50448592567`/`50448348753` success；280 `50450107999` **success**；281 `50451341216` **success**；282 `50452615321` **success**；283 `50454031129` **success**；**`9fd38e3`（Lead 迁移）Windows Tests FAIL**：唯一失败 `grammar_doc_copy_is_in_sync_with_machine_readable_copy`（读已删的 `workspace/design/...05`）——**正是 R15 迁移兼容修复针对的问题**（本地已修，`grammar_contract` 4/4）；`fcf432d`/`4e66088`（Lead 文档，R15 前）CI 同因 pending/fail；**R15 推送后触发**（HEAD 为本轮状态提交；写稿时 pending；R16 核对回填）；**R14 CI `50452356312`（`ddd33e7`）success**。
- **孤儿清理/提交**：**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；临时目录 `%TEMP%\lanc-*` 有历史 `a.out` 文件、无存活进程；本轮探针临时目录 `man_r15_probe` 已清理）；提交 **`a22694e`**（feature/docs：`l-hir/src/check.rs` + 新 `foreach_ownership.rs` + 迁移兼容 `grammar_contract.rs` + 本证据 + 手册 §5.3 + P-31；6 文件 +374/−13；在 Lead `4e66088` 之上）；状态提交（台账/21/交接/HANDOFF/manifest + hash 回填）见 `git log`。

## 4. GAP-03 现状（R15 后）与下一步

- R14 字段级/部分 move ✅；R15 for-each 非 Copy 元素收口 ✅（拒绝 + 清晰诊断 + 替代路径 + Copy 回归）。
- **GAP-03 仍 🟡**：剩余线程/`SpinLock`/`Mutex`/`Once`/SMP/litmus/happens-before 借用/可睡 Mutex/优先级/锁序/非 x86 ISR；`Vec` 元素级 move 全建模（当前：非 Copy 下标/for-each 拒绝；`vec_pop`/`vec_remove` 显式移出可用）；`Shared` 聚合/引用 T（R155 支持 Copy 标量/裸指针/结构体/数组/元组；**枚举/引用未支持**）；条件分支部分 move 流不敏感（R14 边界）；泛型 move/Drop trait。
- **Gate-L 未过、无发布**；诊断码 100；P0 = GAP-03/07/25。
- **R16**：P0 GAP-03 第三刀（候选：`Shared<T>` 支持纯数据枚举（`Color`/`Msg`/`Option<i64>`/`Result` 等「聚合」）或 `Vec` 元素级 move 进一步/条件分支流敏感；先核 23 §4.6 SYN-3 与 checker/lower/codegen 现状）；之后 R17 收尾 GAP-03 → GAP-07 → GAP-25 → GL-11b/c/d → GL-11f–k → GL-08/09/10/手册/契约。
- 证据/台账：本文件、`docs/l9.5/mainline-40-rounds-2026-12-19.md`、21 §265；`HANDOFF.md`、`status/manifest.json`、`KNOWN_PITFALLS.md` P-31。
