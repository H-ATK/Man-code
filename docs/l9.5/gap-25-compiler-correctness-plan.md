# GAP-25 编译器正确性计划（GL-09 G9-h / GL-10 S-3）

> 状态：🟡 **四刀已落（第 159–163 轮）**；GAP-25 **未关闭**。
> 规范：22 章 GAP-25、17 章 §3.2.16.1 G9-h / §3.2.16.2（GL-10 编译器行为稳定）、15 章测试门。
> 出口：22 章关闭条件 5 条全绿；**不得 waiver**（P0）。

## 1. 关闭条件（22 章 GAP-25）

1. 机器可读文法 + 唯一判定规则 + **conformance 用例 ≥200 条**（类型/借用/能力/并发/ABI）；
2. **Man↔C 差分 + 错编译回归**（失败最小化 + 入 CI）；
3. **多 target（x86_64/aarch64/riscv64/freestanding）+ 多优化级（O0..O3/Os）矩阵**；
4. **可复现构建**（同一源码 → 相同产物/哈希策略，与 GAP-12 联动）；
5. 证据不手写当前数字，全部由脚本/CI 产出。

## 2. 已落地（第 159–163 轮，`crates/lanc/tests/conformance.rs` + `miscompile_probes.rs`，常驻 `check.cmd`）

| 证据 | 内容 | 判定 |
|---|---|---|
| 语义 conformance 矩阵 | **39 例**（第 159 轮 27 + 第 160 轮 5 + 第 163 轮 7：互递归、带参结构体方法、位运算、结构体数组、if 链、浮点运算/转换、bool 变量插值）：算术/优先级、while、for 范围、continue/break、递归、循环、struct 字段/方法、enum+match（载荷与 unit）、数组/切片/Vec 遍历、数组按值、捕获闭包、函数指针、trait 静态分派、`dyn` 分派、Result/Option/`?`、`&mut` 参数、原子 RMW、位运算、浮点格式与转换、char 转换、短路求值、bool/else、early-return 链、数组下标写 | 每例 **`-O0/-O1/-O2/-O3/-Os` 五档**各跑一次：**stdout 与期望逐字节一致、退出码 0、五优化级输出相同**（39×5 = 195 次运行） |
| 负例 conformance | **34 例必须被拒**（第 160 轮 23 + 第 163 轮 11：分号、未知属性、ISR 无理由、`Shared<String>`、非法原子序、`drop(Shared)`、match 不穷尽、格式串误用、`#[no_alloc]` 分配、读写借用冲突、非 Sync static）：Cap 复制/伪造/未初始化/数组重复；String 聚合重复/move 后使用/双 drop；借用冲突；返回引用逃逸；常量越界；非法 cast；类型不匹配；user 域 unsafe；unsafe 缺失；ISR 返回/分配/阻塞/间接/外部/CS 嵌套/非 x86 目标；CS 内 format；Shared 无令牌 | `--check` 必须失败且 stderr 含预期码（`E-CAP-COPY`/`E-CAP-FORGE`/`E-UNSUPPORTED`/`E-USE-AFTER-MOVE`/`E-DOUBLE-DROP`/`E-BORROW-CONFLICT`/`E-BORROW-ESCAPE`/`E-INDEX-OOB`/`E-CAST-INVALID`/`E-TYPE-MISMATCH`/`E-DOMAIN-VIOLATION`/`E-UNSAFE-REQUIRED`/`E-ISR-RET`/`E-ISR-ALLOC`/`E-ISR-BLOCKING`/`E-ISR-INDIRECT`/`E-ISR-EXTERN`/`E-ISR-CS`/`E-ISR-TARGET`/`E-CS-EFFECT`/`E-PARSE-SEMI`/`E-ATTR-UNKNOWN`/`E-ISR-REASON`/`E-DROP-CAP`/`E-MATCH-NON-EXHAUSTIVE`/`E-FORMAT-NEEDS-FORMAT`/`E-BORROW-CONFLICT`/`E-STATIC-NOT-SYNC`） |
| **错编译探针集（第一批）** | **第 163 轮** `tests/miscompile_probes.rs`（5 测试）：P0-13 `fneg`（不得 `sub double 0`）、P0-19 `fptosi` + 范围/符号检查、P0-23 减法溢出（`sub`+`icmp slt`+panic）、P0-26 乘法溢出（`smul.with.overflow`+panic）、P0-11 短路右侧不求值（运行计数）、P0-14/161 地点路径越界检查（`icmp`+panic）、bool 变量插值；`-O0/-O2/-O3/-Os` 多级断言 + 运行值（`5-6=-1`、`6-5=1`、`7*6=42`） | IR 标记 + 运行值；探针程序 panic 出口用 `exit(9)` 防挂死 |
| Man↔C 差分 smoke | **6 例**纯整数/分支/循环（掩码防溢出）：循环和、位混合、分支、除/模、递归、移位；Man `-O0/-O2` 与 clang `-O0/-O2` | **四路退出码必须一致**（clang 缺失时如实 skip；H2 长跑仍 `#[ignore]` + 夜间脚本） |
| IR/MIR 确定性 | 同一输入 `--emit-ir`（`-O0`/`-O2`）与 `--emit-mir` 各发两次 | **逐字节相同** |
| 宿主 exe 可复现（非 `-g`） | **第 160 轮**：同一源码相隔 >1 秒 `-O0`/`-O2` 各构建两次 | **逐字节相同**（Windows：宿主链接加 `-Wl,/Brepro`；第 160 轮前实测 111104 字节里只有 PE 时间戳 1 字节不同；现两次 SHA256 一致），产物运行退出码 45 |
| **freestanding 产物可复现** | **第 163 轮**：可启动内核镜像 + `--kernel-only` 裸内核 ELF，各相隔 >1 秒构建两次 | **逐字节相同**（Windows 宿主 `ld.lld`；Linux/ELF 宿主机未验） |
| **`-g` 宿主 exe：不可复现（已定位，未修）** | **第 163 轮实测**：Clang `-g` 在 Windows 目标默认 CodeView/PDB → exe 嵌 RSDS 随机 GUID + PDB 路径/时间戳；`/pdb:none` 去 PDB 文件但仍嵌 RSDS（GUID 每链接变）；`/debug:none` 杀 DWARF（DAP 断）；`-gdwarf` 仍产 PDB。非 debug 产物可复现、DAP 所需 DWARF 来自 IR 元数据 | **限制**：`-g` 构建不可复现；修法需可复现 PDB/去 RSDS 后处理（登记后续），不阻塞当前 DAP |
| 多目标 IR smoke | **7 target**：aarch64-unknown-none / riscv64-unknown-none-elf / riscv32-unknown-elf / thumbv8m.main-none-eabi / wasm32-unknown-unknown / x86_64-unknown-uefi / i386-unknown-none | 每 target `-O0/-O2` 都成功出 IR（含 target triple）；`-O2` 二次发射逐字节相同 |

> 现有补充证据（更早轮次）：H1 语法 fuzz（`fuzz_h1.rs`，120 例/次）、H2 差分骨架（`fuzz_h2.rs`，`#[ignore]`）、H3 压测（`stress_h3.rs`）、QEMU `-O0/-O2` 行为一致测试、`atomics`/`shared`/`isr_*` 运行级测试、P17-5 类型矩阵 26/26、`TyData::ALL_KINDS` 穷尽。
> 运行代价：conformance 测试二进制 **约 330 秒**（39×5 矩阵 + 差分 + ELF 复现 + 多目标；第 163 轮实测 329s，比第 160 轮 116s 长，机器负载/用例数均有影响）。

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
- **`-g` 不可复现（限制，未修）**：见 §2 表 + §3；Clang `-g` CodeView/PDB RSDS。`/pdb:none`、`/debug:none`、`-gdwarf` 三种尝试均不可用（前两者仍随机/丢 DWARF，后者仍产 PDB）；未改默认 `-g` 行为。

## 3. 未做（GAP-25 仍未关闭）

- **规模**：conformance 39 正例 + 34 负例 ≈ 73 条；关闭要求 ≥200 条，覆盖类型/借用/能力/并发/ABI 全谱。
- **错编译探针集**：第一批 5 测试已入常驻（P0-13/19/23/26/11/14+161/bool 插值）；仍缺 P0-20/21/24 的独立探针（现由负例/单元测试覆盖）、失败最小化归档、H2 输出/IR 语义对比（现在只比退出码）。
- **多优化级/多目标**：宿主矩阵已覆盖 `-O0/-O1/-O2/-O3/-Os`；跨目标只测 `-O0/-O2` IR 级（未跑目标机）；`--emit-asm` 未进 conformance 矩阵（atomics 有 aarch64/riscv 指令断言）。
- **CI 实跑**：`check.cmd` 本地常驻；GitHub Actions 仍未实跑；Linux 全量测试未验。
- **可复现构建**：非 `-g` 宿主 exe 与 freestanding ELF（Windows 宿主）已可复现；**Linux/ELF 宿主机、`-g` 构建**未可复现（`-g` 已定位根因）；发布物哈希与 SBOM 联动（GAP-12）未做。
- **证据产出**：仍写在 21 章/文档；关闭前应由脚本/CI 产出 JSON。
- **运行代价**：conformance 二进制约 330s；全门 ~17–18 分钟（后续需考虑拆分/并行或减少矩阵重复编译）。

## 4. 后续步骤（建议）

1. conformance 扩到 ≥200：按 04/05（语法/判定）、06/09/10（类型/借用/能力）、23（并发）、12/24（ABI/布局）分组，正/负各半；负例可按源码域批量生成；
2. 错编译探针补全：P0-20/21/24 独立探针 + 失败最小化归档 + H2 输出/IR 对比；每修一个安全/错编译缺陷补一条常驻探针；
3. 多目标/多 O 级 CI 矩阵：GitHub Actions 上 Windows + Linux x64 实跑；跨目标 `-O0..-O3/-Os` IR 对比；目标机 QEMU 跑其中一部分；
4. 可复现构建：Linux/ELF 宿主机、freestanding Linux 宿主、`-g`（可复现 PDB 或去 RSDS 后处理）；发布物哈希与 SBOM 联动（GL-10 S-4/GAP-12）；
5. 证据脚本化：`scripts/conformance-report.ps1` 产出 JSON（用例数/通过数/耗时/哈希）供 21 章与 manifest 引用。
