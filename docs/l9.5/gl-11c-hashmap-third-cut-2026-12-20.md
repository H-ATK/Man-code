# GL-11c / GAP-30 第三刀（B2-R2）：`HashMap` Entry-lite + 缩容 + 不 panic 预留——`hashmap_get_or_insert(m, key, default)` / `hashmap_shrink_to_fit(m)` / `hashmap_try_reserve(m, additional) -> bool`

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R2（用户 2026-12-20 约 21:5x：清除旧批次待发送自动目标、重新开 40 轮 B2 R1–R40、每轮结束自动下一轮）；前置 R36（HashMap 第一刀）、R38（容量 API + keys/values 快照）；R1 基准/证据重采（`4dd21e9`/`ab6fbe3`）；起点 HEAD `ab6fbe3`。
> 性质：**borrow/codegen 轮**（HIR 内建 + 检查 + MIR 降级/验证/借用/move/effects + LLVM helper）→ 按 D91 本地 **precheck + 全量门 + 完整 conformance**（一轮一次稳定树门）。
> 诊断码仍 **102**；内建名仍 **32 行**（BI-30 `HashMap` 行内新增 3 个函数名）；**测试 1655 → 1656（+1：`hashmap.rs` 4→5）**；无新诊断码/新关键字。

## 1. 背景（B2-R2 前）

GL-11c / GAP-30 `HashMap<i64, i64>` 已有：`new/insert/get/contains/remove/len/clear/with_capacity/capacity/reserve/keys/values`（R36/R38）。
仍缺（复查 22/17/三环与 `03` BI-30）：
- **Entry-lite**：常见「取不到就插入默认值并返回」需要 `contains`+`get`+`insert` 三段手写（且要避免覆盖已有值）；`hashmap_get_or_insert` 一次调用完成（存在→返回旧值、不覆盖；缺键→插入 default 并返回 default）。
- **缩容**：`hashmap_clear` 保留表缓冲、`hashmap_remove` 不缩表 → 大表删空后内存不还；缺 `hashmap_shrink_to_fit`。
- **不 panic 的预留**：`hashmap_reserve` 溢出/过大/分配失败 → panic；缺 `hashmap_try_reserve`（失败返回 `false`、表不变；与 `vec_try_reserve`/`string_try_reserve` 一致）。

## 2. 实现（R2）

### 2.1 内建与检查（`l-hir`）
- `HashMapBuiltin` 新增：`GetOrInsert`、`ShrinkToFit`、`TryReserve`（`crates/l-hir/src/hir.rs`）；名字解析 `hashmap_get_or_insert` / `hashmap_shrink_to_fit` / `hashmap_try_reserve`（`resolve.rs`）。
- 检查（`check.rs`）：
  - `hashmap_get_or_insert(m, key, default) -> i64`：3 参；`m` 必须 `HashMap<i64,i64>` 且**可变地点**（`let mut`）；key/default 必须 `i64`；结果 `i64`。
  - `hashmap_shrink_to_fit(m) -> ()`：1 参；`m` 可变地点；结果 unit。
  - `hashmap_try_reserve(m, additional) -> bool`：2 参；`m` 可变地点；`additional: usize`；结果 `bool`。
- 诊断沿用既有码：参数个数 `E-WRONG-ARITY`、类型/可变地点 `E-TYPE-MISMATCH`；无新码。

### 2.2 MIR（`l-mir`）
- `Rvalue` 新增 `HashMapGetOrInsert { map, key, default, ret }`、`HashMapShrinkToFit { map, ret }`、`HashMapTryReserve { map, additional, ret }`（`mir.rs`）；`lower.rs` 降级（`map` 地点、key/default/additional 操作数）。
- `print.rs`（`hashmap_get_or_insert(m, k, d)` / `hashmap_shrink_to_fit(m)` / `hashmap_try_reserve(m, a)`）、`verify.rs`（ret 类型、操作数、**分配效果**：CS 临界区禁用 + `#[no_alloc]` 视为分配；try_reserve/shrink/get_or_insert 都会 malloc）、`dce.rs`（永不纯删；标记 map 写 + key/default/additional 读）。
- 借用（`l-borrow/src/check.rs`）：`get_or_insert` 写 map + 读 key/default；`shrink_to_fit` 写 map；`try_reserve` 写 map + 读 additional；借用事实/操作数收集同步。
- move（`move_check.rs`）：`get_or_insert` 检查 map/key/default；`shrink_to_fit` map；`try_reserve` map/additional（i64 标量无 move）。

### 2.3 LLVM helper（`l-codegen-llvm/src/emit.rs`）+ 代码生成
- 新 helper（IR 文本；`@__man_hashmap_*`；沿用 24B 表项 `key@0/value@8/state@16`、`@__man_hashmap_hash`、开放寻址/墓碑）：
  - `@__man_hashmap_get_or_insert(ptr %map, i64 %key, i64 %val) -> i64`：`contains` → 有则 `get` 返回旧值；无则 `insert` 并返回 `%val`（复用既有 helper，语义 = 不覆盖已有键）。
  - `@__man_hashmap_shrink_to_fit(ptr %map)`：`len==0` → `free` 旧表并置 `ptr=null, cap=0`（`cap==0` 时 no-op）；`len>0` → 算满足 `cap*3 >= len*4` 的最小 2 的幂（≥8）；若 `>= 当前 cap` 则 no-op；否则分配新表、清零 state、重插旧 used 项、free 旧表、更新 `ptr/cap`；分配失败 `panic`（与 Vec/String `shrink_to_fit` 一致）。
  - `@__man_hashmap_try_reserve(ptr %map, i64 %additional) -> i8`：像 `reserve` 但**不 panic**——`additional`/`len+additional` 过大（> 2^60）→ `0`；容量已够 → `1`；否则尝试倍增新表（`0→8`，超过 2^60 或 `malloc` 返回 null → `0`，旧表有效）；成功重插/换表后继续检查 → `1`。
- 代码生成：`uses_hashmap` 列表 + 3 个 Rvalue 分支（`call i64/i8/void`）；`TryReserve` 返回 i8（bool）与 `contains` 同。
- **未改**：既有 `insert/get/contains/remove/len/clear/with_capacity/capacity/reserve/keys/values` 与 `grow` 逻辑（新 helper 自包含；不重构既有 grow，降低回归面）。

## 3. 测试（`crates/lanc/tests/hashmap.rs` 4 → 5）

新 `hashmap_entry_lite_shrink_and_try_reserve`（运行 `--run` 期望 exit 0 + 2 个 `--check` 静态负例）：
- **get_or_insert**：缺键 `5→50` 返回 50、len=1、`get==50`；再调 `get_or_insert(m, 5, 999)` 返回旧值 50、**不覆盖**（`get==50`、len 仍 1）；缺键 `7→70` 返回 70、len=2。
- **try_reserve**：`hashmap_try_reserve(m, 100)` → true 且 `capacity >= 102`；随后插入 0..100（100 键）后 len=100、`get(5)==16`、`get(7)==22`；过大（`1152921504606846977usize`）→ **false、不 panic**，`capacity`/`len`/`get(5)` 均不变。
- **shrink_to_fit**：插 200（0..200，值 `i*2`）、删 190 → len=10；`cap_big`（200 键后的容量）→ shrink 后 `cap_small == 16`（10 键最小：`16*3=48 >= 40`，`8*3=24 < 40`）且 `< cap_big`；190..199 的 `get==i*2` 全对；再插 100 键（1000..1100）→ len=110、`get(1099)==99`（缩后再增长正常）。
- **空表 shrink**：插 2 删 2 → len=0、`cap>0`；shrink → `cap==0`、len=0；再插 `9→90` 正常（`get==90`、len=1）。
- **静态 1**：非 `let mut` 的 `hashmap_get_or_insert(m, ...)` → `--check` exit 1 + `E-TYPE-MISMATCH` + 「要修改 HashMap」。
- **静态 2**：`#[no_alloc]` 函数里调用 `hashmap_shrink_to_fit`/`hashmap_try_reserve` → `--check` exit 1 + `E-UNSUPPORTED` + `no_alloc`（分配效果拦截）。
- 既有 4 测试（运行/IR 证据、缺键 panic + no_alloc、静态规则/借用/move、容量/reserve/快照）全过 → `hashmap` 5/5。

## 4. 回归、precheck、门、提交（回填）

- 测试数：1655 → **1656**（+1）；`evidence-counts.ps1 -Update`：bins=123、tests=1660、ignored=6、cargo-passed=1654、门预期=**1656**（=1654+2 显式 ignored 重跑）= `manifest.tests` ✓；诊断码 **102**；内建名 **32 行**（BI-30 行内 +3 函数名）。
- **precheck（2026-12-20 22:07:44–22:12:27，≈283.4s；开跑 HEAD `ab6fbe3`（B2-R1 收口；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）+R2）**：musl 0、crates（l-frontend/l-types/l-hir/l-mir/l-borrow/l-codegen-llvm 全测）0、lanc 定向（hashmap/checks/real_bench/target32_layout/init_flow/partial_init/replace_drop/array_init）0、clippy 0、fmt 0、`evidence-counts -CheckOnly` 0 → **50 行 / 742 passed / 0 failed / 1 ignored**（`checks` 383/1 ignored 等；未含 conformance 15；`hashmap` 5/5）。注：precheck 为「本地快速预检」；borrow/codegen 轮按 D91 仍跑完整门（见下）。
- **官方门尝试 1 通过（2026-12-20 22:12:27–22:24:23，≈716.0s；开跑 HEAD `ab6fbe3`（B2-R1 收口；树含 R2 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1656 passed / 0 failed / 6 ignored / 140 行 / 716.0s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；**`checks` 383/1 ignored、`conformance` 15（完整）**、`hashmap` 5、`target32_layout` 3、`init_flow` 5、`real_bench` 4、`grammar_contract` 5、`dap` 107、`cli` 64、`bin` 68、`lsp` 8、`fmt` 7、`test_cmd` 26 等；**新增 `evidence counts (claims vs snapshot)` 步骤在门内执行 → `EVIDENCE COUNTS OK`**。**P-51**：窗内无提交（`ab6fbe3..HEAD` 空；修复 AI 窗口 423–462 已收尾待命）→ 无需 P-51 复跑（门即稳定树）→ **最终 1656 = 门 1656 + 0**（R1 1655 + `hashmap` +1）。**D91 实测**：precheck 1 次 + 门 1 次；无门重试/无并发 flake；门 716.0s（较 R22 864s/R21 884s 短）；一次通过；conformance 完整（140 行含 15 conformance 测试）。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R2 改动在门快照工作树内）；见上。
- 最终：**1656 = 门 1656 + 0**。
- **提交**：**`6fda585`**（21 文件 +769/−19：l-hir 3、l-mir 5、l-borrow 2、l-codegen-llvm/emit.rs、hashmap.rs、evidence-counts.json、R2 证据、P-81、21 §314、03/18/22/17/三环）+ 状态提交（HANDOFF/交接/manifest/台账回填）；**门后孤儿 0**。
- CI：R1 `ab6fbe3` ci success（release 未触发：B2-R1 为工具/证据/文档提交；R22 `44a02eb` ci success + release success）；修复 AI 423–462 已收尾；**R2 `6fda585` 推送后 pending（B2-R3 回填）**。

## 5. 边界（如实）与后续

- 仍**仅 `HashMap<i64, i64>`**：其他键/值类型（`String` 键、`String` 值、struct 值、`HashMap<K,V>` 泛型）→ 仍 `E-UNSUPPORTED`（GL-11c 后续）；无 `Entry` 枚举/`or_insert_with` 闭包（`get_or_insert` 只做默认值直插；`or_insert_with` 需闭包 + 键存在才不求值 → 后续）；无 `for (k,v) in m`（仍 keys/values 快照 + 下标）；无 `HashMap` 的 `try_with_capacity`；`shrink_to_fit` 为一次性缩到最小（不保证后续不增长）；`try_reserve` 失败仅覆盖过大/分配失败（OOM 路径在宿主 malloc 下不触发，仅测过大分支）；helper 表项布局/哈希/墓碑不变。
- 仍未做（D90 全部 1.0 必做）：R21 评审首候选混合路径修复（`if c { drop(s) } else { s = new }` 保守 E-DOUBLE-DROP；`if c { drop(s) }` 可能泄漏）；GAP-03 字段级运行时 drop 标志/FnMut/FnOnce/动态下标移出/`*r` 引用 T/自定义迭代器/`&mut` 引用写非 Copy 字段/元组源语法；GAP-07 validate/EFAULT/页表/CR3/32 位 String-Vec-HashMap 运行期（`malloc` ABI：R2 探针发现 32 位 helper 仍 `call @malloc(i64)` 而 riscv32 C ABI `size_t=i32` → 需 `size_t` 宽度对齐 + 测试分配器，另立轮）/32 位堆/cap_revoke_all(domain)/TOCTOU/DMA；GAP-25 H3/连续夜间/Linux 宿主全量/多机 RSS/parser 形式等价；GL-11c 剩余（HashMap 键值/Entry/for/try_with_capacity；Box 剩余；std/async/TLS/threads）；GL-04b、GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-30/GL-11c 仍 🟡；GAP-03/07/25 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1656**。
