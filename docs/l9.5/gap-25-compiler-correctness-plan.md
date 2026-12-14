# GAP-25 编译器正确性计划（GL-09 G9-h / GL-10 S-3）

> 状态：🟡 **第一刀已落（第 159 轮）**；GAP-25 **未关闭**。
> 规范：22 章 GAP-25、17 章 §3.2.16.1 G9-h / §3.2.16.2（GL-10 编译器行为稳定）、15 章测试门。
> 出口：22 章关闭条件 5 条全绿；**不得 waiver**（P0）。

## 1. 关闭条件（22 章 GAP-25）

1. 机器可读文法 + 唯一判定规则 + **conformance 用例 ≥200 条**（类型/借用/能力/并发/ABI）；
2. **Man↔C 差分 + 错编译回归**（失败最小化 + 入 CI）；
3. **多 target（x86_64/aarch64/riscv64/freestanding）+ 多优化级（O0..O3/Os）矩阵**；
4. **可复现构建**（同一源码 → 相同产物/哈希策略，与 GAP-12 联动）；
5. 证据不手写当前数字，全部由脚本/CI 产出。

## 2. 已落地（第 159 轮，`crates/lanc/tests/conformance.rs`，常驻 `check.cmd`）

| 证据 | 内容 | 判定 |
|---|---|---|
| 语义 conformance 矩阵 | **27 例**：算术/优先级、while、for 范围、continue/break、递归、循环、struct 字段、enum+match 载荷、数组/切片/Vec 遍历、捕获闭包、函数指针、trait 静态分派、`dyn` 分派、Result/Option/`?`、`&mut` 参数、原子 RMW、位运算、浮点格式与转换、char 转换、短路求值（`&&`/`||` 不求值右侧）、bool/else、early-return 链、数组下标写 | 每例 `-O0` 与 `-O2` 各跑一次：**stdout 与期望逐字节一致、退出码 0、两优化级输出相同** |
| Man↔C 差分 smoke | **6 例**纯整数/分支/循环（掩码防溢出）：循环和、位混合、分支、除/模、递归、移位；Man `-O0/-O2` 与 clang `-O0/-O2` | **四路退出码必须一致**（clang 缺失时如实 skip；H2 长跑仍 `#[ignore]` + 夜间脚本） |
| IR/MIR 确定性 | 同一输入 `--emit-ir`（`-O0`/`-O2`）与 `--emit-mir` 各发两次 | **逐字节相同**（可复现构建第一基线） |
| 多目标 IR smoke | **7 target**：aarch64-unknown-none / riscv64-unknown-none-elf / riscv32-unknown-elf / thumbv8m.main-none-eabi / wasm32-unknown-unknown / x86_64-unknown-uefi / i386-unknown-none | 每 target `-O0/-O2` 都成功出 IR（含 target triple）；`-O2` 二次发射逐字节相同 |

> 现有补充证据（更早轮次）：H1 语法 fuzz（`fuzz_h1.rs`，120 例/次）、H2 差分骨架（`fuzz_h2.rs`，`#[ignore]`）、H3 压测（`stress_h3.rs`）、QEMU `-O0/-O2` 行为一致测试、`atomics`/`shared`/`isr_*` 运行级测试、P17-5 类型矩阵 26/26、`TyData::ALL_KINDS` 穷尽。

## 3. 未做（GAP-25 仍未关闭）

- **规模**：conformance 只有 27 例；关闭要求 ≥200 条，覆盖类型/借用/能力/并发/ABI 全谱（本轮是"常驻最小集"）。
- **错编译（miscompile）检测/回归**：还没有"已知错编译探针 + 回归归档 + 失败最小化"；H2 只做退出码差分，不比较输出/IR 语义。
- **多优化级**：只测 `-O0/-O2`；`-O1/-O3/-Os` 未进矩阵；`-O0/-O2` 仅宿主运行级，跨目标只到 IR 级。
- **CI 实跑**：`crates/lanc/tests/conformance.rs` 在本地 `check.cmd` 常驻，但 GitHub Actions 仍未实跑；Linux 全量测试未验。
- **可复现构建**：只有 IR/MIR 文本确定性；**产物（exe/ELF）哈希**、路径/时间戳剔除、`SOURCE_DATE_EPOCH` 策略未做（与 GAP-12 联动）。
- **证据产出**：本轮用例数/结果仍写在 21 章与文档；关闭前应由脚本/CI 产出证据文件。

## 4. 后续步骤（建议）

1. conformance 扩到 ≥200：按 04/05（语法/判定）、06/09/10（类型/借用/能力）、23（并发）、12/24（ABI/布局）分组，负例（必须报错）与正例（必须运行）各半；
2. 错编译检测：把历史 P0（P0-13/19/20/21/23/24 等）固化为探针；失败落 `tests/regressions/` 并最小化；
3. 多目标/多 O 级 CI 矩阵：GitHub Actions 上 Windows + Linux x64 实跑；跨目标 `-O0..-O3/-Os` IR 对比；
4. 可复现构建：两次构建 exe/ELF 哈希一致；去掉临时路径/时间戳；发布物哈希与 SBOM 联动（GL-10 S-4/GAP-12）；
5. 证据脚本化：`scripts/conformance-report.ps1` 产出 JSON（用例数/通过数/耗时/哈希）供 21 章与 manifest 引用。
