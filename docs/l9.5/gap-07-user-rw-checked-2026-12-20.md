# GAP-07 主线新一批 R2（2026-12-20）：checked 单元素用户内存读/写——`user_read_checked` / `user_write_checked`（`0`=成功、`-1`=算术非法/空指针/越界）

> 用户 2026-12-20 08:14：“继续。每轮结束后自动下一轮。直接开40轮” → 主线**新一批 40 轮 R2/40**（P0 GAP-07 第六刀）。R37 的 `user_copy_in_checked`/`user_copy_out_checked` 是**批量拷贝**（`min(len)` 夹取，`-1`/元素数）；驱动/内核常见“读用户第 i 个元素/写用户第 i 个字段”需要**按索引的单元素 checked 访问**并判定 `index >= s.len` 越界（不能越界、不能触碰内存）。R2 落 2 个新内建 `user_read_checked`/`user_write_checked`（i64 状态 `0`/`-1`）。**仍无页表/映射/权限/硬件故障校验**（`-1` 只代表算术非法/空指针/越界）；**GAP-07 仍 🟡、Gate-L 未过、无发布**。

## 1. 问题（R2 前）

- `user_copy_in/out`（R28/R29）与 `*_checked`（R37）按切片长度 `min(用户,内核)` 批量拷贝：无法表达“读第 `index` 个元素”且 `index >= s.len` 时明确失败（批量拷贝会夹取成 0 个元素，不报越界）。
- 单元素访问还需：`index: usize`、输出 `&mut T`、元素 `T` 为可复制纯数据（标量/纯数据 struct/数组/元组）；越界/空指针/范围非法时**失败不触碰内存**；`unsafe` + 审计理由；`#[no_alloc]` 可用；`index * esz` 乘法与 `addr + off`/`end` 加法均不得溢出/回绕/超 `USER_ADDR_LIMIT`。
- 范围算术预检（`user_slice_in_range` 等）可先查，但调用方仍需要一个**无歧义的失败返回值**（`0`=成功、`-1`=非法/越界），与 `user_copy_*_checked` 的 `-1` 语义一致。

## 2. R2 交付（如实边界）

### 2.1 新内建（2 个）

| 内建 | 语义 | 返回 |
|---|---|---|
| `user_read_checked(s: UserSlice<T>, index: usize, out: &mut T) -> i64` | 范围合法且 `index < s.len` 时，把用户内存第 `index` 个 `T` 读入 `*out`；否则失败（`*out` 保持原值、不触碰用户内存） | `0`=成功；`-1`=算术非法/空指针/索引越界 |
| `user_write_checked(s: UserSlice<T>, index: usize, value: T) -> i64` | 范围合法且 `index < s.len` 时，把 `value` 写入用户内存第 `index` 个 `T`；否则失败（用户内存不被触碰） | `0`=成功；`-1`=算术非法/空指针/索引越界 |

- 元素 `T`：与 `user_copy` 相同的 `user_copy_elem_ok` 判据（可复制纯数据：标量/Unit 之外的纯数据 struct·enum/数组/元组递归；**拒** `String`/`Vec`/`Box`/`UserPtr`/`UserSlice`/引用/指针/函数指针/切片/令牌/原子/共享单元）；**且 `layout_of(T).size > 0`**（零大小类型如 `()` → `E-UNSUPPORTED`「元素大小必须大于 0」）。
- 参数规则：第一个参数必须 `UserSlice<T>`（`E-TYPE-MISMATCH`）；`index` 必须 `usize`（诊断显示 `u64`）；读的第三个参数必须 `&mut T`（`&T`/值 → `E-TYPE-MISMATCH`「输出需要 `&mut i64`」）；写的第三个参数必须 `T`（类型不符 → `E-TYPE-MISMATCH`「值需要 `i64`」）；结果 `i64`（`usize` 接 → `E-TYPE-MISMATCH`）；非尾丢弃 → 既有 `E-UNUSED-RESULT`；arity 不符 → `E-CALL-ARITY`。
- **必须 `unsafe`**（`E-UNSAFE-REQUIRED`，文案说明 `-1` 只表示算术非法/空指针/越界，不是硬件 EFAULT）；`#[no_alloc]`/ISR 允许（纯访问、不分配）。
- **审计**：`user_read_checked`/`user_write_checked` 计入 `lanc audit unsafe` 的「用户拷贝」账本（`user_copy_sites`；与 `user_copy_in/out`、`*_checked` 同级），缺 `#[unsafe(reason)]` → `E-UNSAFE-REASON`。
- **失败条件（全部在读写前判定；任一不满足 → `-1` 且不触碰内存）**：
  1. 空指针（`base == 0`）；
  2. `index >= s.len`（**越界**；`len` 来自 `UserSlice`，不是实际映射）；
  3. `index > USER_ADDR_LIMIT / esz`（`index*esz` 不溢出；`USER_ADDR_LIMIT = 140737488351232`）；
  4. `base > USER_ADDR_LIMIT`；
  5. `base + index*esz` 回绕（`addr < base` 视为回绕）；
  6. `end = addr + esz` 回绕或 `end > USER_ADDR_LIMIT`。
  - 成功：`0`。空拷贝不适用（单元素）；`s.len == 0` 时任何 `index` 都越界 → `-1`。
- **运行时**（按元素类型生成 helper；只在用到时发）：
  - `@__man_user_read_chk_{id}(ptr base, i64 ulen, i64 idx, ptr out) -> i64`：校验 → `%v = load {T}, ptr addr, align 1` → `store {T} %v, ptr out, align {自然对齐}` → `ret 0`；失败 `ret -1`。
  - `@__man_user_write_chk_{id}(ptr base, i64 ulen, i64 idx, {T} val) -> i64`：校验 → `store {T} %val, ptr addr, align 1` → `ret 0`；失败 `ret -1`。
  - 用户内存 `load/store` 用 **`align 1`**（未对齐安全；与 `@__man_user_copy` 逐字节一致，x86 上未对齐访问可验；其它架构未单独验证）；`*out` 用自然对齐。
  - 聚合 `T`（如 `struct Pair { a: i64, b: i64 }`）按值 load/store（`align 1`），helper 签名按 `{T}` 值传参/返回。
- **实现落点**：`l-hir/src/{hir,resolve,check}.rs`（`Callee::{UserReadChecked,UserWriteChecked}` + 2 内建名 + `check_user_rw_checked` + 2 臂）；`l-mir/src/{mir,lower,print,verify,dce}.rs`（2 `Rvalue::User*Checked`；`rvalue_ty`/`collect_operands`/操作数标记/纯性）；`l-borrow/src/{check,move_check}.rs`（操作数读/不产生借用/不 move）；`lanc/src/audit.rs`（计入 `user_copy_sites`）；`l-codegen-llvm/src/emit.rs`（按元素 helper `emit_user_rw_helpers` + 2 代码臂 + helper 发射）。**无新诊断码（100）/关键字/EBNF/样本**。
- **仍不做/边界（如实）**：
  - **无页表/CR3/映射权限/硬件 EFAULT/故障处理/validate**：`-1` 只代表算术非法/空指针/`index >= s.len`；**算术合法范围内的坏地址仍 UB**（由 `unsafe` 调用方与后续页表/validate 负责）；TOCTOU 未处理。
  - 只有**单元素**读写（不是批量/字节级/非纯数据）；无 `user_slice_addr`；无 `read_checked`/`write_checked` 的字节级/字符串/owned 变体；`index` 是**元素索引**（非字节偏移）；`UserSlice` 的 `len` 是调用方声称的长度，不是实际映射/页表校验。
  - 元素大小 0 拒绝（`()` 等）；用户内存 `align 1` 未在多架构验证（x86_64 宿主机路径验过）；`*out` 是内核侧 `&mut T`（由借用检查保证有效）；重叠/别名未额外检查；`cap_revoke_all(domain)`、跨包域/syscall 边界、32 位目标仍缺。
  - 读写的 `base/len` 仍来自 `UserSlice`（R27 类型层），`UserSlice<T>` 不保证映射；`user_ptr_in_range`/`user_slice_in_range` 仍可作纯算术预检；`user_copy_*_checked` 批量与 R2 单元素互补。
- **仍缺（GAP-07/GL-04d，P0）**：页表/CR3/映射权限/独立地址空间、`validate`/硬件 EFAULT/故障处理、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/设备复位/任务重启、跨包域/链接分节、syscall 边界、`user_slice_addr`、32 位/重叠、`cap_revoke_all(domain)`、字节级/批量 `read_checked`/`write_checked`、多架构对齐验证。

## 3. 测试与证据

- 新测试文件 `crates/lanc/tests/user_rw_checked.rs`（**2 项**）：
  - **`user_read_write_checked_roundtrip_and_efault`**：正向 `--check` 0 + `--run` 0（12 场景）：有效读 idx 2（30）；越界读 idx 4 → `-1` 且 `out` 保持 7；空指针读 → `-1`；`end>LIMIT` 读 → `-1`；地址过大读 → `-1`；有效写 idx 1 ← 99；越界写 → `-1` 且数组不变；空指针写 → `-1`；聚合 `Pair` 有效读（idx 1 → (3,4)）；聚合有效写（idx 0 ← (9,8)）；聚合越界读 → `-1` 且 out 不变；`#[no_alloc]` 下读 idx 0（10）。
  - **IR 证据**：`define i64 @__man_user_read_chk_`/`define i64 @__man_user_write_chk_`/`call i64 @__man_user_read_chk_`/`call i64 @__man_user_write_chk_`/`ret i64 -1`/`align 1`；**MIR 证据**：`user_read_checked(`/`user_write_checked(`。
  - **`user_read_write_checked_rules_and_audit`**：14 负例（读/写无 `unsafe`、读/写 arity、`UserSlice` 类型错、非纯数据 `UserSlice<String>`、零大小 `UserSlice<()>`、索引 `i32`、输出 `&i64`/值、写入值 `i32`、结果 `usize`、非尾丢弃 `E-UNUSED-RESULT`、`&out` 与 `&mut out` 借用冲突）；审计：`bad`（read 无理由）缺理由、`good`（write + `#[unsafe(reason)]`）`[OK]`、`both`（read+write）计 2 次；断言 `用户拷贝  1`/`用户拷贝  2`、`E-UNSAFE-REASON`。
- 定向：`cargo test -p lanc --test user_rw_checked` **2/2**（0.94s）；旧代码不存在该内建（新功能；不声称旧代码 FAILED）。
- 回归：`user_copy`/`user_ptr`/`user_range`/`checks`/`audit_cap`/`enum_drop`/`move_borrow`/`hashmap`/`cap_lifecycle`/`box_heap`/`test_cmd`/`cli`/`bin` 等由 precheck/官方门复核；`cargo fmt --check` 全仓。
- 测试总数：基线 **1526**（R1 门 1523 + 修复 AI 343/344/345 `dap` 3）；**门 1528**（+R2 `user_rw_checked` 2；cargo workspace 1526 + 2 显式 ignored）；**最终 1530**（+窗内 346/347 `dap` 2）；诊断码仍 **100**。
- **precheck**（2026-12-20 08:38–08:42，**225.9s**；树 `6b1af90`（含修复 AI 345：`stackTrace` 分页，dap 95→96）+ R2）：`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 单测、`--bin lanc`（63）、`lanc`（`checks` 366/1 ignored、`enum_drop`、`move_borrow`、`hashmap`、`user_copy`、`user_ptr`、`user_range`、`user_rw_checked`、`audit_cap`、`cap_lifecycle`、`box_heap`、`test_cmd` 24、`cli` 23）全过 → **48 result 行 / 772 passed / 0 failed / 1 ignored**；`clippy`（7 crate `--all-targets -D warnings`）**0**；`fmt --check` 全仓 **0**；`user_rw_checked` 2/2（0.94s）。
- **官方门（2026-12-20 08:41:29–08:50:12，开跑 HEAD `6b1af90`（修复 AI 345 证据：`stackTrace` 分页，dap 95→96；树含 R2 未提交改动）；默认 target、串行）**：**exit 0 / 1528 passed / 0 failed / 6 ignored / 124 result 行 / 503.4s / `QUALITY GATE PASSED`**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1（2.10s）；**门后孤儿 0**；**1528 = 基线 1525 + 修复 AI 343/344/345 `dap` 3 + R2 `user_rw_checked` 2**（cargo workspace 1526 + 2 显式 ignored）；conformance 14/14。**P-51**：窗内修复 AI 346（`0e41072`，dap 96→97）与 347（`9716411`，dap 97→98）落盘（均只改 `crates/lanc/tests/dap.rs`、无产品代码）→ 门末 HEAD `e29e424`；最终 HEAD `e29e424` touch `tests/dap.rs` 定向复跑 `--test dap` **98 passed / 0 failed**（18.37s）；**最终测试 1530 = 门 1528 + 346/347 dap 2**。
- **CI**：R2 推送后触发（写稿时 pending；R3 回填）。修复 AI 343–347 CI 由修复 AI 跟踪；R1 `1b6694b` CI 写稿时 in_progress（R3 回填）；上批 R38–R40 CI/工件已核验（`conformance-report-windows` 6 个工件）。
- **提交/孤儿**：**门后孤儿 0**；提交 **`58b0e8b`**（22 文件 +902/−7；在 `e29e424` 之上；含 2 新内建全链路 + 测试 + 证据 + 22/17/03/10/手册/21 §292/三环/P-59）+ 状态提交（台账/HANDOFF/交接/manifest/hash 回填）。

## 4. GAP-07 现状与下一步

- R2 后：GAP-07 部分 = R27 类型层 + R28 拷贝边界 + R29 范围算术/fail-closed + R32 审计账本 + R34 Cap 生命周期 + R37 批量 EFAULT 可区分 + **R2 单元素 checked 读/写（`0`/`-1`、越界判定、聚合元素）**；**仍 🟡**。
- **R3 候选**：GAP-03 继续（`*r` 移动 / 闭包捕获 owned / `Box` 字段部分移动 / binding 按 arm 结束 Drop）；或 GAP-25 `-O1/-O3` 差分（10 路）+ H2 随机常驻；或 GAP-07 第七刀（`user_slice_addr`、`cap_revoke_all(domain)`、validate/页表最小设计评估）；或 GL-11c 剩余（HashMap/`Box`/std）；按台账路线图推进。
- 文档：本文件、22 GAP-07、17（GL-04d/§3.7）、三环、03 BI-09、10 §3.6.3、手册、21 §292、`KNOWN_PITFALLS` P-59、台账、HANDOFF、manifest、交接。
