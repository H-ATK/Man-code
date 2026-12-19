# P0 GAP-03 主线 R18（2026-12-19）：`vec_retain` 纯数据元素放行 + GAP-03 剩余 OQ/关闭口径评审

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R18/40**（台账 R18–R20 = P0 GAP-03 剩余）。R14 字段级/部分 move、R15 for-each 含所有权元素收口、R16 `Shared<T>` 纯数据枚举、R17 元素复制语义（for-each/下标/切片/`vec_get`）已落；R18 = ① `vec_retain` 补上纯数据元素（与 R17 同一判据）；② 把 GAP-03 剩余三块登记 **OQ-U-07/08/09** 并做关闭口径评审（不猜、不写半成品）。

## 1. R18-A：`vec_retain` 放行纯数据元素（实现 + 测试）

- **R17 遗留**：R17 把 `element_copyable`（Copy 或纯数据聚合）用于 for-each / `Vec` 下标 / 切片 / `vec_get`，但 `vec_retain` 仍用 `is_copy`：`Vec<Color>`/`Vec<Wrap>` 报 `E-UNSUPPORTED`「`vec_retain` 只支持 Copy 元素」。
- **R18 语义**：`vec_retain(v, pred)` 的 checker 门改用同一个 `element_copyable`；谓词仍是 `fn(T) -> bool`（fn 指针）；`pred` 接收纯数据枚举/结构体值（`%enum.N`/`%struct.N` 按值传参，IR 已证实与直接调用同形）；保留 `pred` 为真的元素、稳定保序；不分配；临界区内仍 `E-CS-EFFECT`。`Vec<String>`/`Vec<Bad>` 等含所有权元素仍 `E-UNSUPPORTED`。
- **未扩展**：`vec_sort`/`vec_contains`/`vec_position` 仍白名单（整数/bool/char/&str；枚举/结构体无 `==`/排序语义，仍 `E-UNSUPPORTED`）；`is_copy(Enum)` 仍 false。
- **实现落点**：`crates/l-hir/src/check.rs` 的 `vec_retain` 分支：`is_copy` → `element_copyable`；文案「`vec_retain` 只支持可复制纯数据元素（Copy 或纯数据枚举/结构体），`Vec<X>` 的元素不是 Copy」+ help 加「纯数据枚举/结构体可直接传 `fn(T) -> bool` 谓词（R18）」。**lower/codegen/MIR 未改**（`__man_vec_retain_N` 已按元素布局 stride 复制 + `call %pred({ty} %val)`，纯数据聚合无析构/无所有权）。
- **验证（实测）**：`Vec<Color>`（`is_green` 保留 Green）、`Vec<Msg>`（`keep` 保留 Move(5)）、`Vec<Wrap>`（`keep_w` 保留 `Wrap(Move(5),[1,2])`）均运行正确；`Vec<Bad{String}>` 仍拒。
- **测试**：`crates/lanc/tests/enum_elements.rs`：正例程序加 `is_green`/`keep_w` + `vec_retain(rc, is_green)`/`vec_retain(rw, keep_w)` 断言（`len==1`、值/字段正确，返回码 18–21）；负例加 `retain_enum_with_string.man`（`Vec<Bad>` → `E-UNSUPPORTED` +「`Vec<Bad>` 的元素不是 Copy」）；第 3 测试移除「`vec_retain(Vec<Color>)` 应拒」子例、保留 `vec_sort` 拒绝与改写 `E-ASSIGN-IMMUTABLE`；`checks.rs` 的 `vec_retain` 负例断言更新为「`vec_retain` 只支持可复制纯数据元素」。
- 定向（2026-12-19 15:2x）：`enum_elements` **3/3**（2.09s）；`checks::vec_retain_and_swap_remove_run_and_borrow` 1/1。

## 2. R18-B：GAP-03 剩余 OQ 登记（19 §4.11；设计评审，不实现）

| OQ | 主题 | 前置/依赖 | 推荐 | 暂不实现边界 |
|---|---|---|---|---|
| **OQ-U-07** | `Shared<&T>`/引用 T 与生命周期 | 生命周期/NLL（GL-11b）；`'static` 约束 | GL-11b 前保持拒绝；`Shared<*mut T>` + 显式同步为 v1 逃生口；GL-11b 后评审 `Shared<&'static T>` 最小形态 | `Shared<&T>` 仍 `E-UNSUPPORTED`；`Shared<T>` 仍纯数据 |
| **OQ-U-08** | 线程/`SpinLock`/`Mutex`/`Once`/SMP/litmus/HB 借用/优先级/锁序 | 用户泛型 GL-04b（`SpinLock<T>` 等泛型类型）、调度器/host std、SMP AP 启动、并发效果分析 | GL-04b 后先 `SpinLock<T>`+`Once<T>`，再 `Mutex<T>`（host/线程）；SMP/litmus/HB 后置；ISR 侧 `lock_irqsave` 已有 ISR-4/8 部分检查 | 23 §4.6 SYN-4..7 仍目标语义；不写半成品 API |
| **OQ-U-09** | `Vec` owned 元素 move / 消费式 for-each / 条件分支流敏感 move | tombstone/drop flags + 路径敏感 move_check；D63 修订（消费式 for-each） | 短期保持显式 `vec_pop`/`vec_remove`/`vec_swap_remove` 与 flow-insensitive（文档明示；规避：不在分支内移动后依赖外层自动 Drop）；中期 drop flags + 路径敏感修 R14 边界；消费式 for-each 待 D63 修订 | `Vec<String>` 下标/for-each 仍拒；条件分支 move 泄漏如实记录（P-34） |

- 设计评审详见 **19 §4.11**（OQ-U-07/08/09：需先定的问题、选项、推荐、验收）；`KNOWN_PITFALLS` P-34 记录「不可凭实现猜」与规避方式。
- **GAP-03 关闭口径（R18 审计；仍不关闭 🟡）**：需 ① 23 §4.4/§4.5 ISR-1..9 全 ✅（ISR-1/2 `'static` 取值深层约束、ISR-4 可睡/优先级/锁序、ISR-8(b) 优先级/锁序未闭环）；② 23 §4.6 SYN-1..7 全落（SYN-4..7 待 OQ-U-08）；③ HB 借用/SMP/litmus（OQ-U-08）；④ `Shared` 引用/owned 聚合边界（OQ-U-07）；⑤ `Vec` owned move/条件流敏感（OQ-U-09，或经用户/规范裁决登记为后续版本边界）；⑥ P0 回归与证据。→ 继续保留 🟡；R19–R20 视 OQ 裁决与可验证增量推进，或按计划转 GAP-07。
- **无新诊断码（100）/关键字/EBNF（65）/样本**；R18 kernel 代码改动仅 `vec_retain` checker 门+文案（1 处）。
- precheck（2026-12-19 15:17–15:22，285.1s）：`l-frontend` **66**；`l-hir` + `l-borrow` **143** 全过；`checks` 364 passed + 1 ignored + 18 个 shared/enum/foreach/field/const/layout 系 = **417 passed / 0 failed / 1 ignored**；合计 **626 passed / 1 ignored**（44 result 行）；`clippy -p l-frontend -p l-hir -p l-mir -p l-borrow -p lanc --all-targets -- -D warnings` → **0**。
- **官方本地全量门**（2026-12-19 15:22–15:33；main `f3b0dc5`（R17 证据注）+ R18 改动；默认 target、串行、无并发全量门）：**exit 0 / 1424 passed / 0 failed / 6 ignored / 111 result 行 / 625.2s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1（2.00s）；**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；本轮探针临时目录 `man_r18_probe` 已清理）。
  - **并发/窗口如实记录**：门启动于 `f3b0dc5` + R18；门中修复 AI/Lead 提交 `f480ce7`（286 Inno full 安装器：`release.yml`/`dist/package.ps1`/`inno.iss`/`inno-smoke.ps1`/文档；**无 Cargo 代码/测试**）、`7472432`（ED-58 文档；含本 R18 的 17/三环文档改动）；R18 提交在其上，**代码/测试树与门树一致**；**1424 = R17 1424 + 0 新测试**（`enum_elements` 仍 3 项、`checks` 仍 364+1 ignored；仅 1 处 checker 门+文案 + 测试断言/用例调整，无新增测试函数）。
- **CI**：R11–R17 success（R16 `50456898780`；**R17 `9b3f3ec` ci `50458627326` / release `50458627325`、`f3b0dc5` ci `50458641960` success**；`e51b518` 未单独出现在最近 40 次 run，代码含于 9b3f3ec）；280–285 success；**286 `f480ce7` ci success / release `50459401938` failure（修复 AI 域；R19 观察，不替它处理）**；`9c251d4`/`78683d2`/`275ef87`/`7472432` success/in_progress；**R18 推送后触发**（HEAD 为本轮状态提交；写稿时 pending；R19 核对回填）。
- **孤儿清理/提交**：**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；临时 `a.out` 文件为历史测试目录产物、无存活进程）；提交 **`947e9c4`**（feature/docs：`l-hir/src/check.rs` + `enum_elements.rs`/`checks.rs` 测试联动 + 本证据 + R17 证据 R18 注 + 手册 + P-33/P-34；7 文件 +87/−27；在 Lead `7472432` 之上；R18 对 17/三环的文档改动随 Lead `7472432` 入库）；状态提交（19 §4.11 已在 commit1；23/22/21/交接/台账/HANDOFF/manifest + hash 回填）见 `git log`。
