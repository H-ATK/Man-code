# P0 GAP-03 主线 R16（2026-12-19）：`Shared<T>` 支持纯数据枚举（聚合收口）

> **R17 后续更新（2026-12-19）**：R17 的 `element_copyable` 把纯数据枚举/结构体的 for-each/`Vec` 下标/切片/`vec_get` 放行；本文中「枚举仍非 Copy：for-each 仍拒」仅对含所有权元素成立（`shared_enum.rs` 的 `[Color;2]` for-each 已随 R17 改为应通过）；见 `docs/l9.5/gap-03-pure-data-elements-2026-12-19.md`、P-33。

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R16/40**（台账 R16–R17 = P0 GAP-03 剩余）。R14 字段级/部分 move、R15 for-each 保护已落；R16 做 23 §4.6 SYN-3 的「`Shared<T>` 聚合」：第 152/155 轮只允许标量/裸指针/Copy 结构体/数组/元组，**枚举一律拒绝**（哪怕 `Color`/`Msg(i64)`/`Option<i64>`）。R16 放宽到纯数据枚举。

## 1. 问题（R16 前实测）

- `shared_new(Color::Red)` → `E-UNSUPPORTED`：「`Shared<T>` v1 只支持可 Copy 的纯数据 T（标量/裸指针/Copy 结构体/数组/元组），这里是 `Color`」。
- 原因：`shared_value_ok` 的 `match` 没有 `TyData::Enum` 臂（落入 `_ => false`）；而 v1 `is_copy(Enum)=false`（避免复制丢变体信息，`let b = a` 在 move 层因 `needs_drop(Enum)=false` 仍是位拷贝）。
- 纯数据枚举（`Color`/`Msg { Idle, Move(i64), Pair(i64,i64) }`/`Option<i64>`/`Result<i64,u8>`/嵌套枚举）**没有堆所有权**；读是整值拷贝、写是整值替换——与 Copy 结构体/数组同理安全。`Shared<T>` 的正确判据是「递归纯数据」，不是 `is_copy` 标签。

## 2. R16 语义

- `Shared<T>` 的 T 允许：标量/裸指针/**纯数据结构体**/数组/元组/**纯数据枚举**（R16 新增；含 unit 变体、带纯数据载荷变体、`Option`/`Result`、枚举载荷里再嵌枚举/结构体/数组/元组、结构体/数组/元组里嵌枚举）。
- **仍拒绝（`E-UNSUPPORTED`）**：含 `String`/`Vec`/引用/`Atomic`/`Volatile`/`Mmio`/`Cap`/`Shared`/`CriticalSection` 载荷的枚举（递归检查）；含这些的（嵌套）结构体/数组；`Shared<&T>`、`Shared<CriticalSection>` 等。
- **读/写语义**：`shared_read(s, &cs)` 返回枚举**整值**（volatile load，`%enum.N` 布局 tag+payload）；`shared_write(s, &cs, v)` 整值替换（volatile store）；`match`/字段/下标/比较按普通枚举值；`Shared<T>` 仍非 Copy、仍需 `&CriticalSection` 令牌、无令牌/错写类型/错读赋值仍 `E-TYPE-MISMATCH`。
- **枚举仍非 Copy**：`is_copy(Enum)=false` 不变（R15 `for-each` 仍拒 `[Color;2]`；`Shared<Color>` 可用不代表枚举变 Copy）。
- **无新诊断码（仍 100）**、无新关键字/BI/EBNF（65）/样本；**lower/codegen/MIR 未改**（`VolatileRead/Write` 本来通用，codegen 按 `llvm_ty` 发 `load/store volatile %enum.N`）；只改 `l-hir` checker 的 `shared_value_ok` + 文案/help。
- **边界**：`Shared` 的 T 仍按整值拷贝（`Shared<BigStruct>` 也是整值 volatile）；`Shared<*mut T>` 仍可用（裸指针纯数据）；`Shared<&T>` 仍拒绝（生命周期无法证明）；SMP/锁仍属后续（SYN-4..7）。

## 3. 实现落点

- **`crates/l-hir/src/check.rs`**：
  - `shared_value_ok` 新增 `TyData::Enum(id)`：`enum_def(id)` 所有变体 `fields` 递归 `shared_value_ok`（空载荷通过）→ `unwrap_or(false)`；文档注释更新（枚举=tag+payload 整值，非 Copy 仅防复制丢变体；含堆/引用/令牌载荷枚举仍拒）。
  - `shared_new` 的 `E-UNSUPPORTED` 文案：「`Shared<T>` v1 只支持纯数据 T（标量/裸指针/结构体/数组/元组/枚举；递归不含引用/String/Vec/Atomic/令牌），这里是 `X`」；help 同步。
- 未改：`l-mir`、`l-codegen-llvm`、`l-borrow`、诊断码表、EBNF/样本。
- **测试**：新 `crates/lanc/tests/shared_enum.rs` **3 项**：
  1. `shared_pure_data_enums_compile_and_emit_volatile`：`--check` 通过（Color/Msg/Wrap/Option/Result/[Color;2]/Outer 嵌套枚举）；`--emit-ir` 断言 `load volatile %enum.`+`store volatile %enum.`、`load/store volatile %struct.`（Wrap）、`pushfq`/`popfq`；无令牌读 `E-TYPE-MISMATCH`；错写（`Shared<Color>` 写 i64）`E-TYPE-MISMATCH`；读回赋 i64 `E-TYPE-MISMATCH`；`[Color;2]` for-each 仍 `E-UNSUPPORTED`「`Color` 不是 Copy」（枚举仍非 Copy）。
  2. `non_pure_enum_payloads_are_still_rejected`：8 个负例——`Bad { B(String) }`、`Ev { V(Vec<i64>) }`、`Er { R(&u64) }`、`Ec { T(CriticalSection) }`、结构体含 `Bad`、`[Bad;2]`、`Shared<&u64>`、`Shared<CriticalSection>` → `E-UNSUPPORTED` + 「纯数据」+ 点名类型。
  3. `shared_pure_data_enums_roundtrip_in_qemu`：x86_64 freestanding QEMU 实跑——令牌内 `shared_new/read/write` Color→Green、Msg Move(9)→Pair(3,4)、Wrap(Msg+[i64;2])、Option Some(7)→None、Result Ok(3)→Err(4)、`[Color;2]`、嵌套 Outer；全部一致 → 串口 `BLE`、QEMU 存活。
- 定向（2026-12-19 14:41–14:46）：`shared_enum` **3/3**（QEMU 测试 5.21s）。
- precheck（2026-12-19 14:42–14:46，206.9s）：`l-frontend` **66**；`l-hir` + `l-borrow` 回归全过（143）；`checks` 363 passed + 1 ignored + 17 个 shared/foreach/field/const/layout 系 = **414 passed / 0 failed / 1 ignored**；合计 **623 passed / 1 ignored**（43 result 行）；`clippy -p l-frontend -p l-hir -p l-mir -p l-borrow -p lanc --all-targets -- -D warnings` → **0**。
- **官方本地全量门**（2026-12-19 14:46–14:53；main `505805c`（修复 AI 284 发布/打包）+ R16 改动；默认 target、串行、无并发全量门）：**exit 0 / 1421 passed / 0 failed / 6 ignored / 110 result 行 / 398.2s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl check 过；QEMU boot smoke 1 + H1 fuzz 1（H1 1.86s）；**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；本轮探针临时目录 `man_r16_probe` 已清理）。
  - **并发/窗口如实记录**：门启动于 `505805c` + R16；门中 Lead/修复 AI 提交 `58e6e6b`（ED-54 文档）、`60d8a7d`（`release.yml` 仅发布 CI）、`2363170`（ED-55 文档）、`96275a2`（repair-284 文档）——**均无 Cargo 代码/测试改动**；R16 提交在其上，**代码/测试树与门树一致**；**1421 = 1418（R15 门）+ `shared_enum` 3**。
- **CI**：R11–R13 success（`50446948545`/`50448743495`/`50450364170`）；R14 `50452356312` success；R15 **`50455563304` success**（release `50455563280` success；**`fcf432d`/`4e66088`（R15 前）失败 = 旧 workspace 镜像，R15 修复后转绿**）；280–283 success（282 `50452615321`、283 `50454031129`）；284 `505805c` CI `50455598605` **success**（release `50455598540` success）；`58e6e6b`/`60d8a7d`/`2363170`/`96275a2`（文档/发布，R16 前）in_progress；**R16 推送后触发**（HEAD 为本轮状态提交；写稿时 pending；R17 核对回填）。
- **孤儿清理/提交**：**门后孤儿 0**（候选进程仅 DSH 自身；未杀任何测试进程；临时 `a.out` 文件为历史测试目录产物、无存活进程）；提交 **`6ec6da9`**（feature/docs：`l-hir/src/check.rs` + 新 `shared_enum.rs` + 本证据 + 手册 §9.5 + P-32；5 文件 +651/−12；在 `96275a2` 之上）；状态提交（设计文档 17/21/22/23、三环、交接、台账、HANDOFF、manifest + hash 回填）见 `git log`。

## 4. GAP-03 现状（R16 后）与下一步

- R14 字段级/部分 move ✅；R15 for-each 非 Copy 收口 ✅；**R16 `Shared<T>` 纯数据枚举 ✅**。
- **GAP-03 仍 🟡**：剩余线程/`SpinLock`/`Mutex`/`Once`/SMP/litmus/happens-before 借用/可睡 Mutex/优先级/锁序/非 x86 ISR；`Vec` 元素级 move 全建模（现为拒绝 + `vec_pop`/`vec_remove` 显式移出）；`Shared` 引用 T（`Shared<&T>` 仍拒）；条件分支部分 move 流不敏感（R14 边界）；泛型 move/Drop trait。
- **Gate-L 未过、无发布**；诊断码 100；P0 = GAP-03/07/25。
- **R17**：P0 GAP-03 收尾/下一刀（候选：`Shared` 非 Copy 聚合/`Shared<&T>` 设计评估（需生命周期，写 OQ 不猜）、`Vec` 元素级 move、条件分支流敏感、线程/`SpinLock`/`Mutex`/`Once` 先出设计/OQ（泛型 GL-04b 未做）、非 x86 ISR（`E-ISR-TARGET` 已拒，目标支持需 codegen））；R18–R20 GAP-07 → R21 GAP-25 → R22–R25 GL-11b → R26–R29 GL-11c → R30–R31 GL-11d → R32–R33 GL-11f–k+GL-08/09/10 → R34–R40 手册/dogfood/契约/审计。
- 证据/台账：本文件、`docs/l9.5/mainline-40-rounds-2026-12-19.md`、21 §266；`HANDOFF.md`、`status/manifest.json`、`KNOWN_PITFALLS.md` P-32。
