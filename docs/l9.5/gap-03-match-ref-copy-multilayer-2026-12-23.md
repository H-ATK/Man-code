# GAP-03（P0）引用 `match` 增强：Copy 载荷绑定按值拷贝 + 任意层引用 scrutinee（B5-R11，2026-12-23 凌晨）

> 性质：**GAP-03（P0 借用/所有权）主线增量**；B5 批第 11 轮（夜间 20 轮内）。承接 B5-R10（`match &e`/`&mut e`/`&x` 自动解一层；引用载荷绑定一律拒）。本轮两点：
> ① **Copy/纯数据载荷绑定按值拷贝**：`match &e { E::B(v) => v + 1 }`、`match &mut e { E::B(v) => v * 2 }`（不搬走、不写回；owned 载荷绑定仍拒）；② **任意层引用**（≤8 层）：`match & &e`、`match rr`（`rr: &mut &mut E`）、`match &rr`（3 层）、`match & &x`（`&&i64`）逐层 `Deref` 读 tag/值。
> 改动：`crates/l-hir/src/check.rs`（Match 臂：循环剥 0..8 层 Ref；引用载荷绑定仅对非 Copy/纯数据载荷报 `E-UNSUPPORTED`）；`crates/l-mir/src/lower.rs`（`lower_match` 多层 `Deref` 投影、`lower_match_literals` 多层 `Deref` + Copy；`consuming=false` 保持）；`crates/lanc/tests/checks.rs`（新 `match_ref_payload_copy_and_multilayer`；R10 测试负例改 owned 载荷）；`docs/l9.5/mainline-40-rounds-2026-12-20-b2.md`（B2-R30 `checks` 389→390）；测试 1757→**1758**（bins 129、ignored 6、cargo-passed 1756、门预期 1758）；诊断码 102 不变。

## 1. 语义（新支持/仍拒绝）
- **允许**：引用 scrutinee 的 **Copy/纯数据**载荷绑定按值拷贝：`match &e { E::B(v) => v + 1, _ => 0 }`、`match &mut e { E::B(v) => v * 2 }`（`v` 是 payload 类型 `i64` 的副本；不修改 `e`）；`match & &e`、`match & &x`、`rr: &mut &mut E` 直接 `match rr`、`match &rr`（3 层）；owned 载荷仍可 `match &o { O::S(_) => .. }`（`_` 无绑定）不搬走。
- **仍拒绝**：引用 scrutinee 的 **owned 载荷绑定** `match &o { O::S(s) => .. }` → `E-UNSUPPORTED`「引用 `match` 的 owned 载荷绑定暂不支持（Copy/纯数据载荷按值拷贝可绑定）」（用 `match o` 按值或 `match *m`）；引用绑定 `v: &T`/`&mut T`（绑定模式）未做；`&&` 表达式须写 `& &`（逻辑与 token）；`if let` 仍未设计。
- 实现：checker 循环剥 Ref（≤8 层）直到 enum/整数/bool/char → `scrutinee_ty`；`ref_match=true`；Variant 臂：`ref_match` 时逐 binding 检查 `element_copyable`（Copy/纯数据），非 Copy → 报错（Copy 的照常插 locals，类型=payload；lower 走既有 `EnumPayload` 读取 `scrutinee_place.*` 拷贝）。lower：`lower_match` 循环剥 Ref 层到 enum，逐层 push `Projection::Deref{ty}`；`consuming = !ref_scrutinee && …`；`lower_match_literals` 同样多层 Deref + `Operand::Copy`。

## 2. 验证
- 新 `match_ref_payload_copy_and_multilayer`（`checks.rs`）：`--run` **153** = 1177 % 256（6+10+100+1000+10+1+50）；覆盖 `&e { E::B(v) => v+1 }`、`&mut e { E::B(v) => v*2 }`、`& &x` 字面量、`& &e`、`rr: &mut &mut E` 直接 match、`&rr`（3 层）、`&o { O::S(_) => .. }`；R10 测试负例改为 **owned** 载荷绑定 `&mut o`/`&o` → `E-UNSUPPORTED`+「引用 `match` 的 owned 载荷绑定暂不支持」。
- 回归：`checks match_*` 8/8；`borrow_soundness` 44 + `method_receiver` 9 + `box_heap` 7 + `move_borrow` 3 + `closure_owned_capture` 2 = 65/0；`l-hir`/`l-mir`/`l-borrow` 过（gate）。
- `evidence-counts -Update` → bins 129 / tests **1762** / ignored 6 / cargo-passed **1756** / 门预期 **1758**；`-CheckOnly` OK（31 处声明；含 B2-R30 更新）。
- **全量门（含 QEMU 8/8）`2026-12-23 01:51:12–02:02:35`（683.2s ≈11.4min；exit 0；**1758 passed / 0 failed / 6 ignored / 146 行**；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=2 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；门后孤儿 0）**。门期间 HEAD 保持 `dfca3d84`（无提交；`crates`/`Cargo.toml`/`Cargo.lock`/`check.ps1`/`ci.yml` 零改动）→ 门所测代码/测试树 = 本提交树；P-51 无需；**最终 1758 = 门 1758 + 0**。
- CI/release：R9（`eca62eae`）ci/release success；**R10（`dfca3d84`）ci success + release success**（dev-latest=R10 提交；C 仍 b1d569b8 归档）；**R11（`86afea6e`）ci success + release success**（dev-latest=R11 提交；C 仍 b1d569b8 归档）；R12 推送后待回填；候选 C 仍 `b1d569b8`（B5 不入 C）。

## 3. 边界/后续
- 未做：引用绑定 `v: &T`/`&mut T`（`match &mut e { E::B(v) => *v = .. }` 写载荷仍须 `match *m`/`m` 或先取字段）；`&mut` 写回载荷；`if let`/`while let`；`&&` 需空格；`match` 块体/守卫（GL-04f 语法未设计）；GAP-03 其余项（FnOnce、`*r` 引用 T、自定义迭代器、线程/锁/SMP、泛型 move、Drop trait、流敏感、`Shared`、unsized 重借用）仍开放；GAP-03 未关闭。
- 不声称 GAP-03 关闭/Gate-L 过/1.0 完成；诊断码 102；测试 1758。
