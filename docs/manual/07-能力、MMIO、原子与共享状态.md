# 07. 能力、MMIO、原子与共享状态

> 状态：🟡 **参考手册草稿 v0.1（2027-01-01；GL-05 未关闭）**。✅/🟡/⬜ 同 `01` 章。规范：10 章 §3.6、23 章、22 GAP-07；教程：§9.4–§9.5、§11.3；QEMU 示例：`examples/qemu/cap_mmio.man`、`shared.rs`（仓内测试夹具）。
> 当前是**子集**：Cap 构造/读写/派生/撤销/epoch/访问校验 + UserPtr/UserSlice 类型与显式拷贝 + 原子/临界区/`Shared` 子集。**没有**页表/映射隔离/`validate`/IOMMU/DMA/任务重启（GAP-07）；不要据此外推“完整能力安全”。

## 7.1 `Cap<T>`：能力令牌

- `Cap<T>` 不可伪造、不可 Copy、只能 move；未初始化/`const`/`static`/聚合复制被拒；复制/伪造 → `E-CAP-COPY`/`E-CAP-FORGE`；`Cap<Mmio<T>>` 不可按值析构（`E-DROP-CAP`）。
- 构造点（必须 `unsafe` + 理由）：`cap_from_mmio(addr: usize)`（`Cap<Mmio<T>>` 的唯一构造点）+ 函数参数（外部授予的能力）；`lanc audit unsafe` 统计 Cap 构造/派生/撤销并要理由。
- 读写（必须 `unsafe`；place 形式，不要 `*cap` 传）：
  ```text
  unsafe {
      let cap: Cap<Mmio<u32>> = cap_from_mmio(addr)
      let v: u32 = cap_mmio_read(cap, 0usize)
      cap_mmio_write(cap, 0usize, 42u32)
  }
  ```
  （完整 QEMU 示例见教程 §11.3 / `examples/qemu/cap_mmio.man`，串口 **`BLBV`**；不在宿主运行。）
- 生命周期（R34/OQ-U-10 最小但完整）：
  - `cap_derive(&parent, read, write, off, len) -> Cap<...>`：派生（unsafe）；权限/范围 ⊆ 父；`off`/`len` 相对父基址；
  - `cap_revoke(cap)`：显式撤销（unsafe）；自身+全部派生句柄失效；无效 no-op；
  - `Cap` 离开作用域**自动撤销**（Drop glue）；显式 `drop(cap)` 仍拒（`E-DROP-CAP`）；
  - `cap_valid(&cap) -> bool`：安全查询是否有效；
  - `cap_mmio_read/write` 访问前校验有效性/权限/范围；失败 → **有定义失败**（运行期 `E-CAP-REVOKED` → 走 panic，不是静默读错）。
- 边界：页表/映射权限/CR3、`validate`/EFAULT、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/设备复位/任务重启、跨包域/链接分节、32 位/重叠检测等**仍缺**（GAP-07；GL-04d 未完成）；构造/派生/撤销是运行期校验，不是硬件隔离。
- `Cap<Mmio<T>>` 示例构造点地址 `0x1000` 仅宿主 `--check` 用；真实 MMIO 访问需设备/映射（QEMU 示例用局部变量地址演示状态机）；不要把 `--check` 通过当“已访问硬件”。

## 7.2 `UserPtr<T>` / `UserSlice<T>`（内核侧用户地址）

- 内核**不能**直接解引用/索引/取字段/遍历用户地址：`UserPtr<T>`={ptr}、`UserSlice<T>`={ptr,len} 是 Copy、无析构、非 Send/Sync；`user_ptr_from(addr)`、`user_ptr_addr(p)`、`user_slice_from(addr, len)`、`user_slice_addr(s)`；`s.len` 字段可读。
- 以下全部拒绝：`*p`、`p[i]`、`p.foo`、`for x in s`、隐式转换/`as`、`Box<UserPtr>` 等；这些不是“缺个 unsafe”，而是设计上必须走显式边界。
- 范围校验（安全、纯算术、不访问内存）：`user_ptr_in_range(p)`、`user_slice_in_range(s)`；非空、`len*size` 不溢出、`end` 不回绕、`end ≤ USER_ADDR_LIMIT`（64 位 `140737488351232`；32 位 2^31）；空/零大小恒真；**不验证映射/权限**。
- 显式拷贝（必须 `unsafe` + 审计）：`user_copy_in`/`user_copy_out`（内核 `[T]` ↔ 用户内存；长度按 min 夹取、元素限可复制纯数据、fail-closed 0）；`user_copy_in_checked`/`user_copy_out_checked`（i64：`>=0` 元素数、`-1` 算术非法/空指针）；`user_read_checked`/`user_write_checked`（单元素：`0` 成功、`-1` 非法/空指针/越界）；`user_read_bytes_checked`/`user_write_bytes_checked`；重叠检测（user↔kernel 相交 → 失败不触碰）；目标位宽感知上限。
- 仍缺：页表/映射隔离、硬件故障/EFAULT 的真实 `validate`、TOCTOU、在途 DMA/IOMMU、任务/域重启（GAP-07）。**没有 `E-CAP-REVOKED` 之外的完整 EFAULT 硬件路径**；不要写成完整用户内存安全。
- 宿主可运行的纯构造/范围示例（实测）：

```man
#[panic_handler]
fn on_panic() ! { loop { } }

fn main() i64 {
    let p: UserPtr<u8> = user_ptr_from(0x1000usize)
    let a = user_ptr_addr(p)
    let s: UserSlice<u8> = user_slice_from(0x2000usize, 4usize)
    let n = s.len
    let ok = user_slice_in_range(s)
    print("a=@a n=@n ok=@ok\n")
    return 0
}
```

**预期输出**：`a=4096 n=4 ok=true`（只做构造/取地址/范围检查；未访问内存，未做页表校验）。

## 7.3 `Volatile` / `Mmio`、原子与 `CriticalSection`/`Shared<T>`

- `Volatile<T>`/`Mmio<T>`：设备内存/易变内存访问；`volatile_new`/`volatile_read`/`volatile_write`、`mmio_new`/`mmio_read`/`mmio_write`（具体签名/位置以 03 §5、当前实现为准）；不会被 DCE 删除；设备访问优先 `Cap<Mmio<T>>` + `cap_mmio_*`（`07.1`）。
- 原子：`AtomicU32`/`AtomicU64` 类型；`atomic_load_u32/u64`、`atomic_store_u32/u64`、`atomic_fetch_add_u32/u64`、`atomic_cmpxchg_u32/u64`、`atomic_xchg_u32/u64`、`fence`（以源码 signature 为准）；内存序/ISR 规则见 23 章；不要假设 SeqCst/Rust 语义完全等价；SMP/弱内存/litmus 未验证。
- `CriticalSection`：`critical_section_enter()` 关本核中断并返回 RAII 令牌（非 Copy/Send/Sync；析构恢复先前 IF，可嵌套）；只能由该函数产生；不能未初始化/const/static/伪造（相关码 `E-CS-EFFECT`/`E-ISR-CS`）；临界区内禁止分配/阻塞/`#[blocking]`/未知外部/间接调用（`E-CS-EFFECT`）。
- `Shared<T>`：`shared_new(v)` 构造（v1 支持 Copy 纯数据 T：标量/裸指针/Copy 结构体/数组/元组/纯数据枚举）；`shared_read(s, &cs)` 读拷贝；`shared_write(s, &cs, v)` 写（`let mut s`）；**必须凭 `&CriticalSection` 令牌**，无令牌/错参 → `E-TYPE-MISMATCH`；`Shared<T>` 非 Copy（再用 `E-USE-AFTER-MOVE`）；`drop(shared)` → `E-DROP-CAP`；`static` 初值 → `E-UNSUPPORTED`；含引用/String/Vec/Atomic/令牌的 T 拒绝。
- 典型用法（教程 §9.5；**需目标/上下文，宿主 `--run` 不作为验证**；`--check` 可按当前实现检查；QEMU `shared.rs` 串口 `BLV`）：

```text
let mut s = shared_new(0u64)
let cs = critical_section_enter()
shared_write(s, &cs, 42u64)
let v = shared_read(s, &cs)
drop(cs)
// 临界区内不能打印/分配；离开后再做别的事；v == 42
```
- 完整锁（`SpinLock`/`Mutex`/`Once` 等）与线程/TLS/SMP/内存模型：部分源码内建名存在（`spin_*`/`once_*`；BI 表未列，contract-bi 记 source-only type WARN），但**不在本教程用户可用承诺内**；完整语义/验收属 GL-04c/23 章（未完成）。不要照抄未文档化接口。
- `#[domain(kernel)]`/`#[domain(user)]`：域限制当前是静态检查；user 域禁止 unsafe/裸指针/asm（`E-DOMAIN-VIOLATION`）；无链接/页表隔离（GAP-07）。驱动/内核代码放 kernel 域；用户侧代码放 user 域。

## 7.4 失败语义

| 场景 | 结果 |
|---|---|
| Cap 复制/伪造/未初始化/static/聚合复制 | 编译错误 `E-CAP-COPY`/`E-CAP-FORGE` 等 |
| `drop(cap)`/`drop(shared)` | 编译错误 `E-DROP-CAP` |
| 派生超父权限/范围 | 编译/运行期校验失败（以 `cap_derive` 实现/03 §5 为准；有定义失败，不静默扩权） |
| 使用已撤销/失效 Cap 句柄 | 运行期 `E-CAP-REVOKED`（有定义失败 → panic） |
| 无/错 `CriticalSection` 令牌访问 `Shared` | 编译错误 `E-TYPE-MISMATCH` |
| 临界区内分配/阻塞/间接/未知外部 | 编译错误 `E-CS-EFFECT` |
| ISR 内创建 CS / 非原子 static / 间接/外部 | 编译错误 `E-ISR-CS`/`E-ISR-STATIC-MUT`/`E-ISR-INDIRECT`/`E-ISR-EXTERN` |
| 用户指针直接解引用/索引/`as` | 编译错误（类型层拒绝；不是缺 unsafe） |
| `user_copy_*` 非法范围/未 unsafe | 编译错误（缺 unsafe）或 fail-closed 0/-1（有定义结果）；内存不触碰 |
| 页表/DMA/TOCTOU 等 | 未实现（GAP-07）；不要写进安全保证 |

## 7.5 常见坑

| 现象 | 原因 | 改法 |
|---|---|---|
| `E-UNSAFE-REQUIRED` | cap 构造/读写/derive/revoke 未在 unsafe | 包 `unsafe`；写 `#[unsafe(reason)]`；审计 |
| `E-CAP-COPY`/`E-CAP-FORGE` | 试图复制/造假 Cap | `&Cap` 借用；能力只能 move/借用；不要猜构造 |
| 运行期 `E-CAP-REVOKED` | 父已 revoke/作用域结束 | 访问前 `cap_valid`；缩短能力生命周期；先访问再撤销 |
| `Shared` 报 `E-TYPE-MISMATCH` | 没传 `&cs`/错类型 | 用 `critical_section_enter()` 令牌；`shared_write` 需 `let mut s` |
| 临界区里 `print`/分配报错 | 临界区禁止分配/阻塞/IO | 临界区内只做共享状态更新；打印/分配移到外面 |
| `UserPtr` 直接 `*p`/`p[i]` 报错 | 设计禁止直接访问 | 用 `user_copy_*`/`checked` + `user_*_in_range`；`unsafe` + 审计 |
| 把 Cap 当完整页表隔离 | GAP-07 仍缺 | 内核/驱动隔离/映射不在本手册承诺；读 22 章 GAP |

## 7.6 延伸

- 教程 §9.4–§9.5、§11.3；QEMU 示例 `examples/qemu/cap_mmio.man`（`BLBV`）、`shared.rs`（`BLV`）；规范 10 章 §3.6.3、23 章、22 GAP-07；`15` 不变量；`19` §5（E-CAP-*/E-ISR-*/E-CS-EFFECT/E-DOMAIN-VIOLATION 等）；`12` 章（系统子集/未完成）。
