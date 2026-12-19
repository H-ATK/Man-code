# GL-11c 主线 R38（2026-12-19）：`HashMap<i64, i64>` 第二刀——容量 API（`with_capacity`/`capacity`/`reserve`）+ 迭代式消费（`keys`/`values` → `Vec<i64>` 快照）

> 用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮” → **主线 R38/40**（GL-11c/GAP-30）。R36 落 `HashMap<i64, i64>` 第一刀（7 内建：new/insert/get/contains/remove/len/clear）。R38 补**容量预分配/查询/预留**与**迭代式消费**（无 `for` 迭代协议 → 用 owned `Vec<i64>` 快照；顺序未定义=探查序），并把新分配点纳入 `#[no_alloc]`/ISR/CS 拦截。**仍无通用键值/String 键/owned 值/`Entry`/`try_reserve`/容量收缩**；**GAP-30/GL-11c 仍 🟡、Gate-L 未过、无发布**。

## 1. 问题（R38 前）

- R36 只有 `hashmap_new`（懒分配、无容量控制）：无法预分配（批量插入会多次倍增）、无法查询容量、无容量预留；无法遍历/消费（无 `for` 协议、无 keys/values），调用方拿不到键值集合。
- 判断容量/迭代相关分配是否被 `#[no_alloc]`/ISR/CS 正确拦截的路径需要新增。

## 2. R38 交付（如实边界）

### 2.1 新内建（5 个）

| 内建 | 语义 | 分配/接收者 |
|---|---|---|
| `hashmap_with_capacity(n: usize) -> HashMap<i64, i64>` | 预分配表：`n=0` 不分配（`{null,0,0}`）；否则 `cap` = 最小 2 的幂且 `cap ≥ 8`、`cap*3 ≥ n*4`；`n > 2^60` → panic；malloc 失败 → panic | 可能 malloc（`#[no_alloc]`/ISR/CS 拦截） |
| `hashmap_capacity(m) -> usize` | 当前表槽数（cap） | **不分配**；只读（no_alloc 允许） |
| `hashmap_reserve(m, additional: usize)` | 确保 `cap*3 ≥ (len+additional)*4`；不足则反复 `grow`（倍增）；`additional > 2^60` 或 `len+additional > 2^60` → panic | 可能 malloc/增长；写接收者（`let mut`）；no_alloc/ISR/CS 拦截 |
| `hashmap_keys(m) -> Vec<i64>` | 键快照（owned `Vec<i64>`；`len` 等于当前元素数；**顺序未定义**=表探查序；空表 `{null,0,0}` 不分配） | 可能 malloc；只读接收者；no_alloc/ISR/CS 拦截 |
| `hashmap_values(m) -> Vec<i64>` | 值快照（同上） | 同上 |

- 接收者按 place（同 R36 风格）：`hashmap_reserve(m, n)` 要求 `let mut`（`&m` 活跃 → `E-BORROW-CONFLICT`）；`capacity`/`keys`/`values` 只读（`&m` 活跃期允许）。`with_capacity` 无接收者、结果类型须 `HashMap<i64, i64>` 上下文（否则 `E-INFER-AMBIGUOUS`/`E-TYPE-MISMATCH`）。`keys`/`values` 结果类型 `Vec<i64>`（错 → `E-TYPE-MISMATCH`）；非尾丢弃调用 → 既有 `E-UNUSED-RESULT`。
- **快照/空表/clear**：空表或 `clear` 后 → `Vec` len 0（`{null,0,0}`，不分配）；`clear` 保留表缓冲 → `capacity` 不变；`keys`/`values` 不修改 map（`len`/内容不变）。
- **运行时**（`@__man_hashmap_*`，仅用到时发；在 R36 helpers 后追加）：
  - `@__man_hashmap_with_capacity(i64 n) -> {ptr,len,cap}`：`n=0` → `{null,0,0}`；否则算 `cap`（8 起、倍增到 `cap*3 ≥ n*4`；`n>2^60`/`cap>2^60` → panic）、malloc `cap*24`、清零 state、返回 `{ptr,0,cap}`。
  - `@__man_hashmap_reserve(ptr map, i64 additional)`：循环 `grow` 直到 `cap*3 ≥ (len+additional)*4`；`additional>2^60` 或 `len+additional>2^60` → panic（防溢出）。
  - `@__man_hashmap_capacity(ptr map) -> i64`：`load cap@16`。
  - `@__man_hashmap_snapshot(ptr map, i1 want_values) -> Vec<i64>`：`len==0` → `{null,0,0}`（不分配）；malloc `len*8`；扫描 cap 项（state==1）把 key（`want_values=false`）或 value（`true`）拷到 `buf[j*8]`；返回 `{buf, len, len}`（`cap=len`）；malloc 失败 → panic。
- **Drop/分配规则**：快照返回 owned `Vec<i64>` → 绑定 `let` 时按 Vec 自动 Drop（free 缓冲）；`with_capacity`/`reserve`/`keys`/`values` 计入 `alloc_usage`（`#[no_alloc]`/ISR 报 `E-UNSUPPORTED`）与 CS 效果（`E-CS-EFFECT`：`hashmap_with_capacity`/`hashmap_reserve`/`hashmap_keys`/`hashmap_values` 可能分配）；`hashmap_capacity` 不分配（no_alloc 可用）。
- **实现落点**：`l-hir/src/{hir,resolve,check}.rs`（`HashMapBuiltin::{WithCapacity,Capacity,Reserve,Keys,Values}` + 5 内建名 + 5 检查臂）；`l-mir/src/{mir,lower,print,verify,dce}.rs`（5 `Rvalue::HashMap*`；`rvalue_ty`/`collect_operands`/CS 分配/`alloc_usage`；DCE 操作数/纯性）；`l-borrow/src/{check,move_check}.rs`（写/读接收者、操作数、借用事实）；`l-codegen-llvm/src/emit.rs`（4 helper + 5 代码臂 + `uses_hashmap`）。**无新诊断码（100）/关键字/EBNF/样本**。
- **仍不做/边界（如实）**：`try_reserve`（需非 panic 分配失败路径）；`Entry` API；`for` 迭代协议/`iter`/`retain`/`drain`；`String`/其他整数/`bool` 键、owned 值；`shrink_to_fit`/`capacity` 精确值承诺（只保证 `≥` 需求）；快照顺序未定义（探查序，不保证稳定/插入序）；快照 O(len) 分配 + O(cap) 扫描；作为**非绑定临时值**的 owned 中间值 Drop 规则沿用既有 String/Vec 语义（推荐 `let` 绑定；非尾丢弃 → `E-UNUSED-RESULT`）；`Vec<HashMap<..>>` 的 `vec_get` 仍按非 Copy 元素拒绝；哈希固定 i64 混合（非加密/无随机种子）；缺键 `get` 走通用 `@l.panic`；单线程语义；`&HashMap` 参数上调用内建需 `*m` 解引用（place 语义，同 Vec）；完整 std/async/TLS/threads 仍缺（GAP-30/GL-11c 🟡）。
- **仍缺（GAP-30/GL-11c）**：HashMap 通用键值/`Entry`/`for` 迭代/`try_reserve`/`shrink_to_fit`；`Box` 剩余（`box_set`/非 Copy `*b=`/`Box<dyn Trait>`/模式解构）；完整 std 系统子集（`BTreeMap`/`Rc`/`Arc`/`CStr`/`c"..."` 等）；async/事件循环；TLS/threads；core/alloc/std crate；host std/allocator 泛型/PlatformSpec。

## 3. 测试与证据

- `crates/lanc/tests/hashmap.rs` 新增第 4 项 **`hashmap_capacity_reserve_and_snapshots`**（hashmap 3→**4 项**，3.64s）：
  - 正向（`--check` 0 + `--run` 0，22 断言）：`with_capacity(10)` → len 0、cap ≥ 10；插入 10；`reserve(100)` → cap ≥ 110、len 不变；再插到 110；`keys`/`values` 各 110 → `vec_sort` 后逐项 `vec_get` 校验键 `0..110` / 值 `2i+1`；快照后 map 内容/len 不变；空表 `keys/values` len 0、`capacity==0`；`with_capacity(0)` → cap 0、len 0；`clear` 后 len 0、cap 仍 ≥110、`keys` 空；clear 后复插 1 项 → `values` len 1 值 77；`#[no_alloc]` 的 `cap_noalloc(&HashMap)` 用 `hashmap_capacity(*m)` 返回 ≥1。
  - **IR 证据**：`@__man_hashmap_with_capacity`/`reserve`/`capacity`/`snapshot` + 调用点（`call { ptr, i64, i64 } @__man_hashmap_with_capacity`、`... @__man_hashmap_snapshot`、`call void @__man_hashmap_reserve`、`call i64 @__man_hashmap_capacity`）+ `call ptr @malloc` + `call void @free`；**MIR 证据**：`hashmap_with_capacity(`/`hashmap_capacity(`/`hashmap_reserve(`/`hashmap_keys(`/`hashmap_values(`。
  - 11 负例：`with_capacity` 无上下文（`E-INFER-AMBIGUOUS`）、结果类型错（`E-TYPE-MISMATCH`）、容量 `i32`（`E-TYPE-MISMATCH`「容量需要 `u64`」）、`reserve` 非 `let mut`、`&m` 期 `reserve`（`E-BORROW-CONFLICT`）、`keys` 接收者错、`keys` 结果类型错（`Vec<i64>`→`i64`）、非尾丢弃 `keys`（`E-UNUSED-RESULT`）、`reserve` arity（`E-CALL-ARITY`）、`no_alloc` 里 `keys`、`no_alloc` 里 `reserve`（均 `E-UNSUPPORTED`）。
  - 正例 2：`&m` 活跃期 `capacity/keys/values` 只读允许（run 0）；`#[no_alloc]` 里 `hashmap_capacity(*m)` 允许（run 0）。
- 回归：`hashmap` 4/4（3.64s）；`checks`/`user_*`/`cap_lifecycle`/`move_borrow`/`enum_drop`/`box_heap`/`test_cmd`/`cli` 等由 precheck/官方门复核。
- 测试总数：R37 1495 + `hashmap` 1 = **1496**（+修复 AI 窗口 Cargo 测试若有，以门为准）。
- **precheck**（2026-12-20 00:01–00:06，**242.6s**；树 `6d53877`（313 收尾：仅 docs；Cargo `46812ea` 已 touch `tests/dap.rs`）+ R38）：`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 单测、`--bin lanc`、`lanc`（`checks`+`hashmap`+`user_copy`+`user_range`+`user_ptr`+`audit_cap`+`cap_lifecycle`+`move_borrow`+`enum_drop`+`box_heap`+`test_cmd`+`cli`）全过 → **47 result 行 / 762 passed / 0 failed / 1 ignored**；`clippy`（7 crate `--all-targets -D warnings`）**0**；`fmt --check` 全仓 **0**；`hashmap` 4/4（3.64s）。
- **官方门（2026-12-20 00:06:06–00:13:54，开跑 HEAD `6d53877`（313 收尾：仅 docs；树含 313 `46812ea` `tests/dap.rs` 时序加固，已 touch）+ R38；默认 target、串行；门末 HEAD 仍 `6d53877` → 门期间无其他提交、代码/测试树一致）**：**exit 0 / 1496 passed / 0 failed / 6 ignored / 123 result 行 / 467.8s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1（1.87s）；**门后孤儿 0**；**1496 = R37 最终 1495 + `hashmap` 4th 1**（= R33 1478 + cap_lifecycle 3 + cap_qemu 1 + 306 dap 1 + 307 dap 2 + 生成式 1 + 308 cli 1 + 309 cli 1 + 310 cli 2 + 311 cli 1 + hashmap 4 + user_copy 1）；conformance 14/14（95.71s）；**门期间无其他提交**。
- **CI**：R11–R37、280–313 基本 success（**R37 `74d8779`（含 `d4612ba`）ci `50508051924` success / release `50508052023` cancelled（并发取消，非失败）**；`a16dcc9` ci `50508082499` success；312 `9ce1587`/`da81cd0` ci success；311 `5f6819e` ci/release success；311 收尾 `9538a0b`（docs-only）ci failure 已由修复 AI 313 定位并修复（`dap_disconnect_keep_debuggee_runs_free` 时序 flaky，非 Drop kill）；313 `46812ea` ci `50508393901` success / release `50508393867` in_progress、`6d53877` ci `50508479858` success）；**R38 推送后触发（写稿时 pending；R39 回填）**。
- **提交/孤儿**：**门后孤儿 0**；提交 **`8a994c5`**（20 文件 +805/−13；在 `6d53877` 之上；含容量/快照全链路 + 测试 + 证据 + 22/17/三环/03/18/手册/P-56）+ 状态提交（21/台账/HANDOFF/manifest/交接 + hash 回填）。

## 4. GAP-30 / GL-11c 现状与下一步

- R38 后：`HashMap<i64,i64>` 12 内建（R36 7 + R38 5）；仍有通用键值/`Entry`/`for`/`try_reserve`/`shrink_to_fit` 未做；`Box`/完整 std/async/TLS/threads 未做。**GAP-30/GL-11c 仍 🟡**。
- **R39 候选**：**GAP-03 细化**（多 owned 字段/变体部分绑定泄漏）；或 **GL-11c `Box` 补齐**（`box_set`/非 Copy `*b=`/模式解构）；或 **GAP-25 再下一刀**（证据进 CI / `-Os` 差分）；或 **GL-11a 剩余**（位域/const 泛型）；或 **GL-11d/11f–k**；或 GAP-07 第六刀（页表/validate 最小设计）。**R40**：收口（稳定树全量门 + 最终审计/报告）。**Gate-L 未过、无发布**；P0=GAP-03/07/25。
- 文档：本文件、22 GAP-30、17（L8/§3.7/GL-11c）、三环（L95/L188）、03 BI-30、18 §7 索引、手册、21 §288、`KNOWN_PITFALLS` P-56、台账、HANDOFF、manifest、交接。
