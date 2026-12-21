# GAP-25 P0：**lowering 预扫描三次 `FlagScan` 合并为一次**（`drop_flag_candidates`/`field_flag_candidates`/`leaf_flag_candidates` 各走一遍整棵函数体 → 一次 `flag_scan` + 三张纯派生表；readall 40k 的 main：**scan 116→≈39ms**，lower 段 0.432–0.438→**0.361–0.380s**）——readall 40k `--check` 1.90–1.99s → **1.83–1.87s**（中位 ≈1.85；≈1.05×；B3 起点 18.95s → **≈10.3×**）、readall 4k 0.26–0.27s；`init_flow.rs` +1 测试；测试 1736→1737；H3 仍过

> 台账：**B3** `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` R17；起点 HEAD `223b05c4`（B3-R16 收口）。
> 性质：**GAP-25（P0 编译器正确性/性能）**——B3-R16 后 readall 40k 1.90–1.99s；段：parse 0.197–0.211、check 0.286–0.315、**lower 0.432–0.438**（最大段）、verify1 0.197–0.202、borrow 0.081–0.085、moves 0.233、dce 0.056–0.058、verify2 0.002–0.003。临时插桩（`MAN_LOWER_PROFILE`，已移除）：`lower_body(fn=main)` = **431ms**：**scan1 = 116ms**（`drop_flag_candidates` + `field_flag_candidates` + `leaf_flag_candidates` = 三次全量 HIR 遍历）、dyn 8ms、**body = 307ms**（40k let + 40k 赋值、320k 局部、1.6M MIR 语句）、`FnBuilder::new` 0ms、`finish` 6ms。三个候选函数构造**同构** `FlagScan`（`roots`/`proj`/`cf_use`/`cf_drop`/`cf_fields`/`tys`；`scan_block(&f.body, false)`），仅出口过滤不同 → 一次 `flag_scan` + `drop_flag_candidates(&scan)`/`field_flag_candidates(&scan)`/`leaf_flag_candidates(&scan)` 纯派生。**语义不变**（三张表内容逐项相同）；**编译器轮（P0）→ D91 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1736 → 1737（+1：`init_flow.rs` 10→11）**；bins 仍 129；文法仍 69/95/17。

## 1. 背景（R16 后：lower 0.432–0.438s 是最大段；scan1 三次遍历 116ms）

- B3-R16 后 readall 40k 1.90–1.99s；段：parse 0.197–0.211、check 0.286–0.315、**lower 0.718–0.753 累计（段 0.432–0.438）**、verify1 0.915–0.955（段 0.197–0.202）、borrow 0.081–0.085、moves 0.233、dce 0.056–0.058、verify2 0.002–0.003。
- 临时插桩（`MAN_LOWER_PROFILE=1`；**已移除**；readall 40k 一次）：
  - `[lowfn] fn=main new=0ms lower_body=431ms finish=6ms`；
  - `[lowprof] body fn=main locals=320010 blocks=40004 scan1=116ms dyn=8ms body=307ms`。
- `lower_body` 开头的预扫描（B2-R4/R9/R12/R16..R21 混合路径）：
  - `drop_flag_candidates(f)`（R4 整根条件消费）、`field_flag_candidates(f)`（R9 字段级）、`leaf_flag_candidates(f)`（R12 未初始化根全叶）**各自**新建 `FlagScan`、对 `&f.body` 跑 `scan_block`、再按不同过滤条件导出；
  - 三者初始 roots（params）与 `scan_block` 完全相同 → **同一棵树走了三遍**；readall main 40k let + 40k 赋值：每遍 ≈39ms → **116ms**；
  - `dynamic_shapes(f)`（R16..R21）另走一遍（8ms；本轮未动）；`body` 307ms（逐语句降级/临时槽；本轮未动）。

## 2. 实现（B3-R17；`crates/l-mir/src/lower.rs` 单文件）

1. **`fn flag_scan<'a>(f: &HirFn, types: &'a TypeTable) -> FlagScan<'a>`**（新）：原三处初始化 + 参数 roots + `s.scan_block(&f.body, false)` 收拢为一份。
2. **三个纯派生函数**（参数从 `(&HirFn, &TypeTable)` 改 `(&FlagScan)`，内部不再扫描/不再建表）：
   - `fn drop_flag_candidates(s: &FlagScan) -> HashSet<u32>`：原出口条件（owned && init && !proj && (cf_use||cf_drop)）逐字保留；
   - `fn field_flag_candidates(s: &FlagScan) -> HashMap<u32, Vec<Vec<String>>>`：原出口条件（owned && init && !cf_use && !cf_drop && cf_fields 非空；paths sort+dedup）逐字保留；
   - `fn leaf_flag_candidates(s: &FlagScan) -> HashMap<u32, Vec<Vec<String>>>`：原出口条件（owned && !init && !cf_use && !cf_drop && cf_fields 非空；`owned_leaf_paths(s.types, root_ty)` 非空）逐字保留。
3. **`lower_body`**：三处调用改为 `let flag_scan = flag_scan(f, self.types);` + `self.flag_candidates = drop_flag_candidates(&flag_scan);` + `self.field_flag_candidates = field_flag_candidates(&flag_scan);` + `self.leaf_flag_candidates = leaf_flag_candidates(&flag_scan);`（顺序/赋值时点不变——仍在参数 roots 安装与 `for stmt in &f.body.stmts` 之前；`dynamic_elem_candidates` 用 `flag_candidates`/`leaf_flag_candidates` 的原逻辑不变）。
4. **未改**：`FlagScan` 结构体与 `scan_block`/`scan_stmt`/`scan_expr` 全部扫描语义、`proj`/`cf_use`/`cf_drop`/`cf_fields`/`tys`/`roots` 记录规则、三个候选的过滤/去重/排序、`owned_leaf_paths`、`dynamic_shapes`、`install_*`/`emit_*` 标志生成、`lower_stmt`/`lower_expr`/`new_local`/`emit`、诊断码/文案。

## 3. 正确性（一次扫描 ≡ 旧三次扫描）

- 旧：每个候选函数各自 `FlagScan{空表} → 参数 roots → scan_block(&f.body, false) → 导出`；`scan_block` 对同一 `f`/`types` 是纯函数（只写 `FlagScan` 表），`roots` 初始化相同 → 三份扫描结果逐项相同。
- 新：`flag_scan` 做一次同样的初始化+扫描；三个派生函数只读 `&FlagScan` 的 `roots`/`proj`/`cf_use`/`cf_drop`/`cf_fields`/`tys`，出口条件与旧逐字相同 → 三张表与旧逐项相同（互不写入、无顺序依赖；`leaf_flag_candidates` 用 `s.types` 即同一 `TypeTable`）。
- `dynamic_elem_candidates` 的过滤（`!flag_candidates.contains(r) && !leaf_flag_candidates.contains_key(r)`）读取同一结果 → 不变。
- 测试：`crates/lanc/tests/init_flow.rs` 10→**11**：新 `flag_scan_derives_three_candidate_tables_in_one_function`——同一函数内 R4 整根条件消费（`if c { drop(a) }`）+ R9 字段级（`let p = P(..); if c { let _x = p.s }`）+ R12 未初始化根全叶（`let mut q: P; q = P(..); if c { let _y = q.s }`）；`c=false` 与 `c=true` 两轮 `--run` 都 exit 0（守卫路径不泄漏/不双析构）；既有 init_flow/field/array/box 标志测试全过；回归 71 行/1096 passed/0 failed/1 ignored。

## 4. 性能证据（readall；单机 Windows debug；`--check`）

| 场景 | B3 起点 | B3-R10 | B3-R14 | B3-R15 | B3-R16 | **B3-R17** | 相对 B3 起点 |
|---|---|---|---|---|---|---|---|
| readall 4k | 0.62s | 0.34s | 0.32s | 0.28–0.30s | 0.27–0.28s | **0.26–0.27s** | ≈2.3× |
| readall 40k | 18.95s | 2.93–2.94s | 2.34–2.39s | 2.08–2.23s | 1.90–1.99s | **1.83–1.87s**（中位 ≈1.85） | **≈10.3×** |
| lower 段（40k） | — | — | 0.436s | 0.436s | 0.432–0.438s | **0.361–0.380s** | — |

- readall 40k 实测 7 次：1.84/1.85/1.87（首轮）+ 1.84/1.87/1.86/1.83（次轮；无并发）= **1.83–1.87s**，中位 ≈1.85s；`--check` exit 0；readall 4k：0.27/0.26/0.26（+首轮 0.27）→ **0.26–0.27s**。
- readall 40k 累计阶段（`MAN_PHASE_TIME=1`；累计 mark → 段 = 本次 − 上次；两次）：parse 0.197、check 0.288–0.291、**lower 0.652–0.668（段 0.361–0.380；R16 0.432–0.438）**、verify1 0.852–0.923（段 0.200–0.255）、borrow 0.938–1.023（0.086–0.100）、moves 1.170–1.267（段 0.232–0.244）、dce 1.226–1.328（0.056–0.061）、verify2 1.229–1.331（0.003）。
- 归因：scan 116→≈39ms（−77ms）→ lower 段 0.432–0.438→0.361–0.380（−0.06～0.08s）；readall 总耗时 1.90–1.99→1.83–1.87（−0.06～0.13s，≈−4%）；插桩验证 `scan1=116ms`（3 次扫描）→ 合并后 `flag_scan` 一次（≈39ms，与 `dyn=8ms` 同量级）。
- H3（B3-R17 后）：10k-fn 1.44s/183.6MB；10k-fields 0.23s/4.7MB；100k-lines 2.06s/253.1MB（R16 2.02s；预算 10s/2048MB）；200-deep 0.23s exit1；many-blocks-4k 0.45s/55.4MB；H3 STRESS PASSED。
- 下一步候选（如实）：**lower 段 0.361–0.380** 里 **body ≈307ms** 是主体（逐语句降级 + 320k 临时局部 + 1.6M MIR 语句；`new_local` 9 个并行 Vec push + 每次 `name.to_string()` 分配）；**check 0.286–0.315**、**parse 0.197–0.211**、**moves 0.232–0.244**（有环仍两遍；transfer 逐语句）、verify1 段 0.200–0.255（liveness ~131ms + 循环 ~65ms）；readall 仍合成最坏例；单机 Windows debug；未 release/Linux/夜间 `-Hours 8`/多机/parser 等价/`entry_alloca` 全槽类。

## 5. 测试 / 门 / 提交（回填）
- 测试数：1736 → **1737**；`init_flow.rs` 10→11；诊断码 **102**；内建名 **32 行**；文法 69/95/17；bins 129。
- H3（B3-R17 后）：10k-fn 1.44s/183.6MB；10k-fields 0.23s/4.7MB；100k-lines 2.06s/253.1MB；200-deep 0.23s exit1；many-blocks-4k 0.45s/55.4MB；H3 STRESS PASSED。
- precheck（D91 P0 轮：1 次通过）——2026-12-22 07:09:35–07:15:21（≈346.2s；开跑 HEAD `223b05c4`（B3-R16 收口）+B3-R17；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（71 行/**1096** passed/0 failed/1 ignored：`l-mir/verify` **26**、`move_borrow` **3**、`init_flow` **11**、`method_receiver` 2、`closure_owned_capture` 7、`const_strings` 18、`checks` 384/1 ignored、`dap` 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0（`EVIDENCE COUNTS OK`）。
- **官方门尝试 1 通过（稳定树；2026-12-22 07:15:21–07:26:20，≈658.5s；开跑 HEAD `223b05c4`（B3-R16 收口；树含 B3-R17 未提交改动；D91 门中 → 窗内无提交 `223b05c4..HEAD` 空）**：**exit 0 / 1737 passed / 0 failed / 6 ignored / 146 行 / 658.5s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`l-mir/verify` **26**、`move_borrow` **3**、`init_flow` **11**、`method_receiver` 2、`closure_owned_capture` 7、`const_strings` 18、`checks` 384/1 ignored、`box_heap` 7、`box_field_move` 6、`borrow_soundness` 44、`replace_swap` 4、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`cli` 64、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`223b05c4..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1737 = 门 1737 + 0**（R16 1736 + `init_flow` +1）。**D91 实测**：precheck 1 次通过 + 门 1 次；无失败/flake；门 658.5s（~11.0min）。
- **P-51**：窗内无提交（`223b05c4..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1737 = 门 1737 + 0**；**提交**：**`f3abdb5a`**（`crates/l-mir/src/lower.rs` `flag_scan` 合并、`crates/lanc/tests/init_flow.rs` 10→11、`evidence-counts.json`（tests 1741）、B3-R17 证据、P-126、21 §359、22 GAP-25、17 编译器正确性行、三环 GL-09 GAP-25 行、B3 台账、B2 台账 `init_flow` 声明 + 状态提交）；**门后孤儿 0**；**下一轮 B3-R18 自动开始**。

## 6. 边界（如实）与后续
- **本轮范围**：`crates/l-mir/src/lower.rs` 的 `flag_scan`（一次扫描）+ 三个候选派生函数 + `lower_body` 调用点；新 `init_flow.rs` 测试 1 个。
- **未做/边界**：`FlagScan` 本身每次仍 O(函数体)（一次）；`dynamic_shapes`（8ms）另走一遍未合并；`body` 307ms（逐语句降级/`new_local` 9 表 push/`name.to_string()`/临时槽）未动；`check`/`parse`/`moves`/`verify1` 未动；readall 仍合成最坏例；版本/平台边界同上（单机 Windows debug；未 release/Linux/夜间 soak/多机/parser 等价/`entry_alloca` 全槽类；未做形式化）。
- 仍缺（D90 全部 1.0 必做）：GAP-25 余项（readall 继续：lower body/check/parse/moves（有环）/verify1、临时槽生命周期、liveness transfer 稀疏/持久；夜间 `stress-h3-soak.ps1 -Hours 8` 实跑归档、Linux 宿主原生全量、多机/RSS、parser 形式等价、`entry_alloca` 全槽类、H2 长期）；GAP-03 余项（FnOnce、方法 auto-mutation 余项、`*r` 引用 T/更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、线程/锁/SMP/litmus、泛型 move/`Vec` 元素级 move、Drop trait、条件分支流敏感、`Shared` 引用 T）；GAP-07 余项（映射/权限/页表校验、`cap_revoke_all(domain)`、`validate`/EFAULT、故障处理、TOCTOU、页表隔离/CR3、CoW/在途 DMA、MMIO 解映射、跨包域检查、syscall 边界自动转换等；注：`user_slice_addr`/重叠检测/32 位上限已由新批 R13/R37/R38 实现，22 行「仍缺」文本陈旧待清理）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`、`Box<HashMap>` for/Entry、`vec_try_with_capacity`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-28 余项（位域/寄存器布局 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置、枚举内指针/函数指针载荷、闭包/条件函数指针初值、`const fn` 内 const 指针/函数指针调用、`const` 聚合里的指针）；GL-04f/GAP-19 余项（`if let`/`while let`/`let ... else` 等）；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-25 仍 🟡**（B3-R1/R5/R6/R9/R10/R11/R14/R15/R16/R17 十刀：readall 40k 18.95→1.83–1.87s ≈10.3×；夜间 soak/Linux 宿主/多机/parser 等价/临时槽生命周期/lower body/check 继续仍在）；GAP-03、GL-11c/GAP-30、GAP-07、GAP-28、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1737**；bins **129**；文法 69/95/17。
- **落点/经验**：① **多个候选/预扫描若遍历同一棵树，合并为一次 + 纯派生**：`drop_flag_candidates`/`field_flag_candidates`/`leaf_flag_candidates` 三份 `FlagScan` 同构（同 roots、同 `scan_block`），合并后 readall 40k main 的预扫描 116→≈39ms、lower 段 −0.06～0.08s；② **先用插桩把 lower 拆成 `new`/`scan1`/`dyn`/`body`/`finish`**：`body ≈307ms`、`scan1=116ms`、`dyn=8ms`——大头在 body，但 scan1 是低风险高确定性收益；③ 派生函数只读 `&FlagScan`（不改表），三张表内容逐项不变；④ 新测试在同一函数里放三类标志（整根 R4 / 字段 R9 / 未初始化全叶 R12）并跑 `c=false`、`c=true` 两轮，钉住合并后三表共存不串扰；⑤ 注意 `--emit-mir` **不打印 flag 局部名**（`Local.name` 不进 MIR 文本）→ 测试别断言 `<drop-flag:#` 之类子串，改用 `--check`/`--run` 行为断言；⑥ 下轮候选：lower body 307ms（`new_local` 9 表 push/`name.to_string()`/临时槽）、check 0.29、parse 0.20、moves 0.23、verify1 0.20；⑦ claims 注记同前（数字变化要在台账写「当前（B2-R30 当时 N；B3-Rxx 起 M）」）。

## 7. 备注
- 同轮只动 `crates/l-mir/src/lower.rs`（`flag_scan` 合并 + 三个派生函数 + `lower_body` 调用）与 `crates/lanc/tests/init_flow.rs`（+1 测试）；其余 lowering 行为/诊断/verify/borrow/codegen 零改动；未改 R14/R15/R16 与 R10/R11/R9 的优化。
