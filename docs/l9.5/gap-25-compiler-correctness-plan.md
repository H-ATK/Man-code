# GAP-25 编译器正确性计划（GL-09 G9-h / GL-10 S-3）

> 状态：🟡 **三刀已落（第 159–161 轮）**；GAP-25 **未关闭**。
> 规范：22 章 GAP-25、17 章 §3.2.16.1 G9-h / §3.2.16.2（GL-10 编译器行为稳定）、15 章测试门。
> 出口：22 章关闭条件 5 条全绿；**不得 waiver**（P0）。

## 1. 关闭条件（22 章 GAP-25）

1. 机器可读文法 + 唯一判定规则 + **conformance 用例 ≥200 条**（类型/借用/能力/并发/ABI）；
2. **Man↔C 差分 + 错编译回归**（失败最小化 + 入 CI）；
3. **多 target（x86_64/aarch64/riscv64/freestanding）+ 多优化级（O0..O3/Os）矩阵**；
4. **可复现构建**（同一源码 → 相同产物/哈希策略，与 GAP-12 联动）；
5. 证据不手写当前数字，全部由脚本/CI 产出。

## 2. 已落地（第 159–160 轮，`crates/lanc/tests/conformance.rs`，常驻 `check.cmd`）

| 证据 | 内容 | 判定 |
|---|---|---|
| 语义 conformance 矩阵 | **32 例**（第 159 轮 27 + 第 160 轮 5：嵌套循环、数组按值传参、结构体方法、while break/continue、unit enum match）：算术/优先级、while、for 范围、continue/break、递归、循环、struct 字段/方法、enum+match（载荷与 unit）、数组/切片/Vec 遍历、数组按值、捕获闭包、函数指针、trait 静态分派、`dyn` 分派、Result/Option/`?`、`&mut` 参数、原子 RMW、位运算、浮点格式与转换、char 转换、短路求值、bool/else、early-return 链、数组下标写 | 每例 **`-O0/-O1/-O2/-O3/-Os` 五档**各跑一次：**stdout 与期望逐字节一致、退出码 0、五优化级输出相同**（32×5 = 160 次运行） |
| 负例 conformance | **23 例必须被拒**：Cap 复制/伪造/未初始化/数组重复；String 聚合重复/move 后使用/双 drop；借用冲突；返回引用逃逸；常量越界；非法 cast；类型不匹配；user 域 unsafe；unsafe 缺失；ISR 返回/分配/阻塞/间接/外部/CS 嵌套/非 x86 目标；CS 内 format；Shared 无令牌 | `--check` 必须失败且 stderr 含预期码（`E-CAP-COPY`/`E-CAP-FORGE`/`E-UNSUPPORTED`/`E-USE-AFTER-MOVE`/`E-DOUBLE-DROP`/`E-BORROW-CONFLICT`/`E-BORROW-ESCAPE`/`E-INDEX-OOB`/`E-CAST-INVALID`/`E-TYPE-MISMATCH`/`E-DOMAIN-VIOLATION`/`E-UNSAFE-REQUIRED`/`E-ISR-RET`/`E-ISR-ALLOC`/`E-ISR-BLOCKING`/`E-ISR-INDIRECT`/`E-ISR-EXTERN`/`E-ISR-CS`/`E-ISR-TARGET`/`E-CS-EFFECT`） |
| Man↔C 差分 smoke | **6 例**纯整数/分支/循环（掩码防溢出）：循环和、位混合、分支、除/模、递归、移位；Man `-O0/-O2` 与 clang `-O0/-O2` | **四路退出码必须一致**（clang 缺失时如实 skip；H2 长跑仍 `#[ignore]` + 夜间脚本） |
| IR/MIR 确定性 | 同一输入 `--emit-ir`（`-O0`/`-O2`）与 `--emit-mir` 各发两次 | **逐字节相同** |
| 宿主 exe 可复现 | **第 160 轮**：同一源码相隔 >1 秒 `-O0`/`-O2` 各构建两次 | **逐字节相同**（Windows：宿主链接加 `-Wl,/Brepro`；第 160 轮前实测 111104 字节里只有 PE 时间戳 1 字节不同；现两次 SHA256 一致），产物运行退出码 45 |
| 多目标 IR smoke | **7 target**：aarch64-unknown-none / riscv64-unknown-none-elf / riscv32-unknown-elf / thumbv8m.main-none-eabi / wasm32-unknown-unknown / x86_64-unknown-uefi / i386-unknown-none | 每 target `-O0/-O2` 都成功出 IR（含 target triple）；`-O2` 二次发射逐字节相同 |

> 现有补充证据（更早轮次）：H1 语法 fuzz（`fuzz_h1.rs`，120 例/次）、H2 差分骨架（`fuzz_h2.rs`，`#[ignore]`）、H3 压测（`stress_h3.rs`）、QEMU `-O0/-O2` 行为一致测试、`atomics`/`shared`/`isr_*` 运行级测试、P17-5 类型矩阵 26/26、`TyData::ALL_KINDS` 穷尽。
> 运行代价：conformance 测试二进制约 **116 秒**（32×5 矩阵约 92s、差分约 18s、其余约 6s）。

### 2.1 错编译/安全回归首例（第 161 轮，P0 修复）

- **抓到的问题**：数组**运行期越界检查**只在 `lower_expr` 的 `Index` 分支生成。`return a[i]`、`a[i] = v`、`g(a[i])` 走 `try_place`/`lower_place` 直接取地址 → **完全绕过检查**：读越界拿错值、写越界踩内存（`let v = a[i]` 正常，所以既有 P0-14 的 QEMU 测试没抓到）。
- **修复**：`crates/l-mir/src/lower.rs::try_place` 数组 `Index` 分支补同一套 `check_array_bounds`（非常量下标 `lt(index, len)` → `switch` → panic 块；常量下标仍 check 期 `E-INDEX-OOB`）；并新增 `lower_array_index` 让下标**只求值一次**（检查与取地址共用局部——否则 `a[next()] += 1` 的 `next()` 调两次；`compound_assignment_evaluates_the_place_once` 抓到后补的）。
- **回归**：
  - `checks.rs::array_bounds_check_is_not_bypassed_in_place_paths`：MIR 断言 `return`/赋值/传参三条路径都有 `lt(`+`switch`+`panic()`；
  - `checks.rs::place_path_index_out_of_bounds_panics`：QEMU 3 个内核（`return a[i]` / `a[i] = v` / `take(a[i])` 越界）都必须触发 panic（串口 `P`）；
  - 既有 `runtime_index_out_of_bounds_panics` 仍过。
- **归类**：GAP-25 错编译/安全回归首例；同时记入 **GAP-01 关闭后补漏**（"越界默认检查"在 place 路径不完整；现已补齐）。

## 3. 未做（GAP-25 仍未关闭）

- **规模**：conformance 32 正例 + 23 负例 ≈ 55 条；关闭要求 ≥200 条，覆盖类型/借用/能力/并发/ABI 全谱（本轮是"常驻最小集"扩量）。
- **错编译（miscompile）检测/回归**：只有**首例**（第 161 轮 place 路径越界检查缺失，已修 + MIR/QEMU 回归）；还没有"历史 P0 探针集 + 失败最小化归档 + 每个 P0 一条回归"的系统化；H2 只做退出码差分，不比较输出/IR 语义。
- **多优化级/多目标**：宿主矩阵已覆盖 `-O0/-O1/-O2/-O3/-Os`；跨目标只测 `-O0/-O2` IR 级（未跑目标机）；`-g`/`--emit-asm` 不在矩阵内。
- **CI 实跑**：`crates/lanc/tests/conformance.rs` 在本地 `check.cmd` 常驻，但 GitHub Actions 仍未实跑；Linux 全量测试未验。
- **可复现构建**：**Windows 宿主 exe 已可复现**（`/Brepro`）；**Linux/ELF、freestanding 内核 ELF、`-g` 构建尚未验证**；发布物哈希与 SBOM 联动（GAP-12）未做。
- **证据产出**：本轮用例数/结果仍写在 21 章与文档；关闭前应由脚本/CI 产出证据文件（JSON）。

## 4. 后续步骤（建议）

1. conformance 扩到 ≥200：按 04/05（语法/判定）、06/09/10（类型/借用/能力）、23（并发）、12/24（ABI/布局）分组，负例（必须报错）与正例（必须运行）各半；可把 23 条负例拆成按源码域批量生成；
2. 错编译检测：从第 161 轮首例出发，把历史 P0（P0-13/19/20/21/23/24/26、P0-14 place 路径）固化为探针集（IR 标记 + QEMU 行为 + 负例三件套）；失败落 `tests/regressions/` 并最小化；每修一个安全/错编译缺陷必须补一条常驻探针；
3. 多目标/多 O 级 CI 矩阵：GitHub Actions 上 Windows + Linux x64 实跑；跨目标 `-O0..-O3/-Os` IR 对比；目标机 QEMU 跑其中一部分；
4. 可复现构建：Linux/ELF（`ld.lld` 的 build-id/时间戳）、freestanding ELF、`-g` 构建的两次哈希一致性；发布物哈希与 SBOM 联动（GL-10 S-4/GAP-12）；
5. 证据脚本化：`scripts/conformance-report.ps1` 产出 JSON（用例数/通过数/耗时/哈希）供 21 章与 manifest 引用。
