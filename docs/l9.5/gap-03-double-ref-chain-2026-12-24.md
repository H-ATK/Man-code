# GAP-03：双重/多重引用链 `&mut **r`、`&mut ***r2`（引用链基解析 + 重借用别名）（B6-R20，2026-12-24 上午）

> **状态**：实现/测试完成；全量门/CI 见 §4；**IR-42 [P0] OPEN（R-12：同函数 Vec 元素借用后 R18 组合 FP+FN；根因 R5 非入口块 vec_push 映射 + R1 静态回退；R20 非引入者，见 `ir-42-r12-straight-block-vecpush-2026-12-24.md`）→ 按 D159/D160 R20 CI/回填 HOLD、不 clean 收口**；修复见 R21 hotfix；**GAP-03 仍 OPEN**；GL-11c 仍 OPEN；P0 不 waiver；L2。**范围**：`crates/l-borrow/src/check.rs`（ref_bases 基链式解析、R26 事实重写链式解析、map_read_place 链式解析、直接重借用被借中间引用拒绝、祖先别名冲突规则）+ `crates/lanc/tests/borrow_soundness.rs`（+1 测试 `double_ref_chain_resolves_base_and_aliases`）；无诊断码/语法/其它 crates；测试 **1793→1794**；`borrow_soundness` 61→**62**；`checks` 406 不变。

## 1. 缺口（GAP-03 续；`&mut &mut T` 双层引用）
`r0=&mut x; r=&mut r0; q=&mut **r`（以及 `***r2`）：
1. 基解析只经 `ref_bases` 解**一层**：q 的 `ref_bases`/事实 root 停在 `r0`（path `[Deref]`）而非 `x` → `x=5`（q 活跃）**漏报**；`**r = 5` 的 probe 为 `r0.[Deref]` 映射不到 x → 与 `q=&mut **r`、`q=&mut *r0` 的写冲突**漏报**；
2. `r=&mut r0; q=&mut *r0`（经被 `r` 可变借用的中间引用 `r0` 直接重借用）未拒——Rust E0499（`cannot borrow *r0 as mutable more than once`）；R20 前仅在 `x=5` 时才拒（且 `**r=5` 场景漏）。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. **ref_bases 基链式解析**（`Rvalue::Ref`）：`root_is_ref && path` 以 Deref 开头时，逐层经 `ref_bases[cur_root]` 解到最终根（`r→r0→x`、`***r2`），逐层把引用局部记入 `ancestors`；
2. **R26 事实重写链式解析**：`collect_refs` 出来的事实（`&mut **r`）同样逐层重写 root/path/ancestors（`q` 事实 root=x、anc=[r,r0]）；
3. **map_read_place 首层 Deref 链式解析**：fid 得到 `r` 的基 `r0` 后，若 path 仍以 Deref 开头且 state 中有唯一 `holder==r0 && holder_path 空` 的事实（NLL 保留的 `r0` 事实）→ 继续解到 T；`**r=5` 在 r0 事实活跃时可映射到 x；
4. **直接重借用被借中间引用**：新建事实首祖先 `a` 为引用局部、且 state 有事实 `root==a`（`holder != a`，排除参数/自身基事实）→ 拒（`无法借用 x：中间引用 r0 正被 &mut r0 借用`）——`r=&mut r0; q=&mut *r0`；**正例** `r0=&mut x; q=&mut *r0`（r0 未被借；root==r0 的事实无）不误报；
5. **祖先别名冲突**（`conflict_with_excluding`）：map probe 路径以 Deref 开头、某活跃事实 `ancestors` 含 `probe.root`、root 不同、且 `probe.root` 无自身活跃事实时冲突——`q=&mut **r`（root=x, anc 含 r0）与 `**r=5`（probe root=r0 path [Deref]）→ 拒；仅对 map probe 生效（orig 回退不触发），保 R27 `*a` 读源（共享重借用存活）允许；
6. `**r` 写入后 `r0=&mut y; *r0=7`（r0 已不被需要）保持允许（Rust 同）。

## 3. 行为（实测；7 例新测试 + rustc 1.100.1 对照）
- 拒：`q=&mut **r; x=5; *q`；`q=&mut ***r2; x=5; *q`；`r=&mut r0; q=&mut *r0`（直接重借用被借中间引用）；`q=&mut **r; **r=5; *q`（写 `**r` 与 q 冲突）；`q=&mut *r0; x=5; *q`。
- 允：`**r=5; r0=&mut y; *r0=7`（Rust 同允许）；`q=&mut **r; *q=6`。
- 探针：p6 别名 `r0=&mut x` 重赋仍拒；r3 `r0=&mut y` 在 r 活跃时拒；`*r=2`/`*p=3` 交替（r26）保持；R27 `*a` 读源允许、R28 参数重借用允许。
- 回归：`borrow_soundness` **62/62**；`method_receiver` 9/9；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`checks vec_` 38 全过。

## 4. 测试与证据
- `borrow_soundness` 61→**62**（+1 测试 `double_ref_chain_resolves_base_and_aliases`：5 拒 + 2 允）；总测试 1793→**1794**（1798 tests / 6 ignored / cargo-passed 1792 / +2 rerun=1794）；`checks` 406 不变；bins 129；诊断码 102。
- `evidence -Update` → 129/1798/6/1792/1794；`-CheckOnly` OK（B2 `borrow_soundness` 62、`checks` 406 同步）；`clippy -p l-borrow --all-targets -- -D warnings` 通过。
- 全量门：**通过：`11:57:44–12:14:00`（976.5s ≈16.3min；exit 0；1794 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 29 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `70f38784..64fdcce3` 含 Lead D154 恢复全线（AGENTS/文档；未触碰本线文件）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`（其余 crates/Cargo/check.ps1/ci.yml 零改动）；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R20 只跑 CI。
- CI：`ff6bc1b3` 的 CI（run 51507322840）实测 `completed/success`（仅 `ci`：4 job 全绿；release 未触发——D121–D138 发布冻结）；但 **IR-42 显示 R20 门/CI 未覆盖该组合 → 按 D159/D160 R20 CI/回填 HOLD（不 clean 收口、不 backfill）**；修复见 R21 `ir-42-r12-straight-block-vecpush-2026-12-24.md`；IR-39/IR-40 CLOSED（v20；dev-latest 已删；releases=[]/tags=[]；C+3 未上传）；C+3 仅内部冻结；无发布。

## 5. 边界（诚实）
- 覆盖：`&mut **r`/`&mut ***r2` 建借用与 `**r` 读写；`r=&mut r0; q=&mut *r0` 直接重借用被借中间引用；`**r=5; r0=&mut y` 正例；R26/R27/R28 语义保持。
- 已知差异/未覆盖：`r=&mut r0; q=&mut *r0` 在 `r` 已死（不再使用）时 Rust 仍在 q 创建点拒（E0499），本实现可能延后到写 `x` 时报（仍拒；r2 场景 `r` 活跃时已在创建点拒）；`*r0` 直接写/读（`r=&mut r0; *r0=5` 且 r 之后仍用）未系统覆盖；`&mut **r0`（经 `**r0` 多级）组合未单测；**GAP-03 仍 OPEN**（FnOnce、自定义迭代器、线程/锁/SMP、更多嵌套/组合）；GL-11c/GAP-07/25 仍 OPEN；候选树不含 B6；不宣称 Gate-L/1.0 完成；无发布；P0 不 waiver；L2。
