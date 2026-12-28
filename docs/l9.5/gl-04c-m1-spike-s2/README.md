# GL-04c M1 spike S2 探针（B14-R6）：static const eval + 隐藏布局的 HIR/类型/IR 可支撑性

> 只读调查；不改核心/不实现 SpinLock/Once；B14-R6（2026-12-28）；binary `AADCC60594F1B8FA` 沿用；无付费；不称安全。

| 文件 | 内容 | 结果 |
|---|---|---|
| S2a2_static_struct_constfn_deref.man | `const fn mk(a,b) Pair`；`static P: Pair = mk(7,9)`；`let p = *P; p.a` | OK；run **7** |
| S2c2_static_plain_deref.man | `static N: i64 = 7i64`；`*N` | OK；run **7** |
| S2f2_static_array_deref.man | `static ARR: [i64; 2] = [5,20]`；`let a = *ARR; a[0]` | OK；run **5** |
| S2d_static_ptr.man | `static PTR: *mut u8 = 0` | **E-STATIC-NOT-SYNC**（static 类型须 Sync） |
| S2e_static_generic_struct.man | `struct Wrap<T> { v: T }` | **E-UNSUPPORTED**「用户自定义泛型 `Wrap<T>` 还没实现」 |
| S2h_static_no_init.man | `static X: i64`（无初值） | **E-PARSE-TOKEN**（必须 `=`；无静态无初值形式） |
| S2j_size_align.man | `size_of::<Pair>()`==16；`align_of::<Pair>()`==8 | OK；run **3** |
| S2k_static_atomic_nonmut.man | `static A: AtomicU64 = 0`（非 mut） | OK；run 0（Sync 允许） |
| S2l_static_layout_ir.man | `static P: Pair = mk(7,9)`；`--emit-ir` | `@P = internal constant %struct.0 { i64 7, i64 9 }`；run **7** |
| S2m_static_nonconst_fn.man | 非 `const fn` 调用于 static 初值 | **E-UNSUPPORTED**「static P 的初值必须是常量（函数调用不是常量（`mk_rt` 不是 `const fn`）」 |

## 关键点
- const fn + 结构体静态初始化可行（S2a2/S2l）；static 必须有初值且类型须 Sync（S2d/S2k）；用户自定义泛型未实现（S2e）→ `SpinLock<T>`/`Once<T>` 必须内置泛型类型（隐藏布局）；无 MaybeUninit、static 无无初值形式 → Once payload 需编译器隐藏布局零初始化 + 状态门控。
- 结论见 `docs/l9.5/gl-04c-m1-spike-s2-static-const-2026-12-28.md`：**S2 条件通过**（证据齐；实现需新增 builtin 泛型类型/const 初始化内建/Sync 分类）。
