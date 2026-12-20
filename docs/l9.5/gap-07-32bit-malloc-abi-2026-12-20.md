# GAP-07 第十二刀：32 位 `malloc` ABI 对齐（`@malloc(i32)` + `@__man_alloc_bytes`）+ Vec 下标 len 偏移固定 8 + freestanding helper 顺序；riscv32 QEMU 五档 `String`/`Vec`/`HashMap`/struct/drop 运行期

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R3（用户 2026-12-20 约 21:5x：清除旧批次待发送自动目标、重新开 40 轮 B2 R1–R40、每轮结束自动下一轮）；前置 R22（32 位固定表示布局）、B2-R2（HashMap 第三刀；其探针撞出本轮 3 个缺陷）；起点 HEAD `3ae47f2`。
> 性质：**codegen/ABI 轮** → 按 D91 本地 **precheck + 全量门 + 完整 conformance**。
> 诊断码仍 **102**；内建名仍 **32 行**；**测试 1656 → 1658（+2：`target32_heap.rs`）**；无新诊断码/新关键字。

## 1. 背景（B2-R2 探针 → R3）

R22 修了 32 位固定表示布局（`String`/`Vec`/`HashMap` 24B、`str`/`&str`/`&[T]`/`UserSlice` 16B、`Cap` 8B），但 32 位 `String`/`Vec`/`HashMap` **仍无运行期验证**（freestanding 无 malloc）。B2-R2 试做「测试内 bump 分配器」时撞出 3 个 32 位专属缺陷（R2 未交付、记 P-81；R3 修复并交付 QEMU 五档运行期）：

1. **`malloc` 大小参数 ABI 不一致**：32 位 C ABI `size_t` = i32（riscv32），而 helper 用 i64 算尺寸并 `declare ptr @malloc(i64)` / `call ptr @malloc(i64 X)`。
   - 真 32 位分配器（`ptr @malloc(i32)`）与声明不符；用户写 `#[no_mangle] extern "C" fn malloc(n: usize) *mut u8`（riscv32 得 `ptr @malloc(i32)`）时 clang 报 `invalid redefinition of function 'malloc'`——**即使签名匹配**：clang 对 `.ll` 输入里 **declare + define** 同名 libc 函数就报（C→IR 无 declare 则允许；最小 IR 复现：`declare ptr @malloc(i32)` + `define ptr @malloc(i32)` → error；只 define → OK）。
   - `free` 同理（declare+define 也报）；`malloc` 的 declare 还与用户定义冲突。
2. **`v[i]` 32 位越界误 panic**：`lower.rs` Vec 下标读/写把 len 偏移写成 `pointer_bytes`（32 位=4；64 位=8 碰巧对）。R22 固定 Vec = `{ ptr, i64 len@8, i64 cap@16 }`（24B）→ 32 位读 offset 4 的填充/垃圾当 len → `v[0]`/`v[299]` 都 panic（QEMU 首轮 `P`）。
3. **`@__man_string_from`/`@__man_alloc_checked` 排在 `_start` 前**：freestanding 链接脚本断言 `_start`==镜像基址（`.text` 顺序 = IR 定义顺序）；旧代码把这两个 helper 发在 `out` 开头 → 只要 freestanding 程序用 `String::from`/`alloc` 就 `ld.lld: 入口必须等于镜像基址：有符号排在 _start 前面`。

## 2. 修复（`l-codegen-llvm/src/emit.rs`、`l-mir/src/lower.rs`）

### 2.1 32 位 `malloc` ABI（`emit.rs`）
- 32 位（`pointer_bytes()==4`）：
  - `declare ptr @malloc(i64)` → `declare ptr @malloc(i32)`；
  - 所有 `call ptr @malloc(i64 X)` → `call ptr @__man_alloc_bytes(i64 X)`；
  - 追加内部包装器 `@__man_alloc_bytes(i64 %n)`：`%n > 4294967295` → `l.panic()`（**不静默截断**）；否则 `%n32 = trunc i64 %n to i32` + `call ptr @malloc(i32 %n32)`；
  - **仅当模块真有 `@__man_alloc_bytes` 调用才发包装器**（首版无条件发 → 纯 Cap/切片/无堆 freestanding 程序 `undefined symbol: malloc`；`target32_layout` 的 QEMU 用例抓到）。
- 64 位：**完全不变**（`declare ptr @malloc(i64)`、直接 `call ptr @malloc(i64 ...)`、无包装器）；宿主 IR/行为零变化。
- **用户自带分配器**：检测 `mir.fns` 里 `(no_mangle || is_extern_c) && name ∈ {malloc, free}` → 省掉对应 `declare`；调用 `@malloc(i32)` 解析到用户 `define ptr @malloc(i32 ...)`。要求：`malloc` 返回 `*mut u8`（C `void*`），`free` 参数 `*mut u8`，`usize` 在 riscv32 是 i32（宽度自动对齐）。
- `memcpy`/`memset`：`@llvm.memcpy`/`@llvm.memmove` 由 clang 降为 libcall；用户定义 `extern "C" fn memcpy/memset` 没有我们的 declare，不触发 redefinition；但 freestanding 程序若做聚合拷贝/含容器 struct 需自备 `memcpy`（QEMU 测试带 `memcpy`/`memset`；否则链接 `undefined symbol: memcpy`）。

### 2.2 Vec 下标 len 偏移（`lower.rs`）
- `HirExprKind::Index` 读路径与写路径：`Vec` / `Ref<Vec>`（`&Vec`/`&mut Vec`）的 `len` 偏移由 `pointer_bytes` → **固定 8**（R22 固定布局 `{ptr, i64 len@8, i64 cap@16}`）；Slice/`&[T]`/`&str` 仍 16B 胖指针、`size/2=8`，无需改。
- **仅 32 位行为变化**（64 位旧值就是 8）；`v[i]` 读写、`for x in v`（`Rvalue::VecLen` 已是 `extractvalue` 正确）、`vec_get`/`vec_set` helper 均一致。

### 2.3 freestanding helper 顺序（`emit.rs`）
- `@__man_string_from`（`uses_str_to_owned`）与 `@__man_alloc_checked`（`uses_alloc_builtin`）从 `out` 开头改收进 `late_helpers`，在**所有用户函数（含 `_start`）之后**、`helper_tail` 之前追加。
- 顺带修了所有 freestanding 目标（含 x86_64）使用 `String::from`/`alloc` 时的入口偏移问题；37 行既有 helper 顺序注释（helpers 必须在用户函数后）现在一致。

## 3. 测试（`crates/lanc/tests/target32_heap.rs`，2 项；测试 1656 → 1658）

1. `riscv32_qemu_string_vec_hashmap_run_with_c_abi_allocator`（QEMU riscv32，五档 `-O0/-O1/-O2/-O3/-Os`）：
   - 测试源码自带 **C ABI bump 分配器**：`static mut HEAP: [u8; 262144]`；`HEAP as *mut u8`（静态数组可转指针）；**`static mut` 标量**（`static mut U: usize`）读写报 `E-TYPE-MISMATCH` → 游标存堆首 16B（`*mut usize` 读/写；`*p = v` 可写）；每块 16B 头存原大小；`malloc(n: usize) *mut u8`、`free(p: *mut u8)`、`memcpy`/`memset`（Man 无 `if` 表达式；`*d = b`；`as` 转换）。
   - 程序：`String::from("ab")` + 40×`string_push_str("xy")` → `string_len==82`；`Vec<i64>` 300 元素（realloc 增长）→ `vec_len==300`、`v[299]==299`、`v[150]=9999` 回读、和 44850；`HashMap<i64,i64>` 60 键插入 → len 60、`get(37)==370`、`remove(37)` true → len 59、`contains(37)` false；`struct P { s: String, v: Vec<i64>, k: i64 }` 字段 push/读；`unsafe { }` 作用域内 String/Vec/HashMap/P 隐式 Drop（free 为 no-op，但析构路径仍执行）；任一不符 `code` → 串口 `'F'+码`；全过 `'A'`；panic `'P'`。五档各跑一次，断言 `'A'` 且无 `'F'`/`'P'`。
2. `malloc_abi_follows_target_pointer_width`（IR）：
   - riscv32（`fn main` 用 String/Vec/HashMap）：`declare ptr @malloc(i32)`、`call ptr @__man_alloc_bytes(i64 `、`define internal ptr @__man_alloc_bytes(i64 %n)`、`%n32 = trunc i64 %n to i32`、`call ptr @malloc(i32 %n32)`；**无** `declare ptr @malloc(i64)` / `call ptr @malloc(i64 `。
   - 宿主 x86_64：仍 `declare ptr @malloc(i64)`、`call ptr @malloc(i64 `；**无** `@__man_alloc_bytes`。
   - riscv32 + 用户自带 `malloc/free`（HEAP32_SRC）：`define ptr @malloc(i32`、`define void @free(ptr`；**无** `declare ptr @malloc`/`declare void @free`。
- 回归：`target32_layout` 3/3、`user_addr_limit_32` 3/3、`hashmap` 5/5、`checks` 等（见门）；既有 64 位测试零改动（宿主 malloc 路径不变）。
- `evidence-counts.ps1 -Update`：bins **124**（+`target32_heap`）、tests **1662**、ignored 6、cargo-passed 1656、门预期 **1658** = `manifest.tests` ✓。

## 4. 回归、precheck、门、提交（回填）

- 测试数：1656 → **1658**（+2）；诊断码 **102**；内建名 **32 行**。
- precheck（2026-12-20 22:35:22–22:39:56，≈273.9s；开跑 HEAD `3ae47f2`（B2-R2 收口；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）+R3）：musl 0、crates（l-frontend/l-types/l-hir/l-mir/l-borrow/l-codegen-llvm 全测）0、lanc 定向（target32_heap/checks/hashmap/target32_layout/user_addr_limit_32/real_bench/init_flow/partial_init/replace_drop/array_init/box_heap）0、clippy 0、fmt 0、`evidence-counts -CheckOnly` 0 → **53 行 / 752 passed / 0 failed / 1 ignored**（未含 conformance 15；`target32_heap` 2/2、`target32_layout` 3/3、`user_addr_limit_32` 3/3、`hashmap` 5/5）。
- **官方门尝试 1 通过（2026-12-20 22:39:56–22:51:24，≈688.6s；开跑 HEAD `3ae47f2`（B2-R2 收口；树含 R3 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1658 passed / 0 failed / 6 ignored / 141 行 / 688.6s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；**`checks` 383/1 ignored、`conformance` 15（完整）、`target32_heap` 2、`target32_layout` 3、`user_addr_limit_32` 3、`hashmap` 5**、`init_flow` 5、`real_bench` 4、`grammar_contract` 5、`dap` 107、`cli` 64、`bin` 68、`lsp` 8、`fmt` 7、`test_cmd` 26 等；**`evidence counts (claims vs snapshot)` 步骤门内执行 → `EVIDENCE COUNTS OK`**。**P-51**：窗内无提交（`3ae47f2..HEAD` 空；修复 AI 窗口 423–462 已收尾待命）→ 无需 P-51 复跑（门即稳定树）→ **最终 1658 = 门 1658 + 0**（R2 1656 + `target32_heap` 2）。**D91 实测**：precheck 1 次 + 门 1 次；无门重试/无并发 flake；门 688.6s（较 R2 716s/R22 864s/R21 884s 短）；一次通过；conformance 完整（141 行含 15 conformance 测试）。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R3 改动在门快照工作树内）；见上。
- 最终：**1658 = 门 1658 + 0**；提交/CI（回填）。

## 5. 边界（如实）与后续

- **分配器是测试内 bump**：不是 32 位 libc/内核堆；不验证 `free` 复用、OOM（`malloc` 返回 null）、真实对齐契约；`HEAP` 基址对齐未强保（QEMU RISC-V 容忍非对齐；真机/严格对齐需 `#[repr(align(16))]` 或链接对齐）。`memcpy` 逐字节实现慢但测试规模可接受。
- 32 位 `String`/`Vec`/`HashMap` 运行期**仅在 riscv32 QEMU freestanding**（五档）验证；32 位 hosted/内核堆/内核分配器仍缺（GL-08/32 位宿主）；32 位 HashMap 扩容 OOM/墓碑压力未验。
- **`-O2` 下连续 `uart_put`（非 volatile MMIO 写）会被 DSE** → 多字符失败码可能只剩末位；测试只用单个最终标记（`'A'`/`'P'`），失败码仅 `-O0` 调试用。若未来要可靠多字符串口输出，应把 UART 写做成 volatile（另立轮）。
- 仍缺（D90 全部 1.0 必做）：R21 评审首候选**混合路径修复**（`if c { drop(s) } else { s = new }` 保守 `E-DOUBLE-DROP`；`if c { drop(s) }` 可能泄漏）；GAP-03 字段级运行时 drop 标志/FnMut/FnOnce/动态下标移出/`*r` 引用 T/自定义迭代器/`&mut` 引用写非 Copy 字段/元组源语法；GAP-07 `validate`/EFAULT/页表/CR3/32 位堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 H3/连续夜间/Linux 宿主全量/多机 RSS/parser 形式等价；GL-11c 剩余（HashMap 键值/Entry/for/try_with_capacity；Box；std/async/TLS/threads）；GL-04b、GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-07 仍 🟡；GAP-03/25 仍 🟡；GAP-30/GL-11c 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1658**。
