# B10-R5（B10 第五轮）——GAP-25/GL-11j 错编译检测体系化：B10 修复形状的多 O 级运行探针（A40/A47/A16-D10/A13）；B10 5/40——2026-12-27

> **状态（B10-R5，2026-12-27 20:0x）**：B10 第五轮（用户 2026-12-27“继续。开40轮。每轮结束后自动下一轮。”）；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；用户选 C → **Gate-L 其他关键块**；**D364 提示 R4+ core-first（R1–R3 为 FP 系列；R4 若仍 FP-only 需标注）**——本轮 **B10-R5 为 core-first：GAP-25/GL-11j 编译器正确性/错编译检测**（非 FP）；R4 为 A13 FP（如实标注）；**D363 成本红线**：每轮**单次推送**（code+docs+state 合 1 commit；不单独 docs/state/hash-fix 推送）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 内容：B10 修复形状固化为多 O 级运行探针（GAP-25/GL-11j）
- **新增** `crates/lanc/tests/miscompile_probes.rs::b10_closure_reborrow_probes_across_opt_levels`：把 B10-R1–R4 的**允许形状**（检查放行）固化成**运行探针**，在 `-O0/-O2/-O3/-Os` 四个优化级全部断言 `--run` 退出码（运行值）一致：
  1. `b10_probe_a40_branch`：`if c { r = f() } else { r = f() }`（消费闭包分支各一次，R41 修复）→ 5；
  2. `b10_probe_a40_early_return`：`if c { return f() } return f()`（R41）→ 5；
  3. `b10_probe_a47_readonly_inner`：`f=|| sa.w.inner.r.a; g=|| f()+f(); g()`（R42）→ 10；
  4. `b10_probe_a16_implicit_reborrow`：`let g: &mut Pair = sa.w.r; g.a = 7i64; g.a`（R43）→ 7；
  5. `b10_probe_a13_shared_read`：`f=|| sa.w.inner.r.a; t=sa.w.inner.r.a; f()+t`（R44）→ 10。
- **目的**：B10 的 FP 收窄不仅“检查放行”，还须**不引入错编译**——各 O 级运行值必须一致（若某级错编译 → panic/exit 不符），对应 GL-11j/GAP-25“错编译检测体系化”缺口；探针含完整 `#[panic_handler]`（panic 以 9/非 0 退出，不挂死）。
- **性质**：测试/证据增量（无编译器语义改动；不改 borrow 规则）；不是 FP-only 轮（core-first：GAP-25）。

## 2. 验证（B10-R5 构建；binary sha `7C3DBD39FD620647`）
- `cargo test -p lanc --test miscompile_probes`：**9/9 passed**（原 8 + 新 1；新探针 5 案例 × 4 O 级 = 20 次运行断言全过；输出 `B10_OPT_PROBES cases=5 opt_levels=4`）。
- `cargo clippy --all-targets -- -D warnings`：0；`cargo fmt` 通过。
- R-12 **11/11**（`b10r5`；sha `7C3DBD39FD620647`）；示例 19 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`）。
- `evidence -Update`：129/1909/6/1903/1905（测试 1904→**1905**；borrow 172 不变；checks 406）；`-CheckOnly` OK。

## 3. B10 CI 回填（截至 B10-R5 提交前）
- **B10-R1** `d1ba3023`：run `52088269927` **4/4 success**（回填 `d42e1ad3`）。
- **B10-R2**：代码 head `4c3b5cb6` run `52090083299` **4/4 success**；hash-fix head `ca25ee99` run `52090107261` **failure**——`test (windows-latest)` 的 `manc` audit `struct_fields_read_back_in_declaration_order` 失败（audit.rs:805；linux/arm/linux-full success）；**已知 windows audit 偶发族（B5-R17 记录同类），非 B10-R2 代码回归**；如实记录，不写成 clean。
- **B10-R3** `e0932e40`：run `52091469025` **4/4 success**。
- **B10-R4** `8b8e4d85`：run `52092558692` in_progress（本轮前查询）；结果下轮回填。
- **B10-R5**：本轮单次 push 触发；结果下轮回填；B10 未定义 clean 口径，不预判 clean。

## 4. 边界（诚实）
- **B10-R5**：GAP-25 错编译探针增量（测试/证据；不改语义）；**B10 5/40；非 B9**；B9 clean 36/40 不变；IR-83 OPEN；不预判 v57；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D364**：R1–R3 为 FP 系列；R4=A13 FP（如实标注）；R5 core-first（GAP-25）；R6+ 按 Lead 顺序：**GAP-03 → GAP-07/GL-04d → GL-04c → GL-11j**（core-first；FP 只在必要时穿插）。
- **后续（B10-R6+）**：GAP-07/GL-04d 可做语言层增量（如 ABI 版本/验证接口的可行部分）；GL-04c（并发：SpinLock/Once/线程/litmus，需多 crate 设计）；GAP-25 进一步（多目标矩阵/错编译探针扩展/可复现）；GAP-03（E5/E6 生命周期 GAP 如实；调用实参隐式重借等）；按 task-114/Lead。
