# GAP-07 主线 R34（2026-12-19）：Cap 生命周期“最小但完整”协议（OQ-U-10 裁决落地：derive/撤销子树/作用域自动/epoch/访问前校验/有定义失败/审计）

> 用户/Lead 2026-12-19 裁决（`f7f5034`，19 §4.12）：**OQ-U-10 采用“最小但完整”方案**——只做 Cap 访问控制生命周期闭环：派生（权限/范围 ≤ 父）、撤销（自身+全部派生子树；任务退出自动）、epoch 世代、`cap_mmio_read/write` 访问前校验、有定义失败（`E-CAP-REVOKED` 运行期/诊断码登记）、`lanc audit unsafe` 覆盖 derive/revoke 并强制理由；**页表/CR3/映射权限、`validate`/EFAULT、TOCTOU、在途 DMA/IOMMU、MMIO 解映射/设备复位/任务重启、跨包域/链接分节、syscall 边界等仍属 GAP-07/GL-04d 其余 Gate-L P0，不因 OQ-U-10 关闭而关闭 GAP-07**。R34 按裁决实现。

## 1. 问题（R34 前）

- R157–R33 后：`Cap<Mmio<T>>` 只有唯一构造点 `cap_from_mmio`、反伪造/反复制、move 追踪、`&Cap` 期间移动冲突、`cap_mmio_read/write` volatile 访问、`lanc audit unsafe` 数 `cap_from_mmio`；**没有派生/撤销/epoch/访问前校验**——`Cap` 运行时值就是裸地址（`ptr`），拿到句柄即可一直访问；Cap 的 Drop glue 是空操作（`needs_drop=true` 只用于 move 追踪）；`lanc audit` 不覆盖 `cap_derive`/`cap_revoke`。
- OQ-U-10 登记后由用户/Lead 裁决“最小但完整”（19 §4.12 / `f7f5034`）；R34 落地。

## 2. R34 交付（如实边界）

### 2.1 运行时表示与状态表（`l-codegen-llvm`）

- **Cap 运行时值 = `i64` 能力句柄**：`(epoch << 16) | slot`（slot ∈ [0,256)，`epoch != 0` 才有效）；`llvm_ty(Cap)` 改为 `i64`（布局仍是 8 字节：`l-types::layout_of(Cap)` 不变；Cap 不透明、无 FFI 承诺）。
- **状态表**（`emit_cap_helpers`，仅模块用到 Cap 时发；internal `.bss`，无分配）：`base[256]`、`lo[256]`、`hi[256]`、`flags[256]`（bit0=read/bit1=write）、`parent[256]`（-1=根）、`epoch[256]`（0=已撤销/无效）、`next`、`gen`（全局世代，每次铸造/派生/撤销 +1）。**上限 256 槽**；耗尽 → 有定义失败。
- **helpers**：`@__man_cap_new`（根）、`@__man_cap_derive`、`@__man_cap_revoke`、`@__man_cap_access`、`@__man_cap_valid`、`@__man_cap_panic`（`call void @l.panic() noreturn`）。
- **根**（`cap_from_mmio(addr)`）：新 slot+epoch；read+write；范围 `[addr, USER_ADDR_LIMIT)`（`140737488351232`）；parent=-1。
- **派生**（`cap_derive(&parent, read, write, off, len) -> Cap<Mmio<T>>`）：父必须有效（slot 在界、epoch ≠ 0 且 = 状态表）；**子权限 ⊆ 父权限**（read/write 位）；**子窗口 `[parent.base+off, parent.base+off+len)` ⊆ 父 `[lo, hi]`**（含 `+off`/`+len` 溢出与不回绕检查）；新 slot+epoch；记录 parent 链。
- **撤销**（`cap_revoke(cap)`）：消费句柄（move）；自身+全部派生子树 `epoch=0`（沿 parent 链判定后代）；`gen++` 记录撤销世代；**已失效/未知句柄 → no-op**（保证 Drop glue 幂等）。`cap_revoke_all(domain)` 按域批量 API **后置**（当前无任务/域模型）。
- **访问前校验**（`cap_mmio_read/write`）：有效（slot/epoch）+ 读/写位 + `index*stride` 不溢出（`index ≤ LIMIT/stride`）+ `addr=base+off` 不回绕 + `addr ≥ lo` + `addr+size ≤ hi` 且 `addr+size` 不回绕；任一失败 → `@__man_cap_panic()` → `call @l.panic` = **有定义失败**（运行期 `E-CAP-REVOKED`，不静默 UB、不触碰内存）；通过才 `inttoptr` 给地址，volatile load/store 仍在调用方 IR（可审计）。
- **`cap_valid(&cap) -> bool`**：安全查询（同有效性判断，不 panic、不改状态）；`#[no_alloc]`/ISR 可用（状态表在 `.bss`，无分配）。
- **自动撤销（Cap Drop glue）**：`needs_drop(Cap)=true`（既有）；`emit_drop_helpers` 的 `TyData::Cap` 读句柄 → `@__man_cap_revoke`（已失效 no-op）。作用域退出/显式 `drop` 语义外的隐式 Drop/结构体字段析构/按值参数在被调方结束时都会撤销持有 Cap；**无任务原语前，作用域退出是“任务退出自动撤销”的当前载体**（`cap_revoke_all` 后置）。`drop(cap)` 显式仍被 `E-DROP-CAP` 拒绝（既有规则；显式撤销用 `cap_revoke`）。

### 2.2 类型/借用/移动/审计

- **`cap_derive` / `cap_revoke` 必须 `unsafe`**（`E-UNSAFE-REQUIRED`；消息“能力派生/撤销必须包在 `unsafe` 里”）；`cap_valid` 安全（不需 unsafe）。检查：`cap_derive` 第一参 `&Cap<Mmio<T>>`（类型由期望/参数推出，返回同 `Cap<Mmio<T>>`）；`read`/`write` 必须 `bool`；`off`/`len` 必须 `usize`；`cap_revoke` 第一参 `Cap<Mmio<T>>`（按值消费）；`cap_valid` 第一参 `&Cap<Mmio<T>>`。
- **借用/移动**：`cap_revoke(cap)` 在 borrow 按**移动**检查 → `let r=&cap; cap_revoke(cap); r` → `E-BORROW-CONFLICT`「无法移动 `cap`：它正被 `&cap` 借用」；move_check 标 moved → `cap_revoke(cap); cap_mmio_read(cap, …)` / 二次 `cap_revoke` → `E-USE-AFTER-MOVE`；lower 同时 `mark_operand_moved`（否则作用域末自动 Drop 再 revoke 报 `E-DOUBLE-DROP`）；`cap_derive(&parent, …)` 借用父（`&parent` 走既有 Ref 借用），不移动父；派生句柄可返回/移动。
- **审计**：`lanc audit unsafe` 的 `cap_sites` 现计入 **`cap_from_mmio`（铸造）/`cap_derive`（派生）/`cap_revoke`（显式撤销）**；所在函数缺 `#[unsafe(reason)]` → `E-UNSAFE-REASON`；`cap_valid` 是安全查询、不计数、不强制理由。
- **运行期错误码**：`E-CAP-REVOKED` 登记为**运行期错误码**（18 §4.4 更新：撤销/旧世代/越权/越界/槽耗尽 → cap panic = `@l.panic` 路径；**不是**编译诊断码 → `codes::ALL` 仍 100）。诊断码数不变。
- **实现落点**：`l-hir/hir.rs`（`CapMmioOp::{Derive,Revoke,Valid}`）、`l-hir/resolve.rs`（3 内建名）、`l-hir/check.rs`（3 检查臂 + `ref_cap`）、`l-mir/mir.rs`（`Rvalue::{CapDerive,CapRevoke,CapValid}`）、`l-mir/lower.rs`（3 臂 + revoke 标移走）、`l-mir/{print,verify,dce}.rs`、`l-borrow/{check,move_check}.rs`（操作数/借用事实/CapRevoke 移动检查/CapDerive·Valid 读）、`lanc/src/audit.rs`（cap_sites 覆盖 derive/revoke）、`l-codegen-llvm/ty.rs`（Cap→i64）、`l-codegen-llvm/emit.rs`（Cap 访问/派生/撤销/查询/自动撤销 + `emit_cap_helpers` + `uses_cap`）、`l-codegen-llvm/tests/ty.rs`（Cap→i64 断言更新）。**无新关键字/EBNF/样本**。
- **仍不做/边界（如实）**：页表/CR3/映射权限/独立地址空间；`validate`/EFAULT/故障处理；TOCTOU；在途 DMA/IOMMU；MMIO 解映射/设备复位/任务重启；跨包域/链接分节；syscall 边界自动转换；`read_checked`/`write_checked`/`user_slice_addr`；32 位目标；重叠检测；`cap_derive` 权限/范围是**运行期**校验（非编译期静态证明；父权限位/父范围在运行期判）；`cap_revoke` 对无效句柄 no-op（Drop 幂等需要；访问才是失败点）；`cap_valid` 只查生命周期状态、不证明映射有效；状态表固定 256 槽；无任务/域原语（`cap_revoke_all` 后置）；Cap 运行时值从裸地址改为 i64 句柄（不透明类型内部语义；布局 8 字节不变；无 FFI/ABI 承诺）。

## 3. 测试与证据

- 新 `crates/lanc/tests/cap_lifecycle.rs` **3 项**（11.20s）：
  - `cap_lifecycle_runs_and_auto_revokes`：根读/写 → 派生只读子窗 → 子读 → `cap_valid` 真 → 撤销父 → 子失效；撤销子不影响父；helper 内派生句柄返回自动撤销（父仍有效、可再派生）；派生句柄返回/移动（rw 可写）；**IR 证据**：`@__man_cap_new/access/derive/revoke/valid/panic`、`call void @l.panic() noreturn`、`load/store volatile i32`、**Drop glue `call void @__man_cap_revoke(i64 %ch)`**；`--emit-mir` 含 `cap_derive(` 与 `drop(`；`#[no_alloc]` 下可用。
  - `cap_defined_failure_on_revoked_out_of_rights_or_range`：**7 个运行期有定义失败**（panic handler `exit(9)` → 运行返回 9）：父撤销后读子、只读子写、从只读父派生写（权限越权）、子窗 len=4 读下标 1（越界）、派生窗口 `off=LIMIT`（超父范围）、从已撤销子再派生、撤销子后再读（静态 `E-USE-AFTER-MOVE`，单独断言）。
  - `cap_static_rules_borrow_and_audit`：9 负例（derive/revoke 无 unsafe、parent/bool/revoke/valid 类型错、`&cap` 活跃期 `cap_revoke` → `E-BORROW-CONFLICT`「无法移动 `cap`」、撤销后读/双撤销 → `E-USE-AFTER-MOVE`）；`cap_valid` 无 unsafe 通过；**审计**：`derive_bad`/`revoke_bad` 缺理由 → exit 1 + `E-UNSAFE-REASON`、账本 `Cap 构造 1` + `[缺理由]`、`derive_ok` `[OK]`、`valid_safe` 不出现；带理由 `revoke_ok` → exit 0、`Cap 构造 1` `[OK]`。
- 新 `crates/lanc/tests/cap_qemu.rs` **1 项**（4.15s）：**x86_64 freestanding QEMU 实跑** Cap 生命周期闭环（根读写 → 派生只读子 → 子读 → `cap_valid` → 撤销父 → 子失效）→ 串口 `BLBV`（引导 `BL` + `B` begin + `V` 通过），QEMU 仍存活。
- 回归：`checks` 里 Cap 相关 12 项（`cap_mmio_access_runs`、`cap_mmio_rules_are_enforced`、`cap_forgery_and_duplication_are_rejected`、`audit_covers_cap_construction_and_unsafe_fn` 等）全过；`conformance` 13/13（含 Cap 负例）；`l-codegen-llvm/tests/ty.rs::pointers_are_opaque` 更新为 ptr/ref→ptr、Cap→i64。
- 测试总数：1478 → **1482**（`cap_lifecycle` +3、`cap_qemu` +1；无删改旧测试函数）。**最终测试数以官方门/修复 AI 窗口核对为准。**

### 3.1 R34 门/CI/提交回填（2026-12-19，R35 补记）

- **precheck**（22:18–22:28，**389.8s**；树 `2fcd82e`+R34；306 `1c88454` 仅动 `tests/dap.rs` 不在清单、收尾 `ab0c97c` docs）：`l-frontend`/`l-types`/`l-hir`+`l-borrow`/`l-mir`+`l-codegen-llvm`/`--bin lanc`/`lanc` 各步 exit 0；`clippy`（含 `l-codegen-llvm`）0；**75 result 行 / 923 passed / 0 failed / 1 ignored**。
- **官方门（第 3 次，22:33:56–22:42；开跑 `98ac9f4`（307 收尾）+R34；门末 HEAD 仍 `98ac9f4`）**：**exit 0 / 1485 passed / 0 failed / 6 ignored / 122 行 / 526.1s / `QUALITY GATE PASSED` / 门后孤儿 0**（1485 = 1478 + cap_lifecycle 3 + cap_qemu 1 + 306 dap 1 + 307 dap 2）。门尝试：① 22:30 启动即 `cargo fmt --check` 失败（`ty.rs` 断言换行）→ `cargo fmt` 修复作废；② 22:28–22:33（`ab0c97c`）`doctor_is_green_on_a_working_machine` 偶发（`doctor` error；单独复跑 0 errors、单测通过；根因：`doctor` D11 固定 `%TEMP%\lanc-doctor-smoke` 与修复 AI 307 并发 `lanc doctor` 互踩；非 R34；已写待修清单 §3.2；**修复 AI 308 `44c04ae` 已按 pid 隔离修复**）→ 作废；③ 通过（上）。
- **CI**：**R34 `8b3e472` ci `50500719520` success / release `50500719551` success（R36 复核）**；`21882d2` 由 `8b3e472` 覆盖；`c18b8db` ci `50500753380` success；308 `44c04ae` ci `50501084396` in_progress / release `50501084429` pending；`aadb6d0` ci `50501212974` in_progress。
- **提交**：`21882d2`（feature/tests/evidence/docs；29 文件 +1532/−42；在 `98ac9f4` 之上；含 `待修清单` §3.2 doctor 并发冲突条目）+ `8b3e472`（状态文档；5 文件 +55/−38）；门后孤儿 0；锁释放；工作树干净（其后 `c18b8db` 为修复 AI 待修合并回填）。

## 4. OQ-U-10 / GAP-07 / GL-04d 现状与下一步

- **OQ-U-10（“最小但完整”）**：R34 落地——derive（权限/范围 ⊆ 父）、revoke（自身+子树；Drop 自动/幂等）、epoch、访问前校验、有定义失败（运行期 `E-CAP-REVOKED`）、`cap_valid`、audit 覆盖 derive/revoke、host 运行期 + IR + QEMU 证据。**OQ-U-10 实现完成（本轮核心范围）**；GAP-07 **仍 🟡**（其余 Gate-L P0 项未关）。
- **仍缺（GAP-07/GL-04d，P0，不得 waiver）**：页表/映射权限/CR3/独立地址空间；`validate`/EFAULT/故障处理；TOCTOU；在途 DMA/IOMMU；MMIO 解映射/设备复位/任务重启；跨包域/链接分节；syscall 边界；`read_checked`/`write_checked`/`user_slice_addr`；32 位目标；重叠检测；`cap_revoke_all(domain)`（无任务/域模型）。
- **R35 候选**：**GAP-07 第五刀**（`user_validate`/EFAULT 返回协议；或 `cap_revoke_all`/域模型最小设计——但无任务原语）；或 **GAP-25 下一刀**（退出码差分 6→12 + H2 生成式差分常驻小规模确定性种子；或证据进 CI 工件）；或 **GL-11c 剩余**（HashMap 评估/第一刀、async/事件循环、TLS/threads）；或 **GAP-03 细化**（多 owned 字段部分绑定）；或 GL-11a 剩余。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-28/29/30 均 🟡。
- 文档：本文件、19 §4.12（状态：已实现 R34）、18 §4.4（E-CAP-REVOKED 运行期码）、03 BI-08/BI-25、10 章 CAP 表/状态、22 GAP-07、17 GL-04d、三环 GL-04d/GL-11g、`docs/l3/kernel-unsafe-policy.md`、14 章 audit 行、手册、21 §284、`KNOWN_PITFALLS` P-52、台账、HANDOFF、manifest、交接。
