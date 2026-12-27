# B10-R7（B10 第七轮；core-first）——GAP-25/GL-11j 错编译检测体系化·批 2：B9 闭包允许形状 + B10-R6 字段析构 多 O 级运行探针；B10 7/40——2026-12-27

> **状态（B10-R7，2026-12-27 20:0x）**：B10 第七轮（用户 2026-12-27“继续。开40轮。每轮结束后自动下一轮。”）；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；用户选 C → **Gate-L 其他关键块**；**D364**：R1–R3 FP 系列、R4=A13 FP（如实）、R5 GAP-25、R6 GL-04a、**R7 core-first：GAP-25/GL-11j 错编译检测批 2**；**D363/D365 成本红线**：每轮**单次推送**（code+docs+state 合 1 commit；不单独 docs/state/hash-fix 推送）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 内容：错编译探针批 2（B9 闭包 + B10-R6 字段析构；-O0/-O2/-O3/-Os）
- **新增** `crates/lanc/tests/miscompile_probes.rs::b9_b10_closure_drop_probes_across_opt_levels`（6 案例 × 4 O 级 = 24 次运行断言）：
  - P1 闭包别名链一次（R37/R39 允许）：`f=|| take_w2(sa.w); let g=f; g()` → **21**；
  - P2 分支别名各一次（R41）：`if c { let g=f; r=g() } else { r=f() }` → **21**；
  - P3 只读闭包别名两次（R39/R42）：`f=|| sa.w.inner.r.a; let g=f; g()+g()` → **42**；
  - P4 `drop(p.s)` 字段析构（B10-R6）：`drop(p.s); return p.k` → **1**；
  - P5 嵌套字段析构：`drop(o.p.s); string_len(o.z)` → **2**；
  - P6 条件字段析构：`if c { drop(p.s) }; return p.k` → **7**。
- **目的**：B9 闭包消费/别名修复与 B10-R6 字段析构不仅“检查放行”，还须**不引入错编译/重复析构/错值**（各 O 级运行值一致）；B9 修复此前只有编译/检查侧证据，本轮补多 O 级运行证据（GAP-25/GL-11j“错编译检测体系化”）。
- **实现细节**：drop 探针用独立最小 fixture（避免未使用 `sa` 告警污染 stderr；`run_exit` 断言 stderr 为空）；回调用完整 SA fixture（`take_w2(sa.w)` → `p5.a=21`）。

## 2. 验证（B10-R7 构建；binary sha `2C126DB76A6A847A`）
- `cargo test -p lanc --test miscompile_probes`：**10/10 passed**（原 9 + 新 1；新探针 24 次运行断言全过；输出 `B9_B10_OPT_PROBES cases=6 opt_levels=4`）。
- `cargo clippy --all-targets -- -D warnings`：0；`cargo fmt` 通过。
- R-12 **11/11**（sha `2C126DB76A6A847A`）；示例 19 正确；测试 1906→**1907**；borrow 172 不变；`evidence -Update`：129/1911/6/1905/1907；`-CheckOnly` OK。

## 3. B10 CI 回填（截至 B10-R7 提交前）
- **B10-R1** `d1ba3023`：run `52088269927` **4/4 success**。
- **B10-R2**：代码 head `4c3b5cb6` run `52090083299` **4/4 success**；hash-fix head `ca25ee99` run `52090107261` **windows `manc` audit flake**（已知偶发族；linux/arm/linux-full success；如实、不写成 clean）。
- **B10-R3** `e0932e40`：run `52091469025` **4/4 success**。
- **B10-R4** `8b8e4d85`：run `52092558692` **4/4 success**。
- **B10-R5** `cdcebc93`：run `52093080639` **4/4 success**。
- **B10-R6** `633fb3c8`：run `52094542777` in_progress（本轮前查询）；结果下轮回填。
- **B10-R7**：本轮单次 push 触发；下轮回填。B10 未定义 clean 口径，不预判 clean。

## 4. 调研（R7 期间；未改代码；如实记录）
- **A14 复现**（`b10r7` 探针 N1/N3）：嵌套闭包 `f=|| { let g=|| sa.arr[0]...; g() }` 后移出 `sa.w`/读 `sa.w` 仍被拒（根捕获粗化 + 嵌套闭包非纯只读判定）；A15（FnMut 写 env）当前实际已允（K1/K2/N4 探针；矩阵 A15 状态待复核）；A18 根写 Rust 侧亦多为 E0506（“视别名”）。A14 修复需嵌套闭包捕获路径/纯只读递归判定（改动较深，→R8+ 评估）。
- **move-out-of-ref 安全探针**（M1–M6）：`let t = *r` / `r.s` / `(*r).s` → **E-MOVE-OUT-OF-REF**；`drop(*r)` → E-DROP-REF；`Vec<String>` 下标 → E-UNSUPPORTED；`let b: &mut P = r` → E-BORROW-CONFLICT（均已拒，无 FN）。
- **GAP-07/GL-04d 现状**：剩余为页表/映射权限/CR3/EFAULT/TOCTOU/在途 DMA/IOMMU/MMIO 解映射/任务重启/syscall 边界/ABI 版本（硬件/内核 ENV 或 GL-08 FFI 范围）；语言层可行项（UserPtr/UserSlice/copy/range/checked/cap 生命周期）R13–R15/R27–R29/R34/R37 已做。
- **GL-04c 现状**：`SpinLock`/`Mutex`/`Once`/线程 API/litmus/SMP 未做；实现需多 crate（l-types/l-hir/l-mir/l-codegen/tests）设计；→R8+ 评估首个受限增量（如 `Once` 或 `SpinLock` 类型层）。

## 5. 边界（诚实）
- **B10-R7**：GAP-25 错编译探针批 2（测试/证据；不改语义）；**B10 7/40；非 B9**；B9 clean 36/40 不变；IR-83 OPEN；不预判 v57；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363/D365**：本轮 1 次推送；下轮回填本轮哈希与 CI。
- **后续（B10-R8+）**：按 D364：GAP-03（A14 嵌套闭包/剩余 FP 评估；A15 状态复核）→ GAP-07/GL-04d（ENV 边界如实；ABI 版本归 GL-08）→ GL-04c（首个受限增量：`Once`/`SpinLock` 类型层或 23 章静态契约）→ GL-11j；GL-04a 续（临时字段/经 Box 字段保守项）；每轮单次推送+CI。
