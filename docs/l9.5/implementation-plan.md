# L9.5 系统/编辑器原语实施计划（Gate-L 主阻塞）

> 状态：🟡 **GL-04a 前三层已落地**（类型/MIR/codegen + 显式 drop/move + 函数/块/循环/match 临时值隐式 Drop）；本文件只排实施顺序与验收，不代表已实现。
> 上级：`Man语言开发\设计文档/17` §3.2.16；Gate 清单 `C:\Users\20823\Desktop\Man语言开发\规划清单\Man三环Gate清单.md`（v2，GL-04a..f + GL-08）；规范正文：09/13/**23（并发）**/**24（平台契约）**/22 GAP。**GL-08 执行版计划：`docs/l9.5/gl-08-platform-contract-plan.md`**（本文件 §9 只做摘要）。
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
- ⚠️ 并行会话已收口（此前 `move_check.rs`/`VecFree/StringFree` 方向曾出现后消失）；当前只有一套 Drop/move 实现，勿再引入第二套 API。
- **v2 对齐（2026-12-14 规划大改）**：Gate-L 还要求 **GL-04f 语法人体工程学（GAP-19）** 与 **GL-08 平台契约/host std（24 章；GAP-17/20）**；GL-04c 的规范正文是 **23 章**；`vec_free`/`string_free` 现在仍是安全内建，D75 要求降级为 unsafe 兼容 API 或废弃（随 GL-04a/f 处理）。

## 0. 范围

| 编号 | 项 | 为什么编辑器/Pure 需要 |
|---|---|---|
| GL-04a | Drop/drop(v) | 文本缓冲/容器/驱动资源不能靠手工 free |
| GL-04b | 用户泛型 | UI 容器、驱动框架、VFS/服务需要泛型 |
| GL-04c | 并发/Send-Sync | 编辑器后台索引；Pure SMP/驱动宿主 |
| GL-04d | Cap 撤销/UserPtr | Pure 驱动卸载/热插拔/MMIO 解映射 |
| GL-04e | 包可见性 | 编辑器插件、驱动包、系统服务跨包 |
| GL-04f | 语法人体工程学（GAP-19） | 编辑器/Pure 代码可读可写：`@` 完整化/表达式导向/模式糖/`fmt` 折行 |
| GL-08 | 平台契约/host std（24 章，GAP-17/20） | 编辑器/UI/Pure 的 host 侧：文件/进程/线程/时间/allocator、freestanding、FFI |

## 1. 实施顺序

```text
GL-04c 并发/内存模型（23 章；GAP-03）    ← 清单 v2 的下一优先
  → GL-04d Cap 撤销/UserPtr
  → GL-04a 剩余（Drop trait/pattern binding/泛型 move/panic=abort）
  → GL-04b 用户泛型
  → GL-04e 包可见性
  → GL-04f 语法人体工程学（GAP-19）
  → GL-08 平台契约/host std（24 章）
```

理由：并发/内存模型是安全默认（GAP-03）的最高优先，且编辑器/Pure 都依赖；Cap 撤销用 move/Drop 保证句柄失效；Drop 剩余与泛型先补语言基础；GL-08 是编辑器/UI/Pure 的 host 入口，必须在 Gate-L 内完成。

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

## 8. GL-04f 语法人体工程学（GAP-19；D74 糖预算）

### 交付

- `@` 插值完整化（`Format` 约束、未支持类型显式报错）；表达式导向（`if`/块/`match` 作表达式）；模式糖（`let Some(x) = ...` 等最小集）；`fmt` 折行/风格稳定。
- 每个糖写清：语法形态 / 去糖为什么 / 运行时开销（必须 0）/ 歧义风险 / 格式化器是否稳定；每个 edition 新糖 ≤5；**不得隐藏分配/控制流**。

### 测试

- `if_expression_as_value`
- `block_expression_as_value`
- `match_expression_as_value`
- `format_interpolation_unsupported_type_rejected`
- `fmt_wrapping_idempotent`
- `sugar_has_zero_runtime_cost`（IR 对比去糖前后一致）

### 出口

- [ ] 03/05/13/14 章同步；每个糖有去糖规则与 IR 证据；
- [ ] `lanc fmt` 对新增形态稳定（幂等、token 序列不变）；
- [ ] 不把糖带进 1.0 兼容性承诺（1.x edition 记录）。

## 9. GL-08 平台契约 / host std（24 章；GAP-17/20）

### 交付

- core/alloc/std 分层；allocator/`Region`/OOM（GAP-17）：分配失败有定义（返回 `Result`/trap 策略写清），malloc 直映射与 null 静默禁止。
- host std 最小 API：文件/进程/线程/时间/Unicode（先 Windows/Linux x64，再 aarch64）；freestanding 契约（无 host std，显式 `E-PLATFORM-*`）。
- `PlatformSpec` 与目标能力查询；FFI/原生链接契约（GAP-10/20）；`#[cfg]`/target 选择（GAP-22 相关）。
- 编辑器/UI/Pure host 侧验收：文件读写/线程/字符串可用；**GL-08 未过不得开工编辑器/Pure**。

### 测试

- `alloc_failure_returns_defined_error`
- `freestanding_rejects_host_std`
- `host_file_roundtrip`
- `host_thread_spawn_join`
- `platform_spec_reports_capabilities`
- `ffi_native_link_smoke`
- `editor_host_smoke_file_thread_string`

### 出口

- [ ] 24 章 API 与实现一致；`PlatformSpec` 有负例；
- [ ] Windows/Linux host smoke 可复现（真实文件/线程）；
- [ ] 编辑器/UI/Pure 的 host 前置以证据登记（不提前写产品代码）。
## 7. Gate-L 出口（L9.5 部分）

- [ ] GL-04a..f 全绿；
- [ ] 语言参考手册含这些特性的用法/限制；
- [ ] dogfood 程序至少用到 Drop + 泛型 + 闭包/dyn；
- [ ] GL-08 平台契约/host std 落地（24 章；编辑器/Pure 入口）；
- [ ] COMMON-01 开源/可复现门签核（与三环一起）；
- [ ] 不把 L9.5 特性带进 1.0 的兼容性承诺（1.x edition 记录）。
