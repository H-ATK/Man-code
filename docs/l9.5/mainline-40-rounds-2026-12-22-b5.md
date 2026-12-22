# 主线 40 轮台账 · B5 批（2026-12-22 22:05 起，R1–R40）

> 用户 2026-12-22 22:05 指示：“继续。先清除后台准备好的带发送目标。然后重开40轮。”
> - **清除后台待发送目标**：已核查 `scheduled tasks = 0`、无运行中后台作业/待发送消息（`schedule_list` 为空；`job_list` 全部 completed/killed；无队列目标）。旧 **B4 goal** 暂停于 roundsStarted 7/40，保留历史、不再恢复。
> - **重开 40 轮**：从 **HEAD `f0c1d330`**（B4-R10 收口）重开 **B5 R1–R40**；台账 = 本文件。B4 台账 `docs/l9.5/mainline-40-rounds-2026-12-22-b4.md` 保留历史（B4 完成 R1–R10 后按用户“本轮结束后先暂停”收口）。
> - **goal**：复用 `goal-ef6d9edd-e403-4bb0-96af-df5d3546a968`（objective 已改为 B5；`roundsStarted=7`、`max=47` → 余 40 轮）；**tool 层仍 paused（模型不能 resume，需用户/系统恢复）**；R1 已在用户指令下完成，恢复后自动接续 R2。
> - **口径**：D93–D103（1.0 = Gate-L + 全部设计清单项、无排除项；主线核心先、其他线路后）；D90/D91/D72；Gate-L 未过/无发布/1.0 未完成；provenance≠签名≠发布；候选 C 冻结由 Lead/用户；不写“候选 C 已冻结”。
> - **优先级**：P0 GAP-03/07/25 → GL-11c → GAP-28/GL-11a → GL-04f/GAP-19 → GL-11b/d/f–k、GL-08/09/10、手册/dogfood/契约/COMMON-01；同时：F-05/F-03 复评支持、QEMU CI Stage 2、M-01 候选 C 证据重生成、R-06 回填。

## 轮次表（B5）

| 轮 | 日期 | 增量 | 验证 | 状态 | 提交 |
|---|---|---|---|---|---|
| B5-R1 | 2026-12-22 | **QEMU CI Stage 2（blocking）**：`ci.yml` 去 `continue-on-error`、QEMU step 更名去 `[observe]`、artifact `if-no-files-found: error`；`check.ps1` 加 `Step 'manual QEMU examples + lanc new flow (GL-05)'`（`manual-qemu-verify.ps1 -FailOnBlocked`；docs Step 后、QEMU boot smoke 前；~52s） | 独立 Step 8/8（51.6s）；全量门（含新 Step）待跑；**CI blocking run 51082097182（8e24c6b7）success**（QEMU step success + artifact gl-05-qemu-verify 1,841B；四 job 全 success） | ✅ 门绿（1749/0/6/146；QEMU 8/8；1072.6s）；**CI blocking run 51082097182（8e24c6b7）success**（QEMU step success + artifact gl-05-qemu-verify 1,841B；四 job 全 success） | 本提交 |
| B5-R2 | 2026-12-22 | **GAP-03（P0）任意层 Ref/Box 接收者链方法自动解引用**：check 逐层剥层找 impl + 共享层沿链判定（`&mut &T` 调 `&mut self` 拒绝）+ lower `deref_chain` 任意层；`rr: &mut &mut C` bump/get、`& &C` get、`&mut &mut Box<C>` bump；测试 1749→**1750**（新 `nested_ref_methods_auto_deref`；m4/b4 边界改判） | 定向 method_receiver 7/7、6 二进制 70/0、l-hir/l-mir/l-borrow 过；evidence 1754/6/1748/1750；**全量门 22:35:55–22:49:37（821.8s；1750/0/6/146；QEMU 8/8；QUALITY GATE PASSED；evidence OK；孤儿 0）**；门期间 Lead 冻结候选 C=b1d569b8（B5 不入 C） | ✅ 门绿；CI `51087484871` success、release `51087484803` success（dev-latest=R2 提交；C 仍 b1d569b8 已归档） | 本提交 |
| B5-R3 | 2026-12-22 | **GAP-03（P0）`&mut T` 实参→`&T` 形参共享重借用**：check `coerce_mut_ref_to_shared` 把实参改写为 `&*arg`（7 处实参点：函数/关联/构造器/枚举 payload/trait/方法/闭包）；`read(r)`/方法/关联/闭包/临时 `&mut` 允许（MIR `ref _n.*`）；`&T`→`&mut T` 与 let/赋值/返回仍拒绝；测试 1750→**1751**（新 `mut_ref_arg_reborrows_as_shared`；m5 反向负例 + m6 let 边界） | method_receiver 8/8；6 二进制 71/0；l-hir/mir/borrow 过；evidence 1755/6/1749/1751；**全量门 22:56:19–23:08:53（753.2s；1751/0/6/146；QEMU 8/8；QUALITY GATE PASSED；evidence OK；孤儿 0）**；门期间 HEAD 8367cf96→898df757（docs/verify only；crates/Cargo/check.ps1/ci.yml 零改动） | ✅ 门绿；CI/release 待回填 | 本提交 |
| B5-R4 | 2026-12-22 | **GAP-03（P0）`&mut T`→`&T` 共享重借用到 `let`/赋值/数组元素**：`coerce_mut_ref_to_shared` 增 Let/Assign/ArrayLit 三处；`let q: &C = r`（随后 `r.bump()`）、`q = r`（含字段）、`[r, r]`→`[&C;2]`；`&T`→`&mut T` 仍拒绝（m6 反向负例）；测试 1751→**1752**（新 `mut_ref_reborrows_at_let_and_assign` `--run` 39） | method_receiver 9/9；6 二进制 72/0；l-hir/mir/borrow 过；evidence 1756/6/1750/1752；**全量门尝试 1 失败（mut_slice_shared_let：unsized 重借用 len 错值）→ 排除 unsized；尝试 2 通过 23:21:21–23:35:11（830.2s；1752/0/6/146；QEMU 8/8；QUALITY GATE PASSED；evidence OK；孤儿 0）**；门期间 HEAD bed8fdb6→fbc73002（Lead docs only；crates/Cargo/check.ps1/ci.yml 零改动） | ✅ 门绿（尝试 2）；**CI `5c7dcd92` success + release success**（dev-latest=R4；C 仍 b1d569b8 归档） | 本提交 |
| B5-R5 | 2026-12-22 | **GAP-03（P0）`Vec<S>` 非 Copy 元素地点访问**：checker `place_ctx`+`infer_place`（Unary Ref/Field/Method/Index 基）；`&v[i]`/`&mut v[i]`/`v[0].n`/`&mut v[0].n`/`(&v[0].t) as &str`/`v[0].bump()`/`vv[0][1]`；值搬出/整体赋值/owned 字段搬出/`vec_push` 冲突仍拒绝；测试 1752→**1753**（新 `vec_noncopy_place_access_runs_and_borrows` `--run` 47 + 4 负例） | checks vec_* 28/28；borrow/method/box 63/0；evidence 1757/6/1751/1753（B2-R30 同步）；**全量门 23:43:30–23:56:16（765.7s；1753/0/6/146；QEMU 8/8；QUALITY GATE PASSED；evidence OK；孤儿 0）**；门期间 HEAD 5c7dcd92→c136554f（docs/verify only；crates/Cargo/check.ps1/ci.yml 零改动） | ✅ 门绿；CI/release 待回填 | 本提交 |
| B5-R5–R40 | — | 待续（见下方计划） | — | — | — |

## 计划（按优先级滚动调整；D103）
1. **主线核心 P0**：GAP-25（readall40k `-O2` 编译瓶颈 ~18.5s：20k 块/60k alloca/16MB IR；verify/moves/parse 热点；night soak；multi-machine；entry_alloca）、GAP-03（FnOnce、`&mut` match/if-let 绑定、`*r` 引用 T、自定义迭代器、方法 auto-mutation 余项、线程/锁/SMP/litmus）、GAP-07（cap_revoke_all、validate/EFAULT、页表/权限/TOCTOU/CR3/CoW/DMA、MMIO unmap、跨包、syscall 边界、user_rw 余项）。
2. **GL-11c**（HashMap 非 i64 键/Entry/for；vec_try_with_capacity；std/async/TLS/线程；allocator/Region/PlatformSpec）、**GAP-28/GL-11a**（位域、const 泛型、const fn 长度、枚举 payload 指针）、**GL-04f/GAP-19**、**GL-11b/d/f–k**、**GL-08/09/10**、手册/dogfood/契约/COMMON-01。
3. **发布线/候选 C 支持**（不越权）：F-05 已端到端验证（B4-R10）→ verify/independent 复评；F-03 一致集；M-01 候选 C 冻结后按 `docs/l9.5/m01-evidence-refresh-2026-12-22.md` §3 重跑；R-06 回填。
4. **里程碑**：候选 C 冻结后复评/证据重生成；B5-R40 收口。

## B5-R1（2026-12-22 晚）— QEMU CI Stage 2（blocking）
- 起点 HEAD `f0c1d330`（B4-R10 收口）；依据 `docs/l9.5/ci-qemu-examples-proposal-2026-12-22.md` §10 阶段 2 + 观察轮绿（run `51066915785` / `3b28db3e`：QEMU step success + artifact `gl-05-qemu-verify` 1,841B）。
- 改动：`.github/workflows/ci.yml`（QEMU step 去 `continue-on-error`、去 `[observe]`、artifact `if-no-files-found: warn→error`、注释记 Stage 2）；`scripts/check.ps1` 加 Step（docs Step 后、QEMU boot smoke 前；`-FailOnBlocked`；默认 OutDir 刷新 `docs/l9.5/gl-05-qemu-verify-2026-12-22.json`）；无 crates 改动。
- 验证：check.ps1 解析 0 错；独立 Step 8/8（51.6s）；**全量门 22:07:57–22:25:50（1072.6s；exit 0；1749/0/6/146；QEMU 8/8 PASS；QUALITY GATE PASSED；EVIDENCE COUNTS OK；docs Step PASS；QEMU boot smoke + H1 120；门后孤儿 0）**；门期间 HEAD f0c1d330 不变；门刷新 `gl-05-qemu-verify-2026-12-22.json`（git_head f0c1d330、22:25:29、8 例）随提交入库；**CI blocking run `51082097182`（`8e24c6b7`）completed/success**（四 job 全 success；Windows QEMU step success + artifact `gl-05-qemu-verify` 1,841B）。

### B5-R2（2026-12-22 晚）— GAP-03（P0）：任意层 `Ref`/`Box` 接收者链方法自动解引用
- 起点 HEAD `8e24c6b7`（B5-R1 收口；R2 工作树）；改 `l-hir/src/check.rs`、`l-mir/src/lower.rs`、`lanc/tests/method_receiver.rs` + 证据/文档/状态；诊断码 102；测试 1749→**1750**。
- 实现：check `find_method` 未命中时 loop 逐层剥 `Ref`/`Box` 查更内层 impl；`&mut self` 沿链检查共享 `Ref{mutable:false}`（`&mut &T` 拒绝）；lower `deref_chain` 逐层剥到 `self_ty`（任意层 `Ref`/`Box`），MIR 连续 `Deref` + `Ref`/`Copy`；move_check 仍按 `chain_has_ref` 拒绝经引用搬 owned。
- 测试：`method_receiver.rs` m4 改 `&mut &C` 调 `&mut self` → `E-TYPE-MISMATCH`；b4 改嵌套调不存在方法 → `E-METHOD-NOT-FOUND`；新 `nested_ref_methods_auto_deref`（`--run` 21；MIR `.*.*`/`ref mut`）→ 7/7；定向 70/0；`l-hir`/`l-mir`/`l-borrow` 单测过；evidence-counts 1754/6/1748/1750，`-CheckOnly` OK。
- 全量门：22:35:55–22:49:37（821.8s；exit 0；1750/0/6/146；QEMU 8/8 PASS；QUALITY GATE PASSED；EVIDENCE COUNTS OK；docs Step PASS contract-all fail=0 warn=2 info=5、manual 26/26；QEMU boot smoke + H1 120；孤儿 0）；门期间 HEAD 8e24c6b7→7068e732（Lead 候选 C 冻结 f2cc0638 / 夜间授权 7068e732；crates/Cargo/check.ps1/ci.yml 零改动）；**最终 1750 = 门 1750 + 0**。CI：（回填）；文档：gap-03-nested-ref-method-deref-2026-12-22.md、P-140、21 §374、B5 台账 R2、17/三环、HANDOFF、manifest。

### B5-R3（2026-12-22 晚）— GAP-03（P0）：`&mut T` 实参 → `&T` 形参共享重借用
- 起点 HEAD `8367cf96`（B5-R2 收口）+ 期间他人 docs；改 `l-hir/src/check.rs`、`lanc/tests/method_receiver.rs`；测试 1750→**1751**；诊断码 102。
- 实现：`coerce_mut_ref_to_shared`（want `&T`、actual `&mut T`、inner 同 → arg 改写 `&*arg` → MIR `ref _n.*`）；调用点 7 处（普通/关联/构造器/枚举 payload/trait dyn/固有方法/闭包间接调用）；仅实参位置。
- 测试：`method_receiver.rs` 新 `mut_ref_arg_reborrows_as_shared`（`--run` 51；MIR `ref _`+`.*`）；m5 改反向负例（`&T`→`&mut T`）；新 m6 let 边界；模块文档；8/8；6 二进制 71/0；l-hir/l-mir/l-borrow 过；evidence 1755/6/1749/1751。
- 全量门：22:56:19–23:08:53（753.2s；exit 0；1751/0/6/146；QEMU 8/8 PASS；QUALITY GATE PASSED；EVIDENCE COUNTS OK；docs Step PASS contract-all fail=0 warn=2 info=5、manual 26/26；QEMU boot smoke + H1 120；孤儿 0）；门期间 HEAD 8367cf96→898df757（Lead/verify/repair/independent docs；crates/Cargo/check.ps1/ci.yml 零改动；仅 verify 脚本）；**最终 1751 = 门 1751 + 0**。CI/release：R3 推送后待回填；R2 CI `51087484871` success、release `51087484803` success（dev-latest=R2 提交；C 仍 b1d569b8 且归档）。文档：gap-03-mut-ref-shared-reborrow-2026-12-22.md、P-141、21 §375、B5 台账 R3、17/三环、HANDOFF、manifest。

### B5-R4（2026-12-22 夜）— GAP-03（P0）：`&mut T`→`&T` 共享重借用到 `let`/赋值/数组元素
- 起点 HEAD `bed8fdb6`（B5-R3 收口）+ 期间他人 docs；改 `l-hir/src/check.rs`、`lanc/tests/method_receiver.rs`；测试 1751→**1752**；诊断码 102。
- 实现：`coerce_mut_ref_to_shared` 扩到 Let（infer 后，actual mut）/Assign（place_ty 已知时，含字段赋值）/ArrayLit（期望数组元素类型）；返回位置不适用（GAP-01 禁返回引用）；`&T`→`&mut T` 仍拒绝；**unsized 排除**（`&mut [T]`→`&[T]` 等仍 E-TYPE-MISMATCH；门尝试 1 抓到 `ref _.*` 胖指针 len 错值后加 `Slice/Str/TraitObject` 守卫；`mut_slice_shared_let` 负例保留）。
- 测试：`method_receiver` 9/9（新 `mut_ref_reborrows_at_let_and_assign` `--run` 39 = 13+8+18；MIR `ref _`+`.*`；m6 改 `let m: &mut C = q` 负例）；6 二进制 72/0；l-hir/mir/borrow 过；evidence 1756/6/1750/1752。
- 全量门：尝试 1 失败（`23:14:54–23:19:50`，exit 1；`checks::mut_slice_views_run_and_borrow`/`mut_slice_shared_let.man 应报错`；根因 unsized `&mut [T]`→`&[T]` 的 `ref _.*` 胖指针 len 错值）→ helper 排除 unsized（Slice/Str/TraitObject）、恢复负例；尝试 2 通过 `23:21:21–23:35:11`（830.2s；exit 0；1752/0/6/146；QEMU 8/8 PASS；QUALITY GATE PASSED；EVIDENCE COUNTS OK；docs Step PASS contract-all fail=0 warn=1 info=5、manual 26/26；QEMU boot smoke + H1 120；孤儿 0）；门期间 HEAD `bed8fdb6`→`fbc73002`（Lead docs/repair task-20；crates/Cargo/check.ps1/ci.yml 零改动）；**最终 1752 = 门 1752 + 0**。CI/release：待回填；文档：gap-03-mut-ref-let-assign-reborrow-2026-12-22.md、P-142、21 §376、B5 台账 R4、17/三环、HANDOFF、manifest。

### B5-R5（2026-12-22 夜）— GAP-03（P0）：`Vec<S>` 非 Copy 元素地点访问
- 起点 HEAD `5c7dcd92`（B5-R4 收口）+ 期间 Lead/repair/verify docs；改 `l-hir/src/check.rs`（`place_ctx`/`infer_place`、Index 非 Copy 两分支、Unary/Field/Method/Index 基）、`lanc/tests/checks.rs`（新 test）；B2 台账末行 `checks` 声明 384→385（旧约定）；测试 1752→**1753**；诊断码 102。
- 语义：允许 `&v[i]`/`&mut v[i]`/Copy 字段/`&mut` 字段/owned 字段借用/`&self`/`&mut self` 方法/嵌套 `Vec<Vec<T>>` 下标；拒绝值搬出（E-UNSUPPORTED）、owned 字段搬出（E-MOVE-OUT-OF-REF）、整体赋元素（E-UNSUPPORTED）、`vec_push` 冲突（E-BORROW-CONFLICT）。
- 验证：`vec_noncopy_place_access_runs_and_borrows` 1/1（`--run` 47 + 4 负例）；`checks vec_*` 28/28；borrow/method/box 63/0；evidence 1757/6/1751/1753；`-CheckOnly` OK。
- 全量门：23:43:30–23:56:16（765.7s；exit 0；1753/0/6/146；QEMU 8/8 PASS；QUALITY GATE PASSED；EVIDENCE COUNTS OK；docs Step PASS contract-all fail=0 warn=2 info=5、manual 26/26；QEMU boot smoke + H1 120；孤儿 0）；门期间 HEAD 5c7d92→c136554f（Lead/verify/repair docs；crates/Cargo/check.ps1/ci.yml 零改动；仅 verify 脚本）；**最终 1753 = 门 1753 + 0**。CI/release：R4 ci/release success；R5 待回填；文档：gap-03-vec-noncopy-place-access-2026-12-22.md、P-143、21 §377、B5 台账 R5、17/三环、HANDOFF、manifest。
