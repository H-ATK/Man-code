# P0 GAP-03 主线 R17（2026-12-19）：纯数据枚举/结构体的元素复制语义（for-each / `Vec` 下标 / 切片 / `vec_get`）

> **R18 后续更新（2026-12-19）**：`vec_retain` 已自 R18 起放行纯数据元素（`Vec<Color>`/`Vec<Wrap>`/`Vec<Msg>` 运行通过；`Vec<String>`/`Vec<Bad>` 仍拒）；本文「未扩展：`vec_retain` 仍仅 Copy」以 R18 证据（`docs/l9.5/gap-03-remaining-oq-2026-12-19.md`、21 §268、P-33）为准；`vec_sort`/`vec_contains`/`vec_position` 仍不扩。

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R17/40**（台账 R17 = P0 GAP-03 下一刀/收尾）。R14 字段级 move、R15 for-each 非 Copy 收口、R16 `Shared<T>` 纯数据枚举已落；R17 把 R15/R16 的「纯数据」判据统一用到元素复制路径。

## 1. 问题（R17 前实测）

- R15 起 for-each / `v[i]` / `v[a..b]` / `vec_get` 只允许 `Copy` 元素；纯数据枚举（`Color`/`Msg`/`Option<i64>`）与含纯数据枚举的结构体（`Wrap { m: Msg, k: [i64;2] }`）虽**无堆所有权**，却因 `is_copy(Enum)=false` 被一律拒绝：
  - `for c in v`（`Vec<Color>`）→ `E-UNSUPPORTED`「元素类型 `Color` 不是 Copy」；
  - `let c = v[0]`（`Vec<Color>`/`Vec<Bad>`）→ `E-UNSUPPORTED`「`Vec<Color>` 的元素不是 Copy，`v[i]` 下标暂只支持 Copy 元素」；
  - `v[0..1]`（`Vec<Color>`）→ `E-UNSUPPORTED`「切片基的元素不是 Copy」；
  - `vec_get(v, 0)`（`Vec<Color>`/`Vec<Wrap>`）→ `E-UNSUPPORTED`。
- 这些路径按值复制元素；`Copy` 与**无所有权纯数据聚合**复制后都不会多出第二个所有者（枚举非 Copy 只为防 tag 复制丢变体，R16 已据此放行 `Shared<T>` 纯数据枚举）。含 `String`/`Vec`/`Shared`/`Cap`/`Atomic`/令牌的聚合仍会双 free/别名，必须继续拒绝。
- 对照：数组下标读/写 `a[0]`/`a[0] = c`、`vec_set(v, 0, c)`、`vec_pop` 对纯数据枚举**本来就可**（无 Copy 门）；R17 补齐 Vec 下标/切片/`vec_get`/for-each 的同类门。

## 2. R17 语义

- **新判据 `element_copyable`**（`l-hir` checker，局部实现）：`Copy` 类型，或无所有权的纯数据聚合——`枚举`/`结构体`/`数组`/`元组` 逐字段递归全部可复制纯数据；`CriticalSection` 类型名特判拒绝；`String`/`Vec`/`Shared`/`Cap`/`Atomic`/`Volatile`/`Mmio` 及含它们的聚合 → false；引用/裸指针/函数指针/闭包（env Copy）/dyn 本就是 `Copy` → true；递归深度 ≤16。
- **放行**（同 R15 读/写语义，元素按值复制）：
  - `for x in xs`：`Vec<T>`/`[T;N]`/`&[T]`/`&[T;N]` 且 `T` 可复制纯数据（含 `Color`/`Msg`/`Option<i64>`/`Result`/`Wrap`/`[Color;2]` 等纯数据结构体/数组）；循环变量只读拷贝（`let d = c` 可读；改写 `E-ASSIGN-IMMUTABLE`；`drop(c)` → `E-DROP-COPY` 不清洗无堆资源值）。
  - `v[i]` 读与写（`v[0]`/`v[0] = Color::Green`；`&Vec<T>`/`&mut Vec<T>` 引用链下标同规则，写仍受可变性/借用检查约束）。
  - `v[a..b]` 切片（`&[T]` 视图；可下标、`for c in v[a..b]`）。
  - `vec_get(v, i)` 返回纯数据枚举/结构体值；`s[0]` 切片下标。
- **仍拒绝（`E-UNSUPPORTED`，文案保留「不是 Copy」关键词）**：`Vec<String>`/`[String;2]`/`Vec<Vec<i64>>`/含 `String` 结构体 `Pair`/含 `String` 枚举 `Bad`/`Vec<Bad>`/`Vec<Pair>` 的 for-each、下标、切片、`vec_get`；`Shared<非纯数据>`、`Shared<&T>` 等 R16 规则不变。
- **未扩展（明确边界）**：`vec_retain` 仍只支持 `Copy` 元素（`Vec<Color>` 仍 `E-UNSUPPORTED`，避免回调 ABI 与析构语义扩大；可用 `for i` + `vec_swap_remove`）；`vec_sort`/`vec_contains`/`vec_position` 白名单仍仅整数/bool/char/&str（枚举/结构体无 `==`/排序语义）；`vec_remove`/`vec_pop`/`vec_drain` 等原有行为不变；`is_copy(Enum)` 仍 false（枚举未变 Copy；`let b = a` 在 move 层仍位拷贝——v1 既有语义，`needs_drop(Enum)=false`）；数组下标读/写、`vec_set` 本来就无 Copy 门。
- **无新诊断码（仍 100）**、无新关键字/BI/EBNF（65）/样本；**只改 `l-hir` checker**（`element_copyable` + 5 处判定/文案）；lower/move_check/codegen/MIR 未改（这些路径本就按值复制/`VecGet`/`Index`，枚举/结构体整值读写已有 codegen）。
- **为什么安全**：纯数据聚合无堆资源、无 `Drop`（`drop` 被 `E-DROP-COPY` 拒绝）；按值复制 / 整值存储不产生第二个所有者；含所有权聚合仍被递归判据拒绝。

## 3. 实现落点

- **`crates/l-hir/src/check.rs`**：
  - 新增 `fn element_copyable(types, ty, depth)`（`Copy` 或纯数据嵌套聚合；`CriticalSection` 拒绝；深度 ≤16）。
  - `HirStmt::ForEach`：`!is_copy(e)` → `!element_copyable(e)`；文案「不是 Copy（也不是无所有权的纯数据枚举/结构体）；…暂不支持含所有权/引用的元素」+ help 加「或纯数据枚举/结构体」。
  - `Vec<T>` 下标（`Vec` 与 `&Vec`/`&&Vec` 引用链两处）：`is_copy` → `element_copyable`；文案「…不是 Copy（也不是无所有权的纯数据枚举/结构体），`v[i]` 下标暂只支持可复制纯数据元素」。
  - `v[a..b]` 切片：`is_copy` → `element_copyable`；文案「切片基的元素不是 Copy（也不是无所有权…）（`T`），`v[a..b]` 切片暂只支持可复制纯数据元素」。
  - `vec_get`：`is_copy` → `element_copyable`；文案同步。
- 未改：`l-mir`、`l-borrow`、`l-codegen-llvm`、诊断码表、EBNF/样本、R16 `shared_value_ok`（独立保留；两者判据类似但语义不同：`Shared` 拒绝引用，元素复制允许引用因 `Ref` 是 `Copy`）。
- **测试**：
  - 新 `crates/lanc/tests/enum_elements.rs` **3 项**：
    1. `pure_data_elements_for_each_index_slice_and_vec_get_run`：`Vec<Color>`（下标读、`v[0]=Color::Green`、`vec_get`、`v[0..2]`、`s[0]`、for-each Vec/切片）、`[Color;2]`（读写/for-each/切片）、`Vec<Msg>`、`Vec<Option<i64>>`、`Wrap` 数组/`Vec<Wrap>`/`vec_get`、for-each 内 `let d = c` 位拷贝读；`--run` 返回 0；
    2. `owned_elements_are_still_rejected`：7 负例（`Vec<String>` for-each、`[Bad;2]` for-each、`Vec<String>`/`Vec<Bad>` 下标、`Vec<String>` 切片、`Vec<Pair{String}>` `vec_get`、`Vec<Vec<i64>>` 下标）→ `E-UNSUPPORTED` +「不是 Copy」+ 点名类型；
    3. `pure_data_elements_keep_existing_type_boundaries`：for-each 改写绑定 `E-ASSIGN-IMMUTABLE`；`vec_sort(Vec<Color>)`、`vec_retain(Vec<Color>)` 仍 `E-UNSUPPORTED`。
  - 更新 R15 `foreach_ownership.rs`：移除 `Vec<Color>` 负例（R17 起允许）；其余 8 个含所有权负例保持；doc 注释改「含所有权/引用的元素」。
  - 更新 R16 `shared_enum.rs`：`[Color;2]` for-each 由「应拒」改「应通过」（`n == 3`）。
- 定向（2026-12-19 14:58–15:02）：`enum_elements` **3/3**、`foreach_ownership` 3/3、`shared_enum` 3/3（QEMU 5.17s）。
- precheck（2026-12-19 14:57–15:01，240.8s）：`l-frontend` **66**；`l-hir` + `l-borrow` **143** 全过；`checks` 364 passed + 1 ignored（含联动后）+ 18 个 shared/enum/foreach/field/const/layout 系 = **417 passed / 0 failed / 1 ignored**；合计 **626 passed / 1 ignored**（44 result 行）；`clippy -p l-frontend -p l-hir -p l-mir -p l-borrow -p lanc --all-targets -- -D warnings` → **0**。
- **官方本地全量门**（2026-12-19 15:01–15:12；main `1113001`（R16 状态提交）+ R17 改动；默认 target、串行、无并发全量门）：**exit 0 / 1424 passed / 0 failed / 6 ignored / 111 result 行 / 629.5s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1（2.00s）；**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；本轮探针临时目录 `man_r17_probe` 已清理）。
  - **并发/窗口如实记录**：门启动于 `1113001` + R17；门中 Lead/修复 AI 提交 `8365a7e`（ED-56 文档）、`1807c7b`（ED-56 文档；含本 R17 的 17 章改动）、`9c251d4`（285 文档 + `scripts/publish-artifacts.ps1` 发布脚本，无 Cargo 代码/测试）、`78683d2`（ED-56/57 文档；含本 R17 的三环改动）、`275ef87`（ED-55 文档）；R17 提交在其上，**代码/测试树与门树一致**；**1424 = 1421（R16 门）+ `enum_elements` 3**。
- **CI**：R11–R16 success（R15 `50455563304`；R16 `50456898780` success / release `50456898785` success）；280–284 success（284 `505805c`/`60d8a7d`/`96275a2`）；`8365a7e`/`1807c7b` CI success；`9c251d4`/`78683d2`/`275ef87` in_progress；**R17 推送后触发**（HEAD 为本轮状态提交；写稿时 pending；R18 核对回填）。
- **孤儿清理/提交**：**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；临时 `a.out` 文件为历史测试目录产物、无存活进程）；提交 **`e51b518`**（feature/docs：`l-hir/src/check.rs` + 新 `enum_elements.rs` + R15/R16 测试联动 + 本证据 + 手册 + P-33；7 文件 +422/−33；在 Lead `275ef87` 之上；R17 对 17/三环的文档改动随 Lead `1807c7b`/`78683d2` 入库）；状态提交（设计文档 05/21/22、交接、台账、HANDOFF、manifest + hash 回填）见 `git log`。

## 4. GAP-03 现状（R17 后）与下一步

- R14 字段级/部分 move ✅；R15 for-each 含所有权元素收口 ✅；R16 `Shared<T>` 纯数据枚举 ✅；**R17 纯数据枚举/结构体元素复制语义（for-each/Vec 下标/切片/vec_get）✅**。
- **GAP-03 仍 🟡**：剩余线程/`SpinLock`/`Mutex`/`Once`/SMP/litmus/happens-before 借用/可睡 Mutex/优先级/锁序/非 x86 ISR；`Vec` 元素级 **move**（owned 元素移出：`v[i]`/`vec_pop` 等 owned 语义；R17 只放行无所有权纯数据复制；`Vec<String>` 下标/for-each 仍拒，用 `vec_pop`/`vec_remove` 移出）；`Shared` 引用 T（需生命周期 → 先 OQ）；条件分支部分 move 流不敏感（R14 边界；需 drop flags + move_check 路径敏感）；泛型 move/Drop trait。
- **Gate-L 未过、无发布**；诊断码 100；P0 = GAP-03/07/25。
- **R18**：P0 GAP-03 收尾/OQ 设计评审（候选：`Shared<&T>` 生命周期/所有权设计 OQ（不实现，登记 19 章 OQ-U-07?）、线程/`SpinLock`/`Mutex`/`Once` 设计 OQ（泛型 GL-04b 前置）、`Vec` owned 元素 move/`Vec<String>` for-each 消费式迭代设计、条件分支流敏感 move 方案）；R18–R20 GAP-07 → R21 GAP-25 → R22–R25 GL-11b → R26–R29 GL-11c → R30–R31 GL-11d → R32–R33 GL-11f–k+GL-08/09/10 → R34–R40 手册/dogfood/契约/审计。
- 证据/台账：本文件、`docs/l9.5/mainline-40-rounds-2026-12-19.md`、21 §267；`HANDOFF.md`、`status/manifest.json`、`KNOWN_PITFALLS.md` P-33。
