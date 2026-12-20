# GAP-25 编译器正确性计划（GL-09 G9-h / GL-10 S-3）

> 状态：🟡 **十三刀已落（第 159–172 轮）**；GAP-25 **未关闭**；conformance 226（正例 108 / 负例 118；第 229 轮扩 8 正 + 7 负）；第 165 轮修 Windows 宿主 `-g` 可复现；第 166 轮落证据脚本 + H2 stdout 差分 + 跨目标五档；第 167 轮加 QEMU 目标机运行（aarch64/riscv64/riscv32 × `-O0/-O2`）；第 168 轮加失败最小化归档（10 例 + 常驻测试）；第 169 轮加机器可读文法（64 规则）+ 判定规则（12 条 + 优先级表）；第 170 轮加 26 条 parser 代表样本 + 05 §4.1.1 回填 + extern 声明返回类型修复；第 171 轮加 conformance 系统分组（9 类 / 211 例 / min_total 校验）；第 172 轮加 Linux/ELF 目标产物 clean rebuild 可复现 + Alpine quick smoke。
> 规范：22 章 GAP-25、17 章 §3.2.16.1 G9-h / §3.2.16.2（GL-10 编译器行为稳定）、15 章测试门。
> 出口：22 章关闭条件 5 条全绿；**不得 waiver**（P0）。D88（2026-12-15）：GAP-25 收口纳入 **GL-11j（当前 1.0 必过）**；未关闭结论不变。

## 1. 关闭条件（22 章 GAP-25）

1. 机器可读文法 + 唯一判定规则 + **conformance 用例 ≥200 条**（类型/借用/能力/并发/ABI）；
2. **Man↔C 差分 + 错编译回归**（失败最小化 + 入 CI）；
3. **多 target（x86_64/aarch64/riscv64/freestanding）+ 多优化级（O0..O3/Os）矩阵**；
4. **可复现构建**（同一源码 → 相同产物/哈希策略，与 GAP-12 联动）；
5. 证据不手写当前数字，全部由脚本/CI 产出。

## 2. 已落地（第 159–172 轮，`crates/lanc/tests/conformance.rs` + `miscompile_probes.rs` + `crates/l-frontend/tests/grammar_contract.rs`，常驻 `check.cmd`）

| 证据 | 内容 | 判定 |
|---|---|---|
| 语义 conformance 矩阵 | **108 例**（核心 39：第 159 轮 27 + 第 160 轮 5 + 第 163 轮 7 + 第 164 轮扩展 61：8 种整数类型的算术矩阵、负数/一元负号、12 种整数转换、bool/char/浮点转换、`unchecked`、while-continue、loop/for/gcd/sum_digits/嵌套 break/continue/early return、struct 方法/关联函数/嵌套/Copy、enum、trait 双实现、`dyn Fn`、切片/数组/Vec、String/format、atomic/volatile/static/裸指针）：算术/优先级、while、for 范围、continue/break、递归、循环、struct 字段/方法、enum+match（载荷与 unit）、数组/切片/Vec 遍历、数组按值、捕获闭包、函数指针、trait 静态分派、`dyn` 分派、Result/Option/`?`、`&mut` 参数、原子 RMW、位运算、浮点格式与转换、char 转换、短路求值、bool/else、early-return 链、数组下标写 | 每例 **`-O0/-O1/-O2/-O3/-Os` 五档**各跑一次：**stdout 与期望逐字节一致、退出码 0、五优化级输出相同**（100×5 = 500 次运行） |
| 负例 conformance | **118 例必须被拒**（核心 34：第 160 轮 23 + 第 163 轮 11；第 164 轮扩展 77：类型/名字/语法/泛型/属性、借用/移动/Cap、unsafe/域/asm/ISR/CS/原子规则、trait/format/static 等，含 P0-20 `as` 白名单、P0-21 Cap 复制回归）：Cap 复制/伪造/未初始化/数组重复；String 聚合重复/move 后使用/双 drop；借用冲突；返回引用逃逸；常量越界；非法 cast；类型不匹配；user 域 unsafe；unsafe 缺失；ISR 返回/分配/阻塞/间接/外部/CS 嵌套/非 x86 目标；CS 内 format；Shared 无令牌 | `--check` 必须失败且 stderr 含预期码（`E-CAP-COPY`/`E-CAP-FORGE`/`E-UNSUPPORTED`/`E-USE-AFTER-MOVE`/`E-DOUBLE-DROP`/`E-BORROW-CONFLICT`/`E-BORROW-ESCAPE`/`E-INDEX-OOB`/`E-CAST-INVALID`/`E-TYPE-MISMATCH`/`E-DOMAIN-VIOLATION`/`E-UNSAFE-REQUIRED`/`E-ISR-RET`/`E-ISR-ALLOC`/`E-ISR-BLOCKING`/`E-ISR-INDIRECT`/`E-ISR-EXTERN`/`E-ISR-CS`/`E-ISR-TARGET`/`E-CS-EFFECT`/`E-PARSE-SEMI`/`E-ATTR-UNKNOWN`/`E-ISR-REASON`/`E-DROP-CAP`/`E-MATCH-NON-EXHAUSTIVE`/`E-FORMAT-NEEDS-FORMAT`/`E-STATIC-NOT-SYNC` 等；扩展例另覆盖 `E-ASSIGN-IMMUTABLE`/`E-CALL-ARITY`/`E-LEX-CHAR`/`E-PARSE`/`E-ATTR-UNSUPPORTED`/`E-ATTR-VALUE`/`E-ASM-OPTION`/`E-ISR-STATIC-MUT`/`E-REF-ARITH`/`E-DROP-COPY`/`E-RESOLVE-*`/`E-METHOD-NOT-FOUND`/`E-TRAIT-METHOD-MISSING`/`E-DYN-NOT-OBJECT-SAFE`/`E-FORMAT-TYPE`/`E-INFER-AMBIGUOUS`/`E-MISSING-TYPE`/`E-LIT-RANGE`/`E-TYPE-UNKNOWN`/`E-FORMAT`/`E-DROP-COPY`） |
| 第 229 轮扩面（GAP-25 第十四刀） | +8 正例（`vec_index_rw`、`vec_ref_index`、`vec_insert_remove_copy`、`vec_insert_remove_owned`、`vec_insert_growth`、`vec_clear_owned_free`、`vec_set_owned`、`vec_insert_str_coerce`）× 五优化级；+7 负例（`vec_get_owned`、`vec_index_owned`、`vec_index_bad_index`、`vec_insert_immut`、`vec_remove_bad_index`、`cs_vec_insert_effect`、`use_after_vec_insert`） | 正例 stdout/退出码/五档一致；负例 `--check` 拒绝且报预期诊断码；分组 226/226、`min_total` 全过 |
| **错编译探针集** | **7 测试**（第 163 轮 5 + 第 164 轮 2：P0-20 `as` 白名单 struct→int 拒 / 合法 int `as` 通过；P0-21 Cap 复制拒 / `&Cap` 借用通过）。第一批覆盖 P0-13 `fneg`（不得 `sub double 0`）、P0-19 `fptosi` + 范围/符号检查、P0-23 减法溢出（`sub`+`icmp slt`+panic）、P0-26 乘法溢出（`smul.with.overflow`+panic）、P0-11 短路右侧不求值（运行计数）、P0-14/161 地点路径越界检查（`icmp`+panic）、bool 变量插值；`-O0/-O2/-O3/-Os` 多级断言 + 运行值（`5-6=-1`、`6-5=1`、`7*6=42`）。P0-24 的 CFG/liveness 编号无关回归在 `l-mir/tests/verify.rs::liveness_verdict_does_not_depend_on_block_numbering` | IR 标记 + 运行值 + `--check` 断言；探针程序 panic 出口用 `exit(9)` 防挂死 |
| Man↔C 差分 smoke | **6 例退出码 + 2 例 stdout**（第 166 轮）：纯整数/分支/循环（掩码防溢出）：循环和、位混合、分支、除/模、递归、移位；Man `-O0/-O2` 与 clang `-O0/-O2`；stdout 例含手算期望（`sum=4950 mod=1 ok=true` / `fact_sum=873 ok=true`） | **四路退出码一致；stdout 例四路 stdout 与期望逐字节一致**（clang 缺失时如实 skip；H2 长跑仍 `#[ignore]` + 夜间脚本） |
| IR/MIR 确定性 | 同一输入 `--emit-ir`（`-O0`/`-O2`）与 `--emit-mir` 各发两次 | **逐字节相同** |
| 宿主 exe 可复现（非 `-g`） | **第 160 轮**：同一源码相隔 >1 秒 `-O0`/`-O2` 各构建两次 | **逐字节相同**（Windows：宿主链接加 `-Wl,/Brepro`；第 160 轮前实测 111104 字节里只有 PE 时间戳 1 字节不同；现两次 SHA256 一致），产物运行退出码 45 |
| **freestanding 产物可复现** | **第 163 轮**：可启动内核镜像 + `--kernel-only` 裸内核 ELF，各相隔 >1 秒构建两次 | **逐字节相同**（Windows 宿主 `ld.lld`；Linux/ELF 宿主机未验） |
| **Linux/ELF 目标产物可复现（第 172 轮）** | Windows 交叉构建 `x86_64-unknown-linux-musl` 静态 `lanc`；两次都从 `cargo clean --target` 开始；`scripts/linux-elf-repro.ps1` 输出 JSON | 两次 SHA-256 相同：`7534855f...aa68`、2,790,192 B；`equal=true`；QEMU/Alpine `-Quick` smoke `ok=true`（`lanc --version` 等）；**非 Linux 宿主原生构建/全量测试** |
| **`-g` 宿主 exe 可复现（第 165 轮修复）** | 第 163 轮定位：Clang `-g` 默认 CodeView/PDB → exe 嵌 RSDS 随机 GUID + PDB 路径/时间戳；`/pdb:none` 仍嵌 RSDS、`/debug:none` 丢 DWARF、`-gdwarf` 仍产 PDB。第 165 轮：宿主链接加 `/debug:none` 再 `/debug:dwarf`（顺序敏感）→ 不产 PDB、保留 DWARF（DAP 仍工作），`-O0`/`-O2` 同源两次构建（不同输出名、相隔 >1s）逐字节相同 | **逐字节相同**；测试 `host_debug_executable_build_is_reproducible`；DAP/debug info 既有回归仍绿 |
| 多目标 IR smoke | **7 target**：aarch64-unknown-none / riscv64-unknown-none-elf / riscv32-unknown-elf / thumbv8m.main-none-eabi / wasm32-unknown-unknown / x86_64-unknown-uefi / i386-unknown-none | 每 target **`-O0/-O1/-O2/-O3/-Os` 五档**都成功出 IR（含 target triple；第 166 轮扩到五档）；`-O2` 二次发射逐字节相同 |
| **目标机运行（QEMU，第 167 轮）** | 3 个裸机 target（aarch64-unknown-none / riscv64-unknown-none-elf / riscv32-unknown-none-elf）× `-O0/-O2` 实跑同一计算程序：`sum_to(10)` 循环累加 + 写目标 UART（期望 `n`；45+65=110）；缺 QEMU 时如实 skip 且 `target_runs=0` | **6 次实跑通过**（有 QEMU 时；`CONFORMANCE_INVENTORY target_runs=6`）；**不是真机**，只覆盖 QEMU 支持的 3 个 target |
| **conformance 系统分组（第 171 轮）** | `docs/l9.5/conformance-groups.json`（9 类前缀税则 + `min_total`：capability/concurrency/borrow/abi/pattern/control/aggregate/tooling/type）；5 个套件各调用 `report_case_groups`，未匹配即失败并打印 `CONFORMANCE_GROUPS`；报告脚本汇总、校验 226 总数与各 `min_total` | 226/226 分组；实际计数 capability=10、concurrency=38、borrow=19、abi=4、pattern=6、control=23、aggregate=36、tooling=19、type=56；`min_total` 全过；`CONFORMANCE_GROUPS` 5 行 |
| **parser 代表样本 + 05 回填 + extern 小修（第 170 轮）** | `docs/spec/grammar-samples.json`（26 条：23 接受 / 3 拒绝，映射到规则）；`grammar_contract.rs` 新增样本执行测试 + 05 §4.1.1 同步测试（共 4 测试）；05 §4.1.1 与 `man-grammar.ebnf` 逐字同步；修 `parse_extern_block`/`parse_fn` 在块尾/文件尾省略返回类型时误把 `}`/EOF 当类型（extern 声明样本 G-S-09/10 暴露） | `GRAMMAR_SAMPLES total=26 accept=23 reject=3`；`GRAMMAR_DOC_SYNC bytes=4634`；`GRAMMAR_CONTRACT rules=64 refs=70 keywords=27`；非 extern `fn f()` 被拒（G-S-26）；仍为样本级、非完整等价性证明 |
| **机器可读文法 + 判定规则（第 169 轮）** | `docs/spec/man-grammar.ebnf`（64 条规则；含 impl/trait/extern/for/closure/dyn/fn 指针/切片）+ `docs/spec/grammar-decisions.json`（12 条决策 + 11 级优先级表）；`crates/l-frontend/tests/grammar_contract.rs` 校验规则闭包、关键字覆盖、JSON 字段与关键优先级 | 2 测试通过；`GRAMMAR_CONTRACT rules=64 refs=70 keywords=27`；`GRAMMAR_DECISIONS decisions=12 precedence_levels=11`；05 §4.1 阅读版未全量回填、parser 等价性未证 |
| **失败最小化归档（第 168 轮）** | `crates/lanc/tests/regressions/` 10 个最小 `.man` 复现（P0-23/26、P0-11、P0-14/161、P0-20、P0-21、第 163 轮方法参数/bool 插值、第 164 轮 f32↔f64/重复字段）+ `README.md` 表格；`miscompile_probes.rs::minimized_regression_archive_stays_fixed` 常驻执行 | 运行级 `-O0/-O2` 退出码/stdout、拒绝级诊断码全部通过；**10 例**（`regression_cases=10`）；探针 7→8 测试 |
| **证据脚本（第 166–167 轮）** | `scripts/conformance-report.ps1` 运行 conformance（`--nocapture`）+ miscompile_probes，解析测试结果与 6 个 `CONFORMANCE_INVENTORY` 行，产出 `docs/l9.5/conformance-report.json`（commit / 测试数 / 正负用例数 / 目标机运行数 / 耗时 / 源文件 SHA-256） | conformance 13 tests、100 正 + 111 负、探针 7、**`target_runs=6`**；报告可重跑；**CI 尚未接入** |

> 现有补充证据（更早轮次）：H1 语法 fuzz（`fuzz_h1.rs`，120 例/次）、H2 差分骨架（`fuzz_h2.rs`，`#[ignore]`）、H3 压测（`stress_h3.rs`）、QEMU `-O0/-O2` 行为一致测试、`atomics`/`shared`/`isr_*` 运行级测试、P17-5 类型矩阵 26/26、`TyData::ALL_KINDS` 穷尽。
> 运行代价：conformance 测试二进制第 166 轮门 **91.12s**（12 测试）/ 证据脚本跑 **96.32s**（含 H2 stdout 24s 左右 + 100×5 正例矩阵 + 负例 + 差分 + ELF 复现 + 多目标 + `-g` 可复现）；全门约 7 分 49 秒（`C:\tmp\r166-check.log`）；第 165 轮 102.49s（11 测试）；第 163 轮 329s（机器负载差异大）。

### 2.1 错编译/安全回归首例（第 161 轮，P0 修复）

- **抓到的问题**：数组**运行期越界检查**只在 `lower_expr` 的 `Index` 分支生成。`return a[i]`、`a[i] = v`、`g(a[i])` 走 `try_place`/`lower_place` 直接取地址 → **完全绕过检查**：读越界拿错值、写越界踩内存（`let v = a[i]` 正常，所以既有 P0-14 的 QEMU 测试没抓到）。
- **修复**：`crates/l-mir/src/lower.rs::try_place` 数组 `Index` 分支补同一套 `check_array_bounds`（非常量下标 `lt(index, len)` → `switch` → panic 块；常量下标仍 check 期 `E-INDEX-OOB`）；并新增 `lower_array_index` 让下标**只求值一次**（检查与取地址共用局部——否则 `a[next()] += 1` 的 `next()` 调两次；`compound_assignment_evaluates_the_place_once` 抓到后补的）。
- **回归**：
  - `checks.rs::array_bounds_check_is_not_bypassed_in_place_paths`：MIR 断言 `return`/赋值/传参三条路径都有 `lt(`+`switch`+`panic()`；
  - `checks.rs::place_path_index_out_of_bounds_panics`：QEMU 3 个内核（`return a[i]` / `a[i] = v` / `take(a[i])` 越界）都必须触发 panic（串口 `P`）；
  - 既有 `runtime_index_out_of_bounds_panics` 仍过。
- **归类**：GAP-25 错编译/安全回归首例；同时记入 **GAP-01 关闭后补漏**（"越界默认检查"在 place 路径不完整；现已补齐）。

### 2.2 第 163 轮：探针集 + conformance 扩量 + 两个 P0 修复（conformance 扩量抓到）

- **P0 修复 A：带接收者的方法 + 额外参数类型错位**（`l-hir/src/resolve.rs::build_fn`）。`param_types = [receiver, p1, ...]` 后接收者分支没消费 `ty_iter` 的第 0 项，参数循环从接收者类型开始取 → `fn add(&self, k: i64)` 的 `k` 被当成 `&Self`：`p.add(4i64)` 报 `E-TYPE-MISMATCH`"方法实参需要 `&P`，却得到 `i64`"，方法体 `self.x + k` 也按 `&P` 查。**无参方法不受影响**，所以 D65/D67 既有测试没抓到。修：接收者分支 `let _ = ty_iter.next();`。回归 `checks.rs::methods_with_receiver_and_parameters_are_typed_correctly`（固有 `&self`/`&mut self`/`self` + trait 静态 + `&dyn`；错类型/错个数仍报 `E-TYPE-MISMATCH`/`E-CALL-ARITY`）。
- **P0 修复 B：bool 变量插值 codegen 类型错**（`l-codegen-llvm/src/emit.rs`）。bool 变量在栈槽是 `i8`，字面量才是 `i1`；`print`/`format` 的 bool 分支直接 `call ... i1 %v` → clang 报 "defined with type 'i8' but expected 'i1'"（语义层接受、代码生成拒绝 = P0）。修：`bool_to_i1`（`i8` → `icmp ne 0`）。回归 `checks.rs::format_and_print_interpolate_bool_variables` + `miscompile_probes.rs::bool_variable_interpolation_probe` + conformance `bool_vars`。
- **错编译探针集** `crates/lanc/tests/miscompile_probes.rs`（5 测试）：P0-13/P0-19/P0-23/P0-26/P0-11/P0-14+161/bool 插值；IR 标记 + 运行值，`-O0/-O2`（部分 `-O3/-Os`）；panic 出口用 `exit(9)` 防挂死。
- **conformance 扩量**：正例 32→39、负例 23→34（见 §2 表）。
- **freestanding 产物可复现**：`conformance.rs::freestanding_kernel_build_is_reproducible`（可启动镜像 + `--kernel-only` ELF 两次构建逐字节相同）。
- **`-g` 不可复现（限制，第 163 轮）**：见 §2 表 + §3；Clang `-g` CodeView/PDB RSDS。`/pdb:none`、`/debug:none`、`-gdwarf` 三种尝试均不可用（前两者仍随机/丢 DWARF，后者仍产 PDB）；**第 165 轮已修，见 §2.4**。

### 2.3 第 164 轮：conformance 扩到 100 正/111 负 + 两个新 P0 修复

- **P0 修复 A：f32↔f64 的 `as` 发非法 `bitcast`**（`crates/l-codegen-llvm/src/emit.rs::int_bits`）。`f32 as f64` / `f64 as f32` 走 `Rvalue::Cast` 的浮点宽度分支，用 `int_bits` 比较位宽；旧实现把 Float 落到默认 64，f32/f64 都当 64 位 → 选空分支发 `bitcast float %t0 to double`，clang 拒绝（**语义层接受、代码生成拒绝 = P0**）。修：`TyData::Float { bits } => *bits`。回归 `checks::float_width_casts_emit_fpext_and_fptrunc`（IR：`fpext float` / `fptrunc double`，禁 `bitcast float/double`）+ conformance `f32_to_f64`/`f64_to_f32`。
- **P0 修复 B：重复结构体字段被静默接受**（`crates/l-hir/src/resolve.rs::fill_struct_decl`）。旧实现直接填字段，重复字段名（`struct P { x: i64, x: i64 }`）通过 `--check`，字段访问/布局含义不明。修：填字段前用 `HashSet` 查重，重复报 `E-RESOLVE-DUPLICATE`（"结构体 `P` 的字段 `x` 重复定义"）并跳过重复项。回归 `checks::duplicate_struct_fields_are_rejected` + conformance `duplicate_struct_field`。
- **conformance 扩量**：正例 39→**100**（A 组 31 + B 组 30 新程序，全部跑五优化级）、负例 34→**111**（+77 新程序，`--check` 预期码）；同时新增 **P0-20/P0-21** 错编译/安全探针（`miscompile_probes.rs` 7 测试）。规模首次达到 GAP-25 关闭条件的 ≥200（100 正 + 111 负 = 211）。
- **其他**：`extra_positive_*`/`extra_negative` 大表用 `#[allow(clippy::vec_init_then_push)]`（clippy 通过）；不改变任何语义/诊断码（99）。新测试共 3（conformance）+ 2（checks 回归）+ 2（探针）。

### 2.4 第 165 轮：Windows `-g` 宿主 exe 可复现（GAP-25 可复现构建）

- **根因/证据**（第 163 轮定位）：Clang `-g` 在 Windows 目标默认走 CodeView/PDB；lld-link 把 PDB GUID（RSDS 16 字节）、调试目录 TimeDateStamp、PDB 绝对路径写进 PE。`/Brepro` 只能让 PE 时间戳/最终哈希随内容变化，无法消除随 PDB 生成的随机 GUID/时间戳；同一 IR 两次手动 clang 链接，diff 的 20–21 字节全在 COFF TimeDateStamp（0x80）+ 两个调试目录项时间戳 + RSDS GUID（不同输出名还会多 1 字节 PDB 文件名）。`/pdb:none` 只是不写 PDB 文件，RSDS/PDB 路径仍嵌；`/debug:none` 单独用会丢 `.debug_*` 段（DAP 断）。
- **修法**（`crates/lanc/src/main.rs` 宿主链接）：`debug_info` 且 Windows 时，在 `-g` 后追加 `-Wl,/debug:none` 再 `-Wl,/debug:dwarf`：前者关 CodeView/PDB，后者把 clang 的 DWARF 段保留进 PE，调试目录的 CodeView 项 PDBSignature=0、无 RSDS。顺序敏感（`/debug:dwarf` 必须在 `/debug:none` 之后）。Linux 宿主链接不受影响（暂未改）。
- **验证**：`conformance.rs::host_debug_executable_build_is_reproducible`（`-O0`/`-O2`，相隔 >1 秒、不同输出名 `a/b`，逐字节相同；断言产物含 `.debug_info`/`.debug_line`）；既有 `checks.rs::debug_info_emits_scalar_and_string_locals` 与 `dap_shows_scalar_locals_and_params_at_breakpoint` 仍绿（DAP 读 DWARF 不变）。
- **未改/仍缺**：Linux 宿主 `-g`/ELF、freestanding Linux 宿主未验；`-g` 未在此工具链外验证；发布物哈希与 SBOM 联动（GAP-12）未做。

### 2.5 第 166 轮：证据脚本 + H2 stdout 差分 + 跨目标五档

- **证据脚本**：新增 `scripts/conformance-report.ps1`（UTF-8 BOM；在仓库根运行，`cargo test --test conformance -- --nocapture` + `miscompile_probes`，解析测试结果与 5 个 `CONFORMANCE_INVENTORY` 行，写 `docs/l9.5/conformance-report.json`：commit / 测试数 / 正负用例数 / 耗时 / 源文件 SHA-256；`-Output` 可改路径；任一测试失败写 status=FAILED 并 exit 1）。conformance 的 5 个用例组测试新增 inventory 打印（100 正 / 111 负由脚本汇总校验）。报告生成于代码提交 `a42c9b6`：conformance 12 tests / 100 正 + 111 负 / 96.32s，探针 7 / 0.66s。
- **H2 stdout 差分**：`conformance.rs::man_vs_c_stdout_differential_smoke`——2 个打印程序（100 次循环求和 `sum=4950 mod=1 ok=true`；递归阶乘和 `fact_sum=873 ok=true`），Man `-O0/-O2` 与 clang `-O0/-O2` 四路 stdout + 退出码一致并等于手算期望。
- **跨目标五档**：`cross_target_ir_smoke_across_optimization_levels` 从 `-O0/-O2` 扩到 `-O0/-O1/-O2/-O3/-Os`（7 target × 5 = 35 次 IR；`-O2` 复现），跨目标多 O 级矩阵进一步补齐（仍未跑目标机）。
- **验证**：全门 1219 测试 / 91 result 行 / `QUALITY GATE PASSED`（conformance 12 测试 91.12s）；报告与门一致。
- **未改/仍缺**：机器可读文法/判定规则、失败最小化归档、目标机运行、CI 实跑、Linux 宿主产物、证据进 CI。

### 2.6 第 167 轮：QEMU 目标机运行（3 target × `-O0/-O2`）

- **新增测试**：`conformance.rs::cross_target_runs_in_qemu_at_two_opt_levels`——aarch64-unknown-none / riscv64-unknown-none-elf / riscv32-unknown-none-elf × `-O0/-O2`，实跑同一计算程序（`sum_to(10)` 循环累加 + `(s + 65) as u32` 写目标 UART，串口期望 `n`；45+65=110）。**6 次实跑**；缺 QEMU 时如实 skip、`target_runs=0`；单独跑约 1.8s。
- **证据脚本**：`scripts/conformance-report.ps1` 解析 `CONFORMANCE_INVENTORY target_runs`，写入 JSON `target_machine_runs` + `target_machine_scope`。**踩坑**：`edit` 改含中文 `.ps1` 后 BOM 被移除 → PS5.1 语法错误/乱码；补 UTF-8 BOM 后正常（`KNOWN_PITFALLS.md` P-12 复踩）。
- **验证**：`check.cmd` exit 0 / **1220**（91 result 行；诊断码 99 不变）；conformance **13 测试 408.24s**；全门 **786.5s（13 分 07 秒）**（本次机器负载高；第 166 轮 91.12s / 7 分 49 秒）。证据报告：conformance **13 tests / 209.95s / 100 正 + 111 负 / `target_machine_runs=6`**，探针 **7 / 3.52s**，wall 215.08s，报告 `commit=ead7cf9`（生成时 HEAD；代码提交 `19adfb6`）。
- **未改/仍缺**：真机（QEMU 不是真机）、机器可读文法/判定规则、CI 实跑、Linux 宿主产物、证据进 CI。

### 2.7 第 168 轮：失败最小化归档（10 例 + 常驻测试）

- **归档目录**：`crates/lanc/tests/regressions/`；`README.md` 列出每个文件的历史缺陷、期望与约定；文件只含最小复现与 `//` ASCII 注释。
- **常驻测试**：`miscompile_probes.rs::minimized_regression_archive_stays_fixed`——运行级 7 例在 `-O0/-O2` 检查退出码或 stdout（含 panic → `exit(9)`），拒绝级 3 例检查诊断码；缺文件即失败；打印 `CONFORMANCE_INVENTORY regression_cases=10`。
- **覆盖**：P0-23/P0-26（值 + 溢出 panic）、P0-11 短路、P0-14/161 数组越界 place、P0-20 struct as、P0-21 Cap 复制、第 163 轮方法参数/bool 插值、第 164 轮 f32↔f64/重复字段。
- **门**：`check.cmd` exit 0 / **1224**（1220 + 归档 1 + 并行 `9a65479` 的 3；91 result 行；诊断码 99 不变）；conformance **13 测试 102.94s**；探针 **8 测试 3.79s**；全门 **619.9s（10 分 20 秒）**；归档单独跑约 30.5s。并行提交的 parser 测试首轮未 fmt，`fb3d212` 补 fmt 后重跑通过。**探针套件**含归档；报告脚本新增 `miscompile_probes.regression_archive_cases=10`。证据报告（第 168 轮重新生成）：conformance 13 tests / 100.42s / 100 正 + 111 负 / `target_machine_runs=6`；探针 8 / 3.72s / `regression_archive_cases=10`；wall 105.39s；报告 `commit=fb3d212`。
- **并行 P0（`9a65479`，非本归档改动）**：`@{}` 必须恰好一个完整表达式；旧 `parse_expr_only` 不查尾随 token，`@{a += b}` 静默丢 RHS（P0）。修 `parser.rs` + parser 2 测试 + checks 1 测试 + 教程 3.2.1；本轮门含这 3 条。
- **未改/仍缺**：还缺机器可读文法/唯一判定规则、真机、CI 实跑、Linux 宿主产物、证据进 CI；归档不是 IR 级契约的替代（IR 级仍由前面探针覆盖）。

### 2.8 第 169 轮：机器可读文法 + 判定规则（64 规则 / 12 决策 / 11 优先级）

- **机器可读文法**：`docs/spec/man-grammar.ebnf`——64 条 EBNF 规则，覆盖 item（`use`/`const`/`static`/`struct`/`enum`/`trait`/`impl`/`extern` 块/`fn`）、类型（fn 指针/切片/数组/元组/`dyn`/泛型）、语句（`let`/赋值/`if`/`while`/`for` 范围与遍历/`loop`/`return`/`unsafe`/`unchecked`）、表达式（闭包/数组/match/asm/路径/后缀链）、属性与 asm 项；终结符 `Ident/INT/FLOAT/STR/CHAR/NL/EOF` 与引号关键字/运算符。
- **唯一判定规则**：`docs/spec/grammar-decisions.json`——12 条（`D-G-01..12`：语句终止/注释与属性/关键字与上下文词/`@{}` 单表达式/`for` 范围 vs 遍历/`impl` 固有 vs trait/`extern` 块 vs 声明/`dyn` Fn/`>>` 闭合/通配符/优先级/`let` 初值差异）+ 11 级优先级表（12 后缀 → 1 `||`；`^` 比 `&` 紧、`|` 与比较同级、二元全左结合）。
- **契约测试**：`crates/l-frontend/tests/grammar_contract.rs`（2 测试）——规则引用闭合（70 refs）、KEYWORDS 覆盖（27，`mod` 死关键字除外）、JSON 字段/ID 唯一、优先级级别与关键关系；打印 `GRAMMAR_CONTRACT rules=64 refs=70 keywords=27 quoted=199` 与 `GRAMMAR_DECISIONS decisions=12 precedence_levels=11`。`l-frontend` 加 dev-dep `serde_json`。
- **诚实边界**：`D-G-12` 明示规范要求 `let` 有初值而 parser 仍允许无初值（GAP-04）；机器文法按当前接受形态写 `[ "=" Expr ]`；`05 §4.1` 阅读版未全量回填；parser 与文法等价性未做机器验证；按类型/借用/能力/并发/ABI 的系统分组仍缺；GAP-25 未关闭。
- **门（首轮失败→修复→重跑）**：首轮 `check.cmd` 因 `grammar_contract.rs` 的 `//!` 列表续行触发 clippy `doc_lazy_continuation`（`-D warnings`）失败；改普通段落注释后重跑 exit 0 / **1226**（92 result 行；诊断码 99 不变）；conformance **13 测试 74.44s**；探针 **8 测试 3.89s**；grammar **2 测试 0.99s**；全门 **381.6s（6 分 22 秒）**。
- **证据报告**：`docs/l9.5/conformance-report.json` 新增 `grammar_contract` 段：2 tests / 0.02s / rules=64 / decisions=12 / precedence_levels=11；conformance 13 / 71.22s / `target_runs=6`；探针 8 / 3.43s / `regression_archive_cases=10`；wall 77.33s；报告 `commit=93ee37c`（生成时 HEAD=并行教程 HTML 提交；本轮代码提交 `52e213f`）。
- **孤儿清理**：首轮失败门后 3 个 `a.out`（38140/23516/38844）+ 重跑门后 3 个（36240/12404/10216），父进程均已退出，按 PID 清理；清理后候选 0。
- **未改/仍缺**：真机、CI 实跑、Linux 宿主产物、证据进 CI；05 回填/parser 等价性/系统分组。

### 2.9 第 170 轮：parser 代表样本（26）+ 05 §4.1.1 回填 + extern 声明返回类型修复

- **样本清单**：`docs/spec/grammar-samples.json`——26 条（23 接受 / 3 拒绝），每条 `{id, rule, expect, source, note}`；覆盖 `use`/`const`/`static`/`struct`/`enum`/`trait`/`impl`/`extern` 块/`extern` 声明/fn 指针/切片/`dyn`/`dyn Fn`/`for` 范围/`for` 遍历/闭包/match/属性/asm/unsafe/unchecked/无初值 `let`（GAP-04）/死关键字 `mod`/分号/无体非 extern 函数。
- **契约测试**：`grammar_contract.rs` 新增 `grammar_samples_parse_or_reject_as_documented`（调用 `l_frontend::parse`，接受类要求无诊断、拒绝类要求有诊断；规则名必须在文法中定义）与 `grammar_doc_copy_is_in_sync_with_machine_readable_copy`（读取 `Man语言开发\设计文档/05-语法完整文法.md`，提取 `BEGIN/END man-grammar.ebnf` 之间内容与机器文件逐字比对）；共 **4 测试**；输出 `GRAMMAR_SAMPLES total=26 accept=23 reject=3`、`GRAMMAR_DOC_SYNC bytes=4634`。
- **样本抓到真 bug（已修）**：`extern "C" { fn exit(code: i32) }` 与 `extern "C" fn exit(code: i32)` 在省略返回类型、且后面直接是 `}`/EOF 时，`parse_extern_block`/`parse_fn` 把 `}`/EOF 当成返回类型起点而报 `E-PARSE-TYPE`。修：`ret` 读取把 `RBrace`/`at_end()` 视为“无返回类型”。G-S-26 锁定非 extern 函数必须有函数体；机器文法 `FnItem`/`ImplMethod` 同步收紧（`FnItem` 分普通函数/`extern` 两分支）。
- **05 回填**：`05 §4.1.1` 加入与 `docs/spec/man-grammar.ebnf` 逐字同步的 64 规则完整 EBNF；旧编号块标为历史阅读版/节选；同步测试防漂移。
- **门**：`check.cmd` exit 0 / **1228**（92 result 行；诊断码 99 不变）；conformance **13 测试 103.62s**；探针 **8 测试 3.74s**；grammar **4 测试 0.16s**；全门 **627.7s（10 分 28 秒，19:11:05–19:21:33）**。
- **证据报告**：conformance **13 / 97.15s / 100 正 + 111 负 / `target_machine_runs=6`**；探针 **8 / 3.63s / `regression_archive_cases=10`**；grammar **4 / 0.03s / rules=64 / decisions=12 / precedence_levels=11 / samples=26 / accept=23 / reject=3**；wall 103.55s；报告 `commit=750d018`（=本轮代码提交）。
- **孤儿清理**：门后 3 个 `a.out`（PID 33352/35632/38764，父进程 24756/32680/30208 已退出），按 PID 清理；清理后候选 0。
- **诚实边界**：26 条样本是代表性证据，**不是 parser 与文法的完整等价性证明**；按类型/借用/能力/并发/ABI 的系统分组仍缺；真机/CI/Linux 产物/证据进 CI 仍缺；GAP-25 未关闭。

### 2.10 第 171 轮：conformance 系统分组（9 类 / 211 例 / `min_total`）

- **分组税则**：`docs/l9.5/conformance-groups.json`——9 类（capability/concurrency/borrow/abi/pattern/control/aggregate/tooling/type）；每类有 `label`/`description`/`prefixes`/`min_total`；匹配规则 = **按 categories 数组顺序做名字前缀匹配，先匹配者优先**；未匹配任一类别即失败。
- **测试**：`conformance.rs` 的 5 个套件（正例 core/A/B、负例 core/extra）各调用 `report_case_groups(kind, suite, names)`；未分组用例 panic 并列出名字；每个套件打印一行 `CONFORMANCE_GROUPS kind=... suite=... total=... capability=... ...`。
- **实际分组（211/211）**：capability=10、concurrency=38、borrow=19、abi=4、pattern=6、control=23、aggregate=36、tooling=19、type=56；`min_total`（8/30/15/4/5/20/30/15/50）全过。
- **报告**：`scripts/conformance-report.ps1` 解析 5 行 `CONFORMANCE_GROUPS`，汇总 `conformance_groups`（categories、total、expected_total、min_total_met、ok）；总数不等于 211 或 `min_total` 未过 → 报告失败。无新增测试函数（仍 1228）。
- **门**：`check.cmd` exit 0 / **1228**（92 result 行；诊断码 99 不变）；conformance **13 测试 74.65s**；探针 **8 测试 4.07s**；grammar **4 测试 0.15s**；全门 **394.6s（6 分 35 秒，19:29:47–19:36:22）**。
- **证据报告**：conformance **13 / 68.68s / `target_runs=6`**；`conformance_groups` total=211/expected=211、min_total_met=true、ok=true（capability=10/8、concurrency=38/30、borrow=19/15、abi=4/4、pattern=6/5、control=23/20、aggregate=36/30、tooling=19/15、type=56/50）；探针 **8 / 3.78s**；grammar **4 / 0.03s**；wall 75.43s；报告 `commit=5233b8a`（=本轮代码提交）。
- **孤儿清理**：门后 3 个 `a.out`（PID 11472/30976/15892，父进程 28932/36780/38180 已退出），按 PID 清理；清理后候选 0。
- **诚实边界**：分组按**名字前缀**自动归类（税则由本轮确定），是系统性分组的可执行证据，但不是“每个用例的语义分类都经人工逐条复核”的证明；ABI 类只有 4 例、pattern 6 例，覆盖仍薄；parser 与文法完整等价性、真机、CI 实跑、Linux/ELF 产物哈希、证据进 CI 仍缺；GAP-25 未关闭。

### 2.11 第 172 轮：Linux/ELF 目标产物 clean rebuild 可复现 + Alpine quick smoke

- **目标**：补 GAP-25 的 Linux/ELF 产物可复现证据；在 Windows 宿主交叉构建 `x86_64-unknown-linux-musl` 静态 `lanc`。
- **脚本**：`scripts/linux-elf-repro.ps1`——先 `cargo clean --target x86_64-unknown-linux-musl`，build（`RUSTFLAGS=-C linker=rust-lld`），记 SHA-256/大小；再 clean、再 build；比较两次产物；可选 `-RunSmoke` 运行 `scripts/linux-smoke.ps1 -Quick`（QEMU + Alpine 里 `/tmp/lanc --version` 等）；输出 `docs/l9.5/linux-elf-repro.json`。
- **结果**：build1 **13.64s** / build2 **13.41s**；两次均从 clean 开始；SHA-256 均 **`7534855fafd9c99367831f978c752e079e8ae90350cd6f2da68acf687348aa68`**、大小 **2,790,192 B**、`equal=true`；Alpine `-Quick` smoke `ok=true`（53.49s；`lanc --version` 输出 `lanc 0.1.0`，`VER_OK`/`QUICK_OK`）；报告 `docs/l9.5/linux-elf-repro.json`（`commit=cde047e`，生成时 HEAD）。
- **诚实边界**：这是 **Windows 宿主交叉构建的 Linux-target ELF**，不是 Linux 宿主原生构建；Alpine 里只跑 `-Quick`（未跑 `-BuildRun`、未在 Linux 宿主上跑全量 `cargo test`/clippy）；`lanc --version` 在 guest 报 `commit unknown`。freestanding Linux 宿主、发布物哈希/SBOM 联动仍未做。
- **门/孤儿/报告**：见 21 §157（门 1228；报告新增 `linux_elf_repro` 段）。

## 3. 未做（GAP-25 仍未关闭）

- **规模/文法**：conformance 规模已达 211（100 正 + 111 负）；**机器可读文法 + 判定规则首版已落（第 169 轮：64 规则 / 12 决策 / 11 级优先级 + 契约测试）**；**05 §4.1.1 已回填（第 170 轮）**；**系统分组已落（第 171 轮：211 例 / 9 类 / `min_total` 全过）**；关闭条件 1 仍缺 parser 与机器文法完整等价性验证（现有 26 条代表样本，非证明）；失败最小化归档已落（10 例，第 168 轮）。
- **错编译探针集**：**8 测试**已入常驻（7 个 IR/运行/诊断探针 + 第 168 轮归档测试 10 例；P0-13/19/23/26/11/14+161/bool 插值 + P0-20/21）；P0-24 由 `l-mir/tests/verify.rs::liveness_verdict_does_not_depend_on_block_numbering` 现有回归覆盖；H2 stdout 差分（2 例）已加；仍缺 H2 IR 对比（目前比退出码 + stdout）。
- **多优化级/多目标**：宿主矩阵已覆盖 `-O0/-O1/-O2/-O3/-Os`；跨目标 IR 已测 `-O0..-O3/-Os`（第 166 轮）；**QEMU 目标机运行**已跑 3 target × `-O0/-O2`（第 167 轮，6 次串口计算断言）；**真机**仍未跑；`--emit-asm` 未进 conformance 矩阵（atomics 有 aarch64/riscv 指令断言）。
- **CI 实跑**：`check.cmd` 本地常驻；GitHub Actions 仍未实跑；Linux 全量测试未验。
- **可复现构建**：非 `-g` 与 `-g` 宿主 exe、freestanding ELF（Windows 宿主）已可复现；**Linux-target musl ELF（Windows 交叉构建）clean rebuild 两次 SHA-256 相同**（第 172 轮）；**Linux 宿主原生构建/全量测试、freestanding Linux 宿主**仍未验；发布物哈希与 SBOM 联动（GAP-12）未做。
- **证据产出**：`scripts/conformance-report.ps1` + `docs/l9.5/conformance-report.json` 已落地（第 166 轮；第 169 轮已纳入 `grammar_contract` 套件）；仍缺 CI 自动产出与自动引用。
- **运行代价**：conformance 二进制第 166 轮门 91.12s（12 测试）/ 证据脚本 96.32s、全门约 7 分 49 秒；第 165 轮 102.49s（11 测试）、第 163 轮 329s；第 169 轮门 74.44s（13 测试）/ 报告 71.22s / 全门 381.6s；第 170 轮门 103.62s（13 测试）/ 报告 97.15s / 全门 627.7s；已知 lld-link permission denied flake 用测试内重试 helper 处理；后续仍需考虑拆分/并行或减少矩阵重复编译。

## 4. 后续步骤（建议）

1. 规模已达 211；机器可读文法/判定规则首版已落（第 169 轮）；05 §4.1.1 已回填、26 条 parser 代表样本已落（第 170 轮）；系统分组已落（第 171 轮，9 类 211 例）；补 parser 完整等价性验证、跨目标/ABI 布局的更深分组；失败最小化归档已落（第 168 轮）；
2. 探针：P0-20/21 已入（8 测试，含归档 10 例），P0-24 由 l-mir 现有回归覆盖；H2 stdout 差分已加；补 H2 IR 对比；每修一个安全/错编译缺陷补一条常驻探针/归档；
3. 多目标/多 O 级 CI 矩阵：GitHub Actions 上 Windows + Linux x64 实跑；跨目标五档 IR 已做（第 166 轮）；目标机 QEMU 已跑 3 target × `-O0/-O2`（第 167 轮）；**真机**仍缺；
4. 可复现构建：Linux-target musl ELF（交叉构建）已两次 clean rebuild 哈希一致（第 172 轮）；补 Linux 宿主原生构建/全量测试、freestanding Linux 宿主；发布物哈希与 SBOM 联动（GL-10 S-4/GAP-12）；
5. 证据脚本化：`scripts/conformance-report.ps1` + `docs/l9.5/conformance-report.json` 已落地（第 166 轮）；接入 CI 并在 21 章与 manifest 自动引用其 JSON。

## B2-R19（2026-12-20/21）：H3 连续/夜间 soak（`scripts\stress-h3-soak.ps1`）

- 脚本：`scripts\stress-h3-soak.ps1`（`-Iterations`/`-Scale`/`-Hours`/`-MaxIterations`/`-FailFast`/`-OutJson`/`-Label`）——重复跑 `stress-h3.ps1`，解析每例耗时/峰值工作集，汇总 min/median/max/漂移并写 JSON（`schema: man-h3-soak/1`）；失败轮继续（可 `-FailFast`）并最终退出 1；临时日志清理、无 detach/无孤儿。
- 本轮实跑：scale1 ×5（5/5 通过，32.14s；100k 行中位 2.17s/2.15–2.18/漂移 +0.03s/RSS 中位 251.0MB；10k 函数 1.93s；many-blocks-4k 0.73s）+ scale2 ×3（3/3 通过，33.29s；100k 行中位 3.91s；10k 函数 4.08s；RSS 522.1MB）；报告 `docs/l9.5/h3-soak-report.json`、`docs/l9.5/h3-soak-report-scale2.json`；证据 `docs/l9.5/gap-25-h3-soak-2026-12-20.md`。
- **仍余**：真正过夜（`-Hours 8` 未在本轮执行，留夜间/发布前窗口）、Linux 宿主原生全量（本机无 WSL/Docker）、多机/RSS 负载、parser 形式等价、liveness worklist/逆后序（readall 40k 14.9s）；`entry_alloca` 全槽类循环覆盖未进 soak。
