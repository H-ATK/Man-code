# L9.5 系统/编辑器原语实施计划（Gate-L 主阻塞）

> 状态：🟡 **GL-04a 前两层已落地**；本文件只排实施顺序与验收，不代表已实现。
> 上级：`Man语言设计文档/17` §3.2.16；Gate 清单 `C:\Users\20823\Desktop\Man三环Gate清单.md` GL-04。
> 纪律：L9.5 未完成，**不写编辑器/UI/Pure 代码**（D72）。

## 进度（2026-12-14 第 128 轮）

- 🟡 **GL-04a 第一层（类型/MIR/代码生成）已落地**（尚未接前端）：
  - `TyData::needs_drop`：String/Vec/含它们的 Array/Tuple/Struct；引用/Cap/Mmio 不算；
  - MIR `Statement::Drop { place }` + 验证器 `E-MIR-DROP`（Copy/无析构类型拒绝）+ 文本 `drop(place)`；
  - DCE 把 Drop 当副作用保留；`#[no_alloc]` 里出现 Drop 视为 alloc 效果（D68-R9）；
  - codegen 生成 `@__man_drop_<tyid>(ptr)` glue：String→`free(ptr)`；Vec<T>→逐元素递归析构再 free buffer；Array/Tuple/Struct→逆声明序调用字段 glue；helper 排在用户函数之后；
  - 测试：`l-types/tests/layout.rs::needs_drop_only_for_heap_owners`、l-mir verify/print 5 条、`l-codegen-llvm/tests/drop.rs` 2 条（均过 `llvm-as`）。
- 🟡 **GL-04a-b 前端显式切片已落地**（第 129 轮）：`drop(v)` 内建（不是关键字）；`E-DROP-COPY`/`E-DROP-REF`/`E-DROP-CAP`；MIR move 检查（`E-USE-AFTER-MOVE`/`E-DOUBLE-DROP`）；`drop(s)` 端到端可运行；6 条前端测试。
- 🟡 **GL-04a-c 函数末尾 + `unsafe`/`unchecked`/`if`/循环体词法块 Drop 已落地**：逆声明序插入 Drop；`break`/`continue` 前释放 body scope；`match` arm 临时值释放，pattern binding 仍留到函数末；用户函数按值传参 move + owned 参数由被调方 Drop；显式 drop/free/return/`let y = x` 标记 move 后不重复 Drop；`panic=abort` 规则与 Drop trait 仍未做。
- ⏭️ 下一层（GL-04a-d）：`Drop` trait / 泛型 move / panic=abort 文档与测试。
- ⚠️ 曾检测到另一并行会话在本仓库尝试 GL-04a 的另一实现方向（`l-borrow/src/move_check.rs` + `Rvalue::VecFree/StringFree`，07:44 出现后又消失、未提交）。若该会话恢复，先对齐设计避免同一层两套 API。

## 0. 范围

| 编号 | 项 | 为什么编辑器/Pure 需要 |
|---|---|---|
| GL-04a | Drop/drop(v) | 文本缓冲/容器/驱动资源不能靠手工 free |
| GL-04b | 用户泛型 | UI 容器、驱动框架、VFS/服务需要泛型 |
| GL-04c | 并发/Send-Sync | 编辑器后台索引；Pure SMP/驱动宿主 |
| GL-04d | Cap 撤销/UserPtr | Pure 驱动卸载/热插拔/MMIO 解映射 |
| GL-04e | 包可见性 | 编辑器插件、驱动包、系统服务跨包 |

## 1. 实施顺序

```text
GL-04a Drop/drop(v)
  → GL-04b 用户泛型
  → GL-04c 并发/Send-Sync
  → GL-04d Cap 撤销/UserPtr
  → GL-04e 包可见性
```

理由：Drop 依赖 MIR 析构与 move；泛型单态化要先有稳定析构；并发需要泛型容器与 `Drop` 清理；Cap 撤销要用 move/Drop 保证句柄失效；包可见性最后收口 API。

## 2. GL-04a Drop/drop(v)

### 交付

- MIR `Statement::Drop`/`Terminator::Drop`（按 09 §5.4 的 R1–R10）。
- `Vec<T>`/`String` 析构；`Drop` trait（或等价内建）。
- move 语义：move 后原 place 不可用；`Copy` 不 Drop。
- `panic=abort` 不保证 Drop（文档写清）。
- `drop(v)` 是内建/标准库函数，**不是关键字**；1.0 关键字集不变。

### 测试（建议名）

- `drop_vec_frees_storage`
- `drop_string_frees_storage`
- `move_then_use_is_rejected`
- `double_drop_is_rejected`
- `drop_order_is_reverse_declaration`
- `copy_type_is_not_dropped`
- `cap_is_not_droppable_by_value`
- `panic_abort_does_not_guarantee_drop`
- `no_alloc_rejects_drop_glue_alloc`

### 出口

- [x] 显式 `drop(v)` 前端测试：`drop_string_is_accepted`、`use_after_drop_is_rejected`、`double_drop_is_rejected`、`drop_copy_is_rejected`、`drop_temporary_is_rejected`、`string_free_then_use_is_rejected`；
- [ ] 自动作用域 Drop/逆序/通用 move/Drop trait；
- [ ] `--emit=mir` 能看到 Drop；
- [ ] 无 `E-USE-AFTER-MOVE` 漏报；
- [ ] 文档 09/13/17 同步。

## 3. GL-04b 用户泛型

### 交付

- 用户定义泛型 `struct`/`enum`/`fn`/`impl`（至少结构体/函数/impl）。
- 单态化：实例化、去重、mangling、递归/相互递归处理。
- 预算：实例化数量上限 + 诊断（防编译爆炸）。
- 与 trait/`dyn` 的边界：`dyn` 不做泛型方法；trait 签名 `Self` 可后续。

### 测试

- `generic_struct_instantiates`
- `generic_fn_monomorphizes`
- `generic_impl_methods`
- `generic_dedup_same_args`
- `generic_recursive_rejected_or_bounded`
- `generic_budget_diagnostic`
- `generic_mangling_unique`

### 出口

- [ ] 至少 `Vec<T>`/`Result<T,E>` 可由用户泛型表达（不靠编译器特判）；
- [ ] 单态化预算有负例；
- [ ] 不破坏 1.0 非泛型代码。

## 4. GL-04c 并发/Send-Sync

### 交付

- 线程模型（内核线程/用户线程的最小集；先单核/协作，后 SMP）。
- `Send`/`Sync` 标记 trait 或等价能力；跨线程捕获检查。
- `Shared<T>`/`Mutex`/`CriticalSection`（至少一种）。
- 数据竞争规则：共享可变需同步；`static mut` 仍 unsafe。
- 内存序/`fence` 与原子复用现有能力。

### 测试

- `send_moves_value_to_thread`
- `non_send_captured_by_thread_rejected`
- `shared_requires_sync`
- `mutex_serializes_writers`
- `data_race_diagnostic`
- `critical_section_no_alloc`
- `smp_smoke_two_threads`

### 出口

- [ ] 两个线程通过 `Shared`/`Mutex` 通信；
- [ ] 非 `Send` 跨线程有诊断；
- [ ] Pure 的驱动宿主能表达“IRQ 线程 + worker”。

## 5. GL-04d Cap 撤销/UserPtr

### 交付

- `Cap<T>` 同步撤销；派生句柄失效。
- MMIO 解映射；撤销后访问报 `E-CAP-REVOKED`（运行期 trap/诊断）。
- `UserPtr<T>`：用户指针边界检查，不允许内核直接解引用未验证用户指针。
- 与 Drop 的交互：撤销不 double free；句柄 drop 安全。

### 测试

- `cap_revoke_invalidates_derived`
- `cap_revoke_unmaps_mmio`
- `use_after_revoke_is_error`
- `user_ptr_bounds_check`
- `user_ptr_null_rejected`
- `revoke_then_drop_safe`

### 出口

- [ ] 驱动卸载后旧 MMIO 句柄不可用；
- [ ] 用户指针不能越界/解引用内核地址；
- [ ] 文档 09/13 同步。

## 6. GL-04e 包可见性

### 交付

- 跨包 `#[internal]`/`pub` 规则；真正发射点（不是只定义诊断码）。
- 包依赖图 + 可见性检查；负例。
- 与包管理 `lanc pkg` 的 lock/verify 对接。

### 测试

- `cross_package_public_ok`
- `cross_package_internal_rejected`
- `package_private_rejected`
- `package_cycle_rejected`
- `visibility_diagnostic_span`

### 出口

- [ ] 两个包：一个公开 API，一个 internal 被拒；
- [ ] 诊断行列正确；
- [ ] 文档 07/14 同步。

## 7. Gate-L 出口（L9.5 部分）

- [ ] GL-04a..e 全绿；
- [ ] 语言参考手册含这些特性的用法/限制；
- [ ] dogfood 程序至少用到 Drop + 泛型 + 闭包/dyn；
- [ ] 不把 L9.5 特性带进 1.0 的兼容性承诺（1.x edition 记录）。
